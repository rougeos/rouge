//! What the driver says of its work, for whoever looks into a film that does not play. Silent
//! unless `VIDEO_TRANSLATOR_LOG` is set; then a line at a time on the standard error.
#![forbid(unsafe_code)]

use std::fmt::Arguments;
use std::io::Write;
use std::sync::OnceLock;

pub fn is_on() -> bool {
    static IS_ON: OnceLock<bool> = OnceLock::new();
    *IS_ON.get_or_init(|| std::env::var_os("VIDEO_TRANSLATOR_LOG").is_some())
}

pub fn say(line: Arguments<'_>) {
    if is_on() {
        // Not eprintln!, which panics when the player has closed its standard error.
        let _ = writeln!(std::io::stderr().lock(), "video-translator: {line}");
    }
}
