//! A template list whose rows are put in another order by dragging (docs/drags.md, "Rows in another
//! order"; T2060). All of it is here, on the interface thread: the dragged row under the pointer and
//! the place it would go are drawn in the frame of the input, and the app hears once, at the release.
//!
//! Where it would go is `kit_core::reorder`; the gesture, the parts drawn and the edge scrolling are
//! set on the list in template.rs.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::protocol::Event;
use kit_core::reorder::{Place, Row, closed, place, taken};
use rune::{DragAutoScroll, Drag, Live, Phase, Tx};

use crate::view::Host;

/// The travel that makes a press a drag, in points: a press's own slop, so that it is one or the
/// other.
pub(crate) const THRESHOLD: f32 = 4.0;
/// How far beside the list the pointer may be and still name a place, in points: the dragged row
/// follows up and down only, and a hand drifts sideways.
const BESIDE: f32 = 40.0;
/// The opacity of the row in the place it is dragged from.
pub(crate) const LEFT_OPACITY: f32 = 0.35;

/// The list scrolls while a dragged row is held near its top or bottom, faster the nearer.
pub(crate) fn edge_scroll() -> DragAutoScroll {
    DragAutoScroll::new(28.0, 600.0).on_pointer_drag(true)
}

struct Held {
    block: String,
    /// The pointer at the press, and now, from the top of the list's content.
    press_y: f32,
    y: f32,
    is_moving: bool,
    is_inside: bool,
    /// The input of the release: the line and the copy stay until the batch that answers it.
    waiting: Option<u64>,
    copy: Live<[f32; 2]>,
    /// Where the rows make room instead of a line: how far each row, by key, has moved aside.
    aside: HashMap<String, Live<[f32; 2]>>,
}

thread_local! {
    static LISTS: RefCell<HashMap<NodeId, Held>> = RefCell::new(HashMap::new());
    static REVISION: Cell<u64> = const { Cell::new(0) };
}

/// Moves whenever what a list draws of a drag changes, but for the copy's place. A drag changes no
/// node of the tree, so what is built from the tree is reused until this moves (view.rs).
pub(crate) fn revision() -> u64 {
    REVISION.get()
}

fn redraw() {
    REVISION.set(REVISION.get() + 1);
}

/// What the list draws of a drag.
pub(crate) struct Drawn {
    pub block: String,
    /// Where the line is, from the top of the content; none when a release would change nothing
    /// for want of a place.
    pub line: Option<f32>,
    /// The dragged row's copy: its top, set as the pointer moves.
    pub copy: Live<[f32; 2]>,
}

pub(crate) enum Part {
    Own,
    Under,
}

fn rows(h: &Host, id: NodeId) -> Option<Vec<Row>> {
    h.tree().lists.get(&id)?.reorder_rows()
}

/// The place the held row would take, with what is under it closed.
fn placed(rows: &[Row], row_height: f32, held: &Held) -> Option<Place> {
    if !held.is_inside {
        return None;
    }
    place(&closed(rows, &held.block), row_height, &held.block, held.y)
}

/// The top of the dragged row's copy: it moves as far as the pointer has.
fn copy_top(rows: &[Row], row_height: f32, held: &Held) -> Option<f32> {
    let own = rows.iter().position(|r| r.block == held.block)?;
    Some(own as f32 * row_height + held.y - held.press_y)
}

