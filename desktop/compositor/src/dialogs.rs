//! A window's dialogs, whichever app each is of: their order, their place, and
//! the hold of a modal one (T664; docs/proposals/foreign-dialogs.md).
//!
//! - **The parent** is the library's record of it (`xdg_toplevel.set_parent`),
//!   which foreign.rs writes too, so both ways are one here. A parent is a
//!   window on the screen: one that is not counts as none, and the dialogs of
//!   one that is hidden go to its own parent (both xdg-shell's rule). At most
//!   `PARENTS_MAX` stand above one another, so every walk here has an end.
//! - **The hold.** A window is held while a modal dialog of its own is on the
//!   screen and its app answers (`holder`). It is worked out from the scene
//!   each time and stored nowhere, so nothing that is missed can leave a
//!   window locked. A held window gets no press, scroll or hover
//!   (decorations.rs, `Part::Held`), and is never given the keyboard: what
//!   would bring it forward brings the dialog (`front_of`). One that has the
//!   keyboard keeps it while the person types there (activation.rs).
//! - **What was begun before the hold ends as it began:** a button that is
//!   down, a drag, a key. Only the window's popups close (`hold_begins`).
//! - **The order.** A window's dialogs are above it, and one that comes forward
//!   brings the whole group (`raise_group`).
//! - **The place.** Over the middle of its window, whole on the usable screen
//!   (`place_over`). A modal one moves along with its window (`along`), and
//!   comes back on the screen once the move ends (`dialogs_inside`).

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    iter::successors,
};

use smithay::{
    desktop::{PopupManager, Window},
    reexports::wayland_server::{Resource, backend::ObjectId, protocol::wl_surface::WlSurface},
    utils::{Logical, Point, Rectangle, Size},
    wayland::{
        compositor::with_states,
        shell::{
            is_valid_parent,
            xdg::{
                ToplevelSurface, XdgToplevelSurfaceData,
                dialog::{ToplevelDialogHint, XdgDialogHandler},
            },
        },
    },
};

use crate::{
    mode::{Mode, mode_of},
    state::{Comp, WinData, client_id, win_id},
};

/// The most windows above one another by their parents: dialogs of dialogs are
/// a few deep.
pub const PARENTS_MAX: usize = 32;
/// How far down and to the right a second dialog of a window is put, in
/// points, so that it does not hide the first; the cascade's own step.
const STEP: i32 = 32;
const STEPS: i32 = 8;

fn surface_of(w: &Window) -> Option<&WlSurface> {
    w.toplevel().map(|t| t.wl_surface())
}

fn parent_surface(surface: &WlSurface) -> Option<WlSurface> {
    with_states(surface, |s| s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| d.lock().unwrap().parent.clone()))
}

fn set_parent_surface(surface: &WlSurface, parent: Option<WlSurface>) {
    with_states(surface, |s| {
        if let Some(d) = s.data_map.get::<XdgToplevelSurfaceData>() {
            d.lock().unwrap().parent = parent;
        }
    });
}

/// The surfaces above one by its parents, the nearest first.
fn parents(surface: &WlSurface) -> impl Iterator<Item = WlSurface> {
    successors(parent_surface(surface), parent_surface).take(PARENTS_MAX + 1)
}

fn data(w: &Window) -> Option<&RefCell<WinData>> {
    w.user_data().get::<RefCell<WinData>>()
}

pub fn is_modal(w: &Window) -> bool {
    data(w).is_some_and(|d| d.borrow().modal)
}

