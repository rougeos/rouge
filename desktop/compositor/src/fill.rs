//! The material's fill (T816; kit/docs/proposals/wallpaper-tint.md, section 7): a client tells
//! the color it would have painted over its material (`rouge_material_v1`, `set_fill`) and
//! leaves it unpainted; the compositor draws it, tinted by the wallpaper's color. So a window's
//! chrome follows the wallpaper and no client is ever told the color.
//!
//! - **In the scene** a fill is one element (`FillElement`), right behind the surface and in
//!   front of its blur (blur.rs). It is an element of its own because the client painted
//!   nothing there: a fill not drawn is a hole in the window. None of the blur's reasons to
//!   draw nothing (off, failing, past its caps, no programs) leaves one out, and no cap does.
//! - **With no blur behind it** (`Even`; T1608) a see-through fill would show the desktop sharp.
//!   In each such frame (`Cache::settle`) it is opaque: its color over the one color nearest to a
//!   blur of the wallpaper there (wallpaper.rs, `Ground::even`). It follows the window's place, a
//!   little at a time, with no frame of its own. A client that paints its material itself has that
//!   color alone, under its own; but for one whose blur follows its own pixels (blur.rs, `Follow`),
//!   which would show it where it paints nothing. While the blur is off for the whole desktop its clients know, and
//!   give an opaque fill, or paint their opaque form: there is nothing to add to either.
//! - **Its cut** is the material's: the same parts, the same outline, the same coverage rule.
//!   Inside, a plain color. At the corners, OpenGL ES draws one white pixel, stretched, through
//!   the blur's cutting program, which gives it the color; pixman draws small pictures made once
//!   on the CPU and kept.
//! - **Corners in steps** (`steps`): what is drawn where nothing can cut them smooth, and until
//!   it has: the window's outline in whole pixels, never outside it, the parts' own corners
//!   square. It takes plain rectangles alone, so it cannot fail: no bound below makes a hole.
//! - **Bounds** (pixman's corner pictures; OpenGL ES makes nothing for a fill): the work of one
//!   fill (`WORK_EACH`; past it, or past the usual cut's pieces, always in steps: many round
//!   parts, which none of our apps has) and of a frame (`WORK_FRAME`; the others wait for the
//!   next, the ones that waited longest first, so that a busy window keeps none waiting), and
//!   what all of them hold (`KEPT_MAX`; the front first). A fill none of which is seen has none.
//! - **The tint** (`Tone::tinted`): the fill's opacity kept, and its lightness but for what sRGB
//!   cannot show; `TINT_SHARE` of the way to the wallpaper's color in hue and chroma, in Oklab.
//! - **What a frame does for a fill** depends on what its client set, on what is in front of it
//!   and on when the tint changed, never on the color it comes to (`Look`): the client is not
//!   told that color, nor can it count it out.
//! - **A bar's** (decorations.rs; T828) is the compositor's own, in our windows' colors, the
//!   see-through one and the opaque one (`bar_tone`).
//! - **At rest** nothing is drawn: a fill is damage only when its color or its shape changes.

use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Color32F, Frame, ImportAll, ImportMem, Renderer, Texture,
            element::{Element, Id, Kind, RenderElement, UnderlyingStorage},
            gles::{GlesRenderer, GlesTexture},
            pixman::{PixmanRenderer, PixmanTexture},
            utils::{CommitCounter, DamageSet, OpaqueRegions},
        },
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Buffer as BufferCoords, Physical, Point, Rectangle, Scale, Size},
};

use crate::blur::{Key, MaterialDraw, PIECES_MAX, PxPart, clip, covered, cpu, cut_to, guard_of, merge, once, pieces, rects, rows, usual};
use crate::damage::{App, Claims};
use crate::material::tint_of;
use crate::render::{OutElem, OutElems, RoundDraw};
use crate::state::Comp;
use crate::wallpaper::Ground;

type Rect = Rectangle<i32, Physical>;

/// How far a fill goes to the wallpaper's color, in hue and chroma (the owner's "Strong", T612).
pub const TINT_SHARE: f32 = 0.3;
/// The most work the corner pictures of one fill may take on the CPU, and those of one frame:
/// their pixels, and `WORK_PICTURE` for each, times the shapes each is cut by (the parts and the
/// outline). A window's four corners at the largest radius and scale 3 are about 119,000.
const WORK_EACH: u64 = 128 * 1024;
const WORK_FRAME: u64 = 256 * 1024;
/// What a picture costs beside its pixels, in pixels.
const WORK_PICTURE: u64 = 256;
/// The most bytes all the corner pictures hold, each charged at least `PICTURE_MIN`: those of
/// 35 windows at the largest radius and scale 3, of some 240 of ours at scale 2.
const KEPT_MAX: usize = 8 * 1024 * 1024;
const PICTURE_MIN: usize = 1024;

/// A color in sRGB, not premultiplied.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tone {
    pub rgb: [u8; 3],
    pub a: u8,
}

impl Tone {
    /// From the protocol's 0xRRGGBBAA; None when it is transparent: no fill.
    pub fn of(rgba: u32) -> Option<Tone> {
        let [r, g, b, a] = rgba.to_be_bytes();
        (a > 0).then_some(Tone { rgb: [r, g, b], a })
    }

