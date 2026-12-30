//! What lands at once in a frame that moves (docs/protocol.md, "Motion"; T2394).
//!
//! A change lands at once or moves by the batch it came in (`Batch::animate`, `Op::Animate`), and two
//! batches can reach one frame. The renderer has one word for a whole frame, and a batch that asks for
//! motion gives it (`Tx::animated`). So in such a frame an element that a change is to land on is told so
//! itself. That holds for what is in it too, but for one that moves, which is told that.
//!
//! What was told is built again by the next commit. So only those are told that differ from what they are
//! in: of a table whose rows all land, its rows, and not each cell.
//!
//! The renderer runs the view as often as a commit needs: again when a list turns out to show more rows,
//! or a place that was read has moved, and before it, to measure. It draws what the last run built.
//!
//! In a frame where nothing asks for motion the renderer lands everything, and nothing is told here.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use kit_core::motion::{Curve, Plan};
use kit_core::tree::{Change, Node, Tree};
use kit_core::{NodeId, ROOT};
use rune::{Anim, El, Transition};

use crate::host::Host;
use crate::view::own_curve;

/// What the commit draws that the view runs for.
#[derive(Default)]
pub(crate) struct State {
    /// How each node changed.
    changes: RefCell<HashMap<NodeId, Change>>,
    /// Something moves in it, and something lands: elements are told. Not so in most.
    is_mixed: Cell<bool>,
    /// The nodes whose elements are.
    told: RefCell<HashSet<NodeId>>,
    /// What the next commit builds again, which tells nothing ([`built_again`]).
    path: RefCell<HashSet<NodeId>>,
}

/// The view of `h` begins. `is_moving`: a batch asked for motion in what this commit draws. `is_again`:
/// the view ran for the same commit before. What it drew then is gone, and what was told holds for this
/// one.
pub(crate) fn before_view(h: &Host, is_moving: bool, is_again: bool) {
    let state = &h.at_once;
    let new = h.tree_mut().take_changes(|tree, id| tree.root_of(id).is_none_or(|root| h.draws(root)));
    let mut changes = state.changes.borrow_mut();
    if is_again {
        changes.extend(new);
    } else {
        *changes = new;
    }
    let is_mixed = is_moving && changes.values().any(|c| c.lands || c.comes_at_once || c.loses_at_once);
    if !state.is_mixed.replace(is_mixed) && !is_mixed {
        return;
    }
    let (told, path) = if is_mixed {
        let told = told(&h.tree(), &changes);
        let path = built_again(&h.tree(), &changes, &told);
        (told, path)
    } else {
        Default::default()
    };
    *state.told.borrow_mut() = told;
    *state.path.borrow_mut() = path;
}

/// How node `id` changed, in a frame where that is not the same for all.
fn change(h: &Host, id: NodeId) -> Option<Change> {
    h.at_once.is_mixed.get().then(|| h.at_once.changes.borrow().get(&id).copied()).flatten()
}

/// Of what changed in a frame, the elements that are told: where what lands begins, and what moves inside
/// that.
fn told(tree: &Tree, changes: &HashMap<NodeId, Change>) -> HashSet<NodeId> {
    let is_told = |id: NodeId, c: &Change| c.loses_at_once || ((c.lands || c.moves) && is_in_one_that_lands(tree, changes, id) != Some(c.lands));
    changes.iter().filter(|(id, c)| is_told(**id, c)).map(|(id, _)| *id).collect()
}

/// Whether the element of node `id` is in one that lands, by the nearest that changed itself. None: it is
/// in what opens over the window, which is drawn in a layer of its own and takes nothing from where it is
/// in the tree.
fn is_in_one_that_lands(tree: &Tree, changes: &HashMap<NodeId, Change>, mut id: NodeId) -> Option<bool> {
    loop {
        let n = tree.nodes.get(&id).filter(|n| n.props.overlay.is_none())?;
        if n.parent == ROOT {
            return Some(false);
        }
        id = n.parent;
        if let Some(c) = changes.get(&id).filter(|c| c.lands || c.moves) {
            return Some(c.lands);
        }
    }
}

/// A node, and what it is in.
fn above(tree: &Tree, id: NodeId) -> impl Iterator<Item = NodeId> {
    std::iter::successors(Some(id), move |id| tree.nodes.get(id).map(|n| n.parent)).take_while(|id| *id != ROOT)
}

/// What is not to be kept as this commit has it: what is told; what was given no curve for what is in it to
/// follow, as the one that has it lands ([`curve`]); and all that those are in.
fn built_again(tree: &Tree, changes: &HashMap<NodeId, Change>, told: &HashSet<NodeId>) -> HashSet<NodeId> {
    let has_curve = |id: NodeId| tree.nodes.get(&id).is_some_and(|n| own_curve(n).is_some());
    let without = changes.iter().filter(|(id, c)| c.lands && has_curve(**id)).filter_map(|(id, _)| tree.nodes.get(id).map(|n| n.parent));
    // One with a curve of its own gives that.
    let without = without.filter(|id| !has_curve(*id));
    let mut all = HashSet::new();
    for id in told.iter().copied().chain(without) {
        for id in above(tree, id) {
            if !all.insert(id) {
                break;
            }
        }
    }
    all
}

