//! When, within a refresh, a pass draws (T1390). Pure: instants are inputs, so that the unit cases below
//! drive it. The screen (udev.rs) and the one without a screen (backend.rs) ask it at each pass.
//!
//! At a refresh the last picture is on the screen, and the clients are told that they may draw the next one
//! (`Comp::before_frame`). A pass that drew at that moment would have nothing of what they draw in answer:
//! it waited for the next pass, and came to the screen a whole refresh later. So a pass draws as late as its
//! own work allows, and what the clients answer by then is in it.
//!
//! - **How late**: before the next refresh by the longest pass of the last `REMEMBERED` seconds, the card's
//!   work included, and by a margin; rounded up to an eighth of the refresh, so that what a client can tell
//!   of the time from what came too late for a pass is nearly nothing of what the passes cost.
//! - **At once instead**, as all passes were: at rest (no refresh lately, so nobody is about to answer one),
//!   with no clock of the screen's, before a few passes are measured, and where they take so long that a
//!   client had too little time to answer in.
//! - **What is asked for after that instant** in a refresh that has had no pass is drawn at once, as before:
//!   a client that is slower than the wait misses no more than it did.
//! - **Too late once** (`shown`): the picture of a pass that had waited came a refresh after the one it was
//!   for. Every pass draws at once for a while then, `EARLY_FIRST` the first time and twice as long each
//!   time up to `EARLY_MAX`, and the margin is `MARGIN_STEP` larger until `FORGIVEN` without another.

use std::time::{Duration, Instant};

/// How many seconds the longest pass is remembered.
const REMEMBERED: usize = 10;
/// What is left between a pass's end, as measured, and the refresh: what the kernel needs to take the
/// picture, and what a pass may take longer than any before it.
const MARGIN: Duration = Duration::from_millis(2);
const MARGIN_STEP: Duration = Duration::from_millis(1);
/// Passes measured before the first that waits.
const MEASURED_FIRST: u32 = 8;
/// A pass waits by whole parts of a refresh, this many to one.
const PARTS: u32 = 8;
const EARLY_FIRST: Duration = Duration::from_secs(1);
const EARLY_MAX: Duration = Duration::from_secs(60);
/// So long without a picture too late, and the next one's `early` is the first one's again.
const FORGIVEN: Duration = Duration::from_secs(300);
/// With no picture shown for this many refreshes, the screen is at rest.
const REST: u32 = 3;

/// What a pass does at the moment it is asked for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Turn {
    /// The clients are told that they may draw: once in a refresh.
    pub tell: bool,
    /// None: the pass draws now. Else it is asked for again then.
    pub wait_until: Option<Instant>,
}

#[derive(Debug)]
pub struct Pace {
    /// The last refresh, by the screen's own clock.
    refresh: Option<Instant>,
    /// The refresh at which the clients were last told, where passes wait.
    told: Option<Instant>,
    /// The longest pass of each of the last seconds in which one was drawn: the second, counted from
    /// `start`, and how long.
    longest: [(u64, Duration); REMEMBERED],
    start: Instant,
    measured: u32,
    margin: Duration,
    /// The refresh in which a pass was put off and has not drawn since.
    put_off: Option<Instant>,
    /// The clients' callbacks of the frame in flight are sent as it is shown.
    owes: bool,
    /// The refresh that the picture in flight is for, where its pass had waited.
    aimed: Option<Instant>,
    early_until: Option<Instant>,
    early: Duration,
    /// For the frame log: pictures shown whose pass had waited, and those of them that came too late.
    pub waited: u64,
    pub late: u64,
}

impl Pace {
    pub fn new(start: Instant) -> Pace {
        Pace {
            refresh: None,
            told: None,
            longest: [(0, Duration::ZERO); REMEMBERED],
            start,
            measured: 0,
            margin: MARGIN,
            put_off: None,
            owes: false,
            aimed: None,
            early_until: None,
            early: EARLY_FIRST,
            waited: 0,
            late: 0,
        }
    }

    fn second(&self, now: Instant) -> u64 {
        now.saturating_duration_since(self.start).as_secs()
    }

    /// The longest pass remembered.
    fn worst(&self, now: Instant) -> Duration {
        let second = self.second(now);
        self.longest.iter().filter(|(at, _)| at + REMEMBERED as u64 > second).map(|(_, took)| *took).max().unwrap_or_default()
    }

    /// The refresh that began the one `now` is in, and the next. None at rest, or with no clock.
    fn around(&self, now: Instant, frame: Duration) -> Option<(Instant, Instant)> {
        let last = self.refresh?;
        let gone = now.saturating_duration_since(last).as_nanos() / frame.as_nanos().max(1);
        let gone = u32::try_from(gone).ok().filter(|gone| *gone < REST)?;
        Some((last + frame * gone, last + frame * (gone + 1)))
    }

