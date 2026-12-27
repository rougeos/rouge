// SPDX-License-Identifier: MIT
//! Strict persistence of user preferences and remembered manual brightness levels
//! in `$XDG_STATE_HOME/rouge-power/state.json` using `rouge_peer::state::{load, save}`.
//!
//! Architecture & rules (`os/docs/service.md`):
//! - Bounded at `STATE_MAX` (4 KiB) for both writer and reader.
//! - Strict schema parsing: rejects unknown fields, missing fields, duplicate
//!   keys, non-object JSON, out-of-range values, and unknown schema versions.
//! - Quarantines `state.json` to `state.json.unreadable` ONLY on content/type
//!   errors (corrupt JSON, validation error, oversized `> 4 KiB`, `InvalidData`,
//!   or symlink/`ELOOP`). On `PermissionDenied`, read-only filesystem, I/O
//!   errors, or if renaming itself fails: leaves `state.json` untouched, logs
//!   once, runs in memory with defaults, and disables disk saves
//!   (`read_only_memory_mode = true`).
//! - Tracks `last_saved: Option<PersistedState>` (`None` before `state.json`
//!   exists on disk) so a first user choice matching startup sysfs still writes.
//! - Dedicated plain `std::thread` saver executes ONE save at a time (never
//!   `spawn_blocking`, never blocks the Tokio main loop):
//!   - Knows only the newest desired `PersistedState` (`desired_seq`) and a
//!     single due instant: preference changes are due immediately, brightness
//!     changes are due after `SAVE_DEBOUNCE` (1 s) unless already due sooner.
//!   - `SetPreferences` waiters hold `(target_seq, reply_tx)` and are answered
//!     once a save capturing `seq >= target_seq` completes (or fails).
//!   - `SaveError::NotSaved` answers waiters up to `saved_seq` with `Failed`
//!     (changes hold in memory until sign-out) without dropping newer edits.
//!   - `SaveError::Unsure` marks the store broken, answers all waiters with
//!     `Failed` (flushing before exit), and exits non-zero to restart from disk.

use std::ffi::OsString;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::mpsc as std_mpsc;
use std::time::Duration;

use rouge_peer::state::{self, SaveError};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::policy::{MAX_IDLE_TIMEOUT_SEC, Preferences};
use crate::profiles::BPS_MAX;
use crate::varlink::{INTERFACE, VarlinkReply, error_json, prefs_reply_json};

pub const STATE_FILE: &str = "state.json";
pub const STATE_UNREADABLE_FILE: &str = "state.json.unreadable";
pub const STATE_MAX: usize = 4096;
pub const STATE_VERSION: u32 = 1;
pub const SAVE_DEBOUNCE: Duration = Duration::from_secs(1);

/// On-disk state schema (`$XDG_STATE_HOME/rouge-power/state.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PersistedState {
    pub version: u32,
    pub auto_brightness: bool,
    pub keyboard_idle_timeout_sec: u32,
    pub display_manual_bps: u16,
    pub keyboard_manual_bps: u16,
}

impl PersistedState {
    pub fn from_parts(
        prefs: Preferences,
        display_manual_bps: u16,
        keyboard_manual_bps: u16,
    ) -> Self {
        let prefs = prefs.sanitized();
        Self {
            version: STATE_VERSION,
            auto_brightness: prefs.auto_brightness,
            keyboard_idle_timeout_sec: prefs.keyboard_idle_timeout_sec,
            display_manual_bps: display_manual_bps.min(BPS_MAX),
            keyboard_manual_bps: keyboard_manual_bps.min(BPS_MAX),
        }
    }

