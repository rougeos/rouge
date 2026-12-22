//! The output: one line of JSON a message, written whole and flushed.
use std::io::Write;

/// Writes `value` as one line. A failed write means the app is gone: the helper ends.
pub fn send(value: &serde_json::Value) {
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{value}").and_then(|()| out.flush()).is_err() {
        std::process::exit(0);
    }
}
