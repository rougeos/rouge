//! The window's busy state (docs/threads.md, "Busy state"): when the app has not answered for a
//! set time (`KIT_BUSY_MS`, default 1000 ms), the window shows its last frame dimmed with a
//! loader over it and takes no input until the app answers. Never empty slots, and never stale
//! content presented as live.
//!
//! Two ways the app can fail to answer, one per threading model:
//!
//! - **JavaScript on the interface thread** (the default): a script that runs long holds the
//!   thread that draws, so nothing in this process can draw the loader; the window keeps its
//!   last frame on screen (the compositor holds its buffer) and input waits in the queue. The
//!   watchdog here only notices and reports it (the log, and the inspect request `busy`, which is
//!   answered off the interface thread). Drawing the loader over the held frame is the
//!   compositor's part on our OS, and the system's on macOS (docs/threads.md).
//! - **JavaScript in a worker**: the interface thread is free, so it draws the busy state itself.
//!   A list that waited for rows past the limit stops waiting, and the whole window is drawn with
//!   a dimmed layer and a loader over it, which takes every pointer event, until the app's next
//!   batch is applied.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use crate::now_ms;

/// When JavaScript on the interface thread started its current run (wall clock, ms), or 0.
static JS_SINCE: AtomicU64 = AtomicU64::new(0);
/// The window is drawn busy (worker model).
static SHOWN: AtomicBool = AtomicBool::new(false);

struct Log {
    /// Since when the app has not answered, if it has not.
    since: Option<f64>,
    /// Each period past the limit: when it started and how long it lasted.
    stalls: Vec<Value>,
}

static LOG: Mutex<Log> = Mutex::new(Log { since: None, stalls: Vec::new() });

pub fn limit() -> Duration {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    Duration::from_millis(*MS.get_or_init(|| std::env::var("KIT_BUSY_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(1000)))
}

/// JavaScript starts running on the interface thread (node-host's interface-thread model).
pub fn js_enter() {
    JS_SINCE.store(now_ms() as u64, Ordering::Release);
}

/// JavaScript returned on the interface thread.
pub fn js_leave() {
    JS_SINCE.store(0, Ordering::Release);
    end();
}

fn begin(at: f64, why: &str) {
    let mut l = LOG.lock().unwrap();
    if l.since.is_none() {
        l.since = Some(at);
        eprintln!("kit: the app has not answered for {} ms ({why}); the window is busy", (now_ms() - at).round());
    }
}

fn end() {
    let mut l = LOG.lock().unwrap();
    if let Some(at) = l.since.take() {
        let ms = now_ms() - at;
        eprintln!("kit: the app answered after {} ms", ms.round());
        l.stalls.push(json!({"at": at, "ms": ms}));
    }
}

/// Starts the watchdog thread (once): it notices a script that has run on the interface thread
/// for longer than the limit.
pub fn start_watchdog() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    let _ = std::thread::Builder::new().name("kit-busy".into()).spawn(|| {
        let limit = limit().as_secs_f64() * 1000.0;
        loop {
            std::thread::sleep(Duration::from_millis(20));
            let since = JS_SINCE.load(Ordering::Acquire);
            if since != 0 && now_ms() - since as f64 >= limit {
                begin(since as f64, "a script is running on the interface thread");
            }
        }
    });
}

/// Worker model: a list waited for rows past the limit. The window is drawn busy from the next
/// frame until the app's next batch is applied.
pub fn rows_unanswered(asked_at: f64) {
    begin(asked_at, "a list is waiting for its rows");
    if !SHOWN.swap(true, Ordering::AcqRel)
        && let Some(h) = crate::HANDLE.get()
    {
        h.update_if(|_, _| true);
    }
}

/// A batch from the app was applied: it is answering again. Returns whether the window was
/// drawn busy (it must be drawn again).
pub fn answered() -> bool {
    let was = SHOWN.swap(false, Ordering::AcqRel);
    if was {
        end();
    }
    was
}

/// Whether the window is drawn busy.
pub fn shown() -> bool {
    SHOWN.load(Ordering::Acquire)
}

/// The busy layer: the window's content dimmed, a loader in the middle, every pointer event
/// taken.
pub fn layer(dark: bool) -> rune::El {
    use rune::{LoopSpec, Spring, Transition, col, el};
    let dim = if dark { rune::Color::srgba_u8(0, 0, 0, 90) } else { rune::Color::srgba_u8(255, 255, 255, 140) };
    let ring = if dark { rune::Color::srgba_u8(255, 255, 255, 220) } else { rune::Color::srgba_u8(0, 0, 0, 150) };
    col()
        .key("kit-busy")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(dim)
        .items_center()
        .justify_center()
        .motion(Spring::NONE)
        .transition(Transition::none())
        .on_press(|_: &mut crate::view::Host, _: &mut rune::Tx| {})
        .child(el().w(28.0).h(28.0).radius(14.0).border_sides([3.0, 3.0, 0.0, 0.0], ring).looping(LoopSpec::rotation(1.0)))
}

/// The inspect request `busy`, answered off the interface thread: whether the app is answering,
/// since when it has not, and each period past the limit.
pub fn report() -> Value {
    let l = LOG.lock().unwrap();
    let js = JS_SINCE.load(Ordering::Acquire);
    json!({
        "busy": l.since.is_some(),
        "since": l.since,
        "js_running_ms": (js != 0).then(|| now_ms() - js as f64),
        "shown": shown(),
        "limit_ms": limit().as_millis() as u64,
        "stalls": l.stalls,
    })
}
