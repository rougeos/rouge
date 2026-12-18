//! The app's JavaScript on the interface thread (specs/13-app-framework.md, section 4;
//! docs/threads.md): an option per app since D76 made the worker thread the default.
//!
//! The launcher calls `runHere` from Node's main thread from a tick, before Node's own event
//! loop has started and outside any promise reaction (V8 does not run promise reactions inside
//! one, so the app's would never run). The backend's loop then runs on that thread and blocks
//! there until the window closes, and Node's event loop is run from inside it: the same thread
//! draws frames and runs the app's JavaScript, so the interface can never show a state the app
//! has not produced.
//!
//! - **Node's loop.** A watcher thread waits on the loop's own descriptor (`uv_backend_fd`: an
//!   epoll set on Linux, a kqueue on macOS) for at most the loop's next timer
//!   (`uv_backend_timeout`), and asks the interface thread to run it once (`uv_run` with
//!   `UV_RUN_NOWAIT`), then to run the process's pending ticks and promise reactions. Timers,
//!   I/O, `setImmediate`, worker messages and thread-safe functions all arrive this way. The
//!   watcher sleeps until that run is done, then waits again with the new timeout.
//! - **Events** go to the app's callback directly, on this thread, when they happen, followed by
//!   the ticks and promise reactions they leave; the batch the app commits in response is
//!   queued before the backend draws again.
//! - The window keeps Node's loop alive while it is open (a handle of our own): `uv_run` does
//!   nothing at all on a loop with nothing alive, and Node's platform tasks, which module loading
//!   needs, would never run.
//! - **Rows** (rows.rs): a list that lacks a row emits `rows` and the answer is in the queue when
//!   the call returns; there is nothing to wait for.
//!
//! Node runs only one `uv_run` at a time: `runHere` refuses to start from inside Node's loop
//! (the launcher checks `performance.nodeTiming.loopStart`; a nested run would skip the handles
//! the outer run had taken).

use std::cell::Cell;
use std::os::raw::c_int;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicI32, AtomicPtr, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use napi::sys;

unsafe extern "C" {
    fn uv_backend_fd(l: *const sys::uv_loop_s) -> c_int;
    fn uv_backend_timeout(l: *const sys::uv_loop_s) -> c_int;
    fn uv_loop_alive(l: *const sys::uv_loop_s) -> c_int;
    fn uv_async_init(l: *mut sys::uv_loop_s, handle: *mut u8, cb: extern "C" fn(*mut u8)) -> c_int;
}

extern "C" fn keep_alive_cb(_: *mut u8) {}

/// Room for a `uv_async_t` (about 128 bytes on 64-bit platforms), aligned for its pointers.
#[repr(C, align(16))]
struct AsyncHandle([u8; 512]);

/// The window keeps Node's loop alive while it is open, as a server's socket would: an idle
/// loop is not run at all by `uv_run`, and Node's own work posted to it (the platform's tasks,
/// which module loading needs) would wait for ever.
fn keep_alive(lp: *mut sys::uv_loop_s) {
    let h = Box::leak(Box::new(AsyncHandle([0; 512])));
    unsafe { uv_async_init(lp, h.0.as_mut_ptr(), keep_alive_cb) };
}

struct Js {
    env: sys::napi_env,
    lp: *mut sys::uv_loop_s,
    drain: sys::napi_ref,
    start: sys::napi_ref,
    on_event: Cell<sys::napi_ref>,
}

thread_local! {
    /// Only on the interface thread.
    static JS: Cell<Option<&'static Js>> = const { Cell::new(None) };
    /// JavaScript is running below us on this thread: events are queued, not delivered, until it
    /// returns (a native call made by the app never re-enters it).
    static IN_JS: Cell<bool> = const { Cell::new(false) };
}

/// Events emitted from other threads, or while JavaScript runs.
static QUEUE: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The watcher's handshake: `posted` while a run of Node's loop is asked for and not yet done.
static WATCH: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
static TIMEOUT: AtomicI32 = AtomicI32::new(0);
static WAKE_FD: AtomicI32 = AtomicI32::new(-1);
static LOOP_FD: AtomicI32 = AtomicI32::new(-1);
static POST: AtomicPtr<()> = AtomicPtr::new(null_mut());

fn trace(what: &str) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("KIT_HERE_TRACE").is_some()) {
        eprintln!("kit-here: {what}");
    }
}

fn js() -> Option<&'static Js> {
    JS.with(|j| j.get())
}

