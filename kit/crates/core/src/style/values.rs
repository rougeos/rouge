//! The values a style holds: colours, lengths, edges, insets, the layout keywords, gradients,
//! motion, shadows, corners, borders and rings, each with how it is read from the wire.

use super::*;
use crate::accent::Part;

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
    /// Made from the accent the person chose, by what it is for ([`crate::accent`]); the pair is our
    /// own, which stands until someone chooses.
    Chosen { a: Part, l: Color, d: Color },
    LightDark { l: Color, d: Color },
}

impl ColorValue {
    pub fn resolve(&self, dark: bool) -> Color {
        match *self {
            ColorValue::Fixed(c) => c,
            ColorValue::LightDark { l, d } => if dark { d } else { l },
            ColorValue::Chosen { a, l, d } => crate::accent::color(a, dark, if dark { d } else { l }),
        }
    }
}

/// A width or height, minimum or maximum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    /// Points.
    Points(f32),
    /// The parent's full size.
    Full,
    /// The content's size.
    Fit,
    /// No size of its own: what layout gives it (for a minimum or maximum, no limit). Written
    /// to undo an earlier size (`md:h-auto`, `max-w-none`). JSON `"auto"`.
    Auto,
    /// A fraction of the parent's size (0 to 1).
    Fraction(f32),
    /// Relative to the window: `width` and `height` are fractions of the window's width and
    /// height, and `points` is added (`calc(100vw - 2rem)` is `{width: 1, points: -32}`). The
    /// core turns it into points when it resolves a style ([`Style::resolve`]). JSON:
    /// `{"vw": 1, "vh": 0, "pt": -32}`, each part optional.
    Window { width: f32, height: f32, points: f32 },
    /// A value the core does not understand: no effect.
    Unknown,
}

impl Length {
    /// A window-relative length in points, for a window of this size; others unchanged.
    pub fn in_window(self, width: f32, height: f32) -> Length {
        match self {
            Length::Window { width: fw, height: fh, points } => Length::Points(fw * width + fh * height + points),
            l => l,
        }
    }
}

impl<'de> Deserialize<'de> for Length {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Win {
            #[serde(default)]
            vw: f32,
            #[serde(default)]
            vh: f32,
            #[serde(default)]
            pt: f32,
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            N(f32),
            S(String),
            W(Win),
        }
        Ok(match Raw::deserialize(d)? {
            Raw::N(n) => Length::Points(n),
            Raw::W(w) => Length::Window { width: w.vw, height: w.vh, points: w.pt },
            Raw::S(s) if s == "full" => Length::Full,
            Raw::S(s) if s == "fit" => Length::Fit,
            Raw::S(s) if s == "auto" => Length::Auto,
            Raw::S(s) => match s.strip_suffix('%').and_then(|p| p.parse::<f32>().ok()) {
                Some(p) => Length::Fraction(p / 100.0),
                None => Length::Unknown,
            },
        })
    }
}

/// One edge of an out-of-flow element's placement: points from the parent's edge, or a
/// fraction of the parent's size (JSON `"50%"`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Points(f32),
    Fraction(f32),
}

impl<'de> Deserialize<'de> for Edge {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            N(f32),
            S(String),
        }
        Ok(match Raw::deserialize(d)? {
            Raw::N(n) => Edge::Points(n),
            Raw::S(s) => Edge::Fraction(s.strip_suffix('%').and_then(|p| p.parse::<f32>().ok()).map(|p| p / 100.0).unwrap_or(0.0)),
        })
    }
}

/// The point an element's transforms turn and scale about, as fractions of its own size: CSS's
/// `transform-origin`. JSON: one or two keywords (`"top"`, `"bottom"`, `"center"`, `"start"`,
/// `"end"`, `"left"`, `"right"`), percentages (`"50% 0%"`), or a mix (`"center top"`, `"top 25%"`),
/// as CSS reads them (one keyword names the other axis's centre; with two plain values the first
/// is across). `start` and `end` are the left and right edges until right-to-left layout is
/// mapped (Q86). A value that cannot be read is the centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformOrigin(pub [f32; 2]);

