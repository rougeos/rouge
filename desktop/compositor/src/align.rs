//! A dragged window resists a little where it lines up (T451; README,
//! "Moving and resizing a window"; the study, the measurements on macOS and
//! the rule in docs/proposals/window-alignment.md).
//!
//! Pure functions over rectangles in points, with no compositor state: the
//! move and resize grabs (grabs.rs) gather the scene once a motion and ask
//! where the window goes.
//!
//! - **No pull.** A window is never moved toward a line. It is stopped only
//!   when a motion would make one of its edges land on or cross a line, and
//!   then it is put on the line.
//! - **The lines** for a frame edge: another window's facing edge, `gap`
//!   short, where the two overlap on the other axis (meeting); another
//!   window's edge on the same side, when the two already touch on the other
//!   axis (sharing); the usable area's and the output's edges, but not an
//!   output's edge where another output joins it. A maximized or fullscreen
//!   window gives no line. An edge counts only if the part of it alongside
//!   is wholly uncovered by the windows above it (the dragged one aside).
//! - **The hold** lasts `hold` points of the pointer's travel past the line.
//!   It lets go when that is used up, when the pointer's speed is over
//!   `pass_speed`, or when the key in Option's place (Alt) is held.
//! - **Only arriving at a line holds.** A pointer that arrives slowly and
//!   stops on it is held when it goes on; a window that a fast drag leaves
//!   exactly on a line is where the person put it, and goes on freely.
//! - **After letting go**, a moved window goes on from the line at the
//!   pointer's pace and does not catch up: the pointer keeps its lead (the
//!   slip), as on macOS. Travel back during a hold lets go at once, and what
//!   was absorbed joins the slip. The slip is bounded: the press point never
//!   leaves the frame by more than `hold` on an axis.
//! - **A resized edge** comes back under the pointer when it lets go (it has
//!   no slip); travel back keeps it on the line until the pointer is back at
//!   it.
//! - Each axis is held on its own; the speed is the pointer's, in points a
//!   second, from the events' own times (no timer).

use std::collections::VecDeque;

use smithay::utils::{Logical, Point, Rectangle};

use crate::state::Edge;

pub type Rect = Rectangle<i32, Logical>;

/// The values in force, in points (README, "Moving and resizing a window").
/// The owner's to tune on the laptop: the control socket's `set_alignment`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Align {
    /// How far the pointer travels past a line while the window stays on it.
    pub hold: f64,
    /// A pointer faster than this (points a second) passes without holding;
    /// 0: speed never passes.
    pub pass_speed: f64,
    /// The points left between two windows that meet.
    pub gap: i32,
}

impl Align {
    /// The defaults (the owner, 2026-12-23: "as macOS does, as measured"):
    /// macOS 27 held 33 to 34 points; it still held at 250 points a second,
    /// held or not at 300, and passed from 350 (T2751: posted events at 30,
    /// 60 and 120 a second); it left 1 point between two windows that
    /// meet, and none at the screen's side (the gap is only between windows).
    pub const DEFAULT: Align = Align { hold: 32.0, pass_speed: 300.0, gap: 1 };
    pub const HOLD_MAX: f64 = 200.0;
    pub const PASS_SPEED_MAX: f64 = 5000.0;
    pub const GAP_MAX: i32 = 4;

    /// Values from the control socket: `hold` from 0 (off) to `HOLD_MAX`,
    /// `pass_speed` from 0 (never) to `PASS_SPEED_MAX`, `gap` a whole number
    /// from 0 to `GAP_MAX`.
    pub fn new(hold: f64, pass_speed: f64, gap: f64) -> Result<Align, String> {
        if !(hold.is_finite() && (0.0..=Self::HOLD_MAX).contains(&hold)) {
            return Err(format!("hold is a number of points from 0 to {}", Self::HOLD_MAX));
        }
        if !(pass_speed.is_finite() && (0.0..=Self::PASS_SPEED_MAX).contains(&pass_speed)) {
            return Err(format!("pass_speed is a number of points a second from 0 to {}", Self::PASS_SPEED_MAX));
        }
        if !(gap.is_finite() && gap.fract() == 0.0 && (0.0..=Self::GAP_MAX as f64).contains(&gap)) {
            return Err(format!("gap is a whole number of points from 0 to {}", Self::GAP_MAX));
        }
        Ok(Align { hold, pass_speed, gap: gap as i32 })
    }
}

/// What a dragged window lines up with, gathered once a motion.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    /// The other windows' frames, bottom to top, each with whether it gives
    /// lines (a `Normal` window) or only covers (maximized, fullscreen).
    pub others: Vec<(Rect, bool)>,
    /// Each output's rectangle and its usable area.
    pub outputs: Vec<(Rect, Rect)>,
}

/// The usable area as lines see it, without the strip of `amount` points
/// that is kept at `edge` of the output, where that strip is the last one
/// there: the edge it left is then the output's own. (The dock's, whose drawn
/// edge is a line in its stead: `Comp::dock_drawn`.) Another piece's strip
/// that ends nearer to the windows keeps its line.
pub fn without_strip(output: Rect, mut usable: Rect, edge: Edge, amount: i32) -> Rect {
    let axis = if matches!(edge, Edge::Left | Edge::Right) { 0 } else { 1 };
    let ((olo, ohi), (mut lo, mut hi)) = (span(output, axis), span(usable, axis));
    match edge {
        Edge::Left | Edge::Top if lo == olo.saturating_add(amount) => lo = olo,
        Edge::Right | Edge::Bottom if hi == ohi.saturating_sub(amount) => hi = ohi,
        _ => return usable,
    }
    usable = from_spans(axis, (lo, hi), span(usable, 1 - axis));
    usable
}

/// The speed is read over this much of the pointer's recent travel.
const SPEED_WINDOW_MS: u32 = 50;
/// A sample older than this is not used: a pause, or a slow event loop,
/// reads as no speed, never as a fast drag.
const SPEED_STALE_MS: u32 = 100;
/// The shortest interval a speed is divided by: two samples closer than
/// this (a press and a motion in the same instant, or the first motions of
/// a drag from rest) count as this far apart. A careful start, 2 points in
/// 4 ms, then reads as 100 points a second, not 500; a throw of 100 points
/// at once after the press reads as 5000; and no interval is ever 0.
const SPEED_MIN_INTERVAL_MS: u32 = 20;

/// The pointer's recent places, for its speed.
#[derive(Clone, Debug, Default)]
pub struct Recent {
    samples: VecDeque<(u32, Point<f64, Logical>)>,
}

