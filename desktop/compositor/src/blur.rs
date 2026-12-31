//! The material's blur behind a surface (T530; docs/proposals/blur-behind.md):
//! what a surface marks through `rouge_material_v1` (material.rs) is drawn
//! over a blur of everything below it in the scene, its saturation raised.
//! The look is ours alone, one material (D226): `SIGMA_PT` and `SATURATION`.
//!
//! - **In the scene** a surface's material is one element (`MaterialElement`),
//!   placed right behind the surface (for a window, in front of its own
//!   shadow, which its backdrop leaves out: `skip`). It is built empty; the
//!   prepass (`prepass_gles`, `prepass_pixman`) gives each its picture: its
//!   geometry cut to the guarded output where it enters (`enter`), admission
//!   (schedule.rs, `admit`: the others draw nothing and hold nothing), then
//!   each admitted one, back to front, kept or blurred (schedule.rs,
//!   `decide`). The decision is a function of this frame's scene and each
//!   picture's own record; nothing is put off to a later frame.
//! - **Coverage**, one rule for both painters: a pixel's share of the
//!   material is o·(1 − Π(1 − cᵢ)) over its parts, cᵢ a part's own coverage
//!   (its rounded rectangle) and o the window's rounded outline's (`outline`,
//!   kept apart from the parts): overlapping parts never add up past the
//!   outline. Straight edges are on whole pixels (the
//!   window's one rule, frames.rs, `edge`), so only the corners' curves give
//!   a share between 0 and 1: two parts side by side meet with no seam, and
//!   the rule does not depend on the parts' order. The parts' insides less
//!   their corners and the outline's (`inside`) have a share of 1: that is
//!   the material's opaque region; the rest of the parts is drawn with the
//!   cut, all parts in one pass (the two together: `pieces`). A part of which
//!   the window's mode shows only some is cut straight there and keeps its
//!   own curve (`PxPart::cut`).
//! - **Its place** (`place`): its parts within its outline, cut to the
//!   output, made disjoint. Nothing in front is taken away, on either
//!   painter: so moving anything over a material blurs nothing again. One
//!   exception, decided in each frame alone: wholly covered by one opaque
//!   rectangle of one element in front (`covered`), it is skipped, unless a
//!   material between the two reads it for its own blur (`wanted`).
//! - **Followed** (`Follow`, rouge_material_v1's `set_tint`, the shell's alone): what fades, scales
//!   and moves within a surface. The blur is made and kept as any other over the parts told, which may
//!   be the whole surface, and then cut by the surface's own pixels, by the picture of it that this very
//!   frame draws (`CutOf`): at a pixel of the opacity a, with t the tint's at rest, its share is
//!   a·(1 − t) / (t·(1 − a)), 1 from t on (`share_of`). So a part painted at a strength k (its tint
//!   and what is over it) is k of the part at rest and 1 − k of what is behind, sharp: what a fade is.
//!   It is cut again whenever the surface draws, without blurring again. Nothing of it is opaque.
//! - **Kept**: each admitted surface's blurred picture, with its own damage.
//!   It is made again only when what is behind it changed within its box and
//!   the region its blur reads (`region_of`): an element there new, gone, moved, or
//!   damaged there. The surface's own commits redraw the picture, never the
//!   blur. Back to front, a material sees the new pictures of those behind it
//!   in the same frame. The record is the first `BEHIND_MAX` elements
//!   behind, and a fingerprint of the rest.
//! - **The grid** (`region_of`): the region a blur reads begins and ends on the
//!   grid of its deepest halving's texels, counted from the output's corner, or at
//!   the output's far edge, where the texel there takes the edge's own pixels
//!   again. So a place looks the same whichever box it was blurred for, to the
//!   steps of 8 bits and, at a box's edge, the little that the reach leaves out.
//!   Counted from the box, as before, the picture under a window changed a little
//!   with each pixel the window moved.
//! - **OpenGL ES**: the backdrop drawn into a picture of that region,
//!   then the dual filter (Bjørge, "Bandwidth-efficient rendering",
//!   SIGGRAPH 2015): `levels` halvings of five taps, as many doublings of
//!   eight, the last also saturating and cropping to the box; the picture
//!   drawn opaque inside and with the cut (each part's rounded rectangle and
//!   the outline's, the continuous corner) at the edges. The filter's steps
//!   are GL calls of our own, all in one go (`filter`): a frame of the
//!   library's ends with a fence and a flush, so a frame a step would hand
//!   one blur to the graphics card in ten pieces. The picture is kept and
//!   written again while its size does not change.
//! - **pixman**: the backdrop drawn the same way and read back; shrunk by box
//!   averages, blurred there, enlarged with bilinear sampling, saturated and
//!   given the coverage rule on the CPU (`cpu`), then drawn as it is. Such a
//!   picture is reused only with the same mask (`Mask`).
//! - **A move** or another size, OpenGL ES: what is behind did not change, so
//!   one picture of more than the box (`wide_of`) is made, and each frame draws
//!   its part of it, for as long as it holds the box and nothing changed where the
//!   box reads (`Entry::places` has what changed elsewhere). When it is made:
//!   schedule.rs, `decide`. It takes only the room that admission leaves, and
//!   goes first (`drop_unfit`). `REST` after the last move the box is blurred
//!   alone, as if it had never moved: `Cache::wakes_in` asks for that frame.
//! - **A move**, pixman, whose picture holds the window's own cut: it keeps a picture frozen, moved
//!   with its window, while the compositor's own grab moves the window, the
//!   picture only moved (its size and mask the same) and its last blurs were
//!   slow (`FREEZE_OVER_MS`): decided in each frame from that frame and the
//!   picture's own record. Let go, it is made again in the next frame (asked
//!   for at the release). A client moving its own rectangles is never frozen.
//! - **Over something that plays**, pixman: once a blur that follows its surface (`Follow`) was
//!   slow there, the surfaces that come after have none (`Cache::follows_without`). Only these:
//!   a banner comes by itself over a film, and the others when the person asks.
//! - **Caps**, per output's pass (one cache each; this stage drives one
//!   output): at most `schedule::ADMIT_MAX` materials admitted, their
//!   pictures together at most `PICTURES_OUTPUTS` outputs' worth (each
//!   charged at least `PICTURE_MIN`); a stale picture is dropped before its
//!   new one is made. Every admitted material whose picture is stale is
//!   blurred in the frame, so the caps bound the frame's work too.
//! - **Rectangles**: a client's geometry and another element's go through
//!   the 64-bit helpers below (`clip`, `shift`, `merge`, `grow`, `meets`,
//!   `covers`); a material's own is cut to the guarded output where it enters
//!   (`enter`), so that every rectangle made from it after that lies far
//!   from i32's ends.
//! - **Failures**: any failure of a blur's steps draws that material without
//!   in that frame; a frame with any failure counts once (schedule.rs,
//!   `Health`): three in a row turn the blur off, one is tried again after a
//!   wait.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fmt::Write as _,
    hash::{Hash, Hasher},
    num::NonZeroU8,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, Color32F, ExportMem, Frame, FrameContext, ImportMem, Offscreen, Renderer, Texture, TextureFilter,
            damage::OutputDamageTracker,
            element::{Element, Id, Kind, RenderElement, RenderElementStates, UnderlyingStorage},
            gles::{Capability, GlesFrame, GlesRenderer, GlesTexProgram, GlesTexture, Uniform, UniformName, UniformType, ffi},
            pixman::{PixmanRenderer, PixmanTexture},
            utils::{CommitCounter, DamageBag, DamageSet, DamageSnapshot, OpaqueRegions},
        },
    },
    reexports::wayland_server::{Resource, backend::ObjectId, protocol::wl_surface::WlSurface},
    utils::{Buffer as BufferCoords, Physical, Point, Rectangle, Scale, Size, Transform},
};

use crate::card_times::{self, Part, Step as CardStep};
use crate::damage::{App, Claims, share};
use crate::render::{BG, OutElem, OutElems};
use crate::schedule::{ADMIT_MAX, Decision, Health, LOOKED_MAX, Now, REST, Stirred, Told, admit, decide, drawing};

type Rect = Rectangle<i32, Physical>;

/// Test words (`set_material`): every blur on its own, to hold the shared way's pictures
/// against that; the shared steps made to fail; and the limit of the working pictures, in
/// bytes (0: the real one).
pub static ALONE: AtomicBool = AtomicBool::new(false);
pub static FAIL_SHARE: AtomicBool = AtomicBool::new(false);
/// And the blurs that waited fail on their own too. Such a frame is not counted as failing, so
/// that no further one is asked for and the picture is of it.
pub static FAIL_WAITING: AtomicBool = AtomicBool::new(false);
pub static SCRATCH_LIMIT: AtomicUsize = AtomicUsize::new(0);

/// The sides of the shared picture are whole numbers of this.
const ATLAS_STEP: i32 = 256;

/// The blur's size, in points: a Gaussian's standard deviation, as the
/// renderer reads `backdrop-material`'s 30 (D226).
pub const SIGMA_PT: f64 = 30.0;
/// How far the backdrop's saturation is raised (D226), the W3C matrix in
/// straight sRGB with Rec. 709's weights, as the renderer applies it.
pub const SATURATION: f32 = 2.4;
/// The most rectangles a material's own pieces are made of (its parts made
/// disjoint, its inside, its edges, its opaque region; its parts are at most
/// 16, the protocol's bound). Past it the pieces are rows of them (`rows`), the inside
/// none (nothing claimed opaque, every part drawn with the cut): more work,
/// never a wrong picture.
pub(crate) const PIECES_MAX: usize = 64;
/// The side of the picture of our own a blur tried again is made of, at most, in pixels.
const TRY_PX: i32 = 64;
/// The most the admitted materials' pictures hold together, as outputs'
/// worth of pixels (schedule.rs, `admit`). The passes' scratch and a blur's
/// own pictures while it runs come on top (README, "Limits").
pub const PICTURES_OUTPUTS: usize = 2;

/// The most a wide picture's blur may cost, in blurs of its box: it is made in one frame, and may
/// be of no use in the next.
const WIDE_COSTS: u64 = 2;

/// The blur's standard deviation in pixels at a scale.
pub fn sigma_px(scale: f64) -> f64 {
    SIGMA_PT * scale
}

/// How far the blur reaches, in pixels: what is behind within this of the
/// box is part of its picture (`region_of`).
pub fn margin(scale: f64) -> i32 {
    (3.0 * sigma_px(scale)).ceil() as i32
}

/// The dual filter's halvings and its taps' offset (in the source's texels)
/// for a standard deviation in pixels. Fitted on the filter's impulse
/// response (the proposal, section 5): with an offset of 1, `n` halvings
/// give about 0.97 × 2^n; the offset scales that by `OFFSET_GAIN`.
pub fn levels(sigma: f64) -> (u32, f32) {
    // (offset, the factor it gives over offset 1), measured at four halvings.
    const OFFSET_GAIN: [(f64, f64); 7] = [(0.5, 0.569), (0.75, 0.860), (1.0, 1.0), (1.25, 1.112), (1.5, 1.237), (1.75, 1.515), (2.0, 1.715)];
    let base = |n: u32| 0.97 * (1u32 << n) as f64;
    let mut n = 1;
    while n < 8 && sigma / base(n) > OFFSET_GAIN[6].1 {
        n += 1;
    }
    let want = (sigma / base(n)).clamp(OFFSET_GAIN[0].1, OFFSET_GAIN[6].1);
    let mut o = OFFSET_GAIN[0].0;
    for w in OFFSET_GAIN.windows(2) {
        let ((o0, g0), (o1, g1)) = (w[0], w[1]);
        if want >= g0 && want <= g1 {
            o = o0 + (o1 - o0) * (want - g0) / (g1 - g0);
            break;
        }
    }
    (n, o as f32)
}

/// A rounded rectangle in the pass's pixels: a part of a material, or a
/// window's outline. What of it is seen, the radius of each corner (top-left,
/// top-right, bottom-right, bottom-left), at most half its smaller side, and
/// the whole of it, whose corners they are: the same rectangle but where it
/// is cut (`cut`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PxPart {
    pub rect: Rect,
    pub radii: [f32; 4],
    pub shape: Rect,
}

impl PxPart {
    /// Its radii bounded by half its smaller side.
    pub fn new(rect: Rect, radii: [f32; 4]) -> PxPart {
        let m = rect.size.w.min(rect.size.h).max(0) as f32 / 2.0;
        PxPart { rect, radii: radii.map(|r| r.clamp(0.0, m)), shape: rect }
    }

    /// Only what of it is within `to`, cut straight there: its corners stay where they are, and
    /// the cut makes no new one. None: none of it is.
    pub(crate) fn cut(&self, to: Rect) -> Option<PxPart> {
        clip(self.rect, to).map(|rect| PxPart { rect, ..*self })
    }

    /// The squares at its round corners where the curve is (1.25 times the
    /// radius, and the pixel beyond), within half its sides: the whole of it, cut or not.
    pub fn squares(&self) -> Vec<Rect> {
        let Rectangle { loc, size } = self.shape;
        let mut out = Vec::new();
        for (i, r) in self.radii.iter().enumerate() {
            if *r <= 0.0 {
                continue;
            }
            let side = ((1.25 * *r as f64).ceil() as i32 + 1).min(size.w / 2).min(size.h / 2);
            if side <= 0 {
                continue;
            }
            let x = if i == 0 || i == 3 { loc.x } else { loc.x.saturating_add(size.w - side) };
            let y = if i < 2 { loc.y } else { loc.y.saturating_add(size.h - side) };
            out.push(Rectangle::new((x, y).into(), (side, side).into()));
        }
        out
    }

    /// Moved by `d`.
    pub(crate) fn shifted(&self, d: Point<i32, Physical>) -> PxPart {
        PxPart { rect: shift(self.rect, d), radii: self.radii, shape: shift(self.shape, d) }
    }
}

// Rectangles: a client's geometry and another element's go through these, in 64 bits, saturated
// back into i32 only where a result is made.

/// A rectangle's corners in 64 bits (a negative size counts as none).
fn ends(r: Rect) -> (i64, i64, i64, i64) {
    let (x, y) = (i64::from(r.loc.x), i64::from(r.loc.y));
    (x, y, x + i64::from(r.size.w.max(0)), y + i64::from(r.size.h.max(0)))
}

/// The rectangle of these corners, each saturated into i32.
fn of_ends(x0: i64, y0: i64, x1: i64, y1: i64) -> Rect {
    let n = |v: i64| i32::try_from(v).unwrap_or(if v < 0 { i32::MIN } else { i32::MAX });
    let (x0, y0) = (n(x0), n(y0));
    Rectangle::new((x0, y0).into(), (n(x1.max(i64::from(x0)) - i64::from(x0)), n(y1.max(i64::from(y0)) - i64::from(y0))).into())
}

/// `r` moved by `d`.
pub(crate) fn shift(r: Rect, d: Point<i32, Physical>) -> Rect {
    let (x0, y0, x1, y1) = ends(r);
    let (dx, dy) = (i64::from(d.x), i64::from(d.y));
    of_ends(x0 + dx, y0 + dy, x1 + dx, y1 + dy)
}

/// `r` within `to`; None when they do not meet.
pub(crate) fn clip(r: Rect, to: Rect) -> Option<Rect> {
    let (ax0, ay0, ax1, ay1) = ends(r);
    let (bx0, by0, bx1, by1) = ends(to);
    let (x0, y0, x1, y1) = (ax0.max(bx0), ay0.max(by0), ax1.min(bx1), ay1.min(by1));
    (x1 > x0 && y1 > y0).then(|| of_ends(x0, y0, x1, y1))
}

/// The box of both.
pub(crate) fn merge(a: Rect, b: Rect) -> Rect {
    let (ax0, ay0, ax1, ay1) = ends(a);
    let (bx0, by0, bx1, by1) = ends(b);
    of_ends(ax0.min(bx0), ay0.min(by0), ax1.max(bx1), ay1.max(by1))
}

/// `r` grown by `m` on each side.
fn grow(r: Rect, m: i32) -> Rect {
    let (x0, y0, x1, y1) = ends(r);
    let m = i64::from(m);
    of_ends(x0 - m, y0 - m, x1 + m, y1 + m)
}

/// Whether they share a pixel.
fn meets(a: Rect, b: Rect) -> bool {
    clip(a, b).is_some()
}

/// Whether `a` holds all of `b` (and `b` has a pixel).
fn covers(a: Rect, b: Rect) -> bool {
    let (ax0, ay0, ax1, ay1) = ends(a);
    let (bx0, by0, bx1, by1) = ends(b);
    bx1 > bx0 && by1 > by0 && ax0 <= bx0 && ay0 <= by0 && ax1 >= bx1 && ay1 >= by1
}

/// Rectangles made disjoint, the earlier kept whole; None past `PIECES_MAX`.
pub(crate) fn disjoint(rects: impl IntoIterator<Item = Rect>) -> Option<Vec<Rect>> {
    let mut out: Vec<Rect> = Vec::new();
    for r in rects {
        if r.is_empty() {
            continue;
        }
        let new = Rectangle::subtract_rects_many([r], out.iter().copied());
        out.extend(new);
        if out.len() > PIECES_MAX {
            return None;
        }
    }
    Some(out)
}

/// `base` less `sub`, stopping (None) as soon as it is made of more than `max` rectangles.
fn subtract_capped(base: Vec<Rect>, sub: impl IntoIterator<Item = Rect>, max: usize) -> Option<Vec<Rect>> {
    let mut cur = base;
    if cur.len() > max {
        return None;
    }
    for s in sub {
        if cur.iter().any(|c| meets(*c, s)) {
            cur = Rectangle::subtract_rects_many(cur, [s]);
            if cur.len() > max {
                return None;
            }
        }
    }
    Some(cur)
}

/// A part cut to the outline's rectangle (its curve is the coverage rule's).
fn within(p: &PxPart, outline: Option<&PxPart>) -> Option<Rect> {
    match outline {
        Some(o) => clip(p.rect, o.rect),
        None => (!p.rect.is_empty()).then_some(p.rect),
    }
}

/// Where the material's share is 1 (the coverage rule): each part's inside
/// less its corners, cut to the outline, less the outline's corners; disjoint.
/// None past `PIECES_MAX`.
pub fn inside(parts: &[PxPart], outline: Option<&PxPart>) -> Option<Vec<Rect>> {
    let pieces = parts.iter().flat_map(|p| within(p, outline).map(|r| Rectangle::subtract_rects_many([r], p.squares())).unwrap_or_default());
    let d = disjoint(pieces)?;
    match outline {
        Some(o) => subtract_capped(d, o.squares(), PIECES_MAX),
        None => Some(d),
    }
}

/// Where the material's share is 1 (`inside`), and where the parts are drawn with the cut, all
/// at once (their corners' and the outline's squares within them, less the inside): together
/// each pixel of the parts once, and no other pixel.
pub fn pieces(parts: &[PxPart], outline: Option<&PxPart>) -> (Vec<Rect>, Vec<Rect>) {
    // Past a bound of either, all of it is cut: the cut gives every pixel its share there too.
    usual(parts, outline).unwrap_or_else(|| (Vec::new(), rows(&rects(parts, outline))))
}

/// `pieces` within `PIECES_MAX` of each; None past it.
pub(crate) fn usual(parts: &[PxPart], outline: Option<&PxPart>) -> Option<(Vec<Rect>, Vec<Rect>)> {
    let inside = inside(parts, outline)?;
    let edges = corners(parts, outline, &inside)?;
    Some((inside, edges))
}

/// The parts, each cut to the outline's rectangle.
pub(crate) fn rects(parts: &[PxPart], outline: Option<&PxPart>) -> Vec<Rect> {
    parts.iter().filter_map(|p| within(p, outline)).collect()
}

/// The parts' corners' and the outline's squares within the parts, less `inside`: disjoint, and
/// from it too. None past the bound.
fn corners(parts: &[PxPart], outline: Option<&PxPart>, inside: &[Rect]) -> Option<Vec<Rect>> {
    let mut near = Vec::new();
    for (p, r) in parts.iter().filter_map(|p| within(p, outline).map(|r| (p, r))) {
        near.extend(p.squares().into_iter().chain(outline.map(|o| o.squares()).unwrap_or_default()).filter_map(|s| clip(s, r)));
    }
    subtract_capped(disjoint(near)?, inside.iter().copied(), PIECES_MAX)
}

/// The union of `rects`, disjoint, whatever they are: a row between each two of their tops and
/// bottoms. Of a material's sixteen parts, at most 31 rows of 16. One sweep down them: a row looks
/// only at those it crosses.
pub(crate) fn rows(rects: &[Rect]) -> Vec<Rect> {
    let bottom = |r: &Rect| r.loc.y.saturating_add(r.size.h);
    let mut by_top: Vec<&Rect> = rects.iter().filter(|r| !r.is_empty()).collect();
    by_top.sort_unstable_by_key(|r| r.loc.y);
    let mut ys: Vec<i32> = by_top.iter().flat_map(|r| [r.loc.y, bottom(r)]).collect();
    ys.sort_unstable();
    ys.dedup();
    let mut coming = by_top.into_iter().peekable();
    let mut crossed: Vec<&Rect> = Vec::new();
    let mut out = Vec::new();
    for (y0, y1) in ys.iter().zip(ys.iter().skip(1)) {
        crossed.retain(|r| bottom(r) > *y0);
        while let Some(r) = coming.next_if(|r| r.loc.y <= *y0) {
            crossed.push(r);
        }
        let mut spans: Vec<(i32, i32)> = crossed.iter().map(|r| (r.loc.x, r.loc.x.saturating_add(r.size.w))).collect();
        spans.sort_unstable();
        let mut joined: Vec<(i32, i32)> = Vec::new();
        for (x0, x1) in spans {
            match joined.last_mut() {
                Some(last) if x0 <= last.1 => last.1 = last.1.max(x1),
                _ => joined.push((x0, x1)),
            }
        }
        out.extend(joined.into_iter().map(|(x0, x1)| Rect::new((x0, *y0).into(), (x1.saturating_sub(x0), y1.saturating_sub(*y0)).into())));
    }
    out
}

/// Rectangles with each of their pixels once: as they are when no two of them meet (what the
/// damage tracker gives an element, however many), else their exact union.
pub(crate) fn once(rects: Vec<Rect>) -> Vec<Rect> {
    if apart(&rects) { rects } else { rows(&rects) }
}

/// Whether no two of `rects` meet: one sweep down them, so that many cost little more than each.
fn apart(rects: &[Rect]) -> bool {
    // Where each begins and ends, from the top; at one height, the ends first.
    let mut at: Vec<(i64, bool, i64, i64)> = Vec::with_capacity(rects.len() * 2);
    for r in rects.iter().filter(|r| !r.is_empty()) {
        let (x0, y0, x1, y1) = ends(*r);
        at.extend([(y0, true, x0, x1), (y1, false, x0, x1)]);
    }
    at.sort_unstable();
    // Those the sweep is in, left to right: they do not meet, or it had stopped.
    let mut open: BTreeMap<i64, i64> = BTreeMap::new();
    for (_, begins, x0, x1) in at {
        if !begins {
            open.remove(&x0);
        } else if open.range(..x1).next_back().is_some_and(|(_, end)| *end > x0) {
            return false;
        } else {
            open.insert(x0, x1);
        }
    }
    true
}

/// Parts and their outline cut to `guard` (`guard_of`), and the box of what is left, if any.
pub(crate) fn cut_to(parts: &[PxPart], outline: Option<PxPart>, guard: Rect) -> (Vec<PxPart>, Option<PxPart>, Option<Rect>) {
    // The whole of a part too: a corner the guard makes is never seen.
    let cut = |p: &PxPart| clip(p.rect, guard).map(|rect| PxPart { rect, ..PxPart::new(clip(p.shape, guard).unwrap_or(rect), p.radii) });
    let around = outline.as_ref().and_then(cut);
    let parts: Vec<PxPart> = if outline.is_some() && around.is_none() { Vec::new() } else { parts.iter().filter_map(cut).collect() };
    let geo = match (parts.iter().map(|p| p.rect).reduce(merge), around) {
        (Some(b), Some(o)) => clip(b, o.rect),
        (b, _) => b,
    };
    (parts, around, geo)
}

/// The output's pixels grown by more than a corner's curve and the blur's reach.
pub(crate) fn guard_of(out: Size<i32, Physical>, scale: f64) -> Rect {
    grow(Rectangle::from_size(out), out.w.max(out.h).max(margin(scale)))
}

/// Where a surface's material is, in the pass's pixels: its parts as the
/// client set them (material.rs), clipped to the surface's size, placed from
/// the surface's origin pixel by the window's one rule (frames.rs, `edge`).
/// The window's outline is not applied here: it is the coverage rule's
/// (`MaterialElement::new`).
pub fn parts_px(surface: &WlSurface, origin: Point<i32, Physical>, scale: f64) -> Vec<PxPart> {
    let Some(parts) = crate::material::rects_of(surface) else { return Vec::new() };
    let size = smithay::backend::renderer::utils::with_renderer_surface_state(surface, |s| s.view().map(|v| v.dst)).flatten();
    let Some(size) = size else { return Vec::new() };
    let e = |v: i64| crate::frames::edge(v, scale);
    let mut out = Vec::new();
    for p in parts.iter().filter_map(|p| p.within(size.w as i64, size.h as i64)) {
        let (x0, y0) = (origin.x.saturating_add(e(p.x0)), origin.y.saturating_add(e(p.y0)));
        let (x1, y1) = (origin.x.saturating_add(e(p.x1)), origin.y.saturating_add(e(p.y1)));
        let rect = Rect::new((x0, y0).into(), (x1.saturating_sub(x0), y1.saturating_sub(y0)).into());
        let part = PxPart::new(rect, [(p.radius as f64 * scale) as f32; 4]);
        // A part the same as one before adds nothing to the union: merged before any mask or
        // pass (at most 16, so the look is cheap), so that sixteen copies cost one.
        if rect.is_empty() || out.iter().any(|q: &PxPart| q.rect == part.rect && q.radii == part.radii) {
            continue;
        }
        out.push(part);
    }
    out
}

/// Whose material (and fill, fill.rs) it is, from frame to frame: a surface's own, or that of the
/// bar the compositor draws above it.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    surface: ObjectId,
    is_bar: bool,
}

impl Key {
    pub fn of(surface: &WlSurface) -> Key {
        Key { surface: surface.id(), is_bar: false }
    }

    /// That of the bar above it.
    pub fn bar(self) -> Key {
        Key { is_bar: true, ..self }
    }
}

/// A surface's material in the scene: drawn behind the surface, from the
/// picture its prepass gives it.
pub struct MaterialElement<T> {
    key: Key,
    parts: Vec<PxPart>,
    /// The window's rounded outline, which cuts the parts (coverage rule).
    outline: Option<PxPart>,
    geo: Rect,
    id: Id,
    damage: DamageSnapshot<i32, Physical>,
    /// The blurred picture and where it is (the pass's pixels); none: not
    /// seen, or not given one this frame.
    tex: Option<(T, Rect)>,
    /// Where its share is 1, and where the parts are drawn with the cut (the
    /// pass's pixels), and where it is opaque (relative to `geo`).
    inside: Vec<Rect>,
    edges: Vec<Rect>,
    opaque: Vec<Rect>,
    /// Whom it is counted with, and what is looked at of where it is opaque (damage.rs).
    pub app: App,
    pub claims: Claims,
    /// How many elements right behind it are its window's own: not in its
    /// backdrop. Its shadow (it is drawn in front of it: the blur reads the
    /// pixels beside the window too, where the shadow would darken it), and
    /// for a bar's material the window's surfaces before that.
    pub skip: usize,
    /// Its window is being moved or resized by the compositor's own grab
    /// (pixman's move rule): set where the scene is built, never by a client.
    pub grabbed: bool,
    /// Which go first to take part (schedule.rs, `admit`): 0 the shell's,
    /// 1 the focused window's and its popups', 2 any other, 3 a bar's. Set
    /// where the scene is built, never by a client.
    pub rank: u8,
    follows: Option<Follow>,
}

