//! The `pointer` event (docs/protocol.md): the pointer moving over a node, in window points.

use kit_core::NodeId;
use kit_core::props::Props;
use kit_core::protocol::{Event, listen};
use rune::{El, PointerEvent, Tx};

use crate::emit;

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
