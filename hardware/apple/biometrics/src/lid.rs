// SPDX-License-Identifier: GPL-3.0-only
//! Fail-closed laptop lid state watcher over the system D-Bus
//! (`org.freedesktop.login1.Manager.LidClosed`).
//!
//! Adapted directly from `os/services/power/src/logind.rs` and
//! `os/services/power/src/sensor.rs`:
//! - Connects to `/run/dbus/system_bus_socket` on a single `tokio`
//!   `current_thread` runtime (one OS thread, zero `async-io` threads,
//!   zero busy-spin) with bounded exponential-backoff reconnection.
//! - Subscribes to `NameOwnerChanged` (`org.freedesktop.login1`) and
//!   `PropertiesChanged` (`/org/freedesktop/login1`,
//!   `arg0='org.freedesktop.login1.Manager'`) BEFORE querying `GetNameOwner`
//!   so startup and restart transitions cannot race.
//! - Sends `AddMatch`, `GetNameOwner`, and `Properties.Get` directly and
//!   consumes all `MethodReturn`, `Error`, and `Signal` messages from one
//!   ordered `MessageStream` so signals are continuously drained while calls
//!   are in flight and stale buffered `PropertiesChanged(LidClosed=false)`
//!   signals predating a newer `Closed`/`Unknown` read can never overwrite it.
//! - Verifies every `PropertiesChanged` signal's `sender` against the tracked
//!   unique bus owner (rejecting broadcast and unicast spoofs from any other
//!   peer) and verifies `NameOwnerChanged` comes from `org.freedesktop.DBus`
//!   at `/org/freedesktop/DBus`.
//! - Fails closed (`LidState::Unknown`) at startup before the first
//!   authoritative read, when `org.freedesktop.login1` is absent or restarts,
//!   when the system bus is unavailable or disconnects, or on any malformed or
//!   timed-out property reply. `Verify` and `Enroll` are refused whenever the
//!   lid is closed or its state is unknown.

use std::collections::HashMap;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::mpsc as std_mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use futures_lite::future::poll_once;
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
const DBUS_ERR_NAME_HAS_NO_OWNER: &str = "org.freedesktop.DBus.Error.NameHasNoOwner";

const OWNER_MATCH_RULE: &str = "type='signal',sender='org.freedesktop.DBus',\
interface='org.freedesktop.DBus',member='NameOwnerChanged',arg0='org.freedesktop.login1'";
const PROPS_MATCH_RULE: &str = "type='signal',sender='org.freedesktop.login1',\
path='/org/freedesktop/login1',interface='org.freedesktop.DBus.Properties',\
member='PropertiesChanged',arg0='org.freedesktop.login1.Manager'";

/// Upper bound on any single D-Bus connect, subscribe, or property call.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(3);

/// Initial and maximum backoff for system D-Bus reconnection.
const RECONNECT_BACKOFF_INITIAL: Duration = Duration::from_millis(250);
const RECONNECT_BACKOFF_MAX: Duration = Duration::from_secs(5);

/// Initial and maximum backoff for retrying a failed/timed-out `Properties.Get`
/// while `org.freedesktop.login1` has a live owner.
const RETRY_BACKOFF_INITIAL: Duration = Duration::from_millis(250);
const RETRY_BACKOFF_MAX: Duration = Duration::from_secs(5);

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
///
/// `invalidated` is checked BEFORE `changed` so a signal listing `"LidClosed"`
/// in both arrays fails closed as `LidPropertyUpdate::Invalidated`.
pub fn extract_lid_update(
    iface: &str,
    changed: &HashMap<String, OwnedValue>,
    invalidated: &[String],
) -> LidPropertyUpdate {
    if iface != LOGIND_MANAGER_IFACE {
        return LidPropertyUpdate::Unrelated;
    }
    if invalidated.iter().any(|k| k == "LidClosed") {
        return LidPropertyUpdate::Invalidated;
    }
    if let Some(val) = changed.get("LidClosed") {
        return match &**val {
            Value::Bool(closed) => LidPropertyUpdate::Value(*closed),
            _ => LidPropertyUpdate::Invalidated,
        };
    }
    LidPropertyUpdate::Unrelated
}

/// Synchronous callback used right before committing a `Verify` match or
/// `Enroll` completion to re-verify `LidClosed` live against
/// `org.freedesktop.login1`.
pub type LidRefresher = Arc<dyn Fn() -> LidState + Send + Sync>;

struct InitialProbeInner {
    result: Option<LidState>,
    shutdown: bool,
}

struct InitialProbeState {
    inner: Mutex<InitialProbeInner>,
    cv: Condvar,
}

impl InitialProbeState {
    fn new() -> Self {
        Self {
            inner: Mutex::new(InitialProbeInner {
                result: None,
                shutdown: false,
            }),
            cv: Condvar::new(),
        }
    }

    fn complete(&self, state: LidState) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if g.result.is_none() {
            g.result = Some(state);
            self.cv.notify_all();
        }
    }

    fn notify_shutdown(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.shutdown = true;
        self.cv.notify_all();
    }

    fn is_done(&self) -> bool {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.result.is_some() || g.shutdown
    }

    fn wait(&self, timeout: Duration) -> LidState {
        let deadline = Instant::now() + timeout;
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        while g.result.is_none() && !g.shutdown {
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                break;
            }
            let (ng, _) = self
                .cv
                .wait_timeout(g, rem)
                .unwrap_or_else(|e| e.into_inner());
            g = ng;
        }
        g.result.unwrap_or(LidState::Unknown)
    }
}

/// Running handle for the dedicated `lid-watch` OS thread.
pub struct LidWatcherHandle {
    shutdown_tx: watch::Sender<bool>,
    refresh_tx: mpsc::Sender<std_mpsc::SyncSender<LidState>>,
    initial_probe: Arc<InitialProbeState>,
    thread: Mutex<Option<JoinHandle<()>>>,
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

    /// Returns `true` once the initial `logind` probe has completed (or
    /// shutdown was requested).
    pub fn is_initial_done(&self) -> bool {
        self.initial_probe.is_done()
    }

    /// Waits up to `timeout` for the initial `logind` probe to complete (or
    /// returns immediately on shutdown). Returns `LidState::Unknown` on timeout
    /// or shutdown before completion.
    pub fn wait_initial(&self, timeout: Duration) -> LidState {
        self.initial_probe.wait(timeout)
    }

    /// Signals the watcher task to exit cleanly and wakes any waiter on the
    /// initial probe.
    pub fn request_shutdown(&self) {
        self.initial_probe.notify_shutdown();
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
/// Unix-domain D-Bus socket at `socket_path` with bounded exponential-backoff
/// reconnection.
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
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);
    let (refresh_tx, mut refresh_rx) = mpsc::channel::<std_mpsc::SyncSender<LidState>>(8);
    let initial_probe = Arc::new(InitialProbeState::new());
    let init_bg = Arc::clone(&initial_probe);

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
                    init_bg.complete(LidState::Unknown);
                    return;
                }
            };

            rt.block_on(async move {
                let mut backoff = RECONNECT_BACKOFF_INITIAL;
                let mut refresh_closed = false;
                let mut initial_done = Some(init_bg);
                let mut logged_disconnect = false;

                loop {
                    if *shutdown_rx.borrow() {
                        break;
                    }
                    on_state(LidState::Unknown);
                    drain_refresh_unknown(&mut refresh_rx);

                    // Connect UnixStream directly on tokio so zbus does not spawn
                    // a background thread; select on shutdown_rx and drain refresh
                    // requests fail-closed while connecting.
                    let stream = match select_shutdown_timeout_with_refresh(
                        tokio::net::UnixStream::connect(&path),
                        CALL_TIMEOUT,
                        &mut refresh_rx,
                        &mut refresh_closed,
                        &mut shutdown_rx,
                    )
                    .await
                    {
                        StepOutcome::Shutdown => break,
                        StepOutcome::Ready(Ok(s)) => s,
                        StepOutcome::Ready(Err(e)) => {
                            if !logged_disconnect {
                                log(&format!(
                                    "rouge-apple-biometrics: system bus unavailable ({e}); lid state unknown, refusing Verify/Enroll"
                                ));
                                logged_disconnect = true;
                            }
                            if let Some(p) = initial_done.take() {
                                p.complete(LidState::Unknown);
                            }
                            if sleep_backoff_with_refresh(
                                backoff,
                                &mut refresh_rx,
                                &mut refresh_closed,
                                &mut shutdown_rx,
                            )
                            .await
                            {
                                break;
                            }
                            backoff = (backoff * 2).min(RECONNECT_BACKOFF_MAX);
                            continue;
                        }
                        StepOutcome::Timeout => {
                            if !logged_disconnect {
                                log(
                                    "rouge-apple-biometrics: system bus connect timed out; lid state unknown, refusing Verify/Enroll",
                                );
                                logged_disconnect = true;
                            }
                            if let Some(p) = initial_done.take() {
                                p.complete(LidState::Unknown);
                            }
                            if sleep_backoff_with_refresh(
                                backoff,
                                &mut refresh_rx,
                                &mut refresh_closed,
                                &mut shutdown_rx,
                            )
                            .await
                            {
                                break;
                            }
                            backoff = (backoff * 2).min(RECONNECT_BACKOFF_MAX);
                            continue;
                        }
                    };

                    let conn = match select_shutdown_timeout_with_refresh(
                        zbus::connection::Builder::unix_stream(stream).build(),
                        CALL_TIMEOUT,
                        &mut refresh_rx,
                        &mut refresh_closed,
                        &mut shutdown_rx,
                    )
                    .await
                    {
                        StepOutcome::Shutdown => break,
                        StepOutcome::Ready(Ok(c)) => c,
                        StepOutcome::Ready(Err(e)) => {
                            if !logged_disconnect {
                                log(&format!(
                                    "rouge-apple-biometrics: system bus handshake failed ({e}); lid state unknown, refusing Verify/Enroll"
                                ));
                                logged_disconnect = true;
                            }
                            if let Some(p) = initial_done.take() {
                                p.complete(LidState::Unknown);
                            }
                            if sleep_backoff_with_refresh(
                                backoff,
                                &mut refresh_rx,
                                &mut refresh_closed,
                                &mut shutdown_rx,
                            )
                            .await
                            {
                                break;
                            }
                            backoff = (backoff * 2).min(RECONNECT_BACKOFF_MAX);
                            continue;
                        }
                        StepOutcome::Timeout => {
                            if !logged_disconnect {
                                log(
                                    "rouge-apple-biometrics: system bus handshake timed out; lid state unknown, refusing Verify/Enroll",
                                );
                                logged_disconnect = true;
                            }
                            if let Some(p) = initial_done.take() {
                                p.complete(LidState::Unknown);
                            }
                            if sleep_backoff_with_refresh(
                                backoff,
                                &mut refresh_rx,
                                &mut refresh_closed,
                                &mut shutdown_rx,
                            )
                            .await
                            {
                                break;
                            }
                            backoff = (backoff * 2).min(RECONNECT_BACKOFF_MAX);
                            continue;
                        }
                    };

                    let mut established = false;
                    let session_res = run_lid_watcher_session(
                        conn,
                        &on_state,
                        &mut refresh_rx,
                        &mut refresh_closed,
                        &mut shutdown_rx,
                        &mut |st| {
                            if let Some(p) = initial_done.take() {
                                p.complete(st);
                            }
                        },
                        &mut || {
                            established = true;
                            logged_disconnect = false;
                        },
                        &log,
                        CALL_TIMEOUT,
                        RETRY_BACKOFF_INITIAL,
                    )
                    .await;

                    on_state(LidState::Unknown);
                    drain_refresh_unknown(&mut refresh_rx);
                    if let Some(p) = initial_done.take() {
                        p.complete(LidState::Unknown);
                    }

                    match session_res {
                        Ok(()) => break,
                        Err(e) => {
                            if established {
                                backoff = RECONNECT_BACKOFF_INITIAL;
                            }
                            if !logged_disconnect {
                                log(&format!(
                                    "rouge-apple-biometrics: lid watcher disconnected ({e}); lid state unknown, reconnecting"
                                ));
                                logged_disconnect = true;
                            }
                            if sleep_backoff_with_refresh(
                                backoff,
                                &mut refresh_rx,
                                &mut refresh_closed,
                                &mut shutdown_rx,
                            )
                            .await
                            {
                                break;
                            }
                            backoff = (backoff * 2).min(RECONNECT_BACKOFF_MAX);
                        }
                    }
                }

                on_state(LidState::Unknown);
                drain_refresh_unknown(&mut refresh_rx);
                if let Some(p) = initial_done.take() {
                    p.complete(LidState::Unknown);
                }
            });
        })?;

    Ok(LidWatcherHandle {
        shutdown_tx,
        refresh_tx,
        initial_probe,
        thread: Mutex::new(Some(handle)),
    })
}

