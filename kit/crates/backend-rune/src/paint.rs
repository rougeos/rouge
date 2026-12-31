//! Our style properties as Rune builder calls.

use std::sync::atomic::{AtomicBool, Ordering};

use kit_core::style::{
    AlignItems, AlignSelf, BlurFade, BorderStyle, ColorValue, CornerCurve, Edge, Inherited, Insets, Justify, Length, LoopKind, Style, TextAlign, TextStyle, Truncate, WrapStyle,
    Transition,
};
use kit_core::motion::Presence;
use kit_core::theme;
use rune::{Anim, Beat, Easing, El, LoopSpec, Sequence, Spring};

/// Whether the view being built reduces motion: [`apply`] is not handed the context that says so.
static REDUCED: AtomicBool = AtomicBool::new(false);

/// Told by the view before it builds.
pub fn set_reduced_motion(on: bool) {
    REDUCED.store(on, Ordering::Relaxed);
}

pub fn is_motion_reduced() -> bool {
    REDUCED.load(Ordering::Relaxed)
}

/// `loop-blink` (a chosen menu row, T1592): unseen, and at 50 ms seen, in one step; it holds there.
const BLINK: &[Beat] = &[
    Beat::new(0.0).opacity(0.0),
    Beat::new(0.0499).opacity(0.0),
    Beat::new(0.05).opacity(1.0).easing(Easing::LINEAR),
    Beat::new(0.1).opacity(1.0),
];

/// A turn every `period` seconds; with reduced motion, a fade to a third and back every two
/// seconds, which the renderer is told to keep playing.
pub fn turn(period: f64) -> LoopSpec {
    if is_motion_reduced() {
        LoopSpec::opacity(2.0, 0.0, 0.35, 1.0).essential(true)
    } else {
        LoopSpec::rotation(period)
    }
}

pub fn color(c: kit_core::style::Color) -> rune::Color {
    rune::Color::srgba_u8(c.r, c.g, c.b, c.a)
}

pub fn cv(c: &ColorValue, dark: bool) -> rune::Color {
    color(c.resolve(dark))
}

/// The core's caret as the renderer's caret style, for a field whose text is `t`: width, round
/// ends, how tall it is (a share of the line box, which the renderer centres it on: the whole
/// box by the tokens),
/// and the blink as a cycle with stepped fades (the renderer still keeps it solid when the system
/// asks for no blinking or for reduced motion).
pub fn caret_style(c: &theme::Caret, t: &TextStyle) -> rune::CaretStyle {
    let secs = std::time::Duration::from_secs_f32;
    let b = c.blink;
    let line = t.line_height.unwrap_or(t.size * kit_core::style::NORMAL_LEADING).max(1.0);
    // The selection's highlight is the renderer's: each line's box (kit/docs/caret.md,
    // "Selection"). Its `selection_follows`, a highlight as tall as a caret shorter than the
    // line (T181), was dropped: the caret is the line box (T207, T042). Over several lines
    // it is one shape, as AppKit draws it: every line the selection runs past the end of goes
    // to the text's edge (T207). Its corners are square ([`text_look`]).
    rune::CaretStyle::new()
        .selection_one_shape()
        .width(c.width)
        .radius(c.radius)
        .extent(c.extent.height(t.size, line) / line)
        .cycle(rune::CaretCycle::new(secs(b.on), secs(b.fade_out), secs(b.off), secs(b.fade_in), b.steps))
}

/// The corners of every selection highlight the renderer draws, in a field and in selectable
/// text: square (`theme::SELECTION_RADIUS`, T207). And emoji larger than small text, as the Mac draws
/// them (T131). The renderer holds both for the whole process, so they are set before the first
/// frame, by each way a runtime is made.
pub fn text_look() {
    rune::SelectionStyle::set_corner_radius(kit_core::theme::SELECTION_RADIUS);
    rune::text::set_emoji_by_text_size(true);
}

pub fn spring((d, b): (f32, f32)) -> Spring {
    Spring::new(d, b)
}

pub fn text_style(t: &TextStyle) -> rune::TextStyle {
    let mut s = rune::TextStyle::new(t.size, t.weight);
    if t.mono {
        s = s.mono();
        if let Some(face) = t.face {
            s.family = rune::Family::intern(face);
        }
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
        // Auto is an element's own default; window lengths were turned into points by the core.
        Length::Auto | Length::Window { .. } | Length::Unknown => e,
    }
}

fn height(e: El, l: Length) -> El {
    match l {
        Length::Points(v) => e.h(v),
        Length::Full => e.h_full(),
        Length::Fit => e.h_fit(),
        Length::Fraction(f) => e.h_frac(f),
        Length::Auto | Length::Window { .. } | Length::Unknown => e,
    }
}

/// Minimum and maximum sizes: points or fractions of the parent (the core has turned
/// window-relative lengths into points; the compiler rejects the others). Auto is no limit.
fn bound(e: El, l: Length, pts: fn(El, f32) -> El, frac: fn(El, f32) -> El) -> El {
    match l {
        Length::Points(v) => pts(e, v),
        Length::Fraction(f) => frac(e, f),
        Length::Full => frac(e, 1.0),
        Length::Auto | Length::Fit | Length::Window { .. } | Length::Unknown => e,
    }
}

