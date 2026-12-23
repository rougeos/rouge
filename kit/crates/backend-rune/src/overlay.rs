//! Overlays (`kit_core::overlay`, `docs/overlays.md`) on Rune: a portal into one overlay layer
//! above the window's content, placed by Rune's anchored placement in the same layout pass, so an
//! overlay is complete and in place in the first frame it is drawn (D70).
//!
//! An overlay that fades out (a menu) is gone from the window's input and from assistive tools in
//! the frame that removes it, as every leaving element is. The layer adds three rules, for what is
//! still seen of it (`Opened`): overlays are drawn in the order they opened; a menu that opens
//! takes the place of the ones its batch closes at once; and an overlay that goes with the page it
//! was in goes at once.
use std::cell::Cell;
use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::overlay::{Align, Overlay, Side};
use kit_core::props::Props;
use kit_core::protocol::Event;
use kit_core::role::Role;
use rune::{Anim, El, OverlayTarget, Tx, el};

use crate::emit;

/// The window's one overlay layer, mounted after the content.
pub(crate) const LAYER: OverlayTarget = OverlayTarget::new("kit-overlays");

/// The layer itself: the whole window, out of flow, drawn above the content.
pub(crate) fn layer() -> El {
    el().key("kit-overlays").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).overlay_target(LAYER)
}

/// NEVER LANDS: the fault `KIT_BREAK` names, to see each check fail.
fn fault(name: &str) -> bool {
    std::env::var("KIT_BREAK").is_ok_and(|v| v == name)
}

/// The window's layer, for the batch `o` was last told of.
pub(crate) fn window_layer(o: &Opened) -> El {
    o.is_drawn.set(true);
    // Over whatever exit the closed menu has of its own; one that was already leaving goes on.
    if o.closes_at_once || fault("no-exit") { layer().child_exit_motion(Anim::INSTANT) } else { layer() }
}

/// The window's overlays, by when they opened.
#[derive(Default)]
pub struct Opened {
    /// Each one's place in the drawing order: a later one is over an earlier one. Without it the
    /// renderer draws a leaving element after its siblings when none that follows it is left, so
    /// a menu would fade over the dialog that its choice opened.
    order: HashMap<NodeId, i16>,
    last: i16,
    /// What the batches since the view last ran closed goes with no exit. They opened a menu or a
    /// select's list: along a menu bar, two menus would be seen together otherwise. Or they removed
    /// what an overlay was in, a page: an element plays its exit only when it is itself what is
    /// removed, and the renderer sees an overlay as the layer's child, which stays.
    closes_at_once: bool,
    is_drawn: Cell<bool>,
}

impl Opened {
    /// A batch is about to be applied.
    pub(crate) fn batch(&mut self) {
        if self.is_drawn.take() {
            self.closes_at_once = false;
        }
    }

    /// The batch created node `id`.
    pub(crate) fn created(&mut self, id: NodeId, p: &Props) {
        if p.overlay.is_none() {
            return;
        }
        // Back to the start with nothing open, long before the numbers run out.
        self.last = if self.order.is_empty() && self.last > i16::MAX / 2 { 1 } else { self.last.saturating_add(1) };
        self.order.insert(id, self.last);
        self.closes_at_once |= !fault("no-replace") && matches!(p.role, Some(Role::Menu | Role::ListBox));
    }

    /// The batch removed a node, the first of `gone`, with every node in it. A submenu goes with
    /// its menu, an overlay itself, and keeps its exit.
    pub(crate) fn deleted(&mut self, gone: &[NodeId]) {
        let is_overlay = gone.first().is_some_and(|id| self.order.contains_key(id));
        for id in gone {
            self.closes_at_once |= self.order.remove(id).is_some() && !is_overlay && !fault("no-page");
        }
    }

    /// Where overlay `id` is drawn among the others; 0 (under them) for one made an overlay after
    /// it was created.
    pub(crate) fn place(&self, id: NodeId) -> i16 {
        if fault("no-order") { 0 } else { self.order.get(&id).copied().unwrap_or(0) }
    }
}

fn side(s: Side) -> rune::Side {
    // Start and end are left and right while text runs left to right (D75; right to left is Q86).
    match s {
        Side::Top => rune::Side::Top,
        Side::Bottom => rune::Side::Bottom,
        Side::Start => rune::Side::Left,
        Side::End => rune::Side::Right,
    }
}

fn align(a: Align) -> rune::Align {
    match a {
        Align::Start => rune::Align::Start,
        Align::Center => rune::Align::Center,
        Align::End => rune::Align::End,
    }
}

/// The window stopped being the focused one, having been it (T560): every open overlay that a
/// press outside closes (a menu, a popover, a select, a context menu) is asked to close, as on
/// the Mac, whatever took the focus: a press on the desktop, another window, a shell piece, a
/// key. A dialog (Escape only), a tooltip (passive) and an overlay without a dismissal (a held
/// menu, a submenu: its menu's own goes) are left. A window that never had the focus (the
/// pictures, an off-screen snapshot) never gets here.
pub(crate) fn window_left(h: &crate::Host) {
    let mut ids: Vec<NodeId> = h
        .tree
        .nodes
        .iter()
        .filter(|(_, n)| n.props.overlay.as_ref().is_some_and(|o| o.modal && o.outside && !o.passive))
        .filter(|(id, _)| attached(h, **id))
        .map(|(id, _)| *id)
        .collect();
    // In the tree's order of creation, so that the events come the same way each time.
    ids.sort_unstable();
    for id in ids {
        emit(Event::Dismiss { id });
    }
}

