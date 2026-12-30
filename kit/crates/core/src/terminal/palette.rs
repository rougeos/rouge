//! The colors of a terminal in our two looks.

use super::engine::{CellStyle, Ink};
use crate::style::Color;

/// The sixteen colors a program names: black, red, green, yellow, blue, magenta, cyan, white, and
/// the bright ones. Each set is read against its own background.
const LIGHT: [u32; 16] = [
    0x1c1d22, 0xc4303b, 0x2e7d32, 0x8a6100, 0x1f62d6, 0x9b3fb5, 0x0b7681, 0xa3a7b2, 0x60636e,
    0xd9424d, 0x3a8f3e, 0x9a6f00, 0x3a7bea, 0xb055c9, 0x108a96, 0xd5d8e0,
];
const DARK: [u32; 16] = [
    0x3a3b42, 0xf0717a, 0x7fcf83, 0xe5c062, 0x78a9ff, 0xd291e4, 0x62cdd6, 0xc9ccd4, 0x6e717c,
    0xff8c94, 0x98e29b, 0xf5d47f, 0x9bbfff, 0xe4abf2, 0x84e2ea, 0xf2f3f5,
];

/// The content panel's own color, so that a terminal and its panel are one surface.
pub fn background(dark: bool) -> Color {
    crate::theme::window_content(dark)
}

pub fn text(dark: bool) -> Color {
    crate::theme::text(dark)
}

/// Under the selected letters.
pub fn selection(dark: bool) -> Color {
    if dark {
        Color::rgb(0x2f4a73)
    } else {
        Color::rgb(0xc3d9fb)
    }
}

fn indexed(n: u8, dark: bool) -> Color {
    match n {
        0..=15 => Color::rgb(if dark { DARK } else { LIGHT }[usize::from(n)]),
        16..=231 => {
            let n = u32::from(n - 16);
            let level = |v: u32| if v == 0 { 0 } else { 55 + 40 * v };
            Color::rgb(level(n / 36) << 16 | level(n / 6 % 6) << 8 | level(n % 6))
        }
        _ => {
            let v = 8 + 10 * u32::from(n - 232);
            Color::rgb(v << 16 | v << 8 | v)
        }
    }
}

fn resolve(ink: Ink, default: Color, dark: bool) -> Color {
    match ink {
        Ink::Default => default,
        Ink::Indexed(n) => indexed(n, dark),
        Ink::Rgb(r, g, b) => Color { r, g, b, a: 255 },
    }
}

fn mix(a: Color, b: Color) -> Color {
    let half = |x: u8, y: u8| ((u16::from(x) + u16::from(y)) / 2) as u8;
    Color {
        r: half(a.r, b.r),
        g: half(a.g, b.g),
        b: half(a.b, b.b),
        a: a.a,
    }
}

/// A cell's colors as drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub text: Color,
    /// `None` where the terminal's own background shows.
    pub background: Option<Color>,
    pub underline: Color,
}

pub fn paint(style: &CellStyle, dark: bool) -> Paint {
    let mut fg = resolve(style.fg, text(dark), dark);
    let mut bg = (style.bg != Ink::Default).then(|| resolve(style.bg, background(dark), dark));
    if style.is_inverse {
        (fg, bg) = (bg.unwrap_or_else(|| background(dark)), Some(fg));
    }
    if style.is_dim {
        fg = mix(fg, bg.unwrap_or_else(|| background(dark)));
    }
    if style.is_hidden {
        fg = bg.unwrap_or_else(|| background(dark));
    }
    Paint {
        text: fg,
        background: bg,
        underline: resolve(style.underline_ink, fg, dark),
    }
}
