//! The size the person gave the window (`windowresized`, docs/protocol.md; `<Window onResizeEnd>`),
//! told once, when they let go of its edge.
//!
//! The renderer says while an edge is being dragged, and runs the view as the drag starts and as it
//! ends (kit/patches/rune/README.md, "whether the person is resizing the window"). A size the window
//! takes at any other time is not the person's, and a tiled window's is the tiling's.

use std::cell::Cell;

use kit_core::protocol::Event;
use rune::Cx;

use crate::view::Host;

thread_local! {
    /// The window's size when no edge was held last, and whether one is held now.
    static BEFORE: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) };
    static HELD: Cell<bool> = const { Cell::new(false) };
}

/// A window opened: one that closed under the person's hand says nothing of this one.
pub(crate) fn window_opened() {
    HELD.set(false);
}

/// The window's view runs, at `size`.
pub(crate) fn seen(cx: &Cx<Host>, size: (f32, f32)) {
    let is_held = cx.is_being_resized();
    let was_held = HELD.replace(is_held);
    if is_held {
        return;
    }
    let before = BEFORE.replace(size);
    if was_held && size != before {
        // The renderer opens the next window at this size; the app says which it is to have.
        crate::first_content::leaves_a_size();
    }
    let is_its_own = !cx.is_maximized() && !cx.is_full_screen() && !cx.tiled_edges().is_some_and(|e| e.any());
    if was_held && is_its_own && size != before {
        crate::emit(Event::WindowResized { width: size.0, height: size.1 });
    }
}
