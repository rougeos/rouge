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
//! The emergence: the pill starts inside the bar and comes down, held to it by a neck (a stroke
//! from the bar to the pill, flared into each by a smooth minimum). The neck thins slowly at
//! first, then faster and faster: its thickness goes as the time left to the break to the power
//! 2/3, as a liquid neck pinching under surface tension. It breaks at `separate` of the duration,
//! where it is thinnest (the middle); what is left of it on each side is drawn back in; the pill,
//! carried past its place by `stretch`, springs back a little beyond it and settles; the bar's edge
//! rings once and the pill's top is pressed in a little and comes back. The return: the pill
//! rises, accelerating; each side reaches for the other at the middle; they join, the bridge
//! widening as the root of the time since they touched (as two drops that meet); the pill is drawn
//! in and the bar's edge swells where it went in and settles.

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
            stretch: get("stretch", 14.0).clamp(0.0, 60.0),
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
    /// How far the bar's edge is pressed down at the middle (never up: the bar is not ours to draw).
    pub dip: f32,
    /// How far the pill's top is pulled up at the middle (negative: pressed in).
    pub lift: f32,
    /// The neck: a vertical stroke from inside the bar to the pill's middle, this thick on each
    /// side. At zero it is a line; below zero it has let go, and what is left of it on each side
    /// is drawn back in as it goes further below (gone past minus `smooth`).
    pub radius: f32,
    /// The neck's thickness where it meets the bar and the pill; `radius` is its thickness at
    /// the middle of the gap between them, the profile a half sine between (an hourglass when
    /// the middle is thinner).
    pub ends: f32,
    /// The smoothing radius at the middle, where the neck flares into the bar and the pill.
    pub smooth: f32,
}

/// A damped cosine from 1 to 0 with no speed at its start: `e^(-a t) (cos w t + a/w sin w t)`,
/// for a spring of rate `a` and a period `period`.
fn settle(t: f32, a: f32, period: f32) -> f32 {
    let w = std::f32::consts::TAU / period;
    (-a * t).exp() * ((w * t).cos() + a / w * (w * t).sin())
}

