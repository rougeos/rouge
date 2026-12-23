// SPDX-License-Identifier: MIT
//! D-Bus daemon event loop (`run_daemon`), plus an embedded UNIX-socket test
//! broker and end-to-end self-test strictly gated behind `#[cfg(feature = "mock")]`.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::auth::{LinuxDbusPeerResolver, PeerResolver};
use crate::backend::BiometricsBackend;
use crate::biometrics::{BiometricsService, SignalSink, BIOMETRICS_BUS_NAME};
use crate::dbus::{
    BodyDecision, DbusAddress, DbusConnection, DbusError, DbusValue, MessageType, RecvOutcome,
    DBUS_NAME_FLAG_DO_NOT_QUEUE, DBUS_NAME_FLAG_REPLACE_EXISTING,
    DBUS_REQUEST_NAME_REPLY_ALREADY_OWNER, DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER,
    DBUS_SERVICE_DBUS, FLAG_NO_REPLY_EXPECTED,
};

static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);

extern "C" fn handle_termination_signal(_sig: core::ffi::c_int) {
    SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);
}

/// Installs non-restarting `SIGTERM` and `SIGINT` handlers so the daemon exits
/// cleanly with status `0` on graceful stop while unexpected bus disconnects
/// still return `Err(DbusError::Io(..))` (triggering `Restart=on-failure`).
pub fn install_signal_handlers() {
    const SIGINT: core::ffi::c_int = 2;
    const SIGTERM: core::ffi::c_int = 15;
    extern "C" {
        fn signal(sig: core::ffi::c_int, handler: extern "C" fn(core::ffi::c_int)) -> usize;
        fn siginterrupt(sig: core::ffi::c_int, flag: core::ffi::c_int) -> core::ffi::c_int;
    }
    // SAFETY: `handle_termination_signal` performs only a single async-signal-safe atomic store.
    unsafe {
        let _ = signal(SIGINT, handle_termination_signal);
        let _ = siginterrupt(SIGINT, 1);
        let _ = signal(SIGTERM, handle_termination_signal);
        let _ = siginterrupt(SIGTERM, 1);
    }
}

/// Connects `rouge-biometrics-apple` to `addr` (using a dedicated control
/// connection for `org.freedesktop.DBus` peer credential queries), claims
/// `io.rouge.Biometrics`, subscribes to `NameOwnerChanged`, and serves requests.
pub fn run_daemon(
    addr: &DbusAddress,
    backend: Arc<dyn BiometricsBackend>,
) -> Result<(), DbusError> {
    let mut control = DbusConnection::connect(addr)?;
    let _ = control.set_io_timeouts(Some(Duration::from_secs(10)));
    let resolver: Arc<dyn PeerResolver> = Arc::new(LinuxDbusPeerResolver::new(control));
    run_daemon_with_resolver(addr, backend, resolver)
}

/// Runs the daemon with a caller-supplied `PeerResolver`.
///
/// Uses one unified checked/draining reader from the very first byte after
/// SASL `BEGIN`: `Hello` and `AddMatch` use the checked control reader, then
/// `RequestName` is sent asynchronously and its reply is handled directly
/// inside the checked service loop with zero buffering.
pub fn run_daemon_with_resolver(
    addr: &DbusAddress,
    backend: Arc<dyn BiometricsBackend>,
    resolver: Arc<dyn PeerResolver>,
) -> Result<(), DbusError> {
    // Do NOT negotiate UNIX FD passing on the main service connection so dbus-daemon
    // itself rejects FD-bearing messages before they reach the daemon (only the control
    // connection negotiates UNIX FD passing for GetConnectionCredentials ProcessFD).
    let mut conn = DbusConnection::connect_without_unix_fd(addr)?;
    conn.add_match(
        "type='signal',sender='org.freedesktop.DBus',interface='org.freedesktop.DBus',member='NameOwnerChanged'",
    )?;
    let req_serial = conn.send_request_name(
        BIOMETRICS_BUS_NAME,
        DBUS_NAME_FLAG_REPLACE_EXISTING | DBUS_NAME_FLAG_DO_NOT_QUEUE,
    )?;

    let writer = conn.split_writer()?;
    let mut service = BiometricsService::new(backend, resolver, SignalSink::Writer(writer));
    let res = run_service_loop_inner(&mut conn, &mut service, Some(req_serial));
    service.shutdown_worker();
    res
}

/// Runs the message dispatch loop on an already-connected & name-owned `DbusConnection`.
///
/// Stream-aligned malformed, oversized, or wrong-signature messages are drained,
/// logged sparingly (first + 1-in-100), answered with an error reply when valid
/// serial/sender headers exist, and NEVER terminate the daemon loop.
///
/// Unexpected bus disconnects return `Err(DbusError::Io(..))` so the process
/// exits non-zero (allowing systemd `Restart=on-failure`), whereas `SIGTERM` /
/// `SIGINT` return `Ok(())`.
pub fn run_service_loop(
    conn: &mut DbusConnection,
    service: &mut BiometricsService,
) -> Result<(), DbusError> {
    run_service_loop_inner(conn, service, None)
}

