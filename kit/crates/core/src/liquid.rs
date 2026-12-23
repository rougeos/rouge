//! The motion of the `liquid` scene (docs/scenes.md): a pill that comes out of a bar above it like
//! a drop leaving a surface, and goes back into it (T226). Pure functions of the time and the
//! element's numbers, so that any backend draws the same motion; the backend draws the
//! outline these numbers give, and moves the pill (an ordinary element of the interface, named by
//! the scene's shape) by [`offset`].
//!
//! The motion is a function of the time since the element first drew, or since its `shown`
//! number last changed: written as closed forms, so that any moment can be drawn alone (`at`), a
//! slow frame does not slow it, and the interface does nothing per frame.
//!
//! The emergence: the pill starts inside the bar and comes down on an ease-out (a quartic, whose
//! speed and acceleration are both zero at the end, so it comes to rest with no settle, overshoot
//! or step), held to the bar by a neck (a stroke from the bar to the pill, flared into each by a
//! smooth minimum). The neck thins slowly at first, then faster and faster: its thickness goes as
//! the time left to the break to the power 2/3, as a liquid neck pinching under surface tension.
//! It breaks at `separate` of the duration, where it is thinnest (the middle), and what is left of
//! it on each side is drawn back in before the end. `stretch` (none by default) carries the pill
//! that far past its place while the neck holds, and lets it ease back after the break.
//!
//! The return: after a moment's wait (40 ms) while the content starts to fade, the pill rises on
//! an ease-in-out (a quintic smoothstep: it starts and ends with no speed and no acceleration); as
//! its top nears the bar each side reaches for the other at the middle; they join, the
//! bridge widening as the root of the distance since they touched (as two drops that meet); the
//! pill is drawn in, and the bar's edge swells once where it went in and eases flat.

use std::collections::BTreeMap;

/// The smoothing radius away from the neck: a fillet where the pill's ends cross the bar's edge.
pub const FILLET: f32 = 6.0;

/// The pill's ends are the bar's black pills' (`corner-smoothing-bar-pill`,
/// [`crate::theme::bar_pill_end`], T347): each runs that many times the half height along the
/// long edge and leaves it with that exponent, so the scene's pill is the interface's.
pub use crate::theme::bar_pill_end as pill_end;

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
            stretch: get("stretch", 0.0).clamp(0.0, 60.0),
            duration: get("duration", 0.4).clamp(0.05, 10.0),
            separate: get("separate", 0.6).clamp(0.1, 0.9),
            back_duration: get("backDuration", 0.32).clamp(0.05, 10.0),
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
    /// How far the bar's edge is pressed down at the middle (never up: the bar is not ours to draw).
    pub dip: f32,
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

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The quintic smoothstep on 0..1: no speed and no acceleration at either end.
fn smootherstep(s: f32) -> f32 {
    let s = s.clamp(0.0, 1.0);
    s * s * s * (s * (6.0 * s - 15.0) + 10.0)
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

    /// The shape at rest, out: the pill alone at its place.
    pub fn rest(&self) -> Shape {
        Shape { top: self.gap, dip: 0.0, radius: self.gone(), ends: self.gone(), smooth: FILLET }
    }
}

