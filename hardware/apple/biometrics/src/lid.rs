// SPDX-License-Identifier: GPL-3.0-only
//! Fail-closed laptop lid state watcher over the system D-Bus
//! (`org.freedesktop.login1.Manager.LidClosed`).
//!
//! Adapted directly from `os/services/power/src/logind.rs` and
//! `os/services/power/src/sensor.rs`:
//! - Connects to `/run/dbus/system_bus_socket` on a single `tokio`
//!   `current_thread` runtime (one OS thread, zero `async-io` threads,
//!   zero busy-spin).
//! - Subscribes to `NameOwnerChanged` (`org.freedesktop.login1`) and
//!   `PropertiesChanged` (`/org/freedesktop/login1`) BEFORE querying
//!   `GetNameOwner` so startup and restart transitions cannot race.
//! - Verifies every `PropertiesChanged` signal's `sender` against the tracked
//!   unique bus owner (rejecting broadcast and unicast spoofs from any other
//!   peer) and verifies `NameOwnerChanged` comes from `org.freedesktop.DBus`.
//! - Fails closed (`LidState::Unknown`) at startup before the first
//!   authoritative read, when `org.freedesktop.login1` is absent or restarts,
//!   when the system bus is unavailable or disconnects, or on any malformed or
//!   timed-out property reply. `Verify` and `Enroll` are refused whenever the
//!   lid is closed or its state is unknown.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc as std_mpsc;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use futures_lite::StreamExt;
use tokio::sync::{mpsc, watch};
use zbus::message::Type as MessageType;
use zbus::names::OwnedUniqueName;
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, MessageStream};

/// System D-Bus socket path (reachable under `ReadOnlyPaths=/run` +
/// `RestrictAddressFamilies=AF_UNIX`).
pub const SYSTEM_BUS_SOCKET: &str = "/run/dbus/system_bus_socket";

const LOGIND_SERVICE: &str = "org.freedesktop.login1";
const LOGIND_MANAGER_PATH: &str = "/org/freedesktop/login1";
const LOGIND_MANAGER_IFACE: &str = "org.freedesktop.login1.Manager";
const DBUS_SERVICE: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";
const DBUS_IFACE: &str = "org.freedesktop.DBus";
const DBUS_PROPS_IFACE: &str = "org.freedesktop.DBus.Properties";

const OWNER_MATCH_RULE: &str = "type='signal',sender='org.freedesktop.DBus',\
interface='org.freedesktop.DBus',member='NameOwnerChanged',arg0='org.freedesktop.login1'";
const PROPS_MATCH_RULE: &str = "type='signal',sender='org.freedesktop.login1',\
path='/org/freedesktop/login1',interface='org.freedesktop.DBus.Properties',\
member='PropertiesChanged'";

/// Upper bound on any single D-Bus connect, subscribe, or property call.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(3);

/// Fail-closed laptop lid state reported by `org.freedesktop.login1.Manager.LidClosed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LidState {
    /// `LidClosed` was authoritatively read as `false`.
    Open,
    /// `LidClosed` was authoritatively read as `true`.
    Closed,
    /// State is unknown (startup, `logind` absent/restarting, bus unavailable or
    /// disconnected, or property read failed). Always fails closed.
    Unknown,
}

impl LidState {
    /// Returns `true` only when `LidClosed` is authoritatively `false`.
    pub fn is_open(self) -> bool {
        matches!(self, LidState::Open)
    }

    /// Maps an authoritative `LidClosed` boolean into `LidState`.
    pub fn from_lid_closed(closed: bool) -> Self {
        if closed {
            LidState::Closed
        } else {
            LidState::Open
        }
    }

    /// Short log-safe name for state transitions and refusals.
    pub fn as_str(self) -> &'static str {
        match self {
            LidState::Open => "open",
            LidState::Closed => "closed",
            LidState::Unknown => "unknown",
        }
    }
}

/// Result of applying a `NameOwnerChanged` update to a tracked unique owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerChange {
    Unchanged,
    Lost,
    Appeared,
}