/// Part of what a built subtree is kept by (view.rs).
pub(crate) fn version(h: &Host, id: NodeId) -> u64 {
    h.at_once.path.borrow().contains(&id) as u64
}

/// The curve that what is beside a node follows (`kit_core::motion::flow`), from the one it asks for: none
/// from one that lands.
pub(crate) fn curve(h: &Host, id: NodeId, n: &Node) -> Option<Curve> {
    if lands(h, id) { None } else { own_curve(n) }
}

/// Whether a change lands on the element of node `id` in the view that runs now.
pub(crate) fn lands(h: &Host, id: NodeId) -> bool {
    change(h, id).is_some_and(|c| c.lands)
}

/// The plan of the element of node `id`: one that was put there at once does not enter.
pub(crate) fn plan(h: &Host, id: NodeId, mut plan: Plan) -> Plan {
    if change(h, id).is_some_and(|c| c.comes_at_once) {
        plan.enter = None;
        plan.enter_delay = 0.0;
    }
    plan
}

/// `e`, the element of node `id`, told what lands on it, or that it moves in one that something does.
pub(crate) fn element(h: &Host, id: NodeId, mut e: El) -> El {
    if !h.at_once.told.borrow().contains(&id) {
        return e;
    }
    let Some(c) = change(h, id) else { return e };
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
        let mut told: Vec<_> = told(&tree, &changes).into_iter().map(|id| (id, changes[&id].lands)).collect();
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
        // Of what lands in something that lands, only the outermost; with one that moves between them,
        // each is told its own.
        assert_eq!(told_of(r#"["u",1,{"label":"a"}],["u",2,{"label":"a"}],["u",3,{"label":"a"}],["an",true],["u",4,{"label":"a"}]"#), [(1, true)]);
        assert_eq!(told_of(r#"["u",1,{"label":"a"}],["u",3,{"label":"a"}],["an",true],["u",2,{"label":"a"}]"#), [(1, true), (2, false), (3, true)]);
    }

    #[test]
    fn what_opens_over_the_window_is_told_its_own() {
        let mut tree = tree();
        apply(&mut tree, r#"["u",2,{"overlay":{"anchor":"n1"}}]"#);
        tree.take_changes(|_, _| true);
        let mut told_of = |ops: &str| {
            // As each batch says for itself (host.rs).
            tree.animate(false);
            apply(&mut tree, ops);
            let changes = tree.take_changes(|_, _| true);
            let mut told: Vec<_> = told(&tree, &changes).into_iter().collect();
            told.sort();
            told
        };
        // 2 opens over the window, from in 1.
        assert_eq!(told_of(r#"["u",1,{"label":"a"}],["u",2,{"label":"a"}],["u",3,{"label":"a"}],["an",true],["u",4,{"label":"a"}]"#), [1, 2]);
        assert_eq!(told_of(r#"["u",1,{"label":"b"}],["u",3,{"label":"b"}],["an",true],["u",4,{"label":"b"}]"#), [1, 3]);
    }

    fn built_again_of(ops: &str) -> Vec<NodeId> {
        let mut tree = tree();
        apply(&mut tree, ops);
        let changes = tree.take_changes(|_, _| true);
        let mut all: Vec<_> = built_again(&tree, &changes, &told(&tree, &changes)).into_iter().collect();
        all.sort();
        all
    }

    #[test]
    fn what_holds_a_told_element_is_built_again() {
        assert_eq!(built_again_of(r#"["u",3,{"label":"a"}],["an",true],["u",4,{"label":"a"}]"#), [1, 2, 3]);
        // Of what lands in one that lands, nothing more.
        assert_eq!(built_again_of(r#"["u",1,{"label":"a"}],["u",3,{"label":"a"}],["an",true],["u",4,{"label":"a"}]"#), [1]);
    }

    #[test]
    fn what_was_given_no_curve_to_follow_is_built_again() {
        // 3 has a curve, which what is beside it in 2 follows, but not while it lands. Only 1 is told.
        assert_eq!(built_again_of(r#"["u",1,{"label":"a"}],["u",3,{"spring":[0.5,0]}],["an",true],["u",4,{"label":"a"}]"#), [1, 2]);
        // 2 has its own, and gives that.
        assert_eq!(built_again_of(r#"["u",1,{"label":"a"}],["u",2,{"spring":[0.5,0]}],["u",3,{"spring":[0.5,0]}],["an",true],["u",4,{"label":"a"}]"#), [1]);
    }
}
