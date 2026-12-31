//! The wallpaper (T810, T1528): the lowest thing in the scene, drawn by the compositor itself, so
//! that no program runs to show it.
//!
//! - **What it shows** is the picture that the person has chosen (chosen.rs), and without one the
//!   desktop's gradient (`GRADIENT`), the colors that the background program drew
//!   (desktop/apps/shell-background) and mixed as kit's renderer mixes them, in sRGB: that program over
//!   ours shows the same picture.
//! - **One picture for a pass**, at exactly its pixels, never made for a frame. Only the
//!   renderer's copy is kept: the card's on OpenGL ES, pixman's own.
//!   - The gradient is made at the first frame that shows it, and again when the pass's size changes
//!     (another mode, another scale of the shrink way). Each screen has its own (`Kept`).
//!   - A chosen picture comes ready from its thread and is given to the renderer in parts, between
//!     frames (`Wallpaper::part`), so that no frame waits for it. It is shown when all of it is in:
//!     until then the one before it is, stretched where the size is another (`cover`). Screens
//!     of one size share it.
//! - **Another choice fades in** (T2930): once every screen's picture of it is on the card, it is drawn
//!   over the one before, which stays whole under it, from nothing to all in `FADE`. So no frame
//!   holds neither. The one before is let go as the fade ends. A choice made meanwhile waits, the
//!   last one alone, and fades in after it: nothing jumps, and no third picture is mixed. The
//!   materials' fills and blurs follow each step. At once with no fade: the session's first choice,
//!   reduced motion, the screen locked or dark, a window over every whole screen.
//! - **In the scene** it is opaque and never moves but for that, so a frame in which nothing else changes
//!   draws nothing, what is hidden is not drawn, and a material's blur reads it as it reads
//!   anything behind a surface (blur.rs).
//! - **Its color** (`mean`): one for the whole picture, averaged in light and not in sRGB
//!   values, for what the compositor tints by it (T816). No client is told it.
//! - **Its colors by place** (`Coarse`, `Ground`): the mean of each cell of a grid over it, made
//!   once with the picture, for what is to look as if a blur of the wallpaper were behind it
//!   where none is made (T1608; fill.rs). A blur is never read back for it, nor a picture.
//! - **A renderer that cannot take the picture**: the gradient in place of a chosen one; in the
//!   gradient's, the plain color every pass is cleared to (render.rs, `BG`), said once, and it is tried
//!   again at another size.

use std::{
    cell::Cell,
    f64::consts::TAU,
    time::{Duration, Instant},
};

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
    blur::{SATURATION, cpu::saturated, sigma_px},
    chosen::{Chosen, Loaded},
    render::{BG, FullElement},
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

/// The time of the fade, in seconds, as the standard set of movements counts it (spring.rs): the
/// motion of a change in place (`motion-state`, kit/packages/style/utilities.css), which the blur of
/// the lock screen's picture goes by on Settings' Wallpaper page.
const FADE: f64 = 0.2;
/// The least share left of the way that is still a step: under half a level of any color.
const LEAST: f64 = 1.0 / 512.0;
/// The fade is over by then.
pub const FADE_END: Duration = Duration::from_millis(280);

/// The share of the new picture, `t` into the fade: a spring that does not swing.
pub fn share_at(t: Duration) -> f32 {
    let x = TAU / FADE * t.as_secs_f64();
    let left = (1.0 + x) * (-x).exp();
    if left < LEAST { 1.0 } else { (1.0 - left) as f32 }
}

/// The new picture coming in over the old one.
pub struct Fade {
    pub since: Instant,
    /// How much of the new one is seen.
    pub share: f32,
    /// Its own number among those of the session.
    pub turn: u64,
    /// The damage of its steps: a new one for each.
    bag: DamageBag<i32, BufferCoords>,
}

impl Fade {
    /// The next step.
    pub fn at(&mut self, share: f32) {
        self.share = share;
        // (All of any picture.)
        self.bag.add([Rectangle::from_size((1 << 20, 1 << 20).into())]);
    }
}

fn blend(from: [u8; 3], to: [u8; 3], share: f32) -> [u8; 3] {
    std::array::from_fn(|c| (f32::from(from[c]) + (f32::from(to[c]) - f32::from(from[c])) * share).round() as u8)
}

