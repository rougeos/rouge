//! The laid-out size of an element the app follows (its `follows_size` prop), told when it changes
//! (`size`, docs/protocol.md; the React client's `useViewSize`).
//!
//! Only an element that is followed has the observer. It is called after the element's first layout
//! and then at each move too (a scroll, a parent that moved) and at a change of the display's
//! scale: what is told is compared with what was told last, and no call runs the view again.

use kit_core::NodeId;
use kit_core::protocol::{Event, Kind};
use rune::{El, Tx};

use crate::host::Host;
use crate::live::shared;

/// `e`, the element of the followed node `id`.
pub(crate) fn followed(e: El, id: NodeId, kind: Kind) -> El {
    // These two observe their layout themselves, and an element has one observer: it is called
    // after theirs, and like theirs only for a change of more than half a point.
    if matches!(kind, Kind::Image | Kind::ShellSurface) {
        return e.chain_on_layout_tx(move |_h: &mut Host, [_, _, w, h]: [f32; 4], tx: &mut Tx| {
            laid_out(id, [w, h]);
            tx.live_only();
        });
    }
    e.on_layout_any_exact(move |[_, _, w, h]: [f32; 4], tx: &mut Tx| {
        laid_out(id, [w, h]);
        tx.live_only();
    })
}

fn laid_out(id: NodeId, size: [f32; 2]) {
    // What is hidden is laid out with no size at all: the app keeps the last one it had.
    if size == [0.0, 0.0] {
        return;
    }
    if shared().sizes.insert(id, size) != Some(size) {
        crate::emit(Event::Size { id, w: size[0], h: size[1] });
    }
}
