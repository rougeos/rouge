//! The overlay scroll bar every scrolling element draws (a scroll area, a list, a template list,
//! either axis): the renderer's bar component set to our theme's tokens
//! ([`kit_core::theme::scroll_bar`], kit/docs/scrolling.md). It shows at once on a scroll and
//! never from the pointer alone; the pointer over a shown bar holds it, widens the thumb and lays
//! the track under it; it then holds and fades out as AppKit's overlay scroller does.

use std::time::Duration;

use rune::{Anim, Curve, Easing, El, Spring};
use rune_kit_core::{ScrollBar as _, ScrollBarStyle};

use crate::paint::color;

/// Whether node `n` is wrapped with the bar: every scrolling element, unless it says not to.
pub fn wraps(n: &kit_core::tree::Node) -> bool {
    use kit_core::protocol::Kind;
    matches!(n.kind, Kind::Scroll | Kind::VList | Kind::TList) && !n.props.no_scroll_bar
}

/// The key of the area the bar wraps a scrolling element keyed `key` in (the renderer names it
/// so); the element keeps its own key, so what names it by key still finds it.
pub fn area_key(key: &str) -> String {
    [key, "-scroll-area"].concat()
}

/// The bar's style for the appearance, from the tokens. `horizontal` for a bar along the bottom.
pub fn style(dark: bool, horizontal: bool) -> ScrollBarStyle {
    let t = kit_core::theme::scroll_bar();
    let thumb = color(t.thumb.resolve(dark));
    let s = ScrollBarStyle::neutral(dark)
        .overlay()
        .scroll_only_strip()
        .width(t.width)
        .hover_width(t.width_hover)
        .edge(t.edge)
        .track_inset(t.inset)
        .min_thumb(t.min_length)
        .hold(Duration::from_secs_f32(t.hold))
        // The hold counts from the fingers lifting, and is its own after a glide and after the
        // pointer leaves the bar (AppKit's three).
        .hold_from_lift()
        .hold_after_glide(t.hold_glide)
        .hold_after_leave(t.hold_leave)
        // A click on the track pages by the length less a little, gliding there.
        .track_page(t.page, if t.page_glide > 0.0 { Spring::new(t.page_glide, 0.0) } else { Spring::NONE })
        // The thumb in whole points: its length floored, its place rounded.
        .whole_points()
        // Stretched past an end, it shrinks by what the stretch leaves empty, held to that end.
        .shrink_past_ends()
        // At once in (AppKit shows its knob on the first event), eased out.
        .fade(Anim::INSTANT, Anim::new(Curve::tween(t.fade_out, Easing::EASE_IN_OUT)))
        .widen(t.widen)
        .thumb(thumb)
        .thumb_hover(thumb)
        .track_hover(color(t.track_hover.resolve(dark)))
        .track_groove();
    if horizontal { s.horizontal() } else { s }
}

/// `viewport`, a scrolling element already built with its key, sizing and children, wrapped
/// with the bar.
pub fn attach(viewport: El, dark: bool, horizontal: bool) -> El {
    viewport.scroll_bar_styled(style(dark, horizontal))
}