    /// Tinted by the wallpaper's color, when there is one.
    pub fn tinted(self, by: Option<[u8; 3]>) -> Tone {
        let Some(by) = by else { return self };
        let ([l, a, b], [_, ta, tb]) = (oklab(self.rgb), oklab(by));
        Tone { rgb: from_oklab([l, a + (ta - a) * TINT_SHARE, b + (tb - b) * TINT_SHARE]), a: self.a }
    }

    /// Opaque, over a color (0 to 1).
    fn over(self, under: [f32; 3]) -> Tone {
        let a = f32::from(self.a) / 255.0;
        let mix = |k: usize| (f32::from(self.rgb[k]) * a + under[k] * 255.0 * (1.0 - a)).round() as u8;
        Tone { rgb: [mix(0), mix(1), mix(2)], a: 255 }
    }

    /// Premultiplied, as every painter draws it.
    fn premultiplied(self) -> [u8; 4] {
        let m = |v: u8| ((u32::from(v) * u32::from(self.a) + 127) / 255) as u8;
        let [r, g, b] = self.rgb;
        [m(r), m(g), m(b), self.a]
    }
}

/// The window's material and its opaque form, in light and in dark: the design's
/// `--color-material` and `--color-chrome` (kit/design/theme.css), which our own windows are filled
/// with. A plain test holds them equal (kit/packages/components/test/window-outline.test.mjs).
const MATERIAL: Tone = Tone { rgb: [242, 242, 242], a: 214 };
const MATERIAL_DARK: Tone = Tone { rgb: [27, 27, 27], a: 217 };
const CHROME: Tone = Tone { rgb: [229, 229, 229], a: 255 };
const CHROME_DARK: Tone = Tone { rgb: [24, 24, 24], a: 255 };

/// What a bar is filled with, as our own windows are: the material, or where clients are told that
/// nothing is blurred its opaque form.
pub fn bar_tone(is_dark: bool, is_offered: bool) -> Tone {
    match (is_offered, is_dark) {
        (true, false) => MATERIAL,
        (true, true) => MATERIAL_DARK,
        (false, false) => CHROME,
        (false, true) => CHROME_DARK,
    }
}

