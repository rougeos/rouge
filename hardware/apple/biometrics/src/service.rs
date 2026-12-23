// SPDX-License-Identifier: MIT
//! Root-only Varlink service dispatcher and single-decision-point capture
//! state machine for `com.rougeos.Biometrics`.
//!
//! Invariants enforced here:
//! - Root-only boundary: `*caller.kind() == Kind::Root` is checked BEFORE
//!   reading any request byte; non-root callers receive `NotAllowed`.
//! - Single decision point (`A2`, `#3`, `#7`, `#8`, `B3`): one dedicated
//!   capture worker owns all capture `/dev/sep-bio` ioctls, `IOC_CANCEL`, and
//!   terminal-state selection under one `Mutex<CaptureState>`.
//! - Cancel pipe (`pipe2(O_NONBLOCK | O_CLOEXEC)`): peer close (`POLLHUP`/
//!   `POLLRDHUP`/EOF), `write_message` error (`B3`), and `SIGTERM` set cancel
//!   and wake the worker immediately.
//! - Panic containment (`#8`): `catch_unwind` routes any worker panic through
//!   the same single-terminal-reply + `IOC_CANCEL` path.
//! - Log hygiene (`#4414` #4): logs contain ONLY numeric `uid` and terminal
//!   `status` — never finger IDs or labels.
//! - Honest cache (`B4`, `#18`): `cached_status` is `Option<DeviceStatus>`,
//!   invalidated on any error, disconnect, sleep, or mutation.

use std::collections::VecDeque;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rouge_peer::{read_message, write_message, Caller, Kind};

use crate::backend::{
    validate_label, BackendError, BiometricsBackend, DeviceStatus, EnrollEvent, VerifyEvent,
};
use crate::protocol::{
    self, DeleteAllParams, DeleteAllReply, EmptyReply, EnrollDoneParams, EnrollDoneReply,
    EnrollProgressParams, EnrollProgressReply, FingerprintItem, ListEnrolledParams,
    ListEnrolledReply, NoParameters, ProtocolError, Request, StatusParams, StatusReply,
    VerifyDoneParams, VerifyDoneReply, VerifyRetryParams, VerifyRetryReply, MESSAGE_MAX,
};

/// Bounded deadline for reading one Varlink call frame.
pub const READ_TIME: Duration = Duration::from_secs(10);

/// Bounded deadline for writing one Varlink reply frame.
pub const WRITE_TIME: Duration = Duration::from_secs(5);

/// `Slots::new(PER_UID, TOTAL)`: 4 + 16 = 20 serving threads (+ 1 accept + 1
/// signal watcher + 1 capture worker = 23 <= `TasksMax=24`).
pub const SLOTS_PER_UID: usize = 4;
pub const SLOTS_TOTAL: usize = 16;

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

/// Notification channel from the capture worker to the connection handler.
struct NotifyChannel {
    queue: Mutex<VecDeque<WorkerMsg>>,
    tx: OwnedFd,
}

impl NotifyChannel {
    fn push(&self, msg: WorkerMsg) {
        self.queue
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push_back(msg);
        signal_pipe(self.tx.as_raw_fd());
    }

    fn drain_all(&self) -> Vec<WorkerMsg> {
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        q.drain(..).collect()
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
    committed: bool,
    cancel_flag: Arc<AtomicBool>,
    cancel_tx: OwnedFd,
}

#[derive(Default)]
struct CaptureState {
    active: Option<ActiveCapture>,
    cached_status: Option<DeviceStatus>,
    shutdown: bool,
}

enum CaptureKind {
    Verify { uid: u32 },
    Enroll { uid: u32, label: String },
}

struct CaptureJob {
    kind: CaptureKind,
    cancel_flag: Arc<AtomicBool>,
    cancel_rx: OwnedFd,
    notify: Arc<NotifyChannel>,
    reply_done: Arc<ReplyDone>,
}

/// Core root-only `com.rougeos.Biometrics` Varlink service.
pub struct Service {
    backend: Arc<dyn BiometricsBackend>,
    state: Arc<Mutex<CaptureState>>,
    idle_cv: Arc<Condvar>,
    job_tx: Mutex<Option<mpsc::SyncSender<CaptureJob>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
    log: LogFn,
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

        #[cfg(any(test, feature = "mock"))]
        let before_commit_hook: CommitHookSlot = Arc::new(Mutex::new(None));