    pub fn preferences(&self) -> Preferences {
        Preferences {
            auto_brightness: self.auto_brightness,
            keyboard_idle_timeout_sec: self.keyboard_idle_timeout_sec,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.version != STATE_VERSION {
            return Err(format!("unsupported state version {}", self.version));
        }
        if self.keyboard_idle_timeout_sec > MAX_IDLE_TIMEOUT_SEC {
            return Err(format!(
                "keyboard_idle_timeout_sec {} exceeds {MAX_IDLE_TIMEOUT_SEC}",
                self.keyboard_idle_timeout_sec
            ));
        }
        if self.display_manual_bps > BPS_MAX {
            return Err(format!(
                "display_manual_bps {} exceeds {BPS_MAX}",
                self.display_manual_bps
            ));
        }
        if self.keyboard_manual_bps > BPS_MAX {
            return Err(format!(
                "keyboard_manual_bps {} exceeds {BPS_MAX}",
                self.keyboard_manual_bps
            ));
        }
        Ok(())
    }
}

/// Strict object-only deserializer rejecting unknown fields, duplicate keys,
/// array-form structs, null values, and missing required fields.
impl<'de> Deserialize<'de> for PersistedState {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = PersistedState;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a persisted rouge-power state JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<PersistedState, A::Error> {
                const FIELDS: &[&str] = &[
                    "version",
                    "auto_brightness",
                    "keyboard_idle_timeout_sec",
                    "display_manual_bps",
                    "keyboard_manual_bps",
                ];
                let mut version = None;
                let mut auto_brightness = None;
                let mut keyboard_idle_timeout_sec = None;
                let mut display_manual_bps = None;
                let mut keyboard_manual_bps = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "version" => {
                            if version.is_some() {
                                return Err(de::Error::duplicate_field("version"));
                            }
                            version = Some(map.next_value::<u32>()?);
                        }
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
                        "display_manual_bps" => {
                            if display_manual_bps.is_some() {
                                return Err(de::Error::duplicate_field("display_manual_bps"));
                            }
                            display_manual_bps = Some(map.next_value::<u16>()?);
                        }
                        "keyboard_manual_bps" => {
                            if keyboard_manual_bps.is_some() {
                                return Err(de::Error::duplicate_field("keyboard_manual_bps"));
                            }
                            keyboard_manual_bps = Some(map.next_value::<u16>()?);
                        }
                        _ => return Err(de::Error::unknown_field(&key, FIELDS)),
                    }
                }

                let state = PersistedState {
                    version: version.ok_or_else(|| de::Error::missing_field("version"))?,
                    auto_brightness: auto_brightness
                        .ok_or_else(|| de::Error::missing_field("auto_brightness"))?,
                    keyboard_idle_timeout_sec: keyboard_idle_timeout_sec
                        .ok_or_else(|| de::Error::missing_field("keyboard_idle_timeout_sec"))?,
                    display_manual_bps: display_manual_bps
                        .ok_or_else(|| de::Error::missing_field("display_manual_bps"))?,
                    keyboard_manual_bps: keyboard_manual_bps
                        .ok_or_else(|| de::Error::missing_field("keyboard_manual_bps"))?,
                };
                state.validate().map_err(de::Error::custom)?;
                Ok(state)
            }
        }
        d.deserialize_map(V)
    }
}

pub fn parse_state(bytes: &[u8]) -> Result<PersistedState, String> {
    if bytes.len() > STATE_MAX {
        return Err(format!("state.json exceeds {STATE_MAX} bytes"));
    }
    let state: PersistedState =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid state.json: {e}"))?;
    state.validate()?;
    Ok(state)
}

pub fn format_state(state: &PersistedState) -> Result<Vec<u8>, String> {
    state.validate()?;
    let bytes = serde_json::to_vec(state).map_err(|e| format!("serialize state: {e}"))?;
    if bytes.len() > STATE_MAX {
        return Err(format!("serialized state exceeds {STATE_MAX} bytes"));
    }
    Ok(bytes)
}

/// Resolve `$XDG_STATE_HOME/rouge-power` (or `$STATE_DIRECTORY` if set).
pub fn resolve_state_dir() -> io::Result<PathBuf> {
    resolve_state_dir_from(
        std::env::var_os("XDG_STATE_HOME"),
        std::env::var_os("STATE_DIRECTORY"),
    )
}

pub fn resolve_state_dir_from(
    xdg_state_home: Option<OsString>,
    state_directory: Option<OsString>,
) -> io::Result<PathBuf> {
    if let Some(raw) = xdg_state_home {
        let base = validate_single_abs_dir("XDG_STATE_HOME", raw)?;
        return Ok(base.join("rouge-power"));
    }
    if let Some(raw) = state_directory {
        return validate_single_abs_dir("STATE_DIRECTORY", raw);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "neither XDG_STATE_HOME nor STATE_DIRECTORY is set",
    ))
}