fn run_service_loop_inner(
    conn: &mut DbusConnection,
    service: &mut BiometricsService,
    mut pending_request_name: Option<u32>,
) -> Result<(), DbusError> {
    let mut rejected_count: u64 = 0;

    loop {
        if service.writer_failed() {
            return Err(DbusError::Io(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "D-Bus writer transport failed",
            )));
        }
        if SHUTDOWN_REQUESTED.load(Ordering::SeqCst) {
            return Ok(());
        }
        let mut matched_request_name = false;
        match conn.recv_checked_interruptible(&SHUTDOWN_REQUESTED, |hdr| {
            if let Some(req_serial) = pending_request_name {
                let is_reply = matches!(
                    hdr.msg_type,
                    MessageType::MethodReturn | MessageType::Error
                );
                if is_reply
                    && hdr.reply_serial == Some(req_serial)
                    && hdr.sender.as_deref() == Some(DBUS_SERVICE_DBUS)
                {
                    matched_request_name = true;
                    return BodyDecision::Decode;
                }
            }
            service.precheck_header(hdr)
        }) {
            Ok(RecvOutcome::Message(msg)) => {
                if matched_request_name {
                    pending_request_name = None;
                    match msg.msg_type {
                        MessageType::MethodReturn => {
                            let reply = msg.body.first().and_then(DbusValue::as_u32).ok_or_else(
                                || DbusError::Protocol("RequestName reply missing uint32".into()),
                            )?;
                            if reply != DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER
                                && reply != DBUS_REQUEST_NAME_REPLY_ALREADY_OWNER
                            {
                                return Err(DbusError::Protocol(format!(
                                    "failed to acquire bus name {BIOMETRICS_BUS_NAME} (reply={reply})"
                                )));
                            }
                        }
                        MessageType::Error => {
                            let name = msg.error_name.unwrap_or_else(|| {
                                "org.freedesktop.DBus.Error.Failed".to_string()
                            });
                            let message = msg
                                .body
                                .first()
                                .and_then(DbusValue::as_str)
                                .unwrap_or("")
                                .to_string();
                            return Err(DbusError::RemoteError { name, message });
                        }
                        _ => {}
                    }
                } else {
                    service.handle_message(&msg);
                    if service.writer_failed() {
                        return Err(DbusError::Io(io::Error::new(
                            io::ErrorKind::BrokenPipe,
                            "D-Bus writer transport failed",
                        )));
                    }
                }
            }
            Ok(RecvOutcome::Discarded) => {}
            Ok(RecvOutcome::Rejected {
                serial,
                sender,
                flags,
                error_name,
                detail,
            }) => {
                if matched_request_name {
                    return Err(DbusError::Protocol(format!(
                        "failed to decode RequestName reply: {detail}"
                    )));
                }
                rejected_count += 1;
                if rejected_count == 1 || rejected_count % 100 == 0 {
                    eprintln!(
                        "rouge-biometrics-apple: rejected message (count={rejected_count}): {error_name}: {detail}"
                    );
                }
                if let Some(reply_serial) = serial {
                    if (flags & FLAG_NO_REPLY_EXPECTED) == 0 {
                        service.reply_rejected(reply_serial, sender.as_deref(), error_name, &detail);
                        if service.writer_failed() {
                            return Err(DbusError::Io(io::Error::new(
                                io::ErrorKind::BrokenPipe,
                                "D-Bus writer transport failed",
                            )));
                        }
                    }
                }
            }
            Err(DbusError::Io(e))
                if e.kind() == io::ErrorKind::Interrupted
                    && SHUTDOWN_REQUESTED.load(Ordering::SeqCst) =>
            {
                return Ok(());
            }
            Err(DbusError::MessageTooLarge {
                serial,
                sender,
                flags,
                total_bytes,
            }) => {
                rejected_count += 1;
                if rejected_count == 1 || rejected_count % 100 == 0 {
                    eprintln!(
                        "rouge-biometrics-apple: rejected oversized message (count={rejected_count}, bytes={total_bytes})"
                    );
                }
                if let Some(reply_serial) = serial {
                    if (flags & FLAG_NO_REPLY_EXPECTED) == 0 {
                        service.reply_rejected(
                            reply_serial,
                            sender.as_deref(),
                            "org.freedesktop.DBus.Error.LimitsExceeded",
                            "incoming message exceeds size limit",
                        );
                        if service.writer_failed() {
                            return Err(DbusError::Io(io::Error::new(
                                io::ErrorKind::BrokenPipe,
                                "D-Bus writer transport failed",
                            )));
                        }
                    }
                }
            }
            Err(
                e @ (DbusError::Protocol(_)
                | DbusError::InvalidSignature(_)
                | DbusError::InvalidObjectPath(_)),
            ) => {
                rejected_count += 1;
                if rejected_count == 1 || rejected_count % 100 == 0 {
                    eprintln!(
                        "rouge-biometrics-apple: rejected malformed message (count={rejected_count}): {e}"
                    );
                }
            }
            Err(e) => return Err(e),
        }
    }
}

// ============================================================================
// Mock D-Bus Broker & End-to-End Self-Test (strictly `feature = "mock"` ONLY)
// ============================================================================

#[cfg(feature = "mock")]
pub mod mock_broker {
    use std::collections::HashMap;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use crate::auth::{MockPeerResolver, PeerIdentity};
    use crate::backend::mock::{MockBiometricsBackend, MockVerifyOutcome};
    use crate::biometrics::{
        BIOMETRICS_BUS_NAME, BIOMETRICS_INTERFACE, BIOMETRICS_OBJECT_PATH,
        ERR_PERMISSION_DENIED,
    };
    use crate::dbus::{
        read_message, sasl_server_authenticate, write_message, DbusAddress, DbusConnection,
        DbusError, DbusMessage, DbusValue, MessageType, DBUS_INTERFACE_DBUS,
        DBUS_INTERFACE_INTROSPECTABLE, DBUS_PATH_DBUS, DBUS_REQUEST_NAME_REPLY_ALREADY_OWNER,
        DBUS_REQUEST_NAME_REPLY_EXISTS, DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER, DBUS_SERVICE_DBUS,
    };

    use super::run_daemon_with_resolver;

    struct PeerEntry {
        writer: Arc<Mutex<UnixStream>>,
        uid: u32,
        pid: u32,
    }

    struct BrokerState {
        peers: HashMap<String, PeerEntry>,
        well_known: HashMap<String, String>,
        next_conn_id: u32,
    }

    /// Minimal multi-client UNIX-socket D-Bus broker for mock/integration testing.
    pub struct MockDbusBroker {
        pub addr: DbusAddress,
        shutdown: Arc<AtomicBool>,
        state: Arc<Mutex<BrokerState>>,
        accept_thread: Option<thread::JoinHandle<()>>,
    }

