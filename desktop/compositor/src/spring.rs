//! The standard movement (kit/docs/motion.md) of what the compositor moves by itself: a spring that only
//! just does not swing, with a step a refresh. The desktop's end edge (edge.rs) and a row of desktops
//! (row.rs) go by it.

use std::{f64::consts::TAU, time::Duration};

/// Nearer than this to its place, in points, and that slow, it is there.
pub const NEAR: f64 = 0.25;

/// Something on its way to its place.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    /// How far from its place it is, in points, and how fast it goes, in points a second.
    pub left: f64,
    pub speed: f64,
    /// 2π over the movement's time.
    rate: f64,
    /// The refresh these are of, in microseconds. None: it has not begun.
    since: Option<u64>,
}

impl Spring {
    /// `left` points to go. `time`: how long it takes, in seconds, as the standard set counts it: at rest
    /// after half as long again. `before`: the way it was on until now, whose speed it has.
    pub fn new(left: f64, time: f64, before: Option<Spring>) -> Spring {
        let (speed, since) = before.map_or((0.0, None), |b| (b.speed, b.since));
        Spring { left, speed, rate: TAU / time, since }
    }

    /// Something let go at that speed: what the way it takes now begins with (`new`'s `before`).
    pub fn at_speed(speed: f64) -> Spring {
        Spring { left: 0.0, speed, rate: 1.0, since: None }
    }

    /// The same way, `t` later.
    pub fn after(self, t: Duration) -> Spring {
        let t = t.as_secs_f64();
        let push = self.speed + self.rate * self.left;
        let fades = (-self.rate * t).exp();
        Spring { left: (self.left + push * t) * fades, speed: (self.speed - self.rate * push * t) * fades, ..self }
    }

    pub fn is_over(&self) -> bool {
        self.left.abs().max(self.speed.abs() / self.rate) < NEAR
    }

    /// Its step at the refresh of `now`, `frame` after the last; none: it is there. From rest, it has moved
    /// for one refresh by its first frame.
    pub fn step(self, now: u64, frame: Duration) -> Option<Spring> {
        let since = self.since.unwrap_or_else(|| now.saturating_sub(frame.as_micros() as u64));
        let next = self.after(Duration::from_micros(now.saturating_sub(since)));
        (!next.is_over()).then_some(Spring { since: Some(now.max(since)), ..next })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REFRESH: Duration = Duration::from_micros(16_667);

    #[test]
    fn it_goes_evenly_and_ends_in_time() {
        for (from, to, time) in [(0.0, 392.0, 0.4), (392.0, 0.0, 0.3), (0.0, 1.0, 0.4)] {
            let (mut w, mut at, mut steps) = (Spring::new(from - to, time, None), from, 0);
            while !w.is_over() {
                w = w.after(REFRESH);
                let now = to + w.left;
                // On, and never past its place.
                assert!((now - at) * (to - from) > 0.0 && (to - now) * (to - from) >= 0.0, "{at} {now}");
                (at, steps) = (now, steps + 1);
            }
            assert!(f64::from(steps) * REFRESH.as_secs_f64() < 1.7 * time, "{steps} steps");
        }
        // Nine tenths of the way at 0.62 of its time (kit/docs/motion.md).
        let left = Spring::new(-100.0, 0.4, None).after(Duration::from_secs_f64(0.62 * 0.4)).left;
        assert!((-11.0..-9.0).contains(&left), "{left}");
    }

    #[test]
    fn the_steps_may_be_of_any_length() {
        let from = Spring::new(-392.0, 0.4, None);
        let whole = from.after(REFRESH * 9);
        let steps = (0..9).fold(from, |w, _| w.after(REFRESH));
        assert!((whole.left - steps.left).abs() < 1e-6 && (whole.speed - steps.speed).abs() < 1e-6);
        // By the refreshes: the first is one frame long, and one that is late makes up for it.
        let first = from.step(1_000_000, REFRESH).unwrap();
        let late = first.step(1_050_001, REFRESH).unwrap();
        assert!((first.left - from.after(REFRESH).left).abs() < 0.01 && (late.left - from.after(REFRESH * 4).left).abs() < 0.01);
    }

    #[test]
    fn turned_round_it_keeps_its_place_and_its_speed() {
        let from = Spring::new(-392.0, 0.4, None);
        let going = from.after(REFRESH * 6);
        let at = 392.0 + going.left;
        let back = Spring::new(at, 0.3, Some(going));
        // No jump: the next step is as long as the last, but for what the spring took.
        let before = 392.0 + from.after(REFRESH * 5).left;
        let next = back.after(REFRESH).left;
        assert!(next > at && next - at < at - before, "{before} {at} {next}");
        // And it ends where it goes, from one side.
        let mut w = back;
        while !w.is_over() {
            w = w.after(REFRESH);
            assert!(w.left > -NEAR);
        }
    }
}
