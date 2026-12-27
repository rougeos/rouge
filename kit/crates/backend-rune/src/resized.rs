//! The size the person gave a window (`windowresized`, docs/protocol.md; `<Window onResizeEnd>`),
//! told once, when they let go of its edge.
//!
//! The renderer says while an edge is being dragged, and runs the view as the drag starts and as it
//! ends (kit/patches/rune/README.md, "whether the person is resizing the window"). A size the window
//! takes at any other time is not the person's, and a tiled window's is the tiling's.

use std::cell::Cell;

use kit_core::protocol::Event;
use rune::Cx;

use crate::host::{Host, Slot};
use crate::windows::{self, PerWindow};

/// Of a window: its size when no edge was held last, and whether one is held now.
#[derive(Default)]
struct Seen {
    before: Cell<(f32, f32)>,
    is_held: Cell<bool>,
}

thread_local! {
    static SEEN: PerWindow<Seen> = const { PerWindow::new() };
}

/// A window opened: one that closed under the person's hand says nothing of this one.
pub(crate) fn window_opened(slot: Slot) {
    SEEN.with(|all| all.of(slot)).is_held.set(false);
}

/// A further window's goes with it.
pub(crate) fn forget(slot: Slot) {
    SEEN.with(|all| all.forget(slot));
}

/// The view of the window `slot` runs, at `size`.
pub(crate) fn seen(slot: Slot, cx: &Cx<Host>, size: (f32, f32)) {
    let seen = SEEN.with(|all| all.of(slot));
    let is_held = cx.is_being_resized();
    let was_held = seen.is_held.replace(is_held);
    if is_held {
        return;
    }
    let before = seen.before.replace(size);
    if was_held && size != before {
        // The renderer opens the next window at this size; the app says which it is to have.
        crate::first_content::leaves_a_size(slot);
    }
    let is_its_own = !cx.is_maximized() && !cx.is_full_screen() && !cx.tiled_edges().is_some_and(|e| e.any());
    if was_held && is_its_own && size != before {
        crate::emit(Event::WindowResized { width: size.0, height: size.1, root: windows::node_of(slot) });
    }
}
