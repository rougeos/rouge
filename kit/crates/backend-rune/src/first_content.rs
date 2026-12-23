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
//! A window whose app gave the size of its content (`<Window initialContentSize>`, T668) takes it
//! between its release and its first frame: the last size given before that frame counts, and a
//! later one does nothing (content_size.rs works out the window's). So does one whose minimum is larger than
//! the size it would open at (min_size.rs).
//!
//! A loading window whose app follows the size of an element (`useViewSize`, T865) is laid out
//! while it is held, at the size it opens at, after each batch that changed something: the app is
//! told the size, and its display's scale, in time to draw for them before the first frame.
//!
//! A window with no content is never shown, however long (the owner's answer, 2026-12-23). After
//! 1 s the app's log says that it is still held, naming the app. Nor is one of an app whose end was
//! asked for before the window was released.

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use kit_core::backend::ContentSize;

/// How long a loading window waits for its content past its first commit.
const LOADING_WAIT: Duration = Duration::from_millis(150);
/// When a window with no first commit is said to be still held.
const STILL_HELD_AFTER: Duration = Duration::from_secs(1);

/// The window open now, by its number: whether it was released, whether it said it loads, whether
/// its loading wait was started, and the size of its content.
struct State {
    window: u64,
    released: bool,
    loading: bool,
    waiting: bool,
    /// The size the open `<Window>` gives its content, as last told.
    content_size: Option<ContentSize>,
    /// The size the open `<Window>` is to be shown at itself, as last told: it goes over that one.
    first_size: Option<(f32, f32)>,
    /// The window's first size is settled: a content size given now does nothing.
    sized: bool,
    /// A content size that came too late was said in the app's log for this window.
    said_late: bool,
    /// The interface runs in development: what went wrong with a size is said in the app's log.
    tells: bool,
    /// A size chosen while the layout still changed was said in that log for this window.
    said_unsettled: bool,
    /// A window of this process was given a size (its content's, or a minimum it grew to), and the
    /// renderer would give it to the next one made: that one is given the size the app's windows
    /// open at.
    left_size: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    window: 0,
    released: true,
    loading: false,
    waiting: false,
    content_size: None,
    first_size: None,
    sized: true,
    said_late: false,
    tells: false,
    said_unsettled: false,
    left_size: false,
});

/// The size the app's windows open at when their content gives none (`kit.size`).
static OPENING_SIZE: OnceLock<(f32, f32)> = OnceLock::new();

/// At the app's start, before its window.
pub(crate) fn set_opening_size(size: (f32, f32)) {
    let _ = OPENING_SIZE.set(size);
}

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The app's id, for the log's line and the login service's list (work_line.rs).
static APP: OnceLock<Option<String>> = OnceLock::new();

/// The app starts: its id names it in the log.
pub(crate) fn start(app_id: Option<String>) {
    let _ = APP.set(app_id);
}

pub(crate) fn app_id() -> Option<&'static str> {
    APP.get().and_then(|id| id.as_deref())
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
        s.sized = false;
        s.said_late = false;
        s.said_unsettled = false;
        s.window
    };
    let _ = std::thread::Builder::new().name("kit-first-content".into()).spawn(move || {
        std::thread::sleep(STILL_HELD_AFTER);
        let app_id = APP.get().cloned().flatten();
        let held = { let s = state(); s.window == window && !s.released };
        if !held || !crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let app = app_id.as_deref().unwrap_or("this app");
        eprintln!("kit: {app}: its window is still held: no first commit");
    });
}

/// A batch was applied (or a window opened on what was applied before): `has_content` when the
/// tree has something in it, `loading` when the batch says the window's loading state changed,
/// `first_size` when it says the window's first size did, `content_size` its content's (`tells_late`:
/// one of these that comes too late is said in the log, for the app's developer; not a first size,
/// which an app gives again as the person resizes the window). Whether the window has content and
/// stays held, loading.
pub(crate) fn applied(has_content: bool, loading: Option<bool>, first_size: Option<Option<(f32, f32)>>, content_size: Option<Option<ContentSize>>, tells_late: bool) -> bool {
    let window = {
        let mut s = state();
        if let Some(l) = loading {
            s.loading = l;
        }
        if let Some(size) = first_size {
            s.first_size = size;
        }
        if let Some(size) = content_size {
            s.content_size = size;
            s.tells = tells_late;
            if let Some(size) = size.filter(|_| s.sized && tells_late && !s.said_late)
                && crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed)
            {
                s.said_late = true;
                eprintln!(
                    "kit: initialContentSize {}x{} came after the window was shown and was not used: a window keeps the size it was first shown at",
                    size.width, size.height
                );
            }
        }
        if s.released || !has_content || !crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed) {
            return false;
        }
        if s.loading {
            if s.waiting {
                return true;
            }
            s.waiting = true;
            let window = s.window;
            let _ = std::thread::Builder::new().name("kit-first-content".into()).spawn(move || {
                std::thread::sleep(LOADING_WAIT);
                release(window);
            });
            return true;
        }
        s.window
    };
    release(window);
    false
}

