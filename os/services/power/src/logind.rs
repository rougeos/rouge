// SPDX-License-Identifier: MIT
//! System-bus `org.freedesktop.login1` writer task and session/lid watcher.
//!
//! - Runs as a dedicated async task beside the main loop so the main loop
//!   NEVER blocks on D-Bus calls.
//! - Receives desired hardware targets (`display`, `keyboard`) via a `watch`
//!   slot (coalescing rapid key/fade updates) and reports outcomes
//!   (`WriteReport::Written`, `EnteredInactive`, `Failed`) back over `mpsc`.
//! - Survives `org.freedesktop.login1` absence at startup and restarts: watches
//!   `NameOwnerChanged`, re-resolves the session, re-reads `Active` and
//!   `LidClosed`, and emits `LogindEvent::Reconnected { active, lid_closed }`.
//!   If the system bus itself is absent, ends cleanly with zero busy-spin.
//! - Narrow inactive-session classification: ONLY exact `"Session is not in
//!   foreground"` counts as inactive by error text; every other `AccessDenied`
//!   re-reads `Session.Active` from logind.

use std::collections::HashMap;
use std::future::Future;
use std::time::Duration;

use futures_lite::StreamExt;
use tokio::sync::{mpsc, watch};
use zbus::message::Type as MessageType;
use zbus::names::OwnedUniqueName;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream};

use crate::engine::{BrightnessWrite, Target};
use crate::sensor::{OwnerChange, apply_owner_change};

const LOGIND_SERVICE: &str = "org.freedesktop.login1";
const LOGIND_MANAGER_PATH: &str = "/org/freedesktop/login1";
const LOGIND_MANAGER_IFACE: &str = "org.freedesktop.login1.Manager";
const LOGIND_SESSION_IFACE: &str = "org.freedesktop.login1.Session";
const DBUS_SERVICE: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";
const DBUS_IFACE: &str = "org.freedesktop.DBus";
const DBUS_PROPS_IFACE: &str = "org.freedesktop.DBus.Properties";

const CALL_TIMEOUT: Duration = Duration::from_secs(3);

/// Newest desired write for one hardware light, stored in a `watch` slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesiredWrite {
    pub subsystem: &'static str,
    pub device_name: String,
    pub raw_brightness: u32,
    /// Monotonic sequence number bumped on each new write request so a
    /// previously failed raw value retries on the next event (zero retry timer).
    pub seq: u64,
}

/// Coalescing `watch` slot payload carrying the newest desired hardware target
/// for each light.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DesiredHardwareTargets {
    pub display: Option<DesiredWrite>,
    pub keyboard: Option<DesiredWrite>,
}

impl DesiredHardwareTargets {
    pub fn update_from_write(&mut self, write: &BrightnessWrite, seq: u64) {
        let entry = DesiredWrite {
            subsystem: write.subsystem,
            device_name: write.device_name.clone(),
            raw_brightness: write.raw_brightness,
            seq,
        };
        match write.target() {
            Target::Display => self.display = Some(entry),
            Target::Keyboard => self.keyboard = Some(entry),
        }
    }
}

/// Outcome of one hardware write attempt reported back to the main loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteReport {
    Written { target: Target, raw: u32 },
    EnteredInactive,
    Failed { target: Target, message: String },
}

/// Ordered stream of events from the `org.freedesktop.login1` writer task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogindEvent {
    SessionActive(bool),
    LidClosed(bool),
    Reconnected { active: bool, lid_closed: bool },
    Write(WriteReport),
    /// An established system D-Bus connection unexpectedly closed.
    BusDisconnected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrightnessError {
    SessionInactive(String),
    Other(String),
}

impl std::fmt::Display for BrightnessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BrightnessError::SessionInactive(m) => write!(f, "session inactive: {m}"),
            BrightnessError::Other(m) => write!(f, "logind SetBrightness error: {m}"),
        }
    }
}

