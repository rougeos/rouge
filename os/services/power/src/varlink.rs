// SPDX-License-Identifier: MIT
//! Varlink Unix socket server (`com.rougeos.Power`) at
//! `$XDG_RUNTIME_DIR/rouge-power/power` with single-instance lock file.
//!
//! Security & framing rules (`os/docs/service.md`):
//! - Runtime directory mode `0700`, lock file `$XDG_RUNTIME_DIR/rouge-power/lock`
//!   mode `0600` (non-symlink, exclusive `flock` held for process lifetime),
//!   socket mode `0600`. Only the lock holder binds and removes the socket.
//! - Every accepted connection is checked with `rouge_peer::caller` BEFORE
//!   reading any byte: accepts ONLY `caller.uid() == my_uid &&
//!   caller.is_user_unsandboxed()`. Unauthorized peers receive a best-effort
//!   non-blocking `com.rougeos.Power.NotAllowed` frame and are disconnected.
//! - Connection slots bounded via `rouge_peer::Slots` (16 connections per UID);
//!   subscribers bounded via `MAX_SUBSCRIBERS` (8).
//! - Messages strictly bounded to `MESSAGE_MAX` (4 KiB) with `5 s` total
//!   read/write deadlines.
//! - Strict object-only parsing rejecting unknown fields, duplicate keys,
//!   out-of-range values, `null` fields, and `manual_mode`/`offset_bps`.

use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::net::UnixListener as StdUnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use rouge_peer::{Caller, Slots};
use rustix::fs::{FlockOperation, OFlags, flock};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{Semaphore, mpsc, oneshot, watch};

use crate::engine::{PowerStateSnapshot, Target};
use crate::policy::{MAX_IDLE_TIMEOUT_SEC, Preferences};
use crate::profiles::BPS_MAX;

pub const INTERFACE: &str = "com.rougeos.Power";
pub const MESSAGE_MAX: usize = 4096;
pub const READ_TIMEOUT: Duration = Duration::from_secs(5);
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
pub const PER_UID_SLOTS: usize = 16;
pub const TOTAL_SLOTS: usize = 32;
pub const MAX_SUBSCRIBERS: usize = 8;
pub const SUBSCRIBE_MIN_INTERVAL: Duration = Duration::from_millis(100);
pub const INSTANCE_LOCK_FILE: &str = "lock";
pub const INSTANCE_LOCK_WAIT: Duration = Duration::from_secs(2);
const INSTANCE_LOCK_POLL: Duration = Duration::from_millis(50);

pub const NOT_ALLOWED_JSON: &str =
    r#"{"error":"com.rougeos.Power.NotAllowed","parameters":{}}"#;
pub const NOT_ALLOWED_FRAME: &[u8] =
    b"{\"error\":\"com.rougeos.Power.NotAllowed\",\"parameters\":{}}\0";

/// Resolve `$XDG_RUNTIME_DIR/rouge-power/power`.
pub fn resolve_socket_path() -> io::Result<PathBuf> {
    resolve_socket_path_from(std::env::var_os("XDG_RUNTIME_DIR"))
}

pub fn resolve_socket_path_from(xdg_runtime_dir: Option<OsString>) -> io::Result<PathBuf> {
    let raw = xdg_runtime_dir.ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "XDG_RUNTIME_DIR is not set")
    })?;
    if raw.is_empty() || raw.as_encoded_bytes().contains(&b':') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "XDG_RUNTIME_DIR is invalid",
        ));
    }
    let dir = PathBuf::from(&raw);
    if !dir.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "XDG_RUNTIME_DIR is not an absolute path",
        ));
    }
    Ok(dir.join("rouge-power").join("power"))
}

fn ensure_runtime_dir(parent: &Path) -> io::Result<()> {
    match fs::symlink_metadata(parent) {
        Ok(m) => {
            if m.file_type().is_symlink() || !m.file_type().is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("socket parent {} is not a real directory", parent.display()),
                ));
            }
            fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new().recursive(true).mode(0o700).create(parent)?;
            fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// Exclusive `flock` guard on `$XDG_RUNTIME_DIR/rouge-power/lock` held for the
/// process's entire lifetime. Only the holder binds and removes the socket.
pub struct InstanceLock {
    _file: File,
}

