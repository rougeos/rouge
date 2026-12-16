//! Runs the Embedded Framework's message loop from our UI thread (`external_message_pump`).
//! The framework asks for work after a delay (`on_schedule_message_pump_work`, from any
//! thread); we run one `do_message_loop_work` on the UI thread when it is due, plus a slow beat
//! (every 33 ms), as the framework's documentation advises.
//!
//! macOS: the work is queued on the main dispatch queue with that delay, so it runs from the
//! main run loop and never inside the window toolkit's event handler (mac.rs). Elsewhere a
//! timer thread waits for the earliest deadline and posts the work (`EngineConfig::post_ui`).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use kit_core::surface::PostUi;

static RUNNING: AtomicBool = AtomicBool::new(false);
static RUNS: AtomicU64 = AtomicU64::new(0);
const BEAT: Duration = Duration::from_millis(33);

fn work() {
    if !RUNNING.load(Ordering::Acquire) {
        return;
    }
    let n = RUNS.fetch_add(1, Ordering::Relaxed);
    if n.is_power_of_two() {
        crate::debug(|| format!("pump run {n}"));
    }
    cef::do_message_loop_work();
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;

    /// An immediate call is queued, so a burst of requests queues one.
    static QUEUED: AtomicBool = AtomicBool::new(false);

    pub fn schedule(delay_ms: i64) {
        if delay_ms <= 0 {
            if !QUEUED.swap(true, Ordering::AcqRel) {
                crate::mac::main_async(|| {
                    QUEUED.store(false, Ordering::Release);
                    work()
                });
            }
        } else {
            crate::mac::main_after(delay_ms as u64, work);
        }
    }

    fn beat() {
        if RUNNING.load(Ordering::Acquire) {
            work();
            crate::mac::main_after(BEAT.as_millis() as u64, beat);
        }
    }

    pub fn start(_post: PostUi) {
        crate::mac::main_after(BEAT.as_millis() as u64, beat);
    }

    pub fn wake() {}
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::*;
    use std::sync::{Condvar, Mutex};
    use std::time::Instant;

    struct Pump {
        next: Option<Instant>,
        post: Option<PostUi>,
    }

    static PUMP: Mutex<Pump> = Mutex::new(Pump { next: None, post: None });
    static WAKE: Condvar = Condvar::new();
    /// A call is posted and has not run yet.
    static POSTED: AtomicBool = AtomicBool::new(false);

    pub fn schedule(delay_ms: i64) {
        let at = Instant::now() + Duration::from_millis(delay_ms.max(0) as u64);
        let mut p = PUMP.lock().unwrap();
        if p.next.is_none_or(|n| at < n) {
            p.next = Some(at);
            WAKE.notify_all();
        }
    }

    pub fn start(post: PostUi) {
        PUMP.lock().unwrap().post = Some(post);
        std::thread::Builder::new()
            .name("kit-web-pump".into())
            .spawn(|| {
                let mut beat = Instant::now() + BEAT;
                let mut p = PUMP.lock().unwrap();
                while RUNNING.load(Ordering::Acquire) {
                    let now = Instant::now();
                    let due = p.next.map_or(beat, |n| n.min(beat));
                    if due > now {
                        p = WAKE.wait_timeout(p, due - now).unwrap().0;
                        continue;
                    }
                    p.next = None;
                    beat = now + BEAT;
                    if !POSTED.swap(true, Ordering::AcqRel)
                        && let Some(post) = p.post.clone()
                    {
                        drop(p);
                        post(Box::new(|| {
                            POSTED.store(false, Ordering::Release);
                            work()
                        }));
                        p = PUMP.lock().unwrap();
                    }
                }
            })
            .expect("pump thread");
    }

    pub fn wake() {
        WAKE.notify_all();
    }
}

pub fn schedule(delay_ms: i64) {
    imp::schedule(delay_ms)
}

pub fn start(post: PostUi) {
    RUNNING.store(true, Ordering::Release);
    imp::start(post)
}

pub fn stop() {
    RUNNING.store(false, Ordering::Release);
    imp::wake();
}