fn validate_single_abs_dir(var_name: &str, v: OsString) -> io::Result<PathBuf> {
    if v.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{var_name} is empty"),
        ));
    }
    if v.as_encoded_bytes().contains(&b':') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{var_name} names more than one directory"),
        ));
    }
    let p = PathBuf::from(&v);
    if !p.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{var_name} is not an absolute path"),
        ));
    }
    Ok(p)
}

/// Ensure the state directory exists, is not a symlink, and has mode `0700`.
/// Returns `Ok(true)` when writable, or `Ok(false)` when it exists as a real
/// directory but cannot be chmodded (read-only/permission).
pub fn ensure_state_dir(dir: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(dir) {
        Ok(m) => {
            if m.file_type().is_symlink() || !m.file_type().is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("state path {} is not a real directory", dir.display()),
                ));
            }
            match fs::set_permissions(dir, fs::Permissions::from_mode(0o700)) {
                Ok(()) => Ok(true),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
                    ) =>
                {
                    Ok(false)
                }
                Err(e) => Err(e),
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
            Ok(true)
        }
        Err(e) => Err(e),
    }
}

fn is_content_or_type_error(dir: &Path, err: &io::Error) -> bool {
    if err.kind() == io::ErrorKind::InvalidData {
        return true;
    }
    if err.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error()) {
        return true;
    }
    fs::symlink_metadata(dir.join(STATE_FILE))
        .is_ok_and(|m| m.file_type().is_symlink() || !m.file_type().is_file())
}

fn try_quarantine_unreadable_state(dir: &Path, reason: &str) -> Result<(), String> {
    let src = dir.join(STATE_FILE);
    let dst = dir.join(STATE_UNREADABLE_FILE);
    if let Err(e) = fs::rename(&src, &dst)
        && e.kind() != io::ErrorKind::NotFound
    {
        return Err(format!(
            "failed to move unreadable {} to {}: {e}",
            src.display(),
            dst.display()
        ));
    }
    eprintln!(
        "rouge-power: moved unreadable {STATE_FILE} to {STATE_UNREADABLE_FILE} ({reason}); starting with defaults"
    );
    Ok(())
}

#[derive(Debug)]
pub enum CommitError {
    NotSaved(String),
    Unsure(String),
}

impl std::fmt::Display for CommitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommitError::NotSaved(e) => write!(f, "state not saved: {e}"),
            CommitError::Unsure(e) => write!(f, "state unsure (restart required): {e}"),
        }
    }
}

impl std::error::Error for CommitError {}

pub type SaveFn = fn(&Path, &str, &[u8], usize) -> Result<(), SaveError>;

pub struct StateStore {
    dir: PathBuf,
    current: PersistedState,
    last_saved: Option<PersistedState>,
    read_only_memory_mode: bool,
    broken: Option<String>,
    save_fn: SaveFn,
}

impl StateStore {
    pub fn load_or_init(dir: PathBuf, default_state: PersistedState) -> Result<Self, String> {
        default_state.validate()?;
        let dir_writable = match ensure_state_dir(&dir) {
            Ok(w) => w,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
                ) =>
            {
                eprintln!(
                    "rouge-power: cannot access state dir {} ({e}); running in memory without saving",
                    dir.display()
                );
                return Ok(Self {
                    dir,
                    current: default_state,
                    last_saved: None,
                    read_only_memory_mode: true,
                    broken: None,
                    save_fn: state::save,
                });
            }
            Err(e) => return Err(format!("state dir {}: {e}", dir.display())),
        };

        let (current, last_saved, mut read_only_memory_mode) =
            match state::load(&dir, STATE_FILE, STATE_MAX) {
                Ok(None) => (default_state, None, !dir_writable),
                Ok(Some(bytes)) => match parse_state(&bytes) {
                    Ok(parsed) => (parsed, Some(parsed), !dir_writable),
                    Err(reason) => match try_quarantine_unreadable_state(&dir, &reason) {
                        Ok(()) => (default_state, None, !dir_writable),
                        Err(rename_err) => {
                            eprintln!(
                                "rouge-power: {rename_err}; leaving {STATE_FILE} untouched and running in memory without saving"
                            );
                            (default_state, None, true)
                        }
                    },
                },
                Err(e) if is_content_or_type_error(&dir, &e) => {
                    match try_quarantine_unreadable_state(&dir, &e.to_string()) {
                        Ok(()) => (default_state, None, !dir_writable),
                        Err(rename_err) => {
                            eprintln!(
                                "rouge-power: {rename_err}; leaving {STATE_FILE} untouched and running in memory without saving"
                            );
                            (default_state, None, true)
                        }
                    }
                }
                Err(e) => {
                    eprintln!(
                        "rouge-power: cannot read {STATE_FILE} ({e}); leaving it untouched and running in memory without saving"
                    );
                    (default_state, None, true)
                }
            };