/// Update `tracked` with `new_owner` from `NameOwnerChanged`.
///
/// A duplicate notice for the already-known owner returns `OwnerChange::Unchanged`.
/// Empty or malformed unique names fail closed by clearing `tracked`.
pub fn apply_owner_change(tracked: &mut Option<OwnedUniqueName>, new_owner: &str) -> OwnerChange {
    if new_owner.is_empty() {
        if tracked.take().is_some() {
            OwnerChange::Lost
        } else {
            OwnerChange::Unchanged
        }
    } else {
        let Some(parsed) = OwnedUniqueName::try_from(new_owner.to_string()).ok() else {
            return if tracked.take().is_some() {
                OwnerChange::Lost
            } else {
                OwnerChange::Unchanged
            };
        };
        if tracked.as_ref() == Some(&parsed) {
            OwnerChange::Unchanged
        } else {
            *tracked = Some(parsed);
            OwnerChange::Appeared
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

/// Result of extracting `org.freedesktop.login1.Manager.LidClosed` from a
/// `PropertiesChanged` signal payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LidPropertyUpdate {
    /// `LidClosed` carried an explicit boolean value.
    Value(bool),
    /// `LidClosed` was invalidated or carried a non-boolean type; fail closed
    /// and re-read from the current owner.
    Invalidated,
    /// Signal was for another interface or unrelated properties.
    Unrelated,
}

/// Extract a `Manager.LidClosed` update from a D-Bus `PropertiesChanged` body.
pub fn extract_lid_update(
    iface: &str,
    changed: &HashMap<String, OwnedValue>,
    invalidated: &[String],
) -> LidPropertyUpdate {
    if iface != LOGIND_MANAGER_IFACE {
        return LidPropertyUpdate::Unrelated;
    }
    if let Some(val) = changed.get("LidClosed") {
        return match &**val {
            Value::Bool(closed) => LidPropertyUpdate::Value(*closed),
            _ => LidPropertyUpdate::Invalidated,
        };
    }
    if invalidated.iter().any(|k| k == "LidClosed") {
        return LidPropertyUpdate::Invalidated;
    }
    LidPropertyUpdate::Unrelated
}

/// Synchronous callback used right before reporting a `Verify` match to
/// re-verify `LidClosed` live against `org.freedesktop.login1`.
pub type LidRefresher = Arc<dyn Fn() -> LidState + Send + Sync>;

/// Running handle for the dedicated `lid-watch` OS thread.
pub struct LidWatcherHandle {
    shutdown_tx: watch::Sender<bool>,
    refresh_tx: mpsc::Sender<std_mpsc::SyncSender<LidState>>,
    initial_rx: std::sync::Mutex<Option<std_mpsc::Receiver<LidState>>>,
    thread: std::sync::Mutex<Option<JoinHandle<()>>>,
}

impl LidWatcherHandle {
    /// Builds a synchronous fail-closed refresher closure bound to this watcher.
    pub fn refresher(&self) -> LidRefresher {
        let tx = self.refresh_tx.clone();
        Arc::new(move || {
            let (reply_tx, reply_rx) = std_mpsc::sync_channel(1);
            if tx.try_send(reply_tx).is_err() {
                return LidState::Unknown;
            }
            reply_rx
                .recv_timeout(CALL_TIMEOUT)
                .unwrap_or(LidState::Unknown)
        })
    }

    /// Waits up to `timeout` for the initial `logind` probe to complete so the
    /// first socket-activated request sees the current lid state without racing
    /// startup. Returns `LidState::Unknown` on timeout.
    pub fn wait_initial(&self, timeout: Duration) -> LidState {
        let rx = self
            .initial_rx
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        match rx {
            Some(r) => r.recv_timeout(timeout).unwrap_or(LidState::Unknown),
            None => LidState::Unknown,
        }
    }

    /// Signals the watcher task to exit cleanly.
    pub fn request_shutdown(&self) {
        let _ = self.shutdown_tx.send(true);
    }

    /// Signals shutdown and joins the watcher thread.
    pub fn shutdown_and_join(&self) {
        self.request_shutdown();
        if let Some(handle) = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = handle.join();
        }
    }
}

impl Drop for LidWatcherHandle {
    fn drop(&mut self) {
        self.shutdown_and_join();
    }
}

/// Spawns the dedicated single-threaded `lid-watch` runtime connected to
/// `/run/dbus/system_bus_socket`.
pub fn spawn_system_lid_watcher<F, L>(on_state: F, log: L) -> std::io::Result<LidWatcherHandle>
where
    F: Fn(LidState) + Send + Sync + 'static,
    L: Fn(&str) + Send + Sync + 'static,
{
    spawn_socket_lid_watcher(Path::new(SYSTEM_BUS_SOCKET), on_state, log)
}

/// Spawns the dedicated single-threaded `lid-watch` runtime connected to a
/// Unix-domain D-Bus socket at `socket_path`.
pub fn spawn_socket_lid_watcher<F, L>(
    socket_path: &Path,
    on_state: F,
    log: L,
) -> std::io::Result<LidWatcherHandle>
where
    F: Fn(LidState) + Send + Sync + 'static,
    L: Fn(&str) + Send + Sync + 'static,
{
    let path: PathBuf = socket_path.to_path_buf();
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let (refresh_tx, refresh_rx) = mpsc::channel::<std_mpsc::SyncSender<LidState>>(8);
    let (init_tx, init_rx) = std_mpsc::sync_channel::<LidState>(1);

    let handle = thread::Builder::new()
        .name("lid-watch".into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_io()
                .enable_time()
                .max_blocking_threads(1)
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    log(&format!(
                        "rouge-apple-biometrics: lid watcher runtime failed ({e}); failing closed"
                    ));
                    on_state(LidState::Unknown);
                    let _ = init_tx.send(LidState::Unknown);
                    return;
                }
            };

            rt.block_on(async move {
                // Connect UnixStream directly on tokio so zbus does not spawn a
                // background thread.
                let stream = match tokio::time::timeout(
                    CALL_TIMEOUT,
                    tokio::net::UnixStream::connect(&path),
                )
                .await
                {
                    Ok(Ok(s)) => s,
                    Ok(Err(e)) => {
                        log(&format!(
                            "rouge-apple-biometrics: system bus unavailable ({e}); lid state unknown, refusing Verify/Enroll"
                        ));
                        on_state(LidState::Unknown);
                        let _ = init_tx.send(LidState::Unknown);
                        return;
                    }
                    Err(_) => {
                        log(
                            "rouge-apple-biometrics: system bus connect timed out; lid state unknown, refusing Verify/Enroll",
                        );
                        on_state(LidState::Unknown);
                        let _ = init_tx.send(LidState::Unknown);
                        return;
                    }
                };

                let conn = match tokio::time::timeout(
                    CALL_TIMEOUT,
                    zbus::connection::Builder::unix_stream(stream).build(),
                )
                .await
                {
                    Ok(Ok(c)) => c,
                    Ok(Err(e)) => {
                        log(&format!(
                            "rouge-apple-biometrics: system bus handshake failed ({e}); lid state unknown, refusing Verify/Enroll"
                        ));
                        on_state(LidState::Unknown);
                        let _ = init_tx.send(LidState::Unknown);
                        return;
                    }
                    Err(_) => {
                        log(
                            "rouge-apple-biometrics: system bus handshake timed out; lid state unknown, refusing Verify/Enroll",
                        );
                        on_state(LidState::Unknown);
                        let _ = init_tx.send(LidState::Unknown);
                        return;
                    }
                };

                if let Err(e) = run_lid_watcher_with_conn(
                    conn,
                    on_state,
                    refresh_rx,
                    shutdown_rx,
                    Some(init_tx),
                    &log,
                )
                .await
                {
                    log(&format!(
                        "rouge-apple-biometrics: lid watcher stopped ({e}); lid state unknown"
                    ));
                }
            });
        })?;

    Ok(LidWatcherHandle {
        shutdown_tx,
        refresh_tx,
        initial_rx: std::sync::Mutex::new(Some(init_rx)),
        thread: std::sync::Mutex::new(Some(handle)),
    })
}

