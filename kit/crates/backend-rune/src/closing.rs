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

use kit_core::backend::CLOSING_BOUND;
use kit_core::protocol::{ClosingReason, Event, Hold};
use rune::{CloseResponse, QuitCleanup, Tx};

use crate::host::Host;

/// How long a `closing` waits for an app's thread that has not connected yet (its window closed
/// before its first render; T569), before its own bound starts: past it, the process ends
/// without telling the app, said in one line. The window is hidden meanwhile.
const CONNECT_BOUND: std::time::Duration = std::time::Duration::from_secs(2);
/// The renderer's own wait for the quit-cleanup hook's token, a backstop behind ours: the
/// longest ours may take, and a margin.
pub(crate) const CLEANUP_WITHIN: std::time::Duration = CONNECT_BOUND.saturating_add(CLOSING_BOUND).saturating_add(std::time::Duration::from_millis(100));
/// How long past the bound the process may still take to end before it is ended from the bound's
/// thread: the renderer's own last steps, about 190 ms on macOS (measured on the test machine,
/// T432) and a few milliseconds on Linux.
const HELD_MARGIN: std::time::Duration = std::time::Duration::from_millis(300);

/// The renderer's token while the app has not answered, and when `closing` was sent.
static PENDING: Mutex<Option<(QuitCleanup, Instant)>> = Mutex::new(None);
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
/// The app's window is open: from the start unless it starts without one, and for an app that
/// runs without a window as it opens and closes it (launches.rs brings it forward then).
pub(crate) static WINDOW_OPEN: AtomicBool = AtomicBool::new(false);
/// The close of a kept app's window, held while the app answers it: its number, 0 for none.
static HELD: AtomicU64 = AtomicU64::new(0);
/// How long the app has to answer a held close. A window that would not go for longer reads as one
/// that ignored the press; an answer is one commit, of some milliseconds.
const HOLD_BOUND: Duration = Duration::from_millis(500);

/// The renderer's hook for a close the person asked for. A window that stays keeps it out
/// ([`crate::window::refuses_close`]): nothing happens, and nothing is told, whichever way the
/// close came and whatever the compositor drew.
///
/// For an app that runs without a window, the window closes and the process goes on: the app is
/// told (`windowclosed`), and no `closing` comes (docs/app-structure.md, "An app that runs without
/// a window"); if its thread has ended, the process ends with the window
/// ([`crate::busy::window_gone`]). While it has work under way the close is held first
/// ([`hold_close`]).
///
/// For any other: noted, and made a quit, or a question while it has work under way
/// ([`crate::unfinished`]). Such an app has one window, so its close ends the process either way;
/// as a quit the window is hidden for the wait rather than gone, and with it the way to run the
/// app's JavaScript on the interface thread (node-host's here.rs posts each run of Node's loop
/// through the window's state).
///
/// When an app can have several windows, this must change: only the close of its last window
/// becomes a quit (and notes the reason `closed`); the close of any other returns
/// `CloseResponse::Close` and gives no `closing` (docs/app-structure.md, "When the process ends":
/// the event is the process's, not a window's). Posting Node's runs through a window that is still
/// open, not through the one closing, keeps the interface thread's handlers running meanwhile.
pub(crate) fn close_requested(_: &mut Host, tx: &mut Tx) -> CloseResponse {
    if crate::window::refuses_close() {
        crate::trace_window("close-refused", "");
        crate::busy::expect_answer();
        return CloseResponse::Defer;
    }
    if RUNS_WITHOUT_WINDOW.load(Ordering::Relaxed) {
        if crate::unfinished::is_under_way() {
            hold_close();
            return CloseResponse::Defer;
        }
        closed_by_person(None);
        return CloseResponse::Close;
    }
    if crate::unfinished::holds_quit() {
        return CloseResponse::Defer;
    }
    CLOSE_ASKED.store(true, Ordering::Relaxed);
    tx.quit();
    CloseResponse::Defer
}

/// A kept app's window goes, closed by the person.
fn closed_by_person(hold: Option<Hold>) {
    WINDOW_OPEN.store(false, Ordering::Relaxed);
    crate::trace_window("closed-by-person", &format!(r#""connected":{}"#, crate::connected()));
    crate::busy::window_gone();
    // Held until the app's thread connects, when it has not yet (launches.rs).
    crate::launches::send_or_hold(Event::WindowClosed { hold });
}

/// The close of the window of a kept app with work under way: the app is told, and the window stays
/// until it has answered (`Request::Window`). So an app that answers with another `<Window>`, the one
/// that shows the work, has its content drawn in the window that is there, and something stays on
/// screen the whole time. After HOLD_BOUND the window goes as it would have. Pressed again
/// meanwhile, nothing more happens.
fn hold_close() {
    static LAST: AtomicU64 = AtomicU64::new(0);
    if HELD.load(Ordering::SeqCst) != 0 {
        return;
    }
    let hold = LAST.fetch_add(1, Ordering::Relaxed) + 1;
    HELD.store(hold, Ordering::SeqCst);
    crate::trace_window("close-held", "");
    let _ = std::thread::Builder::new().name("kit-held-close".into()).spawn(move || {
        std::thread::sleep(HOLD_BOUND);
        let Some(h) = crate::HANDLE.get() else { return };
        let app = h.app.clone();
        h.app.update_if(move |_, _| {
            if HELD.compare_exchange(hold, 0, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
                closed_by_person(Some(Hold::Over));
                app.close();
            }
            false
        });
    });
    crate::emit(Event::WindowClosed { hold: Some(Hold::Asked) });
}

/// The app says whether its window is open: whether that answers a held close.
pub(crate) fn answers_held_close(open: bool) -> bool {
    let answers = HELD.swap(0, Ordering::SeqCst) != 0;
    if answers {
        crate::trace_window("close-answered", &format!(r#""open":{open}"#));
    }
    answers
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
        if WINDOW_OPEN.load(Ordering::Relaxed) {
            return;
        }
        let t = Instant::now();
        // SAFETY: malloc_trim gives free pages back to the system; it frees nothing in use.
        unsafe { libc::malloc_trim(0) };
        *LAST_RELEASE_MS.lock().unwrap() = Some(t.elapsed().as_secs_f64() * 1000.0);
    });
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
        while !crate::connected() && !crate::busy::gone() && asked.elapsed() < CONNECT_BOUND {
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
            std::thread::sleep(CLOSING_BOUND);
        }
        if let Some((token, sent)) = PENDING.lock().unwrap().take() {
            crate::trace_window("closing-bound", &format!(r#""after_ms":{}"#, sent.elapsed().as_millis()));
            eprintln!(
                "kit: the app did not finish closing within {} ms (its onClosing handlers had not settled {} ms after `closing`), so the process ends now",
                CLOSING_BOUND.as_millis(),
                sent.elapsed().as_millis()
            );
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
    if let Some((token, sent)) = PENDING.lock().unwrap().take() {
        crate::trace_window("closing-answered", &format!(r#""after_ms":{}"#, sent.elapsed().as_millis()));
        token.finish();
    }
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