impl TransformOrigin {
    pub const CENTER: TransformOrigin = TransformOrigin([0.5, 0.5]);

    pub fn parse(s: &str) -> Option<TransformOrigin> {
        // Each word: an axis it must be on (if a keyword names one) and a fraction.
        let word = |w: &str| -> Option<(Option<bool>, f32)> {
            Some(match w {
                "left" | "start" => (Some(true), 0.0),
                "right" | "end" => (Some(true), 1.0),
                "top" => (Some(false), 0.0),
                "bottom" => (Some(false), 1.0),
                "center" => (None, 0.5),
                _ => (None, w.strip_suffix('%')?.parse::<f32>().ok().filter(|v| v.is_finite())? / 100.0),
            })
        };
        let words: Vec<_> = s.split_whitespace().map(word).collect::<Option<_>>()?;
        match words.as_slice() {
            [(axis, v)] => Some(match axis {
                Some(false) => TransformOrigin([0.5, *v]),
                _ => TransformOrigin([*v, 0.5]),
            }),
            // Two words: a vertical keyword first is read the other way round ("top 25%").
            [(Some(false), a), (b_axis, b)] if *b_axis != Some(false) => Some(TransformOrigin([*b, *a])),
            [(a_axis, a), (b_axis, b)] if *a_axis != Some(false) && *b_axis != Some(true) => Some(TransformOrigin([*a, *b])),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for TransformOrigin {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        Ok(v.as_str().and_then(TransformOrigin::parse).unwrap_or(TransformOrigin::CENTER))
    }
}

/// Where an out-of-flow element is placed in its parent: each edge pinned (`Some`) or free.
/// Pinning two opposite edges stretches the element between them. JSON: `[left, top]` or
/// `[left, top, right, bottom]`, with `null` for a free edge; `false` puts the element back
/// in the flow (`md:static`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Insets {
    pub left: Option<Edge>,
    pub top: Option<Edge>,
    pub right: Option<Edge>,
    pub bottom: Option<Edge>,
    /// In the flow after all: the edges are ignored.
    pub in_flow: bool,
}

impl<'de> Deserialize<'de> for Insets {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Flag(bool),
            Edges(Vec<Option<Edge>>),
        }
        Ok(match Raw::deserialize(d)? {
            Raw::Flag(placed) => Insets { left: None, top: None, right: None, bottom: None, in_flow: !placed },
            Raw::Edges(v) => {
                let at = |i: usize| v.get(i).copied().flatten();
                Insets { left: at(0), top: at(1), right: at(2), bottom: at(3), in_flow: false }
            }
        })
    }
}

impl Insets {
    /// The common case, left and top in points and the other edges free.
    pub fn left_top(&self) -> Option<[f32; 2]> {
        match (self.left, self.top, self.right, self.bottom, self.in_flow) {
            (Some(Edge::Points(l)), Some(Edge::Points(t)), None, None, false) => Some([l, t]),
            _ => None,
        }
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

/// How a text that does not fit is cut. JSON: `true` (an ellipsis), `false` (neither), `"fade"`
/// or `"middle"`. Later wins, so `truncate truncate-fade` fades and `truncate-fade text-ellipsis`
/// ends with an ellipsis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Truncate {
    /// Not cut by this property.
    Off,
    /// One line, an ellipsis where it is cut.
    Ellipsis,
    /// One line, no ellipsis: it fades out over its last stretch, and only when it is cut.
    Fade,
    /// One line, an ellipsis in its middle where it is cut: both ends stay (a file's name keeps
    /// its extension).
    Middle,
}

impl<'de> Deserialize<'de> for Truncate {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Flag(bool),
            Mode(String),
        }
        match Raw::deserialize(d)? {
            Raw::Flag(true) => Ok(Truncate::Ellipsis),
            Raw::Flag(false) => Ok(Truncate::Off),
            Raw::Mode(m) if m == "fade" => Ok(Truncate::Fade),
            Raw::Mode(m) if m == "middle" => Ok(Truncate::Middle),
            Raw::Mode(m) if m == "ellipsis" => Ok(Truncate::Ellipsis),
            Raw::Mode(m) => Err(serde::de::Error::custom(format!("truncate {m:?} (true, false, \"fade\" or \"middle\")"))),
        }
    }
}

