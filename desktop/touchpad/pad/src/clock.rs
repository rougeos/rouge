//! When the fingers were where a frame says.
//!
//! A frame's time is when the computer got it. Over a radio frames come
//! unevenly and in bunches (two at almost one time, then a gap), and a speed
//! taken from such times jumps. A pad with a clock of its own
//! (`MSC_TIMESTAMP`, kernel documentation, input/event-codes) says when it
//! took each; for one without, the frames are spaced as they come on the
//! whole. This time is the one of the events.

/// A pad says nothing while its fingers are still: a frame that comes this long
/// after the last starts anew (our choice: longer than a radio holds frames
/// back in the ordinary way).
pub const STILL_US: u64 = 80_000;
/// A report's length before any is seen: 100 a second.
const REPORT_US: f64 = 10_000.0;
/// How far the times given may run ahead of the frames' arrival, and fall
/// behind it (our choice).
const AHEAD_US: u64 = 50_000;
const BEHIND_US: u64 = 200_000;
/// Without the pad's own clock, each frame's time is drawn this much of the
/// way to its arrival, and the length of a report is averaged over this many.
const DRAWN: f64 = 0.1;
const AVERAGED: u32 = 16;

#[derive(Clone, Debug)]
pub struct Clock {
    has_own: bool,
    /// The last frame's arrival, its own time, and the time given to it.
    last: Option<(u64, Option<u64>, f64)>,
    /// The usual time from one report to the next.
    report: f64,
    gaps: u32,
}

/// A frame's time.
pub struct Reading {
    pub at: u64,
    /// After a pause: a report's length, which is what its movement took.
    pub report_after_pause: Option<u64>,
}

impl Clock {
    pub fn new(has_own: bool) -> Clock {
        Clock { has_own, last: None, report: REPORT_US, gaps: 4 }
    }

    /// A frame got at `t`, whose own time is `own`.
    pub fn read(&mut self, t: u64, own: Option<u64>) -> Reading {
        let own = own.filter(|_| self.has_own);
        let Some((got, own_then, at_then)) = self.last else {
            self.last = Some((t, own, t as f64));
            return Reading { at: t, report_after_pause: None };
        };
        let arrived = t.saturating_sub(got);
        // The pad's clock counts microseconds in 32 bits, and may start over
        // from nothing at any time: then the step says nothing.
        let by_pad = own.zip(own_then).map(|(a, b)| u64::from((a as u32).wrapping_sub(b as u32))).filter(|d| (1..=STILL_US).contains(d));
        let mut after_pause = None;
        let at = if let Some(d) = by_pad {
            self.average(d);
            at_then + d as f64
        } else if arrived > STILL_US {
            after_pause = Some(self.report as u64);
            at_then.max(t as f64)
        } else {
            self.average(arrived);
            let due = at_then + self.report;
            due + (t as f64 - due) * DRAWN
        };
        let at = at.clamp(t.saturating_sub(BEHIND_US) as f64, (t + AHEAD_US) as f64).max(at_then);
        self.last = Some((t, own, at));
        Reading { at: at as u64, report_after_pause: after_pause }
    }

    fn average(&mut self, gap: u64) {
        self.gaps = (self.gaps + 1).min(AVERAGED);
        self.report += (gap as f64 - self.report) / f64::from(self.gaps);
    }

    /// The pad was left: the next frame is the first.
    pub fn forget(&mut self) {
        self.last = None;
    }
}