/// Runs the fail-closed `org.freedesktop.login1.Manager.LidClosed` watcher over
/// an existing D-Bus `Connection` (used by mock-bus tests).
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
    let mut refresh_closed = false;
    let res = run_lid_watcher_session(
        conn,
        &on_state,
        &mut refresh_rx,
        &mut refresh_closed,
        &mut shutdown_rx,
        &mut |st| {
            if let Some(tx) = initial_done.take() {
                let _ = tx.send(st);
            }
        },
        &mut || {},
        log,
        CALL_TIMEOUT,
        RETRY_BACKOFF_INITIAL,
    )
    .await;
    if let Some(tx) = initial_done.take() {
        let _ = tx.send(LidState::Unknown);
    }
    res
}

enum StepOutcome<T> {
    Ready(T),
    Timeout,
    Shutdown,
}

#[derive(Debug)]
enum CallStepError {
    Shutdown,
    Timeout,
    Failed(String),
}

struct PendingGet {
    serial: NonZeroU32,
    owner: OwnedUniqueName,
    deadline: tokio::time::Instant,
    waiter: Option<std_mpsc::SyncSender<LidState>>,
    is_initial: bool,
    saw_close: bool,
    saw_invalidated: bool,
}

#[allow(clippy::too_many_arguments)]
async fn run_lid_watcher_session<F, I, E, L>(
    conn: Connection,
    on_state: &F,
    refresh_rx: &mut mpsc::Receiver<std_mpsc::SyncSender<LidState>>,
    refresh_closed: &mut bool,
    shutdown_rx: &mut watch::Receiver<bool>,
    on_initial: &mut I,
    on_established: &mut E,
    log: &L,
    call_timeout: Duration,
    retry_backoff_initial: Duration,
) -> Result<(), String>
where
    F: Fn(LidState),
    I: FnMut(LidState),
    E: FnMut(),
    L: Fn(&str),
{
    on_state(LidState::Unknown);

    if *shutdown_rx.borrow() {
        on_initial(LidState::Unknown);
        return Ok(());
    }

    // Create the single ordered message stream and register match rules BEFORE
    // querying GetNameOwner so startup and restart transitions cannot race.
    let mut stream = MessageStream::from(&conn);

    for (label, rule) in [
        ("NameOwnerChanged", OWNER_MATCH_RULE),
        ("PropertiesChanged", PROPS_MATCH_RULE),
    ] {
        let deadline = tokio::time::Instant::now() + call_timeout;
        let serial = match send_method_call(
            &conn,
            DBUS_SERVICE,
            DBUS_PATH,
            DBUS_IFACE,
            "AddMatch",
            &(rule,),
            deadline,
            shutdown_rx,
        )
        .await
        {
            Ok(s) => s,
            Err(CallStepError::Shutdown) => {
                on_initial(LidState::Unknown);
                return Ok(());
            }
            Err(CallStepError::Timeout) => {
                on_state(LidState::Unknown);
                on_initial(LidState::Unknown);
                drain_refresh_unknown(refresh_rx);
                return Err(format!("subscribe {label}: timed out"));
            }
            Err(CallStepError::Failed(e)) => {
                on_state(LidState::Unknown);
                on_initial(LidState::Unknown);
                drain_refresh_unknown(refresh_rx);
                return Err(format!("subscribe {label}: {e}"));
            }
        };
        match wait_for_reply_startup(&conn, &mut stream, serial, deadline, shutdown_rx).await {
            Ok(reply) if reply.message_type() == MessageType::MethodReturn => {}
            Ok(_) => {
                on_state(LidState::Unknown);
                on_initial(LidState::Unknown);
                drain_refresh_unknown(refresh_rx);
                return Err(format!("subscribe {label}: broker returned error"));
            }
            Err(CallStepError::Shutdown) => {
                on_initial(LidState::Unknown);
                return Ok(());
            }
            Err(CallStepError::Timeout) => {
                on_state(LidState::Unknown);
                on_initial(LidState::Unknown);
                drain_refresh_unknown(refresh_rx);
                return Err(format!("subscribe {label}: reply timed out"));
            }
            Err(CallStepError::Failed(e)) => {
                on_state(LidState::Unknown);
                on_initial(LidState::Unknown);
                drain_refresh_unknown(refresh_rx);
                return Err(format!("subscribe {label}: {e}"));
            }
        }
    }

    let owner_deadline = tokio::time::Instant::now() + call_timeout;
    let owner_serial = match send_method_call(
        &conn,
        DBUS_SERVICE,
        DBUS_PATH,
        DBUS_IFACE,
        "GetNameOwner",
        &(LOGIND_SERVICE,),
        owner_deadline,
        shutdown_rx,
    )
    .await
    {
        Ok(s) => s,
        Err(CallStepError::Shutdown) => {
            on_initial(LidState::Unknown);
            return Ok(());
        }
        Err(CallStepError::Timeout) => {
            on_state(LidState::Unknown);
            on_initial(LidState::Unknown);
            drain_refresh_unknown(refresh_rx);
            return Err("GetNameOwner send timed out".to_string());
        }
        Err(CallStepError::Failed(e)) => {
            on_state(LidState::Unknown);
            on_initial(LidState::Unknown);
            drain_refresh_unknown(refresh_rx);
            return Err(format!("GetNameOwner send: {e}"));
        }
    };

    let mut current_owner = match wait_for_reply_startup(
        &conn,
        &mut stream,
        owner_serial,
        owner_deadline,
        shutdown_rx,
    )
    .await
    {
        Ok(reply) if reply.message_type() == MessageType::MethodReturn => {
            match reply
                .body()
                .deserialize::<String>()
                .ok()
                .and_then(|s| OwnedUniqueName::try_from(s).ok())
            {
                Some(owner) => Some(owner),
                None => {
                    on_state(LidState::Unknown);
                    on_initial(LidState::Unknown);
                    drain_refresh_unknown(refresh_rx);
                    return Err("GetNameOwner: malformed unique owner reply".to_string());
                }
            }
        }
        Ok(reply) => {
            let header = reply.header();
            let err_name = header.error_name().map(|n| n.as_str());
            if err_name == Some(DBUS_ERR_NAME_HAS_NO_OWNER) {
                None
            } else {
                on_state(LidState::Unknown);
                on_initial(LidState::Unknown);
                drain_refresh_unknown(refresh_rx);
                return Err(format!(
                    "GetNameOwner: unexpected error {}",
                    err_name.unwrap_or("<none>")
                ));
            }
        }
        Err(CallStepError::Shutdown) => {
            on_initial(LidState::Unknown);
            return Ok(());
        }
        Err(CallStepError::Timeout) => {
            on_state(LidState::Unknown);
            on_initial(LidState::Unknown);
            drain_refresh_unknown(refresh_rx);
            return Err("GetNameOwner timed out".to_string());
        }
        Err(CallStepError::Failed(e)) => {
            on_state(LidState::Unknown);
            on_initial(LidState::Unknown);
            drain_refresh_unknown(refresh_rx);
            return Err(format!("GetNameOwner: {e}"));
        }
    };

    on_established();

    let mut pending_get: Option<PendingGet> = None;
    let mut retry_at: Option<tokio::time::Instant> = None;
    let mut retry_backoff = retry_backoff_initial;

    if let Some(owner) = current_owner.clone() {
        match start_properties_get(&conn, owner, true, call_timeout, shutdown_rx).await {
            Ok(pending) => {
                pending_get = Some(pending);
            }
            Err(CallStepError::Shutdown) => {
                on_initial(LidState::Unknown);
                return Ok(());
            }
            Err(CallStepError::Timeout) => {
                on_state(LidState::Unknown);
                on_initial(LidState::Unknown);
                drain_refresh_unknown(refresh_rx);
                return Err("initial Properties.Get send timed out".to_string());
            }
            Err(CallStepError::Failed(e)) => {
                on_state(LidState::Unknown);
                on_initial(LidState::Unknown);
                drain_refresh_unknown(refresh_rx);
                return Err(format!("initial Properties.Get send: {e}"));
            }
        }
    } else {
        log(
            "rouge-apple-biometrics: org.freedesktop.login1 not present at startup; watching NameOwnerChanged",
        );
        on_state(LidState::Unknown);
        on_initial(LidState::Unknown);
    }

    loop {
        let pending_deadline = pending_get.as_ref().map(|p| p.deadline);
        let has_pending = pending_get.is_some();
        let has_retry = !has_pending && retry_at.is_some() && current_owner.is_some();

        // Biased order:
        // 1. Prompt shutdown (handles both `true` and dropped `shutdown_tx`)
        // 2. Prompt fail-closed on bus disconnect
        // 3. Continuous single-stream draining of MethodReturn/Error/Signal in
        //    wire order (never stalled while Properties.Get is in flight)
        // 4. Pending Properties.Get deadline
        // 5. Live refresh requests (guarded by `!refresh_closed` and no in-flight Get)
        // 6. Bounded backoff retry after transient Properties.Get failure
        tokio::select! {
            biased;
            () = wait_for_shutdown(shutdown_rx) => {
                fail_pending_unknown(&mut pending_get, on_initial);
                return Ok(());
            }
            () = conn.closed() => {
                on_state(LidState::Unknown);
                fail_pending_unknown(&mut pending_get, on_initial);
                drain_refresh_unknown(refresh_rx);
                return Err("system bus disconnected".to_string());
            }
            maybe_msg = stream.next() => {
                let Some(Ok(msg)) = maybe_msg else {
                    on_state(LidState::Unknown);
                    fail_pending_unknown(&mut pending_get, on_initial);
                    drain_refresh_unknown(refresh_rx);
                    return Err("system bus stream ended".to_string());
                };
                if let Err(err) = handle_stream_message(
                    msg,
                    &conn,
                    &mut current_owner,
                    &mut pending_get,
                    &mut retry_at,
                    &mut retry_backoff,
                    on_state,
                    on_initial,
                    shutdown_rx,
                    call_timeout,
                    retry_backoff_initial,
                )
                .await
                {
                    match err {
                        CallStepError::Shutdown => {
                            fail_pending_unknown(&mut pending_get, on_initial);
                            return Ok(());
                        }
                        CallStepError::Timeout => {
                            on_state(LidState::Unknown);
                            fail_pending_unknown(&mut pending_get, on_initial);
                            drain_refresh_unknown(refresh_rx);
                            return Err("Properties.Get send timed out".to_string());
                        }
                        CallStepError::Failed(e) => {
                            on_state(LidState::Unknown);
                            fail_pending_unknown(&mut pending_get, on_initial);
                            drain_refresh_unknown(refresh_rx);
                            return Err(e);
                        }
                    }
                }
            }
            () = sleep_until_opt(pending_deadline), if has_pending => {
                if let Err(err) = handle_pending_get_timeout(
                    &conn,
                    &mut stream,
                    &mut current_owner,
                    &mut pending_get,
                    &mut retry_at,
                    &mut retry_backoff,
                    on_state,
                    on_initial,
                    shutdown_rx,
                    call_timeout,
                    retry_backoff_initial,
                )
                .await
                {
                    match err {
                        CallStepError::Shutdown => {
                            fail_pending_unknown(&mut pending_get, on_initial);
                            return Ok(());
                        }
                        CallStepError::Timeout => {
                            on_state(LidState::Unknown);
                            fail_pending_unknown(&mut pending_get, on_initial);
                            drain_refresh_unknown(refresh_rx);
                            return Err("Properties.Get send timed out".to_string());
                        }
                        CallStepError::Failed(e) => {
                            on_state(LidState::Unknown);
                            fail_pending_unknown(&mut pending_get, on_initial);
                            drain_refresh_unknown(refresh_rx);
                            return Err(e);
                        }
                    }
                }
            }
            maybe_req = refresh_rx.recv(), if !*refresh_closed && !has_pending => {
                let Some(reply_tx) = maybe_req else {
                    *refresh_closed = true;
                    continue;
                };
                match current_owner.clone() {
                    Some(owner) => {
                        retry_at = None;
                        match start_properties_get(
                            &conn,
                            owner,
                            false,
                            call_timeout,
                            shutdown_rx,
                        )
                        .await
                        {
                            Ok(mut pending) => {
                                pending.waiter = Some(reply_tx);
                                pending_get = Some(pending);
                            }
                            Err(CallStepError::Shutdown) => {
                                let _ = reply_tx.send(LidState::Unknown);
                                return Ok(());
                            }
                            Err(CallStepError::Timeout) => {
                                on_state(LidState::Unknown);
                                let _ = reply_tx.send(LidState::Unknown);
                                drain_refresh_unknown(refresh_rx);
                                return Err("refresh Properties.Get send timed out".to_string());
                            }
                            Err(CallStepError::Failed(e)) => {
                                on_state(LidState::Unknown);
                                let _ = reply_tx.send(LidState::Unknown);
                                drain_refresh_unknown(refresh_rx);
                                return Err(e);
                            }
                        }
                    }
                    None => {
                        on_state(LidState::Unknown);
                        let _ = reply_tx.send(LidState::Unknown);
                    }
                }
            }
            () = sleep_until_opt(retry_at), if has_retry => {
                retry_at = None;
                if let Some(owner) = current_owner.clone() {
                    match start_properties_get(
                        &conn,
                        owner,
                        false,
                        call_timeout,
                        shutdown_rx,
                    )
                    .await
                    {
                        Ok(pending) => {
                            pending_get = Some(pending);
                        }
                        Err(CallStepError::Shutdown) => {
                            return Ok(());
                        }
                        Err(CallStepError::Timeout) => {
                            on_state(LidState::Unknown);
                            drain_refresh_unknown(refresh_rx);
                            return Err("retry Properties.Get send timed out".to_string());
                        }
                        Err(CallStepError::Failed(e)) => {
                            on_state(LidState::Unknown);
                            drain_refresh_unknown(refresh_rx);
                            return Err(e);
                        }
                    }
                }
            }
        }
    }
}