/// The held window is laid out, drawing nothing, at the size it would open at now, and what is
/// followed in it is told to the app. It stays held.
pub(crate) fn lay_out_held() {
    let Some(h) = crate::HANDLE.get() else { return };
    let window = state().window;
    let choosing = crate::view_size::choosing();
    h.app.fit_held_present(move |size, room, _is_settled| {
        let _ = &choosing;
        held_size(window, size, room)
    });
}

/// The size the held window numbered `window` takes for now, as `first_size` would choose it. Its
/// release chooses again: what the app gives until then still counts.
fn held_size(window: u64, size: (f32, f32), room: Option<(f32, f32)>) -> Option<(f32, f32)> {
    let (first, content) = {
        let mut s = state();
        if s.window != window || s.released {
            return None;
        }
        if s.first_size.is_none() && s.content_size.is_none() && !s.left_size && opening_size() == OPENING_SIZE.get().copied() {
            return None;
        }
        // Should the app take the size back before the release, the window has to leave it.
        s.left_size = true;
        (s.first_size, s.content_size)
    };
    chosen(first, content, size, room)
}

/// The size a window laid out at `size` opens at: the one the app kept (`first`), else its content's,
/// else the app's or its own minimum.
fn chosen(first: Option<(f32, f32)>, content: Option<ContentSize>, size: (f32, f32), room: Option<(f32, f32)>) -> Option<(f32, f32)> {
    match (first, content) {
        (Some(first), _) => Some(crate::content_size::held_size(first, room)),
        (None, Some(content)) => Some(crate::content_size::window_size(content, size, room)),
        (None, None) => opening_size(),
    }
}

/// Whether the open window has its first size: from then on, another is asked of the renderer.
pub(crate) fn is_shown() -> bool {
    let s = state();
    s.released && s.sized && crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed)
}

/// The open window is given a size that the next one is not to open at.
pub(crate) fn leaves_a_size() {
    state().left_size = true;
}

/// The size a window opens at when its content gives none: the app's, or the window's own minimum
/// where that is larger.
fn opening_size() -> Option<(f32, f32)> {
    OPENING_SIZE.get().map(|size| crate::min_size::at_least(*size))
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

/// Whether no window of the app is on screen: none is open, or the open one still waits for its
/// content. An app whose code has failed then is one that nobody sees and nobody can close (T306).
pub(crate) fn is_unseen() -> bool {
    if !crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed) {
        return true;
    }
    let s = state();
    s.window != 0 && !s.released
}

/// The window numbered `window` shows: its next frame is drawn and presented. But not in an app
/// that is ending: its thread may commit its first content after its end was asked for and before
/// it has answered `closing`, and the window would show for that moment only (T884).
fn release(window: u64) {
    if crate::closing::ending() {
        return;
    }
    let is_fitted = {
        let mut s = state();
        if s.window != window || s.released {
            return;
        }
        s.released = true;
        let grows = opening_size() != OPENING_SIZE.get().copied();
        let is_fitted = s.first_size.is_some() || s.content_size.is_some() || s.left_size || grows;
        s.sized = !is_fitted;
        is_fitted
    };
    crate::launches::trace_first("release");
    let Some(h) = crate::HANDLE.get() else { return };
    if is_fitted {
        let choosing = crate::view_size::choosing();
        h.app.release_first_present_fitted(move |size, room, is_settled| {
            let _ = &choosing;
            first_size(window, size, room, is_settled)
        });
    } else {
        h.app.release_first_present();
    }
}

/// The size the window numbered `window` is first shown at, laid out at `size` now and with
/// `room` on its screen; None keeps the size it has. On the window's thread, nothing drawn yet.
/// `is_settled` is false when the layout still changed after the last round the renderer gives it:
/// the size is then worked out from what is known, and in development a line says so.
fn first_size(window: u64, size: (f32, f32), room: Option<(f32, f32)>, is_settled: bool) -> Option<(f32, f32)> {
    let (first, content) = {
        let mut s = state();
        if s.window != window {
            return None;
        }
        s.sized = true;
        s.left_size = s.first_size.is_some() || s.content_size.is_some() || opening_size() != OPENING_SIZE.get().copied();
        if let Some(content) = s.content_size.filter(|_| s.first_size.is_none() && !is_settled && s.tells && !s.said_unsettled) {
            s.said_unsettled = true;
            eprintln!(
                "kit: initialContentSize {}x{}: the window's layout was still changing when its first size was chosen, which may be off",
                content.width, content.height
            );
        }
        (s.first_size, s.content_size)
    };
    chosen(first, content, size, room)
}
