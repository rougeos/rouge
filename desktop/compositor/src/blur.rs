//! The material's blur behind a surface (T530; docs/proposals/blur-behind.md):
//! what a surface marks through `rouge_material_v1` (material.rs) is drawn
//! over a blur of everything below it in the scene, its saturation raised.
//! The look is ours alone, one material (D226): `SIGMA_PT` and `SATURATION`.
//!
//! - **In the scene** a surface's material is one element (`MaterialElement`),
//!   placed right behind the surface (for a window, in front of its own
//!   shadow, which its backdrop leaves out: `skip`). It is built empty;
//!   before the pass (`prepass_gles`, `prepass_pixman`), back to front, each
//!   is given its blurred picture.
//! - **Seen**: the parts of a material, less what is opaque in front of it in
//!   the compositor's own stacking (the surface's own opaque pixels
//!   included), and less what is off the output. Nothing seen, nothing
//!   blurred. At most `BLURS_MAX` are blurred a frame; past that, drawn
//!   without (one log line).
//! - **Kept**: each surface's blurred picture, with its own damage. It is made
//!   again only when what is behind it changed within its seen box and the
//!   blur's reach (`margin`): an element there new, gone, moved, or damaged
//!   there. The surface's own commits redraw the picture, never the blur.
//! - **OpenGL ES**: the backdrop drawn into a picture of the box and its
//!   margin, then the dual filter (Bjørge, "Bandwidth-efficient rendering",
//!   SIGGRAPH 2015): `levels` halvings of five taps, as many doublings of
//!   eight, the last also saturating and cropping to the box; the picture
//!   drawn cut to each part's rounded rectangle (the continuous corner).
//! - **pixman**: the backdrop drawn the same way and read back; shrunk by box
//!   averages, blurred there, enlarged with bilinear sampling, saturated and
//!   cut to the parts on the CPU (`cpu`), then drawn as it is.
//! - **A move**: OpenGL ES blurs live. pixman chooses once, as a window's
//!   move starts, from the median of its last blurs (`FREEZE_OVER_MS`):
//!   live, or its picture kept as it was until the move ends (the box
//!   stops and no pointer grab holds it); then it is made again in the next
//!   frame, with no fade. Each grab is a move of its own: a release and a
//!   new press within one frame do not carry the earlier choice over.

use std::{
    collections::HashMap,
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
    reexports::wayland_server::{Resource, Weak, backend::ObjectId, protocol::wl_surface::WlSurface},
    utils::{Buffer as BufferCoords, Physical, Point, Rectangle, Scale, Size, Transform},
};

use crate::render::{BG, OutElem, OutElems};

/// The blur's size, in points: a Gaussian's standard deviation, as the
/// renderer reads `backdrop-material`'s 30 (D226).
pub const SIGMA_PT: f64 = 30.0;
/// How far the backdrop's saturation is raised (D226), the W3C matrix in
/// straight sRGB with Rec. 709's weights, as the renderer applies it.
pub const SATURATION: f32 = 2.4;
/// The most materials blurred in a frame.
pub const BLURS_MAX: usize = 32;
/// The most opaque rectangles in front of a material that are taken away
/// from what is seen (past that it is blurred where it may be hidden: more
/// work, never a wrong picture).
const FRONT_MAX: usize = 64;
/// A kept picture not used for this long goes.
const KEEP: Duration = Duration::from_secs(1);
/// The most a frame blurs, in the area of the regions read, as outputs'
/// worth: what any number of materials, from any number of clients, costs
/// a frame. Past it a material keeps its last picture (moved with it) or,
/// with none, is drawn without; it is owed. The owed go first in the next
/// frames, the longest owed first, as far as the budget goes: so however a
/// client keeps changing what is behind its own materials, another's owed
/// blur is served within as many frames as the owed area ahead of it takes
/// budgets. One blur always goes ahead, so a material larger than the budget
/// still gets its picture.
pub const AREA_OUTPUTS: i64 = 2;
/// The most the kept pictures hold, all materials together, as outputs'
/// worth of pixels. Past it the pictures of materials not in this frame go
/// first, oldest first; then a material is drawn without its blur, and
/// waits, asking for no frame, until a kept picture can give way to it (one
/// not used in a frame, or of a surface gone): so materials past the bound
/// cost no frames while nothing changes.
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

/// One part of a material in the pass's pixels: its rectangle and the
/// radius of each corner (top-left, top-right, bottom-right, bottom-left).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PxPart {
    pub rect: Rectangle<i32, Physical>,
    pub radii: [f32; 4],
}

