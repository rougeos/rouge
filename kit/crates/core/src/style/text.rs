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
    pub face: Option<String>,
    pub liga: Option<bool>,
    pub tabular: Option<bool>,
    pub ul: Option<bool>,
    pub align: Option<TextAlign>,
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
    /// Preview only (T2870): the monospace family by name.
    pub face: Option<&'static str>,
    pub italic: bool,
    /// Ligatures and contextual alternates on (the default).
    pub ligatures: bool,
}

/// One copy of each family name a style has named, kept for the process (preview only, T2870).
fn face_name(name: &str) -> &'static str {
    static NAMES: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let mut names = NAMES.lock().unwrap();
    if let Some(n) = names.iter().find(|n| **n == name) {
        return n;
    }
    let n: &'static str = Box::leak(name.into());
    names.push(n);
    n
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
        merge_fields!(i, s; size weight lh lhr tracking color italic mono face liga tabular ul align);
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
        (self.italic, self.mono, &self.face, self.liga, self.tabular, self.ul, self.align).hash(&mut h);
        h.finish()
    }

    pub fn text_style(&self) -> TextStyle {
        let size = self.size.unwrap_or(DEFAULT_TEXT_SIZE);
        let line_height = match (self.lh, self.lhr) {
            (Some(lh), _) => Some(lh),
            (None, Some(r)) => Some(r * size),
            _ => None,
        };
        TextStyle {
            size,
            weight: self.weight.unwrap_or(DEFAULT_WEIGHT),
            line_height,
            tracking: self.tracking.map(|t| t * size),
            mono: self.mono == Some(true),
            face: self.face.as_deref().map(face_name),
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
