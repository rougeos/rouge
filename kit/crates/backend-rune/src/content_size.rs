//! A window first shown at the size of its content (`<Window initialContentSize>`, T668;
//! docs/proposals/window-content-size.md).
//!
//! The app gives the size of the content alone. What the window draws around it, its bar, its
//! insets, a sidebar, is measured and never added up: before the window's first frame the
//! renderer lays it out without drawing (`release_first_present_fitted`), and the difference
//! between the window and the element marked as its content (`is_window_content`) is what is
//! around. first_content.rs holds the size given and asks for the window's when it is released.

use std::cell::RefCell;
use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::backend::{ContentSize, window_size_for};
use kit_core::tree::Node;
use rune::{El, Tx};

use crate::view::Host;

thread_local! {
    /// The marked elements' sizes as last laid out, in points.
    static SIZES: RefCell<HashMap<NodeId, (f32, f32)>> = RefCell::new(HashMap::new());
}

/// A node as it is built: when it is the window's content, its laid-out size kept.
pub(crate) fn element(e: El, n: &Node, id: NodeId) -> El {
    if !n.props.is_window_content || !crate::shape::on_window_thread() {
        return e;
    }
    e.on_layout_any_exact(move |[_, _, width, height], tx: &mut Tx| {
        laid_out(id, (width, height));
        tx.live_only();
    })
}

/// The marked element `id` was laid out, on the window's thread.
pub(crate) fn laid_out(id: NodeId, size: (f32, f32)) {
    SIZES.with(|m| m.borrow_mut().insert(id, size));
}

/// After the window's tree is built: forget the nodes that left it.
pub(crate) fn after_build(h: &Host) {
    let tree = h.tree();
    SIZES.with(|m| m.borrow_mut().retain(|id, _| tree.nodes.get(id).is_some_and(|n| n.props.is_window_content)));
}

/// The size the window takes to show `content`, laid out at `window` now, on a screen that gives
/// it `room`. With no element marked, the content is the whole window. On the window's thread.
pub(crate) fn window_size(content: ContentSize, window: (f32, f32), room: Option<(f32, f32)>) -> (f32, f32) {
    // Of one inside another (a frame's body and the card in it), the inner is the smaller.
    let area = |(width, height): &(f32, f32)| width * height;
    let laid_out = SIZES.with(|m| m.borrow().values().copied().min_by(|a, b| area(a).total_cmp(&area(b)))).unwrap_or(window);
    let around = ((window.0 - laid_out.0).max(0.0), (window.1 - laid_out.1).max(0.0));
    window_size_for(content, around, crate::min_size::current(), room)
}

/// The size a window is shown at that is to have `size`, on a screen that gives it `room`: within
/// that, and never under its minimum.
pub(crate) fn held_size(size: (f32, f32), room: Option<(f32, f32)>) -> (f32, f32) {
    let size = ContentSize { width: size.0, height: size.1, is_proportional: false };
    window_size_for(size, (0.0, 0.0), crate::min_size::current(), room)
}