/// Returns `true` when `sender` matches the tracked unique bus owner.
pub fn sender_matches_owner(sender: Option<&str>, owner: Option<&OwnedUniqueName>) -> bool {
    match (sender, owner) {
        (Some(s), Some(o)) => s == o.as_str(),
        _ => false,
    }
}

/// Returns `true` ONLY when `err` carries logind's exact foreground refusal
/// substring `"Session is not in foreground"`. Every other `AccessDenied`
/// re-reads `Session.Active` from logind to decide whether the session is
/// inactive or whether it is an ordinary write failure.
pub fn is_inactive_session_error(err: &zbus::Error) -> bool {
    match err {
        zbus::Error::MethodError(_name, Some(text), _) => {
            text.contains("Session is not in foreground")
        }
        _ => false,
    }
}

/// Returns `true` when `err` is `org.freedesktop.DBus.Error.AccessDenied`.
pub fn is_access_denied_error(err: &zbus::Error) -> bool {
    matches!(
        err,
        zbus::Error::MethodError(name, _, _)
            if name.as_str() == "org.freedesktop.DBus.Error.AccessDenied"
    )
}

/// Classify a `Session.SetBrightness` D-Bus error into `SessionInactive` vs
/// `Other`, using an optional `Session.Active` re-read when `AccessDenied`
/// lacks `"Session is not in foreground"`.
pub fn classify_set_brightness_error(
    err: &zbus::Error,
    session_active: Option<bool>,
) -> BrightnessError {
    if is_inactive_session_error(err) {
        return BrightnessError::SessionInactive(err.to_string());
    }
    if is_access_denied_error(err) && session_active == Some(false) {
        return BrightnessError::SessionInactive(err.to_string());
    }
    BrightnessError::Other(err.to_string())
}

/// Testable abstraction over `org.freedesktop.login1.Session.SetBrightness`.
pub trait BrightnessSink {
    fn set_brightness<'a>(
        &'a mut self,
        subsystem: &'a str,
        name: &'a str,
        raw: u32,
    ) -> impl Future<Output = Result<(), BrightnessError>> + 'a;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteOutcome {
    Written,
    SkippedInactive,
    EnteredInactive,
    Failed(String),
}

/// State-aware wrapper around `BrightnessSink` that guarantees zero writes
/// while inactive, zero retries on racing inactive errors, and at most one
/// log line per inactive transition.
pub struct LogindWriter<S: BrightnessSink> {
    sink: S,
    active: bool,
    inactive_logged: bool,
    log_lines: u64,
}