impl Recent {
    /// A motion's time (milliseconds, the event's own) and place.
    pub fn push(&mut self, time: u32, at: Point<f64, Logical>) {
        self.samples.push_back((time, at));
        // Kept: the samples of the window, and one before it.
        while self.samples.len() > 2 && time.wrapping_sub(self.samples[1].0) > SPEED_WINDOW_MS {
            self.samples.pop_front();
        }
    }

    /// Points a second: from the oldest sample within the window (or the
    /// one just before the latest, if none is that recent) to the latest,
    /// over their time apart (at least `SPEED_MIN_INTERVAL_MS`). None recent
    /// enough, or none at all: 0.
    pub fn speed(&self) -> f64 {
        let Some(&(t, p)) = self.samples.back() else { return 0.0 };
        let n = self.samples.len();
        let within = self.samples.iter().take(n - 1).find(|(ts, _)| t.wrapping_sub(*ts) <= SPEED_WINDOW_MS);
        let from = within.or_else(|| if n >= 2 { self.samples.get(n - 2) } else { None });
        let Some(&(t0, p0)) = from else { return 0.0 };
        let dt = t.wrapping_sub(t0);
        if dt > SPEED_STALE_MS {
            return 0.0;
        }
        let (dx, dy) = (p.x - p0.x, p.y - p0.y);
        (dx * dx + dy * dy).sqrt() * 1000.0 / dt.max(SPEED_MIN_INTERVAL_MS) as f64
    }
}

/// A line held on one axis: where, in which direction the pointer was
/// going (+1 or -1), the travel past it so far, and how much may be.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Held {
    stop: f64,
    dir: f64,
    absorbed: f64,
    limit: f64,
}

/// One axis of a drag.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct AxisHold {
    held: Option<Held>,
    /// How far the pointer is ahead of where the window would be without
    /// the holds so far (a move's; a resize has none).
    slip: f64,
}

/// A drag's state: each axis, and the pointer's recent travel.
#[derive(Clone, Debug, Default)]
pub struct Hold {
    axes: [AxisHold; 2],
    recent: Recent,
}

impl Hold {
    /// A grab's state from its press: where and when (milliseconds, the
    /// event's own) the button went down, the pointer's first sample. A jump
    /// at once after the press is then fast, and passes, as a person's
    /// throw does; after a pause of more than 100 ms it is slow again.
    pub fn pressed(at: Point<f64, Logical>, time: u32) -> Hold {
        let mut h = Hold::default();
        h.recent.push(time, at);
        h
    }

    /// The slip on each axis (the check reads it through the windows' places).
    #[cfg(test)]
    fn slip(&self) -> (f64, f64) {
        (self.axes[0].slip, self.axes[1].slip)
    }

    /// Whether an axis is on a line now.
    #[cfg(test)]
    fn is_held(&self, axis: usize) -> bool {
        self.axes[axis].held.is_some()
    }
}

/// A rectangle's start and end (exclusive) on an axis (0 x, 1 y).
fn span(r: Rect, axis: usize) -> (i32, i32) {
    if axis == 0 { (r.loc.x, r.loc.x.saturating_add(r.size.w)) } else { (r.loc.y, r.loc.y.saturating_add(r.size.h)) }
}

/// A rectangle from its spans on the two axes.
fn from_spans(axis: usize, along: (i32, i32), across: (i32, i32)) -> Rect {
    let (x, y) = if axis == 0 { (along, across) } else { (across, along) };
    Rect::new((x.0, y.0).into(), (x.1.saturating_sub(x.0), y.1.saturating_sub(y.0)).into())
}

fn overlaps(a: Rect, b: Rect) -> bool {
    let (ax, bx, ay, by) = (span(a, 0), span(b, 0), span(a, 1), span(b, 1));
    ax.0 < bx.1 && bx.0 < ax.1 && ay.0 < by.1 && by.0 < ay.1
}

/// Whether the 1-point strip inside window `i`'s edge at `edge` (on
/// `axis`), over `across`, is covered by a window above it.
fn covered(scene: &Scene, i: usize, axis: usize, edge: i32, across: (i32, i32)) -> bool {
    let strip = from_spans(axis, (edge, edge.saturating_add(1)), across);
    scene.others[i + 1..].iter().any(|(r, _)| overlaps(*r, strip))
}

/// Which edge of the frame on an axis: its start (left, top) or its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Start,
    End,
}