/// Out of flow at the given edges: Rune's `absolute` for the common left-top case, its pins
/// otherwise (points first, then the fractional edges).
fn place(e: El, a: &Insets) -> El {
    if a.in_flow {
        return e;
    }
    if let Some([l, t]) = a.left_top() {
        return e.absolute(l, t);
    }
    let pt = |x: Option<Edge>| match x {
        Some(Edge::Points(v)) => Some(v),
        _ => None,
    };
    let mut e = e.pin(pt(a.left), pt(a.top), pt(a.right), pt(a.bottom));
    if let Some(Edge::Fraction(f)) = a.left {
        e = e.left_frac(f)
    }
    if let Some(Edge::Fraction(f)) = a.top {
        e = e.top_frac(f)
    }
    if let Some(Edge::Fraction(f)) = a.right {
        e = e.right_frac(f)
    }
    if let Some(Edge::Fraction(f)) = a.bottom {
        e = e.bottom_frac(f)
    }
    e
}

/// Where a roll's leaving element fades, as a presence window (1 whole, 0 gone): whole until it
/// has travelled 30% of its height, then fading out over the rest of its way. The renderer's own
/// roll starts fading it at once and has it gone by 70% of its way, and hides the entering one
/// until 45% of its way in; on a spring that covers most of the way early, the leaving digit was
/// gone about 80 ms into a 250 ms roll and read as not moving at all (the owner,
/// 2026-12-21: "it should also animate the exiting number"). The two never overlap whatever the
/// windows: each is offset by its own height, so they are a line apart.
///
/// Then earlier (the owner, 2026-12-21: "The fade needs to be still a little earlier."): the
/// leaving digit fades from the start of its way and is gone at 75% of it.
const ROLL_OUT_WINDOW: (f32, f32) = (0.25, 1.0);
/// Where the entering element shows: from 30% of its way in, whole at its place.
const ROLL_IN_WINDOW: (f32, f32) = (0.3, 1.0);

fn roll(edge: rune::Edge) -> rune::Transition {
    let mut t = rune::Transition::roll(edge);
    t.removal.opacity_window = ROLL_OUT_WINDOW;
    t.insertion.opacity_window = ROLL_IN_WINDOW;
    t
}

/// An entrance or an exit as the renderer draws it, with the blur that goes with its fade
/// (`blur_fade`): full when it is invisible, none when it is whole, on the opacity's curve and
/// window. By size, the renderer reads the element's size each frame (`Effect::sized_blur`).
pub(crate) fn transition(p: Presence) -> Option<rune::Transition> {
    let mut t = effect(p.effect)?;
    if let Some(b) = p.blur {
        for e in [&mut t.insertion, &mut t.removal] {
            match b {
                BlurFade::BySize => {
                    e.blur = 0.0;
                    e.sized_blur = 1.0;
                }
                // By the text's size is made points by the plan (Plan::with_text_size).
                BlurFade::Points(_) | BlurFade::ByText => e.blur = b.radius(0.0, 0.0),
            }
            e.blur_trail = p.blur_trail;
        }
    }
    Some(t)
}

/// From or to this size in percent. Under 90 the renderer has to be told that it is meant.
fn scale_by(percent: u16) -> rune::Transition {
    let t = rune::Transition::scale(f32::from(percent) / 100.0);
    if percent < 90 { t.allow_small_scale() } else { t }
}

fn effect(t: Transition) -> Option<rune::Transition> {
    Some(match t {
        Transition::Fade => rune::Transition::opacity(),
        // From 96%: the standard's Appear (kit/docs/motion.md, D229).
        Transition::Scale => rune::Transition::scale(0.96),
        Transition::SlideUp => rune::Transition::offset(0.0, 16.0),
        Transition::SlideDown => rune::Transition::offset(0.0, -16.0),
        Transition::SlideLeft => rune::Transition::offset(24.0, 0.0),
        Transition::SlideRight => rune::Transition::offset(-24.0, 0.0),
        Transition::Push => rune::Transition::push(rune::Edge::Trailing),
        // A fade; its blur is the presence's (`transition`), by size unless the style says.
        Transition::Blur => rune::Transition::opacity(),
        // In from the bottom edge, out through the top; and the reverse.
        Transition::RollUp => roll(rune::Edge::Bottom),
        Transition::RollDown => roll(rune::Edge::Top),
        Transition::ScaleBy(n) => scale_by(n),
        // Leaving, it fades: the renderer fades every removal, and its blur follows that fade.
        Transition::Zoom(n) => {
            let mut t = scale_by(n);
            t.insertion.opacity = 1.0;
            t
        }
        Transition::Unknown => return None,
    })
}

