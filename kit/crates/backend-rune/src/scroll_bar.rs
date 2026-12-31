//! The overlay scroll bar every scrolling element draws (a scroll area, a list, a template list,
//! either axis, and the box a multi-line field scrolls in): the renderer's bar component set to our theme's tokens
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
        // No gap of its own at the ends: an end's room is all [`insets`]'s (T176).
        .track_inset(0.0)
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

/// What a scrolling element's surroundings ask of the two ends of one bar (corners.rs).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Around {
    /// The room that the rounded corners of the boxes around it ask.
    pub frame: [f32; 2],
    /// Something lies over its content inset there.
    pub covered: [bool; 2],
}

/// `viewport`, a scrolling element already built with its key, sizing and children and styled
/// `st`, wrapped with the bar, its track inset as [`insets`] gives.
pub fn attach(viewport: El, key: &str, dark: bool, horizontal: bool, st: &kit_core::style::Style) -> El {
    let (ends, edge) = insets(st, horizontal, crate::corners::around(key, st, horizontal));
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
/// its bottom, each inset as [`insets`] gives, the corner between them left clear. The one along
/// the bottom runs `lift` further in, above what lies over that end (`end_room`).
pub fn attach_xy(viewport: El, key: &str, dark: bool, st: &kit_core::style::Style, lift: f32) -> El {
    let bar = |horizontal: bool| {
        let (ends, edge) = insets(st, horizontal, crate::corners::around(key, st, horizontal));
        let edge = if horizontal { edge + lift } else { edge };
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

/// The room an end of the track leaves at a corner of radius `r` there: the track's gap (the token
/// `--scroll-bar-inset`) or `r` less [`CORNER_CLEAR`], the larger; 0 with no corner.
pub fn clearance(r: f32) -> f32 {
    if r <= 0.0 { 0.0 } else { kit_core::theme::scroll_bar().inset.max(r - CORNER_CLEAR) }
}

/// The room the bar's track leaves at its start and its end, from the scrolling element's own
/// edge, and how much further in from its edge it runs, for an element styled `st` with `around`
/// it (T176, T2336; the owner, 2026-12-18: "When there are no rounded corners, the scrollbar
/// insets should be 0."):
/// - an end the element says (`scroll-bar-inset-*`): that, exactly, from the end (at least the
///   corners' clearance below; its own not, with `scroll-bar-corners-none`);
/// - otherwise the largest of: the clearance of a rounded corner of the element's own there on the
///   bar's side ([`clearance`]); what a frame's corner asks; and its content inset (its padding,
///   which the content scrolls through) where something lies over that, so that the thumb's tip is
///   level with the first or last row seen. With none of these, 0: the thumb reaches the end.
///
/// A vertical bar runs down the right side, a horizontal one along the bottom.
pub fn insets(st: &kit_core::style::Style, horizontal: bool, around: Around) -> ([f32; 2], f32) {
    // Top left, top right, bottom right, bottom left.
    let corners = st.corners.unwrap_or([st.radius.unwrap_or(0.0); 4]);
    let (given, near, pad) = if horizontal {
        ([st.bar_start, st.bar_end], [corners[3], corners[2]], [st.pl, st.pr])
    } else {
        ([st.bar_top, st.bar_bottom], [corners[1], corners[2]], [st.pt, st.pb])
    };
    let corner = |i: usize| if st.bar_corners == Some(false) { 0.0 } else { clearance(near[i]).max(around.frame[i]) };
    let under = |i: usize| if around.covered[i] { pad[i].unwrap_or(0.0).max(0.0) } else { 0.0 };
    let end = |i: usize| match given[i] {
        Some(v) => v.max(0.0).max(corner(i)),
        None => corner(i).max(under(i)),
    };
    ([end(0), end(1)], st.bar_edge.unwrap_or(0.0).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::Around;
    use kit_core::style::Style;

    /// With something over every content inset, and no frame around.
    fn insets(st: &Style, horizontal: bool) -> ([f32; 2], f32) {
        super::insets(st, horizontal, Around { covered: [true; 2], ..Default::default() })
    }

    #[test]
    fn a_content_inset_with_nothing_over_it_moves_no_end_and_a_frame_does() {
        let st = Style { pt: Some(8.0), pb: Some(8.0), ..Default::default() };
        assert_eq!(super::insets(&st, false, Around::default()), ([0.0, 0.0], 0.0));
        let around = Around { frame: [0.0, 10.5], ..Default::default() };
        assert_eq!(super::insets(&st, false, around), ([0.0, 10.5], 0.0));
        // A written end is never less than the frame's corner asks.
        let st = Style { bar_bottom: Some(4.0), ..Default::default() };
        assert_eq!(super::insets(&st, false, around), ([0.0, 10.5], 0.0));
    }

    #[test]
    fn a_rounded_list_clears_its_corners_and_a_given_inset_wins_when_larger() {
        // A 16 point corner: AppKit's knob tip 10.5 from the end.
        let st = Style { radius: Some(16.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([10.5, 10.5], 0.0));
        // Under a bar 52 points tall, the start's inset is what is written; the end still clears.
        let st = Style { radius: Some(16.0), bar_top: Some(55.0), bar_edge: Some(2.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([55.0, 10.5], 2.0));
        // Small corners keep the track's own 3; only the corners on the bar's side count.
        assert_eq!(insets(&Style { radius: Some(6.0), ..Default::default() }, false), ([3.0, 3.0], 0.0));
        let st = Style { corners: Some([20.0, 0.0, 12.0, 20.0]), ..Default::default() };
        assert_eq!(insets(&st, false), ([0.0, 6.5], 0.0));
        assert_eq!(insets(&st, true), ([14.5, 6.5], 0.0));
        // Turned off: only what is written.
        let st = Style { radius: Some(16.0), bar_corners: Some(false), bar_bottom: Some(5.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([0.0, 5.0], 0.0));
    }

    #[test]
    fn without_rounded_corners_the_thumb_reaches_the_ends() {
        // Nothing at either end: 0, the thumb's end on the element's edge (T176).
        assert_eq!(insets(&Style::default(), false), ([0.0, 0.0], 0.0));
        assert_eq!(insets(&Style::default(), true), ([0.0, 0.0], 0.0));
        // A written 0 wins over a content inset; a written end over its padding.
        let st = Style { pt: Some(4.0), pb: Some(8.0), bar_top: Some(0.0), bar_bottom: Some(8.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([0.0, 8.0], 0.0));
    }

    #[test]
    fn the_track_follows_the_content_inset() {
        // Rows 44 points down (content under a header) and 12 up from the bottom: the thumb's
        // tip is level with them.
        let st = Style { pt: Some(44.0), pb: Some(12.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([44.0, 12.0], 0.0));
        // The larger of the inset and the corner's clearance; what is written wins.
        let st = Style { pt: Some(3.0), pb: Some(2.0), radius: Some(16.0), bar_top: Some(53.0), ..Default::default() };
        assert_eq!(insets(&st, false), ([53.0, 10.5], 0.0));
        // A horizontal bar follows the start and end insets, not the top's.
        let st = Style { pl: Some(13.0), pt: Some(40.0), ..Default::default() };
        assert_eq!(insets(&st, true), ([13.0, 0.0], 0.0));
    }
}