impl<S: BrightnessSink> LogindWriter<S> {
    pub fn new(sink: S, initial_active: bool) -> Self {
        Self {
            sink,
            active: initial_active,
            inactive_logged: false,
            log_lines: 0,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn log_lines(&self) -> u64 {
        self.log_lines
    }

    pub fn sink(&self) -> &S {
        &self.sink
    }

    pub fn sink_mut(&mut self) -> &mut S {
        &mut self.sink
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
        if active {
            self.inactive_logged = false;
        }
    }

    pub async fn write(&mut self, w: &BrightnessWrite) -> WriteOutcome {
        if !self.active {
            return WriteOutcome::SkippedInactive;
        }
        match self
            .sink
            .set_brightness(w.subsystem, &w.device_name, w.raw_brightness)
            .await
        {
            Ok(()) => WriteOutcome::Written,
            Err(BrightnessError::SessionInactive(msg)) => {
                self.active = false;
                if !self.inactive_logged {
                    self.inactive_logged = true;
                    self.log_lines += 1;
                    eprintln!(
                        "rouge-power: session is not foreground ({msg}); waiting for Active=true"
                    );
                }
                WriteOutcome::EnteredInactive
            }
            Err(BrightnessError::Other(msg)) => WriteOutcome::Failed(msg),
        }
    }
}

/// Track per-channel applied/attempted state so the writer applies only changed
/// targets, skips redundant writes, and retries a failed raw only when the
/// engine issues a new `seq` on the next event.
#[derive(Default)]
struct ChannelApplyState {
    last_applied_raw: Option<u32>,
    last_attempted_seq: u64,
}

impl ChannelApplyState {
    fn reset_applied(&mut self) {
        self.last_applied_raw = None;
    }

    fn needs_write(&self, desired: &DesiredWrite) -> bool {
        self.last_applied_raw != Some(desired.raw_brightness)
            && self.last_attempted_seq != desired.seq
    }
}

/// Run a generic watch-slot writer loop over any `BrightnessSink` (used in
/// non-blocking integration tests with slow/mock sinks).
pub async fn run_writer_with_sink<S: BrightnessSink>(
    mut writer: LogindWriter<S>,
    mut desired_rx: watch::Receiver<DesiredHardwareTargets>,
    events_tx: mpsc::Sender<LogindEvent>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut disp_state = ChannelApplyState::default();
    let mut kbd_state = ChannelApplyState::default();

    loop {
        // Apply any pending desired targets right away before sleeping.
        let snapshot = desired_rx.borrow_and_update().clone();
        if !apply_snapshot_with_writer(
            &mut writer,
            &snapshot,
            &mut disp_state,
            &mut kbd_state,
            &events_tx,
        )
        .await
        {
            return;
        }
        if desired_rx.has_changed().unwrap_or(false) {
            continue;
        }
        tokio::select! {
            _ = shutdown_rx.changed() => return,
            res = desired_rx.changed() => {
                if res.is_err() {
                    return;
                }
            }
        }
    }
}

async fn apply_snapshot_with_writer<S: BrightnessSink>(
    writer: &mut LogindWriter<S>,
    snapshot: &DesiredHardwareTargets,
    disp_state: &mut ChannelApplyState,
    kbd_state: &mut ChannelApplyState,
    events_tx: &mpsc::Sender<LogindEvent>,
) -> bool {
    let items = [
        (Target::Display, &snapshot.display, disp_state),
        (Target::Keyboard, &snapshot.keyboard, kbd_state),
    ];
    for (target, maybe_w, st) in items {
        let Some(w) = maybe_w else { continue };
        if !writer.is_active() || !st.needs_write(w) {
            continue;
        }
        st.last_attempted_seq = w.seq;
        let bw = BrightnessWrite {
            subsystem: w.subsystem,
            device_name: w.device_name.clone(),
            raw_brightness: w.raw_brightness,
        };
        let report = match writer.write(&bw).await {
            WriteOutcome::Written => {
                st.last_applied_raw = Some(w.raw_brightness);
                WriteReport::Written {
                    target,
                    raw: w.raw_brightness,
                }
            }
            WriteOutcome::SkippedInactive => continue,
            WriteOutcome::EnteredInactive => {
                st.reset_applied();
                if events_tx
                    .send(LogindEvent::Write(WriteReport::EnteredInactive))
                    .await
                    .is_err()
                {
                    return false;
                }
                return true;
            }
            WriteOutcome::Failed(message) => WriteReport::Failed { target, message },
        };
        if events_tx.send(LogindEvent::Write(report)).await.is_err() {
            return false;
        }
    }
    true
}

/// Real `zbus` sink calling `org.freedesktop.login1.Session.SetBrightness`.
struct ZbusLogindSink {
    conn: Connection,
    session_path: OwnedObjectPath,
}

impl BrightnessSink for ZbusLogindSink {
    async fn set_brightness<'a>(
        &'a mut self,
        subsystem: &'a str,
        name: &'a str,
        raw: u32,
    ) -> Result<(), BrightnessError> {
        let body = (subsystem, name, raw);
        let fut = self.conn.call_method(
            Some(LOGIND_SERVICE),
            self.session_path.as_str(),
            Some(LOGIND_SESSION_IFACE),
            "SetBrightness",
            &body,
        );
        match tokio::time::timeout(CALL_TIMEOUT, fut).await {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(e)) => {
                let active_check = if !is_inactive_session_error(&e) && is_access_denied_error(&e)
                {
                    read_bool_property(
                        &self.conn,
                        self.session_path.as_str(),
                        LOGIND_SESSION_IFACE,
                        "Active",
                    )
                    .await
                } else {
                    None
                };
                Err(classify_set_brightness_error(&e, active_check))
            }
            Err(_) => Err(BrightnessError::Other("SetBrightness timed out".into())),
        }
    }
}

