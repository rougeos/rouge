//! A multi-line text field's box: the field's style split between the box and the field, and the
//! scrolling box the field is drawn in (view.rs).

use kit_core::style::Style;
use rune::{El, ScrollSpec, col};

use crate::motion;
use crate::paint;

/// A multi-line field's style, split between its box and the field inside it. The box keeps
/// the frame (size and its bounds, place, margins), the paint (fill, corners, border, shadow,
/// opacity) and the interaction states; the field takes the padding, with the border's widths
/// added since the box's border takes no room (`multiline_box`), and the box's least height, so
/// that at its fewest lines the field fills the box: the field's bounds are the box's, as a
/// single-line field's are.
pub(crate) fn multiline_split(st: &Style) -> (Style, Style) {
    let mut outer = st.clone();
    let bw = st.bws.unwrap_or([st.bw.unwrap_or(0.0); 4]);
    let inner = Style {
        pt: Some(st.pt.unwrap_or(0.0) + bw[0]),
        pr: Some(st.pr.unwrap_or(0.0) + bw[1]),
        pb: Some(st.pb.unwrap_or(0.0) + bw[2]),
        pl: Some(st.pl.unwrap_or(0.0) + bw[3]),
        min_h: st.min_h,
        ..Style::default()
    };
    (outer.pt, outer.pr, outer.pb, outer.pl) = (None, None, None, None);
    (outer, inner)
}

/// The key of the box a multi-line field keyed `key` is drawn in, which is what scrolls.
pub(crate) fn box_key(key: &str) -> String {
    [key, "/box"].concat()
}

/// The box a multi-line field is drawn in: a scroll viewport as tall as the field's text,
/// between its least and greatest heights, clipping the text to the box and scrolling it inside
/// once the text is taller. The renderer keeps the caret's line in view in this viewport in the
/// frame of each edit; a text input alone neither clips nor scrolls its lines.
///
/// The border is drawn over the box's edge without taking room (`paint::apply_border`), so the
/// field inside spans the whole box and reports the box's bounds; the field's padding includes
/// the border's width. The ring of `focus:` and `focus-visible:` shows while the field inside
/// has focus.
pub(crate) fn multiline_box(field: El, key: &str, st: &Style, forced_ring: Option<kit_core::style::Ring>, plan: &kit_core::motion::Plan, matched: bool, dark: bool) -> El {
    let mut st = st.clone();
    let focus_ring = st.focus.as_mut().and_then(|f| f.ring.take());
    let visible_ring = st.focus_visible.as_mut().and_then(|f| f.ring.take());
    let mut b = col().key(box_key(key)).scroll(ScrollSpec::default());
    // A text that fits still stretches under a drag (bounce-always-y), as a scroll area does.
    if st.bounce_y == Some(true) {
        b = b.always_bounce_y(true)
    }
    b = paint::apply_border(b, &st, dark, false);
    if let Some(r) = focus_ring {
        b = b.focus_within_ring(r.0, r.1, paint::cv(&r.2, dark))
    } else if let Some(r) = visible_ring {
        b = b.focus_visible_within_ring(r.0, r.1, paint::cv(&r.2, dark))
    }
    if let Some(r) = forced_ring {
        b = b.outline(r.0, r.1, paint::cv(&r.2, dark))
    }
    motion::apply(b, plan, matched).child(field)
}
