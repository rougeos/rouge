//! An icon with the style's `arc`: a share of a ring, from twelve o'clock, clockwise (T1925). It
//! is the spinner's arc, both while it goes around (a `turn` loop) and while it shows how far
//! something is, so that going from one to the other is one movement of one drawing.
//!
//! The renderer moves both on its drawing thread: the arc's length as a trim of the whole ring,
//! the turn as a rotation of the element. Its loop would turn it too, but does not say where it
//! is, so the turn is a track of ours whose start we know: when the loop goes, the arc turns on
//! from where it is to twelve. With reduced motion the loop stays, which is then the fade in place
//! (paint.rs, `turn`), and the arc rests.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::style::{LoopKind, Style};
use rune::{Easing, El, LineCap, Live, Shape, Tween, canvas_with};

use crate::paint;

/// The ring's radius and the glyph's grid, as the icons' (spinner.tsx, its ring).
const RADIUS: f32 = 9.0;
const GRID: f32 = 24.0;
/// The straight pieces of the whole ring.
const PIECES: usize = 128;
/// The least share that is drawn when the share is more than none: its two round ends, a dot.
const DOT: f32 = 0.002;
/// The turns of one track: longer than anything waits (17 hours at 0.96 s a turn).
const TURNS: f32 = 65536.0;
/// The shortest time the arc takes to its share when it stops turning.
const HANDOVER: f32 = 0.2;

struct Arc {
    share: f32,
    trim: Live<[f32; 2]>,
    /// The turn's track; none for an arc that has not turned.
    turn: Option<Tween<f32>>,
    /// The period and when the track began, while it turns.
    turning: Option<(f64, Instant)>,
    /// How long the trim takes to the share it was last given; 0 lands at once.
    seconds: f32,
}

thread_local! {
    static ARCS: RefCell<HashMap<NodeId, Arc>> = RefCell::new(HashMap::new());
}

pub(crate) fn forget_deleted(gone: &[NodeId]) {
    ARCS.with(|a| {
        let mut a = a.borrow_mut();
        for id in gone {
            a.remove(id);
        }
    })
}

fn track(from: f32, to: f32, seconds: f64) -> Tween<f32> {
    Tween::linear(from, to, Duration::from_secs_f64(seconds))
}

fn endless(period: f64) -> Tween<f32> {
    track(0.0, TURNS * TAU, f64::from(TURNS) * period)
}

/// The element for `share` of the ring. Takes the turn's loop out of `st` where the arc turns by
/// its own track.
pub(crate) fn element(id: NodeId, share: f32, st: &mut Style, size: f32, stroke: f32, color: rune::Color) -> El {
    let share = if share > 0.0 { share.clamp(DOT, 1.0) } else { 0.0 };
    let is_reduced = paint::is_motion_reduced();
    let period = st.loop_.as_ref().filter(|l| l.kind == LoopKind::Turn && !is_reduced).map(|l| l.period);
    if period.is_some() {
        st.loop_ = None;
    }
    let (trim, turn) = ARCS.with(|arcs| {
        let mut arcs = arcs.borrow_mut();
        let arc = arcs.entry(id).or_insert_with(|| Arc {
            share,
            trim: Live::new([0.0, share]),
            turn: period.map(endless),
            turning: period.map(|p| (p, Instant::now())),
            seconds: 0.0,
        });
        let mut handover = None;
        match (arc.turning, period) {
            (None, Some(p)) => {
                arc.turn = Some(endless(p));
                arc.turning = Some((p, Instant::now()));
                handover = Some(HANDOVER);
            }
            (Some((p, since)), None) => {
                arc.turning = None;
                if is_reduced {
                    arc.turn = arc.turn.is_some().then(|| track(0.0, 0.0, 0.0));
                } else {
                    // On from where it is to twelve, at the speed it has.
                    let done = (since.elapsed().as_secs_f64() / p).fract();
                    let seconds = (1.0 - done) * p;
                    arc.turn = Some(track(done as f32 * TAU, TAU, seconds));
                    handover = Some((seconds as f32).max(HANDOVER));
                }
            }
            _ => {}
        }
        if arc.share != share || handover.is_some() {
            arc.share = share;
            arc.seconds = if is_reduced { 0.0 } else { handover.or(st.motion.as_ref().map(|m| m.duration)).unwrap_or(0.0) };
            if arc.seconds > 0.0 {
                arc.trim.set([0.0, share]);
            } else {
                arc.trim.snap([0.0, share]);
            }
        }
        let trim = arc.trim.smooth_with(rune::Curve::tween(arc.seconds, Easing::LINEAR));
        (trim, arc.turn.clone())
    });
    let e = canvas_with(move |[w, h], _| {
        let (k, center) = (w.min(h) / GRID, [w / 2.0, h / 2.0]);
        let points: Vec<[f32; 2]> = (0..=PIECES)
            .map(|i| {
                let (sin, cos) = (i as f32 / PIECES as f32 * TAU - FRAC_PI_2).sin_cos();
                [center[0] + RADIUS * k * cos, center[1] + RADIUS * k * sin]
            })
            .collect();
        Shape::new().stroke_with(points, false, stroke * k, LineCap::Round, color)
    })
    .size(size, size)
    .live_trim(trim);
    match turn {
        Some(t) => e.live_rotation(&t),
        None => e,
    }
}