/// Where the frame's `side` edge on `axis` lines up: the coordinate that
/// edge would have (an end edge's is exclusive: x + width).
fn edge_stops(scene: &Scene, frame: Rect, axis: usize, side: Side, gap: i32) -> Vec<i32> {
    let mine = span(frame, 1 - axis);
    let mut out = Vec::new();
    for (i, &(r, lines)) in scene.others.iter().enumerate() {
        if !lines {
            continue;
        }
        let (lo, hi) = span(r, axis);
        let theirs = span(r, 1 - axis);
        let shared = (mine.0.max(theirs.0), mine.1.min(theirs.1));
        // Meeting: their facing edge, where the two overlap on the other axis.
        if shared.1.saturating_sub(shared.0) >= 1 {
            let (stop, edge) = match side {
                Side::End => (lo.saturating_sub(gap), lo),
                Side::Start => (hi.saturating_add(gap), hi.saturating_sub(1)),
            };
            if !covered(scene, i, axis, edge, shared) {
                out.push(stop);
            }
        }
        // Sharing: their edge on the same side, when the two touch.
        let apart = theirs.0.saturating_sub(mine.1).max(mine.0.saturating_sub(theirs.1));
        if (0..=gap.saturating_add(1)).contains(&apart) {
            let (stop, edge) = match side {
                Side::Start => (lo, lo),
                Side::End => (hi, hi.saturating_sub(1)),
            };
            if !covered(scene, i, axis, edge, theirs) {
                out.push(stop);
            }
        }
    }
    for (k, &(output, usable)) in scene.outputs.iter().enumerate() {
        let (olo, ohi) = span(output, axis);
        let edge = if side == Side::Start { olo } else { ohi };
        // Where another output joins this edge, beside the frame, it is no
        // screen edge.
        let joined = scene.outputs.iter().enumerate().any(|(j, &(o, _))| {
            let (lo, hi) = span(o, axis);
            let across = span(o, 1 - axis);
            j != k && (if side == Side::Start { hi == olo } else { lo == ohi }) && across.0 < mine.1 && mine.0 < across.1
        });
        for area in [usable, output] {
            let (alo, ahi) = span(area, axis);
            let across = span(area, 1 - axis);
            if !(across.0 < mine.1 && mine.0 < across.1) {
                continue;
            }
            let stop = if side == Side::Start { alo } else { ahi };
            if joined && stop == edge {
                continue;
            }
            out.push(stop);
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Where a moved frame's origin lines up on `axis`.
fn origin_stops(scene: &Scene, frame: Rect, axis: usize, gap: i32) -> Vec<f64> {
    let len = span(frame, axis).1 - span(frame, axis).0;
    let mut v: Vec<f64> = edge_stops(scene, frame, axis, Side::Start, gap).into_iter().map(f64::from).collect();
    v.extend(edge_stops(scene, frame, axis, Side::End, gap).into_iter().map(|s| f64::from(s) - f64::from(len)));
    v
}

/// The nearest stop that a motion from `now` to `want` lands on or crosses
/// (not the one it starts on), with the direction.
fn crossed(now: f64, want: f64, stops: &[f64]) -> Option<(f64, f64)> {
    let to = want.round();
    if to == now {
        return None;
    }
    let dir = if to > now { 1.0 } else { -1.0 };
    stops
        .iter()
        .copied()
        .filter(|&s| (s - now) * dir > 0.0 && (to - s) * dir >= 0.0)
        .min_by(|a, b| ((a - now) * dir).total_cmp(&((b - now) * dir)))
        .map(|s| (s, dir))
}

/// A moved window's place on one axis. `want_raw`: where the pointer's
/// travel puts it before any hold; `now`: where it is; `room`: how far the
/// slip may still grow forward and backward before the press point leaves
/// the frame by more than `hold`.
fn step_move(st: &mut AxisHold, now: f64, want_raw: f64, stops: &[f64], hold: f64, passing: bool, room: (f64, f64)) -> f64 {
    let mut from = now;
    if let Some(h) = st.held {
        let a = (want_raw - st.slip - h.stop) * h.dir;
        if a < h.absorbed - 1e-9 {
            // Travel back: let go at once, nothing owed.
            st.slip += h.absorbed * h.dir;
            st.held = None;
        } else if passing {
            // Let go where it is: no jump.
            st.slip += a * h.dir;
            st.held = None;
            return h.stop;
        } else if a > h.limit {
            // Used up: on from the line, the pointer keeping its lead.
            st.slip += h.limit * h.dir;
            st.held = None;
        } else {
            st.held = Some(Held { absorbed: a, ..h });
            return h.stop;
        }
        from = h.stop;
    }
    // Free: a line landed on or crossed holds, the nearest first; one let
    // go at once (a step longer than the hold) goes on to the next.
    loop {
        let want = want_raw - st.slip;
        if passing {
            return want;
        }
        let Some((stop, dir)) = crossed(from, want, stops) else { return want };
        let limit = hold.min(if dir > 0.0 { room.0 } else { room.1 } - st.slip * dir);
        if limit <= 0.0 {
            return want;
        }
        let a = ((want - stop) * dir).max(0.0);
        if a <= limit {
            st.held = Some(Held { stop, dir, absorbed: a, limit });
            return stop;
        }
        st.slip += limit * dir;
        from = stop;
    }
}

/// A resized edge's place on one axis (no slip: after letting go it is
/// back under the pointer).
fn step_edge(st: &mut AxisHold, now: f64, want: f64, stops: &[f64], hold: f64, passing: bool) -> f64 {
    let mut from = now;
    if let Some(h) = st.held {
        let a = (want - h.stop) * h.dir;
        if a <= 0.0 {
            // The pointer back at the line or behind it: the edge follows.
            st.held = None;
            from = h.stop;
        } else if passing || a > h.limit {
            st.held = None;
            return want;
        } else {
            st.held = Some(Held { absorbed: a, ..h });
            return h.stop;
        }
    }
    if passing {
        return want;
    }
    match crossed(from, want, stops) {
        Some((stop, dir)) if hold > 0.0 && ((want - stop) * dir).max(0.0) <= hold => {
            st.held = Some(Held { stop, dir, absorbed: ((want - stop) * dir).max(0.0), limit: hold });
            stop
        }
        _ => want,
    }
}

/// Whether the pointer passes freely at this motion.
fn passing(s: &Align, st: &Hold, pass_key: bool) -> bool {
    pass_key || (s.pass_speed > 0.0 && st.recent.speed() > s.pass_speed)
}

/// Where a moved window's frame goes. `want`: where the pointer's travel
/// would put the frame's origin, unrounded; `now`: the frame as it is;
/// `pointer` and `time`: the motion; `offset`: the press point less the
/// frame's origin when the move began; `pass_key`: Alt is held.
#[allow(clippy::too_many_arguments)]
pub fn aligned(
    want: Point<f64, Logical>,
    now: Rect,
    scene: &Scene,
    s: &Align,
    st: &mut Hold,
    pointer: Point<f64, Logical>,
    time: u32,
    offset: Point<f64, Logical>,
    pass_key: bool,
) -> Point<i32, Logical> {
    st.recent.push(time, pointer);
    if s.hold <= 0.0 {
        st.axes = Default::default();
        return want.to_i32_round();
    }
    let passing = passing(s, st, pass_key);
    let mut out = [0.0; 2];
    for (axis, place) in out.iter_mut().enumerate() {
        let (lo, hi) = span(now, axis);
        let len = f64::from(hi - lo);
        let stops = origin_stops(scene, now, axis, s.gap);
        let (want_a, off) = if axis == 0 { (want.x, offset.x) } else { (want.y, offset.y) };
        // The press point is `off + slip` from the frame's origin: kept
        // within `hold` of the frame on each side.
        let room = (len + s.hold - off, off + s.hold);
        *place = step_move(&mut st.axes[axis], f64::from(lo), want_a, &stops, s.hold, passing, room);
    }
    Point::<f64, Logical>::from((out[0], out[1])).to_i32_round()
}

/// Where a resized frame's moving edges go: `edges` as xdg's (1 top, 2
/// bottom, 4 left, 8 right); `want`: each axis's moving edge where the
/// pointer puts it (an end edge exclusive), unrounded; `now`: the frame
/// with the size last asked. An axis with no moving edge is left as
/// `want` gives it.
#[allow(clippy::too_many_arguments)]
pub fn aligned_edges(
    edges: u32,
    want: Point<f64, Logical>,
    now: Rect,
    scene: &Scene,
    s: &Align,
    st: &mut Hold,
    pointer: Point<f64, Logical>,
    time: u32,
    pass_key: bool,
) -> Point<f64, Logical> {
    st.recent.push(time, pointer);
    if s.hold <= 0.0 {
        st.axes = Default::default();
        return want;
    }
    let passing = passing(s, st, pass_key);
    let mut out = [want.x, want.y];
    for (axis, edge) in out.iter_mut().enumerate() {
        let (start, end) = if axis == 0 { (4, 8) } else { (1, 2) };
        let side = if edges & start != 0 {
            Side::Start
        } else if edges & end != 0 {
            Side::End
        } else {
            continue;
        };
        let (lo, hi) = span(now, axis);
        let now_edge = if side == Side::Start { lo } else { hi };
        let stops: Vec<f64> = edge_stops(scene, now, axis, side, s.gap).into_iter().map(f64::from).collect();
        *edge = step_edge(&mut st.axes[axis], f64::from(now_edge), *edge, &stops, s.hold, passing);
    }
    (out[0], out[1]).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Most cases are written with windows that touch when they meet; the
    /// default's gap of 1 has its own cases.
    const GAP0: Align = Align { gap: 0, ..Align::DEFAULT };

    fn out_rect() -> Rect {
        r(0, 0, 1280, 800)
    }

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect::new((x, y).into(), (w, h).into())
    }

    fn p(x: f64, y: f64) -> Point<f64, Logical> {
        (x, y).into()
    }


    fn scene(others: &[Rect]) -> Scene {
        Scene { others: others.iter().map(|r| (*r, true)).collect(), outputs: vec![(out_rect(), out_rect())] }
    }

    /// A drag of a 300x200 frame from (x0, y0), pressed 150 points in and 14
    /// down, by (dx, dy) a step, one step every `ms`; each step's place.
    struct Drag {
        frame: Rect,
        st: Hold,
        pointer: Point<f64, Logical>,
        t: u32,
        s: Align,
        pass_key: bool,
    }

    impl Drag {
        fn new(x0: i32, y0: i32) -> Drag {
            let frame = r(x0, y0, 300, 200);
            let start = p(x0 as f64 + 150.0, y0 as f64 + 14.0);
            Drag { frame, st: Hold::default(), pointer: start, t: 1000, s: GAP0, pass_key: false }
        }

        fn step(&mut self, sc: &Scene, dx: f64, dy: f64, ms: u32) -> Point<i32, Logical> {
            self.pointer = p(self.pointer.x + dx, self.pointer.y + dy);
            self.t = self.t.wrapping_add(ms);
            let off = p(150.0, 14.0);
            let want = p(self.pointer.x - off.x, self.pointer.y - off.y);
            let at = aligned(want, self.frame, sc, &self.s, &mut self.st, self.pointer, self.t, off, self.pass_key);
            self.frame.loc = at;
            at
        }

        /// Steps of 1 point at 50 points a second; the x places.
        fn run_x(&mut self, sc: &Scene, n: usize, dir: f64) -> Vec<i32> {
            (0..n).map(|_| self.step(sc, dir, 0.0, 20).x).collect()
        }
    }

    /// The pointer's travel over which the window's x stayed at `x`.
    fn held_for(xs: &[i32], x: i32) -> usize {
        xs.iter().filter(|&&v| v == x).count().saturating_sub(1)
    }

    #[test]
    fn meeting_holds_for_the_hold_then_goes_on_without_catching_up() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(340, 150);
        let xs = d.run_x(&sc, 120, 1.0);
        // Its right edge at 700, touching (gap 0).
        assert_eq!(held_for(&xs, 400), 32, "{xs:?}");
        // On from the line, 32 behind the pointer for the rest.
        assert_eq!(*xs.last().unwrap(), 340 + 120 - 32);
        assert_eq!(d.st.slip(), (32.0, 0.0));
    }

    #[test]
    fn a_strip_gives_no_line_where_it_is_the_last_at_its_edge() {
        let (out, usable) = (out_rect(), r(0, 30, 1280, 690));
        // 80 kept at the bottom, the usable area ending there: the output's edge.
        assert_eq!(without_strip(out, usable, Edge::Bottom, 80), r(0, 30, 1280, 770));
        // Another piece's strip ends nearer to the windows: its line stays.
        assert_eq!(without_strip(out, usable, Edge::Bottom, 40), usable);
        assert_eq!(without_strip(out, r(70, 0, 1210, 800), Edge::Left, 70), out);
        assert_eq!(without_strip(out, r(0, 0, 1210, 800), Edge::Right, 70), out);
    }

    #[test]
    fn no_pull_a_window_near_a_line_stays_where_it_is() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(340, 150);
        let xs = d.run_x(&sc, 57, 1.0);
        assert_eq!(*xs.last().unwrap(), 397, "3 points from the line and not moved to it");
        // A step of 4 that would cross the line is cut at it.
        let mut d = Drag::new(340, 150);
        let xs: Vec<i32> = (0..16).map(|_| d.step(&sc, 4.0, 0.0, 20).x).collect();
        assert!(xs.contains(&396) && xs.contains(&400) && !xs.iter().any(|&x| x > 400 && x < 404), "{xs:?}");
    }

    #[test]
    fn every_meeting_edge_and_the_gap() {
        let other = r(500, 300, 200, 200);
        let sc = scene(&[other]);
        // My left edge to its right edge (700), moving left.
        let mut d = Drag::new(760, 320);
        let xs = d.run_x(&sc, 100, -1.0);
        assert_eq!(held_for(&xs, 700), 32, "{xs:?}");
        // My bottom to its top (300), moving down: a 300x200 frame at y 100.
        let mut d = Drag::new(480, 60);
        let ys: Vec<i32> = (0..100).map(|_| d.step(&sc, 0.0, 1.0, 20).y).collect();
        assert_eq!(held_for(&ys, 100), 32, "{ys:?}");
        // My top to its bottom (500), moving up.
        let mut d = Drag::new(480, 540);
        let ys: Vec<i32> = (0..100).map(|_| d.step(&sc, 0.0, -1.0, 20).y).collect();
        assert_eq!(held_for(&ys, 500), 32, "{ys:?}");
        // gap 1: one point short.
        let mut d = Drag::new(140, 320);
        d.s.gap = 1;
        let xs = d.run_x(&sc, 100, 1.0);
        assert_eq!(held_for(&xs, 199), 32, "{xs:?}");
    }

    #[test]
    fn no_hold_without_overlap_on_the_other_axis() {
        let sc = scene(&[r(700, 420, 300, 260)]);
        let mut d = Drag::new(340, 100); // y 100..300, wholly above
        let xs = d.run_x(&sc, 120, 1.0);
        assert_eq!(xs, (341..=460).collect::<Vec<_>>());
    }

    #[test]
    fn sharing_only_when_touching() {
        // A 300-wide window above one at x 700: its left edge passes 700.
        for (y0, holds) in [(220, true), (219, true), (221, false), (218, false), (215, false), (100, false)] {
            let sc = scene(&[r(700, 420, 300, 260)]);
            let mut d = Drag::new(640, y0); // bottom at y0 + 200
            let xs = d.run_x(&sc, 120, 1.0);
            assert_eq!(held_for(&xs, 700) == 32, holds, "y {y0}: {xs:?}");
        }
        // Right to right as well (its right edge at 1000, its left at 600).
        let sc = scene(&[r(600, 420, 400, 260)]);
        let mut d = Drag::new(640, 220);
        let xs = d.run_x(&sc, 120, 1.0);
        assert_eq!(held_for(&xs, 700), 32, "{xs:?}");
    }

    #[test]
    fn a_covered_edge_does_not_count() {
        // Wholly behind another: only the cover's own edge holds.
        let b = r(700, 120, 300, 260);
        let c = r(650, 80, 450, 350);
        let sc = scene(&[b, c]);
        let mut d = Drag::new(300, 150);
        let xs = d.run_x(&sc, 200, 1.0);
        assert_eq!(held_for(&xs, 350), 32, "{xs:?}");
        assert_eq!(held_for(&xs, 400), 0, "{xs:?}");
        // Its edge partly covered alongside: no hold there.
        let sc = scene(&[b, r(650, 80, 200, 150)]);
        let mut d = Drag::new(300, 150);
        let xs = d.run_x(&sc, 200, 1.0);
        assert_eq!(held_for(&xs, 400), 0, "{xs:?}");
        // A maximized window gives no line but covers.
        let sc = Scene { others: vec![(b, true), (r(0, 0, 1280, 800), false)], outputs: vec![(out_rect(), out_rect())] };
        let mut d = Drag::new(300, 150);
        let xs = d.run_x(&sc, 120, 1.0);
        assert_eq!(held_for(&xs, 400), 0, "{xs:?}");
    }

    #[test]
    fn the_screen_and_the_usable_area() {
        // The output's left side, moving left.
        let sc = scene(&[]);
        let mut d = Drag::new(30, 150);
        let xs = d.run_x(&sc, 80, -1.0);
        assert_eq!(held_for(&xs, 0), 32, "{xs:?}");
        assert_eq!(*xs.last().unwrap(), 30 - 80 + 32);
        // The usable area's bottom (a strip of 40), moving down.
        let usable = r(0, 0, 1280, 760);
        let sc = Scene { others: vec![], outputs: vec![(out_rect(), usable)] };
        let mut d = Drag::new(300, 520);
        let ys: Vec<i32> = (0..160).map(|_| d.step(&sc, 0.0, 1.0, 20).y).collect();
        assert_eq!(held_for(&ys, 560), 32, "{ys:?}");
        // And the output's bottom after it.
        assert!(ys.contains(&600) && held_for(&ys, 600) > 0, "{ys:?}");
    }

    #[test]
    fn an_edge_between_two_outputs_is_not_a_line() {
        let right = r(1280, 0, 1280, 800);
        let sc = Scene { others: vec![], outputs: vec![(out_rect(), out_rect()), (right, right)] };
        let mut d = Drag::new(940, 150);
        let xs = d.run_x(&sc, 80, 1.0);
        assert_eq!(held_for(&xs, 980), 0, "{xs:?}");
        // Where nothing joins (the second output lower down), it is.
        let lower = r(1280, 900, 1280, 800);
        let sc = Scene { others: vec![], outputs: vec![(out_rect(), out_rect()), (lower, lower)] };
        let mut d = Drag::new(940, 150);
        let xs = d.run_x(&sc, 80, 1.0);
        assert_eq!(held_for(&xs, 980), 32, "{xs:?}");
    }

    #[test]
    fn fast_passes_and_so_does_the_key() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        // 4 ms a point: 250 a second, not over the bound: holds.
        let mut d = Drag::new(340, 150);
        let xs: Vec<i32> = (0..120).map(|_| d.step(&sc, 1.0, 0.0, 4).x).collect();
        assert_eq!(held_for(&xs, 400), 32, "{xs:?}");
        // 3 ms a point: 333 a second: passes.
        let mut d = Drag::new(340, 150);
        let xs: Vec<i32> = (0..120).map(|_| d.step(&sc, 1.0, 0.0, 3).x).collect();
        assert_eq!(xs, (341..=460).collect::<Vec<_>>());
        // Alt held: passes at any speed.
        let mut d = Drag::new(340, 150);
        d.pass_key = true;
        let xs = d.run_x(&sc, 120, 1.0);
        assert_eq!(xs, (341..=460).collect::<Vec<_>>());
        // pass_speed 0: never by speed.
        let mut d = Drag::new(340, 150);
        d.s.pass_speed = 0.0;
        let xs: Vec<i32> = (0..120).map(|_| d.step(&sc, 1.0, 0.0, 1).x).collect();
        assert_eq!(held_for(&xs, 400), 32, "{xs:?}");
    }

    #[test]
    fn the_default_speed_is_between_what_macos_holds_and_what_it_passes() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        // Steps 40 ms apart, as a speed over time: 11 points is 275 a second.
        let drag = |step: f64| {
            let mut d = Drag::new(340, 150);
            (0..12).map(|_| d.step(&sc, step, 0.0, 40).x).collect::<Vec<_>>()
        };
        let xs = drag(11.0);
        assert!(xs.iter().filter(|&&x| x == 400).count() >= 2, "{xs:?}");
        // 14 points is 350 a second: passes, never on the line.
        let xs = drag(14.0);
        assert!(!xs.contains(&400), "{xs:?}");
    }

    #[test]
    fn speeding_up_during_the_hold_lets_go_where_it_is() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(340, 150);
        let mut xs = d.run_x(&sc, 70, 1.0); // held 10
        assert!(d.st.is_held(0));
        xs.extend((0..20).map(|_| d.step(&sc, 4.0, 0.0, 4).x)); // 1000 a second
        assert!(!d.st.is_held(0));
        // No jump at the let-go: once the speed reads fast it lets go where
        // it is, and the next step moves it by that step's travel.
        let i = (70..xs.len()).find(|&i| xs[i] != 400).unwrap();
        assert!(i < 75, "{xs:?}");
        assert_eq!(xs[i], 404, "{xs:?}");
    }

    #[test]
    fn stopping_on_the_line_and_starting_again_slowly_holds() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(340, 150);
        // Fast up to the line's neighbourhood, a pause, then slowly.
        for _ in 0..55 {
            d.step(&sc, 1.0, 0.0, 1);
        }
        d.step(&sc, 0.0, 0.0, 300);
        let xs = d.run_x(&sc, 60, 1.0);
        assert_eq!(held_for(&xs, 400), 32, "{xs:?}");
    }

    #[test]
    fn a_huge_jump_after_a_pause_is_slow_not_fast() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(340, 150);
        d.step(&sc, 1.0, 0.0, 20);
        // 200 ms later, 100 points at once: no recent sample, speed 0. It
        // reaches the line, uses the hold up at once, and goes on 32 behind.
        let x = d.step(&sc, 100.0, 0.0, 200).x;
        assert_eq!(x, 341 + 100 - 32);
        // 30 points at once after a pause, 20 past the line: held on it.
        let mut d = Drag::new(340, 150);
        d.step(&sc, 50.0, 0.0, 20); // 2500 a second, far from the line: free
        let x = d.step(&sc, 30.0, 0.0, 150).x;
        assert_eq!(x, 400);
        assert!(d.st.is_held(0));
    }

    #[test]
    fn travel_back_lets_go_at_once_and_nothing_is_owed() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(340, 150);
        d.run_x(&sc, 75, 1.0); // held 15
        let x = d.step(&sc, -1.0, 0.0, 20).x;
        assert_eq!(x, 399, "the window follows the pointer back at once");
        assert_eq!(d.st.slip(), (15.0, 0.0));
        // Forward again: the line holds again (an arrival).
        let xs = d.run_x(&sc, 60, 1.0);
        assert_eq!(held_for(&xs, 400), 32, "{xs:?}");
    }

    #[test]
    fn a_drag_that_starts_on_a_line_does_not_hold() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(400, 150);
        let xs = d.run_x(&sc, 40, 1.0);
        assert_eq!(xs, (401..=440).collect::<Vec<_>>());
        let mut d = Drag::new(400, 150);
        let xs = d.run_x(&sc, 40, -1.0);
        assert_eq!(xs, (360..=399).rev().collect::<Vec<_>>());
    }

    #[test]
    fn a_corner_holds_on_both_axes_each_on_its_own() {
        // Its right edge meets one window, its bottom the other's top.
        let sc = scene(&[r(700, 100, 300, 400), r(300, 400, 300, 200)]);
        let mut d = Drag::new(360, 160);
        let at: Vec<Point<i32, Logical>> = (0..80).map(|_| d.step(&sc, 1.0, 1.0, 20)).collect();
        // Both lines are 40 away: met at the same step, held 32, then on.
        assert_eq!(at[39], Point::from((400, 200)));
        assert_eq!(at[71], Point::from((400, 200)));
        assert_eq!(at[72], Point::from((401, 201)));
        assert_eq!(d.st.slip(), (32.0, 32.0));
    }

    #[test]
    fn one_step_across_two_lines_holds_at_the_first() {
        // Two windows whose left edges are 5 apart.
        let sc = scene(&[r(700, 120, 100, 100), r(705, 250, 100, 100)]);
        let mut d = Drag::new(300, 150);
        let x = d.step(&sc, 110.0, 0.0, 300).x; // after a pause: slow
        assert_eq!(x, 400);
        // Its hold used up, the next one holds.
        let xs = d.run_x(&sc, 70, 1.0);
        assert_eq!(held_for(&xs, 405), 32, "{xs:?}");
    }

    #[test]
    fn the_slip_never_leaves_the_press_point_more_than_a_hold_outside() {
        // Lines every 10 points along y: holds in a row, moving up.
        let others: Vec<Rect> = (0..30).map(|k| r(0, 300 - 10 * k - 1, 1280, 1)).collect();
        let sc = Scene { others: others.iter().map(|r| (*r, true)).collect(), outputs: vec![] };
        let mut d = Drag::new(400, 400);
        d.s.gap = 0;
        for _ in 0..600 {
            d.step(&sc, 0.0, -1.0, 20);
            let off = d.pointer.y - f64::from(d.frame.loc.y);
            assert!((-32.0 - 1e-9..=200.0 + 32.0 + 1e-9).contains(&off), "press point {off} from the frame's top");
        }
    }

    #[test]
    fn hold_zero_changes_nothing() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(340, 150);
        d.s.hold = 0.0;
        let xs = d.run_x(&sc, 120, 1.0);
        assert_eq!(xs, (341..=460).collect::<Vec<_>>());
    }

    #[test]
    fn the_speed() {
        let mut rc = Recent::default();
        assert_eq!(rc.speed(), 0.0);
        rc.push(0, p(0.0, 0.0));
        assert_eq!(rc.speed(), 0.0);
        for k in 1..=10u32 {
            rc.push(k * 10, p(k as f64, 0.0));
        }
        assert!((rc.speed() - 100.0).abs() < 1e-9, "{}", rc.speed());
        // After a pause of more than 100 ms: 0.
        rc.push(300, p(50.0, 0.0));
        assert_eq!(rc.speed(), 0.0);
        // The clock wrapping.
        let mut rc = Recent::default();
        rc.push(u32::MAX - 9, p(0.0, 0.0));
        rc.push(20, p(30.0, 0.0));
        assert!((rc.speed() - 1000.0).abs() < 1e-9, "{}", rc.speed());
        // Two samples in the same instant: over the shortest interval, 20 ms;
        // finite, never a division by 0.
        let mut rc = Recent::default();
        rc.push(500, p(0.0, 0.0));
        rc.push(500, p(2.0, 0.0));
        assert_eq!(rc.speed(), 100.0);
        rc.push(500, p(100.0, 0.0));
        assert_eq!(rc.speed(), 5000.0);
        // A careful start from rest: 2 points in 4 ms is 100 points a second.
        let mut rc = Recent::default();
        rc.push(500, p(0.0, 0.0));
        rc.push(504, p(2.0, 0.0));
        assert_eq!(rc.speed(), 100.0);
    }

    #[test]
    fn a_careful_start_next_to_a_line_holds() {
        // Pressed 8 points from the line (its right edge at 692, the line at
        // 700); a first motion of 4 points in 8 ms, then a point every 16 ms.
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(392, 150);
        d.st = Hold::pressed(d.pointer, 1000);
        let mut xs = vec![d.step(&sc, 4.0, 0.0, 8).x];
        xs.extend((0..60).map(|_| d.step(&sc, 1.0, 0.0, 16).x));
        assert_eq!(held_for(&xs, 400), 32, "{xs:?}");
    }

    #[test]
    fn a_first_motion_onto_a_line_is_not_fast() {
        // Pressed 4 points from the line; the first motion, 4 points in 8 ms
        // (500 a second but for the shortest interval), lands on it: held.
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(396, 150);
        d.st = Hold::pressed(d.pointer, 1000);
        assert_eq!(d.step(&sc, 4.0, 0.0, 8).x, 400);
        assert!(d.st.is_held(0));
        let xs: Vec<i32> = (0..60).map(|_| d.step(&sc, 1.0, 0.0, 16).x).collect();
        assert_eq!((xs[31], xs[32]), (400, 401), "{xs:?}");
    }

    #[test]
    fn a_still_pointer_stays_held() {
        // Slowly onto the line, or 10 points past it, then still for 300 ms
        // (a motion that goes nowhere), then on: 32 points of travel in all.
        for past in [0, 10] {
            let sc = scene(&[r(700, 120, 300, 260)]);
            let mut d = Drag::new(340, 150);
            d.run_x(&sc, 60 + past, 1.0);
            assert_eq!(d.step(&sc, 0.0, 0.0, 300).x, 400);
            let xs = d.run_x(&sc, 60, 1.0);
            assert_eq!((xs[31 - past], xs[32 - past]), (400, 401), "{past} past: {xs:?}");
        }
    }

    #[test]
    fn a_fast_drag_that_stops_on_a_line_goes_on_freely() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(340, 150);
        for _ in 0..60 {
            d.step(&sc, 1.0, 0.0, 1);
        }
        assert_eq!((d.frame.loc.x, d.st.is_held(0)), (400, false));
        d.step(&sc, 0.0, 0.0, 300);
        assert_eq!(d.run_x(&sc, 40, 1.0), (401..=440).collect::<Vec<_>>());
    }

    #[test]
    fn a_window_that_only_covers_gives_no_line() {
        let sc = Scene { others: vec![(r(700, 120, 300, 260), false)], outputs: vec![(out_rect(), out_rect())] };
        let mut d = Drag::new(340, 150);
        let xs = d.run_x(&sc, 120, 1.0);
        assert_eq!(xs, (341..=460).collect::<Vec<_>>());
    }

    #[test]
    fn a_covered_edge_on_the_same_side_does_not_count() {
        // Touching two windows whose left edges are at 700 and 660, the one
        // at 660 above the other and over its left edge.
        let sc = scene(&[r(700, 420, 500, 260), r(660, 420, 100, 260)]);
        let mut d = Drag::new(640, 220);
        let xs = d.run_x(&sc, 120, 1.0);
        assert_eq!(held_for(&xs, 660), 32, "{xs:?}");
        assert_eq!(held_for(&xs, 700), 0, "{xs:?}");
    }

    #[test]
    fn the_default_gap_is_between_windows_only() {
        // Meeting another window: 1 point short of it.
        let sc = scene(&[r(700, 120, 300, 260)]);
        let mut d = Drag::new(340, 150);
        d.s = Align::DEFAULT;
        let xs = d.run_x(&sc, 120, 1.0);
        assert_eq!(held_for(&xs, 399), 32, "{xs:?}");
        // From its other side, moving left to its right edge at 700.
        let mut d = Drag::new(760, 320);
        d.s = Align::DEFAULT;
        let xs = d.run_x(&scene(&[r(500, 300, 200, 200)]), 100, -1.0);
        assert_eq!(held_for(&xs, 701), 32, "{xs:?}");
        // The screen's side: on it.
        let sc = scene(&[]);
        let mut d = Drag::new(940, 150);
        d.s = Align::DEFAULT;
        let xs = d.run_x(&sc, 120, 1.0);
        assert_eq!(held_for(&xs, 980), 32, "{xs:?}");
    }

    #[test]
    fn a_jump_at_once_after_the_press_is_fast() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        // Pressed at 1000 ms; one motion of 200 points 1 ms later crosses
        // the line at 700 and is not held.
        let mut d = Drag::new(340, 150);
        d.st = Hold::pressed(d.pointer, 1000);
        assert_eq!(d.step(&sc, 200.0, 0.0, 1).x, 540);
        // The same jump 300 ms after the press is slow: held, then let go
        // in the same motion with no catch-up.
        let mut d = Drag::new(340, 150);
        d.st = Hold::pressed(d.pointer, 1000);
        assert_eq!(d.step(&sc, 200.0, 0.0, 300).x, 540 - 32);
    }

    #[test]
    fn values_from_the_control_socket() {
        assert_eq!(Align::new(32.0, 300.0, 1.0), Ok(Align::DEFAULT));
        assert_eq!(Align::new(32.0, 300.0, 0.0), Ok(GAP0));
        assert!(Align::new(-1.0, 300.0, 0.0).is_err());
        assert!(Align::new(201.0, 300.0, 0.0).is_err());
        assert!(Align::new(32.0, f64::NAN, 0.0).is_err());
        assert!(Align::new(32.0, 300.0, 0.5).is_err());
        assert!(Align::new(32.0, 300.0, 5.0).is_err());
    }

    // Resizing.

    /// A resize of a 300x200 frame at (340, 150) from `edges`, the pointer
    /// on the moving edges, by (dx, dy) a step at 50 points a second; the
    /// frame each step (asked, not committed).
    fn resize(sc: &Scene, edges: u32, n: usize, dx: f64, dy: f64) -> Vec<Rect> {
        resize_with(sc, &GAP0, edges, n, dx, dy, |_| (20, false))
    }

    /// The same with the settings given, and each step's time after the last
    /// (ms) and whether Alt is held at it.
    fn resize_with(sc: &Scene, s: &Align, edges: u32, n: usize, dx: f64, dy: f64, how: impl Fn(usize) -> (u32, bool)) -> Vec<Rect> {
        let start = r(340, 150, 300, 200);
        let mut st = Hold::default();
        let mut now = start;
        let mut t = 0u32;
        let (mut px, mut py) = (0.0, 0.0);
        let mut out = vec![];
        for k in 0..n {
            let (ms, pass_key) = how(k);
            px += dx;
            py += dy;
            t += ms;
            let (x0, x1) = (start.loc.x as f64, (start.loc.x + start.size.w) as f64);
            let (y0, y1) = (start.loc.y as f64, (start.loc.y + start.size.h) as f64);
            let want = p(if edges & 4 != 0 { x0 + px } else { x1 + px }, if edges & 1 != 0 { y0 + py } else { y1 + py });
            let e = aligned_edges(edges, want, now, sc, s, &mut st, p(px, py), t, pass_key);
            let (mut a, mut b) = (span(start, 0), span(start, 1));
            if edges & 4 != 0 { a.0 = e.x.round() as i32 } else if edges & 8 != 0 { a.1 = e.x.round() as i32 }
            if edges & 1 != 0 { b.0 = e.y.round() as i32 } else if edges & 2 != 0 { b.1 = e.y.round() as i32 }
            now = r(a.0, b.0, a.1 - a.0, b.1 - b.0);
            out.push(now);
        }
        out
    }

    #[test]
    fn a_resized_edge_holds_then_comes_back_under_the_pointer() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let fs = resize(&sc, 8, 120, 1.0, 0.0);
        let ends: Vec<i32> = fs.iter().map(|f| f.loc.x + f.size.w).collect();
        assert_eq!(held_for(&ends, 700), 32, "{ends:?}");
        // Then under the pointer again: 640 + 120.
        assert_eq!(*ends.last().unwrap(), 760);
        assert!(!ends.iter().any(|&e| e > 700 && e < 733), "a jump back under the pointer: {ends:?}");
    }

    #[test]
    fn each_edge_and_a_corner_resize() {
        let sc = scene(&[]);
        // Left edge to the screen's left side.
        let fs = resize(&sc, 4, 400, -1.0, 0.0);
        let lefts: Vec<i32> = fs.iter().map(|f| f.loc.x).collect();
        assert_eq!(held_for(&lefts, 0), 32, "{lefts:?}");
        // Top to the top, bottom to the bottom.
        let fs = resize(&sc, 1, 200, 0.0, -1.0);
        assert_eq!(held_for(&fs.iter().map(|f| f.loc.y).collect::<Vec<_>>(), 0), 32);
        let fs = resize(&sc, 2, 500, 0.0, 1.0);
        assert_eq!(held_for(&fs.iter().map(|f| f.loc.y + f.size.h).collect::<Vec<_>>(), 800), 32);
        // A corner: right and bottom, each on its own line.
        let sc = scene(&[r(700, 100, 300, 600), r(200, 400, 300, 200)]);
        let fs = resize(&sc, 8 | 2, 100, 1.0, 1.0);
        let ends: Vec<(i32, i32)> = fs.iter().map(|f| (f.loc.x + f.size.w, f.loc.y + f.size.h)).collect();
        assert_eq!(ends.iter().filter(|e| e.0 == 700).count() - 1, 32, "{ends:?}");
        assert_eq!(ends.iter().filter(|e| e.1 == 400).count() - 1, 32, "{ends:?}");
    }

    #[test]
    fn a_fast_resize_and_the_key_pass() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let ends = |fs: Vec<Rect>| fs.iter().map(|f| f.loc.x + f.size.w).collect::<Vec<i32>>();
        // 3 ms a point, 333 a second; then slowly with Alt held.
        let fast = ends(resize_with(&sc, &GAP0, 8, 120, 1.0, 0.0, |_| (3, false)));
        assert_eq!(fast, (641..=760).collect::<Vec<_>>());
        let alt = ends(resize_with(&sc, &GAP0, 8, 120, 1.0, 0.0, |_| (20, true)));
        assert_eq!(alt, (641..=760).collect::<Vec<_>>());
        // Alt pressed 10 points into the hold: under the pointer at once.
        let late = ends(resize_with(&sc, &GAP0, 8, 80, 1.0, 0.0, |k| (20, k >= 70)));
        assert_eq!((late[69], late[70]), (700, 711), "{late:?}");
    }

    #[test]
    fn a_resized_edge_stops_the_gap_short_of_a_window() {
        // Right edge to a left edge at 700, left edge to a right edge at 300.
        let sc = scene(&[r(700, 120, 300, 260), r(100, 120, 200, 260)]);
        let fs = resize_with(&sc, &Align::DEFAULT, 8, 120, 1.0, 0.0, |_| (20, false));
        assert_eq!(held_for(&fs.iter().map(|f| f.loc.x + f.size.w).collect::<Vec<_>>(), 699), 32);
        let fs = resize_with(&sc, &Align::DEFAULT, 4, 120, -1.0, 0.0, |_| (20, false));
        assert_eq!(held_for(&fs.iter().map(|f| f.loc.x).collect::<Vec<_>>(), 301), 32);
    }

    #[test]
    fn a_resize_step_longer_than_the_hold_goes_to_the_pointer() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        let end = |dx: f64| resize(&sc, 8, 1, dx, 0.0)[0].size.w + 340;
        assert_eq!(end(92.0), 700, "32 past the line: held");
        assert_eq!(end(93.0), 733, "33 past it: under the pointer");
    }

    #[test]
    fn a_resized_edge_travelling_back_stays_until_the_pointer_is_back() {
        let sc = scene(&[r(700, 120, 300, 260)]);
        // 70 forward (held 10), then 15 back: on the line until the pointer
        // is back at it, then following it.
        let start = r(340, 150, 300, 200);
        let mut st = Hold::default();
        let mut now = start;
        let mut px = 0.0;
        let mut t = 0;
        let mut seen = vec![];
        for dx in std::iter::repeat_n(1.0, 70).chain(std::iter::repeat_n(-1.0, 15)) {
            px += dx;
            t += 20;
            let e = aligned_edges(8, p(640.0 + px, 350.0), now, &sc, &GAP0, &mut st, p(px, 0.0), t, false);
            now = r(340, 150, e.x.round() as i32 - 340, 200);
            seen.push(e.x.round() as i32);
        }
        assert_eq!(&seen[70..80], &[700; 10], "{seen:?}");
        assert_eq!(seen[84], 695, "{seen:?}");
    }
}
