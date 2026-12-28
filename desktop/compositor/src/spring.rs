//! The standard movement (kit/docs/motion.md) of what the compositor moves by itself: a spring that only
//! just does not swing, with a step a refresh. The desktop's end edge (edge.rs) and a row of desktops
//! (row.rs) go by it.

use std::{f64::consts::TAU, time::Duration};

/// How long something takes to come, and to go back, as the standard set counts it: at rest after half as
/// long again.
pub const IN: f64 = 0.4;
pub const BACK: f64 = 0.3;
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
    /// It has made its first step, and no other.
    is_first: bool,
}

/// From when the next step of a movement counts, at the refresh of `now`. `since`: the refresh of the last
/// one; none: there was none. The picture of the first step may miss its refresh, for much is made anew for
/// it. Then the step after it is one `frame`: counted from when that picture was meant to be seen, it would
/// jump. Every other one that is late makes up for it, and so does this one for less than half a frame.
pub fn counted_from(since: Option<u64>, is_first: bool, now: u64, frame: Duration) -> u64 {
    let frame = frame.as_micros() as u64;
    match since {
        Some(since) if !is_first || now.saturating_sub(since) < frame * 3 / 2 => since,
        _ => now.saturating_sub(frame),
    }
}

impl Spring {
    /// `left` points to go. `time`: how long it takes, in seconds, as the standard set counts it: at rest
    /// after half as long again. `before`: the way it was on until now, whose speed it has.
    pub fn new(left: f64, time: f64, before: Option<Spring>) -> Spring {
        let (speed, since, is_first) = before.map_or((0.0, None, false), |b| (b.speed, b.since, b.is_first));
        Spring { left, speed, rate: TAU / time, since, is_first }
    }

    /// Something let go at that speed: what the way it takes now begins with (`new`'s `before`).
    pub fn at_speed(speed: f64) -> Spring {
        Spring { left: 0.0, speed, rate: 1.0, since: None, is_first: false }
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
        let since = counted_from(self.since, self.is_first, now, frame);
        let next = self.after(Duration::from_micros(now.saturating_sub(since)));
        (!next.is_over()).then_some(Spring { since: Some(now.max(since)), is_first: self.since.is_none(), ..next })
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
        let is_at = |w: Spring, frames: u32| (w.left - from.after(REFRESH * frames).left).abs() < 0.01;
        let first = from.step(1_000_000, REFRESH).unwrap();
        let second = first.step(1_016_667, REFRESH).unwrap();
        let late = second.step(1_066_668, REFRESH).unwrap();
        assert!(is_at(first, 1) && is_at(second, 2) && is_at(late, 5), "{first:?} {second:?} {late:?}");
    }

    #[test]
    fn a_late_first_picture_is_followed_by_no_jump() {
        let from = Spring::new(-1304.0, 0.3, None);
        let first = from.step(1_000_000, REFRESH).unwrap();
        // No refresh was missed: the time is counted as it is.
        let near = first.step(1_018_067, REFRESH).unwrap();
        assert!((near.left - from.after(REFRESH * 2 + Duration::from_micros(1_400)).left).abs() < 0.01, "{near:?}");
        for refreshes in 1..6 {
            let second = first.step(1_000_000 + 16_667 * refreshes, REFRESH).unwrap();
            assert!((second.left - from.after(REFRESH * 2).left).abs() < 0.01, "{refreshes}: {second:?}");
            // On from there by the refreshes, also on a way chosen anew.
            let third = second.step(1_000_000 + 16_667 * (refreshes + 2), REFRESH).unwrap();
            assert!((third.left - from.after(REFRESH * 4).left).abs() < 0.01, "{refreshes}: {third:?}");
            let anew = Spring::new(first.left, 0.3, Some(first)).step(1_000_000 + 16_667 * refreshes, REFRESH).unwrap();
            assert!((anew.left - second.left).abs() < 0.01, "{refreshes}: {anew:?}");
        }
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