    /// How long after a refresh a pass draws. None: passes draw at once.
    fn wait(&self, now: Instant, frame: Duration) -> Option<Duration> {
        if self.measured < MEASURED_FIRST || self.early_until.is_some_and(|t| now < t) {
            return None;
        }
        let part = frame / PARTS;
        let parts = (self.worst(now) + self.margin).as_nanos().div_ceil(part.as_nanos().max(1));
        PARTS.checked_sub(u32::try_from(parts).ok()?).filter(|left| *left > 0).map(|left| part * left)
    }

    /// For the frame log: the longest pass remembered, and how long after a refresh a pass draws by it
    /// (None: at once).
    pub fn report(&self, now: Instant, frame: Duration) -> (Duration, Option<Duration>) {
        (self.worst(now), self.wait(now, frame))
    }

    /// Whether the clients are told in the refresh that began at `began`: once in each.
    fn tell(&mut self, began: Instant) -> bool {
        self.told.replace(began) != Some(began)
    }

    /// A pass is asked for.
    pub fn turn(&mut self, now: Instant, frame: Duration) -> Turn {
        self.aimed = None;
        let (Some(wait), Some((began, next))) = (self.wait(now, frame), self.around(now, frame)) else {
            self.told = None;
            return Turn { tell: true, wait_until: None };
        };
        if now < began + wait {
            // Not told here: what a client has just committed is not drawn yet, and a client told
            // now would draw over it. The refresh tells (`tells`), or the pass when it draws.
            self.put_off = Some(began);
            return Turn { tell: false, wait_until: Some(began + wait) };
        }
        if self.put_off.take() == Some(began) {
            self.aimed = Some(next);
        }
        Turn { tell: self.tell(began), wait_until: None }
    }

    /// A picture was shown: whether the clients are told now that they may draw. Where passes wait they
    /// are, at each refresh. Else the pass tells them as it draws, at once where there is something to
    /// draw (`is_dirty`); with nothing, what was left to the frame just shown is told here.
    pub fn tells(&mut self, now: Instant, frame: Duration, is_dirty: bool) -> bool {
        let owed = std::mem::take(&mut self.owes);
        match (self.wait(now, frame), self.around(now, frame)) {
            (Some(_), Some((began, _))) => self.tell(began) || owed,
            _ => owed && !is_dirty,
        }
    }

    /// Callbacks asked for while a pass waited are still owed after it: whether the frame it queued
    /// sends them as it is shown (`tells`), so that nothing else has to.
    pub fn flip_tells(&mut self) -> bool {
        self.owes = self.aimed.is_some();
        self.owes
    }

    /// The pass found nothing to draw: no picture is in flight.
    pub fn drew_nothing(&mut self) {
        self.aimed = None;
    }

    /// A pass that drew took so long, the card's work included.
    pub fn took(&mut self, now: Instant, took: Duration) {
        let second = self.second(now);
        let slot = &mut self.longest[(second % REMEMBERED as u64) as usize];
        *slot = if slot.0 == second { (second, slot.1.max(took)) } else { (second, took) };
        self.measured = self.measured.saturating_add(1);
    }

    /// A picture came to the screen at `at`, by the screen's own clock (`by_clock`) or not. Whether it was
    /// too late for having waited.
    pub fn shown(&mut self, at: Instant, by_clock: bool, frame: Duration) -> bool {
        self.refresh = by_clock.then_some(at);
        let Some(aimed) = self.aimed.take() else { return false };
        self.waited += 1;
        if at <= aimed + frame / 2 {
            return false;
        }
        self.late += 1;
        if self.early_until.is_some_and(|t| at.saturating_duration_since(t) > FORGIVEN) {
            (self.early, self.margin) = (EARLY_FIRST, MARGIN);
        }
        self.early_until = Some(at + self.early);
        self.early = (self.early * 2).min(EARLY_MAX);
        self.margin += MARGIN_STEP;
        true
    }

