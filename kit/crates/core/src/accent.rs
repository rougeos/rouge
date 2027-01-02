//! The accent a person chose, and every color made from it by one rule (design/accent.md, T1530).
//!
//! The theme names each of these colors beside our own: `var(--chosen-accent, light-dark(…))`. A
//! class keeps the name when it is compiled ([`crate::style::ColorValue::Chosen`]), and the color
//! is filled in here when an element is built, as light and dark are. Until someone chooses, our
//! own stands.
//!
//! The rule works in OKLCH, where a step of lightness looks alike in every hue. For our own accent
//! it gives the theme's own values, to the bit.

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};

use serde::Deserialize;

use crate::style::Color;

/// What a color made from the accent is for, by the name of its token in `design/theme.css`.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Part {
    /// The accent itself, as a fill, a mark or a caret.
    Accent,
    /// A control in the accent while it is pressed.
    AccentActive,
    /// A mark on the accent: the check, the radio's dot.
    OnAccent,
    /// Words and icons on the accent.
    AccentInk,
    /// Words on a fill of the accent's ink.
    OnAccentInk,
    /// A selected row under the usual words.
    AccentTint,
    /// The ring around what has the keyboard.
    FocusRing,
    /// Selected text.
    Selection,
    /// A window's three controls (T2306): the face of the second and of the third (the first's is
    /// the accent itself); and of each, the face lit at its top and its bottom, the fine rim inside
    /// its top edge and the light line under the rim, both of which dark draws in white.
    WindowMinimize,
    WindowZoom,
    WindowCloseTop,
    WindowCloseBottom,
    WindowCloseRim,
    WindowCloseLine,
    WindowMinimizeTop,
    WindowMinimizeBottom,
    WindowMinimizeRim,
    WindowMinimizeLine,
    WindowZoomTop,
    WindowZoomBottom,
    WindowZoomRim,
    WindowZoomLine,
}

impl Part {
    /// The part whose token has this name, without its `--color-`.
    pub fn named(token: &str) -> Option<Part> {
        Part::deserialize(serde::de::value::StrDeserializer::<serde::de::value::Error>::new(token)).ok()
    }
}

/// The contrast that words need on what is under them (WCAG's, for text of the usual size).
const READS: f64 = 4.5;
/// White marks stay white down to this contrast, just under what they have on our own yellow
/// (1.91): that they are white on it is the owner's choice. On a lighter accent they take the ink.
const MARKED: f64 = 1.9;
const DARK_INK: Color = Color::rgb(0x1a1a1a);
/// The lightness an accent may have in light and in dark: a lighter one is lost on the white of a
/// window, and a darker one on the black of one.
const LIGHT: (f64, f64) = (0.45, 0.8);
const DARK: (f64, f64) = (0.56, 0.682);
/// A color that comes down for dark loses this much of its chroma for each step of lightness, and
/// a yellow or an orange turns this many degrees toward red, since a yellow that is only darkened
/// goes green. Both as between the theme's own two yellows.
const PALER: f64 = 0.93;
const TURN: f64 = 97.3;
const WARM: std::ops::Range<f64> = 45.0..110.0;
/// A window's three controls: how much lower in OKLCH's lightness each is than the accent, the
/// degrees of hue each turns per step (a warm one, between yellow-green and violet-red, toward
/// red), and how much HSL's lightness of a face moves for its top, bottom, rim and line (T2306).
const WINDOW_STEPS: [f64; 3] = [0.0, 0.06, 0.115];
const WINDOW_TURN_WARM: f64 = -13.0;
const WINDOW_TURN: f64 = 8.0;
const WINDOW_LIGHT: [f64; 4] = [0.055, -0.035, -0.14, 0.3];
/// What is left of the accent's lightness and chroma under a press: 30% black, mixed in Oklab.
const PRESSED: f64 = 0.7;
/// The chrome, the ground on which a tinted row is the hardest to read, and its second words.
const CHROME: [Color; 2] = [Color::rgb(0xe5e5e5), Color::rgb(0x181818)];
const SECOND: [Color; 2] = [Color { a: 148, ..Color::BLACK }, Color { a: 148, ..Color::WHITE }];
/// The tint's own strength over it, in light and in dark (25% and 30%).
const TINT: [u8; 2] = [64, 77];

