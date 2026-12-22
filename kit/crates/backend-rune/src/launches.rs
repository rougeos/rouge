//! Launches on their way to the app (docs/app-structure.md, "Launches"): this start's own, and
//! those the session bus hands on (bus.rs, Linux), accepted there by `kit_core::launch`'s rules.
//!
//! A launch is an event (`launch`). One that comes before the app's thread has connected (the
//! start's own, or a call the bus held while it started the app) waits here, in order, and goes
//! out as the thread connects. So does the person's close of the window of an app that runs
//! without one (`windowclosed`), in its place among them: a close before the app has connected
//! (its window closed before it drew into it) is the app's to know, or its first `<Window>`
//! would count as open with no window there (T569). Each launch brings the app's window forward when it has one open;
//! with none, the app decides (it renders its `<Window>`).
//!
//! The activation token a launch carries is kept for the window it brings forward or the next one
//! the app opens. Our compositor has no activation protocol yet (T511): until it has, the token
//! is dropped there, and the window takes the keyboard by the compositor's rule of today.

use std::sync::Mutex;
use std::sync::atomic::Ordering;

use kit_core::launch::Launch;
use kit_core::protocol::Event;

/// The launches, and the person's close, that came before the app's thread connected.
static PENDING: Mutex<Vec<Event>> = Mutex::new(Vec::new());
/// The latest launch's activation token, for the next window shown.
static TOKEN: Mutex<Option<String>> = Mutex::new(None);

/// A launch for the app: sent now, or held until its thread connects.
pub(crate) fn deliver(launch: Launch) {
    // Held while it is sent, so that one cannot pass those still waiting.
    let mut pending = PENDING.lock().unwrap();
    if !crate::connected() {
        pending.push(Event::Launch(launch));
        return;
    }
    bring_forward();
    crate::emit(Event::Launch(launch));
}

/// The person closed the window of an app that runs without one: the app is told now, or as its
/// thread connects.
pub(crate) fn window_closed() {
    let mut pending = PENDING.lock().unwrap();
    if !crate::connected() {
        pending.push(Event::WindowClosed);
        return;
    }
    crate::emit(Event::WindowClosed);
}

/// The app's thread connects (`connect` sets where events go): what waited goes out, in order,
/// before any launch or close that comes after.
pub(crate) fn connected(connect: impl FnOnce()) {
    let mut pending = PENDING.lock().unwrap();
    connect();
    for event in pending.drain(..) {
        crate::emit(event);
    }
}

/// Keeps a launch's activation token for the next window shown; none keeps the earlier one.
pub(crate) fn keep_token(token: Option<String>) {
    if let Some(t) = token {
        *TOKEN.lock().unwrap() = Some(t);
    }
}

/// The token for a window being shown, taken once. Dropped until the compositor can be handed
/// it (T511).
pub(crate) fn take_token() -> Option<String> {
    TOKEN.lock().unwrap().take()
}

/// The app's window, when open, comes forward (the renderer's request collapses with others).
fn bring_forward() {
    if !crate::closing::WINDOW_OPEN.load(Ordering::Relaxed) {
        return;
    }
    if let Some(h) = crate::HANDLE.get() {
        let _ = take_token();
        h.app.open();
    }
}
