//! What moves when a batch changes the tree, and on which curve (docs/protocol.md, "Motion").
//!
//! The rule is the one a web developer expects from CSS transitions:
//!
//! - A batch marked `animate` moves; any other batch (an app's first render, a hot reload, rows
//!   a virtual list asks for while scrolling) lands at once. Motion an earlier batch started
//!   keeps running either way, and a new target retargets it from where it is.
//! - Within an animated batch, an element moves only if it asks to: a `spring` prop, a motion
//!   style (`transition`, `duration-*`, `ease-*`, `spring-*` classes), or the `layout` prop.
//!   Everything else lands at once: its size, place, colours, opacity and transforms. A motion
//!   style is a spring, or, for a curve that leaves 0..1 (an overshoot), that curve exactly.
//! - An element enters with its `enter` style and leaves with its `exit` style, on its own motion
//!   curve if it has one, otherwise on the default enter and exit curves ([`crate::theme`]). A
//!   `presence` style (a curve no spring draws, such as ease-in) times the entrance and exit
//!   alone. An element without an `enter` appears whole; one without an `exit` is gone at once.
//!   With an `enter_delay` the entrance starts that long after the element is added.
//!
//! The backend turns a [`Plan`] into its renderer's settings.

use crate::props::Props;
use crate::style::{BlurFade, Style, Transition};
use crate::theme;

/// A timing curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    /// A spring: its duration in seconds and its bounce (0 settles without overshoot). A new
    /// target keeps the current velocity.
    Spring { duration: f32, bounce: f32 },
    /// A fixed-duration tween on a CSS `cubic-bezier(x1, y1, x2, y2)`, played exactly, overshoot
    /// included. As an element's own curve (a motion style whose curve leaves 0..1), it moves
    /// place, size, translation, scale, rotation and opacity; colours and the rest of the paint
    /// move over the same duration without overshoot. Interrupted, it turns from where it is, as
    /// a CSS transition does: a reversal takes the share of the duration it had travelled.
    Ease { duration: f32, bezier: [f32; 4] },
}

impl Curve {
    pub fn spring((duration, bounce): (f32, f32)) -> Curve {
        Curve::Spring { duration, bounce }
    }

    pub fn duration(&self) -> f32 {
        match *self {
            Curve::Spring { duration, .. } | Curve::Ease { duration, .. } => duration,
        }
    }
}

/// An entrance or an exit: what changes, on which curve, and how much it blurs as it fades.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Presence {
    pub effect: Transition,
    pub curve: Curve,
    /// The blur that goes with its fade (`blur_fade`; for `blur`, by size unless the style says
    /// otherwise); `None` fades alone.
    pub blur: Option<BlurFade>,
    /// How that blur trails the fade (`blur_trail`, else [`theme::BLUR_TRAIL`]): 1 is in step.
    pub blur_trail: f32,
}

/// How one element moves in an animated batch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plan {
    /// The curve its own changes of size, place and paint move on; `None` lands them at once.
    pub change: Option<Curve>,
    /// The curve its size and place move on: its own, or else the one it follows ([`flow`]).
    /// Its paint still lands at once when it has no curve of its own.
    pub layout: Option<Curve>,
    /// Its motion is travel: with Reduce Motion the backend fades it in at a new place, as the
    /// renderer only lands it there.
    pub travels: bool,
    /// How it appears when it is added; `None` shows it whole at once.
    pub enter: Option<Presence>,
    /// How long after it is added that entrance starts, in seconds, on the renderer's clock: 0
    /// starts it at once, and without an entrance it is always 0.
    pub enter_delay: f32,
    /// How it leaves when it is removed; `None` removes it at once.
    pub exit: Option<Presence>,
    /// How long after it is removed that exit starts, in seconds: 0 starts it at once, and
    /// without an exit it is always 0.
    pub exit_delay: f32,
    /// How the children a batch removes from it leave (`child_exit`), in place of their own exit,
    /// and on its curve rather than theirs: a child that came in on a roll and has no exit of its
    /// own would otherwise leave at once.
    pub child_exit: Option<Presence>,
}

