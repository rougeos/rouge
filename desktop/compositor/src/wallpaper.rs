//! The wallpaper (T810, T1528): the lowest thing in the scene, drawn by the compositor itself, so
//! that no program runs to show it.
//!
//! - **What it shows** is the picture that the person has chosen (chosen.rs), and without one the
//!   desktop's gradient (`GRADIENT`), the colors that the background program drew
//!   (kit/apps/shell-background) and mixed as kit's renderer mixes them, in sRGB: that program over
//!   ours shows the same picture.
//! - **One picture for a pass**, at exactly its pixels, never made for a frame. Only the
//!   renderer's copy is kept: the card's on OpenGL ES, pixman's own.
//!   - The gradient is made at the first frame that shows it, and again when the pass's size changes
//!     (another mode, another scale of the shrink way). Each screen has its own (`Kept`).
//!   - A chosen picture comes ready from its thread and is given to the renderer in parts, between
//!     frames (`Wallpaper::part`), so that no frame waits for it. It is shown when all of it is in:
//!     until then the one before it is, stretched where the size is another (`cover`). Screens
//!     of one size share it.
//! - **In the scene** it is opaque and never moves, so a frame in which nothing else changes
//!   draws nothing, what is hidden is not drawn, and a material's blur reads it as it reads
//!   anything behind a surface (blur.rs).
//! - **Its color** (`mean`): one for the whole picture, averaged in light and not in sRGB
//!   values, for what the compositor tints by it (T816). No client is told it.
//! - **A renderer that cannot take the picture**: the gradient in place of a chosen one; in the
//!   gradient's, the plain color every pass is cleared to (render.rs, `BG`), said once, and it is tried
//!   again at another size.

use std::{cell::Cell, time::Instant};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            ImportMem, Offscreen, Renderer, Texture,
            element::Id,
            gles::{GlesRenderer, GlesTexture},
            pixman::{PixmanRenderer, PixmanTexture},
            utils::DamageBag,
        },
    },
    reexports::pixman,
    utils::{Buffer as BufferCoords, Physical, Rectangle, Size},
};

use crate::{
    chosen::{Chosen, Loaded},
    render::FullElement,
};

/// The gradient's three colors, sRGB: the top left's, the middle's and the bottom right's.
pub const GRADIENT: [[u8; 3]; 3] = [[0x3d, 0x4a, 0x5c], [0x5b, 0x4a, 0x6b], [0x8a, 0x6a, 0x52]];

/// The steps the gradient is worked out in between two of its colors: a pixel is off by less
/// than a fiftieth of a level.
const STEPS: usize = 4096;

/// How much of a chosen picture the renderer is given at a time. The longest part of a 4K one took
/// 0.9 ms with pixman and 1.7 ms with OpenGL ES on the processor (a hosted machine), which is less
/// than a frame leaves free (pace.rs, `MARGIN`).
const PART: usize = 2 << 20;

/// What the wallpaper shows (`--wallpaper`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    /// Nothing: the plain color (render.rs, `BG`), for checks that read one behind windows.
    None,
    Gradient,
}

impl Source {
    pub fn parse(s: &str) -> Option<Source> {
        match s {
            "none" => Some(Source::None),
            "gradient" => Some(Source::Gradient),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Source::None => "none",
            Source::Gradient => "gradient",
        }
    }
}

/// The wallpaper, and its color.
pub struct Wallpaper {
    pub source: Source,
    /// The mean of what is shown, sRGB; None with no wallpaper.
    pub color: Option<[u8; 3]>,
    /// The gradient's.
    plain: Option<[u8; 3]>,
    pub chosen: Chosen,
    /// The pictures shown, all of one choice, one for each size. None: the gradient of `Kept`.
    pub pictures: Vec<Picture>,
    pub coming: Option<Coming>,
    /// Since when the desktop has been drawn without the chosen picture.
    pub shown_without: Cell<Option<Instant>>,
    /// For the control socket: the parts that the renderer was given, and the longest one's time.
    pub parts: u64,
    pub part_ms: f64,
}

/// A picture that the renderer holds whole.
pub struct Picture {
    /// The copy it is of; None: the gradient, after a picture.
    pub name: Option<String>,
    /// The pass it was made for.
    pub px: Size<i32, Physical>,
    /// Its own size: the pass's, or as large as the picture helper makes one.
    pub size: (i32, i32),
    color: [u8; 3],
    /// Its element's: a new picture is a new element, drawn whole.
    id: Id,
    held: Held,
}