/// Acquire an exclusive `flock` on `<socket_dir>/lock` (`0600`, real
/// non-symlink file in the `0700` dir), polling up to `wait_timeout` if
/// contended. On failure, NEVER touches or unlinks the socket!
pub fn acquire_instance_lock(
    socket_path: &Path,
    wait_timeout: Duration,
) -> io::Result<InstanceLock> {
    let parent = socket_path.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "socket path has no parent")
    })?;
    ensure_runtime_dir(parent)?;

    let lock_path = parent.join(INSTANCE_LOCK_FILE);
    let nofollow = OFlags::NOFOLLOW.bits() as i32;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .custom_flags(nofollow)
        .open(&lock_path)?;
    if !file.metadata()?.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("lock path {} is not a regular file", lock_path.display()),
        ));
    }
    fs::set_permissions(&lock_path, fs::Permissions::from_mode(0o600))?;

    let start = Instant::now();
    loop {
        match flock(&file, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => return Ok(InstanceLock { _file: file }),
            Err(rustix::io::Errno::AGAIN | rustix::io::Errno::INTR) => {
                let elapsed = start.elapsed();
                if elapsed >= wait_timeout {
                    return Err(io::Error::new(
                        io::ErrorKind::WouldBlock,
                        format!(
                            "another rouge-power instance already holds {}",
                            lock_path.display()
                        ),
                    ));
                }
                std::thread::sleep(INSTANCE_LOCK_POLL.min(wait_timeout - elapsed));
            }
            Err(e) => return Err(io::Error::from_raw_os_error(e.raw_os_error())),
        }
    }
}

/// Bind the Varlink Unix listener with directory `0700` and socket `0600`.
/// Call ONLY after holding [`InstanceLock`].
pub fn bind_socket(path: &Path) -> io::Result<UnixListener> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "socket path has no parent")
    })?;
    ensure_runtime_dir(parent)?;

    match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_socket() => {
            fs::remove_file(path)?;
        }
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("refusing to overwrite non-socket {}", path.display()),
            ));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }

    let std_listener = StdUnixListener::bind(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    std_listener.set_nonblocking(true)?;
    UnixListener::from_std(std_listener)
}

/// Remove the Varlink socket on clean shutdown (only by the lock holder).
pub fn remove_socket(path: &Path) {
    if let Ok(m) = fs::symlink_metadata(path)
        && m.file_type().is_socket()
    {
        let _ = fs::remove_file(path);
    }
}

/// Check the peer credentials & cgroup via `rouge_peer::caller`: accepts ONLY
/// unsandboxed processes of `my_uid`.
pub fn authorize_peer(fd: BorrowedFd<'_>, my_uid: u32) -> Result<Caller, String> {
    let caller = rouge_peer::caller(fd).map_err(|r| r.to_string())?;
    if caller.uid() != my_uid {
        return Err(format!(
            "uid {} does not match session uid {my_uid}",
            caller.uid()
        ));
    }
    if !caller.is_user_unsandboxed() {
        return Err(format!("caller class '{}' is not allowed", caller.class()));
    }
    Ok(caller)
}

