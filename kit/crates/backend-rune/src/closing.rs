//! The app's last moment as its process ends (docs/app-structure.md, "When the process ends";
//! [`kit_core::protocol::Event::Closing`]).
//!
//! The renderer ends the process itself once its last window has closed or it has quit (its fast
//! exit: nothing after the drawing loop runs). Before that it runs a quit-cleanup hook and waits
//! for its token, at most a timeout: this is the hook. It tells the app's thread `closing` with
//! why, and the process ends when the app answers ([`done`]) or [`CLOSING_BOUND`] after, whichever
//! comes first; a late app is named in one line of its log.
//!
//! A termination, hang-up or interrupt signal (the session ending, an update restarting the app,
//! a terminal closed, Ctrl-C) asks the renderer to quit the same way, reason `ended`. The first
//! signal that comes once `closing` has begun, whichever number it is, is that closing, already
//! under way: the service manager sends it the moment the app lets its name go (its unit is
//! Type=dbus, T579), which is the closing's first act, and that holds when the closing was itself
//! begun by a signal (a person's or a tool's SIGTERM, then the manager's). It starts no second
//! closing, cuts no handler short, and leaves the exit status 0. One after it ends the process at
//! once, as it would have without us, and so does a second signal before `closing` has begun. So
//! a person's second Ctrl-C from a terminal still ends the app at once, but for one case, where it
//! takes one press more than before T579: the closing was begun by a signal and another came
//! during it.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use kit_core::apps::{UnderWay, is_writing};
use kit_core::backend::CLOSING_BOUND;
use kit_core::protocol::{ClosingReason, Event, Hold};
use rune::{CloseResponse, QuitCleanup, Tx};

use crate::host::{Host, Slot};
use crate::windows;

/// How long a `closing` waits for an app's thread that has not connected yet (its window closed
/// before its first render; T569), before its own bound starts: past it, the process ends
/// without telling the app, said in one line. The window is hidden meanwhile.
const CONNECT_BOUND: std::time::Duration = std::time::Duration::from_secs(2);
/// How long from `closing` a quit waits for the app's own requests to open or start another app
/// ([`UnderWay`]), its window hidden and its name gone. All of the closing is within it, the waits
/// above too; under its unit the manager kills the app 5 s after it asked it to stop. A signal's
/// ending (sign-out, restart, an update) does not wait for them.
const LET_GO_WITHIN: std::time::Duration = std::time::Duration::from_secs(3);
/// How long from `closing` the process waits for a write of the app's databases that is under way
/// or waits for another's lock ([`is_writing`]): the app's thread may be in it and hear nothing
/// meanwhile, so [`CLOSING_BOUND`] counts from its end. Under its unit the manager kills the app 5 s
/// after it asked it to stop.
const WRITES_WITHIN: std::time::Duration = std::time::Duration::from_secs(4);
/// The renderer's own wait for the quit-cleanup hook's token, a backstop behind ours: the
/// longest ours may take ([`WRITES_WITHIN`], which holds the other waits), and a margin.
pub(crate) const CLEANUP_WITHIN: std::time::Duration = WRITES_WITHIN.saturating_add(std::time::Duration::from_millis(100));
/// How long past the bound the process may still take to end before it is ended from the bound's
/// thread: the renderer's own last steps, about 190 ms on macOS (measured on the test machine,
/// T432) and a few milliseconds on Linux.
const HELD_MARGIN: std::time::Duration = std::time::Duration::from_millis(300);

/// The renderer's token while the app has not answered, and when `closing` was sent.
static PENDING: Mutex<Option<(QuitCleanup, Instant)>> = Mutex::new(None);
/// The app has answered `closing`.
static ANSWERED: AtomicBool = AtomicBool::new(false);
/// The person asked a window to close (its close button, the window menu, a shortcut).
static CLOSE_ASKED: AtomicBool = AtomicBool::new(false);
/// A signal asked the app to end.
static ENDED: AtomicBool = AtomicBool::new(false);
/// The app's end was asked for (`Handle::quit`: a signal, or the app itself), before `closing`.
static QUIT_ASKED: AtomicBool = AtomicBool::new(false);
/// `closing` has begun ([`cleanup`]): the first signal from now on is the ending already under
/// way, and one after it ends the process at once.
static CLOSING: AtomicBool = AtomicBool::new(false);
/// A signal has come since `closing` began.
static SIGNALLED_IN_CLOSING: AtomicBool = AtomicBool::new(false);

