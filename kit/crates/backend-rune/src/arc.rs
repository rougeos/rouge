//! An icon with the style's `arc`: a share of a ring, from twelve o'clock, clockwise (T1925). It
//! is how far something is on the spinner.
//!
//! While nothing is known the spinner is two plain icons, the arc's on a `turn` loop. When the
//! arc's icon gets an `arc` this takes it over: from where the loop has it, on forward to twelve
//! as it takes its length, so the two drawings meet with no hop. The renderer does not say where
//! a loop is, so the time each turning icon began is kept here ([`saw_icon`]).
//!
//! The renderer moves both on its drawing thread: the arc's length as a trim of the whole ring,
//! the turn as a rotation of the element, each a track of ours whose start we know. With an `arc`
//! and a `turn` loop together it turns by the same track (a spinner that knew and no longer
//! does). With reduced motion there is no turn: the loop stays, which is then the fade in place
//! (paint.rs, `turn`), and every share lands at once.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::style::{LoopKind, Style};
use rune::{El, LineCap, Shape, Tween, canvas_with};

use crate::paint;

/// The ring's radius and the glyph's grid, as the icons' (spinner.tsx, its ring).
const RADIUS: f32 = 9.0;
const GRID: f32 = 24.0;
/// The straight pieces of the whole ring.
const PIECES: usize = 128;
/// The turning spinner's arc (spinner.tsx, its glyph): 115 degrees.
const TURNING: f32 = 115.0 / 360.0;
/// How much wider than asked the renderer draws a stroke, in device pixels: taken off, so that
/// the arc is as heavy as the icons' (measured, T1925).
const SPREAD: f32 = 0.5;
/// The gap, in grid units of the ring, left open between the two round ends while not done.
const GAP: f32 = 1.5;
/// The least share that is drawn when the share is more than none: its two round ends, a dot.
const DOT: f32 = 0.002;
/// The turns of one track: longer than anything waits (17 hours at 0.96 s a turn).
const TURNS: f32 = 65536.0;
/// The shortest time the arc takes to its share when it stops turning.
const HANDOVER: f32 = 0.2;

/// A trim's way from one share to the next.
#[derive(Clone, Copy)]
struct Travel {
    from: f32,
    to: f32,
    since: Instant,
    seconds: f32,
}

impl Travel {
    fn now(&self) -> f32 {
        let done = if self.seconds > 0.0 { (self.since.elapsed().as_secs_f32() / self.seconds).min(1.0) } else { 1.0 };
        self.from + (self.to - self.from) * done
    }
}

struct Arc {
    travel: Travel,
    trim: Tween<[f32; 2]>,
    /// The turn's track; none for an arc that has not turned.
    turn: Option<Tween<f32>>,
    /// The angle of a turn that is coming to rest at twelve, or has come to it.
    rest: Travel,
    /// The period and when the turn began, while it turns.
    turning: Option<(f64, Instant)>,
}

thread_local! {
    static ARCS: RefCell<HashMap<NodeId, Arc>> = RefCell::new(HashMap::new());
    /// The icons on a `turn` loop with no `arc` yet: the loop's period and when it began.
    static LOOPS: RefCell<HashMap<NodeId, (f64, Instant)>> = RefCell::new(HashMap::new());
}

pub(crate) fn forget_deleted(gone: &[NodeId]) {
    ARCS.with(|a| {
        let mut a = a.borrow_mut();
        for id in gone {
            a.remove(id);
        }
    });
    LOOPS.with(|l| {
        let mut l = l.borrow_mut();
        for id in gone {
            l.remove(id);
        }
    })
}

/// Told of every icon drawn from its glyph.
pub(crate) fn saw_icon(id: NodeId, st: &Style) {
    let period = st.loop_.as_ref().filter(|l| l.kind == LoopKind::Turn).map(|l| l.period);
    LOOPS.with(|l| {
        let mut l = l.borrow_mut();
        match period {
            Some(p) => {
                l.entry(id).or_insert_with(|| (p, Instant::now()));
            }
            None if !l.is_empty() => {
                l.remove(&id);
            }
            None => {}
        }
    });
    ARCS.with(|a| {
        let mut a = a.borrow_mut();
        if !a.is_empty() {
            a.remove(&id);
        }
    })
}

fn track(from: f32, to: f32, seconds: f64) -> Tween<f32> {
    Tween::linear(from, to, Duration::from_secs_f64(seconds))
}

