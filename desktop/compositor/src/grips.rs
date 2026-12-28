//! Where a window's frame resizes it (T448; README, "Where a window
//! resizes"; docs/window-frames.md; the study and the values' sources in
//! docs/proposals/resize-grips.md): one pure function, `grip`, that decides
//! both the cursor shown over a point and the resize a press there starts,
//! from the values in force (`Grips`), the window's outline (its rectangle
//! and corner radius), its bar, whether it may be resized, and the point.
//!
//! - **The band is measured from the outline a person sees**: the signed
//!   distance d to the rounded outline (the design's continuous corner,
//!   `corners::sd_continuous`, the curve the shader cuts the window with;
//!   positive outside). Along every edge, the bar's top included, a point
//!   with `-inside <= d <= out` resizes from that edge. A press there
//!   resizes even inside the window: the app gets no press and loses the
//!   pointer, as on macOS (measured on 27.0.1: about 3.5 outside and 3
//!   inside).
//! - **Each corner's square is its diagonal**: within `reach` of the
//!   rectangle's corner along both edges, a point resizes diagonally when
//!   `-corner_inside <= d <= out`, or when it is in the notch between the
//!   curve and the rectangle's corner (so the notch's tip, a corner pushed
//!   into the screen's corner, can always be taken). `reach` is
//!   `corner_reach` if set, else the curve's span (1.25 r) and at least
//!   `corner_min`; at most a third of the side, never less than the span.
//! - The values are the control socket's (`set_grips`, `grips`), so that
//!   the feel can be settled on a running session; `Grips::DEFAULT` holds
//!   the defaults.
//! - A window that may not be resized (maximized) has no grips: its bar is
//!   the bar to its edges. Fullscreen has no frame at all (the caller's).

use smithay::utils::{Logical, Point, Rectangle};

use crate::decorations::Part;

/// The values that place the grips, in points (README, "Where a window
/// resizes").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grips {
    /// How far outside the visible outline the band reaches, on every edge
    /// and round the curve.
    pub out: f64,
    /// How far inside the visible outline an edge's band reaches.
    pub inside: f64,
    /// How far inside the curve a corner's diagonal reaches.
    pub corner_inside: f64,
    /// Along each edge from the rectangle's corner, where the diagonal
    /// ends: None for the curve's span (1.25 r), at least `corner_min`.
    pub corner_reach: Option<f64>,
    /// With `corner_reach` None, the least reach (a small radius's).
    pub corner_min: f64,
}

impl Grips {
    /// The defaults (T448, docs/proposals/resize-grips.md): macOS 27's
    /// band as measured, `out` a half point wider for a trackpad;
    /// `corner_inside` 6, short of macOS's 7, so that our toolbar's end
    /// control keeps its presses; the diagonal over the whole curve.
    pub const DEFAULT: Grips = Grips { out: 4.0, inside: 3.0, corner_inside: 6.0, corner_reach: None, corner_min: 12.0 };
    pub const OUT_MAX: f64 = 16.0;
    pub const INSIDE_MAX: f64 = 12.0;
    pub const CORNER_INSIDE_MAX: f64 = 24.0;
    pub const REACH_MAX: f64 = 64.0;

    /// Values from the control socket, each from 0 to its maximum.
    pub fn new(out: f64, inside: f64, corner_inside: f64, corner_reach: Option<f64>, corner_min: f64) -> Result<Grips, String> {
        let within = |name: &str, v: f64, max: f64| {
            if v.is_finite() && (0.0..=max).contains(&v) { Ok(()) } else { Err(format!("{name} is a number of points from 0 to {max}")) }
        };
        within("out", out, Self::OUT_MAX)?;
        within("inside", inside, Self::INSIDE_MAX)?;
        within("corner_inside", corner_inside, Self::CORNER_INSIDE_MAX)?;
        if let Some(r) = corner_reach {
            within("corner_reach", r, Self::REACH_MAX)?;
        }
        within("corner_min", corner_min, Self::REACH_MAX)?;
        Ok(Grips { out, inside, corner_inside, corner_reach, corner_min })
    }
}