/// Evaluate authorization policy on an already-inspected `Caller`.
pub fn is_caller_allowed(caller: &Caller, my_uid: u32) -> bool {
    caller.uid() == my_uid && caller.is_user_unsandboxed()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SetPreferencesParams {
    pub auto_brightness: Option<bool>,
    pub keyboard_idle_timeout_sec: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VarlinkRequest {
    GetState,
    SetBrightness { target: Target, level_bps: u16 },
    StepBrightness { target: Target, delta_bps: i16 },
    SetPreferences(SetPreferencesParams),
    Subscribe,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseRequestError {
    BadRequest,
    MethodNotFound,
    InvalidParameter,
}

impl ParseRequestError {
    pub fn to_error_json(&self) -> String {
        let code = match self {
            ParseRequestError::BadRequest => format!("{INTERFACE}.BadRequest"),
            ParseRequestError::MethodNotFound => "org.varlink.service.MethodNotFound".to_string(),
            ParseRequestError::InvalidParameter => format!("{INTERFACE}.InvalidParameter"),
        };
        error_json(&code)
    }
}

#[derive(Serialize)]
struct EmptyObject {}

#[derive(Serialize)]
struct ErrorReply<'a> {
    error: &'a str,
    parameters: EmptyObject,
}

#[derive(Serialize)]
struct StateReply {
    parameters: PowerStateSnapshot,
    #[serde(skip_serializing_if = "Option::is_none")]
    continues: Option<bool>,
}

#[derive(Serialize)]
struct EffectiveParams {
    effective_bps: u16,
}

#[derive(Serialize)]
struct EffectiveReply {
    parameters: EffectiveParams,
}

#[derive(Serialize)]
struct PrefsParams {
    prefs: Preferences,
}

#[derive(Serialize)]
struct PrefsReply {
    parameters: PrefsParams,
}

pub fn error_json(code: &str) -> String {
    serde_json::to_string(&ErrorReply {
        error: code,
        parameters: EmptyObject {},
    })
    .expect("static error json")
}

pub fn state_reply_json(snapshot: PowerStateSnapshot, continues: bool) -> String {
    serde_json::to_string(&StateReply {
        parameters: snapshot,
        continues: if continues { Some(true) } else { None },
    })
    .expect("state reply json")
}

pub fn effective_reply_json(effective_bps: u16) -> String {
    serde_json::to_string(&EffectiveReply {
        parameters: EffectiveParams { effective_bps },
    })
    .expect("effective reply json")
}

pub fn prefs_reply_json(prefs: Preferences) -> String {
    serde_json::to_string(&PrefsReply {
        parameters: PrefsParams { prefs },
    })
    .expect("prefs reply json")
}

/// Reply payload sent from the main loop back to a Varlink connection task.
pub struct VarlinkReply {
    pub json: String,
    /// Optional notifier signaled once the frame has been written and flushed
    /// to the peer socket (used before exiting on `SaveError::Unsure`).
    pub flushed: Option<oneshot::Sender<()>>,
}

impl VarlinkReply {
    pub fn plain(json: String) -> Self {
        Self {
            json,
            flushed: None,
        }
    }

    pub fn with_flush_ack(json: String) -> (Self, oneshot::Receiver<()>) {
        let (tx, rx) = oneshot::channel();
        (
            Self {
                json,
                flushed: Some(tx),
            },
            rx,
        )
    }
}

/// Strictly parse one Varlink JSON request (object-only, `deny_unknown_fields`,
/// rejects duplicate keys, `null` fields, `oneway`/`upgrade`, and invalid ranges).
pub fn parse_request(bytes: &[u8]) -> Result<VarlinkRequest, ParseRequestError> {
    if bytes.is_empty() || bytes.len() > MESSAGE_MAX {
        return Err(ParseRequestError::BadRequest);
    }
    let env: RawEnvelope =
        serde_json::from_slice(bytes).map_err(|_| ParseRequestError::BadRequest)?;
    let more = env.more.unwrap_or(false);

    match env.method.as_str() {
        "com.rougeos.Power.GetState" => {
            if more {
                return Err(ParseRequestError::InvalidParameter);
            }
            if let Some(raw) = env.parameters {
                let _: StrictEmpty = serde_json::from_str(raw.get())
                    .map_err(|_| ParseRequestError::InvalidParameter)?;
            }
            Ok(VarlinkRequest::GetState)
        }
        "com.rougeos.Power.SetBrightness" => {
            if more {
                return Err(ParseRequestError::InvalidParameter);
            }
            let raw = env.parameters.ok_or(ParseRequestError::InvalidParameter)?;
            let p: StrictSetBrightness = serde_json::from_str(raw.get())
                .map_err(|_| ParseRequestError::InvalidParameter)?;
            if p.level_bps > BPS_MAX {
                return Err(ParseRequestError::InvalidParameter);
            }
            Ok(VarlinkRequest::SetBrightness {
                target: p.target,
                level_bps: p.level_bps,
            })
        }
        "com.rougeos.Power.StepBrightness" => {
            if more {
                return Err(ParseRequestError::InvalidParameter);
            }
            let raw = env.parameters.ok_or(ParseRequestError::InvalidParameter)?;
            let p: StrictStepBrightness = serde_json::from_str(raw.get())
                .map_err(|_| ParseRequestError::InvalidParameter)?;
            let bound = i16::try_from(BPS_MAX).expect("10000 fits i16");
            if p.delta_bps < -bound || p.delta_bps > bound {
                return Err(ParseRequestError::InvalidParameter);
            }
            Ok(VarlinkRequest::StepBrightness {
                target: p.target,
                delta_bps: p.delta_bps,
            })
        }
        "com.rougeos.Power.SetPreferences" => {
            if more {
                return Err(ParseRequestError::InvalidParameter);
            }
            let raw = env.parameters.ok_or(ParseRequestError::InvalidParameter)?;
            let p: StrictSetPreferences = serde_json::from_str(raw.get())
                .map_err(|_| ParseRequestError::InvalidParameter)?;
            if let Some(t) = p.keyboard_idle_timeout_sec
                && t > MAX_IDLE_TIMEOUT_SEC
            {
                return Err(ParseRequestError::InvalidParameter);
            }
            Ok(VarlinkRequest::SetPreferences(SetPreferencesParams {
                auto_brightness: p.auto_brightness,
                keyboard_idle_timeout_sec: p.keyboard_idle_timeout_sec,
            }))
        }
        "com.rougeos.Power.Subscribe" => {
            if !more {
                return Err(ParseRequestError::InvalidParameter);
            }
            if let Some(raw) = env.parameters {
                let _: StrictEmpty = serde_json::from_str(raw.get())
                    .map_err(|_| ParseRequestError::InvalidParameter)?;
            }
            Ok(VarlinkRequest::Subscribe)
        }
        _ => Err(ParseRequestError::MethodNotFound),
    }
}

struct RawEnvelope {
    method: String,
    more: Option<bool>,
    parameters: Option<Box<serde_json::value::RawValue>>,
}

impl<'de> Deserialize<'de> for RawEnvelope {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = RawEnvelope;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a Varlink call JSON object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RawEnvelope, A::Error> {
                const FIELDS: &[&str] = &["method", "parameters", "more"];
                let mut method = None;
                let mut more = None;
                let mut parameters = None;
                while let Some(k) = map.next_key::<String>()? {
                    match k.as_str() {
                        "method" => {
                            if method.is_some() {
                                return Err(de::Error::duplicate_field("method"));
                            }
                            method = Some(map.next_value::<String>()?);
                        }
                        "more" => {
                            if more.is_some() {
                                return Err(de::Error::duplicate_field("more"));
                            }
                            more = Some(map.next_value::<bool>()?);
                        }
                        "parameters" => {
                            if parameters.is_some() {
                                return Err(de::Error::duplicate_field("parameters"));
                            }
                            parameters =
                                Some(map.next_value::<Box<serde_json::value::RawValue>>()?);
                        }
                        _ => return Err(de::Error::unknown_field(&k, FIELDS)),
                    }
                }
                Ok(RawEnvelope {
                    method: method.ok_or_else(|| de::Error::missing_field("method"))?,
                    more,
                    parameters,
                })
            }
        }
        d.deserialize_map(V)
    }
}