    impl MockDbusBroker {
        pub fn start(addr: DbusAddress) -> Result<Self, DbusError> {
            let listener = addr.bind()?;
            let shutdown = Arc::new(AtomicBool::new(false));
            let state = Arc::new(Mutex::new(BrokerState {
                peers: HashMap::new(),
                well_known: HashMap::new(),
                next_conn_id: 1,
            }));
            let broker_serial = Arc::new(AtomicU32::new(1));

            let th_shutdown = Arc::clone(&shutdown);
            let th_state = Arc::clone(&state);
            let th_serial = Arc::clone(&broker_serial);

            let accept_thread = thread::spawn(move || {
                accept_loop(listener, th_shutdown, th_state, th_serial);
            });

            Ok(Self {
                addr,
                shutdown,
                state,
                accept_thread: Some(accept_thread),
            })
        }

        pub fn shutdown(mut self) {
            self.shutdown.store(true, Ordering::SeqCst);
            let _ = self.addr.connect();
            let peers: Vec<Arc<Mutex<UnixStream>>> = {
                let st = self.state.lock().unwrap();
                st.peers.values().map(|p| Arc::clone(&p.writer)).collect()
            };
            for p in peers {
                if let Ok(s) = p.lock() {
                    let _ = s.shutdown(std::net::Shutdown::Both);
                }
            }
            if let Some(h) = self.accept_thread.take() {
                let _ = h.join();
            }
            if let DbusAddress::UnixPath(ref p) = self.addr {
                let _ = std::fs::remove_file(p);
            }
        }
    }

    impl Drop for MockDbusBroker {
        fn drop(&mut self) {
            self.shutdown.store(true, Ordering::SeqCst);
            let _ = self.addr.connect();
            if let DbusAddress::UnixPath(ref p) = self.addr {
                let _ = std::fs::remove_file(p);
            }
        }
    }

    fn accept_loop(
        listener: UnixListener,
        shutdown: Arc<AtomicBool>,
        state: Arc<Mutex<BrokerState>>,
        broker_serial: Arc<AtomicU32>,
    ) {
        for incoming in listener.incoming() {
            if shutdown.load(Ordering::SeqCst) {
                break;
            }
            let Ok(stream) = incoming else {
                break;
            };
            if shutdown.load(Ordering::SeqCst) {
                break;
            }
            let st = Arc::clone(&state);
            let ser = Arc::clone(&broker_serial);
            thread::spawn(move || {
                handle_broker_client(stream, st, ser);
            });
        }
    }

