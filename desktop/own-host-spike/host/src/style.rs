//! The style object the Tailwind transform emits (and that inline `style={{...}}` uses).
//!
//! The field set and its JSON shape are the protocol's (see the Rune host's `style.rs`, which this
//! copies field for field so both hosts read the same compiled classes). What is new here is where
//! each field goes: layout fields become a `taffy::Style`, paint fields are read by `paint.rs`,
//! text fields by `text.rs`, motion fields by `anim.rs`.
//!
//! Conditional parts are resolved in Rust: `dark` and `{l, d}` colours by the system appearance,
//! `sm`..`xxl` by window width, `disabled` by the element's state; `hover`, `press` and `focus`
//! are merged at paint time from the host's own interaction state, so they need no render.

use serde::Deserialize;
use taffy::prelude::*;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Col {
    Hex(String),
    Pair { l: String, d: String },
}

/// Straight (not premultiplied) sRGB colour, 0..1.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rgba(pub [f32; 4]);

impl Rgba {
    pub const fn hex(v: u32) -> Rgba {
        Rgba([((v >> 16) & 0xff) as f32 / 255.0, ((v >> 8) & 0xff) as f32 / 255.0, (v & 0xff) as f32 / 255.0, 1.0])
    }
    pub fn parse(s: &str) -> Option<Rgba> {
        let s = s.strip_prefix('#')?;
        let n = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok().map(|v| v as f32 / 255.0);
        match s.len() {
            6 => Some(Rgba([n(0)?, n(2)?, n(4)?, 1.0])),
            8 => Some(Rgba([n(0)?, n(2)?, n(4)?, n(6)?])),
            _ => None,
        }
    }
    pub fn alpha(self, a: f32) -> Rgba {
        let mut c = self;
        c.0[3] *= a;
        c
    }
    pub fn lerp(self, o: Rgba, t: f32) -> Rgba {
        let mut c = [0.0; 4];
        for i in 0..4 {
            c[i] = self.0[i] + (o.0[i] - self.0[i]) * t;
        }
        Rgba(c)
    }
}

impl Col {
    pub fn resolve(&self, dark: bool) -> Rgba {
        let s = match self {
            Col::Hex(h) => h.as_str(),
            Col::Pair { l, d } => if dark { d } else { l },
        };
        Rgba::parse(s).unwrap_or(Rgba([1.0, 0.0, 1.0, 1.0]))
    }
}

