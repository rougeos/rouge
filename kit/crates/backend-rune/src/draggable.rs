//! Elements the user drags (`draggable`, docs/drags.md; D233), drawn ahead of the app.
//!
//! The app places a dragged element, as it places anything: it is told each place the constraints
//! give and its commit comes back a trip later. Meanwhile the element is drawn here, in the frame
//! of the input, at the app's latest placement plus the part the app has not answered yet
//! (`kit_core::drag::Dragging`). The batch that answers an input names it (`Batch::input`,
//! drags.rs), and [`answered`] runs where that batch is applied, in the frame that shows its
//! layout.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use kit_core::NodeId;
use kit_core::drag::{Draggable, Dragging, Press, toward_end};
use kit_core::protocol::Event;
use kit_core::tree::Node;
use rune::{Drag, Live, Phase};
use serde_json::{Value, json};

use crate::host::Slot;
use crate::live::shared;

struct Element {
    declared: Draggable,
    key: String,
    parent: NodeId,
    /// The window or the surface that draws it.
    slot: Option<Slot>,
    offset: Live<[f32; 2]>,
    dragging: Dragging,
    is_rtl: bool,
}

impl Element {
    /// Draws it, and sets what it drives, where the drag stands now.
    fn show(&self) {
        let offset = self.dragging.offset();
        self.offset.snap(toward_end(offset, self.is_rtl));
        if let Some((name, v)) = self.declared.driven(offset) {
            shared().set_value(name, v, true);
        }
    }
}

static ELEMENTS: std::sync::LazyLock<Mutex<HashMap<NodeId, Element>>> = std::sync::LazyLock::new(Default::default);

fn elements() -> MutexGuard<'static, HashMap<NodeId, Element>> {
    ELEMENTS.lock().unwrap()
}

/// A batch gave, changed or took away `node`'s declaration.
pub(crate) fn declared(id: NodeId, node: Option<&Node>) {
    let mut all = elements();
    let Some((node, declared)) = node.and_then(|n| Some((n, n.props.draggable.clone()?))) else {
        if let Some(e) = all.remove(&id) {
            e.offset.snap([0.0, 0.0]);
        }
        return;
    };
    let e = all.entry(id).or_insert_with(|| Element {
        declared: Draggable::default(),
        key: String::new(),
        parent: node.parent,
        slot: None,
        offset: shared().offset(id),
        dragging: Dragging::default(),
        is_rtl: false,
    });
    e.declared = declared;
    e.key = node.key.clone();
    e.show();
}

pub(crate) fn forget_deleted(gone: &[NodeId]) {
    let mut all = elements();
    if !all.is_empty() {
        for id in gone {
            all.remove(id);
        }
    }
}

/// The element is built in `slot`, in `parent`: the offset it is drawn at. Not smoothed: it is where the
/// pointer is. None in a picture's tree, where nothing is dragged.
pub(crate) fn built(slot: Slot, id: NodeId, parent: NodeId) -> Option<Live<[f32; 2]>> {
    let mut all = elements();
    let e = all.get_mut(&id)?;
    e.parent = parent;
    e.slot = Some(slot);
    Some(e.offset.clone())
}

fn rect(id: NodeId) -> Option<[f32; 4]> {
    shared().rects.get(&id).map(|l| l.get())
}

/// Input `n` of a drag on `handle`: the element is drawn where its constraints put it, in this
/// frame. What the app is told, or nothing when no press holds the element.
pub(crate) fn input(id: NodeId, handle: NodeId, phase: &'static str, n: u64, d: &Drag) -> Option<Event> {
    let mut all = elements();
    let e = all.get_mut(&id)?;
    let canceled = d.phase == Phase::Up && d.cancelled();
    let travel = toward_end([d.dx, d.dy], e.is_rtl);
    let constraints = &e.declared.constraints;
    let placed = match d.phase {
        Phase::Down => {
            let (element, parent, at) = (rect(id)?, rect(e.parent)?, rect(handle)?);
            e.is_rtl = d.direction() == rune::Direction::Rtl;
            let press = Press::from_drawn(element, parent, [at[0] + d.x, at[1] + d.y], e.is_rtl);
            e.dragging.press(n, constraints, e.declared.grab, press)
        }
        Phase::Move => e.dragging.travel(n, constraints, travel)?,
        Phase::Up if canceled => e.dragging.cancel(n)?,
        Phase::Up => e.dragging.release(n, constraints, travel)?,
    };
    e.show();
    let (element, parent) = (rect(id)?, rect(e.parent)?);
    drop(all);
    crate::drags::followed(n);
    Some(Event::Drag { id, phase, placed, room: [parent[2] - element[2], parent[3] - element[3]], canceled, input: n })
}

/// The interface thread applied a batch that answers input `n`, in the frame that shows its
/// layout.
pub(crate) fn answered(n: u64) {
    for e in elements().values_mut().filter(|e| e.dragging.is_waiting()) {
        e.dragging.answered(n);
        e.show();
    }
}

/// What the inspect interface's `drawn` adds for a draggable element (by `id` or key), in the window
/// `slot` when one is given: another window may have one of the same name.
pub(crate) fn dragging(key: &str, slot: Option<Slot>) -> Option<Value> {
    let all = elements();
    let e = all.values().find(|e| e.key == key && (slot.is_none() || e.slot == slot))?;
    Some(json!({ "offset": e.offset.get(), "held": e.dragging.is_held() }))
}