/// A blur seen as far as its surface paints its material's tint (the module's "Followed"): the
/// surface's element in the scene, and the tint's opacity at rest.
#[derive(Clone)]
struct Follow {
    surface: Id,
    tint: NonZeroU8,
}

/// What a followed blur was cut from, but for the blur itself: its box, the tint, how it looks (its
/// parts with their corners, `look_of`), and the surface's picture as it is in the frame (its commit,
/// and its place from the box's corner).
#[derive(Clone, PartialEq, Debug)]
struct CutOf {
    at: Rect,
    tint: NonZeroU8,
    look: u64,
    commit: CommitCounter,
    surface: Rect,
}

/// A followed blur's picture, cut.
struct Cut<T> {
    tex: T,
    of: CutOf,
    /// pixman: the share at each of its pixels, which stays while only what is behind changes.
    shares: Vec<u8>,
}

/// The blur's share, in 255ths, where a surface's own pixel has the opacity `a`, with a tint of
/// `tint` at rest (both in 255ths).
fn share_of(a: u8, tint: NonZeroU8) -> u8 {
    let (a, t) = (u32::from(a), u32::from(tint.get()));
    if a >= t {
        return 255;
    }
    // Below t, so below 255: neither is 0. At most 255, as it grows with a.
    let (over, under) = (255 * a * (255 - t), t * (255 - a));
    ((over + under / 2) / under) as u8
}

impl<T> MaterialElement<T> {
    /// Where it is opaque, relative to its place.
    pub fn claimed(&self) -> &[Rect] {
        &self.opaque
    }

    /// A surface's material, cut by its window's outline when it has one,
    /// with nothing drawn until its prepass; None when it has none.
    pub fn new(surface: &WlSurface, parts: Vec<PxPart>, outline: Option<PxPart>) -> Option<MaterialElement<T>> {
        let first = parts.first()?.rect;
        let geo = parts.iter().fold(first, |b, p| merge(b, p.rect));
        let geo = match outline {
            Some(o) => clip(geo, o.rect)?,
            None => geo,
        };
        Some(MaterialElement {
            key: Key::of(surface),
            parts,
            outline,
            geo,
            id: Id::new(),
            damage: DamageSnapshot::empty(),
            tex: None,
            inside: Vec::new(),
            edges: Vec::new(),
            opaque: Vec::new(),
            app: App::of(surface),
            claims: Claims::default(),
            skip: 0,
            grabbed: false,
            rank: if surface.client().is_some_and(|c| crate::shell::is_shell(&c)) { 0 } else { 2 },
            follows: crate::material::tint_of(surface).map(|tint| Follow { surface: Id::from_wayland_resource(surface), tint }),
        })
    }

    pub(crate) fn key(&self) -> &Key {
        &self.key
    }

    /// The material of the bar above that surface, not the surface's own: it takes part after
    /// every app's own.
    pub fn of_bar(self) -> MaterialElement<T> {
        // (The surface is not over it, to be followed.)
        MaterialElement { key: self.key.bar(), rank: 3, follows: None, ..self }
    }

    /// Its parts and outline cut to `guard` (the output, grown by more than a corner's curve and
    /// the blur's reach: a cut part's new corner is never seen), where they enter the prepass:
    /// every rectangle made from them after that lies within it. None left: no place.
    fn enter(&mut self, guard: Rect) {
        let (parts, outline, geo) = cut_to(&self.parts, self.outline, guard);
        (self.parts, self.outline) = (parts, outline);
        self.geo = geo.unwrap_or_else(|| Rectangle::new(clip(self.geo, guard).map_or(guard.loc, |g| g.loc), (0, 0).into()));
    }

    /// Drawn without its blur.
    fn lose_picture(&mut self) {
        self.tex = None;
        (self.inside, self.edges, self.opaque) = (Vec::new(), Vec::new(), Vec::new());
    }

    /// Drawn without, taking no part (schedule.rs): no picture, and no place, so that a new
    /// element each frame is no damage.
    fn take_no_part(&mut self) {
        self.geo = Rectangle::new(self.geo.loc, (0, 0).into());
        self.tex = None;
        self.inside = Vec::new();
        self.edges = Vec::new();
        self.opaque = Vec::new();
        self.damage = DamageSnapshot::empty();
    }
}

impl<T: Texture> Element for MaterialElement<T> {
    fn id(&self) -> &Id {
        &self.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.damage.current_commit()
    }

    fn src(&self) -> Rectangle<f64, BufferCoords> {
        Rectangle::from_size((self.geo.size.w as f64, self.geo.size.h as f64).into())
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rect {
        self.geo
    }

    fn damage_since(&self, _scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        let whole = Rectangle::from_size(self.geo.size);
        let Some(d) = self.damage.damage_since(commit) else { return DamageSet::from_slice(&[whole]) };
        d.iter()
            .filter_map(|r| clip(shift(*r, Point::from((self.geo.loc.x.saturating_neg(), self.geo.loc.y.saturating_neg()))), whole))
            .collect()
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.claims.of(&self.opaque)
    }

    fn kind(&self) -> Kind {
        Kind::Unspecified
    }
}

impl<R> RenderElement<R> for MaterialElement<R::TextureId>
where
    R: MaterialDraw,
    R::TextureId: Texture,
{
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        _src: Rectangle<f64, BufferCoords>,
        dst: Rect,
        damage: &[Rect],
        _opaque_regions: &[Rect],
        _cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), R::Error> {
        let Some((tex, at)) = &self.tex else { return Ok(()) };
        // From the element's own place to the pass's (a picture of the
        // backdrop is drawn moved: `Moved`).
        let d = Point::<i32, Physical>::from((dst.loc.x.saturating_sub(self.geo.loc.x), dst.loc.y.saturating_sub(self.geo.loc.y)));
        let at = shift(*at, d);
        // Each pixel once, and never one outside the damage: what is in front is not drawn again
        // there.
        let damage = once(damage.iter().filter_map(|r| clip(shift(*r, dst.loc), at)).collect());
        if damage.is_empty() {
            return Ok(());
        }
        if self.follows.is_some() {
            // Cut already.
            let back = Point::from((at.loc.x.saturating_neg(), at.loc.y.saturating_neg()));
            let damage: Vec<Rect> = damage.iter().map(|r| shift(*r, back)).collect();
            return Frame::render_texture_from_to(frame, tex, Rectangle::from_size(tex.size().to_f64()), at, &damage, &[], Transform::Normal, 1.0);
        }
        let clip = |v: &[Rect]| -> Vec<Rect> { v.iter().map(|r| shift(*r, d)).flat_map(|r| damage.iter().filter_map(move |x| clip(*x, r))).collect() };
        let inside = clip(&self.inside);
        let edges = clip(&self.edges);
        let parts: Vec<PxPart> = self.parts.iter().map(|p| p.shifted(d)).collect();
        let outline = self.outline.map(|o| o.shifted(d));
        R::draw_material(frame, tex, at, &damage, &inside, &edges, &parts, outline.as_ref())
    }

    fn underlying_storage(&self, _renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

/// How a renderer draws a material's picture: `tex` covers `at` (the pass's
/// pixels); `damage` is where to draw (disjoint, inside `at`), `inside` the
/// part of it whose share is 1, `edges` the rest (disjoint), cut by the
/// coverage rule over `parts` and `outline`. All in the pass's pixels.
pub trait MaterialDraw: Renderer + Sized {
    #[allow(clippy::too_many_arguments)]
    fn draw_material(
        frame: &mut Self::Frame<'_, '_>,
        tex: &Self::TextureId,
        at: Rect,
        damage: &[Rect],
        inside: &[Rect],
        edges: &[Rect],
        parts: &[PxPart],
        outline: Option<&PxPart>,
    ) -> Result<(), Self::Error>;

    /// A fill's edges (fill.rs) in its `tone` (premultiplied), cut by the same rule: `pics` is
    /// what they are drawn from, `at` the fill's place, `edges` where to draw (disjoint, from
    /// `at`'s top-left).
    #[allow(clippy::too_many_arguments)]
    fn draw_fill_edges(
        frame: &mut Self::Frame<'_, '_>,
        pics: &[(Self::TextureId, Rect)],
        tone: [f32; 4],
        at: Rect,
        edges: &[Rect],
        parts: &[PxPart],
        outline: Option<&PxPart>,
    ) -> Result<(), Self::Error>;

    /// A popup's kept picture (leaving.rs) as this renderer's texture; None: another drew it.
    fn kept(picture: &crate::leaving::Picture) -> Option<&Self::TextureId>;

    /// What is drawn from now on is enlarged smoothly whatever the pass enlarges by; or as the pass has
    /// it again.
    fn enlarge_smoothly(frame: &mut Self::Frame<'_, '_>, is_on: bool) -> Result<(), Self::Error>;
}

fn enlarging(is_smooth: bool) -> TextureFilter {
    if is_smooth || !crate::render::is_sharp() { TextureFilter::Linear } else { TextureFilter::Nearest }
}

/// pixman: the picture holds the coverage already (`cpu`), drawn as it is.
impl MaterialDraw for PixmanRenderer {
    fn draw_material(
        frame: &mut Self::Frame<'_, '_>,
        tex: &PixmanTexture,
        at: Rect,
        damage: &[Rect],
        _inside: &[Rect],
        _edges: &[Rect],
        _parts: &[PxPart],
        _outline: Option<&PxPart>,
    ) -> Result<(), Self::Error> {
        let rel: Vec<Rect> = damage.iter().map(|r| shift(*r, Point::from((at.loc.x.saturating_neg(), at.loc.y.saturating_neg())))).collect();
        let src = Rectangle::from_size((at.size.w as f64, at.size.h as f64).into());
        frame.render_texture_from_to(tex, src, at, &rel, &[], Transform::Normal, 1.0)
    }

    /// Each picture holds the tone and the coverage already (fill.rs, `corner`).
    fn draw_fill_edges(
        frame: &mut Self::Frame<'_, '_>,
        pics: &[(PixmanTexture, Rect)],
        _tone: [f32; 4],
        at: Rect,
        edges: &[Rect],
        _parts: &[PxPart],
        _outline: Option<&PxPart>,
    ) -> Result<(), Self::Error> {
        for (tex, place) in pics {
            let back = Point::from((place.loc.x.saturating_neg(), place.loc.y.saturating_neg()));
            let rel: Vec<Rect> = edges.iter().filter_map(|e| clip(*e, *place)).map(|r| shift(r, back)).collect();
            if rel.is_empty() {
                continue;
            }
            let src = Rectangle::from_size((place.size.w as f64, place.size.h as f64).into());
            frame.render_texture_from_to(tex, src, shift(*place, at.loc), &rel, &[], Transform::Normal, 1.0)?;
        }
        Ok(())
    }

    fn kept(picture: &crate::leaving::Picture) -> Option<&PixmanTexture> {
        if let crate::leaving::Picture::Pixman(t) = picture { Some(t) } else { None }
    }

    fn enlarge_smoothly(frame: &mut Self::Frame<'_, '_>, is_on: bool) -> Result<(), Self::Error> {
        frame.renderer().as_mut().upscale_filter(enlarging(is_on))
    }
}

/// The most parts the cutting program takes at once (the protocol's bound on a surface's
/// rectangles, material.rs).
const PARTS_MAX: usize = 16;
const RECT_NAMES: [&str; PARTS_MAX] = [
    "rects[0]", "rects[1]", "rects[2]", "rects[3]", "rects[4]", "rects[5]", "rects[6]", "rects[7]", "rects[8]", "rects[9]", "rects[10]", "rects[11]", "rects[12]", "rects[13]",
    "rects[14]", "rects[15]",
];
const RAD_NAMES: [&str; PARTS_MAX / 4] = ["rads[0]", "rads[1]", "rads[2]", "rads[3]"];

/// OpenGL ES: the inside by the default program, opaque; the edges by the cutting program,
/// once, every part at once (the coverage rule, o·(1 − Π(1 − cᵢ)), blended over).
impl MaterialDraw for GlesRenderer {
    fn draw_material(
        frame: &mut Self::Frame<'_, '_>,
        tex: &GlesTexture,
        at: Rect,
        _damage: &[Rect],
        inside: &[Rect],
        edges: &[Rect],
        parts: &[PxPart],
        outline: Option<&PxPart>,
    ) -> Result<(), Self::Error> {
        let back = Point::<i32, Physical>::from((at.loc.x.saturating_neg(), at.loc.y.saturating_neg()));
        let rel = |v: &[Rect]| -> Vec<Rect> { v.iter().map(|r| shift(*r, back)).collect() };
        let src = Rectangle::from_size((tex.size().w as f64, tex.size().h as f64).into());
        // A picture of fewer pixels than it covers is the filter's first level (`blur_gles`): it
        // is enlarged here, smoothly whatever the pass enlarges by, and given its saturation.
        let is_level_one = tex.size().w < at.size.w;
        let sat = if is_level_one { SATURATION } else { 1.0 };
        if is_level_one {
            Self::enlarge_smoothly(frame, true)?;
        }
        let saturating = frame.egl_context().user_data().get::<Programs>().filter(|_| is_level_one).map(|p| p.sat.clone());
        let inputs: Vec<_> = saturating.as_ref().map(|_| Uniform::new("sat", sat)).into_iter().collect();
        let mut drawn = Ok(());
        if !inside.is_empty() {
            let i = rel(inside);
            drawn = frame.render_texture_from_to(tex, src, at, &i, &i, Transform::Normal, 1.0, saturating.as_ref(), &inputs);
        }
        if drawn.is_ok() && !edges.is_empty() {
            let edges = rel(edges);
            drawn = match cutting(frame, parts, outline, [1.0; 4], sat) {
                Some((program, inputs)) => frame.render_texture_from_to(tex, src, at, &edges, &[], Transform::Normal, 1.0, Some(&program), &inputs),
                // No program: square corners rather than nothing.
                None => frame.render_texture_from_to(tex, src, at, &edges, &[], Transform::Normal, 1.0, None, &[]),
            };
        }
        if is_level_one {
            Self::enlarge_smoothly(frame, false)?;
        }
        drawn
    }

    /// One white pixel stretched over it, given the tone and the coverage by the program.
    fn draw_fill_edges(
        frame: &mut Self::Frame<'_, '_>,
        pics: &[(GlesTexture, Rect)],
        tone: [f32; 4],
        at: Rect,
        edges: &[Rect],
        parts: &[PxPart],
        outline: Option<&PxPart>,
    ) -> Result<(), Self::Error> {
        let Some((px, _)) = pics.first() else { return Ok(()) };
        match cutting(frame, parts, outline, tone, 1.0) {
            Some((program, inputs)) => {
                let src = Rectangle::from_size((1.0, 1.0).into());
                frame.render_texture_from_to(px, src, at, edges, &[], Transform::Normal, 1.0, Some(&program), &inputs)
            }
            // The prepass found the program: only a pass of no pixels, or a context lost since.
            None => Frame::draw_solid(frame, at, edges, Color32F::from(tone)),
        }
    }

    fn kept(picture: &crate::leaving::Picture) -> Option<&GlesTexture> {
        if let crate::leaving::Picture::Gles(t) = picture { Some(t) } else { None }
    }

    fn enlarge_smoothly(frame: &mut Self::Frame<'_, '_>, is_on: bool) -> Result<(), Self::Error> {
        frame.renderer().as_mut().upscale_filter(enlarging(is_on))
    }
}

/// The program that cuts by the coverage rule over `parts` and `outline` (the pass's pixels) and
/// multiplies by `tone`, with the picture's saturation raised by `sat` first (1: as it is), with
/// its inputs; None: there is none, or the pass has no pixels.
fn cutting(frame: &mut GlesFrame<'_, '_>, parts: &[PxPart], outline: Option<&PxPart>, tone: [f32; 4], sat: f32) -> Option<(GlesTexProgram, Vec<Uniform<'static>>)> {
    let program = frame.egl_context().user_data().get::<Programs>()?.cut.clone();
    let to_px = crate::render::fragment_to_pixels(frame)?;
    let f = |r: Rect| [r.loc.x as f32, r.loc.y as f32, r.size.w as f32, r.size.h as f32];
    // No outline: a zero width says so to the program.
    let (orect, oradii) = outline.map_or(([0.0; 4], [0.0; 4]), |o| (f(o.shape), o.radii));
    let n = parts.len().min(PARTS_MAX);
    let mut uniforms = vec![
        Uniform::new("to_px", smithay::backend::renderer::gles::UniformValue::Matrix3x3 { matrices: vec![to_px], transpose: false }),
        Uniform::new("orect", orect),
        Uniform::new("oradii", oradii),
        Uniform::new("count", n as f32),
        Uniform::new("tone", tone),
        Uniform::new("sat", sat),
    ];
    let mut rads = [[0.0f32; 4]; PARTS_MAX / 4];
    for (k, name) in RECT_NAMES.iter().enumerate() {
        let p = parts.get(k).filter(|_| k < n);
        uniforms.push(Uniform::new(*name, p.map_or([0.0; 4], |p| f(p.shape))));
        rads[k / 4][k % 4] = p.map_or(0.0, |p| p.radii[0]);
    }
    for (k, name) in RAD_NAMES.iter().enumerate() {
        uniforms.push(Uniform::new(*name, rads[k]));
    }
    Some((program, uniforms))
}

/// An element drawn moved by `-by`: the backdrop's elements, into a picture
/// whose origin is `by` in the pass's pixels.
struct Moved<'a, E> {
    inner: &'a E,
    by: Point<i32, Physical>,
}

impl<E: Element> Element for Moved<'_, E> {
    fn id(&self) -> &Id {
        self.inner.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }

    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.inner.src()
    }

    fn transform(&self) -> Transform {
        self.inner.transform()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        shift(self.inner.geometry(scale), Point::from((self.by.x.saturating_neg(), self.by.y.saturating_neg())))
    }

    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.inner.damage_since(scale, commit)
    }

    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.inner.opaque_regions(scale)
    }

    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }

    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl<R: Renderer, E: RenderElement<R>> RenderElement<R> for Moved<'_, E> {
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), R::Error> {
        self.inner.draw(frame, src, dst, damage, opaque_regions, cache)
    }

    fn underlying_storage(&self, _renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

/// pixman: a window whose last blurs took more than this (their median),
/// in ms, is frozen while the compositor's grab moves it; else it is
/// blurred live. A quarter of a 60 Hz frame (16.7 ms): the rest of the
/// frame is left for everything else, and for a second window. Measured on
/// the build machine: one 560x380 pt window takes 3 to 5 ms at scale 1, 12
/// to 15 at scale 2.
pub const FREEZE_OVER_MS: f64 = 4.0;

/// How many of a window's last blurs `FREEZE_OVER_MS` is judged on.
const TIMES: usize = 5;
/// The side of the picture `calls_only` blurs.
const CALLS_PX: i32 = 64;
/// The elements behind a material recorded one by one; the rest by a fingerprint, where any
/// change is a change.
const BEHIND_MAX: usize = 256;
/// The most places of a picture remembered as changed one by one; past them, the box of them all.
const PLACES_MAX: usize = 16;
/// The least a picture is charged, whatever its pixels: a texture costs more than its pixels,
/// so that many tiny pictures meet the memory cap too.
const PICTURE_MIN: usize = 16 * 1024;

/// The median of a window's last blurs' times; 0 when there are none.
fn median(times: &[f64]) -> f64 {
    let mut t = times.to_vec();
    t.sort_by(f64::total_cmp);
    t.get(t.len() / 2).copied().unwrap_or(0.0)
}

/// One element behind a material: its id, its commit, its place.
type Seen1 = (Id, CommitCounter, Rect);

/// What a kept picture was made from: the elements behind within its region, the first
/// `BEHIND_MAX` one by one and a fingerprint of the rest with their count.
#[derive(Clone, Default, PartialEq, Debug)]
struct Behind {
    first: Vec<Seen1>,
    rest: u64,
    more: usize,
}

/// Places in the output, at most `PLACES_MAX`; past that, the box of them all.
#[derive(Default, PartialEq, Debug)]
struct Places(Vec<Rect>);

impl Places {
    fn add(&mut self, r: Rect) {
        if self.0.iter().any(|p| covers(*p, r)) {
            return;
        }
        self.0.retain(|p| !covers(r, *p));
        self.0.push(r);
        if self.0.len() > PLACES_MAX {
            self.0 = self.0.drain(..).reduce(merge).into_iter().collect();
        }
    }

    fn meet(&self, r: Rect) -> bool {
        self.0.iter().any(|p| meets(*p, r))
    }
}

/// A hasher written to as text (a value whose type gives only `Debug`).
struct HashText<'a, H: Hasher>(&'a mut H);

impl<H: Hasher> std::fmt::Write for HashText<'_, H> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.write(s.as_bytes());
        Ok(())
    }
}

fn hash_rect(h: &mut impl Hasher, r: Rect) {
    (r.loc.x, r.loc.y, r.size.w, r.size.h).hash(h);
}

/// What a pixman picture's alpha was made from, relative to its box: the
/// picture is reused (moved, or kept frozen) only when this is the same.
#[derive(Clone, PartialEq, Debug)]
struct Mask {
    size: Size<i32, Physical>,
    parts: Vec<PxPart>,
    outline: Option<PxPart>,
    seen: Vec<Rect>,
}

impl Mask {
    fn of(at: Rect, parts: &[PxPart], outline: Option<&PxPart>, seen: &[Rect]) -> Mask {
        let back = Point::<i32, Physical>::from((at.loc.x.saturating_neg(), at.loc.y.saturating_neg()));
        Mask {
            size: at.size,
            parts: parts.iter().map(|p| p.shifted(back)).collect(),
            outline: outline.map(|o| o.shifted(back)),
            seen: seen.iter().map(|s| shift(*s, back)).collect(),
        }
    }
}

/// What a picture is made from, but for what is behind: the scale, the box it covers (a wide
/// picture's: more than its material's), the region its blur reads (`region_of`) and (pixman) what
/// its alpha was made from.
#[derive(Clone, Default, PartialEq, Debug)]
struct Made {
    scale: f64,
    at: Rect,
    region: Rect,
    mask: Option<Mask>,
}

impl Made {
    /// Where a picture made from `self` is drawn for `now`, of the same scale. One with a mask is
    /// drawn moved, for the same size and mask; one without stays where it is, for a box in it.
    /// None: it cannot be drawn for it.
    fn drawn_at(&self, now: &Made) -> Option<Rect> {
        if self.scale != now.scale || self.mask != now.mask {
            None
        } else if self.mask.is_some() {
            (self.at.size == now.at.size).then_some(now.at)
        } else {
            covers(self.at, now.at).then_some(self.at)
        }
    }

    /// It shows `now`'s box where that is, but for what changed behind; `out`: the output, whose
    /// size may be another (which cuts the blur's reach otherwise).
    fn shows(&self, now: &Made, out: Rect) -> bool {
        self.drawn_at(now).is_some() && covers(self.at, now.at) && self.region == region_of(self.at, out, self.scale)
    }
}

/// An admitted material's picture across frames, with what it was made from (its place, scale,
/// mask and what was behind), its element's id and damage, and its last blurs' times. It lives
/// only while its material is admitted.
struct Entry<T> {
    id: Id,
    /// What its picture was made from: none until one is made.
    made: Made,
    /// The pass's pixels that its texture covers (OpenGL ES: of the first level, more than the
    /// box it was made for).
    covers: Rect,
    /// What was behind in the last frame, within the region its picture was made from.
    behind: Behind,
    /// What changed there since the picture was made.
    places: Places,
    /// When something changed where its box reads.
    stirred: Stirred,
    /// Its box in the last frame, if that had a picture, and when it last became another.
    last: Option<Rect>,
    moved_at: Option<Instant>,
    /// When its box last changed size.
    resized_at: Option<Instant>,
    tex: Option<T>,
    bytes: usize,
    /// Of a followed one: that picture, cut.
    cut: Option<Cut<T>>,
    /// Of a followed one: it has no blur, from its first frame on (`Cache::follows_without`).
    goes_without: bool,
    bag: DamageBag<i32, Physical>,
    /// Its last blurs' times (ms), the newest last, at most `TIMES`.
    times: Vec<f64>,
    /// What its element drew in the last frame (schedule.rs, `drawing`), and where.
    drawn: u64,
    geo: Option<Rect>,
}

impl<T> Entry<T> {
    fn new() -> Entry<T> {
        Entry {
            id: Id::new(),
            made: Made::default(),
            covers: Rect::default(),
            behind: Behind::default(),
            places: Places::default(),
            stirred: Stirred::default(),
            last: None,
            moved_at: None,
            resized_at: None,
            tex: None,
            bytes: 0,
            cut: None,
            goes_without: false,
            bag: DamageBag::default(),
            times: Vec::new(),
            drawn: 0,
            geo: None,
        }
    }

    /// Its picture is of more than its box, which has not moved for the time given back (OpenGL
    /// ES; pixman's, frozen, is moved with it).
    fn wide_for(&self, now: Instant) -> Option<Duration> {
        let is_wide = self.tex.is_some() && self.made.mask.is_none() && self.last.is_some_and(|l| l != self.made.at);
        is_wide.then(|| self.moved_at.map_or(REST, |t| now.saturating_duration_since(t)))
    }
}

/// The passes' working pictures (OpenGL ES: a chain of halvings; pixman: the backdrop's
/// picture): a set for each size a blur reads, kept for the next blur of that size. A set
/// that no material's size calls for goes before the pass's blurs (`prepass`); all but the
/// last used go once no blur was made for `REST`; all go when no material is admitted.
#[derive(Default)]
pub struct Scratch {
    gles_chain: Sets<Vec<GlesTexture>>,
    pixman: Sets<smithay::reexports::pixman::Image<'static, 'static>>,
    /// The picture that blurs share their steps in, and those waiting for it. It counts in
    /// the same `limit` as the sets.
    atlas: Option<Atlas>,
    queue: Vec<Pending>,
    limit: usize,
    /// The shared steps failed: each blur on its own, until these pictures are next freed.
    is_sharing_off: bool,
}

/// The shared picture: its halvings, as a set of working pictures is.
struct Atlas {
    levels: Vec<GlesTexture>,
    size: Size<i32, Physical>,
    used: Instant,
    /// Since when it has had over twice the room asked of it.
    roomy: Option<Instant>,
}

/// A blur whose picture is made and not yet written: what it reads, its box, the texels of
/// the picture's level under the box, and the picture.
struct Pending {
    /// The material's element (only of one that waits).
    index: usize,
    region: Rect,
    at: Rect,
    under: Rect,
    /// Which level of the filter the picture is.
    level: usize,
    out: GlesTexture,
    is_out_new: bool,
    fail: bool,
}

impl Scratch {
    fn atlas_bytes(&self) -> usize {
        self.atlas.as_ref().map_or(0, |a| chain_bytes(a.size, a.levels.len()))
    }

    fn bytes(&self) -> usize {
        self.gles_chain.bytes().saturating_add(self.pixman.bytes()).saturating_add(self.atlas_bytes())
    }

    /// Before a blur on its own in the set for `key`: the sets' limit is what the shared
    /// picture leaves, and that picture goes when the set does not fit beside it.
    fn room_for(&mut self, key: SetKey) {
        let bytes = chain_bytes(key.0, key.1 as usize + 1);
        if !self.gles_chain.has(key) && bytes.saturating_add(self.atlas_bytes()) > self.limit {
            self.atlas = None;
        }
        self.gles_chain.limit = self.limit.saturating_sub(self.atlas_bytes());
    }

    /// With no blur for `REST`: the shared picture goes, and of the sets only the last used
    /// is held.
    fn rest(&mut self, now: Instant) {
        if self.atlas.as_ref().is_some_and(|a| now.saturating_duration_since(a.used) >= REST) {
            self.atlas = None;
        }
        self.gles_chain.rest(now);
        self.pixman.rest(now);
    }

    fn rest_in(&self, now: Instant) -> Option<Duration> {
        let atlas = self.atlas.as_ref().map(|a| REST.saturating_sub(now.saturating_duration_since(a.used)));
        atlas.into_iter().chain(self.gles_chain.rest_in(now)).chain(self.pixman.rest_in(now)).min()
    }
}

