//! The wallpaper (T810): the lowest thing in the scene, drawn by the compositor itself, so that
//! no program runs to show it.
//!
//! - **What it shows** today is the desktop's gradient (`GRADIENT`), the colors that the
//!   background program drew (kit/apps/shell-background) and mixed as kit's renderer mixes
//!   them, in sRGB: that program over ours shows the same picture. A chosen picture comes next
//!   (T810's second part) and takes the gradient's place here.
//! - **One picture for a pass**, at exactly its pixels: made at the first frame and again when
//!   the pass's size changes (another mode, another scale of the shrink way), never for a
//!   frame. Only the renderer's copy is kept (`Kept`): the card's on OpenGL ES, pixman's own.
//! - **In the scene** it is opaque and never moves, so a frame in which nothing else changes
//!   draws nothing, what is hidden is not drawn, and a material's blur reads it as it reads
//!   anything behind a surface (blur.rs).
//! - **Its color** (`mean`): one for the whole picture, averaged in light and not in sRGB
//!   values, for what the compositor tints by it (T816). No client is told it.
//! - **A renderer that cannot take the picture**: the plain color every pass is cleared to
//!   (render.rs, `BG`) shows instead, said once, and it is tried again at another size.

use std::time::Instant;

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{ImportMem, Renderer, Texture, element::Id, utils::DamageBag},
    },
    utils::{Buffer as BufferCoords, Physical, Rectangle, Size},
};

use crate::render::FullElement;

/// The gradient's three colors, sRGB: the top left's, the middle's and the bottom right's.
pub const GRADIENT: [[u8; 3]; 3] = [[0x3d, 0x4a, 0x5c], [0x5b, 0x4a, 0x6b], [0x8a, 0x6a, 0x52]];

/// The steps the gradient is worked out in between two of its colors: a pixel is off by less
/// than a fiftieth of a level.
const STEPS: usize = 4096;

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
    /// The mean of the whole picture, sRGB; None with no wallpaper.
    pub color: Option<[u8; 3]>,
}

impl Wallpaper {
    pub fn new(source: Source) -> Wallpaper {
        // The gradient's mean does not depend on the display's size: worked out on a small one.
        let color = (source == Source::Gradient).then(|| mean(&gradient(256, 256)));
        Wallpaper { source, color }
    }
}

/// The gradient over `w` by `h` pixels (XRGB8888: B, G, R and a byte unused), as CSS draws
/// `to bottom right`: its first color in the top left corner, its last in the bottom right's,
/// and its middle one on the line through the two others, whatever the display's shape. So the
/// share of the way at a pixel is the mean of its shares of the width and of the height.
pub fn gradient(w: usize, h: usize) -> Vec<u8> {
    let ramp: Vec<[u8; 4]> = (0..2 * STEPS)
        .map(|i| {
            let (from, t) = (i / STEPS, ((i % STEPS) as f64 + 0.5) / STEPS as f64);
            let at = |c: usize| {
                let (a, b) = (GRADIENT[from][c] as f64, GRADIENT[from + 1][c] as f64);
                (a + (b - a) * t).round() as u8
            };
            [at(2), at(1), at(0), 0xff]
        })
        .collect();
    // A pixel's center, in steps: each under STEPS, so that two are under the ramp's length.
    let share = |i: usize, n: usize| (2 * i + 1) * STEPS / (2 * n);
    let across: Vec<usize> = (0..w).map(|x| share(x, w)).collect();
    let mut px = vec![0u8; w * h * 4];
    for (y, row) in px.chunks_exact_mut((w * 4).max(1)).enumerate() {
        let down = share(y, h);
        for (p, a) in row.chunks_exact_mut(4).zip(&across) {
            p.copy_from_slice(&ramp[a + down]);
        }
    }
    px
}

/// The mean color of a picture (XRGB8888), sRGB: averaged in linear light, as the eye would
/// see it from far.
pub fn mean(px: &[u8]) -> [u8; 3] {
    let mut seen = [[0u64; 256]; 3];
    for p in px.chunks_exact(4) {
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

/// What the control socket reports of the picture kept.
#[derive(Clone, Copy, Default, Debug)]
pub struct Stats {
    /// How many times one was made, and what the last took (made and given to the renderer).
    pub makes: u64,
    pub made_ms: f64,
    /// The kept picture's size in pixels; (0, 0): none is.
    pub size: (i32, i32),
}

/// A renderer's copy of the wallpaper, kept between frames.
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

impl<T: Texture + Clone> Kept<T> {
    /// The wallpaper as an element over the whole of a pass of `px` pixels, made first if the
    /// kept picture is not of that size; None: there is no wallpaper.
    pub fn element<R>(&mut self, r: &mut R, wallpaper: &Wallpaper, px: Size<i32, Physical>) -> Option<FullElement<T>>
    where
        R: Renderer<TextureId = T> + ImportMem,
    {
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
                for c in 0..3 {
                    let (a, b) = (GRADIENT[i][c] as f64, GRADIENT[i + 1][c] as f64);
                    let want = a + (b - a) * (t - i as f64);
                    let got = at(&px, w, x, y)[c] as f64;
                    assert!((got - want).abs() < 0.53, "{x}, {y}, {c}: {got} for {want}");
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
