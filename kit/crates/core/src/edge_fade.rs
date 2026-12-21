//! The edge fade of any element (`edge-fade-*`, T315): what the element contains fades to
//! transparent toward one or more of its edges, as a soft clip. It is an alpha fade of the
//! content (not a color laid over it), so it is right over a translucent material, and it is
//! worked out when the frame is built, not by the app.
//!
//! Each side (start, end, top, bottom: the start and end mirror in right-to-left) has:
//! - a `length`, over which the content fades out toward that side;
//! - an `inset`: the clip and the fade's end sit that far in from the edge, clear between (room
//!   for controls pinned over that edge);
//! - a `band`: the side's fade and inset apply only within that stretch of the other axis,
//!   measured from its start or its end; elsewhere along that side the element clips hard at its
//!   box. A notification's text fading under the controls on its last line is the end side, inset
//!   by the controls' width, with a band of one line from the bottom. Whether a piece of the
//!   content is within the band is decided once for the piece, by its centre: a line of text, a
//!   row or an icon is in or out whole, so a single box that straddles the band's edge fades
//!   whole or not at all.

use crate::style::Style;

/// Where a side's band is measured from, along the other axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    /// From the other axis's end (the bottom, or the end side) rather than its start.
    pub from_end: bool,
    /// Its length, in points.
    pub length: f32,
}

/// One side of an edge fade.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Side {
    /// How far the fade runs, in points; 0 is a hard edge.
    pub length: f32,
    /// How far in from the edge the clip and the fade's end sit, in points.
    pub inset: f32,
    pub band: Option<Band>,
}

impl Side {
    pub fn is_none(&self) -> bool {
        self.length == 0.0 && self.inset == 0.0
    }
}

/// An element's edge fade, its sides in logical order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeFade {
    pub start: Side,
    pub top: Side,
    pub end: Side,
    pub bottom: Side,
}

impl EdgeFade {
    /// The fade a style asks for; `None` when it asks for none (`edge_fade` absent or false, or
    /// every side without a length or an inset).
    pub fn of(st: &Style) -> Option<EdgeFade> {
        if st.edge_fade != Some(true) {
            return None;
        }
        let pos = |v: Option<f32>| v.filter(|v| v.is_finite()).map_or(0.0, |v| v.max(0.0));
        // The start and end sides' bands run down the element (from "t" or "b"); the top and
        // bottom sides' across it (from "s" or "e").
        let side = |len: Option<f32>, inset: Option<f32>, band: Option<f32>, from: &Option<String>, end_word: &str| Side {
            length: pos(len),
            inset: pos(inset),
            band: band.filter(|b| b.is_finite() && *b >= 0.0).map(|length| Band { from_end: from.as_deref() == Some(end_word), length }),
        };
        let f = EdgeFade {
            start: side(st.edge_fade_s, st.edge_fade_inset_s, st.edge_fade_band_s, &st.edge_fade_band_from_s, "b"),
            top: side(st.edge_fade_t, st.edge_fade_inset_t, st.edge_fade_band_t, &st.edge_fade_band_from_t, "e"),
            end: side(st.edge_fade_e, st.edge_fade_inset_e, st.edge_fade_band_e, &st.edge_fade_band_from_e, "b"),
            bottom: side(st.edge_fade_b, st.edge_fade_inset_b, st.edge_fade_band_b, &st.edge_fade_band_from_b, "e"),
        };
        (!f.sides().iter().all(Side::is_none)).then_some(f)
    }

    /// The sides as start, top, end, bottom (the left, top, right, bottom of a left-to-right
    /// element).
    pub fn sides(&self) -> [Side; 4] {
        [self.start, self.top, self.end, self.bottom]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn style(v: serde_json::Value) -> Style {
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn reads_the_notification_case() {
        // edge-fade-e-6 edge-fade-inset-e-[60px] edge-fade-band-e-b-5
        let f = EdgeFade::of(&style(json!({"edge_fade": true, "edge_fade_e": 24, "edge_fade_inset_e": 60, "edge_fade_band_e": 20, "edge_fade_band_from_e": "b"}))).unwrap();
        assert_eq!(f.end, Side { length: 24.0, inset: 60.0, band: Some(Band { from_end: true, length: 20.0 }) });
        assert!(f.start.is_none() && f.top.is_none() && f.bottom.is_none());
    }

    #[test]
    fn none_without_the_switch_or_a_length() {
        assert_eq!(EdgeFade::of(&style(json!({"edge_fade_e": 24}))), None);
        assert_eq!(EdgeFade::of(&style(json!({"edge_fade": false, "edge_fade_e": 24}))), None);
        assert_eq!(EdgeFade::of(&style(json!({"edge_fade": true}))), None);
        // A band from the top side's start, by default.
        let f = EdgeFade::of(&style(json!({"edge_fade": true, "edge_fade_t": 8, "edge_fade_band_t": 30}))).unwrap();
        assert_eq!(f.top.band, Some(Band { from_end: false, length: 30.0 }));
    }
}
