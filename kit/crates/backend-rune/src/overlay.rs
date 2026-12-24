//! Overlays (`kit_core::overlay`, `docs/overlays.md`) on Rune: a portal into one overlay layer
//! above the window's content, placed by Rune's anchored placement in the same layout pass, so an
//! overlay is complete and in place in the first frame it is drawn (D70).
use kit_core::NodeId;
use kit_core::overlay::{Align, Overlay, Side};
use kit_core::protocol::Event;
use rune::{El, OverlayTarget, Tx, el};

use crate::emit;

/// The window's one overlay layer, mounted after the content.
pub(crate) const LAYER: OverlayTarget = OverlayTarget::new("kit-overlays");

/// The layer itself: the whole window, out of flow, drawn above the content.
pub(crate) fn layer() -> El {
    el().key("kit-overlays").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).overlay_target(LAYER)
}

pub(crate) fn side(s: Side) -> rune::Side {
    // Start and end are left and right while text runs left to right (D75; right to left is Q86).
    match s {
        Side::Top => rune::Side::Top,
        Side::Bottom => rune::Side::Bottom,
        Side::Start => rune::Side::Left,
        Side::End => rune::Side::Right,
    }
}

pub(crate) fn align(a: Align) -> rune::Align {
    match a {
        Align::Start => rune::Align::Start,
        Align::Center => rune::Align::Center,
        Align::End => rune::Align::End,
    }
}

/// The window, or the surface, stopped being the focused one, having been it (T560): every open
/// overlay in it that a press outside closes (a menu, a popover, a select, a context menu) is asked
/// to close, as on the Mac, whatever took the focus: a press on the desktop, another window, a
/// shell piece, a key. A dialog (Escape only), a tooltip (passive) and an overlay without a
/// dismissal (a held menu, a submenu: its menu's own goes) are left. A window that never had the
/// focus (the pictures, an off-screen snapshot) never gets here.
pub(crate) fn window_left(h: &crate::Host) {
    let mut ids: Vec<NodeId> = closed_outside(h).into_iter().filter(|(_, root)| *root == h.root).map(|(id, _)| id).collect();
    // In the tree's order of creation, so that the events come the same way each time.
    ids.sort_unstable();
    for id in ids {
        emit(Event::Dismiss { id });
    }
}

/// The open overlays that a press outside closes, in no order, each with the root that draws it.
fn closed_outside(h: &crate::Host) -> Vec<(NodeId, NodeId)> {
    let tree = h.tree();
    let overlays = tree.nodes.iter().filter(|(_, n)| n.props.overlay.as_ref().is_some_and(|o| o.modal && o.outside && !o.passive));
    overlays.filter_map(|(id, _)| Some((*id, tree.root_of(*id)?))).collect()
}

/// Whether an overlay that a press outside closes is open (a menu, a popover), in the window or in
/// any shell surface.
pub(crate) fn closes_outside(h: &crate::Host) -> bool {
    !closed_outside(h).is_empty()
}

/// Attaches `content`, the overlay node `id` built as usual, to `owner` (its parent in the tree)
/// as a portal into the overlay layer, placed and behaving as `o` says. Closing, it gives the focus
/// back to `field`, the text field a menu opened over, or to what it is placed against.
/// `hears_dismiss`: its owner listens for the dismissal.
pub(crate) fn attach(mut owner: El, mut content: El, o: &Overlay, id: NodeId, field: Option<String>, hears_dismiss: bool) -> El {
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
    if o.passive {
        content = content.inert()
    }
    if o.modal {
        // Escape always asks to close; a press outside only with `outside` (a menu, not a dialog).
        content = content.modal_tx(o.outside, move |_h: &mut crate::Host, tx: &mut Tx| {
            emit(Event::Dismiss { id });
            tx.live_only();
        });
        // A dialog can have a Back of its own; the root hears no press made in a modal.
        if !o.outside {
            content = crate::pointer::back_and_forward(content);
        }
    } else if hears_dismiss {
        // A panel beside which the window goes on (Quick Look): Escape is its own before it is the
        // cancel button's under it, and after a menu's or a dialog's over it.
        content = content.on_escape(move |_h: &mut crate::Host, tx: &mut Tx| {
            emit(Event::Dismiss { id });
            tx.live_only();
        });
    }
    if let Some(key) = field.or_else(|| o.anchor.clone()).filter(|_| o.restore) {
        content = content.focus_return(key)
    }
    match anchor {
        Some(key) => {
            let (s, a) = (side(o.side), align(o.align));
            content = if o.fit { content.anchored_fit(key.clone(), s, a, o.gap) } else { content.anchored(key.clone(), s, a, o.gap) };
            content = content.anchored_margin(o.margin);
            owner.portal(LAYER, content)
        }
        // Laid out in the layer as its style says (a dialog: a full-window scrim around it).
        None => owner.portal(LAYER, content),
    }
}
