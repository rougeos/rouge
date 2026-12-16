//! Defaults that apply when an app sets nothing. These are our look, not a renderer's; the
//! design tokens (specs/13-app-framework.md, section 8) will replace them.

use crate::motion::Curve;
use crate::style::Color;

/// The window's background behind the app's content.
pub fn window_background(dark: bool) -> Color {
    if dark { Color::rgb(0x16171b) } else { Color::rgb(0xf4f5f8) }
}

/// Text colour when no ancestor sets one.
pub fn text(dark: bool) -> Color {
    if dark { Color::rgb(0xf2f3f5) } else { Color::rgb(0x1c1d22) }
}

/// Border colour when a border width is set without a colour.
pub fn border(dark: bool) -> Color {
    if dark { Color::rgb(0x3a3b42) } else { Color::rgb(0xe5e7eb) }
}

/// A text input's placeholder: the input's text colour (or white or black), with its alpha set
/// to this.
pub const PLACEHOLDER_ALPHA: f32 = 0.45;

pub fn placeholder_base(dark: bool) -> Color {
    if dark { Color::WHITE } else { Color::BLACK }
}

/// The spring used by the `layout` prop when no other motion is set: duration, bounce.
pub const LAYOUT_SPRING: (f32, f32) = (0.45, 0.2);
/// The spring a dragged element returns to rest with, when its `drag` prop names none.
pub const DRAG_RETURN_SPRING: (f32, f32) = (0.5, 0.35);
/// The smoothing spring on bound values (`bind`).
pub const BIND_SMOOTHING: (f32, f32) = (0.35, 0.0);
/// Shortest spring a `motion` style may ask for, in seconds.
pub const MIN_MOTION_DURATION: f32 = 0.05;
/// How an element with an `enter` style and no motion of its own appears: the design's dialog
/// entrance, 150 ms ease-out (kit/design/tokens.md, "Motion").
pub const ENTER_CURVE: Curve = Curve::Ease { duration: 0.15, bezier: [0.0, 0.0, 0.2, 1.0] };
/// How an element with an `exit` style and no motion of its own leaves: 120 ms ease-in.
pub const EXIT_CURVE: Curve = Curve::Ease { duration: 0.12, bezier: [0.4, 0.0, 1.0, 1.0] };
/// The curve a shared-element morph (`matched`) flies on when the element has no motion of its
/// own: duration, bounce.
pub const MATCHED_SPRING: (f32, f32) = (0.4, 0.0);
/// Default row height of a virtual list with no estimate, in points.
pub const VLIST_DEFAULT_ESTIMATE: f32 = 28.0;
