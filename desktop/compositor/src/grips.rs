//! Where a window's frame resizes it (T448; README, "Server frames" and "A
//! window's shape"; docs/window-frames.md): one pure function, `grip`, that
//! decides both the cursor shown over a point and the resize a press there
//! starts, from the window's outline (its rectangle and corner radius), its
//! bar, whether it may be resized, and the point.
//!
//! - **The band follows the outline a person sees.** A point outside the
//!   rounded outline (the design's continuous corner, `corners::sd_continuous`,
//!   the curve the shader cuts the window with) and less than `EDGE_BAND`
//!   points outside the window's rectangle is a grip. So the notch between
//!   the curve and the rectangle's corner is a grip, never the app's or the
//!   bar's; at the corner the band's outer side stays the rectangle's, so
//!   every point that was a grip before still is.
//! - **The diagonal reaches along each edge.** Within `reach` of a corner,
//!   measured along either edge from the rectangle's corner, the band gives
//!   the diagonal: `max(1.25 r, CORNER_MIN) + EDGE_BAND` (1.25 r is where the
//!   continuous curve leaves the edge), at most a third of the side, and at
//!   least the curve's own span, so that the notch is always diagonal.
//! - **Nothing inside the outline** (`INSIDE`, 0) but the bar's top
//!   `TOP_GRIP` points (in a corner zone, the diagonal): a shaped window's
//!   content reaches its edge, and a grip inside it would take presses from
//!   its controls.
//! - The values a person may want changed after trying them (the band, the
//!   reach, `INSIDE`) are said together in the README, "Where a window
//!   resizes"; they are not settings.
//! - A window that may not be resized (maximized) has no grips: its bar is
//!   the bar to its edges. Fullscreen has no frame at all (the caller's).

use smithay::utils::{Logical, Point, Rectangle};

use crate::{decorations::Part, state::EDGE_BAND};

/// The bar's top points that resize from the top edge.
pub const TOP_GRIP: f64 = 4.0;

/// How far inside the outline the grips begin, in points (T448: 0, the
/// owner's to change after trying it; macOS takes about 3 inside an edge).
/// Above 0 it takes presses from an app's controls at its edge.
pub const INSIDE: f64 = 0.0;

