//! The drag that this program's own nodes started and have not heard the end of (`onOfferStart`,
//! `onOfferEnd`; T2903). Only the program that offers hears of it.
//!
//! A computer has one drag at a time, so there is one at most here: a drag that begins ends what was
//! still open. The renderer drops an end whose element has gone, and nothing may stay open for that.

use std::sync::Mutex;

use kit_core::NodeId;
use kit_core::props::Offer;
use kit_core::protocol::{Event, listen};
use kit_core::template::ListData;
use kit_core::tree::Tree;

use crate::host::Host;
use crate::{emit, template};

/// The drag that has begun: its number, the node that listens (a view, or a template list), and the
/// row it was begun on, for a list's.
struct Open {
    drag: u32,
    id: NodeId,
    row: Option<Row>,
    /// The renderer has come to the drag's start in its order of events. An end that comes before
    /// that is an earlier drag's.
    is_started: bool,
}

/// A list's row: its key, and where its record stood when last looked for.
struct Row {
    key: String,
    index: usize,
}

struct Drags {
    last: u32,
    open: Option<Open>,
}

static DRAGS: Mutex<Drags> = Mutex::new(Drags { last: 0, open: None });

/// The node that listens for the drags of the element `id`, and the row's key for a row's.
fn heard_by(id: NodeId) -> (NodeId, Option<String>) {
    template::row_of(id).map_or((id, None), |(list, key)| (list, Some(key)))
}

/// Where the record keyed `key` stands: at `near` as a rule, which costs one key; else they are all
/// read.
fn place_of(data: &ListData, key: &str, near: usize) -> Option<usize> {
    let is_it = |i: usize| data.key(i) == key;
    (near < data.records.len() && is_it(near)).then_some(near).or_else(|| (0..data.records.len()).find(|&i| is_it(i)))
}

/// A drag from the element `id` is about to carry `offer`. Said before the system is asked for the
/// drag, so before any receiver can have what it carries.
pub(crate) fn began(h: &Host, id: NodeId, offer: &Offer) {
    // Whether or not this node listens: an earlier drag is over once another begins.
    let over = DRAGS.lock().unwrap().open.take();
    if let Some(o) = over {
        emit(Event::OfferEnd { id: o.id, drag: o.drag, is_dropped: false });
    }
    let (id, key) = heard_by(id);
    let tree = h.tree();
    if !tree.nodes.get(&id).is_some_and(|n| n.props.listens(listen::OFFER_DRAG)) {
        return;
    }
    let row = key.map(|key| {
        let index = tree.lists.get(&id).and_then(|data| place_of(data, &key, 0)).unwrap_or(0);
        Row { key, index }
    });
    drop(tree);
    let drag = {
        let mut drags = DRAGS.lock().unwrap();
        drags.last += 1;
        let drag = drags.last;
        drags.open = Some(Open { drag, id, row, is_started: false });
        drag
    };
    let files = offer.files.iter().map(|path| path.into()).collect();
    emit(Event::OfferStart { id, drag, files, text: offer.text.clone() });
}

/// Whether the open drag is the one from the element `id`.
fn is_of(open: &Open, id: NodeId) -> bool {
    let (id, key) = heard_by(id);
    open.id == id && open.row.as_ref().map(|row| &row.key) == key.as_ref()
}

/// The renderer is at the start of the drag from the element `id`: every earlier drag's end has been
/// heard by now, or will not be.
pub(crate) fn started(id: NodeId) {
    if let Some(open) = DRAGS.lock().unwrap().open.as_mut().filter(|open| is_of(open, id)) {
        open.is_started = true;
    }
}

/// The drag from the element `id` ended.
pub(crate) fn ended(id: NodeId, is_dropped: bool) {
    let over = DRAGS.lock().unwrap().open.take_if(|open| open.is_started && is_of(open, id));
    if let Some(o) = over {
        emit(Event::OfferEnd { id: o.id, drag: o.drag, is_dropped });
    }
}

/// The end that will not be heard after a batch: the node is gone, or its row is, and with it the
/// element that the renderer would tell. It is said as canceled.
pub(crate) fn lost(tree: &Tree) -> Option<Event> {
    let mut drags = DRAGS.lock().unwrap();
    let open = drags.open.as_mut()?;
    let id = open.id;
    let is_there = tree.is_shown(id)
        && open.row.as_mut().is_none_or(|row| {
            let index = tree.lists.get(&id).and_then(|data| place_of(data, &row.key, row.index));
            row.index = index.unwrap_or(row.index);
            index.is_some()
        });
    if is_there {
        return None;
    }
    drags.open.take().map(|o| Event::OfferEnd { id, drag: o.drag, is_dropped: false })
}