/// Runs the fail-closed `org.freedesktop.login1.Manager.LidClosed` watcher over
/// an existing D-Bus `Connection` (used by both production and mock-bus tests).
pub async fn run_lid_watcher_with_conn<F, L>(
    conn: Connection,
    on_state: F,
    mut refresh_rx: mpsc::Receiver<std_mpsc::SyncSender<LidState>>,
    mut shutdown_rx: watch::Receiver<bool>,
    mut initial_done: Option<std_mpsc::SyncSender<LidState>>,
    log: &L,
) -> Result<(), String>
where
    F: Fn(LidState),
    L: Fn(&str),
{
    on_state(LidState::Unknown);

    // Create the ordered message stream and register match rules BEFORE
    // querying GetNameOwner so startup and restart transitions cannot race.
    let mut stream = MessageStream::from(&conn);
    if let Err(e) = add_match(&conn, OWNER_MATCH_RULE).await {
        on_state(LidState::Unknown);
        if let Some(tx) = initial_done.take() {
            let _ = tx.send(LidState::Unknown);
        }
        return Err(format!("subscribe NameOwnerChanged: {e}"));
    }
    if let Err(e) = add_match(&conn, PROPS_MATCH_RULE).await {
        on_state(LidState::Unknown);
        if let Some(tx) = initial_done.take() {
            let _ = tx.send(LidState::Unknown);
        }
        return Err(format!("subscribe PropertiesChanged: {e}"));
    }

    let mut current_owner = query_name_owner(&conn).await;
    let initial_state = if let Some(ref owner) = current_owner {
        read_lid_state_cancellable(&conn, owner, &mut shutdown_rx).await
    } else {
        log(
            "rouge-apple-biometrics: org.freedesktop.login1 not present at startup; watching NameOwnerChanged",
        );
        LidState::Unknown
    };
    on_state(initial_state);
    if let Some(tx) = initial_done.take() {
        let _ = tx.send(initial_state);
    }

    if *shutdown_rx.borrow() {
        return Ok(());
    }

    loop {
        // Biased order:
        // 1. Prompt shutdown
        // 2. Prompt fail-closed on bus disconnect
        // 3. Drain queued NameOwnerChanged / PropertiesChanged signals BEFORE
        //    answering a live refresh request so a queued lid-close or owner-loss
        //    signal always latches first
        // 4. Live Properties.Get re-check before reporting a Verify match
        tokio::select! {
            biased;
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    return Ok(());
                }
            }
            () = conn.closed() => {
                on_state(LidState::Unknown);
                drain_refresh_unknown(&mut refresh_rx);
                return Err("system bus disconnected".to_string());
            }
            maybe_msg = stream.next() => {
                let Some(Ok(msg)) = maybe_msg else {
                    on_state(LidState::Unknown);
                    drain_refresh_unknown(&mut refresh_rx);
                    return Err("system bus stream ended".to_string());
                };
                if msg.message_type() != MessageType::Signal {
                    continue;
                }
                let header = msg.header();
                let sender = header.sender().map(|s| s.as_str());
                let iface = header.interface().map(|i| i.as_str());
                let member = header.member().map(|m| m.as_str());
                let path = header.path().map(|p| p.as_str());

                if sender == Some(DBUS_SERVICE)
                    && iface == Some(DBUS_IFACE)
                    && member == Some("NameOwnerChanged")
                {
                    if let Ok((name, _old, new_owner)) =
                        msg.body().deserialize::<(String, String, String)>()
                    {
                        if name == LOGIND_SERVICE {
                            match apply_owner_change(&mut current_owner, &new_owner) {
                                OwnerChange::Unchanged => {}
                                OwnerChange::Lost => {
                                    on_state(LidState::Unknown);
                                }
                                OwnerChange::Appeared => {
                                    // Fail closed immediately until the new owner's
                                    // LidClosed property has been authoritatively read.
                                    on_state(LidState::Unknown);
                                    if let Some(ref owner) = current_owner {
                                        let st = read_lid_state_cancellable(
                                            &conn,
                                            owner,
                                            &mut shutdown_rx,
                                        )
                                        .await;
                                        if *shutdown_rx.borrow() {
                                            return Ok(());
                                        }
                                        on_state(st);
                                    }
                                }
                            }
                        }
                    }
                    continue;
                }

                if iface == Some(DBUS_PROPS_IFACE)
                    && member == Some("PropertiesChanged")
                    && path == Some(LOGIND_MANAGER_PATH)
                {
                    if !sender_matches_owner(sender, current_owner.as_ref()) {
                        continue;
                    }
                    if let Ok((prop_iface, changed, invalidated)) = msg
                        .body()
                        .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>()
                    {
                        match extract_lid_update(&prop_iface, &changed, &invalidated) {
                            LidPropertyUpdate::Unrelated => {}
                            LidPropertyUpdate::Value(closed) => {
                                on_state(LidState::from_lid_closed(closed));
                            }
                            LidPropertyUpdate::Invalidated => {
                                on_state(LidState::Unknown);
                                if let Some(ref owner) = current_owner {
                                    let st = read_lid_state_cancellable(
                                        &conn,
                                        owner,
                                        &mut shutdown_rx,
                                    )
                                    .await;
                                    if *shutdown_rx.borrow() {
                                        return Ok(());
                                    }
                                    on_state(st);
                                }
                            }
                        }
                    }
                }
            }
            maybe_req = refresh_rx.recv() => {
                let Some(reply_tx) = maybe_req else {
                    continue;
                };
                let fresh = match current_owner.as_ref() {
                    Some(owner) => {
                        read_lid_state_cancellable(&conn, owner, &mut shutdown_rx).await
                    }
                    None => LidState::Unknown,
                };
                if *shutdown_rx.borrow() {
                    let _ = reply_tx.send(LidState::Unknown);
                    return Ok(());
                }
                on_state(fresh);
                let _ = reply_tx.send(fresh);
            }
        }
    }
}