/// The app runs without a window (`kit.runsWithoutWindow`; [`kit_core::backend::WindowSpec`]):
/// set once, before the drawing loop starts.
pub(crate) static RUNS_WITHOUT_WINDOW: AtomicBool = AtomicBool::new(false);
/// How long the app has to answer a held close. A window that would not go for longer reads as one
/// that ignored the press; an answer is one commit, of some milliseconds.
const HOLD_BOUND: Duration = Duration::from_millis(500);

/// The app goes on when its last window closes.
pub(crate) fn runs_without_window() -> bool {
    RUNS_WITHOUT_WINDOW.load(Ordering::Relaxed)
}

/// The renderer's hook for a window's close that the person asked for. A window that stays keeps it
/// out ([`crate::window::refuses_close`]): nothing happens, and nothing is told, whichever way the
/// close came and whatever the compositor drew.
///
/// Where the process goes on, as another window is open or the app runs without one, the window
/// closes: the app is told which (`windowclosed`), and no `closing` comes (docs/app-structure.md,
/// "When the process ends"). While the app has work under way the close is held first
/// ([`hold_close`]). With none open any more and the app's thread ended, the process ends
/// ([`crate::busy::window_gone`]).
///
/// Work that the app has said is one window's is only that one's to ask about, and the last one's.
/// A window that the app has taken away and that stays for another's first frame goes at once.
///
/// The last window of any other app is its end: noted, and made a quit, or a question while it has
/// work under way ([`crate::unfinished`]). As a quit the window is hidden for the wait rather than
/// gone.
///
/// The app's JavaScript on the interface thread (node-host's here.rs) runs through the state of the
/// app's own window, which is there whether that window is open or not.
///
/// The desktop may have said that this close is for a quit ([`crate::shape::closes_for_quit`]; T3032).
pub(crate) fn close_requested(h: &mut Host, tx: &mut Tx) -> CloseResponse {
    // Asked first, whatever becomes of the close: the word goes with this one.
    let is_quit = crate::shape::closes_for_quit(h.slot);
    close_asked(h, tx, is_quit)
}

/// [`close_requested`], for a close that is known to be a quit's (`is_quit`) or the person's close of
/// this window. The app is told which, with the window's close and with its `closing`.
pub(crate) fn close_asked(h: &mut Host, tx: &mut Tx, is_quit: bool) -> CloseResponse {
    let slot = h.slot;
    if windows::leaves_now(h, tx) {
        return CloseResponse::Defer;
    }
    if crate::window::refuses_close(slot) {
        crate::trace_window("close-refused", "");
        crate::busy::expect_answer();
        return CloseResponse::Defer;
    }
    if runs_without_window() || windows::is_another_open(slot) {
        if crate::unfinished::is_under_way_in(slot) {
            hold_close(slot, is_quit);
            return CloseResponse::Defer;
        }
        closed_by_person(slot, None, is_quit);
        if windows::is_kept(slot) {
            windows::close(slot);
            return CloseResponse::Defer;
        }
        return CloseResponse::Close;
    }
    if crate::unfinished::holds_quit() {
        return CloseResponse::Defer;
    }
    if !is_quit {
        CLOSE_ASKED.store(true, Ordering::Relaxed);
    }
    tx.quit();
    CloseResponse::Defer
}

