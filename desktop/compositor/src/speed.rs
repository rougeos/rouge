//! When the thread that draws asks for a core's whole speed (T1591). Pure: instants are inputs, so that
//! the unit cases below drive it. `after_frame` (render.rs) feeds it each picture drawn, of any screen:
//! one thread draws them all.
//!
//! The whole speed is asked for while pictures follow each other, and given back at rest, where half of it
//! is held as from the start (T1513).
//!
//! - **Asked for** at a picture drawn within `HOLD` of the one before: a picture alone (a text cursor that
//!   blinks, a clock) asks for nothing. The first picture of a movement is drawn without it.
//! - **Given back** when no picture was drawn for `HOLD`. One timer, set as it is asked for and put off
//!   when it fires early, so that no call and no timer is made between the pictures of one movement, and
//!   none is left at rest.
//! - **A kernel that refused** at the start is not asked again.

use std::time::{Duration, Instant};

/// How long after a picture the next one still follows it. A choice, not a measurement: longer than the
/// time between two pictures of anything that plays (24 a second are 42 ms apart) or a key held down,
/// shorter than a text cursor's blink.
pub const HOLD: Duration = Duration::from_millis(300);

#[derive(Debug, Default)]
pub struct Speed {
    /// The kernel took the request made at the start.
    pub is_taken: bool,
    /// The whole speed is asked for, and the timer that gives it back is set.
    pub is_full: bool,
    /// The last picture drawn.
    last: Option<Instant>,
    /// For the control socket: requests made since the start (each way), and the timer's wake-ups.
    pub calls: u64,
    pub wakes: u64,
}

impl Speed {
    /// A picture was drawn at `now`: whether the whole speed is to be asked for.
    pub fn drew(&mut self, now: Instant) -> bool {
        let before = self.last.replace(now);
        if !self.is_taken || self.is_full || before.is_none_or(|t| now.saturating_duration_since(t) >= HOLD) {
            return false;
        }
        self.is_full = true;
        self.calls += 1;
        true
    }

    /// The timer fired: how much longer the speed is held, or None, to give it back now.
    pub fn due(&mut self, now: Instant) -> Option<Duration> {
        self.wakes += 1;
        let left = self.last.and_then(|t| (t + HOLD).checked_duration_since(now)).filter(|left| !left.is_zero());
        if left.is_none() {
            self.is_full = false;
            self.calls += 1;
        }
        left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn taken() -> (Speed, Instant) {
        (Speed { is_taken: true, ..Speed::default() }, Instant::now())
    }

    #[test]
    fn a_picture_alone_asks_for_nothing() {
        let (mut s, at) = taken();
        assert!(!s.drew(at));
        assert!(!s.drew(at + HOLD));
        assert!(!s.drew(at + HOLD * 3));
        assert_eq!(s.calls, 0);
    }

    #[test]
    fn asked_once_for_a_movement_and_given_back_after_its_last_picture() {
        let (mut s, at) = taken();
        assert!(!s.drew(at));
        assert!(s.drew(at + ms(16)));
        for n in 2..40 {
            assert!(!s.drew(at + ms(16 * n)));
        }
        // Early: put off to HOLD after the last picture (at 624 ms).
        assert_eq!(s.due(at + ms(316)), Some(ms(624 + 300 - 316)));
        assert!(s.is_full);
        assert_eq!(s.due(at + ms(924)), None);
        assert!(!s.is_full);
        assert_eq!((s.calls, s.wakes), (2, 2));
    }

    #[test]
    fn a_kernel_that_refused_is_not_asked_again() {
        let (mut s, at) = (Speed::default(), Instant::now());
        assert!(!s.drew(at));
        assert!(!s.drew(at + ms(16)));
        assert_eq!(s.calls, 0);
    }
}
