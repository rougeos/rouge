//! The material's fill (T816; kit/docs/proposals/wallpaper-tint.md, section 7): a client tells
//! the color it would have painted over its material (`rouge_material_v1`, `set_fill`) and
//! leaves it unpainted; the compositor draws it, tinted by the wallpaper's color. So a window's
//! chrome follows the wallpaper and no client is ever told the color.
//!
//! - **In the scene** a fill is one element (`FillElement`), right behind the surface and in
//!   front of its blur (blur.rs). It is an element of its own because the client painted
//!   nothing there: a fill not drawn is a hole in the window. None of the blur's reasons to
//!   draw nothing (off, failing, past its caps, no programs) touches it, and no cap leaves one
//!   out.
//! - **Its cut** is the material's: the same parts, the same outline, the same coverage rule.
//!   Inside, a plain color. At the corners, OpenGL ES cuts one pixel of the color, stretched,
//!   with the blur's program; pixman draws small pictures made once on the CPU and kept.
//! - **Bounded work** (pixman's corner pictures): at most `WORK_EACH` for a fill and
//!   `WORK_FRAME` for a frame. Past the frame's, the corners are square until the next frame
//!   makes them; a fill past its own is always square there (it takes many round parts, which
//!   none of our apps has). Never a hole.
//! - **The tint** (`Tone::tinted`): the fill's lightness and opacity kept, `TINT_SHARE` of the
//!   way to the wallpaper's color in hue and chroma, in Oklab.
//! - **At rest** nothing is drawn: a fill is damage only when its color or its shape changes.

use std::collections::{HashMap, HashSet};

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
    reexports::wayland_server::{Resource, backend::ObjectId, protocol::wl_surface::WlSurface},
    utils::{Buffer as BufferCoords, Physical, Point, Rectangle, Scale, Size},
};

use crate::blur::{MaterialDraw, PxPart, clip, corners, cpu, cut_to, disjoint, guard_of, inside, rects};
use crate::render::{OutElem, OutElems, RoundDraw};
use crate::state::Comp;

type Rect = Rectangle<i32, Physical>;