/// Calls `f(arg)` with a handle scope of its own; an exception goes to Node's handling of
/// uncaught exceptions, as one thrown from a timer would.
unsafe fn call(j: &Js, f: sys::napi_ref, arg: Option<&str>) {
    unsafe {
        let env = j.env;
        let mut scope = null_mut();
        sys::napi_open_handle_scope(env, &mut scope);
        let mut func = null_mut();
        sys::napi_get_reference_value(env, f, &mut func);
        let mut this = null_mut();
        sys::napi_get_undefined(env, &mut this);
        let mut argv = [null_mut()];
        let argc = match arg {
            Some(s) => {
                sys::napi_create_string_utf8(env, s.as_ptr().cast(), s.len() as isize, &mut argv[0]);
                1
            }
            None => 0,
        };
        let mut out = null_mut();
        let st = sys::napi_call_function(env, this, func, argc, argv.as_ptr(), &mut out);
        if st != sys::Status::napi_ok {
            let mut pending = false;
            sys::napi_is_exception_pending(env, &mut pending);
            if pending {
                let mut e = null_mut();
                sys::napi_get_and_clear_last_exception(env, &mut e);
                sys::napi_fatal_exception(env, e);
            }
        }
        sys::napi_close_handle_scope(env, scope);
    }
}