/// Spawn the background `org.freedesktop.login1` writer + watcher task beside
/// the main loop. Never blocks startup; if the system bus itself is absent,
/// logs once and ends cleanly with zero busy-spin.
pub fn spawn_logind_writer_task(
    desired_rx: watch::Receiver<DesiredHardwareTargets>,
    events_tx: mpsc::Sender<LogindEvent>,
    shutdown_rx: watch::Receiver<bool>,
) {
    tokio::spawn(async move {
        let conn = match tokio::time::timeout(CALL_TIMEOUT, Connection::system()).await {
            Ok(Ok(c)) => c,
            Ok(Err(e)) => {
                eprintln!("rouge-power: system bus unavailable ({e}); logind writer stopped");
                return;
            }
            Err(_) => {
                eprintln!("rouge-power: system bus connect timed out; logind writer stopped");
                return;
            }
        };
        let listen_conn = match tokio::time::timeout(CALL_TIMEOUT, Connection::system()).await {
            Ok(Ok(c)) => c,
            Ok(Err(e)) => {
                eprintln!("rouge-power: system bus listen unavailable ({e}); logind writer stopped");
                return;
            }
            Err(_) => {
                eprintln!(
                    "rouge-power: system bus listen connect timed out; logind writer stopped"
                );
                return;
            }
        };
        if let Err(e) =
            run_logind_writer_with_conns(conn, listen_conn, desired_rx, events_tx, shutdown_rx)
                .await
        {
            eprintln!("rouge-power: logind writer stopped ({e})");
        }
    });
}

struct AttachedSession {
    writer: LogindWriter<ZbusLogindSink>,
    session_stream: MessageStream,
}

/// Run the live `org.freedesktop.login1` writer and watcher over an existing
/// D-Bus `Connection` (also used for live private-bus testing of startup
/// without `login1`, restart recovery, and sender verification).
pub async fn run_logind_writer_with_conn(
    conn: Connection,
    desired_rx: watch::Receiver<DesiredHardwareTargets>,
    events_tx: mpsc::Sender<LogindEvent>,
    shutdown_rx: watch::Receiver<bool>,
) -> Result<(), String> {
    run_logind_writer_with_conns(conn.clone(), conn, desired_rx, events_tx, shutdown_rx).await
}