        if !dir_writable && !read_only_memory_mode {
            eprintln!(
                "rouge-power: state dir {} is read-only; running in memory without saving",
                dir.display()
            );
            read_only_memory_mode = true;
        }

        Ok(Self {
            dir,
            current,
            last_saved,
            read_only_memory_mode,
            broken: None,
            save_fn: state::save,
        })
    }

    pub fn with_save_fn(dir: PathBuf, initial: PersistedState, save_fn: SaveFn) -> Self {
        Self {
            dir,
            current: initial,
            last_saved: Some(initial),
            read_only_memory_mode: false,
            broken: None,
            save_fn,
        }
    }

    pub fn with_save_fn_unsaved(dir: PathBuf, initial: PersistedState, save_fn: SaveFn) -> Self {
        Self {
            dir,
            current: initial,
            last_saved: None,
            read_only_memory_mode: false,
            broken: None,
            save_fn,
        }
    }

    pub fn current(&self) -> PersistedState {
        self.current
    }

    pub fn last_saved(&self) -> Option<PersistedState> {
        self.last_saved
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only_memory_mode
    }

    pub fn is_broken(&self) -> bool {
        self.broken.is_some()
    }

    pub fn into_saver(self) -> StateSaver {
        self.into_saver_with_debounce(SAVE_DEBOUNCE)
    }

    pub fn into_saver_with_debounce(self, debounce: Duration) -> StateSaver {
        StateSaver::spawn(self, debounce)
    }

    /// Synchronous commit used by unit tests (no-op in `read_only_memory_mode`).
    pub fn commit(&mut self, next: PersistedState) -> Result<(), CommitError> {
        if let Some(ref why) = self.broken {
            return Err(CommitError::Unsure(why.clone()));
        }
        if self.read_only_memory_mode {
            self.current = next;
            return Ok(());
        }
        if self.last_saved == Some(next) {
            self.current = next;
            return Ok(());
        }
        let bytes = format_state(&next).map_err(CommitError::NotSaved)?;
        match (self.save_fn)(&self.dir, STATE_FILE, &bytes, STATE_MAX) {
            Ok(()) => {
                self.current = next;
                self.last_saved = Some(next);
                Ok(())
            }
            Err(SaveError::NotSaved(e)) => Err(CommitError::NotSaved(e.to_string())),
            Err(e @ SaveError::Unsure(_)) => {
                let msg = e.to_string();
                self.broken = Some(msg.clone());
                Err(CommitError::Unsure(msg))
            }
        }
    }
}

enum SaverJob {
    Save {
        seq: u64,
        target: PersistedState,
        bytes: Vec<u8>,
    },
    Flush {
        bytes: Vec<u8>,
        reply: oneshot::Sender<Result<(), SaveError>>,
    },
    Stop,
}

/// Raw result sent from the dedicated saver `std::thread` back to Tokio.
pub struct RawSaveDone {
    saved_seq: u64,
    saved_target: PersistedState,
    result: Result<(), SaveError>,
}

/// Outcome of processing one completed background save.
pub enum SaveFinish {
    Ok,
    NotSaved,
    /// Store is permanently broken; caller must await every flush ack (bounded)
    /// and exit non-zero so the service restarts cleanly from disk.
    Unsure(Vec<oneshot::Receiver<()>>),
}