/// The window goes, closed by the person or by a quit (`is_quit`), and the process stays.
fn closed_by_person(slot: Slot, hold: Option<Hold>, is_quit: bool) {
    let root = windows::closed_by_person(slot);
    crate::trace_window("closed-by-person", &format!(r#""connected":{},"quit":{is_quit}"#, crate::connected()));
    if !windows::is_any_open() {
        crate::busy::window_gone();
    }
    // Held until the app's thread connects, when it has not yet (launches.rs).
    crate::launches::send_or_hold(Event::WindowClosed { root, hold, is_quit });
}

/// The close of a window of an app with work under way, which goes on without it: the app is told,
/// and the window stays until the app has taken its content away, or said of a window with no element
/// whether it stays (`Request::Window`). So an app that answers with another `<Window>`, the one that
/// shows the work, has that drawn in the window that is there, and something stays on screen the whole
/// time. After HOLD_BOUND the window goes as it would have. Pressed again meanwhile, nothing more
/// happens.
fn hold_close(slot: Slot, is_quit: bool) {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let number = LAST.fetch_add(1, Ordering::Relaxed) + 1;
    if !windows::hold(slot, number) {
        return;
    }
    crate::trace_window("close-held", "");
    let _ = std::thread::Builder::new().name("kit-held-close".into()).spawn(move || {
        std::thread::sleep(HOLD_BOUND);
        let Some(h) = crate::HANDLE.get() else { return };
        h.app.update_if(move |_, _| {
            if windows::end_hold(slot, Some(number)) {
                closed_by_person(slot, Some(Hold::Over), is_quit);
                windows::close(slot);
            }
            false
        });
    });
    crate::emit(Event::WindowClosed { root: windows::node_of(slot), hold: Some(Hold::Asked), is_quit });
}

/// A window could not be made, and the renderer lets it go: to the app it is one that the person
/// closed. An app that ends with its last window ends when that was the only one.
pub(crate) fn could_not_open(slot: Slot) {
    if runs_without_window() || windows::is_another_open(slot) {
        return closed_by_person(slot, None, false);
    }
    CLOSE_ASKED.store(true, Ordering::Relaxed);
    if let Some(h) = crate::HANDLE.get() {
        h.app.quit();
    }
}

/// How long after the app has unmounted its closed window's content the allocator is asked to give
/// memory back: past the frees that follow the batch (T541).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const RELEASE_AFTER: std::time::Duration = std::time::Duration::from_millis(200);
/// The last such release's time in milliseconds, for the inspect interface's `memory`.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub(crate) static LAST_RELEASE_MS: Mutex<Option<f64>> = Mutex::new(None);

/// An app kept with no window has emptied its tree (host.rs, after the batch): the allocator gives
/// back what it holds free, RELEASE_AFTER later, from a thread of its own. So it runs after the
/// close has been answered and the window torn down, never inside a frame's commit; if the window
/// is open again by then, nothing is done. glibc keeps freed memory for later use (41 MB after a
/// page of 1,000 buttons) and gives it back only when asked: 1.7 to 6.0 ms there, with no cost seen
/// to the next open (T541). Other allocators are left alone.
pub(crate) fn tree_emptied() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    let _ = std::thread::Builder::new().name("kit-release".into()).spawn(|| {
        std::thread::sleep(RELEASE_AFTER);
        if windows::is_any_open() {
            return;
        }
        release();
    });
}

/// How long no frame has been drawn before the allocator is asked to give memory back (T2484).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const REST_AFTER: std::time::Duration = std::time::Duration::from_secs(3);

/// A frame was drawn, of a window or a surface. Once no other has been for REST_AFTER, the allocator
/// gives back what it holds free, once, from a thread of its own, which then ends. What a start, a
/// sign-in's screen or a long page took stays with the process otherwise: up to 38 MB of the locked
/// screen's program with software drawing, for 4 ms at most, and the next frame is no later (T2484).
pub(crate) fn frame_drawn() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        static FRAMES: AtomicU64 = AtomicU64::new(0);
        static WAITS: AtomicBool = AtomicBool::new(false);
        FRAMES.fetch_add(1, Ordering::SeqCst);
        if WAITS.swap(true, Ordering::SeqCst) {
            return;
        }
        let spawned = std::thread::Builder::new().name("kit-rest".into()).spawn(|| loop {
            let mut seen = FRAMES.load(Ordering::SeqCst);
            loop {
                std::thread::sleep(REST_AFTER);
                let now = FRAMES.load(Ordering::SeqCst);
                if now == seen {
                    break;
                }
                seen = now;
            }
            release();
            WAITS.store(false, Ordering::SeqCst);
            // A frame drawn since the count was read found this thread still here.
            if FRAMES.load(Ordering::SeqCst) == seen || WAITS.swap(true, Ordering::SeqCst) {
                return;
            }
        });
        if spawned.is_err() {
            WAITS.store(false, Ordering::SeqCst);
        }
    }
}

