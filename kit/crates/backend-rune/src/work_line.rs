//! The app's line in the login service's list (Linux; docs/app-structure.md, "Work under way";
//! T858). The desktop reads that list before a sign-out, a restart or a shutdown, and asks the
//! person first when an app has a line.
//!
//! A line is there while the app has work under way (unfinished.rs): the app's id and its summary,
//! of the kind `shutdown` and the mode `block-weak`, which holds nothing up by itself. It lasts as
//! long as its descriptor is open, so it goes with the process, a crash included.
//!
//! - It is asked for only once the work has lasted 100 ms without a break ([`ASKS_AFTER`]), so that
//!   a save, which takes a few ms, never reaches the login service. The cost: work in its first
//!   100 ms is not on the list, and a sign-out chosen in that moment does not ask. (The 200 ms of
//!   closing.rs do not cover it: they are for handlers that have not settled.) A quit of the app is
//!   decided at once all the same (unfinished.rs).
//! - It is asked for on a thread of its own: the login service may be slow, and the app draws
//!   meanwhile. The thread stays [`STAYS_FOR`] after the work, so that a series of short pieces uses
//!   one; then it ends, and at rest there is none.
//! - The line goes as the work ends, on the app's own call. A line that comes for work that is over
//!   is let go as it comes.
//! - A new text takes its line before the old one goes, so that there is one throughout. One line a
//!   second at most for the texts of one stretch of work ([`AT_MOST_EVERY`]): of the texts in
//!   between, the last. The first line of a new stretch waits for [`ASKS_AFTER`] alone: the list has
//!   none of this app's by then, and the login service has no limit of its own.
//! - When the service gives none, the log says so once and the app goes on, with the line it had, if
//!   any. The next text asks again.
//! - A sandboxed app has none: what it may ask is not decided (T341).

use std::os::fd::OwnedFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const ASKS_AFTER: Duration = Duration::from_millis(100);
const AT_MOST_EVERY: Duration = Duration::from_secs(1);
/// Longer than the pauses between the saves of a person who is typing.
const STAYS_FOR: Duration = Duration::from_secs(5);

/// A stretch of work without a break.
struct Work {
    since: Instant,
    /// What the line should say.
    text: String,
}

struct Line {
    work: Option<Work>,
    /// When the last work ended.
    ended: Option<Instant>,
    /// The line in the list: this stretch's, or none.
    fd: Option<OwnedFd>,
    /// The thread that asks for it is there.
    is_kept: bool,
}

static LINE: Mutex<Line> = Mutex::new(Line { work: None, ended: None, fd: None, is_kept: false });
static CHANGED: Condvar = Condvar::new();
/// The log has said that the service gives no line.
static HAS_SAID: AtomicBool = AtomicBool::new(false);

fn line() -> MutexGuard<'static, Line> {
    LINE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the app is doing now, or nothing any more.
pub(crate) fn set(text: Option<&str>) {
    let mut line = line();
    match text {
        Some(text) => {
            let since = line.work.as_ref().map_or_else(Instant::now, |w| w.since);
            line.work = Some(Work { since, text: text.into() });
        }
        None => {
            if line.work.take().is_some() {
                line.ended = Some(Instant::now());
            }
            line.fd = None;
        }
    }
    if line.is_kept {
        CHANGED.notify_one();
    } else if line.work.is_some() && !crate::bus::is_sandboxed() {
        line.is_kept = std::thread::Builder::new().name("kit-work-line".into()).spawn(keep).is_ok();
        if line.is_kept {
            crate::trace_window("work-line-thread", "");
        }
    }
}

fn keep() {
    // The last request: when, and for which stretch of work and which text.
    let mut asked: Option<(Instant, Instant, String)> = None;
    let mut now = line();
    loop {
        let Some(work) = &now.work else {
            let left = now.ended.map_or(Duration::ZERO, |at| STAYS_FOR.saturating_sub(at.elapsed()));
            if left.is_zero() {
                // Under the lock: work that begins from here on starts another thread.
                now.is_kept = false;
                return;
            }
            now = CHANGED.wait_timeout(now, left).unwrap_or_else(PoisonError::into_inner).0;
            continue;
        };
        let since = work.since;
        if asked.as_ref().is_some_and(|(_, s, t)| *s == since && *t == work.text) {
            now = CHANGED.wait(now).unwrap_or_else(PoisonError::into_inner);
            continue;
        }
        let mut early = ASKS_AFTER.saturating_sub(since.elapsed());
        if let Some((at, ..)) = asked.as_ref().filter(|(_, s, _)| *s == since) {
            early = early.max(AT_MOST_EVERY.saturating_sub(at.elapsed()));
        }
        if !early.is_zero() {
            now = CHANGED.wait_timeout(now, early).unwrap_or_else(PoisonError::into_inner).0;
            continue;
        }
        let text = work.text.clone();
        drop(now);
        let at = Instant::now();
        let new = crate::bus::work_line(&text);
        asked = Some((at, since, text));
        now = line();
        match new {
            // For work that is over, the line is dropped here.
            Ok(new) if now.work.as_ref().is_some_and(|w| w.since == since) => now.fd = Some(new),
            Ok(_) => {}
            Err(why) => {
                if !HAS_SAID.swap(true, Ordering::Relaxed) {
                    eprintln!("kit: the login service lists no work under way for this app ({why}): the person is not asked before the session ends");
                }
            }
        }
    }
}
