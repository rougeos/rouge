//! The desktop's rounded corners (T431; kit/docs/screen-corners.md, the
//! canvas's "black bar" desktop): the wallpaper, the windows and the pieces
//! of the desktop in an area of their own, its corners rounded with the
//! design's continuous curve, black outside them.
//!
//! - **The area** is the output less the space reserved at its top edge
//!   (the bar), and less what lies beside its end edge while that is in
//!   (edge.rs): its other sides are the output's, so a strip or a dock
//!   at the bottom is inside it and cut by its bottom corners. With nothing
//!   reserved at the top it is the whole output.
//! - **Drawn as black over the scene**, not as a clip of it: one small
//!   picture a round corner, in the output's own pixels, each pixel black
//!   with an alpha of one less the rounded rectangle's coverage there. Over
//!   what is under it that is the picture a clip gives (what is under it,
//!   times the coverage), on pixman and OpenGL ES alike, at any scale. The
//!   coverage is the one render.rs's shader cuts a window with
//!   (`sd_continuous`, the same formula and anti-aliasing; a unit check
//!   holds the two together).
//! - **Where in the scene** (render.rs, `content`): above the windows, their
//!   shadows, the bottom and background layers and the top layer's other
//!   surfaces; under the overlay layer, the top layer's surfaces that
//!   reserve space at the top edge (the bar, and its popups), and the
//!   pointer. Over a full-screen front window too (T1639), the top two hung
//!   from the bar as far as it is down (full_screen_bar.rs), else at the
//!   screen's top; none there while a game has game mode, so that its pictures
//!   may go to the screen as they are.
//! - **On by default**, all four, at the windows' radius (`FRAME_RADIUS`;
//!   the owner, 2026-12-28). A radius of 0 is off: no element at all. Set on
//!   a running session with the control socket's `set_desktop_corners`;
//!   there is no session configuration for it yet (the desktop's settings,
//!   when they exist).
//! - **Input is unchanged** by a corner: a press in its black reaches what is
//!   under it.
//!
//! The pictures are made once for a radius and a scale, and kept: the same
//! buffers frame after frame, so that the damage tracker draws them again
//! only where something under them changed. They are moved as the area's
//! edge moves.

use std::cell::RefCell;

use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    utils::{Logical, Physical, Rectangle, Transform},
};

use smithay::wayland::shell::wlr_layer::{Anchor, ExclusiveZone, LayerSurfaceCachedState};

use crate::{decorations::FRAME_RADIUS, render::RoundClip, screens::ScreenId};

/// The largest radius, in points.
pub const RADIUS_MAX: u32 = 64;

/// The setting and the pictures made for it.
pub struct DesktopCorners {
    /// The radius in points; 0: off.
    pub radius: u32,
    /// Only the area's top two corners are round.
    pub top_only: bool,
    /// The pictures last made, with what they were made for.
    made: RefCell<Option<Made>>,
    /// How many times pictures were made (the checks that they are kept).
    pub makes: std::cell::Cell<u64>,
}

impl Default for DesktopCorners {
    fn default() -> DesktopCorners {
        DesktopCorners { radius: FRAME_RADIUS, top_only: false, made: Default::default(), makes: Default::default() }
    }
}

struct Made {
    /// The radius, how far along the sides the curve reaches (less in an area
    /// smaller than it needs), a square's side, and whether only the top's.
    key: (u64, u64, i32, bool),
    pictures: Vec<MemoryRenderBuffer>,
}

/// A round corner's picture and the output pixels it is drawn on.
#[derive(Clone)]
pub struct Piece {
    pub at: Rectangle<i32, Physical>,
    pub buf: MemoryRenderBuffer,
}

impl DesktopCorners {
    /// Which corners are round: top-left, top-right, bottom-right,
    /// bottom-left.
    pub fn corners(&self) -> [bool; 4] {
        [true, true, !self.top_only, !self.top_only]
    }