/// xdg_toplevel's resize edges.
const TOP: u32 = 1;
const BOTTOM: u32 = 2;
const LEFT: u32 = 4;
const RIGHT: u32 = 8;

fn inside(r: Rectangle<i32, Logical>, p: Point<f64, Logical>) -> bool {
    p.x >= r.loc.x as f64 && p.y >= r.loc.y as f64 && p.x < (r.loc.x + r.size.w) as f64 && p.y < (r.loc.y + r.size.h) as f64
}

/// What a point of a window's frame is: a resize from some edges, the bar,
/// or nothing of the frame's (the content, or outside the band).
/// `rect` is the window's outline's rectangle (a server frame's whole
/// frame, bar included; a shaped window's geometry), `radius` its corner
/// radius in points (bounded here by half the smaller side), `bar` the
/// bar's rectangle if it has one, `resizable` false while maximized.
pub fn grip(g: &Grips, rect: Rectangle<i32, Logical>, radius: f64, bar: Option<Rectangle<i32, Logical>>, resizable: bool, p: Point<f64, Logical>) -> Option<Part> {
    let (w, h) = (rect.size.w as f64, rect.size.h as f64);
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let (x0, y0) = (rect.loc.x as f64, rect.loc.y as f64);
    let (x1, y1) = (x0 + w, y0 + h);
    // The outline is inside the rectangle: nothing past `out` of it.
    if !(p.x >= x0 - g.out && p.x < x1 + g.out && p.y >= y0 - g.out && p.y < y1 + g.out) {
        return None;
    }
    let in_bar = bar.is_some_and(|b| inside(b, p));
    if !resizable {
        return in_bar.then_some(Part::Bar);
    }
    let (hx, hy) = (w / 2.0, h / 2.0);
    let r = radius.max(0.0).min(hx.min(hy));
    let d = crate::corners::sd_continuous(p.x - x0 - hx, p.y - y0 - hy, hx, hy, r);
    // Inside the rectangle (half open, as a pixel's place is).
    let in_rect = p.x >= x0 && p.x < x1 && p.y >= y0 && p.y < y1;
    // The corner squares, along each side from the rectangle's corner.
    let m = hx.min(hy);
    let span = if r >= m { m } else { (1.25 * r).min(m) };
    let reach = |side: f64| g.corner_reach.unwrap_or((1.25 * r).max(g.corner_min)).min(side / 3.0).max(span);
    let (rx, ry) = (reach(w), reach(h));
    let mut edges = 0;
    if p.x < x0 + rx {
        edges |= LEFT;
    } else if p.x >= x1 - rx {
        edges |= RIGHT;
    }
    if p.y < y0 + ry {
        edges |= TOP;
    } else if p.y >= y1 - ry {
        edges |= BOTTOM;
    }
    let corner = edges & (LEFT | RIGHT) != 0 && edges & (TOP | BOTTOM) != 0;
    let is_grip = if corner {
        // (Never less deep than an edge's band beside it.)
        (-g.corner_inside.max(g.inside)..=g.out).contains(&d) || (in_rect && d > 0.0)
    } else {
        (-g.inside..=g.out).contains(&d)
    };
    if !is_grip {
        return in_bar.then_some(Part::Bar);
    }
    if edges == 0 {
        // A side shorter than its band (a reach of a third of a tiny side):
        // the nearest edge.
        let near = [(p.x - x0, LEFT), (x1 - p.x, RIGHT), (p.y - y0, TOP), (y1 - p.y, BOTTOM)];
        edges = near.iter().min_by(|a, b| a.0.abs().total_cmp(&b.0.abs())).map_or(0, |n| n.1);
    }
    Some(Part::Edges(edges))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corners::sd_continuous;

    /// A window of 300 by 200 at (100, 100), as most checks use.
    const X0: f64 = 100.0;
    const Y0: f64 = 100.0;
    const W: f64 = 300.0;
    const H: f64 = 200.0;
    const X1: f64 = X0 + W;
    const Y1: f64 = Y0 + H;
    /// The design's window radius (FRAME_RADIUS, the kit's WINDOW_RADIUS).
    const R: f64 = 18.0;
    const D: Grips = Grips::DEFAULT;

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Logical> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    fn win() -> Rectangle<i32, Logical> {
        rect(X0 as i32, Y0 as i32, W as i32, H as i32)
    }

    fn pt(x: f64, y: f64) -> Point<f64, Logical> {
        (x, y).into()
    }

    /// A shaped window: no bar, resizable.
    fn shaped(r: f64, x: f64, y: f64) -> Option<Part> {
        grip(&D, win(), r, None, true, pt(x, y))
    }

    /// A server-framed window: the frame is `win()`, its bar at the top.
    fn framed(x: f64, y: f64) -> Option<Part> {
        grip(&D, win(), R, Some(rect(X0 as i32, Y0 as i32, W as i32, crate::decorations::BAR)), true, pt(x, y))
    }

    /// The rounded outline's signed distance at a point of `win()`.
    fn sd(r: f64, x: f64, y: f64) -> f64 {
        sd_continuous(x - X0 - W / 2.0, y - Y0 - H / 2.0, W / 2.0, H / 2.0, r)
    }

    /// Where the continuous curve of radius r crosses a corner's diagonal,
    /// from the rectangle's corner on each axis.
    fn cross(r: f64) -> f64 {
        1.25 * r * (1.0 - 2f64.powf(-1.0 / 2f64.powf(1.5)))
    }

    /// The four corners: the rectangle's corner, the direction into the
    /// window along x and y, and the diagonal's edges.
    type Corner = ((f64, f64), (f64, f64), u32);
    const CORNERS: [Corner; 4] = [
        ((X0, Y0), (1.0, 1.0), TOP | LEFT),
        ((X1, Y0), (-1.0, 1.0), TOP | RIGHT),
        ((X1, Y1), (-1.0, -1.0), BOTTOM | RIGHT),
        ((X0, Y1), (1.0, -1.0), BOTTOM | LEFT),
    ];

    /// Each edge's middle: a point on it, the way into the window, its bit.
    const MIDDLES: [Corner; 4] = [
        ((X0, Y0 + H / 2.0), (1.0, 0.0), LEFT),
        ((X1, Y0 + H / 2.0), (-1.0, 0.0), RIGHT),
        ((X0 + W / 2.0, Y0), (0.0, 1.0), TOP),
        ((X0 + W / 2.0, Y1), (0.0, -1.0), BOTTOM),
    ];

    /// Along each edge, the band runs from `inside` (3) inside the visible
    /// edge to `out` (4) outside it, to the half point on both sides of
    /// each limit; shaped and framed alike (the framed window's top is in
    /// its bar: the bar past the band).
    #[test]
    fn the_band_along_an_edge() {
        for ((ex, ey), (dx, dy), bit) in MIDDLES {
            // `depth`: points into the window (negative: out of it).
            let at = |depth: f64| (ex + dx * depth, ey + dy * depth);
            for depth in [-D.out + 0.25, -2.0, -0.25, 0.25, 1.5, D.inside - 0.25] {
                let (x, y) = at(depth);
                assert_eq!(shaped(R, x, y), Some(Part::Edges(bit)), "shaped, {depth} in from edge {bit}");
                assert_eq!(framed(x, y), Some(Part::Edges(bit)), "framed, {depth} in from edge {bit}");
            }
            let (x, y) = at(D.inside + 0.25);
            assert_eq!(shaped(R, x, y), None, "shaped, past the band inside edge {bit}");
            assert_eq!(framed(x, y), (bit == TOP).then_some(Part::Bar), "framed, past the band inside edge {bit}");
            for depth in [-D.out - 0.25, -5.0, -8.0] {
                let (x, y) = at(depth);
                assert_eq!(shaped(R, x, y), None, "shaped, {} out of edge {bit} is no grip", -depth);
                assert_eq!(framed(x, y), None, "framed, {} out of edge {bit} is no grip", -depth);
            }
        }
    }

    /// The owner's "way outside" (2026-12-22): 5 points outside an edge,
    /// anywhere along it, is no grip; inside a corner's square the band
    /// follows the curve, so 5 points outside the rectangle there is none
    /// either.
    #[test]
    fn five_points_outside_is_no_grip() {
        for t in 0..=60 {
            let f = t as f64 / 60.0;
            for (x, y) in [(X0 - 5.0, Y0 + f * H), (X1 + 5.0, Y0 + f * H), (X0 + f * W, Y0 - 5.0), (X0 + f * W, Y1 + 5.0)] {
                assert_eq!(shaped(R, x, y), None, "shaped, {x},{y}");
                assert_eq!(framed(x, y), None, "framed, {x},{y}");
                assert_eq!(shaped(10.0, x, y), None, "shaped r 10, {x},{y}");
            }
        }
    }

    /// The notch, between the curve and the rectangle's corner, is the
    /// diagonal at every corner, its tip included: never the app's (shaped)
    /// nor the bar's (framed).
    #[test]
    fn the_notch_is_the_diagonal() {
        for r in [10.0, R] {
            for ((cx, cy), (dx, dy), want) in CORNERS {
                for k in [0.02, 0.3, 0.6, 0.95] {
                    let t = k * cross(r);
                    // The tip of a right or bottom corner is the last point
                    // before the far side.
                    let (x, y) = (cx + dx * t.max(0.01), cy + dy * t.max(0.01));
                    assert!(sd(r, x, y) > 0.0, "{x},{y} is in the notch");
                    assert_eq!(shaped(r, x, y), Some(Part::Edges(want)), "shaped r {r}, the notch at {x},{y}");
                    if r == R {
                        assert_eq!(framed(x, y), Some(Part::Edges(want)), "framed, the notch at {x},{y}");
                    }
                }
            }
        }
        // The tip itself, at the top-left: the rectangle's corner point.
        assert_eq!(shaped(R, X0, Y0), Some(Part::Edges(TOP | LEFT)));
    }

    /// Across the curve, sampled over each corner's square: a point in the
    /// notch, or with d from `-corner_inside` to `out`, is the diagonal;
    /// deeper in, the window's; further out, nothing. Radius 18 and 10.
    #[test]
    fn across_the_curve() {
        for r in [10.0, R] {
            let reach = (1.25 * r).max(D.corner_min);
            for ((cx, cy), (dx, dy), want) in CORNERS {
                let mut seen = [0; 4];
                let n = 64;
                for i in 0..n {
                    for j in 0..n {
                        // From `out` outside the rectangle to `reach` in.
                        let a = -D.out + (i as f64 + 0.5) * (reach + D.out) / n as f64;
                        let b = -D.out + (j as f64 + 0.5) * (reach + D.out) / n as f64;
                        let (x, y) = (cx + dx * a, cy + dy * b);
                        let d = sd(r, x, y);
                        if (d + D.corner_inside).abs() < 1e-6 || (d - D.out).abs() < 1e-6 {
                            continue;
                        }
                        let notch = a >= 0.0 && b >= 0.0 && d > 0.0;
                        let got = shaped(r, x, y);
                        if notch || (-D.corner_inside..=D.out).contains(&d) {
                            seen[usize::from(d > 0.0)] += 1;
                            assert_eq!(got, Some(Part::Edges(want)), "r {r}: {a},{b} in from the corner (d {d})");
                        } else {
                            seen[2 + usize::from(d > 0.0)] += 1;
                            assert_eq!(got, None, "r {r}: {a},{b} in from the corner (d {d}) is no grip");
                        }
                    }
                }
                assert!(seen.iter().all(|&s| s > 20), "r {r}: each side of each limit sampled: {seen:?}");
            }
        }
    }

    /// The diagonal reaches the curve's span (1.25 r, at least 12) along
    /// each edge from the rectangle's corner, on both sides of each of the
    /// four corners, inside and outside the edge; past it, that edge alone.
    #[test]
    fn the_reach_along_each_edge() {
        for (r, reach) in [(R, 22.5), (10.0, 12.5), (4.0, 12.0), (0.0, 12.0)] {
            for ((cx, cy), (dx, dy), want) in CORNERS {
                let side_x = if dx > 0.0 { LEFT } else { RIGHT };
                let side_y = if dy > 0.0 { TOP } else { BOTTOM };
                // `depth` into the window (negative: out of it).
                for depth in [-3.5, -1.0, 1.0, 2.5] {
                    let x = cx + dx * depth;
                    let along = |l: f64| cy + dy * l;
                    assert_eq!(shaped(r, x, along(reach - 0.5)), Some(Part::Edges(want)), "r {r}: {depth} in from the side, {} along", reach - 0.5);
                    assert_eq!(shaped(r, x, along(reach + 0.5)), Some(Part::Edges(side_x)), "r {r}: {depth} in from the side, {} along", reach + 0.5);
                    let y = cy + dy * depth;
                    let along = |l: f64| cx + dx * l;
                    assert_eq!(shaped(r, along(reach - 0.5), y), Some(Part::Edges(want)), "r {r}: {depth} in from the top or bottom, {} along", reach - 0.5);
                    assert_eq!(shaped(r, along(reach + 0.5), y), Some(Part::Edges(side_y)), "r {r}: {depth} in from the top or bottom, {} along", reach + 0.5);
                }
            }
        }
    }

    /// Past the band, inside the window, is the window's: 3.5 points in
    /// from an edge, 6.5 inside the curve on a corner's diagonal.
    #[test]
    fn inside_past_the_band_is_the_windows() {
        for ((cx, cy), (dx, dy), _) in CORNERS {
            let deep = cross(R) + (D.corner_inside + 0.5) / 2f64.sqrt();
            let (x, y) = (cx + dx * deep, cy + dy * deep);
            assert!((sd(R, x, y) + D.corner_inside + 0.5).abs() < 0.3, "{x},{y}: {}", sd(R, x, y));
            assert_eq!(shaped(R, x, y), None, "shaped, {} inside the curve at {x},{y}", D.corner_inside + 0.5);
        }
        assert_eq!(shaped(R, X0 + 3.5, 200.0), None);
        assert_eq!(shaped(R, 250.0, Y1 - 3.5), None);
    }

    /// A framed window: its bar's top `inside` points resize (the diagonal
    /// in a corner's square), the rest of the bar is the bar, the content is
    /// no frame's.
    #[test]
    fn a_framed_window() {
        assert_eq!(framed(250.0, Y0 + 2.0), Some(Part::Edges(TOP)));
        assert_eq!(framed(250.0, Y0 + 3.5), Some(Part::Bar));
        assert_eq!(framed(X0 + 8.0, Y0 + 5.0), Some(Part::Edges(TOP | LEFT)), "the corner's square, inside the curve");
        assert_eq!(framed(X1 - 8.0, Y0 + 5.0), Some(Part::Edges(TOP | RIGHT)), "the corner's square, inside the curve");
        assert_eq!(framed(X0 + 16.0, Y0 + 16.0), Some(Part::Bar), "the bar past the corner's diagonal");
        assert_eq!(framed(250.0, Y0 + 10.0), Some(Part::Bar));
        assert_eq!(framed(250.0, Y0 + 100.0), None, "the content");
        assert_eq!(framed(X0 + 1.0, Y1 - 1.0), Some(Part::Edges(BOTTOM | LEFT)), "the bottom notch is not the content's");
        assert_eq!(framed(X0 - 3.0, 200.0), Some(Part::Edges(LEFT)));
        assert_eq!(framed(X0 + 2.0, 200.0), Some(Part::Edges(LEFT)));
        assert_eq!(framed(250.0, Y1 + 3.0), Some(Part::Edges(BOTTOM)));
    }

    /// A maximized window has no grips: its bar is the bar to its edges,
    /// and what is outside is nothing of it.
    #[test]
    fn a_maximized_window_has_no_grips() {
        let bar = Some(rect(X0 as i32, Y0 as i32, W as i32, crate::decorations::BAR));
        for (x, y) in [(X0 + 0.5, Y0 + 0.5), (250.0, Y0 + 1.0), (X0 + 10.0, Y0 + 2.0), (X1 - 0.5, Y0 + 0.5)] {
            assert_eq!(grip(&D, win(), 0.0, bar, false, pt(x, y)), Some(Part::Bar), "the bar at {x},{y}");
        }
        for (x, y) in [(X0 - 3.0, 200.0), (X0 + 1.0, 200.0), (250.0, Y1 + 3.0), (X0 - 3.0, Y0 - 3.0), (X0 + 0.5, Y1 - 0.5), (250.0, 200.0)] {
            assert_eq!(grip(&D, win(), 0.0, bar, false, pt(x, y)), None, "nothing at {x},{y}");
            assert_eq!(grip(&D, win(), R, None, false, pt(x, y)), None, "a shaped one: nothing at {x},{y}");
        }
    }

    /// Windows too small for their corners, and every size: a point is a
    /// grip exactly when the rule says (the corner's square deeper than an
    /// edge, the notch whole); a point outside an edge resizes from it;
    /// never two opposite edges.
    #[test]
    fn every_size() {
        for (w, h) in [(1, 1), (2, 3), (5, 40), (16, 16), (19, 21), (20, 200), (40, 40), (64, 30), (300, 200)] {
            for r in [0.0f64, 4.0, 10.0, R, 32.0] {
                let rc = rect(50, 50, w, h);
                let (x0, y0, x1, y1) = (50.0, 50.0, 50.0 + w as f64, 50.0 + h as f64);
                let (hx, hy) = (w as f64 / 2.0, h as f64 / 2.0);
                let rr = r.min(hx.min(hy));
                let m = hx.min(hy);
                let span = if rr >= m { m } else { (1.25 * rr).min(m) };
                let reach = |side: f64| (1.25 * rr).max(D.corner_min).min(side / 3.0).max(span);
                let (rx, ry) = (reach(w as f64), reach(h as f64));
                let n = 4;
                let (sx, sy) = ((w as f64 + 20.0) * n as f64, (h as f64 + 20.0) * n as f64);
                for i in 0..sx as i32 {
                    for j in 0..sy as i32 {
                        let (x, y) = (x0 - 10.0 + (i as f64 + 0.37) / n as f64, y0 - 10.0 + (j as f64 + 0.61) / n as f64);
                        let in_rect = x >= x0 && x < x1 && y >= y0 && y < y1;
                        let d = sd_continuous(x - x0 - hx, y - y0 - hy, hx, hy, rr);
                        let corner = (x < x0 + rx || x >= x1 - rx) && (y < y0 + ry || y >= y1 - ry);
                        let near = |v: f64| (d - v).abs() < 1e-6;
                        if near(0.0) || near(D.out) || near(-D.inside) || near(-D.corner_inside) {
                            continue;
                        }
                        let want = if corner { (-D.corner_inside..=D.out).contains(&d) || (in_rect && d > 0.0) } else { (-D.inside..=D.out).contains(&d) };
                        let got = grip(&D, rc, r, None, true, pt(x, y));
                        match got {
                            Some(Part::Edges(e)) => {
                                assert!(want, "{w}x{h} r {r}: {x},{y} (d {d}) is a grip ({e}) and should not be");
                                assert!(e != 0, "{w}x{h} r {r}: {x},{y}: no edge");
                                assert!(e & (LEFT | RIGHT) != LEFT | RIGHT && e & (TOP | BOTTOM) != TOP | BOTTOM, "{w}x{h} r {r}: {x},{y}: {e}");
                                assert!(x >= x0 || e & LEFT != 0, "{w}x{h} r {r}: {x},{y} left of it: {e}");
                                assert!(x < x1 || e & RIGHT != 0, "{w}x{h} r {r}: {x},{y} right of it: {e}");
                                assert!(y >= y0 || e & TOP != 0, "{w}x{h} r {r}: {x},{y} above it: {e}");
                                assert!(y < y1 || e & BOTTOM != 0, "{w}x{h} r {r}: {x},{y} below it: {e}");
                            }
                            None => assert!(!want, "{w}x{h} r {r}: {x},{y} (d {d}) should be a grip"),
                            other => panic!("{w}x{h} r {r}: {x},{y}: {other:?}"),
                        }
                    }
                }
            }
        }
    }

    /// A window too small for its corners: a square of 16 with a radius of
    /// 18 is a circle of 8 (a pill); each half of a side is its corner's
    /// diagonal, and its middle is the window's.
    #[test]
    fn a_small_window() {
        let rc = rect(0, 0, 16, 16);
        let g = |x: f64, y: f64| grip(&D, rc, R, None, true, pt(x, y));
        assert_eq!(g(8.0, 8.0), None, "its middle is the window's");
        assert_eq!(g(0.5, 0.5), Some(Part::Edges(TOP | LEFT)), "its notch");
        assert_eq!(g(4.0, -2.0), Some(Part::Edges(TOP | LEFT)));
        assert_eq!(g(12.0, -2.0), Some(Part::Edges(TOP | RIGHT)));
        assert_eq!(g(-2.0, 12.0), Some(Part::Edges(BOTTOM | LEFT)));
        assert_eq!(g(15.5, 15.5), Some(Part::Edges(BOTTOM | RIGHT)));
    }

    /// A window whose corner is at the screen's corner, where nothing
    /// outside it can be pointed at: its notch's tip can still be taken, at
    /// each of the four corners of a 1280 by 800 screen.
    #[test]
    fn a_corner_at_the_screens_corner() {
        let (sw, sh) = (1280.0, 800.0);
        let at = [(rect(0, 0, 300, 200), (0.0, 0.0), TOP | LEFT), (rect(980, 0, 300, 200), (sw - 0.01, 0.0), TOP | RIGHT),
            (rect(980, 600, 300, 200), (sw - 0.01, sh - 0.01), BOTTOM | RIGHT), (rect(0, 600, 300, 200), (0.0, sh - 0.01), BOTTOM | LEFT)];
        for (rc, (x, y), want) in at {
            assert_eq!(grip(&D, rc, R, None, true, pt(x, y)), Some(Part::Edges(want)), "{rc:?} at {x},{y}");
        }
    }

    /// A window flush with the screen's edge, whose band outside is off the
    /// screen, keeps the band inside it along that whole edge.
    #[test]
    fn a_window_flush_with_the_screens_edge() {
        let rc = rect(0, 100, 300, 200);
        for y in [140.0, 200.0, 260.0] {
            for x in [0.0, 1.0, 2.5] {
                assert_eq!(grip(&D, rc, R, None, true, pt(x, y)), Some(Part::Edges(LEFT)), "{x},{y}");
            }
        }
    }

    /// Each value moves its line, and only its line.
    #[test]
    fn the_values_move_the_lines() {
        let with = |g: Grips, x: f64, y: f64| grip(&g, win(), R, None, true, pt(x, y));
        let mid = Y0 + H / 2.0;
        let g = Grips { out: 8.0, ..D };
        assert_eq!(with(g, X0 - 7.5, mid), Some(Part::Edges(LEFT)));
        assert_eq!(with(D, X0 - 7.5, mid), None);
        let g = Grips { inside: 0.0, ..D };
        assert_eq!(with(g, X0 + 0.5, mid), None, "inside 0: the window's at once");
        assert_eq!(with(g, X0 - 0.5, mid), Some(Part::Edges(LEFT)));
        let g = Grips { inside: 6.0, ..D };
        assert_eq!(with(g, X0 + 5.5, mid), Some(Part::Edges(LEFT)));
        let deep = cross(R) + 4.0 / 2f64.sqrt();
        assert_eq!(with(D, X0 + deep, Y0 + deep), Some(Part::Edges(TOP | LEFT)), "4 inside the curve");
        let g = Grips { corner_inside: 2.0, ..D };
        assert_eq!(with(g, X0 + deep, Y0 + deep), None, "corner_inside 2: 4 inside the curve is the window's");
        let g = Grips { corner_reach: Some(30.0), ..D };
        assert_eq!(with(g, X0 + 29.5, Y0 - 1.0), Some(Part::Edges(TOP | LEFT)));
        assert_eq!(with(D, X0 + 29.5, Y0 - 1.0), Some(Part::Edges(TOP)));
        let g = Grips { corner_min: 20.0, ..D };
        assert_eq!(grip(&g, win(), 0.0, None, true, pt(X0 + 19.5, Y0 - 1.0)), Some(Part::Edges(TOP | LEFT)));
        assert_eq!(grip(&D, win(), 0.0, None, true, pt(X0 + 19.5, Y0 - 1.0)), Some(Part::Edges(TOP)));
    }

    /// The control socket's values: in range, or refused with the range.
    #[test]
    fn values_out_of_range_are_refused() {
        assert_eq!(Grips::new(4.0, 3.0, 6.0, None, 12.0), Ok(D));
        assert!(Grips::new(0.0, 0.0, 0.0, Some(0.0), 0.0).is_ok());
        for (g, name) in [
            (Grips::new(-1.0, 3.0, 6.0, None, 12.0), "out"),
            (Grips::new(16.5, 3.0, 6.0, None, 12.0), "out"),
            (Grips::new(4.0, 12.5, 6.0, None, 12.0), "inside"),
            (Grips::new(4.0, 3.0, f64::NAN, None, 12.0), "corner_inside"),
            (Grips::new(4.0, 3.0, 6.0, Some(65.0), 12.0), "corner_reach"),
            (Grips::new(4.0, 3.0, 6.0, None, -2.0), "corner_min"),
        ] {
            assert!(g.as_ref().is_err_and(|e| e.starts_with(name)), "{name}: {g:?}");
        }
    }

    /// Our framework's controls nearest a window's top corners keep their
    /// presses at the defaults: the window's lights, and a toolbar's
    /// control at its end, 8 points (`TOOLBAR_INSET`) from the top and
    /// from the end edge, at each control size, read from the framework's
    /// own sources so that a change there that would put a control under
    /// the corner's diagonal fails here (the desktop workflow runs on a
    /// change of those files). Each control's outline is its continuous
    /// corner; every point of it is sampled.
    #[test]
    fn our_controls_keep_their_presses() {
        let context = include_str!("../../../kit/packages/components/src/window-context.ts");
        let scale = include_str!("../../../kit/packages/components/src/scale.ts");
        let number = |text: &str, key: &str| -> f64 {
            let at = text.find(key).unwrap_or_else(|| panic!("{key} not found in the framework's source"));
            let rest = &text[at + key.len()..];
            let digits: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            digits.parse().unwrap_or_else(|_| panic!("{key}: no number after it"))
        };
        let window_radius = number(context, "export const WINDOW_RADIUS =");
        let inset = number(context, "export const TOOLBAR_INSET =");
        assert_eq!(window_radius, R, "the framework's window radius is the frame's");
        let mut least = f64::MAX;
        for size in ["small: {", "regular: {", "large: {"] {
            let at = scale.find(size).unwrap_or_else(|| panic!("{size} not found in scale.ts"));
            let line = &scale[at..scale[at..].find('}').map_or(scale.len(), |e| at + e)];
            let (height, radius) = (number(line, "height:"), number(line, "radius:"));
            // The control at the end (top-right) and the first light (its
            // centre on the bar's middle, radius 6) at the start (top-left).
            let bar = height + 2.0 * inset;
            // Each shape: its top-left corner, its size, its corner radius.
            type Shape = ((f64, f64), (f64, f64), f64);
            let shapes: [Shape; 2] = [((X1 - inset - height, Y0 + inset), (height, height), radius), ((X0 + bar / 2.0 - 6.0, Y0 + bar / 2.0 - 6.0), (12.0, 12.0), 6.0)];
            for ((sx, sy), (sw, sh), sr) in shapes {
                let n = 96;
                for i in 0..=n {
                    for j in 0..=n {
                        let (x, y) = (sx + sw * i as f64 / n as f64, sy + sh * j as f64 / n as f64);
                        if sd_continuous(x - sx - sw / 2.0, y - sy - sh / 2.0, sw / 2.0, sh / 2.0, sr) > 0.0 {
                            continue;
                        }
                        least = least.min(-sd(R, x, y) - D.corner_inside.max(D.inside));
                        assert_eq!(shaped(R, x, y), None, "{size} a control's point {x},{y} ({} inside the window) is under a grip", -sd(R, x, y));
                    }
                }
            }
        }
        // The clearance the study measured: 1.3 points at the defaults.
        assert!(least > 1.0, "our controls are {least} points clear of the corner's diagonal");
    }
}