/// The colors made from one accent, for light and for dark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    sides: [Side; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Side {
    /// Close, minimize and zoom, each its face, top, bottom, rim and line ([`Shade`]).
    window: [[Color; 5]; 3],
    accent: Color,
    active: Color,
    mark: Color,
    ink: Color,
    on_ink: Color,
    /// How much of its own strength the tint keeps, from 0 to 1.
    tint: f64,
}

impl Accent {
    pub fn of(chosen: Color) -> Accent {
        let light = light(chosen);
        Accent { sides: [Side::of(light, 0), Side::of(dark(light), 1)] }
    }

    /// The color of `part`. How see-through it is comes from `own`, the theme's color in its place
    /// (a class may have asked for less of it: `bg-accent/20`).
    pub fn color(&self, part: Part, is_dark: bool, own: Color) -> Color {
        let side = &self.sides[is_dark as usize];
        let color = match part {
            Part::Accent | Part::FocusRing | Part::Selection => side.accent,
            Part::AccentTint => return thinner(side.accent, own.a, side.tint),
            Part::AccentActive => side.active,
            Part::OnAccent => side.mark,
            Part::AccentInk => side.ink,
            Part::OnAccentInk => side.on_ink,
            Part::WindowMinimize => side.window[1][Shade::Face as usize],
            Part::WindowZoom => side.window[2][Shade::Face as usize],
            Part::WindowCloseTop => side.window[0][Shade::Top as usize],
            Part::WindowCloseBottom => side.window[0][Shade::Bottom as usize],
            Part::WindowCloseRim => side.window[0][Shade::Rim as usize],
            Part::WindowCloseLine => side.window[0][Shade::Line as usize],
            Part::WindowMinimizeTop => side.window[1][Shade::Top as usize],
            Part::WindowMinimizeBottom => side.window[1][Shade::Bottom as usize],
            Part::WindowMinimizeRim => side.window[1][Shade::Rim as usize],
            Part::WindowMinimizeLine => side.window[1][Shade::Line as usize],
            Part::WindowZoomTop => side.window[2][Shade::Top as usize],
            Part::WindowZoomBottom => side.window[2][Shade::Bottom as usize],
            Part::WindowZoomRim => side.window[2][Shade::Rim as usize],
            Part::WindowZoomLine => side.window[2][Shade::Line as usize],
        };
        Color { a: own.a, ..color }
    }
}

/// A window control's colors, in the order of [`Side::window`]'s.
enum Shade {
    Face,
    Top,
    Bottom,
    Rim,
    Line,
}

/// The face of a window's control, `index` 0 for close, and the four colors drawn on it. The second
/// and third are deeper by turning the color toward its neighbor rather than by adding black, which
/// makes a yellow brown (the owner's choice, T2306); a warm color turns toward red, another toward
/// violet. A gray has no color to turn and only darkens.
fn window_control(accent: Color, index: usize, is_dark: bool) -> [Color; 5] {
    let [l, c, h] = to_lch(accent);
    let turn = if !(120.0..=330.0).contains(&h) { WINDOW_TURN_WARM } else { WINDOW_TURN };
    let step = index as f64;
    let face = if index == 0 {
        accent
    } else {
        let (l, h) = (l - WINDOW_STEPS[index], h + turn * step);
        // Out of what a screen shows, the chroma gives way by a twenty-fifth at a time: a little
        // more than `from_lch` takes, as in the design the owner chose.
        let mut c = c * (1.0 - 0.02 * step);
        while c > 0.002 && linear_of([l, c, h]).iter().any(|v| !(-0.001..=1.001).contains(v)) {
            c *= 0.96;
        }
        from_lch([l, c, h])
    };
    let [top, bottom, rim, line] = WINDOW_LIGHT.map(|by| lighten(face, by));
    // Dark keeps its white edge: how much of it shows is the theme's.
    let (rim, line) = if is_dark { (Color::WHITE, Color::WHITE) } else { (rim, line) };
    [face, top, bottom, rim, line]
}