/// A length: points, or "full" / "fit" / "50%".
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Len {
    Pt(f32),
    Word(String),
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Grad {
    /// Angle in degrees, CSS convention (90 = to right).
    pub a: f32,
    pub s: Vec<(f32, Col)>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Motion {
    /// Duration in seconds.
    pub d: f32,
    #[serde(default)]
    pub b: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Loop {
    /// "spin" | "pulse" | "bounce" | "ping" | "slide"
    pub k: String,
    #[serde(default = "one")]
    pub p: f64,
    #[serde(default)]
    pub to: Option<[f32; 2]>,
}
fn one() -> f64 {
    1.0
}

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Style {
    // Layout
    pub dir: Option<String>,
    pub wrap: Option<bool>,
    pub items: Option<String>,
    pub justify: Option<String>,
    #[serde(rename = "self")]
    pub self_: Option<String>,
    pub w: Option<Len>,
    pub h: Option<Len>,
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
    pub abs: Option<[f32; 2]>,
    pub hidden: Option<bool>,
    // Paint
    pub fill: Option<Col>,
    pub grad: Option<Grad>,
    pub radius: Option<f32>,
    pub corners: Option<[f32; 4]>,
    pub bw: Option<f32>,
    pub bc: Option<Col>,
    pub opacity: Option<f32>,
    pub shadow: Option<(f32, f32, Col)>,
    pub blur: Option<f32>,
    pub bblur: Option<f32>,
    pub rot: Option<f32>,
    pub scale: Option<f32>,
    pub off: Option<[f32; 2]>,
    pub clip: Option<bool>,
    pub ring: Option<(f32, f32, Col)>,
    // Text (inherited by descendants, as CSS does)
    pub size: Option<f32>,
    pub weight: Option<f32>,
    pub lh: Option<f32>,
    pub lhr: Option<f32>,
    pub tracking: Option<f32>,
    pub color: Option<Col>,
    pub italic: Option<bool>,
    pub mono: Option<bool>,
    pub align: Option<String>,
    pub truncate: Option<bool>,
    pub wrap_text: Option<bool>,
    pub lines: Option<usize>,
    pub select: Option<bool>,
    // Motion
    pub motion: Option<Motion>,
    pub enter: Option<String>,
    pub exit: Option<String>,
    #[serde(rename = "loop")]
    pub loop_: Option<Loop>,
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

impl Style {
    pub fn merge(&mut self, o: &Style) {
        merge_fields!(self, o; dir wrap items justify self_ w h min_w max_w min_h max_h grow shrink aspect
            pt pr pb pl mt mr mb ml gap abs hidden fill grad radius corners bw bc opacity shadow blur bblur rot
            scale off clip ring size weight lh lhr tracking color italic mono align truncate wrap_text lines select
            motion enter exit loop_ group);
        merge_boxes!(self, o; hover press focus disabled dark sm md lg xl xxl);
    }

    /// Base, then breakpoints up to the window width, then dark, then disabled.
    pub fn resolve(&self, env: &Env, disabled: bool) -> Style {
        let mut s = self.clone();
        for (min, part) in [(640.0, &self.sm), (768.0, &self.md), (1024.0, &self.lg), (1280.0, &self.xl), (1536.0, &self.xxl)] {
            if env.width >= min && let Some(p) = part {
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

    /// Corner radii [tl, tr, br, bl].
    pub fn radii(&self) -> [f32; 4] {
        self.corners.unwrap_or([self.radius.unwrap_or(0.0); 4])
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Env {
    pub dark: bool,
    pub width: f32,
}

/// Text properties inherited down the tree, as CSS inherits them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inh {
    pub size: Option<f32>,
    pub weight: Option<f32>,
    pub lh: Option<f32>,
    pub lhr: Option<f32>,
    pub tracking: Option<f32>,
    pub color: Option<Col>,
    pub italic: Option<bool>,
    pub mono: Option<bool>,
    pub align: Option<String>,
}

impl Inh {
    pub fn with(&self, s: &Style) -> Inh {
        let mut i = self.clone();
        merge_fields!(i, s; size weight lh lhr tracking color italic mono align);
        if s.size.is_some() && s.lh.is_none() && s.lhr.is_some() {
            i.lh = None
        }
        i
    }
    pub fn size(&self) -> f32 {
        self.size.unwrap_or(14.0)
    }
    /// Line height in points (CSS `normal` approximated as 1.25).
    pub fn line_height(&self) -> f32 {
        if let Some(lh) = self.lh { lh } else if let Some(r) = self.lhr { r * self.size() } else { self.size() * 1.25 }
    }
    pub fn color(&self, dark: bool) -> Rgba {
        self.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(if dark { Rgba::hex(0xf2f3f5) } else { Rgba::hex(0x1c1d22) })
    }
}

fn dim(l: &Len) -> Dimension {
    match l {
        Len::Pt(v) => Dimension::length(*v),
        Len::Word(w) if w == "full" => Dimension::percent(1.0),
        Len::Word(w) if w == "fit" => Dimension::auto(),
        Len::Word(w) => match w.strip_suffix('%').and_then(|p| p.parse::<f32>().ok()) {
            Some(p) => Dimension::percent(p / 100.0),
            None => Dimension::auto(),
        },
    }
}

/// How a node sits in its parent, for the Taffy style.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Normal,
    /// A child of a scroll view: never shrunk to fit the viewport.
    InScroll,
    /// A row of a virtual list: placed at `index * estimate`.
    VRow(usize, u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Box_ {
    /// A flex container (view, scroll content).
    Flex,
    /// A leaf measured by text or an input field.
    Leaf,
    Scroll { horizontal: bool },
}

/// The resolved style as a Taffy style. Defaults follow the Rune host: a view is a flex column
/// unless a class says `flex`/`flex-row`; flex items shrink as in CSS.
pub fn to_taffy(s: &Style, kind: Box_, slot: Slot, border_extra: f32) -> taffy::Style {
    let mut t = taffy::Style::default();
    t.display = if s.hidden == Some(true) { Display::None } else { Display::Flex };
    t.flex_direction = match (kind, s.dir.as_deref()) {
        (Box_::Scroll { horizontal: true }, _) => FlexDirection::Row,
        (_, Some("row")) => FlexDirection::Row,
        _ => FlexDirection::Column,
    };
    if s.wrap == Some(true) {
        t.flex_wrap = FlexWrap::Wrap;
    }
    t.align_items = (match s.items.as_deref() {
        Some("start") => AlignItems::FLEX_START,
        Some("center") => AlignItems::CENTER,
        Some("end") => AlignItems::FLEX_END,
        Some("baseline") => AlignItems::BASELINE,
        _ => AlignItems::STRETCH,
    });
    t.justify_content = (match s.justify.as_deref() {
        Some("center") => JustifyContent::CENTER,
        Some("end") => JustifyContent::FLEX_END,
        Some("between") => JustifyContent::SPACE_BETWEEN,
        Some("around") => JustifyContent::SPACE_AROUND,
        Some("evenly") => JustifyContent::SPACE_EVENLY,
        _ => JustifyContent::FLEX_START,
    });
    t.align_self = match s.self_.as_deref() {
        Some("start") => Some(AlignSelf::FLEX_START),
        Some("center") => Some(AlignSelf::CENTER),
        Some("end") => Some(AlignSelf::FLEX_END),
        Some("baseline") => Some(AlignSelf::BASELINE),
        Some("stretch") => Some(AlignSelf::STRETCH),
        _ => None,
    };
    if let Some(w) = &s.w {
        t.size.width = dim(w)
    }
    if let Some(h) = &s.h {
        t.size.height = dim(h)
    }
    if let Some(v) = s.min_w {
        t.min_size.width = LengthPercentageAuto::length(v)
    }
    if let Some(v) = s.min_h {
        t.min_size.height = LengthPercentageAuto::length(v)
    }
    if let Some(v) = s.max_w {
        t.max_size.width = LengthPercentageAuto::length(v)
    }
    if let Some(v) = s.max_h {
        t.max_size.height = LengthPercentageAuto::length(v)
    }
    t.flex_grow = s.grow.unwrap_or(0.0);
    t.flex_shrink = s.shrink.unwrap_or(if slot == Slot::InScroll { 0.0 } else { 1.0 });
    t.aspect_ratio = s.aspect;
    let lp = |v: Option<f32>| LengthPercentage::length(v.unwrap_or(0.0));
    let lpa = |v: Option<f32>| LengthPercentageAuto::length(v.unwrap_or(0.0));
    t.padding = taffy::Rect { left: lp(s.pl), right: lp(s.pr), top: lp(s.pt), bottom: lp(s.pb) };
    t.margin = taffy::Rect { left: lpa(s.ml), right: lpa(s.mr), top: lpa(s.mt), bottom: lpa(s.mb) };
    let bw = s.bw.unwrap_or(0.0) + border_extra;
    t.border = taffy::Rect { left: lp(Some(bw)), right: lp(Some(bw)), top: lp(Some(bw)), bottom: lp(Some(bw)) };
    if let Some(g) = s.gap {
        t.gap = taffy::Size { width: LengthPercentage::length(g), height: LengthPercentage::length(g) };
    }
    if let Some([l, top]) = s.abs {
        t.position = Position::Absolute;
        t.inset = taffy::Rect { left: LengthPercentageAuto::length(l), top: LengthPercentageAuto::length(top), right: LengthPercentageAuto::auto(), bottom: LengthPercentageAuto::auto() };
    }
    if let Box_::Scroll { horizontal } = kind {
        // A scroll view's own minimum size is not its content's (CSS `overflow: scroll`).
        if horizontal {
            t.overflow.x = taffy::Overflow::Scroll;
        } else {
            t.overflow.y = taffy::Overflow::Scroll;
        }
        t.scrollbar_width = 0.0;
        if t.min_size.height == LengthPercentageAuto::auto() {
            t.min_size.height = LengthPercentageAuto::length(0.0);
        }
    }
    if let Slot::VRow(index, est) = slot {
        t.position = Position::Absolute;
        let top = index as f32 * est as f32;
        t.inset = taffy::Rect { left: LengthPercentageAuto::length(0.0), right: LengthPercentageAuto::length(0.0), top: LengthPercentageAuto::length(top), bottom: LengthPercentageAuto::auto() };
    }
    t
}