/// How far a fill goes to the wallpaper's color, in hue and chroma (the owner's "Strong", T612).
pub const TINT_SHARE: f32 = 0.3;
/// The most work the corner pictures of one fill may take on the CPU, and those of one frame:
/// their pixels times the shapes each is cut by (the parts and the outline). A window's four
/// corners at the largest radius and scale 3 are about 117,000.
const WORK_EACH: u64 = 128 * 1024;
const WORK_FRAME: u64 = 256 * 1024;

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

    /// Premultiplied, as every painter draws it.
    fn premultiplied(self) -> [u8; 4] {
        let m = |v: u8| ((u32::from(v) * u32::from(self.a) + 127) / 255) as u8;
        let [r, g, b] = self.rgb;
        [m(r), m(g), m(b), self.a]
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

impl Comp {
    /// The wallpaper's color, which every fill is tinted by; None: no tint. No client is told.
    /// The fills change in the next frame, all of them, with no fade: the wallpaper itself
    /// changes in one frame (T810).
    pub fn set_tint(&mut self, tint: Option<[u8; 3]>) {
        if self.tint != tint {
            self.tint = tint;
            self.schedule_redraw();
        }
    }
}

/// What a fill draws, but for its place: its color (premultiplied) and its shape from its own
/// top-left.
#[derive(Clone, PartialEq, Debug)]
struct Look {
    tone: [u8; 4],
    size: Size<i32, Physical>,
    parts: Vec<PxPart>,
    outline: Option<PxPart>,
}

/// A surface's fill in the scene, drawn once its prepass has given it its pieces.
pub struct FillElement<T> {
    key: ObjectId,
    tone: [u8; 4],
    parts: Vec<PxPart>,
    outline: Option<PxPart>,
    geo: Rect,
    id: Id,
    commit: CommitCounter,
    /// Where its share is 1, and the rest (from `geo`'s top-left).
    inside: Vec<Rect>,
    edges: Vec<Rect>,
    /// What the edges are drawn from: OpenGL ES, one pixel of the color; pixman, a picture and
    /// its place (from `geo`'s top-left) for each. None: they are drawn uncut.
    pics: Vec<(T, Rect)>,
}

impl<T> FillElement<T> {
    /// A surface's fill over its material's `parts`, cut by its window's outline when it has
    /// one; None when it has none.
    pub fn new(surface: &WlSurface, parts: Vec<PxPart>, outline: Option<PxPart>, tint: Option<[u8; 3]>) -> Option<FillElement<T>> {
        let tone = crate::material::fill_of(surface)?.tinted(tint).premultiplied();
        (!parts.is_empty()).then(|| FillElement {
            key: surface.id(),
            tone,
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

    /// Cut to `guard`, where it enters the prepass (blur.rs, `cut_to`); false: none of it left.
    fn enter(&mut self, guard: Rect) -> bool {
        let (parts, outline, geo) = cut_to(&self.parts, self.outline, guard);
        (self.parts, self.outline) = (parts, outline);
        self.geo = geo.unwrap_or_default();
        geo.is_some()
    }

    fn look(&self) -> Look {
        let back = Point::from((-self.geo.loc.x, -self.geo.loc.y));
        Look { tone: self.tone, size: self.geo.size, parts: self.parts.iter().map(|p| p.shifted(back)).collect(), outline: self.outline.map(|o| o.shifted(back)) }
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
        if self.tone[3] == 255 { OpaqueRegions::from_slice(&self.inside) } else { OpaqueRegions::default() }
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
        let damage: Vec<Rect> = damage.iter().filter_map(|r| clip(*r, whole)).collect();
        let damage = disjoint(damage.iter().copied()).unwrap_or_else(|| rows(&damage));
        let seen = |v: &[Rect]| -> Vec<Rect> { v.iter().flat_map(|r| damage.iter().filter_map(move |d| clip(*d, *r))).collect() };
        let color = Color32F::from(self.tone.map(|v| f32::from(v) / 255.0));
        let inside = seen(&self.inside);
        if !inside.is_empty() {
            Frame::draw_solid(frame, dst, &inside, color)?;
        }
        let edges = seen(&self.edges);
        if edges.is_empty() {
            return Ok(());
        }
        if self.pics.is_empty() {
            // Square corners rather than a hole.
            return Frame::draw_solid(frame, dst, &edges, color);
        }
        let d = Point::from((dst.loc.x.saturating_sub(self.geo.loc.x), dst.loc.y.saturating_sub(self.geo.loc.y)));
        let parts: Vec<PxPart> = self.parts.iter().map(|p| p.shifted(d)).collect();
        R::draw_fill_edges(frame, &self.pics, dst, &edges, &parts, self.outline.map(|o| o.shifted(d)).as_ref())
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
    inside: Vec<Rect>,
    edges: Vec<Rect>,
    pics: Vec<(T, Rect)>,
    /// Its corner pictures wait for a frame with room for their work.
    owed: bool,
}

/// The fills across frames, by surface; one that is not in the scene is dropped.
pub struct Cache<T> {
    entries: HashMap<ObjectId, Entry<T>>,
    /// Another frame is wanted: a fill's corners are owed.
    refresh: bool,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Cache { entries: HashMap::new(), refresh: false }
    }
}

impl<T> Cache<T> {
    /// Whether another frame is wanted since last asked.
    pub fn take_refresh(&mut self) -> bool {
        std::mem::take(&mut self.refresh)
    }

    /// The fills in the last frame's scene.
    pub fn count(&self) -> usize {
        self.entries.len()
    }
}

/// Gives every fill of `elems` its pieces (OpenGL ES). The blur's programs are made already, or
/// cannot be (blur.rs, `prepass_gles`).
pub fn prepass_gles(r: &mut GlesRenderer, elems: &mut [OutElem<GlesRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<GlesTexture>) {
    prepass(r, elems, scale, out, cache, |_| 0, |r, look, _, _| {
        let px = r.import_memory(&look.tone, Fourcc::Abgr8888, (1, 1).into(), false).map_err(|e| e.to_string())?;
        Ok(vec![(px, Rectangle::from_size((1, 1).into()))])
    });
}

/// `prepass_gles` for pixman.
pub fn prepass_pixman(r: &mut PixmanRenderer, elems: &mut [OutElem<PixmanRenderer>], scale: f64, out: Size<i32, Physical>, cache: &mut Cache<PixmanTexture>) {
    let work = |e: &Entry<PixmanTexture>| {
        let px = e.edges.iter().fold(0u64, |s, r| s.saturating_add(r.size.w.max(0) as u64 * r.size.h.max(0) as u64));
        px.saturating_mul(e.look.parts.len() as u64 + u64::from(e.look.outline.is_some()))
    };
    prepass(r, elems, scale, out, cache, work, |r, look, inside, edges| {
        edges
            .iter()
            .map(|at| {
                let px = corner(look, inside, *at);
                let tex = r.import_memory(&px, Fourcc::Abgr8888, (at.size.w, at.size.h).into(), false).map_err(|e| format!("{e:?}"))?;
                Ok((tex, *at))
            })
            .collect()
    });
}

/// Where a fill is drawn plain, and where it is cut: each pixel of its parts in one of these
/// rectangles, once (its color is blended), and no other pixel. Past the bound of the usual cut
/// (many round parts one over the other), all of it is cut, in rows.
fn pieces(parts: &[PxPart], outline: Option<&PxPart>) -> (Vec<Rect>, Vec<Rect>) {
    let usual = inside(parts, outline).and_then(|i| corners(parts, outline, &i).map(|c| (i, c)));
    usual.unwrap_or_else(|| (Vec::new(), rows(&rects(parts, outline))))
}

/// The union of `rects`, disjoint, whatever they are: a row between each two of their tops and
/// bottoms. Of a material's sixteen parts, at most 31 rows of 16.
fn rows(rects: &[Rect]) -> Vec<Rect> {
    let (right, bottom) = (|r: &Rect| r.loc.x.saturating_add(r.size.w), |r: &Rect| r.loc.y.saturating_add(r.size.h));
    let mut ys: Vec<i32> = rects.iter().flat_map(|r| [r.loc.y, bottom(r)]).collect();
    ys.sort_unstable();
    ys.dedup();
    let mut out = Vec::new();
    for (y0, y1) in ys.iter().zip(ys.iter().skip(1)) {
        let mut spans: Vec<(i32, i32)> = rects.iter().filter(|r| r.loc.y <= *y0 && bottom(r) >= *y1 && r.size.w > 0).map(|r| (r.loc.x, right(r))).collect();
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

/// The picture of `at` (from the fill's top-left): its color, premultiplied, by the coverage rule.
fn corner(look: &Look, inside: &[Rect], at: Rect) -> Vec<u8> {
    let cover = cpu::Cover { parts: &look.parts, outline: look.outline.as_ref(), inside: Some(inside) };
    let mut px = Vec::with_capacity(at.size.w.max(0) as usize * at.size.h.max(0) as usize * 4);
    for y in at.loc.y..at.loc.y + at.size.h {
        for x in at.loc.x..at.loc.x + at.size.w {
            let share = cover.share(x as f32 + 0.5, y as f32 + 0.5);
            px.extend(look.tone.map(|v| (f32::from(v) * share + 0.5) as u8));
        }
    }
    px
}

/// The prepass: each fill cut to the guarded output, and given the pieces kept for it, made
/// again when its look changed. `work`: what making its pictures costs, judged against the
/// bounds; `make`: them, from its look, its inside and its edges.
fn prepass<R>(
    r: &mut R,
    elems: &mut [OutElem<R>],
    scale: f64,
    out: Size<i32, Physical>,
    cache: &mut Cache<R::TextureId>,
    work: impl Fn(&Entry<R::TextureId>) -> u64,
    mut make: impl FnMut(&mut R, &Look, &[Rect], &[Rect]) -> Result<Vec<(R::TextureId, Rect)>, String>,
) where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let guard = guard_of(out, scale);
    let mut left = WORK_FRAME;
    let mut here = HashSet::new();
    for f in elems.iter_mut().filter_map(|e| if let OutElems::Fill(f) = e { Some(f) } else { None }) {
        if !f.enter(guard) {
            continue;
        }
        here.insert(f.key.clone());
        let look = f.look();
        let known = cache.entries.get(&f.key).is_some_and(|e| e.look == look);
        if !known {
            let (inside, edges) = pieces(&look.parts, look.outline.as_ref());
            let (id, mut commit) = cache.entries.remove(&f.key).map_or_else(|| (Id::new(), CommitCounter::default()), |e| (e.id, e.commit));
            commit.increment();
            let entry = Entry { id, commit, look, inside, edges, pics: Vec::new(), owed: true };
            cache.entries.insert(f.key.clone(), entry);
        }
        let Some(e) = cache.entries.get_mut(&f.key) else { continue };
        if e.owed {
            let cost = work(e);
            if cost > WORK_EACH || e.edges.is_empty() {
                e.owed = false;
            } else if cost <= left {
                left -= cost;
                e.owed = false;
                match make(r, &e.look, &e.inside, &e.edges) {
                    Ok(pics) => e.pics = pics,
                    Err(why) => tracing::warn!("fill: its corners could not be made ({why}): drawn square"),
                }
                e.commit.increment();
            } else {
                cache.refresh = true;
            }
        }
        (f.id, f.commit) = (e.id.clone(), e.commit);
        (f.inside, f.edges, f.pics) = (e.inside.clone(), e.edges.clone(), e.pics.clone());
    }
    cache.entries.retain(|k, _| here.contains(k));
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

    /// A window's corner picture: nothing outside the curve, the whole color past it, and its
    /// inside and edges cover the window once.
    #[test]
    fn a_corner_is_cut_and_nothing_is_missing() {
        let whole = rect(0, 0, 240, 160);
        let parts = vec![PxPart::new(whole, [0.0; 4])];
        let look = Look { tone: [0xcc; 4], size: whole.size, parts, outline: Some(PxPart::new(whole, [18.0; 4])) };
        let (ins, around) = pieces(&look.parts, look.outline.as_ref());
        assert_eq!(around.len(), 4);
        let area = |v: &[Rect]| v.iter().map(|r| r.size.w * r.size.h).sum::<i32>();
        assert_eq!(area(&ins) + area(&around), 240 * 160);
        let at = *around.iter().find(|r| r.loc == Point::from((0, 0))).unwrap();
        let px = corner(&look, &ins, at);
        assert_eq!(&px[..4], &[0; 4], "outside the curve");
        assert_eq!(&px[px.len() - 4..], &[0xcc; 4], "past the curve");
    }

    /// Whatever parts a client sets, each of their pixels is drawn once and no other is, past
    /// the bounds of the usual cut too (T816: the parts were drawn over their inside again, and
    /// past the next bound their box was).
    #[test]
    fn any_parts_are_drawn_once_and_nothing_else_is() {
        const N: i32 = 200;
        let mut seed = 1u32;
        let mut next = |n: i32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as i32 % n
        };
        let mut past = 0;
        for _ in 0..400 {
            let parts: Vec<PxPart> = (0..=next(16))
                .map(|_| {
                    let (w, h) = (4 + next(N - 4), 4 + next(N - 4));
                    PxPart::new(rect(next(N - w + 1), next(N - h + 1), w, h), [[0.0, 4.0, 12.0, 32.0][next(4) as usize]; 4])
                })
                .collect();
            let (ins, around) = pieces(&parts, None);
            past += usize::from(ins.is_empty() && !around.is_empty());
            let mut drawn = vec![0u8; (N * N) as usize];
            for r in ins.iter().chain(&around) {
                for y in r.loc.y..r.loc.y + r.size.h {
                    for x in r.loc.x..r.loc.x + r.size.w {
                        drawn[(y * N + x) as usize] += 1;
                    }
                }
            }
            for (i, n) in drawn.iter().enumerate() {
                let at = rect(i as i32 % N, i as i32 / N, 1, 1);
                let marked = parts.iter().any(|p| clip(p.rect, at).is_some());
                assert_eq!(*n, u8::from(marked), "{at:?} of {parts:?}");
            }
        }
        assert!(past > 20, "{past} sets past the usual cut: too few to say");
    }
}
