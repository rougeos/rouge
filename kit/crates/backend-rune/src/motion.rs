//! The core's motion plan (kit_core::motion) as Rune element settings.
//!
//! Rune's own defaults are the opposite of ours: in a commit it animates, every element moves
//! its layout and paint on a 0.3 s spring and fades in and out, unless told otherwise. The app
//! turns presence opt-in (lib.rs: an element with no transition appears and leaves at once), and
//! the window's root lands its changes at once (`Spring::NONE`, inherited by every element that
//! sets no spring, the renderer's own included). Every element we build still says its own
//! spring, or `Spring::NONE`, because Rune passes a spring down the tree: a child of an element
//! with motion would move on it otherwise. A presence transition is set only where a style asks,
//! with its missing half instant. docs/backend.md, "Motion", gives the whole mapping and the
//! renderer behaviour it relies on.

use kit_core::motion::{Curve, Plan, Presence};
use kit_core::style::Transition as Effect;
use kit_core::theme;
use rune::{Anim, AnimExt, Easing, El, Spring, Transition};

use crate::paint;

fn anim(c: Curve) -> Anim {
    match c {
        Curve::Spring { duration, bounce } => Spring::new(duration, bounce).into(),
        Curve::Ease { duration, bezier: [x1, y1, x2, y2] } => rune::Curve::tween(duration, Easing::cubic(x1, y1, x2, y2)).into(),
    }
}

/// How near its end an entrance counts as ended, as a share of its way. The renderer runs it as one
/// progress from 0 to 1 and, as that may carry any distance, ends its spring only within 1/100,000:
/// one of 0.25 s went on asking for frames until 0.61 s, 16 of them with nothing new to see
/// (T1696). This is half a step of an 8-bit colour, and 0.08 of a point at the edge of a panel
/// 2,000 points wide that grows from 96%; the 0.25 s then end at 0.34.
const ENTRANCE_REST: f32 = 1.0 / 512.0;

/// The curve an element appears on. One that travels its own whole width or height goes on to the
/// renderer's own end: [`ENTRANCE_REST`] of that way could be seen. An exit needs none of this: the
/// renderer lets go of what leaves as soon as it is too faint to see.
fn entrance(p: Presence) -> Anim {
    match p.effect {
        Effect::Push | Effect::RollUp | Effect::RollDown => anim(p.curve),
        _ => anim(p.curve).rest_within(ENTRANCE_REST),
    }
}

/// An element's own changes on a tween, as CSS reverses a transition: from where it is, the way
/// back taking the share of the duration it had travelled (`Blend::Proportional`).
fn change_anim(c: Curve) -> Anim {
    match c {
        Curve::Ease { duration, bezier: [x1, y1, x2, y2] } => rune::Curve::tween_proportional(duration, Easing::cubic(x1, y1, x2, y2)),
        Curve::Spring { .. } => anim(c),
    }
}

/// The spring an element's own changes move on. Rune's element motion takes a spring, which also
/// moves colours and the rest of the paint; for a tween, the spring of the same duration with no
/// bounce does that, and [`apply`] puts the tween itself on what Rune can tween.
fn spring(c: Curve) -> Spring {
    match c {
        Curve::Spring { duration, bounce } => Spring::new(duration, bounce),
        Curve::Ease { duration, .. } => Spring::new(duration, 0.0),
    }
}

/// Applies an element's plan. `matched`: the element has a shared-element id.
pub fn apply(mut e: El, plan: &Plan, matched: bool) -> El {
    // Changes of layout, paint and transforms: on the element's curve, or at once. Rune
    // inherits this setting down the tree, so every element sets its own.
    e = e.motion(plan.change.map(spring).unwrap_or(Spring::NONE));
    // A tween of its own (a curve that leaves 0..1, such as the switch's overshoot) plays exactly
    // on everything Rune tweens per element: its frame (size and place), its translation, scale,
    // rotation and opacity. Its colours stay on the spring above: a colour must not overshoot.
    if let Some(c @ Curve::Ease { .. }) = plan.change {
        let a = change_anim(c);
        e = e.frame_motion(a).offset_motion(a).scale_motion(a).rotate_motion(a).opacity_motion(a);
    }
    // An element that follows another's curve (kit_core::motion::flow) moves its frame on it,
    // and only its frame: `frame_motion` is not inherited and leaves paint on `Spring::NONE`.
    if plan.change.is_none()
        && let Some(c) = plan.layout
    {
        e = e.frame_motion(change_anim(c));
    }
    // A shared-element morph flies on the element's motion; with none, on ours rather than at
    // once (Rune would take `Spring::NONE` as "do not fly").
    if matched && plan.change.is_none() {
        let (d, b) = theme::MATCHED_SPRING;
        e = e.matched_motion(Spring::new(d, b));
    }
    // Presence. None unless the element asks: the app runs with presence opt-in (lib.rs), so an
    // element that sets no transition appears and leaves at once.
    let (enter, exit) = (plan.enter, plan.exit);
    if enter.is_some() || exit.is_some() {
        let effect = |p| paint::transition(p).unwrap_or_else(Transition::identity);
        let insertion = enter.map(effect).unwrap_or_else(Transition::identity);
        let removal = exit.map(effect).unwrap_or_else(Transition::identity);
        e = presence_timing(e.transition(Transition::asymmetric(insertion, removal)), plan);
    }
    // How the children this batch removes leave, whatever their own exit (a counter's digits),
    // on this element's curve: the renderer otherwise keeps a removed child's own exit curve,
    // which is instant for a child that has an entrance and no exit.
    if let Some(p) = plan.child_exit
        && let Some(t) = paint::transition(p)
    {
        e = e.child_exit(t).child_exit_motion(anim(p.curve));
    }
    e
}

/// The curves an element appears and leaves on, and how long its entrance waits; nothing for an
/// element that does neither. Apart from the effect itself because a scroll bar's wrapper takes
/// the effect from the element it wraps, and these not: without them it plays on the renderer's
/// own curve, at once.
pub fn presence_timing(mut e: El, plan: &Plan) -> El {
    if plan.enter.is_none() && plan.exit.is_none() {
        return e;
    }
    e = e.transition_motion(
        plan.enter.map(entrance).unwrap_or(Anim::INSTANT),
        plan.exit.map(|p| anim(p.curve)).unwrap_or(Anim::INSTANT),
    );
    // Held on the renderer's clock, from the frame that adds the element: a timer of the app's
    // would add its own commit, and would wait for whatever else the app is doing.
    if plan.enter.is_some() && plan.enter_delay > 0.0 {
        e = e.enter_delay(plan.enter_delay);
    }
    // The same for what waits before it leaves (a chosen menu row's blink, T1592).
    if plan.exit.is_some() && plan.exit_delay > 0.0 {
        e = e.exit_delay(plan.exit_delay);
    }
    e
}