/// The renderer's own kind of a picture.
pub enum Held {
    Gles(GlesTexture),
    Pixman(PixmanTexture),
}

/// A picture on its way to the renderer.
pub struct Coming {
    loaded: Loaded,
    held: Option<Held>,
    /// The rows given so far.
    rows: i32,
}

impl From<Loaded> for Coming {
    fn from(loaded: Loaded) -> Coming {
        Coming { loaded, held: None, rows: 0 }
    }
}

/// What a renderer holds a picture as.
pub trait Holds: Texture + Clone {
    type By: Renderer<TextureId = Self> + ImportMem;
    /// A picture whose pixels are still to come.
    fn blank(r: &mut Self::By, size: Size<i32, BufferCoords>) -> Result<Held, String>;
    fn of(held: &Held) -> Option<&Self>;
}

impl Holds for GlesTexture {
    type By = GlesRenderer;

    fn blank(r: &mut GlesRenderer, size: Size<i32, BufferCoords>) -> Result<Held, String> {
        Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Xrgb8888, size).map(Held::Gles).map_err(|e| format!("{e:?}"))
    }

    fn of(held: &Held) -> Option<&Self> {
        if let Held::Gles(tex) = held { Some(tex) } else { None }
    }
}

impl Holds for PixmanTexture {
    type By = PixmanRenderer;

    fn blank(r: &mut PixmanRenderer, size: Size<i32, BufferCoords>) -> Result<Held, String> {
        let image = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, Fourcc::Xrgb8888, size);
        image.map(|image| Held::Pixman(image.into())).map_err(|e| format!("{e:?}"))
    }

    fn of(held: &Held) -> Option<&Self> {
        if let Held::Pixman(tex) = held { Some(tex) } else { None }
    }
}

impl Wallpaper {
    pub fn new(source: Source) -> Wallpaper {
        // The gradient's mean does not depend on the display's size: worked out on a small one.
        let color = (source == Source::Gradient).then(|| mean(&gradient(256, 256)));
        Wallpaper {
            source,
            color,
            plain: color,
            chosen: Chosen::default(),
            pictures: Vec::new(),
            coming: None,
            shown_without: Cell::new(None),
            parts: 0,
            part_ms: 0.0,
        }
    }

    /// What is shown, for the control socket.
    pub fn shows(&self) -> &'static str {
        if self.pictures.first().is_some_and(|p| p.name.is_some()) { "picture" } else { self.source.name() }
    }

    /// Something is shown that came from the thread, and not the frames' own gradient.
    pub fn has_pictures(&self) -> bool {
        !self.pictures.is_empty()
    }

    /// The picture for a pass of `px` pixels: the one made for it, else the largest there is.
    fn at(&self, px: Size<i32, Physical>) -> Option<&Picture> {
        self.pictures.iter().find(|p| p.px == px).or_else(|| self.largest())
    }

    pub fn largest(&self) -> Option<&Picture> {
        self.pictures.iter().max_by_key(|p| i64::from(p.size.0) * i64::from(p.size.1))
    }

    /// The color of what such a pass shows.
    pub fn color_at(&self, px: Size<i32, Physical>) -> Option<[u8; 3]> {
        self.at(px).filter(|p| p.name.is_some()).map(|p| p.color).or(self.plain)
    }

    /// Gives the renderer the next part of the picture that is coming. Once it has all of it, the
    /// picture takes the place of those of another choice, and what it was made of is given back.
    pub fn part<T: Holds>(&mut self, r: &mut T::By) -> Result<Option<Loaded>, String> {
        let Some(coming) = &mut self.coming else { return Ok(None) };
        let from = Instant::now();
        let (w, h) = coming.loaded.size;
        if coming.held.is_none() {
            coming.held = Some(T::blank(r, (w, h).into())?);
        }
        let tex = coming.held.as_ref().and_then(T::of).ok_or("it is another renderer's")?;
        let rows = ((PART / (w as usize * 4)).max(1) as i32).min(h - coming.rows);
        r.update_memory(tex, &coming.loaded.pixels, Rectangle::new((0, coming.rows).into(), (w, rows).into())).map_err(|e| format!("{e:?}"))?;
        coming.rows += rows;
        let is_whole = coming.rows == h;
        self.parts += 1;
        self.part_ms = self.part_ms.max(from.elapsed().as_secs_f64() * 1000.0);
        if !is_whole {
            return Ok(None);
        }
        let Some(Coming { loaded, held: Some(held), .. }) = self.coming.take() else { return Ok(None) };
        self.pictures.retain(|p| p.name == loaded.name);
        self.pictures.push(Picture { name: loaded.name.clone(), px: loaded.px, size: loaded.size, color: loaded.color, id: Id::new(), held });
        Ok(Some(loaded))
    }
}

