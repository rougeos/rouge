// SPDX-License-Identifier: MIT
//! Rouge native biometrics D-Bus service (`io.rouge.Biometrics` at
//! `/io/rouge/Biometrics`).
//!
//! Exposes a minimal, strictly authorized API:
//! - `Status() -> a{sv}`
//! - `ListEnrolled(u uid) -> a(ssu)`
//! - `EnrollStart(u uid, s label)` / `EnrollCancel()`
//! - `VerifyStart(u uid)` / `VerifyCancel()`
//! - `Delete(u uid, s id)` / `DeleteAll(u uid)`
//!
//! Signals:
//! - `EnrollProgress(u stage, u stages_total, u progress_percent, s guidance, b retry)`
//! - `EnrollDone(s status, s id)`
//! - `VerifyResult(s status, b matched, s id, s guidance)`
//!
//! Standard interfaces:
//! - `org.freedesktop.DBus.Introspectable`
//! - `org.freedesktop.DBus.Properties` (read-only)
//! - `org.freedesktop.DBus.Peer`

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::auth::{authorize, AuthAction, AuthError, PeerIdentity, PeerResolver};
use crate::backend::{
    validate_label, BackendError, BiometricsBackend, DeviceStatus, EnrollEvent, VerifyEvent,
};
use crate::dbus::{
    BodyDecision, DbusError, DbusMessage, DbusValue, DbusWriter, MessageType, ParsedHeader,
    DBUS_INTERFACE_DBUS, DBUS_INTERFACE_INTROSPECTABLE, DBUS_INTERFACE_PEER,
    DBUS_INTERFACE_PROPERTIES, DBUS_SERVICE_DBUS, FLAG_NO_REPLY_EXPECTED,
};

pub const BIOMETRICS_BUS_NAME: &str = "io.rouge.Biometrics";
pub const BIOMETRICS_OBJECT_PATH: &str = "/io/rouge/Biometrics";
pub const BIOMETRICS_INTERFACE: &str = "io.rouge.Biometrics";

// Service-specific D-Bus error names
pub const ERR_PERMISSION_DENIED: &str = "io.rouge.Biometrics.Error.PermissionDenied";
pub const ERR_NO_SENSOR: &str = "io.rouge.Biometrics.Error.NoSensor";
pub const ERR_BUSY: &str = "io.rouge.Biometrics.Error.Busy";
pub const ERR_NO_ACTION_IN_PROGRESS: &str = "io.rouge.Biometrics.Error.NoActionInProgress";
pub const ERR_NOT_FOUND: &str = "io.rouge.Biometrics.Error.NotFound";
pub const ERR_CAPACITY_FULL: &str = "io.rouge.Biometrics.Error.CapacityFull";
pub const ERR_LOCKOUT: &str = "io.rouge.Biometrics.Error.Lockout";
pub const ERR_READ_ONLY_STORE: &str = "io.rouge.Biometrics.Error.ReadOnlyStore";
pub const ERR_INTERNAL: &str = "io.rouge.Biometrics.Error.Internal";

// Standard D-Bus error names
pub const ERR_UNKNOWN_METHOD: &str = "org.freedesktop.DBus.Error.UnknownMethod";
pub const ERR_UNKNOWN_OBJECT: &str = "org.freedesktop.DBus.Error.UnknownObject";
pub const ERR_UNKNOWN_INTERFACE: &str = "org.freedesktop.DBus.Error.UnknownInterface";
pub const ERR_UNKNOWN_PROPERTY: &str = "org.freedesktop.DBus.Error.UnknownProperty";
pub const ERR_PROPERTY_READ_ONLY: &str = "org.freedesktop.DBus.Error.PropertyReadOnly";
pub const ERR_INVALID_ARGS: &str = "org.freedesktop.DBus.Error.InvalidArgs";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CaptureKind {
    Enroll,
    Verify,
}

struct ActiveCapture {
    kind: CaptureKind,
    owner_sender: String,
    cancel: Arc<AtomicBool>,
}

/// Sink for emitting D-Bus replies and live asynchronous capture signals.
#[derive(Clone)]
pub enum SignalSink {
    Writer(DbusWriter),
    #[cfg(test)]
    Collect {
        msgs: Arc<Mutex<Vec<DbusMessage>>>,
        next_serial: Arc<std::sync::atomic::AtomicU32>,
    },
}

impl SignalSink {
    pub fn is_failed(&self) -> bool {
        match self {
            SignalSink::Writer(w) => w.is_failed(),
            #[cfg(test)]
            SignalSink::Collect { .. } => false,
        }
    }

    pub fn alloc_serial(&self) -> u32 {
        match self {
            SignalSink::Writer(w) => w.alloc_serial(),
            #[cfg(test)]
            SignalSink::Collect { next_serial, .. } => loop {
                let s = next_serial.fetch_add(1, Ordering::SeqCst);
                if s != 0 {
                    return s;
                }
            },
        }
    }

    pub fn send(&self, msg: &DbusMessage) -> Result<(), DbusError> {
        match self {
            SignalSink::Writer(w) => w.send(msg),
            #[cfg(test)]
            SignalSink::Collect { msgs, .. } => {
                if let Ok(mut g) = msgs.lock() {
                    g.push(msg.clone_without_fds());
                }
                Ok(())
            }
        }
    }
}

/// Clears `active` when the capture worker finishes or exits early, matched strictly
/// to this capture's `cancel` token so an exiting worker can never clear a subsequent
/// capture installed immediately after a terminal signal is published.
struct ActiveGuard {
    active: Arc<Mutex<Option<ActiveCapture>>>,
    cancel: Arc<AtomicBool>,
    armed: bool,
}

impl ActiveGuard {
    fn new(active: Arc<Mutex<Option<ActiveCapture>>>, cancel: Arc<AtomicBool>) -> Self {
        Self {
            active,
            cancel,
            armed: true,
        }
    }

    fn clear_now(&mut self) {
        if self.armed {
            self.armed = false;
            if let Ok(mut g) = self.active.lock() {
                if g.as_ref()
                    .is_some_and(|cap| Arc::ptr_eq(&cap.cancel, &self.cancel))
                {
                    *g = None;
                }
            }
        }
    }
}

impl Drop for ActiveGuard {
    fn drop(&mut self) {
        self.clear_now();
    }
}

/// Stateful dispatcher for `io.rouge.Biometrics`.
pub struct BiometricsService {
    backend: Arc<dyn BiometricsBackend>,
    resolver: Arc<dyn PeerResolver>,
    sink: SignalSink,
    active: Arc<Mutex<Option<ActiveCapture>>>,
    worker: Option<thread::JoinHandle<()>>,
    cached_status: DeviceStatus,
    cached_user_counts: HashMap<u32, u32>,
}

impl BiometricsService {
    pub fn new(
        backend: Arc<dyn BiometricsBackend>,
        resolver: Arc<dyn PeerResolver>,
        sink: SignalSink,
    ) -> Self {
        let cached_status = backend.status().unwrap_or_default();
        Self {
            backend,
            resolver,
            sink,
            active: Arc::new(Mutex::new(None)),
            worker: None,
            cached_status,
            cached_user_counts: HashMap::new(),
        }
    }

