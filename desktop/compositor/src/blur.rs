//! The material's blur behind a surface (T530; docs/proposals/blur-behind.md):
//! what a surface marks through `rouge_material_v1` (material.rs) is drawn
//! over a blur of everything below it in the scene, its saturation raised.
//! The look is ours alone, one material (D226): `SIGMA_PT` and `SATURATION`.
//!
//! - **In the scene** a surface's material is one element (`MaterialElement`),
//!   placed right behind the surface (for a window, in front of its own
//!   shadow, which its backdrop leaves out: `skip`). It is built empty; the
//!   prepass (`prepass_gles`, `prepass_pixman`) gives each its picture in
//!   three steps: every material chosen is planned (`plan`); then the frame's
//!   decisions are taken at once by a pure function (schedule.rs: which are
//!   blurred, kept, owed or drawn without, which pictures go, and whether
//!   another frame is wanted); then the pictures are made, back to front.
//!   Nothing is stamped while the materials are walked.
//! - **Coverage**, one rule for both painters: a pixel's share of the
//!   material is 1 − Π(1 − cᵢ·o) over its parts, cᵢ a part's own coverage
//!   (its rounded rectangle) and o the window's rounded outline's (`outline`,
//!   kept apart from the parts). Straight edges are on whole pixels (the
//!   window's one rule, frames.rs, `edge`), so only the corners' curves give
//!   a share between 0 and 1: two parts side by side meet with no seam, and
//!   the rule does not depend on the parts' order. The parts' insides less
//!   their corners and the outline's (`inside`) have a share of 1: that is
//!   the material's opaque region; the rest of each part is drawn with the
//!   cut (`edges`).
//! - **Seen**: the parts, made disjoint, less what is opaque in front of it in
//!   the compositor's own stacking (the surface's own opaque pixels
//!   included), and less what is off the output. Nothing seen, nothing
//!   blurred. A material in front does not hide one behind it here (its
//!   picture is not made yet): more is blurred than is seen, never a wrong
//!   picture.
//! - **Kept**: each surface's blurred picture, with its own damage. It is made
//!   again only when what is behind it changed within its seen box and the
//!   blur's reach (`margin`): an element there new, gone, moved, or damaged
//!   there. The surface's own commits redraw the picture, never the blur. A
//!   material in front of another that did not blur after it sees the other's
//!   new picture in the next frame, which is asked for.
//! - **OpenGL ES**: the backdrop drawn into a picture of the box and its
//!   margin, then the dual filter (Bjørge, "Bandwidth-efficient rendering",
//!   SIGGRAPH 2015): `levels` halvings of five taps, as many doublings of
//!   eight, the last also saturating and cropping to the box; the picture
//!   drawn opaque inside and with the cut (each part's rounded rectangle and
//!   the outline's, the continuous corner) at the edges.
//! - **pixman**: the backdrop drawn the same way and read back; shrunk by box
//!   averages, blurred there, enlarged with bilinear sampling, saturated and
//!   given the coverage rule on the CPU (`cpu`), then drawn as it is. Such a
//!   picture is reused only with the same mask (`Mask`).
//! - **A move**: OpenGL ES blurs live. pixman chooses once, as the
//!   compositor's own grab starts moving a window, from the median of its
//!   last blurs (`FREEZE_OVER_MS`): live, or its picture kept as it was until
//!   the grab ends; then it is made again in the next frame (asked for at the
//!   release), with no fade. A client moving its own rectangles is never
//!   frozen. Each grab is a move of its own: a release and a new press
//!   within one frame do not carry the earlier choice over.
//! - **Bounds**, per output's pass (one cache each; this stage drives one
//!   output): at most `PLANNED_MAX` materials planned and `BLURS_MAX` blurred
//!   a frame, `AREA_OUTPUTS` outputs' worth of area read, in turns across
//!   clients (schedule.rs); at most `KEPT_OUTPUTS` outputs' worth of pixels
//!   held, the passes' scratch pictures included.

use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, Frame, ImportMem, Offscreen, Renderer, Texture,
            damage::OutputDamageTracker,
            element::{Element, Id, Kind, RenderElement, UnderlyingStorage},
            gles::{GlesRenderer, GlesTexProgram, GlesTexture, Uniform, UniformName, UniformType},
            pixman::{PixmanRenderer, PixmanTexture},
            utils::{CommitCounter, DamageBag, DamageSet, DamageSnapshot, OpaqueRegions},
        },
    },
    reexports::wayland_server::{
        Resource, Weak,
        backend::{ClientId, ObjectId},
        protocol::wl_surface::WlSurface,
    },
    utils::{Buffer as BufferCoords, Physical, Point, Rectangle, Scale, Size, Transform},
};

use crate::render::{BG, OutElem, OutElems};
use crate::schedule::{Candidate, Caps, Decision, Idle, Item, PLANNED_MAX, decide, select};

type Rect = Rectangle<i32, Physical>;

/// The blur's size, in points: a Gaussian's standard deviation, as the
/// renderer reads `backdrop-material`'s 30 (D226).
pub const SIGMA_PT: f64 = 30.0;
/// How far the backdrop's saturation is raised (D226), the W3C matrix in
/// straight sRGB with Rec. 709's weights, as the renderer applies it.
pub const SATURATION: f32 = 2.4;
/// The most opaque rectangles in front of a material that are taken away
/// from what is seen (past that it is blurred where it may be hidden: more
/// work, never a wrong picture).
const FRONT_MAX: usize = 64;
/// The most rectangles a material's seen part, and its inside, are made of.
/// Past it the seen part is its parts' box with nothing taken away, and the
/// inside is none (nothing claimed opaque, every part drawn with the cut):
/// more work, never a wrong picture.
const PIECES_MAX: usize = 64;
/// A kept picture not used for this long goes.
const KEEP: Duration = Duration::from_secs(1);
/// The most a frame blurs, in the area of the regions read, as outputs'
/// worth (schedule.rs, `Caps::budget`). One region is at most one output.
pub const AREA_OUTPUTS: i64 = 2;
/// The most the blur holds, as outputs' worth of pixels: its kept pictures
/// and its passes' scratch pictures together (the scratch's most is kept
/// aside first: `Caps::kept_max`). A material with no room for its picture
/// is drawn without it, and asks for no frame.
pub const KEPT_OUTPUTS: usize = 4;

/// The blur's standard deviation in pixels at a scale.
pub fn sigma_px(scale: f64) -> f64 {
    SIGMA_PT * scale
}

/// How far the blur reaches, in pixels: what is behind within this of the
/// box is part of its picture.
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
/// window's outline. Its rectangle, and the radius of each corner (top-left,
/// top-right, bottom-right, bottom-left), at most half its smaller side.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PxPart {
    pub rect: Rect,
    pub radii: [f32; 4],
}

impl PxPart {
    /// Its radii bounded by half its smaller side.
    pub fn new(rect: Rect, radii: [f32; 4]) -> PxPart {
        let m = rect.size.w.min(rect.size.h).max(0) as f32 / 2.0;
        PxPart { rect, radii: radii.map(|r| r.clamp(0.0, m)) }
    }

