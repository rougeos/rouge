//! The output: one line of JSON a message, written whole and flushed. And of the input the line
//! that says which of the sources served on demand are watched.
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

static IS_CLOSED: AtomicBool = AtomicBool::new(false);
static ENDS_WITH_READER: AtomicBool = AtomicBool::new(true);

/// From now on a failed write says that nobody reads any more, and does not end the helper: its
/// input does.
pub fn outlive_reader() {
    ENDS_WITH_READER.store(false, Ordering::Relaxed);
}

/// Nobody reads any more, and the helper still has something to finish: nothing is written from
/// now on.
pub fn close() {
    IS_CLOSED.store(true, Ordering::Relaxed);
}

/// Writes `value` as one line. A failed write means the app is gone: the helper ends, unless it is
/// to finish something first (`outlive_reader`).
pub fn send(value: &serde_json::Value) {
    if IS_CLOSED.load(Ordering::Relaxed) {
        return;
    }
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{value}").and_then(|()| out.flush()).is_err() {
        if ENDS_WITH_READER.load(Ordering::Relaxed) {
            std::process::exit(0);
        }
        close();
    }
}

/// Whether the app watches `source`, if the line says which sources it watches.
pub fn is_watched(line: &[u8], source: &str) -> Option<bool> {
    let line: serde_json::Value = serde_json::from_slice(line).ok()?;
    Some(line.get("watch")?.as_array()?.iter().any(|name| name == source))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_watched() {
        let of_artwork = |line: &str| is_watched(line.as_bytes(), "player.artwork");
        assert_eq!(of_artwork(r#"{"watch":["player.artwork"]}"#), Some(true));
        assert_eq!(of_artwork(r#"{"watch":["apps.pictured"]}"#), Some(false));
        assert_eq!(of_artwork(r#"{"watch":[]}"#), Some(false));
        assert_eq!(of_artwork(r#"{"write":"player.current","id":1}"#), None);
        assert_eq!(of_artwork("x"), None);
    }
}
