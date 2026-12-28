//! A compositor that hangs is ended and started anew (T2425, D173; README, "A desktop that
//! hangs"): the service manager watches our unit from `READY=1` on. It waits for a sign of life,
//! which only a loop that turns can give, and ends us with SIGABRT when none comes in time.
//!
//! - **How long it waits** (`times`) depends on whether somebody is there (away.rs). With somebody
//!   there it is at least four times the longest that the loop was ever measured to go without a turn.
//! - **A sign goes with a turn of the loop** that comes for another reason, once half of the time
//!   between two signs is over. The timer wakes only a desktop that stands still.
//! - The clock is one that stands still while the machine sleeps, as the service manager's does.

use std::time::{Duration, Instant};

use smithay::reexports::calloop::{
    RegistrationToken,
    timer::{TimeoutAction, Timer},
};

use crate::state::Comp;

/// How long the service manager waits for a sign of life, and the longest between two.
/// Its end takes every window along. So with nobody there, when nobody waits for it, there is room
/// for a machine that is slow to come out of a sleep: programs are held up around it.
const fn times(is_nobody: bool) -> (Duration, Duration) {
    if is_nobody { (Duration::from_secs(300), Duration::from_secs(60)) } else { (Duration::from_secs(30), Duration::from_secs(10)) }
}

#[derive(Default)]
pub struct Alive {
    /// When the last sign was given. None: we are not watched.
    said: Option<Instant>,
    is_nobody: bool,
    timer: Option<RegistrationToken>,
    /// Since the start: the signs, and those for which the timer woke us.
    signs: u64,
    woken: u64,
    /// The longest between two signs, for the check.
    pub test_every: Option<Duration>,
}

impl Alive {
    fn every(&self) -> Duration {
        self.test_every.unwrap_or(times(self.is_nobody).1)
    }

    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({"watched": self.said.is_some(), "nobody": self.is_nobody, "signs": self.signs, "woken": self.woken})
    }
}

impl Comp {
    /// `READY=1` was said: our unit is watched from now on.
    pub fn alive_start(&mut self) {
        self.alive_watch();
    }

    /// Whether nobody is there: the service manager waits longer then.
    pub fn alive_nobody(&mut self, is_nobody: bool) {
        if std::mem::replace(&mut self.alive.is_nobody, is_nobody) != is_nobody && self.alive.said.is_some() {
            self.alive_watch();
        }
    }

    /// The loop has turned.
    pub fn alive_turn(&mut self) {
        if self.alive.said.is_some_and(|said| said.elapsed() >= self.alive.every() / 2) {
            self.alive_say(&[("WATCHDOG", "1")]);
        }
    }

    fn alive_watch(&mut self) {
        let within = times(self.alive.is_nobody).0.as_micros().to_string();
        self.alive_say(&[("WATCHDOG", "1"), ("WATCHDOG_USEC", &within)]);
    }

    /// A sign of life, and the timer for the next one. (If the service manager takes no word just
    /// then, it is told as soon as it does: session.rs, `Manager`.)
    fn alive_say(&mut self, words: &[(&'static str, &str)]) {
        self.unit_says(words);
        self.alive.signs += 1;
        self.alive.said = Some(Instant::now());
        if let Some(timer) = self.alive.timer.take() {
            self.handle.remove(timer);
        }
        let timer = self.handle.insert_source(Timer::from_duration(self.alive.every()), |_, _, state| {
            state.alive.timer = None;
            state.alive.woken += 1;
            state.alive_say(&[("WATCHDOG", "1")]);
            TimeoutAction::Drop
        });
        match timer {
            Ok(timer) => self.alive.timer = Some(timer),
            // We would be ended for nothing.
            Err(e) => {
                tracing::error!("no timer for the signs of life ({e}): the unit is not watched");
                self.alive.said = None;
                self.unit_says(&[("WATCHDOG_USEC", "0")]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two signs may be lost, or a turn may take that long, before we are ended.
    #[test]
    fn three_signs_fit_in_the_time() {
        for is_nobody in [false, true] {
            let (within, every) = times(is_nobody);
            assert!(every * 3 <= within, "{is_nobody}: {within:?}, {every:?}");
        }
        // The longest turn that was measured, with the memory used up: 1.9 s (T2425).
        assert!(times(false).0 >= Duration::from_millis(1900) * 4);
        assert!(times(true).0 > times(false).0);
    }
}
