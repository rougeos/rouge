//! Text: the properties inherited down the tree, the resolved text style, and a one-line
//! field's centring padding.

use super::*;

/// Text properties inherited down the tree, as CSS inherits them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inherited {
    pub size: Option<f32>,
    pub weight: Option<f32>,
    pub lh: Option<f32>,
    pub lhr: Option<f32>,
    pub tracking: Option<f32>,
    pub color: Option<ColorValue>,
    pub italic: Option<bool>,
    pub mono: Option<bool>,
    pub liga: Option<bool>,
    pub tabular: Option<bool>,
    pub ul: Option<bool>,
    pub align: Option<TextAlign>,
    /// The window's line scale, set at the root from [`Env::lines`] and passed down unchanged.
    pub lines: LineScale,
}

/// Which line heights text is drawn with: ours (the theme's and the scale's), or macOS's for the
/// same size, live like the appearance (T212; design/tokens.md, "macOS's line heights").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineScale {
    #[default]
    Ours,
    MacOS,
}

impl LineScale {
    pub fn parse(s: &str) -> Option<LineScale> {
        match s {
            "ours" => Some(LineScale::Ours),
            "macos" => Some(LineScale::MacOS),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            LineScale::Ours => "ours",
            LineScale::MacOS => "macos",
        }
    }
}

/// AppKit's line height for our interface font (Inter) or our code font (Fira Code) at `size`
/// points: the font's ascender and descender, each rounded to a whole point, as AppKit's
/// `defaultLineHeight(for:)`, a text view's line and a field's line all measured (macOS 27, Inter
/// 10 to 36 pt, Fira Code 11 to 14 pt: design/tokens.md, "macOS's line heights").
pub fn macos_line_height(size: f32, mono: bool) -> f32 {
    // Inter: ascender 1984, descender 494 of 2048 units; Fira Code: 1800 and 600 of 1950.
    let (asc, desc) = if mono { (1800.0 / 1950.0, 600.0 / 1950.0) } else { (1984.0 / 2048.0, 494.0 / 2048.0) };
    (size * asc).round() + (size * desc).round()
}

/// A resolved text style, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub weight: f32,
    /// `None` is the normal line height, [`NORMAL_LEADING`] times the size.
    pub line_height: Option<f32>,
    /// Letter spacing in points.
    pub tracking: Option<f32>,
    pub mono: bool,
    pub italic: bool,
    /// Ligatures and contextual alternates on (the default).
    pub ligatures: bool,
}

/// Text size when nothing sets one.
pub const DEFAULT_TEXT_SIZE: f32 = 14.0;
/// Weight when nothing sets one.
pub const DEFAULT_WEIGHT: f32 = 400.0;
/// The normal line height, as a multiple of the size.
pub const NORMAL_LEADING: f32 = 1.25;

impl TextStyle {
    /// The line height in points, normal leading included.
    pub fn line_height_pt(&self) -> f32 {
        self.line_height.unwrap_or(self.size * NORMAL_LEADING)
    }
}

impl Inherited {
    pub fn with(&self, s: &Style) -> Inherited {
        let mut i = self.clone();
        merge_fields!(i, s; size weight lh lhr tracking color italic mono liga tabular ul align);
        // A size set here resets an inherited absolute line height to the ratio, as CSS's
        // unitless leading does.
        if s.size.is_some() && s.lh.is_none() && s.lhr.is_some() {
            i.lh = None
        }
        i
    }

    /// A hash of everything here, for cache keys.
    pub fn hash(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for f in [self.size, self.weight, self.lh, self.lhr, self.tracking] {
            f.map(f32::to_bits).hash(&mut h)
        }
        self.color.hash(&mut h);
        (self.italic, self.mono, self.liga, self.tabular, self.ul, self.align, self.lines).hash(&mut h);
        h.finish()
    }

    pub fn text_style(&self) -> TextStyle {
        let size = self.size.unwrap_or(DEFAULT_TEXT_SIZE);
        let mono = self.mono == Some(true);
        let line_height = match (self.lh, self.lhr) {
            // A line height in points is the scale's for this size: under macOS's line heights,
            // macOS's for the size. Ratios (leading-none, leading-snug) and the normal line keep
            // theirs.
            (Some(_), _) if self.lines == LineScale::MacOS => Some(macos_line_height(size, mono)),
            (Some(lh), _) => Some(lh),
            (None, Some(r)) => Some(r * size),
            _ => None,
        };
        TextStyle {
            size,
            weight: self.weight.unwrap_or(DEFAULT_WEIGHT),
            line_height,
            tracking: self.tracking.map(|t| t * size),
            mono,
            italic: self.italic == Some(true),
            ligatures: self.liga != Some(false),
        }
    }
}

/// A one-line text input with a fixed height and no vertical padding centres its text, as a
/// CSS field does: returns the padding to add above and below, or `None`.
pub fn single_line_input_padding(s: &Style, text: &TextStyle) -> Option<f32> {
    if s.pt.is_some() || s.pb.is_some() {
        return None;
    }
    let Some(Length::Points(h)) = s.h else { return None };
    Some(((h - 2.0 * s.bw.unwrap_or(0.0) - text.line_height_pt()) / 2.0).max(0.0))
}