    /// "all" or "top", as the control socket says it.
    pub fn which(&self) -> &'static str {
        if self.top_only { "top" } else { "all" }
    }

    /// The pictures for the area `area` (output pixels) at `scale`: none
    /// when off. Made again only when the scale, the radius or the corners
    /// changed, or the area to one too small for the curve.
    pub fn pieces(&self, area: Rectangle<i32, Physical>, scale: f64) -> Vec<Piece> {
        if self.radius == 0 || area.is_empty() {
            return Vec::new();
        }
        let radius = self.radius as f64 * scale;
        let clip = RoundClip { rect: area, radius, corners: self.corners(), dim: 0.0 };
        let squares = clip.squares();
        let Some(side) = squares.first().map(|s| s.size.w) else { return Vec::new() };
        let reach = (1.25 * radius).min(area.size.w.min(area.size.h) as f64 / 2.0);
        let key = (radius.to_bits(), reach.to_bits(), side, self.top_only);
        let mut made = self.made.borrow_mut();
        if made.as_ref().is_none_or(|m| m.key != key) {
            *made = Some(Made { key, pictures: squares.iter().map(|at| picture(&clip, *at)).collect() });
            self.makes.set(self.makes.get() + 1);
        }
        let pictures = made.iter().flat_map(|m| m.pictures.iter().cloned());
        squares.into_iter().zip(pictures).map(|(at, buf)| Piece { at, buf }).collect()
    }
}

impl crate::state::Comp {
    /// The points reserved at the output's top edge: where the corners'
    /// area starts (0 with nothing reserved there: the whole output).
    pub fn corners_top(&self, screen: ScreenId) -> i32 {
        (self.usable_rect(screen).loc.y - self.output_rect(screen).loc.y).max(0)
    }

    /// What the control socket's `desktop_corners` answers: the setting,
    /// the area in points, whether the corners are drawn now (not under a
    /// full-screen window), and each square's side in the output's pixels
    /// at its scale (so that a picture of exactly them can be cropped).
    pub fn corners_report(&self) -> serde_json::Value {
        let screen = self.main_screen();
        let d = &self.screens[screen].desktop_corners;
        let out = self.output_rect(screen);
        let is_full = self.mode_front_fullscreen(screen);
        // Over a full screen window the area starts at the screen's top, or under the bar as far
        // as it is down (full_screen_bar.rs).
        let top = if is_full { self.bar_down(screen).map_or(0, |(down, _)| down.round() as i32) } else { self.corners_top(screen) };
        let a = area(out, top, self.edge.at().round() as i32);
        let scale = self.screens[screen].output.current_scale().fractional_scale();
        let r = d.radius as f64 * scale;
        let (w, h) = ((a.size.w as f64 * scale).round(), (a.size.h as f64 * scale).round());
        let m = w.min(h) / 2.0;
        let side = if d.radius == 0 { 0 } else { (((1.25 * r.min(m)).min(m).ceil() as i64) + 1).min((w / 2.0) as i64).min((h / 2.0) as i64) };
        serde_json::json!({
            "radius": d.radius,
            "corners": d.which(),
            "area": {"x": a.loc.x, "y": a.loc.y, "width": a.size.w, "height": a.size.h},
            "drawn": d.radius > 0 && !(is_full && self.game.on().is_some()),
            "square_px": side,
            "made": d.makes.get(),
            "scale": scale,
            "radius_max": RADIUS_MAX,
        })
    }
}

/// Whether a layer surface reserves space at the output's top edge, the
/// rule state.rs's zones use: an exclusive zone of more than 0, anchored to
/// the top edge alone or to it and both sides. Such a surface (the bar) is
/// drawn above the corners, and what it reserves is where the area starts.
pub fn reserves_top(st: &LayerSurfaceCachedState) -> bool {
    let a = st.anchor;
    matches!(st.exclusive_zone, ExclusiveZone::Exclusive(n) if n > 0) && (a == Anchor::TOP || a == Anchor::TOP | Anchor::LEFT | Anchor::RIGHT)
}

/// The area: the output (`out`, its own origin at 0, 0) less `top` points
/// reserved at its top edge, and `end` that lie beside its end edge.
pub fn area(out: Rectangle<i32, Logical>, top: i32, end: i32) -> Rectangle<i32, Logical> {
    let (w, h) = (out.size.w.max(0), out.size.h.max(0));
    let (top, end) = (top.clamp(0, h), end.clamp(0, w));
    Rectangle::new((0, top).into(), (w - end, h - top).into())
}

