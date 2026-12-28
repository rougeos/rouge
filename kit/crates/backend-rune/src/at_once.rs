//! What lands at once in a frame that moves (docs/protocol.md, "Motion"; T2394).
//!
//! A change lands at once or moves by the batch it came in (`Batch::animate`, `Op::Animate`), and two
//! batches can reach one frame. The renderer has one word for a whole frame, and a batch that asks for
//! motion gives it (`Tx::animated`). So in such a frame each element that a change is to land on is told
//! so itself, with what is in it, and one inside it that moves is told that.
//!
//! In a frame where nothing asks for motion the renderer lands everything, and nothing is told here.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use kit_core::motion::{Curve, Plan};
use kit_core::tree::{Change, Node, Tree};
use kit_core::{NodeId, ROOT};
use rune::{Anim, El, Transition};

use crate::host::Host;

/// What the view that runs now is told, of the elements it draws. Empty in most.
#[derive(Default)]
pub(crate) struct State {
    changes: RefCell<HashMap<NodeId, Change>>,
    /// Those elements, and what they are in: built again by the next view, which tells them nothing.
    path: RefCell<HashSet<NodeId>>,
    is_mixed: Cell<bool>,
}

/// The view of `h` begins. `is_moving`: a batch asked for motion since the last one.
pub(crate) fn before_view(h: &Host, is_moving: bool) {
    let changes = h.tree_mut().take_changes(|tree, id| tree.root_of(id).is_none_or(|root| h.draws(root)));
    let is_mixed = is_moving && changes.values().any(|c| c.lands || c.comes_at_once || c.loses_at_once);
    if !is_mixed && !h.at_once.is_mixed.get() {
        return;
    }
    h.at_once.is_mixed.set(is_mixed);
    let changes = if is_mixed { told(&h.tree(), &changes) } else { HashMap::new() };
    *h.at_once.path.borrow_mut() = path(&h.tree(), changes.keys());
    *h.at_once.changes.borrow_mut() = changes;
}

/// Of the changes of a frame, those an element is told of: what lands, and what moves inside that.
fn told(tree: &Tree, changes: &HashMap<NodeId, Change>) -> HashMap<NodeId, Change> {
    let is_in_one = |id: NodeId| above(tree, id).skip(1).any(|id| changes.get(&id).is_some_and(|c| c.lands));
    let is_told = |id: NodeId, c: &Change| c.lands || c.comes_at_once || c.loses_at_once || (c.moves && is_in_one(id));
    changes.iter().filter(|(id, c)| is_told(**id, c)).map(|(id, c)| (*id, *c)).collect()
}

/// A node, and what it is in.
fn above(tree: &Tree, id: NodeId) -> impl Iterator<Item = NodeId> {
    std::iter::successors(Some(id), move |id| tree.nodes.get(id).map(|n| n.parent)).take_while(|id| *id != ROOT)
}

fn path<'a>(tree: &Tree, ids: impl Iterator<Item = &'a NodeId>) -> HashSet<NodeId> {
    let mut path = HashSet::new();
    for id in ids {
        for id in above(tree, *id) {
            if !path.insert(id) {
                break;
            }
        }
    }
    path
}

/// Part of what a built subtree is kept by (view.rs).
pub(crate) fn version(h: &Host, id: NodeId) -> u64 {
    h.at_once.path.borrow().contains(&id) as u64
}

/// The curve that what is beside a node follows (`kit_core::motion::flow`), from the one it asks for: none
/// from one that lands.
pub(crate) fn curve(h: &Host, id: NodeId, n: &Node, own: impl Fn(&Node) -> Option<Curve>) -> Option<Curve> {
    if h.at_once.changes.borrow().get(&id).is_some_and(|c| c.lands) { None } else { own(n) }
}

/// Whether a change lands on the element of node `id` in the view that runs now.
pub(crate) fn lands(h: &Host, id: NodeId) -> bool {
    h.at_once.changes.borrow().get(&id).is_some_and(|c| c.lands)
}

/// The plan of the element of node `id`: one that was put there at once does not enter.
pub(crate) fn plan(h: &Host, id: NodeId, mut plan: Plan) -> Plan {
    if h.at_once.changes.borrow().get(&id).is_some_and(|c| c.comes_at_once) {
        plan.enter = None;
        plan.enter_delay = 0.0;
    }
    plan
}

/// `e`, the element of node `id`, told what lands on it, or that it moves in one that something does.
pub(crate) fn element(h: &Host, id: NodeId, mut e: El) -> El {
    let changes = h.at_once.changes.borrow();
    let Some(c) = changes.get(&id) else { return e };
    if c.lands {
        e = e.instant_changes();
    } else if c.moves {
        e = e.animated_changes();
    }
    if c.loses_at_once {
        e = e.child_exit(Transition::none()).child_exit_motion(Anim::INSTANT);
    }
    e
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two views at the top, 1 and 4; 2 is in 1 and 3 in 2.
    fn tree() -> Tree {
        let mut tree = Tree::default();
        apply(&mut tree, r#"["c",1,"view",{}],["c",2,"view",{}],["c",3,"view",{}],["c",4,"view",{}],["a",2,3,0],["a",1,2,0],["a",0,1,0],["a",0,4,0]"#);
        tree.take_changes(|_, _| true);
        tree
    }

    fn apply(tree: &mut Tree, ops: &str) {
        for op in kit_core::protocol::decode_batch(&format!(r#"{{"ops": [{ops}]}}"#)).unwrap().ops {
            tree.apply(op).unwrap();
        }
    }

    fn told_of(ops: &str) -> Vec<(NodeId, bool)> {
        let mut tree = tree();
        apply(&mut tree, ops);
        let changes = tree.take_changes(|_, _| true);
        let mut told: Vec<_> = told(&tree, &changes).into_iter().map(|(id, c)| (id, c.lands)).collect();
        told.sort();
        told
    }

    #[test]
    fn what_lands_is_told_and_what_moves_only_inside_it() {
        // 1 lands; 3, in it, moves, and 4, beside it, moves with nothing to be told.
        assert_eq!(told_of(r#"["an",true],["u",3,{"label":"a"}],["u",4,{"label":"a"}],["an",false],["u",1,{"label":"a"}]"#), [(1, true), (3, false)]);
        // What holds something that lands is not told.
        assert_eq!(told_of(r#"["an",true],["u",1,{"label":"a"}],["an",false],["u",3,{"label":"a"}]"#), [(3, true)]);
        assert_eq!(told_of(r#"["an",true],["u",1,{"label":"a"}],["u",3,{"label":"a"}]"#), []);
    }

    #[test]
    fn what_holds_a_told_element_is_built_again() {
        let mut held: Vec<_> = path(&tree(), [3].iter()).into_iter().collect();
        held.sort();
        assert_eq!(held, [1, 2, 3]);
    }
}