impl Truncate {
    /// The JSON name, for the inspect interface.
    pub fn name(self) -> &'static str {
        match self {
            Truncate::Off => "off",
            Truncate::Ellipsis => "ellipsis",
            Truncate::Fade => "fade",
            Truncate::Middle => "middle",
        }
    }
}

/// Where a text that wraps breaks its lines (CSS's `text-wrap-style`). Never in more lines than
/// `Auto` takes.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum WrapStyle {
    /// Each line takes as many words as fit (`text-wrap`).
    Auto,
    /// Lines of about equal length, in a text of at most six (`text-balance`).
    Balance,
    /// The last line is not one short word (`text-pretty`).
    Pretty,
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

/// A linear gradient: an angle in degrees, CSS convention (0 = to the top, 90 = to the right),
/// and stops at positions from 0 to 1. A gradient toward a corner (`to bottom right`) also names
/// the corner: CSS takes its angle from the box's proportions, perpendicular to the line through
/// the two neighbouring corners, and `angle` is then the one for a square.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Gradient {
    #[serde(rename = "a")]
    pub angle: f32,
    /// The corner of a `to <corner>` gradient: x 1 toward the right or -1 the left, y 1 toward
    /// the bottom or -1 the top.
    #[serde(rename = "c", default)]
    pub corner: Option<[f32; 2]>,
    #[serde(rename = "s")]
    pub stops: Vec<(f32, ColorValue)>,
}

/// The curve that animates changes of layout and paint: a duration in seconds, and either a
/// spring's bounce (0 = critically damped; CSS curves that settle inside 0..1 compile to bounce
/// 0) or a CSS cubic Bézier's control points `[x1, y1, x2, y2]`, played exactly over the
/// duration (a curve that leaves 0..1, such as an overshoot; `motion::Curve::Ease`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    #[serde(rename = "d")]
    pub duration: f32,
    #[serde(rename = "b", default)]
    pub bounce: f32,
    #[serde(rename = "e", default)]
    pub bezier: Option<[f32; 4]>,
    /// The purpose is travel (`motion-move`): with Reduce Motion, a change of the element's place
    /// fades in there (`motion::Plan::travels`). The times alone cannot tell it from a resize.
    #[serde(default)]
    pub travel: bool,
}

/// A tween: a duration in seconds and a CSS cubic Bézier's control points `[x1, y1, x2, y2]`.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    #[serde(rename = "d")]
    pub duration: f32,
    #[serde(rename = "e")]
    pub bezier: [f32; 4],
}

/// A transition played when an element mounts (`enter`) or unmounts (`exit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    /// A counter's roll upward: the element comes in from below by its own height and leaves
    /// upward by its own height, the leaving one fading out before the entering one shows, so
    /// that the two never read on top of each other.
    RollUp,
    /// The same roll downward: in from above, out below.
    RollDown,
    /// [`Transition::Scale`] from (or to) this size in percent (JSON `"scale-110"`). With a
    /// `blur_fade`, the renderer draws the element once and moves that drawing, as long as nothing
    /// in it is frosted; so for [`Transition::Zoom`].
    ScaleBy(u16),
    /// In from this size in percent with no fade (JSON `"zoom-94"`): for a whole screen that
    /// something over it uncovers. Leaving, it is [`Transition::ScaleBy`]: what leaves fades.
    Zoom(u16),
    Unknown,
}

