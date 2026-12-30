// SPDX-License-Identifier: GPL-3.0-only
//! Root-only Varlink service dispatcher and single-decision-point capture
//! state machine for `com.rougeos.Biometrics`.
//!
//! Invariants enforced here:
//! - Root-only boundary: `*caller.kind() == Kind::Root` is checked BEFORE
//!   reading any request byte; non-root callers receive `NotAllowed`.
//! - Single exclusive slot under `Mutex<CaptureState>`: serializes captures
//!   (`Verify`/`Enroll`) and short ops (`ListEnrolled`/`Delete`/`DeleteAll`).
//! - Cancel pipe (`pipe2(O_NONBLOCK | O_CLOEXEC)`): peer close (`POLLHUP`/
//!   `POLLRDHUP`/EOF), `write_message` error (`B3`), and `SIGTERM` set cancel
//!   scoped via `Arc::ptr_eq` and wake the worker immediately.
//! - Panic containment (`#8`): `catch_unwind` routes any worker panic through
//!   the same single-terminal-reply + `IOC_CANCEL` + leftover-cleanup path.
//! - Aborted enrollment cleanup: runs BEFORE committing the final reply; if
//!   cleanup fails, returns `"status": "leftover"` and logs `status=leftover`.
//! - Log hygiene (`#4414` #4): logs contain ONLY numeric `uid` and terminal
//!   `status` — never finger IDs or labels.
//! - Honest status (`B4`, `#18`): no `cached_status`; `Status` queries the
//!   device directly and reports `NoSensor` or `Busy` honestly.
//! - Graceful shutdown: tracks all in-flight handlers (`in_flight`) and waits
//!   until both active ops and in-flight handlers drain before invalidating.

use std::io;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rouge_peer::{read_message, write_message, Caller, Kind};

use crate::backend::{
    device_node_present, validate_label, BackendError, BiometricsBackend, EnrollDone,
    EnrollProgress, VerifyDone,
};
use crate::lid::{LidRefresher, LidState, LidWatcherHandle};
use crate::protocol::{
    self, DeleteAllParams, DeleteAllReply, EmptyReply, EnrollDoneParams, EnrollDoneReply,
    EnrollProgressParams, EnrollProgressReply, FingerprintItem, ListEnrolledParams,
    ListEnrolledReply, NoParameters, ProtocolError, Request, StatusParams, StatusReply,
    VerifyDoneParams, VerifyDoneReply, VerifyRetryParams, VerifyRetryReply, LID_REFUSED_ERROR,
    MESSAGE_MAX,
};

/// Bounded deadline for reading one Varlink call frame.
pub const READ_TIME: Duration = Duration::from_secs(10);

/// Bounded deadline for writing one Varlink reply frame.
pub const WRITE_TIME: Duration = Duration::from_secs(5);

/// Idle duration for no-sensor mode before exiting 0 so systemd does not hit
/// `StartLimitBurst` while still exiting immediately when `/dev/sep-bio` appears.
pub const NO_SENSOR_IDLE_TIMEOUT: Duration = Duration::from_secs(10);

/// `Slots::new(SLOTS_PER_UID, SLOTS_TOTAL)` where both are equal (root-only
/// service): `8 + 8 = 16` serving threads (+ 1 accept + 1 sig-watch + 1 capture
/// worker + 1 lid-watch + up to 1 tokio blocking thread = up to 21 <= `TasksMax=24`).
pub const SLOTS_PER_UID: usize = 8;
pub const SLOTS_TOTAL: usize = 8;

/// Creates a non-blocking, close-on-exec pipe using `pipe2(2)` on Linux.
pub fn create_nonblocking_pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut fds = [-1 as libc::c_int; 2];
    #[cfg(target_os = "linux")]
    let rc = {
        // SAFETY: `fds` is a valid 2-element `c_int` array.
        unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) }
    };
    #[cfg(not(target_os = "linux"))]
    let rc = {
        // SAFETY: `fds` is a valid 2-element `c_int` array.
        let r = unsafe { libc::pipe(fds.as_mut_ptr()) };
        if r == 0 {
            for fd in fds {
                // SAFETY: newly created valid pipe descriptors.
                unsafe {
                    let fd_flags = libc::fcntl(fd, libc::F_GETFD);
                    let _ = libc::fcntl(fd, libc::F_SETFD, fd_flags | libc::FD_CLOEXEC);
                    let fl_flags = libc::fcntl(fd, libc::F_GETFL);
                    let _ = libc::fcntl(fd, libc::F_SETFL, fl_flags | libc::O_NONBLOCK);
                }
            }
        }
        r
    };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `pipe2`/`pipe` succeeded and returned two newly owned descriptors.
    let rx = unsafe { OwnedFd::from_raw_fd(fds[0]) };
    let tx = unsafe { OwnedFd::from_raw_fd(fds[1]) };
    Ok((rx, tx))
}

/// Writes one wake-up byte to a non-blocking pipe; ignores `EAGAIN`/`EPIPE`.
pub fn signal_pipe(fd: RawFd) {
    let byte: u8 = 1;
    // SAFETY: writing one stack byte to a valid non-blocking pipe fd.
    let _ = unsafe { libc::write(fd, (&byte as *const u8).cast(), 1) };
}

/// Drains all currently queued bytes from a non-blocking pipe.
fn drain_pipe(fd: RawFd) {
    let mut buf = [0u8; 64];
    loop {
        // SAFETY: reading into valid stack buffer from a non-blocking pipe fd.
        let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n <= 0 {
            break;
        }
    }
}

type LogFn = Arc<dyn Fn(&str) + Send + Sync>;

#[cfg(any(test, feature = "mock"))]
type CommitHook = Arc<dyn Fn() + Send + Sync>;
#[cfg(any(test, feature = "mock"))]
type CommitHookSlot = Arc<Mutex<Option<CommitHook>>>;

/// Message sent from the capture worker to the connection handler.
enum WorkerMsg {
    Progress(Vec<u8>),
    Final(Vec<u8>),
    Error(Vec<u8>),
}

/// O(1) bounded notification queue: keeps at most one newest unconsumed
/// `Progress` frame (overwriting stale progress for slow readers) and never
/// drops `Final`/`Error`.
#[derive(Default)]
struct NotifyQueue {
    progress: Option<Vec<u8>>,
    terminal: Option<WorkerMsg>,
}

struct NotifyChannel {
    queue: Mutex<NotifyQueue>,
    tx: OwnedFd,
}

impl NotifyChannel {
    fn push(&self, msg: WorkerMsg) {
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        match msg {
            WorkerMsg::Progress(bytes) => q.progress = Some(bytes),
            terminal => q.terminal = Some(terminal),
        }
        drop(q);
        signal_pipe(self.tx.as_raw_fd());
    }

