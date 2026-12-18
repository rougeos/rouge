//! `group-active:` (the `group_press` state): an element's fill and border while an ancestor
//! marked `group` is pressed, as a switch's thumb darkens while the switch is pressed (its track,
//! or the row with its label) and the track itself does not change, or a checkbox's box shows
//! the press of its row. Rune paints an element's own press without a view run but has no state
//! for an ancestor's press, so each group reports its pointer press (`on_pressing_change`, on the
//! drawing thread) and sets live colours on its members, which land in the next frame with no
//! view run and no spring. The members of a group are its descendants, at any depth: a member
//! follows every group around it. This is the press family only: nothing here follows hover.
//!
//! `adjacent-active:` (the `adjacent_press` state) is the same press seen from beside: an element
//! follows the groups just before and just after it among its parent's children (immediate
//! neighbours only, not their descendants' groups), as the separator between two joined buttons
//! hides while either button is pressed. Its view registers it with those siblings
//! (`neighbours`, `adjacent`), and their press sets its live colours as a group's sets its
//! members'.
//!
//! Space held on a focused group reports a press too, from the key going down to its coming up
//! (the renderer's keyboard press, patches/rune/README.md), so a switch, a checkbox or a radio
//! shows a press from the keyboard as from the pointer. Not covered: an element's own pressed
//! look (`active:`, painted by the renderer from the pointer only).
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use kit_core::NodeId;
use rune::{Color, El, Live, Tx};

use crate::view::Host;

/// One live colour: what it shows at rest and while pressed.
struct Paint {
    live: Live<Color>,
    rest: Color,
    pressed: Color,
}

struct Member {
    fill: Option<Paint>,
    border: Option<Paint>,
}

thread_local! {
    /// The groups being built, innermost last, with whether each is forced pressed.
    static BUILDING: RefCell<Vec<(NodeId, bool)>> = const { RefCell::new(Vec::new()) };
    /// Each group's members by node. A member rebuilt replaces its entry; one built from a cache
    /// keeps the entry it registered then (its element holds the same live values).
    static GROUPS: RefCell<HashMap<NodeId, HashMap<NodeId, Rc<Member>>>> = RefCell::new(HashMap::new());
    /// The groups pressed now. A member built while its group is pressed starts pressed: Space
    /// presses a control on key down, so the app redraws it (a switch turned on) while the key is
    /// still held, and the rebuilt thumb must keep showing the press.
    static PRESSED: RefCell<std::collections::HashSet<NodeId>> = RefCell::new(std::collections::HashSet::new());
}

/// Group `id` reports its pointer press to its members.
pub fn group(e: El, id: NodeId) -> El {
    e.on_pressing_change(move |_h: &mut Host, on: bool, tx: &mut Tx| {
        PRESSED.with(|p| {
            let mut p = p.borrow_mut();
            if on { p.insert(id); } else { p.remove(&id); }
        });
        GROUPS.with(|g| {
            if let Some(m) = g.borrow().get(&id) {
                for x in m.values() {
                    for p in [&x.fill, &x.border].into_iter().flatten() {
                        p.live.set(if on { p.pressed } else { p.rest });
                    }
                }
            }
        });
        tx.live_only();
    })
}

/// While group `id`'s children are built, they register with it. `forced`: drawn pressed
/// regardless (the `force` prop: a preview's or a snapshot's pressed column).
pub fn enter(id: NodeId, forced: bool) {
    BUILDING.with(|b| b.borrow_mut().push((id, forced)));
}

pub fn leave() {
    BUILDING.with(|b| b.borrow_mut().pop());
}

/// Member `id` of the groups being built: its fill and border (each `(rest, pressed)`) show
/// the pressed colour while any of them is pressed, or always when a group or the member itself
/// is forced pressed. Outside a group the element keeps its rest colours.
pub fn member(e: El, id: NodeId, fill: Option<(Color, Color)>, border: Option<(Color, Color)>, forced: bool) -> El {
    let groups = BUILDING.with(|b| b.borrow().clone());
    register(e, id, &groups, fill, border, forced)
}

/// Element `id` beside the groups `groups` (`adjacent-active:`; each `(group, forced pressed)`,
/// from `neighbours`): as `member`, following those groups instead of the ones around it.
pub fn adjacent(e: El, id: NodeId, groups: &[(NodeId, bool)], fill: Option<(Color, Color)>, border: Option<(Color, Color)>, forced: bool) -> El {
    register(e, id, groups, fill, border, forced)
}

/// The groups beside `id` among its parent's children `siblings`, in order: the one just before
/// and the one just after, each only if `is_group` says it is a group.
pub fn neighbours(siblings: &[NodeId], id: NodeId, is_group: impl Fn(NodeId) -> bool) -> Vec<NodeId> {
    let Some(i) = siblings.iter().position(|&s| s == id) else { return Vec::new() };
    let before = i.checked_sub(1).map(|j| siblings[j]);
    let after = siblings.get(i + 1).copied();
    [before, after].into_iter().flatten().filter(|&s| is_group(s)).collect()
}

/// Registers `id`'s live fill and border with `groups`; outside any it keeps its rest colours.
fn register(mut e: El, id: NodeId, groups: &[(NodeId, bool)], fill: Option<(Color, Color)>, border: Option<(Color, Color)>, forced: bool) -> El {
    if groups.is_empty() {
        return e;
    }
    let forced = forced || groups.iter().any(|g| g.1);
    let held = PRESSED.with(|p| { let p = p.borrow(); groups.iter().any(|g| p.contains(&g.0)) });
    let paint = |(rest, pressed): (Color, Color)| {
        let rest = if forced { pressed } else { rest };
        Paint { live: Live::new(if held { pressed } else { rest }), rest, pressed }
    };
    let m = Member { fill: fill.map(paint), border: border.map(paint) };
    if let Some(p) = &m.fill {
        e = e.fill(if held { p.pressed } else { p.rest }).live_fill(&p.live);
    }
    if let Some(p) = &m.border {
        e = e.live_border(&p.live);
    }
    let m = Rc::new(m);
    GROUPS.with(|g| {
        let mut g = g.borrow_mut();
        for (group, _) in groups {
            g.entry(*group).or_default().insert(id, m.clone());
        }
    });
    e
}

#[cfg(test)]
mod tests {
    use super::neighbours;

    #[test]
    fn neighbours_are_the_immediate_sibling_groups() {
        // A row of joined buttons: groups 1, 3, 5 with separators 2 and 4 between them.
        let row = [1, 2, 3, 4, 5];
        let group = |id| id % 2 == 1;
        assert_eq!(neighbours(&row, 2, group), vec![1, 3]);
        assert_eq!(neighbours(&row, 4, group), vec![3, 5]);
        // Not farther: the separator after 3 does not follow 1.
        assert!(!neighbours(&row, 4, group).contains(&1));
        // The ends have one side; a non-group neighbour does not count.
        assert_eq!(neighbours(&row, 1, |_| true), vec![2]);
        assert_eq!(neighbours(&row, 5, |_| true), vec![4]);
        assert_eq!(neighbours(&row, 3, |_| false), Vec::<u32>::new());
        // Alone, or not among them.
        assert!(neighbours(&[7], 7, |_| true).is_empty());
        assert!(neighbours(&row, 9, |_| true).is_empty());
    }
}
