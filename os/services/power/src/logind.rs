// SPDX-License-Identifier: MIT
//! System-bus `org.freedesktop.login1` client for brightness writes,
//! `Session.Active`, and `Manager.LidClosed`.
//!
//! - Discovers the user's own session (`XDG_SESSION_ID`, `"auto"`, or PID).
//! - Tracks `Session.Active` and `Manager.LidClosed` via `PropertiesChanged`
//!   with strict D-Bus sender verification (`sender='org.freedesktop.login1'`
//!   match rule + `GetNameOwner` + `NameOwnerChanged` unique-name check).
//! - Calls `Session.SetBrightness(subsystem, name, raw)` only while active.
//! - On racing inactive-session refusal (`"not in foreground"` / `"not active"`,
//!   or `AccessDenied` confirmed by `Session.Active == false`), enters
//!   inactive-wait with ZERO retries and ZERO per-call log spam, applying the
//!   target once when `Active` becomes `true`. Other `AccessDenied` errors
//!   (e.g. polkit denial) return `WriteOutcome::Failed` without wedging writes.

use std::collections::HashMap;
use std::future::Future;
use std::time::Duration;

use futures_lite::StreamExt;
use tokio::sync::mpsc;
use zbus::message::Type as MessageType;
use zbus::names::OwnedUniqueName;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream};

use crate::engine::BrightnessWrite;

const LOGIND_SERVICE: &str = "org.freedesktop.login1";
const LOGIND_MANAGER_PATH: &str = "/org/freedesktop/login1";
const LOGIND_MANAGER_IFACE: &str = "org.freedesktop.login1.Manager";
const LOGIND_SESSION_IFACE: &str = "org.freedesktop.login1.Session";
const DBUS_SERVICE: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";
const DBUS_IFACE: &str = "org.freedesktop.DBus";
const DBUS_PROPS_IFACE: &str = "org.freedesktop.DBus.Properties";