    fn handle_broker_client(
        mut read_stream: UnixStream,
        state: Arc<Mutex<BrokerState>>,
        broker_serial: Arc<AtomicU32>,
    ) {
        const GUID: &str = "726f75676562696f6d65747269637331";
        let Ok(client_uid) = sasl_server_authenticate(&mut read_stream, GUID) else {
            return;
        };
        let Ok(write_clone) = read_stream.try_clone() else {
            return;
        };
        let write_arc = Arc::new(Mutex::new(write_clone));

        let unique_name = {
            let mut st = state.lock().unwrap();
            let id = st.next_conn_id;
            st.next_conn_id += 1;
            let uname = format!(":1.{id}");
            st.peers.insert(
                uname.clone(),
                PeerEntry {
                    writer: Arc::clone(&write_arc),
                    uid: client_uid.unwrap_or(65534),
                    pid: std::process::id(),
                },
            );
            uname
        };

        loop {
            let mut msg = match read_message(&mut read_stream) {
                Ok(m) => m,
                Err(_) => break,
            };
            msg.sender = Some(unique_name.clone());

            if msg.msg_type == MessageType::MethodCall
                && msg.destination.as_deref() == Some(DBUS_SERVICE_DBUS)
            {
                let member = msg.member.as_deref().unwrap_or("");
                let serial = broker_serial.fetch_add(1, Ordering::SeqCst);
                let mut reply = match member {
                    "Hello" => DbusMessage::method_return(
                        serial,
                        msg.serial,
                        Some(&unique_name),
                        vec![DbusValue::String(unique_name.clone())],
                    ),
                    "RequestName" => {
                        let name = msg
                            .body
                            .first()
                            .and_then(DbusValue::as_str)
                            .unwrap_or("")
                            .to_string();
                        let code = {
                            let mut st = state.lock().unwrap();
                            match st.well_known.get(&name) {
                                Some(owner) if owner == &unique_name => {
                                    DBUS_REQUEST_NAME_REPLY_ALREADY_OWNER
                                }
                                Some(_) => DBUS_REQUEST_NAME_REPLY_EXISTS,
                                None => {
                                    st.well_known.insert(name, unique_name.clone());
                                    DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER
                                }
                            }
                        };
                        DbusMessage::method_return(
                            serial,
                            msg.serial,
                            Some(&unique_name),
                            vec![DbusValue::Uint32(code)],
                        )
                    }
                    "AddMatch" => DbusMessage::method_return(
                        serial,
                        msg.serial,
                        Some(&unique_name),
                        vec![],
                    ),
                    "GetNameOwner" => {
                        let name = msg
                            .body
                            .first()
                            .and_then(DbusValue::as_str)
                            .unwrap_or("");
                        let owner = {
                            let st = state.lock().unwrap();
                            if name.starts_with(':') && st.peers.contains_key(name) {
                                Some(name.to_string())
                            } else {
                                st.well_known.get(name).cloned()
                            }
                        };
                        match owner {
                            Some(o) => DbusMessage::method_return(
                                serial,
                                msg.serial,
                                Some(&unique_name),
                                vec![DbusValue::String(o)],
                            ),
                            None => DbusMessage::error_reply(
                                serial,
                                msg.serial,
                                Some(&unique_name),
                                "org.freedesktop.DBus.Error.NameHasNoOwner",
                                "Name has no owner",
                            ),
                        }
                    }
                    "GetConnectionUnixUser" => {
                        let target = msg
                            .body
                            .first()
                            .and_then(DbusValue::as_str)
                            .unwrap_or("");
                        let uid = {
                            let st = state.lock().unwrap();
                            st.peers.get(target).map(|p| p.uid)
                        };
                        match uid {
                            Some(u) => DbusMessage::method_return(
                                serial,
                                msg.serial,
                                Some(&unique_name),
                                vec![DbusValue::Uint32(u)],
                            ),
                            None => DbusMessage::error_reply(
                                serial,
                                msg.serial,
                                Some(&unique_name),
                                "org.freedesktop.DBus.Error.NameHasNoOwner",
                                "Unknown connection",
                            ),
                        }
                    }
                    "GetConnectionUnixProcessID" => {
                        let target = msg
                            .body
                            .first()
                            .and_then(DbusValue::as_str)
                            .unwrap_or("");
                        let pid = {
                            let st = state.lock().unwrap();
                            st.peers.get(target).map(|p| p.pid)
                        };
                        match pid {
                            Some(p) => DbusMessage::method_return(
                                serial,
                                msg.serial,
                                Some(&unique_name),
                                vec![DbusValue::Uint32(p)],
                            ),
                            None => DbusMessage::error_reply(
                                serial,
                                msg.serial,
                                Some(&unique_name),
                                "org.freedesktop.DBus.Error.NameHasNoOwner",
                                "Unknown connection",
                            ),
                        }
                    }
                    _ => DbusMessage::error_reply(
                        serial,
                        msg.serial,
                        Some(&unique_name),
                        "org.freedesktop.DBus.Error.UnknownMethod",
                        "Unknown broker method",
                    ),
                };
                reply.sender = Some(DBUS_SERVICE_DBUS.to_string());
                if let Ok(mut w) = write_arc.lock() {
                    let _ = write_message(&mut *w, &reply);
                }
                continue;
            }

            if msg.msg_type == MessageType::Signal {
                let targets: Vec<Arc<Mutex<UnixStream>>> = {
                    let st = state.lock().unwrap();
                    if let Some(ref dest) = msg.destination {
                        let resolved = if dest.starts_with(':') {
                            dest.clone()
                        } else {
                            st.well_known.get(dest).cloned().unwrap_or_default()
                        };
                        st.peers
                            .get(&resolved)
                            .map(|p| vec![Arc::clone(&p.writer)])
                            .unwrap_or_default()
                    } else {
                        st.peers
                            .iter()
                            .filter(|(k, _)| k.as_str() != unique_name.as_str())
                            .map(|(_, v)| Arc::clone(&v.writer))
                            .collect()
                    }
                };
                for target in targets {
                    if let Ok(mut w) = target.lock() {
                        let _ = write_message(&mut *w, &msg);
                    }
                }
                continue;
            }

            if let Some(ref dest) = msg.destination {
                let target = {
                    let st = state.lock().unwrap();
                    let resolved = if dest.starts_with(':') {
                        dest.clone()
                    } else {
                        st.well_known.get(dest).cloned().unwrap_or_default()
                    };
                    st.peers.get(&resolved).map(|p| Arc::clone(&p.writer))
                };
                if let Some(target) = target {
                    if let Ok(mut w) = target.lock() {
                        let _ = write_message(&mut *w, &msg);
                    }
                } else if msg.msg_type == MessageType::MethodCall {
                    let serial = broker_serial.fetch_add(1, Ordering::SeqCst);
                    let mut err = DbusMessage::error_reply(
                        serial,
                        msg.serial,
                        Some(&unique_name),
                        "org.freedesktop.DBus.Error.ServiceUnknown",
                        "Service not provided",
                    );
                    err.sender = Some(DBUS_SERVICE_DBUS.to_string());
                    if let Ok(mut w) = write_arc.lock() {
                        let _ = write_message(&mut *w, &err);
                    }
                }
            }
        }

        let remaining: Vec<Arc<Mutex<UnixStream>>> = {
            let mut st = state.lock().unwrap();
            st.peers.remove(&unique_name);
            st.well_known.retain(|_, v| v != &unique_name);
            st.peers.values().map(|p| Arc::clone(&p.writer)).collect()
        };
        let serial = broker_serial.fetch_add(1, Ordering::SeqCst);
        let mut sig = DbusMessage::signal(
            serial,
            DBUS_PATH_DBUS,
            DBUS_INTERFACE_DBUS,
            "NameOwnerChanged",
            vec![
                DbusValue::String(unique_name.clone()),
                DbusValue::String(unique_name),
                DbusValue::String(String::new()),
            ],
        );
        sig.sender = Some(DBUS_SERVICE_DBUS.to_string());
        for target in remaining {
            if let Ok(mut w) = target.lock() {
                let _ = write_message(&mut *w, &sig);
            }
        }
    }

    #[derive(Clone, Debug)]
    pub struct SelfTestReport {
        pub checks_passed: usize,
        pub enroll_progress_seen: usize,
        pub abstract_socket_ok: bool,
    }

    fn temp_socket(tag: &str) -> DbusAddress {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = if std::path::Path::new("/tmp").exists() {
            PathBuf::from("/tmp")
        } else {
            std::env::temp_dir()
        };
        DbusAddress::UnixPath(dir.join(format!(
            "rouge-bio-{tag}-{}-{nanos}.sock",
            std::process::id()
        )))
    }

    pub fn spawn_mock_daemon(
        addr: &DbusAddress,
        backend: Arc<MockBiometricsBackend>,
        resolver: Arc<MockPeerResolver>,
    ) -> Result<thread::JoinHandle<Result<(), DbusError>>, DbusError> {
        let d_addr = addr.clone();
        let handle = thread::spawn(move || run_daemon_with_resolver(&d_addr, backend, resolver));
        let mut probe = DbusConnection::connect(addr)?;
        for _ in 0..100 {
            if probe
                .call(
                    DBUS_SERVICE_DBUS,
                    DBUS_PATH_DBUS,
                    DBUS_INTERFACE_DBUS,
                    "GetNameOwner",
                    vec![DbusValue::String(BIOMETRICS_BUS_NAME.to_string())],
                )
                .is_ok()
            {
                return Ok(handle);
            }
            thread::sleep(Duration::from_millis(10));
        }
        Err(DbusError::Protocol(
            "timed out waiting for io.rouge.Biometrics".into(),
        ))
    }

