//! The style object the Tailwind transform emits (and that inline `style={{...}}` uses), and how
//! it becomes Rune builder calls.
//!
//! Conditional parts are resolved here, in Rust, every time the view runs:
//! - `dark` merges when the system is dark, and colours may be `{l, d}` light/dark pairs (from
//!   CSS `light-dark()` theme tokens), so switching the system theme needs no JavaScript render;
//! - `sm` .. `xxl` merge by window width (Tailwind's breakpoints);
//! - `disabled` merges when the element is disabled.
//! Interaction states (`hover`, `press`, `focus`) become Rune's own paint-time states
//! (`hover_fill`, `press_scale`, `focus_ring` ...), so hovering re-runs no view at all.

use rune::{Color, El, LoopSpec, Spring, Transition};
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Col {
    Hex(String),
    Pair { l: String, d: String },
}

impl Col {
    pub fn resolve(&self, dark: bool) -> Color {
        let s = match self {
            Col::Hex(h) => h.as_str(),
            Col::Pair { l, d } => if dark { d } else { l },
        };
        rune::hex(s).unwrap_or(Color::srgb(0xff00ff))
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
    /// Spring bounce (0 = critically damped). Tailwind's tween curves map to bounce 0.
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
fn one() -> f64 { 1.0 }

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
    /// Line height in points.
    pub lh: Option<f32>,
    /// Line height as a multiple of the font size (Tailwind's unitless leading).
    pub lhr: Option<f32>,
    /// Letter spacing in em (Tailwind's unit); scaled by the font size here.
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
    /// Later wins, field by field; conditional parts merge recursively.
    pub fn merge(&mut self, o: &Style) {
        merge_fields!(self, o; dir wrap items justify self_ w h min_w max_w min_h max_h grow shrink aspect
            pt pr pb pl mt mr mb ml gap abs hidden fill grad radius corners bw bc opacity shadow blur bblur rot
            scale off clip ring size weight lh lhr tracking color italic mono align truncate wrap_text lines select
            motion enter exit loop_ group);
        merge_boxes!(self, o; hover press focus disabled dark sm md lg xl xxl);
    }

    /// The style in effect now: base, then breakpoints up to the window width, then dark, then
    /// disabled. Returns the flattened style.
    pub fn resolve(&self, env: &Env, disabled: bool) -> Style {
        let mut s = self.clone();
        for (min, part) in [(640.0, &self.sm), (768.0, &self.md), (1024.0, &self.lg), (1280.0, &self.xl), (1536.0, &self.xxl)] {
            if env.width >= min && let Some(p) = part { s.merge(p) }
        }
        if env.dark && let Some(d) = &self.dark {
            let d = d.resolve(env, disabled);
            s.merge(&d);
        }
        if disabled && let Some(d) = &self.disabled { s.merge(d) }
        s
    }
}

/// What conditional styles depend on; part of every memo version.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Env {
    pub dark: bool,
    pub width: f32,
}

impl Env {
    /// Breakpoint index, so a resize that crosses no breakpoint keeps memoised subtrees.
    pub fn bucket(&self) -> u64 {
        let w = self.width;
        let bp = [640.0, 768.0, 1024.0, 1280.0, 1536.0].iter().filter(|&&m| w >= m).count() as u64;
        bp * 2 + self.dark as u64
    }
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
        // A size set here resets an inherited absolute line height to the ratio, as CSS's unitless leading does.
        if s.size.is_some() && s.lh.is_none() && s.lhr.is_some() { i.lh = None }
        i
    }
    pub fn hash(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for f in [self.size, self.weight, self.lh, self.lhr, self.tracking] { f.map(f32::to_bits).hash(&mut h) }
        format!("{:?}", self.color).hash(&mut h);
        (self.italic, self.mono, &self.align).hash(&mut h);
        h.finish()
    }
    pub fn text_style(&self) -> rune::TextStyle {
        let size = self.size.unwrap_or(14.0);
        let mut t = rune::TextStyle::new(size, self.weight.unwrap_or(400.0));
        if self.mono == Some(true) { t = t.mono() }
        if self.italic == Some(true) { t = t.italic() }
        if let Some(lh) = self.lh { t = t.lh(lh) } else if let Some(r) = self.lhr { t = t.lh(r * size) }
        if let Some(tr) = self.tracking { t = t.tracking(tr * size) }
        t
    }
}

