//! A window's first present waits for its content (docs/proposals/first-content.md, T590). The
//! owner's rule: a window never opens blank.
//!
//! Every window but a shell piece's surfaces is made held (`App::hold_first_present`): the
//! renderer draws and presents nothing for it, and the compositor maps nothing. It is released
//! here, on the window's thread, by the first batch applied while it is open that leaves content
//! in it, unless the app's `<Window isLoading>` says it is loading; a loading window is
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
//! A window that the desktop puts back where it was has its size from there, over all of these
//! (window_names.rs, T426).
//!
//! A window with no content is never shown, however long (the owner's answer, 2026-12-23). After
//! 1 s the app's log says that it is still held, naming the app. Nor is one of an app whose end was
//! asked for before the window was released.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use kit_core::backend::ContentSize;

use crate::host::Slot;
use crate::app_size::Given;
use crate::windows;

/// How long a loading window waits for its content past its first commit.
const LOADING_WAIT: Duration = Duration::from_millis(150);
/// When a window with no first commit is said to be still held.
const STILL_HELD_AFTER: Duration = Duration::from_secs(1);

/// What a window is held for, and the size it is to be shown at. The app's own keeps its state from
/// one opening to the next.
struct State {
    /// The number of its opening: a timer of an earlier one does nothing to this one.
    window: u64,
    released: bool,
    loading: bool,
    waiting: bool,
    /// The size the app gives its content, as last told.
    content_size: Option<ContentSize>,
    /// The size it is to be shown at itself, as last told: it goes over that one.
    first_size: Option<(f32, f32)>,
    /// The size the app gives the window (`<Window size>`): it goes over that one, and over the
    /// place the desktop has for it.
    app_size: Option<Given>,
    /// The window's first size is settled: a content size given now does nothing.
    sized: bool,
    /// A content size that came too late was said in the app's log for this window.
    said_late: bool,
    /// The interface runs in development: what went wrong with a size is said in the app's log.
    tells: bool,
    /// A size chosen while the layout still changed was said in that log for this window.
    said_unsettled: bool,
    /// It was given a size (its content's, or a minimum it grew to), and the renderer would open it
    /// at that one again: it is then given the size the app's windows open at.
    left_size: bool,
}

impl Default for State {
    fn default() -> State {
        State {
            window: 0,
            released: true,
            loading: false,
            waiting: false,
            content_size: None,
            first_size: None,
            app_size: None,
            sized: true,
            said_late: false,
            tells: false,
            said_unsettled: false,
            left_size: false,
        }
    }
}

type States = BTreeMap<Slot, State>;
static STATES: Mutex<States> = Mutex::new(BTreeMap::new());

/// The last opening's number.
static OPENINGS: AtomicU64 = AtomicU64::new(0);

/// The size the app's windows open at when their content gives none (`kit.size`).
static OPENING_SIZE: OnceLock<(f32, f32)> = OnceLock::new();

/// At the app's start, before its window.
pub(crate) fn set_opening_size(size: (f32, f32)) {
    let _ = OPENING_SIZE.set(size);
}

fn states() -> std::sync::MutexGuard<'static, States> {
    STATES.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// `f` on the window's state, while its opening is the one numbered `window`.
fn of<T>(slot: Slot, window: u64, f: impl FnOnce(&mut State) -> Option<T>) -> Option<T> {
    states().get_mut(&slot).filter(|s| s.window == window).and_then(f)
}