/// Whether a node is in the window's tree: its parents lead to the root.
pub(crate) fn attached(h: &crate::Host, mut id: NodeId) -> bool {
    for _ in 0..h.tree.nodes.len() + 1 {
        if h.tree.root.contains(&id) {
            return true;
        }
        match h.tree.nodes.get(&id) {
            Some(n) => id = n.parent,
            None => return false,
        }
    }
    false
}

/// Attaches `content`, the overlay node `id` built as usual, to `owner` (its parent in the tree)
/// as a portal into the overlay layer, placed and behaving as `o` says, and drawn at `place` among
/// the other overlays ([`Opened::place`]).
pub(crate) fn attach(mut owner: El, mut content: El, o: &Overlay, id: NodeId, place: i16) -> El {
    // What it is placed against: a node, a point (through a zero-size stand-in at that point in
    // the layer, so the placement flips and shifts at the window's edges as for a node), or
    // nothing (laid out by its own style).
    let anchor = match (&o.anchor, o.at) {
        (Some(k), _) => Some(k.clone()),
        (None, Some([x, y])) => {
            let k = format!("kit-at-{id}");
            owner = owner.portal(LAYER, el().key(k.clone()).pin(Some(x), Some(y), None, None).w(0.0).h(0.0));
            Some(k)
        }
        (None, None) => None,
    };
    // An overlay placed against a node or a point, in a surface of its own (popups.rs): the
    // popup draws the overlay and takes its input; here stays a zero-size watch placed as the
    // overlay would be, which follows the anchor. A point's popup is placed against its stand-in.
    #[cfg(feature = "overlay-surfaces")]
    if let Some(key) = anchor.clone().filter(|_| crate::popups::wants(o)) {
        if o.modal {
            content = content.modal_tx(o.outside, move |_h: &mut crate::Host, tx: &mut Tx| {
                emit(Event::Dismiss { id });
                tx.live_only();
            });
        }
        // Its own name: a layout is told once per element, and an overlay that replaces another
        // in one commit against the same anchor would take the old watch's place and be told
        // nothing (a submenu the pointer opened, handed to the keyboard).
        let watch = el().key(format!("kit-watch-{id}")).w(0.0).h(0.0).anchored(key.clone(), side(o.side), align(o.align), o.gap);
        return owner.portal(LAYER, crate::popups::want(id, o, key, content, watch));
    }
    #[cfg(feature = "overlay-surfaces")]
    crate::popups::note_in_window(id);
    content = content.paint_order(place);
    if o.passive {
        content = content.inert()
    }
    if o.modal {
        // Escape always asks to close; a press outside only with `outside` (a menu, not a dialog).
        content = content.modal_tx(o.outside, move |_h: &mut crate::Host, tx: &mut Tx| {
            emit(Event::Dismiss { id });
            tx.live_only();
        });
    }
    match anchor {
        Some(key) => {
            let (s, a) = (side(o.side), align(o.align));
            content = if o.fit { content.anchored_fit(key.clone(), s, a, o.gap) } else { content.anchored(key.clone(), s, a, o.gap) };
            content = content.anchored_margin(o.margin);
            if o.restore && o.anchor.is_some() {
                content = content.focus_return(key)
            }
            owner.portal(LAYER, content)
        }
        // Laid out in the layer as its style says (a dialog: a full-window scrim around it).
        None => owner.portal(LAYER, content),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overlay(role: Role) -> Props {
        Props { overlay: Some(Overlay::default()), role: Some(role), ..Props::default() }
    }

    #[test]
    fn overlays_are_drawn_in_the_order_they_opened() {
        let mut o = Opened::default();
        o.created(7, &overlay(Role::Menu));
        o.created(3, &overlay(Role::Dialog));
        o.created(4, &Props::default());
        assert!(o.place(3) > o.place(7) && o.place(7) > 0);
        assert_eq!(o.place(4), 0, "not an overlay");
        // The menu goes, and what opens next is over what is still open.
        o.deleted(&[7]);
        o.created(9, &overlay(Role::ListBox));
        assert!(o.place(9) > o.place(3));
    }

    #[test]
    fn a_menu_that_opens_is_known_until_the_batch_after_the_view() {
        let mut o = Opened::default();
        o.batch();
        o.created(1, &overlay(Role::Menu));
        // A second batch before the view has run: the first one's menu is not forgotten.
        o.batch();
        assert!(o.closes_at_once);
        let _ = window_layer(&o);
        o.batch();
        assert!(!o.closes_at_once);
        // A dialog that opens leaves the menu it closes its fade.
        o.created(2, &overlay(Role::Dialog));
        assert!(!o.closes_at_once);
    }

    #[test]
    fn an_overlay_that_goes_with_its_page_goes_at_once() {
        let mut o = Opened::default();
        // A dialog (1) with another in it (2), and a third (3) in a page (9).
        for id in 1..=3 {
            o.created(id, &overlay(Role::Dialog));
        }
        o.deleted(&[1, 5, 2]);
        assert!(!o.closes_at_once, "removed itself, and what was in it leaves with it");
        o.deleted(&[8, 7]);
        assert!(!o.closes_at_once, "a page with no overlay in it");
        o.deleted(&[9, 3]);
        assert!(o.closes_at_once);
    }
}
