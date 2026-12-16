//! Our style properties as Rune builder calls.

use kit_core::style::{AlignItems, AlignSelf, ColorValue, Inherited, Justify, Length, LoopKind, Style, TextAlign, TextStyle, Transition};
use kit_core::theme;
use rune::{El, LoopSpec, Spring};

pub fn color(c: kit_core::style::Color) -> rune::Color {
    rune::Color::srgba_u8(c.r, c.g, c.b, c.a)
}

pub fn cv(c: &ColorValue, dark: bool) -> rune::Color {
    color(c.resolve(dark))
}

pub fn spring((d, b): (f32, f32)) -> Spring {
    Spring::new(d, b)
}

pub fn text_style(t: &TextStyle) -> rune::TextStyle {
    let mut s = rune::TextStyle::new(t.size, t.weight);
    if t.mono {
        s = s.mono()
    }
    if t.italic {
        s = s.italic()
    }
    if let Some(lh) = t.line_height {
        s = s.lh(lh)
    }
    if let Some(tr) = t.tracking {
        s = s.tracking(tr)
    }
    s
}

fn width(e: El, l: Length) -> El {
    match l {
        Length::Points(v) => e.w(v),
        Length::Full => e.w_full(),
        Length::Fit => e.w_fit(),
        Length::Fraction(f) => e.w_frac(f),
        Length::Unknown => e,
    }
}

fn height(e: El, l: Length) -> El {
    match l {
        Length::Points(v) => e.h(v),
        Length::Full => e.h_full(),
        Length::Fit => e.h_fit(),
        Length::Fraction(f) => e.h_frac(f),
        Length::Unknown => e,
    }
}

fn transition(t: Transition) -> Option<rune::Transition> {
    Some(match t {
        Transition::Fade => rune::Transition::opacity(),
        Transition::Scale => rune::Transition::scale(0.85),
        Transition::SlideUp => rune::Transition::offset(0.0, 16.0),
        Transition::SlideDown => rune::Transition::offset(0.0, -16.0),
        Transition::SlideLeft => rune::Transition::offset(24.0, 0.0),
        Transition::SlideRight => rune::Transition::offset(-24.0, 0.0),
        Transition::Push => rune::Transition::push(rune::Edge::Trailing),
        Transition::Blur => rune::Transition::blur(8.0),
        Transition::Unknown => return None,
    })
}

