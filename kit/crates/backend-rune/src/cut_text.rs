//! The `cutText` request (docs/protocol.md): whether the text under a point is drawn cut, for the
//! tooltip that shows the whole of it. The renderer knows it from laying the text out; the answer
//! is read from its last frame's elements, on its own thread, when asked and never per frame.

use kit_core::NodeId;
use kit_core::protocol::Event;
use rune::Tx;

use crate::emit;
use crate::view::Host;

/// Answers with one `cuttext`: the topmost text inside node `id` that is drawn under `at` and is
/// cut, whole, or nothing. Not for what is drawn in a popup's own surface, whose elements are
/// another runtime's.
pub(crate) fn ask(req: u64, id: NodeId, at: [f32; 2]) {
    let nothing = move || emit(Event::CutText { req, text: None, rect: None });
    let Some(h) = crate::HANDLE.get() else { return nothing() };
    h.update_where(move |_| Some(id), move |h: &mut Host, tx: &mut Tx| {
        // An element's path is its ancestors' keys and its own, joined by slashes.
        let Some(within) = h.tree().nodes.get(&id).map(|n| format!("/{}/", n.key)) else {
            nothing();
            return false;
        };
        tx.read_elements(move |_: &mut Host, elements: &[rune::ElementInfo], tx: &mut Tx| {
            // Nothing the view reads changes: no frame for a question.
            tx.live_only();
            let under = |[x, y, w, h]: [f32; 4]| at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h;
            // Later elements are drawn over earlier ones.
            let found = elements
                .iter()
                .rev()
                .find(|e| e.text_cut && !e.exiting && under(e.visible) && format!("/{}/", e.path).contains(&within));
            match found {
                Some(e) => emit(Event::CutText { req, text: e.text.clone(), rect: Some(e.rect) }),
                None => nothing(),
            }
        });
        false
    });
}