fn drain_refresh_unknown(refresh_rx: &mut mpsc::Receiver<std_mpsc::SyncSender<LidState>>) {
    while let Ok(tx) = refresh_rx.try_recv() {
        let _ = tx.send(LidState::Unknown);
    }
}

async fn add_match(conn: &Connection, rule: &str) -> Result<(), String> {
    tokio::time::timeout(
        CALL_TIMEOUT,
        conn.call_method(
            Some(DBUS_SERVICE),
            DBUS_PATH,
            Some(DBUS_IFACE),
            "AddMatch",
            &(rule,),
        ),
    )
    .await
    .map_err(|_| "AddMatch timed out".to_string())?
    .map_err(|e| e.to_string())?;
    Ok(())
}

async fn query_name_owner(conn: &Connection) -> Option<OwnedUniqueName> {
    let reply = tokio::time::timeout(
        CALL_TIMEOUT,
        conn.call_method(
            Some(DBUS_SERVICE),
            DBUS_PATH,
            Some(DBUS_IFACE),
            "GetNameOwner",
            &(LOGIND_SERVICE,),
        ),
    )
    .await
    .ok()?
    .ok()?;
    let owner_str: String = reply.body().deserialize().ok()?;
    OwnedUniqueName::try_from(owner_str).ok()
}