    /// Pre-validates a message header BEFORE decoding a single byte of its body.
    /// Rejects unexpected signatures, unexpected FDs, unknown paths/interfaces/methods,
    /// and discards irrelevant/spoofed signals without allocating or parsing body bytes.
    pub fn precheck_header(&self, hdr: &ParsedHeader) -> BodyDecision {
        match hdr.msg_type {
            MessageType::Signal => {
                if hdr.sender.as_deref() == Some(DBUS_SERVICE_DBUS)
                    && hdr.interface.as_deref() == Some(DBUS_INTERFACE_DBUS)
                    && hdr.member.as_deref() == Some("NameOwnerChanged")
                    && hdr.signature.as_deref() == Some("sss")
                {
                    BodyDecision::Decode
                } else {
                    BodyDecision::DiscardSilent
                }
            }
            MessageType::MethodCall => {
                if hdr.unix_fds.unwrap_or(0) > 0 {
                    return BodyDecision::Reject {
                        error_name: ERR_INVALID_ARGS,
                        message: "io.rouge.Biometrics methods do not accept UNIX file descriptors"
                            .into(),
                    };
                }
                let path = hdr.path.as_deref().unwrap_or("");
                let iface = hdr.interface.as_deref().unwrap_or("");
                let member = hdr.member.as_deref().unwrap_or("");
                let actual_sig = hdr.signature.as_deref().unwrap_or("");

                let expected_sig: &'static str = if iface == DBUS_INTERFACE_PEER {
                    match member {
                        "Ping" | "GetMachineId" => "",
                        _ => {
                            return BodyDecision::Reject {
                                error_name: ERR_UNKNOWN_METHOD,
                                message: "Unknown Peer method".into(),
                            }
                        }
                    }
                } else if iface == DBUS_INTERFACE_INTROSPECTABLE {
                    match member {
                        "Introspect" => {
                            if introspect_xml(path).is_none() {
                                return BodyDecision::Reject {
                                    error_name: ERR_UNKNOWN_OBJECT,
                                    message: "Unknown object path".into(),
                                };
                            }
                            ""
                        }
                        _ => {
                            return BodyDecision::Reject {
                                error_name: ERR_UNKNOWN_METHOD,
                                message: "Unknown Introspectable method".into(),
                            }
                        }
                    }
                } else if path != BIOMETRICS_OBJECT_PATH {
                    return BodyDecision::Reject {
                        error_name: ERR_UNKNOWN_OBJECT,
                        message: "Unknown object path".into(),
                    };
                } else if iface == DBUS_INTERFACE_PROPERTIES {
                    match member {
                        "Get" => "ss",
                        "GetAll" => "s",
                        "Set" => {
                            // Never decode an untrusted variant body for read-only properties.
                            return BodyDecision::Reject {
                                error_name: ERR_PROPERTY_READ_ONLY,
                                message: "Properties are read-only".into(),
                            };
                        }
                        _ => {
                            return BodyDecision::Reject {
                                error_name: ERR_UNKNOWN_METHOD,
                                message: "Unknown Properties method".into(),
                            }
                        }
                    }
                } else if iface.is_empty() || iface == BIOMETRICS_INTERFACE {
                    match member {
                        "Status" | "VerifyCancel" | "EnrollCancel" => "",
                        "ListEnrolled" | "VerifyStart" | "DeleteAll" => "u",
                        "EnrollStart" | "Delete" => "us",
                        _ => {
                            return BodyDecision::Reject {
                                error_name: ERR_UNKNOWN_METHOD,
                                message: "Unknown method on io.rouge.Biometrics".into(),
                            }
                        }
                    }
                } else {
                    return BodyDecision::Reject {
                        error_name: ERR_UNKNOWN_INTERFACE,
                        message: "Unknown interface".into(),
                    };
                };

                if actual_sig != expected_sig {
                    return BodyDecision::Reject {
                        error_name: ERR_INVALID_ARGS,
                        message: format!(
                            "invalid arguments for {member}: expected signature '{expected_sig}'"
                        ),
                    };
                }
                BodyDecision::Decode
            }
            MessageType::MethodReturn | MessageType::Error => BodyDecision::DiscardSilent,
        }
    }

    /// Returns `true` if the underlying `DbusWriter` has suffered an unrecoverable write failure.
    pub fn writer_failed(&self) -> bool {
        self.sink.is_failed()
    }

    /// Sends an error reply for a rejected incoming frame whose body was not decoded.
    pub fn reply_rejected(
        &self,
        reply_serial: u32,
        destination: Option<&str>,
        err_name: &str,
        err_msg: &str,
    ) {
        let reply = DbusMessage::error_reply(
            self.sink.alloc_serial(),
            reply_serial,
            destination,
            err_name,
            err_msg,
        );
        let _ = self.sink.send(&reply);
    }

    fn is_busy(&self) -> bool {
        self.active.lock().map(|g| g.is_some()).unwrap_or(false)
    }

    fn active_owner_sender(&self) -> Option<String> {
        self.active
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|c| c.owner_sender.clone()))
    }

    fn reap_finished_worker(&mut self) {
        if let Some(ref handle) = self.worker {
            if handle.is_finished() {
                if let Some(h) = self.worker.take() {
                    let _ = h.join();
                }
            }
        }
    }

    /// Cancels any active capture started by `sender` when that D-Bus client vanishes.
    pub fn on_sender_disconnected(&mut self, sender: &str) {
        let should_cancel = {
            let guard = self.active.lock().ok();
            guard
                .as_deref()
                .and_then(|o| o.as_ref())
                .map(|cap| {
                    if cap.owner_sender == sender {
                        cap.cancel.store(true, Ordering::SeqCst);
                        true
                    } else {
                        false
                    }
                })
                .unwrap_or(false)
        };
        if should_cancel {
            let _ = self.backend.cancel();
        }
    }

    /// Cancels any active capture and waits for the capture worker thread to exit.
    pub fn shutdown_worker(&mut self) {
        if let Ok(guard) = self.active.lock() {
            if let Some(ref cap) = *guard {
                cap.cancel.store(true, Ordering::SeqCst);
                let _ = self.backend.cancel();
            }
        }
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }

    /// Dispatches one incoming D-Bus message, writing replies and live signals to `self.sink`.
    pub fn handle_message(&mut self, msg: &DbusMessage) {
        self.reap_finished_worker();

        if msg.msg_type == MessageType::Signal {
            if msg.sender.as_deref() == Some(DBUS_SERVICE_DBUS)
                && msg.interface.as_deref() == Some(DBUS_INTERFACE_DBUS)
                && msg.member.as_deref() == Some("NameOwnerChanged")
                && msg.body.len() == 3
            {
                let name = msg.body[0].as_str().unwrap_or("");
                let old_owner = msg.body[1].as_str().unwrap_or("");
                let new_owner = msg.body[2].as_str().unwrap_or("");
                if name.starts_with(':') && name == old_owner && new_owner.is_empty() {
                    self.on_sender_disconnected(old_owner);
                }
            }
            return;
        }

        if msg.msg_type != MessageType::MethodCall {
            return;
        }

        let no_reply = (msg.flags & FLAG_NO_REPLY_EXPECTED) != 0;
        if msg.unix_fds.unwrap_or(0) > 0 || !msg.fds.is_empty() {
            if !no_reply {
                self.reply_err(
                    msg,
                    ERR_INVALID_ARGS,
                    "io.rouge.Biometrics methods do not accept UNIX file descriptors",
                );
            }
            return;
        }
        let path = msg.path.as_deref().unwrap_or("");
        let iface = msg.interface.as_deref().unwrap_or("");
        let member = msg.member.as_deref().unwrap_or("");

        // 1. Standard org.freedesktop.DBus.Peer (always safe, no user data)
        if iface == DBUS_INTERFACE_PEER {
            if !no_reply {
                match member {
                    "Ping" => self.reply_ok(msg, vec![]),
                    "GetMachineId" => {
                        self.reply_ok(msg, vec![DbusValue::String(read_machine_id())])
                    }
                    _ => self.reply_err(msg, ERR_UNKNOWN_METHOD, "Unknown Peer method"),
                }
            }
            return;
        }

        // 2. Standard org.freedesktop.DBus.Introspectable (static XML only)
        if iface == DBUS_INTERFACE_INTROSPECTABLE && member == "Introspect" {
            if !no_reply {
                match introspect_xml(path) {
                    Some(xml) => self.reply_ok(msg, vec![DbusValue::String(xml)]),
                    None => self.reply_err(msg, ERR_UNKNOWN_OBJECT, "Unknown object path"),
                }
            }
            return;
        }

        if path != BIOMETRICS_OBJECT_PATH {
            if !no_reply {
                self.reply_err(msg, ERR_UNKNOWN_OBJECT, "Unknown object path");
            }
            return;
        }

        // 3. Standard org.freedesktop.DBus.Properties (read-only; authorized like Status)
        if iface == DBUS_INTERFACE_PROPERTIES {
            self.handle_properties_call(msg, member, no_reply);
            return;
        }

        if !iface.is_empty() && iface != BIOMETRICS_INTERFACE {
            if !no_reply {
                self.reply_err(msg, ERR_UNKNOWN_INTERFACE, "Unknown interface");
            }
            return;
        }

        // 4. io.rouge.Biometrics methods
        self.handle_biometrics_call(msg, member, no_reply);
    }

    fn check_auth(
        &self,
        msg: &DbusMessage,
        action: AuthAction<'_>,
    ) -> Result<PeerIdentity, (&'static str, String)> {
        let sender = msg.sender.as_deref().unwrap_or("");
        let peer = self.resolver.resolve(sender).map_err(map_auth_error)?;
        authorize(&peer, action).map_err(map_auth_error)?;
        Ok(peer)
    }

    fn current_status_for_peer(
        &mut self,
        peer: &PeerIdentity,
    ) -> Result<(DeviceStatus, bool), BackendError> {
        if let Some(active_owner) = self.active_owner_sender() {
            // Return cached status while a capture worker is active.
            // For root, report global busy=true; for non-root, report busy=true ONLY
            // when this caller owns the active capture (avoiding cross-caller activity leaks).
            let mut st = self.cached_status.clone();
            if peer.uid != 0 {
                st.enrolled_count = self
                    .cached_user_counts
                    .get(&peer.uid)
                    .copied()
                    .unwrap_or(0);
            }
            let visible_busy = peer.uid == 0 || active_owner == peer.sender;
            return Ok((st, visible_busy));
        }
        let mut st = self.backend.status()?;
        self.cached_status = st.clone();
        if peer.uid != 0 {
            let own_count = match self.backend.list_enrolled(peer.uid) {
                Ok(records) => records.len() as u32,
                Err(BackendError::NoSensor) => 0,
                Err(e) => return Err(e),
            };
            self.cached_user_counts.insert(peer.uid, own_count);
            st.enrolled_count = own_count;
        }
        Ok((st, false))
    }

    fn handle_properties_call(&mut self, msg: &DbusMessage, member: &str, no_reply: bool) {
        if no_reply {
            return;
        }
        if member == "Set" {
            self.reply_err(msg, ERR_PROPERTY_READ_ONLY, "Properties are read-only");
            return;
        }
        let peer = match self.check_auth(msg, AuthAction::Status) {
            Ok(p) => p,
            Err((code, reason)) => {
                self.reply_err(msg, code, &reason);
                return;
            }
        };
        let (st, busy) = match self.current_status_for_peer(&peer) {
            Ok(pair) => pair,
            Err(e) => {
                self.reply_err(msg, map_backend_error(&e), &e.to_string());
                return;
            }
        };
        let props = vec![
            ("SensorPresent".to_string(), DbusValue::Boolean(st.sensor_present)),
            ("EnrolledCount".to_string(), DbusValue::Uint32(st.enrolled_count)),
            ("Capacity".to_string(), DbusValue::Uint32(st.capacity)),
            ("EnrollStages".to_string(), DbusValue::Uint32(st.enroll_stages)),
            ("LockedOut".to_string(), DbusValue::Boolean(st.locked_out)),
            ("Busy".to_string(), DbusValue::Boolean(busy)),
        ];

        match member {
            "Get" => {
                let req_iface = msg.body.first().and_then(DbusValue::as_str).unwrap_or("");
                let prop_name = msg.body.get(1).and_then(DbusValue::as_str).unwrap_or("");
                if !req_iface.is_empty() && req_iface != BIOMETRICS_INTERFACE {
                    self.reply_err(msg, ERR_UNKNOWN_INTERFACE, "Unknown interface");
                    return;
                }
                match props.into_iter().find(|(k, _)| k == prop_name) {
                    Some((_, v)) => self.reply_ok(msg, vec![DbusValue::Variant(Box::new(v))]),
                    None => self.reply_err(msg, ERR_UNKNOWN_PROPERTY, "Unknown property"),
                }
            }
            "GetAll" => {
                let req_iface = msg.body.first().and_then(DbusValue::as_str).unwrap_or("");
                if !req_iface.is_empty() && req_iface != BIOMETRICS_INTERFACE {
                    self.reply_err(msg, ERR_UNKNOWN_INTERFACE, "Unknown interface");
                    return;
                }
                self.reply_ok(msg, vec![DbusValue::dict_sv(props)]);
            }
            _ => self.reply_err(msg, ERR_UNKNOWN_METHOD, "Unknown Properties method"),
        }
    }

    fn handle_biometrics_call(&mut self, msg: &DbusMessage, member: &str, no_reply: bool) {
        match member {
            "Status" => self.call_status(msg, no_reply),
            "ListEnrolled" => self.call_list_enrolled(msg, no_reply),
            "EnrollStart" => self.call_enroll_start(msg, no_reply),
            "EnrollCancel" => self.call_enroll_cancel(msg, no_reply),
            "VerifyStart" => self.call_verify_start(msg, no_reply),
            "VerifyCancel" => self.call_verify_cancel(msg, no_reply),
            "Delete" => self.call_delete(msg, no_reply),
            "DeleteAll" => self.call_delete_all(msg, no_reply),
            _ => {
                if !no_reply {
                    self.reply_err(msg, ERR_UNKNOWN_METHOD, "Unknown method on io.rouge.Biometrics");
                }
            }
        }
    }

    fn call_status(&mut self, msg: &DbusMessage, no_reply: bool) {
        if no_reply {
            return;
        }
        let peer = match self.check_auth(msg, AuthAction::Status) {
            Ok(p) => p,
            Err((code, reason)) => {
                self.reply_err(msg, code, &reason);
                return;
            }
        };
        match self.current_status_for_peer(&peer) {
            Ok((st, busy)) => {
                let map = DbusValue::dict_sv(vec![
                    (
                        "interface-version".into(),
                        DbusValue::Uint32(st.interface_version),
                    ),
                    ("sensor-present".into(), DbusValue::Boolean(st.sensor_present)),
                    ("sensor-name".into(), DbusValue::String(st.sensor_name)),
                    ("enrolled-count".into(), DbusValue::Uint32(st.enrolled_count)),
                    ("capacity".into(), DbusValue::Uint32(st.capacity)),
                    ("enroll-stages".into(), DbusValue::Uint32(st.enroll_stages)),
                    (
                        "verify-account-supported".into(),
                        DbusValue::Boolean(st.verify_account_supported),
                    ),
                    ("locked-out".into(), DbusValue::Boolean(st.locked_out)),
                    (
                        "lockout-failures".into(),
                        DbusValue::Uint32(st.lockout_failures),
                    ),
                    (
                        "lockout-after-boot".into(),
                        DbusValue::Boolean(st.lockout_after_boot),
                    ),
                    (
                        "lockout-failed-attempts".into(),
                        DbusValue::Boolean(st.lockout_failed_attempts),
                    ),
                    ("busy".into(), DbusValue::Boolean(busy)),
                ]);
                self.reply_ok(msg, vec![map]);
            }
            Err(e) => self.reply_err(msg, map_backend_error(&e), &e.to_string()),
        }
    }

    fn call_list_enrolled(&mut self, msg: &DbusMessage, no_reply: bool) {
        if no_reply {
            return;
        }
        let Some(uid) = msg.body.first().and_then(DbusValue::as_u32) else {
            self.reply_err(msg, ERR_INVALID_ARGS, "ListEnrolled expects (u uid)");
            return;
        };
        if let Err((code, reason)) = self.check_auth(msg, AuthAction::ListEnrolled { target_uid: uid })
        {
            self.reply_err(msg, code, &reason);
            return;
        }
        if self.is_busy() {
            self.reply_err(msg, ERR_BUSY, "Another biometric operation is in progress");
            return;
        }
        match self.backend.list_enrolled(uid) {
            Ok(records) => {
                self.cached_user_counts.insert(uid, records.len() as u32);
                let items = records
                    .into_iter()
                    .map(|r| {
                        DbusValue::Struct(vec![
                            DbusValue::String(r.id),
                            DbusValue::String(r.label),
                            DbusValue::Uint32(r.finger),
                        ])
                    })
                    .collect();
                self.reply_ok(
                    msg,
                    vec![DbusValue::Array {
                        elem_sig: "(ssu)".to_string(),
                        items,
                    }],
                );
            }
            Err(e) => self.reply_err(msg, map_backend_error(&e), &e.to_string()),
        }
    }

    fn call_enroll_start(&mut self, msg: &DbusMessage, no_reply: bool) {
        let (Some(uid), Some(label)) = (
            msg.body.first().and_then(DbusValue::as_u32),
            msg.body.get(1).and_then(DbusValue::as_str),
        ) else {
            if !no_reply {
                self.reply_err(
                    msg,
                    ERR_INVALID_ARGS,
                    "EnrollStart expects (u uid, s label)",
                );
            }
            return;
        };
        if let Err((code, reason)) = self.check_auth(msg, AuthAction::EnrollStart { target_uid: uid })
        {
            if !no_reply {
                self.reply_err(msg, code, &reason);
            }
            return;
        }
        if let Err(e) = validate_label(label) {
            if !no_reply {
                self.reply_err(msg, ERR_INVALID_ARGS, &e.to_string());
            }
            return;
        }
        let Some(owner_sender) = msg
            .sender
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(str::to_string)
        else {
            if !no_reply {
                self.reply_err(
                    msg,
                    ERR_PERMISSION_DENIED,
                    "caller must have a non-empty unique D-Bus sender name",
                );
            }
            return;
        };
        if self.is_busy() {
            if !no_reply {
                self.reply_err(msg, ERR_BUSY, "Another biometric operation is in progress");
            }
            return;
        }
        // Ensure previous finished worker handle is joined before starting a new one.
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
        if let Err(e) = self.backend.enroll_begin(uid, label) {
            if !no_reply {
                self.reply_err(msg, map_backend_error(&e), &e.to_string());
            }
            return;
        }

        let cancel = Arc::new(AtomicBool::new(false));
        if let Ok(mut g) = self.active.lock() {
            *g = Some(ActiveCapture {
                kind: CaptureKind::Enroll,
                owner_sender: owner_sender.clone(),
                cancel: Arc::clone(&cancel),
            });
        }

        // Emit METHOD_RETURN before spawning the live signal producer.
        if !no_reply {
            self.reply_ok(msg, vec![]);
        }

        let backend = Arc::clone(&self.backend);
        let sink = self.sink.clone();
        let active = Arc::clone(&self.active);
        let target_dest = Some(owner_sender);
        self.worker = Some(thread::spawn(move || {
            let mut guard = ActiveGuard::new(active, Arc::clone(&cancel));
            let mut terminal: Option<(String, String)> = None;
            let res = backend.enroll_poll_loop(&cancel, &mut |ev| match ev {
                EnrollEvent::Progress {
                    stage,
                    stages_total,
                    progress_percent,
                    guidance,
                    retry,
                } => {
                    let mut sig = DbusMessage::signal(
                        sink.alloc_serial(),
                        BIOMETRICS_OBJECT_PATH,
                        BIOMETRICS_INTERFACE,
                        "EnrollProgress",
                        vec![
                            DbusValue::Uint32(stage),
                            DbusValue::Uint32(stages_total),
                            DbusValue::Uint32(progress_percent),
                            DbusValue::String(guidance),
                            DbusValue::Boolean(retry),
                        ],
                    );
                    sig.destination = target_dest.clone();
                    if sink.send(&sig).is_err() {
                        cancel.store(true, Ordering::SeqCst);
                    }
                }
                EnrollEvent::Done { status, id } => {
                    terminal = Some((status, id));
                }
            });
            let (status, id) = match (terminal, res) {
                (Some(done), _) => done,
                (None, _) => (
                    if cancel.load(Ordering::SeqCst) {
                        "cancelled".to_string()
                    } else {
                        "failed".to_string()
                    },
                    String::new(),
                ),
            };
            // Clear active capture BEFORE sending the terminal EnrollDone signal so an
            // immediate follow-up EnrollStart/VerifyStart never races with Busy.
            guard.clear_now();
            let mut sig = DbusMessage::signal(
                sink.alloc_serial(),
                BIOMETRICS_OBJECT_PATH,
                BIOMETRICS_INTERFACE,
                "EnrollDone",
                vec![DbusValue::String(status), DbusValue::String(id)],
            );
            sig.destination = target_dest;
            let _ = sink.send(&sig);
        }));
    }

    fn call_enroll_cancel(&mut self, msg: &DbusMessage, no_reply: bool) {
        if let Err((code, reason)) = self.check_auth(msg, AuthAction::EnrollCancel) {
            if !no_reply {
                self.reply_err(msg, code, &reason);
            }
            return;
        }
        let cancelled = {
            let guard = self.active.lock().ok();
            match guard.as_deref().and_then(|o| o.as_ref()) {
                Some(cap) if cap.kind == CaptureKind::Enroll => {
                    cap.cancel.store(true, Ordering::SeqCst);
                    true
                }
                _ => false,
            }
        };
        if !cancelled {
            if !no_reply {
                self.reply_err(msg, ERR_NO_ACTION_IN_PROGRESS, "No enrollment in progress");
            }
            return;
        }
        let _ = self.backend.cancel();
        if !no_reply {
            self.reply_ok(msg, vec![]);
        }
    }

    fn call_verify_start(&mut self, msg: &DbusMessage, no_reply: bool) {
        let Some(uid) = msg.body.first().and_then(DbusValue::as_u32) else {
            if !no_reply {
                self.reply_err(msg, ERR_INVALID_ARGS, "VerifyStart expects (u uid)");
            }
            return;
        };
        if let Err((code, reason)) = self.check_auth(msg, AuthAction::VerifyStart { target_uid: uid })
        {
            if !no_reply {
                self.reply_err(msg, code, &reason);
            }
            return;
        }
        let Some(owner_sender) = msg
            .sender
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(str::to_string)
        else {
            if !no_reply {
                self.reply_err(
                    msg,
                    ERR_PERMISSION_DENIED,
                    "caller must have a non-empty unique D-Bus sender name",
                );
            }
            return;
        };
        if self.is_busy() {
            if !no_reply {
                self.reply_err(msg, ERR_BUSY, "Another biometric operation is in progress");
            }
            return;
        }
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
        if let Err(e) = self.backend.verify_begin(uid) {
            if !no_reply {
                self.reply_err(msg, map_backend_error(&e), &e.to_string());
            }
            return;
        }

        let cancel = Arc::new(AtomicBool::new(false));
        if let Ok(mut g) = self.active.lock() {
            *g = Some(ActiveCapture {
                kind: CaptureKind::Verify,
                owner_sender: owner_sender.clone(),
                cancel: Arc::clone(&cancel),
            });
        }

        if !no_reply {
            self.reply_ok(msg, vec![]);
        }

        let backend = Arc::clone(&self.backend);
        let sink = self.sink.clone();
        let active = Arc::clone(&self.active);
        let target_dest = Some(owner_sender);
        self.worker = Some(thread::spawn(move || {
            let mut guard = ActiveGuard::new(active, Arc::clone(&cancel));
            let mut terminal: Option<(String, bool, String, String)> = None;
            let res = backend.verify_poll_loop(&cancel, &mut |ev| match ev {
                VerifyEvent::Result {
                    status,
                    matched,
                    id,
                    guidance,
                } => {
                    if let Some((prev_status, prev_matched, prev_id, prev_guidance)) =
                        terminal.replace((status, matched, id, guidance))
                    {
                        let mut sig = DbusMessage::signal(
                            sink.alloc_serial(),
                            BIOMETRICS_OBJECT_PATH,
                            BIOMETRICS_INTERFACE,
                            "VerifyResult",
                            vec![
                                DbusValue::String(prev_status),
                                DbusValue::Boolean(prev_matched),
                                DbusValue::String(prev_id),
                                DbusValue::String(prev_guidance),
                            ],
                        );
                        sig.destination = target_dest.clone();
                        if sink.send(&sig).is_err() {
                            cancel.store(true, Ordering::SeqCst);
                        }
                    }
                }
            });
            let (status, matched, id, guidance) = match (terminal, res) {
                (Some(done), _) => done,
                (None, _) => (
                    if cancel.load(Ordering::SeqCst) {
                        "cancelled".to_string()
                    } else {
                        "failed".to_string()
                    },
                    false,
                    String::new(),
                    "none".to_string(),
                ),
            };
            // Clear active capture BEFORE sending the terminal VerifyResult signal so an
            // immediate follow-up VerifyStart/EnrollStart never races with Busy.
            guard.clear_now();
            let mut sig = DbusMessage::signal(
                sink.alloc_serial(),
                BIOMETRICS_OBJECT_PATH,
                BIOMETRICS_INTERFACE,
                "VerifyResult",
                vec![
                    DbusValue::String(status),
                    DbusValue::Boolean(matched),
                    DbusValue::String(id),
                    DbusValue::String(guidance),
                ],
            );
            sig.destination = target_dest;
            let _ = sink.send(&sig);
        }));
    }

    fn call_verify_cancel(&mut self, msg: &DbusMessage, no_reply: bool) {
        let active_owner = self.active.lock().ok().and_then(|g| {
            g.as_ref().and_then(|c| {
                if c.kind == CaptureKind::Verify {
                    Some(c.owner_sender.clone())
                } else {
                    None
                }
            })
        });
        let peer = match self.check_auth(
            msg,
            AuthAction::VerifyCancel {
                active_owner: active_owner.as_deref(),
            },
        ) {
            Ok(p) => p,
            Err((code, reason)) => {
                if !no_reply {
                    self.reply_err(msg, code, &reason);
                }
                return;
            }
        };
        let cancelled = {
            let guard = self.active.lock().ok();
            match guard.as_deref().and_then(|o| o.as_ref()) {
                Some(cap)
                    if cap.kind == CaptureKind::Verify
                        && (peer.uid == 0 || cap.owner_sender == peer.sender) =>
                {
                    cap.cancel.store(true, Ordering::SeqCst);
                    true
                }
                _ => false,
            }
        };
        if !cancelled {
            if !no_reply {
                self.reply_err(msg, ERR_NO_ACTION_IN_PROGRESS, "No verification in progress");
            }
            return;
        }
        let _ = self.backend.cancel();
        if !no_reply {
            self.reply_ok(msg, vec![]);
        }
    }

    fn call_delete(&mut self, msg: &DbusMessage, no_reply: bool) {
        let (Some(uid), Some(id)) = (
            msg.body.first().and_then(DbusValue::as_u32),
            msg.body.get(1).and_then(DbusValue::as_str),
        ) else {
            if !no_reply {
                self.reply_err(msg, ERR_INVALID_ARGS, "Delete expects (u uid, s id)");
            }
            return;
        };
        if let Err((code, reason)) = self.check_auth(msg, AuthAction::Delete { target_uid: uid }) {
            if !no_reply {
                self.reply_err(msg, code, &reason);
            }
            return;
        }
        if self.is_busy() {
            if !no_reply {
                self.reply_err(msg, ERR_BUSY, "Another biometric operation is in progress");
            }
            return;
        }
        match self.backend.delete(uid, id) {
            Ok(()) => {
                self.cached_user_counts.remove(&uid);
                if !no_reply {
                    self.reply_ok(msg, vec![]);
                }
            }
            Err(e) => {
                if !no_reply {
                    self.reply_err(msg, map_backend_error(&e), &e.to_string());
                }
            }
        }
    }

    fn call_delete_all(&mut self, msg: &DbusMessage, no_reply: bool) {
        let Some(uid) = msg.body.first().and_then(DbusValue::as_u32) else {
            if !no_reply {
                self.reply_err(msg, ERR_INVALID_ARGS, "DeleteAll expects (u uid)");
            }
            return;
        };
        if let Err((code, reason)) = self.check_auth(msg, AuthAction::DeleteAll { target_uid: uid })
        {
            if !no_reply {
                self.reply_err(msg, code, &reason);
            }
            return;
        }
        if self.is_busy() {
            if !no_reply {
                self.reply_err(msg, ERR_BUSY, "Another biometric operation is in progress");
            }
            return;
        }
        match self.backend.delete_all(uid) {
            Ok(()) => {
                self.cached_user_counts.insert(uid, 0);
                if !no_reply {
                    self.reply_ok(msg, vec![]);
                }
            }
            Err(e) => {
                if !no_reply {
                    self.reply_err(msg, map_backend_error(&e), &e.to_string());
                }
            }
        }
    }

    fn reply_ok(&self, req: &DbusMessage, body: Vec<DbusValue>) {
        let reply = DbusMessage::method_return(
            self.sink.alloc_serial(),
            req.serial,
            req.sender.as_deref(),
            body,
        );
        let _ = self.sink.send(&reply);
    }

    fn reply_err(&self, req: &DbusMessage, err_name: &str, err_msg: &str) {
        let reply = DbusMessage::error_reply(
            self.sink.alloc_serial(),
            req.serial,
            req.sender.as_deref(),
            err_name,
            err_msg,
        );
        let _ = self.sink.send(&reply);
    }
}