/// Applies a resolved style (no conditional parts left except interaction states).
/// The shade that, drawn over `rest`, gives `pressed`, composited in sRGB-encoded values as the
/// renderer blends. Exact when the rest is translucent and the press more opaque (fill-4 to
/// fill-5: the same colour at a higher alpha); for two opaque colours, black (or white, for a
/// lighter press) at some alpha, within a level or two when the press is a darker shade of the
/// rest (the accent to accent-active). `None` when no shade gives it (another hue, or a more
/// transparent press): the press then replaces the fill.
pub fn press_shade(rest: kit_core::style::Color, pressed: kit_core::style::Color) -> Option<kit_core::style::Color> {
    let f = |v: u8| f32::from(v) / 255.0;
    let (r, p) = ([f(rest.r), f(rest.g), f(rest.b)], [f(pressed.r), f(pressed.g), f(pressed.b)]);
    let (ra, pa) = (f(rest.a), f(pressed.a));
    let lum = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let (alpha, shade) = if rest.a == 255 && pressed.a == 255 {
        // Opaque: black (or white) over the rest, p = k a + r (1 - a) on each channel, a by
        // least squares over the channels.
        let k = if lum(p) <= lum(r) { 0.0 } else { 1.0 };
        let (num, den) = (0..3).fold((0.0, 0.0), |(n, d), i| (n + (r[i] - p[i]) * (r[i] - k), d + (r[i] - k) * (r[i] - k)));
        if den <= 1e-6 {
            return None;
        }
        (num / den, [k; 3])
    } else if pa > ra {
        // Translucent: the alphas fix the shade's, pa = a + ra (1 - a), and the colours its
        // colour, p pa = c a + r ra (1 - a).
        let a = (pa - ra) / (1.0 - ra);
        (a, [0, 1, 2].map(|i| ((p[i] * pa - r[i] * ra * (1.0 - a)) / a).clamp(0.0, 1.0)))
    } else {
        return None;
    };
    if !(alpha > 0.0 && alpha <= 1.0) {
        return None;
    }
    // What the shade gives, against what was asked (premultiplied, sRGB-encoded).
    let out_a = alpha + ra * (1.0 - alpha);
    let off = (0..3).map(|i| (shade[i] * alpha + r[i] * ra * (1.0 - alpha) - p[i] * pa).abs()).fold((out_a - pa).abs(), f32::max);
    if off > 3.0 / 255.0 {
        return None;
    }
    let [sr, sg, sb] = shade.map(|v| (v * 255.0).round() as u8);
    Some(kit_core::style::Color { r: sr, g: sg, b: sb, a: (alpha * 255.0).round() as u8 })
}

pub fn apply(e: El, s: &Style, dark: bool) -> El {
    apply_border(e, s, dark, true)
}