/// The size the shared picture is to have for parts that take `need`: the one it has while
/// they fit in it, grown in steps when they do not, and made smaller only once it has had over
/// twice the room for `REST`, so that a window being resized makes no picture at each size.
/// `roomy`: since when it has had that much; given back for the next time.
fn atlas_size(held: Option<Size<i32, Physical>>, need: Size<i32, Physical>, roomy: Option<Instant>, now: Instant) -> (Size<i32, Physical>, Option<Instant>) {
    let up = |v: i32| v.saturating_add(ATLAS_STEP - 1) / ATLAS_STEP * ATLAS_STEP;
    let want: Size<i32, Physical> = (up(need.w), up(need.h)).into();
    let Some(held) = held else { return (want, None) };
    if held.w < need.w || held.h < need.h {
        return ((held.w.max(want.w), held.h.max(want.h)).into(), None);
    }
    let area = |s: Size<i32, Physical>| i64::from(s.w) * i64::from(s.h);
    if area(held) <= 2 * area(want) {
        return (held, None);
    }
    let since = roomy.unwrap_or(now);
    if now.saturating_duration_since(since) >= REST { (want, None) } else { (held, Some(since)) }
}

/// What a set was made for: the size read, and the halvings (which follow the scale).
type SetKey = (Size<i32, Physical>, u32);

/// Sets of working pictures, the last used last.
pub struct Sets<P> {
    list: Vec<(SetKey, usize, P)>,
    /// The most bytes they may hold together. One set is held whatever it takes.
    limit: usize,
    used: Option<Instant>,
}

impl<P> Default for Sets<P> {
    fn default() -> Self {
        Sets { list: Vec::new(), limit: 0, used: None }
    }
}

impl<P> Sets<P> {
    /// The set for `key`, and whether it was made now. Before one is made, those used longest
    /// ago go until it fits under the limit with the rest.
    fn of(&mut self, key: SetKey, bytes: usize, make: impl FnOnce() -> Result<P, String>) -> Result<(&mut P, bool), String> {
        self.used = Some(Instant::now());
        let found = self.list.iter().position(|(k, ..)| *k == key);
        match found {
            Some(i) => self.list[i..].rotate_left(1),
            None => {
                while !self.list.is_empty() && self.bytes().saturating_add(bytes) > self.limit {
                    self.list.remove(0);
                }
                self.list.push((key, bytes, make()?));
            }
        }
        let (.., set) = self.list.last_mut().ok_or("no set")?;
        Ok((set, found.is_none()))
    }

    fn has(&self, key: SetKey) -> bool {
        self.list.iter().any(|(k, ..)| *k == key)
    }

    /// Those used longest ago go until `bytes` more fit under `limit`.
    fn make_room(&mut self, bytes: usize, limit: usize) {
        while !self.list.is_empty() && self.bytes().saturating_add(bytes) > limit {
            self.list.remove(0);
        }
    }

    fn drop_of(&mut self, key: SetKey) {
        self.list.retain(|(k, ..)| *k != key);
    }

    fn retain(&mut self, keep: impl Fn(Size<i32, Physical>) -> bool) {
        self.list.retain(|((size, _), ..)| keep(*size));
    }

    /// With no blur for `REST`, only the last used is held.
    fn rest(&mut self, now: Instant) {
        if self.rest_in(now) == Some(Duration::ZERO) {
            self.list.drain(..self.list.len() - 1);
        }
    }

    /// How long until `rest` gives something back.
    fn rest_in(&self, now: Instant) -> Option<Duration> {
        self.used.filter(|_| self.list.len() > 1).map(|t| REST.saturating_sub(now.saturating_duration_since(t)))
    }

    fn bytes(&self) -> usize {
        self.list.iter().fold(0, |sum, (_, bytes, _)| sum.saturating_add(*bytes))
    }
}

/// The materials' pictures and the blur's health across frames, and what the check reads.
pub struct Cache<T> {
    entries: HashMap<Key, Entry<T>>,
    scratch: Scratch,
    /// Every admitted material blurred again at the next prepass (the check's timing of a frame
    /// where everything behind moved).
    again: bool,
    /// Only the materials and fills among so many of the first elements are this cache's: those
    /// behind have their pictures already, and are read as they are (render.rs, `asked_blur_gles`).
    pub front: Option<usize>,
    /// Every admitted material blurred again in every frame that is drawn, until told
    /// otherwise: the kept picture off (`set_material` `reblur`, to measure a blur).
    pub reblur: bool,
    /// OpenGL ES: the picture drawn by one more step into a picture of the box, the way before
    /// T1563, to be held against the new one on a real card (`set_material` `last_step`).
    pub is_last_drawn: bool,
    /// OpenGL ES: the doublings stop at the filter's second level, and the picture is a quarter
    /// of each side, which the material's own draw enlarges. False: at the first level, to be
    /// held against it on a real card (`set_material` `stops_at_two`).
    pub stops_at_two: bool,
    /// pixman only (OpenGL ES is always live): while the compositor's grab
    /// moves a window, its picture may be kept as it was and made again once
    /// the grab ends. None: the rule, `FREEZE_OVER_MS`; Some: forced (the
    /// check's pictures of both forms).
    pub freeze: Option<bool>,
    /// pixman: the blur of one that follows its surface was slow over something that plays, so
    /// the next ones have none, for the session. The one that is there keeps its own: nobody
    /// sees one change.
    follows_without: bool,
    /// A move or resize by the pointer is under way (`set_held`).
    held: bool,
    /// Another frame is wanted soon (a failing frame while the blur is on, a blur tried again
    /// and drawn, or a grab's end).
    refresh: bool,
    /// The blur's programs could not be made: nothing is blurred, and the clients are told.
    no_programs: bool,
    /// The blur's health: off after failing frames, tried again, what the clients are told
    /// (schedule.rs, `Health`).
    health: Health,
    /// The check's: every blur fails (`set_fail`).
    fail: bool,
    /// The log said a failure in this run of failing frames.
    fail_said: bool,
    pub stats: Stats,
    /// The materials' fills (fill.rs), beside the blur and outside all its bounds.
    pub fills: crate::fill::Cache<T>,
}

impl<T> Cache<T> {
    /// Another one, for a picture of its own (row.rs), with this one's switches. With the blur off here
    /// it is off there; what fails there is only not blurred, and no client is told.
    pub fn another(&self) -> Self {
        Cache {
            reblur: self.reblur,
            is_last_drawn: self.is_last_drawn,
            stops_at_two: self.stops_at_two,
            fail: self.fail,
            no_programs: self.told_off(),
            ..Cache::default()
        }
    }
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Cache {
            entries: HashMap::new(),
            scratch: Scratch::default(),
            again: false,
            front: None,
            reblur: false,
            is_last_drawn: false,
            stops_at_two: true,
            freeze: None,
            follows_without: false,
            held: false,
            refresh: false,
            no_programs: false,
            health: Health::default(),
            fail: false,
            fail_said: false,
            stats: Stats::default(),
            fills: Default::default(),
        }
    }
}

/// For the control socket's `material`.
#[derive(Default, Clone, serde::Serialize)]
pub struct Stats {
    /// Blurs of materials made since start (a blur tried again while off counts in neither this
    /// nor `failed`).
    pub blurs: u64,
    /// How many pieces the blurs handed to the graphics card since start: frames of the
    /// library's, each ended by a fence and a flush. pixman hands over none.
    pub pieces: u64,
    /// Pictures made anew since start: those the passes work in, and those a blur's result is
    /// written into (pixman imports a new one with every blur).
    pub working_made: u64,
    pub out_made: u64,
    /// The size, in pixels, of what each admitted material's blur reads in the last prepass.
    pub regions: Vec<(i32, i32)>,
    /// The shared steps of the last prepass: blurs in them, the pixels their parts take in the
    /// shared pictures, and the pixels those pictures have (of the first level).
    pub shared: [u64; 3],
    /// The shared steps failed, and each blur is made on its own.
    pub sharing_off: bool,
    /// The bytes of the working pictures held, the shared one among them.
    pub working_bytes: usize,
    /// The last blur's time, in ms, and the last prepass's (all of its blurs); the least blur
    /// since the check last set it to 0 (its bench).
    pub last_blur_ms: f64,
    pub least_blur_ms: f64,
    pub last_prepass_ms: f64,
    /// Pictures kept, and the bytes they and the passes' scratch pictures hold between frames, as
    /// charged (each picture at least `PICTURE_MIN`), not their pixels' bytes.
    pub kept: usize,
    pub bytes: usize,
    /// How many of those kept are wide (of more than their material's box), and how many of the
    /// blurs made one.
    pub wide: usize,
    pub wide_blurs: u64,
    /// The last prepass: materials in the scene, and how many were admitted.
    pub materials: usize,
    pub admitted: usize,
    /// Since start: materials turned away by a cap (one a frame each; a wholly covered one is
    /// not), pictures drawn frozen (one a frame each, pixman's move rule), and blurs that failed.
    pub without: u64,
    pub frozen: u64,
    pub failed: u64,
    #[serde(skip)]
    told_over: bool,
}

impl Stats {
    fn timed(&mut self, took: Duration) {
        self.last_blur_ms = took.as_secs_f64() * 1000.0;
        self.least_blur_ms = if self.least_blur_ms > 0.0 { self.least_blur_ms.min(self.last_blur_ms) } else { self.last_blur_ms };
    }
}

impl<T> Cache<T> {
    /// The next prepass blurs every admitted material again, as if all that is
    /// behind had changed.
    pub fn blur_again(&mut self) {
        self.again = true;
    }

    /// A surface's material given the picture the last frame drew it with (leaving.rs); false when
    /// it was drawn without, or has another shape since, or follows its surface. `m` is as `MaterialElement::new` makes it,
    /// `out` the pass's pixels.
    pub(crate) fn as_drawn(&self, m: &mut MaterialElement<T>, scale: f64, out: Size<i32, Physical>) -> bool
    where
        T: Clone,
    {
        if m.follows.is_some() {
            return false;
        }
        m.enter(guard_of(out, scale));
        let (Some((seen, at)), Some(e)) = (place(m, Rectangle::from_size(out)), self.entries.get(&m.key)) else { return false };
        let mask = e.made.mask.as_ref().map(|_| Mask::of(at, &m.parts, m.outline.as_ref(), &seen));
        let Some(place) = e.made.drawn_at(&Made { scale, at, region: at, mask }) else { return false };
        (m.inside, m.edges) = pieces(&m.parts, m.outline.as_ref());
        // pixman's is moved with its window; OpenGL ES's covers what it was made to.
        let place = if e.made.mask.is_some() { place } else { e.covers };
        m.tex = e.tex.clone().map(|tex| (tex, place));
        m.tex.is_some()
    }

    /// Whether another frame is wanted since last asked: the caller draws again shortly.
    pub fn take_refresh(&mut self) -> bool {
        std::mem::take(&mut self.refresh) | self.fills.take_refresh()
    }

    /// Whether the compositor's grab moves or resizes a window. At a grab's end one frame is
    /// asked: a picture kept frozen through the move is made again in it.
    pub fn set_held(&mut self, held: bool) {
        if self.held && !held {
            self.refresh = true;
        }
        self.held = held;
    }

    /// The check's: every blur fails, or none is made to. Off for failures, the blur comes
    /// back as it always does, by a blur tried again (schedule.rs, `Health`).
    pub fn set_fail(&mut self, fail: bool) {
        self.fail = fail;
    }

    /// The check's: the first wait before a blur is tried again.
    pub fn set_retry_first(&mut self, first: Duration) {
        self.health.first = first;
    }

    /// How long until a frame is wanted with nothing changed: a blur tried again while it is off,
    /// or a wide picture let go. The caller draws one then.
    pub fn wakes_in(&self, now: Instant) -> Option<Duration> {
        let rested = self.entries.values().filter_map(|e| e.wide_for(now)).map(|t| REST.saturating_sub(t));
        self.health.retry_in(now).into_iter().chain(rested).chain(self.scratch.rest_in(now)).min()
    }

    /// The clients are to be told the blur is not drawn: its programs could not be made, or it
    /// failed (until a whole frame after a try that succeeds).
    pub fn told_off(&self) -> bool {
        self.no_programs || !self.health.told_on()
    }

    /// A blur tried again while off, and its result: drawn, the blur is on and a frame is asked,
    /// in which the materials are drawn (the clients are told after it, `finish`).
    fn tried_again(&mut self, now: Instant, res: Result<(), String>) {
        self.health.tried(now, res.is_ok());
        match res {
            Ok(()) => {
                self.refresh = true;
                tracing::warn!("material: a blur tried again was drawn; materials are drawn again, and the clients told once a whole frame has none failing");
            }
            Err(e) => tracing::warn!("material: a blur tried again failed ({e}); the next try in {} s", self.health.wait().as_secs_f64()),
        }
    }

    /// The end of every prepass. `frame`: whether a blur failed in it, for a prepass that drew
    /// its materials (schedule.rs, `Health`); None for one while the blur is off, which drew
    /// none and is no frame of Health's (a try drawn there is told on only by a later prepass
    /// that drew its materials with none failing).
    fn finish(&mut self, t0: Instant, frame: Option<bool>) {
        if let Some(failed) = frame {
            let was_off = self.health.off();
            match self.health.end_frame(Instant::now(), failed) {
                Told::Off(n, wait) => {
                    tracing::warn!(
                        "material: {n} frames in a row had a blur failing; materials are drawn without their blur and the clients told, until a blur tried again in {} s is drawn",
                        wait.as_secs_f64()
                    );
                }
                Told::On => tracing::warn!("material: a whole frame drawn with no blur failing; the clients are told the blur is drawn again"),
                Told::Same => {}
            }
            if !failed {
                self.fail_said = false;
            }
            // A failing frame asks for another only while the blur is on; the frame that turns
            // it off, whatever the clients were told, asks for one more, so that the blurs drawn
            // earlier in it go, and their pictures and the scratch with them.
            self.refresh |= (failed && !self.health.off()) || (!was_off && self.health.off());
        }
        self.again = false;
        self.scratch.rest(t0);
        self.stats.sharing_off = self.scratch.is_sharing_off;
        self.stats.working_bytes = self.scratch.bytes();
        self.stats.kept = self.entries.values().filter(|e| e.tex.is_some()).count();
        self.stats.wide = self.entries.values().filter(|e| e.wide_for(t0).is_some()).count();
        let cut = |e: &Entry<T>| e.cut.as_ref().map_or(0, |c| charged(c.of.at).saturating_add(c.shares.len()));
        self.stats.bytes = self.entries.values().fold(self.scratch.bytes(), |s, e| s.saturating_add(e.bytes).saturating_add(cut(e)));
        self.stats.last_prepass_ms = t0.elapsed().as_secs_f64() * 1000.0;
    }
}

/// The bytes of a picture of `at`.
fn picture_bytes(at: Rect) -> usize {
    (at.size.w.max(0) as usize).saturating_mul(at.size.h.max(0) as usize).saturating_mul(4)
}

/// What a material's picture of `at` is charged: its bytes, at least `PICTURE_MIN`.
fn charged(at: Rect) -> usize {
    picture_bytes(at).max(PICTURE_MIN)
}

fn chain_bytes(s: Size<i32, Physical>, levels: usize) -> usize {
    let (mut w, mut h, mut sum) = (s.w.max(1) as usize, s.h.max(1) as usize, 0usize);
    for _ in 0..levels {
        sum = sum.saturating_add(w.saturating_mul(h).saturating_mul(4));
        w = w.div_ceil(2);
        h = h.div_ceil(2);
    }
    sum
}

/// One blur to make.
pub struct Job<'a> {
    /// The material's element, when its blur may wait and share its steps with others.
    pub waits: Option<usize>,
    pub region: Rect,
    pub at: Rect,
    pub seen: &'a [Rect],
    pub parts: &'a [PxPart],
    pub outline: Option<&'a PxPart>,
    pub inside: Option<&'a [Rect]>,
    pub scale: f64,
    /// The check's: fail (OpenGL ES: in the middle of the filter's steps).
    pub fail: bool,
    /// OpenGL ES: the picture drawn by one more step into a picture of the box, the old way,
    /// where it is else the filter's first level (`Cache::is_last_drawn`).
    pub is_last_drawn: bool,
    /// OpenGL ES: the picture is the filter's second level (`Cache::stops_at_two`).
    pub stops_at_two: bool,
}

/// Where a material is: its parts within its outline, cut to the output and made disjoint
/// (`seen`), and their box (`at`). Nothing in front is taken away. None: none of it is on the
/// output.
fn place<T>(m: &MaterialElement<T>, out: Rect) -> Option<(Vec<Rect>, Rect)> {
    let rects: Vec<Rect> = m.parts.iter().filter_map(|p| within(p, m.outline.as_ref())).filter_map(|r| clip(r, out)).collect();
    let at = rects.iter().copied().reduce(merge)?;
    // Each pixel once, whatever the client's rectangles overlap.
    Some((disjoint(rects).unwrap_or_else(|| vec![at]), at))
}

/// The last element in front of the material at `i` of which one opaque rectangle covers all
/// of `at` (`wanted`).
pub(crate) fn covered<R>(elems: &[OutElem<R>], i: usize, at: Rect, scale: f64) -> Option<usize>
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let sc = Scale::from(scale);
    elems[..i].iter().rposition(|e| {
        let g = e.geometry(sc);
        covers(g, at) && e.opaque_regions(sc).into_iter().any(|o| covers(shift(o, g.loc), at))
    })
}

/// Which materials (each its element and its place, front to back) have a use in this frame:
/// those on the output, but one wholly covered (`cover`: by which element) with no material
/// between the two that has a use itself and whose blur reads (`reads`) where it is. The first
/// `LOOKED_MAX` are looked at; one past them has a use.
fn wanted(mats: &[(usize, Option<Rect>)], reads: impl Fn(Rect) -> Rect, mut cover: impl FnMut(usize, Rect) -> Option<usize>) -> Vec<bool> {
    let mut out: Vec<bool> = Vec::with_capacity(mats.len());
    for (k, (i, at)) in mats.iter().enumerate() {
        let on = at.is_some_and(|at| {
            let Some(by) = (k < LOOKED_MAX).then(|| cover(*i, at)).flatten() else { return true };
            mats[..k].iter().zip(&out).any(|((j, b), on)| *on && *j > by && b.is_some_and(|b| meets(reads(b), at)))
        });
        out.push(on);
    }
    out
}

/// The side, in pixels, of the grid that the regions lie on: a texel of the deepest halving (and
/// of the CPU's shrinking a whole number of them, `cpu::factor`).
fn grid(scale: f64) -> i32 {
    1 << levels(sigma_px(scale)).0
}

/// The region a blur of `at` reads: `at` and the blur's reach, out to the grid, within the output.
fn region_of(at: Rect, out: Rect, scale: f64) -> Rect {
    let g = i64::from(grid(scale));
    let (x0, y0, x1, y1) = ends(grow(at, margin(scale)));
    let (down, up) = (|v: i64| v.div_euclid(g) * g, |v: i64| -(-v).div_euclid(g) * g);
    clip(of_ends(down(x0), down(y0), up(x1), up(y1)), out).unwrap_or(at)
}

/// What a blur of `at` costs, in a unit of its own, by the pixels read: its region drawn, halved and
/// doubled (about five and a third for each of its pixels), and the last doubling (eight for each
/// of `at`'s).
fn work(at: Rect, out: Rect, scale: f64) -> u64 {
    let area = |r: Rect| r.size.w.max(0) as u64 * r.size.h.max(0) as u64;
    2 * area(region_of(at, out, scale)) + 3 * area(at)
}

/// What a wide picture for the box `at` is of: the box grown on every side, within the output, for
/// as long as its blur costs at most `WIDE_COSTS` of the box's.
fn wide_of(at: Rect, out: Rect, scale: f64) -> Rect {
    let most = WIDE_COSTS * work(at, out, scale);
    let mut wide = at;
    for by in (1..).map(|k| k * grid(scale)) {
        let next = clip(grow(at, by), out).unwrap_or(at);
        if next == wide || work(next, out, scale) > most {
            break;
        }
        wide = next;
    }
    wide
}

/// The box after `at`, if each of its edges goes on as it came from `last`.
fn next_of(last: Rect, at: Rect) -> Rect {
    let ((a0, b0, a1, b1), (x0, y0, x1, y1)) = (ends(last), ends(at));
    of_ends(2 * x0 - a0, 2 * y0 - b0, 2 * x1 - a1, 2 * y1 - b1)
}

/// What is behind the material at `i` within `region`, as it is now: one walk.
fn behind_of<R>(elems: &[OutElem<R>], i: usize, region: Rect, scale: f64) -> Behind
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let sc = Scale::from(scale);
    let mut b = Behind::default();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for e in &elems[start(elems, i)..] {
        let g = e.geometry(sc);
        if !meets(g, region) {
            continue;
        }
        if b.first.len() < BEHIND_MAX {
            b.first.push((e.id().clone(), e.current_commit(), g));
        } else {
            e.id().hash(&mut h);
            let _ = write!(HashText(&mut h), "{:?}", e.current_commit());
            hash_rect(&mut h, g);
            b.more += 1;
        }
    }
    b.rest = h.finish();
    b
}

/// Where what is behind changed within `region`, from `was` to `now`: past `BEHIND_MAX`, all of it
/// at any change of the rest.
fn changes<R>(elems: &[OutElem<R>], i: usize, was: &Behind, now: &Behind, region: Rect, scale: f64) -> Places
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    if was.more != now.more || was.rest != now.rest {
        return Places(vec![region]);
    }
    let sc = Scale::from(scale);
    let rest = &elems[start(elems, i)..];
    changed_in(rest.iter().map(|e| e.id()), &was.first, &now.first, region, |k, since| rest[k].damage_since(sc, Some(since)))
}

/// `changes`' rule over the ids of the elements behind, in the frame's order (`now` was
/// taken from them in that order): each id is looked at once at most, a cursor going
/// forward, however many of them committed. `damaged(k, since)`: where the element at `k`
/// drew since `since`, from its own corner.
fn changed_in<'a>(
    ids: impl Iterator<Item = &'a Id>,
    was: &[Seen1],
    now: &[Seen1],
    region: Rect,
    mut damaged: impl FnMut(usize, CommitCounter) -> DamageSet<i32, Physical>,
) -> Places {
    let mut places = Places::default();
    let mut add = |r: Rect| {
        if let Some(r) = clip(r, region) {
            places.add(r);
        }
    };
    // Those that went, came or changed their order lie between those that stayed.
    let head = was.iter().zip(now).take_while(|(w, n)| w.0 == n.0).count();
    let tail = was[head..].iter().rev().zip(now[head..].iter().rev()).take_while(|(w, n)| w.0 == n.0).count();
    let (went, came) = (was.len() - tail, now.len() - tail);
    was[head..went].iter().chain(&now[head..came]).for_each(|e| add(e.2));
    let mut ids = ids.enumerate();
    for ((_, wc, wg), (id, nc, g)) in was[..head].iter().chain(&was[went..]).zip(now[..head].iter().chain(&now[came..])) {
        if wg != g {
            add(*wg);
            add(*g);
        } else if wc != nc {
            match ids.by_ref().find(|(_, i)| *i == id) {
                Some((k, _)) => damaged(k, *wc).iter().for_each(|d| add(shift(*d, g.loc))),
                None => add(*g),
            }
        }
    }
    places
}

/// Where the backdrop of the material at `i` starts in the frame's list:
/// past what is its own window's (`skip`).
fn start<R>(elems: &[OutElem<R>], i: usize) -> usize
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let skip = match &elems[i] {
        OutElems::Material(m) => m.skip,
        _ => 0,
    };
    (i + 1).saturating_add(skip).min(elems.len())
}

/// Where a material drawn is opaque: its inside where it is seen (relative
/// to `geo`); nothing past the bound.
fn opaque_of(inside: &[Rect], seen: &[Rect], geo: Rect) -> Vec<Rect> {
    let back = Point::<i32, Physical>::from((geo.loc.x.saturating_neg(), geo.loc.y.saturating_neg()));
    let mut out = Vec::new();
    for a in inside {
        for s in seen {
            if let Some(o) = clip(*a, *s) {
                if out.len() == PIECES_MAX {
                    return Vec::new();
                }
                out.push(shift(o, back));
            }
        }
    }
    out
}

/// What a material draws but for its picture's content: its place, parts, outline and box
/// (schedule.rs, `drawing`).
fn look_of<T>(m: &MaterialElement<T>, at: Rect) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    hash_rect(&mut h, m.geo);
    for part in m.parts.iter().chain(m.outline.iter()) {
        hash_rect(&mut h, part.rect);
        hash_rect(&mut h, part.shape);
        for r in part.radii {
            r.to_bits().hash(&mut h);
        }
    }
    m.outline.is_some().hash(&mut h);
    m.follows.as_ref().map(|f| f.tint).hash(&mut h);
    hash_rect(&mut h, at);
    h.finish()
}

/// Drops the picture of every entry in `fits` (each admitted material's box, front to back) that
/// cannot be of use: of another size or scale than the box. It would be blurred again anyway, and
/// held until its turn it could pass, with the new pictures made before it, what admission summed.
/// A wide one stays while it holds the box and there is room: `spare`, what admission left under
/// the cap. Gives back what is left of that.
fn drop_unfit<K: Hash + Eq, T>(entries: &mut HashMap<K, Entry<T>>, fits: &[(K, Rect)], scale: f64, mut spare: usize) -> usize {
    for (k, at) in fits {
        let Some(e) = entries.get_mut(k).filter(|e| e.tex.is_some()) else { continue };
        let more = e.bytes.saturating_sub(charged(*at));
        let is_wide = e.made.mask.is_none() && covers(e.made.at, *at) && more <= spare;
        if e.made.scale == scale && (e.made.at.size == at.size || is_wide) {
            spare -= more;
        } else {
            (e.tex, e.cut) = (None, None);
            e.bytes = 0;
        }
    }
    spare
}

