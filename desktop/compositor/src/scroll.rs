//! Scrolling: one way in for every scroll the seat gets, the input
//! library's and the check's test input alike, so that what a client is
//! sent for a scroll is decided in one place (D200: the compositor owns how
//! far a scroll moves, for every app).
//!
//! What a client is sent is `wl_pointer.axis` in surface points, the
//! protocol's unit: the same as a pointer motion, so a client takes it one
//! for one.
//!
//! A finger's scroll goes through one function of the finger's speed
//! (`Feel::factor`). The input library reports a trackpad's two-finger
//! travel at a constant gain, about 10.5 of its units a millimeter at every
//! speed (measured, T369). Whether slow strokes should be damped is a
//! hypothesis from the owner's first trial ("even slow strokes moved way too
//! much"); the two values are ours, settled by trial on the hardware. A
//! wheel's clicks, a continuous source's amounts and a finger's stop are
//! sent as they come.

use std::collections::VecDeque;

use smithay::{
    backend::input::{Axis, AxisSource, InputTime},
    input::pointer::AxisFrame,
};

use crate::state::Comp;

/// One scroll event as a device reports it. Each array is the horizontal
/// axis, then the vertical one.
pub struct Scroll {
    pub source: AxisSource,
    /// The amount on each axis: for a finger or a continuous source, in the
    /// input library's units (those of a pointer motion), with 0 at the end of
    /// a finger scroll; for a wheel, the library's amount for its clicks.
    pub amount: [Option<f64>; 2],
    /// A wheel's clicks, in 120ths of a click.
    pub v120: [Option<f64>; 2],
    pub time: InputTime,
}

/// How a finger's travel becomes scroll distance: each movement of the
/// fingers is multiplied by `gain * v / (v + v_half)`, where `v` is the
/// fingers' speed (`Speed`). `gain` is the factor at full speed; `v_half`
/// the speed, in the input library's units a second, at which half of it
/// is given (0: the gain at every speed). The same factor goes on both
/// axes, so a stroke keeps its direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feel {
    pub gain: f64,
    pub v_half: f64,
}

impl Feel {
    /// The built-in default until the owner settles it on the hardware
    /// (T369): linear, exactly the protocol's scale.
    pub const DEFAULT: Feel = Feel { gain: 1.0, v_half: 0.0 };
    pub const GAIN_MAX: f64 = 10.0;
    pub const V_HALF_MAX: f64 = 10_000.0;

    /// A feel from the control socket's values: `gain` above 0 and at most
    /// `GAIN_MAX`, `v_half` from 0 to `V_HALF_MAX`.
    pub fn new(gain: f64, v_half: f64) -> Result<Feel, String> {
        if !(gain.is_finite() && gain > 0.0 && gain <= Self::GAIN_MAX) {
            return Err(format!("gain is a number above 0 and at most {}", Self::GAIN_MAX));
        }
        if !(v_half.is_finite() && (0.0..=Self::V_HALF_MAX).contains(&v_half)) {
            return Err(format!("v_half is a number from 0 to {}", Self::V_HALF_MAX));
        }
        Ok(Feel { gain, v_half })
    }

    /// What a movement made at `speed` (units a second) is multiplied by.
    pub fn factor(&self, speed: f64) -> f64 {
        if self.v_half <= 0.0 {
            return self.gain;
        }
        let v = speed.max(0.0);
        self.gain * v / (v + self.v_half)
    }
}

/// The span the fingers' speed is measured over.
const WINDOW_US: u64 = 40_000;
/// A movement with none before it in its stroke: taken as made over one
/// report of a trackpad (125 a second).
const ONE_REPORT_US: u64 = 8_000;
/// A pause longer than this starts a new stroke.
const NEW_STROKE_US: u64 = 100_000;

/// The fingers' recent movements, for their speed.
#[derive(Debug, Default)]
pub struct Speed {
    /// Each movement in the window: when, and how long (its length over both
    /// axes, in units).
    recent: VecDeque<(u64, f64)>,
    /// When the movement before the window's first was made: the window's
    /// distance was travelled since then.
    before: Option<u64>,
}

impl Speed {
    pub fn reset(&mut self) {
        self.recent.clear();
        self.before = None;
    }

    /// A movement of `len` units at `t` microseconds; the fingers' speed, in
    /// units a second, over the last `WINDOW_US`.
    pub fn add(&mut self, t: u64, len: f64) -> f64 {
        let last = self.recent.back().map(|m| m.0).or(self.before);
        if last.is_some_and(|l| t < l || t - l > NEW_STROKE_US) {
            self.reset();
        }
        self.recent.push_back((t, len.max(0.0)));
        while self.recent.len() > 1 && self.recent.front().is_some_and(|m| t - m.0 >= WINDOW_US) {
            self.before = self.recent.pop_front().map(|m| m.0);
        }
        let first = self.recent.front().map_or(t, |m| m.0);
        let span = match self.before {
            Some(b) => t - b,
            None => t - first + ONE_REPORT_US,
        }
        .max(1_000);
        let dist: f64 = self.recent.iter().map(|m| m.1).sum();
        dist / (span as f64 / 1e6)
    }
}