/// Oklab from sRGB (Björn Ottosson's published matrices).
fn oklab(rgb: [u8; 3]) -> [f32; 3] {
    let [r, g, b] = rgb.map(|v| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// sRGB from Oklab, a channel outside it brought to its edge.
fn from_oklab([l, a, b]: [f32; 3]) -> [u8; 3] {
    let c = |v: f32| v * v * v;
    let (x, y, z) = (
        c(l + 0.396_337_78 * a + 0.215_803_76 * b),
        c(l - 0.105_561_346 * a - 0.063_854_17 * b),
        c(l - 0.089_484_18 * a - 1.291_485_5 * b),
    );
    [
        4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_94 * z,
        -1.268_438 * x + 2.609_757_4 * y - 0.341_319_38 * z,
        -0.004_196_086 * x - 0.703_418_6 * y + 1.707_614_7 * z,
    ]
    .map(|v| {
        let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    })
}

/// What the fills are tinted by.
#[derive(Clone, Copy, Default, Debug)]
pub struct Tint {
    /// The wallpaper's color; None: no tint.
    pub by: Option<[u8; 3]>,
    /// How many times it has changed, or the wallpaper has.
    pub(crate) turn: u64,
}

/// What a pass's fills are colored by.
#[derive(Clone, Copy, Debug)]
pub struct Colors<'a> {
    pub tint: Tint,
    /// The wallpaper, by place.
    pub ground: Ground<'a>,
    /// Whether clients are told that materials are blurred (material.rs, `drawn`).
    pub is_offered: bool,
}

/// What a fill is in a frame with no blur behind it.
#[derive(Clone, Copy, Debug)]
struct Even {
    /// The nearest color to that blur (0 to 1), and the place it is the color of.
    under: [f32; 3],
    of: Rect,
}

impl Comp {
    /// The wallpaper's color, which every fill is tinted by; None: no tint. No client is told.
    /// The fills change in the next frame, all of them. (Through a wallpaper's fade they follow
    /// each step: chosen.rs, `wallpaper_step`.)
    pub fn set_tint(&mut self, by: Option<[u8; 3]>) {
        if self.tint.by != by {
            self.set_tint_anew(by);
        }
    }

    /// The wallpaper is another, maybe of the same color.
    pub fn set_tint_anew(&mut self, by: Option<[u8; 3]>) {
        self.tint = Tint { by, turn: self.tint.turn.wrapping_add(1) };
        self.schedule_redraw();
    }
}

/// What a fill's pixels come from, but for its place: made again when any of it changes, and
/// only then.
#[derive(Clone, PartialEq, Debug)]
struct Look {
    /// The client's own color, the tint's turn, and with no blur the place whose color is under
    /// it: not the color they come to, which would make the same work or none by how two colors
    /// fall together once tinted.
    fill: Option<Tone>,
    turn: u64,
    even_of: Option<Rect>,
    size: Size<i32, Physical>,
    /// From the fill's top-left.
    parts: Vec<PxPart>,
    outline: Option<PxPart>,
    /// Whether the painter can cut a corner smooth at all.
    cuts: bool,
}

impl Look {
    /// How many shapes a pixel of an edge is cut by.
    fn shapes(&self) -> usize {
        self.parts.len() + usize::from(self.outline.is_some())
    }
}

/// A surface's fill in the scene, drawn once its prepass has given it its pieces.
pub struct FillElement<T> {
    key: Key,
    /// Whom it is counted with, and what is looked at of where it is opaque (damage.rs).
    pub app: App,
    pub claims: Claims,
    /// None: its client paints its own.
    fill: Option<Tone>,
    /// What is under it while nothing is blurred behind it, unless it needs nothing; and whether
    /// that is so.
    even: Option<Even>,
    is_unblurred: bool,
    tint: Tint,
    parts: Vec<PxPart>,
    outline: Option<PxPart>,
    geo: Rect,
    id: Id,
    commit: CommitCounter,
    /// Where it is drawn plain, and where it is cut (from `geo`'s top-left): each pixel once.
    inside: Vec<Rect>,
    edges: Vec<Rect>,
    /// What the edges are drawn from: OpenGL ES, one white pixel; pixman, a picture and its
    /// place (from `geo`'s top-left) for each. Empty when there are no edges.
    pics: Vec<(T, Rect)>,
}

impl<T> FillElement<T> {
    /// A surface's fill over its material's `parts`, cut by its window's outline when it has
    /// one; None where nothing is ever filled. `fill`: the tone asked for (material.rs, `fill_of`),
    /// or a frame's.
    pub fn new(surface: &WlSurface, fill: Option<Tone>, parts: Vec<PxPart>, outline: Option<PxPart>, colors: &Colors<'_>) -> Option<FillElement<T>> {
        let of = parts.iter().map(|p| p.rect).reduce(merge)?;
        let is_needed = fill.map_or(colors.is_offered && tint_of(surface).is_none(), |f| f.a < 255);
        let even = is_needed.then(|| Even { under: colors.ground.even(of), of });
        (fill.is_some() || even.is_some()).then(|| FillElement {
            key: Key::of(surface),
            app: App::of(surface),
            claims: Claims::default(),
            fill,
            even,
            is_unblurred: false,
            tint: colors.tint,
            parts,
            outline,
            geo: Rect::default(),
            id: Id::new(),
            commit: CommitCounter::default(),
            inside: Vec::new(),
            edges: Vec::new(),
            pics: Vec::new(),
        })
    }

    /// The fill of the bar above that surface, not the surface's own.
    pub fn of_bar(self) -> FillElement<T> {
        FillElement { key: self.key.bar(), ..self }
    }

    /// What is under it in this frame, if its blur is not.
    fn under(&self) -> Option<Even> {
        self.even.filter(|_| self.is_unblurred)
    }

    /// Cut to `guard`, where it enters the prepass (blur.rs, `cut_to`); false: none of it left.
    fn enter(&mut self, guard: Rect) -> bool {
        let (parts, outline, geo) = cut_to(&self.parts, self.outline, guard);
        (self.parts, self.outline) = (parts, outline);
        self.geo = geo.unwrap_or_default();
        geo.is_some()
    }

    /// Where it is opaque, relative to its place. (In steps it may be many rows: nothing claimed
    /// of them, only more drawn behind. Nor where it is only for want of a blur: which materials
    /// are given one is decided on what is claimed here.)
    pub fn claimed(&self) -> &[Rect] {
        if self.fill.is_some() && self.even.is_none() && self.inside.len() <= PIECES_MAX { &self.inside } else { &[] }
    }

    /// The color it comes to, premultiplied.
    fn tone(&self) -> [u8; 4] {
        let fill = self.fill.map_or(Tone { rgb: [0; 3], a: 0 }, |f| f.tinted(self.tint.by));
        self.under().map_or(fill, |even| fill.over(even.under)).premultiplied()
    }

    fn look(&self, cuts: bool) -> Look {
        let back = Point::from((self.geo.loc.x.saturating_neg(), self.geo.loc.y.saturating_neg()));
        Look {
            fill: self.fill,
            turn: self.tint.turn,
            even_of: self.under().map(|even| even.of),
            size: self.geo.size,
            parts: self.parts.iter().map(|p| p.shifted(back)).collect(),
            outline: self.outline.map(|o| o.shifted(back)),
            cuts,
        }
    }
}

impl<T: Texture> Element for FillElement<T> {
    fn id(&self) -> &Id {
        &self.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.commit
    }

    fn src(&self) -> Rectangle<f64, BufferCoords> {
        Rectangle::from_size((self.geo.size.w as f64, self.geo.size.h as f64).into())
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rect {
        self.geo
    }

    fn damage_since(&self, _scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        if commit == Some(self.commit) { DamageSet::from_slice(&[]) } else { DamageSet::from_slice(&[Rectangle::from_size(self.geo.size)]) }
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.claims.of(self.claimed())
    }

    fn kind(&self) -> Kind {
        Kind::Unspecified
    }
}

impl<R> RenderElement<R> for FillElement<R::TextureId>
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
        // Each pixel once (it is blended). From `dst`'s top-left, as every piece here is.
        let whole = Rectangle::from_size(dst.size);
        let damage = once(damage.iter().filter_map(|r| clip(*r, whole)).collect());
        let seen = |v: &[Rect]| -> Vec<Rect> { v.iter().flat_map(|r| damage.iter().filter_map(move |d| clip(*d, *r))).collect() };
        let tone = self.tone().map(|v| f32::from(v) / 255.0);
        let inside = seen(&self.inside);
        if !inside.is_empty() {
            Frame::draw_solid(frame, dst, &inside, Color32F::from(tone))?;
        }
        let edges = seen(&self.edges);
        if edges.is_empty() {
            return Ok(());
        }
        let d = Point::from((dst.loc.x.saturating_sub(self.geo.loc.x), dst.loc.y.saturating_sub(self.geo.loc.y)));
        let parts: Vec<PxPart> = self.parts.iter().map(|p| p.shifted(d)).collect();
        R::draw_fill_edges(frame, &self.pics, tone, dst, &edges, &parts, self.outline.map(|o| o.shifted(d)).as_ref())
    }

    fn underlying_storage(&self, _renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

/// A surface's fill as the last frame drew it.
struct Entry<T> {
    id: Id,
    commit: CommitCounter,
    look: Look,
    /// Its inside and its edges with its corners cut smooth; None: always in steps (past a
    /// bound of its own, or nothing can cut them).
    smooth: Option<(Vec<Rect>, Vec<Rect>)>,
    /// What its edges are drawn from, once made; until then it is in steps.
    pics: Option<Vec<(T, Rect)>>,
    /// Its rectangles in steps, once drawn so.
    steps: Vec<Rect>,
    /// How many frames its corner pictures have waited for room.
    waited: u32,
}

impl<T> Entry<T> {
    /// The bytes its pictures hold, or would, as charged.
    fn bytes(&self) -> usize {
        self.edges().iter().fold(0, |s: usize, r| s.saturating_add((area(r) as usize).saturating_mul(4).max(PICTURE_MIN)))
    }

    fn edges(&self) -> &[Rect] {
        self.smooth.as_ref().map_or(&[][..], |(_, edges)| &edges[..])
    }
}

fn area(r: &Rect) -> u64 {
    (r.size.w.max(0) as u64).saturating_mul(r.size.h.max(0) as u64)
}

/// What making pictures of `edges` costs, each pixel cut by `shapes`.
fn work(edges: &[Rect], shapes: usize) -> u64 {
    edges.iter().fold(0u64, |s, r| s.saturating_add(area(r) + WORK_PICTURE)).saturating_mul(shapes as u64)
}

/// The fills across frames, by surface; one that is not in the scene is dropped.
pub struct Cache<T> {
    entries: HashMap<Key, Entry<T>>,
    /// Those that nothing was blurred behind when last settled, of the ones to which it matters.
    unblurred: HashSet<Key>,
    /// Another frame is wanted: a fill's corners wait.
    refresh: bool,
    /// OpenGL ES: the one white pixel every fill's edges are drawn from.
    white: Option<T>,
    /// Fills whose look changed, since start (`Stats`).
    renewed: u64,
    /// The log has said that corners could not be made.
    said: bool,
    /// The bytes held are the corner pictures' (pixman).
    pictures: bool,
    /// The check's: every fill in steps.
    pub in_steps: bool,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Cache { entries: HashMap::new(), unblurred: HashSet::new(), refresh: false, white: None, renewed: 0, said: false, pictures: false, in_steps: false }
    }
}

/// For the control socket's `material`: the fills in the last frame's scene, those with their
/// corners cut smooth, the bytes of their corner pictures as charged, and how many times one's
/// look has changed since start.
#[derive(Default, Clone, Copy, serde::Serialize)]
pub struct Stats {
    pub fills: usize,
    pub smooth: usize,
    pub bytes: usize,
    pub renewed: u64,
}

impl<T> Cache<T> {
    /// Which have a blur behind them in this frame (`has`). True: some are to be filled with
    /// another color than their prepass gave them, which is to be run again.
    pub fn settle<R>(&mut self, elems: &[OutElem<R>], has: impl Fn(&Key) -> bool) -> bool
    where
        R: Renderer<TextureId = T> + ImportAll + ImportMem + RoundDraw + MaterialDraw,
        T: Clone + Texture + Send + 'static,
    {
        let fills = || elems.iter().filter_map(|e| if let OutElems::Fill(f) = e { Some(f) } else { None }).filter(|f| f.even.is_some());
        self.unblurred = fills().filter(|f| !has(&f.key)).map(|f| f.key.clone()).collect();
        fills().any(|f| f.is_unblurred != self.unblurred.contains(&f.key))
    }

    /// For a picture of what a frame drew (leaving.rs), `elems` being its parts, with no material but
    /// those that had their blur in it: a fill that had none is as it was then.
    pub fn as_drawn<R>(elems: &[OutElem<R>]) -> Cache<T>
    where
        R: Renderer<TextureId = T> + ImportAll + ImportMem + RoundDraw + MaterialDraw,
        T: Clone + Texture + Send + 'static,
    {
        let mut cache = Cache::default();
        cache.settle(elems, |k| elems.iter().any(|e| matches!(e, OutElems::Material(m) if m.key() == k)));
        cache
    }

    /// Whether another frame is wanted since last asked.
    pub fn take_refresh(&mut self) -> bool {
        std::mem::take(&mut self.refresh)
    }

    pub fn stats(&self) -> Stats {
        let made = || self.entries.values().filter(|e| e.pics.is_some());
        let bytes = if self.pictures { made().fold(0, |s: usize, e| s.saturating_add(e.bytes())) } else { 0 };
        Stats { fills: self.entries.len(), smooth: made().count(), bytes, renewed: self.renewed }
    }
}

/// Gives every fill of `elems` its pieces (OpenGL ES). `cuts`: the blur's cutting program is
/// there (blur.rs, `prepass_gles`).
pub fn prepass_gles(r: &mut GlesRenderer, elems: &mut [OutElem<GlesRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<GlesTexture>, cuts: bool) {
    let one = Rectangle::from_size((1, 1).into());
    let mut white = cache.white.take();
    prepass(r, elems, scale, out, cache, cuts, |r, _, _, _| {
        if white.is_none() {
            white = Some(r.import_memory(&[255; 4], Fourcc::Abgr8888, (1, 1).into(), false).map_err(|e| e.to_string())?);
        }
        Ok(white.iter().map(|w| (w.clone(), one)).collect())
    });
    cache.white = white;
}

/// `prepass_gles` for pixman, which has no program: a picture for each edge.
pub fn prepass_pixman(r: &mut PixmanRenderer, elems: &mut [OutElem<PixmanRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<PixmanTexture>) {
    cache.pictures = true;
    prepass(r, elems, scale, out, cache, true, |r, look, tone, edges| {
        edges
            .iter()
            .map(|at| {
                let px = corner(look, tone, *at);
                let tex = r.import_memory(&px, Fourcc::Abgr8888, (at.size.w, at.size.h).into(), false).map_err(|e| format!("{e:?}"))?;
                Ok((tex, *at))
            })
            .collect()
    });
}

/// The picture of `at` (from the fill's top-left): `tone`, premultiplied, by the coverage rule.
fn corner(look: &Look, tone: [u8; 4], at: Rect) -> Vec<u8> {
    let cover = cpu::Cover { parts: &look.parts, outline: look.outline.as_ref(), inside: None };
    let mut px = Vec::with_capacity(at.size.w.max(0) as usize * at.size.h.max(0) as usize * 4);
    for y in at.loc.y..at.loc.y + at.size.h {
        for x in at.loc.x..at.loc.x + at.size.w {
            let share = cover.share(x as f32 + 0.5, y as f32 + 0.5);
            px.extend(tone.map(|v| (f32::from(v) * share + 0.5) as u8));
        }
    }
    px
}

/// The parts with no corner cut smooth, as rectangles, each pixel once: their own corners are
/// square, and the outline's are in steps, each row of pixels as far as the curve covers half
/// of one.
fn steps(parts: &[PxPart], outline: Option<&PxPart>) -> Vec<Rect> {
    let whole = rows(&rects(parts, outline));
    let Some(o) = outline else { return whole };
    let squares = o.squares();
    let mut out = Rectangle::subtract_rects_many(whole.iter().copied(), squares.iter().copied());
    for s in squares {
        let here: Vec<Rect> = whole.iter().filter_map(|r| clip(*r, s)).collect();
        if here.is_empty() {
            continue;
        }
        let (x0, x1, on_left) = (s.loc.x, s.loc.x + s.size.w, s.loc.x == o.shape.loc.x);
        let mut runs: Vec<Rect> = Vec::new();
        for y in s.loc.y..s.loc.y + s.size.h {
            // A row is covered from the square's inner side to where it meets the curve: how
            // many of its pixels, by halving.
            let (mut n, mut most) = (0, s.size.w);
            while n < most {
                let try_n = (n + most + 1) / 2;
                let x = if on_left { x1 - try_n } else { x0 + try_n - 1 };
                if cpu::coverage(o, x as f32 + 0.5, y as f32 + 0.5) >= 0.5 { n = try_n } else { most = try_n - 1 }
            }
            let x = if on_left { x1 - n } else { x0 };
            match runs.last_mut() {
                Some(last) if last.loc.x == x && last.size.w == n => last.size.h += 1,
                _ if n > 0 => runs.push(Rect::new((x, y).into(), (n, 1).into())),
                _ => {}
            }
        }
        out.extend(runs.iter().flat_map(|run| here.iter().filter_map(|r| clip(*r, *run))));
    }
    out
}

/// What a frame is asked for a fill's corner pictures.
#[derive(Clone, Copy, Debug)]
struct Ask {
    /// It may have them: they are within its own bounds, and some of the fill is seen.
    may: bool,
    made: bool,
    waited: u32,
    bytes: usize,
    work: u64,
}

/// What a frame does about a fill's corner pictures.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Turn {
    Keep,
    Make,
    /// In steps, and first in a frame soon.
    Wait,
    /// In steps.
    Without,
}

/// Each fill's turn (`asks` from the front): kept as far as the bytes go, the front first;
/// made as far as the work goes, the ones that waited longest first.
fn turns(asks: &[Ask]) -> Vec<Turn> {
    let (mut bytes, mut left) = (0usize, WORK_FRAME);
    let mut out: Vec<Turn> = asks
        .iter()
        .map(|a| match bytes.saturating_add(a.bytes) {
            sum if a.may && sum <= KEPT_MAX => {
                bytes = sum;
                if a.made { Turn::Keep } else { Turn::Wait }
            }
            _ => Turn::Without,
        })
        .collect();
    let mut waiting: Vec<usize> = (0..asks.len()).filter(|&k| out[k] == Turn::Wait).collect();
    waiting.sort_by_key(|&k| Reverse(asks[k].waited));
    for k in waiting {
        if asks[k].work <= left {
            left -= asks[k].work;
            out[k] = Turn::Make;
        }
    }
    out
}

/// The prepass: each fill cut to the guarded output and given the pieces kept for it, made
/// again when its look changed. `cuts`: a corner can be cut smooth; `make`: what the edges are
/// drawn from, of a look, its tone and its edges.
fn prepass<R>(
    r: &mut R,
    elems: &mut [OutElem<R>],
    scale: f64,
    out: Size<i32, Physical>,
    cache: &mut Cache<R::TextureId>,
    cuts: bool,
    mut make: impl FnMut(&mut R, &Look, [u8; 4], &[Rect]) -> Result<Vec<(R::TextureId, Rect)>, String>,
) where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let cuts = cuts && !cache.in_steps;
    let guard = guard_of(out, scale);
    let out = Rectangle::from_size(out);
    // 1. What each is now; the entries of those gone from the scene are dropped.
    let mut was = std::mem::take(&mut cache.entries);
    let mut here: Vec<(usize, Key)> = Vec::new();
    for (i, e) in elems.iter_mut().enumerate() {
        let OutElems::Fill(f) = e else { continue };
        // As it was last settled: the same again but in a frame that changes it.
        f.is_unblurred = f.even.is_some() && cache.unblurred.contains(&f.key);
        if f.fill.is_none() && !f.is_unblurred {
            // Its client's color is over its blur: nothing of ours, and no place in the scene.
            (f.geo, f.inside, f.edges, f.pics) = Default::default();
            continue;
        }
        if !f.enter(guard) || cache.entries.contains_key(&f.key) {
            continue;
        }
        let look = f.look(cuts);
        let entry = match was.remove(&f.key) {
            Some(e) if e.look == look => e,
            old => {
                let (id, mut commit) = old.map_or_else(|| (Id::new(), CommitCounter::default()), |e| (e.id, e.commit));
                commit.increment();
                cache.renewed = cache.renewed.wrapping_add(1);
                let (parts, outline) = (&look.parts, look.outline.as_ref());
                let smooth = match (cuts, cache.pictures) {
                    (false, _) => None,
                    (true, false) => Some(pieces(parts, outline)),
                    (true, true) => usual(parts, outline).filter(|(_, edges)| work(edges, look.shapes()) <= WORK_EACH),
                };
                Entry { id, commit, look, smooth, pics: None, steps: Vec::new(), waited: 0 }
            }
        };
        cache.entries.insert(f.key.clone(), entry);
        here.push((i, f.key.clone()));
    }
    drop(was);
    // 2. Whose corners are cut smooth. Only pictures cost bytes and work (pixman).
    let asks: Vec<Ask> = here
        .iter()
        .filter_map(|(i, key)| {
            let (OutElems::Fill(f), Some(e)) = (&elems[*i], cache.entries.get(key)) else { return None };
            let (may, made, waited) = (e.smooth.is_some(), e.pics.is_some(), e.waited);
            if !cache.pictures || e.edges().is_empty() {
                return Some(Ask { may, made, waited, bytes: 0, work: 0 });
            }
            let seen = || clip(f.geo, out).is_some_and(|at| covered(elems, *i, at, scale).is_none());
            Some(Ask { may: may && seen(), made, waited, bytes: e.bytes(), work: work(e.edges(), e.look.shapes()) })
        })
        .collect();
    // 3. Each made, kept or without, and its element given what it draws.
    for ((i, key), turn) in here.iter().zip(turns(&asks)) {
        let (OutElems::Fill(f), Some(e)) = (&mut elems[*i], cache.entries.get_mut(key)) else { continue };
        let waited = std::mem::take(&mut e.waited);
        match turn {
            Turn::Keep => {}
            Turn::Make => match make(r, &e.look, f.tone(), e.edges()) {
                Ok(pics) => {
                    e.pics = Some(pics);
                    e.steps = Vec::new();
                    e.commit.increment();
                }
                Err(why) => {
                    e.smooth = None;
                    if !std::mem::replace(&mut cache.said, true) {
                        tracing::warn!("fill: its corners could not be made ({why}): drawn in steps (said once)");
                    }
                }
            },
            Turn::Wait => {
                e.waited = waited.saturating_add(1);
                cache.refresh = true;
            }
            Turn::Without => {
                if e.pics.take().is_some() {
                    e.commit.increment();
                }
            }
        }
        (f.id, f.commit) = (e.id.clone(), e.commit);
        (f.inside, f.edges, f.pics) = match (&e.smooth, &e.pics) {
            (Some((inside, edges)), Some(pics)) => (inside.clone(), edges.clone(), pics.clone()),
            _ => {
                if e.steps.is_empty() {
                    e.steps = steps(&e.look.parts, e.look.outline.as_ref());
                }
                (e.steps.clone(), Vec::new(), Vec::new())
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect::new((x, y).into(), (w, h).into())
    }

    fn hex(v: u32) -> [u8; 3] {
        let [_, r, g, b] = v.to_be_bytes();
        [r, g, b]
    }

    /// The tones the owner chose from, as the design's own code computes them
    /// (kit/apps/prototypes/materials/wallpaper-tint.ts, `tint` at 0.3).
    #[test]
    fn the_tint_is_the_designs() {
        for (by, chrome_light, chrome_dark, light, dark) in [
            (0xba6047, 0xfcddd4, 0x26120c, 0xfff7ee, 0x2d1812),
            (0xaf67b7, 0xf4dcf6, 0x211123, 0xfff6ff, 0x281729),
            (0x00ff00, 0xc4f5bf, 0x002100, 0xddffd8, 0x002700),
            (0x808080, 0xe5e5e5, 0x181818, 0xffffff, 0x1e1e1e),
            (0x000000, 0xe5e5e5, 0x181818, 0xffffff, 0x1e1e1e),
        ] {
            for (base, want) in [(0xe5e5e5, chrome_light), (0x181818, chrome_dark), (0xffffff, light), (0x1e1e1e, dark)] {
                let got = Tone { rgb: hex(base), a: 0xcc }.tinted(Some(hex(by)));
                let off = got.rgb.iter().zip(hex(want)).map(|(a, b)| a.abs_diff(b)).max().unwrap();
                assert!(off <= 1, "{base:06x} by {by:06x}: {:02x?}, want {want:06x}", got.rgb);
                assert_eq!(got.a, 0xcc);
            }
        }
        let t = Tone { rgb: [1, 2, 3], a: 4 };
        assert_eq!(t.tinted(None), t);
    }

    #[test]
    fn a_transparent_fill_is_none() {
        assert_eq!(Tone::of(0xffffff00), None);
        assert_eq!(Tone::of(0x1e1e1ec2), Some(Tone { rgb: [0x1e; 3], a: 0xc2 }));
        assert_eq!(Tone::of(0xffffffcc).unwrap().premultiplied(), [0xcc; 4]);
    }

    /// Over an even color a fill is what a painter would make of the two, and opaque.
    #[test]
    fn a_fill_over_an_even_color_is_opaque() {
        for (fill, under, want) in [
            (Tone { rgb: [0xff; 3], a: 0xcc }, [0.0, 0.5, 1.0], [204, 230, 255]),
            (MATERIAL_DARK, [1.0; 3], [61; 3]),
            (MATERIAL, [0.0; 3], [203; 3]),
            (Tone { rgb: [0; 3], a: 0 }, [0.2, 0.4, 0.6], [51, 102, 153]),
        ] {
            assert_eq!(fill.over(under), Tone { rgb: want, a: 255 }, "{fill:?} over {under:?}");
        }
    }

    /// The bar over an app of another maker is as our windows are: see-through while clients are
    /// told of a blur, and opaque when they are not.
    #[test]
    fn a_bar_is_filled_as_our_windows_are() {
        for is_dark in [false, true] {
            assert!(bar_tone(is_dark, true).a < 255 && bar_tone(is_dark, false).a == 255);
            for is_offered in [false, true] {
                assert_eq!(bar_tone(is_dark, is_offered).rgb[0] < 128, is_dark);
            }
        }
    }

    fn look(parts: Vec<PxPart>, outline: Option<PxPart>) -> Look {
        Look { fill: Some(Tone { rgb: [0xff; 3], a: 0xcc }), turn: 0, even_of: None, size: (240, 160).into(), parts, outline, cuts: true }
    }

    /// How many times each pixel of an `n` by `n` square is in one of `rects`.
    fn drawn(n: i32, rects: &[Rect]) -> Vec<u8> {
        let mut out = vec![0u8; (n * n) as usize];
        for r in rects {
            for y in r.loc.y..r.loc.y + r.size.h {
                for x in r.loc.x..r.loc.x + r.size.w {
                    out[(y * n + x) as usize] += 1;
                }
            }
        }
        out
    }

    /// A window's corner picture: nothing outside the curve, the whole color past it, and its
    /// inside and edges cover the window once.
    #[test]
    fn a_corner_is_cut_and_nothing_is_missing() {
        let whole = rect(0, 0, 240, 160);
        let look = look(vec![PxPart::new(whole, [0.0; 4])], Some(PxPart::new(whole, [18.0; 4])));
        let (ins, around) = pieces(&look.parts, look.outline.as_ref());
        assert_eq!(around.len(), 4);
        let sum = |v: &[Rect]| v.iter().map(area).sum::<u64>();
        assert_eq!(sum(&ins) + sum(&around), 240 * 160);
        let at = *around.iter().find(|r| r.loc == Point::from((0, 0))).unwrap();
        let px = corner(&look, [0xcc; 4], at);
        assert_eq!(&px[..4], &[0; 4], "outside the curve");
        assert_eq!(&px[px.len() - 4..], &[0xcc; 4], "past the curve");
    }

    /// Whatever parts a client sets, smooth or in steps, each of their pixels is drawn once and
    /// no other is, past the bounds of the usual cut too; in steps, none is outside the
    /// window's curve.
    #[test]
    fn any_parts_are_drawn_once_and_nothing_else_is() {
        const N: i32 = 200;
        let mut seed = 1u32;
        let mut next = |n: i32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as i32 % n
        };
        let mut past = 0;
        for turn in 0..200 {
            let parts: Vec<PxPart> = (0..=next(16))
                .map(|_| {
                    let (w, h) = (4 + next(N - 4), 4 + next(N - 4));
                    PxPart::new(rect(next(N - w + 1), next(N - h + 1), w, h), [[0.0, 4.0, 12.0, 32.0][next(4) as usize]; 4])
                })
                .collect();
            let outline = (turn % 2 == 0).then(|| PxPart::new(rect(next(20), next(20), 100 + next(80), 100 + next(80)), [next(40) as f32; 4]));
            past += usize::from(usual(&parts, outline.as_ref()).is_none());
            let (ins, around) = pieces(&parts, outline.as_ref());
            let smooth = drawn(N, &[ins, around].concat());
            let stepped = drawn(N, &steps(&parts, outline.as_ref()));
            let marked = drawn(N, &rects(&parts, outline.as_ref()));
            for i in 0..(N * N) as usize {
                let (x, y, marked) = (i as i32 % N, i as i32 / N, marked[i] > 0);
                assert_eq!(smooth[i], u8::from(marked), "({x}, {y}) of {parts:?} in {outline:?}");
                let within = outline.is_none_or(|o| cpu::coverage(&o, x as f32 + 0.5, y as f32 + 0.5) >= 0.5);
                assert_eq!(stepped[i], u8::from(marked && within), "in steps, ({x}, {y}) of {parts:?} in {outline:?}");
            }
        }
        assert!(past > 10, "{past} sets past the usual cut: too few to say");
    }

    fn ask(work: u64) -> Ask {
        Ask { may: true, made: false, waited: 0, bytes: 1000, work }
    }

    /// A window that changes at every frame, in front, takes no other's turn for ever: the ones
    /// that waited longest go first, and no frame does more than its work.
    #[test]
    fn a_busy_front_keeps_none_waiting() {
        let mut asks = vec![ask(WORK_EACH); 9];
        let mut frames = 0;
        while asks[2..].iter().any(|a| !a.made) {
            frames += 1;
            assert!(frames < 10, "still waiting: {asks:?}");
            let out = turns(&asks);
            assert!(out.iter().zip(&asks).filter(|(t, _)| **t == Turn::Make).map(|(_, a)| a.work).sum::<u64>() <= WORK_FRAME);
            for (a, t) in asks.iter_mut().zip(&out) {
                match t {
                    Turn::Make => (a.made, a.waited) = (true, 0),
                    Turn::Wait => a.waited += 1,
                    _ => {}
                }
            }
            // The two in front have a new look at each frame.
            for a in &mut asks[..2] {
                (a.made, a.waited) = (false, 0);
            }
        }
    }

    /// What all the pictures hold is bounded, the front first, and those past it are without.
    #[test]
    fn the_pictures_kept_are_bounded() {
        let mut asks = vec![Ask { bytes: KEPT_MAX / 4, made: true, ..ask(0) }; 6];
        asks[1].may = false;
        assert_eq!(turns(&asks), [Turn::Keep, Turn::Without, Turn::Keep, Turn::Keep, Turn::Keep, Turn::Without]);
        // The largest corners there are, of a window at scale 3, are within a fill's own bound.
        let side = (1.25f64 * 96.0).ceil() as i32 + 1;
        assert!(work(&[rect(0, 0, side, side); 4], 2) <= WORK_EACH);
    }

    /// Two colors that come to the same once tinted are two looks: what is made does not say
    /// what the tint does to them.
    #[test]
    fn a_look_is_the_clients_own_color() {
        let faint = |v: u8| Tone { rgb: [v; 3], a: 1 };
        let by = Some([0x5f, 0x50, 0x64]);
        assert_eq!(faint(10).tinted(by).premultiplied(), faint(11).tinted(by).premultiplied());
        let with = |fill: Tone| Look { fill: Some(fill), ..look(vec![PxPart::new(rect(0, 0, 20, 20), [4.0; 4])], None) };
        assert_ne!(with(faint(10)), with(faint(11)));
    }
}
