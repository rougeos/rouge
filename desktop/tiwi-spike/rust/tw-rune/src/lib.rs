//! The Rune backend for our style type: the one place that names Rune. A port of the React
//! layer host's `style::apply` (desktop/react-rune-spike/host/src/style.rs), taking our
//! `tw_style::Style` instead of the JSON-shaped one, and the constructors a proof needs:
//!
//! ```ignore
//! Card::new().size(CardSize::Large).el(dark)        // view  -> El
//! Title::new().text(dark, "Tasks")                  // text  -> El
//! Field::new().input(dark, &state.edit)             // input -> El
//! ```
//!
//! In the framework (spec 13) this file becomes part of the core's Rune backend: a component
//! hands the core a `Style`, and the appearance (`dark`) is resolved there, not by the caller.

use rune::{Color, El, IntoTextStr, LoopSpec, ScrollSpec, Spring, TextEdit, TextStyle, Transition, col, row, text, text_input};
use tw_style::{Align, Col, Dir, InputKind, Justify, Len, LoopKind, ScrollKind, Style, TextAlign, TextKind, Trans, ViewKind};

pub use tw_style;

/// Light or dark: a `bool`, or the view's context.
pub trait Appearance {
    fn is_dark(&self) -> bool;
}
impl Appearance for bool {
    fn is_dark(&self) -> bool { *self }
}
impl<S> Appearance for rune::Cx<S> {
    fn is_dark(&self) -> bool { self.system_dark() }
}
impl<T: Appearance + ?Sized> Appearance for &T {
    fn is_dark(&self) -> bool { (**self).is_dark() }
}
impl<T: Appearance + ?Sized> Appearance for &mut T {
    fn is_dark(&self) -> bool { (**self).is_dark() }
}

#[inline]
pub fn color(c: Col, dark: bool) -> Color {
    Color::srgba(c.rgba(dark))
}

fn len_w(e: El, l: Len) -> El {
    match l { Len::Pt(v) => e.w(v), Len::Full => e.w_full(), Len::Fit => e.w_fit(), Len::Frac(f) => e.w_frac(f) }
}
fn len_h(e: El, l: Len) -> El {
    match l { Len::Pt(v) => e.h(v), Len::Full => e.h_full(), Len::Fit => e.h_fit(), Len::Frac(f) => e.h_frac(f) }
}
fn transition(t: Trans) -> Transition {
    match t {
        Trans::Fade => Transition::opacity(),
        Trans::Scale => Transition::scale(0.85),
        Trans::SlideUp => Transition::offset(0.0, 16.0),
        Trans::SlideDown => Transition::offset(0.0, -16.0),
        Trans::SlideLeft => Transition::offset(24.0, 0.0),
        Trans::SlideRight => Transition::offset(-24.0, 0.0),
        Trans::Push => Transition::push(rune::Edge::Trailing),
        Trans::Blur => Transition::blur(8.0),
    }
}

/// Text properties into Rune's text style (no inheritance: the element's own classes only).
pub fn text_style(s: &Style) -> TextStyle {
    let size = s.size.unwrap_or(14.0);
    let mut t = TextStyle::new(size, s.weight.unwrap_or(400.0));
    if s.mono == Some(true) { t = t.mono() }
    if s.italic == Some(true) { t = t.italic() }
    if let Some(lh) = s.lh { t = t.lh(lh) } else if let Some(r) = s.lhr { t = t.lh(r * size) }
    if let Some(tr) = s.tracking { t = t.tracking(tr * size) }
    t
}

/// Text-only properties that are not part of the text style.
pub fn apply_text(mut e: El, s: &Style, dark: bool) -> El {
    let c = s.color.map(|c| color(c, dark)).unwrap_or(if dark { Color::srgb(0xf2f3f5) } else { Color::srgb(0x1c1d22) });
    e = e.color(c);
    if let Some(a) = s.align {
        e = e.align(match a { TextAlign::Center => rune::Align::Center, TextAlign::End => rune::Align::End, TextAlign::Start => rune::Align::Start });
    }
    if s.truncate == Some(true) { e = e.truncate() }
    if s.wrap_text == Some(true) { e = e.wrap() }
    if let Some(n) = s.lines { e = e.wrap().max_lines(n as usize) }
    if s.select == Some(true) { e = e.selectable(true) }
    e
}