impl Transition {
    /// The sizes [`Transition::ScaleBy`] and [`Transition::Zoom`] take, in percent; others are
    /// [`Transition::Unknown`].
    pub const SIZES: std::ops::RangeInclusive<u16> = 50..=110;
}

impl<'de> Deserialize<'de> for Transition {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let name = String::deserialize(d)?;
        Ok(match name.as_str() {
            "fade" => Transition::Fade,
            "scale" => Transition::Scale,
            "slide-up" => Transition::SlideUp,
            "slide-down" => Transition::SlideDown,
            "slide-left" => Transition::SlideLeft,
            "slide-right" => Transition::SlideRight,
            "push" => Transition::Push,
            "blur" => Transition::Blur,
            "roll-up" => Transition::RollUp,
            "roll-down" => Transition::RollDown,
            sized => match sized.split_once('-').and_then(|(kind, n)| Some((kind, n.parse::<u16>().ok()?))) {
                Some(("scale", n)) if Transition::SIZES.contains(&n) => Transition::ScaleBy(n),
                Some(("zoom", n)) if Transition::SIZES.contains(&n) => Transition::Zoom(n),
                _ => Transition::Unknown,
            },
        })
    }
}

/// How much an element blurs while it fades in or out (`blur_fade`): fully blurred when it is
/// invisible and sharp when it is whole, on the same curve as its opacity. It applies to every
/// entrance and exit of the element that fades (`enter`, `exit`, and its `child_exit`), a roll
/// included; a backend that cannot blur fades alone, and reduced motion drops it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BlurFade {
    /// By the element's size: an eighth of its smaller side, within
    /// [`BlurFade::MIN`]..=[`BlurFade::MAX`] points (JSON `"auto"`).
    BySize,
    /// By the size of the element's text: [`BlurFade::TEXT_SHARE`] of its font size, within
    /// [`BlurFade::MIN`]..=[`BlurFade::MAX`] points (JSON `"text"`). For text, whose strokes are
    /// thin: an eighth of a digit's box is under the 2 points the eye notices at body sizes.
    ByText,
    /// A fixed radius (the Gaussian's standard deviation) in points; 0 is a plain fade (JSON a
    /// number, or `"none"` for 0).
    Points(f32),
}

impl BlurFade {
    /// The share of the element's smaller side that [`BlurFade::BySize`] blurs by.
    pub const SHARE: f32 = 0.125;
    pub const MIN: f32 = 2.0;
    pub const MAX: f32 = 12.0;
    /// The share of the font size that [`BlurFade::ByText`] blurs by: 12 points at 18-point text,
    /// the strength the owner found right (a proposal, T283).
    pub const TEXT_SHARE: f32 = 2.0 / 3.0;

    /// The rule with the element's font size known: [`BlurFade::ByText`] becomes its radius in
    /// points; the others are unchanged.
    pub fn for_text(self, size: f32) -> Self {
        match self {
            BlurFade::ByText if size.is_finite() && size > 0.0 => BlurFade::Points((size * Self::TEXT_SHARE).clamp(Self::MIN, Self::MAX)),
            BlurFade::ByText => BlurFade::Points(Self::MIN),
            b => b,
        }
    }

    /// The radius for an element of this size, in points.
    pub fn radius(self, w: f32, h: f32) -> f32 {
        match self {
            BlurFade::BySize => {
                let side = w.min(h);
                if side.is_finite() && side > 0.0 { (side * Self::SHARE).clamp(Self::MIN, Self::MAX) } else { Self::MIN }
            }
            BlurFade::ByText => Self::MIN,
            BlurFade::Points(p) => if p.is_finite() { p.clamp(0.0, Self::MAX) } else { 0.0 },
        }
    }

    /// Whether it blurs at all.
    pub fn blurs(self) -> bool {
        // Not a number blurs nothing, as 0 does.
        match self {
            BlurFade::Points(p) => p > 0.0,
            _ => true,
        }
    }
}