struct StrictEmpty;
impl<'de> Deserialize<'de> for StrictEmpty {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = StrictEmpty;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("{}")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<StrictEmpty, A::Error> {
                match map.next_key::<String>()? {
                    None => Ok(StrictEmpty),
                    Some(k) => Err(de::Error::unknown_field(&k, &[])),
                }
            }
        }
        d.deserialize_map(V)
    }
}

struct StrictSetBrightness {
    target: Target,
    level_bps: u16,
}

impl<'de> Deserialize<'de> for StrictSetBrightness {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = StrictSetBrightness;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str(r#"{"target":"display"|"keyboard","level_bps":0..=10000}"#)
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<StrictSetBrightness, A::Error> {
                const FIELDS: &[&str] = &["target", "level_bps"];
                let mut target = None;
                let mut level_bps = None;
                while let Some(k) = map.next_key::<String>()? {
                    match k.as_str() {
                        "target" => {
                            if target.is_some() {
                                return Err(de::Error::duplicate_field("target"));
                            }
                            target = Some(map.next_value::<Target>()?);
                        }
                        "level_bps" => {
                            if level_bps.is_some() {
                                return Err(de::Error::duplicate_field("level_bps"));
                            }
                            level_bps = Some(map.next_value::<u16>()?);
                        }
                        _ => return Err(de::Error::unknown_field(&k, FIELDS)),
                    }
                }
                Ok(StrictSetBrightness {
                    target: target.ok_or_else(|| de::Error::missing_field("target"))?,
                    level_bps: level_bps.ok_or_else(|| de::Error::missing_field("level_bps"))?,
                })
            }
        }
        d.deserialize_map(V)
    }
}