/// The part of a picture of `size` that covers a pass of `px` pixels: its middle, as much of it as has
/// the pass's shape.
fn cover(size: (i32, i32), px: Size<i32, Physical>) -> Rectangle<f64, BufferCoords> {
    let (w, h) = (size.0 as f64, size.1 as f64);
    let by = (w / px.w as f64).min(h / px.h as f64);
    let (shown_w, shown_h) = (px.w as f64 * by, px.h as f64 * by);
    Rectangle::new(((w - shown_w) / 2.0, (h - shown_h) / 2.0).into(), (shown_w, shown_h).into())
}

/// The gradient over `w` by `h` pixels (XRGB8888: B, G, R and a byte unused), as CSS draws
/// `to bottom right`: its first color in the top left corner, its last in the bottom right's,
/// and its middle one on the line through the two others, whatever the display's shape. So the
/// share of the way at a pixel is the mean of its shares of the width and of the height.
pub fn gradient(w: usize, h: usize) -> Vec<u8> {
    let gradient = Gradient::new(w, h);
    let mut px = vec![0u8; w * h * 4];
    for (y, row) in px.chunks_exact_mut((w * 4).max(1)).enumerate() {
        for (p, color) in row.as_chunks_mut::<4>().0.iter_mut().zip(gradient.row(y)) {
            *p = color;
        }
    }
    px
}

/// A picture of `w` by `h` pixels as the picture helper gives it (R, G, B, and the alpha, straight),
/// made what a renderer is given here (XRGB8888): where it is clear, the gradient is seen through it.
pub fn over_gradient(px: &mut [u8], w: usize, h: usize) {
    let gradient = Gradient::new(w, h);
    for (y, row) in px.chunks_exact_mut((w * 4).max(1)).enumerate() {
        for (p, under) in row.as_chunks_mut::<4>().0.iter_mut().zip(gradient.row(y)) {
            let [r, g, b, a] = *p;
            let mix = |over: u8, under: u8| ((u32::from(over) * u32::from(a) + u32::from(under) * u32::from(255 - a) + 127) / 255) as u8;
            *p = if a == 255 { [b, g, r, 0xff] } else { [mix(b, under[0]), mix(g, under[1]), mix(r, under[2]), 0xff] };
        }
    }
}

struct Gradient {
    /// Its colors from corner to corner.
    ramp: Vec<[u8; 4]>,
    /// Each column's share of the way, in steps.
    across: Vec<usize>,
    h: usize,
}

/// A pixel's center among `n`, in steps: each under STEPS, so that two are under the ramp's length.
fn share(i: usize, n: usize) -> usize {
    (2 * i + 1) * STEPS / (2 * n)
}

impl Gradient {
    fn new(w: usize, h: usize) -> Gradient {
        let ramp = (0..2 * STEPS)
            .map(|i| {
                let (from, t) = (i / STEPS, ((i % STEPS) as f64 + 0.5) / STEPS as f64);
                let at = |c: usize| {
                    let (a, b) = (GRADIENT[from][c] as f64, GRADIENT[from + 1][c] as f64);
                    (a + (b - a) * t).round() as u8
                };
                [at(2), at(1), at(0), 0xff]
            })
            .collect();
        Gradient { ramp, across: (0..w).map(|x| share(x, w)).collect(), h }
    }

    fn row(&self, y: usize) -> impl Iterator<Item = [u8; 4]> + '_ {
        let down = share(y, self.h);
        self.across.iter().map(move |a| self.ramp[a + down])
    }
}

/// The mean color of a picture (XRGB8888), sRGB: averaged in linear light, as the eye would
/// see it from far.
pub fn mean(px: &[u8]) -> [u8; 3] {
    let mut seen = [[0u64; 256]; 3];
    for p in px.as_chunks::<4>().0 {
        for (c, levels) in seen.iter_mut().enumerate() {
            levels[p[c] as usize] += 1;
        }
    }
    let n = (px.len() / 4).max(1) as f64;
    let of = |levels: &[u64; 256]| {
        let light = levels.iter().enumerate().map(|(v, n)| *n as f64 * linear(v as f64 / 255.0)).sum::<f64>() / n;
        (encoded(light) * 255.0).round() as u8
    };
    [of(&seen[2]), of(&seen[1]), of(&seen[0])]
}