fn len_w(e: El, l: &Len) -> El {
    match l {
        Len::Pt(v) => e.w(*v),
        Len::Word(w) if w == "full" => e.w_full(),
        Len::Word(w) if w == "fit" => e.w_fit(),
        Len::Word(w) => match w.strip_suffix('%').and_then(|p| p.parse::<f32>().ok()) {
            Some(p) => e.w_frac(p / 100.0),
            None => e,
        },
    }
}
fn len_h(e: El, l: &Len) -> El {
    match l {
        Len::Pt(v) => e.h(*v),
        Len::Word(w) if w == "full" => e.h_full(),
        Len::Word(w) if w == "fit" => e.h_fit(),
        Len::Word(w) => match w.strip_suffix('%').and_then(|p| p.parse::<f32>().ok()) {
            Some(p) => e.h_frac(p / 100.0),
            None => e,
        },
    }
}

pub fn transition(name: &str) -> Option<Transition> {
    Some(match name {
        "fade" => Transition::opacity(),
        "scale" => Transition::scale(0.85),
        "slide-up" => Transition::offset(0.0, 16.0),
        "slide-down" => Transition::offset(0.0, -16.0),
        "slide-left" => Transition::offset(24.0, 0.0),
        "slide-right" => Transition::offset(-24.0, 0.0),
        "push" => Transition::push(rune::Edge::Trailing),
        "blur" => Transition::blur(8.0),
        _ => return None,
    })
}