/// Everything else, in the host's order.
pub fn apply(mut e: El, s: &Style, dark: bool) -> El {
    if let Some(w) = s.w { e = len_w(e, w) }
    if let Some(h) = s.h { e = len_h(e, h) }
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
    if let Some(a) = s.items {
        e = match a { Align::Start => e.items_start(), Align::Center => e.items_center(), Align::End => e.items_end(), Align::Baseline => e.items_baseline(), _ => e.items_stretch() };
    }
    if let Some(j) = s.justify {
        e = match j { Justify::Center => e.justify_center(), Justify::End => e.justify_end(), Justify::Between => e.justify_between(),
            Justify::Around => e.justify_around(), Justify::Evenly => e.justify_evenly(), Justify::Start => e.justify_start() };
    }
    if let Some(a) = s.self_ {
        e = match a { Align::Start => e.self_start(), Align::Center => e.self_center(), Align::End => e.self_end(),
            Align::Baseline => e.self_baseline(), Align::Stretch => e.self_stretch(), Align::Auto => e.self_auto() };
    }
    if let Some([l, t]) = s.abs { e = e.absolute(l, t) }
    if s.hidden == Some(true) { e = e.hidden(true) }
    if let Some(c) = s.fill { e = e.fill(color(c, dark)) }
    if let Some(g) = s.grad {
        e = e.linear_gradient(g.angle, g.stops.iter().map(|(p, c)| (*p, color(*c, dark))).collect::<Vec<_>>());
    }
    if let Some(c) = s.corners { e = e.corners(c) } else if let Some(r) = s.radius { e = e.radius(r) }
    if let Some(w) = s.bw.filter(|w| *w > 0.0) {
        let c = s.bc.map(|c| color(c, dark)).unwrap_or(if dark { Color::srgb(0x3a3b42) } else { Color::srgb(0xe5e7eb) });
        e = e.border(w, c);
    }
    if let Some(o) = s.opacity { e = e.opacity(o) }
    if let Some((y, b, c)) = s.shadow { e = e.shadow(y, b, color(c, dark)) }
    if let Some(b) = s.blur { e = e.blur(b) }
    if let Some(b) = s.bblur { e = e.backdrop_blur(b) }
    if let Some(r) = s.rot { e = e.rotate(r.to_radians()) }
    if let Some(k) = s.scale { e = e.scale(k) }
    if let Some([x, y]) = s.off { e = e.offset(x, y) }
    if s.clip == Some(true) { e = e.clip_rounded(s.radius.unwrap_or(0.0)) }
    if let Some((w, _o, c)) = s.ring && s.bw.is_none() { e = e.border(w, color(c, dark)) }
    if let Some((d, b)) = s.motion { e = e.motion(Spring::new(d.max(0.05), b)) }
    match (s.enter.map(transition), s.exit.map(transition)) {
        (Some(a), Some(b)) => e = e.transition(Transition::asymmetric(a, b)),
        (Some(a), None) => e = e.transition(a),
        (None, Some(b)) => e = e.transition(Transition::asymmetric(Transition::identity(), b)),
        _ => {}
    }
    if let Some(l) = s.loop_ {
        let p = l.period as f64;
        e = e.looping(match l.kind {
            LoopKind::Spin => LoopSpec::rotation(p),
            LoopKind::Pulse => LoopSpec::opacity(p, 0.0, 0.5, 1.0),
            LoopKind::Ping => LoopSpec::scale(p, 0.0, 1.0, 1.25),
            LoopKind::Bounce => LoopSpec::slide(p, [0.0, 0.0], [0.0, -0.25]),
            LoopKind::Slide => LoopSpec::slide(p, [0.0, 0.0], l.to),
        });
    }
    if s.group == Some(true) { e = e.hover_group() }
    let (h, p, f) = (&s.hover, &s.press, &s.focus);
    if let Some(c) = h.fill { e = e.hover_fill(color(c, dark)) }
    if let Some(c) = h.bc { e = e.hover_border(color(c, dark)) }
    if let Some(k) = h.scale { e = e.hover_scale(k) }
    if let Some(c) = p.fill { e = e.press_fill(color(c, dark)) }
    if let Some(c) = p.bc { e = e.press_border(color(c, dark)) }
    if let Some(k) = p.scale { e = e.press_scale(k) }
    if let Some(c) = p.color { e = e.press_color(color(c, dark)) }
    if let Some([x, y]) = p.off { e = e.press_offset(x, y) }
    if let Some(c) = f.fill { e = e.focus_fill(color(c, dark)) }
    if let Some(c) = f.bc { e = e.focus_border(color(c, dark)) }
    if let Some((w, o, c)) = f.ring { e = e.focus_ring(w, o, color(c, dark)) }
    e
}

/// `view` components: a column, or a row when the classes say `flex` / `flex-row`.
pub trait ViewEl {
    fn el(&self, a: impl Appearance) -> El;
}
impl<T: ViewKind> ViewEl for T {
    fn el(&self, a: impl Appearance) -> El {
        let s = self.style();
        let e = if s.dir == Some(Dir::Row) { row() } else { col() };
        apply(e, &s, a.is_dark())
    }
}

pub trait ScrollEl {
    fn scroll(&self, a: impl Appearance) -> El;
}
impl<T: ScrollKind> ScrollEl for T {
    fn scroll(&self, a: impl Appearance) -> El {
        let s = self.style();
        apply(col().scroll(ScrollSpec::default()).min_h(0.0), &s, a.is_dark())
    }
}

pub trait TextEl {
    fn text(&self, a: impl Appearance, content: impl IntoTextStr) -> El;
}
impl<T: TextKind> TextEl for T {
    fn text(&self, a: impl Appearance, content: impl IntoTextStr) -> El {
        let (s, dark) = (self.style(), a.is_dark());
        apply(apply_text(text(content).font(text_style(&s)), &s, dark), &s, dark)
    }
}

pub trait InputEl {
    fn input(&self, a: impl Appearance, edit: &TextEdit) -> El;
}
impl<T: InputKind> InputEl for T {
    fn input(&self, a: impl Appearance, edit: &TextEdit) -> El {
        let (s, dark) = (self.style(), a.is_dark());
        apply(apply_text(text_input(edit, text_style(&s)), &s, dark), &s, dark)
    }
}