    fn drain_all(&self) -> Vec<WorkerMsg> {
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        let mut out = Vec::with_capacity(2);
        if let Some(p) = q.progress.take() {
            out.push(WorkerMsg::Progress(p));
        }
        if let Some(t) = q.terminal.take() {
            out.push(t);
        }
        out
    }
}

/// Synchronization signal notified once the connection handler has written
/// (or given up writing) the single final reply line.
struct ReplyDone {
    done: Mutex<bool>,
    cv: Condvar,
}

impl ReplyDone {
    fn new() -> Self {
        Self {
            done: Mutex::new(false),
            cv: Condvar::new(),
        }
    }

    fn mark_done(&self) {
        let mut g = self.done.lock().unwrap_or_else(|e| e.into_inner());
        *g = true;
        self.cv.notify_all();
    }

    fn wait_timeout(&self, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        let mut g = self.done.lock().unwrap_or_else(|e| e.into_inner());
        while !*g {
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
    }
}

struct ActiveCapture {
    cancel_requested: bool,
    lid_refused: Option<&'static str>,
    committed: bool,
    cancel_flag: Arc<AtomicBool>,
    cancel_tx: OwnedFd,
}

enum ActiveOp {
    Capture(ActiveCapture),
    ShortOp,
}

struct CaptureState {
    active: Option<ActiveOp>,
    in_flight: usize,
    shutdown: bool,
    /// Fail-closed laptop lid state from `org.freedesktop.login1.Manager.LidClosed`.
    lid_state: LidState,
}

impl Default for CaptureState {
    fn default() -> Self {
        Self {
            active: None,
            in_flight: 0,
            shutdown: false,
            lid_state: LidState::Unknown,
        }
    }
}

fn lid_refusal_status(state: LidState) -> &'static str {
    match state {
        LidState::Closed => "lid_closed",
        LidState::Unknown | LidState::Open => "lid_unknown",
    }
}

enum CaptureKind {
    Verify { uid: u32 },
    Enroll { uid: u32, label: String },
}

struct CaptureJob {
    kind: CaptureKind,
    client_more: bool,
    cancel_flag: Arc<AtomicBool>,
    cancel_rx: OwnedFd,
    notify: Arc<NotifyChannel>,
    reply_done: Arc<ReplyDone>,
}

struct InFlightGuard<'a> {
    svc: &'a Service,
}

impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        let mut st = self.svc.state.lock().unwrap_or_else(|e| e.into_inner());
        st.in_flight = st.in_flight.saturating_sub(1);
        if st.in_flight == 0 && st.active.is_none() {
            self.svc.idle_cv.notify_all();
        }
    }
}

struct ShortOpGuard<'a> {
    svc: &'a Service,
}

impl Drop for ShortOpGuard<'_> {
    fn drop(&mut self) {
        let mut st = self.svc.state.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(st.active, Some(ActiveOp::ShortOp)) {
            st.active = None;
            self.svc.idle_cv.notify_all();
        }
    }
}

/// Core root-only `com.rougeos.Biometrics` Varlink service.
pub struct Service {
    backend: Arc<dyn BiometricsBackend>,
    state: Arc<Mutex<CaptureState>>,
    idle_cv: Arc<Condvar>,
    job_tx: Mutex<Option<mpsc::SyncSender<CaptureJob>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
    log: LogFn,
    lid_refresher: Arc<Mutex<Option<LidRefresher>>>,
    lid_watcher: Mutex<Option<Arc<LidWatcherHandle>>>,
    #[cfg(any(test, feature = "mock"))]
    before_commit_hook: CommitHookSlot,
}

impl Service {
    pub fn new(backend: Arc<dyn BiometricsBackend>) -> Self {
        Self::with_logger(backend, Arc::new(|line| eprintln!("{line}")))
    }