impl Drop for BiometricsService {
    fn drop(&mut self) {
        self.shutdown_worker();
    }
}

fn map_auth_error(e: AuthError) -> (&'static str, String) {
    match e {
        AuthError::PermissionDenied(m) => (ERR_PERMISSION_DENIED, m),
        AuthError::InvalidTargetUid => (ERR_INVALID_ARGS, "invalid target uid".to_string()),
    }
}

fn map_backend_error(e: &BackendError) -> &'static str {
    match e {
        BackendError::NoSensor => ERR_NO_SENSOR,
        BackendError::Busy => ERR_BUSY,
        BackendError::NotFound => ERR_NOT_FOUND,
        BackendError::CapacityFull => ERR_CAPACITY_FULL,
        BackendError::Lockout => ERR_LOCKOUT,
        BackendError::ReadOnlyStore => ERR_READ_ONLY_STORE,
        BackendError::PermissionDenied(_) => ERR_PERMISSION_DENIED,
        BackendError::InvalidArg(_) => ERR_INVALID_ARGS,
        BackendError::Internal(_) => ERR_INTERNAL,
    }
}

fn read_machine_id() -> String {
    for path in ["/etc/machine-id", "/var/lib/dbus/machine-id"] {
        if let Ok(s) = std::fs::read_to_string(path) {
            let t = s.trim();
            if !t.is_empty() {
                return t.to_string();
            }
        }
    }
    "00000000000000000000000000000000".to_string()
}

