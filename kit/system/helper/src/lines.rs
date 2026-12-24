//! The output: one line of JSON a message, written whole and flushed.
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

static IS_CLOSED: AtomicBool = AtomicBool::new(false);

/// Nobody reads any more, and the helper still has something to finish: nothing is written from
/// now on.
pub fn close() {
    IS_CLOSED.store(true, Ordering::Relaxed);
}

/// Writes `value` as one line. A failed write means the app is gone: the helper ends.
pub fn send(value: &serde_json::Value) {
    if IS_CLOSED.load(Ordering::Relaxed) {
        return;
    }
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{value}").and_then(|()| out.flush()).is_err() {
        std::process::exit(0);
    }
}
