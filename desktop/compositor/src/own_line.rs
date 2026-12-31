//! What the compositor's two lines of their own say alike: the line of the program that draws the locked
//! screen (lock_program.rs) and the line of personal setup's (personal_setup.rs). Both are told the screens,
//! the main one first, and how a level stands just after a key for it (T2219, T2964).

use std::{
    io::Write,
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};

use crate::{
    feed::{self, Level, SystemKey},
    screens::ScreenId,
    state::Comp,
};

/// How long after a key for a level it is told how that level stands, and how often: as it was, no longer
/// muted, as it is, and once more.
pub const LEVEL_LIFE: Duration = Duration::from_secs(1);
pub const LEVELS: u8 = 4;

/// The last key for a level: which, when, and how many lines it still gives.
pub type KeyLevel = Option<(Level, Instant, u8)>;

/// A system key was pressed or repeated. One that is for no level leaves what was.
pub fn key_pressed(last: &mut KeyLevel, key: SystemKey) {
    if let Some(level) = key.level() {
        *last = Some((level, Instant::now(), LEVELS));
    }
}

/// Whether a line on that level comes from a key, which gives so many.
pub fn takes(last: &mut KeyLevel, of: Level) -> bool {
    match last {
        Some((level, at, left)) if *level == of && *left > 0 && at.elapsed() < LEVEL_LIFE => {
            *left -= 1;
            true
        }
        _ => false,
    }
}

/// A line, whole and at once: false where the other end does not take it.
pub fn write(stream: &UnixStream, line: &serde_json::Value) -> bool {
    let text = format!("{line}\n");
    matches!(feed::Sender(stream).write(text.as_bytes()), Ok(n) if n == text.len())
}

impl Comp {
    /// The names of the screens, `first` first.
    pub fn screens_told(&self, first: ScreenId) -> Vec<String> {
        let others = self.screens.ids().filter(|s| *s != first);
        std::iter::once(first).chain(others).map(|s| self.screens[s].output.name()).collect()
    }
}