    /// The screen is another one, or was away: nothing of before holds.
    pub fn forget(&mut self) {
        *self = Pace { waited: self.waited, late: self.late, ..Pace::new(self.start) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_micros(16_000);

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// A pace whose passes took `took` so far, and the refresh that has just been.
    fn after(took: Duration) -> (Pace, Instant) {
        let start = Instant::now();
        let mut p = Pace::new(start);
        for _ in 0..MEASURED_FIRST {
            p.took(start, took);
        }
        p.shown(start, true, FRAME);
        (p, start)
    }

    #[test]
    fn a_pass_draws_as_late_as_it_may() {
        // 3 ms and the margin of 2: three parts of eight, 6 ms before the next refresh.
        let (mut p, r) = after(ms(3));
        assert_eq!(p.turn(r, FRAME), Turn { tell: false, wait_until: Some(r + ms(10)) });
        assert_eq!(p.turn(r + ms(4), FRAME), Turn { tell: false, wait_until: Some(r + ms(10)) });
        // No picture was shown at this refresh to tell them: the pass does, as it draws.
        assert_eq!(p.turn(r + ms(10), FRAME), Turn { tell: true, wait_until: None });
        assert!(!p.shown(r + ms(16), true, FRAME));
        assert_eq!((p.waited, p.late), (1, 0));
        // The next refresh tells the clients again.
        assert!(p.tells(r + ms(16), FRAME, true));
        assert_eq!(p.turn(r + ms(16), FRAME), Turn { tell: false, wait_until: Some(r + ms(26)) });
    }

    #[test]
    fn what_is_asked_for_after_the_instant_is_drawn_at_once_and_not_counted() {
        let (mut p, r) = after(ms(3));
        assert_eq!(p.turn(r + ms(14), FRAME), Turn { tell: true, wait_until: None });
        assert!(!p.shown(r + ms(32), true, FRAME));
        assert_eq!((p.waited, p.late), (0, 0));
    }

    #[test]
    fn the_clients_are_told_at_each_refresh_and_once() {
        let (mut p, r) = after(ms(3));
        // Nothing to draw as the picture is shown: told then, and not again by the pass.
        assert!(p.tells(r, FRAME, false));
        assert!(!p.tells(r, FRAME, false));
        assert_eq!(p.turn(r + ms(4), FRAME), Turn { tell: false, wait_until: Some(r + ms(10)) });
        assert_eq!(p.turn(r + ms(10), FRAME).wait_until, None);
        assert!(p.flip_tells());
        // Too late, so passes draw at once: what the frame owes is still told.
        assert!(p.shown(r + ms(32), true, FRAME));
        assert!(p.tells(r + ms(32), FRAME, false));
        assert!(!p.tells(r + ms(32), FRAME, false));
    }

    #[test]
    fn at_once_at_rest_with_no_clock_and_unmeasured() {
        let (mut p, r) = after(ms(3));
        let at_once = Turn { tell: true, wait_until: None };
        assert_eq!(p.turn(r + FRAME * REST, FRAME), at_once);
        p.shown(r + ms(80), false, FRAME);
        assert_eq!(p.turn(r + ms(80), FRAME), at_once);
        let mut new = Pace::new(r);
        new.shown(r, true, FRAME);
        new.took(r, ms(1));
        assert_eq!(new.turn(r, FRAME), at_once);
    }

    #[test]
    fn at_once_where_passes_are_long() {
        let (mut p, r) = after(ms(13));
        assert_eq!(p.turn(r, FRAME), Turn { tell: true, wait_until: None });
        // A picture late without having waited is not held against the wait.
        assert!(!p.shown(r + ms(32), true, FRAME));
        // The long pass is forgotten after a while; short ones since count.
        let later = r + Duration::from_secs(REMEMBERED as u64);
        p.took(later, ms(3));
        p.shown(later, true, FRAME);
        assert_eq!(p.turn(later, FRAME).wait_until, Some(later + ms(10)));
    }

    #[test]
    fn too_late_once_and_passes_draw_at_once_for_longer_each_time() {
        let (mut p, r) = after(ms(3));
        let waited = |p: &mut Pace, at: Instant| {
            assert_eq!(p.turn(at, FRAME).wait_until, Some(at + ms(10)));
            assert_eq!(p.turn(at + ms(10), FRAME).wait_until, None);
        };
        waited(&mut p, r);
        assert!(p.shown(r + ms(32), true, FRAME));
        assert_eq!(p.turn(r + ms(32), FRAME), Turn { tell: true, wait_until: None });
        // A second in a row had not waited, and counts for nothing.
        assert!(!p.shown(r + ms(64), true, FRAME));
        let again = r + ms(32) + EARLY_FIRST;
        p.shown(again, true, FRAME);
        // The margin has grown by a millisecond: 6 of 16 still hold it.
        waited(&mut p, again);
        assert!(p.shown(again + ms(32), true, FRAME));
        let (still, over) = (again + ms(32) + EARLY_FIRST, again + ms(32) + EARLY_FIRST * 2);
        p.shown(still, true, FRAME);
        assert_eq!(p.turn(still, FRAME).wait_until, None);
        p.shown(over, true, FRAME);
        // 3 and a margin of 4 now: a part more.
        assert_eq!(p.turn(over, FRAME).wait_until, Some(over + ms(8)));
    }
}
