//! The app's line in the login service's list (Linux; docs/app-structure.md, "Work under way";
//! T858). The desktop reads that list before a sign-out, a restart or a shutdown, and asks the
//! person first when an app has a line.
//!
//! A line is there while the app has work under way (unfinished.rs): the app's id and its summary,
//! of the kind `shutdown` and the mode `block-weak`, which holds nothing up by itself. It lasts as
//! long as its descriptor is open, so it goes with the process, a crash included.
//!
//! - It is asked for on a thread of its own, there only while there is work: the login service may
//!   be slow, and the app draws meanwhile.
//! - A new text takes its line before the old one goes, so that there is one throughout. One line a
//!   second at most ([`AT_MOST_EVERY`]): of the texts in between, the last.
//! - When the service gives none, the log says so once and the app goes on, with the line it had, if
//!   any. The next text asks again.
//! - A sandboxed app has none: what it may ask is not decided (T341).

use std::os::fd::OwnedFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const AT_MOST_EVERY: Duration = Duration::from_secs(1);

struct Line {
    /// What it should say. None without work.
    text: Option<String>,
    /// The thread that keeps it is there.
    is_kept: bool,
}

static LINE: Mutex<Line> = Mutex::new(Line { text: None, is_kept: false });
static CHANGED: Condvar = Condvar::new();
/// The log has said that the service gives no line.
static HAS_SAID: AtomicBool = AtomicBool::new(false);

fn line() -> MutexGuard<'static, Line> {
    LINE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the app is doing now, or nothing any more.
pub(crate) fn set(text: Option<&str>) {
    let mut line = line();
    line.text = text.map(String::from);
    if line.is_kept {
        CHANGED.notify_one();
    } else if line.text.is_some() && !crate::bus::is_sandboxed() {
        line.is_kept = std::thread::Builder::new().name("kit-work-line".into()).spawn(keep).is_ok();
    }
}

/// The last text asked for, and the line it got, or an earlier one's.
struct Asked {
    text: String,
    at: Instant,
    line: Option<OwnedFd>,
}

fn keep() {
    let mut asked: Option<Asked> = None;
    let mut now = line();
    loop {
        // No work any more: the line goes as `asked` does.
        let Some(text) = now.text.clone() else {
            now.is_kept = false;
            return;
        };
        if let Some(a) = &asked {
            if a.text == text {
                now = CHANGED.wait(now).unwrap_or_else(PoisonError::into_inner);
                continue;
            }
            let early = AT_MOST_EVERY.saturating_sub(a.at.elapsed());
            if !early.is_zero() {
                now = CHANGED.wait_timeout(now, early).unwrap_or_else(PoisonError::into_inner).0;
                continue;
            }
        }
        drop(now);
        let at = Instant::now();
        let before = asked.take().and_then(|a| a.line);
        let line = match crate::bus::work_line(&text) {
            Ok(new) => Some(new),
            Err(why) => {
                if !HAS_SAID.swap(true, Ordering::Relaxed) {
                    eprintln!("kit: the login service lists no work under way for this app ({why}): the person is not asked before the session ends");
                }
                before
            }
        };
        asked = Some(Asked { text, at, line });
        now = self::line();
    }
}