    /// The squares at its round corners where the curve is (1.25 times the
    /// radius, and the pixel beyond), within half its sides.
    pub fn squares(&self) -> Vec<Rect> {
        let Rectangle { loc, size } = self.rect;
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
    fn shifted(&self, d: Point<i32, Physical>) -> PxPart {
        PxPart { rect: shift(self.rect, d), radii: self.radii }
    }
}

fn shift(r: Rect, d: Point<i32, Physical>) -> Rect {
    Rectangle::new((r.loc.x.saturating_add(d.x), r.loc.y.saturating_add(d.y)).into(), r.size)
}

/// Rectangles made disjoint, the earlier kept whole; None past `PIECES_MAX`.
fn disjoint(rects: impl IntoIterator<Item = Rect>) -> Option<Vec<Rect>> {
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

/// A part cut to the outline's rectangle (its curve is the coverage rule's).
fn within(p: &PxPart, outline: Option<&PxPart>) -> Option<Rect> {
    match outline {
        Some(o) => p.rect.intersection(o.rect),
        None => (!p.rect.is_empty()).then_some(p.rect),
    }
}

/// Where the material's share is 1 (the coverage rule): each part's inside
/// less its corners, cut to the outline, less the outline's corners; disjoint.
/// None past `PIECES_MAX`.
pub fn inside(parts: &[PxPart], outline: Option<&PxPart>) -> Option<Vec<Rect>> {
    let pieces = parts.iter().flat_map(|p| within(p, outline).map(|r| Rectangle::subtract_rects_many([r], p.squares())).unwrap_or_default());
    let d = disjoint(pieces)?;
    let d = match outline {
        Some(o) => Rectangle::subtract_rects_many(d, o.squares()),
        None => d,
    };
    (d.len() <= PIECES_MAX).then_some(d)
}

/// Where each part is drawn with the cut: its corners' and the outline's
/// squares within it, less `inside`; with no inside (past the bound), all of
/// it. With `inside`, these cover the parts: a pixel of a part not in a
/// corner square is in the inside.
pub fn edges(parts: &[PxPart], outline: Option<&PxPart>, inside: Option<&[Rect]>) -> Vec<Vec<Rect>> {
    parts
        .iter()
        .map(|p| {
            let Some(r) = within(p, outline) else { return Vec::new() };
            let Some(inside) = inside else { return vec![r] };
            let mut squares = p.squares();
            if let Some(o) = outline {
                squares.extend(o.squares());
            }
            let near = disjoint(squares.iter().filter_map(|s| s.intersection(r))).unwrap_or_else(|| vec![r]);
            Rectangle::subtract_rects_many(near, inside.iter().copied())
        })
        .collect()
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
        if rect.is_empty() {
            continue;
        }
        out.push(PxPart::new(rect, [(p.radius as f64 * scale) as f32; 4]));
    }
    out
}

/// A surface's material in the scene: drawn behind the surface, from the
/// picture its prepass gives it.
pub struct MaterialElement<T> {
    key: ObjectId,
    client: Option<ClientId>,
    surface: Weak<WlSurface>,
    parts: Vec<PxPart>,
    /// The window's rounded outline, which cuts the parts (coverage rule).
    outline: Option<PxPart>,
    geo: Rect,
    id: Id,
    damage: DamageSnapshot<i32, Physical>,
    /// The blurred picture and where it is (the pass's pixels); none: not
    /// seen, or not given one this frame.
    tex: Option<(T, Rect)>,
    /// Where its share is 1, and where each part is drawn with the cut (the
    /// pass's pixels), and where it is opaque (relative to `geo`).
    inside: Vec<Rect>,
    edges: Vec<Vec<Rect>>,
    opaque: Vec<Rect>,
    /// How many elements right behind it are its window's own shadow: not
    /// in its backdrop (it is drawn in front of them, so that the shadow's
    /// slices, which reach under the window's edge, do not darken it).
    pub skip: usize,
    /// Its window is being moved or resized by the compositor's own grab
    /// (pixman's move rule): set where the scene is built, never by a client.
    pub grabbed: bool,
}

impl<T> MaterialElement<T> {
    /// A surface's material, cut by its window's outline when it has one,
    /// with nothing drawn until its prepass; None when it has none.
    pub fn new(surface: &WlSurface, parts: Vec<PxPart>, outline: Option<PxPart>) -> Option<MaterialElement<T>> {
        let first = parts.first()?.rect;
        let geo = parts.iter().fold(first, |b, p| b.merge(p.rect));
        let geo = match outline {
            Some(o) => geo.intersection(o.rect)?,
            None => geo,
        };
        Some(MaterialElement {
            key: surface.id(),
            client: surface.client().map(|c| c.id()),
            surface: surface.downgrade(),
            parts,
            outline,
            geo,
            id: Id::new(),
            damage: DamageSnapshot::empty(),
            tex: None,
            inside: Vec::new(),
            edges: Vec::new(),
            opaque: Vec::new(),
            skip: 0,
            grabbed: false,
        })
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
            .filter_map(|r| Rectangle::new((r.loc.x.saturating_sub(self.geo.loc.x), r.loc.y.saturating_sub(self.geo.loc.y)).into(), r.size).intersection(whole))
            .collect()
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        OpaqueRegions::from_slice(&self.opaque)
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
        // Each pixel once: the damage made disjoint (its box past the bound).
        let damage: Vec<Rect> = damage.iter().filter_map(|r| shift(*r, dst.loc).intersection(at)).collect();
        let Some(bbox) = damage.iter().copied().reduce(|a, b| a.merge(b)) else { return Ok(()) };
        let damage = disjoint(damage).unwrap_or_else(|| vec![bbox]);
        let clip = |v: &[Rect]| -> Vec<Rect> { v.iter().map(|r| shift(*r, d)).flat_map(|r| damage.iter().filter_map(move |x| x.intersection(r))).collect() };
        let inside = clip(&self.inside);
        let edges: Vec<(PxPart, Vec<Rect>)> = self.parts.iter().zip(&self.edges).map(|(p, e)| (p.shifted(d), clip(e))).filter(|(_, e)| !e.is_empty()).collect();
        let outline = self.outline.map(|o| o.shifted(d));
        R::draw_material(frame, tex, at, &damage, &inside, &edges, outline.as_ref())
    }