    /// Runs an end-to-end UNIX-socket D-Bus self-test (only available with `--features mock`).
    pub fn run_self_test() -> Result<SelfTestReport, DbusError> {
        let mut checks = 0usize;
        let addr = temp_socket("selftest");
        let broker = MockDbusBroker::start(addr.clone())?;
        let mock = Arc::new(MockBiometricsBackend::new());
        let resolver = Arc::new(MockPeerResolver::new());
        let daemon = spawn_mock_daemon(&addr, Arc::clone(&mock), Arc::clone(&resolver))?;

        let mut root_conn = DbusConnection::connect_with_uid(&addr, 0)?;
        let mut user_conn = DbusConnection::connect_with_uid(&addr, 1000)?;
        resolver.insert(PeerIdentity {
            sender: root_conn.unique_name.clone(),
            uid: 0,
            pid: 1,
            is_active_seat0_user: false,
            is_sandboxed: false,
        });
        resolver.insert(PeerIdentity {
            sender: user_conn.unique_name.clone(),
            uid: 1000,
            pid: 1000,
            is_active_seat0_user: true,
            is_sandboxed: false,
        });
        checks += 1;

        // Introspect
        let xml = user_conn.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            DBUS_INTERFACE_INTROSPECTABLE,
            "Introspect",
            vec![],
        )?;
        if !xml.body[0]
            .as_str()
            .unwrap_or("")
            .contains("io.rouge.Biometrics")
        {
            return Err(DbusError::Protocol("missing io.rouge.Biometrics XML".into()));
        }
        checks += 1;

