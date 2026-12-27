//! The laid-out size of an element the app follows (its `follows_size` prop), told when it changes
//! (`size`, docs/protocol.md; the React client's `useViewSize`).
//!
//! Only an element that is followed has the observer. It is called after the element's first layout
//! and then at each move too (a scroll, a parent that moved) and at a change of the display's
//! scale: what is told is compared with what was told last, and no call runs the view again.
//!
//! A window that says it is loading is laid out while it is held, before its first frame
//! (first_content.rs), so that what the app makes at the size can be in that frame. It may take
//! its size from its content then, and is laid out at more than one: only the last is told.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use kit_core::NodeId;
use kit_core::protocol::{Event, Kind};
use kit_core::tree::Node;
use rune::{El, Tx};

use crate::host::{Host, Slot};
use crate::live::shared;

/// The choices of the window's size under way, and the sizes laid out meanwhile.
#[derive(Default)]
struct Choices {
    under_way: usize,
    sizes: Option<HashMap<NodeId, [f32; 2]>>,
}

static CHOICES: Mutex<Choices> = Mutex::new(Choices { under_way: 0, sizes: None });

fn choices() -> MutexGuard<'static, Choices> {
    CHOICES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The window's size is being chosen: until this is dropped no size is told, and then the last of
/// each element.
pub(crate) struct Choosing(());

pub(crate) fn choosing() -> Choosing {
    choices().under_way += 1;
    Choosing(())
}

impl Drop for Choosing {
    fn drop(&mut self) {
        let sizes = {
            let mut c = choices();
            c.under_way -= 1;
            if c.under_way > 0 {
                return;
            }
            c.sizes.take()
        };
        for (id, size) in sizes.into_iter().flatten() {
            tell(id, size);
        }
    }
}

/// `e`, the element of the followed node `id`, drawn by the state `slot`.
pub(crate) fn followed(e: El, n: &Node, id: NodeId, slot: Slot) -> El {
    // These two observe their layout themselves, and an element has one observer: it is called
    // after theirs, and like theirs only for a change of more than half a point.
    if matches!(n.kind, Kind::Image | Kind::ShellSurface) {
        return e.chain_on_layout_tx(move |_h: &mut Host, [_, _, w, h]: [f32; 4], tx: &mut Tx| {
            laid_out(id, [w, h]);
            tx.live_only();
        });
    }
    // The window's content has an observer of its own (content_size.rs), which this one replaces.
    let is_content = n.props.is_window_content && crate::shape::on_window_thread();
    e.on_layout_any_exact(move |[_, _, w, h]: [f32; 4], tx: &mut Tx| {
        if is_content {
            crate::content_size::laid_out(slot, id, (w, h));
        }
        laid_out(id, [w, h]);
        tx.live_only();
    })
}

fn laid_out(id: NodeId, size: [f32; 2]) {
    // What is hidden is laid out with no size at all: the app keeps the last one it had.
    if size == [0.0, 0.0] {
        return;
    }
    {
        let mut c = choices();
        if c.under_way > 0 {
            c.sizes.get_or_insert_default().insert(id, size);
            return;
        }
    }
    tell(id, size);
}

fn tell(id: NodeId, size: [f32; 2]) {
    if shared().sizes.insert(id, size) != Some(size) {
        crate::launches::trace_first("size-told");
        crate::emit(Event::Size { id, w: size[0], h: size[1] });
    }
}