/// Gives every admitted material of `elems` its picture (OpenGL ES), blurring again
/// what changed. `out`: the pass's pixels.
pub fn prepass_gles(r: &mut GlesRenderer, elems: &mut [OutElem<GlesRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<GlesTexture>) {
    let any = elems.iter().any(|e| matches!(e, OutElems::Material(_)));
    let fills = elems.iter().any(|e| matches!(e, OutElems::Fill(_)));
    // (The fills' corners are cut by the blur's program; with none, they are in steps.)
    let made = (any || fills) && programs(r);
    if any && !cache.no_programs && !made {
        // Drawn without, and the clients told (render.rs, after the frame).
        cache.no_programs = true;
    }
    if any && !cache.no_programs {
        // The blur's taps read between texels.
        let _ = r.upscale_filter(smithay::backend::renderer::TextureFilter::Linear);
        let _ = r.downscale_filter(smithay::backend::renderer::TextureFilter::Linear);
    }
    share(elems, scale);
    let fill = |r: &mut GlesRenderer, elems: &mut [OutElem<GlesRenderer>], fills: &mut _| crate::fill::prepass_gles(r, elems, scale, out, fills, made);
    prepass(
        r,
        elems,
        scale,
        out,
        cache,
        false,
        fill,
        |r, scratch, old, stats, behind, job| {
            if job.waits.is_none() {
                scratch.room_for((job.region.size, levels(sigma_px(job.scale)).0));
            }
            blur_gles(r, behind, job, &mut scratch.gles_chain, &mut scratch.queue, old, stats)
        },
        |r, scratch, stats, elems| flush(r, elems, scale, scratch, stats),
        |r, job, old| cut_gles(r, job, old.map(|c| c.tex)).map(|tex| Cut { tex, of: job.of.clone(), shares: Vec::new() }),
    );
    share(elems, scale);
}

/// Gives every admitted material of `elems` its picture (pixman), as `prepass_gles`.
pub fn prepass_pixman(r: &mut PixmanRenderer, elems: &mut [OutElem<PixmanRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<PixmanTexture>) {
    share(elems, scale);
    let fill = |r: &mut PixmanRenderer, elems: &mut [OutElem<PixmanRenderer>], fills: &mut _| crate::fill::prepass_pixman(r, elems, scale, out, fills);
    prepass(r, elems, scale, out, cache, true, fill, |r, scratch, _, stats, behind, job| blur_pixman(r, behind, job, &mut scratch.pixman, stats), |_, _, _, _| Vec::new(), cut_pixman);
    share(elems, scale);
}

/// A material's own geometry, as the prepass reads it after `enter`.
struct Own {
    key: Key,
    parts: Vec<PxPart>,
    outline: Option<PxPart>,
    geo: Rect,
    grabbed: bool,
    look: u64,
    follows: Option<Follow>,
}

/// A followed blur to be cut: the blur's picture and what it covers (the pass's pixels), the
/// surface's element, and the blur's parts.
struct CutJob<'a, R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw>
where
    R::TextureId: Clone + Texture + Send + 'static,
{
    blurred: &'a R::TextureId,
    covers: Rect,
    surface: &'a OutElem<R>,
    parts: &'a [PxPart],
    of: &'a CutOf,
    scale: f64,
}

/// The prepass: each material's geometry cut to the guarded output (`enter`), admission
/// (schedule.rs, `admit`), the pictures of all others dropped, then each admitted material,
/// back to front, kept or blurred (schedule.rs, `decide`). Back to front, a material sees the
/// new pictures of those behind it in the same frame. `masked`: the picture holds the coverage
/// (pixman: reused only with the same mask, and the move rule).
///
/// `fill` is the fills' own prepass (fill.rs), which comes first: a blur reads the fills of the
/// windows behind it. A fill is of another color where nothing is blurred behind it
/// (`Cache::settle` there), which the admission says: the few frames in which that changes for
/// one run it again.
#[allow(clippy::too_many_arguments)]
fn prepass<R, F, S, C>(
    r: &mut R,
    elems: &mut [OutElem<R>],
    scale: f64,
    out: Size<i32, Physical>,
    cache: &mut Cache<R::TextureId>,
    masked: bool,
    fill: impl Fn(&mut R, &mut [OutElem<R>], &mut crate::fill::Cache<R::TextureId>),
    mut blur: F,
    mut shared: S,
    mut cut: C,
) where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
    // Given the picture kept before (to be written again) and the counts to add to.
    // Gives the texture and the pass's pixels it covers.
    // Writes the pictures of the blurs that wait, if any: gives the elements of those that got
    // none, and why.
    S: FnMut(&mut R, &mut Scratch, &mut Stats, &[OutElem<R>]) -> Vec<(usize, String)>,
    // Given the picture kept before (to be written again): a followed blur cut by its surface.
    C: FnMut(&mut R, &CutJob<'_, R>, Option<Cut<R::TextureId>>) -> Result<Cut<R::TextureId>, String>,
    F: FnMut(&mut R, &mut Scratch, Option<R::TextureId>, &mut Stats, &[OutElem<R>], &Job<'_>) -> Result<(R::TextureId, Rect), String>,
{
    let front = cache.front.unwrap_or(usize::MAX).min(elems.len());
    fill(r, &mut elems[..front], &mut cache.fills);
    let t0 = Instant::now();
    cache.again |= cache.reblur;
    let out_rect = Rectangle::from_size(out);
    let idx: Vec<usize> = elems[..front].iter().enumerate().filter_map(|(i, e)| matches!(e, OutElems::Material(_)).then_some(i)).collect();
    if cache.no_programs || cache.health.off() {
        // Off: one blur tried again when its time comes, of a small picture of our own through
        // the same passes, over nothing (so that no client's material, nor its content, is
        // needed: a client told the blur is off may stop declaring one, or cover it whole);
        // one that succeeds turns it on for the next frame (schedule.rs, `Health`). Nothing is placed
        // or admitted while off, and this prepass is no frame of Health's (`finish`).
        let now = Instant::now();
        if !cache.no_programs && cache.health.due(now) {
            let at = Rectangle::from_size((out.w.clamp(1, TRY_PX), out.h.clamp(1, TRY_PX)).into());
            let parts = [PxPart::new(at, [0.0; 4])];
            let (seen, inside) = ([at], [at]);
            let job = Job { waits: None, region: region_of(at, out_rect, scale), at, seen: &seen, parts: &parts, outline: None, inside: Some(&inside), scale, fail: cache.fail, is_last_drawn: cache.is_last_drawn, stops_at_two: cache.stops_at_two };
            // Counted with neither the blurs nor their pieces.
            let res = blur(r, &mut cache.scratch, None, &mut Stats::default(), &[], &job).map(|_| ());
            cache.tried_again(now, res);
        }
        for &i in &idx {
            if let OutElems::Material(m) = &mut elems[i] {
                m.take_no_part();
            }
        }
        if cache.fills.settle(elems, |_| false) {
            fill(r, elems, &mut cache.fills);
        }
        cache.entries.clear();
        cache.scratch = Scratch::default();
        cache.stats.materials = idx.len();
        cache.stats.admitted = 0;
        cache.stats.regions.clear();
        cache.finish(t0, None);
        return;
    }
    let guard = guard_of(out, scale);
    for &i in &idx {
        if let OutElems::Material(m) = &mut elems[i] {
            m.enter(guard);
        }
    }
    // 1. Admission (schedule.rs), and the pictures of all others dropped before anything is made.
    let places: Vec<Option<(Vec<Rect>, Rect)>> = idx.iter().map(|&i| if let OutElems::Material(m) = &elems[i] { place(m, out_rect) } else { None }).collect();
    let ranks: Vec<u8> = idx.iter().map(|&i| if let OutElems::Material(m) = &elems[i] { m.rank } else { 2 }).collect();
    let kept_max = PICTURES_OUTPUTS.saturating_mul(picture_bytes(out_rect));
    // One without a use takes no part: not turned away by a cap.
    let mats: Vec<(usize, Option<Rect>)> = idx.iter().zip(&places).map(|(&i, p)| (i, p.as_ref().map(|(_, at)| *at))).collect();
    let wanted = wanted(&mats, |at| region_of(at, out_rect, scale), |i, at| covered(elems, i, at, scale));
    let admitted = admit(&ranks, ADMIT_MAX, kept_max, |k| mats[k].1.filter(|_| wanted[k]).map(charged));
    let keys: HashSet<Key> =
        idx.iter().zip(&admitted).filter(|(_, a)| **a).filter_map(|(&i, _)| if let OutElems::Material(m) = &elems[i] { Some(m.key.clone()) } else { None }).collect();
    if cache.fills.settle(&mut elems[..front], |k| keys.contains(k)) {
        fill(r, &mut elems[..front], &mut cache.fills);
    }
    cache.entries.retain(|k, _| keys.contains(k));
    // An admitted one's old picture that no longer fits (another size or scale) goes now, not at
    // its turn: the pictures held never pass what admission summed.
    let fits: Vec<(Key, Rect)> = (0..idx.len())
        .filter(|&k| admitted[k])
        .filter_map(|k| match (&elems[idx[k]], &places[k]) {
            (OutElems::Material(m), Some((_, at))) => Some((m.key.clone(), *at)),
            _ => None,
        })
        .collect();
    // What admission left under the cap is for the wide pictures, those there are first.
    let spare = fits.iter().fold(kept_max, |left, (_, at)| left.saturating_sub(charged(*at)));
    let mut spare = drop_unfit(&mut cache.entries, &fits, scale, spare);
    // The working pictures of sizes no longer called for go before any are made: a window
    // being resized leaves none behind. Called for: what each material's blur reads now,
    // what its wide picture was made from, and, while it is moved and not resized, a grid's
    // step either way, since what it reads changes by that as it goes.
    let reads: Vec<_> = fits
        .iter()
        .map(|(key, at)| {
            let entry = cache.entries.get(key);
            let made = entry.filter(|e| e.tex.is_some()).map(|e| e.made.region.size);
            let is_recent = |when: Option<Instant>| when.is_some_and(|t| t0.saturating_duration_since(t) < REST);
            let is_moved = entry.is_some_and(|e| {
                let is_moving = e.last.is_some_and(|last| last.size == at.size && (last != *at || is_recent(e.moved_at)));
                is_moving && !is_recent(e.resized_at)
            });
            (region_of(*at, out_rect, scale).size, made, is_moved)
        })
        .collect();
    let step = grid(scale);
    let is_called_for = |size: Size<i32, Physical>| {
        reads.iter().any(|&(now, made, is_moved)| size == now || Some(size) == made || (is_moved && (size.w - now.w).abs() <= step && (size.h - now.h).abs() <= step))
    };
    cache.scratch.gles_chain.retain(is_called_for);
    cache.scratch.pixman.retain(is_called_for);
    let limit = match SCRATCH_LIMIT.load(Ordering::Relaxed) {
        0 => PICTURES_OUTPUTS.saturating_mul(picture_bytes(out_rect)),
        forced => forced,
    };
    (cache.scratch.limit, cache.scratch.pixman.limit) = (limit, limit);
    let st = &mut cache.stats;
    st.materials = idx.len();
    st.admitted = keys.len();
    st.regions.clear();
    st.shared = [0; 3];
    let over = (0..idx.len()).filter(|&k| wanted[k] && !admitted[k]).count();
    st.without = st.without.saturating_add(over as u64);
    if over > 0 && !st.told_over {
        st.told_over = true;
        tracing::warn!("material: more materials than the caps take ({ADMIT_MAX}, or {PICTURES_OUTPUTS} outputs' worth of pictures); those past them are drawn without their blur");
    }
    let own = |elems: &[OutElem<R>], i: usize, at: Rect| -> Option<Own> {
        let OutElems::Material(m) = &elems[i] else { return None };
        Some(Own { key: m.key.clone(), parts: m.parts.clone(), outline: m.outline, geo: m.geo, grabbed: m.grabbed, look: look_of(m, at), follows: m.follows.clone() })
    };
    if keys.is_empty() {
        // None admitted: the passes' scratch pictures go too.
        cache.scratch = Scratch::default();
    }
    // 2. Back to front: each kept or blurred, and its element given its picture.
    let mut failed = false;
    // Those whose pictures are written together, at the end or before a blur that reads one:
    // each its element, its box, and how it looks. And those that then got none, and why.
    let mut waiting: Vec<(usize, Rect, u64)> = Vec::new();
    let mut broken: Vec<((usize, Rect, u64), String)> = Vec::new();
    // The old last step's picture is not one the shared steps write.
    let may_wait = !masked && !cache.is_last_drawn && !ALONE.load(Ordering::Relaxed);
    for k in (0..idx.len()).rev() {
        let i = idx[k];
        let (Some((seen, at)), Some(o)) = (places[k].clone().filter(|_| admitted[k]), places[k].as_ref().and_then(|(_, at)| own(elems, i, *at))) else {
            if let OutElems::Material(m) = &mut elems[i] {
                m.take_no_part();
            }
            continue;
        };
        let entry = cache.entries.entry(o.key.clone()).or_insert_with(|| Entry { goes_without: cache.follows_without, ..Entry::new() });
        let region = region_of(at, out_rect, scale);
        cache.stats.regions.push((region.size.w, region.size.h));
        let made = Made { scale, at, region, mask: masked.then(|| Mask::of(at, &o.parts, o.outline.as_ref(), &seen)) };
        // What changed behind since the last frame, where the picture was made from: remembered,
        // and of account where this frame's box reads.
        let now = behind_of(elems, i, entry.made.region, scale);
        let news = changes(elems, i, &entry.behind, &now, entry.made.region, scale);
        entry.behind = now;
        let changed = news.meet(region);
        news.0.into_iter().for_each(|r| entry.places.add(r));
        if changed {
            entry.stirred.stir(t0);
        }
        let moves = entry.last.is_some_and(|last| last != at);
        if moves {
            entry.moved_at = Some(t0);
        }
        if entry.last.is_some_and(|last| last.size != at.size) {
            entry.resized_at = Some(t0);
        }
        let reusable = entry.tex.is_some() && entry.made.drawn_at(&made).is_some();
        let moved = entry.made.at.loc != at.loc;
        let rested = !moves && entry.wide_for(t0).is_some_and(|t| t >= REST);
        let stale = cache.again || rested || entry.tex.is_none() || !entry.made.shows(&made, out_rect) || entry.places.meet(region);
        // A wide picture for this box, if there is room, and if the next one, going on as it does,
        // is in it too. The room its own old picture takes is free again.
        let spared = entry.bytes.saturating_sub(charged(at));
        let wide = entry.last.filter(|_| stale && moves && !masked && !cache.again).map(|last| (wide_of(at, out_rect, scale), last)).filter(|(w, last)| {
            clip(next_of(*last, at), out_rect).is_some_and(|next| covers(*w, next)) && charged(*w) - charged(at) <= spare + spared
        });
        let slow = masked && cache.freeze.unwrap_or(median(&entry.times) > FREEZE_OVER_MS);
        let quiet = entry.stirred.quiet(t0);
        let (dec, frozen) = decide(Now { stale, reusable, moved, grabbed: o.grabbed && !cache.again, slow, moves, changed, quiet, wide: wide.is_some() });
        if frozen {
            cache.stats.frozen = cache.stats.frozen.saturating_add(1);
        }
        // (By a whole record of its blurs: the first are of a cold start.)
        cache.follows_without |= o.follows.is_some() && slow && !quiet && entry.times.len() >= TIMES;
        let goes_without = entry.goes_without && o.follows.is_some();
        let dec = if goes_without { Decision::Keep } else { dec };
        if goes_without {
            entry.tex = None;
            entry.bytes = 0;
        }
        let mut blurred = false;
        if dec != Decision::Keep {
            // The stale picture is no longer drawn, whatever happens: a failure draws it
            // without. The blur may write the new one over it.
            let old = entry.tex.take();
            entry.bytes = 0;
            spare += spared;
            let made = match wide {
                Some((at, _)) if dec == Decision::Wide => Made { at, region: region_of(at, out_rect, scale), ..made },
                _ => made,
            };
            let ins = inside(&o.parts, o.outline.as_ref());
            // It waits with the others unless it reads one of them: their pictures are
            // written first, and it begins the next that wait.
            if waiting.iter().any(|&(_, under, _)| meets(under, made.region)) {
                let lost = written(&mut waiting, shared(r, &mut cache.scratch, &mut cache.stats, elems));
                // This one reads them: a picture nobody wrote goes from its element now, the
                // rest of what is kept of it after the last (its entry is borrowed here).
                for &((i, ..), _) in &lost {
                    if let OutElems::Material(m) = &mut elems[i] {
                        m.lose_picture();
                    }
                }
                broken.extend(lost);
            }
            // (One that is followed is read at once, to be cut.)
            let waits = may_wait && !cache.scratch.is_sharing_off && o.follows.is_none();
            let job = Job { waits: waits.then_some(i), region: made.region, at: made.at, seen: &seen, parts: &o.parts, outline: o.outline.as_ref(), inside: ins.as_deref(), scale, fail: cache.fail, is_last_drawn: cache.is_last_drawn, stops_at_two: cache.stops_at_two };
            let tm = Instant::now();
            let res = blur(r, &mut cache.scratch, old, &mut cache.stats, &elems[start(elems, i)..], &job);
            let st = &mut cache.stats;
            match res {
                Ok((tex, covers)) => {
                    entry.covers = covers;
                    blurred = true;
                    entry.bytes = charged(made.at);
                    spare = spare.saturating_sub(entry.bytes.saturating_sub(charged(at)));
                    entry.tex = Some(tex);
                    if waits {
                        waiting.push((i, at, o.look));
                    }
                    // As it is now: what behind was made again in this frame is in this picture.
                    entry.behind = behind_of(elems, i, made.region, scale);
                    entry.places = Places::default();
                    entry.made = made;
                    st.blurs = st.blurs.saturating_add(1);
                    st.wide_blurs = st.wide_blurs.saturating_add(u64::from(dec == Decision::Wide));
                    // One that waits is timed when it is written.
                    if !waits {
                        st.timed(tm.elapsed());
                        entry.times.push(st.last_blur_ms);
                        if entry.times.len() > TIMES {
                            entry.times.remove(0);
                        }
                    }
                }
                Err(e) => {
                    failed = true;
                    st.failed = st.failed.saturating_add(1);
                    if !cache.fail_said {
                        cache.fail_said = true;
                        tracing::warn!("material: a blur could not be drawn ({e}); drawn without in this frame");
                    }
                }
            }
        }
        entry.last = entry.tex.is_some().then_some(at);
        // No blur, no cut: an old one shows what was behind then.
        if entry.tex.is_none() || o.follows.is_none() {
            entry.cut = None;
        }
        if let Some(f) = &o.follows {
            // By its surface's picture of this frame: the element that is drawn over it.
            let surface = elems[..i].iter().rfind(|e| *e.id() == f.surface);
            let back = Point::from((at.loc.x.saturating_neg(), at.loc.y.saturating_neg()));
            let of = surface.map(|e| CutOf { at, tint: f.tint, look: o.look, commit: e.current_commit(), surface: shift(e.geometry(Scale::from(scale)), back) });
            if blurred || entry.cut.as_ref().map(|c| &c.of) != of.as_ref() {
                let old = entry.cut.take();
                if let (Some(tex), Some(surface), Some(of)) = (&entry.tex, surface, of) {
                    let covers = if masked { at } else { entry.covers };
                    let tm = Instant::now();
                    match cut(r, &CutJob { blurred: tex, covers, surface, parts: &o.parts, of: &of, scale }, old) {
                        Ok(c) => {
                            entry.cut = Some(c);
                            // On the CPU the frame waits for both.
                            if masked && blurred && let Some(last) = entry.times.last_mut() {
                                *last += tm.elapsed().as_secs_f64() * 1000.0;
                            }
                        }
                        Err(e) => {
                            failed = true;
                            cache.stats.failed = cache.stats.failed.saturating_add(1);
                            if !cache.fail_said {
                                cache.fail_said = true;
                                tracing::warn!("material: a blur could not be cut by its surface ({e}); drawn without in this frame");
                            }
                        }
                    }
                }
            }
        }
        let is_drawn = if o.follows.is_some() { entry.cut.is_some() } else { entry.tex.is_some() };
        let drew = drawing(o.look, is_drawn);
        if blurred || drew != entry.drawn {
            // Where it was and where it is, each within the output: a material's place may
            // lie past it (a window dragged partly off, a popup the client placed so).
            let was = entry.geo.unwrap_or(o.geo);
            if let Some(d) = [was, o.geo].into_iter().filter_map(|g| clip(g, out_rect)).reduce(merge) {
                entry.bag.add([d]);
            }
        }
        entry.geo = Some(o.geo);
        entry.drawn = drew;
        let (tex, inside_px, edges_px, opaque) = match &entry.tex {
            _ if o.follows.is_some() => (entry.cut.as_ref().map(|c| (c.tex.clone(), at)), Vec::new(), Vec::new(), Vec::new()),
            Some(tx) => {
                let (ins, edges_px) = pieces(&o.parts, o.outline.as_ref());
                let opaque = opaque_of(&ins, &seen, o.geo);
                // A frozen one is drawn where the material is now, any other where it was made.
                (Some((tx.clone(), if masked { at } else { entry.covers })), ins, edges_px, opaque)
            }
            None => (None, Vec::new(), Vec::new(), Vec::new()),
        };
        let (id, snap) = (entry.id.clone(), entry.bag.snapshot());
        if let OutElems::Material(el) = &mut elems[i] {
            // Its element as the last frame left it, with its damage.
            el.id = id;
            el.damage = snap;
            el.tex = tex;
            el.opaque = opaque;
            el.inside = inside_px;
            el.edges = edges_px;
        }
    }
    if !waiting.is_empty() {
        broken.extend(written(&mut waiting, shared(r, &mut cache.scratch, &mut cache.stats, elems)));
    }
    let is_one_lost = failed || !broken.is_empty();
    failed |= !broken.is_empty() && !FAIL_WAITING.load(Ordering::Relaxed);
    unwritten(elems, &mut cache.entries, &mut cache.stats, broken);
    if is_one_lost && cache.fills.settle(elems, |k| cache.entries.get(k).is_some_and(|e| e.tex.is_some())) {
        fill(r, elems, &mut cache.fills);
    }
    cache.finish(t0, Some(failed));
}

/// The ones that waited have been written, but those `lost` names: given back with what
/// `waiting` holds of each.
fn written(waiting: &mut Vec<(usize, Rect, u64)>, lost: Vec<(usize, String)>) -> Vec<((usize, Rect, u64), String)> {
    let of = |(i, why): (usize, String)| waiting.iter().find(|w| w.0 == i).map(|w| (*w, why));
    let lost = lost.into_iter().filter_map(of).collect();
    waiting.clear();
    lost
}

/// Those whose pictures could not be written after all, neither together nor each on its own:
/// drawn without their blur, as one whose blur fails at once is.
fn unwritten<R>(elems: &mut [OutElem<R>], entries: &mut HashMap<Key, Entry<R::TextureId>>, stats: &mut Stats, broken: Vec<((usize, Rect, u64), String)>)
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    for ((i, _, look), why) in broken {
        tracing::warn!("material: a blur could not be drawn ({why}); drawn without in this frame");
        let OutElems::Material(m) = &mut elems[i] else { continue };
        if let Some(entry) = entries.get_mut(&m.key) {
            (entry.tex, entry.bytes, entry.last) = (None, 0, None);
            entry.drawn = drawing(look, false);
        }
        stats.blurs = stats.blurs.saturating_sub(1);
        stats.failed = stats.failed.saturating_add(1);
        m.lose_picture();
    }
}

/// The backdrop behind a material drawn into a picture of `region`.
fn draw_behind<R>(r: &mut R, target: &mut R::Framebuffer<'_>, behind: &[OutElem<R>], region: Rect, scale: f64) -> Result<(), String>
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    draw_onto(r, target, behind, region, scale, BG).map(|_| ())
}

/// The elements that the blur of the material at `i` shows, of those behind it: what its picture
/// is made from, but for what another of them hides there. None of an element that is no
/// material, or is drawn without; and none, without the work of finding what hides what, where
/// no one opaque rectangle hides all of them and none is `sought`.
pub(crate) fn read_by<R>(elems: &[OutElem<R>], i: usize, out: Size<i32, Physical>, scale: f64, sought: impl Fn(&OutElem<R>) -> bool) -> Vec<Id>
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let OutElems::Material(m) = &elems[i] else { return Vec::new() };
    let out = Rectangle::from_size(out);
    // Of its box, though its picture may be a wide one: what that one alone holds is seen nowhere.
    let Some((_, at)) = place(m, out).filter(|_| m.tex.is_some()) else { return Vec::new() };
    let region = region_of(at, out, scale);
    let behind = &elems[start(elems, i)..];
    let may_show = |(j, e): (usize, &OutElem<R>)| {
        sought(e) && clip(e.geometry(Scale::from(scale)), region).is_some_and(|there| covered(behind, j, there, scale).is_none())
    };
    if !behind.iter().enumerate().any(may_show) {
        return Vec::new();
    }
    let behind = picture_of(behind, region, scale);
    // The tracker's own answer to what such a picture draws (`draw_onto`), without drawing it.
    let Ok((_, states)) = OutputDamageTracker::new(region.size, scale, Transform::Normal).damage_output(0, &behind) else { return Vec::new() };
    behind.iter().map(|e| e.id().clone()).filter(|id| states.element_was_presented(id.clone())).collect()
}

/// `elems` that meet `region`, as a picture of it alone has them.
fn picture_of<E: Element>(elems: &[E], region: Rect, scale: f64) -> Vec<Moved<'_, E>> {
    let sc = Scale::from(scale);
    elems.iter().filter(|e| meets(e.geometry(sc), region)).map(|e| Moved { inner: e, by: region.loc }).collect()
}

/// `elems` drawn into a picture of `region` (the pass's pixels), over `clear`: what is seen of them.
pub(crate) fn draw_onto<R>(r: &mut R, target: &mut R::Framebuffer<'_>, elems: &[OutElem<R>], region: Rect, scale: f64, clear: [f32; 4]) -> Result<RenderElementStates, String>
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut dt = OutputDamageTracker::new(region.size, scale, Transform::Normal);
    let done = dt.render_output(r, target, 0, &picture_of(elems, region, scale), clear).map_err(|e| format!("{e:?}"))?;
    Ok(done.states)
}

/// The programs of the blur, compiled once into the renderer's context.
#[derive(Clone)]
struct Programs {
    down: Step,
    up: Step,
    last: Step,
    /// `down` and `up` with each tap held within bounds, for the shared steps. None: they
    /// could not be made, and each blur is on its own.
    within: Option<(Step, Step)>,
    cut: GlesTexProgram,
    sat: GlesTexProgram,
    share: GlesTexProgram,
    /// What the filter asks the driver for once and keeps: the framebuffer it draws through
    /// and the quad's corners. They go with the context.
    fbo: ffi::types::GLuint,
    /// The longest side the card takes a picture of.
    most: ffi::types::GLint,
    quad: ffi::types::GLuint,
}

/// A program of the filter's, drawn by `filter`, with where its inputs are. Ours, not one of the
/// library's: its programs can be used in its own frames only. It goes with the context.
#[derive(Clone, Copy)]
struct Step {
    program: ffi::types::GLuint,
    size: ffi::types::GLint,
    matrix: ffi::types::GLint,
    tex_matrix: ffi::types::GLint,
    off: ffi::types::GLint,
    /// -1 where the program holds its taps to nothing.
    bounds: ffi::types::GLint,
}

/// The quad a step draws, as a strip. `VERTEX` places it over the whole target (`size` pixels,
/// `matrix` to clip space) and `tex_matrix` takes a pixel there to the source's texture
/// coordinates: in pixels first, as the library's own drawing does, so that the rounding, and
/// with it the picture, is the same to the pixel.
const QUAD: [f32; 8] = [1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0];
const VERTEX: &str = r#"#version 100
attribute vec2 vert;
uniform vec2 size;
uniform mat3 matrix;
uniform mat3 tex_matrix;
varying vec2 v_coords;
void main() {
    vec3 px = vec3(vert * size, 1.0);
    v_coords = (tex_matrix * px).xy;
    gl_Position = vec4(matrix * px, 1.0);
}
"#;

/// `VERTEX` and `shader(body)` linked, what never changes set.
fn step(gl: &ffi::Gles2, body: &str) -> Result<Step, String> {
    let fragment = shader(body);
    // SAFETY: the context is current (`with_context`); every pointer is to memory that lives
    // through the call, the sources with their lengths, the names ending in 0.
    unsafe {
        let program = gl.CreateProgram();
        for (kind, src) in [(ffi::VERTEX_SHADER, VERTEX), (ffi::FRAGMENT_SHADER, fragment.as_str())] {
            let one = gl.CreateShader(kind);
            gl.ShaderSource(one, 1, &src.as_ptr().cast(), &(src.len() as i32));
            gl.CompileShader(one);
            gl.AttachShader(program, one);
            // It goes with the program.
            gl.DeleteShader(one);
        }
        gl.BindAttribLocation(program, 0, c"vert".as_ptr().cast());
        gl.LinkProgram(program);
        let mut linked = 0;
        gl.GetProgramiv(program, ffi::LINK_STATUS, &mut linked);
        if linked == 0 {
            gl.DeleteProgram(program);
            return Err("a step of the filter does not link".into());
        }
        let at = |name: &std::ffi::CStr| gl.GetUniformLocation(program, name.as_ptr().cast());
        gl.UseProgram(program);
        gl.Uniform1i(at(c"tex"), 0);
        gl.Uniform1f(at(c"alpha"), 1.0);
        gl.Uniform1f(at(c"sat"), SATURATION);
        gl.UseProgram(0);
        Ok(Step { program, size: at(c"size"), matrix: at(c"matrix"), tex_matrix: at(c"tex_matrix"), off: at(c"off"), bounds: at(c"bounds") })
    }
}

/// The texture programs' frame, as Smithay's texture shader has it (as
/// render.rs's `ROUND_FRAG`), around a body that sets `color`.
fn shader(body: &str) -> String {
    format!(
        r#"#version 100

//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

precision highp float;
#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

{body}

#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif

    gl_FragColor = color;
}}
"#
    )
}