struct StrictStepBrightness {
    target: Target,
    delta_bps: i16,
}

impl<'de> Deserialize<'de> for StrictStepBrightness {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = StrictStepBrightness;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str(r#"{"target":"display"|"keyboard","delta_bps":-10000..=10000}"#)
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<StrictStepBrightness, A::Error> {
                const FIELDS: &[&str] = &["target", "delta_bps"];
                let mut target = None;
                let mut delta_bps = None;
                while let Some(k) = map.next_key::<String>()? {
                    match k.as_str() {
                        "target" => {
                            if target.is_some() {
                                return Err(de::Error::duplicate_field("target"));
                            }
                            target = Some(map.next_value::<Target>()?);
                        }
                        "delta_bps" => {
                            if delta_bps.is_some() {
                                return Err(de::Error::duplicate_field("delta_bps"));
                            }
                            delta_bps = Some(map.next_value::<i16>()?);
                        }
                        _ => return Err(de::Error::unknown_field(&k, FIELDS)),
                    }
                }
                Ok(StrictStepBrightness {
                    target: target.ok_or_else(|| de::Error::missing_field("target"))?,
                    delta_bps: delta_bps.ok_or_else(|| de::Error::missing_field("delta_bps"))?,
                })
            }
        }
        d.deserialize_map(V)
    }
}

struct StrictSetPreferences {
    auto_brightness: Option<bool>,
    keyboard_idle_timeout_sec: Option<u32>,
}

impl<'de> Deserialize<'de> for StrictSetPreferences {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = StrictSetPreferences;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("SetPreferences object")
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<StrictSetPreferences, A::Error> {
                const FIELDS: &[&str] = &["auto_brightness", "keyboard_idle_timeout_sec"];
                let mut auto_brightness = None;
                let mut keyboard_idle_timeout_sec = None;
                while let Some(k) = map.next_key::<String>()? {
                    match k.as_str() {
                        "auto_brightness" => {
                            if auto_brightness.is_some() {
                                return Err(de::Error::duplicate_field("auto_brightness"));
                            }
                            auto_brightness = Some(map.next_value::<bool>()?);
                        }
                        "keyboard_idle_timeout_sec" => {
                            if keyboard_idle_timeout_sec.is_some() {
                                return Err(de::Error::duplicate_field("keyboard_idle_timeout_sec"));
                            }
                            keyboard_idle_timeout_sec = Some(map.next_value::<u32>()?);
                        }
                        _ => return Err(de::Error::unknown_field(&k, FIELDS)),
                    }
                }
                Ok(StrictSetPreferences {
                    auto_brightness,
                    keyboard_idle_timeout_sec,
                })
            }
        }
        d.deserialize_map(V)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadFrameError {
    TooLong,
    Timeout,
    Closed,
    Io(io::ErrorKind),
}

/// Read one NUL-terminated Varlink frame within `max` bytes and ONE total `timeout`.
pub async fn read_varlink_frame(
    stream: &mut UnixStream,
    max: usize,
    timeout: Duration,
) -> Result<Vec<u8>, ReadFrameError> {
    let read_fut = async {
        let mut msg = Vec::new();
        let mut chunk = [0u8; 1024];
        loop {
            let room = max.saturating_add(1).saturating_sub(msg.len()).min(chunk.len());
            let n = match stream.read(&mut chunk[..room]).await {
                Ok(0) => return Err(ReadFrameError::Closed),
                Ok(n) => n,
                Err(e) => return Err(ReadFrameError::Io(e.kind())),
            };
            if let Some(pos) = chunk[..n].iter().position(|&b| b == 0) {
                msg.extend_from_slice(&chunk[..pos]);
                return if msg.len() > max {
                    Err(ReadFrameError::TooLong)
                } else {
                    Ok(msg)
                };
            }
            msg.extend_from_slice(&chunk[..n]);
            if msg.len() > max {
                return Err(ReadFrameError::TooLong);
            }
        }
    };
    tokio::time::timeout(timeout, read_fut)
        .await
        .unwrap_or(Err(ReadFrameError::Timeout))
}

