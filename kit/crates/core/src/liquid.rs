//! The motion of the `liquid` scene (docs/scenes.md): a pill that comes out of a bar above it like
//! a drop leaving a surface, and goes back into it (T226). Pure functions of the time and the
//! element's numbers, so that any backend draws the same motion; the Rune backend draws the
//! outline these numbers give (backend-rune/src/scene/liquid.rs and liquid.wgsl).
//!
//! The motion is a function of the time since the element first drew, or since its `shown`
//! number last changed: written as closed forms (eased curves before the neck breaks, damped
//! cosines after), so that any moment can be drawn alone (`at`), a slow frame does not slow it,
//! and the interface does nothing per frame.
//!
//! The emergence: the pill starts inside the bar and comes down; while it does, the bar's edge
//! and the pill's top are drawn towards each other at the middle and joined by a smooth minimum
//! whose radius is wide there, so they are one surface with a neck. The neck thins faster as it
//! gets thin (its width goes as the time left to the break to the power 2/3, as a liquid's neck
//! pinching under surface tension), breaks at `separate` of the duration, and then the pill
//! settles to its place with a small overshoot while the two pulled ends spring back (the bar's
//! edge with a small rebound, the pill's top with a small dent). The return: the pill rises,
//! accelerating, reaches for the bar at the middle, joins it and is drawn in; the bar's edge
//! swells where it went in and settles.

use std::collections::BTreeMap;

/// The smoothing radius away from the neck: a fillet where the pill's ends cross the bar's edge.
pub const FILLET: f32 = 6.0;

/// The element's numbers (docs/scenes.md), in points and seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub bar: f32,
    pub width: f32,
    pub height: f32,
    pub gap: f32,
    pub neck: f32,
    pub stretch: f32,
    pub duration: f32,
    pub separate: f32,
    pub back_duration: f32,
    pub shown: bool,
    /// Drawn still at this share of the motion (of the emergence when shown, of the return when
    /// not); `None`: moving.
    pub at: Option<f32>,
    /// sRGB components of the color, and its opacity.
    pub color: [f32; 4],
}

impl Params {
    pub fn read(p: Option<&BTreeMap<String, f32>>) -> Params {
        let get = |k: &str, d: f32| p.and_then(|m| m.get(k)).copied().filter(|v| v.is_finite()).unwrap_or(d);
        let height = get("height", 44.0).clamp(4.0, 400.0);
        Params {
            bar: get("bar", 28.0).clamp(0.0, 400.0),
            width: get("width", 232.0).clamp(height, 4000.0),
            height,
            gap: get("gap", 8.0).clamp(0.0, 200.0),
            neck: get("neck", 10.0).clamp(0.0, 40.0),
            stretch: get("stretch", 8.0).clamp(0.0, 60.0),
            duration: get("duration", 0.72).clamp(0.05, 10.0),
            separate: get("separate", 0.45).clamp(0.1, 0.9),
            back_duration: get("backDuration", 0.5).clamp(0.05, 10.0),
            shown: get("shown", 1.0) >= 0.5,
            at: p.and_then(|m| m.get("at")).copied().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0)),
            color: [get("red", 0.0).clamp(0.0, 1.0), get("green", 0.0).clamp(0.0, 1.0), get("blue", 0.0).clamp(0.0, 1.0), get("opacity", 1.0).clamp(0.0, 1.0)],
        }
    }

    /// How long the motion of the current direction lasts, in seconds.
    pub fn length(&self) -> f32 {
        if self.shown { self.duration } else { self.back_duration }
    }
}

/// The outline's numbers at one moment (points; see liquid.wgsl's `U`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// The pill's top below the bar's edge; negative: inside the bar.
    pub top: f32,
    /// Its vertical and horizontal scales.
    pub sy: f32,
    pub sx: f32,
    /// How far the bar's edge is pulled down at the middle (never up: the bar is not ours to draw).
    pub dip: f32,
    /// How far the pill's top is pulled up at the middle (negative: pressed in).
    pub lift: f32,
    /// The smoothing radius at the middle.
    pub neck: f32,
}