pub fn introspect_xml(path: &str) -> Option<String> {
    const DOCTYPE: &str = r#"<!DOCTYPE node PUBLIC "-//freedesktop//DTD D-BUS Object Introspection 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/introspect.dtd">"#;
    match path {
        "/" => Some(format!("{DOCTYPE}\n<node>\n  <node name=\"io\"/>\n</node>\n")),
        "/io" => Some(format!(
            "{DOCTYPE}\n<node>\n  <node name=\"rouge\"/>\n</node>\n"
        )),
        "/io/rouge" => Some(format!(
            "{DOCTYPE}\n<node>\n  <node name=\"Biometrics\"/>\n</node>\n"
        )),
        BIOMETRICS_OBJECT_PATH => Some(format!("{DOCTYPE}\n{BIOMETRICS_INTROSPECT_XML}")),
        _ => None,
    }
}

pub const BIOMETRICS_INTROSPECT_XML: &str = r#"<node>
  <interface name="org.freedesktop.DBus.Introspectable">
    <method name="Introspect">
      <arg type="s" name="xml_data" direction="out"/>
    </method>
  </interface>
  <interface name="org.freedesktop.DBus.Properties">
    <method name="Get">
      <arg type="s" name="interface_name" direction="in"/>
      <arg type="s" name="property_name" direction="in"/>
      <arg type="v" name="value" direction="out"/>
    </method>
    <method name="GetAll">
      <arg type="s" name="interface_name" direction="in"/>
      <arg type="a{sv}" name="properties" direction="out"/>
    </method>
    <method name="Set">
      <arg type="s" name="interface_name" direction="in"/>
      <arg type="s" name="property_name" direction="in"/>
      <arg type="v" name="value" direction="in"/>
    </method>
  </interface>
  <interface name="org.freedesktop.DBus.Peer">
    <method name="Ping"/>
    <method name="GetMachineId">
      <arg type="s" name="machine_uuid" direction="out"/>
    </method>
  </interface>
  <interface name="io.rouge.Biometrics">
    <method name="Status">
      <arg type="a{sv}" name="status" direction="out"/>
    </method>
    <method name="ListEnrolled">
      <arg type="u" name="uid" direction="in"/>
      <arg type="a(ssu)" name="prints" direction="out"/>
    </method>
    <method name="EnrollStart">
      <arg type="u" name="uid" direction="in"/>
      <arg type="s" name="label" direction="in"/>
    </method>
    <method name="EnrollCancel"/>
    <method name="VerifyStart">
      <arg type="u" name="uid" direction="in"/>
    </method>
    <method name="VerifyCancel"/>
    <method name="Delete">
      <arg type="u" name="uid" direction="in"/>
      <arg type="s" name="id" direction="in"/>
    </method>
    <method name="DeleteAll">
      <arg type="u" name="uid" direction="in"/>
    </method>
    <signal name="EnrollProgress">
      <arg type="u" name="stage"/>
      <arg type="u" name="stages_total"/>
      <arg type="u" name="progress_percent"/>
      <arg type="s" name="guidance"/>
      <arg type="b" name="retry"/>
    </signal>
    <signal name="EnrollDone">
      <arg type="s" name="status"/>
      <arg type="s" name="id"/>
    </signal>
    <signal name="VerifyResult">
      <arg type="s" name="status"/>
      <arg type="b" name="matched"/>
      <arg type="s" name="id"/>
      <arg type="s" name="guidance"/>
    </signal>
    <property name="SensorPresent" type="b" access="read"/>
    <property name="EnrolledCount" type="u" access="read"/>
    <property name="Capacity" type="u" access="read"/>
    <property name="EnrollStages" type="u" access="read"/>
    <property name="LockedOut" type="b" access="read"/>
    <property name="Busy" type="b" access="read"/>
  </interface>