/// Write one NUL-terminated Varlink frame within ONE total `timeout`.
pub async fn write_varlink_frame(
    stream: &mut UnixStream,
    json: &[u8],
    timeout: Duration,
) -> io::Result<()> {
    let mut frame = Vec::with_capacity(json.len() + 1);
    frame.extend_from_slice(json);
    frame.push(0);
    match tokio::time::timeout(timeout, stream.write_all(&frame)).await {
        Ok(res) => res,
        Err(_) => Err(io::Error::from(io::ErrorKind::TimedOut)),
    }
}

/// Command sent from an accepted Varlink connection task to the main event loop.
pub struct IncomingCommand {
    pub request: VarlinkRequest,
    pub reply_tx: oneshot::Sender<VarlinkReply>,
}

/// Spawn the Varlink Unix socket accept loop.
///
/// Every connection is verified via `rouge_peer::caller` and `Slots` BEFORE
/// any byte is read or any request task is spawned.
pub fn spawn_varlink_server(
    listener: UnixListener,
    my_uid: u32,
    cmd_tx: mpsc::Sender<IncomingCommand>,
    state_rx: watch::Receiver<PowerStateSnapshot>,
    shutdown_rx: watch::Receiver<bool>,
) {
    spawn_varlink_server_with_policy(
        listener,
        move |fd| authorize_peer(fd, my_uid),
        cmd_tx,
        state_rx,
        shutdown_rx,
    );
}