impl Plan {
    /// The plan with the element's font size known (inherited, in points): a blur fade by the
    /// text's size becomes its radius.
    pub fn with_text_size(mut self, size: f32) -> Self {
        for p in [&mut self.enter, &mut self.exit, &mut self.child_exit].into_iter().flatten() {
            p.blur = p.blur.map(|b| b.for_text(size));
        }
        self
    }
}

/// The plan for an element with these props and resolved style. `flow` is the curve it
/// follows when it has none of its own (from [`flow`]).
pub fn plan(props: &Props, style: &Style, flow: Option<Curve>) -> Plan {
    let change = own_curve(props, style);
    let known = |t: Option<Transition>| t.filter(|t| *t != Transition::Unknown);
    // A curve given for the entrance and exit alone (an ease-in, which no spring draws) wins.
    let own = style
        .presence
        .map(|t| Curve::Ease { duration: t.duration.max(theme::MIN_MOTION_DURATION), bezier: t.bezier })
        .or(change);
    let presence = |t: Option<Transition>, curve: Curve| {
        known(t).map(|effect| {
            let blur = match (style.blur_fade, effect) {
                (Some(b), _) => Some(b),
                (None, Transition::Blur) => Some(BlurFade::BySize),
                (None, _) => None,
            };
            Presence { effect, curve, blur: blur.filter(|b| b.blurs()), blur_trail: style.blur_trail.unwrap_or(theme::BLUR_TRAIL) }
        })
    };
    let enter = presence(style.enter, own.unwrap_or(theme::ENTER_CURVE));
    let enter_delay = style.enter_delay.filter(|d| enter.is_some() && d.is_finite() && *d > 0.0).unwrap_or(0.0);
    let exit = presence(style.exit, own.unwrap_or(theme::EXIT_CURVE));
    let exit_delay = style.exit_delay.filter(|d| exit.is_some() && d.is_finite() && *d > 0.0).unwrap_or(0.0);
    let child_exit = presence(style.child_exit, own.unwrap_or(theme::EXIT_CURVE));
    // A `spring` prop wins over the class, and its purpose with it.
    let travels = props.spring.is_none() && style.motion.is_some_and(|m| m.travel && m.duration > 0.0);
    Plan { change, layout: change.or(flow), travels, enter, enter_delay, exit, exit_delay, child_exit }
}

/// The curve an element's children follow for their size and place when they have none of
/// their own: the element's own layout curve, or else the first curve one of the children asks
/// for.
///
/// A renderer that animates each element's frame on its own (rather than laying the window out
/// again every frame, as a browser does) needs this to keep a layout whole while it moves: when
/// a box grows, what is inside it grows with it, and when one child changes size, the siblings
/// it pushes move with it instead of jumping to where they end up.
pub fn flow(parent: &Plan, children: impl IntoIterator<Item = Option<Curve>>) -> Option<Curve> {
    parent.layout.or_else(|| children.into_iter().flatten().next())
}

/// The curve an element asks for itself, if any: the `spring` prop, a motion style, or the
/// `layout` prop's default spring. A motion style of duration zero (`transition-none`) asks for
/// none: its changes land at once.
pub fn own_curve(props: &Props, style: &Style) -> Option<Curve> {
    if let Some([d, b]) = props.spring {
        Some(Curve::spring((d.max(theme::MIN_MOTION_DURATION), b)))
    } else if let Some(m) = &style.motion {
        let duration = m.duration.max(theme::MIN_MOTION_DURATION);
        (m.duration > 0.0).then(|| match m.bezier {
            Some(bezier) => Curve::Ease { duration, bezier },
            None => Curve::spring((duration, m.bounce)),
        })
    } else if props.layout {
        Some(Curve::spring(theme::LAYOUT_SPRING))
    } else {
        None
    }
}