/// `color` with HSL's lightness moved by `by` (from 0 to 1), its hue and saturation kept.
fn lighten(color: Color, by: f64) -> Color {
    let rgb = [color.r, color.g, color.b].map(|v| f64::from(v) / 255.0);
    let (low, high) = (rgb.into_iter().fold(1.0, f64::min), rgb.into_iter().fold(0.0, f64::max));
    let (light, chroma) = ((high + low) / 2.0, high - low);
    let saturation = if chroma == 0.0 { 0.0 } else { chroma / (1.0 - (2.0 * light - 1.0).abs()) };
    let next = (light + by).clamp(0.0, 1.0);
    let spread = saturation * (1.0 - (2.0 * next - 1.0).abs());
    // Each channel keeps its place between the lowest and the highest.
    let [r, g, b] = rgb.map(|v| {
        let place = if chroma == 0.0 { 0.5 } else { (v - low) / chroma };
        ((next + (place - 0.5) * spread) * 255.0).round().clamp(0.0, 255.0) as u8
    });
    Color { r, g, b, a: 255 }
}

/// `color` at `share` of the strength `a`.
fn thinner(color: Color, a: u8, share: f64) -> Color {
    Color { a: (f64::from(a) * share).round() as u8, ..color }
}

impl Side {
    fn of(accent: Color, side: usize) -> Side {
        let [l, c, h] = to_lch(accent);
        let ink = if contrast(Color::WHITE, accent) >= READS {
            Color::WHITE
        } else if contrast(DARK_INK, accent) >= READS {
            DARK_INK
        } else {
            // It reads wherever white does not.
            Color::BLACK
        };
        let reads = |share: f64| {
            let row = over(thinner(accent, TINT[side], share), CHROME[side]);
            contrast(over(SECOND[side], row), row) >= READS
        };
        Side {
            window: [0, 1, 2].map(|index| window_control(accent, index, side == 1)),
            accent,
            active: from_lch([l * PRESSED, c * PRESSED, h]),
            mark: if contrast(Color::WHITE, accent) >= MARKED { Color::WHITE } else { ink },
            ink,
            on_ink: if ink == Color::WHITE { DARK_INK } else { Color::WHITE },
            tint: (0..20).map(|step| 1.0 - f64::from(step) * 0.05).find(|&share| reads(share)).unwrap_or(0.0),
        }
    }
}

/// The accent in light: what was chosen, but for one too light or too dark to be seen as itself.
fn light(chosen: Color) -> Color {
    let [l, c, h] = to_lch(chosen);
    let to = l.clamp(LIGHT.0, LIGHT.1);
    if to == l { Color { a: 255, ..chosen } } else { from_lch([to, c, h]) }
}

/// The accent in dark, from the one in light.
fn dark(light: Color) -> Color {
    let [l, c, h] = to_lch(light);
    let to = l.clamp(DARK.0, DARK.1);
    if to == l {
        return light;
    }
    let down = (l - to).max(0.0);
    from_lch([to, c * (1.0 - PALER * down), if WARM.contains(&h) { h - TURN * down } else { h }])
}

//
// The one the person chose.
//

/// Our own, the theme's `--color-accent` in light.
const OURS: Color = Color::rgb(0xf0b100);

/// `1 << 24` and its red, green and blue; 0 while it is ours.
static CHOSEN: AtomicU32 = AtomicU32::new(0);

thread_local! {
    /// The last accent asked for on this thread, by its number in [`CHOSEN`].
    static MADE: Cell<(u32, Option<Accent>)> = const { Cell::new((0, None)) };
    /// The accent of the picture this thread draws, if it has one of its own ([`within`]).
    static OF_PICTURE: Cell<Option<u32>> = const { Cell::new(None) };
}

fn number(chosen: Option<Color>) -> u32 {
    chosen.filter(|c| *c != OURS).map_or(0, |c| 1 << 24 | u32::from_be_bytes([0, c.r, c.g, c.b]))
}

/// The desktop's word on the accent: `None` where it gives none, and ours stands. True when it is
/// another one than before.
pub fn choose(chosen: Option<Color>) -> bool {
    let now = number(chosen);
    CHOSEN.swap(now, Ordering::Relaxed) != now
}