/// Internal/testable accept loop with an injectable peer check. Production
/// callers always go through [`spawn_varlink_server`] (`rouge_peer::caller`).
pub fn spawn_varlink_server_with_policy<F>(
    listener: UnixListener,
    check_peer: F,
    cmd_tx: mpsc::Sender<IncomingCommand>,
    state_rx: watch::Receiver<PowerStateSnapshot>,
    mut shutdown_rx: watch::Receiver<bool>,
) where
    F: Fn(BorrowedFd<'_>) -> Result<Caller, String> + Send + 'static,
{
    let slots = Slots::new(PER_UID_SLOTS, TOTAL_SLOTS);
    let sub_permits = Arc::new(Semaphore::new(MAX_SUBSCRIBERS));
    let refused_count = Arc::new(AtomicUsize::new(0));
    let over_count = Arc::new(AtomicUsize::new(0));

    tokio::spawn(async move {
        loop {
            let stream = tokio::select! {
                _ = shutdown_rx.changed() => return,
                res = listener.accept() => match res {
                    Ok((s, _)) => s,
                    Err(e) => {
                        eprintln!("rouge-power: varlink accept error: {e}");
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    }
                }
            };

            // Step 1: Verify caller via rouge_peer BEFORE reading anything.
            let caller = match check_peer(stream.as_fd()) {
                Ok(c) => c,
                Err(reason) => {
                    let n = refused_count.fetch_add(1, Ordering::Relaxed);
                    if n.is_multiple_of(100) {
                        eprintln!(
                            "rouge-power: refused peer ({reason}; {} refused so far)",
                            n + 1
                        );
                    }
                    // Best-effort non-blocking refusal: never waits on the peer.
                    let _ = stream.try_write(NOT_ALLOWED_FRAME);
                    drop(stream);
                    continue;
                }
            };

            // Step 2: Acquire a bounded connection slot for the checked caller.
            let Some(slot) = slots.take(&caller) else {
                let n = over_count.fetch_add(1, Ordering::Relaxed);
                if n.is_multiple_of(100) {
                    eprintln!(
                        "rouge-power: uid {} over connection limit ({} closed so far)",
                        caller.uid(),
                        n + 1
                    );
                }
                drop(stream);
                continue;
            };

            let cmd_tx = cmd_tx.clone();
            let state_rx = state_rx.clone();
            let sub_permits = sub_permits.clone();
            let conn_shutdown = shutdown_rx.clone();
            tokio::spawn(async move {
                let _slot = slot;
                handle_connection(stream, cmd_tx, state_rx, sub_permits, conn_shutdown).await;
            });
        }
    });
}

/// Handle one already-authorized Varlink connection (also used for unit testing
/// framing, oversized rejection, and coalescing `Subscribe` streams).
pub async fn handle_authorized_connection(
    stream: UnixStream,
    cmd_tx: mpsc::Sender<IncomingCommand>,
    state_rx: watch::Receiver<PowerStateSnapshot>,
    sub_permits: Arc<Semaphore>,
    shutdown_rx: watch::Receiver<bool>,
) {
    handle_connection(stream, cmd_tx, state_rx, sub_permits, shutdown_rx).await;
}

async fn handle_connection(
    mut stream: UnixStream,
    cmd_tx: mpsc::Sender<IncomingCommand>,
    state_rx: watch::Receiver<PowerStateSnapshot>,
    sub_permits: Arc<Semaphore>,
    shutdown_rx: watch::Receiver<bool>,
) {
    let raw = match read_varlink_frame(&mut stream, MESSAGE_MAX, READ_TIMEOUT).await {
        Ok(b) => b,
        Err(ReadFrameError::TooLong) => {
            let _ = write_varlink_frame(
                &mut stream,
                error_json(&format!("{INTERFACE}.BadRequest")).as_bytes(),
                WRITE_TIMEOUT,
            )
            .await;
            return;
        }
        Err(_) => return,
    };

    let req = match parse_request(&raw) {
        Ok(r) => r,
        Err(e) => {
            let _ = write_varlink_frame(&mut stream, e.to_error_json().as_bytes(), WRITE_TIMEOUT)
                .await;
            return;
        }
    };

    if matches!(req, VarlinkRequest::Subscribe) {
        let Ok(_permit) = sub_permits.try_acquire_owned() else {
            let _ = write_varlink_frame(
                &mut stream,
                error_json(&format!("{INTERFACE}.TooManySubscribers")).as_bytes(),
                WRITE_TIMEOUT,
            )
            .await;
            return;
        };
        serve_subscriber(stream, state_rx, shutdown_rx, SUBSCRIBE_MIN_INTERVAL).await;
        return;
    }

    let (reply_tx, reply_rx) = oneshot::channel();
    if cmd_tx
        .send(IncomingCommand {
            request: req,
            reply_tx,
        })
        .await
        .is_err()
    {
        return;
    }
    if let Ok(reply) = reply_rx.await {
        let _ = write_varlink_frame(&mut stream, reply.json.as_bytes(), WRITE_TIMEOUT).await;
        let _ = stream.flush().await;
        if let Some(done) = reply.flushed {
            let _ = done.send(());
        }
    }
}

/// Coalescing, rate-limited `Subscribe` stream (`more: true`).
pub async fn serve_subscriber(
    mut stream: UnixStream,
    mut state_rx: watch::Receiver<PowerStateSnapshot>,
    mut shutdown_rx: watch::Receiver<bool>,
    min_interval: Duration,
) {
    let initial = *state_rx.borrow_and_update();
    if write_varlink_frame(
        &mut stream,
        state_reply_json(initial, true).as_bytes(),
        WRITE_TIMEOUT,
    )
    .await
    .is_err()
    {
        return;
    }
    let mut last_sent = tokio::time::Instant::now();
    let mut last_snapshot = initial;
    let mut scratch = [0u8; 16];

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => return,
            read_res = stream.read(&mut scratch) => {
                let _ = read_res;
                return;
            }
            changed = state_rx.changed() => {
                if changed.is_err() {
                    return;
                }
            }
        }

        let elapsed = last_sent.elapsed();
        if elapsed < min_interval {
            let wait = min_interval - elapsed;
            tokio::select! {
                _ = shutdown_rx.changed() => return,
                read_res = stream.read(&mut scratch) => {
                    let _ = read_res;
                    return;
                }
                _ = tokio::time::sleep(wait) => {}
            }
        }

        let current = *state_rx.borrow_and_update();
        if current == last_snapshot {
            continue;
        }
        if write_varlink_frame(
            &mut stream,
            state_reply_json(current, true).as_bytes(),
            WRITE_TIMEOUT,
        )
        .await
        .is_err()
        {
            return;
        }
        last_sent = tokio::time::Instant::now();
        last_snapshot = current;
    }
}