/// A halving: the texel's corner and four diagonal taps `off` away (in the
/// texture's coordinates).
const DOWN: &str = r#"
uniform vec2 off;
void main() {
    vec4 s = texture2D(tex, v_coords) * 4.0;
    s += texture2D(tex, v_coords - off);
    s += texture2D(tex, v_coords + off);
    s += texture2D(tex, v_coords + vec2(off.x, -off.y));
    s += texture2D(tex, v_coords - vec2(off.x, -off.y));
    vec4 color = s / 8.0 * alpha;
"#;

/// A doubling: four taps on the axes twice `off` away, four diagonal ones
/// `off` away weighed twice.
const UP: &str = r#"
uniform vec2 off;
vec4 up8() {
    vec4 s = texture2D(tex, v_coords + vec2(-2.0 * off.x, 0.0));
    s += texture2D(tex, v_coords + vec2(2.0 * off.x, 0.0));
    s += texture2D(tex, v_coords + vec2(0.0, -2.0 * off.y));
    s += texture2D(tex, v_coords + vec2(0.0, 2.0 * off.y));
    s += texture2D(tex, v_coords + vec2(-off.x, -off.y)) * 2.0;
    s += texture2D(tex, v_coords + vec2(off.x, -off.y)) * 2.0;
    s += texture2D(tex, v_coords + vec2(off.x, off.y)) * 2.0;
    s += texture2D(tex, v_coords + vec2(-off.x, off.y)) * 2.0;
    return s / 12.0;
}
void main() {
    vec4 color = up8() * alpha;
"#;

/// `body` with every tap held within `bounds` (the first and the last texel's middle, as
/// clamp to edge has it), for a part of a picture that is a picture of its own to the filter.
fn holding(body: &str) -> String {
    let held = "uniform vec4 bounds;\nvec4 tap(vec2 p) { return texture2D(tex, clamp(p, bounds.xy, bounds.zw)); }\n";
    format!("{held}{}", body.replace("texture2D(tex, ", "tap("))
}

/// The last doubling, then the saturation: the W3C matrix in straight sRGB
/// with Rec. 709's weights, clamped (the backdrop is opaque).
const LAST: &str = r#"
uniform vec2 off;
uniform float sat;
vec4 up8() {
    vec4 s = texture2D(tex, v_coords + vec2(-2.0 * off.x, 0.0));
    s += texture2D(tex, v_coords + vec2(2.0 * off.x, 0.0));
    s += texture2D(tex, v_coords + vec2(0.0, -2.0 * off.y));
    s += texture2D(tex, v_coords + vec2(0.0, 2.0 * off.y));
    s += texture2D(tex, v_coords + vec2(-off.x, -off.y)) * 2.0;
    s += texture2D(tex, v_coords + vec2(off.x, -off.y)) * 2.0;
    s += texture2D(tex, v_coords + vec2(off.x, off.y)) * 2.0;
    s += texture2D(tex, v_coords + vec2(-off.x, off.y)) * 2.0;
    return s / 12.0;
}
void main() {
    vec4 c = up8();
    float l = dot(c.rgb, vec3(0.2126, 0.7152, 0.0722));
    vec4 color = vec4(clamp(mix(vec3(l), c.rgb, sat), 0.0, 1.0), 1.0) * alpha;
"#;

/// The picture cut by the coverage rule (the module's): o·(1 − Π(1 − cᵢ)) over the first
/// `count` parts (each a rectangle and one radius), o the outline's (none when `orect`'s width
/// is 0), each render.rs's continuous corner (`sd_continuous`).
const CUT: &str = r#"
uniform mat3 to_px;
uniform vec4 rects[16];
uniform vec4 rads[4];
uniform float count;
uniform vec4 orect;
uniform vec4 oradii;
uniform vec4 tone;
uniform float sat;

float sd_continuous(vec2 p, vec2 hs, float r) {
    float m = min(hs.x, hs.y);
    bool pill = r >= m;
    float e = pill ? m : min(1.25 * r, m);
    float n = pill ? 2.14354693 : 2.82842712;
    vec2 q = hs - abs(p);
    vec2 v = vec2(e) - q;
    if (v.x <= 0.0 || v.y <= 0.0 || e <= 0.0) {
        return max(-q.x, -q.y);
    }
    vec2 a = v / e;
    float f = pow(pow(a.x, n) + pow(a.y, n), 1.0 / n);
    vec2 g = pow(a / f, vec2(n - 1.0));
    return e * (f - 1.0) / max(length(g), 1e-6);
}

float cover(vec2 px, vec4 r, vec4 rad) {
    vec2 hs = r.zw * 0.5;
    vec2 c = px - r.xy - hs;
    if (abs(c.x) > hs.x || abs(c.y) > hs.y) {
        return 0.0;
    }
    float k = c.x < 0.0 ? (c.y < 0.0 ? rad.x : rad.w) : (c.y < 0.0 ? rad.y : rad.z);
    if (k <= 0.0) {
        return 1.0;
    }
    return clamp(0.5 - sd_continuous(c, hs, min(k, min(hs.x, hs.y))), 0.0, 1.0);
}

void main() {
    vec2 px = (to_px * vec3(gl_FragCoord.xy, 1.0)).xy;
    float miss = 1.0;
    for (int k = 0; k < 16; k++) {
        if (float(k) >= count) {
            break;
        }
        vec4 rv = rads[k / 4];
        int j = k - (k / 4) * 4;
        float r = j == 0 ? rv.x : (j == 1 ? rv.y : (j == 2 ? rv.z : rv.w));
        miss *= 1.0 - cover(px, rects[k], vec4(r));
    }
    float o = orect.z > 0.0 ? cover(px, orect, oradii) : 1.0;
    float share = o * (1.0 - miss);
    vec4 t = texture2D(tex, v_coords);
    float l = dot(t.rgb, vec3(0.2126, 0.7152, 0.0722));
    vec4 color = vec4(clamp(mix(vec3(l), t.rgb, sat), 0.0, 1.0), t.a) * alpha * share * tone;
"#;

/// A surface's picture as the share of the blur behind it (`share_of`), `rest` its tint's opacity.
const SHARE: &str = r#"
uniform float rest;
void main() {
    float a = texture2D(tex, v_coords).a * alpha;
#if defined(NO_ALPHA)
    a = alpha;
#endif
    // A quarter of a step of 8 bits: a at rest is at rest.
    vec4 color = vec4(a > rest - 0.001 ? 1.0 : a * (1.0 - rest) / (rest * (1.0 - a)));
"#;

/// The picture as it is, its saturation raised by `sat` (`LAST`'s matrix).
const SAT: &str = r#"
uniform float sat;
void main() {
    vec4 t = texture2D(tex, v_coords);
    float l = dot(t.rgb, vec3(0.2126, 0.7152, 0.0722));
    vec4 color = vec4(clamp(mix(vec3(l), t.rgb, sat), 0.0, 1.0), 1.0) * alpha;
"#;

/// Compile the blur's programs into the renderer's context, once; false if
/// they cannot be (materials are then drawn without their blur, logged once,
/// and the clients told: `Cache::failed`).
pub(crate) fn programs(r: &mut GlesRenderer) -> bool {
    if r.egl_context().user_data().get::<Programs>().is_some() {
        return true;
    }
    #[derive(Default)]
    struct Failed;
    if r.egl_context().user_data().get::<Failed>().is_some() {
        return false;
    }
    let made = (|| -> Result<Programs, String> {
        let (down, up, last) = r.with_context(|gl| Ok::<_, String>((step(gl, DOWN)?, step(gl, UP)?, step(gl, LAST)?))).map_err(|e| e.to_string())??;
        let within = r.with_context(|gl| Ok::<_, String>((step(gl, &holding(DOWN))?, step(gl, &holding(UP))?))).map_err(|e| e.to_string())?.ok();
        let cut = r
            .compile_custom_texture_shader(
                shader(CUT),
                &[
                    UniformName::new("to_px", UniformType::Matrix3x3),
                    UniformName::new("orect", UniformType::_4f),
                    UniformName::new("oradii", UniformType::_4f),
                    UniformName::new("count", UniformType::_1f),
                    UniformName::new("tone", UniformType::_4f),
                    UniformName::new("sat", UniformType::_1f),
                ]
                .into_iter()
                .chain(RECT_NAMES.iter().chain(RAD_NAMES.iter()).map(|n| UniformName::new(*n, UniformType::_4f)))
                .collect::<Vec<_>>(),
            )
            .map_err(|e| e.to_string())?;
        let sat = r.compile_custom_texture_shader(shader(SAT), &[UniformName::new("sat", UniformType::_1f)]).map_err(|e| e.to_string())?;
        let share = r.compile_custom_texture_shader(shader(SHARE), &[UniformName::new("rest", UniformType::_1f)]).map_err(|e| e.to_string())?;
        let (fbo, quad, most) = r
            .with_context(|gl| {
                let (mut fbo, mut quad, mut most) = (0, 0, 0);
                // SAFETY: the context is current; `QUAD` is static, and copied by the call.
                unsafe {
                    gl.GenFramebuffers(1, &mut fbo);
                    gl.GenBuffers(1, &mut quad);
                    gl.BindBuffer(ffi::ARRAY_BUFFER, quad);
                    gl.BufferData(ffi::ARRAY_BUFFER, std::mem::size_of_val(&QUAD) as isize, QUAD.as_ptr().cast(), ffi::STATIC_DRAW);
                    gl.BindBuffer(ffi::ARRAY_BUFFER, 0);
                    gl.GetIntegerv(ffi::MAX_TEXTURE_SIZE, &mut most);
                    (fbo, quad, most)
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Programs { down, up, last, within, cut, sat, share, fbo, quad, most })
    })();
    match made {
        Ok(p) => {
            r.egl_context().user_data().insert_if_missing(|| p);
            true
        }
        Err(e) => {
            tracing::warn!("material: the blur's shaders could not be compiled ({e}); materials are drawn without their blur, their fills with corners in steps, and the clients of a material are told");
            r.egl_context().user_data().insert_if_missing(|| Failed);
            false
        }
    }
}

/// The size of a picture halved `k` times (each side rounded up, at least 1).
fn halved(s: Size<i32, Physical>, k: u32) -> Size<i32, Physical> {
    let (mut w, mut h) = (s.w.max(1), s.h.max(1));
    for _ in 0..k {
        w = (w + 1) / 2;
        h = (h + 1) / 2;
    }
    (w, h).into()
}

/// One step of the filter: `src` (its part `from`, in its texels) drawn into the whole of
/// `dst` with `step`, opaque, its taps `off` away (in the texture's coordinates).
struct Draw<'a> {
    src: &'a GlesTexture,
    from: Rectangle<f64, BufferCoords>,
    dst: &'a GlesTexture,
    step: Step,
    off: [f32; 2],
    /// Which of a frame's steps it is (card_times.rs).
    times_as: CardStep,
    /// `dst` was made for this blur: whether it can be drawn into is not yet known.
    is_new: bool,
    /// The part of `dst` written, where not the whole of it.
    part: Option<Rect>,
    /// Where the taps are held, in the texture's coordinates (`Step::bounds`).
    bounds: [f32; 4],
}

/// The filter's steps in one go: our own GL calls, with nothing handed over to the graphics
/// card between them, no fence and no flush. The next thing that is, the compositor's frame in
/// this same context, takes them along. `fail`: the check's, stops in the middle.
///
/// What the library expects back: it sets the viewport, the scissor test, blending, its program
/// and its textures' filters anew for what it draws, and binds its target in every frame; the
/// vertex array and the texture unit are left as it leaves them, unused and unbound.
fn filter(r: &mut GlesRenderer, p: &Programs, draws: &[Draw<'_>], fail: bool) -> Result<(), String> {
    let divisors = r.capabilities().contains(&Capability::Instancing);
    let times = card_times::of(r);
    r.with_context(|gl| {
        // SAFETY: the context is current (`with_context`); the textures, programs, framebuffer and
        // buffer live in it and are held through the calls; `QUAD` is static and read only while
        // the array is on.
        unsafe {
            // Errors from before are not this blur's. A few turns at most: a lost context
            // says so for ever.
            for _ in 0..8 {
                if gl.GetError() == ffi::NO_ERROR {
                    break;
                }
            }
            gl.BindFramebuffer(ffi::FRAMEBUFFER, p.fbo);
            gl.Disable(ffi::SCISSOR_TEST);
            gl.Disable(ffi::BLEND);
            // What is not drawn over after a clear is black (`Soft`). Nobody else's clear has a color.
            gl.ClearColor(0.0, 0.0, 0.0, 1.0);
            gl.ActiveTexture(ffi::TEXTURE0);
            gl.BindBuffer(ffi::ARRAY_BUFFER, p.quad);
            gl.EnableVertexAttribArray(0);
            gl.VertexAttribPointer(0, 2, ffi::FLOAT, ffi::FALSE, 0, std::ptr::null());
            if divisors {
                // The library's last draw may have left this one stepping once a rectangle.
                gl.VertexAttribDivisor(0, 0);
            }
            let mut res = Ok(());
            let mut attached = 0;
            for (k, d) in draws.iter().enumerate() {
                if fail && k == draws.len() / 2 {
                    res = Err("made to fail by the check".to_string());
                    break;
                }
                // Several parts of one picture are drawn one after the other: it stays bound,
                // and is cleared before the first.
                let is_next_part = attached == d.dst.tex_id();
                if !is_next_part {
                    attached = d.dst.tex_id();
                    gl.FramebufferTexture2D(ffi::FRAMEBUFFER, ffi::COLOR_ATTACHMENT0, ffi::TEXTURE_2D, attached, 0);
                }
                // A picture that was drawn into once can be again.
                if d.is_new && gl.CheckFramebufferStatus(ffi::FRAMEBUFFER) != ffi::FRAMEBUFFER_COMPLETE {
                    res = Err("a picture of the filter cannot be drawn into".to_string());
                    break;
                }
                // A clear, and not an invalidate: both spare a tiled card the old pixels, and an
                // invalidate is handed to the card as work of its own each time. The whole
                // target, the scissor test being off; the quad then writes every pixel.
                if !is_next_part {
                    gl.Clear(ffi::COLOR_BUFFER_BIT);
                }
                if let Some(t) = &times {
                    t.begin(gl, d.times_as);
                }
                let part = d.part.unwrap_or_else(|| Rect::from_size((d.dst.size().w, d.dst.size().h).into()));
                gl.Viewport(part.loc.x, part.loc.y, part.size.w, part.size.h);
                gl.UseProgram(d.step.program);
                let (w, h) = (part.size.w as f32, part.size.h as f32);
                // Columns: pixels to clip space, and pixels to the part of the source shown.
                let matrix = [2.0 / w, 0.0, 0.0, 0.0, 2.0 / h, 0.0, -1.0, -1.0, 1.0];
                let tex = d.src.size();
                let axis = |loc: f64, size: f64, tex: i32, dst: i32| {
                    let one = (1.0 / f64::from(tex)) as f32;
                    (one * (size / f64::from(dst)) as f32, one * loc as f32)
                };
                let (sx, x) = axis(d.from.loc.x, d.from.size.w, tex.w, part.size.w);
                let (sy, y) = axis(d.from.loc.y, d.from.size.h, tex.h, part.size.h);
                let tex_matrix = [sx, 0.0, 0.0, 0.0, sy, 0.0, x, y, 1.0];
                gl.Uniform2f(d.step.size, w, h);
                gl.UniformMatrix3fv(d.step.matrix, 1, ffi::FALSE, matrix.as_ptr());
                gl.UniformMatrix3fv(d.step.tex_matrix, 1, ffi::FALSE, tex_matrix.as_ptr());
                gl.Uniform2f(d.step.off, d.off[0], d.off[1]);
                if d.step.bounds >= 0 {
                    let [x0, y0, x1, y1] = d.bounds;
                    gl.Uniform4f(d.step.bounds, x0, y0, x1, y1);
                }
                gl.BindTexture(ffi::TEXTURE_2D, d.src.tex_id());
                gl.DrawArrays(ffi::TRIANGLE_STRIP, 0, 4);
                if let Some(t) = &times {
                    t.end(gl, d.times_as);
                }
            }
            gl.BindTexture(ffi::TEXTURE_2D, 0);
            gl.DisableVertexAttribArray(0);
            // Left attached, the last picture would be held for as long as the framebuffer.
            gl.FramebufferTexture2D(ffi::FRAMEBUFFER, ffi::COLOR_ATTACHMENT0, ffi::TEXTURE_2D, 0, 0);
            gl.BindFramebuffer(ffi::FRAMEBUFFER, 0);
            gl.BindBuffer(ffi::ARRAY_BUFFER, 0);
            let error = gl.GetError();
            if res.is_ok() && error != ffi::NO_ERROR {
                res = Err(format!("GL error {error:#x} in the filter"));
            }
            res
        }
    })
    .map_err(|e| format!("{e:?}"))?
}

/// How the bound texture is sampled by the filter: smoothly, and past its edge it has the
/// edge's own pixels (left as they are made, they repeat, and the bottom of the screen showed
/// in the blur at its top).
///
/// # Safety
/// The context is current.
unsafe fn clamp_and_smooth(gl: &ffi::Gles2) {
    // SAFETY: the caller's.
    unsafe {
        gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_MIN_FILTER, ffi::LINEAR as i32);
        gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_MAG_FILTER, ffi::LINEAR as i32);
        gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_WRAP_S, ffi::CLAMP_TO_EDGE as i32);
        gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_WRAP_T, ffi::CLAMP_TO_EDGE as i32);
    }
}

/// One step of the filter: the level it reads (0: the backdrop, k: halved k times).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pass {
    Halve { from: usize },
    Double { from: usize },
    Last { from: usize },
}

/// The filter's steps for `n` halvings, in the order they are drawn: `n` halvings, then
/// doublings back to the level `level` (at most `n`), which is the picture and which the
/// material's own draw enlarges. `level` 0: the doublings go back to the first halving, and one
/// more draws into a picture of the box.
fn passes(n: usize, level: usize) -> Vec<Pass> {
    let down = (0..n).map(|from| Pass::Halve { from });
    let up = (level.max(1) + 1..=n).rev().map(|from| Pass::Double { from });
    down.chain(up).chain((level == 0).then_some(Pass::Last { from: n.min(1) })).collect()
}

/// Which level the picture is (`passes`).
fn picture_level(n: usize, is_last_drawn: bool, stops_at_two: bool) -> usize {
    match (is_last_drawn, stops_at_two) {
        (true, _) => 0,
        (false, false) => n.min(1),
        (false, true) => n.min(2),
    }
}

/// The texels of level `level` that a picture of `at` is, of that level of all of `region`:
/// those under the box and one more on each side, which the enlarging reads at the box's edge.
fn level_of(region: Rect, at: Rect, level: usize) -> Rect {
    let whole = halved(region.size, level as u32);
    let one = 1 << level;
    let ends = |from: i32, len: i32, most: i32| {
        let from = from.max(0);
        ((from / one - 1).max(0), ((from.saturating_add(len).saturating_add(one - 1)) / one + 1).min(most))
    };
    let (x0, x1) = ends(at.loc.x - region.loc.x, at.size.w, whole.w);
    let (y0, y1) = ends(at.loc.y - region.loc.y, at.size.h, whole.h);
    Rect::new((x0, y0).into(), (x1 - x0, y1 - y0).into())
}

/// What each step of one blur writes and reads, in pixels: the backdrop drawn (what it reads
/// is what is behind, not known here), then the filter's steps, a pixel written by a halving
/// reading five and by a doubling eight. `picture`: the size of what the last of them writes.
fn cost(region: Size<i32, Physical>, picture: Size<i32, Physical>, n: usize, level: usize) -> Vec<(CardStep, u64, u64)> {
    let area = |s: Size<i32, Physical>| s.w.max(0) as u64 * s.h.max(0) as u64;
    let of = |pass: Pass| {
        let (step, taps, dst) = match pass {
            // The one that writes the picture's level last writes the picture.
            Pass::Halve { from } if level == n && from + 1 == level => (CardStep::Halve, 5, picture),
            Pass::Double { from } if level > 0 && from == level + 1 => (CardStep::Double, 8, picture),
            Pass::Halve { from } => (CardStep::Halve, 5, halved(region, from as u32 + 1)),
            Pass::Double { from } => (CardStep::Double, 8, halved(region, from as u32 - 1)),
            Pass::Last { .. } => (CardStep::Last, 8, picture),
        };
        (step, area(dst), taps * area(dst))
    };
    [(CardStep::Behind, area(region), 0)].into_iter().chain(passes(n, level).into_iter().map(of)).collect()
}

/// The blur of what is behind (`behind`, front to back) within `region`,
/// cropped to `at`, saturated (OpenGL ES). Written into `old` when it is of
/// `at`'s size and nothing else holds it. `pieces`: counts what is handed over.
fn blur_gles(
    r: &mut GlesRenderer,
    behind: &[OutElem<GlesRenderer>],
    job: &Job<'_>,
    chain: &mut Sets<Vec<GlesTexture>>,
    queue: &mut Vec<Pending>,
    old: Option<GlesTexture>,
    stats: &mut Stats,
) -> Result<(GlesTexture, Rect), String> {
    let (region, at, scale) = (job.region, job.at, job.scale);
    let times = card_times::of(r);
    let mark = |part| {
        if let Some(t) = &times {
            t.mark(part);
        }
    };
    mark(Part::Other);
    let n = levels(sigma_px(scale)).0;
    let buffer = |s: Size<i32, Physical>| -> Size<i32, BufferCoords> { (s.w, s.h).into() };
    // The picture: of the box, drawn by a last step, or its level's texels under it.
    let level = picture_level(n as usize, job.is_last_drawn, job.stops_at_two);
    let under = level_of(region, at, level);
    let (picture, covers) = if level == 0 {
        (at.size, at)
    } else {
        let one = 1 << level;
        let covers = Rectangle::new(region.loc + Point::from((one * under.loc.x, one * under.loc.y)), (one * under.size.w, one * under.size.h).into());
        (under.size, covers)
    };
    let kept = old.and_then(|mut t| (t.size() == buffer(picture) && t.is_unique_reference()).then_some(t));
    let is_out_new = kept.is_none();
    let out = match kept {
        Some(t) => t,
        None => {
            if let Some(t) = &times {
                t.textures(1);
            }
            stats.out_made += 1;
            let made = Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, buffer(picture)).map_err(|e| format!("{e:?}"))?;
            // The material's own draw enlarges it, and reads half a texel past its edge: the
            // edge's own pixels are there, not (as a texture is made) those of the other side.
            r.with_context(|gl| {
                // SAFETY: the context is current; the texture is ours.
                unsafe {
                    gl.BindTexture(ffi::TEXTURE_2D, made.tex_id());
                    gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_WRAP_S, ffi::CLAMP_TO_EDGE as i32);
                    gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_WRAP_T, ffi::CLAMP_TO_EDGE as i32);
                    gl.BindTexture(ffi::TEXTURE_2D, 0);
                }
            })
            .map_err(|e| format!("{e:?}"))?;
            made
        }
    };
    mark(Part::Pictures);
    let pending = Pending { index: job.waits.unwrap_or(0), region, at, under, level, out: out.clone(), is_out_new, fail: job.fail };
    // With others: the picture is written when they all are (`flush`).
    if job.waits.is_some() {
        queue.push(pending);
    } else {
        alone(r, behind, scale, &pending, chain, stats)?;
    }
    Ok((out, covers))
}

/// A followed blur cut on the card: the surface alone is drawn as its share (`SHARE`), then the
/// blur over it, times what is there.
fn cut_gles(r: &mut GlesRenderer, job: &CutJob<'_, GlesRenderer>, old: Option<GlesTexture>) -> Result<GlesTexture, String> {
    let (at, size) = (job.of.at, job.of.at.size);
    let whole = Rectangle::from_size(size);
    let back = Point::from((at.loc.x.saturating_neg(), at.loc.y.saturating_neg()));
    let share = r.egl_context().user_data().get::<Programs>().ok_or("no programs")?.share.clone();
    let kept = old.and_then(|mut t| (t.size() == Size::from((size.w, size.h)) && t.is_unique_reference()).then_some(t));
    let mut out = match kept {
        Some(t) => t,
        None => Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, (size.w, size.h).into()).map_err(|e| format!("{e:?}"))?,
    };
    let parts: Vec<PxPart> = job.parts.iter().map(|p| p.shifted(back)).collect();
    let blend = |frame: &mut GlesFrame<'_, '_>, from, onto| {
        // SAFETY: the context is current; the library's own way of blending is put back after ours.
        frame.with_context(|gl| unsafe { gl.BlendFunc(from, onto) })
    };
    let mut target = r.bind(&mut out).map_err(|e| format!("{e:?}"))?;
    let mut frame = r.render(&mut target, size, Transform::Normal).map_err(|e| format!("{e:?}"))?;
    let covers = shift(job.covers, back);
    let is_level_one = job.blurred.size().w < covers.size.w;
    let (program, inputs) = cutting(&mut frame, &parts, None, [1.0; 4], if is_level_one { SATURATION } else { 1.0 }).ok_or("no pixels")?;
    let drawn = frame.clear(Color32F::TRANSPARENT, &[whole]).and_then(|()| {
        let place = job.of.surface;
        let seen = clip(whole, place).map(|v| shift(v, Point::from((place.loc.x.saturating_neg(), place.loc.y.saturating_neg()))));
        frame.override_default_tex_program(share, vec![Uniform::new("rest", f32::from(job.of.tint.get()) / 255.0)]);
        let drawn = RenderElement::<GlesRenderer>::draw(job.surface, &mut frame, job.surface.src(), place, seen.as_slice(), &[], None);
        frame.clear_tex_program_override();
        drawn?;
        // As `draw_material` draws it, but for the blending, which is set last: a change of the
        // renderer's filter puts the library's back.
        let src = Rectangle::from_size((job.blurred.size().w as f64, job.blurred.size().h as f64).into());
        let inside = shift(whole, Point::from((covers.loc.x.saturating_neg(), covers.loc.y.saturating_neg())));
        if is_level_one {
            GlesRenderer::enlarge_smoothly(&mut frame, true)?;
        }
        blend(&mut frame, ffi::DST_ALPHA, ffi::ZERO)?;
        let drawn = frame.render_texture_from_to(job.blurred, src, covers, &[inside], &[], Transform::Normal, 1.0, Some(&program), &inputs);
        blend(&mut frame, ffi::ONE, ffi::ONE_MINUS_SRC_ALPHA)?;
        if is_level_one {
            GlesRenderer::enlarge_smoothly(&mut frame, false)?;
        }
        drawn
    });
    let finished = frame.finish().map_err(|e| format!("{e:?}"));
    drawn.map_err(|e| format!("{e:?}"))?;
    // What draws it next is this same context, in order: no fence is waited for.
    let _ = finished?;
    drop(target);
    Ok(out)
}

