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

use kit_core::motion::{Curve, Plan};
use kit_core::theme;
use rune::{Anim, Easing, El, Spring, Transition};

use crate::paint;

fn anim(c: Curve) -> Anim {
    match c {
        Curve::Spring { duration, bounce } => Spring::new(duration, bounce).into(),
        Curve::Ease { duration, bezier: [x1, y1, x2, y2] } => rune::Curve::tween(duration, Easing::cubic(x1, y1, x2, y2)).into(),
    }
}

/// The spring an element's own changes move on. Rune takes a spring here; a tween stands in as
/// the spring of the same duration with no bounce.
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
    // An element that follows another's curve (kit_core::motion::flow) moves its frame on it,
    // and only its frame: `frame_motion` is not inherited and leaves paint on `Spring::NONE`.
    if plan.change.is_none()
        && let Some(c) = plan.layout
    {
        e = e.frame_motion(anim(c));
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
        let effect = |t| paint::transition(t).unwrap_or_else(Transition::identity);
        let insertion = enter.map(|p| effect(p.effect)).unwrap_or_else(Transition::identity);
        let removal = exit.map(|p| effect(p.effect)).unwrap_or_else(Transition::identity);
        e = e.transition(Transition::asymmetric(insertion, removal)).transition_motion(
            enter.map(|p| anim(p.curve)).unwrap_or(Anim::INSTANT),
            exit.map(|p| anim(p.curve)).unwrap_or(Anim::INSTANT),
        );
    }
    e
}
