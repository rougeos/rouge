//! Our style properties: what a compiled class list or an inline `style` holds, defined by what
//! each property means. The build-time class compiler (`packages/style`) emits this shape; the
//! field names are short because they travel in every patch. `docs/protocol.md` lists them.
//!
//! Conditional parts are resolved here, every time a backend builds a node:
//! - `dark` merges when the appearance is dark, and colours may be light and dark pairs (from
//!   CSS `light-dark()` theme tokens), so switching appearance needs no JavaScript render;
//! - `sm` .. `xxl` merge by window width (Tailwind's breakpoints);
//! - `disabled` merges when the element is disabled.
//!
//! Interaction states (`hover`, `press`, `focus`) are not merged: a backend paints them itself,
//! without rebuilding the node, so hovering runs nothing here.

use serde::{Deserialize, Deserializer};

// ---------------------------------------------------------------------------------------------
// Values

/// An sRGB colour with straight alpha, 8 bits per channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(rgb: u32) -> Color {
        Color { r: (rgb >> 16) as u8, g: (rgb >> 8) as u8, b: rgb as u8, a: 255 }
    }

    /// What a colour the core cannot read becomes: loud on purpose.
    pub const INVALID: Color = Color::rgb(0xff00ff);
    pub const WHITE: Color = Color::rgb(0xffffff);
    pub const BLACK: Color = Color::rgb(0x000000);

    /// `#rgb`, `#rrggbb` or `#rrggbbaa`.
    pub fn parse_hex(s: &str) -> Option<Color> {
        let h = s.strip_prefix('#')?;
        if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let p = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
        match h.len() {
            3 => {
                let q = |i: usize| u8::from_str_radix(h.get(i..i + 1)?, 16).ok().map(|v| v * 17);
                Some(Color { r: q(0)?, g: q(1)?, b: q(2)?, a: 255 })
            }
            6 => Some(Color { r: p(0)?, g: p(2)?, b: p(4)?, a: 255 }),
            8 => Some(Color { r: p(0)?, g: p(2)?, b: p(4)?, a: p(6)? }),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Ok(Color::parse_hex(&s).unwrap_or(Color::INVALID))
    }
}

/// A colour that may differ between light and dark appearance.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ColorValue {
    Fixed(Color),
    LightDark { l: Color, d: Color },
}

impl ColorValue {
    pub fn resolve(&self, dark: bool) -> Color {
        match *self {
            ColorValue::Fixed(c) => c,
            ColorValue::LightDark { l, d } => if dark { d } else { l },
        }
    }
}

/// A width or height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    /// Points.
    Points(f32),
    /// The parent's full size.
    Full,
    /// The content's size.
    Fit,
    /// A fraction of the parent's size (0 to 1).
    Fraction(f32),
    /// A value the core does not understand: no effect.
    Unknown,
}

impl<'de> Deserialize<'de> for Length {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            N(f32),
            S(String),
        }
        Ok(match Raw::deserialize(d)? {
            Raw::N(n) => Length::Points(n),
            Raw::S(s) if s == "full" => Length::Full,
            Raw::S(s) if s == "fit" => Length::Fit,
            Raw::S(s) => match s.strip_suffix('%').and_then(|p| p.parse::<f32>().ok()) {
                Some(p) => Length::Fraction(p / 100.0),
                None => Length::Unknown,
            },
        })
    }
}

/// Main-axis direction of a box's children.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Row,
    #[serde(other)]
    Column,
}

/// Cross-axis alignment of children (`items`); unknown values stretch.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AlignItems {
    Start,
    Center,
    End,
    Baseline,
    #[serde(other)]
    Stretch,
}

/// Main-axis distribution of children; unknown values pack at the start.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Justify {
    Center,
    End,
    Between,
    Around,
    Evenly,
    #[serde(other)]
    Start,
}

/// A child's own cross-axis alignment; unknown values follow the parent.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AlignSelf {
    Start,
    Center,
    End,
    Baseline,
    Stretch,
    #[serde(other)]
    Auto,
}

/// Horizontal alignment of text; `right` is `end`.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    Center,
    #[serde(alias = "right")]
    End,
    #[serde(other)]
    Start,
}