/// Draws one blur with its own set of working pictures.
fn alone(r: &mut GlesRenderer, behind: &[OutElem<GlesRenderer>], scale: f64, q: &Pending, chain: &mut Sets<Vec<GlesTexture>>, stats: &mut Stats) -> Result<(), String> {
    let &Pending { region, at, under, level, ref out, is_out_new, fail, .. } = q;
    let p = r.egl_context().user_data().get::<Programs>().cloned().ok_or("no programs")?;
    let times = card_times::of(r);
    let mark = |part| {
        if let Some(t) = &times {
            t.mark(part);
        }
    };
    let (n, o) = levels(sigma_px(scale));
    let size = region.size;
    let picture: Size<i32, Physical> = (out.size().w, out.size().h).into();
    let buffer = |s: Size<i32, Physical>| -> Size<i32, BufferCoords> { (s.w, s.h).into() };
    // One frame of the library's.
    stats.pieces += 1;
    let key = (size, n);
    let (levels, is_chain_new) = chain.of(key, chain_bytes(size, n as usize + 1), || {
        let mut v = Vec::with_capacity(n as usize + 1);
        for k in 0..=n {
            v.push(Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, buffer(halved(size, k))).map_err(|e| format!("{e:?}"))?);
        }
        if let Some(t) = &times {
            t.textures(v.len());
        }
        stats.working_made += v.len() as u64;
        // How they are sampled is theirs for as long as they are kept.
        r.with_context(|gl| {
            for t in &v {
                // SAFETY: the context is current; the textures are ours.
                unsafe {
                    gl.BindTexture(ffi::TEXTURE_2D, t.tex_id());
                    clamp_and_smooth(gl);
                }
            }
            // SAFETY: the context is current.
            unsafe { gl.BindTexture(ffi::TEXTURE_2D, 0) };
        })
        .map_err(|e| format!("{e:?}"))?;
        Ok(v)
    })?;
    mark(Part::Pictures);
    if let Some(t) = &times {
        for (step, written, read) in cost(size, picture, n as usize, level) {
            t.pixels(step, written, read);
        }
        t.begin_on(r, CardStep::Behind);
    }
    let drawn = r.bind(&mut levels[0]).map_err(|e| format!("{e:?}")).and_then(|mut target| draw_behind::<GlesRenderer>(r, &mut target, behind, region, scale));
    if let Some(t) = &times {
        t.end_on(r, CardStep::Behind);
    }
    drawn?;
    mark(Part::Behind);
    // A texel is two of the level before it, exactly: a side that is odd reads past its end, where
    // the texture gives its last pixel again. So the halvings lie on the grid of the region.
    let part = |dst: &GlesTexture, k: f64| Rectangle::<f64, BufferCoords>::from_size((dst.size().w as f64 * k, dst.size().h as f64 * k).into());
    let off = |t: &GlesTexture, o: f32| [o / t.size().w as f32, o / t.size().h as f32];
    // The part of what a step would draw that is the picture's: the same pixels of the source.
    let cut = |k: f64| Rectangle::<f64, BufferCoords>::new((under.loc.x as f64 * k, under.loc.y as f64 * k).into(), (under.size.w as f64 * k, under.size.h as f64 * k).into());
    let draws: Vec<Draw<'_>> = passes(n as usize, level)
        .into_iter()
        .map(|pass| match pass {
            Pass::Halve { from } => {
                let (src, dst) = (&levels[from], &levels[from + 1]);
                let (from, dst) = if level == n as usize && from + 1 == level { (cut(2.0), out) } else { (part(dst, 2.0), dst) };
                let is_new = if std::ptr::eq(dst, out) { is_out_new } else { is_chain_new };
                Draw { src, from, dst, step: p.down, off: off(src, o), times_as: CardStep::Halve, is_new, part: None, bounds: [0.0; 4] }
            }
            Pass::Double { from } => {
                let (src, dst) = (&levels[from], &levels[from - 1]);
                let (from, dst) = if level > 0 && from == level + 1 { (cut(0.5), out) } else { (part(dst, 0.5), dst) };
                let is_new = if std::ptr::eq(dst, out) { is_out_new } else { is_chain_new };
                Draw { src, from, dst, step: p.up, off: off(src, o / 2.0), times_as: CardStep::Double, is_new, part: None, bounds: [0.0; 4] }
            }
            // The last doubling, from the first halving's texels of the box, into the picture of the box.
            Pass::Last { from } => {
                let src = &levels[from];
                let shown = Rectangle::<f64, BufferCoords>::new(
                    (at.loc.x.saturating_sub(region.loc.x) as f64 / 2.0, at.loc.y.saturating_sub(region.loc.y) as f64 / 2.0).into(),
                    (at.size.w as f64 / 2.0, at.size.h as f64 / 2.0).into(),
                );
                Draw { src, from: shown, dst: out, step: p.last, off: off(src, o / 2.0), times_as: CardStep::Last, is_new: is_out_new, part: None, bounds: [0.0; 4] }
            }
        })
        .collect();
    let filtered = filter(r, &p, &draws, fail);
    drop(draws);
    mark(Part::Filter);
    // Pictures of a chain that failed may not all have been looked at: made again.
    if filtered.is_err() {
        chain.drop_of(key);
    }
    filtered
}

/// A whole picture of ours blurred, on the black that is around it, and into that past its sides: the
/// desktop's, on the lock's move (lock_move.rs). It is half the size, and enlarged where it is shown.
#[derive(Default)]
pub(crate) struct Soft {
    /// The picture's size, and how far past its sides it reaches: what the levels are made for.
    of: (Size<i32, BufferCoords>, i32),
    /// The filter's levels, from the first halving on. The first is the result.
    levels: Vec<GlesTexture>,
    /// What it was made of last: the picture as it was, and how wide the blur was.
    made: Option<(CommitCounter, u64)>,
    id: Option<Id>,
    damage: DamageBag<i32, BufferCoords>,
}

/// One to be shown.
pub(crate) struct Softened {
    pub id: Id,
    pub tex: GlesTexture,
    pub damage: DamageSnapshot<i32, BufferCoords>,
    /// How far past the picture's sides it begins, in the picture's pixels, of which a texel is two.
    pub reach: i32,
    /// How much of it is seen, the picture itself being seen in the rest: less than 1 where the filter
    /// cannot blur as little as is asked for.
    pub share: f64,
}

/// The halvings, the taps' offset and `Softened::share` of a blur of `sigma` of the picture's pixels, a
/// standard deviation. From the filter's impulse response back at its first halving, enlarged smoothly.
fn soft_levels(sigma: f64) -> (u32, f32, f64) {
    /// The offsets, and how wide each number of halvings blurs with them.
    const OFFSETS: [f64; 4] = [0.5, 0.75, 1.0, 1.25];
    const WIDTHS: [[f64; 4]; 5] = [[0.866, 1.090, 1.225, 1.299], [2.102, 2.959, 3.582, 4.073], [4.368, 6.254, 7.627, 8.745], [8.818, 12.682, 15.476, 17.774], [17.675, 25.363, 31.062, 35.741]];
    let least = WIDTHS[0][0];
    if sigma < least {
        // Variances add up.
        return (1, OFFSETS[0] as f32, (sigma / least).powi(2));
    }
    // The first that is wide enough, or in the gap before it is nearer to it.
    let n = (0..WIDTHS.len() - 1).find(|n| sigma < (WIDTHS[*n][3] + WIDTHS[n + 1][0]) / 2.0).unwrap_or(WIDTHS.len() - 1);
    let widths = WIDTHS[n];
    let sigma = sigma.clamp(widths[0], widths[3]);
    let k = (0..2).find(|k| sigma <= widths[k + 1]).unwrap_or(2);
    let part = (sigma - widths[k]) / (widths[k + 1] - widths[k]);
    (n as u32 + 1, (OFFSETS[k] + (OFFSETS[k + 1] - OFFSETS[k]) * part) as f32, 1.0)
}

impl Soft {
    pub fn pictures(&self) -> usize {
        self.levels.len()
    }

    /// `src` blurred by `sigma` of its pixels, of at most `most`, for which its pictures are made at once.
    /// `is`: which picture `src` is, so that the same one is not blurred twice.
    pub fn make(&mut self, r: &mut GlesRenderer, src: &GlesTexture, is: CommitCounter, sigma: f64, most: f64) -> Result<Softened, String> {
        if !programs(r) {
            return Err("no programs".to_string());
        }
        let p = r.egl_context().user_data().get::<Programs>().cloned().ok_or("no programs")?;
        let times = card_times::of(r);
        let halvings = soft_levels(most).0;
        let (one, size) = (1 << halvings, src.size());
        // (On the grid of the last level, so that each level begins on a texel.)
        let reach = (3.0 * most / f64::from(one)).ceil() as i32 * one;
        // (Two scales can need the same reach and another number of levels.)
        let is_new = self.of != (size, reach) || self.levels.len() != halvings as usize;
        if is_new {
            *self = Soft::default();
            let all: Size<i32, Physical> = (size.w + 2 * reach, size.h + 2 * reach).into();
            let mut levels = Vec::new();
            for k in 1..=halvings {
                let s = halved(all, k);
                levels.push(Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, (s.w, s.h).into()).map_err(|e| format!("{e:?}"))?);
            }
            if let Some(t) = &times {
                t.textures(levels.len());
            }
            (self.of, self.levels) = ((size, reach), levels);
        }
        let (n, o, share) = soft_levels(sigma);
        let out = self.levels.first().cloned().ok_or("no levels")?;
        let id = self.id.get_or_insert_with(Id::new).clone();
        if self.made != Some((is, sigma.to_bits())) {
            self.made = None;
            r.with_context(|gl| {
                for t in std::iter::once(src).chain(&self.levels) {
                    // SAFETY: the context is current; the textures are ours.
                    unsafe {
                        gl.BindTexture(ffi::TEXTURE_2D, t.tex_id());
                        clamp_and_smooth(gl);
                    }
                }
                // SAFETY: the context is current.
                unsafe { gl.BindTexture(ffi::TEXTURE_2D, 0) };
            })
            .map_err(|e| format!("{e:?}"))?;
            let of = |t: &GlesTexture, by: f64| Rectangle::<f64, BufferCoords>::from_size((f64::from(t.size().w) * by, f64::from(t.size().h) * by).into());
            let off = |t: &GlesTexture, o: f32| [o / t.size().w as f32, o / t.size().h as f32];
            let draw = |src, from, dst, step, off, part| Draw { src, from, dst, step, off, times_as: CardStep::Soften, is_new, part, bounds: [0.0; 4] };
            // The picture itself, in the middle of the black.
            let half = halved((size.w, size.h).into(), 1);
            let first = Rectangle::from_size((2.0 * f64::from(half.w), 2.0 * f64::from(half.h)).into());
            let mut draws = vec![draw(src, first, &out, p.down, off(src, o), Some(Rect::new((reach / 2, reach / 2).into(), half)))];
            let last = n as usize - 1;
            draws.extend(self.levels[..=last].windows(2).map(|w| draw(&w[0], of(&w[1], 2.0), &w[1], p.down, off(&w[0], o), None)));
            draws.extend(self.levels[..=last].windows(2).rev().map(|w| draw(&w[1], of(&w[0], 0.5), &w[0], p.up, off(&w[1], o / 2.0), None)));
            if let Some(t) = &times {
                for d in &draws {
                    let written = d.dst.size().w as u64 * d.dst.size().h as u64;
                    t.pixels(CardStep::Soften, written, written * if d.step.program == p.up.program { 8 } else { 5 });
                }
            }
            filter(r, &p, &draws, false)?;
            self.made = Some((is, sigma.to_bits()));
            self.damage.add([Rectangle::from_size(out.size())]);
        }
        Ok(Softened { id, tex: out, damage: self.damage.snapshot(), reach, share })
    }
}

/// Places for parts of `sizes` (each on the grid) in rows in one picture, and its size: of the
/// widths that hold one, two or more of them side by side, the one whose picture is smallest.
fn pack(sizes: &[Size<i32, Physical>]) -> (Vec<Point<i32, Physical>>, Size<i32, Physical>) {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((sizes[i].h, sizes[i].w)));
    let widest = sizes.iter().map(|s| s.w).max().unwrap_or(0);
    let widths = order.iter().scan(0, |sum, &i| {
        *sum += sizes[i].w;
        Some(*sum)
    });
    let rows = |width: i32| {
        let mut at = vec![Point::default(); sizes.len()];
        let (mut x, mut y, mut row, mut used) = (0, 0, 0, 0);
        for &i in &order {
            let s = sizes[i];
            if x + s.w > width {
                (x, y, row) = (0, y + row, 0);
            }
            at[i] = Point::from((x, y));
            x += s.w;
            row = row.max(s.h);
            used = used.max(x);
        }
        (at, Size::from((used, y + row)))
    };
    widths.chain([widest]).filter(|w| *w >= widest).map(rows).min_by_key(|(_, s)| (i64::from(s.w) * i64::from(s.h), s.w.max(s.h))).unwrap_or_default()
}

/// Writes the pictures of the blurs that wait: with their steps shared where there are two or
/// more and the shared picture can be had, else each on its own. Returns the elements of
/// those that got none, and why. A failure of the shared steps is told once, and there is no
/// sharing until the working pictures are next freed.
fn flush(r: &mut GlesRenderer, elems: &[OutElem<GlesRenderer>], scale: f64, scratch: &mut Scratch, stats: &mut Stats) -> Vec<(usize, String)> {
    let queue = std::mem::take(&mut scratch.queue);
    if queue.is_empty() {
        return Vec::new();
    }
    let t0 = Instant::now();
    let is_shared = queue.len() > 1
        && !scratch.is_sharing_off
        && match share_steps(r, elems, scale, &queue, scratch, stats) {
            Ok(is_shared) => is_shared,
            Err(e) => {
                tracing::warn!("material: the shared steps could not be drawn ({e}); each blur is made on its own");
                (scratch.atlas, scratch.is_sharing_off) = (None, true);
                false
            }
        };
    let mut lost = Vec::new();
    if !is_shared {
        let n = levels(sigma_px(scale)).0;
        for q in &queue {
            scratch.room_for((q.region.size, n));
            let done = if FAIL_WAITING.load(Ordering::Relaxed) {
                Err("made to fail by the check".into())
            } else {
                alone(r, &elems[start(elems, q.index)..], scale, q, &mut scratch.gles_chain, stats)
            };
            if let Err(e) = done {
                lost.push((q.index, e));
            }
        }
    }
    stats.timed(t0.elapsed() / u32::try_from(queue.len()).unwrap_or(1));
    lost
}

/// The waiting blurs' steps taken together: what each reads drawn into its part of one
/// picture, the filter's steps over every part with one picture bound a step, each tap held
/// within its own part, and each blur's last step into its own picture. False: the shared
/// picture would not fit, under the limit or on the card.
fn share_steps(r: &mut GlesRenderer, elems: &[OutElem<GlesRenderer>], scale: f64, queue: &[Pending], scratch: &mut Scratch, stats: &mut Stats) -> Result<bool, String> {
    let p = r.egl_context().user_data().get::<Programs>().cloned().ok_or("no programs")?;
    let times = card_times::of(r);
    let (n, o) = levels(sigma_px(scale));
    // The last step reads the level past the picture's, which a very small scale has not.
    if queue.iter().any(|q| q.level >= n as usize) {
        return Ok(false);
    }
    let g = grid(scale);
    let up = |v: i32| (v + g - 1) / g * g;
    let sizes: Vec<Size<i32, Physical>> = queue.iter().map(|q| Size::from((up(q.region.size.w), up(q.region.size.h)))).collect();
    let (places, need) = pack(&sizes);
    let now = Instant::now();
    let (size, roomy) = atlas_size(scratch.atlas.as_ref().map(|a| a.size), need, scratch.atlas.as_ref().and_then(|a| a.roomy), now);
    // Grown past the limit by what it was before, it is made for what is asked now.
    let count = n as usize + 1;
    let size = if chain_bytes(size, count) > scratch.limit { atlas_size(None, need, None, now).0 } else { size };
    if size.w > p.most || size.h > p.most || chain_bytes(size, count) > scratch.limit {
        return Ok(false);
    }
    let buffer = |s: Size<i32, Physical>| -> Size<i32, BufferCoords> { (s.w, s.h).into() };
    let is_new = !scratch.atlas.as_ref().is_some_and(|a| a.size == size && a.levels.len() == count);
    if is_new {
        // The one before goes first: the two are never held at once.
        scratch.atlas = None;
    }
    scratch.gles_chain.make_room(chain_bytes(size, count), scratch.limit);
    if is_new {
        let mut v = Vec::with_capacity(count);
        for k in 0..=n {
            v.push(Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, buffer(halved(size, k))).map_err(|e| format!("{e:?}"))?);
        }
        if let Some(t) = &times {
            t.textures(v.len());
        }
        stats.working_made += v.len() as u64;
        r.with_context(|gl| {
            for t in &v {
                // SAFETY: the context is current; the textures are ours.
                unsafe {
                    gl.BindTexture(ffi::TEXTURE_2D, t.tex_id());
                    clamp_and_smooth(gl);
                }
            }
            // SAFETY: the context is current.
            unsafe { gl.BindTexture(ffi::TEXTURE_2D, 0) };
        })
        .map_err(|e| format!("{e:?}"))?;
        scratch.atlas = Some(Atlas { levels: v, size, used: now, roomy: None });
    }
    let atlas = scratch.atlas.as_mut().ok_or("no shared picture")?;
    (atlas.used, atlas.roomy) = (now, roomy);
    let levels = &mut atlas.levels;
    stats.pieces += 1;
    let area = |s: Size<i32, Physical>| s.w.max(0) as u64 * s.h.max(0) as u64;
    stats.shared[0] += queue.len() as u64;
    stats.shared[1] += sizes.iter().map(|s| area(*s)).sum::<u64>();
    stats.shared[2] += area(size);
    let level = queue.first().ok_or("nothing queued")?.level;
    if let Some(t) = &times {
        for q in queue {
            for (step, written, taken) in cost(q.region.size, q.under.size, n as usize, level) {
                t.pixels(step, written, taken);
            }
        }
        t.mark(Part::Pictures);
        t.begin_on(r, CardStep::Behind);
    }
    // What each reads, drawn as a picture of it alone has it, moved to its place. One frame.
    let drawn = r.bind(&mut levels[0]).map_err(|e| format!("{e:?}")).and_then(|mut target| {
        let mut frame = r.render(&mut target, size, Transform::Normal).map_err(|e| format!("{e:?}"))?;
        frame.clear(BG.into(), &[Rectangle::from_size(size)]).map_err(|e| format!("{e:?}"))?;
        for (q, place) in queue.iter().zip(&places) {
            let part = Rect::new(*place, q.region.size);
            let by = Point::from((q.region.loc.x - place.x, q.region.loc.y - place.y));
            for e in elems[start(elems, q.index)..].iter().rev() {
                let e = Moved { inner: e, by };
                let to = e.geometry(Scale::from(scale));
                let Some(mut seen) = clip(to, part) else { continue };
                seen.loc -= to.loc;
                e.draw(&mut frame, e.src(), to, &[seen], &[], None).map_err(|e| format!("{e:?}"))?;
            }
        }
        frame.finish().map(|_| ()).map_err(|e| format!("{e:?}"))
    });
    if let Some(t) = &times {
        t.end_on(r, CardStep::Behind);
        t.mark(Part::Behind);
    }
    drawn?;
    let (down, up_step) = p.within.ok_or("no programs for the shared steps")?;
    // Part `i` at level `k`: where it is, and its taps' bounds in that level's picture.
    let at_level = |i: usize, k: usize| Rect::new((places[i].x >> k, places[i].y >> k).into(), halved(queue[i].region.size, k as u32));
    let bounds = |i: usize, k: usize| {
        let (q, t) = (at_level(i, k), levels[k].size());
        let (w, h) = (t.w as f32, t.h as f32);
        [(q.loc.x as f32 + 0.5) / w, (q.loc.y as f32 + 0.5) / h, ((q.loc.x + q.size.w) as f32 - 0.5) / w, ((q.loc.y + q.size.h) as f32 - 0.5) / h]
    };
    let off = |t: &GlesTexture, o: f32| [o / t.size().w as f32, o / t.size().h as f32];
    let from = |x: f64, y: f64, w: f64, h: f64| Rectangle::<f64, BufferCoords>::new((x, y).into(), (w, h).into());
    let n = n as usize;
    let mut draws: Vec<Draw<'_>> = Vec::new();
    for k in 0..n {
        for i in 0..queue.len() {
            let (src, part) = (at_level(i, k), at_level(i, k + 1));
            let shown = from(src.loc.x.into(), src.loc.y.into(), f64::from(part.size.w) * 2.0, f64::from(part.size.h) * 2.0);
            draws.push(Draw { src: &levels[k], from: shown, dst: &levels[k + 1], step: down, off: off(&levels[k], o), times_as: CardStep::Halve, is_new, part: Some(part), bounds: bounds(i, k) });
        }
    }
    for k in (level + 2..=n).rev() {
        for i in 0..queue.len() {
            let (src, part) = (at_level(i, k), at_level(i, k - 1));
            let shown = from(src.loc.x.into(), src.loc.y.into(), f64::from(part.size.w) * 0.5, f64::from(part.size.h) * 0.5);
            draws.push(Draw { src: &levels[k], from: shown, dst: &levels[k - 1], step: up_step, off: off(&levels[k], o / 2.0), times_as: CardStep::Double, is_new, part: Some(part), bounds: bounds(i, k) });
        }
    }
    for (i, q) in queue.iter().enumerate() {
        let k = level + 1;
        let src = at_level(i, k);
        let shown = from(
            f64::from(src.loc.x) + f64::from(q.under.loc.x) * 0.5,
            f64::from(src.loc.y) + f64::from(q.under.loc.y) * 0.5,
            f64::from(q.under.size.w) * 0.5,
            f64::from(q.under.size.h) * 0.5,
        );
        draws.push(Draw { src: &levels[k], from: shown, dst: &q.out, step: up_step, off: off(&levels[k], o / 2.0), times_as: CardStep::Double, is_new: q.is_out_new, part: None, bounds: bounds(i, k) });
    }
    let is_made_to_fail = FAIL_SHARE.load(Ordering::Relaxed) || queue.iter().any(|q| q.fail);
    let filtered = filter(r, &p, &draws, is_made_to_fail);
    drop(draws);
    if let Some(t) = &times {
        t.mark(Part::Filter);
    }
    filtered.map(|()| true)
}

/// What one blur asks of the driver, on a picture of next to nothing over nothing
/// (card_times.rs, `calls`): its textures kept, its framebuffers, its steps and their
/// programs, so that many calls and many pixels come apart.
pub(crate) fn calls_only(r: &mut GlesRenderer, scale: f64, load: &mut card_times::Load) -> Result<(), String> {
    if !programs(r) {
        return Err("no programs".into());
    }
    let at = Rectangle::from_size((CALLS_PX, CALLS_PX).into());
    let parts = [PxPart::new(at, [0.0; 4])];
    let (seen, inside) = ([at], [at]);
    let job = Job { waits: None, region: at, at, seen: &seen, parts: &parts, outline: None, inside: Some(&inside), scale, fail: false, is_last_drawn: false, stops_at_two: true };
    let (picture, _) = blur_gles(r, &[], &job, &mut load.chain, &mut Vec::new(), load.picture.take(), &mut Stats::default())?;
    load.picture = Some(picture);
    Ok(())
}

/// The blur of what is behind within the job's region, made on the CPU
/// (`cpu`), cropped to its box and given the coverage rule where it is seen.
fn blur_pixman(
    r: &mut PixmanRenderer,
    behind: &[OutElem<PixmanRenderer>],
    job: &Job<'_>,
    scratch: &mut Sets<smithay::reexports::pixman::Image<'static, 'static>>,
    stats: &mut Stats,
) -> Result<(PixmanTexture, Rect), String> {
    if job.fail {
        return Err("made to fail by the check".into());
    }
    let (region, at) = (job.region, job.at);
    let size = region.size;
    let (img, _) = scratch.of((size, 0), picture_bytes(Rectangle::from_size(size)), || {
        let img = Offscreen::<smithay::reexports::pixman::Image<'static, 'static>>::create_buffer(r, Fourcc::Abgr8888, (size.w, size.h).into())
            .map_err(|e| format!("{e:?}"))?;
        stats.working_made += 1;
        Ok(img)
    })?;
    let px = {
        let mut target = r.bind(img).map_err(|e| format!("{e:?}"))?;
        draw_behind::<PixmanRenderer>(r, &mut target, behind, region, job.scale)?;
        crate::render::read_back(r, &target, size)?
    };
    let back = Point::<i32, Physical>::from((region.loc.x.saturating_neg(), region.loc.y.saturating_neg()));
    let rel = |v: &[Rect]| -> Vec<Rect> { v.iter().map(|q| shift(*q, back)).collect() };
    let parts: Vec<PxPart> = job.parts.iter().map(|p| p.shifted(back)).collect();
    let outline = job.outline.map(|o| o.shifted(back));
    let inside = job.inside.map(rel);
    let cover = cpu::Cover { parts: &parts, outline: outline.as_ref(), inside: inside.as_deref() };
    let pic = cpu::blur(&px, size.w as usize, size.h as usize, sigma_px(job.scale), SATURATION, shift(at, back), &rel(job.seen), &cover)?;
    let tex = r.import_memory(&pic, Fourcc::Abgr8888, (at.size.w, at.size.h).into(), false).map_err(|e| format!("{e:?}"))?;
    stats.out_made += 1;
    Ok((tex, at))
}

/// A followed blur cut on the CPU (`share_of`), by the surface drawn alone. With only the blur new since
/// `old`, by the shares that has.
fn cut_pixman(r: &mut PixmanRenderer, job: &CutJob<'_, PixmanRenderer>, old: Option<Cut<PixmanTexture>>) -> Result<Cut<PixmanTexture>, String> {
    let (at, size) = (job.of.at, job.of.at.size);
    let whole = Rectangle::<i32, BufferCoords>::from_size((size.w, size.h).into());
    let shares = match old {
        Some(c) if c.of == *job.of => c.shares,
        _ => {
            let mut img = Offscreen::<smithay::reexports::pixman::Image<'static, 'static>>::create_buffer(r, Fourcc::Abgr8888, whole.size).map_err(|e| format!("{e:?}"))?;
            let mut target = r.bind(&mut img).map_err(|e| format!("{e:?}"))?;
            draw_onto::<PixmanRenderer>(r, &mut target, std::slice::from_ref(job.surface), at, job.scale, [0.0; 4])?;
            let surface = r.copy_framebuffer(&target, whole, Fourcc::Abgr8888).map_err(|e| format!("{e:?}"))?;
            let share: [u8; 256] = std::array::from_fn(|a| share_of(a as u8, job.of.tint));
            r.map_texture(&surface).map_err(|e| format!("{e:?}"))?.as_chunks::<4>().0.iter().map(|p| share[usize::from(p[3])]).collect()
        }
    };
    // (The blur's picture is of the box here, `blur_pixman`.)
    let blurred = r.copy_texture(job.blurred, whole, Fourcc::Abgr8888).map_err(|e| format!("{e:?}"))?;
    let pic = cpu::cut(r.map_texture(&blurred).map_err(|e| format!("{e:?}"))?, &shares);
    let tex = r.import_memory(&pic, Fourcc::Abgr8888, whole.size, false).map_err(|e| format!("{e:?}"))?;
    Ok(Cut { tex, of: job.of.clone(), shares })
}

/// The blur on the CPU, for pixman: plain functions over RGBA8 rows.
pub mod cpu {
    use super::{PxPart, Rect};

    /// The shrink factor for a standard deviation: a power of two, about
    /// the deviation over 2.5, so that what is left to blur at the small
    /// size is a few texels.
    pub fn factor(sigma: f64) -> usize {
        let mut d = 1usize;
        while (d * 2) as f64 <= sigma / 2.5 && d < 64 {
            d *= 2;
        }
        d
    }

    /// The design's continuous corner's signed distance (render.rs's
    /// `sd_continuous`, the same formula), `p` from the rectangle's center,
    /// `hs` its half size.
    pub fn sd_continuous(p: (f32, f32), hs: (f32, f32), r: f32) -> f32 {
        let m = hs.0.min(hs.1);
        let pill = r >= m;
        let e = if pill { m } else { (1.25 * r).min(m) };
        let n: f32 = if pill { 2.143_546_9 } else { 2.828_427 };
        let q = (hs.0 - p.0.abs(), hs.1 - p.1.abs());
        let v = (e - q.0, e - q.1);
        if v.0 <= 0.0 || v.1 <= 0.0 || e <= 0.0 {
            return (-q.0).max(-q.1);
        }
        let a = (v.0 / e, v.1 / e);
        let f = (a.0.powf(n) + a.1.powf(n)).powf(1.0 / n);
        let g = ((a.0 / f).powf(n - 1.0), (a.1 / f).powf(n - 1.0));
        e * (f - 1.0) / (g.0 * g.0 + g.1 * g.1).sqrt().max(1e-6)
    }