/// Applies a resolved style (no conditional parts left except interaction states).
pub fn apply(mut e: El, s: &Style, dark: bool) -> El {
    // Layout
    if let Some(w) = &s.w { e = len_w(e, w) }
    if let Some(h) = &s.h { e = len_h(e, h) }
    if let Some(v) = s.min_w { e = e.min_w(v) }
    if let Some(v) = s.max_w { e = e.max_w(v) }
    if let Some(v) = s.min_h { e = e.min_h(v) }
    if let Some(v) = s.max_h { e = e.max_h(v) }
    if let Some(v) = s.grow { e = e.grow(v) }
    if let Some(v) = s.shrink { e = e.shrink_by(v) }
    if let Some(v) = s.aspect { e = e.aspect_ratio(v) }
    if let Some(v) = s.pt { e = e.pt(v) }
    if let Some(v) = s.pr { e = e.pr(v) }
    if let Some(v) = s.pb { e = e.pb(v) }
    if let Some(v) = s.pl { e = e.pl(v) }
    if let Some(v) = s.mt { e = e.mt(v) }
    if let Some(v) = s.mr { e = e.mr(v) }
    if let Some(v) = s.mb { e = e.mb(v) }
    if let Some(v) = s.ml { e = e.ml(v) }
    if let Some(v) = s.gap { e = e.gap(v) }
    if s.wrap == Some(true) { e = e.flex_wrap() }
    if let Some(a) = &s.items {
        e = match a.as_str() { "start" => e.items_start(), "center" => e.items_center(), "end" => e.items_end(),
            "baseline" => e.items_baseline(), _ => e.items_stretch() };
    }
    if let Some(j) = &s.justify {
        e = match j.as_str() { "center" => e.justify_center(), "end" => e.justify_end(), "between" => e.justify_between(),
            "around" => e.justify_around(), "evenly" => e.justify_evenly(), _ => e.justify_start() };
    }
    if let Some(a) = &s.self_ {
        e = match a.as_str() { "start" => e.self_start(), "center" => e.self_center(), "end" => e.self_end(),
            "baseline" => e.self_baseline(), "stretch" => e.self_stretch(), _ => e.self_auto() };
    }
    if let Some([l, t]) = s.abs { e = e.absolute(l, t) }
    if s.hidden == Some(true) { e = e.hidden(true) }
    // Paint
    if let Some(c) = &s.fill { e = e.fill(c.resolve(dark)) }
    if let Some(g) = &s.grad {
        let stops: Vec<(f32, Color)> = g.s.iter().map(|(p, c)| (*p, c.resolve(dark))).collect();
        e = e.linear_gradient(g.a, stops);
    }
    if let Some(c) = s.corners { e = e.corners(c) } else if let Some(r) = s.radius { e = e.radius(r) }
    if let Some(w) = s.bw.filter(|w| *w > 0.0) {
        let c = s.bc.as_ref().map(|c| c.resolve(dark)).unwrap_or(if dark { Color::srgb(0x3a3b42) } else { Color::srgb(0xe5e7eb) });
        e = e.border(w, c);
    }
    if let Some(o) = s.opacity { e = e.opacity(o) }
    if let Some((y, b, c)) = &s.shadow { e = e.shadow(*y, *b, c.resolve(dark)) }
    if let Some(b) = s.blur { e = e.blur(b) }
    if let Some(b) = s.bblur { e = e.backdrop_blur(b) }
    if let Some(r) = s.rot { e = e.rotate(r.to_radians()) }
    if let Some(k) = s.scale { e = e.scale(k) }
    if let Some([x, y]) = s.off { e = e.offset(x, y) }
    if s.clip == Some(true) { e = e.clip_rounded(s.radius.unwrap_or(0.0)) }
    // A ring outside a focus state draws as a border (Rune has no outside ring at rest).
    if let Some((w, _o, c)) = &s.ring && s.bw.is_none() { e = e.border(*w, c.resolve(dark)) }
    // Motion
    if let Some(m) = &s.motion { e = e.motion(Spring::new(m.d.max(0.05), m.b)) }
    match (s.enter.as_deref().and_then(transition), s.exit.as_deref().and_then(transition)) {
        (Some(a), Some(b)) => e = e.transition(Transition::asymmetric(a, b)),
        (Some(a), None) => e = e.transition(a),
        (None, Some(b)) => e = e.transition(Transition::asymmetric(Transition::identity(), b)),
        _ => {}
    }
    if let Some(l) = &s.loop_ {
        let spec = match l.k.as_str() {
            "spin" => LoopSpec::rotation(l.p),
            "pulse" => LoopSpec::opacity(l.p, 0.0, 0.5, 1.0),
            "ping" => LoopSpec::scale(l.p, 0.0, 1.0, 1.25),
            "bounce" => LoopSpec::slide(l.p, [0.0, 0.0], [0.0, -0.25]), // fractions of own size
            _ => LoopSpec::slide(l.p, [0.0, 0.0], l.to.unwrap_or([0.5, 0.0])),
        };
        e = e.looping(spec);
    }
    if s.group == Some(true) { e = e.hover_group() }
    // Interaction states: Rune paints them without a view run.
    if let Some(h) = &s.hover {
        if let Some(c) = &h.fill { e = e.hover_fill(c.resolve(dark)) }
        if let Some(c) = &h.bc { e = e.hover_border(c.resolve(dark)) }
        if let Some(k) = h.scale { e = e.hover_scale(k) }
    }
    if let Some(p) = &s.press {
        if let Some(c) = &p.fill { e = e.press_fill(c.resolve(dark)) }
        if let Some(c) = &p.bc { e = e.press_border(c.resolve(dark)) }
        if let Some(k) = p.scale { e = e.press_scale(k) }
        if let Some(c) = &p.color { e = e.press_color(c.resolve(dark)) }
        if let Some([x, y]) = p.off { e = e.press_offset(x, y) }
    }
    if let Some(f) = &s.focus {
        if let Some(c) = &f.fill { e = e.focus_fill(c.resolve(dark)) }
        if let Some(c) = &f.bc { e = e.focus_border(c.resolve(dark)) }
        if let Some((w, o, c)) = &f.ring { e = e.focus_ring(*w, *o, c.resolve(dark)) }
    }
    e
}

/// Text-only properties that do not inherit.
pub fn apply_text(mut e: El, s: &Style, inh: &Inh, dark: bool) -> El {
    let c = inh.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(if dark { Color::srgb(0xf2f3f5) } else { Color::srgb(0x1c1d22) });
    e = e.color(c);
    if let Some(a) = &inh.align {
        e = e.align(match a.as_str() { "center" => rune::Align::Center, "end" | "right" => rune::Align::End, _ => rune::Align::Start });
    }
    if s.truncate == Some(true) { e = e.truncate() }
    if s.wrap_text == Some(true) { e = e.wrap() }
    if let Some(n) = s.lines { e = e.wrap().max_lines(n) }
    if s.select == Some(true) { e = e.selectable(true) }
    e
}