    fn underlying_storage(&self, _renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

/// How a renderer draws a material's picture: `tex` covers `at` (the pass's
/// pixels); `damage` is where to draw (disjoint, inside `at`), `inside` the
/// part of it whose share is 1, `edges` each part's rest with the part (the
/// coverage rule, with `outline`). All in the pass's pixels.
pub trait MaterialDraw: Renderer + Sized {
    fn draw_material(
        frame: &mut Self::Frame<'_, '_>,
        tex: &Self::TextureId,
        at: Rect,
        damage: &[Rect],
        inside: &[Rect],
        edges: &[(PxPart, Vec<Rect>)],
        outline: Option<&PxPart>,
    ) -> Result<(), Self::Error>;
}

/// pixman: the picture holds the coverage already (`cpu`), drawn as it is.
impl MaterialDraw for PixmanRenderer {
    fn draw_material(
        frame: &mut Self::Frame<'_, '_>,
        tex: &PixmanTexture,
        at: Rect,
        damage: &[Rect],
        _inside: &[Rect],
        _edges: &[(PxPart, Vec<Rect>)],
        _outline: Option<&PxPart>,
    ) -> Result<(), Self::Error> {
        let rel: Vec<Rect> = damage.iter().map(|r| shift(*r, Point::from((-at.loc.x, -at.loc.y)))).collect();
        let src = Rectangle::from_size((at.size.w as f64, at.size.h as f64).into());
        frame.render_texture_from_to(tex, src, at, &rel, &[], Transform::Normal, 1.0)
    }
}

/// OpenGL ES: the inside by the default program, opaque; each part's edges by
/// the cutting program (its share times the outline's, blended over: drawn
/// once a part, where parts overlap the shares combine as 1 − Π(1 − c)).
impl MaterialDraw for GlesRenderer {
    fn draw_material(
        frame: &mut Self::Frame<'_, '_>,
        tex: &GlesTexture,
        at: Rect,
        _damage: &[Rect],
        inside: &[Rect],
        edges: &[(PxPart, Vec<Rect>)],
        outline: Option<&PxPart>,
    ) -> Result<(), Self::Error> {
        let back = Point::<i32, Physical>::from((-at.loc.x, -at.loc.y));
        let rel = |v: &[Rect]| -> Vec<Rect> { v.iter().map(|r| shift(*r, back)).collect() };
        let src = Rectangle::from_size((at.size.w as f64, at.size.h as f64).into());
        if !inside.is_empty() {
            let i = rel(inside);
            frame.render_texture_from_to(tex, src, at, &i, &i, Transform::Normal, 1.0, None, &[])?;
        }
        if edges.is_empty() {
            return Ok(());
        }
        let programs = frame.egl_context().user_data().get::<Programs>().cloned();
        let to_px = crate::render::fragment_to_pixels(frame);
        let f = |r: Rect| [r.loc.x as f32, r.loc.y as f32, r.size.w as f32, r.size.h as f32];
        // No outline: a zero width says so to the program.
        let (orect, oradii) = outline.map_or(([0.0; 4], [0.0; 4]), |o| (f(o.rect), o.radii));
        for (p, e) in edges {
            let e = rel(e);
            match (&programs, to_px) {
                (Some(pr), Some(to_px)) => {
                    let uniforms = vec![
                        Uniform::new("to_px", smithay::backend::renderer::gles::UniformValue::Matrix3x3 { matrices: vec![to_px], transpose: false }),
                        Uniform::new("rect", f(p.rect)),
                        Uniform::new("radii", p.radii),
                        Uniform::new("orect", orect),
                        Uniform::new("oradii", oradii),
                    ];
                    frame.render_texture_from_to(tex, src, at, &e, &[], Transform::Normal, 1.0, Some(&pr.cut), &uniforms)?;
                }
                // No program: square corners rather than nothing.
                _ => frame.render_texture_from_to(tex, src, at, &e, &[], Transform::Normal, 1.0, None, &[])?,
            }
        }
        Ok(())
    }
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
        let g = self.inner.geometry(scale);
        Rectangle::new((g.loc.x.saturating_sub(self.by.x), g.loc.y.saturating_sub(self.by.y)).into(), g.size)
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
/// The blurs of one material that may fail in a row before it is drawn without and tried
/// no more until its size or the scale changes.
const FAILS_MAX: u32 = 3;
/// The least time between two lines of the log for failed blurs (the others counted).
const FAIL_SAID: Duration = Duration::from_secs(1);

/// The median of a window's last blurs' times; 0 when there are none.
fn median(times: &[f64]) -> f64 {
    let mut t = times.to_vec();
    t.sort_by(f64::total_cmp);
    t.get(t.len() / 2).copied().unwrap_or(0.0)
}

/// What a kept picture was made from, element by element: its id, its
/// commit, its place.
type Behind = Vec<(Id, CommitCounter, Rect)>;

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

/// What an element drew in a frame: a change of any is damage.
#[derive(Clone, PartialEq, Debug)]
struct Drawn {
    geo: Rect,
    parts: Vec<PxPart>,
    outline: Option<PxPart>,
    at: Rect,
    seen: Vec<Rect>,
    drew: bool,
}

/// One surface's material across frames: its element's id and damage, and
/// its kept picture.
struct Entry<T> {
    id: Id,
    surface: Weak<WlSurface>,
    /// When it was last in a frame (`KEEP`), and the frame it was last drawn
    /// in (which idle picture goes first) and last planned in (`select`).
    seen_at: Instant,
    used: u64,
    planned: Option<u64>,
    scale: f64,
    /// The box the picture covers, and (pixman) what its alpha was made from.
    at: Rect,
    mask: Option<Mask>,
    behind: Behind,
    tex: Option<T>,
    bytes: usize,
    bag: DamageBag<i32, Physical>,
    /// Its picture is a frozen one (`Cache::freeze`), from before a move.
    frozen: bool,
    /// Owed since this frame (schedule.rs): it goes first in the next frames.
    owed: Option<u64>,
    /// Its last blurs' times (ms), the newest last, at most `TIMES`.
    times: Vec<f64>,
    /// The choice for the move under way, made once as it starts: frozen
    /// (true) or live. None between moves.
    choice: Option<bool>,
    /// The grab the choice was made in (`Cache::move_no`).
    choice_move: u64,
    /// What its element drew in the last frame.
    drawn: Option<Drawn>,
    /// Its blurs failed in a row, and (past `FAILS_MAX`) the size and scale it was given up
    /// at: drawn without, not tried again until one of them changes.
    fails: u32,
    given_up: Option<(Size<i32, Physical>, f64)>,
}

impl<T> Entry<T> {
    fn new(surface: Weak<WlSurface>) -> Entry<T> {
        Entry {
            id: Id::new(),
            surface,
            seen_at: Instant::now(),
            used: 0,
            planned: None,
            scale: 0.0,
            at: Rectangle::default(),
            mask: None,
            behind: Vec::new(),
            tex: None,
            bytes: 0,
            bag: DamageBag::default(),
            frozen: false,
            owed: None,
            times: Vec::new(),
            choice: None,
            choice_move: 0,
            drawn: None,
            fails: 0,
            given_up: None,
        }
    }
}

/// The passes' pictures, kept for the next blur of the same size (OpenGL ES:
/// a chain of halvings; pixman: the backdrop's picture). Counted in
/// `KEPT_OUTPUTS`, and freed when no material is left.
#[derive(Default)]
pub struct Scratch {
    gles_chain: Option<(Size<i32, Physical>, Vec<GlesTexture>)>,
    pixman: Option<(Size<i32, Physical>, smithay::reexports::pixman::Image<'static, 'static>)>,
}

impl Scratch {
    fn bytes(&self) -> usize {
        let chain = self.gles_chain.as_ref().map_or(0, |(s, v)| chain_bytes(*s, v.len()));
        let pixman = self.pixman.as_ref().map_or(0, |(s, _)| picture_bytes(Rectangle::from_size(*s)));
        chain + pixman
    }
}

/// The materials across frames, by surface, and what the check reads of them.
pub struct Cache<T> {
    entries: HashMap<ObjectId, Entry<T>>,
    scratch: Scratch,
    /// Every seen material blurred again at the next prepass (the check's
    /// timing of a frame where everything behind moved).
    again: bool,
    /// pixman only (OpenGL ES is always live): while the compositor's grab
    /// moves a window, its picture may be kept as it was and made again once
    /// the grab ends. None: the rule, `FREEZE_OVER_MS`; Some: forced (the
    /// check's pictures of both forms).
    pub freeze: Option<bool>,
    /// A move or resize by the pointer is under way (`set_held`).
    held: bool,
    /// The grabs started so far: a choice made in an earlier grab is not
    /// this one's, even with no frame drawn between the two.
    move_no: u64,
    frame_no: u64,
    /// Another frame is wanted soon (schedule.rs's answer, or a grab's end).
    refresh: bool,
    /// The blur's programs could not be made: nothing is blurred, and the
    /// clients are told (state 0).
    pub failed: bool,
    /// The check's: every blur fails (`set_material`'s `fail`).
    pub fail: bool,
    /// The failed blurs' log: when it last said, and how many it has not said since.
    said: Option<Instant>,
    unsaid: u64,
    pub stats: Stats,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Cache {
            entries: HashMap::new(),
            scratch: Scratch::default(),
            again: false,
            freeze: None,
            held: false,
            move_no: 0,
            frame_no: 0,
            refresh: false,
            failed: false,
            fail: false,
            said: None,
            unsaid: 0,
            stats: Stats::default(),
        }
    }
}

/// For the control socket's `material`.
#[derive(Default, Clone, serde::Serialize)]
pub struct Stats {
    /// Blurs made since start.
    pub blurs: u64,
    /// Materials not planned in a frame for `PLANNED_MAX`, since start.
    pub over: u64,
    /// The last blur's time, in ms, and the last prepass's (all of its blurs).
    pub last_blur_ms: f64,
    pub last_prepass_ms: f64,
    /// Pictures kept, and the bytes they and the passes' scratch pictures hold.
    pub kept: usize,
    pub bytes: usize,
    /// The last prepass: materials in the scene, how many were planned, and
    /// how many of those were seen.
    pub materials: usize,
    pub planned: usize,
    pub seen: usize,
    /// Moves begun (pixman), by the choice made: frozen or live.
    pub moves_frozen: u64,
    pub moves_live: u64,
    /// Blurs put off (owed), and materials drawn without for the pictures'
    /// bound, since start.
    pub deferred: u64,
    pub without: u64,
    /// Blurs that failed, and materials given up after `FAILS_MAX` of them, since start.
    pub failed: u64,
    pub given_up: u64,
    #[serde(skip)]
    told_over: bool,
}

impl<T> Cache<T> {
    /// The next prepass blurs every seen material again, as if all that is
    /// behind had changed.
    pub fn blur_again(&mut self) {
        self.again = true;
    }

    /// Whether another frame is wanted since last asked (schedule.rs, or a
    /// grab's end): the caller draws again shortly.
    pub fn take_refresh(&mut self) -> bool {
        std::mem::take(&mut self.refresh)
    }

    /// Whether the compositor's grab moves or resizes a window, and how many
    /// grabs have started. At a grab's end one frame is asked: a picture kept
    /// frozen through the move is made again in it.
    pub fn set_held(&mut self, held: bool, move_no: u64) {
        if self.held && !held {
            self.refresh = true;
        }
        self.held = held;
        self.move_no = move_no;
    }

    /// The entries of surfaces gone or not in a frame for `KEEP`.
    fn sweep(&mut self) {
        let now = Instant::now();
        self.entries.retain(|_, e| e.surface.upgrade().is_ok() && now.duration_since(e.seen_at) < KEEP);
    }

    fn finish(&mut self, t0: Instant) {
        self.again = false;
        self.stats.kept = self.entries.values().filter(|e| e.tex.is_some()).count();
        self.stats.bytes = self.entries.values().map(|e| e.bytes).sum::<usize>() + self.scratch.bytes();
        self.stats.last_prepass_ms = t0.elapsed().as_secs_f64() * 1000.0;
    }
}

/// The bytes of a picture of `at`.
fn picture_bytes(at: Rect) -> usize {
    (at.size.w.max(0) as usize) * (at.size.h.max(0) as usize) * 4
}

fn chain_bytes(s: Size<i32, Physical>, levels: usize) -> usize {
    let (mut w, mut h, mut sum) = (s.w.max(1) as usize, s.h.max(1) as usize, 0usize);
    for _ in 0..levels {
        sum += w * h * 4;
        w = w.div_ceil(2);
        h = h.div_ceil(2);
    }
    sum
}

/// What a prepass needs to do for one material: where it is seen, the box
/// and region, and what is behind it.
struct Plan {
    seen: Vec<Rect>,
    at: Rect,
    region: Rect,
    behind: Behind,
}

/// One blur to make.
pub struct Job<'a> {
    pub region: Rect,
    pub at: Rect,
    pub seen: &'a [Rect],
    pub parts: &'a [PxPart],
    pub outline: Option<&'a PxPart>,
    pub inside: Option<&'a [Rect]>,
    pub scale: f64,
}

/// What is behind the material at `i` within `region`, as it is now.
fn behind_of<R>(elems: &[OutElem<R>], i: usize, region: Rect, scale: f64) -> Behind
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let sc = Scale::from(scale);
    elems[start(elems, i)..]
        .iter()
        .filter_map(|e| {
            let g = e.geometry(sc);
            g.overlaps(region).then(|| (e.id().clone(), e.current_commit(), g))
        })
        .collect()
}

/// The seen part of the material at `i`, and what is behind it (None: not
/// seen).
fn plan<R>(elems: &[OutElem<R>], i: usize, out: Rect, scale: f64) -> Option<Plan>
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let OutElems::Material(m) = &elems[i] else { return None };
    let sc = Scale::from(scale);
    let rects: Vec<Rect> = m.parts.iter().filter_map(|p| within(p, m.outline.as_ref())).filter_map(|r| r.intersection(out)).collect();
    let bbox = rects.iter().copied().reduce(|a, b| a.merge(b))?;
    // Each pixel once, whatever the client's rectangles overlap.
    let rects = disjoint(rects).unwrap_or_else(|| vec![bbox]);
    let mut front: Vec<Rect> = Vec::new();
    'front: for e in &elems[..i] {
        let g = e.geometry(sc);
        if !g.overlaps(bbox) {
            continue;
        }
        for o in e.opaque_regions(sc) {
            if let Some(o) = shift(o, g.loc).intersection(bbox) {
                if front.len() == FRONT_MAX {
                    break 'front;
                }
                front.push(o);
            }
        }
    }
    let seen = Rectangle::subtract_rects_many(rects.clone(), front);
    let seen = if seen.len() > PIECES_MAX { rects } else { seen };
    let at = seen.iter().copied().reduce(|a, b| a.merge(b))?;
    let m = margin(scale);
    let region = Rect::new(
        (at.loc.x.saturating_sub(m), at.loc.y.saturating_sub(m)).into(),
        (at.size.w.saturating_add(m.saturating_mul(2)), at.size.h.saturating_add(m.saturating_mul(2))).into(),
    )
    .intersection(out)?;
    let behind = behind_of(elems, i, region, scale);
    Some(Plan { seen, at, region, behind })
}