/// The black outside the rounded rectangle `clip` in the square `at`,
/// premultiplied ARGB (each pixel's alpha one less the coverage at its
/// centre).
fn picture(clip: &RoundClip, at: Rectangle<i32, Physical>) -> MemoryRenderBuffer {
    let (w, h) = (at.size.w.max(0) as usize, at.size.h.max(0) as usize);
    let mut px = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let c = coverage(clip, at.loc.x as f64 + x as f64 + 0.5, at.loc.y as f64 + y as f64 + 0.5);
            // Argb8888 in memory: B, G, R, A; black premultiplied is all
            // zero but its alpha.
            px[(y * w + x) * 4 + 3] = ((1.0 - c) * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (w as i32, h as i32), 1, Transform::Normal, None)
}

/// How much of the pixel centred at (`x`, `y`) (output pixels) the rounded
/// rectangle covers, from 0 to 1: the shader's `sd_continuous` and its
/// anti-aliasing (render.rs, `ROUND_FRAG`), in 64 bits.
pub fn coverage(clip: &RoundClip, x: f64, y: f64) -> f64 {
    let r = clip.rect;
    let (hx, hy) = (r.size.w as f64 * 0.5, r.size.h as f64 * 0.5);
    let (cx, cy) = (x - r.loc.x as f64 - hx, y - r.loc.y as f64 - hy);
    let on = match (cx < 0.0, cy < 0.0) {
        (true, true) => clip.corners[0],
        (false, true) => clip.corners[1],
        (false, false) => clip.corners[2],
        (true, false) => clip.corners[3],
    };
    let d = if on { sd_continuous(cx, cy, hx, hy, clip.radius.min(hx.min(hy))) } else { (cx.abs() - hx).max(cy.abs() - hy) };
    (0.5 - d).clamp(0.0, 1.0)
}