/// Run the live `org.freedesktop.login1` writer and watcher with method calls
/// on `conn` and signal streams on `listen_conn`.
pub async fn run_logind_writer_with_conns(
    conn: Connection,
    listen_conn: Connection,
    mut desired_rx: watch::Receiver<DesiredHardwareTargets>,
    events_tx: mpsc::Sender<LogindEvent>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(), String> {
    // Subscribe to NameOwnerChanged BEFORE querying GetNameOwner so startup
    // and restart transitions cannot race.
    let owner_rule = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .sender(DBUS_SERVICE)
        .map_err(|e| format!("dbus owner sender rule: {e}"))?
        .interface(DBUS_IFACE)
        .map_err(|e| format!("dbus owner iface rule: {e}"))?
        .member("NameOwnerChanged")
        .map_err(|e| format!("dbus owner member rule: {e}"))?
        .arg(0, LOGIND_SERVICE)
        .map_err(|e| format!("dbus owner arg0 rule: {e}"))?
        .build();
    let manager_rule = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .sender(LOGIND_SERVICE)
        .map_err(|e| format!("manager sender rule: {e}"))?
        .path(LOGIND_MANAGER_PATH)
        .map_err(|e| format!("manager match rule: {e}"))?
        .interface(DBUS_PROPS_IFACE)
        .map_err(|e| format!("manager props iface: {e}"))?
        .member("PropertiesChanged")
        .map_err(|e| format!("manager props member: {e}"))?
        .build();

    let mut owner_stream = tokio::time::timeout(
        CALL_TIMEOUT,
        MessageStream::for_match_rule(owner_rule, &listen_conn, Some(8)),
    )
    .await
    .map_err(|_| "subscribe logind NameOwnerChanged timed out".to_string())?
    .map_err(|e| format!("subscribe logind NameOwnerChanged: {e}"))?;

    let mut manager_stream = tokio::time::timeout(
        CALL_TIMEOUT,
        MessageStream::for_match_rule(manager_rule, &listen_conn, Some(32)),
    )
    .await
    .map_err(|_| "subscribe manager PropertiesChanged timed out".to_string())?
    .map_err(|e| format!("subscribe manager PropertiesChanged: {e}"))?;

    let mut current_owner = query_name_owner(&conn, LOGIND_SERVICE).await;
    let mut attached: Option<AttachedSession> = None;
    let mut disp_state = ChannelApplyState::default();
    let mut kbd_state = ChannelApplyState::default();

    if current_owner.is_some() {
        attached = attach_session(
            &conn,
            &listen_conn,
            &mut desired_rx,
            &events_tx,
            &mut disp_state,
            &mut kbd_state,
        )
        .await;
    } else {
        eprintln!(
            "rouge-power: org.freedesktop.login1 not present at startup; watching NameOwnerChanged"
        );
    }

    loop {
        let is_attached = attached.is_some();
        let mut sess_stream_opt = attached.as_mut().map(|s| &mut s.session_stream);

        enum Wake {
            Shutdown,
            OwnerMsg(Option<zbus::Result<zbus::Message>>),
            ManagerMsg(Option<zbus::Result<zbus::Message>>),
            SessionMsg(Option<zbus::Result<zbus::Message>>),
            DesiredChanged(bool),
        }

        // Handle desired_rx fairly inside select! alongside owner/lid/session
        // signals so rapid slider drags never starve D-Bus events (B4).
        let wake = tokio::select! {
            _ = shutdown_rx.changed() => Wake::Shutdown,
            () = conn.closed() => Wake::OwnerMsg(None),
            msg = owner_stream.next() => Wake::OwnerMsg(msg),
            msg = manager_stream.next() => Wake::ManagerMsg(msg),
            msg = async {
                match sess_stream_opt.as_mut() {
                    Some(s) => s.next().await,
                    None => std::future::pending().await,
                }
            }, if is_attached => Wake::SessionMsg(msg),
            res = desired_rx.changed() => Wake::DesiredChanged(res.is_ok()),
        };

        match wake {
            Wake::Shutdown => return Ok(()),
            Wake::DesiredChanged(false) => return Ok(()),
            Wake::DesiredChanged(true) => {
                if let Some(ref mut sess) = attached {
                    let snapshot = desired_rx.borrow_and_update().clone();
                    if !apply_snapshot_with_writer(
                        &mut sess.writer,
                        &snapshot,
                        &mut disp_state,
                        &mut kbd_state,
                        &events_tx,
                    )
                    .await
                    {
                        return Ok(());
                    }
                } else {
                    // B5: Detached after an earlier attach failure (or timeout):
                    // retry attach once on the next desired-target event (no timer).
                    let _ = desired_rx.borrow_and_update();
                    if current_owner.is_none() {
                        current_owner = query_name_owner(&conn, LOGIND_SERVICE).await;
                    }
                    if current_owner.is_some() {
                        attached = attach_session(
                            &conn,
                            &listen_conn,
                            &mut desired_rx,
                            &events_tx,
                            &mut disp_state,
                            &mut kbd_state,
                        )
                        .await;
                    }
                }
            }
            Wake::OwnerMsg(None | Some(Err(_))) | Wake::ManagerMsg(None | Some(Err(_))) => {
                let _ = events_tx.send(LogindEvent::BusDisconnected).await;
                return Ok(());
            }
            Wake::OwnerMsg(Some(Ok(msg))) => {
                let header = msg.header();
                if header.sender().map(|s| s.as_str()) != Some(DBUS_SERVICE) {
                    continue;
                }
                if let Ok((name, _old, new_owner)) =
                    msg.body().deserialize::<(String, String, String)>()
                    && name == LOGIND_SERVICE
                {
                    match apply_owner_change(&mut current_owner, &new_owner) {
                        OwnerChange::Unchanged => {}
                        OwnerChange::Lost => {
                            attached = None;
                            disp_state.reset_applied();
                            kbd_state.reset_applied();
                        }
                        OwnerChange::Appeared => {
                            attached = attach_session(
                                &conn,
                                &listen_conn,
                                &mut desired_rx,
                                &events_tx,
                                &mut disp_state,
                                &mut kbd_state,
                            )
                            .await;
                        }
                    }
                }
            }
            Wake::ManagerMsg(Some(Ok(msg))) => {
                let header = msg.header();
                let sender = header.sender().map(|s| s.as_str());
                if !sender_matches_owner(sender, current_owner.as_ref()) {
                    continue;
                }
                if let Ok((iface, changed, _)) = msg
                    .body()
                    .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>()
                {
                    for ev in extract_logind_events(&iface, &changed) {
                        if events_tx.send(ev).await.is_err() {
                            return Ok(());
                        }
                    }
                }
            }
            Wake::SessionMsg(None | Some(Err(_))) => {
                attached = None;
            }
            Wake::SessionMsg(Some(Ok(msg))) => {
                let header = msg.header();
                let sender = header.sender().map(|s| s.as_str());
                if !sender_matches_owner(sender, current_owner.as_ref()) {
                    continue;
                }
                if let Ok((iface, changed, _)) = msg
                    .body()
                    .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>()
                {
                    for ev in extract_logind_events(&iface, &changed) {
                        if let LogindEvent::SessionActive(active) = ev
                            && let Some(ref mut sess) = attached
                        {
                            sess.writer.set_active(active);
                            disp_state.reset_applied();
                            kbd_state.reset_applied();
                        }
                        if events_tx.send(ev).await.is_err() {
                            return Ok(());
                        }
                    }
                }
            }
        }
    }
}

async fn attach_session(
    conn: &Connection,
    listen_conn: &Connection,
    desired_rx: &mut watch::Receiver<DesiredHardwareTargets>,
    events_tx: &mpsc::Sender<LogindEvent>,
    disp_state: &mut ChannelApplyState,
    kbd_state: &mut ChannelApplyState,
) -> Option<AttachedSession> {
    let session_path = match discover_session_path(conn).await {
        Ok(p) => p,
        Err(e) => {
            eprintln!("rouge-power: logind session discovery failed ({e}); waiting for owner change");
            return None;
        }
    };
    let session_rule = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .sender(LOGIND_SERVICE)
        .ok()?
        .path(session_path.as_str())
        .ok()?
        .interface(DBUS_PROPS_IFACE)
        .ok()?
        .member("PropertiesChanged")
        .ok()?
        .build();
    let session_stream = match tokio::time::timeout(
        CALL_TIMEOUT,
        MessageStream::for_match_rule(session_rule, listen_conn, Some(32)),
    )
    .await
    {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => {
            eprintln!("rouge-power: failed to subscribe session PropertiesChanged: {e}");
            return None;
        }
        Err(_) => {
            eprintln!("rouge-power: subscribe session PropertiesChanged timed out");
            return None;
        }
    };

    let active = read_bool_property(conn, session_path.as_str(), LOGIND_SESSION_IFACE, "Active")
        .await
        .unwrap_or(true);
    let lid_closed = read_bool_property(
        conn,
        LOGIND_MANAGER_PATH,
        LOGIND_MANAGER_IFACE,
        "LidClosed",
    )
    .await
    .unwrap_or(false);

    disp_state.reset_applied();
    kbd_state.reset_applied();
    // Mark any stale pre-reconnect/pre-lid-close target as seen before
    // Reconnected triggers fresh targets from the engine (B4).
    let _ = desired_rx.borrow_and_update();
    let _ = events_tx
        .send(LogindEvent::Reconnected { active, lid_closed })
        .await;

    let sink = ZbusLogindSink {
        conn: conn.clone(),
        session_path,
    };
    Some(AttachedSession {
        writer: LogindWriter::new(sink, active),
        session_stream,
    })
}

async fn query_name_owner(conn: &Connection, name: &str) -> Option<OwnedUniqueName> {
    let reply = tokio::time::timeout(
        CALL_TIMEOUT,
        conn.call_method(
            Some(DBUS_SERVICE),
            DBUS_PATH,
            Some(DBUS_IFACE),
            "GetNameOwner",
            &(name,),
        ),
    )
    .await
    .ok()?
    .ok()?;
    let owner_str: String = reply.body().deserialize().ok()?;
    OwnedUniqueName::try_from(owner_str).ok()
}

async fn discover_session_path(conn: &Connection) -> Result<OwnedObjectPath, String> {
    if let Ok(id) = std::env::var("XDG_SESSION_ID")
        && !id.is_empty()
        && let Ok(Ok(reply)) = tokio::time::timeout(
            CALL_TIMEOUT,
            conn.call_method(
                Some(LOGIND_SERVICE),
                LOGIND_MANAGER_PATH,
                Some(LOGIND_MANAGER_IFACE),
                "GetSession",
                &(id.as_str(),),
            ),
        )
        .await
        && let Ok(path) = reply.body().deserialize::<OwnedObjectPath>()
    {
        return Ok(path);
    }

    if let Ok(Ok(reply)) = tokio::time::timeout(
        CALL_TIMEOUT,
        conn.call_method(
            Some(LOGIND_SERVICE),
            LOGIND_MANAGER_PATH,
            Some(LOGIND_MANAGER_IFACE),
            "GetSession",
            &("auto",),
        ),
    )
    .await
        && let Ok(path) = reply.body().deserialize::<OwnedObjectPath>()
    {
        return Ok(path);
    }

    let pid = std::process::id();
    let reply = tokio::time::timeout(
        CALL_TIMEOUT,
        conn.call_method(
            Some(LOGIND_SERVICE),
            LOGIND_MANAGER_PATH,
            Some(LOGIND_MANAGER_IFACE),
            "GetSessionByPID",
            &(pid,),
        ),
    )
    .await
    .map_err(|_| "logind GetSessionByPID timed out".to_string())?
    .map_err(|e| format!("logind GetSessionByPID: {e}"))?;
    reply
        .body()
        .deserialize::<OwnedObjectPath>()
        .map_err(|e| format!("deserialize session path: {e}"))
}

async fn read_bool_property(
    conn: &Connection,
    path: &str,
    iface: &str,
    prop: &str,
) -> Option<bool> {
    let reply = tokio::time::timeout(
        CALL_TIMEOUT,
        conn.call_method(
            Some(LOGIND_SERVICE),
            path,
            Some(DBUS_PROPS_IFACE),
            "Get",
            &(iface, prop),
        ),
    )
    .await
    .ok()?
    .ok()?;
    let val: OwnedValue = reply.body().deserialize().ok()?;
    match &*val {
        Value::Bool(b) => Some(*b),
        _ => None,
    }
}

/// Extract `Session.Active` and `Manager.LidClosed` updates from a D-Bus
/// `PropertiesChanged` payload.
pub fn extract_logind_events(
    iface: &str,
    changed: &HashMap<String, OwnedValue>,
) -> Vec<LogindEvent> {
    let mut out = Vec::new();
    if iface == LOGIND_SESSION_IFACE
        && let Some(val) = changed.get("Active")
        && let Value::Bool(active) = &**val
    {
        out.push(LogindEvent::SessionActive(*active));
    }
    if iface == LOGIND_MANAGER_IFACE
        && let Some(val) = changed.get("LidClosed")
        && let Value::Bool(closed) = &**val
    {
        out.push(LogindEvent::LidClosed(*closed));
    }
    out
}