/// Applies a resolved style (no conditional parts left except interaction states).
pub fn apply(mut e: El, s: &Style, dark: bool) -> El {
    // Layout
    if let Some(w) = s.w {
        e = width(e, w)
    }
    if let Some(h) = s.h {
        e = height(e, h)
    }
    if let Some(v) = s.min_w {
        e = e.min_w(v)
    }
    if let Some(v) = s.max_w {
        e = e.max_w(v)
    }
    if let Some(v) = s.min_h {
        e = e.min_h(v)
    }
    if let Some(v) = s.max_h {
        e = e.max_h(v)
    }
    if let Some(v) = s.grow {
        e = e.grow(v)
    }
    if let Some(v) = s.shrink {
        e = e.shrink_by(v)
    }
    if let Some(v) = s.aspect {
        e = e.aspect_ratio(v)
    }
    if let Some(v) = s.pt {
        e = e.pt(v)
    }
    if let Some(v) = s.pr {
        e = e.pr(v)
    }
    if let Some(v) = s.pb {
        e = e.pb(v)
    }
    if let Some(v) = s.pl {
        e = e.pl(v)
    }
    if let Some(v) = s.mt {
        e = e.mt(v)
    }
    if let Some(v) = s.mr {
        e = e.mr(v)
    }
    if let Some(v) = s.mb {
        e = e.mb(v)
    }
    if let Some(v) = s.ml {
        e = e.ml(v)
    }
    if let Some(v) = s.gap {
        e = e.gap(v)
    }
    if s.wrap == Some(true) {
        e = e.flex_wrap()
    }
    if let Some(a) = s.items {
        e = match a {
            AlignItems::Start => e.items_start(),
            AlignItems::Center => e.items_center(),
            AlignItems::End => e.items_end(),
            AlignItems::Baseline => e.items_baseline(),
            AlignItems::Stretch => e.items_stretch(),
        };
    }
    if let Some(j) = s.justify {
        e = match j {
            Justify::Center => e.justify_center(),
            Justify::End => e.justify_end(),
            Justify::Between => e.justify_between(),
            Justify::Around => e.justify_around(),
            Justify::Evenly => e.justify_evenly(),
            Justify::Start => e.justify_start(),
        };
    }
    if let Some(a) = s.self_ {
        e = match a {
            AlignSelf::Start => e.self_start(),
            AlignSelf::Center => e.self_center(),
            AlignSelf::End => e.self_end(),
            AlignSelf::Baseline => e.self_baseline(),
            AlignSelf::Stretch => e.self_stretch(),
            AlignSelf::Auto => e.self_auto(),
        };
    }
    if let Some([l, t]) = s.abs {
        e = e.absolute(l, t)
    }
    if s.hidden == Some(true) {
        e = e.hidden(true)
    }
    // Paint
    if let Some(c) = &s.fill {
        e = e.fill(cv(c, dark))
    }
    if let Some(g) = &s.grad {
        let stops: Vec<(f32, rune::Color)> = g.stops.iter().map(|(p, c)| (*p, cv(c, dark))).collect();
        e = e.linear_gradient(g.angle, stops);
    }
    if let Some(c) = s.corners {
        e = e.corners(c)
    } else if let Some(r) = s.radius {
        e = e.radius(r)
    }
    if let Some(w) = s.bw.filter(|w| *w > 0.0) {
        let c = s.bc.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::border(dark));
        e = e.border(w, color(c));
    }
    if let Some(o) = s.opacity {
        e = e.opacity(o)
    }
    if let Some(sh) = &s.shadow {
        e = e.shadow(sh.0, sh.1, cv(&sh.2, dark))
    }
    if let Some(b) = s.blur {
        e = e.blur(b)
    }
    if let Some(b) = s.bblur {
        e = e.backdrop_blur(b)
    }
    if let Some(r) = s.rot {
        e = e.rotate(r.to_radians())
    }
    if let Some(k) = s.scale {
        e = e.scale(k)
    }
    if let Some([x, y]) = s.off {
        e = e.offset(x, y)
    }
    if s.clip == Some(true) {
        e = e.clip_rounded(s.radius.unwrap_or(0.0))
    }
    // A ring outside a focus state draws as a border (Rune has no outside ring at rest).
    if let Some(r) = &s.ring
        && s.bw.is_none()
    {
        e = e.border(r.0, cv(&r.2, dark))
    }
    // Motion
    if let Some(m) = &s.motion {
        e = e.motion(Spring::new(m.duration.max(theme::MIN_MOTION_DURATION), m.bounce))
    }
    match (s.enter.and_then(transition), s.exit.and_then(transition)) {
        (Some(a), Some(b)) => e = e.transition(rune::Transition::asymmetric(a, b)),
        (Some(a), None) => e = e.transition(a),
        (None, Some(b)) => e = e.transition(rune::Transition::asymmetric(rune::Transition::identity(), b)),
        _ => {}
    }
    if let Some(l) = &s.loop_ {
        let spec = match l.kind {
            LoopKind::Spin => LoopSpec::rotation(l.period),
            LoopKind::Pulse => LoopSpec::opacity(l.period, 0.0, 0.5, 1.0),
            LoopKind::Ping => LoopSpec::scale(l.period, 0.0, 1.0, 1.25),
            // Rune's slide travel is in fractions of the element's own size, as ours is.
            LoopKind::Bounce => LoopSpec::slide(l.period, [0.0, 0.0], [0.0, -0.25]),
            LoopKind::Slide => LoopSpec::slide(l.period, [0.0, 0.0], l.to.unwrap_or([0.5, 0.0])),
        };
        e = e.looping(spec);
    }
    if s.group == Some(true) {
        e = e.hover_group()
    }
    // Interaction states: Rune paints them without a view run.
    if let Some(h) = &s.hover {
        if let Some(c) = &h.fill {
            e = e.hover_fill(cv(c, dark))
        }
        if let Some(c) = &h.bc {
            e = e.hover_border(cv(c, dark))
        }
        if let Some(k) = h.scale {
            e = e.hover_scale(k)
        }
    }
    if let Some(p) = &s.press {
        if let Some(c) = &p.fill {
            e = e.press_fill(cv(c, dark))
        }
        if let Some(c) = &p.bc {
            e = e.press_border(cv(c, dark))
        }
        if let Some(k) = p.scale {
            e = e.press_scale(k)
        }
        if let Some(c) = &p.color {
            e = e.press_color(cv(c, dark))
        }
        if let Some([x, y]) = p.off {
            e = e.press_offset(x, y)
        }
    }
    if let Some(f) = &s.focus {
        if let Some(c) = &f.fill {
            e = e.focus_fill(cv(c, dark))
        }
        if let Some(c) = &f.bc {
            e = e.focus_border(cv(c, dark))
        }
        if let Some(r) = &f.ring {
            e = e.focus_ring(r.0, r.1, cv(&r.2, dark))
        }
    }
    e
}

/// Text properties that do not inherit, and the inherited colour and alignment.
pub fn apply_text(mut e: El, s: &Style, inh: &Inherited, dark: bool) -> El {
    let c = inh.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::text(dark));
    e = e.color(color(c));
    if let Some(a) = inh.align {
        e = e.align(match a {
            TextAlign::Center => rune::Align::Center,
            TextAlign::End => rune::Align::End,
            TextAlign::Start => rune::Align::Start,
        });
    }
    if s.truncate == Some(true) {
        e = e.truncate()
    }
    if s.wrap_text == Some(true) {
        e = e.wrap()
    }
    if let Some(n) = s.lines {
        e = e.wrap().max_lines(n)
    }
    if s.select == Some(true) {
        e = e.selectable(true)
    }
    e
}
