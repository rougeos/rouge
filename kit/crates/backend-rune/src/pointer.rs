//! The `pointer` event (docs/protocol.md): the pointer moving over a node, in window points; and
//! `navigate`: the mouse's back and forward buttons.

use kit_core::NodeId;
use kit_core::props::Props;
use kit_core::protocol::{Event, listen};
use rune::{El, PointerButton, PointerEvent, Tx};

use crate::emit;
use crate::view::Host;

/// Reports the pointer's moves over the node when it asks for them.
pub(crate) fn pointer_moves(e: El, id: NodeId, p: &Props) -> El {
    if !p.listens(listen::POINTER) {
        return e;
    }
    e.on_pointer_move_any(move |m: PointerEvent, tx: &mut Tx| {
        // In a popup of its own, the window's points are the popup's surface's (popups.rs).
        #[cfg(feature = "overlay-surfaces")]
        let [x, y] = crate::popups::point_in_window(id, [m.window_x, m.window_y]);
        #[cfg(not(feature = "overlay-surfaces"))]
        let [x, y] = [m.window_x, m.window_y];
        emit(Event::Pointer { id, x, y });
        tx.live_only();
    })
}

/// Tells the app of a press of the mouse's back or forward button over the element that nothing
/// in it took: the window's root, and a dialog, which the renderer lets no press out of. The
/// renderer calls it as the button goes down, and not at all while another press is held (a drag).
/// With a menu or a popover open the press does nothing: one shown in the window keeps it, and one
/// in a surface of its own leaves the window its presses, so it is asked here.
pub(crate) fn back_and_forward(e: El) -> El {
    e.on_button(|h: &mut Host, button: PointerButton, tx: &mut Tx| {
        let to = match button {
            PointerButton::Back => "back",
            PointerButton::Forward => "forward",
            _ => return false,
        };
        if !crate::overlay::closes_outside(h) {
            emit(Event::Navigate { to, root: h.node() });
        }
        tx.live_only();
        true
    })
}
