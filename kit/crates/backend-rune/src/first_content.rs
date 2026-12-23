//! A window's first present waits for its content (docs/proposals/first-content.md, T590). The
//! owner's rule: a window never opens blank.
//!
//! Every window but a shell piece's surfaces is made held (`App::hold_first_present`): the
//! renderer draws and presents nothing for it, and the compositor maps nothing. It is released
//! here, on the window's thread, by the first batch applied while it is open that leaves content
//! in the tree, unless the app's `<Window isLoading>` says it is loading; a loading window is
//! released when a batch says it no longer is, or 150 ms after that first batch, counted once,
//! by a timer of its own that a busy JavaScript thread cannot stretch.
//!
//! What happens when a window has had no content for 1 s is one policy, [`AT_THE_EDGE`]: the
//! owner's to choose. Either way the app's log says so, naming the app.

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// How long a loading window waits for its content past its first commit.
const LOADING_WAIT: Duration = Duration::from_millis(150);
/// When a window with no first commit is said to be still held.
const EDGE: Duration = Duration::from_secs(1);

/// What a window with no first commit 1 s after its making does.
#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum Edge {
    /// It stays held until its content comes: it never shows blank.
    KeepHolding,
    /// It is shown with what it has.
    Show,
}

/// Until the owner answers (T590): never shown before its content.
const AT_THE_EDGE: Edge = Edge::KeepHolding;

/// The window open now, by its number: whether it was released, whether it said it loads, and
/// whether its loading wait was started.
struct State {
    window: u64,
    released: bool,
    loading: bool,
    waiting: bool,
}

static STATE: Mutex<State> = Mutex::new(State { window: 0, released: true, loading: false, waiting: false });

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The app's id, for the log's line.
static APP: OnceLock<Option<String>> = OnceLock::new();

/// The app starts: its id names it in the log.
pub(crate) fn start(app_id: Option<String>) {
    let _ = APP.set(app_id);
}

/// Whether the app's windows are held (none for a shell piece, or under our checks' variable).
static HOLDS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// At the app's start, before its window: whether its windows are made held.
pub(crate) fn set_holds(holds: bool) {
    HOLDS.store(holds, std::sync::atomic::Ordering::Relaxed);
}

/// A window is made held: the app's at its start, or one it opens later (`window` request).
pub(crate) fn window_made() {
    if !HOLDS.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let window = {
        let mut s = state();
        s.window += 1;
        s.released = false;
        s.waiting = false;
        s.window
    };
    let _ = std::thread::Builder::new().name("kit-first-content".into()).spawn(move || {
        std::thread::sleep(EDGE);
        let app_id = APP.get().cloned().flatten();
        let held = { let s = state(); s.window == window && !s.released };
        if !held || !crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let app = app_id.as_deref().unwrap_or("this app");
        eprintln!("kit: {app}: its window is still held: no first commit");
        if AT_THE_EDGE == Edge::Show {
            release(window);
        }
    });
}

/// A batch was applied (or a window opened on what was applied before): `has_content` when the
/// tree has something in it, `loading` when the batch says the window's loading state changed.
pub(crate) fn applied(has_content: bool, loading: Option<bool>) {
    let window = {
        let mut s = state();
        if let Some(l) = loading {
            s.loading = l;
        }
        if s.released || !has_content || !crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        if s.loading {
            if s.waiting {
                return;
            }
            s.waiting = true;
            let window = s.window;
            let _ = std::thread::Builder::new().name("kit-first-content".into()).spawn(move || {
                std::thread::sleep(LOADING_WAIT);
                release(window);
            });
            return;
        }
        s.window
    };
    release(window);
}

/// The open window's hold, for the trace lines: "held" (no content yet), "loading" (content, its
/// loading wait running), "released", or "none" (no window, or a shell piece's).
pub(crate) fn hold() -> &'static str {
    let s = state();
    match (s.window, s.released, s.waiting) {
        (0, _, _) => "none",
        (_, true, _) => "released",
        (_, false, true) => "loading",
        (_, false, false) => "held",
    }
}

/// The window numbered `window` shows: its next frame is drawn and presented.
fn release(window: u64) {
    {
        let mut s = state();
        if s.window != window || s.released {
            return;
        }
        s.released = true;
    }
    crate::launches::trace_first("release");
    if let Some(h) = crate::HANDLE.get() {
        h.app.release_first_present();
    }
}