/// The cells of `Coarse`, across and down: on a laptop's display one is about as large as what a
/// blur mixes at a place.
const CELLS: usize = 16;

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
    /// The gradient's, and its colors by place; with no wallpaper, those of what is seen then.
    plain: Option<[u8; 3]>,
    plain_coarse: Coarse,
    pub chosen: Chosen,
    /// The pictures shown, all of one choice, one for each size. None: the gradient of `Kept`.
    pub pictures: Vec<Picture>,
    /// Those of a choice that is not shown yet, on the card and waiting for the other sizes, or for
    /// the fade that goes on.
    pub next: Vec<Picture>,
    /// While a fade goes on, those it goes from. None: the gradient of `Kept`.
    pub old: Vec<Picture>,
    pub fade: Option<Fade>,
    /// The check's: every fade held that long after its start.
    pub held: Option<Duration>,
    /// Fades since the start.
    pub fades: u64,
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
    coarse: Coarse,
    /// Its element's: a new picture is a new element, drawn whole.
    id: Id,
    held: Held,
}

/// The renderer's own kind of a picture.
pub enum Held {
    Gles(GlesTexture),
    /// `through`: the same pixels said to have an alpha (all of it 255), for a fade. Smithay's pixman
    /// renderer draws a picture whose format has none in place of what is under it, at any strength.
    /// (Dropped first: it looks into `tex`'s memory.)
    Pixman { through: PixmanTexture, tex: PixmanTexture },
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
    /// The same to be drawn over another, seen through it.
    fn through(held: &Held) -> Option<&Self> {
        Self::of(held)
    }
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
        let image = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, Fourcc::Xrgb8888, size).map_err(|e| format!("{e:?}"))?;
        held_by_pixman(image)
    }

    fn of(held: &Held) -> Option<&Self> {
        if let Held::Pixman { tex, .. } = held { Some(tex) } else { None }
    }

    fn through(held: &Held) -> Option<&Self> {
        if let Held::Pixman { through, .. } = held { Some(through) } else { None }
    }
}

/// pixman's two views of one picture's pixels (`Held::Pixman`).
fn held_by_pixman(image: pixman::Image<'static, 'static>) -> Result<Held, String> {
    let (w, h, stride) = (image.width(), image.height(), image.stride());
    // SAFETY: the pointer to the image's own pixels, kept in the view that is held beside the image
    // and dropped before it (`Held`'s order), and by no element longer than its frame. Both are only
    // read once the picture is in; the parts are written through the image, between frames. No Rust
    // reference to the pixels is formed.
    let through = unsafe { pixman::Image::from_raw_mut(pixman::FormatCode::A8R8G8B8, w, h, image.data(), stride, false) }.map_err(|_| "pixman: no image".to_string())?;
    Ok(Held::Pixman { through: through.into(), tex: image.into() })
}

impl Wallpaper {
    pub fn new(source: Source) -> Wallpaper {
        // The gradient's colors do not depend on the display's size: worked out on a small one.
        let (color, plain_coarse) = match source {
            Source::Gradient => {
                let px = gradient(256, 256);
                (Some(mean(&px)), Coarse::of(&px, (256, 256)))
            }
            Source::None => {
                let [r, g, b, _] = BG.map(|v| (v * 255.0).round() as u8);
                (None, Coarse::of(&[b, g, r, 0xff], (1, 1)))
            }
        };
        Wallpaper {
            source,
            color,
            plain: color,
            plain_coarse,
            chosen: Chosen::default(),
            pictures: Vec::new(),
            next: Vec::new(),
            old: Vec::new(),
            fade: None,
            held: None,
            fades: 0,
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
        at(&self.pictures, px)
    }

    pub fn largest(&self) -> Option<&Picture> {
        largest(&self.pictures)
    }

    /// The color of what such a pass shows.
    pub fn color_at(&self, px: Size<i32, Physical>) -> Option<[u8; 3]> {
        let color = |p: Option<&Picture>| p.filter(|p| p.name.is_some()).map(|p| p.color).or(self.plain);
        let new = color(self.at(px));
        match (&self.fade, new) {
            (Some(fade), Some(new)) => Some(blend(color(at(&self.old, px)).unwrap_or(new), new, fade.share)),
            _ => new,
        }
    }

    /// Takes the pictures that wait in the place of those shown; `is_faded`: by a fade.
    pub fn swap(&mut self, is_faded: bool) {
        let old = std::mem::replace(&mut self.pictures, std::mem::take(&mut self.next));
        self.fade = is_faded.then(|| {
            self.fades += 1;
            self.old = old;
            Fade { since: Instant::now(), share: 0.0, turn: self.fades, bag: DamageBag::default() }
        });
    }

    /// The fade is over: what it came from is let go.
    pub fn end_fade(&mut self) {
        self.fade = None;
        self.old = Vec::new();
    }

    /// What such a pass shows, by place. `scale`: the pass's.
    pub fn ground(&self, px: Size<i32, Physical>, scale: f64) -> Ground<'_> {
        fn of(p: Option<&Picture>, px: Size<i32, Physical>) -> (Option<&Picture>, Rectangle<f64, BufferCoords>) {
            let Some(p) = p.filter(|p| p.name.is_some()) else { return (None, Rectangle::from_size((1.0, 1.0).into())) };
            let (part, (w, h)) = (cover(p.size, px), (p.size.0 as f64, p.size.1 as f64));
            (Some(p), Rectangle::new((part.loc.x / w, part.loc.y / h).into(), (part.size.w / w, part.size.h / h).into()))
        }
        let (new, shown) = of(self.at(px), px);
        let from = self.fade.as_ref().map(|fade| {
            let (old, shown) = of(at(&self.old, px), px);
            (old.map_or(&self.plain_coarse, |p| &p.coarse), shown, fade.share)
        });
        Ground { coarse: new.map_or(&self.plain_coarse, |p| &p.coarse), shown, from, px, reach: sigma_px(scale) }
    }

