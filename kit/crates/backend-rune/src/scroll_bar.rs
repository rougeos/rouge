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

/// `viewport`, a scrolling element already built with its key, sizing and children and styled
/// `st`, wrapped with the bar, its track inset as [`insets`] gives.
pub fn attach(viewport: El, dark: bool, horizontal: bool, st: &kit_core::style::Style) -> El {
    let (ends, edge) = insets(st, horizontal);
    let mut s = style(dark, horizontal);
    if ends != [0.0; 2] {
        s = s.track_ends(ends[0], ends[1]);
    }
    if edge > 0.0 {
        s = s.track_offset(0.0, edge);
    }
    viewport.scroll_bar_styled(s)
}

/// [`attach`] for an element that scrolls both ways: a bar down its right side and one along
/// its bottom, each inset as [`insets`] gives, the corner between them left clear.
pub fn attach_xy(viewport: El, dark: bool, st: &kit_core::style::Style) -> El {
    let bar = |horizontal: bool| {
        let (ends, edge) = insets(st, horizontal);
        let mut s = style(dark, horizontal);
        if ends != [0.0; 2] {
            s = s.track_ends(ends[0], ends[1]);
        }
        if edge > 0.0 {
            s = s.track_offset(0.0, edge);
        }
        s
    };
    viewport.scroll_bars_xy_styled(bar(false), bar(true))
}

/// How far in from a corner of radius `r` the thumb's tip stays, at least: AppKit keeps its knob
/// (6 points wide, 3 from the side) 10.5 points from the end of a list that meets a window's
/// 16 point corner, the gap from the curve that a rest-width thumb keeps there being about
/// 2.6 points; keeping that gap on other radii, continuous or circular, gives r - 5.5 within
/// half a point from 10 to 28 points (circular corners need a little less).
const CORNER_CLEAR: f32 = 5.5;

/// The room the bar's track leaves at its start and its end beyond its own gap (the token
/// `--scroll-bar-inset`), and how much further in from its edge it runs, for an element styled
/// `st`: what its `scroll-bar-inset-*` and `scroll-bar-edge-*` say; at an end with a rounded
/// corner on the bar's side, at least enough to keep the thumb clear of the corner
/// ([`CORNER_CLEAR`]), unless it says not to (`scroll-bar-corners-none`); and at least the
/// element's content inset at that end (its padding, which the content scrolls through), so
/// that at rest at that end the thumb's tip is level with the content's first or last row, as
/// an AppKit scroller follows its view's content insets (T128): the inset takes the bar's own
/// gap in, so a list whose rows start 3 points down has its thumb start with them, 3 points
/// from the edge. A vertical bar runs down the right side, a horizontal one along the bottom.
pub fn insets(st: &kit_core::style::Style, horizontal: bool) -> ([f32; 2], f32) {
    let t = kit_core::theme::scroll_bar();
    // Top left, top right, bottom right, bottom left.
    let corners = st.corners.unwrap_or([st.radius.unwrap_or(0.0); 4]);
    let (given, near, pad) = if horizontal {
        ([st.bar_start, st.bar_end], [corners[3], corners[2]], [st.pl, st.pr])
    } else {
        ([st.bar_top, st.bar_bottom], [corners[1], corners[2]], [st.pt, st.pb])
    };
    let clear = |r: f32| if st.bar_corners == Some(false) { 0.0 } else { (r - CORNER_CLEAR - t.inset).max(0.0) };
    let content = |i: usize| (pad[i].unwrap_or(0.0) - t.inset).max(0.0);
    let end = |i: usize| given[i].unwrap_or(0.0).max(0.0).max(clear(near[i])).max(content(i));
    ([end(0), end(1)], st.bar_edge.unwrap_or(0.0).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::insets;
    use kit_core::style::Style;

    #[test]
    fn a_rounded_list_clears_its_corners_and_a_given_inset_wins_when_larger() {
        // A 16 point corner: AppKit's knob tip 10.5 from the end, the track's own 3 included.
        let st = Style { radius: Some(16.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([7.5, 7.5], 0.0));
        // Under a bar 52 points tall, the start's inset is the bar's; the end still clears.
        let st = Style { radius: Some(16.0), bar_top: Some(52.0), bar_edge: Some(2.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([52.0, 7.5], 2.0));
        // Small corners need nothing; only the corners on the bar's side count.
        assert_eq!(insets(&Style { radius: Some(6.0), ..Default::default() }, false), ([0.0, 0.0], 0.0));
        let st = Style { corners: Some([20.0, 0.0, 12.0, 20.0]), ..Default::default() };
        assert_eq!(insets(&st, false), ([0.0, 3.5], 0.0));
        assert_eq!(insets(&st, true), ([11.5, 3.5], 0.0));
        // Turned off: only what is written.
        let st = Style { radius: Some(16.0), bar_corners: Some(false), bar_bottom: Some(2.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([0.0, 2.0], 0.0));
    }

    #[test]
    fn the_track_follows_the_content_inset() {
        // Rows 44 points down (content under a header) and 12 up from the bottom: the thumb's
        // tip is level with them, the bar's own 3 points taken in.
        let st = Style { pt: Some(44.0), pb: Some(12.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([41.0, 9.0], 0.0));
        // An inset no larger than the bar's gap needs no more room; the larger of the inset,
        // the corner's clearance and what is written wins.
        let st = Style { pt: Some(3.0), pb: Some(2.0), radius: Some(16.0), bar_top: Some(50.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([50.0, 7.5], 0.0));
        // A horizontal bar follows the start and end insets, not the top's.
        let st = Style { pl: Some(13.0), pt: Some(40.0), ..Default::default() };
        assert_eq!(insets(&st, true), ([10.0, 0.0], 0.0));
    }
}