/// sRGB's curve, from a value to light and back (0 to 1).
fn linear(v: f64) -> f64 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn encoded(l: f64) -> f64 {
    if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 }
}

/// What the control socket reports of the gradient kept.
#[derive(Clone, Copy, Default, Debug)]
pub struct Stats {
    /// How many times one was made, and what the last took (made and given to the renderer).
    pub makes: u64,
    pub made_ms: f64,
    /// The size in pixels of what was last shown; (0, 0): nothing was.
    pub size: (i32, i32),
}

/// A screen's gradient, kept between frames.
pub struct Kept<T> {
    /// What the copy was made for; None: nothing yet.
    of: Option<(Source, Size<i32, Physical>)>,
    /// None: the renderer could not take it.
    tex: Option<T>,
    /// Its element's: a new picture is a new element, drawn whole.
    id: Id,
    pub stats: Stats,
}

impl<T> Default for Kept<T> {
    fn default() -> Self {
        Kept { of: None, tex: None, id: Id::new(), stats: Stats::default() }
    }
}

impl<T: Holds> Kept<T> {
    /// The wallpaper as an element over the whole of a pass of `px` pixels: the chosen picture, or
    /// the gradient, made first if the kept one is not of that size. None: there is no wallpaper.
    pub fn element(&mut self, r: &mut T::By, wallpaper: &Wallpaper, px: Size<i32, Physical>) -> Option<FullElement<T>> {
        if let Some((picture, tex)) = wallpaper.at(px).and_then(|p| Some((p, T::of(&p.held)?))) {
            (self.of, self.tex) = (None, None);
            self.stats.size = picture.size;
            return Some(FullElement::new(picture.id.clone(), r.context_id(), tex.clone(), cover(picture.size, px), px, DamageBag::default().snapshot()));
        }
        if wallpaper.is_awaited() && wallpaper.shown_without.get().is_none() {
            wallpaper.shown_without.set(Some(Instant::now()));
        }
        if self.of != Some((wallpaper.source, px)) {
            // The old copy given back before the new one is asked for.
            self.tex = None;
            self.of = Some((wallpaper.source, px));
            self.id = Id::new();
            self.stats.size = (0, 0);
            if wallpaper.source == Source::Gradient && px.w > 0 && px.h > 0 {
                let t0 = Instant::now();
                let picture = gradient(px.w as usize, px.h as usize);
                match r.import_memory(&picture, Fourcc::Xrgb8888, (px.w, px.h).into(), false) {
                    Ok(tex) => {
                        self.tex = Some(tex);
                        self.stats = Stats { makes: self.stats.makes + 1, made_ms: t0.elapsed().as_secs_f64() * 1000.0, size: (px.w, px.h) };
                    }
                    Err(e) => tracing::warn!("wallpaper: the renderer did not take its {}x{} picture ({e:?}): a plain color instead", px.w, px.h),
                }
            }
        }
        let tex = self.tex.clone()?;
        let shown = Rectangle::<f64, BufferCoords>::from_size((px.w as f64, px.h as f64).into());
        Some(FullElement::new(self.id.clone(), r.context_id(), tex, shown, px, DamageBag::default().snapshot()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pixel of a gradient `w` wide, as R, G, B.
    fn at(px: &[u8], w: usize, x: usize, y: usize) -> [u8; 3] {
        let i = (y * w + x) * 4;
        [px[i + 2], px[i + 1], px[i]]
    }

    fn near(a: [u8; 3], b: [u8; 3], by: u8) -> bool {
        a.iter().zip(&b).all(|(a, b)| a.abs_diff(*b) <= by)
    }

    #[test]
    fn its_corners_are_its_colors_and_its_middle_line_joins_the_two_others() {
        for (w, h) in [(1280, 800), (800, 1280), (3840, 2160), (640, 640)] {
            let px = gradient(w, h);
            assert_eq!(px.len(), w * h * 4);
            assert_eq!(at(&px, w, 0, 0), GRADIENT[0], "{w}x{h}");
            assert_eq!(at(&px, w, w - 1, h - 1), GRADIENT[2], "{w}x{h}");
            for (x, y) in [(w - 1, 0), (0, h - 1), (w / 2, h / 2)] {
                assert!(near(at(&px, w, x, y), GRADIENT[1], 1), "{w}x{h} at {x}, {y}: {:?}", at(&px, w, x, y));
            }
        }
    }

    /// Every pixel against the formula itself, a step of the ramp being no visible one.
    #[test]
    fn every_pixel_is_the_formulas() {
        let (w, h) = (321, 97);
        let px = gradient(w, h);
        for y in 0..h {
            for x in 0..w {
                let t = (x as f64 + 0.5) / w as f64 + (y as f64 + 0.5) / h as f64;
                let i = if t < 1.0 { 0 } else { 1 };
                for ((a, b), got) in GRADIENT[i].iter().zip(GRADIENT[i + 1]).zip(at(&px, w, x, y)) {
                    let (a, b, got) = (*a as f64, b as f64, got as f64);
                    let want = a + (b - a) * (t - i as f64);
                    assert!((got - want).abs() < 0.53, "{x}, {y}: {got} for {want}");
                }
            }
        }
    }

    #[test]
    fn a_display_of_one_pixel_or_a_line_has_its_gradient() {
        assert!(near(at(&gradient(1, 1), 1, 0, 0), GRADIENT[1], 1));
        assert_eq!(gradient(1, 700).len(), 700 * 4);
        assert_eq!(gradient(700, 1).len(), 700 * 4);
        assert!(gradient(0, 0).is_empty());
    }

    #[test]
    fn a_picture_that_is_not_the_passes_size_covers_it_with_its_middle() {
        let part = |size, px: (i32, i32)| {
            let r = cover(size, px.into());
            (r.loc.x, r.loc.y, r.size.w, r.size.h)
        };
        assert_eq!(part((1280, 800), (1280, 800)), (0.0, 0.0, 1280.0, 800.0));
        assert_eq!(part((1280, 800), (2560, 1600)), (0.0, 0.0, 1280.0, 800.0));
        assert_eq!(part((1000, 500), (300, 300)), (250.0, 0.0, 500.0, 500.0));
        assert_eq!(part((500, 1000), (300, 300)), (0.0, 250.0, 500.0, 500.0));
        assert_eq!(part((1000, 500), (100, 200)), (375.0, 0.0, 250.0, 500.0));
    }

    #[test]
    fn a_picture_is_turned_to_the_renderers_order_and_the_gradient_is_behind_it() {
        let (w, h) = (5, 3);
        let under = gradient(w, h);
        let mut px: Vec<u8> = (0..w * h).flat_map(|i| [200, 100, 50, [255, 0, 128][i % 3]]).collect();
        over_gradient(&mut px, w, h);
        for (i, (p, under)) in px.chunks(4).zip(under.chunks(4)).enumerate() {
            match i % 3 {
                0 => assert_eq!(p, [50, 100, 200, 0xff]),
                1 => assert_eq!(p, under),
                _ => {
                    for ((got, over), under) in p.iter().zip([50.0, 100.0, 200.0]).zip(under) {
                        let want = (over * 128.0 + *under as f64 * 127.0) / 255.0;
                        assert!((*got as f64 - want).abs() <= 0.51, "{i}: {got} for {want}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_mean_is_of_light() {
        // Half black and half white: half the light, which is far above the middle value.
        let px: Vec<u8> = (0..100).flat_map(|i| if i % 2 == 0 { [0, 0, 0, 0xff] } else { [0xff, 0xff, 0xff, 0] }).collect();
        assert_eq!(mean(&px), [188, 188, 188]);
        // One color is its own mean, each channel in its place.
        for c in [[0x3d, 0x4a, 0x5c], [0, 128, 255], [1, 2, 3]] {
            let px: Vec<u8> = (0..64).flat_map(|_| [c[2], c[1], c[0], 0xff]).collect();
            assert_eq!(mean(&px), c);
        }
        assert_eq!(mean(&[]), [0, 0, 0]);
    }

    /// What `Wallpaper::new` takes from a small gradient holds for a display's.
    #[test]
    fn the_gradients_mean_is_the_same_at_every_size() {
        let small = Wallpaper::new(Source::Gradient).color.unwrap();
        for (w, h) in [(1280, 800), (2560, 1600), (1080, 1920)] {
            let whole = mean(&gradient(w, h));
            assert!(near(small, whole, 1), "{w}x{h}: {whole:?} and not {small:?}");
        }
        assert_eq!(Wallpaper::new(Source::None).color, None);
    }
}