/// A damped sine from 0, its first swing 1 high at most: a kick that rings out.
fn ring(t: f32, a: f32, period: f32) -> f32 {
    (-a * t).exp() * (std::f32::consts::TAU / period * t).sin()
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Params {
    /// The smoothing radius where the neck flares.
    fn smooth(&self) -> f32 {
        FILLET + self.neck
    }

    /// How far below zero the neck's radius goes once let go: far enough that nothing of it is
    /// left.
    fn gone(&self) -> f32 {
        -(self.smooth() + 2.0)
    }

    /// Where the pill starts and ends inside the bar: wholly hidden, its bottom far enough above
    /// the edge that the smoothing does not reach it.
    fn hidden(&self) -> f32 {
        -(self.height + self.smooth() + 2.0)
    }

    /// The neck's radius when it starts: a little under half the pill's height.
    fn neck_start(&self) -> f32 {
        0.42 * self.height
    }
}

/// The emergence at `t` seconds.
pub fn emerge(p: &Params, t: f32) -> Shape {
    let rest = Shape { top: p.gap, sy: 1.0, sx: 1.0, dip: 0.0, lift: 0.0, radius: p.gone(), ends: p.gone(), smooth: FILLET };
    if t >= p.duration {
        return rest;
    }
    let h = -p.hidden();
    let tb = p.separate * p.duration;
    // Where the pill's top is when the neck breaks: carried past its place by `stretch`.
    let top_b = p.gap + p.stretch;
    let s = if t < tb {
        // Before the break: the pill comes down, slowing as the neck holds it. The neck thins as
        // (time left)^(2/3), as a liquid's under surface tension: slowly at first, then faster
        // and faster, to nothing at the break.
        let y = 1.0 - t / tb;
        let sy = 1.0 + 0.05 * (1.0 - y) * (1.0 - y);
        Shape {
            top: -h + (top_b + h) * (1.0 - y * y),
            sy,
            sx: 1.0 - 0.2 * (sy - 1.0),
            dip: 0.0,
            lift: 0.0,
            radius: p.neck_start() * y.powf(2.0 / 3.0),
            // The ends keep some thickness while the middle thins: an hourglass at the break.
            ends: p.neck_start() * y.powf(2.0 / 3.0) + 0.22 * p.height * (1.0 - y),
            smooth: {
                // The flares narrow as the neck gets thin, so that it ends as a thread.
                let r = p.neck_start() * y.powf(2.0 / 3.0);
                FILLET + p.neck * smoothstep(0.0, 0.6 * p.neck_start(), r)
            },
        }
    } else {
        // After the break: what is left of the neck on each side is drawn back in at once; the
        // pill springs back to its place, a little beyond, and settles; the bar's edge, let go,
        // rings once; the pill's top, let go, is pressed in a little and comes back.
        let tau = t - tb;
        let sy = 1.0 + 0.05 * settle(tau, 11.0, 0.26) - 0.02 * ring(tau, 9.0, 0.3);
        Shape {
            top: p.gap + p.stretch * settle(tau, 9.0, 0.34),
            sy,
            sx: 1.0 - 0.2 * (sy - 1.0),
            dip: (0.05 * p.height * ring(tau, 10.0, 0.24)).max(0.0),
            lift: -0.04 * p.height * ring(tau, 9.0, 0.26),
            radius: p.gone() * (1.0 - (-tau / 0.025).exp()),
            // The two cones left by the break are drawn back, a little after the middle opens.
            ends: 0.22 * p.height + (p.gone() - 0.22 * p.height) * (1.0 - (-tau / 0.045).exp()),
            smooth: FILLET,
        }
    };
    // The last sixth of the duration eases what is left of the springs into the rest exactly.
    let f = 1.0 - smoothstep(p.duration * 5.0 / 6.0, p.duration, t);
    let mix = |a: f32, b: f32| b + (a - b) * f;
    Shape {
        top: mix(s.top, rest.top),
        sy: mix(s.sy, 1.0),
        sx: mix(s.sx, 1.0),
        dip: mix(s.dip, 0.0),
        lift: mix(s.lift, 0.0),
        radius: if t < tb { s.radius } else { mix(s.radius, rest.radius) },
        ends: if t < tb { s.ends } else { mix(s.ends, rest.ends) },
        smooth: s.smooth,
    }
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
    let h = -p.hidden();
    let swell = 0.12 * p.height;
    // The moment of the rise when the two touch: the pill's top at 40% of its gap.
    let touch = (0.6 * p.gap / (p.gap + h)).max(0.0).powf(1.0 / 2.4);
    if t < hold + travel {
        let s = ((t - hold) / travel).max(0.0);
        // Accelerating, as drawn in. Before they touch, each reaches for the other at the
        // middle (the neck's ends grow back from nothing); then the bridge between them widens
        // fast, as the root of the time since they touched, as two drops that meet.
        let radius = if s < touch {
            p.gone() * (1.0 - smoothstep(0.4 * touch, touch, s))
        } else {
            p.neck_start() * ((s - touch) / (1.0 - touch).max(0.01)).sqrt()
        };
        Some(Shape {
            top: p.gap - (p.gap + h) * s.powf(2.4),
            sy: 1.0 + 0.06 * s,
            sx: 1.0 - 0.015 * s,
            dip: swell * smoothstep(0.45, 1.0, s),
            lift: 0.0,
            radius,
            ends: radius,
            smooth: p.smooth(),
        })
    } else {
        let tau = t - hold - travel;
        Some(Shape { top: -h - 4.0, sy: 1.0, sx: 1.0, dip: (swell * settle(tau, 8.0, 0.24)).max(0.0), lift: 0.0, radius: p.gone(), ends: p.gone(), smooth: p.smooth() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Params {
        Params::read(None)
    }

    #[test]
    fn starts_hidden_and_rests_exactly() {
        let p = params();
        let s = emerge(&p, 0.0);
        assert!(s.top + p.height < -p.smooth(), "{s:?}");
        let r = emerge(&p, p.duration);
        assert_eq!(r, Shape { top: p.gap, sy: 1.0, sx: 1.0, dip: 0.0, lift: 0.0, radius: p.gone(), ends: p.gone(), smooth: FILLET });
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
            if t < tb - 0.001 {
                assert!(s.radius > 0.0, "let go before the break at {t}: {s:?}");
            } else if t > tb {
                assert!(s.radius < 0.0, "joined again at {t}: {s:?}");
                // The pill never comes back within reach of the fillet between it and the bar.
                assert!(s.top - s.dip - s.lift > FILLET / 2.0, "{t}: {s:?}");
            }
            t += 0.002;
        }
        // What is left of the neck is gone within 0.15 s of the break.
        let after = emerge(&p, tb + 0.15);
        assert!(after.radius < -p.smooth() && after.ends < -p.smooth(), "{after:?}");
    }

    #[test]
    fn the_neck_thins_faster_as_it_thins() {
        let p = params();
        let tb = p.separate * p.duration;
        let r = |t: f32| emerge(&p, t).radius;
        let early = r(tb * 0.4) - r(tb * 0.4 + 0.01);
        let late = r(tb - 0.012) - r(tb - 0.002);
        assert!(late > 2.0 * early, "{early} {late}");
        assert!(r(tb - 0.0001) < 0.2);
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
        let first = retreat(&p, 0.0).unwrap();
        assert_eq!(first.top, p.gap);
        assert!(first.radius <= p.gone());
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