        let w_backend = Arc::clone(&backend);
        let w_state = Arc::clone(&state);
        let w_idle = Arc::clone(&idle_cv);
        let w_log = Arc::clone(&log);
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
            #[cfg(any(test, feature = "mock"))]
            before_commit_hook,
        }
    }

    #[cfg(any(test, feature = "mock"))]
    pub fn set_before_commit_hook(&self, hook: Option<CommitHook>) {
        *self
            .before_commit_hook
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = hook;
    }

    /// Cancels any active capture and marks the service as shutting down
    /// (called from the SIGTERM/SIGINT signal watcher thread).
    pub fn request_shutdown(&self) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.shutdown = true;
        st.cached_status = None;
        if let Some(ref mut act) = st.active {
            if !act.committed {
                act.cancel_requested = true;
                act.cancel_flag.store(true, Ordering::SeqCst);
                signal_pipe(act.cancel_tx.as_raw_fd());
            }
        }
        drop(st);
        self.backend.invalidate();
    }

    /// Requests cancellation of the currently active capture (called on peer
    /// close, `write_message` error `B3`, or explicit test cancellation).
    pub fn request_cancel(&self) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref mut act) = st.active {
            if !act.committed {
                act.cancel_requested = true;
                act.cancel_flag.store(true, Ordering::SeqCst);
                signal_pipe(act.cancel_tx.as_raw_fd());
            }
        }
    }

    /// Waits until no capture is active or `timeout` elapses.
    pub fn wait_idle(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        while st.active.is_some() {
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

    fn handle_status(&self) -> String {
        let busy = {
            let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.shutdown {
                return protocol::error_json("Internal");
            }
            st.active.is_some()
        };

        match self.backend.status() {
            Ok(dev) => {
                let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                st.cached_status = Some(dev.clone());
                let busy_now = st.active.is_some() || busy;
                drop(st);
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
            Err(BackendError::Busy) => {
                // If kernel reported EBUSY during an active capture, only use
                // honest cached status if present; never fabricate defaults.
                let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(ref dev) = st.cached_status {
                    serde_json::to_string(&StatusReply {
                        parameters: StatusParams {
                            sensor_present: dev.sensor_present,
                            enrolled_count: dev.enrolled_count,
                            busy: true,
                            locked_out: dev.locked_out,
                            lockout_after_boot: dev.lockout_after_boot,
                            lockout_failed_attempts: dev.lockout_failed_attempts,
                        },
                    })
                    .expect("status reply")
                } else {
                    protocol::error_json("Busy")
                }
            }
            Err(e) => {
                let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                st.cached_status = None;
                drop(st);
                backend_error_to_varlink(&e)
            }
        }
    }

    fn handle_list_enrolled(&self, uid: u32) -> String {
        if uid == u32::MAX {
            return protocol::error_json("InvalidParameter");
        }
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if st.shutdown {
            return protocol::error_json("Internal");
        }
        if st.active.is_some() {
            return protocol::error_json("Busy");
        }
        drop(st);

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
            Err(e) => {
                self.state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .cached_status = None;
                backend_error_to_varlink(&e)
            }
        }
    }

    fn handle_delete(&self, uid: u32, id: &str) -> String {
        if uid == u32::MAX {
            return protocol::error_json("InvalidParameter");
        }
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if st.shutdown {
            return protocol::error_json("Internal");
        }
        if st.active.is_some() {
            return protocol::error_json("Busy");
        }
        drop(st);

        match self.backend.delete(uid, id) {
            Ok(()) => {
                self.state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .cached_status = None;
                // Log hygiene (#4414 #4): only numeric uid and status, never finger ID.
                (self.log)(&format!(
                    "rouge-apple-biometrics: delete uid={uid} status=ok"
                ));
                serde_json::to_string(&EmptyReply {
                    parameters: NoParameters {},
                })
                .expect("empty reply")
            }
            Err(e) => {
                self.state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .cached_status = None;
                (self.log)(&format!(
                    "rouge-apple-biometrics: delete uid={uid} status=error"
                ));
                backend_error_to_varlink(&e)
            }
        }
    }

    fn handle_delete_all(&self, uid: u32) -> String {
        if uid == u32::MAX {
            return protocol::error_json("InvalidParameter");
        }
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if st.shutdown {
            return protocol::error_json("Internal");
        }
        if st.active.is_some() {
            return protocol::error_json("Busy");
        }
        drop(st);

        match self.backend.delete_all(uid) {
            Ok(deleted) => {
                self.state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .cached_status = None;
                (self.log)(&format!(
                    "rouge-apple-biometrics: delete_all uid={uid} status=ok"
                ));
                serde_json::to_string(&DeleteAllReply {
                    parameters: DeleteAllParams { deleted },
                })
                .expect("delete_all reply")
            }
            Err(e) => {
                self.state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .cached_status = None;
                (self.log)(&format!(
                    "rouge-apple-biometrics: delete_all uid={uid} status=error"
                ));
                backend_error_to_varlink(&e)
            }
        }
    }

    fn handle_capture(&self, stream: &mut UnixStream, kind: CaptureKind, client_more: bool) {
        // Pure input validation before claiming capture slot.
        match &kind {
            CaptureKind::Verify { uid } => {
                if *uid == u32::MAX {
                    let _ = write_message(
                        stream,
                        protocol::error_json("InvalidParameter").as_bytes(),
                        WRITE_TIME,
                    );
                    return;
                }
            }
            CaptureKind::Enroll { uid, label } => {
                if *uid == 0 || *uid == u32::MAX || validate_label(label).is_err() {
                    let _ = write_message(
                        stream,
                        protocol::error_json("InvalidParameter").as_bytes(),
                        WRITE_TIME,
                    );
                    return;
                }
            }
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
        let notify = Arc::new(NotifyChannel {
            queue: Mutex::new(VecDeque::new()),
            tx: notify_tx,
        });
        let reply_done = Arc::new(ReplyDone::new());

        // Claim the single capture slot under Mutex<CaptureState>.
        {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.shutdown {
                let _ = write_message(
                    stream,
                    protocol::error_json("Internal").as_bytes(),
                    WRITE_TIME,
                );
                return;
            }
            if st.active.is_some() {
                let _ = write_message(
                    stream,
                    protocol::error_json("Busy").as_bytes(),
                    WRITE_TIME,
                );
                return;
            }
            st.active = Some(ActiveCapture {
                cancel_requested: false,
                committed: false,
                cancel_flag: Arc::clone(&cancel_flag),
                cancel_tx,
            });
        }

        let job = CaptureJob {
            kind,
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
            st.active = None;
            self.idle_cv.notify_all();
            drop(st);
            let _ = write_message(
                stream,
                protocol::error_json("Internal").as_bytes(),
                WRITE_TIME,
            );
            return;
        }

        // RAII guard ensures the worker can never hang waiting for reply_done
        // if this handler exits early.
        struct HandlerCleanup<'a> {
            svc: &'a Service,
            reply_done: Arc<ReplyDone>,
            completed: bool,
        }
        impl Drop for HandlerCleanup<'_> {
            fn drop(&mut self) {
                if !self.completed {
                    self.svc.request_cancel();
                }
                self.reply_done.mark_done();
            }
        }
        let mut cleanup = HandlerCleanup {
            svc: self,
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
            // Drain any already-queued messages before blocking in poll().
            for msg in notify.drain_all() {
                match msg {
                    WorkerMsg::Progress(frame) => {
                        if client_more && !peer_dead && write_message(stream, &frame, WRITE_TIME).is_err()
                        {
                            // B3: write_message error cancels capture immediately.
                            peer_dead = true;
                            self.request_cancel();
                        }
                    }
                    WorkerMsg::Final(frame) | WorkerMsg::Error(frame) => {
                        if !peer_dead {
                            let _ = write_message(stream, &frame, WRITE_TIME);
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
                self.request_cancel();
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
                    // Check for EOF or unexpected extra bytes on one-call connection.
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
                        // EOF (n == 0) or unexpected trailing bytes on one-call connection.
                        true
                    }
                } else {
                    false
                };

                if disconnected {
                    peer_dead = true;
                    self.request_cancel();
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
    }
}

enum CaptureOutcome {
    BeginError(BackendError),
    VerifyDone {
        status: String,
        id: String,
        guidance: String,
    },
    EnrollDone {
        status: String,
        id: String,
    },
    PollError(BackendError),
}

/// Runs one capture job on the single dedicated capture worker thread with
/// `catch_unwind` (#8) and single-lock terminal decision point (`A2`, `#3`).
fn run_capture_job(
    backend: &Arc<dyn BiometricsBackend>,
    state: &Arc<Mutex<CaptureState>>,
    idle_cv: &Arc<Condvar>,
    log: &LogFn,
    #[cfg(any(test, feature = "mock"))] before_commit_hook: &CommitHookSlot,
    job: CaptureJob,
) {
    let uid = match &job.kind {
        CaptureKind::Verify { uid } | CaptureKind::Enroll { uid, .. } => *uid,
    };
    let is_verify = matches!(job.kind, CaptureKind::Verify { .. });
    let cancel_rx_fd = job.cancel_rx.as_raw_fd();

    // Run begin + poll loop inside catch_unwind so any panic routes through
    // the exact same single-decision-point + IOC_CANCEL path (#8).
    let caught = std::panic::catch_unwind(AssertUnwindSafe(|| -> CaptureOutcome {
        match &job.kind {
            CaptureKind::Verify { uid } => {
                if let Err(e) = backend.verify_begin(*uid) {
                    return CaptureOutcome::BeginError(e);
                }
                let mut terminal: Option<(String, String, String)> = None;
                let res = backend.verify_poll_loop(
                    &job.cancel_flag,
                    Some(cancel_rx_fd),
                    &mut |ev| match ev {
                        VerifyEvent::Retry { guidance } => {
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
                        VerifyEvent::Done {
                            status,
                            id,
                            guidance,
                        } => {
                            terminal = Some((status, id, guidance));
                        }
                    },
                );
                match res {
                    Ok(()) => {
                        let (status, id, guidance) = terminal.unwrap_or_else(|| {
                            ("failed".to_string(), String::new(), "none".to_string())
                        });
                        CaptureOutcome::VerifyDone {
                            status,
                            id,
                            guidance,
                        }
                    }
                    Err(e) => CaptureOutcome::PollError(e),
                }
            }
            CaptureKind::Enroll { uid, label } => {
                if let Err(e) = backend.enroll_begin(*uid, label) {
                    return CaptureOutcome::BeginError(e);
                }
                let mut terminal: Option<(String, String)> = None;
                let res = backend.enroll_poll_loop(
                    &job.cancel_flag,
                    Some(cancel_rx_fd),
                    &mut |ev| match ev {
                        EnrollEvent::Progress {
                            stage,
                            stages_total,
                            progress_percent,
                            guidance,
                            retry,
                        } => {
                            let bytes = serde_json::to_vec(&EnrollProgressReply {
                                parameters: EnrollProgressParams {
                                    status: if retry { "retry" } else { "progress" }.to_string(),
                                    progress_percent,
                                    stage,
                                    stages_total,
                                    guidance,
                                },
                                continues: true,
                            })
                            .expect("enroll progress");
                            job.notify.push(WorkerMsg::Progress(bytes));
                        }
                        EnrollEvent::Done { status, id } => {
                            terminal = Some((status, id));
                        }
                    },
                );
                match res {
                    Ok(()) => {
                        let (status, id) =
                            terminal.unwrap_or_else(|| ("failed".to_string(), String::new()));
                        CaptureOutcome::EnrollDone { status, id }
                    }
                    Err(e) => CaptureOutcome::PollError(e),
                }
            }
        }
    }));

    // Optional deterministic test hook right BEFORE the single-lock commit point
    // to exercise the cancel-before-commit race (A2).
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

    // SINGLE DECISION POINT under Mutex<CaptureState> (A2, #3, #8):
    // - If cancel arrived before commit, run IOC_CANCEL (checked, #3) and
    //   force "status": "cancelled" (NEVER "matched" / "completed" after cancel).
    // - Mark committed = true and emit the single final line carrying `uid`.
    // - Clear `active` ONLY AFTER the final line has been written.
    let (msg, op_name, terminal_status) = {
        let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
        let cancelled = st.shutdown
            || st
                .active
                .as_ref()
                .map(|a| a.cancel_requested || a.cancel_flag.load(Ordering::SeqCst))
                .unwrap_or(false);

        let op_name = if is_verify { "verify" } else { "enroll" };

        let (msg, terminal_status) = match caught {
            Err(_) => {
                // Worker panic (#8): run IOC_CANCEL (#3), invalidate cache, send "failed".
                if backend.cancel().is_err() {
                    backend.invalidate();
                }
                st.cached_status = None;
                let status = "failed".to_string();
                let frame = if is_verify {
                    serde_json::to_vec(&VerifyDoneReply {
                        parameters: VerifyDoneParams {
                            uid,
                            status: status.clone(),
                            id: String::new(),
                            guidance: "none".to_string(),
                        },
                    })
                    .expect("verify failed")
                } else {
                    serde_json::to_vec(&EnrollDoneReply {
                        parameters: EnrollDoneParams {
                            uid,
                            status: status.clone(),
                            id: String::new(),
                        },
                    })
                    .expect("enroll failed")
                };
                (WorkerMsg::Final(frame), status)
            }
            Ok(CaptureOutcome::BeginError(ref e)) => {
                // Begin failed before sensor capture started.
                if matches!(e, BackendError::NoSensor | BackendError::Internal(_)) {
                    st.cached_status = None;
                }
                match (is_verify, e) {
                    (true, BackendError::Lockout) => {
                        let status = "locked_out".to_string();
                        let frame = serde_json::to_vec(&VerifyDoneReply {
                            parameters: VerifyDoneParams {
                                uid,
                                status: status.clone(),
                                id: String::new(),
                                guidance: "none".to_string(),
                            },
                        })
                        .expect("verify locked_out");
                        (WorkerMsg::Final(frame), status)
                    }
                    (false, BackendError::CapacityFull) => {
                        let status = "full".to_string();
                        let frame = serde_json::to_vec(&EnrollDoneReply {
                            parameters: EnrollDoneParams {
                                uid,
                                status: status.clone(),
                                id: String::new(),
                            },
                        })
                        .expect("enroll full");
                        (WorkerMsg::Final(frame), status)
                    }
                    _ => (
                        WorkerMsg::Error(backend_error_to_varlink(e).into_bytes()),
                        "error".to_string(),
                    ),
                }
            }
            Ok(_) if cancelled => {
                // Cancel requested before terminal reply committed (A2):
                // ALWAYS run IOC_CANCEL (#3) and report "cancelled", NEVER "matched".
                if backend.cancel().is_err() {
                    backend.invalidate();
                }
                st.cached_status = None;
                let status = "cancelled".to_string();
                let frame = if is_verify {
                    serde_json::to_vec(&VerifyDoneReply {
                        parameters: VerifyDoneParams {
                            uid,
                            status: status.clone(),
                            id: String::new(),
                            guidance: "none".to_string(),
                        },
                    })
                    .expect("verify cancelled")
                } else {
                    serde_json::to_vec(&EnrollDoneReply {
                        parameters: EnrollDoneParams {
                            uid,
                            status: status.clone(),
                            id: String::new(),
                        },
                    })
                    .expect("enroll cancelled")
                };
                (WorkerMsg::Final(frame), status)
            }
            Ok(CaptureOutcome::VerifyDone {
                status,
                id,
                guidance,
            }) => {
                if status != "matched" && status != "no_match" {
                    st.cached_status = None;
                }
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
            Ok(CaptureOutcome::EnrollDone { status, id }) => {
                st.cached_status = None;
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
            Ok(CaptureOutcome::PollError(e)) => {
                if backend.cancel().is_err() {
                    backend.invalidate();
                }
                st.cached_status = None;
                let status = match e {
                    BackendError::NoSensor => "disconnected",
                    _ => "failed",
                }
                .to_string();
                let frame = if is_verify {
                    serde_json::to_vec(&VerifyDoneReply {
                        parameters: VerifyDoneParams {
                            uid,
                            status: status.clone(),
                            id: String::new(),
                            guidance: "none".to_string(),
                        },
                    })
                    .expect("verify poll error")
                } else {
                    serde_json::to_vec(&EnrollDoneReply {
                        parameters: EnrollDoneParams {
                            uid,
                            status: status.clone(),
                            id: String::new(),
                        },
                    })
                    .expect("enroll poll error")
                };
                (WorkerMsg::Final(frame), status)
            }
        };

        if let Some(ref mut act) = st.active {
            act.committed = true;
        }
        (msg, op_name, terminal_status)
    };

    // Log hygiene (#4414 #4): ONLY numeric uid and terminal status — NEVER finger ID or label.
    (log)(&format!(
        "rouge-apple-biometrics: {op_name} uid={uid} status={terminal_status}"
    ));

    // Deliver the single final reply and wait until it has been written before clearing `active`.
    job.notify.push(msg);
    job.reply_done
        .wait_timeout(WRITE_TIME + Duration::from_secs(1));

    let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
    st.active = None;
    idle_cv.notify_all();
}

fn backend_error_to_varlink(err: &BackendError) -> String {
    let name = match err {
        BackendError::NoSensor => "NoSensor",
        BackendError::Busy => "Busy",
        BackendError::NotFound => "NotFound",
        BackendError::InvalidArg(_) => "InvalidParameter",
        BackendError::PermissionDenied(_) => "NotAllowed",
        BackendError::CapacityFull
        | BackendError::Lockout
        | BackendError::ReadOnlyStore
        | BackendError::Internal(_) => "Internal",
    };
    protocol::error_json(name)
}