impl<'de> Deserialize<'de> for BlurFade {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match serde_json::Value::deserialize(d)? {
            serde_json::Value::String(s) if s == "auto" => Ok(BlurFade::BySize),
            serde_json::Value::String(s) if s == "none" => Ok(BlurFade::Points(0.0)),
            serde_json::Value::String(s) if s == "text" => Ok(BlurFade::ByText),
            serde_json::Value::Number(n) => Ok(BlurFade::Points(n.as_f64().unwrap_or(0.0) as f32)),
            v => Err(serde::de::Error::custom(format!("blur_fade: \"auto\", \"text\", \"none\" or points, not {v}"))),
        }
    }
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
    /// For `slide`: at one speed from end to end; without it the sweep eases in and out.
    #[serde(default)]
    pub linear: bool,
}
fn one() -> f64 {
    1.0
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LoopKind {
    /// One full turn per period.
    Spin,
    /// A turn per period; where motion is reduced, a slow fade in place instead, since a mark
    /// of ongoing work reads as stalled when it holds still.
    Turn,
    /// Opacity down to half and back.
    Pulse,
    /// Scale up by a quarter and back.
    Ping,
    /// Up by a quarter of the element's height and back.
    Bounce,
    /// Unseen for 50 ms, then seen, once, whatever the period says; also where motion is reduced.
    Blink,
    /// Back and forth by `to`.
    #[serde(other)]
    Slide,
}

/// A shadow: offsets, blur radius (as CSS gives it: twice the Gaussian's standard deviation)
/// and spread in points, its colour, and whether it is drawn inside the element's edge. JSON:
/// `[x, y, blur, spread, colour]`, with a sixth element `true` for an inner shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: ColorValue,
    pub inset: bool,
}

impl<'de> Deserialize<'de> for Shadow {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Inner(f32, f32, f32, f32, ColorValue, bool),
            Outer(f32, f32, f32, f32, ColorValue),
        }
        Ok(match Raw::deserialize(d)? {
            Raw::Inner(x, y, blur, spread, color, inset) => Shadow { x, y, blur, spread, color, inset },
            Raw::Outer(x, y, blur, spread, color) => Shadow { x, y, blur, spread, color, inset: false },
        })
    }
}

/// How rounded corners are drawn.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CornerCurve {
    /// A quarter circle, as CSS draws `border-radius`.
    Circular,
    /// A curve that eases into the straight edges (continuous curvature), as macOS draws its
    /// rounded rectangles.
    Continuous,
}

/// A longer, smoother end for a fully rounded element with continuous corners (a pill):
/// each end runs `run` times half the shorter side along the long side and leaves the long edges
/// with exponent `exponent` (the tip stays round). Written as one number, the smoothing s
/// (`corner-smoothing-*`, a theme value): run 1 + s, exponent 2 + 2s; 0 keeps today's end. A
/// smaller radius than a pill's is drawn as before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerSmoothing {
    pub run: f32,
    pub exponent: f32,
}

impl<'de> Deserialize<'de> for CornerSmoothing {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = f32::deserialize(d)?;
        if !s.is_finite() || s < 0.0 {
            return Err(serde::de::Error::custom(format!("corner smoothing {s}: a number of 0 or more")));
        }
        Ok(CornerSmoothing::from_smoothing(s))
    }
}

impl CornerSmoothing {
    /// The end of the smoothing `s`: run 1 + s, exponent 2 + 2s.
    pub fn from_smoothing(s: f32) -> CornerSmoothing {
        CornerSmoothing { run: 1.0 + s, exponent: 2.0 + 2.0 * s }
    }
}

/// How a border's line is drawn.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BorderStyle {
    Solid,
    /// Dashes three times as long as the border is wide, with gaps of the same length.
    Dashed,
}

/// A ring: width, offset from the edge (points) and colour. At rest it draws as a border; under
/// `focus` it is the focus ring.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Ring(pub f32, pub f32, pub ColorValue);