pub(crate) fn input(h: &mut Host, id: NodeId, row_height: f32, d: &mut Drag, tx: &mut Tx) {
    let Some(rows) = rows(h, id) else { return };
    LISTS.with(|lists| {
        let mut lists = lists.borrow_mut();
        match d.phase {
            Phase::Down => {
                tx.live_only();
                // A press on what does not move is nothing to this.
                let Some(block) = taken(&rows, row_height, d.y) else {
                    lists.remove(&id);
                    return;
                };
                let held = Held { block: block.to_string(), press_y: d.y, y: d.y, is_moving: false, is_inside: true, waiting: None, copy: Live::new([0.0, 0.0]), aside: HashMap::new() };
                lists.insert(id, held);
                // Numbered as a drag's inputs are, so that its delay and frames are measured
                // (drags.rs).
                crate::drags::input(id, "down", d.time());
            }
            Phase::Move => {
                let Some(held) = lists.get_mut(&id).filter(|held| held.waiting.is_none()) else { return tx.live_only() };
                if !held.is_moving && d.dx.abs() <= THRESHOLD && d.dy.abs() <= THRESHOLD {
                    return tx.live_only();
                }
                let before = held.is_moving.then(|| placed(&rows, row_height, held)).flatten();
                let is_start = !held.is_moving;
                held.is_moving = true;
                held.is_inside = d.x >= -BESIDE && d.x <= d.w + BESIDE;
                held.y = d.y;
                if let Some(top) = copy_top(&rows, row_height, held) {
                    held.copy.snap([0.0, top]);
                }
                crate::drags::followed(crate::drags::input(id, "move", d.time()));
                if is_start || before != placed(&rows, row_height, held) {
                    redraw();
                } else {
                    tx.live_only();
                }
            }
            Phase::Up => {
                let Some(held) = lists.get_mut(&id).filter(|held| held.waiting.is_none()) else { return tx.live_only() };
                let n = crate::drags::input(id, "up", d.time());
                if !held.is_moving {
                    lists.remove(&id);
                    return tx.live_only();
                }
                let to = if d.cancelled() { None } else { placed(&rows, row_height, held).filter(|p| !p.is_own) };
                match to {
                    Some(to) => {
                        held.waiting = Some(n);
                        crate::emit(Event::Reorder { id, key: held.block.clone(), before: to.before, input: n });
                    }
                    None => {
                        lists.remove(&id);
                        redraw();
                    }
                }
            }
        }
    });
}

/// How far row `i`, keyed `key`, stands aside so that the room is where the dragged row would go:
/// the rows between its own place and that one move by a row. `rows` under the dragged one are
/// closed, so they are not counted.
pub(crate) fn aside(h: &Host, id: NodeId, row_height: f32, i: usize, key: &str) -> Option<Live<[f32; 2]>> {
    let rows = rows(h, id)?;
    LISTS.with(|lists| {
        let mut lists = lists.borrow_mut();
        let held = lists.get_mut(&id).filter(|held| held.is_moving)?;
        let own = rows.iter().position(|r| r.block == held.block)?;
        let under = rows.iter().filter(|r| r.block == held.block).count() - 1;
        let at = if i > own { i.saturating_sub(under) } else { i };
        let to = placed(&rows, row_height, held).map_or(own, |p| (p.at / row_height).round() as usize);
        let by = if at > own && at < to {
            -row_height
        } else if at >= to && at < own {
            row_height
        } else {
            0.0
        };
        let live = held.aside.entry(key.to_string()).or_insert_with(|| Live::new([0.0, 0.0]));
        live.set([0.0, by]);
        Some(live.clone())
    })
}

pub(crate) fn drawn(h: &Host, id: NodeId, row_height: f32) -> Option<Drawn> {
    LISTS.with(|lists| {
        let lists = lists.borrow();
        let held = lists.get(&id).filter(|held| held.is_moving)?;
        let rows = rows(h, id)?;
        // Records can change under a held row: its key decides whether it is still there.
        rows.iter().find(|r| r.block == held.block)?;
        Some(Drawn { block: held.block.clone(), line: placed(&rows, row_height, held).map(|p| p.at), copy: held.copy.clone() })
    })
}

/// What row `i` is to the drag of `block`.
pub(crate) fn part(h: &Host, id: NodeId, i: usize, block: &str) -> Option<Part> {
    let tree = h.tree();
    let data = tree.lists.get(&id)?;
    let fields = data.reorder_fields.as_ref()?;
    if data.key(i) == block {
        return Some(Part::Own);
    }
    let of = data.records.get(i)?.get(&fields.block).map(kit_core::template::text_of)?;
    (of == block).then_some(Part::Under)
}

/// The interface thread applied a batch that answers input `n`: the list is in the app's order.
pub(crate) fn answered(n: u64) {
    LISTS.with(|lists| {
        let mut lists = lists.borrow_mut();
        let count = lists.len();
        lists.retain(|_, held| held.waiting.is_none_or(|w| n < w));
        if lists.len() != count {
            redraw();
        }
    });
}

pub(crate) fn forget_deleted(gone: &[NodeId]) {
    LISTS.with(|lists| {
        let mut lists = lists.borrow_mut();
        for id in gone {
            lists.remove(id);
        }
    });
}
