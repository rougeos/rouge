//! What the app is doing that a quit would cut short, and the question before the quit
//! (docs/app-structure.md, "Work under way"; T858).
//!
//! The app says that it has work under way, and in one line what (`setUnfinishedWork`). From then on
//! a quit the person asks for does not end it: it is told (`quitrequest`), goes on, and ends when it
//! says so itself (`quit()`). No answer is waited for. With no work a quit never waits for the app's
//! code, so an app that hangs with nothing to lose ends at once.
//!
//! Work and a quit are put in order here, under one lock (T1055). Work that comes first holds the
//! quit. Once a quit is accepted no work starts any more: the app gets that as the answer to its
//! word ([`set`]), since `closing` may still be on its way to it.
//!
//! Not asked: the app's own `quit()`, and a signal (the session's end, an update, memory), which ends
//! the app at once as always (closing.rs).

use std::sync::Mutex;
use std::time::{Duration, Instant};

use kit_core::protocol::Event;
use rune::{QuitResponse, Tx};

use crate::host::{Host, Slot};
use crate::windows;

/// How long the app may take to reach the question. A quit asked again after that ends an app that
/// has not: it is stuck, and could never answer. The compositor calls an app stuck after as long
/// (its `PING_DELAY`).
const TAKES_UP_WITHIN: Duration = Duration::from_secs(3);

/// The last question put to the app: when, and the count of what it had been sent by then.
struct Asked {
    at: Instant,
    count: u64,
}

struct Work {
    summary: Option<String>,
    /// The `id` of the window it is in, when the app says that it is one's.
    window: Option<String>,
    asked: Option<Asked>,
    /// A quit the person asked for was accepted. Nothing takes it back.
    is_quitting: bool,
}

static WORK: Mutex<Work> = Mutex::new(Work { summary: None, window: None, asked: None, is_quitting: false });

/// The app's word: what it is doing, or nothing any more. A new JavaScript thread has none, nor has
/// one that has ended. Whether the app may start it: false once the app is ending, and then what was
/// set stays as it was.
pub(crate) fn set(summary: Option<String>, window: Option<String>) -> bool {
    let mut w = WORK.lock().unwrap();
    if summary.is_some() && (w.is_quitting || crate::closing::ending()) {
        crate::trace_window("work-refused", "");
        return false;
    }
    #[cfg(target_os = "linux")]
    crate::work_line::set(summary.as_deref());
    if summary.is_none() {
        w.asked = None;
    }
    (w.summary, w.window) = (summary, window);
    true
}

/// The app has work under way, and is there to answer for it.
pub(crate) fn is_under_way() -> bool {
    !crate::busy::gone() && WORK.lock().unwrap().summary.is_some()
}

/// Whether the close of this window waits for the app's answer: it has work under way, and has not said
/// that it is another window's, or this is the last one.
pub(crate) fn is_under_way_in(slot: Slot) -> bool {
    let window = WORK.lock().unwrap().window.clone();
    is_under_way() && (window.is_none_or(|id| windows::is_called(slot, &id)) || !windows::is_another_open(slot))
}

/// The renderer's hook for a quit the person asks for: the app's Quit command, a Mac's Quit, its
/// Dock and its log out (which the Mac then stops, and says so).
pub(crate) fn quit_requested(_: &mut Host, _: &mut Tx) -> QuitResponse {
    if holds_quit() { QuitResponse::Defer } else { QuitResponse::Quit }
}

/// Whether the app stays for its work, told of the quit; asked again, it is told again, and shows
/// the question it has open. If not, the quit is accepted, and noted before the lock goes.
pub(crate) fn holds_quit() -> bool {
    {
        let mut w = WORK.lock().unwrap();
        if w.summary.is_none() || crate::busy::gone() {
            w.is_quitting = true;
            return false;
        }
        if let Some(a) = &w.asked
            && !crate::busy::has_reached(a.count)
        {
            let is_stuck = a.at.elapsed() >= TAKES_UP_WITHIN;
            crate::trace_window("quit-asked-again", &format!(r#""ends":{is_stuck}"#));
            w.is_quitting = is_stuck;
            return !is_stuck;
        }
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