fn endless(from: f32, period: f64) -> Tween<f32> {
    track(from, from + TURNS * TAU, f64::from(TURNS) * period)
}

fn trim(travel: Travel) -> Tween<[f32; 2]> {
    Tween::linear([0.0, travel.from], [0.0, travel.to], Duration::from_secs_f32(travel.seconds))
}

fn resting(share: f32) -> Travel {
    Travel { from: share, to: share, since: Instant::now(), seconds: 0.0 }
}

/// The element for `share` of the ring. Takes the turn's loop out of `st` where the arc turns by
/// its own track.
pub(crate) fn element(id: NodeId, share: f32, st: &mut Style, size: f32, stroke: f32, color: rune::Color) -> El {
    let is_reduced = paint::is_motion_reduced();
    let is_known = st.loop_.as_ref().is_none_or(|l| l.kind != LoopKind::Turn);
    // The round ends reach half the line past each end. A share is spread over what is left of the
    // ring beside them and a small gap, so that it moves to the last percent and 99% does not read
    // as done; done closes the gap.
    let share = if !is_known || share >= 1.0 {
        share.clamp(0.0, 1.0)
    } else if share > 0.0 {
        (share * (1.0 - (stroke + GAP) / (RADIUS * TAU))).max(DOT)
    } else {
        0.0
    };
    let period = st.loop_.as_ref().filter(|l| l.kind == LoopKind::Turn && !is_reduced).map(|l| l.period);
    if period.is_some() {
        st.loop_ = None;
    }
    let came_from = LOOPS.with(|l| l.borrow_mut().remove(&id));
    let (trim, turn) = ARCS.with(|arcs| {
        let mut arcs = arcs.borrow_mut();
        let arc = arcs.entry(id).or_insert_with(|| {
            // An icon that was turning goes on as this arc, as if it had been one.
            let travel = resting(if came_from.is_some() { TURNING } else { share });
            let turning = came_from.or(period.map(|p| (p, Instant::now())));
            Arc { travel, trim: trim(travel), turn: turning.map(|(p, _)| endless(0.0, p)), rest: resting(0.0), turning }
        });
        let mut handover = None;
        match (arc.turning, period) {
            (None, Some(p)) => {
                // On from where it is: a share may still be on its way to twelve.
                let at = arc.rest.now() % TAU;
                arc.turn = Some(endless(at, p));
                let now = Instant::now();
                let behind = Duration::from_secs_f64(f64::from(at / TAU) * p);
                arc.turning = Some((p, now.checked_sub(behind).unwrap_or(now)));
                handover = Some(HANDOVER);
            }
            (Some((p, since)), None) => {
                arc.turning = None;
                if is_reduced {
                    arc.turn = None;
                    handover = Some(0.0);
                } else {
                    // On from where it is to twelve, at the speed it has.
                    let done = (since.elapsed().as_secs_f64() / p).fract();
                    let seconds = (1.0 - done) * p;
                    arc.turn = Some(track(done as f32 * TAU, TAU, seconds));
                    arc.rest = Travel { from: done as f32 * TAU, to: TAU, since: Instant::now(), seconds: seconds as f32 };
                    handover = Some((seconds as f32).max(HANDOVER));
                }
            }
            _ => {}
        }
        if arc.travel.to != share || handover.is_some() {
            let asked = handover.or(st.motion.as_ref().map(|m| m.duration)).unwrap_or(0.0);
            let seconds = if is_reduced { 0.0 } else { asked };
            arc.travel = Travel { from: arc.travel.now(), to: share, since: Instant::now(), seconds };
            arc.trim = trim(arc.travel);
        }
        (arc.trim.clone(), arc.turn.clone())
    });
    let e = canvas_with(move |[w, h], scale| {
        let (k, center) = (w.min(h) / GRID, [w / 2.0, h / 2.0]);
        let points: Vec<[f32; 2]> = (0..=PIECES)
            .map(|i| {
                let (sin, cos) = (i as f32 / PIECES as f32 * TAU - FRAC_PI_2).sin_cos();
                [center[0] + RADIUS * k * cos, center[1] + RADIUS * k * sin]
            })
            .collect();
        Shape::new().stroke_with(points, false, stroke * k - SPREAD / scale, LineCap::Round, color)
    })
    .size(size, size)
    .live_trim(&trim);
    match turn {
        Some(t) => e.live_rotation(&t),
        None => e,
    }
}