/// The emergence at `t` seconds.
pub fn emerge(p: &Params, t: f32) -> Shape {
    let rest = p.rest();
    if t >= p.duration {
        return rest;
    }
    let s = (t / p.duration).max(0.0);
    let sb = p.separate;
    let hidden = p.hidden();
    // The way down: a quartic ease-out, from inside the bar to the pill's place. The stretch is
    // added while the neck holds and taken back after it lets go, both eased, so the end is the
    // quartic's or the stretch's own ease, never a step.
    let travel = 1.0 - (1.0 - s).powi(4);
    let carried = if s < sb { smoothstep(0.0, sb, s) } else { 1.0 - smootherstep((s - sb) / (1.0 - sb)) };
    let top = hidden + (p.gap - hidden) * travel + p.stretch * carried;
    if s < sb {
        // Before the break the neck thins as (time left)^(2/3), as a liquid's under surface
        // tension: slowly at first, then faster and faster, to nothing at the break. Its ends keep
        // some thickness while the middle thins: an hourglass at the break.
        let y = 1.0 - s / sb;
        let r = p.neck_start() * y.powf(2.0 / 3.0);
        Shape {
            top,
            dip: 0.0,
            radius: r,
            ends: r + 0.22 * p.height * (1.0 - y),
            // The flares narrow as the neck gets thin, so that it ends as a thread.
            smooth: FILLET + p.neck * smoothstep(0.0, 0.6 * p.neck_start(), r),
        }
    } else {
        // After the break what is left of the neck on each side is drawn back in: the middle at
        // once, the two cones a little after, both gone well before the end.
        let left = p.duration * (1.0 - sb);
        let tau = t - sb * p.duration;
        let ends = 0.22 * p.height;
        Shape {
            top,
            dip: 0.0,
            radius: p.gone() * smoothstep(0.0, 0.3 * left, tau),
            ends: ends + (p.gone() - ends) * smoothstep(0.0, 0.7 * left, tau),
            smooth: FILLET,
        }
    }
}

/// The return at `t` seconds; `None` once the pill is back in the bar.
pub fn retreat(p: &Params, t: f32) -> Option<Shape> {
    let d = p.back_duration;
    if t >= d {
        return None;
    }
    // A moment's wait while the content starts to fade (40 ms at most), then the rise.
    let wait = (0.04f32).min(0.15 * d);
    let s = ((t - wait) / (d - wait)).max(0.0);
    let hidden = p.hidden();
    let top = p.gap - (p.gap - hidden) * smootherstep(s);
    // The two reach for each other once the pill's top is within 40% of its gap; before that the
    // neck's ends grow back from nothing.
    let touch = 0.4 * p.gap;
    let (radius, joined) = if top > touch {
        (p.gone() * (1.0 - smoothstep(p.gap, touch, top)), 0.0)
    } else {
        // Joined: the bridge widens fast, as the root of how far the pill has gone in since they
        // touched, as two drops that meet.
        let u = ((touch - top) / (touch - hidden)).clamp(0.0, 1.0);
        (p.neck_start() * u.sqrt(), u)
    };
    // Where it went in, the bar's edge swells once and eases flat by the end.
    let swell = 0.08 * p.height * (std::f32::consts::PI * joined).sin().powi(2);
    Some(Shape { top, dip: swell, radius, ends: radius, smooth: p.smooth() })
}

/// Where the pill is at this moment of the current motion, as its offset from its place at rest
/// (points, down): what the backend publishes for the interface's pill to follow. Gone (after the
/// return): the place inside the bar where the return ended.
pub fn offset(p: &Params, t: f32) -> f32 {
    let top = if p.shown { emerge(p, t).top } else { retreat(p, t).map_or(p.hidden(), |s| s.top) };
    top - p.gap
}