    pub fn with_logger(backend: Arc<dyn BiometricsBackend>, log: LogFn) -> Self {
        let state = Arc::new(Mutex::new(CaptureState::default()));
        let idle_cv = Arc::new(Condvar::new());
        let (tx, rx) = mpsc::sync_channel::<CaptureJob>(1);
        let lid_refresher: Arc<Mutex<Option<LidRefresher>>> = Arc::new(Mutex::new(None));

        #[cfg(any(test, feature = "mock"))]
        let before_commit_hook: CommitHookSlot = Arc::new(Mutex::new(None));

        let w_backend = Arc::clone(&backend);
        let w_state = Arc::clone(&state);
        let w_idle = Arc::clone(&idle_cv);
        let w_log = Arc::clone(&log);
        let w_refresher = Arc::clone(&lid_refresher);
        #[cfg(any(test, feature = "mock"))]
        let w_hook = Arc::clone(&before_commit_hook);

        let handle = thread::Builder::new()
            .name("bio-capture".into())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    run_capture_job(
                        &w_backend,
                        &w_state,
                        &w_idle,
                        &w_log,
                        &w_refresher,
                        #[cfg(any(test, feature = "mock"))]
                        &w_hook,
                        job,
                    );
                }
            })
            .expect("spawn capture worker");

        Self {
            backend,
            state,
            idle_cv,
            job_tx: Mutex::new(Some(tx)),
            worker: Mutex::new(Some(handle)),
            log,
            lid_refresher,
            lid_watcher: Mutex::new(None),
            #[cfg(any(test, feature = "mock"))]
            before_commit_hook,
        }
    }

    /// Updates the tracked fail-closed lid state. Whenever the lid becomes
    /// closed or unknown, any running capture is immediately marked refused
    /// and woken via its cancel pipe. Once shutdown has begun, shutdown-induced
    /// `Unknown` transitions are ignored and `act.lid_refused` is never set so
    /// active captures terminate deterministically as `"cancelled"`.
    pub fn set_lid_state(&self, new_state: LidState) {
        let changed = {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.shutdown && new_state == LidState::Unknown {
                return;
            }
            let prev = st.lid_state;
            st.lid_state = new_state;
            if !new_state.is_open() && !st.shutdown {
                let reason = lid_refusal_status(new_state);
                if let Some(ActiveOp::Capture(ref mut act)) = st.active {
                    if !act.committed {
                        act.cancel_requested = true;
                        if act.lid_refused.is_none() || new_state == LidState::Closed {
                            act.lid_refused = Some(reason);
                        }
                        act.cancel_flag.store(true, Ordering::SeqCst);
                        signal_pipe(act.cancel_tx.as_raw_fd());
                    }
                }
            }
            if prev != new_state {
                Some((prev, new_state))
            } else {
                None
            }
        };
        if let Some((prev, next)) = changed {
            (self.log)(&format!(
                "rouge-apple-biometrics: lid state {} -> {}",
                prev.as_str(),
                next.as_str()
            ));
        }
    }

    /// Returns the currently tracked lid state.
    pub fn lid_state(&self) -> LidState {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).lid_state
    }

    /// Installs or clears the synchronous live lid-state re-check callback
    /// invoked right before committing a `Verify` match or `Enroll` completion.
    pub fn set_lid_refresher(&self, refresher: Option<LidRefresher>) {
        *self
            .lid_refresher
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = refresher;
    }

    /// Test helper: sets lid state to `Open` and installs a matching mock
    /// live refresher so unit/e2e tests that do not exercise the D-Bus watcher
    /// pass the fail-closed live refresher check.
    #[cfg(any(test, feature = "mock"))]
    pub fn set_open_lid_for_test(&self) {
        self.set_lid_state(LidState::Open);
        self.set_lid_refresher(Some(Arc::new(|| LidState::Open)));
    }

    /// Attaches a running `LidWatcherHandle`, wiring its live refresher and
    /// ensuring clean shutdown on `request_shutdown` / `Drop`.
    pub fn attach_lid_watcher(&self, handle: LidWatcherHandle) {
        self.set_lid_refresher(Some(handle.refresher()));
        let old = self
            .lid_watcher
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .replace(Arc::new(handle));
        drop(old);
    }

    fn wait_for_initial_lid_probe(&self) {
        {
            let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.shutdown || st.lid_state.is_open() {
                return;
            }
        }
        let watcher = self
            .lid_watcher
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(handle) = watcher {
            if !handle.is_initial_done() {
                let _ = handle.wait_initial(crate::lid::CALL_TIMEOUT);
            }
        }
    }

    #[cfg(any(test, feature = "mock"))]
    pub fn set_before_commit_hook(&self, hook: Option<CommitHook>) {
        *self
            .before_commit_hook
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = hook;
    }

    #[cfg(any(test, feature = "mock"))]
    pub fn active_cancel_flag(&self) -> Option<Arc<AtomicBool>> {
        match &self.state.lock().unwrap_or_else(|e| e.into_inner()).active {
            Some(ActiveOp::Capture(a)) => Some(Arc::clone(&a.cancel_flag)),
            _ => None,
        }
    }

    /// Marks shutdown and cancels any active capture BEFORE stopping the lid
    /// watcher, and WITHOUT invalidating the `/dev/sep-bio` fd while the worker
    /// still needs it for `IOC_CANCEL` (item 2).
    pub fn request_shutdown(&self) {
        {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.shutdown = true;
            if let Some(ActiveOp::Capture(ref mut act)) = st.active {
                if !act.committed {
                    act.cancel_requested = true;
                    act.cancel_flag.store(true, Ordering::SeqCst);
                    signal_pipe(act.cancel_tx.as_raw_fd());
                }
            }
        }
        if let Some(ref watcher) = *self.lid_watcher.lock().unwrap_or_else(|e| e.into_inner()) {
            watcher.request_shutdown();
        }
    }

    /// Invalidates the backend's cached device handle; call ONLY after
    /// `wait_idle` has confirmed no capture is running (item 2).
    pub fn invalidate_backend(&self) {
        self.backend.invalidate();
    }

    /// Requests cancellation strictly of the capture identified by `cancel_flag`
    /// (`Arc::ptr_eq`), preventing a stale handler from ever cancelling a newly
    /// started capture.
    pub fn request_cancel(&self, cancel_flag: &Arc<AtomicBool>) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ActiveOp::Capture(ref mut act)) = st.active {
            if Arc::ptr_eq(&act.cancel_flag, cancel_flag) && !act.committed {
                act.cancel_requested = true;
                act.cancel_flag.store(true, Ordering::SeqCst);
                signal_pipe(act.cancel_tx.as_raw_fd());
            }
        }
    }

    /// Waits until BOTH no operation is active AND all in-flight handlers have
    /// returned, or `timeout` elapses (item 6).
    pub fn wait_idle(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        while st.active.is_some() || st.in_flight > 0 {
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                return false;
            }
            let (ng, _) = self
                .idle_cv
                .wait_timeout(st, rem)
                .unwrap_or_else(|e| e.into_inner());
            st = ng;
        }
        true
    }

    fn enter_in_flight(&self) -> Option<InFlightGuard<'_>> {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if st.shutdown {
            return None;
        }
        st.in_flight += 1;
        Some(InFlightGuard { svc: self })
    }

    fn claim_short_op(&self) -> Result<ShortOpGuard<'_>, &'static str> {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if st.shutdown {
            return Err("Internal");
        }
        if st.active.is_some() {
            return Err("Busy");
        }
        st.active = Some(ActiveOp::ShortOp);
        Ok(ShortOpGuard { svc: self })
    }

    /// Production entry point invoked by `rouge_peer::serve`.
    /// Checks `*caller.kind() == Kind::Root` BEFORE reading a single byte.
    pub fn handle_connection(&self, mut stream: UnixStream, caller: Caller) {
        if *caller.kind() != Kind::Root {
            let _ = write_message(
                &mut stream,
                protocol::error_json("NotAllowed").as_bytes(),
                WRITE_TIME,
            );
            return;
        }
        self.handle_authorized(stream);
    }

    /// Test-only entry point for exercising the full Varlink socket path
    /// as a simulated root or non-root caller under non-root test runners.
    #[cfg(any(test, feature = "mock"))]
    pub fn handle_stream_as(&self, mut stream: UnixStream, is_root: bool) {
        if !is_root {
            let _ = write_message(
                &mut stream,
                protocol::error_json("NotAllowed").as_bytes(),
                WRITE_TIME,
            );
            return;
        }
        self.handle_authorized(stream);
    }

    fn handle_authorized(&self, mut stream: UnixStream) {
        let Some(_in_flight) = self.enter_in_flight() else {
            let _ = write_message(
                &mut stream,
                protocol::error_json("Internal").as_bytes(),
                WRITE_TIME,
            );
            return;
        };

        let raw = match read_message(&mut stream, MESSAGE_MAX, READ_TIME) {
            Ok(b) => b,
            Err(_) => {
                static NO_MSG: AtomicU64 = AtomicU64::new(0);
                let n = NO_MSG.fetch_add(1, Ordering::Relaxed);
                if n.is_multiple_of(1000) {
                    (self.log)(&format!(
                        "rouge-apple-biometrics: unreadable call ({} so far)",
                        n + 1
                    ));
                }
                return;
            }
        };

        let req = match protocol::parse_call(&raw) {
            Ok(r) => r,
            Err(ProtocolError::InvalidParameter) => {
                let _ = write_message(
                    &mut stream,
                    protocol::error_json("InvalidParameter").as_bytes(),
                    WRITE_TIME,
                );
                return;
            }
            Err(ProtocolError::MethodNotFound) => {
                let _ = write_message(
                    &mut stream,
                    protocol::method_not_found_json().as_bytes(),
                    WRITE_TIME,
                );
                return;
            }
        };

        match req {
            Request::Status => {
                let reply = self.handle_status();
                let _ = write_message(&mut stream, reply.as_bytes(), WRITE_TIME);
            }
            Request::ListEnrolled { uid } => {
                let reply = self.handle_list_enrolled(uid);
                let _ = write_message(&mut stream, reply.as_bytes(), WRITE_TIME);
            }
            Request::Delete { uid, id } => {
                let reply = self.handle_delete(uid, &id);
                let _ = write_message(&mut stream, reply.as_bytes(), WRITE_TIME);
            }
            Request::DeleteAll { uid } => {
                let reply = self.handle_delete_all(uid);
                let _ = write_message(&mut stream, reply.as_bytes(), WRITE_TIME);
            }
            Request::Verify { uid, more } => {
                self.handle_capture(&mut stream, CaptureKind::Verify { uid }, more);
            }
            Request::Enroll { uid, label, more } => {
                self.handle_capture(&mut stream, CaptureKind::Enroll { uid, label }, more);
            }
        }
    }

    /// Queries `/dev/sep-bio` directly with zero caching (item 4).
    /// Returns `Busy` if `/dev/sep-bio` reports `EBUSY` or a short op holds the slot.
    fn handle_status(&self) -> String {
        let capture_active = {
            let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.shutdown {
                return protocol::error_json("Internal");
            }
            match st.active {
                Some(ActiveOp::ShortOp) => return protocol::error_json("Busy"),
                Some(ActiveOp::Capture(_)) => true,
                None => false,
            }
        };

        match self.backend.status() {
            Ok(dev) => {
                let busy_now = capture_active
                    || self
                        .state
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .active
                        .is_some();
                serde_json::to_string(&StatusReply {
                    parameters: StatusParams {
                        sensor_present: dev.sensor_present,
                        enrolled_count: dev.enrolled_count,
                        busy: busy_now,
                        locked_out: dev.locked_out,
                        lockout_after_boot: dev.lockout_after_boot,
                        lockout_failed_attempts: dev.lockout_failed_attempts,
                    },
                })
                .expect("status reply")
            }
            Err(e) => backend_error_to_varlink(&e),
        }
    }

    fn handle_list_enrolled(&self, uid: u32) -> String {
        let _guard = match self.claim_short_op() {
            Ok(g) => g,
            Err(err) => return protocol::error_json(err),
        };
        match self.backend.list_enrolled(uid) {
            Ok(prints) => {
                let fingerprints = prints
                    .into_iter()
                    .map(|p| FingerprintItem {
                        id: p.id,
                        label: p.label,
                    })
                    .collect();
                serde_json::to_string(&ListEnrolledReply {
                    parameters: ListEnrolledParams { uid, fingerprints },
                })
                .expect("list reply")
            }
            Err(e) => backend_error_to_varlink(&e),
        }
    }

    fn handle_delete(&self, uid: u32, id: &str) -> String {
        let _guard = match self.claim_short_op() {
            Ok(g) => g,
            Err(err) => return protocol::error_json(err),
        };
        match self.backend.delete(uid, id) {
            Ok(()) => {
                (self.log)(&format!(
                    "rouge-apple-biometrics: delete uid={uid} status=ok"
                ));
                serde_json::to_string(&EmptyReply {
                    parameters: NoParameters {},
                })
                .expect("empty reply")
            }
            Err(e) => {
                (self.log)(&format!(
                    "rouge-apple-biometrics: delete uid={uid} status=error"
                ));
                backend_error_to_varlink(&e)
            }
        }
    }

    fn handle_delete_all(&self, uid: u32) -> String {
        let _guard = match self.claim_short_op() {
            Ok(g) => g,
            Err(err) => return protocol::error_json(err),
        };
        match self.backend.delete_all(uid) {
            Ok(deleted) => {
                (self.log)(&format!(
                    "rouge-apple-biometrics: delete_all uid={uid} status=ok"
                ));
                serde_json::to_string(&DeleteAllReply {
                    parameters: DeleteAllParams { deleted },
                })
                .expect("delete_all reply")
            }
            Err(e) => {
                (self.log)(&format!(
                    "rouge-apple-biometrics: delete_all uid={uid} status=error"
                ));
                backend_error_to_varlink(&e)
            }
        }
    }

    fn handle_capture(&self, stream: &mut UnixStream, kind: CaptureKind, client_more: bool) {
        if let CaptureKind::Enroll { ref label, .. } = kind {
            if validate_label(label).is_err() {
                let _ = write_message(
                    stream,
                    protocol::error_json("InvalidParameter").as_bytes(),
                    WRITE_TIME,
                );
                return;
            }
        }

        let (uid, op_name) = match &kind {
            CaptureKind::Verify { uid } => (*uid, "verify"),
            CaptureKind::Enroll { uid, .. } => (*uid, "enroll"),
        };

        // If an attached lid watcher's initial probe is still in progress, wait
        // briefly (bounded by CALL_TIMEOUT, interruptible by shutdown) without
        // delaying non-capture calls like Status/ListEnrolled/Delete.
        self.wait_for_initial_lid_probe();

        // Fast-path check BEFORE allocating the 2 pipes (4 FDs): refuse
        // shutdown, closed/unknown lid, or Busy without spending FDs.
        let fast_refusal: Option<(&'static str, Option<&'static str>)> = {
            let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.shutdown {
                Some(("Internal", None))
            } else if !st.lid_state.is_open() {
                Some((LID_REFUSED_ERROR, Some(lid_refusal_status(st.lid_state))))
            } else if st.active.is_some() {
                Some(("Busy", None))
            } else {
                None
            }
        };
        if let Some((err_name, log_status)) = fast_refusal {
            if let Some(status) = log_status {
                (self.log)(&format!(
                    "rouge-apple-biometrics: {op_name} uid={uid} status={status}"
                ));
            }
            let _ = write_message(
                stream,
                protocol::error_json(err_name).as_bytes(),
                WRITE_TIME,
            );
            return;
        }

        let (cancel_rx, cancel_tx) = match create_nonblocking_pipe() {
            Ok(p) => p,
            Err(_) => {
                let _ = write_message(
                    stream,
                    protocol::error_json("Internal").as_bytes(),
                    WRITE_TIME,
                );
                return;
            }
        };
        let (notify_rx, notify_tx) = match create_nonblocking_pipe() {
            Ok(p) => p,
            Err(_) => {
                let _ = write_message(
                    stream,
                    protocol::error_json("Internal").as_bytes(),
                    WRITE_TIME,
                );
                return;
            }
        };

        let cancel_flag = Arc::new(AtomicBool::new(false));
        let handler_cancel_flag = Arc::clone(&cancel_flag);
        let notify = Arc::new(NotifyChannel {
            queue: Mutex::new(NotifyQueue::default()),
            tx: notify_tx,
        });
        let reply_done = Arc::new(ReplyDone::new());

        // Claim the single exclusive slot atomically under Mutex<CaptureState>,
        // re-checking shutdown, lid state, and active slot.
        let pre_refusal: Option<(&'static str, Option<&'static str>)> = {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.shutdown {
                Some(("Internal", None))
            } else if !st.lid_state.is_open() {
                Some((LID_REFUSED_ERROR, Some(lid_refusal_status(st.lid_state))))
            } else if st.active.is_some() {
                Some(("Busy", None))
            } else {
                st.active = Some(ActiveOp::Capture(ActiveCapture {
                    cancel_requested: false,
                    lid_refused: None,
                    committed: false,
                    cancel_flag: Arc::clone(&cancel_flag),
                    cancel_tx,
                }));
                None
            }
        };
        if let Some((err_name, log_status)) = pre_refusal {
            if let Some(status) = log_status {
                (self.log)(&format!(
                    "rouge-apple-biometrics: {op_name} uid={uid} status={status}"
                ));
            }
            let _ = write_message(
                stream,
                protocol::error_json(err_name).as_bytes(),
                WRITE_TIME,
            );
            return;
        }

        let job = CaptureJob {
            kind,
            client_more,
            cancel_flag,
            cancel_rx,
            notify: Arc::clone(&notify),
            reply_done: Arc::clone(&reply_done),
        };

        let sent = {
            let guard = self.job_tx.lock().unwrap_or_else(|e| e.into_inner());
            guard.as_ref().map(|tx| tx.send(job))
        };
        if !matches!(sent, Some(Ok(()))) {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if matches!(
                st.active,
                Some(ActiveOp::Capture(ref a)) if Arc::ptr_eq(&a.cancel_flag, &handler_cancel_flag)
            ) {
                st.active = None;
                self.idle_cv.notify_all();
            }
            drop(st);
            let _ = write_message(
                stream,
                protocol::error_json("Internal").as_bytes(),
                WRITE_TIME,
            );
            return;
        }

        struct HandlerCleanup<'a> {
            svc: &'a Service,
            cancel_flag: Arc<AtomicBool>,
            reply_done: Arc<ReplyDone>,
            completed: bool,
        }
        impl Drop for HandlerCleanup<'_> {
            fn drop(&mut self) {
                if !self.completed {
                    self.svc.request_cancel(&self.cancel_flag);
                }
                self.reply_done.mark_done();
            }
        }
        let mut cleanup = HandlerCleanup {
            svc: self,
            cancel_flag: Arc::clone(&handler_cancel_flag),
            reply_done: Arc::clone(&reply_done),
            completed: false,
        };

        let sock_fd = stream.as_raw_fd();
        let notify_fd = notify_rx.as_raw_fd();
        let mut peer_dead = false;

        #[cfg(target_os = "linux")]
        let sock_events = libc::POLLIN | libc::POLLRDHUP;
        #[cfg(not(target_os = "linux"))]
        let sock_events = libc::POLLIN;

        loop {
            for msg in notify.drain_all() {
                match msg {
                    WorkerMsg::Progress(frame) => {
                        if client_more
                            && !peer_dead
                            && write_message(stream, &frame, WRITE_TIME).is_err()
                        {
                            // B3: write_message error cancels capture immediately.
                            peer_dead = true;
                            self.request_cancel(&handler_cancel_flag);
                        }
                    }
                    WorkerMsg::Final(frame) | WorkerMsg::Error(frame) => {
                        if !peer_dead {
                            let _ = write_message(stream, &frame, WRITE_TIME);
                        }
                        {
                            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                            if matches!(
                                st.active,
                                Some(ActiveOp::Capture(ref a))
                                    if Arc::ptr_eq(&a.cancel_flag, &handler_cancel_flag)
                            ) {
                                st.active = None;
                                self.idle_cv.notify_all();
                            }
                        }
                        cleanup.completed = true;
                        reply_done.mark_done();
                        return;
                    }
                }
            }

            let mut pfds = [
                libc::pollfd {
                    fd: if peer_dead { -1 } else { sock_fd },
                    events: sock_events,
                    revents: 0,
                },
                libc::pollfd {
                    fd: notify_fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
            ];

            // SAFETY: valid 2-element pollfd array.
            let rc = unsafe { libc::poll(pfds.as_mut_ptr(), 2, 250) };
            if rc < 0 {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                peer_dead = true;
                self.request_cancel(&handler_cancel_flag);
                continue;
            }

            if (pfds[1].revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR)) != 0 {
                drain_pipe(notify_fd);
            }

            if !peer_dead && pfds[0].revents != 0 {
                #[cfg(target_os = "linux")]
                let hup_mask = libc::POLLHUP | libc::POLLERR | libc::POLLRDHUP | libc::POLLNVAL;
                #[cfg(not(target_os = "linux"))]
                let hup_mask = libc::POLLHUP | libc::POLLERR | libc::POLLNVAL;

                let disconnected = if (pfds[0].revents & hup_mask) != 0 {
                    true
                } else if (pfds[0].revents & libc::POLLIN) != 0 {
                    let mut peek = [0u8; 1];
                    // SAFETY: peeking 1 byte on connected Unix stream socket.
                    let n = unsafe {
                        libc::recv(
                            sock_fd,
                            peek.as_mut_ptr().cast(),
                            1,
                            libc::MSG_PEEK | libc::MSG_DONTWAIT,
                        )
                    };
                    if n < 0 {
                        let e = io::Error::last_os_error();
                        !matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted)
                    } else {
                        true
                    }
                } else {
                    false
                };

                if disconnected {
                    peer_dead = true;
                    self.request_cancel(&handler_cancel_flag);
                }
            }
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.request_shutdown();
        let _ = self.job_tx.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(handle) = self.worker.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = handle.join();
        }
        if let Some(watcher) = self
            .lid_watcher
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            watcher.shutdown_and_join();
        }
        self.invalidate_backend();
    }
}

