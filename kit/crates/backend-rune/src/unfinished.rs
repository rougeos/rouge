//! What the app is doing that a quit would cut short, and the question before the quit
//! (docs/app-structure.md, "Work under way"; T858).
//!
//! The app says that it has work under way, and in one line what (`setUnfinishedWork`). From then on
//! a quit the person asks for does not end it: it is told (`quitrequest`), goes on, and ends when it
//! says so itself (`quit()`). No answer is waited for. With no work a quit never waits for the app's
//! code, so an app that hangs with nothing to lose ends at once.
//!
//! Not asked: the app's own `quit()`, and a signal (the session's end, an update, memory), which ends
//! the app at once as always (closing.rs).

use std::sync::Mutex;
use std::time::{Duration, Instant};

use kit_core::protocol::Event;
use rune::{QuitResponse, Tx};

use crate::host::Host;

/// How long the app may take to reach the question. A quit asked again after that ends an app that
/// has not: it is stuck, and could never answer.
const TAKES_UP_WITHIN: Duration = Duration::from_secs(2);

/// The last question put to the app: when, and the count of what it had been sent by then.
struct Asked {
    at: Instant,
    count: u64,
}

struct Work {
    summary: Option<String>,
    asked: Option<Asked>,
}

static WORK: Mutex<Work> = Mutex::new(Work { summary: None, asked: None });

/// The app's word: what it is doing, or nothing any more. A new JavaScript thread has none, nor has
/// one that has ended.
pub(crate) fn set(summary: Option<String>) {
    #[cfg(target_os = "linux")]
    crate::work_line::set(summary.as_deref());
    let mut w = WORK.lock().unwrap();
    if summary.is_none() {
        w.asked = None;
    }
    w.summary = summary;
}

/// The app has work under way, and is there to answer for it.
pub(crate) fn is_under_way() -> bool {
    !crate::busy::gone() && WORK.lock().unwrap().summary.is_some()
}

/// The renderer's hook for a quit the person asks for: the app's Quit command, a Mac's Quit, its
/// Dock and its log out (which the Mac then stops, and says so).
pub(crate) fn quit_requested(_: &mut Host, _: &mut Tx) -> QuitResponse {
    if !cfg!(target_os = "macos") && holds_quit() { QuitResponse::Defer } else { QuitResponse::Quit }
}

/// Whether the app stays for its work, told of the quit; asked again, it is told again, and shows
/// the question it has open.
pub(crate) fn holds_quit() -> bool {
    if !is_under_way() {
        return false;
    }
    if let Some(a) = &WORK.lock().unwrap().asked
        && !crate::busy::has_reached(a.count)
    {
        let is_stuck = a.at.elapsed() >= TAKES_UP_WITHIN;
        crate::trace_window("quit-asked-again", &format!(r#""ends":{is_stuck}"#));
        return !is_stuck;
    }
    crate::trace_window("quit-asked", "");
    // Not under the lock: with the app on this thread its handler runs inside this call, and may
    // say that the work is over.
    crate::emit(Event::QuitRequest);
    let count = crate::busy::sent_so_far();
    let mut w = WORK.lock().unwrap();
    if w.summary.is_some() {
        w.asked = Some(Asked { at: Instant::now(), count });
    }
    true
}