</node>
"#;

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicU32;

    use super::*;
    use crate::auth::{MockPeerResolver, PeerIdentity};
    use crate::backend::EnrolledPrint;

    struct StubBackend {
        enrolled: Mutex<Vec<EnrolledPrint>>,
    }

    impl StubBackend {
        fn new() -> Self {
            Self {
                enrolled: Mutex::new(vec![EnrolledPrint {
                    id: "0123456789abcdef0123456789abcdef".into(),
                    label: "Right Index".into(),
                    finger: 7,
                    owner_uid: Some(1000),
                }]),
            }
        }
    }

    impl BiometricsBackend for StubBackend {
        fn status(&self) -> Result<DeviceStatus, BackendError> {
            Ok(DeviceStatus {
                sensor_present: true,
                sensor_name: "Apple Touch ID (built-in)".into(),
                enrolled_count: self.enrolled.lock().unwrap().len() as u32,
                ..DeviceStatus::default()
            })
        }

        fn list_enrolled(&self, uid: u32) -> Result<Vec<EnrolledPrint>, BackendError> {
            Ok(self
                .enrolled
                .lock()
                .unwrap()
                .iter()
                .filter(|p| p.owner_uid == Some(uid))
                .cloned()
                .collect())
        }

        fn enroll_begin(&self, _uid: u32, _label: &str) -> Result<(), BackendError> {
            Ok(())
        }

        fn enroll_poll_loop(
            &self,
            _cancel: &AtomicBool,
            on_event: &mut dyn FnMut(EnrollEvent),
        ) -> Result<(), BackendError> {
            on_event(EnrollEvent::Done {
                status: "completed".into(),
                id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
            });
            Ok(())
        }

        fn verify_begin(&self, _uid: u32) -> Result<(), BackendError> {
            Ok(())
        }

        fn verify_poll_loop(
            &self,
            _cancel: &AtomicBool,
            on_event: &mut dyn FnMut(VerifyEvent),
        ) -> Result<(), BackendError> {
            on_event(VerifyEvent::Result {
                status: "match".into(),
                matched: true,
                id: "0123456789abcdef0123456789abcdef".into(),
                guidance: "none".into(),
            });
            Ok(())
        }

        fn cancel(&self) -> Result<(), BackendError> {
            Ok(())
        }

        fn delete(&self, uid: u32, id_hex: &str) -> Result<(), BackendError> {
            let mut g = self.enrolled.lock().unwrap();
            let before = g.len();
            g.retain(|p| !(p.owner_uid == Some(uid) && p.id == id_hex));
            if g.len() == before {
                return Err(BackendError::NotFound);
            }
            Ok(())
        }

        fn delete_all(&self, uid: u32) -> Result<(), BackendError> {
            self.enrolled.lock().unwrap().retain(|p| p.owner_uid != Some(uid));
            Ok(())
        }
    }

    fn call(sender: &str, serial: u32, iface: &str, member: &str, body: Vec<DbusValue>) -> DbusMessage {
        let mut m = DbusMessage::method_call(
            serial,
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            iface,
            member,
            body,
        );
        m.sender = Some(sender.to_string());
        m
    }

    #[test]
    fn service_enforces_strict_authorization_and_introspect() {
        let backend = Arc::new(StubBackend::new());
        let resolver = Arc::new(MockPeerResolver::new());
        resolver.insert(PeerIdentity {
            sender: ":1.1".into(),
            uid: 0,
            pid: 1,
            is_active_seat0_user: false,
            is_sandboxed: false,
        });
        resolver.insert(PeerIdentity {
            sender: ":1.10".into(),
            uid: 1000,
            pid: 1000,
            is_active_seat0_user: true,
            is_sandboxed: false,
        });
        resolver.insert(PeerIdentity {
            sender: ":1.20".into(),
            uid: 1001,
            pid: 1001,
            is_active_seat0_user: false,
            is_sandboxed: false,
        });
        resolver.insert(PeerIdentity {
            sender: ":1.30".into(),
            uid: 1000,
            pid: 1002,
            is_active_seat0_user: true,
            is_sandboxed: true,
        });

        let collected = Arc::new(Mutex::new(Vec::new()));
        let sink = SignalSink::Collect {
            msgs: Arc::clone(&collected),
            next_serial: Arc::new(AtomicU32::new(1)),
        };
        let mut svc = BiometricsService::new(backend, resolver, sink);

        // Introspect works for anyone and lists io.rouge.Biometrics.
        svc.handle_message(&call(
            ":1.20",
            1,
            DBUS_INTERFACE_INTROSPECTABLE,
            "Introspect",
            vec![],
        ));
        {
            let m = collected.lock().unwrap().pop().unwrap();
            assert_eq!(m.msg_type, MessageType::MethodReturn);
            assert!(m.body[0].as_str().unwrap().contains("io.rouge.Biometrics"));
        }

        // Inactive user (:1.20) denied Status, ListEnrolled, VerifyStart, EnrollStart, Delete.
        for (member, body) in [
            ("Status", vec![]),
            ("ListEnrolled", vec![DbusValue::Uint32(1001)]),
            ("VerifyStart", vec![DbusValue::Uint32(1001)]),
            (
                "EnrollStart",
                vec![DbusValue::Uint32(1001), DbusValue::String("Thumb".into())],
            ),
            (
                "Delete",
                vec![
                    DbusValue::Uint32(1001),
                    DbusValue::String("0123456789abcdef0123456789abcdef".into()),
                ],
            ),
            ("DeleteAll", vec![DbusValue::Uint32(1001)]),
        ] {
            svc.handle_message(&call(":1.20", 2, BIOMETRICS_INTERFACE, member, body));
            let m = collected.lock().unwrap().pop().unwrap();
            assert_eq!(m.msg_type, MessageType::Error, "{member} should fail");
            assert_eq!(m.error_name.as_deref(), Some(ERR_PERMISSION_DENIED));
        }

        // Sandboxed active user (:1.30) denied even for own UID.
        svc.handle_message(&call(
            ":1.30",
            3,
            BIOMETRICS_INTERFACE,
            "VerifyStart",
            vec![DbusValue::Uint32(1000)],
        ));
        let m = collected.lock().unwrap().pop().unwrap();
        assert_eq!(m.error_name.as_deref(), Some(ERR_PERMISSION_DENIED));

        // Active user (:1.10) allowed Status and ListEnrolled(1000), denied ListEnrolled(1001) and EnrollStart(1000).
        svc.handle_message(&call(":1.10", 4, BIOMETRICS_INTERFACE, "Status", vec![]));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().msg_type,
            MessageType::MethodReturn
        );
        svc.handle_message(&call(
            ":1.10",
            5,
            BIOMETRICS_INTERFACE,
            "ListEnrolled",
            vec![DbusValue::Uint32(1000)],
        ));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().msg_type,
            MessageType::MethodReturn
        );
        svc.handle_message(&call(
            ":1.10",
            6,
            BIOMETRICS_INTERFACE,
            "ListEnrolled",
            vec![DbusValue::Uint32(1001)],
        ));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().error_name.as_deref(),
            Some(ERR_PERMISSION_DENIED)
        );
        svc.handle_message(&call(
            ":1.10",
            7,
            BIOMETRICS_INTERFACE,
            "EnrollStart",
            vec![DbusValue::Uint32(1000), DbusValue::String("Thumb".into())],
        ));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().error_name.as_deref(),
            Some(ERR_PERMISSION_DENIED)
        );

        // Root (:1.1) allowed Delete(1000, ...).
        svc.handle_message(&call(
            ":1.1",
            8,
            BIOMETRICS_INTERFACE,
            "Delete",
            vec![
                DbusValue::Uint32(1000),
                DbusValue::String("0123456789abcdef0123456789abcdef".into()),
            ],
        ));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().msg_type,
            MessageType::MethodReturn
        );
    }

    #[test]
    fn per_user_enrolled_count_and_unicast_signals_and_enroll_uid_range() {
        let backend = Arc::new(StubBackend::new());
        backend.enrolled.lock().unwrap().push(EnrolledPrint {
            id: "11111111111111111111111111111111".into(),
            label: "Bob Thumb".into(),
            finger: 1,
            owner_uid: Some(1001),
        });

        let resolver = Arc::new(MockPeerResolver::new());
        resolver.insert(PeerIdentity {
            sender: ":1.1".into(),
            uid: 0,
            pid: 1,
            is_active_seat0_user: false,
            is_sandboxed: false,
        });
        resolver.insert(PeerIdentity {
            sender: ":1.10".into(),
            uid: 1000,
            pid: 1000,
            is_active_seat0_user: true,
            is_sandboxed: false,
        });

        let collected = Arc::new(Mutex::new(Vec::new()));
        let sink = SignalSink::Collect {
            msgs: Arc::clone(&collected),
            next_serial: Arc::new(AtomicU32::new(1)),
        };
        let mut svc = BiometricsService::new(backend, resolver, sink);

        let dict_u32 = |dict: &[DbusValue], key: &str| -> Option<u32> {
            dict.iter().find_map(|item| match item {
                DbusValue::DictEntry(k, v) if k.as_str() == Some(key) => match v.as_ref() {
                    DbusValue::Variant(inner) => inner.as_u32(),
                    _ => None,
                },
                _ => None,
            })
        };

        // Alice (uid 1000) sees ONLY her own enrolled-count == 1 in Status, Properties.Get, Properties.GetAll.
        svc.handle_message(&call(":1.10", 1, BIOMETRICS_INTERFACE, "Status", vec![]));
        let st_alice = collected.lock().unwrap().pop().unwrap();
        assert_eq!(
            dict_u32(st_alice.body[0].as_array().unwrap(), "enrolled-count"),
            Some(1)
        );

        svc.handle_message(&call(
            ":1.10",
            2,
            DBUS_INTERFACE_PROPERTIES,
            "Get",
            vec![
                DbusValue::String(BIOMETRICS_INTERFACE.into()),
                DbusValue::String("EnrolledCount".into()),
            ],
        ));
        let prop_alice = collected.lock().unwrap().pop().unwrap();
        assert_eq!(
            prop_alice.body[0].clone().into_variant_inner().and_then(|v| v.as_u32()),
            Some(1)
        );

        svc.handle_message(&call(
            ":1.10",
            3,
            DBUS_INTERFACE_PROPERTIES,
            "GetAll",
            vec![DbusValue::String(BIOMETRICS_INTERFACE.into())],
        ));
        let all_alice = collected.lock().unwrap().pop().unwrap();
        assert_eq!(
            dict_u32(all_alice.body[0].as_array().unwrap(), "EnrolledCount"),
            Some(1)
        );

        // Root (uid 0) sees the global enrolled-count == 2 in Status and Properties.Get.
        svc.handle_message(&call(":1.1", 4, BIOMETRICS_INTERFACE, "Status", vec![]));
        let st_root = collected.lock().unwrap().pop().unwrap();
        assert_eq!(
            dict_u32(st_root.body[0].as_array().unwrap(), "enrolled-count"),
            Some(2)
        );

        svc.handle_message(&call(
            ":1.1",
            5,
            DBUS_INTERFACE_PROPERTIES,
            "Get",
            vec![
                DbusValue::String(BIOMETRICS_INTERFACE.into()),
                DbusValue::String("EnrolledCount".into()),
            ],
        ));
        let prop_root = collected.lock().unwrap().pop().unwrap();
        assert_eq!(
            prop_root.body[0].clone().into_variant_inner().and_then(|v| v.as_u32()),
            Some(2)
        );

        // EnrollStart rejects UID 0 and system UID 851 with ERR_INVALID_ARGS.
        for bad_uid in [0u32, 851, 999, 60001] {
            svc.handle_message(&call(
                ":1.1",
                6,
                BIOMETRICS_INTERFACE,
                "EnrollStart",
                vec![DbusValue::Uint32(bad_uid), DbusValue::String("Index".into())],
            ));
            let err = collected.lock().unwrap().pop().unwrap();
            assert_eq!(err.msg_type, MessageType::Error);
            assert_eq!(
                err.error_name.as_deref(),
                Some(ERR_INVALID_ARGS),
                "EnrollStart({bad_uid}) must return InvalidArgs"
            );
        }

        // Unicast signals: EnrollStart from :1.1 sends EnrollDone with destination == Some(":1.1").
        collected.lock().unwrap().clear();
        svc.handle_message(&call(
            ":1.1",
            7,
            BIOMETRICS_INTERFACE,
            "EnrollStart",
            vec![DbusValue::Uint32(1000), DbusValue::String("Thumb".into())],
        ));
        svc.shutdown_worker();
        let enroll_msgs = collected.lock().unwrap().drain(..).collect::<Vec<_>>();
        let done_sig = enroll_msgs
            .iter()
            .find(|m| m.msg_type == MessageType::Signal && m.member.as_deref() == Some("EnrollDone"))
            .expect("missing EnrollDone signal");
        assert_eq!(done_sig.destination.as_deref(), Some(":1.1"));

        // Unicast signals: VerifyStart from :1.10 sends VerifyResult with destination == Some(":1.10").
        svc.handle_message(&call(
            ":1.10",
            8,
            BIOMETRICS_INTERFACE,
            "VerifyStart",
            vec![DbusValue::Uint32(1000)],
        ));
        svc.shutdown_worker();
        let verify_msgs = collected.lock().unwrap().drain(..).collect::<Vec<_>>();
        let verify_sig = verify_msgs
            .iter()
            .find(|m| m.msg_type == MessageType::Signal && m.member.as_deref() == Some("VerifyResult"))
            .expect("missing VerifyResult signal");
        assert_eq!(verify_sig.destination.as_deref(), Some(":1.10"));
    }

    #[test]
    fn list_enrolled_busy_and_spoofed_name_owner_changed_ignored() {
        struct BlockingBackend;
        impl BiometricsBackend for BlockingBackend {
            fn status(&self) -> Result<DeviceStatus, BackendError> {
                Ok(DeviceStatus {
                    sensor_present: true,
                    ..DeviceStatus::default()
                })
            }
            fn list_enrolled(&self, _uid: u32) -> Result<Vec<EnrolledPrint>, BackendError> {
                Ok(vec![])
            }
            fn enroll_begin(&self, _uid: u32, _label: &str) -> Result<(), BackendError> {
                Ok(())
            }
            fn enroll_poll_loop(
                &self,
                cancel: &AtomicBool,
                on_event: &mut dyn FnMut(EnrollEvent),
            ) -> Result<(), BackendError> {
                while !cancel.load(Ordering::SeqCst) {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                on_event(EnrollEvent::Done {
                    status: "cancelled".into(),
                    id: String::new(),
                });
                Ok(())
            }
            fn verify_begin(&self, _uid: u32) -> Result<(), BackendError> {
                Ok(())
            }
            fn verify_poll_loop(
                &self,
                cancel: &AtomicBool,
                on_event: &mut dyn FnMut(VerifyEvent),
            ) -> Result<(), BackendError> {
                while !cancel.load(Ordering::SeqCst) {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                on_event(VerifyEvent::Result {
                    status: "cancelled".into(),
                    matched: false,
                    id: String::new(),
                    guidance: "none".into(),
                });
                Ok(())
            }
            fn cancel(&self) -> Result<(), BackendError> {
                Ok(())
            }
            fn delete(&self, _uid: u32, _id_hex: &str) -> Result<(), BackendError> {
                Ok(())
            }
            fn delete_all(&self, _uid: u32) -> Result<(), BackendError> {
                Ok(())
            }
        }

        let resolver = Arc::new(MockPeerResolver::with_default_root());
        let collected = Arc::new(Mutex::new(Vec::new()));
        let sink = SignalSink::Collect {
            msgs: Arc::clone(&collected),
            next_serial: Arc::new(AtomicU32::new(1)),
        };
        let mut svc = BiometricsService::new(Arc::new(BlockingBackend), resolver, sink);

        svc.handle_message(&call(
            ":1.50",
            1,
            BIOMETRICS_INTERFACE,
            "VerifyStart",
            vec![DbusValue::Uint32(1000)],
        ));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().msg_type,
            MessageType::MethodReturn
        );
        assert!(svc.is_busy());

        // ListEnrolled MUST reject with ERR_BUSY while capture is in flight!
        svc.handle_message(&call(
            ":1.50",
            2,
            BIOMETRICS_INTERFACE,
            "ListEnrolled",
            vec![DbusValue::Uint32(1000)],
        ));
        let busy_err = collected.lock().unwrap().pop().unwrap();
        assert_eq!(busy_err.msg_type, MessageType::Error);
        assert_eq!(busy_err.error_name.as_deref(), Some(ERR_BUSY));

        // Spoofed NameOwnerChanged from ":1.99" MUST be ignored (capture stays active!).
        let mut spoof = DbusMessage::signal(
            3,
            "/org/freedesktop/DBus",
            DBUS_INTERFACE_DBUS,
            "NameOwnerChanged",
            vec![
                DbusValue::String(":1.50".into()),
                DbusValue::String(":1.50".into()),
                DbusValue::String(String::new()),
            ],
        );
        spoof.sender = Some(":1.99".into());
        svc.handle_message(&spoof);
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert!(svc.is_busy(), "spoofed NameOwnerChanged must NOT cancel active capture");

        // N4/A4: Genuine NameOwnerChanged for a well-known name released by ":1.50"
        // MUST NOT cancel ":1.50"'s active capture!
        let mut well_known_release = DbusMessage::signal(
            4,
            "/org/freedesktop/DBus",
            DBUS_INTERFACE_DBUS,
            "NameOwnerChanged",
            vec![
                DbusValue::String("com.example.App".into()),
                DbusValue::String(":1.50".into()),
                DbusValue::String(String::new()),
            ],
        );
        well_known_release.sender = Some(DBUS_SERVICE_DBUS.into());
        svc.handle_message(&well_known_release);
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert!(
            svc.is_busy(),
            "releasing a well-known name must NOT cancel the caller's active capture"
        );

        // Genuine NameOwnerChanged for the unique name ":1.50" from org.freedesktop.DBus cancels!
        let mut genuine = DbusMessage::signal(
            5,
            "/org/freedesktop/DBus",
            DBUS_INTERFACE_DBUS,
            "NameOwnerChanged",
            vec![
                DbusValue::String(":1.50".into()),
                DbusValue::String(":1.50".into()),
                DbusValue::String(String::new()),
            ],
        );
        genuine.sender = Some(DBUS_SERVICE_DBUS.into());
        svc.handle_message(&genuine);
        svc.shutdown_worker();
        assert!(!svc.is_busy());
    }

    #[test]
    fn n3_per_caller_busy_and_verify_cancel_anti_oracle() {
        struct HoldBackend;
        impl BiometricsBackend for HoldBackend {
            fn status(&self) -> Result<DeviceStatus, BackendError> {
                Ok(DeviceStatus {
                    sensor_present: true,
                    ..DeviceStatus::default()
                })
            }
            fn list_enrolled(&self, _uid: u32) -> Result<Vec<EnrolledPrint>, BackendError> {
                Ok(vec![])
            }
            fn enroll_begin(&self, _uid: u32, _label: &str) -> Result<(), BackendError> {
                Ok(())
            }
            fn enroll_poll_loop(
                &self,
                cancel: &AtomicBool,
                on_event: &mut dyn FnMut(EnrollEvent),
            ) -> Result<(), BackendError> {
                while !cancel.load(Ordering::SeqCst) {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                on_event(EnrollEvent::Done {
                    status: "cancelled".into(),
                    id: String::new(),
                });
                Ok(())
            }
            fn verify_begin(&self, _uid: u32) -> Result<(), BackendError> {
                Ok(())
            }
            fn verify_poll_loop(
                &self,
                cancel: &AtomicBool,
                on_event: &mut dyn FnMut(VerifyEvent),
            ) -> Result<(), BackendError> {
                while !cancel.load(Ordering::SeqCst) {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                on_event(VerifyEvent::Result {
                    status: "cancelled".into(),
                    matched: false,
                    id: String::new(),
                    guidance: "none".into(),
                });
                Ok(())
            }
            fn cancel(&self) -> Result<(), BackendError> {
                Ok(())
            }
            fn delete(&self, _uid: u32, _id_hex: &str) -> Result<(), BackendError> {
                Ok(())
            }
            fn delete_all(&self, _uid: u32) -> Result<(), BackendError> {
                Ok(())
            }
        }

        let resolver = Arc::new(MockPeerResolver::new());
        resolver.insert(PeerIdentity {
            sender: ":1.1".into(),
            uid: 0,
            pid: 1,
            is_active_seat0_user: false,
            is_sandboxed: false,
        });
        resolver.insert(PeerIdentity {
            sender: ":1.10".into(),
            uid: 1000,
            pid: 1000,
            is_active_seat0_user: true,
            is_sandboxed: false,
        });
        resolver.insert(PeerIdentity {
            sender: ":1.11".into(),
            uid: 1000,
            pid: 1001,
            is_active_seat0_user: true,
            is_sandboxed: false,
        });

        let collected = Arc::new(Mutex::new(Vec::new()));
        let sink = SignalSink::Collect {
            msgs: Arc::clone(&collected),
            next_serial: Arc::new(AtomicU32::new(1)),
        };
        let mut svc = BiometricsService::new(Arc::new(HoldBackend), resolver, sink);

        let dict_bool = |dict: &[DbusValue], key: &str| -> Option<bool> {
            dict.iter().find_map(|item| match item {
                DbusValue::DictEntry(k, v) if k.as_str() == Some(key) => match v.as_ref() {
                    DbusValue::Variant(inner) => inner.as_bool(),
                    _ => None,
                },
                _ => None,
            })
        };

        let check_busy = |svc: &mut BiometricsService, sender: &str, expected: bool, label: &str| {
            svc.handle_message(&call(sender, 10, BIOMETRICS_INTERFACE, "Status", vec![]));
            let st = collected.lock().unwrap().pop().unwrap();
            assert_eq!(
                dict_bool(st.body[0].as_array().unwrap(), "busy"),
                Some(expected),
                "{label}: Status().busy"
            );

            svc.handle_message(&call(
                sender,
                11,
                DBUS_INTERFACE_PROPERTIES,
                "Get",
                vec![
                    DbusValue::String(BIOMETRICS_INTERFACE.into()),
                    DbusValue::String("Busy".into()),
                ],
            ));
            let prop = collected.lock().unwrap().pop().unwrap();
            assert_eq!(
                prop.body[0].clone().into_variant_inner().and_then(|v| v.as_bool()),
                Some(expected),
                "{label}: Properties.Get(Busy)"
            );

            svc.handle_message(&call(
                sender,
                12,
                DBUS_INTERFACE_PROPERTIES,
                "GetAll",
                vec![DbusValue::String(BIOMETRICS_INTERFACE.into())],
            ));
            let all = collected.lock().unwrap().pop().unwrap();
            assert_eq!(
                dict_bool(all.body[0].as_array().unwrap(), "Busy"),
                Some(expected),
                "{label}: Properties.GetAll().Busy"
            );
        };

        // 1. When idle: non-root VerifyCancel returns NoActionInProgress.
        svc.handle_message(&call(":1.10", 1, BIOMETRICS_INTERFACE, "VerifyCancel", vec![]));
        let err_idle = collected.lock().unwrap().pop().unwrap();
        assert_eq!(err_idle.error_name.as_deref(), Some(ERR_NO_ACTION_IN_PROGRESS));

        // 2. While root (:1.1) is verifying:
        //    - root sees busy=true
        //    - non-root (:1.10) sees busy=false in Status, Properties.Get("Busy"), Properties.GetAll
        //    - non-root (:1.10) calling VerifyCancel gets NoActionInProgress (NEVER PermissionDenied!)
        //      and does NOT cancel root's verification.
        svc.handle_message(&call(
            ":1.1",
            2,
            BIOMETRICS_INTERFACE,
            "VerifyStart",
            vec![DbusValue::Uint32(1000)],
        ));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().msg_type,
            MessageType::MethodReturn
        );
        check_busy(&mut svc, ":1.1", true, "root during root capture");
        check_busy(&mut svc, ":1.10", false, "non-root during root capture");

        svc.handle_message(&call(":1.10", 3, BIOMETRICS_INTERFACE, "VerifyCancel", vec![]));
        let err_other = collected.lock().unwrap().pop().unwrap();
        assert_eq!(
            err_other.error_name.as_deref(),
            Some(ERR_NO_ACTION_IN_PROGRESS),
            "non-root VerifyCancel during another caller's verify must return NoActionInProgress"
        );
        assert!(svc.is_busy(), "non-owner VerifyCancel must not cancel root's verify");

        // Root cancels its own verify.
        svc.handle_message(&call(":1.1", 4, BIOMETRICS_INTERFACE, "VerifyCancel", vec![]));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().msg_type,
            MessageType::MethodReturn
        );
        svc.shutdown_worker();
        collected.lock().unwrap().clear();

        // 3. While non-root :1.10 is verifying:
        //    - :1.10 sees busy=true (owns capture)
        //    - :1.11 (another non-root caller) sees busy=false
        //    - root (:1.1) sees busy=true
        //    - :1.11 VerifyCancel returns NoActionInProgress (never PermissionDenied)
        //    - root (:1.1) VerifyCancel cancels :1.10's verify cleanly!
        svc.handle_message(&call(
            ":1.10",
            5,
            BIOMETRICS_INTERFACE,
            "VerifyStart",
            vec![DbusValue::Uint32(1000)],
        ));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().msg_type,
            MessageType::MethodReturn
        );
        check_busy(&mut svc, ":1.10", true, "owner non-root during own capture");
        check_busy(&mut svc, ":1.11", false, "other non-root during peer capture");
        check_busy(&mut svc, ":1.1", true, "root during non-root capture");

        svc.handle_message(&call(":1.11", 6, BIOMETRICS_INTERFACE, "VerifyCancel", vec![]));
        let err_peer = collected.lock().unwrap().pop().unwrap();
        assert_eq!(err_peer.error_name.as_deref(), Some(ERR_NO_ACTION_IN_PROGRESS));
        assert!(svc.is_busy());

        svc.handle_message(&call(":1.1", 7, BIOMETRICS_INTERFACE, "VerifyCancel", vec![]));
        assert_eq!(
            collected.lock().unwrap().pop().unwrap().msg_type,
            MessageType::MethodReturn
        );
        svc.shutdown_worker();
    }

    #[test]
    fn a5_active_cleared_before_terminal_signal_so_immediate_followup_never_returns_busy() {
        use std::os::unix::net::UnixStream;
        use crate::dbus::read_message;

        // Backend whose poll loop does post-callback cleanup delay before returning,
        // proving terminal signal is NOT sent until AFTER poll loop finishes & active is cleared!
        struct DelayedReturnBackend;
        impl BiometricsBackend for DelayedReturnBackend {
            fn status(&self) -> Result<DeviceStatus, BackendError> {
                Ok(DeviceStatus {
                    sensor_present: true,
                    ..DeviceStatus::default()
                })
            }
            fn list_enrolled(&self, _uid: u32) -> Result<Vec<EnrolledPrint>, BackendError> {
                Ok(vec![])
            }
            fn enroll_begin(&self, _uid: u32, _label: &str) -> Result<(), BackendError> {
                Ok(())
            }
            fn enroll_poll_loop(
                &self,
                _cancel: &AtomicBool,
                on_event: &mut dyn FnMut(EnrollEvent),
            ) -> Result<(), BackendError> {
                on_event(EnrollEvent::Done {
                    status: "completed".into(),
                    id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
                });
                // Simulate cleanup work occurring after callback before poll loop returns.
                std::thread::sleep(std::time::Duration::from_millis(15));
                Ok(())
            }
            fn verify_begin(&self, _uid: u32) -> Result<(), BackendError> {
                Ok(())
            }
            fn verify_poll_loop(
                &self,
                _cancel: &AtomicBool,
                on_event: &mut dyn FnMut(VerifyEvent),
            ) -> Result<(), BackendError> {
                on_event(VerifyEvent::Result {
                    status: "match".into(),
                    matched: true,
                    id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
                    guidance: "none".into(),
                });
                std::thread::sleep(std::time::Duration::from_millis(15));
                Ok(())
            }
            fn cancel(&self) -> Result<(), BackendError> {
                Ok(())
            }
            fn delete(&self, _uid: u32, _id_hex: &str) -> Result<(), BackendError> {
                Ok(())
            }
            fn delete_all(&self, _uid: u32) -> Result<(), BackendError> {
                Ok(())
            }
        }

        let (writer_sock, mut reader_sock) = UnixStream::pair().unwrap();
        let writer = DbusWriter::new(writer_sock, 1);
        let resolver = Arc::new(MockPeerResolver::with_default_root());
        let mut svc = BiometricsService::new(
            Arc::new(DelayedReturnBackend),
            resolver,
            SignalSink::Writer(writer),
        );

        // Repeat EnrollStart -> wait EnrollDone -> IMMEDIATE VerifyStart -> wait VerifyResult
        // with ZERO sleeps! Every single follow-up MUST see is_busy() == false and succeed!
        for round in 0..5u32 {
            svc.handle_message(&call(
                ":1.1",
                round * 2 + 1,
                BIOMETRICS_INTERFACE,
                "EnrollStart",
                vec![DbusValue::Uint32(1000), DbusValue::String("Thumb".into())],
            ));
            let rep = read_message(&mut reader_sock).unwrap();
            assert_eq!(rep.msg_type, MessageType::MethodReturn, "round {round} EnrollStart");

            let sig = read_message(&mut reader_sock).unwrap();
            assert_eq!(sig.msg_type, MessageType::Signal);
            assert_eq!(sig.member.as_deref(), Some("EnrollDone"));
            // The instant EnrollDone arrives, active MUST already be cleared!
            assert!(!svc.is_busy(), "round {round}: active still set when EnrollDone arrived");

            // Immediate follow-up VerifyStart (zero sleep!) MUST succeed (never Busy).
            svc.handle_message(&call(
                ":1.1",
                round * 2 + 2,
                BIOMETRICS_INTERFACE,
                "VerifyStart",
                vec![DbusValue::Uint32(1000)],
            ));
            let vrep = read_message(&mut reader_sock).unwrap();
            assert_eq!(vrep.msg_type, MessageType::MethodReturn, "round {round} VerifyStart");

            let vsig = read_message(&mut reader_sock).unwrap();
            assert_eq!(vsig.msg_type, MessageType::Signal);
            assert_eq!(vsig.member.as_deref(), Some("VerifyResult"));
            assert!(!svc.is_busy(), "round {round}: active still set when VerifyResult arrived");
        }
        svc.shutdown_worker();
    }

    #[test]
    fn empty_or_missing_sender_never_emits_broadcast_signal() {
        let backend = Arc::new(StubBackend::new());
        let resolver = Arc::new(MockPeerResolver::with_default_root());
        let collected = Arc::new(Mutex::new(Vec::new()));
        let sink = SignalSink::Collect {
            msgs: Arc::clone(&collected),
            next_serial: Arc::new(AtomicU32::new(1)),
        };
        let mut svc = BiometricsService::new(backend, resolver, sink);

        for (member, body) in [
            (
                "EnrollStart",
                vec![DbusValue::Uint32(1000), DbusValue::String("Thumb".into())],
            ),
            ("VerifyStart", vec![DbusValue::Uint32(1000)]),
        ] {
            for sender in [None, Some(String::new())] {
                collected.lock().unwrap().clear();
                let mut m = DbusMessage::method_call(
                    1,
                    BIOMETRICS_BUS_NAME,
                    BIOMETRICS_OBJECT_PATH,
                    BIOMETRICS_INTERFACE,
                    member,
                    body.clone(),
                );
                m.sender = sender;
                svc.handle_message(&m);
                svc.shutdown_worker();

                let msgs = collected.lock().unwrap();
                assert_eq!(msgs.len(), 1, "{member} with empty/missing sender must only reply error");
                assert_eq!(msgs[0].msg_type, MessageType::Error);
                assert_eq!(msgs[0].error_name.as_deref(), Some(ERR_PERMISSION_DENIED));
                assert!(
                    msgs.iter().all(|x| x.msg_type != MessageType::Signal),
                    "must NEVER emit a broadcast signal when sender is empty/missing"
                );
            }
        }
    }
}
