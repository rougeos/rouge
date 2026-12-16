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
        emit(Event::Pointer { id, x: m.window_x, y: m.window_y });
        tx.live_only();
    })
}
