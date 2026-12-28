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

use crate::host::{Host, Slot};
use crate::windows::PerWindow;

thread_local! {
    /// In each window, the heights of the rooms its `<WindowFit>` elements have, as last laid out.
    static ROOMS: PerWindow<RefCell<HashMap<NodeId, f32>>> = const { PerWindow::new() };
    /// In each window, the heights of its `<WindowFit>` elements as last laid out, in points.
    static FITS: PerWindow<RefCell<HashMap<NodeId, f32>>> = const { PerWindow::new() };
    /// In each window, the marked elements' sizes as last laid out, in points.
    static SIZES: PerWindow<RefCell<HashMap<NodeId, (f32, f32)>>> = const { PerWindow::new() };
}

fn of(slot: Slot) -> std::rc::Rc<RefCell<HashMap<NodeId, (f32, f32)>>> {
    SIZES.with(|all| all.of(slot))
}

fn fits(slot: Slot) -> std::rc::Rc<RefCell<HashMap<NodeId, f32>>> {
    FITS.with(|all| all.of(slot))
}

fn rooms(slot: Slot) -> std::rc::Rc<RefCell<HashMap<NodeId, f32>>> {
    ROOMS.with(|all| all.of(slot))
}

/// A further window's go with it.
pub(crate) fn forget(slot: Slot) {
    ROOMS.with(|all| all.forget(slot));
    FITS.with(|all| all.forget(slot));
    SIZES.with(|all| all.forget(slot));
}

/// A node as it is built: when it is the window's content, its laid-out size kept.
pub(crate) fn element(e: El, n: &Node, id: NodeId, slot: Slot) -> El {
    // A `<WindowFit>` is two elements, one inside the other: the outer has the room it is given, the
    // inner its own height. The outer is laid out, and reported, first.
    if (n.props.is_window_fit || n.props.is_window_fit_room) && crate::shape::on_window_thread() {
        let is_room = n.props.is_window_fit_room;
        return e.on_layout_any_exact(move |[_, _, _, height], tx: &mut Tx| {
            let heights = if is_room { rooms(slot) } else { fits(slot) };
            heights.borrow_mut().insert(id, height);
            if !crate::app_size::fitted(slot, tx) {
                tx.live_only();
            }
        });
    }
    if !n.props.is_window_content || !crate::shape::on_window_thread() {
        return e;
    }
    e.on_layout_any_exact(move |[_, _, width, height], tx: &mut Tx| {
        laid_out(slot, id, (width, height));
        tx.live_only();
    })
}

/// The marked element `id` was laid out in the window `slot`, on its thread.
pub(crate) fn laid_out(slot: Slot, id: NodeId, size: (f32, f32)) {
    of(slot).borrow_mut().insert(id, size);
}

/// After the window's tree is built: forget the nodes that left it.
pub(crate) fn after_build(h: &Host) {
    let tree = h.tree();
    let is_in_it = |id: &NodeId| tree.nodes.get(id).is_some_and(|n| n.props.is_window_content) && tree.root_of(*id).is_some_and(|root| h.draws(root));
    of(h.slot).borrow_mut().retain(|id, _| is_in_it(id));
    fits(h.slot).borrow_mut().retain(|id, _| is_fit(h, *id));
    rooms(h.slot).borrow_mut().retain(|id, _| h.tree().nodes.get(id).is_some_and(|n| n.props.is_window_fit_room));
    if crate::app_size::wants_fit(h.slot) && !tree.nodes.keys().any(|id| is_fit(h, *id)) {
        crate::app_size::said_no_fit(h.slot);
        eprintln!("kit: <Window size> asks for the content's height, and no <WindowFit> is in the window: it keeps its size");
    }
}

fn is_fit(h: &Host, id: NodeId) -> bool {
    let tree = h.tree();
    tree.nodes.get(&id).is_some_and(|n| n.props.is_window_fit) && tree.root_of(id).is_some_and(|root| h.draws(root))
}

/// The height a window `window` points high takes to show its `<WindowFit>`: that, and what is
/// around the room it is given now. None while none is laid out. With `h`, those that left the
/// tree since are not counted.
pub(crate) fn fit_height(slot: Slot, window: f32, h: Option<&Host>) -> Option<f32> {
    let is_in = |id: &NodeId| h.is_none_or(|h| h.tree().nodes.contains_key(id));
    let most = |heights: &RefCell<HashMap<NodeId, f32>>| heights.borrow().iter().filter(|(id, _)| is_in(id)).map(|(_, height)| *height).reduce(f32::max);
    let (content, room) = (most(&fits(slot))?, most(&rooms(slot))?);
    Some((content + (window - room).max(0.0)).ceil())
}

/// The size the window takes to show `content`, laid out at `window` now, on a screen that gives
/// it `room`. With no element marked, the content is the whole window. On the window's thread.
pub(crate) fn window_size(slot: Slot, content: ContentSize, window: (f32, f32), room: Option<(f32, f32)>) -> (f32, f32) {
    // Of one inside another (a frame's body and the card in it), the inner is the smaller.
    let area = |(width, height): &(f32, f32)| width * height;
    let laid_out = of(slot).borrow().values().copied().min_by(|a, b| area(a).total_cmp(&area(b))).unwrap_or(window);
    let around = ((window.0 - laid_out.0).max(0.0), (window.1 - laid_out.1).max(0.0));
    window_size_for(content, around, crate::min_size::current(slot), room)
}

/// The size a window is shown at that is to have `size`, on a screen that gives it `room`: within
/// that, and never under its minimum.
pub(crate) fn held_size(slot: Slot, size: (f32, f32), room: Option<(f32, f32)>) -> (f32, f32) {
    let size = ContentSize { width: size.0, height: size.1, is_proportional: false };
    window_size_for(size, (0.0, 0.0), crate::min_size::current(slot), room)
}
