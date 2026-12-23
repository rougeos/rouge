//! A box that clips its content and casts a shadow (`overflow-hidden` with a `shadow-*` class).
//!
//! What clips is the content, as in CSS: the box's own shadow is drawn whole. The renderer's
//! rounded clip is of the element with everything it draws, its shadow too, so such a box is drawn
//! as two: the element, which has the frame and the paint, and inside it a holder with nothing to
//! draw, which arranges the children as the element would and clips them. A box that clips and
//! casts nothing, or casts and clips nothing, is one element.

use kit_core::motion::{Curve, Plan};
use kit_core::style::{Direction, Length, Style};
use rune::{El, col, row};

use crate::{motion, paint};

/// Takes from `st`, the style of a box that clips and casts a shadow, what is the holder's: the
/// arrangement of the children, the padding round them and the clip, at the inside of the border.
/// `None`, with `st` as it was, for any other box. A shadow that is transparent in one appearance
/// counts, so that a change of appearance moves no child to another parent.
pub(crate) fn split(st: &mut Style) -> Option<Style> {
    if st.clip != Some(true) || !st.shadow.iter().flatten().any(|s| !s.inset) {
        return None;
    }
    let sides = st.bws.unwrap_or([st.bw.unwrap_or(0.0); 4]);
    let border = sides.iter().copied().fold(0.0, f32::max);
    let inside = |r: f32| (r - border).max(0.0);
    st.clip = None;
    Some(Style {
        dir: st.dir.take(),
        wrap: st.wrap.take(),
        items: st.items.take(),
        justify: st.justify.take(),
        gap: st.gap.take(),
        pt: st.pt.take(),
        pr: st.pr.take(),
        pb: st.pb.take(),
        pl: st.pl.take(),
        radius: st.radius.map(inside),
        corners: st.corners.map(|c| c.map(inside)),
        curve: st.curve,
        corner_smoothing: st.corner_smoothing,
        clip: Some(true),
        // All of the element's inside, and no more of it than there is (with the basis in `holder`).
        grow: Some(1.0),
        shrink: Some(1.0),
        min_w: Some(Length::Points(0.0)),
        min_h: Some(Length::Points(0.0)),
        ..Style::default()
    })
}

/// The holder of the element keyed `key`, for its children to be added to. `flow`: the curve they
/// follow for their size and place, which it follows with them.
pub(crate) fn holder(key: &str, st: &Style, flow: Option<Curve>, dark: bool) -> El {
    let e = if st.dir == Some(Direction::Row) { row() } else { col() };
    let e = paint::apply(e.key([key, "/clip"].concat()), st, dark);
    // From the whole of the inside, which is the content's own size where the element has none
    // (CSS `flex: 1 1 100%`). `grow` alone starts from nothing, and an element placed by an edge
    // and sized by its content then came out empty.
    let e = e.flex_basis_frac(1.0);
    motion::apply(e, &Plan { layout: flow, ..Default::default() }, false)
}
