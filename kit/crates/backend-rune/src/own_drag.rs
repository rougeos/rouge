//! The drags that this program's own nodes started and have not heard the end of (`onOfferStart`,
//! `onOfferEnd`; T2903). Only the program that offers hears of them.

use std::sync::Mutex;

use kit_core::NodeId;
use kit_core::props::Offer;
use kit_core::protocol::{Event, listen};
use kit_core::tree::Tree;

use crate::host::Host;
use crate::{emit, template};

/// A drag that has begun: its number, the node that listens (a view, or a template list), and the
/// key of the row it was begun on, for a list's.
struct Open {
    drag: u32,
    id: NodeId,
    key: Option<String>,
}

#[derive(Default)]
struct Drags {
    last: u32,
    open: Vec<Open>,
}

static DRAGS: Mutex<Drags> = Mutex::new(Drags { last: 0, open: Vec::new() });

/// The node that listens for the drags of the element `id`, and the row's key for a row's.
fn heard_by(id: NodeId) -> (NodeId, Option<String>) {
    template::row_of(id).map_or((id, None), |(list, key)| (list, Some(key)))
}

/// A drag from the element `id` is about to carry `offer`. Said before the system is asked for the
/// drag, so before any receiver can have what it carries.
pub(crate) fn began(h: &Host, id: NodeId, offer: &Offer) {
    let (id, key) = heard_by(id);
    if !h.tree().nodes.get(&id).is_some_and(|n| n.props.listens(listen::OFFER_DRAG)) {
        return;
    }
    let drag = {
        let mut drags = DRAGS.lock().unwrap();
        drags.last += 1;
        let drag = drags.last;
        drags.open.push(Open { drag, id, key });
        drag
    };
    let files = offer.files.iter().map(|path| path.into()).collect();
    emit(Event::OfferStart { id, drag, files, text: offer.text.clone() });
}

/// The drag from the element `id` ended.
pub(crate) fn ended(id: NodeId, is_dropped: bool) {
    let (id, key) = heard_by(id);
    let drag = {
        let mut drags = DRAGS.lock().unwrap();
        let at = drags.open.iter().position(|o| o.id == id && o.key == key);
        at.map(|at| drags.open.remove(at).drag)
    };
    if let Some(drag) = drag {
        emit(Event::OfferEnd { id, drag, is_dropped });
    }
}

/// The ends that will not be heard after a batch: the node is gone, or its row is, and with it the
/// element that the renderer would tell. Each is said as canceled, so that nothing stays live.
pub(crate) fn lost(tree: &Tree) -> Vec<Event> {
    let mut drags = DRAGS.lock().unwrap();
    let mut said = Vec::new();
    drags.open.retain(|o| {
        let is_there = tree.root_of(o.id).is_some()
            && o.key.as_ref().is_none_or(|key| {
                tree.lists.get(&o.id).is_some_and(|data| (0..data.records.len()).any(|i| data.key(i) == *key))
            });
        if !is_there {
            said.push(Event::OfferEnd { id: o.id, drag: o.drag, is_dropped: false });
        }
        is_there
    });
    said
}