fn clamp(v: i64, from: i32, room: i32, size: i32) -> i32 {
    let (lo, hi) = (from as i64, from as i64 + room as i64 - size as i64);
    v.clamp(lo, hi.max(lo)).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// A frame of `size` over the middle of `over`, `n` steps down and to the
/// right, moved as little as needed to be whole in `area`; at the area's start
/// on a side that is too long for it.
fn centered(over: Rectangle<i32, Logical>, size: Size<i32, Logical>, n: i32, area: Rectangle<i32, Logical>) -> Point<i32, Logical> {
    let at = |start: i32, len: i32, size: i32| start as i64 + (len as i64 - size as i64) / 2 + (STEP * n) as i64;
    (
        clamp(at(over.loc.x, over.size.w, size.w), area.loc.x, area.size.w, size.w),
        clamp(at(over.loc.y, over.size.h, size.h), area.loc.y, area.size.h, size.h),
    )
        .into()
}

/// The windows on the screen, bottom to top, and which of them each has as its
/// parent.
struct Tree {
    windows: Vec<Window>,
    parents: Vec<Option<usize>>,
}

impl Tree {
    fn at(&self, w: &Window) -> Option<usize> {
        self.windows.iter().rposition(|o| o == w)
    }
}

/// `i` and what is above it by its parents, up to the group's first window.
fn climb(parents: &[Option<usize>], i: usize) -> impl Iterator<Item = usize> {
    successors(Some(i), |i| parents[*i]).take(PARENTS_MAX + 1)
}

fn is_under(parents: &[Option<usize>], i: usize, of: usize) -> bool {
    climb(parents, i).any(|p| p == of)
}

/// The group of `target`, bottom to top, once `target` has come forward: each
/// window directly under its dialogs, those in the order they had, and at each
/// level the one that `target` is in on top.
fn group(parents: &[Option<usize>], target: usize) -> Vec<usize> {
    let path: Vec<usize> = climb(parents, target).collect();
    let mut dialogs = vec![Vec::new(); parents.len()];
    for (i, p) in parents.iter().enumerate() {
        if let Some(p) = p {
            dialogs[*p].push(i);
        }
    }
    for of in &mut dialogs {
        of.sort_by_key(|i| path.contains(i));
    }
    let (mut order, mut next) = (Vec::new(), vec![path[path.len() - 1]]);
    while let Some(i) = next.pop().filter(|_| order.len() < parents.len()) {
        order.push(i);
        next.extend(dialogs[i].iter().rev());
    }
    order
}

impl Comp {
    /// The window on the screen that this one is a dialog of.
    pub fn parent_of(&self, w: &Window) -> Option<Window> {
        let parent = parent_surface(surface_of(w)?)?;
        self.space.elements().find(|o| surface_of(o) == Some(&parent)).cloned()
    }

    /// The first window of its group: itself, with no parent.
    fn root_of(&self, w: &Window) -> Window {
        successors(Some(w.clone()), |w| self.parent_of(w)).take(PARENTS_MAX + 1).last().unwrap_or_else(|| w.clone())
    }

    /// Whether two windows are of one group.
    pub fn are_of_one_group(&self, a: &Window, b: &Window) -> bool {
        self.root_of(a) == self.root_of(b)
    }

    /// Whether a window is a dialog of another app's window, or a dialog of one.
    pub fn is_of_another_app(&self, w: &Window) -> bool {
        let client = client_id(w);
        surface_of(w).is_some_and(|s| parents(s).any(|p| p.client().map(|c| c.id()) != client))
    }

    /// The modal dialog that holds a window: the topmost of those on the screen
    /// whose app answers.
    pub fn holder(&self, w: &Window) -> Option<Window> {
        let surface = surface_of(w)?;
        let holds = |d: &&Window| is_modal(d) && surface_of(d).and_then(parent_surface).as_ref() == Some(surface) && self.answering(d);
        self.space.elements().rfind(holds).cloned()
    }

    /// The window that comes forward when this one would: the dialog that holds
    /// it, or the one that holds that; itself, held by none.
    pub fn front_of(&self, w: &Window) -> Window {
        successors(Some(w.clone()), |w| self.holder(w)).take(PARENTS_MAX + 1).last().unwrap_or_else(|| w.clone())
    }

    /// The person pressed on a window: it comes forward, or the dialog that
    /// holds it does, and both apps are asked whether they are there. Without
    /// the second, a dialog that hangs would be found out only by a press on
    /// the dialog itself, and its window would stay held.
    pub fn press_on(&mut self, w: &Window) {
        self.focus_window(w);
        self.ping_window(w);
        let front = self.front_of(w);
        if front != *w {
            self.ping_window(&front);
        }
    }

    fn tree(&self) -> Tree {
        Self::tree_of(self.space.elements().cloned().collect())
    }

    fn tree_of(windows: Vec<Window>) -> Tree {
        let above: Vec<Option<ObjectId>> = windows.iter().map(|w| surface_of(w).and_then(parent_surface).map(|p| p.id())).collect();
        if above.iter().all(Option::is_none) {
            return Tree { parents: vec![None; windows.len()], windows };
        }
        let at: HashMap<ObjectId, usize> = windows.iter().enumerate().filter_map(|(i, w)| Some((surface_of(w)?.id(), i))).collect();
        Tree { parents: above.into_iter().map(|p| at.get(&p?).copied()).collect(), windows }
    }

    /// A window comes to the front with its group, and it alone is the active
    /// one.
    pub fn raise_group(&mut self, window: &Window) {
        let tree = self.tree();
        let Some(target) = tree.at(window) else { return };
        let order = group(&tree.parents, target);
        // (Often they are as they should be already.)
        let first = tree.windows.len() - order.len();
        if !order.iter().copied().eq(first..tree.windows.len()) {
            for i in order {
                self.space.raise_element(&tree.windows[i], false);
            }
        }
        for w in self.space.elements() {
            w.set_activated(w == window);
        }
    }

    /// A window is put directly over its parent and the dialogs its parent has,
    /// with its own; `under`, for one with no parent: under that window and its
    /// group, so that it covers nothing of it. Nothing else changes its order.
    pub fn stack(&mut self, window: &Window, under: Option<&Window>) {
        let tree = self.tree();
        let Some(i) = tree.at(window) else { return };
        let (parents, all) = (&tree.parents, 0..tree.windows.len());
        let is_its = |j: &usize| is_under(parents, *j, i);
        let from = match parents[i] {
            Some(p) => all.clone().rfind(|j| !is_its(j) && is_under(parents, *j, p)).map_or(0, |j| j + 1),
            None => {
                let at = all.clone().rfind(|j| !is_its(j) && under.is_none_or(|u| tree.windows[*j] == *u)).unwrap_or(0);
                climb(parents, at).last().unwrap_or(at)
            }
        };
        for j in all.clone().filter(is_its).chain((from..tree.windows.len()).filter(|j| !is_its(j))) {
            self.space.raise_element(&tree.windows[j], false);
        }
    }

    /// The parent of a window was set just now, by its app or through a
    /// handle: kept only if it is on the screen and not too many are above one
    /// another. The window goes over it, if it is on the screen itself.
    fn parent_set(&mut self, w: &Window) {
        let Some(surface) = surface_of(w).cloned() else { return };
        if let Some(parent) = parent_surface(&surface) {
            let is_shown = self.space.elements().any(|o| surface_of(o) == Some(&parent));
            let above = Self::tree_of(self.space.elements().chain(self.unmapped.iter()).cloned().collect()).parents;
            let is_long = |i: usize| successors(Some(i), |i| above[*i]).nth(PARENTS_MAX + 1).is_some();
            if !is_shown {
                tracing::debug!("window {}: its parent is not on the screen: it has none", win_id(w));
                set_parent_surface(&surface, None);
            } else if (0..above.len()).any(is_long) {
                tracing::info!("window {}: more than {PARENTS_MAX} windows above one another: it has no parent", win_id(w));
                set_parent_surface(&surface, None);
            }
        }
        if let Some(parent) = self.parent_of(w) {
            let at = |of: &Window| self.space.elements().position(|o| o == of);
            if at(w).is_some_and(|i| Some(i) < at(&parent)) {
                self.stack(w, None);
            }
        }
        self.holds_now(w);
    }

    /// `xdg_toplevel.set_parent` took place.
    pub fn parent_asked(&mut self, toplevel: &ToplevelSurface) {
        let Some(w) = self.window_for_surface(toplevel.wl_surface()) else { return };
        if let Some(d) = data(&w) {
            d.borrow_mut().through = None;
        }
        self.parent_set(&w);
    }

    /// A window is put above another app's through a handle (foreign.rs):
    /// `through`, the object that did it. Not over a window that it is itself
    /// above, which neither app can know.
    pub fn put_above_through(&mut self, w: &Window, parent: &WlSurface, through: ObjectId) {
        let Some(surface) = surface_of(w) else { return };
        if !is_valid_parent(surface, parent) {
            tracing::debug!("window {}: a handle would put it above itself: nothing changes", win_id(w));
            return;
        }
        set_parent_surface(surface, Some(parent.clone()));
        if let Some(d) = data(w) {
            d.borrow_mut().through = Some(through);
        }
        self.parent_set(w);
    }

    /// Every window put above another through this object is let go.
    pub fn let_go(&mut self, through: &ObjectId) {
        for w in self.space.elements().chain(self.unmapped.iter()) {
            if let (Some(d), Some(s)) = (data(w), surface_of(w))
                && d.borrow_mut().through.take_if(|t| t == through).is_some()
            {
                set_parent_surface(s, None);
            }
        }
        // One that was held may be free.
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    /// A window left the screen: its dialogs are its parent's from now on, or
    /// nobody's.
    pub fn dialogs_move_up(&mut self, gone: &WlSurface) {
        let up = parent_surface(gone);
        let is_its = |w: &&Window| surface_of(w).and_then(parent_surface).as_ref() == Some(gone);
        let its: Vec<Window> = self.space.elements().chain(self.unmapped.iter()).filter(is_its).cloned().collect();
        for w in its {
            if let Some(s) = surface_of(&w) {
                set_parent_surface(s, up.clone());
            }
            self.holds_now(&w);
        }
    }

    /// A dialog on the screen may hold its window from now on, or no more: it
    /// was marked, has another parent, or its app answers again.
    pub fn holds_now(&mut self, dialog: &Window) {
        self.pointer_recheck = true;
        self.schedule_redraw();
        if self.space.element_location(dialog).is_some() {
            self.hold_begins(dialog);
        }
    }

    /// If a dialog holds its window, or does once it is shown: the window's
    /// popups close, with the grab of a menu. Everything else the person began
    /// there ends as it began.
    pub fn hold_begins(&mut self, dialog: &Window) {
        if !is_modal(dialog) || !self.answering(dialog) {
            return;
        }
        let Some(held) = self.parent_of(dialog) else { return };
        let Some(root) = surface_of(&held).cloned() else { return };
        let menu = self.client_grab.as_ref().filter(|g| g.popup_root.as_ref() == Some(&root)).and_then(|g| Some((g.serial, g.popup.clone()?)));
        if let Some((serial, grab)) = menu {
            self.end_menus(serial, grab);
            // A button that is down in the menu: the menu got its leave, and no
            // other window gets a release it saw no press of.
            for button in self.buttons_down.clone() {
                self.press_kept(button);
            }
        }
        let popups: Vec<_> = PopupManager::popups_for_surface(&root).map(|(p, _)| p).collect();
        for p in popups {
            let _ = PopupManager::dismiss_popup(&root, &p);
        }
        // Fingers that rest there, and a glide.
        let under = self.seat.get_pointer().and_then(|p| p.current_focus()).and_then(|s| self.window_of(&s));
        if under.as_ref() == Some(&held) {
            self.cancel_hold();
        }
    }

    /// The modal dialogs of a window, and theirs, on the screen: a window goes
    /// before its own.
    pub fn along(&self, w: &Window) -> Vec<Window> {
        let mut with: HashSet<ObjectId> = surface_of(w).map(|s| s.id()).into_iter().collect();
        let mut along = Vec::new();
        for d in self.space.elements().filter(|d| is_modal(d)) {
            if let Some(s) = surface_of(d)
                && parent_surface(s).is_some_and(|p| with.contains(&p.id()))
            {
                with.insert(s.id());
                along.push(d.clone());
            }
        }
        along
    }

    /// A window's frame on the screen: with its bar, if it has one of ours.
    pub fn whole_of(&self, w: &Window) -> Rectangle<i32, Logical> {
        let loc = self.space.element_location(w).unwrap_or_default();
        self.frame_rect(w).unwrap_or_else(|| Rectangle::new(loc, crate::shape::geometry(w).size))
    }

    /// Where a dialog's content goes, were it of `size`: over the middle of its
    /// parent, frame on frame, a step further for each other dialog that is
    /// there already. None: it has no parent.
    pub fn place_over(&self, dialog: &Window, size: Size<i32, Logical>) -> Option<Point<i32, Logical>> {
        let parent = self.parent_of(dialog)?;
        let over = match mode_of(&parent) {
            // Its content may not have the size yet.
            Mode::Fullscreen { .. } => self.output_rect(),
            Mode::Maximized => self.usable_rect(),
            Mode::Normal => self.whole_of(&parent),
        };
        let (bar, area) = (Self::bar_of(dialog), self.place_area());
        let frame = Size::from((size.w, size.h.saturating_add(bar)));
        let of_parent = |d: &&Window| *d != dialog && surface_of(d).and_then(parent_surface).as_ref() == surface_of(&parent);
        let taken: Vec<_> = self.space.elements().filter(of_parent).map(|d| self.whole_of(d).loc).collect();
        let n = (0..STEPS).find(|n| !taken.contains(&centered(over, frame, *n, area))).unwrap_or(0);
        let at = centered(over, frame, n, area);
        Some((at.x, at.y.saturating_add(bar)).into())
    }

    /// A window took another place or size by its mode or the screen: its modal
    /// dialogs that nobody moved are over its middle again.
    pub fn dialogs_again(&mut self, w: &Window) {
        for d in self.along(w) {
            if mode_of(&d) == Mode::Normal && crate::state::untouched(&d) {
                let at = self.place_again(&d);
                self.space.relocate_element(&d, at);
                self.pointer_moved = true;
            }
        }
    }

    /// A window was moved by the person, by `by`: its modal dialogs go along.
    pub fn dialogs_along(&mut self, w: &Window, by: Point<i32, Logical>) {
        if by == Point::default() {
            return;
        }
        for d in self.along(w) {
            if let Some(at) = self.space.element_location(&d).filter(|_| mode_of(&d) == Mode::Normal) {
                self.space.relocate_element(&d, Point::from((at.x.saturating_add(by.x), at.y.saturating_add(by.y))));
            }
        }
    }

    /// The move of a window ended: its modal dialogs that are not whole on the
    /// usable screen come back, by as little as needed. The window stays.
    pub fn dialogs_inside(&mut self, w: &Window) {
        let area = self.place_area();
        for d in self.along(w) {
            let Some(at) = self.space.element_location(&d).filter(|_| mode_of(&d) == Mode::Normal) else { continue };
            let f = self.whole_of(&d);
            let x = clamp(f.loc.x as i64, area.loc.x, area.size.w, f.size.w);
            let y = clamp(f.loc.y as i64, area.loc.y, area.size.h, f.size.h);
            if (x, y) != (f.loc.x, f.loc.y) {
                self.space.relocate_element(&d, Point::from((at.x + (x - f.loc.x), at.y + (y - f.loc.y))));
                self.pointer_moved = true;
            }
        }
        self.pointer_recheck = true;
    }

    /// What the control socket says of a window's dialogs.
    pub fn dialog_report(&self, w: &Window) -> serde_json::Value {
        serde_json::json!({
            "parent": self.parent_of(w).map(|p| win_id(&p)),
            "modal": is_modal(w),
            "held_by": self.holder(w).map(|d| win_id(&d)),
        })
    }
}

/// `xdg-dialog` v1. The mark is kept by window and not read from the library,
/// which keeps it by surface: there, a dialog object whose window has gone still
/// marks the next window on its surface.
impl XdgDialogHandler for Comp {
    fn dialog_hint_changed(&mut self, toplevel: ToplevelSurface, hint: ToplevelDialogHint) {
        if !toplevel.alive() {
            return;
        }
        let Some(w) = self.window_for_surface(toplevel.wl_surface()) else { return };
        if let Some(d) = data(&w) {
            d.borrow_mut().modal = hint == ToplevelDialogHint::Modal;
        }
        self.holds_now(&w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Logical> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    #[test]
    fn a_group_comes_forward_whole_and_in_order() {
        // 0: another app's; 1: a window; 2, 3: its dialogs; 4: a dialog of 2.
        let parents = [None, None, Some(1), Some(1), Some(2)];
        assert_eq!(group(&parents, 0), [0]);
        // The window itself: its dialogs as they were, each under its own.
        assert_eq!(group(&parents, 1), [1, 2, 4, 3]);
        // A dialog: over the other one.
        assert_eq!(group(&parents, 3), [1, 2, 4, 3]);
        assert_eq!(group(&parents, 2), [1, 3, 2, 4]);
        // A dialog's dialog brings the dialog too.
        assert_eq!(group(&parents, 4), [1, 3, 2, 4]);
    }

    #[test]
    fn a_group_ends_even_if_its_parents_went_round() {
        // No way leads there; the walk ends all the same.
        assert!(group(&[Some(1), Some(0)], 0).len() <= 2);
        assert_eq!(climb(&[Some(0)], 0).count(), PARENTS_MAX + 1);
    }

    #[test]
    fn a_dialog_is_over_the_middle_and_whole_on_the_screen() {
        let area = r(0, 28, 1280, 700);
        assert_eq!(centered(r(200, 100, 600, 400), (400, 200).into(), 0, area), (300, 200).into());
        assert_eq!(centered(r(200, 100, 600, 400), (400, 200).into(), 1, area), (332, 232).into());
        // Its window half off the screen, at each edge.
        assert_eq!(centered(r(-500, 100, 600, 400), (400, 200).into(), 0, area), (0, 200).into());
        assert_eq!(centered(r(1200, 100, 600, 400), (400, 200).into(), 0, area), (880, 200).into());
        assert_eq!(centered(r(200, 700, 600, 400), (400, 200).into(), 0, area), (300, 528).into());
        assert_eq!(centered(r(200, 28, 600, 40), (400, 200).into(), 0, area), (300, 28).into());
        // Too large for it: from its start.
        assert_eq!(centered(r(200, 100, 600, 400), (2000, 900).into(), 3, area), (0, 28).into());
        // The numbers' ends.
        let far = r(i32::MAX - 1, i32::MIN, i32::MAX, i32::MAX);
        assert_eq!(centered(far, (i32::MAX, i32::MAX).into(), 7, area), (0, 28).into());
    }
}