/// A linear gradient: an angle in degrees, CSS convention (90 = to the right), and stops at
/// positions from 0 to 1.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Gradient {
    #[serde(rename = "a")]
    pub angle: f32,
    #[serde(rename = "s")]
    pub stops: Vec<(f32, ColorValue)>,
}

/// A spring that animates changes of layout and paint: a duration in seconds and a bounce
/// (0 = critically damped; CSS easing curves compile to bounce 0).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    #[serde(rename = "d")]
    pub duration: f32,
    #[serde(rename = "b", default)]
    pub bounce: f32,
}

/// A transition played when an element mounts (`enter`) or unmounts (`exit`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Transition {
    Fade,
    Scale,
    SlideUp,
    SlideDown,
    SlideLeft,
    SlideRight,
    /// The new element pushes the old one out, along the reading direction.
    Push,
    Blur,
    #[serde(other)]
    Unknown,
}

/// A loop the renderer runs by itself, with no work from the interface per frame.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Loop {
    #[serde(rename = "k")]
    pub kind: LoopKind,
    /// Period in seconds.
    #[serde(rename = "p", default = "one")]
    pub period: f64,
    /// For `slide`: travel, as fractions of the element's own width and height.
    #[serde(default)]
    pub to: Option<[f32; 2]>,
}
fn one() -> f64 {
    1.0
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LoopKind {
    /// One full turn per period.
    Spin,
    /// Opacity down to half and back.
    Pulse,
    /// Scale up by a quarter and back.
    Ping,
    /// Up by a quarter of the element's height and back.
    Bounce,
    /// Back and forth by `to`.
    #[serde(other)]
    Slide,
}

/// An outer shadow: vertical offset, blur radius (points) and colour.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Shadow(pub f32, pub f32, pub ColorValue);

/// A ring: width, offset from the edge (points) and colour. At rest it draws as a border; under
/// `focus` it is the focus ring.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Ring(pub f32, pub f32, pub ColorValue);

// ---------------------------------------------------------------------------------------------
// The style object

/// Every property is optional; a later style wins field by field ([`Style::merge`]).
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Style {
    // Layout
    pub dir: Option<Direction>,
    pub wrap: Option<bool>,
    pub items: Option<AlignItems>,
    pub justify: Option<Justify>,
    #[serde(rename = "self")]
    pub self_: Option<AlignSelf>,
    pub w: Option<Length>,
    pub h: Option<Length>,
    pub min_w: Option<f32>,
    pub max_w: Option<f32>,
    pub min_h: Option<f32>,
    pub max_h: Option<f32>,
    pub grow: Option<f32>,
    pub shrink: Option<f32>,
    pub aspect: Option<f32>,
    pub pt: Option<f32>,
    pub pr: Option<f32>,
    pub pb: Option<f32>,
    pub pl: Option<f32>,
    pub mt: Option<f32>,
    pub mr: Option<f32>,
    pub mb: Option<f32>,
    pub ml: Option<f32>,
    pub gap: Option<f32>,
    /// Placed out of flow at `[left, top]` in the parent.
    pub abs: Option<[f32; 2]>,
    pub hidden: Option<bool>,
    // Paint
    pub fill: Option<ColorValue>,
    pub grad: Option<Gradient>,
    pub radius: Option<f32>,
    /// Per-corner radii: top left, top right, bottom right, bottom left.
    pub corners: Option<[f32; 4]>,
    /// Border width and colour.
    pub bw: Option<f32>,
    pub bc: Option<ColorValue>,
    pub opacity: Option<f32>,
    pub shadow: Option<Shadow>,
    pub blur: Option<f32>,
    /// Blur of what is drawn behind the element.
    pub bblur: Option<f32>,
    /// Rotation in degrees.
    pub rot: Option<f32>,
    pub scale: Option<f32>,
    /// Offset `[x, y]` in points, after layout.
    pub off: Option<[f32; 2]>,
    /// Clip children to the element's rounded rectangle.
    pub clip: Option<bool>,
    pub ring: Option<Ring>,
    // Text (inherited by descendants, as CSS does)
    pub size: Option<f32>,
    pub weight: Option<f32>,
    /// Line height in points.
    pub lh: Option<f32>,
    /// Line height as a multiple of the font size (Tailwind's unitless leading).
    pub lhr: Option<f32>,
    /// Letter spacing in em (Tailwind's unit).
    pub tracking: Option<f32>,
    pub color: Option<ColorValue>,
    pub italic: Option<bool>,
    pub mono: Option<bool>,
    pub align: Option<TextAlign>,
    // Text (not inherited)
    pub truncate: Option<bool>,
    pub wrap_text: Option<bool>,
    pub lines: Option<usize>,
    pub select: Option<bool>,
    // Motion
    pub motion: Option<Motion>,
    pub enter: Option<Transition>,
    pub exit: Option<Transition>,
    #[serde(rename = "loop")]
    pub loop_: Option<Loop>,
    /// Descendants' `hover` states follow this element's hover (Tailwind's `group`).
    pub group: Option<bool>,
    // Conditional parts
    pub hover: Option<Box<Style>>,
    pub press: Option<Box<Style>>,
    pub focus: Option<Box<Style>>,
    pub disabled: Option<Box<Style>>,
    pub dark: Option<Box<Style>>,
    pub sm: Option<Box<Style>>,
    pub md: Option<Box<Style>>,
    pub lg: Option<Box<Style>>,
    pub xl: Option<Box<Style>>,
    pub xxl: Option<Box<Style>>,
}

macro_rules! merge_fields {
    ($dst:ident, $src:ident; $($f:ident)*) => { $( if $src.$f.is_some() { $dst.$f = $src.$f.clone(); } )* };
}
macro_rules! merge_boxes {
    ($dst:ident, $src:ident; $($f:ident)*) => { $(
        if let Some(b) = &$src.$f {
            match &mut $dst.$f { Some(d) => d.merge(b), None => $dst.$f = Some(b.clone()) }
        }
    )* };
}

/// Tailwind's breakpoints, in points of window width.
pub const BREAKPOINTS: [f32; 5] = [640.0, 768.0, 1024.0, 1280.0, 1536.0];

impl Style {
    /// Later wins, field by field; conditional parts merge recursively.
    pub fn merge(&mut self, o: &Style) {
        merge_fields!(self, o; dir wrap items justify self_ w h min_w max_w min_h max_h grow shrink aspect
            pt pr pb pl mt mr mb ml gap abs hidden fill grad radius corners bw bc opacity shadow blur bblur rot
            scale off clip ring size weight lh lhr tracking color italic mono align truncate wrap_text lines select
            motion enter exit loop_ group);
        merge_boxes!(self, o; hover press focus disabled dark sm md lg xl xxl);
    }

    /// The style in effect now: base, then breakpoints up to the window width, then dark, then
    /// disabled. Interaction states stay as nested parts for the backend to paint.
    pub fn resolve(&self, env: &Env, disabled: bool) -> Style {
        let mut s = self.clone();
        for (min, part) in BREAKPOINTS.iter().zip([&self.sm, &self.md, &self.lg, &self.xl, &self.xxl]) {
            if env.width >= *min && let Some(p) = part {
                s.merge(p)
            }
        }
        if env.dark && let Some(d) = &self.dark {
            let d = d.resolve(env, disabled);
            s.merge(&d);
        }
        if disabled && let Some(d) = &self.disabled {
            s.merge(d)
        }
        s
    }
}

/// What conditional styles depend on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Env {
    pub dark: bool,
    /// Window width in points.
    pub width: f32,
}

impl Env {
    /// A number that changes only when a resolved style could: the breakpoint and the
    /// appearance. A resize within one breakpoint keeps it, so cached subtrees stay valid.
    pub fn bucket(&self) -> u64 {
        let bp = BREAKPOINTS.iter().filter(|&&m| self.width >= m).count() as u64;
        bp * 2 + self.dark as u64
    }
}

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
    pub italic: bool,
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
        merge_fields!(i, s; size weight lh lhr tracking color italic mono align);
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
        (self.italic, self.mono, self.align).hash(&mut h);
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
            italic: self.italic == Some(true),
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