/// Whether what is behind changed within `region` since `was`.
fn changed<R>(elems: &[OutElem<R>], i: usize, was: &Behind, now: &Behind, region: Rect, scale: f64) -> bool
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let sc = Scale::from(scale);
    let rest = &elems[start(elems, i)..];
    changed_in(rest.iter().map(|e| e.id()), was, now, |k, since, g| {
        let local = shift(region, Point::from((g.loc.x.saturating_neg(), g.loc.y.saturating_neg())));
        rest[k].damage_since(sc, Some(since)).iter().any(|d| d.overlaps(local))
    })
}

/// `changed`'s rule over the ids of the elements behind, in the frame's order (`now` was
/// taken from them in that order): each id is looked at once at most, a cursor going
/// forward, however many of them committed. `damaged(k, since, geometry)`: whether the
/// element at `k` drew in the region since `since`.
fn changed_in<'a>(ids: impl Iterator<Item = &'a Id>, was: &Behind, now: &Behind, mut damaged: impl FnMut(usize, CommitCounter, Rect) -> bool) -> bool {
    if was.len() != now.len() {
        return true;
    }
    let mut ids = ids.enumerate();
    for ((wid, wc, wg), (nid, nc, ng)) in was.iter().zip(now) {
        if wid != nid || wg != ng {
            return true;
        }
        if wc != nc {
            let Some((k, _)) = ids.by_ref().find(|(_, id)| *id == nid) else { return true };
            if damaged(k, *wc, *ng) {
                return true;
            }
        }
    }
    false
}

/// Where the backdrop of the material at `i` starts in the frame's list:
/// past its own window's shadow.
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
fn opaque_of(inside: Option<&[Rect]>, seen: &[Rect], geo: Rect) -> Vec<Rect> {
    let Some(inside) = inside else { return Vec::new() };
    let back = Point::<i32, Physical>::from((geo.loc.x.saturating_neg(), geo.loc.y.saturating_neg()));
    let mut out = Vec::new();
    for a in inside {
        for s in seen {
            if let Some(o) = a.intersection(*s) {
                if out.len() == PIECES_MAX {
                    return Vec::new();
                }
                out.push(shift(o, back));
            }
        }
    }
    out
}