/// The signed distance from (`px`, `py`) (from the rectangle's centre) to
/// a rounded rectangle of half sides `hx`, `hy` and nominal radius `r`: the
/// design's continuous corner, a quarter superellipse of 1.25 r with
/// exponent 2^1.5, or of the half shorter side with exponent 2.1435 once
/// the corner reaches it (a pill).
pub fn sd_continuous(px: f64, py: f64, hx: f64, hy: f64, r: f64) -> f64 {
    let m = hx.min(hy);
    let pill = r >= m;
    let e = if pill { m } else { (1.25 * r).min(m) };
    let n = if pill { 2.14354693 } else { 2.82842712 };
    let (qx, qy) = (hx - px.abs(), hy - py.abs());
    let (vx, vy) = (e - qx, e - qy);
    if vx <= 0.0 || vy <= 0.0 || e <= 0.0 {
        return (-qx).max(-qy);
    }
    let (ax, ay) = (vx / e, vy / e);
    let f = (ax.powf(n) + ay.powf(n)).powf(1.0 / n);
    let (gx, gy) = ((ax / f).powf(n - 1.0), (ay / f).powf(n - 1.0));
    e * (f - 1.0) / (gx * gx + gy * gy).sqrt().max(1e-6)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(w: i32, h: i32, r: f64) -> RoundClip {
        RoundClip { rect: Rectangle::new((0, 0).into(), (w, h).into()), radius: r, corners: [true; 4], dim: 0.0 }
    }

    /// The shader's formula, as ROUND_FRAG writes it, in 32 bits as GLSL
    /// computes it: the two agree to well under a level of 255.
    fn shader_coverage(c: &RoundClip, x: f32, y: f32) -> f32 {
        let r = c.rect;
        let (hx, hy) = (r.size.w as f32 * 0.5, r.size.h as f32 * 0.5);
        let (cx, cy) = (x - r.loc.x as f32 - hx, y - r.loc.y as f32 - hy);
        let rad = (c.radius as f32).min(hx.min(hy));
        let m = hx.min(hy);
        let pill = rad >= m;
        let e = if pill { m } else { (1.25 * rad).min(m) };
        let n: f32 = if pill { 2.143_547 } else { 2.828_427 };
        let (qx, qy) = (hx - cx.abs(), hy - cy.abs());
        let (vx, vy) = (e - qx, e - qy);
        let d = if vx <= 0.0 || vy <= 0.0 || e <= 0.0 {
            (-qx).max(-qy)
        } else {
            let (ax, ay) = (vx / e, vy / e);
            let f = (ax.powf(n) + ay.powf(n)).powf(1.0 / n);
            let (gx, gy) = ((ax / f).powf(n - 1.0), (ay / f).powf(n - 1.0));
            e * (f - 1.0) / (gx * gx + gy * gy).sqrt().max(1e-6)
        };
        (0.5 - d).clamp(0.0, 1.0)
    }

    #[test]
    fn the_coverage_is_the_shaders() {
        for (w, h, r) in [(1280, 767, 16.0 * 1.75), (2560, 1600, 32.0), (100, 40, 40.0), (1280, 800, 10.0)] {
            let c = clip(w, h, r);
            let mut worst = 0f64;
            for y in 0..(r as i32 * 2).min(h) {
                for x in 0..(r as i32 * 2).min(w) {
                    let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
                    worst = worst.max((coverage(&c, fx, fy) - shader_coverage(&c, fx as f32, fy as f32) as f64).abs());
                }
            }
            assert!(worst < 0.5 / 255.0, "{w}x{h} r {r}: {worst}");
        }
    }

    #[test]
    fn inside_is_clear_outside_is_black_and_the_edge_is_between() {
        let c = clip(400, 300, 20.0);
        // The corner's own pixel is outside the curve; the middle is in.
        assert_eq!(coverage(&c, 0.5, 0.5), 0.0);
        assert_eq!(coverage(&c, 200.5, 150.5), 1.0);
        // Along an edge away from the corners: covered.
        assert_eq!(coverage(&c, 200.5, 0.5), 1.0);
        // On the diagonal, somewhere it is between.
        assert!((0..25).any(|i| {
            let v = coverage(&c, i as f64 + 0.5, i as f64 + 0.5);
            v > 0.0 && v < 1.0
        }));
        // A square corner is covered to its own pixel.
        let top = RoundClip { corners: [true, true, false, false], ..c };
        assert_eq!(coverage(&top, 0.5, 299.5), 1.0);
        assert_eq!(coverage(&top, 0.5, 0.5), 0.0);
    }

    #[test]
    fn pieces_are_the_round_corners_squares_made_once() {
        let d = DesktopCorners { radius: 16, ..Default::default() };
        let area = Rectangle::new((0, 33).into(), (1280, 767).into());
        let p = d.pieces(area, 1.0);
        assert_eq!(p.len(), 4);
        // 1.25 r and a pixel.
        assert!(p.iter().all(|p| p.at.size == (21, 21).into()));
        assert_eq!((p[0].at.loc.x, p[0].at.loc.y), (0, 33));
        assert_eq!((p[2].at.loc.x, p[2].at.loc.y), (1280 - 21, 800 - 21));
        // The same buffers again, until something changes.
        d.pieces(area, 1.0);
        assert_eq!(d.makes.get(), 1);
        // Nor as its end edge moves: they move with it, and are the ones that
        // would be made there.
        for end in 1..=640 {
            let less = Rectangle::new(area.loc, (1280 - end, 767).into());
            let q = d.pieces(less, 1.0);
            assert_eq!((q[0].at, q[1].at.loc.x, q[2].at.loc.x), (p[0].at, 1280 - end - 21, 1280 - end - 21));
        }
        assert_eq!(d.makes.get(), 1);
        let (wide, narrow) = (clip(1280, 767, 16.0), clip(887, 767, 16.0));
        for (x, y) in (0..21).flat_map(|y| (0..21).map(move |x| (x as f64 + 0.5, y as f64 + 0.5))) {
            assert!((coverage(&wide, 1280.0 - x, y) - coverage(&narrow, 887.0 - x, y)).abs() < 1e-9);
        }
        // An area too small for the curve has its own.
        d.pieces(Rectangle::new((0, 33).into(), (30, 767).into()), 1.0);
        assert_eq!(d.makes.get(), 2);
        d.pieces(area, 1.75);
        assert_eq!(d.makes.get(), 3);
        let top = DesktopCorners { radius: 16, top_only: true, ..Default::default() };
        assert_eq!(top.pieces(area, 1.0).len(), 2);
        assert!(DesktopCorners { radius: 0, ..Default::default() }.pieces(area, 2.0).is_empty());
    }

    #[test]
    fn the_area_is_the_output_under_the_bar_up_to_its_end_edge() {
        let out = Rectangle::new((0, 0).into(), (1280, 800).into());
        assert_eq!(area(out, 0, 0), out);
        assert_eq!(area(out, 33, 0), Rectangle::new((0, 33).into(), (1280, 767).into()));
        assert_eq!(area(out, 33, 392), Rectangle::new((0, 33).into(), (888, 767).into()));
        assert_eq!(area(out, 9999, 0).size.h, 0);
        assert_eq!(area(out, -5, -5), out);
    }
}
