//! Our style properties: what a compiled class list or an inline `style` holds, defined by what
//! each property means. The build-time class compiler (`packages/style`) emits this shape; the
//! field names are short because they travel in every patch. `docs/protocol.md` lists them.
//!
//! Conditional parts are resolved here, every time a backend builds a node:
//! - `dark` merges when the appearance is dark, and colours may be light and dark pairs (from
//!   CSS `light-dark()` theme tokens), so switching appearance needs no JavaScript render;
//! - `inactive` merges while the window is not the active one (its selections turn grey, as
//!   on the Mac), or inside an element marked `inactive` (a preview of an inactive window);
//! - `sm` .. `xxl` merge by window width (Tailwind's breakpoints);
//! - the component states `open`, `checked`, `selected`, `highlighted` and `invalid`, then
//!   `disabled`, merge when the element is in that state ([`States`]);
//! - lengths relative to the window (`{"vw": 0.9}`) become points for the window's size.
//!
//! Interaction states (`hover`, `press`, `focus`, `focus_visible`) are not merged: a backend
//! paints them itself, without rebuilding the node, so hovering runs nothing here.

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
    pub min_w: Option<Length>,
    pub max_w: Option<Length>,
    pub min_h: Option<Length>,
    pub max_h: Option<Length>,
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
    /// Placed out of flow in the parent, at these edges.
    pub abs: Option<Insets>,
    pub hidden: Option<bool>,
    // Paint
    pub fill: Option<ColorValue>,
    pub grad: Option<Gradient>,
    pub radius: Option<f32>,
    /// Per-corner radii: top left, top right, bottom right, bottom left.
    pub corners: Option<[f32; 4]>,
    /// How the corners are drawn.
    pub curve: Option<CornerCurve>,
    /// Border width and colour.
    pub bw: Option<f32>,
    /// Border widths per side, top, right, bottom, left (instead of `bw`).
    pub bws: Option<[f32; 4]>,
    pub bc: Option<ColorValue>,
    /// The border's line.
    pub bstyle: Option<BorderStyle>,
    pub opacity: Option<f32>,
    /// Shadows, painted as CSS paints a list: the first on top.
    pub shadow: Option<Vec<Shadow>>,
    pub blur: Option<f32>,
    /// Blur of what is drawn behind the element.
    pub bblur: Option<f32>,
    /// Saturation of that blurred backdrop (1: unchanged; above 1 more vivid, as a material).
    /// Only with `bblur`.
    pub bsat: Option<f32>,
    /// Rotation in degrees.
    pub rot: Option<f32>,
    /// Turn about the horizontal axis through `transformOrigin`, in degrees, drawn with
    /// perspective, as CSS's `rotateX()`: a positive angle tips the top edge away from the viewer.
    #[serde(rename = "rotateX")]
    pub rotate_x: Option<f32>,
    /// Turn about the vertical axis through `transformOrigin`, in degrees, drawn with
    /// perspective, as CSS's `rotateY()`: a positive angle tips the end (right) edge away.
    #[serde(rename = "rotateY")]
    pub rotate_y: Option<f32>,
    /// The perspective distance for `rotateX` and `rotateY`, in points (CSS's `perspective()`,
    /// with the vanishing point on the origin; default 1000): smaller foreshortens more.
    pub perspective: Option<f32>,
    /// The point `scale`, `rot`, `rotateX` and `rotateY` turn about (CSS's `transform-origin`;
    /// [`TransformOrigin`]). Default: the centre.
    #[serde(rename = "transformOrigin")]
    pub transform_origin: Option<TransformOrigin>,
    pub scale: Option<f32>,
    /// A scale along one axis about `transformOrigin`, as CSS's `scaleX()` and `scaleY()`;
    /// multiplies with `scale`. The subtree is drawn into a layer of its own and stretched (text
    /// included), and lands at once: it does not move on the element's spring.
    #[serde(rename = "scaleX")]
    pub scale_x: Option<f32>,
    #[serde(rename = "scaleY")]
    pub scale_y: Option<f32>,
    /// Offset `[x, y]` in points, after layout.
    pub off: Option<[f32; 2]>,
    /// Clip children to the element's rounded rectangle.
    pub clip: Option<bool>,
    pub ring: Option<Ring>,
    // The scroll bar of a scrolling element
    /// Room the vertical bar's track leaves at its top and bottom, and the horizontal bar's at
    /// its start and end, from the element's edge: a bar laid over the list, or a corner (T176).
    pub bar_top: Option<f32>,
    pub bar_bottom: Option<f32>,
    pub bar_start: Option<f32>,
    pub bar_end: Option<f32>,
    /// How much further in from the edge it runs along the bar sits than its own gap.
    pub bar_edge: Option<f32>,
    /// `false`: the bar does not keep clear of the element's rounded corners by itself.
    pub bar_corners: Option<bool>,
    /// A drag stretches the content and springs it back on that axis even when it fits.
    pub bounce_x: Option<bool>,
    pub bounce_y: Option<bool>,
    // The edge fade of a scrolling element (`scroll-fade-*`; crate::scroll_fade)
    /// `true`: the content fades toward each end along the scroll axis; `false`: it does not.
    pub fade: Option<bool>,
    /// The full fade's cap at the start (the top, or the start of a horizontal scroller) and at
    /// the end, in points.
    pub fade_s: Option<f32>,
    pub fade_e: Option<f32>,
    /// The full fade as a share of the scroller's length (0..=1), capped by `fade_s`/`fade_e`.
    pub fade_share: Option<f32>,
    /// The fade at rest at each end, in points.
    pub fade_min_s: Option<f32>,
    pub fade_min_e: Option<f32>,
    /// How far the content scrolls from each end before that end's fade is full, in points.
    pub fade_reveal_s: Option<f32>,
    pub fade_reveal_e: Option<f32>,
    /// How far before each edge the fade ends, clear from there to the edge, in points.
    pub fade_inset_s: Option<f32>,
    pub fade_inset_e: Option<f32>,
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
    /// Ligatures and contextual alternates; `false` turns them off.
    pub liga: Option<bool>,
    /// Digits of equal width (OpenType `tnum`), for counts and columns of figures; inherited.
    pub tabular: Option<bool>,
    /// Underlined in the text's colour (`underline`; `no-underline` sets `false`). Carried down
    /// to the runs of a paragraph, as CSS's text decoration reaches its descendants.
    pub ul: Option<bool>,
    pub align: Option<TextAlign>,
    // Text (not inherited)
    /// One line, cut with an ellipsis where it does not fit. Clipping to the element's box is
    /// `clip`, which the `truncate` class also sets.
    pub truncate: Option<bool>,
    pub wrap_text: Option<bool>,
    pub lines: Option<usize>,
    pub select: Option<bool>,
    // Text fields (not inherited)
    /// The insertion caret's colour.
    pub caret: Option<ColorValue>,
    /// The placeholder's colour.
    pub ph: Option<ColorValue>,
    /// The selected text's background.
    pub sel: Option<ColorValue>,
    // Motion
    pub motion: Option<Motion>,
    /// The curve the entrance and exit play on, when it is one no spring draws (ease-in,
    /// linear): it times `enter` and `exit` alone.
    pub presence: Option<Tween>,
    pub enter: Option<Transition>,
    pub exit: Option<Transition>,
    #[serde(rename = "loop")]
    pub loop_: Option<Loop>,
    /// Descendants' `hover` states follow this element's hover (Tailwind's `group`).
    pub group: Option<bool>,
    /// No focus ring of its own, not even the renderer's default one (`outline-none`): a list
    /// whose selection shows the focus by itself (focus.ts, NO_FOCUS_RING). A ring a descendant
    /// draws for it (`group-focus-visible:`) still shows.
    pub ring_off: Option<bool>,
    // Conditional parts
    pub hover: Option<Box<Style>>,
    pub press: Option<Box<Style>>,
    /// While an ancestor marked `group` is pressed (`group-active:`): a switch's thumb while its
    /// track is pressed. The fill and the border only.
    pub group_press: Option<Box<Style>>,
    /// While the element just before or just after this one, among its parent's children, is a
    /// group and is pressed (`adjacent-active:`): the separator between two joined buttons hides
    /// beside a pressed one. Immediate neighbours only. The fill and the border only.
    pub adjacent_press: Option<Box<Style>>,
    /// While an ancestor marked `group` has focus that shows, from the keyboard
    /// (`group-focus-visible:`): the row a list's keyboard is on draws the list's ring. The ring
    /// only.
    pub group_focus_visible: Option<Box<Style>>,
    pub focus: Option<Box<Style>>,
    /// Focus that is shown: reached from the keyboard, not by a click.
    pub focus_visible: Option<Box<Style>>,
    // Component states, merged by `resolve`
    /// A popup the element controls is open (a menu's trigger, a disclosure).
    pub open: Option<Box<Style>>,
    pub checked: Option<Box<Style>>,
    pub selected: Option<Box<Style>>,
    /// The item keyboard or pointer tracking is on, in a menu or a list.
    pub highlighted: Option<Box<Style>>,
    /// The value is not valid.
    pub invalid: Option<Box<Style>>,
    pub disabled: Option<Box<Style>>,
    pub dark: Option<Box<Style>>,
    /// The window is not the active one.
    pub inactive: Option<Box<Style>>,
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
    /// A style from the JSON form the style compilers emit (the form the protocol carries).
    pub fn from_json(s: &str) -> Result<Style, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }

    /// Later wins, field by field; conditional parts merge recursively.
    pub fn merge(&mut self, o: &Style) {
        merge_fields!(self, o; dir wrap items justify self_ w h min_w max_w min_h max_h grow shrink aspect
            pt pr pb pl mt mr mb ml gap abs hidden fill grad radius corners curve bw bws bc bstyle opacity shadow
            blur bblur bsat rot rotate_x rotate_y perspective transform_origin scale scale_x scale_y off clip ring bar_top bar_bottom bar_start bar_end bar_edge bar_corners bounce_x bounce_y fade fade_s fade_e fade_share fade_min_s fade_min_e fade_reveal_s fade_reveal_e fade_inset_s fade_inset_e size weight lh lhr tracking color italic mono liga tabular ul align truncate
            wrap_text lines select caret ph sel motion presence enter exit loop_ group ring_off);
        merge_boxes!(self, o; hover press group_press adjacent_press group_focus_visible focus focus_visible open checked selected highlighted invalid disabled
            dark inactive sm md lg xl xxl);
    }

    /// The style in effect now, in the order Tailwind's CSS applies variants: base, then the
    /// component states in a fixed order (open, checked, selected, highlighted, invalid,
    /// disabled), then the breakpoints up to the window width, then inactive, then dark (each of
    /// these resolved in turn, so `dark:checked:` applies in dark when checked). Window-relative
    /// lengths become points. Interaction states stay as nested parts for the backend to paint.
    pub fn resolve(&self, env: &Env, states: States) -> Style {
        let mut s = self.clone();
        for (on, part) in [
            (states.open, &self.open),
            (states.checked, &self.checked),
            (states.selected, &self.selected),
            (states.highlighted, &self.highlighted),
            (states.invalid, &self.invalid),
            (states.disabled, &self.disabled),
        ] {
            if on && let Some(p) = part {
                s.merge(p)
            }
        }
        for (min, part) in BREAKPOINTS.iter().zip([&self.sm, &self.md, &self.lg, &self.xl, &self.xxl]) {
            if env.width >= *min && let Some(p) = part {
                s.merge(&p.resolve(env, states))
            }
        }
        if env.inactive && let Some(d) = &self.inactive {
            s.merge(&d.resolve(env, states));
        }
        if env.dark && let Some(d) = &self.dark {
            s.merge(&d.resolve(env, states));
        }
        for l in [&mut s.w, &mut s.h, &mut s.min_w, &mut s.max_w, &mut s.min_h, &mut s.max_h].into_iter().flatten() {
            *l = l.in_window(env.width, env.height)
        }
        s
    }

    /// A resolved style painted as if in the interaction states `f` forces: the hover and press
    /// parts merged into the base (the press part's colours only: a pressed control stays put,
    /// so its scale and offset are left out); for focus, the focus part merged and the focus
    /// ring returned, to be drawn as a ring that always shows (keyboard focus's ring when there
    /// is one). The one place that decides what a forced state paints.
    pub fn forced(&self, f: crate::props::Forced) -> (Style, Option<Ring>) {
        let mut s = self.clone();
        let mut ring = None;
        if f.hover && let Some(p) = &self.hover {
            s.merge(p)
        }
        if f.focus {
            if let Some(p) = &self.focus {
                let mut p = (**p).clone();
                ring = p.ring.take();
                s.merge(&p);
            }
            if let Some(r) = self.focus_visible.as_ref().and_then(|p| p.ring) {
                ring = Some(r);
            }
        }
        if f.press && let Some(p) = &self.press {
            let mut p = (**p).clone();
            p.scale = None;
            p.off = None;
            s.merge(&p)
        }
        (s, ring)
    }

    /// Whether a length here, or in a conditional part, is relative to the window, so the
    /// resolved style changes with the window's size and not only at a breakpoint.
    pub fn uses_window(&self) -> bool {
        let own = [self.w, self.h, self.min_w, self.max_w, self.min_h, self.max_h].iter().any(|l| matches!(l, Some(Length::Window { .. })));
        own || [&self.dark, &self.inactive, &self.sm, &self.md, &self.lg, &self.xl, &self.xxl, &self.open, &self.checked, &self.selected, &self.highlighted, &self.invalid, &self.disabled]
            .iter()
            .any(|p| p.as_ref().is_some_and(|p| p.uses_window()))
    }
}

/// The component states an element is in; they select the style's state parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct States {
    pub open: bool,
    pub checked: bool,
    pub selected: bool,
    pub highlighted: bool,
    pub invalid: bool,
    pub disabled: bool,
}

/// What conditional styles depend on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Env {
    pub dark: bool,
    /// The window is not the active one (or the element is inside one marked `inactive`).
    pub inactive: bool,
    /// Window width in points.
    pub width: f32,
    /// Window height in points.
    pub height: f32,
}

impl Env {
    /// A number that changes only when a resolved style could: the breakpoint, the
    /// appearance and whether the window is active. A resize within one breakpoint keeps it, so cached subtrees stay valid.
    pub fn bucket(&self) -> u64 {
        let bp = BREAKPOINTS.iter().filter(|&&m| self.width >= m).count() as u64;
        bp * 4 + self.dark as u64 + 2 * self.inactive as u64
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
        (self.italic, self.mono, self.liga, self.tabular, self.ul, self.align).hash(&mut h);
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