enum CaptureOutcome {
    PreLidRefused,
    PreCancelled,
    Verify(Result<VerifyDone, BackendError>),
    Enroll(Result<EnrollDone, BackendError>),
}

/// Runs one capture job on the single dedicated capture worker thread with
/// pre-start lid/cancel checks (item 7), `catch_unwind` (#8), live pre-match
/// lid re-check, single-lock terminal decision point (`A2`, `#3`), and
/// pre-reply aborted-enrollment cleanup (item 3).
fn run_capture_job(
    backend: &Arc<dyn BiometricsBackend>,
    state: &Arc<Mutex<CaptureState>>,
    idle_cv: &Arc<Condvar>,
    log: &LogFn,
    lid_refresher: &Arc<Mutex<Option<LidRefresher>>>,
    #[cfg(any(test, feature = "mock"))] before_commit_hook: &CommitHookSlot,
    job: CaptureJob,
) {
    let uid = match &job.kind {
        CaptureKind::Verify { uid } | CaptureKind::Enroll { uid, .. } => *uid,
    };
    let is_verify = matches!(job.kind, CaptureKind::Verify { .. });
    let cancel_rx_fd = job.cancel_rx.as_raw_fd();
    let sensor_started = AtomicBool::new(false);
    let enroll_tag: Mutex<Option<String>> = Mutex::new(None);

    // Item 7: if already lid-refused or cancelled while waiting in the queue,
    // never touch `/dev/sep-bio`.
    let (pre_lid_blocked, pre_cancelled) = {
        let st = state.lock().unwrap_or_else(|e| e.into_inner());
        let lid_blocked = (!st.shutdown && !st.lid_state.is_open())
            || matches!(st.active, Some(ActiveOp::Capture(ref a)) if a.lid_refused.is_some());
        let cancelled = st.shutdown
            || job.cancel_flag.load(Ordering::SeqCst)
            || matches!(
                st.active,
                Some(ActiveOp::Capture(ref a)) if a.cancel_requested
            );
        (lid_blocked, cancelled)
    };

    let caught = if pre_lid_blocked {
        Ok(CaptureOutcome::PreLidRefused)
    } else if pre_cancelled {
        Ok(CaptureOutcome::PreCancelled)
    } else {
        std::panic::catch_unwind(AssertUnwindSafe(|| -> CaptureOutcome {
            match &job.kind {
                CaptureKind::Verify { uid } => {
                    let res = backend.verify(
                        *uid,
                        &job.cancel_flag,
                        Some(cancel_rx_fd),
                        &mut || sensor_started.store(true, Ordering::SeqCst),
                        &mut |guidance| {
                            if job.client_more {
                                let bytes = serde_json::to_vec(&VerifyRetryReply {
                                    parameters: VerifyRetryParams {
                                        status: "retry".to_string(),
                                        guidance,
                                    },
                                    continues: true,
                                })
                                .expect("verify retry");
                                job.notify.push(WorkerMsg::Progress(bytes));
                            }
                        },
                    );
                    CaptureOutcome::Verify(res)
                }
                CaptureKind::Enroll { uid, label } => {
                    let res = backend.enroll(
                        *uid,
                        label,
                        &job.cancel_flag,
                        Some(cancel_rx_fd),
                        &mut |tag| {
                            sensor_started.store(true, Ordering::SeqCst);
                            *enroll_tag.lock().unwrap_or_else(|e| e.into_inner()) = Some(tag);
                        },
                        &mut |p: EnrollProgress| {
                            if job.client_more {
                                let bytes = serde_json::to_vec(&EnrollProgressReply {
                                    parameters: EnrollProgressParams {
                                        status: if p.retry { "retry" } else { "progress" }
                                            .to_string(),
                                        progress_percent: p.progress_percent,
                                        stage: p.stage,
                                        stages_total: p.stages_total,
                                        guidance: p.guidance,
                                    },
                                    continues: true,
                                })
                                .expect("enroll progress");
                                job.notify.push(WorkerMsg::Progress(bytes));
                            }
                        },
                    );
                    CaptureOutcome::Enroll(res)
                }
            }
        }))
    };

    // Re-check lid state live right before committing a Verify match or an
    // Enroll completion so a simultaneous lid close is always refused
    // (fail-closed) and aborted enrollments are cleaned up.
    let needs_live_lid_check = matches!(
        caught,
        Ok(CaptureOutcome::Verify(Ok(ref done))) if done.status == "matched"
    ) || matches!(
        caught,
        Ok(CaptureOutcome::Enroll(Ok(ref done))) if done.status == "completed"
    );
    let fresh_lid: Option<LidState> = if needs_live_lid_check {
        let already_blocked = {
            let st = state.lock().unwrap_or_else(|e| e.into_inner());
            st.shutdown
                || !st.lid_state.is_open()
                || matches!(
                    st.active,
                    Some(ActiveOp::Capture(ref a))
                        if a.lid_refused.is_some()
                            || a.cancel_requested
                            || a.cancel_flag.load(Ordering::SeqCst)
                )
        };
        if already_blocked {
            None
        } else {
            let refresher = lid_refresher
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            // Defense-in-depth fail-closed: if no live refresher is installed,
            // never silently skip the live check.
            Some(match refresher {
                Some(f) => f(),
                None => LidState::Unknown,
            })
        }
    } else {
        None
    };

    // Optional deterministic test hook right BEFORE the single-lock commit point.
    #[cfg(any(test, feature = "mock"))]
    {
        let hook = before_commit_hook
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(h) = hook {
            h();
        }
    }

    let started = sensor_started.load(Ordering::SeqCst);
    let started_tag = enroll_tag.lock().unwrap_or_else(|e| e.into_inner()).take();

    // SINGLE DECISION POINT under Mutex<CaptureState> (A2, #3, #8):
    // Read cancel/lid flags (keeping `lid-watch` as the single authoritative
    // writer of `st.lid_state` so timeout skew or a close-reopen race can never
    // wedge `st.lid_state` away from `lid-watch`, while still refusing this
    // capture whenever `fresh_lid` is non-open), mark committed = true, and
    // DROP st BEFORE any blocking `/dev/sep-bio` I/O (`backend.cancel()`,
    // `backend.invalidate()`, `cleanup_aborted_enroll()`).
    // `st.active` stays `Some(ActiveOp::Capture(...))` until after cleanup and
    // reply delivery so no concurrent capture or short op can race.
    let (lid_blocked, lid_reason, cancelled) = {
        let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
        let st_lid = st.lid_state;
        let active_lid_reason = match st.active {
            Some(ActiveOp::Capture(ref a)) => a.lid_refused,
            _ => None,
        };
        let lid_blocked = (!st.shutdown && !st_lid.is_open())
            || fresh_lid.is_some_and(|s| !s.is_open())
            || active_lid_reason.is_some();
        let lid_reason = if (!st.shutdown && st_lid == LidState::Closed)
            || fresh_lid == Some(LidState::Closed)
            || active_lid_reason == Some("lid_closed")
        {
            "lid_closed"
        } else {
            "lid_unknown"
        };
        let cancelled = st.shutdown
            || matches!(
                st.active,
                Some(ActiveOp::Capture(ref a))
                    if a.cancel_requested || a.cancel_flag.load(Ordering::SeqCst)
            );
        if let Some(ActiveOp::Capture(ref mut act)) = st.active {
            act.committed = true;
        }
        (lid_blocked, lid_reason, cancelled)
    };

    let op_name = if is_verify { "verify" } else { "enroll" };
    let mut unsupported_verify_account = false;

    // Skip redundant IOC_CANCEL when Verify or Enroll already returned Ok with
    // a non-cancelled terminal status (the kernel ioctl already ended cleanly).
    let ioctl_already_ended = matches!(
        caught,
        Ok(CaptureOutcome::Verify(Ok(ref done))) if done.status != "cancelled"
    ) || matches!(
        caught,
        Ok(CaptureOutcome::Enroll(Ok(ref done))) if done.status != "cancelled"
    );
    let needs_cancel = started && !ioctl_already_ended;

    // Determine the raw outcome (error vs terminal status) and run blocking
    // backend I/O outside `Mutex<CaptureState>`.
    enum FinalKind {
        VarlinkError(String),
        LidRefused(&'static str),
        Verify {
            status: String,
            id: String,
            guidance: String,
        },
        Enroll {
            status: String,
            id: String,
        },
    }

    let mut final_kind = match caught {
        Err(_) => {
            // Worker panic (#8): run IOC_CANCEL if sensor started.
            if started && backend.cancel().is_err() {
                backend.invalidate();
            }
            if is_verify {
                FinalKind::Verify {
                    status: "failed".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                }
            } else {
                FinalKind::Enroll {
                    status: "failed".to_string(),
                    id: String::new(),
                }
            }
        }
        Ok(CaptureOutcome::PreLidRefused) => FinalKind::LidRefused(lid_reason),
        Ok(_) if lid_blocked => {
            if needs_cancel && backend.cancel().is_err() {
                backend.invalidate();
            }
            FinalKind::LidRefused(lid_reason)
        }
        Ok(CaptureOutcome::PreCancelled) => {
            if is_verify {
                FinalKind::Verify {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                }
            } else {
                FinalKind::Enroll {
                    status: "cancelled".to_string(),
                    id: String::new(),
                }
            }
        }
        Ok(CaptureOutcome::Verify(Err(ref e))) if !started => {
            if matches!(e, BackendError::UnsupportedVerifyAccount) {
                unsupported_verify_account = true;
            }
            if matches!(e, BackendError::Lockout) {
                FinalKind::Verify {
                    status: "locked_out".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                }
            } else {
                FinalKind::VarlinkError(backend_error_to_varlink(e))
            }
        }
        Ok(CaptureOutcome::Enroll(Err(ref e))) if !started => {
            if matches!(e, BackendError::CapacityFull) {
                FinalKind::Enroll {
                    status: "full".to_string(),
                    id: String::new(),
                }
            } else {
                FinalKind::VarlinkError(backend_error_to_varlink(e))
            }
        }
        Ok(_) if cancelled => {
            if needs_cancel && backend.cancel().is_err() {
                backend.invalidate();
            }
            if is_verify {
                FinalKind::Verify {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                }
            } else {
                FinalKind::Enroll {
                    status: "cancelled".to_string(),
                    id: String::new(),
                }
            }
        }
        Ok(CaptureOutcome::Verify(Ok(done))) => FinalKind::Verify {
            status: done.status,
            id: done.id,
            guidance: done.guidance,
        },
        Ok(CaptureOutcome::Enroll(Ok(done))) => FinalKind::Enroll {
            status: done.status,
            id: done.id,
        },
        Ok(CaptureOutcome::Verify(Err(e))) => {
            if started && backend.cancel().is_err() {
                backend.invalidate();
            }
            let status = if matches!(e, BackendError::NoSensor) {
                "disconnected"
            } else {
                "failed"
            };
            FinalKind::Verify {
                status: status.to_string(),
                id: String::new(),
                guidance: "none".to_string(),
            }
        }
        Ok(CaptureOutcome::Enroll(Err(e))) => {
            if started && backend.cancel().is_err() {
                backend.invalidate();
            }
            let status = if matches!(e, BackendError::NoSensor) {
                "disconnected"
            } else {
                "failed"
            };
            FinalKind::Enroll {
                status: status.to_string(),
                id: String::new(),
            }
        }
    };

    // Item 3 (#5768): BEFORE building the final Varlink reply, clean up any
    // leftover print for any non-"completed" Enroll that started on the sensor
    // (including lid-refused aborts). If cleanup fails, report "status":
    // "leftover" to the caller (never "cancelled" or "Unavailable").
    let enroll_needs_cleanup = match &final_kind {
        FinalKind::Enroll { status, .. } => status != "completed",
        FinalKind::LidRefused(_) => !is_verify,
        _ => false,
    };
    if enroll_needs_cleanup {
        if let Some(ref tag) = started_tag {
            if backend.cleanup_aborted_enroll(uid, tag).is_err() {
                final_kind = FinalKind::Enroll {
                    status: "leftover".to_string(),
                    id: String::new(),
                };
            }
        }
    }

    let (msg, terminal_status) = match final_kind {
        FinalKind::VarlinkError(err_json) => {
            (WorkerMsg::Error(err_json.into_bytes()), "error".to_string())
        }
        FinalKind::LidRefused(reason) => (
            WorkerMsg::Error(protocol::error_json(LID_REFUSED_ERROR).into_bytes()),
            reason.to_string(),
        ),
        FinalKind::Verify {
            status,
            id,
            guidance,
        } => {
            let frame = serde_json::to_vec(&VerifyDoneReply {
                parameters: VerifyDoneParams {
                    uid,
                    status: status.clone(),
                    id,
                    guidance,
                },
            })
            .expect("verify done");
            (WorkerMsg::Final(frame), status)
        }
        FinalKind::Enroll { status, id } => {
            let frame = serde_json::to_vec(&EnrollDoneReply {
                parameters: EnrollDoneParams {
                    uid,
                    status: status.clone(),
                    id,
                },
            })
            .expect("enroll done");
            (WorkerMsg::Final(frame), status)
        }
    };

    // Log hygiene (#4414 #4): ONLY numeric uid and terminal status — NEVER finger ID or label.
    if unsupported_verify_account {
        (log)("rouge-apple-biometrics: verify refused: per-account verification unsupported by kernel");
    }
    (log)(&format!(
        "rouge-apple-biometrics: {op_name} uid={uid} status={terminal_status}"
    ));

    job.notify.push(msg);
    job.reply_done
        .wait_timeout(WRITE_TIME + Duration::from_secs(1));

    let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
    if matches!(
        st.active,
        Some(ActiveOp::Capture(ref a)) if Arc::ptr_eq(&a.cancel_flag, &job.cancel_flag)
    ) {
        st.active = None;
        idle_cv.notify_all();
    }
}

/// No-sensor loop used when `/dev/sep-bio` is absent at startup (item 11).
///
/// Stays alive answering waiting callers (`NotAllowed` for non-root before
/// reading, `NoSensor` for valid root calls) until EITHER `idle_timeout` (10 s)
/// elapses with no caller, `sig_fd` fires (`SIGTERM`), OR `/dev/sep-bio`
/// appears (exiting `0` immediately before accepting so systemd re-activates
/// fresh with `DeviceAllow=/dev/sep-bio rw`).
pub fn serve_no_sensor(
    listener: &UnixListener,
    device_path: &Path,
    idle_timeout: Duration,
    sig_fd: Option<RawFd>,
) -> io::Result<()> {
    serve_no_sensor_with(
        listener,
        || device_node_present(device_path),
        idle_timeout,
        sig_fd,
    )
}

pub fn serve_no_sensor_with<F>(
    listener: &UnixListener,
    check_present: F,
    idle_timeout: Duration,
    sig_fd: Option<RawFd>,
) -> io::Result<()>
where
    F: Fn() -> io::Result<bool>,
{
    let _ = listener.set_nonblocking(true);
    let listen_fd = listener.as_raw_fd();
    let mut last_activity = Instant::now();
    let mut served = 0usize;

    loop {
        if check_present()? {
            eprintln!(
                "rouge-apple-biometrics: /dev/sep-bio appeared after {served} NoSensor call(s); exiting cleanly to re-activate"
            );
            return Ok(());
        }

        let rem = idle_timeout.saturating_sub(last_activity.elapsed());
        if rem.is_zero() {
            eprintln!(
                "rouge-apple-biometrics: /dev/sep-bio absent; idle timeout after {served} caller(s)"
            );
            return Ok(());
        }

        let slice_ms = rem.as_millis().clamp(1, 200) as i32;
        let mut pfds = [
            libc::pollfd {
                fd: listen_fd,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sig_fd.unwrap_or(-1),
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        let nfds = if sig_fd.is_some() { 2 } else { 1 };
        // SAFETY: `pfds` holds `nfds` valid `libc::pollfd` entries.
        let rc = unsafe { libc::poll(pfds.as_mut_ptr(), nfds, slice_ms) };
        if rc < 0 {
            if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(io::Error::last_os_error());
        }
        if rc == 0 {
            continue;
        }
        if sig_fd.is_some() && pfds[1].revents != 0 {
            eprintln!("rouge-apple-biometrics: no-sensor loop stopping on signal");
            return Ok(());
        }
        if (pfds[0].revents & libc::POLLIN) == 0 {
            continue;
        }

        // Re-check before accepting: if `/dev/sep-bio` just appeared, leave the
        // waiting connection on the socket so systemd immediately re-activates fresh.
        if check_present()? {
            eprintln!(
                "rouge-apple-biometrics: /dev/sep-bio appeared; leaving waiting caller for fresh activation"
            );
            return Ok(());
        }

        let mut stream = match listener.accept() {
            Ok((s, _)) => s,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(e) => return Err(e),
        };
        let _ = stream.set_nonblocking(false);
        last_activity = Instant::now();
        served += 1;

        match rouge_peer::caller(stream.as_fd()) {
            Ok(c) if *c.kind() == Kind::Root => {}
            _ => {
                let _ = write_message(
                    &mut stream,
                    protocol::error_json("NotAllowed").as_bytes(),
                    Duration::from_secs(1),
                );
                continue;
            }
        }

        let reply = match read_message(&mut stream, MESSAGE_MAX, Duration::from_secs(2)) {
            Ok(raw) => match protocol::parse_call(&raw) {
                Ok(_) => protocol::error_json("NoSensor"),
                Err(ProtocolError::InvalidParameter) => protocol::error_json("InvalidParameter"),
                Err(ProtocolError::MethodNotFound) => protocol::method_not_found_json(),
            },
            Err(_) => continue,
        };
        let _ = write_message(&mut stream, reply.as_bytes(), Duration::from_secs(2));
    }
}

fn backend_error_to_varlink(err: &BackendError) -> String {
    let name = match err {
        BackendError::NoSensor => "NoSensor",
        BackendError::Busy => "Busy",
        BackendError::NotFound => "NotFound",
        BackendError::InvalidArg(_) => "InvalidParameter",
        BackendError::CapacityFull
        | BackendError::Lockout
        | BackendError::ReadOnlyStore
        | BackendError::UnsupportedVerifyAccount
        | BackendError::Internal(_) => "Internal",
    };
    protocol::error_json(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Item 11: serve_no_sensor_with exits on idle timeout, device appearance, and SIGTERM,
    // and propagates non-NotFound errors cleanly.
    #[test]
    fn item11_serve_no_sensor_idle_appearance_signal_and_error() {
        let dir = std::env::temp_dir().join(format!(
            "rouge-bio-nosensor-unit-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sock_path = dir.join("socket");
        let listener = UnixListener::bind(&sock_path).unwrap();

        // 1. Idle timeout exits cleanly after ~120ms.
        let t0 = Instant::now();
        serve_no_sensor_with(&listener, || Ok(false), Duration::from_millis(120), None).unwrap();
        assert!(t0.elapsed() >= Duration::from_millis(100));

        // 2. Device appearance exits immediately while idle timeout is 10 s.
        let appeared = Arc::new(AtomicBool::new(false));
        let a2 = Arc::clone(&appeared);
        let flipper = thread::spawn(move || {
            thread::sleep(Duration::from_millis(60));
            a2.store(true, Ordering::SeqCst);
        });
        let t1 = Instant::now();
        serve_no_sensor_with(
            &listener,
            || Ok(appeared.load(Ordering::SeqCst)),
            Duration::from_secs(10),
            None,
        )
        .unwrap();
        flipper.join().unwrap();
        assert!(
            t1.elapsed() < Duration::from_secs(1),
            "expected prompt exit when device appears, took {:?}",
            t1.elapsed()
        );

        // 3. Signal pipe exits immediately while idle timeout is 10 s.
        let (sig_rx, sig_tx) = create_nonblocking_pipe().unwrap();
        let signaller = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            signal_pipe(sig_tx.as_raw_fd());
        });
        let t2 = Instant::now();
        serve_no_sensor_with(
            &listener,
            || Ok(false),
            Duration::from_secs(10),
            Some(sig_rx.as_raw_fd()),
        )
        .unwrap();
        signaller.join().unwrap();
        assert!(t2.elapsed() < Duration::from_secs(1));

        // 4. Non-NotFound stat error propagates as Err (causes non-zero exit).
        let err = serve_no_sensor_with(
            &listener,
            || Err(io::Error::from_raw_os_error(libc::EACCES)),
            Duration::from_secs(10),
            None,
        )
        .unwrap_err();
        assert_eq!(err.raw_os_error(), Some(libc::EACCES));

        drop(listener);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
