//! T486 measurement probe, not for landing: reverted on the branch once the figures are taken
//! (kit/docs/proposals/app-lifetime.md says what it measured).
//!
//! With `KIT_T486_KEEP` set, the app keeps its process when its window closes (the renderer's
//! `keep_running`); with `KIT_T486_RELEASE` also set, the window's GPU device and renderer are
//! released on close (`release_gpu_when_closed`). `KIT_T486_FIFO` names a FIFO whose lines drive
//! the app: `open`, `show`, `hide`, `close`, `activate TOKEN`. Each frame drawn after a request is
//! said on standard error with the time since the request, and the first frame since launch with
//! the time since `KIT_LAUNCHED_AT`.

use std::io::BufRead;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Instant;

pub(crate) fn keep() -> bool {
    std::env::var_os("KIT_T486_KEEP").is_some()
}

pub(crate) fn release() -> bool {
    std::env::var_os("KIT_T486_RELEASE").is_some()
}

static ASKED: Mutex<Option<(String, Instant)>> = Mutex::new(None);
static FIRST: AtomicBool = AtomicBool::new(false);
static AFTER: AtomicU32 = AtomicU32::new(0);
static LAUNCH_FRAMES: AtomicU32 = AtomicU32::new(0);

fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0)
}

/// A frame was drawn.
pub(crate) fn drawn() {
    if !FIRST.swap(true, Ordering::Relaxed) {
        let launched = std::env::var("KIT_LAUNCHED_AT").ok().and_then(|v| v.parse::<f64>().ok());
        eprintln!("t486: first frame drawn at {:.1} ({} ms after launch)", now_ms(), launched.map(|l| format!("{:.1}", now_ms() - l)).unwrap_or("?".into()));
    }
    let n = LAUNCH_FRAMES.fetch_add(1, Ordering::Relaxed);
    if n < 8 {
        eprintln!("t486: launch frame {} drawn at {:.1}", n + 1, now_ms());
    }
    let asked = ASKED.lock().unwrap().clone();
    if let Some((what, at)) = asked {
        let n = AFTER.fetch_add(1, Ordering::Relaxed);
        if n < 3 {
            eprintln!("t486: frame {} after {what}: {:.2} ms", n + 1, at.elapsed().as_secs_f64() * 1000.0);
        }
    }
}

/// Starts the FIFO's reader.
pub(crate) fn start() {
    let Ok(path) = std::env::var("KIT_T486_FIFO") else { return };
    let _ = std::thread::Builder::new().name("t486-probe".into()).spawn(move || {
        loop {
            let Ok(f) = std::fs::File::open(&path) else { return };
            for line in std::io::BufReader::new(f).lines() {
                let Ok(line) = line else { break };
                let line = line.trim().to_string();
                let Some(h) = crate::HANDLE.get() else { continue };
                *ASKED.lock().unwrap() = Some((line.clone(), Instant::now()));
                AFTER.store(0, Ordering::Relaxed);
                eprintln!("t486: {line} asked at {:.1}", now_ms());
                match line.split_once(' ').map(|(a, b)| (a, Some(b))).unwrap_or((line.as_str(), None)) {
                    ("open", _) => h.app.open(),
                    ("show", _) => h.app.show(),
                    ("hide", _) => h.app.hide(),
                    ("close", _) => h.app.close(),
                    ("activate", Some(t)) => h.app.activate(t.to_string()),
                    // SAFETY: glibc's malloc_trim takes the bytes to keep at the top and returns
                    // whether memory was given back.
                    ("trim", _) => eprintln!("t486: trimmed {}", unsafe { libc::malloc_trim(0) }),
                    _ => eprintln!("t486: unknown request {line}"),
                }
            }
        }
    });
}