/// Runs `f` as JavaScript's entry from the interface thread, then the ticks and promise
/// reactions it left, then re-arms the watcher (the script may have set a timer).
fn enter(f: impl FnOnce(&'static Js)) -> bool {
    let Some(j) = js() else { return false };
    if IN_JS.with(|b| b.replace(true)) {
        return false;
    }
    kit_backend_rune::js_enter();
    f(j);
    unsafe { call(j, j.drain, None) };
    kit_backend_rune::js_leave();
    IN_JS.with(|b| b.set(false));
    rearm(j);
    true
}

/// How long the watcher may sleep: the loop's next timer, or no limit when nothing keeps the loop
/// alive (`uv_backend_timeout` answers 0 then, which would make the watcher spin).
fn next_timeout(j: &Js) -> c_int {
    unsafe {
        if uv_loop_alive(j.lp) == 0 { -1 } else { uv_backend_timeout(j.lp) }
    }
}

/// The interface thread: delivers queued events, runs Node's loop once without blocking, and
/// repeats while the loop has work due now (bounded, so a script that keeps scheduling cannot
/// hold the thread for ever between frames).
pub fn pump() {
    trace("pump");
    for _ in 0..16 {
        flush();
        let Some(j) = js() else { return };
        if !enter(|j| unsafe {
            sys::uv_run(j.lp, sys::uv_run_mode::UV_RUN_NOWAIT);
        }) {
            return;
        }
        if next_timeout(j) != 0 && QUEUE.lock().unwrap().is_empty() {
            break;
        }
    }
    let (m, c) = &WATCH;
    *m.lock().unwrap() = false;
    c.notify_all();
}

/// The interface thread: the events queued so far, in order.
fn flush() {
    loop {
        let batch = std::mem::take(&mut *QUEUE.lock().unwrap());
        if batch.is_empty() {
            return;
        }
        let Some(j) = js() else { return };
        let f = j.on_event.get();
        if f.is_null() {
            QUEUE.lock().unwrap().splice(0..0, batch);
            return;
        }
        let mut rest = batch.into_iter();
        let ok = enter(|j| {
            for e in rest.by_ref() {
                unsafe { call(j, f, Some(&e)) };
            }
        });
        if !ok {
            QUEUE.lock().unwrap().splice(0..0, rest);
            return;
        }
    }
}

/// An event for the app: delivered now when this is the interface thread and no JavaScript is
/// running below; otherwise queued and the interface thread asked to deliver it.
pub fn deliver(e: String) {
    QUEUE.lock().unwrap().push(e);
    if js().is_some() && !IN_JS.with(|b| b.get()) {
        flush();
    } else {
        post_pump();
    }
}

fn post_pump() {
    let p = POST.load(Ordering::Acquire);
    if !p.is_null() {
        // SAFETY: set once from a leaked box below and never freed.
        let post = unsafe { &*(p as *const kit_core::surface::PostUi) };
        post(Box::new(pump));
    }
}

/// The interface thread, after JavaScript ran: tell the watcher the loop's next timeout and wake
/// it so it waits with that one.
fn rearm(j: &Js) {
    TIMEOUT.store(next_timeout(j), Ordering::Release);
    let fd = WAKE_FD.load(Ordering::Acquire);
    if fd >= 0 {
        unsafe { libc::write(fd, [1u8].as_ptr().cast(), 1) };
    }
}

/// The watcher thread: waits for Node's loop to have something to do, then asks the interface
/// thread to run it, and waits until it has.
fn watch(wake_rd: c_int) {
    loop {
        {
            let (m, c) = &WATCH;
            let g = m.lock().unwrap();
            drop(c.wait_while(g, |posted| *posted).unwrap());
        }
        let lfd = LOOP_FD.load(Ordering::Acquire);
        let timeout = TIMEOUT.load(Ordering::Acquire);
        let mut fds = [libc::pollfd { fd: lfd, events: libc::POLLIN, revents: 0 }, libc::pollfd { fd: wake_rd, events: libc::POLLIN, revents: 0 }];
        trace(&format!("watch: polling fd {lfd} for {timeout} ms"));
        let n = wait_fds(&mut fds, timeout);
        if fds[1].revents != 0 {
            let mut buf = [0u8; 64];
            unsafe { libc::read(wake_rd, buf.as_mut_ptr().cast(), buf.len()) };
            if n == 1 && fds[0].revents == 0 {
                continue; // re-armed: wait again with the new timeout
            }
        }
        trace(&format!("watch: n={n} timeout={timeout}"));
        *WATCH.0.lock().unwrap() = true;
        post_pump();
    }
}

/// Waits for either descriptor or the timeout (`-1`: none). On macOS `poll` does not report a
/// kqueue descriptor ready, so `select` is used there, as Electron does.
fn wait_fds(fds: &mut [libc::pollfd; 2], timeout: c_int) -> c_int {
    #[cfg(target_os = "macos")]
    unsafe {
        let mut set: libc::fd_set = std::mem::zeroed();
        libc::FD_ZERO(&mut set);
        for f in fds.iter() {
            libc::FD_SET(f.fd, &mut set);
        }
        let mut tv = libc::timeval { tv_sec: (timeout / 1000) as _, tv_usec: ((timeout % 1000) * 1000) as _ };
        let maxfd = fds.iter().map(|f| f.fd).max().unwrap_or(0);
        let n = libc::select(maxfd + 1, &mut set, null_mut(), null_mut(), if timeout < 0 { null_mut() } else { &mut tv });
        for f in fds.iter_mut() {
            f.revents = if n > 0 && libc::FD_ISSET(f.fd, &set) { libc::POLLIN } else { 0 };
        }
        n
    }
    #[cfg(not(target_os = "macos"))]
    unsafe {
        libc::poll(fds.as_mut_ptr(), 2, timeout)
    }
}

/// `runHere`: see the module's comment. `start` is called on the interface thread once the
/// window exists (it loads the app); `drain` runs the pending ticks and promise reactions
/// (`process._tickCallback`).
pub fn run_here(env: sys::napi_env, start: sys::napi_value, drain: sys::napi_value, run: impl FnOnce()) -> Result<(), String> {
    if js().is_some() {
        return Err("runHere is already running".into());
    }
    let mut lp = null_mut();
    let mut start_ref = null_mut();
    let mut drain_ref = null_mut();
    unsafe {
        sys::napi_get_uv_event_loop(env, &mut lp);
        sys::napi_create_reference(env, start, 1, &mut start_ref);
        sys::napi_create_reference(env, drain, 1, &mut drain_ref);
    }
    if lp.is_null() {
        return Err("no event loop".into());
    }
    let j: &'static Js = Box::leak(Box::new(Js { env, lp, drain: drain_ref, start: start_ref, on_event: Cell::new(null_mut()) }));
    JS.with(|c| c.set(Some(j)));
    kit_backend_rune::set_js_on_interface_thread(true);

    let mut pipe = [0 as c_int; 2];
    if unsafe { libc::pipe(pipe.as_mut_ptr()) } != 0 {
        return Err("pipe".into());
    }
    for fd in pipe {
        unsafe { libc::fcntl(fd, libc::F_SETFL, libc::fcntl(fd, libc::F_GETFL) | libc::O_NONBLOCK) };
    }
    keep_alive(lp);
    WAKE_FD.store(pipe[1], Ordering::Release);
    LOOP_FD.store(unsafe { uv_backend_fd(lp) }, Ordering::Release);
    TIMEOUT.store(-1, Ordering::Release);

    // The first task on the interface thread loads the app; the watcher starts after it.
    let wake_rd = pipe[0];
    *WATCH.0.lock().unwrap() = true;
    std::thread::Builder::new()
        .name("kit-node-loop".into())
        .spawn(move || {
            if crate::backend_ready(Duration::from_secs(10)).is_err() {
                return;
            }
            let post = crate::post_ui();
            POST.store(Box::into_raw(Box::new(post)) as *mut (), Ordering::Release);
            let p = POST.load(Ordering::Acquire);
            let post = unsafe { &*(p as *const kit_core::surface::PostUi) };
            trace("ready; posting start");
            post(Box::new(|| {
                trace("start");
                enter(|j| unsafe { call(j, j.start, None) });
                pump();
            }));
            watch(wake_rd);
        })
        .map_err(|e| e.to_string())?;
    run();
    kit_backend_rune::set_js_on_interface_thread(false);
    JS.with(|c| c.set(None));
    Ok(())
}

/// `connect` on the interface thread: events go to `on_event` directly.
pub fn connect(env: sys::napi_env, on_event: sys::napi_value) -> bool {
    let Some(j) = js() else { return false };
    let mut r = null_mut();
    unsafe { sys::napi_create_reference(env, on_event, 1, &mut r) };
    j.on_event.set(r);
    true
}