/// Handles expiration of `pending_get`'s deadline: non-blockingly drains any
/// already-buffered messages in `stream` while `pending_get` is still active
/// so stale `PropertiesChanged(false)` signals are discarded while
/// `NameOwnerChanged` (or an arriving reply) is honored. Stops draining and
/// preserves the replacement `PendingGet` if `pending_get`'s serial changes
/// during the drain loop.
#[allow(clippy::too_many_arguments)]
async fn handle_pending_get_timeout<F, I>(
    conn: &Connection,
    stream: &mut MessageStream,
    current_owner: &mut Option<OwnedUniqueName>,
    pending_get: &mut Option<PendingGet>,
    retry_at: &mut Option<tokio::time::Instant>,
    retry_backoff: &mut Duration,
    on_state: &F,
    on_initial: &mut I,
    shutdown_rx: &mut watch::Receiver<bool>,
    call_timeout: Duration,
    retry_backoff_initial: Duration,
) -> Result<(), CallStepError>
where
    F: Fn(LidState),
    I: FnMut(LidState),
{
    let timed_out_serial = pending_get.as_ref().map(|p| p.serial);
    loop {
        let Some(maybe_msg) = poll_once(stream.next()).await else {
            break;
        };
        let Some(Ok(msg)) = maybe_msg else {
            return Err(CallStepError::Failed(
                "system bus stream ended".to_string(),
            ));
        };
        handle_stream_message(
            msg,
            conn,
            current_owner,
            pending_get,
            retry_at,
            retry_backoff,
            on_state,
            on_initial,
            shutdown_rx,
            call_timeout,
            retry_backoff_initial,
        )
        .await?;
        if pending_get.as_ref().map(|p| p.serial) != timed_out_serial {
            break;
        }
    }

    if pending_get.as_ref().map(|p| p.serial) == timed_out_serial {
        if let Some(p) = pending_get.take() {
            on_state(LidState::Unknown);
            if p.is_initial {
                on_initial(LidState::Unknown);
            }
            if let Some(w) = p.waiter {
                let _ = w.send(LidState::Unknown);
            }
            if current_owner.is_some() {
                *retry_at = Some(tokio::time::Instant::now() + *retry_backoff);
                *retry_backoff = (*retry_backoff * 2).min(RETRY_BACKOFF_MAX);
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn handle_stream_message<F, I>(
    msg: zbus::Message,
    conn: &Connection,
    current_owner: &mut Option<OwnedUniqueName>,
    pending_get: &mut Option<PendingGet>,
    retry_at: &mut Option<tokio::time::Instant>,
    retry_backoff: &mut Duration,
    on_state: &F,
    on_initial: &mut I,
    shutdown_rx: &mut watch::Receiver<bool>,
    call_timeout: Duration,
    retry_backoff_initial: Duration,
) -> Result<(), CallStepError>
where
    F: Fn(LidState),
    I: FnMut(LidState),
{
    match msg.message_type() {
        MessageType::MethodReturn | MessageType::Error => {
            let Some(p_ref) = pending_get.as_ref() else {
                return Ok(());
            };
            if msg.header().reply_serial() != Some(p_ref.serial) {
                return Ok(());
            }
            let sender_ok = match (msg.message_type(), msg.header().sender()) {
                (MessageType::MethodReturn, Some(sender)) => {
                    sender.as_str() == p_ref.owner.as_str()
                }
                (MessageType::Error, Some(sender)) => {
                    sender.as_str() == p_ref.owner.as_str() || sender.as_str() == DBUS_SERVICE
                }
                (_, None) => !conn.is_bus(),
                _ => false,
            };
            if !sender_ok {
                return Ok(());
            }

            let p = pending_get.take().unwrap();
            let parsed = if msg.message_type() == MessageType::MethodReturn {
                msg.body()
                    .deserialize::<OwnedValue>()
                    .ok()
                    .and_then(|val| match &*val {
                        Value::Bool(closed) => Some(LidState::from_lid_closed(*closed)),
                        _ => None,
                    })
            } else {
                None
            };

            if p.saw_invalidated {
                if parsed == Some(LidState::Closed) {
                    on_state(LidState::Closed);
                } else {
                    on_state(LidState::Unknown);
                }
                if let Some(w) = p.waiter {
                    let _ = w.send(LidState::Unknown);
                }
                if let Some(owner) = current_owner.clone() {
                    *retry_at = None;
                    let next = start_properties_get(
                        conn,
                        owner,
                        p.is_initial,
                        call_timeout,
                        shutdown_rx,
                    )
                    .await?;
                    *pending_get = Some(next);
                } else if p.is_initial {
                    on_initial(LidState::Unknown);
                }
                return Ok(());
            }

            if p.saw_close && parsed == Some(LidState::Open) {
                // Saw a LidClosed=true signal while this Get was in flight:
                // keep Closed and issue one fresh Get to confirm.
                on_state(LidState::Closed);
                if let Some(w) = p.waiter {
                    let _ = w.send(LidState::Closed);
                }
                if let Some(owner) = current_owner.clone() {
                    *retry_at = None;
                    let next = start_properties_get(
                        conn,
                        owner,
                        p.is_initial,
                        call_timeout,
                        shutdown_rx,
                    )
                    .await?;
                    *pending_get = Some(next);
                } else if p.is_initial {
                    on_initial(LidState::Closed);
                }
                return Ok(());
            }

            match parsed {
                Some(state) => {
                    *retry_at = None;
                    *retry_backoff = retry_backoff_initial;
                    on_state(state);
                    if p.is_initial {
                        on_initial(state);
                    }
                    if let Some(w) = p.waiter {
                        let _ = w.send(state);
                    }
                }
                None => {
                    on_state(LidState::Unknown);
                    if p.is_initial {
                        on_initial(LidState::Unknown);
                    }
                    if let Some(w) = p.waiter {
                        let _ = w.send(LidState::Unknown);
                    }
                    if current_owner.is_some() {
                        *retry_at = Some(tokio::time::Instant::now() + *retry_backoff);
                        *retry_backoff = (*retry_backoff * 2).min(RETRY_BACKOFF_MAX);
                    }
                }
            }
            Ok(())
        }
        MessageType::Signal => {
            let header = msg.header();
            let sender = header.sender().map(|s| s.as_str());
            let iface = header.interface().map(|i| i.as_str());
            let member = header.member().map(|m| m.as_str());
            let path = header.path().map(|p| p.as_str());

            if sender == Some(DBUS_SERVICE)
                && path == Some(DBUS_PATH)
                && iface == Some(DBUS_IFACE)
                && member == Some("NameOwnerChanged")
            {
                if let Ok((name, _old, new_owner)) =
                    msg.body().deserialize::<(String, String, String)>()
                {
                    if name == LOGIND_SERVICE {
                        match apply_owner_change(current_owner, &new_owner) {
                            OwnerChange::Unchanged => {}
                            OwnerChange::Lost => {
                                *retry_at = None;
                                *retry_backoff = retry_backoff_initial;
                                on_state(LidState::Unknown);
                                fail_pending_unknown(pending_get, on_initial);
                            }
                            OwnerChange::Appeared => {
                                *retry_at = None;
                                *retry_backoff = retry_backoff_initial;
                                // Fail closed immediately BEFORE replying to any
                                // pending waiter and until the new owner's
                                // LidClosed property has been authoritatively read.
                                on_state(LidState::Unknown);
                                let carry_initial = if let Some(p) = pending_get.take() {
                                    if let Some(w) = p.waiter {
                                        let _ = w.send(LidState::Unknown);
                                    }
                                    p.is_initial
                                } else {
                                    false
                                };
                                if let Some(owner) = current_owner.clone() {
                                    let next = start_properties_get(
                                        conn,
                                        owner,
                                        carry_initial,
                                        call_timeout,
                                        shutdown_rx,
                                    )
                                    .await?;
                                    *pending_get = Some(next);
                                }
                            }
                        }
                    }
                }
                return Ok(());
            }

            if iface == Some(DBUS_PROPS_IFACE)
                && member == Some("PropertiesChanged")
                && path == Some(LOGIND_MANAGER_PATH)
            {
                if !sender_matches_owner(sender, current_owner.as_ref()) {
                    return Ok(());
                }
                match msg
                    .body()
                    .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>()
                {
                    Ok((prop_iface, changed, invalidated)) => {
                        match extract_lid_update(&prop_iface, &changed, &invalidated) {
                            LidPropertyUpdate::Unrelated => {}
                            LidPropertyUpdate::Value(false) => {
                                // While an authoritative Properties.Get is in flight,
                                // any PropertiesChanged(LidClosed=false) arriving
                                // before its reply is older on the wire and must NOT
                                // flip state to Open.
                                if pending_get.is_none() {
                                    *retry_at = None;
                                    *retry_backoff = retry_backoff_initial;
                                    on_state(LidState::Open);
                                }
                            }
                            LidPropertyUpdate::Value(true) => {
                                *retry_at = None;
                                *retry_backoff = retry_backoff_initial;
                                on_state(LidState::Closed);
                                if let Some(ref mut p) = pending_get {
                                    p.saw_close = true;
                                    if let Some(w) = p.waiter.take() {
                                        let _ = w.send(LidState::Closed);
                                    }
                                }
                            }
                            LidPropertyUpdate::Invalidated => {
                                handle_property_invalidation(
                                    conn,
                                    current_owner,
                                    pending_get,
                                    retry_at,
                                    on_state,
                                    shutdown_rx,
                                    call_timeout,
                                )
                                .await?;
                            }
                        }
                    }
                    Err(_) => {
                        // Malformed PropertiesChanged from the tracked owner:
                        // fail closed immediately and trigger a live re-read.
                        handle_property_invalidation(
                            conn,
                            current_owner,
                            pending_get,
                            retry_at,
                            on_state,
                            shutdown_rx,
                            call_timeout,
                        )
                        .await?;
                    }
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

async fn handle_property_invalidation<F>(
    conn: &Connection,
    current_owner: &Option<OwnedUniqueName>,
    pending_get: &mut Option<PendingGet>,
    retry_at: &mut Option<tokio::time::Instant>,
    on_state: &F,
    shutdown_rx: &mut watch::Receiver<bool>,
    call_timeout: Duration,
) -> Result<(), CallStepError>
where
    F: Fn(LidState),
{
    on_state(LidState::Unknown);
    if let Some(ref mut p) = pending_get {
        p.saw_invalidated = true;
        if let Some(w) = p.waiter.take() {
            let _ = w.send(LidState::Unknown);
        }
    } else if let Some(owner) = current_owner.clone() {
        *retry_at = None;
        let next = start_properties_get(conn, owner, false, call_timeout, shutdown_rx).await?;
        *pending_get = Some(next);
    }
    Ok(())
}

async fn start_properties_get(
    conn: &Connection,
    owner: OwnedUniqueName,
    is_initial: bool,
    call_timeout: Duration,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> Result<PendingGet, CallStepError> {
    let deadline = tokio::time::Instant::now() + call_timeout;
    let serial = send_method_call(
        conn,
        owner.as_str(),
        LOGIND_MANAGER_PATH,
        DBUS_PROPS_IFACE,
        "Get",
        &(LOGIND_MANAGER_IFACE, "LidClosed"),
        deadline,
        shutdown_rx,
    )
    .await?;
    Ok(PendingGet {
        serial,
        owner,
        deadline,
        waiter: None,
        is_initial,
        saw_close: false,
        saw_invalidated: false,
    })
}

#[allow(clippy::too_many_arguments)]
async fn send_method_call<B>(
    conn: &Connection,
    destination: &str,
    path: &str,
    interface: &str,
    member: &str,
    body: &B,
    deadline: tokio::time::Instant,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> Result<NonZeroU32, CallStepError>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let mut builder = zbus::Message::method_call(path, member)
        .map_err(|e| CallStepError::Failed(e.to_string()))?
        .destination(destination)
        .map_err(|e| CallStepError::Failed(e.to_string()))?
        .interface(interface)
        .map_err(|e| CallStepError::Failed(e.to_string()))?;
    if let Some(unique) = conn.unique_name() {
        builder = builder
            .sender(unique)
            .map_err(|e| CallStepError::Failed(e.to_string()))?;
    }
    let msg = builder
        .build(body)
        .map_err(|e| CallStepError::Failed(e.to_string()))?;
    let serial = msg.primary_header().serial_num();

    tokio::select! {
        biased;
        () = wait_for_shutdown(shutdown_rx) => Err(CallStepError::Shutdown),
        res = tokio::time::timeout_at(deadline, conn.send(&msg)) => match res {
            Ok(Ok(())) => Ok(serial),
            Ok(Err(e)) => Err(CallStepError::Failed(e.to_string())),
            Err(_) => Err(CallStepError::Timeout),
        },
    }
}

async fn wait_for_reply_startup(
    conn: &Connection,
    stream: &mut MessageStream,
    serial: NonZeroU32,
    deadline: tokio::time::Instant,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> Result<zbus::Message, CallStepError> {
    loop {
        tokio::select! {
            biased;
            () = wait_for_shutdown(shutdown_rx) => {
                return Err(CallStepError::Shutdown);
            }
            () = conn.closed() => {
                return Err(CallStepError::Failed("system bus disconnected".to_string()));
            }
            maybe_msg = stream.next() => {
                let Some(Ok(msg)) = maybe_msg else {
                    return Err(CallStepError::Failed("system bus stream ended".to_string()));
                };
                if matches!(msg.message_type(), MessageType::MethodReturn | MessageType::Error)
                    && msg.header().reply_serial() == Some(serial)
                {
                    let sender_ok = match msg.header().sender() {
                        Some(sender) => sender.as_str() == DBUS_SERVICE,
                        None => !conn.is_bus(),
                    };
                    if sender_ok {
                        return Ok(msg);
                    }
                }
                // Discard any signals predating the AddMatch / GetNameOwner reply
                // so stale buffered signals never replay after startup resolves.
            }
            () = tokio::time::sleep_until(deadline) => {
                return Err(CallStepError::Timeout);
            }
        }
    }
}

async fn wait_for_shutdown(shutdown_rx: &mut watch::Receiver<bool>) {
    if *shutdown_rx.borrow_and_update() {
        return;
    }
    loop {
        match shutdown_rx.changed().await {
            Ok(()) => {
                if *shutdown_rx.borrow_and_update() {
                    return;
                }
            }
            Err(_) => {
                // Sender dropped: exit cleanly without spinning.
                return;
            }
        }
    }
}

async fn sleep_until_opt(deadline: Option<tokio::time::Instant>) {
    match deadline {
        Some(d) => tokio::time::sleep_until(d).await,
        None => std::future::pending().await,
    }
}

async fn select_shutdown_timeout_with_refresh<F, T>(
    fut: F,
    timeout: Duration,
    refresh_rx: &mut mpsc::Receiver<std_mpsc::SyncSender<LidState>>,
    refresh_closed: &mut bool,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> StepOutcome<T>
where
    F: std::future::Future<Output = T>,
{
    tokio::pin!(fut);
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        tokio::select! {
            biased;
            () = wait_for_shutdown(shutdown_rx) => return StepOutcome::Shutdown,
            res = &mut fut => return StepOutcome::Ready(res),
            maybe_req = refresh_rx.recv(), if !*refresh_closed => {
                match maybe_req {
                    Some(tx) => {
                        let _ = tx.send(LidState::Unknown);
                    }
                    None => {
                        *refresh_closed = true;
                    }
                }
            }
            () = tokio::time::sleep_until(deadline) => return StepOutcome::Timeout,
        }
    }
}

/// Sleeps for `delay` while answering any incoming `refresh_rx` requests
/// immediately with `LidState::Unknown`. Returns `true` if shutdown was
/// requested (or `shutdown_tx` was dropped).
async fn sleep_backoff_with_refresh(
    delay: Duration,
    refresh_rx: &mut mpsc::Receiver<std_mpsc::SyncSender<LidState>>,
    refresh_closed: &mut bool,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> bool {
    let deadline = tokio::time::Instant::now() + delay;
    loop {
        tokio::select! {
            biased;
            () = wait_for_shutdown(shutdown_rx) => return true,
            maybe_req = refresh_rx.recv(), if !*refresh_closed => {
                match maybe_req {
                    Some(tx) => {
                        let _ = tx.send(LidState::Unknown);
                    }
                    None => {
                        *refresh_closed = true;
                    }
                }
            }
            () = tokio::time::sleep_until(deadline) => return false,
        }
    }
}

fn fail_pending_unknown<I: FnMut(LidState)>(
    pending_get: &mut Option<PendingGet>,
    on_initial: &mut I,
) {
    if let Some(p) = pending_get.take() {
        if p.is_initial {
            on_initial(LidState::Unknown);
        }
        if let Some(w) = p.waiter {
            let _ = w.send(LidState::Unknown);
        }
    }
}

fn drain_refresh_unknown(refresh_rx: &mut mpsc::Receiver<std_mpsc::SyncSender<LidState>>) {
    while let Ok(tx) = refresh_rx.try_recv() {
        let _ = tx.send(LidState::Unknown);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn extract_lid_update_invalidated_takes_precedence_over_changed() {
        let mut map = HashMap::new();
        map.insert("LidClosed".to_string(), OwnedValue::from(false));
        assert_eq!(
            extract_lid_update(LOGIND_MANAGER_IFACE, &map, &["LidClosed".to_string()]),
            LidPropertyUpdate::Invalidated
        );
    }

    #[test]
    fn props_match_rule_filters_arg0_manager() {
        assert!(
            PROPS_MATCH_RULE.contains("arg0='org.freedesktop.login1.Manager'"),
            "PROPS_MATCH_RULE missing arg0 filter: {PROPS_MATCH_RULE}"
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

    #[test]
    fn dropped_shutdown_tx_exits_cleanly_without_spinning() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
            let (client, _server, _state) = start_p2p_mock_bus(MockBusState {
                owner: Some(":1.10".into()),
                lid_closed: Some(false),
            })
            .await;
            let (_refresh_tx, refresh_rx) = mpsc::channel(8);
            let (shut_tx, shut_rx) = watch::channel(false);
            let (init_tx, init_rx) = std_mpsc::sync_channel(1);

            let task = tokio::spawn(async move {
                run_lid_watcher_with_conn(
                    client,
                    |_| {},
                    refresh_rx,
                    shut_rx,
                    Some(init_tx),
                    &|_| {},
                )
                .await
            });

            assert_eq!(recv_sync_async(&init_rx).await, LidState::Open);
            drop(shut_tx);
            let res = tokio::time::timeout(Duration::from_millis(500), task)
                .await
                .expect("watcher must exit cleanly when shutdown_tx is dropped")
                .unwrap();
            assert!(res.is_ok());
        });
    }

    #[test]
    fn dropped_refresh_tx_does_not_busy_spin() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
            let (client, server, _state) = start_p2p_mock_bus(MockBusState {
                owner: Some(":1.10".into()),
                lid_closed: Some(false),
            })
            .await;
            let states: Arc<Mutex<Vec<LidState>>> = Arc::new(Mutex::new(Vec::new()));
            let states_cb = Arc::clone(&states);
            let (refresh_tx, refresh_rx) = mpsc::channel(8);
            let (shut_tx, shut_rx) = watch::channel(false);
            let (init_tx, init_rx) = std_mpsc::sync_channel(1);

            let task = tokio::spawn(async move {
                run_lid_watcher_with_conn(
                    client,
                    move |s| states_cb.lock().unwrap().push(s),
                    refresh_rx,
                    shut_rx,
                    Some(init_tx),
                    &|_| {},
                )
                .await
            });

            assert_eq!(recv_sync_async(&init_rx).await, LidState::Open);
            // Drop refresh_tx: watcher must NOT spin on closed channel and must
            // remain responsive to D-Bus signals and shutdown.
            drop(refresh_tx);

            let cpu_before = thread_cpu_time_ns();
            tokio::time::sleep(Duration::from_millis(120)).await;
            let cpu_delta = thread_cpu_time_ns().saturating_sub(cpu_before);
            assert!(
                cpu_delta < 50_000_000,
                "dropped refresh_tx caused busy spin: cpu_delta={}ms",
                cpu_delta / 1_000_000
            );

            emit_lid_changed(&server, ":1.10", true).await;
            wait_for_state(&states, LidState::Closed).await;

            let _ = shut_tx.send(true);
            let res = tokio::time::timeout(Duration::from_millis(500), task)
                .await
                .unwrap()
                .unwrap();
            assert!(res.is_ok());
        });
    }

    #[test]
    fn stale_buffered_properties_changed_open_never_overwrites_newer_closed_or_error_or_timeout() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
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

            let srv = server.clone();
            let srv_task = tokio::spawn(async move {
                let mut incoming = MessageStream::from(&srv);
                let mut get_count = 0usize;
                while let Some(Ok(msg)) = incoming.next().await {
                    if msg.message_type() != MessageType::MethodCall {
                        continue;
                    }
                    let header = msg.header();
                    let member = header.member().map(|m| m.as_str()).unwrap_or("");
                    match member {
                        "AddMatch" => {
                            let _ = srv.reply(&header, &()).await;
                        }
                        "GetNameOwner" => {
                            // Inject stale Open signal BEFORE GetNameOwner reply too!
                            emit_lid_changed(&srv, ":1.10", false).await;
                            let _ = srv.reply(&header, &":1.10").await;
                        }
                        "Get" => {
                            get_count += 1;
                            // Inject stale PropertiesChanged(LidClosed=false) BEFORE each reply/timeout!
                            emit_lid_changed(&srv, ":1.10", false).await;
                            match get_count {
                                1 => {
                                    let _ = srv.reply(&header, &Value::Bool(true)).await;
                                }
                                2 => {
                                    let _ = srv
                                        .reply_error(
                                            &header,
                                            "org.freedesktop.DBus.Error.Failed",
                                            &"transient error",
                                        )
                                        .await;
                                }
                                _ => {
                                    // 3rd Get: intentionally never reply (timeout!).
                                }
                            }
                        }
                        _ => {}
                    }
                }
            });

            let states: Arc<Mutex<Vec<LidState>>> = Arc::new(Mutex::new(Vec::new()));
            let states_cb = Arc::clone(&states);
            let (refresh_tx, mut refresh_rx) = mpsc::channel(8);
            let (shut_tx, mut shut_rx) = watch::channel(false);
            let (init_tx, init_rx) = std_mpsc::sync_channel(1);

            let task = tokio::spawn(async move {
                let mut refresh_closed = false;
                let mut init_tx = Some(init_tx);
                let _ = run_lid_watcher_session(
                    client,
                    &move |s| states_cb.lock().unwrap().push(s),
                    &mut refresh_rx,
                    &mut refresh_closed,
                    &mut shut_rx,
                    &mut |st| {
                        if let Some(tx) = init_tx.take() {
                            let _ = tx.send(st);
                        }
                    },
                    &mut || {},
                    &|_| {},
                    Duration::from_millis(120),
                    Duration::from_secs(60),
                )
                .await;
            });

            // 1. Initial Get returns Closed despite stale PropertiesChanged(false) -> NEVER Open!
            assert_eq!(recv_sync_async(&init_rx).await, LidState::Closed);
            tokio::time::sleep(Duration::from_millis(40)).await;
            assert!(
                !states.lock().unwrap().contains(&LidState::Open),
                "stale buffered PropertiesChanged(false) flipped startup Closed -> Open: {:?}",
                *states.lock().unwrap()
            );

            // 2. Refresh Get errors after stale PropertiesChanged(false) -> Unknown, NEVER Open!
            let (rtx, rrx) = std_mpsc::sync_channel(1);
            refresh_tx.send(rtx).await.unwrap();
            assert_eq!(recv_sync_async(&rrx).await, LidState::Unknown);
            tokio::time::sleep(Duration::from_millis(40)).await;
            assert!(
                !states.lock().unwrap().contains(&LidState::Open),
                "stale buffered PropertiesChanged(false) flipped error Unknown -> Open: {:?}",
                *states.lock().unwrap()
            );

            // 3. Refresh Get times out after stale PropertiesChanged(false) -> Unknown, NEVER Open!
            let (rtx2, rrx2) = std_mpsc::sync_channel(1);
            refresh_tx.send(rtx2).await.unwrap();
            assert_eq!(recv_sync_async(&rrx2).await, LidState::Unknown);
            tokio::time::sleep(Duration::from_millis(40)).await;
            assert!(
                !states.lock().unwrap().contains(&LidState::Open),
                "stale buffered PropertiesChanged(false) flipped timeout Unknown -> Open: {:?}",
                *states.lock().unwrap()
            );

            let _ = shut_tx.send(true);
            let _ = task.await;
            srv_task.abort();
        });
    }

    #[test]
    fn malformed_properties_changed_from_tracked_owner_fails_closed_and_rereads() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
            let (client, server, bus_state) = start_p2p_mock_bus(MockBusState {
                owner: Some(":1.10".into()),
                lid_closed: Some(false),
            })
            .await;

            let states: Arc<Mutex<Vec<LidState>>> = Arc::new(Mutex::new(Vec::new()));
            let states_cb = Arc::clone(&states);
            let (_refresh_tx, refresh_rx) = mpsc::channel(8);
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

            assert_eq!(recv_sync_async(&init_rx).await, LidState::Open);

            // Set live property to Closed (true) and send malformed PropertiesChanged from :1.10.
            bus_state.lock().unwrap().lid_closed = Some(true);
            let bad_msg = zbus::Message::signal(
                LOGIND_MANAGER_PATH,
                DBUS_PROPS_IFACE,
                "PropertiesChanged",
            )
            .unwrap()
            .sender(":1.10")
            .unwrap()
            .build(&(42u32,))
            .unwrap();
            server.send(&bad_msg).await.unwrap();

            wait_for_state(&states, LidState::Closed).await;
            assert!(
                states.lock().unwrap().contains(&LidState::Unknown),
                "malformed PropertiesChanged must fail closed to Unknown before re-read"
            );

            let _ = shut_tx.send(true);
            let _ = task.await;
        });
    }

    #[test]
    fn name_owner_changed_wrong_path_is_ignored() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
            let (client, server, bus_state) = start_p2p_mock_bus(MockBusState {
                owner: None,
                lid_closed: None,
            })
            .await;

            let states: Arc<Mutex<Vec<LidState>>> = Arc::new(Mutex::new(Vec::new()));
            let states_cb = Arc::clone(&states);
            let (_refresh_tx, refresh_rx) = mpsc::channel(8);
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

            {
                let mut g = bus_state.lock().unwrap();
                g.owner = Some(":1.10".into());
                g.lid_closed = Some(false);
            }
            let bad_path = zbus::Message::signal("/wrong/path", DBUS_IFACE, "NameOwnerChanged")
                .unwrap()
                .sender(DBUS_SERVICE)
                .unwrap()
                .build(&(LOGIND_SERVICE, "", ":1.10"))
                .unwrap();
            server.send(&bad_path).await.unwrap();
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert_eq!(*states.lock().unwrap().last().unwrap(), LidState::Unknown);

            let _ = shut_tx.send(true);
            let _ = task.await;
        });
    }

    #[test]
    fn in_flight_properties_get_does_not_stall_signal_draining() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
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

            let (get_seen_tx, get_seen_rx) = tokio::sync::oneshot::channel::<()>();
            let srv = server.clone();
            let srv_task = tokio::spawn(async move {
                let mut incoming = MessageStream::from(&srv);
                let mut get_count = 0usize;
                let mut notify = Some(get_seen_tx);
                while let Some(Ok(msg)) = incoming.next().await {
                    if msg.message_type() != MessageType::MethodCall {
                        continue;
                    }
                    let header = msg.header();
                    let member = header.member().map(|m| m.as_str()).unwrap_or("");
                    match member {
                        "AddMatch" => {
                            let _ = srv.reply(&header, &()).await;
                        }
                        "GetNameOwner" => {
                            let _ = srv.reply(&header, &":1.10").await;
                        }
                        "Get" => {
                            get_count += 1;
                            if get_count == 1 {
                                let _ = srv.reply(&header, &Value::Bool(false)).await;
                            } else {
                                // Intentionally stall the 2nd Get without replying!
                                if let Some(tx) = notify.take() {
                                    let _ = tx.send(());
                                }
                            }
                        }
                        _ => {}
                    }
                }
            });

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

            assert_eq!(recv_sync_async(&init_rx).await, LidState::Open);

            // Start a stalled refresh Properties.Get.
            let (rtx, rrx) = std_mpsc::sync_channel(1);
            refresh_tx.send(rtx).await.unwrap();
            get_seen_rx.await.unwrap();

            // While Properties.Get is stalled (3s timeout), emit PropertiesChanged(Closed).
            // Watcher must drain it and fail closed immediately (<300ms)!
            let t0 = Instant::now();
            emit_lid_changed(&server, ":1.10", true).await;
            wait_for_state(&states, LidState::Closed).await;
            assert_eq!(recv_sync_async(&rrx).await, LidState::Closed);
            assert!(
                t0.elapsed() < Duration::from_millis(500),
                "signal draining stalled behind in-flight Properties.Get ({:?})",
                t0.elapsed()
            );

            let _ = shut_tx.send(true);
            let _ = task.await;
            srv_task.abort();
        });
    }

    #[test]
    fn transient_properties_get_failure_recovers_via_backoff_retry() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
            let (client, _server, bus_state) = start_p2p_mock_bus(MockBusState {
                owner: Some(":1.10".into()),
                lid_closed: None, // Initial Properties.Get returns D-Bus Error!
            })
            .await;

            let states: Arc<Mutex<Vec<LidState>>> = Arc::new(Mutex::new(Vec::new()));
            let states_cb = Arc::clone(&states);
            let (_refresh_tx, mut refresh_rx) = mpsc::channel(8);
            let (shut_tx, mut shut_rx) = watch::channel(false);
            let (init_tx, init_rx) = std_mpsc::sync_channel(1);

            let task = tokio::spawn(async move {
                let mut refresh_closed = false;
                let mut init_tx = Some(init_tx);
                let _ = run_lid_watcher_session(
                    client,
                    &move |s| states_cb.lock().unwrap().push(s),
                    &mut refresh_rx,
                    &mut refresh_closed,
                    &mut shut_rx,
                    &mut |st| {
                        if let Some(tx) = init_tx.take() {
                            let _ = tx.send(st);
                        }
                    },
                    &mut || {},
                    &|_| {},
                    Duration::from_millis(500),
                    Duration::from_millis(60),
                )
                .await;
            });

            assert_eq!(recv_sync_async(&init_rx).await, LidState::Unknown);

            // Now logind recovers without emitting any signal -> backoff retry recovers Open!
            bus_state.lock().unwrap().lid_closed = Some(false);
            wait_for_state(&states, LidState::Open).await;

            let _ = shut_tx.send(true);
            let _ = task.await;
        });
    }

    #[test]
    fn startup_shutdown_interrupts_hung_handshake_promptly() {
        let dir = std::env::temp_dir().join(format!(
            "rouge-bio-hung-bus-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sock_path = dir.join("bus");

        let listener = std::os::unix::net::UnixListener::bind(&sock_path).unwrap();
        let accepted = Arc::new((Mutex::new(false), Condvar::new()));
        let acc_bg = Arc::clone(&accepted);
        let server_thread = thread::spawn(move || {
            // Accept connection and never reply so SASL handshake hangs.
            let _conn = listener.accept().ok();
            {
                let mut g = acc_bg.0.lock().unwrap();
                *g = true;
                acc_bg.1.notify_all();
            }
            thread::sleep(Duration::from_secs(2));
        });

        let handle = spawn_socket_lid_watcher(&sock_path, |_| {}, |_| {}).unwrap();
        {
            let mut g = accepted.0.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !*g && Instant::now() < deadline {
                let (ng, _) = accepted
                    .1
                    .wait_timeout(g, Duration::from_millis(50))
                    .unwrap();
                g = ng;
            }
            assert!(*g, "watcher did not connect to hung test socket");
        }

        let t0 = Instant::now();
        handle.shutdown_and_join();
        assert!(
            t0.elapsed() < Duration::from_millis(500),
            "shutdown_and_join hung on startup handshake ({:?})",
            t0.elapsed()
        );

        let _ = server_thread.join();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unix_socket_reconnect_recovers_after_disconnect_and_answers_refresh_unknown_while_down() {
        let dir = std::env::temp_dir().join(format!(
            "rouge-bio-reconnect-bus-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sock_path = dir.join("bus");

        let spawn_mock_unix_dbus_server = |path: PathBuf, lid_closed: bool| {
            let (stop_tx, mut stop_rx) = tokio::sync::oneshot::channel::<()>();
            let (bound_tx, bound_rx) = std_mpsc::sync_channel::<()>(1);
            let t = thread::spawn(move || {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_io()
                    .enable_time()
                    .build()
                    .unwrap();
                rt.block_on(async move {
                    let _ = std::fs::remove_file(&path);
                    let listener = tokio::net::UnixListener::bind(&path).unwrap();
                    let _ = bound_tx.send(());
                    let Ok((sock, _)) = listener.accept().await else {
                        return;
                    };
                    let server = zbus::connection::Builder::unix_stream(sock)
                        .server(zbus::Guid::generate())
                        .unwrap()
                        .p2p()
                        .build()
                        .await
                        .unwrap();
                    let mut incoming = MessageStream::from(&server);
                    loop {
                        tokio::select! {
                            _ = &mut stop_rx => break,
                            maybe_msg = incoming.next() => {
                                let Some(Ok(msg)) = maybe_msg else { break };
                                if msg.message_type() != MessageType::MethodCall {
                                    continue;
                                }
                                let header = msg.header();
                                let member = header.member().map(|m| m.as_str()).unwrap_or("");
                                match member {
                                    "Hello" => {
                                        let m = zbus::Message::method_return(&header)
                                            .unwrap()
                                            .sender(DBUS_SERVICE)
                                            .unwrap()
                                            .build(&":1.42")
                                            .unwrap();
                                        let _ = server.send(&m).await;
                                    }
                                    "AddMatch" => {
                                        let m = zbus::Message::method_return(&header)
                                            .unwrap()
                                            .sender(DBUS_SERVICE)
                                            .unwrap()
                                            .build(&())
                                            .unwrap();
                                        let _ = server.send(&m).await;
                                    }
                                    "GetNameOwner" => {
                                        let m = zbus::Message::method_return(&header)
                                            .unwrap()
                                            .sender(DBUS_SERVICE)
                                            .unwrap()
                                            .build(&":1.10")
                                            .unwrap();
                                        let _ = server.send(&m).await;
                                    }
                                    "Get" => {
                                        let m = zbus::Message::method_return(&header)
                                            .unwrap()
                                            .sender(":1.10")
                                            .unwrap()
                                            .build(&Value::Bool(lid_closed))
                                            .unwrap();
                                        let _ = server.send(&m).await;
                                    }
                                    _ => {
                                        let m = zbus::Message::error(
                                            &header,
                                            "org.freedesktop.DBus.Error.UnknownMethod",
                                        )
                                        .unwrap()
                                        .sender(DBUS_SERVICE)
                                        .unwrap()
                                        .build(&member)
                                        .unwrap();
                                        let _ = server.send(&m).await;
                                    }
                                }
                            }
                        }
                    }
                    drop(incoming);
                    let _ = server.close().await;
                    drop(listener);
                    let _ = std::fs::remove_file(&path);
                });
            });
            bound_rx.recv_timeout(Duration::from_secs(2)).unwrap();
            (stop_tx, t)
        };

        // Server #1 serves LidClosed = false -> watcher reaches Open.
        let (stop1, srv1) = spawn_mock_unix_dbus_server(sock_path.clone(), false);
        let latest = Arc::new(Mutex::new(LidState::Unknown));
        let latest_cb = Arc::clone(&latest);
        let handle = spawn_socket_lid_watcher(
            &sock_path,
            move |st| *latest_cb.lock().unwrap() = st,
            |_| {},
        )
        .unwrap();
        let refresher = handle.refresher();
        assert_eq!(handle.wait_initial(Duration::from_secs(3)), LidState::Open);
        assert_eq!(*latest.lock().unwrap(), LidState::Open);

        // Server #1 disconnects -> state drops to Unknown and refresher returns
        // Unknown immediately without hanging!
        let _ = stop1.send(());
        srv1.join().unwrap();

        let deadline = Instant::now() + Duration::from_secs(2);
        while *latest.lock().unwrap() != LidState::Unknown && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(*latest.lock().unwrap(), LidState::Unknown);

        let t_ref = Instant::now();
        assert_eq!(refresher(), LidState::Unknown);
        assert!(
            t_ref.elapsed() < Duration::from_millis(500),
            "refresher hung while bus was disconnected ({:?})",
            t_ref.elapsed()
        );

        // Server #2 binds the same socket path and serves LidClosed = false ->
        // automatic reconnect recovers Open without restarting the watcher!
        let (stop2, srv2) = spawn_mock_unix_dbus_server(sock_path.clone(), false);
        let deadline = Instant::now() + Duration::from_secs(4);
        while *latest.lock().unwrap() != LidState::Open && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(
            *latest.lock().unwrap(),
            LidState::Open,
            "watcher failed to reconnect automatically after server #2 bound the socket"
        );
        assert_eq!(refresher(), LidState::Open);

        handle.shutdown_and_join();
        let _ = stop2.send(());
        let _ = srv2.join();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pending_deadline_drain_preserves_newly_spawned_pending_get() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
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

            let mut client_stream = MessageStream::from(&client);
            let mut server_stream = MessageStream::from(&server);
            let (_shut_tx, mut shut_rx) = watch::channel(false);

            let events: Arc<Mutex<Vec<&'static str>>> = Arc::new(Mutex::new(Vec::new()));
            let ev_cb = Arc::clone(&events);
            let on_state = move |st: LidState| {
                let tag = match st {
                    LidState::Open => "state:open",
                    LidState::Closed => "state:closed",
                    LidState::Unknown => "state:unknown",
                };
                ev_cb.lock().unwrap().push(tag);
            };
            let mut initial_results: Vec<LidState> = Vec::new();

            // Case A: P1 to :1.10 times out while NameOwnerChanged("", ":1.11") is
            // already buffered in `client_stream`. The drain loop spawns P2 for :1.11
            // and MUST preserve P2 rather than discarding it!
            let owner1 = OwnedUniqueName::try_from(":1.10".to_string()).unwrap();
            let mut current_owner = Some(owner1.clone());
            let mut p1 = start_properties_get(
                &client,
                owner1,
                true,
                Duration::from_secs(3),
                &mut shut_rx,
            )
            .await
            .unwrap();
            let p1_serial = p1.serial;
            let (w1_tx, w1_rx) = std_mpsc::sync_channel(1);
            p1.waiter = Some(w1_tx);
            let mut pending_get = Some(p1);
            let mut retry_at = None;
            let mut retry_backoff = Duration::from_millis(250);

            // Server consumes P1 without replying, then emits NameOwnerChanged -> :1.11.
            let p1_req = server_stream.next().await.unwrap().unwrap();
            assert_eq!(p1_req.header().member().map(|m| m.as_str()), Some("Get"));
            emit_owner_changed(&server, DBUS_SERVICE, ":1.10", ":1.11").await;
            // Give zbus's reader task a moment to buffer NameOwnerChanged into client_stream.
            tokio::time::sleep(Duration::from_millis(30)).await;

            handle_pending_get_timeout(
                &client,
                &mut client_stream,
                &mut current_owner,
                &mut pending_get,
                &mut retry_at,
                &mut retry_backoff,
                &on_state,
                &mut |st| initial_results.push(st),
                &mut shut_rx,
                Duration::from_secs(3),
                Duration::from_millis(250),
            )
            .await
            .unwrap();

            // P1's waiter must receive Unknown (after on_state(Unknown) ran).
            assert_eq!(w1_rx.try_recv().unwrap(), LidState::Unknown);
            assert_eq!(events.lock().unwrap().last().copied(), Some("state:unknown"));
            // P2 MUST still be active with a brand-new serial and owner :1.11!
            let p2_ref = pending_get
                .as_ref()
                .expect("newly spawned PendingGet P2 was discarded by pending_deadline drain!");
            assert_ne!(p2_ref.serial, p1_serial);
            assert_eq!(p2_ref.owner.as_str(), ":1.11");
            assert!(p2_ref.is_initial);
            assert!(retry_at.is_none());
            assert!(initial_results.is_empty());

            // Server receives P2 and replies LidClosed=false -> resolves cleanly to Open!
            let p2_req = server_stream.next().await.unwrap().unwrap();
            assert_eq!(p2_req.header().member().map(|m| m.as_str()), Some("Get"));
            let p2_reply = zbus::Message::method_return(&p2_req.header())
                .unwrap()
                .sender(":1.11")
                .unwrap()
                .build(&Value::Bool(false))
                .unwrap();
            server.send(&p2_reply).await.unwrap();

            let reply_msg = client_stream.next().await.unwrap().unwrap();
            handle_stream_message(
                reply_msg,
                &client,
                &mut current_owner,
                &mut pending_get,
                &mut retry_at,
                &mut retry_backoff,
                &on_state,
                &mut |st| initial_results.push(st),
                &mut shut_rx,
                Duration::from_secs(3),
                Duration::from_millis(250),
            )
            .await
            .unwrap();
            assert!(pending_get.is_none());
            assert_eq!(events.lock().unwrap().last().copied(), Some("state:open"));
            assert_eq!(initial_results, vec![LidState::Open]);

            // Case B: P3 times out with only a stale PropertiesChanged(false) buffered ->
            // stale signal is ignored, P3 times out cleanly to Unknown, and retry_at is set.
            let owner2 = current_owner.clone().unwrap();
            let mut p3 = start_properties_get(
                &client,
                owner2,
                false,
                Duration::from_secs(3),
                &mut shut_rx,
            )
            .await
            .unwrap();
            let (w3_tx, w3_rx) = std_mpsc::sync_channel(1);
            p3.waiter = Some(w3_tx);
            pending_get = Some(p3);
            let _ = server_stream.next().await.unwrap().unwrap();
            emit_lid_changed(&server, ":1.11", false).await;
            tokio::time::sleep(Duration::from_millis(30)).await;

            handle_pending_get_timeout(
                &client,
                &mut client_stream,
                &mut current_owner,
                &mut pending_get,
                &mut retry_at,
                &mut retry_backoff,
                &on_state,
                &mut |st| initial_results.push(st),
                &mut shut_rx,
                Duration::from_secs(3),
                Duration::from_millis(250),
            )
            .await
            .unwrap();

            assert!(pending_get.is_none());
            assert_eq!(w3_rx.try_recv().unwrap(), LidState::Unknown);
            assert_eq!(events.lock().unwrap().last().copied(), Some("state:unknown"));
            assert!(retry_at.is_some());
        });
    }

    #[test]
    fn transient_get_name_owner_error_and_malformed_reply_trigger_retry_unlike_name_has_no_owner() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();

        // Part A: Transient GetNameOwner error (not NameHasNoOwner) and malformed
        // MethodReturn body MUST return Err from run_lid_watcher_with_conn.
        for malformed in [false, true] {
            rt.block_on(async move {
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

                let srv = server.clone();
                let srv_task = tokio::spawn(async move {
                    let mut incoming = MessageStream::from(&srv);
                    while let Some(Ok(msg)) = incoming.next().await {
                        if msg.message_type() != MessageType::MethodCall {
                            continue;
                        }
                        let header = msg.header();
                        match header.member().map(|m| m.as_str()).unwrap_or("") {
                            "AddMatch" => {
                                let m = zbus::Message::method_return(&header)
                                    .unwrap()
                                    .sender(DBUS_SERVICE)
                                    .unwrap()
                                    .build(&())
                                    .unwrap();
                                let _ = srv.send(&m).await;
                            }
                            "GetNameOwner" => {
                                if malformed {
                                    let m = zbus::Message::method_return(&header)
                                        .unwrap()
                                        .sender(DBUS_SERVICE)
                                        .unwrap()
                                        .build(&"not-a-unique-name")
                                        .unwrap();
                                    let _ = srv.send(&m).await;
                                } else {
                                    let m = zbus::Message::error(
                                        &header,
                                        "org.freedesktop.DBus.Error.Failed",
                                    )
                                    .unwrap()
                                    .sender(DBUS_SERVICE)
                                    .unwrap()
                                    .build(&"transient broker error")
                                    .unwrap();
                                    let _ = srv.send(&m).await;
                                }
                            }
                            _ => {}
                        }
                    }
                });

                let (_rtx, rrx) = mpsc::channel(8);
                let (_stx, srx) = watch::channel(false);
                let res = run_lid_watcher_with_conn(client, |_| {}, rrx, srx, None, &|_| {}).await;
                assert!(
                    res.is_err(),
                    "transient GetNameOwner failure (malformed={malformed}) must return Err to trigger reconnect retry"
                );
                srv_task.abort();
            });
        }

        // Part B: End-to-end recovery via spawn_socket_lid_watcher when the first
        // connection's GetNameOwner returns a transient error and the reconnect succeeds.
        let dir = std::env::temp_dir().join(format!(
            "rouge-bio-getowner-retry-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sock_path = dir.join("bus");

        let (bound_tx, bound_rx) = std_mpsc::sync_channel::<()>(1);
        let (stop_tx, mut stop_rx) = tokio::sync::oneshot::channel::<()>();
        let sock_bg = sock_path.clone();
        let srv_thread = thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_io()
                .enable_time()
                .build()
                .unwrap();
            rt.block_on(async move {
                let listener = tokio::net::UnixListener::bind(&sock_bg).unwrap();
                let _ = bound_tx.send(());
                let mut attempt = 0usize;
                loop {
                    let sock = tokio::select! {
                        _ = &mut stop_rx => break,
                        res = listener.accept() => match res {
                            Ok((s, _)) => s,
                            Err(_) => break,
                        },
                    };
                    attempt += 1;
                    let server = zbus::connection::Builder::unix_stream(sock)
                        .server(zbus::Guid::generate())
                        .unwrap()
                        .p2p()
                        .build()
                        .await
                        .unwrap();
                    let mut incoming = MessageStream::from(&server);
                    loop {
                        tokio::select! {
                            _ = &mut stop_rx => return,
                            maybe_msg = incoming.next() => {
                                let Some(Ok(msg)) = maybe_msg else { break };
                                if msg.message_type() != MessageType::MethodCall {
                                    continue;
                                }
                                let header = msg.header();
                                match header.member().map(|m| m.as_str()).unwrap_or("") {
                                    "Hello" => {
                                        let m = zbus::Message::method_return(&header)
                                            .unwrap()
                                            .sender(DBUS_SERVICE)
                                            .unwrap()
                                            .build(&":1.42")
                                            .unwrap();
                                        let _ = server.send(&m).await;
                                    }
                                    "AddMatch" => {
                                        let m = zbus::Message::method_return(&header)
                                            .unwrap()
                                            .sender(DBUS_SERVICE)
                                            .unwrap()
                                            .build(&())
                                            .unwrap();
                                        let _ = server.send(&m).await;
                                    }
                                    "GetNameOwner" => {
                                        if attempt == 1 {
                                            let m = zbus::Message::error(
                                                &header,
                                                "org.freedesktop.DBus.Error.LimitsExceeded",
                                            )
                                            .unwrap()
                                            .sender(DBUS_SERVICE)
                                            .unwrap()
                                            .build(&"transient")
                                            .unwrap();
                                            let _ = server.send(&m).await;
                                        } else {
                                            let m = zbus::Message::method_return(&header)
                                                .unwrap()
                                                .sender(DBUS_SERVICE)
                                                .unwrap()
                                                .build(&":1.10")
                                                .unwrap();
                                            let _ = server.send(&m).await;
                                        }
                                    }
                                    "Get" => {
                                        let m = zbus::Message::method_return(&header)
                                            .unwrap()
                                            .sender(":1.10")
                                            .unwrap()
                                            .build(&Value::Bool(false))
                                            .unwrap();
                                        let _ = server.send(&m).await;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            });
        });
        bound_rx.recv_timeout(Duration::from_secs(2)).unwrap();

        let latest = Arc::new(Mutex::new(LidState::Unknown));
        let latest_cb = Arc::clone(&latest);
        let handle = spawn_socket_lid_watcher(
            &sock_path,
            move |st| *latest_cb.lock().unwrap() = st,
            |_| {},
        )
        .unwrap();

        let deadline = Instant::now() + Duration::from_secs(4);
        while *latest.lock().unwrap() != LidState::Open && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(
            *latest.lock().unwrap(),
            LidState::Open,
            "transient GetNameOwner error must trigger reconnect retry and recover Open"
        );

        handle.shutdown_and_join();
        let _ = stop_tx.send(());
        let _ = srv_thread.join();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn spoofed_error_and_startup_replies_are_ignored() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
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

            let srv = server.clone();
            let srv_task = tokio::spawn(async move {
                let mut incoming = MessageStream::from(&srv);
                let mut get_count = 0usize;
                while let Some(Ok(msg)) = incoming.next().await {
                    if msg.message_type() != MessageType::MethodCall {
                        continue;
                    }
                    let header = msg.header();
                    match header.member().map(|m| m.as_str()).unwrap_or("") {
                        "AddMatch" => {
                            let m = zbus::Message::method_return(&header)
                                .unwrap()
                                .sender(DBUS_SERVICE)
                                .unwrap()
                                .build(&())
                                .unwrap();
                            let _ = srv.send(&m).await;
                        }
                        "GetNameOwner" => {
                            // Inject a spoofed GetNameOwner reply from :1.99 first!
                            let spoof = zbus::Message::method_return(&header)
                                .unwrap()
                                .sender(":1.99")
                                .unwrap()
                                .build(&":1.99")
                                .unwrap();
                            let _ = srv.send(&spoof).await;
                            // Then send the genuine broker reply for :1.10.
                            let legit = zbus::Message::method_return(&header)
                                .unwrap()
                                .sender(DBUS_SERVICE)
                                .unwrap()
                                .build(&":1.10")
                                .unwrap();
                            let _ = srv.send(&legit).await;
                        }
                        "Get" => {
                            get_count += 1;
                            if get_count == 1 {
                                // Inject a spoofed Error from :1.99 first, then real Open from :1.10.
                                let spoof_err = zbus::Message::error(
                                    &header,
                                    "org.freedesktop.DBus.Error.Failed",
                                )
                                .unwrap()
                                .sender(":1.99")
                                .unwrap()
                                .build(&"spoofed error")
                                .unwrap();
                                let _ = srv.send(&spoof_err).await;
                                let legit = zbus::Message::method_return(&header)
                                    .unwrap()
                                    .sender(":1.10")
                                    .unwrap()
                                    .build(&Value::Bool(false))
                                    .unwrap();
                                let _ = srv.send(&legit).await;
                            } else {
                                // Broker-originated Error from org.freedesktop.DBus MUST be honored!
                                let broker_err = zbus::Message::error(
                                    &header,
                                    "org.freedesktop.DBus.Error.NoReply",
                                )
                                .unwrap()
                                .sender(DBUS_SERVICE)
                                .unwrap()
                                .build(&"broker timeout")
                                .unwrap();
                                let _ = srv.send(&broker_err).await;
                            }
                        }
                        _ => {}
                    }
                }
            });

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

            // Spoofed GetNameOwner and spoofed Error from :1.99 were ignored -> Open!
            assert_eq!(recv_sync_async(&init_rx).await, LidState::Open);

            // Legit broker Error on refresh MUST fail closed to Unknown, and
            // on_state(Unknown) MUST have already run before waiter receives Unknown!
            let (rtx, rrx) = std_mpsc::sync_channel(1);
            refresh_tx.send(rtx).await.unwrap();
            assert_eq!(recv_sync_async(&rrx).await, LidState::Unknown);
            assert_eq!(*states.lock().unwrap().last().unwrap(), LidState::Unknown);

            let _ = shut_tx.send(true);
            let _ = task.await;
            srv_task.abort();
        });
    }

    fn thread_cpu_time_ns() -> u64 {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        #[cfg(target_os = "linux")]
        let clock = libc::CLOCK_THREAD_CPUTIME_ID;
        #[cfg(not(target_os = "linux"))]
        let clock = libc::CLOCK_MONOTONIC;
        // SAFETY: valid timespec pointer.
        if unsafe { libc::clock_gettime(clock, &mut ts) } == 0 {
            (ts.tv_sec as u64)
                .saturating_mul(1_000_000_000)
                .saturating_add(ts.tv_nsec as u64)
        } else {
            0
        }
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