    /// Gives the renderer the next part of the picture that is coming. Once it has all of it, the
    /// picture waits (`next`; chosen.rs says when it is shown), and what it was made of is given back.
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
        self.next.retain(|p| p.name == loaded.name);
        self.next.push(Picture { name: loaded.name.clone(), px: loaded.px, size: loaded.size, color: loaded.color, coarse: loaded.coarse.clone(), id: Id::new(), held });
        Ok(Some(loaded))
    }
}

fn largest(pictures: &[Picture]) -> Option<&Picture> {
    pictures.iter().max_by_key(|p| i64::from(p.size.0) * i64::from(p.size.1))
}

/// The one of `pictures` for a pass of `px` pixels: the one made for it, else the largest there is.
fn at(pictures: &[Picture], px: Size<i32, Physical>) -> Option<&Picture> {
    pictures.iter().find(|p| p.px == px).or_else(|| largest(pictures))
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

/// A picture's colors by place, row by row: each cell the mean of its pixels as a blur mixes them,
/// in sRGB values, with a blur's saturation (blur.rs), 0 to 1.
#[derive(Clone, Debug)]
pub struct Coarse(Vec<[f32; 3]>);

impl Coarse {
    /// Of a picture of `size` (XRGB8888). One with fewer pixels than cells has a pixel in several.
    pub fn of(px: &[u8], size: (usize, usize)) -> Coarse {
        let (w, h) = (size.0.max(1), size.1.max(1));
        let pixels = |i: usize, n: usize| (i * n / CELLS)..((i + 1) * n / CELLS).max(i * n / CELLS + 1);
        let rows: Vec<&[u8]> = px.chunks_exact(w * 4).collect();
        let cell = |i: usize| {
            let (mut sum, mut n) = ([0u64; 3], 0u64);
            for row in rows.get(pixels(i / CELLS, h)).unwrap_or_default() {
                for p in row[pixels(i % CELLS, w).start * 4..pixels(i % CELLS, w).end * 4].as_chunks::<4>().0 {
                    sum = [sum[0] + u64::from(p[2]), sum[1] + u64::from(p[1]), sum[2] + u64::from(p[0])];
                    n += 1;
                }
            }
            saturated(sum.map(|v| (v as f64 / (n.max(1) * 255) as f64) as f32), SATURATION)
        };
        Coarse((0..CELLS * CELLS).map(cell).collect())
    }

    /// The mean of a part of it, given in shares of its width and of its height. It follows the
    /// part: each cell counts by how much of it the part has.
    fn mean(&self, across: (f64, f64), down: (f64, f64)) -> [f32; 3] {
        let had = |(from, to): (f64, f64)| {
            // (Never nothing, however thin the part or far out.)
            let from = (from * CELLS as f64).clamp(0.0, CELLS as f64 - 0.01);
            let to = (to * CELLS as f64).clamp(from + 0.01, CELLS as f64);
            move |i: usize| ((to.min(i as f64 + 1.0) - from.max(i as f64)).max(0.0) / (to - from)) as f32
        };
        let (across, down) = (had(across), had(down));
        self.0.iter().enumerate().fold([0.0; 3], |sum, (i, cell)| {
            let share = across(i % CELLS) * down(i / CELLS);
            [sum[0] + cell[0] * share, sum[1] + cell[1] * share, sum[2] + cell[2] * share]
        })
    }
}

/// What a pass shows of the wallpaper, by place.
#[derive(Clone, Copy, Debug)]
pub struct Ground<'a> {
    coarse: &'a Coarse,
    /// The part of the picture that covers the pass, in shares of the picture.
    shown: Rectangle<f64, BufferCoords>,
    /// During a fade: the one it comes from, and how much of the other is seen.
    from: Option<(&'a Coarse, Rectangle<f64, BufferCoords>, f32)>,
    /// The pass's pixels, and how far a blur reaches there.
    px: Size<i32, Physical>,
    reach: f64,
}

impl Ground<'_> {
    /// The one color nearest to a blur of the wallpaper over `at` (0 to 1): the mean of what lies
    /// there and as far round it as a blur reaches. So what moves a little changes a little, and
    /// however thin it is there is no jump as it goes from one cell to the next.
    pub fn even(&self, at: Rectangle<i32, Physical>) -> [f32; 3] {
        let part = |from: i32, len: i32, px: i32, shown: (f64, f64)| {
            let share = |v: f64| shown.0 + (v / f64::from(px.max(1))).clamp(0.0, 1.0) * shown.1;
            (share(f64::from(from) - self.reach), share(f64::from(from) + f64::from(len) + self.reach))
        };
        let of = |coarse: &Coarse, shown: Rectangle<f64, BufferCoords>| {
            let (loc, size) = (shown.loc, shown.size);
            coarse.mean(part(at.loc.x, at.size.w, self.px.w, (loc.x, size.w)), part(at.loc.y, at.size.h, self.px.h, (loc.y, size.h)))
        };
        let new = of(self.coarse, self.shown);
        let Some((coarse, shown, share)) = self.from else { return new };
        let old = of(coarse, shown);
        std::array::from_fn(|c| old[c] + (new[c] - old[c]) * share)
    }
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
    /// The wallpaper as elements over the whole of a pass of `px` pixels, front to back: the chosen
    /// picture, or the gradient, made first if the kept one is not of that size. During a fade the one
    /// it goes to, seen through, and the one it comes from under it. None: there is no wallpaper.
    pub fn elements(&mut self, r: &mut T::By, wallpaper: &Wallpaper, px: Size<i32, Physical>) -> [Option<FullElement<T>>; 2] {
        if let Some((picture, tex)) = wallpaper.at(px).and_then(|p| Some((p, T::of(&p.held)?))) {
            let element = |r: &mut T::By, p: &Picture, tex: &T| {
                FullElement::new(p.id.clone(), r.context_id(), tex.clone(), cover(p.size, px), px, DamageBag::default().snapshot())
            };
            let under = wallpaper.fade.as_ref().and_then(|_| match at(&wallpaper.old, px) {
                Some(p) => T::of(&p.held).map(|tex| element(r, p, tex)),
                // From the gradient of the frames' own.
                None => self.tex.as_ref().filter(|_| self.of == Some((wallpaper.source, px))).map(|tex| {
                    FullElement::new(self.id.clone(), r.context_id(), tex.clone(), whole(px), px, DamageBag::default().snapshot())
                }),
            });
            if wallpaper.fade.is_none() {
                (self.of, self.tex) = (None, None);
            }
            self.stats.size = picture.size;
            let over = match (&wallpaper.fade, &under, T::through(&picture.held)) {
                (Some(fade), Some(_), Some(through)) => FullElement::seen(picture.id.clone(), r.context_id(), through.clone(), cover(picture.size, px), Rectangle::from_size(px), fade.bag.snapshot(), fade.share),
                // (With nothing under it, it is shown whole.)
                _ => element(r, picture, tex),
            };
            return [Some(over), under];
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
        let own = self.tex.clone().map(|tex| FullElement::new(self.id.clone(), r.context_id(), tex, whole(px), px, DamageBag::default().snapshot()));
        [own, None]
    }
}

/// All of a picture of `px` pixels.
fn whole(px: Size<i32, Physical>) -> Rectangle<f64, BufferCoords> {
    Rectangle::from_size((px.w as f64, px.h as f64).into())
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

    /// A picture of `w` by `h` pixels, each as `of` says (R, G, B).
    fn picture(w: usize, h: usize, of: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
        (0..w * h).map(|i| of(i % w, i / w)).flat_map(|[r, g, b]| [b, g, r, 0xff]).collect()
    }

    fn part(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Physical> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    /// One color, by place: that color with a blur's saturation, wherever and however large the part.
    #[test]
    fn the_even_color_over_one_color_is_that_of_its_blur() {
        let c = [0x40, 0x70, 0xa0];
        for (w, h) in [(1, 1), (5, 3), (64, 40), (321, 97)] {
            let coarse = Coarse::of(&picture(w, h, |_, _| c), (w, h));
            let shown = Rectangle::from_size((1.0, 1.0).into());
            let ground = Ground { coarse: &coarse, shown, from: None, px: (1280, 800).into(), reach: 30.0 };
            let want = saturated(c.map(|v| f32::from(v) / 255.0), SATURATION);
            for at in [part(0, 0, 1280, 800), part(100, 100, 300, 24), part(-500, 0, 20, 20), part(5000, 5000, 1, 1), part(640, 400, 0, 0)] {
                let got = ground.even(at);
                assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.002), "{w}x{h}, {at:?}: {got:?} for {want:?}");
            }
        }
    }

    /// Black at the left and white at the right: the color is of the part's own place, and as the part
    /// goes across, each step of a point changes it by little, a thin one too.
    #[test]
    fn the_even_color_follows_its_place_with_no_jump() {
        let coarse = Coarse::of(&picture(640, 400, |x, _| if x < 320 { [0; 3] } else { [255; 3] }), (640, 400));
        let shown = Rectangle::from_size((1.0, 1.0).into());
        let ground = Ground { coarse: &coarse, shown, from: None, px: (1280, 800).into(), reach: 30.0 };
        for (w, most) in [(300, 0.004), (24, 0.013)] {
            let over = |x: i32| ground.even(part(x, 200, w, 100))[0];
            assert!(over(0) < 0.001 && over(1280 - w) > 0.999);
            assert!((over(640 - w / 2) - 0.5).abs() < 0.001);
            for x in 0..1280 - w {
                assert!((-0.0001..most).contains(&(over(x + 1) - over(x))), "{w} wide at {x}: {} then {}", over(x), over(x + 1));
            }
        }
    }

    /// A picture wider than the screen: what is cut away does not count.
    #[test]
    fn the_even_color_is_of_what_the_screen_shows() {
        // Its middle half is seen, white; red beside it.
        let (w, h) = (640, 160);
        let mut wallpaper = Wallpaper::new(Source::Gradient);
        let gradient = wallpaper.ground((320, 160).into(), 1.0).even(part(0, 0, 320, 160));
        let px = picture(w, h, |x, _| if (160..480).contains(&x) { [255; 3] } else { [255, 0, 0] });
        let held = held_by_pixman(pixman::Image::new(pixman::FormatCode::X8R8G8B8, 1, 1, false).unwrap()).unwrap();
        let own = Picture { name: Some("it".into()), px: (320, 160).into(), size: (w as i32, h as i32), color: [0; 3], coarse: Coarse::of(&px, (w, h)), id: Id::new(), held };
        wallpaper.pictures.push(own);
        let white = |c: [f32; 3]| c.iter().all(|v| (v - 1.0).abs() < 0.001);
        for at in [part(0, 0, 320, 160), part(0, 0, 10, 10), part(310, 150, 10, 10)] {
            let got = wallpaper.ground((320, 160).into(), 1.0).even(at);
            assert!(white(got), "{at:?}: {got:?}");
        }
        let whole = wallpaper.ground((640, 160).into(), 1.0);
        assert!(!white(whole.even(part(0, 0, 640, 160))));
        // What is beside a part counts as far as a blur reaches: the red is 180 points from one of
        // these and 10 from the other.
        assert!(white(whole.even(part(280, 0, 20, 160))) && !white(whole.even(part(450, 0, 20, 160))));
        // The gradient, once it is back in the picture's place.
        wallpaper.pictures[0].name = None;
        assert_eq!(wallpaper.ground((320, 160).into(), 1.0).even(part(0, 0, 320, 160)), gradient);
    }

    #[test]
    fn a_fade_goes_from_nothing_to_all_and_ends_in_time() {
        let at = |ms| share_at(Duration::from_millis(ms));
        assert_eq!(at(0), 0.0);
        assert!((0..400).all(|ms| at(ms) <= at(ms + 1)));
        // Most of the way at half its time, and whole, in one step of less than half a level, by its end.
        assert!(at(100) > 0.75 && at(100) < 0.9, "{}", at(100));
        assert!(share_at(FADE_END) == 1.0 && at(240) < 1.0);
        assert_eq!(blend([0, 100, 255], [255, 100, 0], 0.0), [0, 100, 255]);
        assert_eq!(blend([0, 100, 255], [255, 100, 0], 1.0), [255, 100, 0]);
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