/// The least a corner's diagonal reaches along an edge before the band is
/// added, in points: a square window's corner zone is this plus the band.
pub const CORNER_MIN: f64 = 8.0;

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
pub fn grip(rect: Rectangle<i32, Logical>, radius: f64, bar: Option<Rectangle<i32, Logical>>, resizable: bool, p: Point<f64, Logical>) -> Option<Part> {
    let (w, h) = (rect.size.w as f64, rect.size.h as f64);
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let (x0, y0) = (rect.loc.x as f64, rect.loc.y as f64);
    let (x1, y1) = (x0 + w, y0 + h);
    if !(p.x >= x0 - EDGE_BAND && p.x < x1 + EDGE_BAND && p.y >= y0 - EDGE_BAND && p.y < y1 + EDGE_BAND) {
        return None;
    }
    let in_bar = bar.is_some_and(|b| inside(b, p));
    if !resizable {
        return in_bar.then_some(Part::Bar);
    }
    // Outside the outline (less `INSIDE`): outside the rectangle (half
    // open, as a pixel's place is), or in it and outside the curve (its
    // corner's notch).
    let (hx, hy) = (w / 2.0, h / 2.0);
    let r = radius.max(0.0).min(hx.min(hy));
    let in_rect = p.x >= x0 && p.x < x1 && p.y >= y0 && p.y < y1;
    let outside = !in_rect || crate::corners::sd_continuous(p.x - x0 - hx, p.y - y0 - hy, hx, hy, r) > -INSIDE;
    if !outside && !(in_bar && p.y < y0 + TOP_GRIP) {
        return in_bar.then_some(Part::Bar);
    }
    // The corner zones, along each side from the rectangle's corner.
    let m = hx.min(hy);
    let span = if r >= m { m } else { (1.25 * r).min(m) };
    let reach = |side: f64| ((1.25 * r).max(CORNER_MIN) + EDGE_BAND).min(side / 3.0).max(span);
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
    // A point outside the rectangle has the side it is out of (its zone
    // starts at the rectangle's edge); one in a notch is within the span
    // of both of its corner's sides, so the diagonal. Past the corner
    // zones, a side alone.
    (edges != 0).then_some(Part::Edges(edges))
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
        grip(win(), r, None, true, pt(x, y))
    }

    /// A server-framed window: the frame is `win()`, its bar the top 28.
    fn framed(x: f64, y: f64) -> Option<Part> {
        grip(win(), 10.0, Some(rect(X0 as i32, Y0 as i32, W as i32, 28)), true, pt(x, y))
    }

    /// The rounded outline's signed distance at a point of `win()`.
    fn sd(r: f64, x: f64, y: f64) -> f64 {
        sd_continuous(x - X0 - W / 2.0, y - Y0 - H / 2.0, W / 2.0, H / 2.0, r)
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

    /// The notch, between the curve and the rectangle's corner, is the
    /// diagonal grip at every corner: never the app's (shaped) nor the
    /// bar's (framed).
    #[test]
    fn the_notch_is_the_diagonal() {
        for ((cx, cy), (dx, dy), want) in CORNERS {
            for d in [0.5, 1.0, 2.0] {
                let (x, y) = (cx + dx * d, cy + dy * d);
                assert!(sd(10.0, x, y) > 0.0, "{x},{y} is in the notch");
                assert_eq!(shaped(10.0, x, y), Some(Part::Edges(want)), "shaped, the notch at {x},{y}");
                assert_eq!(framed(x, y), Some(Part::Edges(want)), "framed, the notch at {x},{y}");
            }
        }
    }

    /// One point inside the curve on each corner's diagonal is the
    /// window's: a shaped window's content (a control there gets its
    /// press), a framed window's content at the bottom.
    #[test]
    fn one_point_inside_the_curve() {
        // The curve crosses the diagonal at 12.5 (1 - 2^(-1/2^1.5)) from
        // the corner on each axis: 2.72 points at a radius of 10.
        let cross = 12.5 * (1.0 - 2f64.powf(-1.0 / 2f64.powf(1.5)));
        let deep = cross + 1.0 / 2f64.sqrt();
        for ((cx, cy), (dx, dy), want) in CORNERS {
            let (x, y) = (cx + dx * deep, cy + dy * deep);
            assert!((sd(10.0, x, y) + 1.0).abs() < 0.05, "{x},{y} is 1 point inside: {}", sd(10.0, x, y));
            assert_eq!(shaped(10.0, x, y), None, "shaped, 1 point inside the curve at {x},{y}");
            // (A framed window's top corners: 3.4 points down is in the
            // bar's top grip, and in the corner's reach, so the diagonal.)
            let framed_want = if dy > 0.0 { Some(Part::Edges(want)) } else { None };
            assert_eq!(framed(x, y), framed_want, "framed, 1 point inside the curve at {x},{y}");
            // And 0.2 point outside it, the diagonal.
            let (x, y) = (cx + dx * (cross - 0.15), cy + dy * (cross - 0.15));
            assert_eq!(shaped(10.0, x, y), Some(Part::Edges(want)), "shaped, just outside the curve at {x},{y}");
        }
    }

    /// Along the curve, on both sides of it: outside it the diagonal,
    /// inside it the window (the content, or the bar under the top grip).
    #[test]
    fn along_the_curve() {
        for r in [10.0, 24.0] {
            let e = 1.25 * r;
            for ((cx, cy), (dx, dy), want) in CORNERS {
                let mut seen = (0, 0);
                for i in 0..40 {
                    for j in 0..40 {
                        let (x, y) = (cx + dx * (i as f64 + 0.5) * e / 40.0, cy + dy * (j as f64 + 0.5) * e / 40.0);
                        let d = sd(r, x, y);
                        if d.abs() < 1e-6 {
                            continue;
                        }
                        let got = shaped(r, x, y);
                        if d > 0.0 {
                            seen.0 += 1;
                            assert_eq!(got, Some(Part::Edges(want)), "r {r}: outside the curve at {x},{y} (d {d})");
                        } else {
                            seen.1 += 1;
                            assert_eq!(got, None, "r {r}: inside the curve at {x},{y} (d {d}) is the window's");
                        }
                    }
                }
                assert!(seen.0 > 50 && seen.1 > 50, "both sides sampled: {seen:?}");
            }
        }
    }

    /// The diagonal reaches `max(1.25 r, 8) + 8` along each edge from the
    /// rectangle's corner, on both sides of each of the four corners; past
    /// it, the plain edge.
    #[test]
    fn the_reach_along_each_edge() {
        for (r, reach) in [(10.0, 20.5), (0.0, 16.0), (24.0, 38.0)] {
            for ((cx, cy), (dx, dy), want) in CORNERS {
                // Out of the vertical edge (x), along it (y); then out of
                // the horizontal edge (y), along it (x).
                let side_x = if dx > 0.0 { LEFT } else { RIGHT };
                let side_y = if dy > 0.0 { TOP } else { BOTTOM };
                for out in [0.5, 3.0, 7.5] {
                    let x = cx - dx * out;
                    let along = |l: f64| cy + dy * l;
                    assert_eq!(shaped(r, x, along(reach - 0.5)), Some(Part::Edges(want)), "r {r}: {out} out of the side, {} along", reach - 0.5);
                    assert_eq!(shaped(r, x, along(reach + 0.5)), Some(Part::Edges(side_x)), "r {r}: {out} out of the side, {} along", reach + 0.5);
                    let y = cy - dy * out;
                    let along = |l: f64| cx + dx * l;
                    assert_eq!(shaped(r, along(reach - 0.5), y), Some(Part::Edges(want)), "r {r}: {out} out of the top or bottom, {} along", reach - 0.5);
                    assert_eq!(shaped(r, along(reach + 0.5), y), Some(Part::Edges(side_y)), "r {r}: {out} out of the top or bottom, {} along", reach + 0.5);
                }
                // Past the band, nothing.
                assert_eq!(shaped(r, cx - dx * 8.5, cy + dy * 5.0), None, "r {r}: past the band");
            }
        }
    }

    /// A framed window: its bar's top points resize (the diagonal in a
    /// corner zone), the rest of the bar is the bar, the content is no
    /// frame's, and the band is outside.
    #[test]
    fn a_framed_window() {
        assert_eq!(framed(250.0, Y0 + 2.0), Some(Part::Edges(TOP)));
        assert_eq!(framed(X0 + 5.0, Y0 + 2.0), Some(Part::Edges(TOP | LEFT)), "the top grip in the corner zone");
        assert_eq!(framed(X1 - 5.0, Y0 + 2.0), Some(Part::Edges(TOP | RIGHT)), "the top grip in the corner zone");
        assert_eq!(framed(250.0, Y0 + 10.0), Some(Part::Bar));
        assert_eq!(framed(X0 + 3.0, Y0 + 10.0), Some(Part::Bar), "the bar inside the curve, beside the corner");
        assert_eq!(framed(250.0, Y0 + 100.0), None, "the content");
        assert_eq!(framed(X0 + 1.0, Y1 - 1.0), Some(Part::Edges(BOTTOM | LEFT)), "the bottom notch is not the content's");
        assert_eq!(framed(X0 - 3.0, 200.0), Some(Part::Edges(LEFT)));
        assert_eq!(framed(250.0, Y1 + 3.0), Some(Part::Edges(BOTTOM)));
    }

    /// A maximized window has no grips: its bar is the bar to its edges,
    /// and what is outside is nothing of it.
    #[test]
    fn a_maximized_window_has_no_grips() {
        let bar = Some(rect(X0 as i32, Y0 as i32, W as i32, 28));
        for (x, y) in [(X0 + 0.5, Y0 + 0.5), (250.0, Y0 + 1.0), (X0 + 10.0, Y0 + 2.0), (X1 - 0.5, Y0 + 0.5)] {
            assert_eq!(grip(win(), 0.0, bar, false, pt(x, y)), Some(Part::Bar), "the bar at {x},{y}");
        }
        for (x, y) in [(X0 - 3.0, 200.0), (250.0, Y1 + 3.0), (X0 - 3.0, Y0 - 3.0), (X0 + 0.5, Y1 - 0.5), (250.0, 200.0)] {
            assert_eq!(grip(win(), 0.0, bar, false, pt(x, y)), None, "nothing at {x},{y}");
            assert_eq!(grip(win(), 10.0, None, false, pt(x, y)), None, "a shaped one: nothing at {x},{y}");
        }
    }

    /// A shaped window with a larger radius: its notch is larger, and its
    /// diagonal reaches further.
    #[test]
    fn a_larger_radius() {
        assert_eq!(shaped(24.0, X0 + 3.0, Y0 + 3.0), Some(Part::Edges(TOP | LEFT)));
        assert_eq!(shaped(24.0, X1 - 4.0, Y1 - 4.0), Some(Part::Edges(BOTTOM | RIGHT)));
        assert_eq!(shaped(10.0, X0 + 3.5, Y0 + 3.5), None, "inside a radius of 10 there");
        assert_eq!(shaped(24.0, X0 + 36.0, Y0 - 3.0), Some(Part::Edges(TOP | LEFT)));
        assert_eq!(shaped(24.0, X0 + 40.0, Y0 - 3.0), Some(Part::Edges(TOP)));
        assert_eq!(shaped(10.0, X0 + 36.0, Y0 - 3.0), Some(Part::Edges(TOP)));
    }

    /// Windows too small for their corners, and every size: a point is a
    /// grip exactly when it is outside the outline and inside the band; a
    /// point outside an edge resizes from it; never two opposite edges; and
    /// the plain edge's middle is kept where a third of the side allows.
    #[test]
    fn every_size() {
        for (w, h) in [(1, 1), (2, 3), (5, 40), (16, 16), (19, 21), (20, 200), (40, 40), (64, 30), (300, 200)] {
            for r in [0.0f64, 4.0, 10.0, 24.0, 32.0] {
                let rc = rect(50, 50, w, h);
                let (x0, y0, x1, y1) = (50.0, 50.0, 50.0 + w as f64, 50.0 + h as f64);
                let (hx, hy) = (w as f64 / 2.0, h as f64 / 2.0);
                let rr = r.min(hx.min(hy));
                let n = 4;
                let (sx, sy) = ((w as f64 + 20.0) * n as f64, (h as f64 + 20.0) * n as f64);
                for i in 0..sx as i32 {
                    for j in 0..sy as i32 {
                        let (x, y) = (x0 - 10.0 + (i as f64 + 0.37) / n as f64, y0 - 10.0 + (j as f64 + 0.61) / n as f64);
                        let in_rect = x >= x0 && x < x1 && y >= y0 && y < y1;
                        let d = sd_continuous(x - x0 - hx, y - y0 - hy, hx, hy, rr);
                        if in_rect && d.abs() < 1e-6 {
                            continue;
                        }
                        let outside = !in_rect || d > 0.0;
                        let in_band = x >= x0 - EDGE_BAND && x < x1 + EDGE_BAND && y >= y0 - EDGE_BAND && y < y1 + EDGE_BAND;
                        let got = grip(rc, r, None, true, pt(x, y));
                        match got {
                            Some(Part::Edges(e)) => {
                                assert!(outside && in_band, "{w}x{h} r {r}: {x},{y} is a grip ({e}) inside the outline or past the band");
                                assert!(e & (LEFT | RIGHT) != LEFT | RIGHT && e & (TOP | BOTTOM) != TOP | BOTTOM, "{w}x{h} r {r}: {x},{y}: {e}");
                                assert!(x >= x0 || e & LEFT != 0, "{w}x{h} r {r}: {x},{y} left of it: {e}");
                                assert!(x < x1 || e & RIGHT != 0, "{w}x{h} r {r}: {x},{y} right of it: {e}");
                                assert!(y >= y0 || e & TOP != 0, "{w}x{h} r {r}: {x},{y} above it: {e}");
                                assert!(y < y1 || e & BOTTOM != 0, "{w}x{h} r {r}: {x},{y} below it: {e}");
                            }
                            None => assert!(!(outside && in_band), "{w}x{h} r {r}: {x},{y} outside the outline, in the band, and no grip"),
                            other => panic!("{w}x{h} r {r}: {x},{y}: {other:?}"),
                        }
                    }
                }
                // A side longer than twice its corners' span keeps a plain
                // edge in its middle.
                let m = hx.min(hy);
                let e = if rr >= m { m } else { (1.25 * rr).min(m) };
                if e < hx {
                    assert_eq!(grip(rc, r, None, true, pt(x0 + hx, y0 - 3.0)), Some(Part::Edges(TOP)), "{w}x{h} r {r}: the top's middle");
                }
                if e < hy {
                    assert_eq!(grip(rc, r, None, true, pt(x0 - 3.0, y0 + hy)), Some(Part::Edges(LEFT)), "{w}x{h} r {r}: the left's middle");
                }
            }
        }
    }

    /// A window too small for its corners: a square of 16 with a radius of
    /// 10 is a circle of 8; each half of a side is its corner's diagonal.
    #[test]
    fn a_small_window() {
        let rc = rect(0, 0, 16, 16);
        let g = |x: f64, y: f64| grip(rc, 10.0, None, true, pt(x, y));
        assert_eq!(g(8.0, 8.0), None, "its middle is the window's");
        assert_eq!(g(0.5, 0.5), Some(Part::Edges(TOP | LEFT)), "its notch");
        assert_eq!(g(4.0, -3.0), Some(Part::Edges(TOP | LEFT)));
        assert_eq!(g(12.0, -3.0), Some(Part::Edges(TOP | RIGHT)));
        assert_eq!(g(-3.0, 12.0), Some(Part::Edges(BOTTOM | LEFT)));
        assert_eq!(g(15.5, 15.5), Some(Part::Edges(BOTTOM | RIGHT)));
    }

    /// A window whose corner is at the screen's corner, where nothing
    /// outside it can be pointed at: its notch can still be taken, at each
    /// of the four corners of a 1280 by 800 screen.
    #[test]
    fn a_corner_at_the_screens_edge() {
        let (sw, sh) = (1280.0, 800.0);
        let at = [(rect(0, 0, 300, 200), (0.3, 0.3), TOP | LEFT), (rect(980, 0, 300, 200), (sw - 0.3, 0.3), TOP | RIGHT),
            (rect(980, 600, 300, 200), (sw - 0.3, sh - 0.3), BOTTOM | RIGHT), (rect(0, 600, 300, 200), (0.3, sh - 0.3), BOTTOM | LEFT)];
        for (rc, (x, y), want) in at {
            assert_eq!(grip(rc, 10.0, None, true, pt(x, y)), Some(Part::Edges(want)), "{rc:?} at {x},{y}");
        }
    }
}