/// The accent in light, ours or the person's: what a drawing takes its own colors from.
pub fn now() -> Color {
    color(Part::Accent, false, OURS)
}

/// Runs `draw` with another accent than the person's, for a picture that shows one.
pub fn within<R>(accent: Option<Color>, draw: impl FnOnce() -> R) -> R {
    struct Back(Option<u32>);
    impl Drop for Back {
        fn drop(&mut self) {
            OF_PICTURE.set(self.0);
        }
    }
    let Some(accent) = accent else { return draw() };
    let _back = Back(OF_PICTURE.replace(Some(number(Some(accent)))));
    draw()
}

/// A number that is another one when the accent is; 0 for ours.
pub fn key() -> u32 {
    OF_PICTURE.get().unwrap_or_else(|| CHOSEN.load(Ordering::Relaxed))
}

/// The color of `part` in the accent as it is now; `own` until someone chooses.
pub fn color(part: Part, is_dark: bool, own: Color) -> Color {
    let key = key();
    if key == 0 {
        return own;
    }
    let (made, accent) = MADE.get();
    let accent = accent.filter(|_| made == key).unwrap_or_else(|| {
        let accent = Accent::of(Color::rgb(key & 0xff_ffff));
        MADE.set((key, Some(accent)));
        accent
    });
    accent.color(part, is_dark, own)
}

//
// Color.
//

fn to_linear(v: u8) -> f64 {
    let v = f64::from(v) / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn to_encoded(v: f64) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let v = if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (v * 255.0).round() as u8
}

/// An opaque color from its linear red, green and blue.
pub fn from_linear(rgb: [f32; 3]) -> Color {
    let [r, g, b] = rgb.map(|v| to_encoded(f64::from(v)));
    Color { r, g, b, a: 255 }
}

/// Lightness from 0 to 1, chroma, and the hue in degrees.
fn to_lch(color: Color) -> [f64; 3] {
    let [r, g, b] = [color.r, color.g, color.b].map(to_linear);
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
    let y = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
    [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, a.hypot(y), y.atan2(a).to_degrees().rem_euclid(360.0)]
}

/// Linear red, green and blue of a lightness, chroma and hue, which may be outside what is shown.
fn linear_of([lightness, chroma, hue]: [f64; 3]) -> [f64; 3] {
    let (a, y) = (chroma * hue.to_radians().cos(), chroma * hue.to_radians().sin());
    let l = (lightness + 0.3963377774 * a + 0.2158037573 * y).powi(3);
    let m = (lightness - 0.1055613458 * a - 0.0638541728 * y).powi(3);
    let s = (lightness - 0.0894841775 * a - 1.291485548 * y).powi(3);
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
    ]
}

/// The nearest color of that lightness and hue that a display has: only the chroma gives way.
fn from_lch([lightness, chroma, hue]: [f64; 3]) -> Color {
    let rgb = |chroma: f64| linear_of([lightness, chroma, hue]);
    let is_shown = |rgb: &[f64; 3]| rgb.iter().all(|v| (-1e-4..=1.0 + 1e-4).contains(v));
    let mut chroma = chroma;
    while chroma > 0.0 && !is_shown(&rgb(chroma)) {
        chroma = (chroma - 0.002).max(0.0);
    }
    let [r, g, b] = rgb(chroma).map(to_encoded);
    Color { r, g, b, a: 255 }
}

/// WCAG's contrast of two opaque colors, from 1 to 21.
pub fn contrast(a: Color, b: Color) -> f64 {
    let luminance = |c: Color| 0.2126 * to_linear(c.r) + 0.7152 * to_linear(c.g) + 0.0722 * to_linear(c.b);
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `top` over the opaque `under`, in sRGB's encoded values, as the renderer blends.
pub fn over(top: Color, under: Color) -> Color {
    let alpha = f64::from(top.a) / 255.0;
    let mix = |t: u8, u: u8| (f64::from(t) * alpha + f64::from(u) * (1.0 - alpha)).round() as u8;
    Color { r: mix(top.r, under.r), g: mix(top.g, under.g), b: mix(top.b, under.b), a: 255 }
}