/// A further window's state goes with it.
pub(crate) fn forget(slot: Slot) {
    states().remove(&slot);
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

/// A window is made held, at the app's start or later.
pub(crate) fn window_made(slot: Slot) {
    crate::first_rows::opened(slot);
    if !HOLDS.load(Ordering::Relaxed) {
        #[cfg(target_os = "linux")]
        crate::ping::window_shown();
        return;
    }
    let window = OPENINGS.fetch_add(1, Ordering::Relaxed) + 1;
    {
        let mut all = states();
        let s = all.entry(slot).or_default();
        s.window = window;
        s.released = false;
        s.waiting = false;
        s.sized = false;
        s.said_late = false;
        s.said_unsettled = false;
    }
    let _ = std::thread::Builder::new().name("kit-first-content".into()).spawn(move || {
        std::thread::sleep(STILL_HELD_AFTER);
        if of(slot, window, |s| (!s.released).then_some(())).is_none() || !windows::is_open(slot) {
            return;
        }
        eprintln!("kit: {}: its window is still held: no first commit", app_id().unwrap_or("this app"));
    });
}

/// What the app says of a window that its first showing depends on.
pub(crate) struct Says {
    pub loading: bool,
    pub first_size: Option<(f32, f32)>,
    pub app_size: Option<Given>,
    pub content_size: Option<ContentSize>,
    /// A content size that comes too late is said in the log, for the app's developer; not a first
    /// size, which an app gives again as the person resizes the window.
    pub tells_late: bool,
}

/// A batch was applied, or a window opened on what was applied before: `has_content` when there is
/// something to draw in it. Whether it has content and stays held, loading.
pub(crate) fn applied(slot: Slot, has_content: bool, says: Says) -> bool {
    let is_open = windows::is_open(slot);
    let window = {
        let mut all = states();
        let s = all.entry(slot).or_default();
        (s.loading, s.first_size, s.tells) = (says.loading, says.first_size, says.tells_late);
        s.app_size = says.app_size;
        let is_new = std::mem::replace(&mut s.content_size, says.content_size) != says.content_size;
        if let Some(size) = says.content_size.filter(|_| is_new && is_open && s.sized && s.tells && !s.said_late) {
            s.said_late = true;
            eprintln!(
                "kit: initialContentSize {}x{} came after the window was shown and was not used: a window keeps the size it was first shown at",
                size.width, size.height
            );
        }
        if s.released || !has_content || !is_open {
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
                release(slot, window);
            });
            return true;
        }
        s.window
    };
    release(slot, window);
    false
}

/// The held window is laid out, drawing nothing, at the size it would open at now, and what is
/// followed in it is told to the app. It stays held.
pub(crate) fn lay_out_held(slot: Slot) {
    let Some(app) = windows::of_slot(slot) else { return };
    let Some(window) = states().get(&slot).map(|s| s.window) else { return };
    let choosing = crate::view_size::choosing();
    app.fit_held_present(move |size, room, _is_settled| {
        let _ = &choosing;
        held_size(slot, window, size, room)
    });
}

/// The size the held window takes for now, as `first_size` would choose it. Its release chooses
/// again: what the app gives until then still counts.
fn held_size(slot: Slot, window: u64, size: (f32, f32), room: Option<(f32, f32)>) -> Option<(f32, f32)> {
    crate::app_size::room(slot, room);
    let is_back = crate::window_names::is_back(slot);
    let grows = opening_size(slot) != OPENING_SIZE.get().copied();
    let (app, first, content) = of(slot, window, |s| {
        let is_placed = is_back && s.app_size.is_none();
        if s.released || is_placed || (s.app_size.is_none() && s.first_size.is_none() && s.content_size.is_none() && !s.left_size && !grows) {
            return None;
        }
        // Should the app take the size back before the release, the window has to leave it.
        s.left_size = true;
        Some((s.app_size, s.first_size, s.content_size))
    })?;
    // A height that follows the content gives no size until there is one to take it from.
    let first = app.and_then(|given| crate::app_size::resolve(slot, given, size.1, None)).or(first);
    chosen(slot, first, content, size, room)
}

/// The size a window laid out at `size` opens at: the one the app kept (`first`), else its content's,
/// else the app's or its own minimum.
fn chosen(slot: Slot, first: Option<(f32, f32)>, content: Option<ContentSize>, size: (f32, f32), room: Option<(f32, f32)>) -> Option<(f32, f32)> {
    match (first, content) {
        (Some(first), _) => Some(crate::content_size::held_size(slot, first, room)),
        (None, Some(content)) => Some(crate::content_size::window_size(slot, content, size, room)),
        (None, None) => opening_size(slot),
    }
}

/// Whether the window is open and has its first size: from then on, another is asked of the renderer.
pub(crate) fn is_shown(slot: Slot) -> bool {
    windows::is_open(slot) && states().get(&slot).is_none_or(|s| s.released && s.sized)
}

/// Whether the window was let onto the screen since it was opened, whatever has become of it.
pub(crate) fn is_released(slot: Slot) -> bool {
    states().get(&slot).is_none_or(|s| s.released)
}