impl Comp {
    /// A scroll from the seat, sent to the client under the pointer as one
    /// axis frame.
    pub fn scroll_input(&mut self, s: Scroll) {
        let mut frame = AxisFrame::new(s.time).source(s.source);
        let finger = matches!(s.source, AxisSource::Finger | AxisSource::Continuous);
        let mut amount = s.amount;
        // A finger's movement, through the feel: its factor from the
        // fingers' speed, on both axes.
        if s.source == AxisSource::Finger {
            let moved = amount.map(|a| a.unwrap_or(0.0));
            let len = moved[0].hypot(moved[1]);
            if len > 0.0 {
                let speed = self.scroll_speed.add(s.time.micros(), len);
                let k = self.scroll_feel.factor(speed);
                amount = amount.map(|a| a.map(|v| v * k));
            } else {
                self.scroll_speed.reset();
            }
        }
        for (i, axis) in [Axis::Horizontal, Axis::Vertical].into_iter().enumerate() {
            if let Some(v) = amount[i] {
                // Fingers lifted: libinput's zero is the stop.
                if finger && s.amount[i] == Some(0.0) {
                    frame = frame.stop(axis);
                    continue;
                }
                frame = frame.value(axis, v);
                if let Some(d) = s.v120[i] {
                    frame = frame.v120(axis, d as i32);
                }
            } else if let Some(d) = s.v120[i] {
                frame = frame.value(axis, d * 15.0 / 120.0).v120(axis, d as i32);
            }
        }
        let pointer = self.seat.get_pointer().unwrap();
        pointer.axis(self, frame);
        pointer.frame(self);
    }

    /// The feel of finger scrolling changed now (the control socket's
    /// `set_scrolling`).
    pub fn set_scroll_feel(&mut self, feel: Feel) {
        self.scroll_feel = feel;
        self.scroll_speed.reset();
        tracing::info!("finger scrolling: gain {}, v_half {} units/s", feel.gain, feel.v_half);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factor_is_the_gain_at_full_speed_and_half_at_v_half() {
        let f = Feel::new(1.5, 100.0).unwrap();
        assert_eq!(f.factor(100.0), 0.75);
        assert!((f.factor(1e9) - 1.5).abs() < 1e-6);
        assert_eq!(f.factor(0.0), 0.0);
        assert_eq!(f.factor(-5.0), 0.0);
        // Rises with the speed.
        let mut last = 0.0;
        for v in [1.0, 10.0, 50.0, 200.0, 500.0, 5000.0] {
            let k = f.factor(v);
            assert!(k > last, "{v}: {k} after {last}");
            last = k;
        }
    }

    #[test]
    fn v_half_zero_is_a_constant_gain() {
        let f = Feel::new(0.7, 0.0).unwrap();
        for v in [0.0, 1.0, 200.0, 1e6] {
            assert_eq!(f.factor(v), 0.7);
        }
    }

    #[test]
    fn the_default_is_linear() {
        for v in [0.0, 10.0, 200.0, 1e5] {
            assert_eq!(Feel::DEFAULT.factor(v), 1.0);
        }
    }

    #[test]
    fn values_out_of_bounds_are_refused() {
        for (g, h) in [(0.0, 10.0), (-1.0, 10.0), (10.5, 10.0), (f64::NAN, 10.0), (1.0, -1.0), (1.0, 20_000.0), (1.0, f64::INFINITY)] {
            assert!(Feel::new(g, h).is_err(), "{g} {h}");
        }
        assert!(Feel::new(10.0, 0.0).is_ok());
        assert!(Feel::new(0.01, 10_000.0).is_ok());
    }

    #[test]
    fn an_isolated_movement_is_taken_over_one_report() {
        // A movement with none before it in its stroke: over 8 ms.
        let mut s = Speed::default();
        assert!((s.add(3_000_000, 2.0) - 250.0).abs() < 1e-6);
    }

    #[test]
    fn a_slow_restart_after_a_pause_does_not_inherit_the_speed() {
        let mut s = Speed::default();
        let mut t = 1_000_000;
        for _ in 0..10 {
            t += 8_000;
            s.add(t, 40.0); // 5,000 units a second
        }
        // 150 ms of nothing, then a crawl: 1 unit every 8 ms.
        t += 150_000;
        assert!((s.add(t, 1.0) - 125.0).abs() < 1e-6);
        t += 8_000;
        assert!((s.add(t, 1.0) - 125.0).abs() < 1e-6);
    }

    #[test]
    fn speed_of_a_steady_stroke() {
        // 6 units every 8 ms: 750 units a second, from the first movement on.
        let mut s = Speed::default();
        for i in 0..20u64 {
            let v = s.add(1_000_000 + i * 8_000, 6.0);
            assert!((v - 750.0).abs() < 1e-6, "movement {i}: {v}");
        }
    }

    #[test]
    fn speed_follows_a_slowing_stroke_within_the_window() {
        let mut s = Speed::default();
        let mut t = 0;
        for _ in 0..10 {
            t += 8_000;
            s.add(t, 8.0);
        }
        // Then 1 unit every 8 ms: after 40 ms, only the slow movements count.
        let mut v = 0.0;
        for _ in 0..5 {
            t += 8_000;
            v = s.add(t, 1.0);
        }
        assert!((v - 125.0).abs() < 1e-6, "{v}");
    }

    #[test]
    fn a_pause_or_a_clock_going_back_starts_a_new_stroke() {
        let mut s = Speed::default();
        s.add(1_000_000, 50.0);
        s.add(1_008_000, 50.0);
        // 200 ms later: as a first movement, over one report.
        assert!((s.add(1_208_000, 4.0) - 500.0).abs() < 1e-6);
        // A time before the last: the same.
        assert!((s.add(1_100_000, 4.0) - 500.0).abs() < 1e-6);
        s.reset();
        assert!((s.add(5, 8.0) - 1000.0).abs() < 1e-6);
    }
}