/// Unified single-slot non-blocking saver backed by ONE plain `std::thread`.
///
/// Tracks only the newest desired `PersistedState` (monotonic `desired_seq`)
/// and a single `due` deadline:
/// - Preference changes apply in memory immediately and make saving due NOW,
///   storing `(target_seq, reply_tx)` waiters answered when `saved_seq >= target_seq`.
/// - Brightness changes make saving due after `SAVE_DEBOUNCE` (1 s), unless
///   already due sooner.
pub struct StateSaver {
    job_tx: std_mpsc::Sender<SaverJob>,
    done_rx: mpsc::UnboundedReceiver<RawSaveDone>,
    debounce: Duration,
    last_saved: Option<PersistedState>,
    desired: PersistedState,
    desired_seq: u64,
    due: Option<Instant>,
    in_flight: bool,
    waiters: Vec<(u64, oneshot::Sender<VarlinkReply>)>,
    read_only_memory_mode: bool,
    broken: Option<String>,
}

impl StateSaver {
    fn spawn(store: StateStore, debounce: Duration) -> Self {
        let (job_tx, job_rx) = std_mpsc::channel::<SaverJob>();
        let (done_tx, done_rx) = mpsc::unbounded_channel::<RawSaveDone>();
        let dir = store.dir;
        let save_fn = store.save_fn;

        let _ = std::thread::Builder::new()
            .name("rouge-power-saver".into())
            .spawn(move || {
                while let Ok(job) = job_rx.recv() {
                    match job {
                        SaverJob::Save { seq, target, bytes } => {
                            let result = save_fn(&dir, STATE_FILE, &bytes, STATE_MAX);
                            let _ = done_tx.send(RawSaveDone {
                                saved_seq: seq,
                                saved_target: target,
                                result,
                            });
                        }
                        SaverJob::Flush { bytes, reply } => {
                            let result = save_fn(&dir, STATE_FILE, &bytes, STATE_MAX);
                            let _ = reply.send(result);
                        }
                        SaverJob::Stop => break,
                    }
                }
            });

        Self {
            job_tx,
            done_rx,
            debounce,
            last_saved: store.last_saved,
            desired: store.current,
            desired_seq: 0,
            due: None,
            in_flight: false,
            waiters: Vec::new(),
            read_only_memory_mode: store.read_only_memory_mode,
            broken: store.broken,
        }
    }

    pub fn last_saved(&self) -> Option<PersistedState> {
        self.last_saved
    }

    pub fn desired(&self) -> PersistedState {
        self.desired
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only_memory_mode
    }

    pub fn is_broken(&self) -> bool {
        self.broken.is_some()
    }

    pub fn has_in_flight(&self) -> bool {
        self.in_flight
    }

    /// Next wakeup instant when idle and dirty (zero wakeups at rest).
    pub fn debounce_deadline(&self) -> Option<Instant> {
        if !self.in_flight && self.broken.is_none() && !self.read_only_memory_mode {
            self.due
        } else {
            None
        }
    }

    /// Record a brightness change and schedule a save after `SAVE_DEBOUNCE`
    /// unless a save is already due sooner.
    pub fn schedule_brightness(&mut self, next: PersistedState) {
        self.desired = next;
        if self.broken.is_some() || self.read_only_memory_mode {
            self.due = None;
            return;
        }
        if self.last_saved == Some(self.desired) && !self.in_flight && self.waiters.is_empty() {
            self.due = None;
            return;
        }
        self.desired_seq = self.desired_seq.wrapping_add(1).max(1);
        let at = Instant::now() + self.debounce;
        self.due = Some(match self.due {
            Some(existing) => existing.min(at),
            None => at,
        });
    }

    /// Record an already-applied preference change, make saving due NOW, and
    /// register `reply_tx` to be answered once the save completes (or fails).
    ///
    /// Returns `Some(flushed_rx)` ONLY when the store is already broken (`Unsure`).
    pub fn schedule_preferences(
        &mut self,
        next: PersistedState,
        reply_tx: oneshot::Sender<VarlinkReply>,
    ) -> Option<oneshot::Receiver<()>> {
        self.desired = next;
        if self.broken.is_some() {
            let (reply, ack) =
                VarlinkReply::with_flush_ack(error_json(&format!("{INTERFACE}.Failed")));
            let _ = reply_tx.send(reply);
            return Some(ack);
        }
        if self.read_only_memory_mode {
            let _ = reply_tx.send(VarlinkReply::plain(prefs_reply_json(next.preferences())));
            return None;
        }
        if !self.in_flight && self.waiters.is_empty() && self.last_saved == Some(self.desired) {
            self.due = None;
            let _ = reply_tx.send(VarlinkReply::plain(prefs_reply_json(next.preferences())));
            return None;
        }
        self.desired_seq = self.desired_seq.wrapping_add(1).max(1);
        self.waiters.push((self.desired_seq, reply_tx));
        self.due = Some(Instant::now());
        if !self.in_flight {
            self.start_save_if_due();
        }
        None
    }