    /// How much of the pixel centered at (x, y) a part covers, the whole of it (`PxPart::shape`).
    pub(crate) fn coverage(p: &PxPart, x: f32, y: f32) -> f32 {
        let r = p.shape;
        let (x0, y0, x1, y1) = (r.loc.x as f32, r.loc.y as f32, r.loc.x.saturating_add(r.size.w) as f32, r.loc.y.saturating_add(r.size.h) as f32);
        if x < x0 || y < y0 || x > x1 || y > y1 {
            return 0.0;
        }
        let hs = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
        let c = (x - x0 - hs.0, y - y0 - hs.1);
        let rad = if c.0 < 0.0 { if c.1 < 0.0 { p.radii[0] } else { p.radii[3] } } else if c.1 < 0.0 { p.radii[1] } else { p.radii[2] };
        if rad <= 0.0 {
            return 1.0;
        }
        // Only near a corner is the curve met.
        let e = 1.25 * rad + 1.0;
        if hs.0 - c.0.abs() > e || hs.1 - c.1.abs() > e {
            return 1.0;
        }
        (0.5 - sd_continuous(c, hs, rad.min(hs.0.min(hs.1)))).clamp(0.0, 1.0)
    }

    /// A separable Gaussian of `sigma` texels over `w`×`h` RGBA f32 texels
    /// (three channels; the backdrop is opaque), edges clamped.
    fn gauss(img: &mut [[f32; 3]], w: usize, h: usize, sigma: f64) {
        if sigma <= 0.0 || w == 0 || h == 0 {
            return;
        }
        let rad = (3.0 * sigma).ceil() as isize;
        let k: Vec<f32> = (-rad..=rad).map(|i| (-(i * i) as f64 / (2.0 * sigma * sigma)).exp() as f32).collect();
        let sum: f32 = k.iter().sum();
        let k: Vec<f32> = k.iter().map(|v| v / sum).collect();
        let mut tmp = vec![[0f32; 3]; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut a = [0f32; 3];
                for (j, kv) in k.iter().enumerate() {
                    let xx = (x as isize + j as isize - rad).clamp(0, w as isize - 1) as usize;
                    let s = img[y * w + xx];
                    a[0] += s[0] * kv;
                    a[1] += s[1] * kv;
                    a[2] += s[2] * kv;
                }
                tmp[y * w + x] = a;
            }
        }
        for y in 0..h {
            for x in 0..w {
                let mut a = [0f32; 3];
                for (j, kv) in k.iter().enumerate() {
                    let yy = (y as isize + j as isize - rad).clamp(0, h as isize - 1) as usize;
                    let s = tmp[yy * w + x];
                    a[0] += s[0] * kv;
                    a[1] += s[1] * kv;
                    a[2] += s[2] * kv;
                }
                img[y * w + x] = a;
            }
        }
    }

    /// The backdrop shrunk by `d`: three channels from 0 to 1, `w`×`h` texels.
    struct Small {
        px: Vec<[f32; 3]>,
        w: usize,
        h: usize,
        d: usize,
    }

    impl Small {
        /// Each texel the average of its `d`×`d` pixels, of fewer at the right and the bottom.
        fn of(src: &[u8], w: usize, h: usize, d: usize) -> Small {
            let (sw, sh) = (w.div_ceil(d), h.div_ceil(d));
            let mut px = vec![[0f32; 3]; sw * sh];
            let mut sums = vec![[0u32; 3]; sw];
            for (sy, line) in px.chunks_exact_mut(sw).enumerate() {
                let (y0, y1) = (sy * d, ((sy + 1) * d).min(h));
                sums.fill([0; 3]);
                for y in y0..y1 {
                    for (s, cell) in sums.iter_mut().zip(src[y * w * 4..(y + 1) * w * 4].chunks(d * 4)) {
                        for p in cell.as_chunks::<4>().0 {
                            s[0] += p[0] as u32;
                            s[1] += p[1] as u32;
                            s[2] += p[2] as u32;
                        }
                    }
                }
                for (sx, (o, s)) in line.iter_mut().zip(&sums).enumerate() {
                    let n = ((y1 - y0) * (((sx + 1) * d).min(w) - sx * d)) as f32 * 255.0;
                    *o = [s[0] as f32 / n, s[1] as f32 / n, s[2] as f32 / n];
                }
            }
            Small { px, w: sw, h: sh, d }
        }

        /// The two texels, of `n` in a line, that the pixel `at` lies between, and how far from
        /// the first.
        fn between(&self, at: i32, n: usize) -> (usize, usize, f32) {
            let u = ((at as f32 + 0.5) / self.d as f32 - 0.5).clamp(0.0, (n - 1) as f32);
            let first = u.floor() as usize;
            (first, (first + 1).min(n - 1), u - first as f32)
        }

        /// The row `y` stretched to the pixels of `cols`, a plane a channel.
        fn stretched(&self, y: usize, cols: &[(usize, usize, f32)], out: &mut [Vec<f32>; 3]) {
            let row = &self.px[y * self.w..(y + 1) * self.w];
            for (k, plane) in out.iter_mut().enumerate() {
                for (o, &(a, b, t)) in plane.iter_mut().zip(cols) {
                    *o = row[a][k] * (1.0 - t) + row[b][k] * t;
                }
            }
        }

        /// Enlarged again (bilinear), saturated and given its share over `r`, into `out`, the
        /// rows of `at`. `cover` is none where the share is 1.
        ///
        /// A row at a time, a plane a channel, which the compiler makes vector code of: a pixel at
        /// a time this was three quarters of a blur (T1061).
        fn enlarged(&self, r: Rect, sat: f32, cover: Option<&Cover<'_>>, at: Rect, out: &mut [u8]) {
            let (x0, y0) = (r.loc.x, r.loc.y);
            let (n, aw) = (r.size.w.max(0) as usize, at.size.w.max(0) as usize);
            let cols: Vec<_> = (x0..x0 + r.size.w).map(|x| self.between(x, self.w)).collect();
            let planes = || [vec![0f32; n], vec![0f32; n], vec![0f32; n]];
            // The small rows above and below the one drawn, and the mix of the two.
            let (mut above, mut below, mut mix) = (planes(), planes(), planes());
            let mut held = None;
            let mut share = vec![1f32; n];
            for y in y0..y0 + r.size.h {
                let (a, b, t) = self.between(y, self.h);
                if held != Some((a, b)) {
                    if held.is_some_and(|(_, was)| was == a) {
                        std::mem::swap(&mut above, &mut below);
                    } else {
                        self.stretched(a, &cols, &mut above);
                    }
                    self.stretched(b, &cols, &mut below);
                    held = Some((a, b));
                }
                for ((m, a), b) in mix.iter_mut().zip(&above).zip(&below) {
                    for ((m, a), b) in m.iter_mut().zip(a).zip(b) {
                        *m = a * (1.0 - t) + b * t;
                    }
                }
                if let Some(c) = cover {
                    for (s, x) in share.iter_mut().zip(x0..) {
                        *s = c.share(x as f32 + 0.5, y as f32 + 0.5);
                    }
                }
                let i = ((y - at.loc.y) as usize * aw + (x0 - at.loc.x) as usize) * 4;
                let [red, green, blue] = &mix;
                let line = out[i..i + n * 4].as_chunks_mut::<4>().0;
                for ((((o, &r), &g), &b), &s) in line.iter_mut().zip(red).zip(green).zip(blue).zip(&share) {
                    let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                    let one = |c: f32| ((l + (c - l) * sat).clamp(0.0, 1.0) * s * 255.0 + 0.5) as u8;
                    *o = [one(r), one(g), one(b), (s * 255.0 + 0.5) as u8];
                }
            }
        }
    }

    /// A color (0 to 1) with its saturation raised by `sat`, as `enlarged` raises it.
    pub fn saturated(c: [f32; 3], sat: f32) -> [f32; 3] {
        let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        c.map(|v| (l + (v - l) * sat).clamp(0.0, 1.0))
    }

    /// `pic` with each pixel multiplied by its share, in 255ths.
    pub fn cut(pic: &[u8], shares: &[u8]) -> Vec<u8> {
        // Rounded to the nearest, in 16 bits, so that several are done at once. No sum is past them.
        let part = |v: u8, share: u8| {
            let t = u16::from(v).wrapping_mul(u16::from(share)).wrapping_add(128);
            (t.wrapping_add(t >> 8) >> 8) as u8
        };
        let mut out = vec![0; pic.len()];
        for ((o, p), share) in out.as_chunks_mut::<4>().0.iter_mut().zip(pic.as_chunks::<4>().0).zip(shares) {
            *o = p.map(|v| part(v, *share));
        }
        out
    }

    /// The coverage rule (the module's): the parts, the outline, and where
    /// the share is 1 (`super::inside`).
    pub struct Cover<'a> {
        pub parts: &'a [PxPart],
        pub outline: Option<&'a PxPart>,
        pub inside: Option<&'a [Rect]>,
    }

    impl Cover<'_> {
        /// The share of the pixel centered at (x, y): o·(1 − Π(1 − cᵢ)).
        pub fn share(&self, x: f32, y: f32) -> f32 {
            let o = self.outline.map_or(1.0, |o| coverage(o, x, y));
            if o <= 0.0 {
                return 0.0;
            }
            let mut miss = 1.0f32;
            for p in self.parts {
                let c = coverage(p, x, y);
                if c > 0.0 {
                    miss *= 1.0 - c;
                }
            }
            o * (1.0 - miss)
        }
    }

    /// The blurred, saturated picture of `at` (inside the source's
    /// `w`×`h` RGBA8 rows), as premultiplied RGBA8 rows of `at`'s size: its
    /// share (`cover`) where it is seen, transparent elsewhere. All
    /// rectangles in the source's pixels; `seen` disjoint. An error when the source is not
    /// its `w`×`h` rows: a failed blur, never a transparent picture.
    #[allow(clippy::too_many_arguments)]
    pub fn blur(src: &[u8], w: usize, h: usize, sigma: f64, sat: f32, at: Rect, seen: &[Rect], cover: &Cover<'_>) -> Result<Vec<u8>, String> {
        let (aw, ah) = (at.size.w.max(0) as usize, at.size.h.max(0) as usize);
        let mut out = vec![0u8; aw * ah * 4];
        if w == 0 || h == 0 || src.len() < w.saturating_mul(h).saturating_mul(4) {
            return Err(format!("the backdrop read back is {} bytes, not {w}x{h}", src.len()));
        }
        let d = factor(sigma);
        let mut small = Small::of(src, w, h, d);
        // What is left to blur, once the averaging (a box of d) and the
        // bilinear enlargement (a tent of d) have taken their share.
        let df = d as f64;
        let rest = (sigma * sigma - (df * df - 1.0) / 12.0 - df * df / 6.0).max(0.0).sqrt() / df;
        gauss(&mut small.px, small.w, small.h, rest);
        for s in seen {
            let Some(s) = s.intersection(at) else { continue };
            // Where the share is 1 at once; the rest (the corners) by the rule.
            let (whole, rest): (Vec<Rect>, Vec<Rect>) = match cover.inside {
                Some(ins) => match super::subtract_capped(vec![s], ins.iter().copied(), super::PIECES_MAX) {
                    Some(rest) => (ins.iter().filter_map(|i| i.intersection(s)).collect(), rest),
                    None => (Vec::new(), vec![s]),
                },
                None => (Vec::new(), vec![s]),
            };
            for r in whole {
                small.enlarged(r, sat, None, at, &mut out);
            }
            for r in rest {
                small.enlarged(r, sat, Some(cover), at, &mut out);
            }
        }
        Ok(out)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
            Rect::new((x, y).into(), (w, h).into())
        }

        /// A white square on black, blurred: its center stays bright, the
        /// light spreads by about the deviation, and the corners of a part
        /// are cut.
        #[test]
        fn a_square_spreads_and_the_corners_are_cut() {
            let (w, h) = (256usize, 256usize);
            let mut src = vec![0u8; w * h * 4];
            for y in 0..h {
                for x in 0..w {
                    let i = (y * w + x) * 4;
                    let v = if (96..160).contains(&x) && (96..160).contains(&y) { 255 } else { 0 };
                    src[i..i + 4].copy_from_slice(&[v, v, v, 255]);
                }
            }
            let at = rect(0, 0, 256, 256);
            let part = PxPart::new(at, [40.0; 4]);
            let parts = [part];
            let ins = super::super::inside(&parts, None);
            let out = blur(&src, w, h, 16.0, 1.0, at, &[at], &Cover { parts: &parts, outline: None, inside: ins.as_deref() }).unwrap();
            let px = |x: usize, y: usize| out[(y * w + x) * 4];
            assert!(px(128, 128) > 150, "the center stays bright: {}", px(128, 128));
            // One deviation outside the square's edge: lit, but less.
            assert!(px(128, 176) > 10 && px(128, 176) < px(128, 128));
            // The corner, cut.
            assert_eq!(out[3], 0);
            assert_eq!(out[(128 * w + 128) * 4 + 3], 255);
        }

        /// The blur, a pixel at a time: what the rows must give, to the byte.
        #[allow(clippy::too_many_arguments)]
        fn plain(src: &[u8], w: usize, h: usize, sigma: f64, sat: f32, at: Rect, seen: &[Rect], cover: &Cover<'_>) -> Vec<u8> {
            let d = factor(sigma);
            let (sw, sh) = (w.div_ceil(d), h.div_ceil(d));
            let mut small = vec![[0f32; 3]; sw * sh];
            for (i, s) in small.iter_mut().enumerate() {
                let (xs, ys) = ((i % sw * d)..((i % sw + 1) * d).min(w), (i / sw * d)..((i / sw + 1) * d).min(h));
                let n = (xs.len() * ys.len()) as f32 * 255.0;
                *s = [0, 1, 2].map(|k| ys.clone().flat_map(|y| xs.clone().map(move |x| src[(y * w + x) * 4 + k] as f32)).sum::<f32>() / n);
            }
            let df = d as f64;
            gauss(&mut small, sw, sh, (sigma * sigma - (df * df - 1.0) / 12.0 - df * df / 6.0).max(0.0).sqrt() / df);
            let aw = at.size.w as usize;
            let mut out = vec![0u8; aw * at.size.h as usize * 4];
            for s in seen {
                for (x, y) in (s.loc.y..s.loc.y + s.size.h).flat_map(|y| (s.loc.x..s.loc.x + s.size.w).map(move |x| (x, y))) {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let share = cover.share(fx, fy);
                    let u = (fx / d as f32 - 0.5).clamp(0.0, (sw - 1) as f32);
                    let v = (fy / d as f32 - 0.5).clamp(0.0, (sh - 1) as f32);
                    let (x0, y0) = (u as usize, v as usize);
                    let (x1, y1) = ((x0 + 1).min(sw - 1), (y0 + 1).min(sh - 1));
                    let (tx, ty) = (u - x0 as f32, v - y0 as f32);
                    let c = [0, 1, 2].map(|k| {
                        let g = |x: usize, y: usize| small[y * sw + x][k];
                        (g(x0, y0) * (1.0 - tx) + g(x1, y0) * tx) * (1.0 - ty) + (g(x0, y1) * (1.0 - tx) + g(x1, y1) * tx) * ty
                    });
                    let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
                    let i = ((y - at.loc.y) as usize * aw + (x - at.loc.x) as usize) * 4;
                    for k in 0..3 {
                        out[i + k] = ((l + (c[k] - l) * sat).clamp(0.0, 1.0) * share * 255.0 + 0.5) as u8;
                    }
                    out[i + 3] = (share * 255.0 + 0.5) as u8;
                }
            }
            out
        }

        /// Made by rows, the picture is the one made a pixel at a time, to the byte: sizes the
        /// shrinking does not divide, one texel wide too, a box off the corner, a seen part in two
        /// pieces with a hole between, rounded corners and an outline.
        #[test]
        fn by_rows_it_is_the_same_picture() {
            for (w, h, sigma) in [(301usize, 203usize, 30.0), (256, 128, 30.0), (333, 190, 60.0), (97, 61, 8.0), (7, 90, 30.0), (90, 5, 60.0)] {
                // Blocks of 23x17 pixels, each of a color of its own.
                let block = |x: usize, y: usize, k: usize| (((x / 23 * 31 + y / 17 * 57 + k * 13) * 2_654_435_761) >> 13) as u8;
                let src: Vec<u8> = (0..w * h * 4).map(|i| block(i / 4 % w, i / 4 / w, i % 4)).collect();
                let (w1, h1) = (w as i32, h as i32);
                let at = rect(w1 / 9, h1 / 9, w1 - w1 / 5, h1 - h1 / 5);
                let (x, y, aw, ah) = (at.loc.x, at.loc.y, at.size.w, at.size.h);
                let seen = [rect(x, y, aw, ah / 2), rect(x, y + ah / 2 + 1, aw / 2, ah - ah / 2 - 1)];
                let r = (aw.min(ah) as f32 / 4.0).min(24.0);
                let parts = [PxPart::new(at, [r; 4]), PxPart::new(rect(x, y, aw / 2, ah / 2), [0.0; 4])];
                for outline in [None, Some(PxPart::new(at, [r / 2.0; 4]))] {
                    let ins = super::super::inside(&parts, outline.as_ref());
                    for inside in [None, ins.as_deref()] {
                        let c = Cover { parts: &parts, outline: outline.as_ref(), inside };
                        let rows = blur(&src, w, h, sigma, 2.4, at, &seen, &c).unwrap();
                        let one = plain(&src, w, h, sigma, 2.4, at, &seen, &c);
                        let apart = rows.iter().zip(&one).filter(|(a, b)| a != b).count();
                        assert_eq!((rows.len(), apart), (one.len(), 0), "{w}x{h}, deviation {sigma}, outline {}, inside {}", outline.is_some(), inside.is_some());
                    }
                }
            }
        }

        #[test]
        fn saturation_keeps_grays() {
            let src = vec![128u8; 64 * 64 * 4];
            let at = rect(0, 0, 64, 64);
            let parts = [PxPart::new(at, [0.0; 4])];
            let out = blur(&src, 64, 64, 8.0, 2.4, at, &[at], &Cover { parts: &parts, outline: None, inside: None }).unwrap();
            // A source shorter than its rows: an error, never a transparent picture.
            assert!(blur(&src[..64], 64, 64, 8.0, 2.4, at, &[at], &Cover { parts: &parts, outline: None, inside: None }).is_err());
            assert!(out.chunks(4).all(|p| (p[0] as i32 - 128).abs() <= 1 && p[0] == p[1] && p[1] == p[2] && p[3] == 255));
        }

        /// Two parts side by side show no seam (the
        /// straight edges on whole pixels), rounded or not.
        #[test]
        fn side_by_side_parts_show_no_seam() {
            for r in [0.0, 12.0] {
                let parts = [PxPart::new(rect(0, 0, 64, 64), [r; 4]), PxPart::new(rect(64, 0, 64, 64), [r; 4])];
                let c = Cover { parts: &parts, outline: None, inside: None };
                for x in 60..68 {
                    assert_eq!(c.share(x as f32 + 0.5, 32.5), 1.0, "radius {r}, x {x}");
                }
            }
        }

        /// Reader one's F1: a rounded part and a square one over its corner
        /// give the same share in either order.
        #[test]
        fn the_order_of_parts_does_not_matter() {
            let a = PxPart::new(rect(10, 10, 80, 60), [24.0; 4]);
            let b = PxPart::new(rect(0, 0, 30, 30), [0.0; 4]);
            let (ab, ba) = ([a, b], [b, a]);
            let (c1, c2) = (Cover { parts: &ab, outline: None, inside: None }, Cover { parts: &ba, outline: None, inside: None });
            for y in 0..80 {
                for x in 0..100 {
                    let (p, q) = (c1.share(x as f32 + 0.5, y as f32 + 0.5), c2.share(x as f32 + 0.5, y as f32 + 0.5));
                    assert!((p - q).abs() < 1e-6, "({x}, {y}): {p} against {q}");
                }
            }
            // Over the rounded corner, the square covers it whole.
            assert_eq!(c1.share(11.5, 11.5), 1.0);
        }

        /// Reader two's C1, the second time: sixteen copies of one part over the outline's
        /// corner give the outline's share, not 1 − (1 − o)^16.
        #[test]
        fn overlapping_parts_never_pass_the_outline() {
            let outline = PxPart::new(rect(0, 0, 100, 100), [20.0; 4]);
            let one = [PxPart::new(rect(0, 0, 50, 50), [0.0; 4])];
            let many = [one[0]; 16];
            let (c1, c16) = (Cover { parts: &one, outline: Some(&outline), inside: None }, Cover { parts: &many, outline: Some(&outline), inside: None });
            let mut band = 0;
            for y in 0..30 {
                for x in 0..30 {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let (a, b) = (c1.share(px, py), c16.share(px, py));
                    assert!((a - b).abs() < 1e-5, "({x}, {y}): one part {a}, sixteen {b}");
                    if a > 0.0 && a < 1.0 {
                        band += 1;
                    }
                }
            }
            assert!(band > 10, "the corner's band was met: {band} pixels");
        }

        /// Reader one's F2 (C1): a part near the outline's corner, not on it,
        /// is cut by the outline's curve.
        #[test]
        fn the_outline_cuts_a_part_near_its_corner() {
            let outline = PxPart::new(rect(0, 0, 100, 100), [20.0; 4]);
            for part in [PxPart::new(rect(1, 0, 50, 50), [0.0; 4]), PxPart::new(rect(0, 0, 10, 10), [0.0; 4])] {
                let parts = [part];
                let c = Cover { parts: &parts, outline: Some(&outline), inside: None };
                assert_eq!(c.share(1.5, 0.5), 0.0, "{part:?}");
                assert_eq!(c.share(2.5, 1.5), 0.0, "{part:?}");
                assert_eq!(c.share(25.5, 25.5).min(1.0), if part.rect.size.w > 25 { 1.0 } else { 0.0 });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ids looked at by `changed_in` with `n` elements behind, every one of them
    /// committed since and none drawn where the material reads.
    fn looked_at(n: usize) -> usize {
        let ids: Vec<Id> = (0..n).map(|_| Id::new()).collect();
        let g = Rect::new((0, 0).into(), (10, 10).into());
        let was: Vec<Seen1> = ids.iter().map(|id| (id.clone(), CommitCounter::default(), g)).collect();
        let mut later = CommitCounter::default();
        later.increment();
        let now: Vec<Seen1> = ids.iter().map(|id| (id.clone(), later, g)).collect();
        let mut count = 0;
        let places = changed_in(ids.iter().inspect(|_| count += 1), &was, &now, g, |_, _| DamageSet::default());
        assert_eq!(places, Places::default());
        count
    }

    fn at(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect::new((x, y).into(), (w, h).into())
    }

    /// A tint painted at a strength of k is k of it at rest and 1 − k of what is behind, sharp:
    /// c·k + (1 − a)·(q·B + (1 − q)·S) is k·(c + (1 − t)·B) + (1 − k)·S, for any blur B and
    /// backdrop S. Within what the steps of 8 bits leave.
    #[test]
    fn a_followed_blur_fades_as_its_tint() {
        for t in [1u8, 100, 214, 217, 254, 255] {
            let tint = NonZeroU8::new(t).unwrap();
            assert_eq!((share_of(0, tint), share_of(t, tint), share_of(255, tint)), (0, 255, 255));
            for a in 0..=t {
                let (rest, k, over) = (f32::from(t) / 255.0, f32::from(a) / f32::from(t), f32::from(a) / 255.0);
                let q = f32::from(share_of(a, tint)) / 255.0;
                // The blur's weight, and the backdrop's.
                let (blur, sharp) = ((1.0 - over) * q, (1.0 - over) * (1.0 - q));
                assert!((blur - k * (1.0 - rest)).abs() < 1.0 / 255.0 && (sharp - (1.0 - k)).abs() < 1.0 / 255.0, "tint {t}, painted {a}: {blur}, {sharp}");
            }
        }
    }

    #[test]
    fn a_picture_is_cut_by_its_shares() {
        let cut = cpu::cut(&[[200, 100, 50, 255]; 3].concat(), &[255, 0, 35]);
        assert_eq!(cut, [[200, 100, 50, 255], [0; 4], [27, 14, 7, 35]].concat());
        for share in 0..=255u8 {
            let all: Vec<u8> = (0..=255).collect();
            let nearest = |v: &u8| ((f64::from(*v) * f64::from(share)) / 255.0).round() as u8;
            assert_eq!(cpu::cut(&all, &[share; 64]), all.iter().map(nearest).collect::<Vec<_>>());
        }
    }

    /// Where something behind changed, and nowhere else: one that moved, went, came, drew, or
    /// changed its order with another.
    #[test]
    fn a_change_behind_has_its_place() {
        let region = at(0, 0, 1000, 1000);
        let c = CommitCounter::default();
        let mut later = c;
        later.increment();
        let ids: Vec<Id> = (0..4).map(|_| Id::new()).collect();
        let e = |k: usize| (ids[k].clone(), c, at(k as i32 * 100, 0, 50, 50));
        let was = [e(0), e(1), e(2)];
        let look = |now: &[Seen1]| changed_in(now.iter().map(|e| &e.0), &was, now, region, |k, _| DamageSet::from_slice(&[at(k as i32, 7, 5, 5)])).0;
        assert!(look(&was).is_empty());
        let moved = (ids[1].clone(), later, at(100, 60, 50, 50));
        assert_eq!(look(&[e(0), moved, e(2)]), [at(100, 0, 50, 50), at(100, 60, 50, 50)], "moved: both places");
        assert_eq!(look(&[e(0), (ids[1].clone(), later, at(100, 0, 50, 50)), e(2)]), [at(101, 7, 5, 5)], "drew: there");
        assert_eq!(look(&[e(0), e(2)]), [at(100, 0, 50, 50)], "went");
        assert_eq!(look(&[e(0), e(1), e(3), e(2)]), [at(300, 0, 50, 50)], "came");
        assert_eq!(look(&[e(1), e(0), e(2)]), [at(0, 0, 50, 50), at(100, 0, 50, 50)], "their order");
        assert_eq!(look(&[e(0), e(1), e(2), (ids[3].clone(), c, at(990, 990, 50, 50))]), [at(990, 990, 10, 10)], "within the region");
        // Many of them are their box; one that holds others is alone.
        let mut p = Places::default();
        (0..=PLACES_MAX as i32).for_each(|k| p.add(at(k * 10, k * 10, 5, 5)));
        assert_eq!(p.0, [at(0, 0, 165, 165)]);
        let mut p = Places::default();
        [at(5, 5, 5, 5), at(50, 50, 5, 5), at(0, 0, 20, 20), at(1, 1, 2, 2)].into_iter().for_each(|r| p.add(r));
        assert_eq!(p.0, [at(50, 50, 5, 5), at(0, 0, 20, 20)]);
        assert!(p.meet(at(19, 19, 5, 5)) && !p.meet(at(20, 20, 5, 5)));
    }

    /// The regions of every box lie on one grid, which begins at the output's corner, and hold
    /// the blur's reach; the CPU's shrinking divides it.
    #[test]
    fn regions_lie_on_the_outputs_grid() {
        let out: Rect = Rectangle::from_size((3024, 1964).into());
        for (scale, g) in [(1.0, 32), (1.5, 32), (2.0, 64)] {
            assert_eq!((grid(scale), g as usize % cpu::factor(sigma_px(scale))), (g, 0));
            for k in 0..200 {
                let b = at(k * 7, k * 5, 900 + k, 700 - k);
                let r = region_of(b, out, scale);
                assert!(covers(r, clip(grow(b, margin(scale)), out).unwrap()), "{b:?}: {r:?}");
                let (x0, y0, x1, y1) = ends(r);
                assert_eq!((x0 % i64::from(g), y0 % i64::from(g)), (0, 0));
                assert!((x1 % i64::from(g) == 0 || x1 == 3024) && (y1 % i64::from(g) == 0 || y1 == 1964), "{b:?}: {r:?}");
            }
        }
        for quarters in 1..=32 {
            let scale = f64::from(quarters) / 4.0;
            assert_eq!(grid(scale) as usize % cpu::factor(sigma_px(scale)), 0, "scale {scale}");
        }
    }

    /// A wide picture holds the box, costs at most `WIDE_COSTS` of it, and is the whole output for
    /// a large one.
    #[test]
    fn how_wide_a_picture_is() {
        let out: Rect = Rectangle::from_size((3024, 1964).into());
        for b in [at(500, 400, 600, 800), at(0, 0, 1120, 760), at(1900, 900, 1124, 1064), at(700, 300, 1600, 1200), at(10, 10, 40, 40)] {
            let w = wide_of(b, out, 2.0);
            assert!(covers(w, b) && covers(out, w) && w != b, "{b:?}: {w:?}");
            assert!(work(w, out, 2.0) <= WIDE_COSTS * work(b, out, 2.0));
        }
        assert_eq!(wide_of(at(512, 282, 2000, 1400), out, 2.0), out);
        assert_eq!(wide_of(out, out, 2.0), out);
        assert_eq!(next_of(at(10, 10, 100, 100), at(14, 7, 100, 90)), at(18, 4, 100, 80));
    }

    /// Between the processor's blurs of one place for two boxes, and for the whole output, lie the
    /// steps of 8 bits only: the grid is the output's (OpenGL ES: the check, over real windows).
    #[test]
    fn a_place_looks_the_same_from_every_box() {
        let (w, h) = (601usize, 403usize);
        let out: Rect = Rectangle::from_size((w as i32, h as i32).into());
        let block = |x: usize, y: usize, k: usize| (((x / 61 * 31 + y / 47 * 57 + k * 13) * 2_654_435_761) >> 13) as u8;
        let blurred = |b: Rect| -> Vec<u8> {
            let r = region_of(b, out, 1.0);
            let (rw, rh) = (r.size.w as usize, r.size.h as usize);
            let px = |i: usize| (r.loc.x as usize + i / 4 % rw, r.loc.y as usize + i / 4 / rw, i % 4);
            let src: Vec<u8> = (0..rw * rh * 4).map(px).map(|(x, y, k)| block(x, y, k)).collect();
            let rel = shift(b, Point::from((-r.loc.x, -r.loc.y)));
            let parts = [PxPart::new(rel, [0.0; 4])];
            cpu::blur(&src, rw, rh, sigma_px(1.0), SATURATION, rel, &[rel], &cpu::Cover { parts: &parts, outline: None, inside: None }).unwrap()
        };
        let whole = blurred(out);
        for b in [at(150, 120, 200, 130), at(151, 123, 200, 130), at(399, 270, 202, 133), at(0, 0, 77, 91)] {
            let one = blurred(b);
            let worst = (0..b.size.h * b.size.w * 4).map(|i| {
                let (x, y) = (b.loc.x + i / 4 % b.size.w, b.loc.y + i / 4 / b.size.w);
                one[i as usize].abs_diff(whole[((y * out.size.w + x) * 4 + i % 4) as usize])
            });
            assert!(worst.max() <= Some(3), "{b:?}");
        }
    }

    /// The damage's clip: a rectangle near the ends of i32, partly or wholly
    /// past the output, is clipped with no overflow.
    #[test]
    fn a_rectangle_near_the_ends_of_i32_is_clipped() {
        let out: Rect = Rectangle::from_size((1920, 1080).into());
        let far: Rect = Rectangle::new((i32::MAX - 10, i32::MAX - 10).into(), (i32::MAX, i32::MAX).into());
        assert_eq!(clip(far, out), None);
        let wide: Rect = Rectangle::new((i32::MIN, -5).into(), (i32::MAX, i32::MAX).into());
        assert_eq!(clip(wide, out), None, "ends at -1 across");
        let all: Rect = Rectangle::new((-(i32::MAX - 10), -(i32::MAX - 10)).into(), (i32::MAX, i32::MAX).into());
        assert_eq!(clip(all, out), Some(Rectangle::new((0, 0).into(), (10, 10).into())));
        let over: Rect = Rectangle::new((1900, 1000).into(), (i32::MAX - 10, i32::MAX - 10).into());
        assert_eq!(clip(over, out), Some(Rectangle::new((1900, 1000).into(), (20, 80).into())));
        assert_eq!(clip(out, out), Some(out));
    }

    /// Many scattered pieces of damage: each drawn, and no pixel between them (what is in front
    /// is not drawn again there).
    #[test]
    fn nothing_is_drawn_outside_the_damage() {
        use smithay::backend::renderer::{Bind, ExportMem, Offscreen};
        use smithay::reexports::pixman;
        let mut r = PixmanRenderer::new().unwrap();
        let n = 200;
        let size: Size<i32, Physical> = (n, n).into();
        let whole: Rect = Rectangle::from_size(size);
        let white = vec![255u8; (n * n * 4) as usize];
        let tex = r.import_memory(&white, Fourcc::Abgr8888, (n, n).into(), false).unwrap();
        let m = MaterialElement {
            key: Key { surface: ObjectId::null(), is_bar: false },
            parts: vec![PxPart::new(whole, [0.0; 4])],
            outline: None,
            geo: whole,
            id: Id::new(),
            damage: DamageSnapshot::empty(),
            tex: Some((tex, whole)),
            inside: vec![whole],
            edges: Vec::new(),
            opaque: Vec::new(),
            app: App::default(),
            claims: Claims::default(),
            skip: 0,
            grabbed: false,
            rank: 2,
            follows: None,
        };
        let pieces: Vec<Rect> = (0..=PIECES_MAX as i32).map(|k| Rectangle::new(((k % 14) * 14, (k / 14) * 14).into(), (5, 5).into())).collect();
        assert!(pieces.len() > PIECES_MAX);
        let mut img = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(&mut r, Fourcc::Abgr8888, (n, n).into()).unwrap();
        let mut target = r.bind(&mut img).unwrap();
        let mut frame = r.render(&mut target, size, Transform::Normal).unwrap();
        frame.clear([0.0, 0.0, 0.0, 1.0].into(), &[whole]).unwrap();
        RenderElement::<PixmanRenderer>::draw(&m, &mut frame, m.src(), whole, &pieces, &[], None).unwrap();
        let _ = frame.finish().unwrap();
        let map = r.copy_framebuffer(&target, Rectangle::from_size((n, n).into()), Fourcc::Abgr8888).unwrap();
        let px = r.map_texture(&map).unwrap();
        for y in 0..n {
            for x in 0..n {
                let want = if pieces.iter().any(|p| p.contains((x, y))) { 255 } else { 0 };
                assert_eq!(px[((y * n + x) * 4) as usize], want, "at {x},{y}");
            }
        }
    }

    /// A covered material is skipped, but where one between it and what covers it, seen or read
    /// itself, reads it.
    #[test]
    fn a_covered_material_another_reads_has_a_use() {
        let at = |x: i32| Some(Rect::new((x, 0).into(), (100, 100).into()));
        let reads = |r: Rect| grow(r, 20);
        // Elements: 0 opaque, over x 0 to 100; then materials.
        let by = |i: usize, r: Rect| (i > 0 && r.loc.x == 0).then_some(0);
        assert_eq!(wanted(&[(1, at(0))], reads, by), [false], "covered, none between");
        assert_eq!(wanted(&[(1, at(50)), (2, at(0))], reads, by), [true, true], "one between, seen, reads it");
        assert_eq!(wanted(&[(1, at(110)), (2, at(0))], reads, by), [true, true], "beside it, within its blur's reach");
        assert_eq!(wanted(&[(1, at(300)), (2, at(0))], reads, by), [true, false], "too far to read it");
        assert_eq!(wanted(&[(1, at(0)), (2, at(0))], reads, by), [false, false], "the one between is covered too");
        assert_eq!(wanted(&[(1, at(50)), (2, at(0)), (3, at(0))], reads, by), [true, true, true], "read by one that is read");
        assert_eq!(wanted(&[(1, None), (2, at(0))], reads, by), [false, false], "the one between is off the output");
        // What covers it is behind the one that reads near it: not in that one's backdrop alone.
        assert_eq!(wanted(&[(1, at(50)), (3, at(0))], reads, |_, r| (r.loc.x == 0).then_some(2)), [true, false], "covered in the backdrop too");
        // Past the bound nothing is looked at.
        let many = vec![(1, at(0)); LOOKED_MAX + 1];
        let mut looks = 0;
        let w = wanted(&many, reads, |i, r| { looks += 1; by(i, r) });
        assert!(looks == LOOKED_MAX && w[LOOKED_MAX] && !w[LOOKED_MAX - 1]);
    }

    /// The prepass's end of frame and its try while off, as the prepass calls them: the frame
    /// that turns the blur off asks for one more; the try's own prepass is no frame of Health's,
    /// so the clients are told on only by a later one that drew its materials with none failing.
    #[test]
    fn the_try_is_not_the_clean_frame() {
        let mut c = Cache::<()>::default();
        c.set_retry_first(Duration::ZERO);
        let t0 = Instant::now();
        c.finish(t0, Some(true));
        c.finish(t0, Some(true));
        let _ = c.take_refresh();
        c.finish(t0, Some(true));
        assert!(c.told_off() && c.health.off());
        assert!(c.take_refresh(), "the frame that turns it off asks for one more");
        // The off prepass: a try drawn, then its own end, which is no frame.
        assert!(c.health.due(Instant::now()));
        c.tried_again(Instant::now(), Ok(()));
        c.finish(t0, None);
        assert!(!c.health.off() && c.told_off(), "on, but not told in the try's own prepass");
        assert!(c.take_refresh());
        c.finish(t0, Some(false));
        assert!(!c.told_off(), "told after a prepass that drew its materials with none failing");
        // A try that succeeds, then three failing frames before the clients are told: off
        // again with nothing told, and still one more frame asked.
        let mut d = Cache::<()>::default();
        d.set_retry_first(Duration::ZERO);
        for _ in 0..3 {
            d.finish(t0, Some(true));
        }
        let later = Instant::now() + Duration::from_secs(400);
        assert!(d.health.due(later));
        d.tried_again(later, Ok(()));
        d.finish(t0, None);
        let _ = d.take_refresh();
        d.finish(t0, Some(true));
        d.finish(t0, Some(true));
        let _ = d.take_refresh();
        d.finish(t0, Some(true));
        assert!(d.health.off() && d.told_off());
        assert!(d.take_refresh(), "off again with nothing told: one more frame asked");
    }

    /// The shared picture grows in steps, is kept while the parts fit, and is made smaller only
    /// once it has had over twice the room for `REST`.
    #[test]
    fn the_shared_picture_is_not_made_at_each_size() {
        let s = |w: i32, h: i32| Size::<i32, Physical>::from((w, h));
        let t0 = Instant::now();
        assert_eq!(atlas_size(None, s(700, 300), None, t0), (s(768, 512), None));
        // A window resized: every size that fits is the same picture.
        for w in (400..760).step_by(20) {
            assert_eq!(atlas_size(Some(s(768, 512)), s(w, 300), None, t0).0, s(768, 512), "{w}");
        }
        assert_eq!(atlas_size(Some(s(768, 512)), s(780, 300), None, t0), (s(1024, 512), None));
        // Over twice the room: kept, then made for what is asked; less than twice forgets since when.
        let (held, roomy) = atlas_size(Some(s(2048, 1024)), s(700, 300), None, t0);
        assert_eq!((held, roomy), (s(2048, 1024), Some(t0)));
        assert_eq!(atlas_size(Some(held), s(700, 300), roomy, t0 + REST / 2), (held, Some(t0)));
        assert_eq!(atlas_size(Some(held), s(700, 300), roomy, t0 + REST), (s(768, 512), None));
        assert_eq!(atlas_size(Some(held), s(1900, 900), roomy, t0 + REST), (held, None));
    }

    /// Admitted pictures of another size go before any blur: held never passes what admission
    /// summed (front 0.9, middle 0.9, back 0.1 of an output becoming 0.9, 0.1, 0.9).
    #[test]
    fn unfit_pictures_go_first() {
        const OUT: i32 = 1000;
        let rect = |w: i32| Rectangle::<i32, Physical>::from_size((w, OUT).into());
        let entry = |w: i32| {
            let mut e = Entry::<()>::new();
            e.tex = Some(());
            e.made.scale = 1.0;
            e.made.at = rect(w);
            e.bytes = picture_bytes(rect(w));
            e
        };
        let was = [900, 900, 100];
        let now = [900, 100, 900];
        let mut entries: HashMap<usize, Entry<()>> = (0..3).map(|k| (k, entry(was[k]))).collect();
        let fits: Vec<(usize, Rect)> = (0..3).map(|k| (k, rect(now[k]))).collect();
        assert_eq!(drop_unfit(&mut entries, &fits, 1.0, 0), 0);
        let summed: usize = now.iter().map(|w| picture_bytes(rect(*w))).sum();
        let held = |e: &HashMap<usize, Entry<()>>| e.values().map(|e| e.bytes).sum::<usize>();
        let mut most = held(&entries);
        // Back to front, each blurred to its new size.
        for k in (0..3).rev() {
            let e = entries.get_mut(&k).unwrap();
            e.bytes = picture_bytes(rect(now[k]));
            most = most.max(held(&entries));
        }
        assert!(most <= summed, "held at most {most}, admission summed {summed}");
        assert!(entries[&0].tex.is_some(), "the one of the same size is kept");
        assert!(entries[&1].tex.is_none(), "a larger one has no room");
        // With room it stays, and takes what it holds past its box; the second has none left.
        let mut entries: HashMap<usize, Entry<()>> = [(0, entry(1000)), (1, entry(1000))].into();
        let more = picture_bytes(rect(1000)) - picture_bytes(rect(700));
        let fits = [(0, rect(700)), (1, rect(700))];
        assert_eq!(drop_unfit(&mut entries, &fits, 1.0, more + 5), 5);
        assert!(entries[&0].tex.is_some() && entries[&1].tex.is_none());
        // One that its box has left goes, whatever the room.
        let gone = Rectangle::new((900, 0).into(), (700, OUT).into());
        assert_eq!(drop_unfit(&mut entries, &[(0, gone)], 1.0, more), more);
        assert!(entries[&0].tex.is_none() && entries[&0].bytes == 0);
        // And a followed one's cut with it.
        let mut followed = entry(1000);
        let of = CutOf { at: gone, tint: NonZeroU8::MAX, look: 0, commit: CommitCounter::default(), surface: gone };
        followed.cut = Some(Cut { tex: (), of, shares: Vec::new() });
        let mut entries: HashMap<usize, Entry<()>> = [(0, followed)].into();
        drop_unfit(&mut entries, &[(0, gone)], 1.0, 0);
        assert!(entries[&0].cut.is_none(), "a cut outlives its blur");
    }

    /// The sets of working pictures: one a size; the longest unused goes for room; all but the
    /// last used once none was asked for in `REST`.
    #[test]
    fn working_pictures_are_kept_by_size() {
        let key = |w: i32| (Size::from((w, 64)), 6);
        let mut sets = Sets::<i32> { limit: 100, ..Sets::default() };
        let ask = |sets: &mut Sets<i32>, w: i32| sets.of(key(w), 40, || Ok(w)).map(|(set, is_new)| (*set, is_new)).unwrap();
        assert_eq!([ask(&mut sets, 1), ask(&mut sets, 2), ask(&mut sets, 1)], [(1, true), (2, true), (1, false)]);
        assert_eq!(sets.bytes(), 80);
        // No room for a third: the second goes, used longer ago than the first.
        assert_eq!([ask(&mut sets, 3), ask(&mut sets, 1), ask(&mut sets, 2)], [(3, true), (1, false), (2, true)]);
        assert_eq!(sets.bytes(), 80);
        let used = sets.used.unwrap();
        sets.rest(used);
        assert_eq!((sets.bytes(), sets.rest_in(used)), (80, Some(REST)));
        sets.rest(used + REST);
        assert_eq!((sets.bytes(), sets.rest_in(used + REST)), (40, None));
        assert!(!ask(&mut sets, 2).1, "the one held is the one used last");
    }

    /// A wide picture asks for the frame that lets it go, `REST` after its box last moved; one of
    /// its box alone, and a frozen one, for none.
    #[test]
    fn a_wide_picture_asks_for_its_end() {
        let t0 = Instant::now();
        let mut e = Entry::<()>::new();
        e.tex = Some(());
        e.made = Made { scale: 1.0, at: at(0, 0, 500, 400), region: at(0, 0, 640, 512), mask: None };
        (e.last, e.moved_at) = (Some(at(10, 10, 100, 100)), Some(t0));
        let mut c = Cache::<()>::default();
        c.entries.insert(Key { surface: ObjectId::null(), is_bar: false }, e);
        let ms = Duration::from_millis;
        assert_eq!((c.wakes_in(t0), c.wakes_in(t0 + ms(200)), c.wakes_in(t0 + REST + ms(9))), (Some(REST), Some(REST - ms(200)), Some(ms(0))));
        c.finish(t0, Some(false));
        assert_eq!(c.stats.wide, 1);
        let e = c.entries.values_mut().next().unwrap();
        e.made.mask = Some(Mask::of(e.made.at, &[], None, &[]));
        assert_eq!(c.wakes_in(t0), None, "a frozen one is moved with its box");
        let e = c.entries.values_mut().next().unwrap();
        (e.made.mask, e.last) = (None, Some(e.made.at));
        assert_eq!(c.wakes_in(t0), None);
    }

    /// What a picture may be drawn for, and where. One read from another region shows nothing of
    /// now, though it holds the box: an output of another size cuts the blur's reach otherwise.
    #[test]
    fn what_a_picture_shows() {
        let out: Rect = Rectangle::from_size((400, 300).into());
        let made = |b: Rect, mask: Option<Mask>| Made { scale: 1.0, at: b, region: region_of(b, out, 1.0), mask };
        let wide = made(at(10, 10, 200, 180), None);
        let now = made(at(60, 40, 100, 80), None);
        assert_eq!(wide.drawn_at(&now), Some(wide.at), "drawn where it was made");
        assert!(wide.shows(&now, out) && wide.shows(&wide.clone(), out));
        assert!(!wide.shows(&now, Rectangle::from_size((250, 300).into())), "another output");
        assert_eq!(wide.drawn_at(&made(at(150, 40, 100, 80), None)), None, "the box has left it");
        assert_eq!(wide.drawn_at(&Made { scale: 2.0, ..now.clone() }), None);
        // One that holds the window's cut: for its own size, wherever; what it shows is its own place.
        let cut = |b: Rect| made(b, Some(Mask::of(b, &[PxPart::new(b, [8.0; 4])], None, &[b])));
        let (was, moved) = (cut(at(10, 10, 100, 80)), cut(at(60, 40, 100, 80)));
        assert_eq!(was.drawn_at(&moved), Some(moved.at));
        assert!(!was.shows(&moved, out) && was.shows(&was.clone(), out));
        assert_eq!(cut(at(10, 10, 200, 180)).drawn_at(&moved), None, "larger, but of another cut");
    }

    /// The other helpers at i32's ends: an opaque region of i32::MAX on a surface at a positive
    /// place, a part of that size, a window placed far out.
    #[test]
    fn the_rectangle_helpers_at_the_ends_of_i32() {
        let at: Rect = Rectangle::new((100, 100).into(), (300, 200).into());
        let huge: Rect = Rectangle::from_size((i32::MAX, i32::MAX).into());
        // The opaque region in front, moved to its surface's place: saturated, still covering.
        let placed = shift(huge, Point::from((50, 60)));
        assert_eq!(placed.loc, Point::from((50, 60)));
        assert!(covers(placed, at) && meets(placed, at));
        assert!(!covers(shift(huge, Point::from((150, 60))), at), "starts inside: covers nothing");
        // A part of that size, at a positive place, cut to the guarded output.
        let out: Rect = Rectangle::from_size((1920, 1080).into());
        let guard = grow(out, 1920);
        let cut = clip(shift(huge, Point::from((10, 10))), guard).unwrap();
        assert_eq!(cut, Rectangle::new((10, 10).into(), (3830, 2990).into()));
        // A window placed far out: nothing of it meets the output, its box saturates.
        let far: Rect = Rectangle::new((i32::MAX - 5, i32::MAX - 5).into(), (400, 300).into());
        assert!(!meets(far, out) && clip(far, guard).is_none());
        assert_eq!(merge(far, at), Rectangle::new((100, 100).into(), (i32::MAX, i32::MAX).into()), "its far end saturated");
        assert_eq!(grow(far, 10).loc, Point::from((i32::MAX - 15, i32::MAX - 15)));
        let neg: Rect = Rectangle::new((i32::MIN, i32::MIN).into(), (10, 10).into());
        assert_eq!(shift(neg, Point::from((-5, -5))).loc, Point::from((i32::MIN, i32::MIN)));
    }

    #[test]
    fn what_changed_behind_is_one_walk_of_the_elements() {
        // Fifty committing surfaces behind one material, then five hundred: ten times the
        // looks, not a hundred (one look each).
        let (few, many) = (looked_at(50), looked_at(500));
        assert_eq!((few, many), (50, 500));
    }

    /// T1563: what one blur of a window that fills a 2560x1600 output costs, at the three
    /// scales: a number here grows only when the filter does more, which is to be meant.
    #[test]
    fn a_blur_costs_these_passes_and_pixels() {
        let out = Rect::from_size((2560, 1600).into());
        // By scale: with the last step, the picture at the first level, and at the second.
        for (scale, want) in [
            (1.0, [(11, 10916000, 50468000), (10, 6820000, 17700000), (9, 5796000, 9508000)]),
            (1.5, [(11, 10916000, 50468000), (10, 6820000, 17700000), (9, 5796000, 9508000)]),
            (2.0, [(13, 10921000, 50505000), (12, 6825000, 17737000), (11, 5801000, 9545000)]),
        ] {
            let region = region_of(out, out, scale);
            let n = levels(sigma_px(scale)).0 as usize;
            for (level, want) in want.into_iter().enumerate() {
                let picture = if level == 0 { out.size } else { level_of(region, out, level).size };
                let c = cost(region.size, picture, n, level);
                let got = (c.len(), c.iter().map(|s| s.1).sum::<u64>(), c.iter().map(|s| s.2).sum::<u64>());
                assert_eq!(got, want, "scale {scale}, the picture at level {level}: passes, pixels written, pixels read");
            }
        }
    }

    #[test]
    fn levels_follow_the_deviation() {
        assert_eq!(levels(31.0).0, 5);
        assert_eq!(levels(62.0).0, 6);
        let (n, o) = levels(30.0);
        assert_eq!(n, 5);
        assert!((0.9..1.0).contains(&o), "{o}");
        let (n, o) = levels(45.0);
        assert_eq!(n, 5);
        assert!(o > 1.5 && o < 2.0, "{o}");
    }

    /// The opaque region agrees with what is drawn: over random parts, outlines and cuts, every
    /// pixel of the inside has a share of 1, and every pixel of a part within the outline's
    /// rectangle is once in the inside or in the edges (the cut draws it), and no other is.
    #[test]
    fn inside_and_edges_agree_with_the_share() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |n: i32| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n.max(1) as u64) as i32
        };
        for _ in 0..300 {
            let parts: Vec<PxPart> = (0..1 + next(4))
                .map(|_| {
                    let (x, y) = (next(60), next(60));
                    PxPart::new(Rect::new((x, y).into(), (1 + next(70), 1 + next(70)).into()), [next(24) as f32, next(24) as f32, next(24) as f32, next(24) as f32])
                })
                .collect();
            // Every other time, only what a rectangle lets be seen of them.
            let to = Rect::new((next(50), next(50)).into(), (20 + next(90), 20 + next(90)).into());
            let parts: Vec<PxPart> = if next(2) == 0 { parts } else { parts.iter().filter_map(|p| p.cut(to)).collect() };
            let outline = (next(2) == 0).then(|| PxPart::new(Rect::new((next(10), next(10)).into(), (60 + next(60), 60 + next(60)).into()), [next(30) as f32; 4]));
            let (ins, eds) = pieces(&parts, outline.as_ref());
            let c = cpu::Cover { parts: &parts, outline: outline.as_ref(), inside: Some(&ins) };
            let has = |v: &[Rect], x: i32, y: i32| v.iter().filter(|r| r.contains((x, y))).count();
            for y in 0..140 {
                for x in 0..140 {
                    let in_part = parts.iter().filter_map(|p| within(p, outline.as_ref())).any(|r| r.contains((x, y)));
                    let (inner, edge) = (has(&ins, x, y), has(&eds, x, y));
                    if inner > 0 {
                        assert_eq!(c.share(x as f32 + 0.5, y as f32 + 0.5), 1.0, "({x}, {y}) inside");
                    }
                    assert_eq!(inner + edge, usize::from(in_part), "({x}, {y}) drawn {inner} and {edge} times");
                }
            }
        }
    }

    /// A part of which only some is seen keeps its own curve, and has none where it is cut.
    #[test]
    fn a_cut_part_keeps_its_curve() {
        let whole = PxPart::new(Rect::new((10, 10).into(), (100, 80).into()), [20.0; 4]);
        let to = Rect::new((0, 0).into(), (60, 200).into());
        let seen = whole.cut(to).unwrap();
        assert_eq!(seen.rect, Rect::new((10, 10).into(), (50, 80).into()));
        for y in 0..100 {
            for x in 0..60 {
                let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
                assert_eq!(cpu::coverage(&seen, x, y), cpu::coverage(&whole, x, y), "({x}, {y})");
            }
        }
        // Straight at the cut (59 is its last column), round at its own corner.
        assert_eq!(cpu::coverage(&seen, 59.5, 10.5), 1.0);
        assert_eq!(cpu::coverage(&seen, 10.5, 10.5), 0.0);
        assert_eq!(whole.cut(Rect::new((200, 0).into(), (10, 10).into())), None);
        // The guard keeps both: a part far past it is brought to it, one within it is as it was.
        let (parts, _, _) = cut_to(&[seen], None, Rect::new((-500, -500).into(), (2000, 2000).into()));
        assert_eq!(parts, vec![seen]);
    }

    /// The filter's calls cannot be seen from here, so its source is read: a step makes no
    /// invalidate, which the card is handed as work of its own, and clears instead.
    #[test]
    fn a_filter_step_clears_and_does_not_invalidate() {
        let source = include_str!("blur.rs");
        let from = source.find("\nfn filter(").expect("the filter");
        let filter = &source[from..from + source[from..].find("\n}\n").expect("its end")];
        assert!(!filter.contains("InvalidateFramebuffer("), "the filter invalidates");
        assert!(filter.contains("gl.Clear(ffi::COLOR_BUFFER_BIT);"), "the filter does not clear");
    }

    /// Many rectangles that do not meet stay as they are; two that do become their union.
    #[test]
    fn each_pixel_once() {
        use std::io::Write as _;
        let at = |x: i32, y: i32, w: i32, h: i32| Rect::new((x, y).into(), (w, h).into());
        // Sides that touch do not meet.
        let grid: Vec<Rect> = (0..10_000).map(|i| at(i % 100 * 3, i / 100 * 3, 3, 3)).collect();
        let t = Instant::now();
        assert_eq!(once(grid.clone()), grid);
        let kept = t.elapsed();
        // The same with one more over them all: the union is their box, a row for each of theirs.
        let mut over = grid;
        over.push(at(0, 0, 300, 300));
        let t = Instant::now();
        assert_eq!(once(over).len(), 100);
        // (Not through `println!`, which a passing test keeps to itself.)
        let _ = writeln!(std::io::stderr(), "NOTE 10,000 rectangles that do not meet: {kept:?}; with one over them all: {:?}", t.elapsed());
        let two = vec![at(0, 0, 10, 10), at(5, 5, 10, 10)];
        let union = once(two);
        assert_eq!(union.iter().map(|r| r.size.w * r.size.h).sum::<i32>(), 175);
        assert!(apart(&union));
        // One that begins under another's end, in its columns, and one inside another.
        assert!(apart(&[at(0, 0, 10, 10), at(2, 10, 4, 4), at(10, 0, 5, 20)]));
        assert!(!apart(&[at(0, 0, 10, 10), at(20, 0, 5, 5), at(4, 4, 1, 1)]));
    }
}