        // Non-root cannot enroll
        match user_conn.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "EnrollStart",
            vec![DbusValue::Uint32(1000), DbusValue::String("Index".into())],
        ) {
            Err(DbusError::RemoteError { ref name, .. }) if name == ERR_PERMISSION_DENIED => {}
            other => {
                return Err(DbusError::Protocol(format!(
                    "expected PermissionDenied, got {other:?}"
                )))
            }
        }
        checks += 1;

        // Root enrolls for UID 1000
        root_conn.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "EnrollStart",
            vec![DbusValue::Uint32(1000), DbusValue::String("Index".into())],
        )?;
        let mut progress_seen = 0usize;
        let enrolled_id = loop {
            let sig = root_conn.next_signal()?;
            match sig.member.as_deref() {
                Some("EnrollProgress") => progress_seen += 1,
                Some("EnrollDone") => {
                    if sig.body[0].as_str() != Some("completed") {
                        return Err(DbusError::Protocol("enroll did not complete".into()));
                    }
                    break sig.body[1].as_str().unwrap_or("").to_string();
                }
                _ => {}
            }
        };
        if enrolled_id.len() != 32 {
            return Err(DbusError::Protocol("invalid enrolled id".into()));
        }
        checks += 1;

        // Active user verifies own UID
        mock.push_verify_outcome(MockVerifyOutcome::Match(Some(enrolled_id.clone())));
        user_conn.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "VerifyStart",
            vec![DbusValue::Uint32(1000)],
        )?;
        let matched = loop {
            let sig = user_conn.next_signal()?;
            if sig.member.as_deref() == Some("VerifyResult") {
                break sig.body[1].as_bool().unwrap_or(false);
            }
        };
        if !matched {
            return Err(DbusError::Protocol("verify did not match".into()));
        }
        checks += 1;

        // Root deletes enrolled print
        root_conn.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "Delete",
            vec![DbusValue::Uint32(1000), DbusValue::String(enrolled_id)],
        )?;
        checks += 1;

        drop(user_conn);
        drop(root_conn);
        broker.shutdown();
        let _ = daemon.join();

        #[cfg(target_os = "linux")]
        let abstract_socket_ok = {
            let abs = DbusAddress::UnixAbstract(format!(
                "/rouge-biometrics-selftest-{}",
                std::process::id()
            ));
            let b = MockDbusBroker::start(abs.clone())?;
            let m = Arc::new(MockBiometricsBackend::new());
            let r = Arc::new(MockPeerResolver::with_default_root());
            let d = spawn_mock_daemon(&abs, m, r)?;
            let mut c = DbusConnection::connect_with_uid(&abs, 0)?;
            c.call(
                BIOMETRICS_BUS_NAME,
                BIOMETRICS_OBJECT_PATH,
                BIOMETRICS_INTERFACE,
                "Status",
                vec![],
            )?;
            drop(c);
            b.shutdown();
            let _ = d.join();
            checks += 1;
            true
        };
        #[cfg(not(target_os = "linux"))]
        let abstract_socket_ok = false;

        Ok(SelfTestReport {
            checks_passed: checks,
            enroll_progress_seen: progress_seen,
            abstract_socket_ok,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::auth::MockPeerResolver;
    use crate::backend::SepBioBackend;
    use crate::biometrics::{
        BiometricsService, SignalSink, BIOMETRICS_BUS_NAME, BIOMETRICS_INTERFACE,
        BIOMETRICS_OBJECT_PATH, ERR_INVALID_ARGS,
    };
    use crate::dbus::{
        read_message, write_message, BodyDecision, DbusAddress, DbusConnection, DbusError,
        DbusMessage, DbusValue, MessageType, ParsedHeader, DBUS_REQUEST_NAME_REPLY_EXISTS,
        DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER, DBUS_SERVICE_DBUS, FLAG_NO_REPLY_EXPECTED,
    };

    use super::{run_daemon_with_resolver, run_service_loop};

    fn read_line(s: &mut UnixStream) -> String {
        let mut line = Vec::new();
        let mut b = [0u8; 1];
        loop {
            s.read_exact(&mut b).unwrap();
            line.push(b[0]);
            if line.ends_with(b"\r\n") {
                line.truncate(line.len() - 2);
                return String::from_utf8(line).unwrap();
            }
        }
    }

    fn fake_broker_handshake(s: &mut UnixStream) {
        let mut nul = [0u8; 1];
        s.read_exact(&mut nul).unwrap();
        assert!(read_line(s).starts_with("AUTH EXTERNAL "));
        s.write_all(b"OK 00112233445566778899aabbccddeeff\r\n").unwrap();
        // Main service connection must NOT send NEGOTIATE_UNIX_FD (N7).
        assert_eq!(read_line(s), "BEGIN");
        let hello = read_message(s).unwrap();
        let mut rep = DbusMessage::method_return(
            1,
            hello.serial,
            Some(":1.9"),
            vec![DbusValue::String(":1.9".into())],
        );
        rep.sender = Some(DBUS_SERVICE_DBUS.into());
        write_message(s, &rep).unwrap();
    }

    fn with_raw_body(template: DbusMessage, body: &[u8]) -> Vec<u8> {
        let wire = template.marshal().unwrap();
        let old_len = u32::from_le_bytes([wire[4], wire[5], wire[6], wire[7]]) as usize;
        let mut out = wire[..wire.len() - old_len].to_vec();
        out[4..8].copy_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(body);
        out
    }

    fn method_call(
        serial: u32,
        sender: &str,
        member: &str,
        body: Vec<DbusValue>,
    ) -> DbusMessage {
        let mut m = DbusMessage::method_call(
            serial,
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            member,
            body,
        );
        m.sender = Some(sender.into());
        m
    }

    fn status_call(serial: u32, sender: &str, body: Vec<DbusValue>) -> DbusMessage {
        method_call(serial, sender, "Status", body)
    }

    fn service_on(sock: UnixStream) -> (DbusConnection, BiometricsService) {
        let conn = DbusConnection::connect_stream_without_unix_fd(sock, 851).unwrap();
        assert!(!conn.unix_fd_negotiated);
        let writer = conn.split_writer().unwrap();
        let svc = BiometricsService::new(
            Arc::new(SepBioBackend::new()),
            Arc::new(MockPeerResolver::with_default_root()),
            SignalSink::Writer(writer),
        );
        (conn, svc)
    }

    #[test]
    fn f1_and_f1b_bad_messages_do_not_kill_service_loop_and_followup_status_succeeds() {
        let (client, mut broker) = UnixStream::pair().unwrap();
        let broker_thread = std::thread::spawn(move || {
            fake_broker_handshake(&mut broker);

            // F1: >1 MiB Status call with unexpected string arg -> drained, answered InvalidArgs!
            let mut big_str = ((1536 * 1024) as u32).to_le_bytes().to_vec();
            big_str.resize(4 + 1536 * 1024, b'A');
            big_str.push(0);
            let raw_f1 = with_raw_body(
                status_call(7, ":1.50", vec![DbusValue::String("x".into())]),
                &big_str,
            );
            broker.write_all(&raw_f1).unwrap();
            let rep_f1 = read_message(&mut broker).unwrap();
            assert_eq!(rep_f1.msg_type, MessageType::Error);
            assert_eq!(rep_f1.reply_serial, Some(7));
            assert_eq!(rep_f1.destination.as_deref(), Some(":1.50"));
            assert_eq!(rep_f1.error_name.as_deref(), Some(ERR_INVALID_ARGS));

            // F1b: 5000-byte `ay` array Status call -> precheck rejects without decoding body!
            let mut ay_body = 5000u32.to_le_bytes().to_vec();
            ay_body.resize(4 + 5000, 0u8);
            let raw_f1b = with_raw_body(
                status_call(
                    8,
                    ":1.50",
                    vec![DbusValue::Array {
                        elem_sig: "y".into(),
                        items: vec![DbusValue::Byte(0)],
                    }],
                ),
                &ay_body,
            );
            broker.write_all(&raw_f1b).unwrap();
            let rep_f1b = read_message(&mut broker).unwrap();
            assert_eq!(rep_f1b.msg_type, MessageType::Error);
            assert_eq!(rep_f1b.reply_serial, Some(8));
            assert_eq!(rep_f1b.error_name.as_deref(), Some(ERR_INVALID_ARGS));

            // F1c (matching signature): EnrollStart(u, s) with a >1 MiB string body.
            // Signature "us" MATCHES EnrollStart so precheck_header returns Decode;
            // ONLY the size-limit check rejects it with LimitsExceeded!
            let mut enroll_body = 1000u32.to_le_bytes().to_vec();
            enroll_body.extend_from_slice(&big_str);
            let raw_f1c = with_raw_body(
                method_call(
                    10,
                    ":1.50",
                    "EnrollStart",
                    vec![DbusValue::Uint32(1000), DbusValue::String("x".into())],
                ),
                &enroll_body,
            );
            broker.write_all(&raw_f1c).unwrap();
            let rep_f1c = read_message(&mut broker).unwrap();
            assert_eq!(rep_f1c.msg_type, MessageType::Error);
            assert_eq!(rep_f1c.reply_serial, Some(10));
            assert_eq!(rep_f1c.destination.as_deref(), Some(":1.50"));
            assert_eq!(
                rep_f1c.error_name.as_deref(),
                Some("org.freedesktop.DBus.Error.LimitsExceeded"),
                "matching-signature oversized EnrollStart must be caught by size limit"
            );

            // Follow-up valid Status call MUST still be answered cleanly (stream aligned & loop alive)!
            write_message(&mut broker, &status_call(9, ":1.51", vec![])).unwrap();
            let rep_ok = read_message(&mut broker).unwrap();
            assert_eq!(rep_ok.msg_type, MessageType::MethodReturn);
            assert_eq!(rep_ok.reply_serial, Some(9));
            assert_eq!(rep_ok.destination.as_deref(), Some(":1.51"));

            // Closing the broker triggers unexpected EOF -> run_service_loop returns Err(DbusError::Io).
            drop(broker);
        });

        let (mut conn, mut svc) = service_on(client);
        // Confirm precheck_header accepts EnrollStart(us) as Decode so the test
        // specifically exercises the size-limit path (not signature rejection).
        let enroll_hdr = ParsedHeader {
            msg_type: MessageType::MethodCall,
            flags: 0,
            serial: 10,
            path: Some(BIOMETRICS_OBJECT_PATH.into()),
            interface: Some(BIOMETRICS_INTERFACE.into()),
            member: Some("EnrollStart".into()),
            error_name: None,
            reply_serial: None,
            destination: Some(BIOMETRICS_BUS_NAME.into()),
            sender: Some(":1.50".into()),
            signature: Some("us".into()),
            unix_fds: None,
        };
        assert!(matches!(svc.precheck_header(&enroll_hdr), BodyDecision::Decode));

        let res = run_service_loop(&mut conn, &mut svc);
        assert!(
            matches!(res, Err(DbusError::Io(_))),
            "unexpected bus disconnect must return Err(DbusError::Io) for Restart=on-failure, got {res:?}"
        );
        broker_thread.join().unwrap();
    }

    #[test]
    fn startup_survives_oversized_5000_ay_and_260_noreply_calls_before_request_name_reply() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sock_path = std::env::temp_dir().join(format!(
            "rouge-bio-r3-start-{}-{nanos}.sock",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&sock_path);
        let listener = UnixListener::bind(&sock_path).unwrap();
        let addr = DbusAddress::UnixPath(sock_path.clone());

        let broker_thread = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            fake_broker_handshake(&mut s);

            // Step 1: AddMatch arrives BEFORE RequestName.
            let am = read_message(&mut s).unwrap();
            assert_eq!(am.member.as_deref(), Some("AddMatch"));
            // Inject an unrelated signal before AddMatch reply to verify checked draining.
            let mut stray = DbusMessage::signal(
                90,
                "/x",
                "x.Noise",
                "Ping",
                vec![DbusValue::String("noise".into())],
            );
            stray.sender = Some(":1.77".into());
            write_message(&mut s, &stray).unwrap();
            let mut am_rep = DbusMessage::method_return(2, am.serial, Some(":1.9"), vec![]);
            am_rep.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut s, &am_rep).unwrap();

            // Step 2: RequestName arrives.
            let rn = read_message(&mut s).unwrap();
            assert_eq!(rn.member.as_deref(), Some("RequestName"));

            // Between RequestName and its genuine reply, inject ALL hostile startup cases:
            // (a) Oversized (>1 MiB) EnrollStart(u, s) call with matching signature!
            let mut big_str = ((1536 * 1024) as u32).to_le_bytes().to_vec();
            big_str.resize(4 + 1536 * 1024, b'A');
            big_str.push(0);
            let mut enroll_body = 1000u32.to_le_bytes().to_vec();
            enroll_body.extend_from_slice(&big_str);
            let raw_oversized = with_raw_body(
                method_call(
                    201,
                    ":1.50",
                    "EnrollStart",
                    vec![DbusValue::Uint32(1000), DbusValue::String("x".into())],
                ),
                &enroll_body,
            );
            s.write_all(&raw_oversized).unwrap();

            // (b) 5000-byte `ay` Status call!
            let mut ay_body = 5000u32.to_le_bytes().to_vec();
            ay_body.resize(4 + 5000, 0u8);
            let raw_ay = with_raw_body(
                status_call(
                    202,
                    ":1.50",
                    vec![DbusValue::Array {
                        elem_sig: "y".into(),
                        items: vec![DbusValue::Byte(0)],
                    }],
                ),
                &ay_body,
            );
            s.write_all(&raw_ay).unwrap();

            // (c) 260 small NO_REPLY_EXPECTED Status calls!
            for i in 0..260u32 {
                let mut m = status_call(300 + i, ":1.50", vec![]);
                m.flags |= FLAG_NO_REPLY_EXPECTED;
                write_message(&mut s, &m).unwrap();
            }

            // (d) Spoofed RequestName reply from wrong sender saying EXISTS (must be ignored!).
            let mut spoof_rn = DbusMessage::method_return(
                998,
                rn.serial,
                Some(":1.9"),
                vec![DbusValue::Uint32(DBUS_REQUEST_NAME_REPLY_EXISTS)],
            );
            spoof_rn.sender = Some(":1.66".into());
            write_message(&mut s, &spoof_rn).unwrap();

            // (e) Genuine RequestName reply from org.freedesktop.DBus granting PRIMARY_OWNER.
            let mut rn_rep = DbusMessage::method_return(
                3,
                rn.serial,
                Some(":1.9"),
                vec![DbusValue::Uint32(DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER)],
            );
            rn_rep.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut s, &rn_rep).unwrap();

            // (f) Subsequent valid Status call MUST be answered cleanly!
            write_message(&mut s, &status_call(900, ":1.51", vec![])).unwrap();

            let mut saw_201_err = false;
            let mut saw_202_err = false;
            loop {
                let rep = read_message(&mut s).unwrap();
                match rep.reply_serial {
                    Some(201) => {
                        assert_eq!(rep.msg_type, MessageType::Error);
                        assert_eq!(
                            rep.error_name.as_deref(),
                            Some("org.freedesktop.DBus.Error.LimitsExceeded")
                        );
                        saw_201_err = true;
                    }
                    Some(202) => {
                        assert_eq!(rep.msg_type, MessageType::Error);
                        assert_eq!(rep.error_name.as_deref(), Some(ERR_INVALID_ARGS));
                        saw_202_err = true;
                    }
                    Some(900) => {
                        assert_eq!(rep.msg_type, MessageType::MethodReturn);
                        assert_eq!(rep.destination.as_deref(), Some(":1.51"));
                        break;
                    }
                    other => panic!("unexpected reply serial {other:?}: {rep:?}"),
                }
            }
            assert!(saw_201_err && saw_202_err);
            drop(s);
        });

        let res = run_daemon_with_resolver(
            &addr,
            Arc::new(SepBioBackend::new()),
            Arc::new(MockPeerResolver::with_default_root()),
        );
        broker_thread.join().unwrap();
        let _ = std::fs::remove_file(&sock_path);
        assert!(
            matches!(res, Err(DbusError::Io(_))),
            "daemon should stay alive until bus EOF, got {res:?}"
        );
    }

    #[test]
    fn startup_exits_with_error_if_request_name_returns_exists() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sock_path = std::env::temp_dir().join(format!(
            "rouge-bio-r3-exists-{}-{nanos}.sock",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&sock_path);
        let listener = UnixListener::bind(&sock_path).unwrap();
        let addr = DbusAddress::UnixPath(sock_path.clone());

        let broker_thread = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            fake_broker_handshake(&mut s);
            let am = read_message(&mut s).unwrap();
            let mut am_rep = DbusMessage::method_return(2, am.serial, Some(":1.9"), vec![]);
            am_rep.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut s, &am_rep).unwrap();

            let rn = read_message(&mut s).unwrap();
            let mut rn_rep = DbusMessage::method_return(
                3,
                rn.serial,
                Some(":1.9"),
                vec![DbusValue::Uint32(DBUS_REQUEST_NAME_REPLY_EXISTS)],
            );
            rn_rep.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut s, &rn_rep).unwrap();
        });

        let res = run_daemon_with_resolver(
            &addr,
            Arc::new(SepBioBackend::new()),
            Arc::new(MockPeerResolver::with_default_root()),
        );
        broker_thread.join().unwrap();
        let _ = std::fs::remove_file(&sock_path);
        assert!(
            matches!(res, Err(DbusError::Protocol(ref m)) if m.contains("failed to acquire bus name")),
            "expected Protocol error when RequestName returns EXISTS, got {res:?}"
        );
    }

    #[test]
    fn frame_over_64mib_is_drained_cleanly_and_loop_stays_alive() {
        let (client, mut broker) = UnixStream::pair().unwrap();
        let broker_thread = std::thread::spawn(move || {
            fake_broker_handshake(&mut broker);

            // Craft a 65 MiB declared body for EnrollStart(u, s) (matching signature)
            // and stream zero-filled chunks so the broker itself uses tiny memory.
            const BODY_LEN: usize = 65 * 1024 * 1024;
            let template = method_call(
                77,
                ":1.50",
                "EnrollStart",
                vec![DbusValue::Uint32(1000), DbusValue::String("x".into())],
            );
            let wire = template.marshal().unwrap();
            let old_len = u32::from_le_bytes([wire[4], wire[5], wire[6], wire[7]]) as usize;
            let mut header = wire[..wire.len() - old_len].to_vec();
            header[4..8].copy_from_slice(&(BODY_LEN as u32).to_le_bytes());
            broker.write_all(&header).unwrap();

            let zeros = [0u8; 64 * 1024];
            let mut rem = BODY_LEN;
            while rem > 0 {
                let chunk = rem.min(zeros.len());
                broker.write_all(&zeros[..chunk]).unwrap();
                rem -= chunk;
            }

            // Follow up with a valid Status call to prove stream alignment & loop survival!
            write_message(&mut broker, &status_call(78, ":1.51", vec![])).unwrap();

            let rep77 = read_message(&mut broker).unwrap();
            assert_eq!(rep77.msg_type, MessageType::Error);
            assert_eq!(rep77.reply_serial, Some(77));
            assert_eq!(
                rep77.error_name.as_deref(),
                Some("org.freedesktop.DBus.Error.LimitsExceeded")
            );

            let rep78 = read_message(&mut broker).unwrap();
            assert_eq!(rep78.msg_type, MessageType::MethodReturn);
            assert_eq!(rep78.reply_serial, Some(78));
            assert_eq!(rep78.destination.as_deref(), Some(":1.51"));
            drop(broker);
        });

        let (mut conn, mut svc) = service_on(client);
        let res = run_service_loop(&mut conn, &mut svc);
        assert!(
            matches!(res, Err(DbusError::Io(_))),
            "expected clean EOF after surviving 65 MiB frame, got {res:?}"
        );
        broker_thread.join().unwrap();
    }

    #[test]
    fn n6_a3_run_service_loop_exits_with_io_error_immediately_on_writer_failure() {
        let (client, mut broker) = UnixStream::pair().unwrap();
        let broker_thread = std::thread::spawn(move || {
            fake_broker_handshake(&mut broker);
            // Enqueue two valid Status calls, then shut down broker's READ half ONLY
            // so the client's receive buffer still has unread frames (no EOF on read!),
            // while writing the reply to the first call fails with EPIPE.
            write_message(&mut broker, &status_call(50, ":1.51", vec![])).unwrap();
            write_message(&mut broker, &status_call(51, ":1.51", vec![])).unwrap();
            broker.shutdown(std::net::Shutdown::Read).unwrap();
            // Keep broker alive briefly so a buggy loop that ignored write errors would
            // keep reading/writing instead of exiting immediately.
            std::thread::sleep(std::time::Duration::from_millis(200));
            drop(broker);
        });

        let (mut conn, mut svc) = service_on(client);
        let res = run_service_loop(&mut conn, &mut svc);
        assert!(svc.writer_failed(), "service writer must be marked failed");
        assert!(
            matches!(res, Err(DbusError::Io(_))),
            "writer failure must cause run_service_loop to exit with Err(DbusError::Io), got {res:?}"
        );
        broker_thread.join().unwrap();
    }
}