/// [`apply`], with the border taking room in layout or not (`border_room`): a multi-line
/// field's box draws its border over its edge, so the field inside spans the box (view.rs,
/// `multiline_box`).
pub fn apply_border(mut e: El, s: &Style, dark: bool, border_room: bool) -> El {
    // Layout
    if let Some(w) = s.w {
        e = width(e, w)
    }
    if let Some(h) = s.h {
        e = height(e, h)
    }
    if let Some(v) = s.min_w {
        e = bound(e, v, El::min_w, El::min_w_frac)
    }
    if let Some(v) = s.max_w {
        e = bound(e, v, El::max_w, El::max_w_frac)
    }
    if let Some(v) = s.min_h {
        e = bound(e, v, El::min_h, El::min_h_frac)
    }
    if let Some(v) = s.max_h {
        e = bound(e, v, El::max_h, El::max_h_frac)
    }
    if let Some(v) = s.grow {
        e = e.grow(v)
    }
    // After `grow`, which starts from nothing.
    if s.basis_auto == Some(true) {
        e = e.flex_basis_auto()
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
    if let Some(a) = &s.abs {
        e = place(e, a)
    }
    if s.hidden == Some(true) {
        e = e.hidden(true)
    }
    // Paint
    // A material in a popup's surface, which has nothing under it to blur: the compositor blurs
    // behind it, or it is painted opaque (popups.rs).
    #[cfg(feature = "overlay-surfaces")]
    let popup = crate::popups::blur_behind();
    #[cfg(not(feature = "overlay-surfaces"))]
    let popup: Option<bool> = None;
    let is_solid = s.bblur.is_some() && popup == Some(false);
    if let Some(c) = &s.fill {
        e = e.fill(if is_solid { color(kit_core::theme::over_content(c.resolve(dark), dark)) } else { cv(c, dark) })
    }
    // An empty gradient is `bg-none`: no image.
    if let Some(g) = s.grad.as_ref().filter(|g| !g.stops.is_empty()) {
        let stops: Vec<(f32, rune::Color)> = g.stops.iter().map(|(p, c)| (*p, cv(c, dark))).collect();
        // The core gives the angle in degrees (CSS: 0 points up, 90 right); the renderer takes
        // radians. A corner (`to bottom right`) takes its angle from the box's proportions, as
        // CSS's does, which only the renderer knows when it paints (T151).
        e = match g.corner {
            Some([x, y]) => e.linear_gradient_to_corner(x, y, stops),
            None => e.linear_gradient(g.angle.to_radians(), stops),
        };
    }
    if let Some(c) = s.corners {
        e = e.corners(c)
    } else if let Some(r) = s.radius {
        e = e.radius(r)
    }
    if s.curve == Some(CornerCurve::Continuous) {
        e = e.continuous_corners();
        // A pill's longer, smoother end (corner-smoothing-*); a smoothing of 0 keeps today's end.
        if let Some(c) = s.corner_smoothing.filter(|c| c.run > 1.0) {
            e = e.pill_end(c.run, c.exponent)
        }
    }
    let border_color = || color(s.bc.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::border(dark)));
    let mut widest = 0.0f32;
    if let Some(w) = s.bws {
        widest = w.iter().copied().fold(0.0, f32::max);
        if widest > 0.0 {
            e = e.border_sides(w, border_color())
        }
    } else if let Some(w) = s.bw.filter(|w| *w > 0.0) {
        widest = w;
        e = e.border(w, border_color());
    }
    // A border takes room in layout, as a CSS border does (the core's styles mean what the
    // classes mean on the web): padding and content lie inside it. Rune's border alone draws
    // over the padding, which put a bordered field's text one border width too high.
    if widest > 0.0 && border_room {
        e = e.border_layout()
    }
    if s.bstyle == Some(BorderStyle::Dashed) && widest > 0.0 {
        e = e.border_dash(3.0 * widest, 3.0 * widest)
    }
    if let Some(o) = s.opacity {
        e = e.opacity(o)
    }
    // A layer that is transparent in this appearance (a shadow token's dark-only outline, seen in
    // light) draws nothing: it is not handed to the renderer, so it costs nothing either.
    for sh in s.shadow.iter().flatten().filter(|sh| sh.color.resolve(dark).a > 0) {
        e = e.box_shadow(rune::Shadow { x: sh.x, y: sh.y, blur: sh.blur, spread: sh.spread, color: cv(&sh.color, dark), inset: sh.inset })
    }
    if let Some(b) = s.blur {
        e = e.blur(b)
    }
    if let Some(b) = s.bblur.filter(|_| popup.is_none()) {
        e = match s.bsat {
            Some(k) if k != 1.0 => e.backdrop_blur(rune::BackdropBlur::new(b).saturate(k)),
            _ => e.backdrop_blur(b),
        }
    }
    if let Some(r) = s.rot {
        e = e.rotate(r.to_radians())
    }
    // A turn about the horizontal or vertical axis with perspective: the renderer draws the
    // subtree into a layer of its own and composites it as a perspective-projected quad
    // (`rotate_x`, `rotate_y`, `perspective`; CSS's signs). The origin is set whenever it is
    // given, so that a turn springing back to 0 keeps its pivot; it also moves `rot` and `scale`.
    if let Some(o) = s.transform_origin {
        e = e.origin(o.0[0], o.0[1])
    }
    if let Some(r) = s.rotate_x {
        e = e.rotate_x(r.to_radians())
    }
    if let Some(r) = s.rotate_y {
        e = e.rotate_y(r.to_radians())
    }
    if let Some(d) = s.perspective {
        e = e.perspective(d)
    }
    // A scale along one axis: the renderer composites the subtree through a layer with an affine
    // transform (`scale_xy`); it lands at once.
    if s.scale_x.is_some() || s.scale_y.is_some() {
        e = e.scale_xy(s.scale_x.unwrap_or(1.0), s.scale_y.unwrap_or(1.0))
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
        && s.bws.is_none()
    {
        e = e.border(r.0, cv(&r.2, dark))
    }
    // Motion: springs, transitions, enters and exits are in motion.rs (kit_core::motion).
    if let Some(l) = &s.loop_ {
        let spec = match l.kind {
            LoopKind::Spin => LoopSpec::rotation(l.period),
            LoopKind::Turn => turn(l.period),
            LoopKind::Pulse => LoopSpec::opacity(l.period, 0.0, 0.5, 1.0),
            // Counted from the frame that adds it, as no `Cycle` is.
            LoopKind::Blink => LoopSpec::sequence(Sequence::new(BLINK)).essential(true),
            LoopKind::Ping => LoopSpec::scale(l.period, 0.0, 1.0, 1.25),
            // Rune's slide travel is in fractions of the element's own size, as ours is.
            LoopKind::Bounce => LoopSpec::slide(l.period, [0.0, 0.0], [0.0, -0.25]),
            LoopKind::Slide => {
                let slide = LoopSpec::slide(l.period, [0.0, 0.0], l.to.unwrap_or([0.5, 0.0]));
                if l.linear { slide.easing(Easing::LINEAR) } else { slide }
            }
        };
        e = e.looping(spec);
    }
    if s.group == Some(true) {
        e = e.hover_group()
    }
    // No ring of its own, not even the renderer's default; a member's ring for it still shows.
    if s.ring_off == Some(true) {
        e = e.no_focus_ring()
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
        // At once, both ways. Rune's own default fades a hover out over 0.1 s.
        e = e.hover_motion(Anim::INSTANT, Anim::INSTANT);
    }
    if let Some(p) = &s.press {
        // A press lands and lifts in the frame it happens in (kit/design: nothing animates
        // unless the element asks). Rune's own default is a 0.1 s spring down and a longer one
        // up, and a pop on release for scale and offset.
        e = e.press_motion(Anim::INSTANT, Anim::INSTANT);
        if let Some(c) = &p.fill {
            // A fill that fades (a motion style, such as the switch's track) takes its press as a
            // shade over whatever it shows: the renderer moves the shade with the fill, so a press
            // during a fade darkens the colour on screen by the rung of that moment. A
            // replacement colour would show the pressed colour of the state the fade is heading
            // to, a jump across the whole fade (a switch clicked back mid-fade).
            let shade = s.motion.filter(|m| m.duration > 0.0).and(s.fill.as_ref()).and_then(|r| press_shade(r.resolve(dark), c.resolve(dark)));
            e = match shade {
                Some(o) => e.press(color(o)),
                None => e.press_fill(cv(c, dark)),
            }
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
        // `focus`: the ring shows however focus arrived.
        if let Some(r) = &f.ring {
            e = e.focus_ring(r.0, r.1, cv(&r.2, dark)).focus_ring_always()
        }
    }
    // `focus_visible`: Rune's focus ring shows for keyboard focus only, which is the meaning.
    if let Some(f) = &s.focus_visible
        && let Some(r) = &f.ring
    {
        e = e.focus_ring(r.0, r.1, cv(&r.2, dark))
    }
    e
}

/// The length of `truncate: "fade"`'s fade in ems of the text's size, as the renderer takes it:
/// `truncate_fade` points, or 1.5 ems.
fn fade_em(s: &Style, inh: &Inherited) -> f32 {
    match s.truncate_fade {
        Some(pt) => pt.max(0.0) / inh.text_style().size.max(1.0),
        None => 1.5,
    }
}

/// The letters a clamp with the middle cut keeps at the text's end: a revision and an extension
/// ("rev 2.pdf"). Where they do not fit a line, the text is cut at its end.
const CLAMP_TAIL: usize = 10;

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
    match s.truncate {
        // One line with an ellipsis; the clip to the box comes with `clip`, which `truncate` sets.
        Some(Truncate::Ellipsis) => e = e.truncate(),
        // One line, clipped across and faded at its end only when it is cut: the end of the
        // text's own direction, so a Hebrew or Arabic title fades at its left. The length is
        // given in points and the renderer takes it in ems of the text's size.
        Some(Truncate::Fade) => e = e.truncate_fade_width(fade_em(s, inh)),
        // One line, the ellipsis in its middle where it is cut, between whole graphemes; the
        // element keeps the whole text (its name, a copy). A box narrower than what is left
        // clips it, with no `clip` of ours.
        Some(Truncate::Middle) => e = e.truncate_middle(),
        Some(Truncate::Off) | None => {}
    }
    // OpenType features, in one call (a second would replace the first).
    let mut feats: Vec<([u8; 4], u16)> = Vec::new();
    if inh.liga == Some(false) {
        feats.extend([(*b"liga", 0), (*b"calt", 0)]);
    }
    if inh.tabular == Some(true) {
        feats.push((*b"tnum", 1));
    }
    if !feats.is_empty() {
        e = e.font_features(feats)
    }
    // A wrapping text breaks between words, and a word longer than its line between its
    // characters: with nowhere to break, a file's name ran on over the button beside it.
    if s.wrap_text == Some(true) {
        e = e.wrap_anywhere()
    }
    e = match s.wrap_style {
        Some(WrapStyle::Balance) => e.wrap_balanced(),
        Some(WrapStyle::Pretty) => e.wrap_pretty(),
        Some(WrapStyle::Auto) | None => e,
    };
    if let Some(n) = s.lines.filter(|n| *n > 0) {
        // A clamp with the fade: the last line it keeps fades out at its end when lines were
        // cut, in place of the ellipsis. With the middle cut, `CLAMP_TAIL` letters stay after the
        // ellipsis: an even split over two lines can cut into the revision.
        e = match s.truncate {
            Some(Truncate::Fade) => e.wrap_anywhere().max_lines_fade_width(n, fade_em(s, inh)),
            Some(Truncate::Middle) => e.wrap_anywhere().max_lines(n).elide_middle_with(rune::text::MiddleTruncate::tail(CLAMP_TAIL)),
            _ => e.wrap_anywhere().max_lines(n),
        }
    }
    if s.select == Some(true) {
        let highlight = s.sel.unwrap_or_else(theme::selection);
        e = e.selectable(true).selection_color(color(highlight.resolve(dark)))
    }
    e
}

#[cfg(test)]
mod tests {
    use super::{press_shade, set_reduced_motion, turn};
    use kit_core::style::Color;
    use rune::LoopSpec;

    const fn c(r: u8, g: u8, b: u8, a: u8) -> Color {
        Color { r, g, b, a }
    }

    /// The shade over the rest colour, as the renderer blends (sRGB-encoded, premultiplied).
    fn over(o: Color, r: Color) -> [f32; 4] {
        let f = |v: u8| f32::from(v) / 255.0;
        let (oa, ra) = (f(o.a), f(r.a));
        let a = oa + ra * (1.0 - oa);
        let ch = |x: u8, y: u8| (f(x) * oa + f(y) * ra * (1.0 - oa)) / a;
        [ch(o.r, r.r), ch(o.g, r.g), ch(o.b, r.b), a]
    }

    /// The shade gives the wanted colour, both drawn over white, within `levels` of 255.
    fn near(o: Color, rest: Color, want: Color, levels: f32) -> bool {
        let f = |v: u8| f32::from(v) / 255.0;
        let on_white = |c: [f32; 4]| [0, 1, 2].map(|i| (c[i] * c[3] + (1.0 - c[3])) * 255.0);
        let w = on_white([f(want.r), f(want.g), f(want.b), f(want.a)]);
        on_white(over(o, rest)).iter().zip(w).all(|(a, b)| (a - b).abs() <= levels)
    }

    // One test for both, as the flag it sets is the module's.
    #[test]
    fn a_turning_loop_fades_in_place_where_motion_is_reduced() {
        set_reduced_motion(true);
        let still = turn(0.96);
        set_reduced_motion(false);
        assert_eq!(turn(0.96), LoopSpec::rotation(0.96));
        assert_eq!(still, LoopSpec::opacity(2.0, 0.0, 0.35, 1.0).essential(true));
    }

    #[test]
    fn the_switch_tracks_press_shades_give_their_pressed_tokens() {
        // Light and dark: fill-4 to fill-5, the accent to accent-active (kit/design/theme.css).
        let pairs = [
            (c(0, 0, 0, 38), c(0, 0, 0, 56)),
            (c(255, 255, 255, 56), c(255, 255, 255, 77)),
            (c(0xf0, 0xb1, 0, 255), c(0x95, 0x6c, 0, 255)),
            (c(0xd0, 0x87, 0, 255), c(0x80, 0x51, 0, 255)),
        ];
        for (rest, pressed) in pairs {
            let o = press_shade(rest, pressed).expect("a shade");
            assert!(near(o, rest, pressed, 2.0), "{rest:?} -> {pressed:?}: {o:?} gives {:?}", over(o, rest));
        }
    }

    #[test]
    fn a_press_of_another_hue_or_more_transparent_has_no_shade() {
        assert_eq!(press_shade(c(0xf0, 0xb1, 0, 255), c(0, 0x80, 0xff, 255)), None);
        assert_eq!(press_shade(c(0, 0, 0, 56), c(0, 0, 0, 38)), None);
    }
}

/// `border-s`, `border-e` and the logical corners are written as left and right
/// (`kit-style-resolve`), so a right-to-left element must draw them on the other side.
#[cfg(test)]
mod direction_tests {
    use kit_core::style::Style;
    use rune::render::cpu_boot::CpuPainter;
    use rune::{App, AppSpec, Cx, Direction, El, Env, RendererKind, col};
    use serde_json::json;

    const SIDE: u32 = 40;

    struct Subject {
        direction: Direction,
        style: Style,
    }

    fn view(s: &Subject, _: &mut Cx<Subject>) -> El {
        col().w_full().h_full().dir(s.direction).child(super::apply(col(), &s.style, false))
    }

    /// The style's pixels, RGBA, in a box of `SIDE` points at scale 1.
    fn pixels(style: serde_json::Value, direction: Direction) -> Vec<u8> {
        rune::credentials::scoped_headless(|| {
            let style: Style = serde_json::from_value(style).unwrap();
            let init = || Subject { direction: Direction::Ltr, style: Style::default() };
            let spec = AppSpec::<Subject>::new("direction", (SIDE as f32, SIDE as f32), init, view);
            let mut rt = App::new(spec).presence_opt_in(true).headless_runtime((SIDE as f32, SIDE as f32), Env::new(false, 1.0));
            rt.set_renderer_kind(RendererKind::Cpu);
            rt.set_transparent(true);
            rt.update(move |s, _| *s = Subject { direction, style });
            rt.frame(0.0);
            rt.frame(0.0);
            let mut out = vec![0; (SIDE * SIDE * 4) as usize];
            assert!(CpuPainter::new(1).paint_runtime(&mut rt, (SIDE, SIDE), &mut out).is_ok());
            out
        })
    }

    fn alpha(p: &[u8], x: u32, y: u32) -> u8 {
        p[((y * SIDE + x) * 4 + 3) as usize]
    }

    #[test]
    fn an_end_border_is_on_the_right_and_on_the_left_right_to_left() {
        // What `border-e-4` resolves to: the widths are top, right, bottom, left.
        let style = json!({"w": 40, "h": 40, "bws": [0, 4, 0, 0], "bc": "#000000"});
        let ltr = pixels(style.clone(), Direction::Ltr);
        assert_eq!((alpha(&ltr, 1, 20), alpha(&ltr, 38, 20)), (0, 255));
        let rtl = pixels(style, Direction::Rtl);
        assert_eq!((alpha(&rtl, 1, 20), alpha(&rtl, 38, 20)), (255, 0));
    }

    #[test]
    fn a_start_corner_is_rounded_on_the_left_and_on_the_right_right_to_left() {
        // What `rounded-ss-[16px]` resolves to: top left, top right, bottom right, bottom left.
        let style = json!({"w": 40, "h": 40, "corners": [16, 0, 0, 0], "fill": "#000000"});
        let ltr = pixels(style.clone(), Direction::Ltr);
        assert_eq!((alpha(&ltr, 1, 1), alpha(&ltr, 38, 1)), (0, 255));
        let rtl = pixels(style, Direction::Rtl);
        assert_eq!((alpha(&rtl, 1, 1), alpha(&rtl, 38, 1)), (255, 0));
    }
}

/// Where one line stands (`kit/patches/rune/one-line-starts-by-the-interface.patch`, T1363): with no
/// direction around it, a right-to-left line that fits begins at the left. What an element around
/// it says, and what lays out its own way, stays. The components' pictures hold the rest
/// (`test/text_edge.py`); `El::dir`, by-paragraph text and byte order are said from Rust only.
#[cfg(test)]
mod text_edge_tests {
    use rune::render::cpu_boot::CpuPainter;
    use rune::{Align, App, AppSpec, Cx, Direction, El, Env, RendererKind, TextStyle, col, text};

    const W: u32 = 200;
    const H: u32 = 60;
    const NAME: &str = "\u{5d3}\u{5d5}\u{5d7}";

    fn view(s: &fn(El) -> El, _: &mut Cx<fn(El) -> El>) -> El {
        s(col().w_full().h_full())
    }

    fn line(content: &str) -> El {
        text(content.to_string()).font(TextStyle::new(14.0, 400.0))
    }

    /// The room left and right of the ink `subject` draws in a box `W` points wide, at scale 1.
    fn room(subject: fn(El) -> El) -> (u32, u32) {
        rune::credentials::scoped_headless(|| {
            let spec = AppSpec::<fn(El) -> El>::new("edge", (W as f32, H as f32), || |e| e, view);
            let mut rt = App::new(spec).presence_opt_in(true).headless_runtime((W as f32, H as f32), Env::new(false, 1.0));
            rt.set_renderer_kind(RendererKind::Cpu);
            rt.set_transparent(true);
            rt.update(move |s, _| *s = subject);
            rt.frame(0.0);
            rt.frame(0.0);
            let mut out = vec![0; (W * H * 4) as usize];
            assert!(CpuPainter::new(1).paint_runtime(&mut rt, (W, H), &mut out).is_ok());
            let inked: Vec<u32> = (0..W).filter(|x| (0..H).any(|y| out[((y * W + x) * 4 + 3) as usize] > 64)).collect();
            (inked[0], W - 1 - inked[inked.len() - 1])
        })
    }

    #[track_caller]
    fn assert_left(name: &str, subject: fn(El) -> El) {
        let (left, right) = room(subject);
        assert!(left < 8 && right > 100, "{name}: {left} left, {right} right");
    }

    #[track_caller]
    fn assert_right(name: &str, subject: fn(El) -> El) {
        let (left, right) = room(subject);
        assert!(right < 8 && left > 100, "{name}: {left} left, {right} right");
    }

    #[test]
    fn a_line_with_no_direction_around_it_stands_by_the_interface() {
        assert_left("Latin", |e| e.child(line("abc")));
        assert_left("right to left", |e| e.child(line(NAME)));
        assert_right("set to the end", |e| e.child(line(NAME).align(Align::End)));
    }

    #[test]
    fn what_has_a_direction_or_lays_out_its_own_way_stands_where_it_did() {
        assert_right("in a right-to-left element", |e| e.child(col().dir(Direction::Rtl).child(line(NAME))));
        assert_right("Latin in a right-to-left element", |e| e.child(col().dir(Direction::Rtl).child(line("abc"))));
        assert_left("in a left-to-right element", |e| e.child(col().dir(Direction::Ltr).child(line(NAME))));
        assert_right("by paragraph", |e| e.child(line(NAME).dir_by_paragraph()));
        assert_left("byte order", |e| e.child(line(NAME).text_byte_order(true)));
        assert_right("wrapped", |e| e.child(line(NAME).wrap()));
    }

    #[test]
    fn a_one_line_field_stands_by_its_own_text() {
        fn field(content: &str) -> El {
            rune::text_input(&rune::TextEdit::new(content), TextStyle::new(14.0, 400.0)).single_line()
        }
        assert_right("right to left", |e| e.child(field(NAME)));
        assert_left("Latin", |e| e.child(field("abc")));
    }
}

/// A box that wraps, in a row that wraps (T1677): with `flex-auto` it takes a line of its own when
/// its content does not fit beside what is there.
#[cfg(test)]
mod basis_auto_tests {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    use kit_core::style::Style;
    use rune::{App, AppSpec, Cx, Direction, El, Env, RendererKind, col, row, text};
    use serde_json::{Value, json};

    #[derive(Clone)]
    struct Subject {
        direction: Direction,
        group: Value,
        children: Vec<El2>,
    }

    /// A child of the box: a view of a width, or a text.
    #[derive(Clone, Copy)]
    enum El2 {
        View(f32),
        Text(&'static str),
    }

    fn styled(e: El, v: Value) -> El {
        super::apply(e, &serde_json::from_value::<Style>(v).unwrap(), false)
    }

    fn view(s: &Subject, _: &mut Cx<Subject>) -> El {
        let mut group = styled(row(), s.group.clone()).test_id("group");
        for (child, id) in s.children.iter().zip(["second", "third"]) {
            group = group.child(match *child {
                El2::View(w) => styled(row(), json!({"w": w, "h": 24})).test_id(id),
                El2::Text(t) => row().child(text(t.to_string())).test_id(id),
            });
        }
        let outer = styled(row(), json!({"wrap": true, "gap": 8, "w": 350}))
            .test_id("outer")
            .child(styled(row(), json!({"w": 208, "h": 24})).test_id("first"))
            .child(group);
        col().w_full().h_full().dir(s.direction).child(outer)
    }

    /// Where each element stands: x from the outer row's left edge, y from its top, width.
    fn places(direction: Direction, group: Value, children: &[El2]) -> HashMap<String, [f32; 3]> {
        let subject = Subject { direction, group, children: children.to_vec() };
        rune::credentials::scoped_headless(|| {
            let init = || Subject { direction: Direction::Ltr, group: json!({}), children: Vec::new() };
            let spec = AppSpec::<Subject>::new("basis", (600.0, 400.0), init, view);
            let mut rt = App::new(spec).presence_opt_in(true).headless_runtime((600.0, 400.0), Env::new(false, 1.0));
            rt.set_renderer_kind(RendererKind::Cpu);
            rt.update(move |s, _| *s = subject);
            rt.frame(0.0);
            rt.frame(0.1);
            let found = Rc::new(RefCell::new(HashMap::new()));
            let into = found.clone();
            rt.update(move |_, tx| {
                tx.read_elements(move |_: &mut Subject, elements, _| {
                    for e in elements {
                        if let Some(id) = &e.test_id {
                            into.borrow_mut().insert(id.clone(), e.rect);
                        }
                    }
                });
            });
            rt.frame(0.2);
            rt.frame(0.3);
            let at = found.borrow();
            let [x, y, ..] = at["outer"];
            at.iter().map(|(id, r)| (id.clone(), [r[0] - x, r[1] - y, r[2]])).collect()
        })
    }

    fn group(is_auto: bool) -> Value {
        json!({"dir": "row", "wrap": true, "gap": 8, "grow": 1, "shrink": 1, "basisAuto": is_auto})
    }

    const PAIR: [El2; 2] = [El2::View(93.0), El2::View(110.0)];

    #[test]
    fn it_takes_a_line_of_its_own() {
        let at = places(Direction::Ltr, group(true), &PAIR);
        assert_eq!(at["group"], [0.0, 32.0, 350.0], "{at:?}");
        assert_eq!((at["second"][1], at["third"][1], at["third"][0]), (32.0, 32.0, 101.0), "{at:?}");
        // `grow` alone: beside the first, as wide as what is left, its children one above the other.
        let at = places(Direction::Ltr, group(false), &PAIR);
        assert_eq!(at["group"], [216.0, 0.0, 134.0], "{at:?}");
        assert_eq!(at["third"][1], 32.0, "{at:?}");
    }

    #[test]
    fn it_stays_beside_when_it_fits() {
        let at = places(Direction::Ltr, group(true), &[El2::View(40.0), El2::View(40.0)]);
        assert_eq!(at["group"], [216.0, 0.0, 134.0], "{at:?}");
    }

    #[test]
    fn it_wraps_inside_when_it_does_not_fit_alone() {
        let at = places(Direction::Ltr, group(true), &[El2::View(200.0), El2::View(210.0)]);
        assert_eq!(at["group"], [0.0, 32.0, 350.0], "{at:?}");
        assert_eq!((at["second"][1], at["third"][1]), (32.0, 64.0), "{at:?}");
    }

    #[test]
    fn texts_count_at_their_width() {
        let at = places(Direction::Ltr, group(true), &[El2::Text("Cancel this for now"), El2::Text("Open just this once")]);
        assert!(at["second"][2] + at["third"][2] > 134.0, "no font, nothing judged: {at:?}");
        assert_eq!(at["group"], [0.0, 32.0, 350.0], "{at:?}");
        assert_eq!((at["second"][1], at["third"][1]), (32.0, 32.0), "{at:?}");
    }

    #[test]
    fn right_to_left_it_is_mirrored() {
        let at = places(Direction::Rtl, group(true), &PAIR);
        assert_eq!(at["first"], [142.0, 0.0, 208.0], "{at:?}");
        assert_eq!((at["second"], at["third"]), ([257.0, 32.0, 93.0], [139.0, 32.0, 110.0]), "{at:?}");
    }
}