    /// Launch one background save if idle and due.
    pub fn start_save_if_due(&mut self) {
        if self.in_flight || self.broken.is_some() || self.read_only_memory_mode {
            return;
        }
        self.due = None;
        if self.last_saved == Some(self.desired) {
            self.answer_waiters_up_to(self.desired_seq, Ok(self.desired.preferences()));
            return;
        }
        let target = self.desired;
        let seq = self.desired_seq;
        let bytes = match format_state(&target) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("rouge-power: failed to serialize state.json: {e}");
                self.answer_waiters_up_to(seq, Err(()));
                return;
            }
        };
        if self.job_tx.send(SaverJob::Save { seq, target, bytes }).is_ok() {
            self.in_flight = true;
        } else {
            self.answer_waiters_up_to(seq, Err(()));
        }
    }

    /// Cancel-safe wait for the saver thread to report completion.
    pub async fn wait_raw(&mut self) -> Option<RawSaveDone> {
        self.done_rx.recv().await
    }

    /// Apply a completed save from `wait_raw`, answering due `SetPreferences`
    /// waiters and scheduling any follow-up save if newer changes arrived.
    pub fn finish_raw(&mut self, raw: Option<RawSaveDone>) -> SaveFinish {
        self.in_flight = false;
        let Some(done) = raw else {
            let msg = "saver thread exited unexpectedly".to_string();
            eprintln!("rouge-power: {msg}; exiting cleanly to restart from disk");
            self.broken = Some(msg);
            self.due = None;
            return SaveFinish::Unsure(self.fail_all_waiters_with_ack());
        };

        match done.result {
            Ok(()) => {
                self.last_saved = Some(done.saved_target);
                self.answer_waiters_up_to(done.saved_seq, Ok(done.saved_target.preferences()));
                if self.last_saved == Some(self.desired) {
                    self.due = None;
                    self.answer_waiters_up_to(self.desired_seq, Ok(self.desired.preferences()));
                } else if !self.waiters.is_empty() || self.due.is_some_and(|d| d <= Instant::now())
                {
                    self.start_save_if_due();
                } else if self.due.is_none() {
                    self.due = Some(Instant::now() + self.debounce);
                }
                SaveFinish::Ok
            }
            Err(SaveError::NotSaved(e)) => {
                eprintln!("rouge-power: failed to save state.json: {e}");
                self.answer_waiters_up_to(done.saved_seq, Err(()));
                // Keep any newer waiting edits scheduled (never drop newer debounce or waiters).
                if self.desired_seq > done.saved_seq {
                    if !self.waiters.is_empty() {
                        self.due = Some(Instant::now());
                        self.start_save_if_due();
                    } else if self.due.is_none() {
                        self.due = Some(Instant::now() + self.debounce);
                    }
                }
                SaveFinish::NotSaved
            }
            Err(SaveError::Unsure(e)) => {
                let msg = e.to_string();
                eprintln!(
                    "rouge-power: unsure state.json save ({msg}); exiting cleanly to restart from disk"
                );
                self.broken = Some(msg);
                self.due = None;
                SaveFinish::Unsure(self.fail_all_waiters_with_ack())
            }
        }
    }

    /// Flush any in-flight or dirty pending state on shutdown within `timeout`,
    /// answering all remaining `SetPreferences` waiters before exit.
    pub async fn flush_on_shutdown(
        &mut self,
        latest_desired: PersistedState,
        timeout: Duration,
    ) -> Result<(), CommitError> {
        self.desired = latest_desired;
        if self.read_only_memory_mode {
            self.answer_waiters_up_to(u64::MAX, Ok(latest_desired.preferences()));
            let _ = self.job_tx.send(SaverJob::Stop);
            return Ok(());
        }
        if let Some(why) = self.broken.clone() {
            self.answer_waiters_up_to(u64::MAX, Err(()));
            let _ = self.job_tx.send(SaverJob::Stop);
            return Err(CommitError::Unsure(why));
        }

        let deadline = Instant::now() + timeout;
        if self.in_flight {
            match tokio::time::timeout_at(deadline, self.done_rx.recv()).await {
                Ok(Some(done)) => {
                    self.in_flight = false;
                    match done.result {
                        Ok(()) => {
                            self.last_saved = Some(done.saved_target);
                            self.answer_waiters_up_to(
                                done.saved_seq,
                                Ok(done.saved_target.preferences()),
                            );
                        }
                        Err(SaveError::NotSaved(_)) => {
                            self.answer_waiters_up_to(done.saved_seq, Err(()));
                        }
                        Err(SaveError::Unsure(e)) => {
                            let msg = e.to_string();
                            self.broken = Some(msg.clone());
                            self.answer_waiters_up_to(u64::MAX, Err(()));
                            let _ = self.job_tx.send(SaverJob::Stop);
                            return Err(CommitError::Unsure(msg));
                        }
                    }
                }
                Ok(None) | Err(_) => {
                    self.answer_waiters_up_to(u64::MAX, Err(()));
                    let _ = self.job_tx.send(SaverJob::Stop);
                    return Err(CommitError::NotSaved(
                        "shutdown wait for in-flight save timed out".into(),
                    ));
                }
            }
        }

        self.due = None;
        if self.last_saved == Some(self.desired) {
            self.answer_waiters_up_to(u64::MAX, Ok(self.desired.preferences()));
            let _ = self.job_tx.send(SaverJob::Stop);
            return Ok(());
        }

        let target = self.desired;
        let bytes = match format_state(&target) {
            Ok(b) => b,
            Err(e) => {
                self.answer_waiters_up_to(u64::MAX, Err(()));
                let _ = self.job_tx.send(SaverJob::Stop);
                return Err(CommitError::NotSaved(e));
            }
        };
        let (reply_tx, reply_rx) = oneshot::channel();
        if self
            .job_tx
            .send(SaverJob::Flush {
                bytes,
                reply: reply_tx,
            })
            .is_err()
        {
            self.answer_waiters_up_to(u64::MAX, Err(()));
            return Err(CommitError::NotSaved("saver thread unavailable".into()));
        }
        let res = match tokio::time::timeout_at(deadline, reply_rx).await {
            Ok(Ok(Ok(()))) => {
                self.last_saved = Some(target);
                self.answer_waiters_up_to(u64::MAX, Ok(target.preferences()));
                Ok(())
            }
            Ok(Ok(Err(SaveError::NotSaved(e)))) => {
                self.answer_waiters_up_to(u64::MAX, Err(()));
                Err(CommitError::NotSaved(e.to_string()))
            }
            Ok(Ok(Err(SaveError::Unsure(e)))) => {
                let msg = e.to_string();
                self.broken = Some(msg.clone());
                self.answer_waiters_up_to(u64::MAX, Err(()));
                Err(CommitError::Unsure(msg))
            }
            Ok(Err(_)) | Err(_) => {
                self.answer_waiters_up_to(u64::MAX, Err(()));
                Err(CommitError::NotSaved("shutdown flush timed out".into()))
            }
        };
        let _ = self.job_tx.send(SaverJob::Stop);
        res
    }

    fn answer_waiters_up_to(&mut self, max_seq: u64, outcome: Result<Preferences, ()>) {
        let mut remaining = Vec::new();
        for (seq, tx) in self.waiters.drain(..) {
            if seq <= max_seq {
                let json = match outcome {
                    Ok(prefs) => prefs_reply_json(prefs),
                    Err(()) => error_json(&format!("{INTERFACE}.Failed")),
                };
                let _ = tx.send(VarlinkReply::plain(json));
            } else {
                remaining.push((seq, tx));
            }
        }
        self.waiters = remaining;
    }

    fn fail_all_waiters_with_ack(&mut self) -> Vec<oneshot::Receiver<()>> {
        let mut acks = Vec::with_capacity(self.waiters.len());
        for (_, tx) in self.waiters.drain(..) {
            let (reply, ack) =
                VarlinkReply::with_flush_ack(error_json(&format!("{INTERFACE}.Failed")));
            if tx.send(reply).is_ok() {
                acks.push(ack);
            }
        }
        acks
    }
}