/// Gives the allocator's free pages back to the system, and notes how long that took.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn release() {
    let t = Instant::now();
    // SAFETY: malloc_trim gives free pages back to the system; it frees nothing in use.
    unsafe { libc::malloc_trim(0) };
    *LAST_RELEASE_MS.lock().unwrap() = Some(t.elapsed().as_secs_f64() * 1000.0);
}

/// The app's end is asked for: nothing takes it back.
pub(crate) fn quit_asked() {
    QUIT_ASKED.store(true, Ordering::SeqCst);
}

/// Whether the app is ending: its end was asked for, or `closing` has begun.
pub(crate) fn ending() -> bool {
    QUIT_ASKED.load(Ordering::SeqCst) || CLOSING.load(Ordering::SeqCst)
}

/// In the behaviour checks' build only: with KIT_TEST_HOLD_CLOSING, an accepted quit goes no further
/// until the file it names is there, 10 s at most, so that the app can be made to act before it is
/// told. A trace line says that it is held.
fn held_back() {
    #[cfg(feature = "test-hooks")]
    if let Some(until) = std::env::var_os("KIT_TEST_HOLD_CLOSING") {
        eprintln!(r#"{{"event":"trace-window","what":"closing-held-back"}}"#);
        let asked = Instant::now();
        while !std::path::Path::new(&until).exists() && asked.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

/// The renderer's quit-cleanup hook: the process is about to end.
pub(crate) fn cleanup(_: &mut Host, token: QuitCleanup, _: &mut Tx) {
    held_back();
    CLOSING.store(true, Ordering::SeqCst);
    // A signal that began this closing has put its kind back to its default action: caught
    // again, before the name goes, so that the manager's stop that follows is caught too.
    #[cfg(unix)]
    catch_again();
    // The name first: a launch from now on is held by the bus for the app's next process rather
    // than reaching one that is ending (bus.rs). Under the unit, the manager stops this process
    // as the name goes: that signal is this closing (catch_signals).
    #[cfg(target_os = "linux")]
    crate::bus::release(ENDED.load(Ordering::Relaxed) && !CLOSE_ASKED.load(Ordering::Relaxed));
    let reason = if ENDED.load(Ordering::Relaxed) {
        ClosingReason::Ended
    } else if CLOSE_ASKED.load(Ordering::Relaxed) {
        ClosingReason::Closed
    } else {
        ClosingReason::Quit
    };
    if crate::busy::gone() {
        // The app's thread has ended: nothing to wait for.
        drop(token);
        return;
    }
    crate::busy::closing();
    // A write that holds the process: its windows go at once. (On the interface thread it holds
    // the drawing thread too, and this is not reached until it is over.)
    if is_writing() {
        windows::hide_all();
    }
    *PENDING.lock().unwrap() = Some((token, Instant::now()));
    // The bound is ours to keep whatever the renderer's own timeout does: the token goes back at
    // the bound, which ends the wait, and the app's lateness is said once. With the app on the
    // interface thread, a handler that never returns holds the very thread that would end the
    // process: so a moment later, if the process is still here, it is ended from this one (with
    // `_exit`, as the renderer's own fast exit does). An app whose thread has not connected yet
    // (its window closed before its first render) is told as it connects, waited for at most
    // CONNECT_BOUND; its own bound starts then.
    let _ = std::thread::Builder::new().name("kit-closing".into()).spawn(|| {
        let asked = Instant::now();
        let is_held_by_a_write = || is_writing() && asked.elapsed() < WRITES_WITHIN;
        while !crate::connected() && !crate::busy::gone() && (asked.elapsed() < CONNECT_BOUND || is_held_by_a_write()) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if !crate::connected() {
            if let Some((token, _)) = PENDING.lock().unwrap().take() {
                eprintln!(
                    "kit: the app had not rendered {} ms after its window was closed, so the process ends without its onClosing",
                    asked.elapsed().as_millis()
                );
                drop(token);
            }
        } else {
            let mut bound = Instant::now() + CLOSING_BOUND;
            loop {
                if is_held_by_a_write() {
                    bound = (Instant::now() + CLOSING_BOUND).min(asked + WRITES_WITHIN);
                } else if ANSWERED.load(Ordering::SeqCst) || Instant::now() >= bound {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        if is_writing() {
            eprintln!(
                "kit: a write of the app's database had not ended {} s after `closing`, so the process ends now, and it is lost",
                WRITES_WITHIN.as_secs()
            );
        } else if !ANSWERED.load(Ordering::SeqCst)
            && let Some((_, sent)) = PENDING.lock().unwrap().as_ref()
        {
            crate::trace_window("closing-bound", &format!(r#""after_ms":{}"#, sent.elapsed().as_millis()));
            eprintln!(
                "kit: the app did not finish closing within {} ms (its onClosing handlers had not settled {} ms after `closing`), so the process ends now",
                CLOSING_BOUND.as_millis(),
                sent.elapsed().as_millis()
            );
        }
        while is_held_by_requests() && asked.elapsed() < LET_GO_WITHIN {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if is_held_by_requests() {
            eprintln!(
                "kit: {} request(s) to open or start another app had not ended {} s after the quit, so the process ends now",
                UnderWay::count(),
                LET_GO_WITHIN.as_secs()
            );
        }
        if let Some((token, _)) = PENDING.lock().unwrap().take() {
            drop(token);
        }
        std::thread::sleep(HELD_MARGIN);
        crate::trace_window("closing-held", &format!(r#""after_ms":{}"#, asked.elapsed().as_millis()));
        // SAFETY: `_exit` takes any status and does not return; nothing is torn down under the
        // threads still running.
        unsafe { libc::_exit(0) }
    });
    crate::trace_window("closing-sent", &format!(r#""reason":"{reason:?}","connected":{}"#, crate::connected()));
    // After the bound's thread is started: on the interface thread the app's handlers run inside
    // this call. Held until the app's thread connects, when it has not yet (launches.rs).
    crate::launches::send_or_hold(Event::Closing { reason });
}

/// A start that ends with none of the app's code run and no window (a start by the bus whose
/// calls were all refused; bus.rs, `first_call`): from now on the first termination, hang-up or
/// interrupt signal is that ending, under way, as in a closing (the manager's stop follows the
/// release of the name), and the one after it ends the process at once.
pub(crate) fn ending_unseen() {
    CLOSING.store(true, Ordering::SeqCst);
    catch_signals();
    #[cfg(unix)]
    catch_again();
}

/// The app has finished closing: the wait ends, and with it the process.
pub(crate) fn done() {
    ANSWERED.store(true, Ordering::SeqCst);
    // With requests of its own still out, or a write of another of its threads, the closing's
    // thread ends the wait.
    if is_held_by_requests() || is_writing() {
        return;
    }
    if let Some((token, sent)) = PENDING.lock().unwrap().take() {
        crate::trace_window("closing-answered", &format!(r#""after_ms":{}"#, sent.elapsed().as_millis()));
        token.finish();
    }
}

/// Whether the quit still waits for a request of the app's ([`LET_GO_WITHIN`]).
fn is_held_by_requests() -> bool {
    !ENDED.load(Ordering::Relaxed) && UnderWay::count() > 0
}

/// Catches the termination, hang-up and interrupt signals once each, for the life of the
/// process, and turns them into a quit (reason `ended`); one the process was started with
/// ignored is left ignored. Called when the drawing loop starts, and by [`ending_unseen`] in a
/// start by the bus that ends with no drawing loop; what it sets up is set up once.
#[cfg(unix)]
pub(crate) fn catch_signals() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut fds = [0 as libc::c_int; 2];
        // SAFETY: `fds` holds two descriptors for `pipe` to fill.
        if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
            eprintln!("kit: cannot watch for the end of the session: {}", std::io::Error::last_os_error());
            return;
        }
        SIGNAL_PIPE.store(fds[1], Ordering::Relaxed);
        let read = fds[0];
        let _ = std::thread::Builder::new().name("kit-signals".into()).spawn(move || {
            let mut sig = [0u8; 1];
            loop {
                // SAFETY: reads at most one byte into `sig`.
                let n = unsafe { libc::read(read, sig.as_mut_ptr().cast(), 1) };
                if n == 1 && CLOSING.load(Ordering::SeqCst) {
                    // The ending already under way: nothing more to do (on_signal ends the
                    // process at the next).
                    crate::trace_window("signal-in-closing", &format!(r#""signal":{}"#, sig[0]));
                } else if n == 1 {
                    ENDED.store(true, Ordering::Relaxed);
                    match crate::HANDLE.get() {
                        Some(h) => h.quit(),
                        // No window yet to quit: end as the signal would have.
                        // SAFETY: re-raises a signal whose handler is back to the default.
                        None => unsafe {
                            libc::raise(sig[0] as libc::c_int);
                        },
                    }
                } else if n < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                    continue;
                } else {
                    return;
                }
            }
        });
        for (i, sig) in SIGNALS.into_iter().enumerate() {
            // SAFETY: the first call only reads the current action into `old`; `on_signal` only
            // calls functions that are safe in a signal handler.
            unsafe {
                // A signal the process was started with ignored stays ignored (`nohup`, a shell's
                // background job), where the runtime has kept it so. Node does not: it sets an
                // inherited ignored signal back to its default as it starts, before this runs
                // (seen with Node 26 on Linux, T432; test/closing.py, `ignored`), so under Node a
                // hang-up ends a `nohup` app, with the event, as it ended it before without one.
                let mut old: libc::sigaction = std::mem::zeroed();
                if libc::sigaction(sig, std::ptr::null(), &mut old) == 0 && old.sa_sigaction == libc::SIG_IGN {
                    continue;
                }
                catch(sig);
                CAUGHT.fetch_or(1 << i, Ordering::SeqCst);
            }
        }
    });
}

/// The signals caught: termination, hang-up, interrupt.
#[cfg(unix)]
const SIGNALS: [libc::c_int; 3] = [libc::SIGTERM, libc::SIGHUP, libc::SIGINT];
/// Which of [`SIGNALS`] are caught (not those the process was started with ignored), a bit each.
#[cfg(unix)]
static CAUGHT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// `on_signal` for `sig`.
///
/// # Safety
/// `on_signal` only calls functions that are safe in a signal handler.
#[cfg(unix)]
unsafe fn catch(sig: libc::c_int) {
    // SAFETY: a zeroed sigaction with our handler, an empty mask and SA_RESTART.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
        action.sa_flags = libc::SA_RESTART;
        libc::sigemptyset(&mut action.sa_mask);
        libc::sigaction(sig, &action, std::ptr::null_mut());
    }
}

/// Catches again, as `closing` begins, the signals caught at the start.
#[cfg(unix)]
fn catch_again() {
    let caught = CAUGHT.load(Ordering::SeqCst);
    for (i, sig) in SIGNALS.into_iter().enumerate() {
        if caught & (1 << i) != 0 {
            // SAFETY: as in catch_signals.
            unsafe { catch(sig) };
        }
    }
}

#[cfg(not(unix))]
pub(crate) fn catch_signals() {}

/// The pipe's writing end, for the handler.
#[cfg(unix)]
static SIGNAL_PIPE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

/// The signal handler: the signal's number to the pipe, and the next one of its kind gets the
/// default action (it ends the process at once). Once `closing` has begun, the first signal of any
/// kind is only told to the pipe, and one after it is given its default action at once: put back,
/// and raised again, which ends the process as the handler returns.
#[cfg(unix)]
extern "C" fn on_signal(sig: libc::c_int) {
    // SAFETY: `write`, `signal` and `raise` are async-signal-safe, and so are atomic loads and
    // swaps; one byte from a live local.
    unsafe {
        let b = sig as u8;
        if CLOSING.load(Ordering::SeqCst) {
            if SIGNALLED_IN_CLOSING.swap(true, Ordering::SeqCst) {
                libc::signal(sig, libc::SIG_DFL);
                libc::raise(sig);
                return;
            }
            libc::write(SIGNAL_PIPE.load(Ordering::Relaxed), (&b as *const u8).cast(), 1);
            return;
        }
        libc::signal(sig, libc::SIG_DFL);
        libc::write(SIGNAL_PIPE.load(Ordering::Relaxed), (&b as *const u8).cast(), 1);
    }
}
