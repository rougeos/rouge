//! Overlays: a node drawn in the window's overlay layer, above the content, instead of in place
//! (`docs/overlays.md`). Menus, selects, popovers, tooltips, context menus and dialogs.
//!
//! The node is placed against an anchor (another node, by its key, or a point in the window).
//! Without one it is laid out in the layer as its own style says (a dialog: a full-window scrim
//! that centres its panel). It is laid out whole and placed in the first frame it appears (D70):
//! the placement is worked out in the same layout pass as the content. Once removed it is gone in
//! the next frame, or fades as its own style asks, a picture that nothing can press (T760).
use serde::Deserialize;

/// Which side of its anchor an overlay goes to. `start` and `end` follow the reading direction
/// (left and right while text runs left to right; right to left is open, Q86).
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Top,
    #[default]
    Bottom,
    Start,
    End,
}

/// Where along the anchor's side: its start, its centre or its end.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

/// The `overlay` prop.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Overlay {
    /// The key of the node it is placed against (its `id` prop, or `n<id>`).
    pub anchor: Option<String>,
    /// Or a point in the window, in points (a context menu at the pointer).
    pub at: Option<[f32; 2]>,
    pub side: Side,
    pub align: Align,
    /// Distance from the anchor, in points.
    pub gap: f32,
    /// Distance kept from the window's edges, in points.
    pub margin: f32,
    /// At most as long as the room on the side it goes to (a long menu then scrolls inside).
    pub fit: bool,
    /// The key of a node that it stays inside, `margin` points in, as it would inside the window
    /// (Quick Look, between a window's bars): where that node is laid out now, in the same pass.
    pub within: Option<String>,
    /// Focus moves inside and stays there; what is below cannot be pressed or focused. A press
    /// outside or Escape sends `dismiss`; the client closes it.
    pub modal: bool,
    /// With `modal`: a press outside dismisses (a menu). Without it only Escape does (a dialog,
    /// which answers `dismiss` as its Cancel button).
    pub outside: bool,
    /// When it closes, focus goes back to the anchor (without the keyboard ring).
    pub restore: bool,
    /// The key of the control that opened it, where that is not its anchor (a bar's item, whose menu
    /// is placed against the shape it draws): focus goes back to it.
    pub opener: Option<String>,
    /// The pointer and the keyboard pass through it (a tooltip).
    pub passive: bool,
}

impl Default for Overlay {
    fn default() -> Self {
        Overlay { anchor: None, at: None, side: Side::Bottom, align: Align::Start, gap: 0.0, margin: 8.0, fit: false, within: None, modal: false, outside: true, restore: true, opener: None, passive: false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_with_defaults() {
        let o: Overlay = serde_json::from_str(r#"{"anchor":"trigger","side":"end","gap":4,"modal":true}"#).unwrap();
        assert_eq!(o.anchor.as_deref(), Some("trigger"));
        assert_eq!(o.side, Side::End);
        assert_eq!(o.align, Align::Start);
        assert_eq!(o.margin, 8.0);
        assert!(o.modal && o.outside && o.restore && !o.passive);
    }
}