/// The time of the current motion for a moment held still (`at`), or `None` when moving.
pub fn held(p: &Params) -> Option<f32> {
    p.at.map(|at| at * p.length())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Params {
        Params::read(None)
    }

    fn with(k: &[(&str, f32)]) -> Params {
        let m: BTreeMap<String, f32> = k.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        Params::read(Some(&m))
    }

    /// The steps between frames at `hz` over the last `share` of a motion of `len` seconds, of
    /// the value `f` gives at each time, ending with the step into the end itself.
    fn last_steps(len: f32, hz: f32, share: f32, f: impl Fn(f32) -> f32) -> Vec<f32> {
        let n = (len * hz).ceil() as usize;
        let times: Vec<f32> = (0..=n).map(|i| (i as f32 / hz).min(len)).collect();
        let first = ((1.0 - share) * n as f32) as usize;
        times[first..].windows(2).map(|w| (f(w[1]) - f(w[0])).abs()).collect()
    }

    /// Each step no larger than the one before (to a thousandth of a point), the last one, into
    /// the end, under `limit` points.
    fn shrink_to(steps: &[f32], limit: f32) -> Result<(), String> {
        for w in steps.windows(2) {
            if w[1] > w[0] + 1e-3 {
                return Err(format!("a step grew: {steps:?}"));
            }
        }
        let last = *steps.last().unwrap();
        if last > limit {
            return Err(format!("the last step is {last}: {steps:?}"));
        }
        Ok(())
    }

    /// [`shrink_to`] a hundredth of a point.
    fn shrink_to_rest(steps: &[f32]) -> Result<(), String> {
        shrink_to(steps, 0.01)
    }

    #[test]
    fn starts_hidden_and_rests_exactly() {
        let p = params();
        let s = emerge(&p, 0.0);
        assert!(s.top + p.height < -p.smooth(), "{s:?}");
        assert_eq!(emerge(&p, p.duration), p.rest());
        // The last frames before the end are already within a hundredth of a point.
        let n = emerge(&p, p.duration - 1.0 / 120.0);
        assert!((n.top - p.gap).abs() < 0.01 && n.dip == 0.0 && n.radius < -p.smooth(), "{n:?}");
    }

    #[test]
    fn the_end_of_the_way_out_eases_into_rest() {
        // The owner, 2026-12-21: "a smooth end". The pill's place, frame by frame at 60 and
        // 120 Hz over the last 40% of the motion (from the break on): each step no larger than
        // the one before, down to nothing; at the default, shortest and longest durations of
        // the slider.
        for duration in [0.4, 0.3, 1.6] {
            let p = with(&[("duration", duration)]);
            for hz in [60.0, 120.0] {
                let steps = last_steps(p.duration, hz, 0.4, |t| emerge(&p, t).top);
                eprintln!("out, {duration} s, {hz} Hz, the last 40%'s steps in points: {steps:.4?}");
                shrink_to_rest(&steps).unwrap_or_else(|e| panic!("{duration} s, {hz} Hz: {e}"));
            }
        }
        // With a stretch the pill turns once, after the break, and goes back up into its place
        // in one swing: after that turn it never turns again, and once it is at its fastest it
        // only slows, down to nothing (the last step under a fifth of a point: the swing back
        // takes the 40% after the break, 10 frames at 60 Hz).
        for stretch in [4.0, 8.0, 14.0] {
            let p = with(&[("stretch", stretch)]);
            for hz in [60.0, 120.0] {
                let n = (p.duration * hz).ceil() as usize;
                let tops: Vec<f32> = (0..=n).map(|i| emerge(&p, (i as f32 / hz).min(p.duration)).top).collect();
                let turn = tops.windows(2).rposition(|w| w[1] > w[0] + 1e-5).map_or(0, |i| i + 1);
                assert!(turn as f32 / hz > p.separate * p.duration, "stretch {stretch}: turned before the break, at frame {turn}");
                let steps: Vec<f32> = tops[turn..].windows(2).map(|w| w[0] - w[1]).collect();
                let fastest = steps.iter().enumerate().fold(0, |m, (i, v)| if *v > steps[m] { i } else { m });
                assert!(steps.len() - fastest >= 4, "stretch {stretch}, {hz} Hz: {steps:?}");
                shrink_to(&steps[fastest..], 0.2).unwrap_or_else(|e| panic!("stretch {stretch}, {hz} Hz: {e}"));
            }
        }
    }

    #[test]
    fn the_end_of_the_way_back_eases_flat() {
        // What shows of the return near its end: the lowest point drawn below the bar's edge,
        // the pill's bottom or the bar's swell, whichever is lower.
        for duration in [0.32, 0.2, 1.0] {
            let mut p = with(&[("backDuration", duration)]);
            p.shown = false;
            let low = |t: f32| retreat(&p, t).map_or(0.0, |s| (s.top + p.height).max(s.dip).max(0.0));
            for hz in [60.0, 120.0] {
                let steps = last_steps(p.back_duration, hz, 0.25, low);
                eprintln!("back, {duration} s, {hz} Hz, the last 25%'s steps in points: {steps:.4?}");
                shrink_to_rest(&steps).unwrap_or_else(|e| panic!("{duration} s, {hz} Hz: {e}"));
            }
        }
    }

    #[test]
    fn without_a_stretch_it_never_passes_its_place() {
        let p = params();
        let mut t = 0.0;
        let mut last = f32::MIN;
        while t <= p.duration {
            let top = emerge(&p, t).top;
            assert!(top <= p.gap + 1e-4 && top >= last - 1e-4, "{t}: {top}");
            last = top;
            t += 0.001;
        }
    }

    #[test]
    fn the_neck_holds_until_the_break_and_never_joins_again() {
        for stretch in [0.0, 14.0] {
            let p = with(&[("stretch", stretch)]);
            let tb = p.separate * p.duration;
            let mut t = 0.0;
            while t < p.duration {
                let s = emerge(&p, t);
                if t < tb - 0.001 {
                    assert!(s.radius > 0.0, "let go before the break at {t}: {s:?}");
                } else if t > tb {
                    assert!(s.radius <= 0.0, "joined again at {t}: {s:?}");
                    // Once let go, the pill never comes back within reach of the fillet between
                    // it and the bar.
                    assert!(s.top - s.dip > FILLET, "{t}: {s:?}");
                }
                t += 0.001;
            }
            // What is left of the neck is gone before the end.
            let after = emerge(&p, tb + 0.75 * (p.duration - tb));
            assert!(after.radius < -p.smooth() && after.ends < -p.smooth(), "{after:?}");
        }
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
    fn the_bar_never_goes_up() {
        let mut p = params();
        for shown in [true, false] {
            p.shown = shown;
            let mut t = 0.0;
            while t < p.length() {
                let s = if shown { Some(emerge(&p, t)) } else { retreat(&p, t) };
                assert!(s.is_none_or(|s| s.dip >= 0.0));
                t += 0.002;
            }
        }
    }

    #[test]
    fn goes_back_and_ends() {
        let mut p = params();
        p.shown = false;
        let first = retreat(&p, 0.0).unwrap();
        assert_eq!(first.top, p.gap);
        assert!(first.radius <= p.gone() && first.dip == 0.0);
        assert!(retreat(&p, p.back_duration).is_none());
        let s = retreat(&p, p.back_duration * 0.75).unwrap();
        assert!(s.top < -p.height);
        // The prototype fades the content out in 0.1 s: the pill's top is still below the bar's
        // edge then, so the content is gone before the pill meets the bar.
        assert!(retreat(&p, 0.1).unwrap().top > 0.0);
    }

    #[test]
    fn the_pill_follows_the_offset() {
        // The interface's pill is laid out at its place at rest and moved by `offset`; the
        // scene's neck is drawn to the pill's top. At every sampled moment of both motions the
        // two agree: the pill's middle, from the offset, is the outline's pill middle.
        for stretch in [0.0, 10.0] {
            let mut p = with(&[("stretch", stretch)]);
            for shown in [true, false] {
                p.shown = shown;
                for i in 0..=40 {
                    let t = p.length() * i as f32 / 40.0;
                    let drawn = if shown { Some(emerge(&p, t)) } else { retreat(&p, t) };
                    let Some(drawn) = drawn else { continue };
                    let element = p.bar + p.gap + p.height / 2.0 + offset(&p, t);
                    let outline = p.bar + drawn.top + p.height / 2.0;
                    assert!((element - outline).abs() < 1.0, "{shown} {t}: {element} {outline}");
                }
            }
        }
        // At rest, no offset: the pill is where the interface laid it out.
        let p = params();
        assert_eq!(offset(&p, p.duration), 0.0);
        assert_eq!(offset(&p, 10.0), 0.0);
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
        assert_eq!(held(&p), Some(p.back_duration));
    }
}
