//! `group-active:` (the `group_press` state): an element's fill and border while an ancestor
//! marked `group` is pressed, as a switch's thumb darkens while the switch is pressed (its track,
//! or the row with its label) and the track itself does not change, or a checkbox's box shows
//! the press of its row. Rune paints an element's own press without a view run but has no state
//! for an ancestor's press, so each group reports its pointer press (`on_pressing_change`, on the
//! drawing thread) and sets live colours on its members, which land in the next frame with no
//! view run and no spring. The members of a group are its descendants, at any depth: a member
//! follows every group around it. This is the press family only: nothing here follows hover.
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
pub fn member(mut e: El, id: NodeId, fill: Option<(Color, Color)>, border: Option<(Color, Color)>, forced: bool) -> El {
    let groups = BUILDING.with(|b| b.borrow().clone());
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
        for (group, _) in &groups {
            g.entry(*group).or_default().insert(id, m.clone());
        }
    });
    e
}