/// One material of the frame, as the prepass walks them.
struct Mat {
    i: usize,
    key: ObjectId,
    client: u32,
}

/// Gives every material of `elems` its picture (OpenGL ES), blurring again
/// what changed. `out`: the pass's pixels.
pub fn prepass_gles(r: &mut GlesRenderer, elems: &mut [OutElem<GlesRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<GlesTexture>) {
    if !elems.iter().any(|e| matches!(e, OutElems::Material(_))) {
        prepass(r, elems, scale, out, cache, false, 0, |_, _, _, _, _| Err("none".into()));
        return;
    }
    if !programs(r) {
        // Drawn without, and the clients told (state.rs, after the frame).
        cache.failed = true;
        return;
    }
    // The blur's taps read between texels.
    let _ = r.upscale_filter(smithay::backend::renderer::TextureFilter::Linear);
    let _ = r.downscale_filter(smithay::backend::renderer::TextureFilter::Linear);
    let (n, _) = levels(sigma_px(scale));
    let most = chain_bytes(out, n as usize + 1);
    prepass(r, elems, scale, out, cache, false, most, |r, scratch, behind, job, reuse| blur_gles(r, behind, job, &mut scratch.gles_chain, reuse));
}

/// Gives every material of `elems` its picture (pixman), as `prepass_gles`.
pub fn prepass_pixman(r: &mut PixmanRenderer, elems: &mut [OutElem<PixmanRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<PixmanTexture>) {
    let most = picture_bytes(Rectangle::from_size(out));
    prepass(r, elems, scale, out, cache, true, most, |r, scratch, behind, job, _| blur_pixman(r, behind, job, &mut scratch.pixman));
}

/// The prepass (the module's three steps). `masked`: the picture holds the
/// coverage (pixman: reused only with the same mask, and the move rule);
/// `scratch_most`: the most the passes' scratch pictures hold, kept aside
/// from the pictures' bound.
#[allow(clippy::too_many_arguments)]
fn prepass<R, F>(r: &mut R, elems: &mut [OutElem<R>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<R::TextureId>, masked: bool, scratch_most: usize, mut blur: F)
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
    F: FnMut(&mut R, &mut Scratch, &[OutElem<R>], &Job<'_>, Option<R::TextureId>) -> Result<R::TextureId, String>,
{
    let t0 = Instant::now();
    cache.frame_no += 1;
    let frame = cache.frame_no;
    cache.sweep();
    // Front to back.
    let mut mats: Vec<Mat> = Vec::new();
    let mut clients: HashMap<Option<ClientId>, u32> = HashMap::new();
    let mut cands: Vec<Candidate> = Vec::new();
    let now = Instant::now();
    for (i, e) in elems.iter_mut().enumerate() {
        let OutElems::Material(m) = e else { continue };
        // Its element as the last frame left it, so that what is in front of
        // it sees it as it was.
        let entry = cache.entries.entry(m.key.clone()).or_insert_with(|| Entry::new(m.surface.clone()));
        entry.seen_at = now;
        m.id = entry.id.clone();
        m.damage = entry.bag.snapshot();
        let next = clients.len() as u32;
        let client = *clients.entry(m.client.clone()).or_insert(next);
        cands.push(Candidate { client, planned: entry.planned });
        mats.push(Mat { i, key: m.key.clone(), client });
    }
    cache.stats.materials = mats.len();
    if mats.is_empty() {
        // No material left: the passes' scratch pictures go too.
        cache.scratch = Scratch::default();
        cache.stats.planned = 0;
        cache.stats.seen = 0;
        cache.finish(t0);
        return;
    }
    let out_rect = Rectangle::from_size(out);
    // 1. The materials planned (schedule.rs, `select`), and their plans.
    let chosen = select(&cands, PLANNED_MAX);
    let over = chosen.iter().filter(|c| !**c).count();
    if over > 0 {
        cache.stats.over += over as u64;
        if !cache.stats.told_over {
            cache.stats.told_over = true;
            tracing::warn!("material: more than {PLANNED_MAX} materials in a frame; the others are drawn without their blur, in turns");
        }
    }
    let plans: Vec<Option<Plan>> = mats.iter().zip(&chosen).map(|(m, c)| if *c { plan(elems, m.i, out_rect, scale) } else { None }).collect();
    // 2. What each needs, then the frame's decisions (schedule.rs, `decide`).
    let mut items: Vec<Item> = Vec::new();
    let mut item_of: Vec<Option<usize>> = vec![None; mats.len()];
    let mut masks: Vec<Option<Mask>> = vec![None; mats.len()];
    let (mut frozen_moves, mut live_moves) = (0u64, 0u64);
    for (k, m) in mats.iter().enumerate() {
        let (Some(p), OutElems::Material(el)) = (&plans[k], &elems[m.i]) else { continue };
        let Some(entry) = cache.entries.get_mut(&m.key) else { continue };
        // Given up at this size and scale: drawn without, asking nothing.
        if let Some(at) = entry.given_up {
            if at == (p.at.size, scale) {
                continue;
            }
            entry.given_up = None;
            entry.fails = 0;
        }
        let mask = masked.then(|| Mask::of(p.at, &el.parts, el.outline.as_ref(), &p.seen));
        let same = entry.tex.is_some() && entry.scale == scale && entry.at.size == p.at.size && (!masked || entry.mask == mask);
        let mut frozen = false;
        if masked {
            // The move rule: chosen once as the compositor's grab starts
            // moving it (a new grab is a new move, even with no frame
            // between the two), held while the grab holds.
            if entry.choice.is_some() && (entry.choice_move != cache.move_no || !el.grabbed) {
                entry.choice = None;
            }
            let moving = el.grabbed && same && entry.at.loc != p.at.loc;
            if moving && entry.choice.is_none() {
                entry.choice_move = cache.move_no;
                let f = cache.freeze.unwrap_or_else(|| median(&entry.times) > FREEZE_OVER_MS);
                entry.choice = Some(f);
                if f {
                    frozen_moves += 1;
                } else {
                    live_moves += 1;
                }
            }
            frozen = !cache.again && same && el.grabbed && entry.choice == Some(true);
        }
        let stale = cache.again
            || entry.tex.is_none()
            || entry.frozen
            || entry.scale != scale
            || entry.at != p.at
            || (masked && entry.mask != mask)
            || changed(elems, m.i, &entry.behind, &p.behind, p.region, scale);
        items.push(Item {
            client: m.client,
            area: i64::from(p.region.size.w) * i64::from(p.region.size.h),
            bytes: picture_bytes(p.at),
            stale,
            owed: entry.owed,
            pic: entry.bytes,
            reusable: same,
            frozen,
            behind: Vec::new(),
        });
        item_of[k] = Some(items.len() - 1);
        masks[k] = mask;
    }
    cache.stats.moves_frozen += frozen_moves;
    cache.stats.moves_live += live_moves;
    let item_by_id: HashMap<Id, usize> = mats.iter().zip(&item_of).filter_map(|(m, it)| it.map(|it| (elems[m.i].id().clone(), it))).collect();
    for (k, it) in item_of.iter().enumerate() {
        if let (Some(it), Some(p)) = (it, &plans[k]) {
            items[*it].behind = p.behind.iter().filter_map(|(id, _, _)| item_by_id.get(id).copied()).filter(|b| b != it).collect();
        }
    }
    let in_frame: HashSet<&ObjectId> = mats.iter().zip(&item_of).filter(|(_, it)| it.is_some()).map(|(m, _)| &m.key).collect();
    let idle_keys: Vec<ObjectId> = cache.entries.iter().filter(|(k, e)| e.tex.is_some() && !in_frame.contains(k)).map(|(k, _)| k.clone()).collect();
    let idle: Vec<Idle> = idle_keys.iter().filter_map(|k| cache.entries.get(k)).map(|e| Idle { bytes: e.bytes, used: e.used }).collect();
    let area = i64::from(out.w.max(0)) * i64::from(out.h.max(0));
    let caps = Caps { frame, budget: AREA_OUTPUTS * area, kept_max: (KEPT_OUTPUTS * picture_bytes(out_rect)).saturating_sub(scratch_most) };
    let o = decide(&items, &idle, caps);
    debug_assert!(o.held <= caps.kept_max && o.spent <= caps.budget);
    for (k, _) in &o.evicted {
        if let Some(e) = idle_keys.get(*k).and_then(|key| cache.entries.get_mut(key)) {
            e.tex = None;
            e.bytes = 0;
        }
    }
    // 3. The pictures made and the elements given them, back to front.
    let Cache { entries, scratch, stats, fail, said, unsaid, .. } = cache;
    let mut never_planned = false;
    for k in (0..mats.len()).rev() {
        let m = &mats[k];
        let OutElems::Material(el) = &elems[m.i] else { continue };
        let (parts, outline, geo) = (el.parts.clone(), el.outline, el.geo);
        let ins = inside(&parts, outline.as_ref());
        let Some(entry) = entries.get_mut(&m.key) else { continue };
        if chosen[k] {
            entry.planned = Some(frame);
        } else if entry.planned.is_none() {
            never_planned = true;
        }
        let mut made = false;
        match (item_of[k], &plans[k]) {
            (Some(it), Some(p)) => {
                entry.used = frame;
                match o.decisions[it] {
                    Decision::Blur => {
                        let reuse = entry.tex.take().filter(|_| items[it].reusable);
                        let job = Job { region: p.region, at: p.at, seen: &p.seen, parts: &parts, outline: outline.as_ref(), inside: ins.as_deref(), scale };
                        let t = Instant::now();
                        let res = if *fail { Err("made to fail by the check".into()) } else { blur(r, scratch, &elems[start(elems, m.i)..], &job, reuse) };
                        match res {
                            Ok(tex) => {
                                entry.fails = 0;
                                entry.bytes = picture_bytes(p.at);
                                entry.tex = Some(tex);
                                entry.at = p.at;
                                entry.scale = scale;
                                // As it is now: what behind was made again in
                                // this frame is in this picture.
                                entry.behind = behind_of(elems, m.i, p.region, scale);
                                entry.mask = masks[k].clone();
                                made = true;
                                stats.blurs += 1;
                                stats.last_blur_ms = t.elapsed().as_secs_f64() * 1000.0;
                                entry.times.push(stats.last_blur_ms);
                                if entry.times.len() > TIMES {
                                    entry.times.remove(0);
                                }
                            }
                            Err(e) => {
                                entry.tex = None;
                                entry.bytes = 0;
                                entry.fails += 1;
                                stats.failed += 1;
                                if entry.fails >= FAILS_MAX {
                                    entry.given_up = Some((p.at.size, scale));
                                    stats.given_up += 1;
                                }
                                *unsaid += 1;
                                let now = Instant::now();
                                if said.is_none_or(|t| now.duration_since(t) >= FAIL_SAID) {
                                    tracing::warn!("material: {unsaid} blur(s) could not be drawn since the last line: {e}");
                                    *said = Some(now);
                                    *unsaid = 0;
                                }
                            }
                        }
                        entry.owed = None;
                        entry.frozen = false;
                    }
                    Decision::Keep if items[it].frozen => {
                        entry.at = p.at;
                        entry.frozen = true;
                        entry.owed = None;
                    }
                    Decision::Keep => {
                        // Nothing behind changed where it is read: what changed
                        // elsewhere is taken as seen.
                        entry.behind = p.behind.clone();
                    }
                    Decision::Defer => {
                        if o.keeps[it] {
                            entry.at = p.at;
                        } else {
                            entry.tex = None;
                            entry.bytes = 0;
                        }
                        entry.owed.get_or_insert(frame);
                        stats.deferred += 1;
                    }
                    Decision::Without => {
                        entry.tex = None;
                        entry.bytes = 0;
                        entry.owed = None;
                        stats.without += 1;
                    }
                }
            }
            // Not planned, or not seen: drawn without, and no longer owed.
            _ => entry.owed = None,
        }
        let drew = item_of[k].is_some() && entry.tex.is_some();
        let seen = plans[k].as_ref().map(|p| p.seen.clone()).unwrap_or_default();
        let now_drawn = Drawn { geo, parts: parts.clone(), outline, at: entry.at, seen, drew };
        if made || entry.drawn.as_ref() != Some(&now_drawn) {
            let was = entry.drawn.as_ref().map_or(geo, |d| d.geo);
            entry.bag.add([was.merge(geo)]);
        }
        let opaque = if drew { opaque_of(ins.as_deref(), &now_drawn.seen, geo) } else { Vec::new() };
        let tex = if drew { entry.tex.clone().map(|t| (t, entry.at)) } else { None };
        let snap = entry.bag.snapshot();
        entry.drawn = Some(now_drawn);
        let edges = edges(&parts, outline.as_ref(), ins.as_deref());
        if let OutElems::Material(el) = &mut elems[m.i] {
            el.damage = snap;
            el.tex = tex;
            el.opaque = opaque;
            el.inside = ins.unwrap_or_default();
            el.edges = edges;
        }
    }
    stats.planned = chosen.iter().filter(|c| **c).count();
    stats.seen = items.len();
    cache.refresh |= o.again || never_planned;
    cache.finish(t0);
}

/// The backdrop behind a material drawn into a picture of `region`.
fn draw_behind<R>(r: &mut R, target: &mut R::Framebuffer<'_>, behind: &[OutElem<R>], region: Rect, scale: f64) -> Result<(), String>
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let sc = Scale::from(scale);
    let moved: Vec<Moved<'_, OutElem<R>>> = behind.iter().filter(|e| e.geometry(sc).overlaps(region)).map(|e| Moved { inner: e, by: region.loc }).collect();
    let mut dt = OutputDamageTracker::new(region.size, scale, Transform::Normal);
    dt.render_output(r, target, 0, &moved, BG).map_err(|e| format!("{e:?}"))?;
    Ok(())
}

/// The programs of the blur, compiled once into the renderer's context.
#[derive(Clone)]
struct Programs {
    down: GlesTexProgram,
    up: GlesTexProgram,
    last: GlesTexProgram,
    cut: GlesTexProgram,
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

/// The picture cut by the coverage rule (the module's): a part's share times
/// the outline's (none when `orect`'s width is 0), each render.rs's
/// continuous corner (`sd_continuous`) at its own radii.
const CUT: &str = r#"
uniform mat3 to_px;
uniform vec4 rect;
uniform vec4 radii;
uniform vec4 orect;
uniform vec4 oradii;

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
    float k = cover(px, rect, radii);
    if (orect.z > 0.0) {
        k *= cover(px, orect, oradii);
    }
    vec4 color = texture2D(tex, v_coords) * alpha * k;
"#;

/// Compile the blur's programs into the renderer's context, once; false if
/// they cannot be (materials are then drawn without their blur, logged once,
/// and the clients told: `Cache::failed`).
fn programs(r: &mut GlesRenderer) -> bool {
    if r.egl_context().user_data().get::<Programs>().is_some() {
        return true;
    }
    #[derive(Default)]
    struct Failed;
    if r.egl_context().user_data().get::<Failed>().is_some() {
        return false;
    }
    let off = || UniformName::new("off", UniformType::_2f);
    let made = (|| -> Result<Programs, String> {
        let down = r.compile_custom_texture_shader(shader(DOWN), &[off()]).map_err(|e| e.to_string())?;
        let up = r.compile_custom_texture_shader(shader(UP), &[off()]).map_err(|e| e.to_string())?;
        let last = r.compile_custom_texture_shader(shader(LAST), &[off(), UniformName::new("sat", UniformType::_1f)]).map_err(|e| e.to_string())?;
        let cut = r
            .compile_custom_texture_shader(
                shader(CUT),
                &[
                    UniformName::new("to_px", UniformType::Matrix3x3),
                    UniformName::new("rect", UniformType::_4f),
                    UniformName::new("radii", UniformType::_4f),
                    UniformName::new("orect", UniformType::_4f),
                    UniformName::new("oradii", UniformType::_4f),
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(Programs { down, up, last, cut })
    })();
    match made {
        Ok(p) => {
            r.egl_context().user_data().insert_if_missing(|| p);
            true
        }
        Err(e) => {
            tracing::warn!("material: the blur's shaders could not be compiled ({e}); materials are drawn without their blur, and the clients are told");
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

/// One pass of the filter: `src` (its part `from`, in its texels) drawn
/// into the whole of `dst` with `program`, opaque.
fn pass(r: &mut GlesRenderer, src: &GlesTexture, from: Rectangle<f64, BufferCoords>, dst: &mut GlesTexture, program: &GlesTexProgram, uniforms: Vec<Uniform<'static>>) -> Result<(), String> {
    let size: Size<i32, Physical> = (dst.size().w, dst.size().h).into();
    let mut target = r.bind(dst).map_err(|e| format!("{e:?}"))?;
    let mut frame = r.render(&mut target, size, Transform::Normal).map_err(|e| format!("{e:?}"))?;
    let all = [Rectangle::from_size(size)];
    let res = frame.render_texture_from_to(src, from, Rectangle::from_size(size), &all, &all, Transform::Normal, 1.0, Some(program), &uniforms);
    res.map_err(|e| format!("{e:?}"))?;
    let _ = frame.finish().map_err(|e| format!("{e:?}"))?;
    Ok(())
}

/// The blur of what is behind (`behind`, front to back) within `region`,
/// cropped to `at`, saturated (OpenGL ES).
fn blur_gles(
    r: &mut GlesRenderer,
    behind: &[OutElem<GlesRenderer>],
    job: &Job<'_>,
    chain: &mut Option<(Size<i32, Physical>, Vec<GlesTexture>)>,
    reuse: Option<GlesTexture>,
) -> Result<GlesTexture, String> {
    let (region, at, scale) = (job.region, job.at, job.scale);
    let p = r.egl_context().user_data().get::<Programs>().cloned().ok_or("no programs")?;
    let (n, o) = levels(sigma_px(scale));
    let size = region.size;
    let buffer = |s: Size<i32, Physical>| -> Size<i32, BufferCoords> { (s.w, s.h).into() };
    if chain.as_ref().is_none_or(|(s, v)| *s != size || v.len() != n as usize + 1) {
        *chain = None;
        let mut v = Vec::with_capacity(n as usize + 1);
        for k in 0..=n {
            v.push(Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, buffer(halved(size, k))).map_err(|e| format!("{e:?}"))?);
        }
        *chain = Some((size, v));
    }
    let levels = &mut chain.as_mut().ok_or("no chain")?.1;
    {
        let mut target = r.bind(&mut levels[0]).map_err(|e| format!("{e:?}"))?;
        draw_behind::<GlesRenderer>(r, &mut target, behind, region, scale)?;
    }
    let whole = |t: &GlesTexture| Rectangle::<f64, BufferCoords>::from_size((t.size().w as f64, t.size().h as f64).into());
    let off = |t: &GlesTexture, o: f32| [o / t.size().w as f32, o / t.size().h as f32];
    for k in 1..=n as usize {
        let (a, b) = levels.split_at_mut(k);
        let src = &a[k - 1];
        pass(r, src, whole(src), &mut b[0], &p.down, vec![Uniform::new("off", off(src, o))])?;
    }
    for k in (1..n as usize).rev() {
        let (a, b) = levels.split_at_mut(k + 1);
        let src = &b[0];
        pass(r, src, whole(src), &mut a[k], &p.up, vec![Uniform::new("off", off(src, o / 2.0))])?;
    }
    // The last doubling, from the first halving's texels of the box, into
    // the box's own picture.
    let mut out = match reuse {
        Some(t) => t,
        None => Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, buffer(at.size)).map_err(|e| format!("{e:?}"))?,
    };
    let src = &levels[n.min(1) as usize];
    let k = (size.w as f64 / src.size().w as f64, size.h as f64 / src.size().h as f64);
    let from = Rectangle::<f64, BufferCoords>::new(
        (at.loc.x.saturating_sub(region.loc.x) as f64 / k.0, at.loc.y.saturating_sub(region.loc.y) as f64 / k.1).into(),
        (at.size.w as f64 / k.0, at.size.h as f64 / k.1).into(),
    );
    pass(r, src, from, &mut out, &p.last, vec![Uniform::new("off", off(src, o / 2.0)), Uniform::new("sat", SATURATION)])?;
    Ok(out)
}

/// The blur of what is behind within the job's region, made on the CPU
/// (`cpu`), cropped to its box and given the coverage rule where it is seen.
fn blur_pixman(
    r: &mut PixmanRenderer,
    behind: &[OutElem<PixmanRenderer>],
    job: &Job<'_>,
    scratch: &mut Option<(Size<i32, Physical>, smithay::reexports::pixman::Image<'static, 'static>)>,
) -> Result<PixmanTexture, String> {
    let (region, at) = (job.region, job.at);
    let size = region.size;
    if scratch.as_ref().is_none_or(|(s, _)| *s != size) {
        *scratch = None;
        let img = Offscreen::<smithay::reexports::pixman::Image<'static, 'static>>::create_buffer(r, Fourcc::Abgr8888, (size.w, size.h).into())
            .map_err(|e| format!("{e:?}"))?;
        *scratch = Some((size, img));
    }
    let img = &mut scratch.as_mut().ok_or("no scratch")?.1;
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
    let pic = cpu::blur(&px, size.w as usize, size.h as usize, sigma_px(job.scale), SATURATION, shift(at, back), &rel(job.seen), &cover);
    r.import_memory(&pic, Fourcc::Abgr8888, (at.size.w, at.size.h).into(), false).map_err(|e| format!("{e:?}"))
}

/// The blur on the CPU, for pixman: plain functions over RGBA8 rows.
pub mod cpu {
    use super::{PxPart, Rect};
    use smithay::utils::Rectangle;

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

    /// How much of the pixel centered at (x, y) a part covers.
    fn coverage(p: &PxPart, x: f32, y: f32) -> f32 {
        let r = p.rect;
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

    /// The coverage rule (the module's): the parts, the outline, and where
    /// the share is 1 (`super::inside`).
    pub struct Cover<'a> {
        pub parts: &'a [PxPart],
        pub outline: Option<&'a PxPart>,
        pub inside: Option<&'a [Rect]>,
    }

    impl Cover<'_> {
        /// The share of the pixel centered at (x, y): 1 − Π(1 − cᵢ·o).
        pub fn share(&self, x: f32, y: f32) -> f32 {
            let o = self.outline.map_or(1.0, |o| coverage(o, x, y));
            if o <= 0.0 {
                return 0.0;
            }
            let mut miss = 1.0f32;
            for p in self.parts {
                let c = coverage(p, x, y);
                if c > 0.0 {
                    miss *= 1.0 - c * o;
                }
            }
            1.0 - miss
        }
    }

    /// The blurred, saturated picture of `at` (inside the source's
    /// `w`×`h` RGBA8 rows), as premultiplied RGBA8 rows of `at`'s size: its
    /// share (`cover`) where it is seen, transparent elsewhere. All
    /// rectangles in the source's pixels; `seen` disjoint.
    #[allow(clippy::too_many_arguments)]
    pub fn blur(src: &[u8], w: usize, h: usize, sigma: f64, sat: f32, at: Rect, seen: &[Rect], cover: &Cover<'_>) -> Vec<u8> {
        let (aw, ah) = (at.size.w.max(0) as usize, at.size.h.max(0) as usize);
        let mut out = vec![0u8; aw * ah * 4];
        if w == 0 || h == 0 || src.len() < w * h * 4 {
            return out;
        }
        // Shrunk by box averages.
        let d = factor(sigma);
        let (sw, sh) = (w.div_ceil(d), h.div_ceil(d));
        let mut small = vec![[0f32; 3]; sw * sh];
        let mut count = vec![0f32; sw * sh];
        for y in 0..h {
            let row = &src[y * w * 4..(y + 1) * w * 4];
            let sy = y / d;
            for x in 0..w {
                let i = sy * sw + x / d;
                let p = &row[x * 4..x * 4 + 4];
                small[i][0] += p[0] as f32;
                small[i][1] += p[1] as f32;
                small[i][2] += p[2] as f32;
                count[i] += 1.0;
            }
        }
        for (s, c) in small.iter_mut().zip(&count) {
            let c = c.max(1.0) * 255.0;
            *s = [s[0] / c, s[1] / c, s[2] / c];
        }
        // What is left to blur, once the averaging (a box of d) and the
        // bilinear enlargement (a tent of d) have taken their share.
        let df = d as f64;
        let rest = (sigma * sigma - (df * df - 1.0) / 12.0 - df * df / 6.0).max(0.0).sqrt() / df;
        gauss(&mut small, sw, sh, rest);
        // Enlarged, saturated and given its share, where seen.
        let sample = |fx: f32, fy: f32| -> [f32; 3] {
            let u = (fx / d as f32 - 0.5).clamp(0.0, (sw - 1) as f32);
            let v = (fy / d as f32 - 0.5).clamp(0.0, (sh - 1) as f32);
            let (x0, y0) = (u.floor() as usize, v.floor() as usize);
            let (x1, y1) = ((x0 + 1).min(sw - 1), (y0 + 1).min(sh - 1));
            let (tx, ty) = (u - x0 as f32, v - y0 as f32);
            let g = |x: usize, y: usize| small[y * sw + x];
            let (a, b, c, e) = (g(x0, y0), g(x1, y0), g(x0, y1), g(x1, y1));
            let mut o = [0f32; 3];
            for k in 0..3 {
                o[k] = (a[k] * (1.0 - tx) + b[k] * tx) * (1.0 - ty) + (c[k] * (1.0 - tx) + e[k] * tx) * ty;
            }
            o
        };
        let mut paint = |x: i32, y: i32, cov: f32| {
            let c = sample(x as f32 + 0.5, y as f32 + 0.5);
            let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
            let i = (((y - at.loc.y) as usize) * aw + (x - at.loc.x) as usize) * 4;
            for k in 0..3 {
                let v = (l + (c[k] - l) * sat).clamp(0.0, 1.0);
                out[i + k] = (v * cov * 255.0 + 0.5) as u8;
            }
            out[i + 3] = (cov * 255.0 + 0.5) as u8;
        };
        for s in seen {
            let Some(s) = s.intersection(at) else { continue };
            // Where the share is 1 at once; the rest (the corners) by the rule.
            let (whole, rest): (Vec<Rect>, Vec<Rect>) = match cover.inside {
                Some(ins) => (ins.iter().filter_map(|i| i.intersection(s)).collect(), Rectangle::subtract_rects_many([s], ins.iter().copied())),
                None => (Vec::new(), vec![s]),
            };
            for r in whole {
                for y in r.loc.y..r.loc.y + r.size.h {
                    for x in r.loc.x..r.loc.x + r.size.w {
                        paint(x, y, 1.0);
                    }
                }
            }
            for r in rest {
                for y in r.loc.y..r.loc.y + r.size.h {
                    for x in r.loc.x..r.loc.x + r.size.w {
                        let cov = cover.share(x as f32 + 0.5, y as f32 + 0.5);
                        if cov > 0.0 {
                            paint(x, y, cov);
                        }
                    }
                }
            }
        }
        out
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
            let out = blur(&src, w, h, 16.0, 1.0, at, &[at], &Cover { parts: &parts, outline: None, inside: ins.as_deref() });
            let px = |x: usize, y: usize| out[(y * w + x) * 4];
            assert!(px(128, 128) > 150, "the center stays bright: {}", px(128, 128));
            // One deviation outside the square's edge: lit, but less.
            assert!(px(128, 176) > 10 && px(128, 176) < px(128, 128));
            // The corner, cut.
            assert_eq!(out[3], 0);
            assert_eq!(out[(128 * w + 128) * 4 + 3], 255);
        }

        #[test]
        fn saturation_keeps_grays() {
            let src = vec![128u8; 64 * 64 * 4];
            let at = rect(0, 0, 64, 64);
            let parts = [PxPart::new(at, [0.0; 4])];
            let out = blur(&src, 64, 64, 8.0, 2.4, at, &[at], &Cover { parts: &parts, outline: None, inside: None });
            assert!(out.chunks(4).all(|p| (p[0] as i32 - 128).abs() <= 1 && p[0] == p[1] && p[1] == p[2] && p[3] == 255));
        }

        /// The coordinator's case: two parts side by side show no seam (the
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
        let was: Behind = ids.iter().map(|id| (id.clone(), CommitCounter::default(), g)).collect();
        let mut later = CommitCounter::default();
        later.increment();
        let now: Behind = ids.iter().map(|id| (id.clone(), later, g)).collect();
        let mut count = 0;
        let changed = changed_in(ids.iter().inspect(|_| count += 1), &was, &now, |_, _, _| false);
        assert!(!changed);
        count
    }

    #[test]
    fn what_changed_behind_is_one_walk_of_the_elements() {
        // Fifty committing surfaces behind one material, then five hundred: ten times the
        // looks, not a hundred (one look each).
        let (few, many) = (looked_at(50), looked_at(500));
        assert_eq!((few, many), (50, 500));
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

    /// Reader one's F1 and reader two's C2 (the opaque region agrees with
    /// what is drawn): over random parts and outlines, every pixel of `inside`
    /// has a share of 1, and every pixel of a part within the outline's
    /// rectangle is in `inside` or in one of the `edges` (the cut draws it).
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
            let outline = (next(2) == 0).then(|| PxPart::new(Rect::new((next(10), next(10)).into(), (60 + next(60), 60 + next(60)).into()), [next(30) as f32; 4]));
            let ins = inside(&parts, outline.as_ref());
            let eds = edges(&parts, outline.as_ref(), ins.as_deref());
            let c = cpu::Cover { parts: &parts, outline: outline.as_ref(), inside: ins.as_deref() };
            let has = |v: &[Rect], x: i32, y: i32| v.iter().any(|r| r.contains((x, y)));
            for y in 0..140 {
                for x in 0..140 {
                    let in_part = parts.iter().filter_map(|p| within(p, outline.as_ref())).any(|r| r.contains((x, y)));
                    let inner = ins.as_deref().is_some_and(|i| has(i, x, y));
                    if inner {
                        assert_eq!(c.share(x as f32 + 0.5, y as f32 + 0.5), 1.0, "({x}, {y}) inside");
                    }
                    if in_part {
                        assert!(inner || eds.iter().any(|e| has(e, x, y)), "({x}, {y}) drawn by nothing");
                    }
                }
            }
        }
    }
}