async fn read_lid_closed(conn: &Connection, owner: &OwnedUniqueName) -> Option<bool> {
    let reply = tokio::time::timeout(
        CALL_TIMEOUT,
        conn.call_method(
            Some(owner.as_str()),
            LOGIND_MANAGER_PATH,
            Some(DBUS_PROPS_IFACE),
            "Get",
            &(LOGIND_MANAGER_IFACE, "LidClosed"),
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

async fn read_lid_state_cancellable(
    conn: &Connection,
    owner: &OwnedUniqueName,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> LidState {
    tokio::select! {
        biased;
        _ = shutdown_rx.changed() => LidState::Unknown,
        res = read_lid_closed(conn, owner) => match res {
            Some(closed) => LidState::from_lid_closed(closed),
            None => LidState::Unknown,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn owner_change_and_sender_verification_fail_closed() {
        let mut tracked: Option<OwnedUniqueName> = None;
        assert_eq!(apply_owner_change(&mut tracked, ""), OwnerChange::Unchanged);
        assert_eq!(
            apply_owner_change(&mut tracked, ":1.10"),
            OwnerChange::Appeared
        );
        assert_eq!(
            apply_owner_change(&mut tracked, ":1.10"),
            OwnerChange::Unchanged
        );
        assert!(sender_matches_owner(Some(":1.10"), tracked.as_ref()));
        assert!(!sender_matches_owner(Some(":1.99"), tracked.as_ref()));
        assert!(!sender_matches_owner(None, tracked.as_ref()));

        // Malformed owner string fails closed (clears tracked owner).
        assert_eq!(
            apply_owner_change(&mut tracked, "not-a-unique-name"),
            OwnerChange::Lost
        );
        assert!(tracked.is_none());
        assert!(!sender_matches_owner(Some(":1.10"), tracked.as_ref()));

        // Normal loss & reappearance.
        assert_eq!(
            apply_owner_change(&mut tracked, ":1.11"),
            OwnerChange::Appeared
        );
        assert_eq!(apply_owner_change(&mut tracked, ""), OwnerChange::Lost);
        assert!(tracked.is_none());
    }

    #[test]
    fn extract_lid_update_handles_bool_wrong_type_invalidated_and_unrelated() {
        let mut map = HashMap::new();
        map.insert("LidClosed".to_string(), OwnedValue::from(true));
        assert_eq!(
            extract_lid_update(LOGIND_MANAGER_IFACE, &map, &[]),
            LidPropertyUpdate::Value(true)
        );
        assert_eq!(
            extract_lid_update("org.freedesktop.login1.Session", &map, &[]),
            LidPropertyUpdate::Unrelated
        );

        let mut bad_type = HashMap::new();
        bad_type.insert("LidClosed".to_string(), OwnedValue::from(1u32));
        assert_eq!(
            extract_lid_update(LOGIND_MANAGER_IFACE, &bad_type, &[]),
            LidPropertyUpdate::Invalidated
        );

        let empty = HashMap::new();
        assert_eq!(
            extract_lid_update(LOGIND_MANAGER_IFACE, &empty, &["LidClosed".to_string()]),
            LidPropertyUpdate::Invalidated
        );
        assert_eq!(
            extract_lid_update(LOGIND_MANAGER_IFACE, &empty, &["IdleHint".to_string()]),
            LidPropertyUpdate::Unrelated
        );
    }

    #[derive(Clone, Default)]
    struct MockBusState {
        owner: Option<String>,
        lid_closed: Option<bool>,
    }

    async fn start_p2p_mock_bus(
        initial: MockBusState,
    ) -> (Connection, Connection, Arc<Mutex<MockBusState>>) {
        let (client_sock, server_sock) = tokio::net::UnixStream::pair().unwrap();
        let server_fut = zbus::connection::Builder::unix_stream(server_sock)
            .server(zbus::Guid::generate())
            .unwrap()
            .p2p()
            .build();
        let client_fut = zbus::connection::Builder::unix_stream(client_sock)
            .p2p()
            .build();
        let (server, client) = tokio::join!(server_fut, client_fut);
        let (server, client) = (server.unwrap(), client.unwrap());

        let state = Arc::new(Mutex::new(initial));
        let st_task = Arc::clone(&state);
        let srv_task = server.clone();
        tokio::spawn(async move {
            let mut incoming = MessageStream::from(&srv_task);
            while let Some(Ok(msg)) = incoming.next().await {
                if msg.message_type() != MessageType::MethodCall {
                    continue;
                }
                let header = msg.header();
                let member = header.member().map(|m| m.as_str()).unwrap_or("");
                match member {
                    "AddMatch" => {
                        let _ = srv_task.reply(&header, &()).await;
                    }
                    "GetNameOwner" => {
                        let owner = st_task.lock().unwrap().owner.clone();
                        match owner {
                            Some(o) => {
                                let _ = srv_task.reply(&header, &o).await;
                            }
                            None => {
                                let _ = srv_task
                                    .reply_error(
                                        &header,
                                        "org.freedesktop.DBus.Error.NameHasNoOwner",
                                        &"no owner",
                                    )
                                    .await;
                            }
                        }
                    }
                    "Get" => {
                        let closed = st_task.lock().unwrap().lid_closed;
                        match closed {
                            Some(b) => {
                                let val = Value::Bool(b);
                                let _ = srv_task.reply(&header, &val).await;
                            }
                            None => {
                                let _ = srv_task
                                    .reply_error(
                                        &header,
                                        "org.freedesktop.DBus.Error.Failed",
                                        &"lid state unavailable",
                                    )
                                    .await;
                            }
                        }
                    }
                    _ => {
                        let _ = srv_task
                            .reply_error(
                                &header,
                                "org.freedesktop.DBus.Error.UnknownMethod",
                                &member,
                            )
                            .await;
                    }
                }
            }
        });

        (client, server, state)
    }

    async fn emit_owner_changed(server: &Connection, sender: &str, old: &str, new: &str) {
        let msg = zbus::Message::signal(DBUS_PATH, DBUS_IFACE, "NameOwnerChanged")
            .unwrap()
            .sender(sender)
            .unwrap()
            .build(&(LOGIND_SERVICE, old, new))
            .unwrap();
        server.send(&msg).await.unwrap();
    }

    async fn emit_lid_changed(server: &Connection, sender: &str, closed: bool) {
        let mut map: HashMap<&str, Value<'_>> = HashMap::new();
        map.insert("LidClosed", Value::Bool(closed));
        let empty: Vec<&str> = Vec::new();
        let msg = zbus::Message::signal(LOGIND_MANAGER_PATH, DBUS_PROPS_IFACE, "PropertiesChanged")
            .unwrap()
            .sender(sender)
            .unwrap()
            .build(&(LOGIND_MANAGER_IFACE, map, empty))
            .unwrap();
        server.send(&msg).await.unwrap();
    }

    #[test]
    fn mock_dbus_watcher_covers_unknown_spoof_reconnect_refresh_and_disconnect() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
            // 1. Start with logind absent -> LidState::Unknown (fail-closed).
            let (client, server, bus_state) = start_p2p_mock_bus(MockBusState {
                owner: None,
                lid_closed: None,
            })
            .await;

            let states: Arc<Mutex<Vec<LidState>>> = Arc::new(Mutex::new(Vec::new()));
            let states_cb = Arc::clone(&states);
            let (refresh_tx, refresh_rx) = mpsc::channel(8);
            let (shut_tx, shut_rx) = watch::channel(false);
            let (init_tx, init_rx) = std_mpsc::sync_channel(1);

            let task = tokio::spawn(async move {
                let _ = run_lid_watcher_with_conn(
                    client,
                    move |s| states_cb.lock().unwrap().push(s),
                    refresh_rx,
                    shut_rx,
                    Some(init_tx),
                    &|_| {},
                )
                .await;
            });

            assert_eq!(recv_sync_async(&init_rx).await, LidState::Unknown);

            // 2. Spoofed PropertiesChanged while no owner -> ignored, still Unknown.
            emit_lid_changed(&server, ":1.99", false).await;
            tokio::time::sleep(Duration::from_millis(30)).await;
            assert_eq!(*states.lock().unwrap().last().unwrap(), LidState::Unknown);

            // 3. Spoofed NameOwnerChanged from non-DBus sender -> ignored!
            emit_owner_changed(&server, ":1.99", "", ":1.99").await;
            tokio::time::sleep(Duration::from_millis(30)).await;
            assert_eq!(*states.lock().unwrap().last().unwrap(), LidState::Unknown);

            // 4. Legit logind appears (:1.10) with LidClosed = false -> Open!
            {
                let mut g = bus_state.lock().unwrap();
                g.owner = Some(":1.10".into());
                g.lid_closed = Some(false);
            }
            emit_owner_changed(&server, DBUS_SERVICE, "", ":1.10").await;
            wait_for_state(&states, LidState::Open).await;

            // 5. Spoofed PropertiesChanged from :1.99 (LidClosed=true) -> ignored!
            emit_lid_changed(&server, ":1.99", true).await;
            tokio::time::sleep(Duration::from_millis(30)).await;
            assert_eq!(*states.lock().unwrap().last().unwrap(), LidState::Open);

            // 6. Legit PropertiesChanged from :1.10 (LidClosed=true) -> Closed!
            bus_state.lock().unwrap().lid_closed = Some(true);
            emit_lid_changed(&server, ":1.10", true).await;
            wait_for_state(&states, LidState::Closed).await;

            // 7. Spoofed PropertiesChanged from :1.99 trying to reopen lid -> ignored!
            emit_lid_changed(&server, ":1.99", false).await;
            tokio::time::sleep(Duration::from_millis(30)).await;
            assert_eq!(*states.lock().unwrap().last().unwrap(), LidState::Closed);

            // 8. Legit reopen -> Open, then live refresh catches silent LidClosed=true!
            bus_state.lock().unwrap().lid_closed = Some(false);
            emit_lid_changed(&server, ":1.10", false).await;
            wait_for_state(&states, LidState::Open).await;

            bus_state.lock().unwrap().lid_closed = Some(true);
            let (rtx, rrx) = std_mpsc::sync_channel(1);
            refresh_tx.send(rtx).await.unwrap();
            assert_eq!(recv_sync_async(&rrx).await, LidState::Closed);

            // 8b. PropertiesChanged with LidClosed in invalidated_properties ->
            //     re-reads live from current owner (:1.10 -> LidClosed=false -> Open).
            bus_state.lock().unwrap().lid_closed = Some(false);
            let empty_map: HashMap<&str, Value<'_>> = HashMap::new();
            let inv = vec!["LidClosed"];
            let inv_msg = zbus::Message::signal(
                LOGIND_MANAGER_PATH,
                DBUS_PROPS_IFACE,
                "PropertiesChanged",
            )
            .unwrap()
            .sender(":1.10")
            .unwrap()
            .build(&(LOGIND_MANAGER_IFACE, empty_map, inv))
            .unwrap();
            server.send(&inv_msg).await.unwrap();
            wait_for_state(&states, LidState::Open).await;

            // 9. logind restarts (:1.10 -> "" -> :1.11 with LidClosed=false):
            //    first becomes Unknown, then re-reads Open from :1.11!
            {
                let mut g = bus_state.lock().unwrap();
                g.owner = None;
                g.lid_closed = None;
            }
            emit_owner_changed(&server, DBUS_SERVICE, ":1.10", "").await;
            wait_for_state(&states, LidState::Unknown).await;

            // Old owner :1.10 trying to emit Open after losing ownership -> ignored!
            emit_lid_changed(&server, ":1.10", false).await;
            tokio::time::sleep(Duration::from_millis(30)).await;
            assert_eq!(*states.lock().unwrap().last().unwrap(), LidState::Unknown);

            {
                let mut g = bus_state.lock().unwrap();
                g.owner = Some(":1.11".into());
                g.lid_closed = Some(false);
            }
            emit_owner_changed(&server, DBUS_SERVICE, "", ":1.11").await;
            wait_for_state(&states, LidState::Open).await;

            // 10. System bus disconnects -> fails closed immediately to Unknown!
            let _ = server.close().await;
            wait_for_state(&states, LidState::Unknown).await;
            let _ = shut_tx.send(true);
            let _ = task.await;
        });
    }

    async fn recv_sync_async(rx: &std_mpsc::Receiver<LidState>) -> LidState {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        loop {
            match rx.try_recv() {
                Ok(v) => return v,
                Err(std_mpsc::TryRecvError::Empty) => {
                    assert!(
                        tokio::time::Instant::now() < deadline,
                        "timed out waiting for sync channel value"
                    );
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                Err(std_mpsc::TryRecvError::Disconnected) => {
                    panic!("sync channel disconnected");
                }
            }
        }
    }

    async fn wait_for_state(states: &Arc<Mutex<Vec<LidState>>>, want: LidState) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        loop {
            if states.lock().unwrap().last().copied() == Some(want) {
                return;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "timed out waiting for {want:?}, history={:?}",
                *states.lock().unwrap()
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
}