const CALL_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogindEvent {
    SessionActive(bool),
    LidClosed(bool),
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

/// Returns `true` when `err` explicitly carries logind's foreground/inactive
/// session refusal text (case-insensitive). Does NOT blindly treat every
/// `AccessDenied` (such as polkit denial) as an inactive session.
pub fn is_inactive_session_error(err: &zbus::Error) -> bool {
    match err {
        zbus::Error::MethodError(_name, Some(text), _) => {
            let lower = text.to_ascii_lowercase();
            lower.contains("not in foreground")
                || lower.contains("session is not active")
                || lower.contains("not active")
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
/// lacks foreground refusal text.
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

/// Real `zbus` sink calling `org.freedesktop.login1.Session.SetBrightness`.
pub struct ZbusLogindSink {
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
                let active_check = if !is_inactive_session_error(&e) && is_access_denied_error(&e) {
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

/// Null sink used when `org.freedesktop.login1` is unavailable (degraded mode).
pub struct NoopSink;

impl BrightnessSink for NoopSink {
    async fn set_brightness<'a>(
        &'a mut self,
        _subsystem: &'a str,
        _name: &'a str,
        _raw: u32,
    ) -> Result<(), BrightnessError> {
        Ok(())
    }
}

/// Runtime sink that dispatches to either live logind or noop fallback.
pub enum LiveBrightnessSink {
    Logind(ZbusLogindSink),
    Noop(NoopSink),
}

impl BrightnessSink for LiveBrightnessSink {
    async fn set_brightness<'a>(
        &'a mut self,
        subsystem: &'a str,
        name: &'a str,
        raw: u32,
    ) -> Result<(), BrightnessError> {
        match self {
            LiveBrightnessSink::Logind(s) => s.set_brightness(subsystem, name, raw).await,
            LiveBrightnessSink::Noop(s) => s.set_brightness(subsystem, name, raw).await,
        }
    }
}

pub struct LogindInit {
    pub sink: LiveBrightnessSink,
    pub initial_active: bool,
    pub initial_lid_closed: bool,
    pub events_rx: mpsc::Receiver<LogindEvent>,
}

/// Connect to `org.freedesktop.login1` on the system bus, discover the user's
/// session, subscribe to sender-verified `Session.Active` and
/// `Manager.LidClosed`, and read their initial values.
pub async fn connect_logind() -> Result<LogindInit, String> {
    let conn = tokio::time::timeout(CALL_TIMEOUT, Connection::system())
        .await
        .map_err(|_| "system bus connect timed out".to_string())?
        .map_err(|e| format!("system bus connect: {e}"))?;
    connect_logind_with_conn(conn).await
}

/// Connect to `org.freedesktop.login1` over an already-established D-Bus
/// `Connection` (also used for live private-bus testing).
pub async fn connect_logind_with_conn(conn: Connection) -> Result<LogindInit, String> {
    let session_path = discover_session_path(&conn).await?;

    // Subscribe to NameOwnerChanged BEFORE querying GetNameOwner so owner
    // changes cannot race with startup.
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

    // Subscribe BEFORE reading initial values so no edge transition is missed.
    // Include sender='org.freedesktop.login1' in match rules AND check
    // msg.header().sender() against the tracked unique owner on every signal.
    let session_rule = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .sender(LOGIND_SERVICE)
        .map_err(|e| format!("session sender rule: {e}"))?
        .path(session_path.as_str())
        .map_err(|e| format!("session match rule: {e}"))?
        .interface(DBUS_PROPS_IFACE)
        .map_err(|e| format!("session props iface: {e}"))?
        .member("PropertiesChanged")
        .map_err(|e| format!("session props member: {e}"))?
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

    let owner_stream = tokio::time::timeout(
        CALL_TIMEOUT,
        MessageStream::for_match_rule(owner_rule, &conn, Some(8)),
    )
    .await
    .map_err(|_| "subscribe logind NameOwnerChanged timed out".to_string())?
    .map_err(|e| format!("subscribe logind NameOwnerChanged: {e}"))?;

    let session_stream = tokio::time::timeout(
        CALL_TIMEOUT,
        MessageStream::for_match_rule(session_rule, &conn, Some(32)),
    )
    .await
    .map_err(|_| "subscribe session PropertiesChanged timed out".to_string())?
    .map_err(|e| format!("subscribe session PropertiesChanged: {e}"))?;

    let manager_stream = tokio::time::timeout(
        CALL_TIMEOUT,
        MessageStream::for_match_rule(manager_rule, &conn, Some(32)),
    )
    .await
    .map_err(|_| "subscribe manager PropertiesChanged timed out".to_string())?
    .map_err(|e| format!("subscribe manager PropertiesChanged: {e}"))?;

    let mut current_owner = query_name_owner(&conn, LOGIND_SERVICE).await;

    let initial_active = read_bool_property(
        &conn,
        session_path.as_str(),
        LOGIND_SESSION_IFACE,
        "Active",
    )
    .await
    .unwrap_or(true);

    // Missing `LidClosed` is treated cleanly as `false`, never an error.
    let initial_lid_closed = read_bool_property(
        &conn,
        LOGIND_MANAGER_PATH,
        LOGIND_MANAGER_IFACE,
        "LidClosed",
    )
    .await
    .unwrap_or(false);

    let (tx, rx) = mpsc::channel(32);
    let mut combined = owner_stream.or(session_stream).or(manager_stream);
    tokio::spawn(async move {
        while let Some(msg) = combined.next().await {
            let Ok(msg) = msg else { continue };
            let header = msg.header();
            let member = header.member().map(|m| m.as_str());
            let sender = header.sender().map(|s| s.as_str());

            if member == Some("NameOwnerChanged") {
                if sender != Some(DBUS_SERVICE) {
                    continue;
                }
                if let Ok((name, _old, new_owner)) =
                    msg.body().deserialize::<(String, String, String)>()
                    && name == LOGIND_SERVICE
                {
                    current_owner = if new_owner.is_empty() {
                        None
                    } else {
                        OwnedUniqueName::try_from(new_owner).ok()
                    };
                }
                continue;
            }

            if member != Some("PropertiesChanged") {
                continue;
            }
            if !sender_matches_owner(sender, current_owner.as_ref()) {
                continue;
            }
            let Ok((iface, changed, _invalidated)) = msg
                .body()
                .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>()
            else {
                continue;
            };
            for ev in extract_logind_events(&iface, &changed) {
                if tx.send(ev).await.is_err() {
                    return;
                }
            }
        }
    });

    Ok(LogindInit {
        sink: LiveBrightnessSink::Logind(ZbusLogindSink { conn, session_path }),
        initial_active,
        initial_lid_closed,
        events_rx: rx,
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