/// Whether the window waits for its first content: nothing says when it is shown.
pub(crate) fn is_empty(slot: Slot) -> bool {
    states().get(&slot).is_some_and(|s| !s.released && !s.waiting)
}

/// The window is given a size that it is not to open at the next time.
pub(crate) fn leaves_a_size(slot: Slot) {
    states().entry(slot).or_default().left_size = true;
}

/// The size a window opens at when its content gives none: the app's, or the window's own minimum
/// where that is larger.
fn opening_size(slot: Slot) -> Option<(f32, f32)> {
    OPENING_SIZE.get().map(|size| crate::min_size::at_least(slot, *size))
}

/// The hold of the app's own window, for the trace lines: "held" (no content yet), "loading"
/// (content, its loading wait running), "released", or "none" (no window, or a shell piece's).
pub(crate) fn hold() -> &'static str {
    match states().get(&crate::host::OWN_WINDOW).filter(|s| s.window != 0).map(|s| (s.released, s.waiting)) {
        None => "none",
        Some((true, _)) => "released",
        Some((false, true)) => "loading",
        Some((false, false)) => "held",
    }
}

/// Whether no window of the app is on screen: none is open, or each still waits for its content. An
/// app whose code has failed then is one that nobody sees and nobody can close (T306).
pub(crate) fn is_unseen() -> bool {
    let open = windows::open();
    let all = states();
    open.iter().all(|slot| all.get(slot).is_some_and(|s| !s.released))
}

/// The window shows, in its opening numbered `window`: its next frame is drawn and presented. But
/// not in an app that is ending: its thread may commit its first content after its end was asked for
/// and before it has answered `closing`, and the window would show for that moment only (T884).
fn release(slot: Slot, window: u64) {
    if crate::closing::ending() {
        return;
    }
    let grows = opening_size(slot) != OPENING_SIZE.get().copied();
    let released = of(slot, window, |s| {
        if std::mem::replace(&mut s.released, true) {
            return None;
        }
        let is_fitted = s.app_size.is_some() || s.first_size.is_some() || s.content_size.is_some() || s.left_size || grows;
        s.sized = !is_fitted;
        Some(is_fitted)
    });
    let Some(is_fitted) = released else { return };
    #[cfg(target_os = "linux")]
    crate::ping::window_shown();
    crate::launches::trace_first("release");
    let Some(app) = windows::of_slot(slot) else { return };
    if is_fitted {
        let choosing = crate::view_size::choosing();
        app.release_first_present_fitted(move |size, room, is_settled| {
            let _ = &choosing;
            first_size(slot, window, size, room, is_settled)
        });
    } else {
        app.release_first_present();
    }
}

/// The size the window is first shown at, laid out at `size` now and with `room` on its screen; None keeps the size it has. On the window's thread, nothing drawn yet.
/// `is_settled` is false when the layout still changed after the last round the renderer gives it:
/// the size is then worked out from what is known, and in development a line says so.
fn first_size(slot: Slot, window: u64, size: (f32, f32), room: Option<(f32, f32)>, is_settled: bool) -> Option<(f32, f32)> {
    let is_back = crate::window_names::is_back(slot);
    let grows = opening_size(slot) != OPENING_SIZE.get().copied();
    crate::app_size::room(slot, room);
    let (app, first, content) = of(slot, window, |s| {
        s.sized = true;
        if is_back && s.app_size.is_none() {
            return None;
        }
        s.left_size = s.app_size.is_some() || s.first_size.is_some() || s.content_size.is_some() || grows;
        if let Some(content) = s.content_size.filter(|_| s.app_size.is_none() && s.first_size.is_none() && !is_settled && s.tells && !s.said_unsettled) {
            s.said_unsettled = true;
            eprintln!(
                "kit: initialContentSize {}x{}: the window's layout was still changing when its first size was chosen, which may be off",
                content.width, content.height
            );
        }
        Some((s.app_size, s.first_size, s.content_size))
    })?;
    // A height that follows the content gives no size until there is one to take it from.
    let first = app.and_then(|given| crate::app_size::resolve(slot, given, size.1, None)).or(first);
    chosen(slot, first, content, size, room)
}