/// A damped cosine from 1 to 0 with no speed at its start: `e^(-a t) (cos w t + a/w sin w t)`,
/// for a spring of rate `a` and a period `period`.
fn settle(t: f32, a: f32, period: f32) -> f32 {
    let w = std::f32::consts::TAU / period;
    (-a * t).exp() * ((w * t).cos() + a / w * (w * t).sin())
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where the pill starts and ends inside the bar: wholly hidden, its bottom far enough above the
/// edge that the smoothing does not reach it.
fn hidden(p: &Params) -> f32 {
    -(p.height + FILLET + p.neck + 2.0)
}

/// The emergence at `t` seconds.
pub fn emerge(p: &Params, t: f32) -> Shape {
    let rest = Shape { top: p.gap, sy: 1.0, sx: 1.0, dip: 0.0, lift: 0.0, neck: FILLET };
    if t >= p.duration {
        return rest;
    }
    let h = -hidden(p);
    let k = FILLET + p.neck;
    let tb = p.separate * p.duration;
    // Where the pill's top is when the neck breaks: the neck spans half the smoothing radius
    // (where a polynomial smooth minimum of two facing surfaces stops joining them) plus what is
    // pulled out of each side.
    let top_b = k / 2.0 + p.stretch;
    // The pulled length at the break, shared by the two sides.
    let pulled = |top: f32, gap: f32| (top - gap).max(0.0);
    let x = (t / tb).min(1.0);
    // Before the break: the pill comes down, slowing as the neck holds it; the gap the neck has to
    // close at the middle grows as (1 - x)^(4/3) runs out, so its width (as the root of what is
    // left) goes as (time left)^(2/3).
    let attach = |x: f32| {
        let y = 1.0 - x;
        let top = -h + (top_b + h) * (1.0 - y * y);
        let gap = k / 2.0 - (k / 2.0 + h) * y.powf(4.0 / 3.0);
        let pull = pulled(top, gap);
        (top, pull)
    };
    let (top_break, pull_break) = attach(1.0);
    let stretch_of = |pull: f32| 1.0 + 0.06 * (pull / p.height.max(1.0) * 4.0).min(1.0);
    let s = if t < tb {
        let (top, pull) = attach(x);
        let sy = stretch_of(pull);
        Shape { top, sy, sx: 1.0 - 0.25 * (sy - 1.0), dip: 0.55 * pull, lift: 0.45 * pull, neck: k }
    } else {
        // After the break: each part springs back on its own curve, the pulled ends fastest.
        let tau = t - tb;
        let top = p.gap + (top_break - p.gap) * settle(tau, 9.0, 0.34);
        let sy = 1.0 + (stretch_of(pull_break) - 1.0) * settle(tau, 11.0, 0.26);
        Shape {
            top,
            sy,
            sx: 1.0 - 0.25 * (sy - 1.0),
            dip: (0.55 * pull_break * settle(tau, 13.0, 0.22)).max(0.0),
            lift: 0.45 * pull_break * settle(tau, 12.0, 0.24),
            neck: FILLET + p.neck * (-tau / 0.05).exp(),
        }
    };
    // The last sixth of the duration eases what is left of the springs into the rest exactly.
    let f = 1.0 - smoothstep(p.duration * 5.0 / 6.0, p.duration, t);
    let mix = |a: f32, b: f32| b + (a - b) * f;
    Shape { top: mix(s.top, rest.top), sy: mix(s.sy, 1.0), sx: mix(s.sx, 1.0), dip: mix(s.dip, 0.0), lift: mix(s.lift, 0.0), neck: mix(s.neck, FILLET) }
}

/// The return at `t` seconds; `None` once the pill is back in the bar.
pub fn retreat(p: &Params, t: f32) -> Option<Shape> {
    let d = p.back_duration;
    if t >= d {
        return None;
    }
    // A short hold while the content fades (0.1 s, the prototype's), then the rise, then the bar's
    // edge settling.
    let hold = (0.1f32).min(d * 0.25);
    let travel = (d - hold) * 0.6;
    let h = -hidden(p);
    let swell = 0.12 * p.height;
    if t < hold + travel {
        let s = ((t - hold) / travel).max(0.0);
        // Accelerating, as drawn in.
        let top = p.gap - (p.gap + h) * s.powf(2.4);
        Some(Shape {
            top,
            sy: 1.0 + 0.06 * s,
            sx: 1.0 - 0.015 * s,
            // The bar's edge swells where the pill goes in; the pill's top reaches for it first.
            dip: swell * smoothstep(0.45, 1.0, s),
            lift: 0.25 * p.gap * smoothstep(0.0, 0.5, s),
            // The neck widens as they near, so they join at the middle first.
            neck: FILLET + p.neck * smoothstep(0.0, 0.35, s),
        })
    } else {
        let tau = t - hold - travel;
        Some(Shape { top: -h - 4.0, sy: 1.0, sx: 1.0, dip: (swell * settle(tau, 8.0, 0.24)).max(0.0), lift: 0.0, neck: FILLET })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Params {
        Params::read(None)
    }

    /// The gap the outline leaves open at the middle: the pill's top less what each side has
    /// pulled out. The smooth minimum joins two facing surfaces while it is under half its radius.
    fn open(s: &Shape) -> f32 {
        s.top - s.dip - s.lift - s.neck / 2.0
    }

    #[test]
    fn starts_hidden_and_rests_exactly() {
        let p = params();
        let s = emerge(&p, 0.0);
        assert!(s.top <= -p.height, "{s:?}");
        let r = emerge(&p, p.duration);
        assert_eq!(r, Shape { top: p.gap, sy: 1.0, sx: 1.0, dip: 0.0, lift: 0.0, neck: FILLET });
        // The last frames before the end are already within a hundredth of a point.
        let n = emerge(&p, p.duration - 0.004);
        assert!((n.top - p.gap).abs() < 0.01 && n.dip < 0.01 && n.lift.abs() < 0.01, "{n:?}");
    }

    #[test]
    fn the_neck_holds_until_the_break_and_never_joins_again() {
        let p = params();
        let tb = p.separate * p.duration;
        let mut t = 0.0;
        while t < p.duration {
            let s = emerge(&p, t);
            if t < tb - 0.01 {
                assert!(open(&s) <= 0.0, "open before the break at {t}: {s:?}");
            } else if t > tb + 0.005 {
                assert!(open(&s) > 0.0, "joined again at {t}: {s:?}");
            }
            t += 0.002;
        }
    }

    #[test]
    fn the_neck_closes_faster_as_it_thins() {
        // The neck's width goes as the square root of how much it overlaps; that overlap must
        // shrink with a speed that grows as the break nears, then vanishes at it (no jump).
        let p = params();
        let tb = p.separate * p.duration;
        let width = |t: f32| (-open(&emerge(&p, t))).max(0.0).sqrt();
        let early = width(tb * 0.5) - width(tb * 0.5 + 0.01);
        let late = width(tb - 0.012) - width(tb - 0.002);
        assert!(late > early, "{early} {late}");
        assert!(width(tb) < 0.05);
    }

    #[test]
    fn overshoots_a_little_and_the_bar_never_goes_up() {
        let p = params();
        let mut lowest_top = f32::MAX;
        let mut t = p.separate * p.duration;
        while t < p.duration {
            let s = emerge(&p, t);
            lowest_top = lowest_top.min(s.top);
            assert!(s.dip >= 0.0);
            t += 0.002;
        }
        // The stretch carried it past its place; freed, it springs back, a little beyond, and
        // settles.
        assert!(lowest_top < p.gap - 0.2 && lowest_top > p.gap - 4.0, "{lowest_top}");
    }

    #[test]
    fn goes_back_and_ends() {
        let mut p = params();
        p.shown = false;
        assert_eq!(retreat(&p, 0.0).map(|s| s.top), Some(p.gap));
        assert!(retreat(&p, p.back_duration).is_none());
        let s = retreat(&p, p.back_duration * 0.75).unwrap();
        assert!(s.top < -p.height);
        let mut t = 0.0;
        while t < p.back_duration {
            assert!(retreat(&p, t).is_none_or(|s| s.dip >= 0.0));
            t += 0.005;
        }
    }

    #[test]
    fn reads_numbers_and_clamps() {
        let mut m = BTreeMap::new();
        m.insert("width".to_string(), 10.0);
        m.insert("height".to_string(), 40.0);
        m.insert("at".to_string(), 3.0);
        m.insert("shown".to_string(), 0.0);
        let p = Params::read(Some(&m));
        assert_eq!(p.width, 40.0);
        assert_eq!(p.at, Some(1.0));
        assert!(!p.shown);
    }
}
