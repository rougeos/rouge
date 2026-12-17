//! `group-focus-visible:` (the `group_focus_visible` state): a ring an element draws while an
//! ancestor marked `group` has focus that shows (from the keyboard). A list, a table or a
//! sidebar takes the focus as a whole, and the ring belongs on the row its keyboard is on, inside
//! the row's shape, not around the whole list (the owner, 2026-12-16). Rune draws a keyboard-only
//! ring on an element while another element, by key, has focus (`focus_ring_for`), which is this:
//! the member draws the ring for the group's key, and the group, with a child that draws its
//! ring, draws none of its own.
//!
//! Rows of a template list are built when the list scrolls them into view, outside the build of
//! the group around the list, so the list keeps the groups it was built in (`context`) and puts
//! them back around each row (`within`).
use std::cell::RefCell;

use rune::El;

#[derive(Clone)]
struct Group {
    key: String,
    /// Drawn as focused from the keyboard regardless (the `force` prop: a preview's focus).
    forced: bool,
}

thread_local! {
    /// The groups being built, innermost last.
    static BUILDING: RefCell<Vec<Group>> = const { RefCell::new(Vec::new()) };
}

/// The groups being built, for a list that builds its rows later.
#[derive(Clone, Default)]
pub struct Context(Vec<Group>);

pub fn context() -> Context {
    BUILDING.with(|b| Context(b.borrow().clone()))
}

/// Runs `f` with the groups of `cx` around it, as when the list holding them was built.
pub fn within<T>(cx: &Context, f: impl FnOnce() -> T) -> T {
    let saved = BUILDING.with(|b| std::mem::replace(&mut *b.borrow_mut(), cx.0.clone()));
    let out = f();
    BUILDING.with(|b| *b.borrow_mut() = saved);
    out
}

/// While group `key`'s children are built, their `group-focus-visible:` ring follows its focus.
pub fn enter(key: &str, forced: bool) {
    BUILDING.with(|b| b.borrow_mut().push(Group { key: key.to_string(), forced }));
}

pub fn leave() {
    BUILDING.with(|b| b.borrow_mut().pop());
}

/// A member's ring (width, offset, colour): drawn while the innermost group around it has focus
/// from the keyboard, or always when that group is forced focused. Outside a group, none.
pub fn member(e: El, width: f32, offset: f32, color: rune::Color) -> El {
    let Some(g) = BUILDING.with(|b| b.borrow().last().cloned()) else { return e };
    if g.forced {
        // A preview of keyboard focus, drawn as the forced focus ring is (view.rs).
        return e.outline(width, offset, color);
    }
    e.focus_ring_for(g.key, width, offset, color)
}
