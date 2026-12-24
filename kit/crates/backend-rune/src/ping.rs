//! The compositor's ping, answered once the app's code has turned (T662; docs/threads.md, "Busy
//! state").
//!
//! A compositor asks whether an app still answers when the person acts on a window of it, and shows the
//! app as not answering when nothing comes back in time. The ping reaches the thread that draws, which
//! is free while the app's code is stuck: answered there, it said that all was well for as long as the
//! code hung. So it waits here until the app's thread does anything at all: it answers a ping of our own
//! ([`crate::busy::pong`], asked at once for each), sends a batch, or connects anew.
//!
//! - An app that is only slow, working through a long queue, turns between two pieces of work and answers.
//! - Until a window of the app has shown, it is answered at once: loading is not hanging, and the
//!   compositor knows that the app is opening. With no window open, until its code has loaded.
//! - With the app's JavaScript on the interface thread, at once too: that thread read the ping, so it
//!   turns.
//! - Once the app's thread has ended nothing answers, unless a new one connects.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use rune_window::platform::wayland::{WaylandPing, set_ping_hook};

/// The pings that wait for the app's code.
static WAITING: Mutex<Vec<WaylandPing>> = Mutex::new(Vec::new());
/// A window of the app has shown.
static HAS_SHOWN: AtomicBool = AtomicBool::new(false);
/// The app's code has loaded.
static HAS_LOADED: AtomicBool = AtomicBool::new(false);

fn waiting() -> std::sync::MutexGuard<'static, Vec<WaylandPing>> {
    WAITING.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// At the app's start, before its loop runs.
pub(crate) fn start() {
    set_ping_hook(Some(asked));
}

/// The compositor asks (the renderer's hook, on the thread that draws).
fn asked(ping: WaylandPing) {
    if crate::rows::js_here() || is_opening() {
        ping.answer();
        return;
    }
    // Before our own ping goes out: its answer is one to this.
    waiting().push(ping);
    crate::busy::expect_answer();
    crate::busy::ask();
}

/// Whether the framework still answers for the app, as nothing of it has shown.
fn is_opening() -> bool {
    !HAS_SHOWN.load(Ordering::Acquire) && (!HAS_LOADED.load(Ordering::Acquire) || crate::windows::is_any_open())
}

/// The app's code ran just now (on its thread).
pub(crate) fn code_turned() {
    let pings = std::mem::take(&mut *waiting());
    for ping in pings {
        ping.answer();
    }
}

/// A window of the app shows from its next frame on.
pub(crate) fn window_shown() {
    HAS_SHOWN.store(true, Ordering::Release);
}

/// The app's code has loaded to its end.
pub(crate) fn code_loaded() {
    HAS_LOADED.store(true, Ordering::Release);
}