impl PxPart {
    /// The squares at its round corners where the curve is (1.25 times the
    /// radius, and the pixel beyond), within half its sides.
    pub fn squares(&self) -> Vec<Rectangle<i32, Physical>> {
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
}

/// Where a surface's material is, in the pass's pixels: its parts as the
/// client set them (material.rs), clipped to the surface's size, placed from
/// the surface's origin pixel by the window's one rule (frames.rs, `edge`),
/// and cut by the window's rounded outline when it has one (`outline`: its
/// rectangle in the pass's pixels and each corner's radius).
pub fn parts_px(surface: &WlSurface, origin: Point<i32, Physical>, scale: f64, outline: Option<(Rectangle<i32, Physical>, [f32; 4])>) -> Vec<PxPart> {
    let Some(parts) = crate::material::rects_of(surface) else { return Vec::new() };
    let size = smithay::backend::renderer::utils::with_renderer_surface_state(surface, |s| s.view().map(|v| v.dst)).flatten();
    let Some(size) = size else { return Vec::new() };
    let e = |v: i64| crate::frames::edge(v, scale);
    let mut out = Vec::new();
    for p in parts.iter().filter_map(|p| p.within(size.w as i64, size.h as i64)) {
        let (x0, y0) = (origin.x.saturating_add(e(p.x0)), origin.y.saturating_add(e(p.y0)));
        let (x1, y1) = (origin.x.saturating_add(e(p.x1)), origin.y.saturating_add(e(p.y1)));
        let mut rect = Rectangle::<i32, Physical>::new((x0, y0).into(), (x1.saturating_sub(x0), y1.saturating_sub(y0)).into());
        let r = (p.radius as f64 * scale) as f32;
        let mut radii = [r; 4];
        if let Some((o, oradii)) = outline {
            let Some(cut) = rect.intersection(o) else { continue };
            rect = cut;
            // A corner of the part on the outline's corner takes the larger
            // of the two radii.
            let (rx0, ry0, rx1, ry1) = (rect.loc.x, rect.loc.y, rect.loc.x + rect.size.w, rect.loc.y + rect.size.h);
            let (ox0, oy0, ox1, oy1) = (o.loc.x, o.loc.y, o.loc.x + o.size.w, o.loc.y + o.size.h);
            let on = [rx0 == ox0 && ry0 == oy0, rx1 == ox1 && ry0 == oy0, rx1 == ox1 && ry1 == oy1, rx0 == ox0 && ry1 == oy1];
            for i in 0..4 {
                if on[i] {
                    radii[i] = radii[i].max(oradii[i]);
                }
            }
        }
        if rect.is_empty() {
            continue;
        }
        let m = rect.size.w.min(rect.size.h) as f32 / 2.0;
        out.push(PxPart { rect, radii: radii.map(|r| r.min(m)) });
    }
    out
}

/// A surface's material in the scene: drawn behind the surface, from the
/// picture its prepass gives it.
pub struct MaterialElement<T> {
    key: ObjectId,
    surface: Weak<WlSurface>,
    parts: Vec<PxPart>,
    geo: Rectangle<i32, Physical>,
    id: Id,
    damage: DamageSnapshot<i32, Physical>,
    /// The blurred picture and where it is (the pass's pixels); none: not
    /// seen, or over the bound.
    tex: Option<(T, Rectangle<i32, Physical>)>,
    /// Where it is opaque, relative to `geo`.
    opaque: Vec<Rectangle<i32, Physical>>,
    /// How many elements right behind it are its window's own shadow: not
    /// in its backdrop (it is drawn in front of them, so that the shadow's
    /// slices, which reach under the window's edge, do not darken it).
    pub skip: usize,
}

impl<T> MaterialElement<T> {
    /// A surface's material, with nothing drawn until its prepass; None when
    /// it has none.
    pub fn new(surface: &WlSurface, parts: Vec<PxPart>) -> Option<MaterialElement<T>> {
        let first = parts.first()?.rect;
        let geo = parts.iter().fold(first, |b, p| b.merge(p.rect));
        Some(MaterialElement {
            key: surface.id(),
            surface: surface.downgrade(),
            parts,
            geo,
            id: Id::new(),
            damage: DamageSnapshot::empty(),
            tex: None,
            opaque: Vec::new(),
            skip: 0,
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

    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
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
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        _opaque_regions: &[Rectangle<i32, Physical>],
        _cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), R::Error> {
        let Some((tex, at)) = &self.tex else { return Ok(()) };
        // From the element's own place to the pass's (a picture of the
        // backdrop is drawn moved: `Moved`).
        let d = Point::<i32, Physical>::from((dst.loc.x - self.geo.loc.x, dst.loc.y - self.geo.loc.y));
        let shift = |r: Rectangle<i32, Physical>| Rectangle::new((r.loc.x + d.x, r.loc.y + d.y).into(), r.size);
        let at = shift(*at);
        let damage: Vec<Rectangle<i32, Physical>> = damage.iter().map(|r| Rectangle::new((r.loc.x + dst.loc.x, r.loc.y + dst.loc.y).into(), r.size)).collect();
        let mut done: Vec<Rectangle<i32, Physical>> = Vec::new();
        for p in &self.parts {
            let p = PxPart { rect: shift(p.rect), radii: p.radii };
            let Some(area) = p.rect.intersection(at) else { continue };
            // Each pixel once, where parts overlap.
            let mine: Vec<Rectangle<i32, Physical>> = damage.iter().filter_map(|r| r.intersection(area)).collect();
            let mine = Rectangle::subtract_rects_many(mine, done.iter().copied());
            done.push(p.rect);
            if mine.is_empty() {
                continue;
            }
            R::draw_material(frame, tex, at, &p, &mine)?;
        }
        Ok(())
    }

    fn underlying_storage(&self, _renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

/// How a renderer draws a material's picture: `tex` covers `at` (the pass's
/// pixels), drawn in `damage` (the pass's pixels, inside the part) cut to the
/// part's rounded rectangle.
pub trait MaterialDraw: Renderer + Sized {
    fn draw_material(
        frame: &mut Self::Frame<'_, '_>,
        tex: &Self::TextureId,
        at: Rectangle<i32, Physical>,
        part: &PxPart,
        damage: &[Rectangle<i32, Physical>],
    ) -> Result<(), Self::Error>;
}

/// pixman: the picture holds the cut already (`cpu`), drawn as it is.
impl MaterialDraw for PixmanRenderer {
    fn draw_material(
        frame: &mut Self::Frame<'_, '_>,
        tex: &PixmanTexture,
        at: Rectangle<i32, Physical>,
        _part: &PxPart,
        damage: &[Rectangle<i32, Physical>],
    ) -> Result<(), Self::Error> {
        let rel: Vec<Rectangle<i32, Physical>> = damage.iter().map(|r| Rectangle::new((r.loc.x - at.loc.x, r.loc.y - at.loc.y).into(), r.size)).collect();
        let src = Rectangle::from_size((at.size.w as f64, at.size.h as f64).into());
        frame.render_texture_from_to(tex, src, at, &rel, &[], Transform::Normal, 1.0)
    }
}

/// OpenGL ES: inside the part's corner squares by the cutting program, the
/// rest by the default one, opaque.
impl MaterialDraw for GlesRenderer {
    fn draw_material(
        frame: &mut Self::Frame<'_, '_>,
        tex: &GlesTexture,
        at: Rectangle<i32, Physical>,
        part: &PxPart,
        damage: &[Rectangle<i32, Physical>],
    ) -> Result<(), Self::Error> {
        let rel = |v: &[Rectangle<i32, Physical>]| -> Vec<Rectangle<i32, Physical>> {
            v.iter().map(|r| Rectangle::new((r.loc.x - at.loc.x, r.loc.y - at.loc.y).into(), r.size)).collect()
        };
        let src = Rectangle::from_size((at.size.w as f64, at.size.h as f64).into());
        let squares = part.squares();
        let outside = Rectangle::subtract_rects_many(damage.iter().copied(), squares.iter().copied());
        if !outside.is_empty() {
            let o = rel(&outside);
            frame.render_texture_from_to(tex, src, at, &o, &o, Transform::Normal, 1.0, None, &[])?;
        }
        let inside: Vec<Rectangle<i32, Physical>> = damage.iter().flat_map(|d| squares.iter().filter_map(move |s| d.intersection(*s))).collect();
        if inside.is_empty() {
            return Ok(());
        }
        let programs = frame.egl_context().user_data().get::<Programs>().cloned();
        let to_px = crate::render::fragment_to_pixels(frame);
        let (Some(p), Some(to_px)) = (programs, to_px) else {
            // No program: square corners rather than nothing.
            let i = rel(&inside);
            return frame.render_texture_from_to(tex, src, at, &i, &[], Transform::Normal, 1.0, None, &[]);
        };
        let r = part.rect;
        let uniforms = vec![
            Uniform::new("to_px", smithay::backend::renderer::gles::UniformValue::Matrix3x3 { matrices: vec![to_px], transpose: false }),
            Uniform::new("rect", [r.loc.x as f32, r.loc.y as f32, r.size.w as f32, r.size.h as f32]),
            Uniform::new("radii", part.radii),
        ];
        frame.render_texture_from_to(tex, src, at, &rel(&inside), &[], Transform::Normal, 1.0, Some(&p.cut), &uniforms)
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
/// in ms, is frozen while it moves; else it is blurred live. A quarter of a
/// 60 Hz frame (16.7 ms): the rest of the frame is left for everything
/// else, and for a second window. Measured on the build machine: one
/// 560x380 pt window takes 3 to 5 ms at scale 1, 12 to 15 at scale 2.
pub const FREEZE_OVER_MS: f64 = 4.0;

/// How many of a window's last blurs `FREEZE_OVER_MS` is judged on.
const TIMES: usize = 5;

/// The median of a window's last blurs' times; 0 when there are none.
fn median(times: &[f64]) -> f64 {
    let mut t = times.to_vec();
    t.sort_by(f64::total_cmp);
    t.get(t.len() / 2).copied().unwrap_or(0.0)
}

/// What a kept picture was made from, element by element: its id, its
/// commit, its place, and where it is in the frame's list.
type Behind = Vec<(Id, CommitCounter, Rectangle<i32, Physical>)>;

/// One surface's kept picture.
struct Entry<T> {
    id: Id,
    surface: Weak<WlSurface>,
    used: Instant,
    scale: f64,
    /// The box the picture covers, and the parts it was cut to (pixman's
    /// picture holds the cut) and seen in.
    at: Rectangle<i32, Physical>,
    parts: Vec<PxPart>,
    seen: Vec<Rectangle<i32, Physical>>,
    behind: Behind,
    tex: Option<T>,
    bytes: usize,
    bag: DamageBag<i32, Physical>,
    /// Its picture is a frozen one (`Cache::freeze`), from before a move.
    frozen: bool,
    /// It was not blurred when it should have been (`AREA_OUTPUTS`): it goes
    /// first in the next frames' budget.
    owed: Option<u64>,
    /// It was drawn without its blur for the pictures' bound
    /// (`KEPT_OUTPUTS`): not tried again until a kept picture can go
    /// (`Cache::retry_starved`), so that it asks for no frame of its own.
    starved: bool,
    /// Its last blurs' times (ms), the newest last, at most `TIMES`.
    times: Vec<f64>,
    /// The choice for the move under way, made once as it starts: frozen
    /// (true) or live. None between moves.
    choice: Option<bool>,
    /// The grab the choice was made in (`Cache::move_no`).
    choice_move: u64,
    /// The element's place in the last frame, and whether it drew.
    geo: Rectangle<i32, Physical>,
    drew: bool,
}

/// The kept pictures, by surface, and what the check reads of them.
pub struct Cache<T> {
    entries: HashMap<ObjectId, Entry<T>>,
    /// The passes' pictures, kept for the next blur of the same size
    /// (OpenGL ES: a chain of halvings; pixman: the backdrop's picture).
    gles_chain: Option<(Size<i32, Physical>, Vec<GlesTexture>)>,
    pixman_scratch: Option<(Size<i32, Physical>, smithay::reexports::pixman::Image<'static, 'static>)>,
    /// Every seen material blurred again at the next prepass (the check's
    /// timing of a frame where everything behind moved).
    again: bool,
    /// pixman only (OpenGL ES is always live): while a material only moves
    /// (its box the same size, elsewhere), its picture may be kept as it was
    /// and made again once the move ends. None: the rule, `FREEZE_OVER_MS`;
    /// Some: forced (the check's pictures of both forms).
    pub freeze: Option<bool>,
    /// A move or resize by the pointer is under way: a move that pauses
    /// has not ended (its choice holds).
    pub held: bool,
    /// The grabs started so far: a choice made in an earlier grab is not
    /// this one's, even with no frame drawn between the two.
    pub move_no: u64,
    /// This frame's budget (`begin`): the area it may blur, the area blurred,
    /// the area kept for owed materials not yet reached, the most bytes the
    /// pictures may hold, and when the prepass began.
    budget: i64,
    spent: i64,
    reserved: i64,
    /// The owed materials this frame's budget serves (`begin`), and the
    /// frame's number (for how long one is owed).
    granted: std::collections::HashSet<ObjectId>,
    frame_no: u64,
    kept_max: usize,
    frame: Instant,
    /// A frozen picture was drawn: a frame is wanted soon to make it again.
    refresh: bool,
    pub stats: Stats,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Cache {
            entries: HashMap::new(),
            gles_chain: None,
            pixman_scratch: None,
            again: false,
            freeze: None,
            held: false,
            move_no: 0,
            budget: 0,
            spent: 0,
            reserved: 0,
            granted: std::collections::HashSet::new(),
            frame_no: 0,
            kept_max: 0,
            frame: Instant::now(),
            refresh: false,
            stats: Stats::default(),
        }
    }
}

/// For the control socket's `material`.
#[derive(Default, Clone, serde::Serialize)]
pub struct Stats {
    /// Blurs made since start.
    pub blurs: u64,
    /// Materials not blurred in a frame for being over `BLURS_MAX`.
    pub over: u64,
    /// The last blur's time, in ms, and the last prepass's (all of its blurs).
    pub last_blur_ms: f64,
    pub last_prepass_ms: f64,
    /// Pictures kept, and the bytes they and the passes' pictures hold.
    pub kept: usize,
    pub bytes: usize,
    /// The last prepass: materials in the scene, and how many were seen.
    pub materials: usize,
    pub seen: usize,
    /// Moves begun (pixman), by the choice made: frozen or live.
    pub moves_frozen: u64,
    pub moves_live: u64,
    /// Blurs put off for the frame's budget (`AREA_OUTPUTS`), and materials
    /// drawn without for the pictures' bound (`KEPT_OUTPUTS`), since start.
    pub deferred: u64,
    pub without: u64,
    #[serde(skip)]
    told_over: bool,
}

impl<T> Cache<T> {
    /// The next prepass blurs every seen material again, as if all that is
    /// behind had changed.
    pub fn blur_again(&mut self) {
        self.again = true;
    }

    /// Whether a frozen picture was drawn since last asked: the caller draws
    /// again shortly, and the picture is made again if the move has ended.
    pub fn take_refresh(&mut self) -> bool {
        std::mem::take(&mut self.refresh)
    }

    /// A prepass begins: its budget, from the output's pixels; `owed`, the
    /// owed materials in the frame (key, area read, since which frame), of
    /// which the longest owed are served first as far as the budget goes
    /// (the first always), their area kept for them.
    fn begin(&mut self, out: Size<i32, Physical>, mut owed: Vec<(ObjectId, i64, u64)>) {
        let area = i64::from(out.w.max(0)) * i64::from(out.h.max(0));
        self.frame_no += 1;
        self.budget = AREA_OUTPUTS * area;
        self.spent = 0;
        owed.sort_by_key(|(_, _, since)| *since);
        self.granted.clear();
        self.reserved = 0;
        for (key, a, _) in owed {
            if self.granted.is_empty() || self.reserved + a <= self.budget {
                self.reserved += a;
                self.granted.insert(key);
            }
        }
        self.kept_max = KEPT_OUTPUTS * (area as usize) * 4;
        self.frame = Instant::now();
    }

    /// Whether the material `key` may be blurred now, for `p`.
    fn admit(&mut self, key: &ObjectId, p: &Plan) -> Admit {
        let area = i64::from(p.region.size.w) * i64::from(p.region.size.h);
        let owed = self.entries.get(key).is_some_and(|e| e.owed.is_some());
        if owed {
            // Served this frame or not, by `begin`'s grant only.
            if !self.granted.remove(key) {
                return Admit::Defer;
            }
            self.reserved -= area;
        } else if self.spent > 0 && self.spent + self.reserved.max(0) + area > self.budget {
            return Admit::Defer;
        }
        let bytes = picture_bytes(p.at);
        let mut held = self.entries.iter().filter(|(k, _)| *k != key).map(|(_, e)| e.bytes).sum::<usize>();
        if held + bytes > self.kept_max {
            let mut idle: Vec<(Instant, ObjectId)> =
                self.entries.iter().filter(|(k, e)| *k != key && e.used < self.frame && e.bytes > 0).map(|(k, e)| (e.used, k.clone())).collect();
            idle.sort_by_key(|(t, _)| *t);
            for (_, k) in idle {
                if held + bytes <= self.kept_max {
                    break;
                }
                if let Some(e) = self.entries.get_mut(&k) {
                    held -= e.bytes;
                    e.bytes = 0;
                    e.tex = None;
                }
            }
            if held + bytes > self.kept_max {
                return Admit::Without;
            }
        }
        self.spent += area;
        Admit::Blur
    }

    /// The entries of surfaces gone or not seen for `KEEP`; whether a kept
    /// picture went with them.
    fn sweep(&mut self) -> bool {
        let now = Instant::now();
        let mut freed = false;
        self.entries.retain(|_, e| {
            let keep = e.surface.upgrade().is_ok() && now.duration_since(e.used) < KEEP;
            freed |= !keep && e.bytes > 0;
            keep
        });
        freed
    }

    /// After a prepass: the materials drawn without for the pictures' bound
    /// are tried again, in one more frame, when a kept picture can now give
    /// way to them (one not used this frame, or one that went); else they
    /// wait, asking for nothing.
    fn retry_starved(&mut self, freed: bool) {
        if !self.entries.values().any(|e| e.starved) {
            return;
        }
        let spare = self.entries.values().any(|e| e.bytes > 0 && e.used < self.frame);
        if freed || spare {
            for e in self.entries.values_mut() {
                e.starved = false;
            }
            self.refresh = true;
        }
    }

    fn bytes(&self) -> usize {
        let chain = self.gles_chain.as_ref().map_or(0, |(s, v)| chain_bytes(*s, v.len()));
        let scratch = self.pixman_scratch.as_ref().map_or(0, |(s, _)| (s.w.max(0) as usize) * (s.h.max(0) as usize) * 4);
        self.entries.values().map(|e| e.bytes).sum::<usize>() + chain + scratch
    }
}

/// What a material may do this frame (`Cache::admit`).
enum Admit {
    Blur,
    Defer,
    Without,
}

/// The bytes of a kept picture of `at`.
fn picture_bytes(at: Rectangle<i32, Physical>) -> usize {
    (at.size.w.max(0) as usize) * (at.size.h.max(0) as usize) * 4
}

/// Over the frame's budget: the last picture kept, moved with its box when
/// only moved, else none this frame; owed, and a frame asked soon.
fn defer<T>(entry: &mut Entry<T>, p: &Plan, frame_no: u64, refresh: &mut bool, stats: &mut Stats) {
    if entry.tex.is_some() && entry.at.size == p.at.size {
        entry.at = p.at;
    } else {
        entry.tex = None;
        entry.bytes = 0;
    }
    entry.owed.get_or_insert(frame_no);
    *refresh = true;
    stats.deferred += 1;
}

/// Over the pictures' bound: drawn without its blur this frame.
fn without<T>(entry: &mut Entry<T>, stats: &mut Stats) {
    entry.tex = None;
    entry.bytes = 0;
    entry.owed = None;
    entry.starved = true;
    stats.without += 1;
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
/// and region, and whether it must be blurred again.
struct Plan {
    seen: Vec<Rectangle<i32, Physical>>,
    at: Rectangle<i32, Physical>,
    region: Rectangle<i32, Physical>,
    behind: Behind,
}

/// The seen part of the material at `i`, and what is behind it (None: not
/// seen).
fn plan<R>(elems: &[OutElem<R>], i: usize, parts: &[PxPart], out: Rectangle<i32, Physical>, scale: f64) -> Option<Plan>
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let sc = Scale::from(scale);
    let rects: Vec<Rectangle<i32, Physical>> = parts.iter().filter_map(|p| p.rect.intersection(out)).collect();
    let bbox = rects.iter().copied().reduce(|a, b| a.merge(b))?;
    let mut front: Vec<Rectangle<i32, Physical>> = Vec::new();
    'front: for e in &elems[..i] {
        let g = e.geometry(sc);
        if !g.overlaps(bbox) {
            continue;
        }
        for o in e.opaque_regions(sc) {
            let o = Rectangle::new((o.loc.x.saturating_add(g.loc.x), o.loc.y.saturating_add(g.loc.y)).into(), o.size);
            if let Some(o) = o.intersection(bbox) {
                if front.len() == FRONT_MAX {
                    break 'front;
                }
                front.push(o);
            }
        }
    }
    let seen = Rectangle::subtract_rects_many(rects, front);
    let at = seen.iter().copied().reduce(|a, b| a.merge(b))?;
    let m = margin(scale);
    let region = Rectangle::<i32, Physical>::new((at.loc.x - m, at.loc.y - m).into(), (at.size.w + 2 * m, at.size.h + 2 * m).into()).intersection(out)?;
    let behind: Behind = elems[start(elems, i)..]
        .iter()
        .filter_map(|e| {
            let g = e.geometry(sc);
            g.overlaps(region).then(|| (e.id().clone(), e.current_commit(), g))
        })
        .collect();
    Some(Plan { seen, at, region, behind })
}

/// Whether what is behind changed within `region` since `was`.
fn changed<R>(elems: &[OutElem<R>], i: usize, was: &Behind, now: &Behind, region: Rectangle<i32, Physical>, scale: f64) -> bool
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    if was.len() != now.len() {
        return true;
    }
    let sc = Scale::from(scale);
    for ((wid, wc, wg), (nid, nc, ng)) in was.iter().zip(now) {
        if wid != nid || wg != ng {
            return true;
        }
        if wc != nc {
            let Some(e) = elems[start(elems, i)..].iter().find(|e| e.id() == nid) else { return true };
            let local = Rectangle::new((region.loc.x - ng.loc.x, region.loc.y - ng.loc.y).into(), region.size);
            if e.damage_since(sc, Some(*wc)).iter().any(|d| d.overlaps(local)) {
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

/// The materials of a frame's list, back to front.
fn materials<R>(elems: &[OutElem<R>]) -> Vec<usize>
where
    R: Renderer + smithay::backend::renderer::ImportAll + ImportMem + crate::render::RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    (0..elems.len()).rev().filter(|i| matches!(elems[*i], OutElems::Material(_))).collect()
}

/// Gives every material of `elems` its picture (OpenGL ES), blurring again
/// what changed. `out`: the pass's pixels.
pub fn prepass_gles(r: &mut GlesRenderer, elems: &mut [OutElem<GlesRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<GlesTexture>) {
    let t0 = Instant::now();
    let freed = cache.sweep();
    let list = materials(elems);
    if list.is_empty() {
        cache.stats.materials = 0;
        cache.stats.seen = 0;
        cache.stats.kept = cache.entries.len();
        cache.stats.bytes = cache.bytes();
        return;
    }
    if !programs(r) {
        return;
    }
    // The blur's taps read between texels.
    let _ = r.upscale_filter(smithay::backend::renderer::TextureFilter::Linear);
    let _ = r.downscale_filter(smithay::backend::renderer::TextureFilter::Linear);
    let out = Rectangle::from_size(out);
    let owed: Vec<(ObjectId, i64, u64)> = list
        .iter()
        .filter_map(|&i| {
            let OutElems::Material(m) = &elems[i] else { return None };
            let since = cache.entries.get(&m.key)?.owed?;
            plan(elems, i, &m.parts, out, scale).map(|p| (m.key.clone(), i64::from(p.region.size.w) * i64::from(p.region.size.h), since))
        })
        .collect();
    cache.begin(out.size, owed);
    let mut seen_n = 0usize;
    for i in list.iter().copied() {
        let OutElems::Material(m) = &elems[i] else { continue };
        let (key, surface, parts, geo) = (m.key.clone(), m.surface.clone(), m.parts.clone(), m.geo);
        let p = plan(elems, i, &parts, out, scale);
        let over = p.is_some() && seen_n >= BLURS_MAX;
        cache.entries.entry(key.clone()).or_insert_with(|| Entry {
            id: Id::new(),
            surface,
            used: Instant::now(),
            scale: 0.0,
            at: Rectangle::default(),
            parts: Vec::new(),
            seen: Vec::new(),
            behind: Vec::new(),
            tex: None,
            bytes: 0,
            bag: DamageBag::default(),
            frozen: false,
            owed: None,
            starved: false,
            times: Vec::new(),
            choice: None,
            choice_move: 0,
            geo,
            drew: false,
        });
        if over {
            cache.stats.over += 1;
            if !cache.stats.told_over {
                cache.stats.told_over = true;
                tracing::warn!("material: more than {BLURS_MAX} materials seen in a frame; the others are drawn without their blur");
            }
        }
        let p = p.filter(|_| !over);
        let mut made = false;
        if let Some(p) = &p {
            seen_n += 1;
            let Some(entry) = cache.entries.get_mut(&key) else { continue };
            entry.used = Instant::now();
            // Always live (the ruling of T530: a GPU blurs a window in time).
            let again = cache.again || entry.owed.is_some() || (entry.tex.is_none() && !entry.starved) || entry.scale != scale || entry.at != p.at || changed(elems, i, &entry.behind, &p.behind, p.region, scale);
            if again {
                let admit = cache.admit(&key, p);
                let Some(entry) = cache.entries.get_mut(&key) else { continue };
                match admit {
                    Admit::Blur => {
                        entry.owed = None;
                        entry.starved = false;
                        let t = Instant::now();
                        match blur_gles(r, &elems[start(elems, i)..], p.region, p.at, scale, &mut cache.gles_chain, entry.tex.take().filter(|t| t.size().w == p.at.size.w && t.size().h == p.at.size.h)) {
                            Ok(tex) => {
                                entry.bytes = picture_bytes(p.at);
                                entry.tex = Some(tex);
                                entry.at = p.at;
                                entry.scale = scale;
                                entry.behind = p.behind.clone();
                                made = true;
                                cache.stats.blurs += 1;
                                cache.stats.last_blur_ms = t.elapsed().as_secs_f64() * 1000.0;
                                entry.times.push(cache.stats.last_blur_ms);
                                if entry.times.len() > TIMES {
                                    entry.times.remove(0);
                                }
                            }
                            Err(e) => {
                                tracing::warn!("material: the blur could not be drawn: {e}");
                                entry.tex = None;
                                entry.bytes = 0;
                            }
                        }
                    }
                    Admit::Defer => defer(entry, p, cache.frame_no, &mut cache.refresh, &mut cache.stats),
                    Admit::Without => without(entry, &mut cache.stats),
                }
            } else {
                // Nothing behind changed where it is read: what changed
                // elsewhere is taken as seen.
                entry.behind = p.behind.clone();
            }
        }
        let Some(entry) = cache.entries.get_mut(&key) else { continue };
        let drew = p.is_some() && entry.tex.is_some();
        if made || drew != entry.drew || entry.parts != parts || entry.geo != geo {
            entry.bag.add([entry.geo.merge(geo)]);
        }
        entry.parts = parts.clone();
        entry.geo = geo;
        entry.drew = drew;
        entry.seen = p.as_ref().map(|p| p.seen.clone()).unwrap_or_default();
        let opaque = if drew { opaque_of(&parts, &entry.seen, geo) } else { Vec::new() };
        let tex = if drew { entry.tex.clone().map(|t| (t, entry.at)) } else { None };
        let (id, snap) = (entry.id.clone(), entry.bag.snapshot());
        if let OutElems::Material(m) = &mut elems[i] {
            m.id = id;
            m.damage = snap;
            m.tex = tex;
            m.opaque = opaque;
        }
    }
    cache.again = false;
    cache.retry_starved(freed);
    cache.stats.materials = list.len();
    cache.stats.seen = seen_n;
    cache.stats.kept = cache.entries.len();
    cache.stats.bytes = cache.bytes();
    cache.stats.last_prepass_ms = t0.elapsed().as_secs_f64() * 1000.0;
}

/// Where a material drawn is opaque: its parts' inside less their corner
/// squares, where it is seen (relative to `geo`).
fn opaque_of(parts: &[PxPart], seen: &[Rectangle<i32, Physical>], geo: Rectangle<i32, Physical>) -> Vec<Rectangle<i32, Physical>> {
    let mut out = Vec::new();
    for p in parts {
        let inside = Rectangle::subtract_rects_many([p.rect], p.squares());
        for a in inside {
            for s in seen {
                if let Some(o) = a.intersection(*s) {
                    out.push(Rectangle::new((o.loc.x - geo.loc.x, o.loc.y - geo.loc.y).into(), o.size));
                }
            }
        }
    }
    out
}

/// The backdrop behind a material drawn into a picture of `region`.
fn draw_behind<R>(r: &mut R, target: &mut R::Framebuffer<'_>, behind: &[OutElem<R>], region: Rectangle<i32, Physical>, scale: f64) -> Result<(), String>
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

/// The picture cut to a part's rounded rectangle: render.rs's continuous
/// corner (`sd_continuous`), each corner at its own radius.
const CUT: &str = r#"
uniform mat3 to_px;
uniform vec4 rect;
uniform vec4 radii;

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

void main() {
    vec4 color = texture2D(tex, v_coords) * alpha;
    vec2 px = (to_px * vec3(gl_FragCoord.xy, 1.0)).xy;
    vec2 hs = rect.zw * 0.5;
    vec2 c = px - rect.xy - hs;
    float r = c.x < 0.0 ? (c.y < 0.0 ? radii.x : radii.w) : (c.y < 0.0 ? radii.y : radii.z);
    if (r > 0.0) {
        float d = sd_continuous(c, hs, min(r, min(hs.x, hs.y)));
        color = color * clamp(0.5 - d, 0.0, 1.0);
    }
"#;

/// Compile the blur's programs into the renderer's context, once; false if
/// they cannot be (materials are then drawn without their blur, logged once).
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
                &[UniformName::new("to_px", UniformType::Matrix3x3), UniformName::new("rect", UniformType::_4f), UniformName::new("radii", UniformType::_4f)],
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
            tracing::warn!("material: the blur's shaders could not be compiled ({e}); materials are drawn without their blur");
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
    region: Rectangle<i32, Physical>,
    at: Rectangle<i32, Physical>,
    scale: f64,
    chain: &mut Option<(Size<i32, Physical>, Vec<GlesTexture>)>,
    reuse: Option<GlesTexture>,
) -> Result<GlesTexture, String> {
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
        ((at.loc.x - region.loc.x) as f64 / k.0, (at.loc.y - region.loc.y) as f64 / k.1).into(),
        (at.size.w as f64 / k.0, at.size.h as f64 / k.1).into(),
    );
    pass(r, src, from, &mut out, &p.last, vec![Uniform::new("off", off(src, o / 2.0)), Uniform::new("sat", SATURATION)])?;
    Ok(out)
}

/// Gives every material of `elems` its picture (pixman), as `prepass_gles`.
pub fn prepass_pixman(r: &mut PixmanRenderer, elems: &mut [OutElem<PixmanRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<PixmanTexture>) {
    let t0 = Instant::now();
    let freed = cache.sweep();
    let list = materials(elems);
    if list.is_empty() {
        cache.stats.materials = 0;
        cache.stats.seen = 0;
        cache.stats.kept = cache.entries.len();
        cache.stats.bytes = cache.bytes();
        return;
    }
    let out = Rectangle::from_size(out);
    let owed: Vec<(ObjectId, i64, u64)> = list
        .iter()
        .filter_map(|&i| {
            let OutElems::Material(m) = &elems[i] else { return None };
            let since = cache.entries.get(&m.key)?.owed?;
            plan(elems, i, &m.parts, out, scale).map(|p| (m.key.clone(), i64::from(p.region.size.w) * i64::from(p.region.size.h), since))
        })
        .collect();
    cache.begin(out.size, owed);
    let mut seen_n = 0usize;
    for i in list.iter().copied() {
        let OutElems::Material(m) = &elems[i] else { continue };
        let (key, surface, parts, geo) = (m.key.clone(), m.surface.clone(), m.parts.clone(), m.geo);
        let p = plan(elems, i, &parts, out, scale);
        let over = p.is_some() && seen_n >= BLURS_MAX;
        cache.entries.entry(key.clone()).or_insert_with(|| Entry {
            id: Id::new(),
            surface,
            used: Instant::now(),
            scale: 0.0,
            at: Rectangle::default(),
            parts: Vec::new(),
            seen: Vec::new(),
            behind: Vec::new(),
            tex: None,
            bytes: 0,
            bag: DamageBag::default(),
            frozen: false,
            owed: None,
            starved: false,
            times: Vec::new(),
            choice: None,
            choice_move: 0,
            geo,
            drew: false,
        });
        if over {
            cache.stats.over += 1;
            if !cache.stats.told_over {
                cache.stats.told_over = true;
                tracing::warn!("material: more than {BLURS_MAX} materials seen in a frame; the others are drawn without their blur");
            }
        }
        let p = p.filter(|_| !over);
        let mut made = false;
        if let Some(p) = &p {
            seen_n += 1;
            let Some(entry) = cache.entries.get_mut(&key) else { continue };
            entry.used = Instant::now();
            // The picture holds the cut and the seen parts: a change of
            // either is a new picture.
            let same = entry.tex.is_some() && entry.scale == scale && entry.at.size == p.at.size;
            let moving = same && entry.at.loc != p.at.loc;
            }
            // The choice is made once, as a move starts, and holds until it
            // ends: the box stops moving and no grab holds it.
            // A new grab is a new move: an earlier one's choice goes, even
            // when no frame was drawn between the two (a release and a new
            // press within a frame).
            if entry.choice.is_some() && entry.choice_move != cache.move_no {
                entry.choice = None;
            }
            if moving && entry.choice.is_none() {
                entry.choice_move = cache.move_no;
                let frozen = cache.freeze.unwrap_or_else(|| median(&entry.times) > FREEZE_OVER_MS);
                entry.choice = Some(frozen);
                if frozen {
                    cache.stats.moves_frozen += 1;
                } else {
                    cache.stats.moves_live += 1;
                }
            } else if !moving && !cache.held {
                entry.choice = None;
            }
            let frozen = !cache.again && same && entry.choice == Some(true);
            let again = !frozen
                && (cache.again
                    || entry.frozen
                    || entry.owed.is_some()
                    || (entry.tex.is_none() && !entry.starved)
                    || entry.scale != scale
                    || entry.at != p.at
                    || entry.parts != parts
                    || entry.seen != p.seen
                    || changed(elems, i, &entry.behind, &p.behind, p.region, scale));
            if frozen {
                entry.at = p.at;
                entry.frozen = true;
                cache.refresh = true;
            } else if again {
                let admit = cache.admit(&key, p);
                let Some(entry) = cache.entries.get_mut(&key) else { continue };
                match admit {
                    Admit::Blur => {
                        entry.frozen = false;
                        entry.owed = None;
                        entry.starved = false;
                        let t = Instant::now();
                        match blur_pixman(r, &elems[start(elems, i)..], p.region, p.at, &p.seen, &parts, scale, &mut cache.pixman_scratch) {
                            Ok(tex) => {
                                entry.bytes = picture_bytes(p.at);
                                entry.tex = Some(tex);
                                entry.at = p.at;
                                entry.scale = scale;
                                entry.behind = p.behind.clone();
                                made = true;
                                cache.stats.blurs += 1;
                                cache.stats.last_blur_ms = t.elapsed().as_secs_f64() * 1000.0;
                                entry.times.push(cache.stats.last_blur_ms);
                                if entry.times.len() > TIMES {
                                    entry.times.remove(0);
                                }
                            }
                            Err(e) => {
                                tracing::warn!("material: the blur could not be drawn: {e}");
                                entry.tex = None;
                                entry.bytes = 0;
                            }
                        }
                    }
                    Admit::Defer => defer(entry, p, cache.frame_no, &mut cache.refresh, &mut cache.stats),
                    Admit::Without => without(entry, &mut cache.stats),
                }
            } else {
                // Nothing behind changed where it is read: what changed
                // elsewhere is taken as seen.
                entry.behind = p.behind.clone();
            }
        }
        let Some(entry) = cache.entries.get_mut(&key) else { continue };
        let drew = p.is_some() && entry.tex.is_some();
        if made || drew != entry.drew || entry.parts != parts || entry.geo != geo {
            entry.bag.add([entry.geo.merge(geo)]);
        }
        entry.parts = parts.clone();
        entry.geo = geo;
        entry.drew = drew;
        entry.seen = p.as_ref().map(|p| p.seen.clone()).unwrap_or_default();
        let opaque = if drew { opaque_of(&parts, &entry.seen, geo) } else { Vec::new() };
        let tex = if drew { entry.tex.clone().map(|t| (t, entry.at)) } else { None };
        let (id, snap) = (entry.id.clone(), entry.bag.snapshot());
        if let OutElems::Material(m) = &mut elems[i] {
            m.id = id;
            m.damage = snap;
            m.tex = tex;
            m.opaque = opaque;
        }
    }
    cache.again = false;
    cache.retry_starved(freed);
    cache.stats.materials = list.len();
    cache.stats.seen = seen_n;
    cache.stats.kept = cache.entries.len();
    cache.stats.bytes = cache.bytes();
    cache.stats.last_prepass_ms = t0.elapsed().as_secs_f64() * 1000.0;
}

/// The blur of what is behind within `region`, made on the CPU (`cpu`),
/// cropped to `at` and cut to the parts where they are seen.
#[allow(clippy::too_many_arguments)]
fn blur_pixman(
    r: &mut PixmanRenderer,
    behind: &[OutElem<PixmanRenderer>],
    region: Rectangle<i32, Physical>,
    at: Rectangle<i32, Physical>,
    seen: &[Rectangle<i32, Physical>],
    parts: &[PxPart],
    scale: f64,
    scratch: &mut Option<(Size<i32, Physical>, smithay::reexports::pixman::Image<'static, 'static>)>,
) -> Result<PixmanTexture, String> {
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
        draw_behind::<PixmanRenderer>(r, &mut target, behind, region, scale)?;
        crate::render::read_back(r, &target, size)?
    };
    let rel = |q: Rectangle<i32, Physical>| Rectangle::<i32, Physical>::new((q.loc.x - region.loc.x, q.loc.y - region.loc.y).into(), q.size);
    let at_rel = rel(at);
    let seen_rel: Vec<_> = seen.iter().map(|s| rel(*s)).collect();
    let parts_rel: Vec<PxPart> = parts.iter().map(|p| PxPart { rect: rel(p.rect), radii: p.radii }).collect();
    let pic = cpu::blur(&px, size.w as usize, size.h as usize, sigma_px(scale), SATURATION, at_rel, &seen_rel, &parts_rel);
    r.import_memory(&pic, Fourcc::Abgr8888, (at.size.w, at.size.h).into(), false).map_err(|e| format!("{e:?}"))
}

/// The blur on the CPU, for pixman: plain functions over RGBA8 rows.
pub mod cpu {
    use super::PxPart;
    use smithay::utils::{Physical, Rectangle};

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
        let (x0, y0, x1, y1) = (r.loc.x as f32, r.loc.y as f32, (r.loc.x + r.size.w) as f32, (r.loc.y + r.size.h) as f32);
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

    /// The blurred, saturated picture of `at` (inside the source's
    /// `w`×`h` RGBA8 rows), as premultiplied RGBA8 rows of `at`'s size: the
    /// parts' rounded rectangles where they are seen, transparent elsewhere.
    /// All rectangles in the source's pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn blur(src: &[u8], w: usize, h: usize, sigma: f64, sat: f32, at: Rectangle<i32, Physical>, seen: &[Rectangle<i32, Physical>], parts: &[PxPart]) -> Vec<u8> {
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
        // Enlarged, saturated and cut, where seen.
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
        for s in seen {
            let Some(s) = s.intersection(at) else { continue };
            for y in s.loc.y..s.loc.y + s.size.h {
                for x in s.loc.x..s.loc.x + s.size.w {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let cov = parts.iter().map(|p| coverage(p, fx, fy)).fold(0f32, f32::max);
                    if cov <= 0.0 {
                        continue;
                    }
                    let c = sample(fx, fy);
                    let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
                    let i = (((y - at.loc.y) as usize) * aw + (x - at.loc.x) as usize) * 4;
                    for k in 0..3 {
                        let v = (l + (c[k] - l) * sat).clamp(0.0, 1.0);
                        out[i + k] = (v * cov * 255.0 + 0.5) as u8;
                    }
                    out[i + 3] = (cov * 255.0 + 0.5) as u8;
                }
            }
        }
        out
    }

    #[cfg(test)]
    mod tests {
        use super::*;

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
            let at = Rectangle::<i32, Physical>::from_size((256, 256).into());
            let part = PxPart { rect: at, radii: [40.0; 4] };
            let out = blur(&src, w, h, 16.0, 1.0, at, &[at], &[part]);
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
            let at = Rectangle::<i32, Physical>::from_size((64, 64).into());
            let out = blur(&src, 64, 64, 8.0, 2.4, at, &[at], &[PxPart { rect: at, radii: [0.0; 4] }]);
            assert!(out.chunks(4).all(|p| (p[0] as i32 - 128).abs() <= 1 && p[0] == p[1] && p[1] == p[2] && p[3] == 255));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
