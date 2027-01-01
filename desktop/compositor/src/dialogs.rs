//! A window's dialogs, whichever app each is of: their order, their place, and
//! the hold of a modal one (T664; docs/proposals/foreign-dialogs.md).
//!
//! **The hold:** a window is held while a modal dialog of its own is on the
//! screen and its app answers (`holder`). It is worked out from the scene each
//! time and stored nowhere, so nothing that is missed can leave a window locked.
//! A held window gets no press, scroll or hover (decorations.rs, `Part::Held`),
//! and is never given the keyboard: what would bring it forward brings the
//! dialog (`front_of`). What was begun before ends as it began.
//!
//! Seven rules, each in one place:
//!
//! 1. **The keyboard** (activation.rs, `opens_in_front`). A new window takes it
//!    from a window that it is a dialog of, never from one that only has the
//!    same parent; and once another app's dialog has taken it, no earlier press
//!    asks for a window (`takes_keyboard`). So an app's own window never takes it
//!    by itself from another app's dialog. A dialog that is given it back, after a
//!    menu or the launcher, does not take it: that ends no press. Nor does one
//!    that takes it while an app opens, as nobody had it (opening.rs): the last
//!    press is the shell's then, for that app's window, which still comes.
//! 2. **The order** (`Order`). A window's dialogs are above it, and one that
//!    comes forward brings the whole group. Of the dialogs of one window, those
//!    that a handle put there are above those of the app itself.
//! 3. **The parent** (`set_over`), with the use of a handle that put it there,
//!    if one did: they come and go together. A parent is on the screen: one that
//!    is not counts as none, and a hidden window's own dialogs go to its parent
//!    (both xdg-shell's rule); one that a handle put there gets none, as that
//!    handle was of that window alone. At most `PARENTS_MAX` stand above one
//!    another, so every walk here has an end.
//! 4. **The beginning of a hold** (`hold_begins`), whatever began it: the
//!    dialog's app is asked whether it is there, the dialog is put whole on the
//!    screen, the window's popups close, and the dialog gets the keyboard if the
//!    window has it, unless the person types there. While an app opens, nobody
//!    gets it: the dialog does once it is given back to its window (opening.rs).
//! 5. **The size to go by** (`frame_meant`): a dialog is placed over the frame
//!    that its window was last asked to have.
//! 6. **A group is what stands together.** Where a window of another group is
//!    between, what is under that one does not count (`slot`, `stand_together`).
//! 7. **A size its app takes** (`window_sized`, T2309, T3070): a dialog that
//!    takes another size keeps its top edge and its horizontal middle, as a
//!    save panel does that opens out; any other window keeps its top left
//!    corner. One that was whole on its screen stays whole.

use std::{
    cell::RefCell,
    collections::HashMap,
    iter::{once, successors},
    ops::Range,
};

use smithay::{
    desktop::{PopupManager, Window},
    input::pointer::PointerHandle,
    reexports::wayland_server::{backend::ObjectId, protocol::wl_surface::WlSurface},
    utils::{Logical, Point, Rectangle, Size},
    wayland::{
        compositor::with_states,
        shell::xdg::{
            ToplevelSurface, XdgToplevelSurfaceData,
            dialog::{ToplevelDialogHint, XdgDialogHandler},
        },
    },
};

use crate::{
    activation::{InFront, Refusal},
    grabs::MoveGrab,
    mode::{Mode, mode_of},
    state::{Comp, WinData, client_id, win_id},
};

/// The most windows above one another by their parents: dialogs of dialogs are
/// a few deep.
pub const PARENTS_MAX: usize = 32;
/// How far down and to the right a second dialog of a window is put, in
/// points, so that it does not hide the first; the cascade's own step.
const STEP: i32 = 32;
const STEPS: usize = 8;

/// What a window is a dialog of.
#[derive(Clone)]
pub struct Over {
    window: Window,
    /// The use of a handle that put it there (foreign.rs); none: its own app.
    through: Option<ObjectId>,
}

fn surface_of(w: &Window) -> Option<&WlSurface> {
    w.toplevel().map(|t| t.wl_surface())
}

fn data(w: &Window) -> Option<&RefCell<WinData>> {
    w.user_data().get::<RefCell<WinData>>()
}

fn is_shown(w: &Window) -> bool {
    data(w).is_some_and(|d| d.borrow().mapped)
}

pub fn is_modal(w: &Window) -> bool {
    data(w).is_some_and(|d| d.borrow().modal)
}

/// The window on the screen that this one is a dialog of.
pub fn parent_of(w: &Window) -> Option<Window> {
    data(w)?.borrow().over.as_ref().map(|o| o.window.clone())
}

/// The windows that this one is above by its parents, the nearest first.
pub fn parents(w: &Window) -> impl Iterator<Item = Window> {
    successors(parent_of(w), parent_of).take(PARENTS_MAX + 1)
}

/// The window that all of them belong to in the end, itself if it is no dialog.
pub fn root_of(w: &Window) -> Window {
    parents(w).last().unwrap_or_else(|| w.clone())
}

fn dialogs_of(w: &Window) -> Vec<Window> {
    data(w).map(|d| d.borrow().dialogs.clone()).unwrap_or_default()
}

/// How many windows are above one another on this one.
fn height(w: &Window) -> usize {
    dialogs_of(w).iter().map(|d| 1 + height(d)).max().unwrap_or(0)
}

/// The modal dialogs of a window, and theirs, on the screen: a window comes
/// before its own.
pub fn along(w: &Window) -> Vec<Window> {
    let (mut along, mut next) = (Vec::new(), vec![w.clone()]);
    while let Some(w) = next.pop() {
        let its = dialogs_of(&w).into_iter().filter(|d| is_modal(d) && is_shown(d));
        next.extend(its.clone());
        along.extend(its);
    }
    along
}

fn clamp(v: i64, from: i32, room: i32, size: i32) -> i32 {
    let (lo, hi) = (from as i64, from as i64 + room as i64 - size as i64);
    v.clamp(lo, hi.max(lo)).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// A frame of `size` over the middle of `over`, `n` steps down and to the
/// right, moved as little as needed to be whole in `area`; at the area's start
/// on a side that is too long for it.
fn centered(over: Rectangle<i32, Logical>, size: Size<i32, Logical>, n: usize, area: Rectangle<i32, Logical>) -> Point<i32, Logical> {
    let at = |start: i32, len: i32, size: i32| start as i64 + (len as i64 - size as i64) / 2 + STEP as i64 * n as i64;
    (
        clamp(at(over.loc.x, over.size.w, size.w), area.loc.x, area.size.w, size.w),
        clamp(at(over.loc.y, over.size.h, size.h), area.loc.y, area.size.h, size.h),
    )
        .into()
}

/// The windows on the screen by their numbers, bottom to top: the parent of
/// each, and whether a handle put it there.
struct Order {
    parents: Vec<Option<usize>>,
    by_handle: Vec<bool>,
}

impl Order {
    /// `i` and what it is above by its parents, up to the group's first window.
    fn climb(&self, i: usize) -> impl Iterator<Item = usize> {
        successors(Some(i), |i| self.parents[*i]).take(PARENTS_MAX + 1)
    }

    fn is_under(&self, i: usize, of: usize) -> bool {
        self.climb(i).any(|p| p == of)
    }

    fn root(&self, i: usize) -> usize {
        self.climb(i).last().unwrap_or(i)
    }

    /// The group of `target`, bottom to top, once `target` has come forward:
    /// each window directly under its dialogs, its app's own first; else in the
    /// order they had, with the one that `target` is in on top.
    fn group(&self, target: usize) -> Vec<usize> {
        let path: Vec<usize> = self.climb(target).collect();
        let mut dialogs = vec![Vec::new(); self.parents.len()];
        for (i, p) in self.parents.iter().enumerate() {
            if let Some(p) = p {
                dialogs[*p].push(i);
            }
        }
        for of in &mut dialogs {
            of.sort_by_key(|i| (self.by_handle[*i], path.contains(i)));
        }
        let (mut order, mut next) = (Vec::new(), vec![path[path.len() - 1]]);
        while let Some(i) = next.pop().filter(|_| order.len() < self.parents.len()) {
            order.push(i);
            next.extend(dialogs[i].iter().rev());
        }
        order
    }

    /// Where a window goes that nobody asked forward, with its own dialogs:
    /// directly above the window this returns; none: under all.
    ///
    /// - One with no parent: under the window that has the `keyboard` (else the
    ///   front one) and what stands together with it, so that it covers nothing
    ///   of that.
    /// - A dialog: over its parent and the dialogs that stand on it, but under
    ///   the one that has the keyboard, and, unless a handle put it there, under
    ///   those that one did.
    fn slot(&self, i: usize, keyboard: Option<usize>) -> Option<usize> {
        let others = |r: Range<usize>| r.filter(|j| !self.is_under(*j, i));
        let all = self.parents.len();
        let keyboard = keyboard.filter(|k| !self.is_under(*k, i));
        let Some(parent) = self.parents[i] else {
            let from = keyboard.or_else(|| others(0..all).next_back())?;
            let root = self.root(from);
            return others(0..from).rfind(|j| self.root(*j) != root);
        };
        // Which dialog of the same parent a window is, or is above.
        let beside = |j: usize| self.climb(j).find(|c| self.parents[*c] == Some(parent));
        let mut stays = vec![false; all];
        for j in 0..all {
            if let Some(c) = beside(j)
                && (!self.by_handle[i] && self.by_handle[j] || Some(j) == keyboard && self.by_handle[c] >= self.by_handle[i])
            {
                stays[c] = true;
            }
        }
        others(parent + 1..all).take_while(|j| beside(*j).is_some_and(|c| !stays[c])).last().or(Some(parent))
    }
}

impl Comp {
    /// The window that this one is a dialog of, or was last, if that is on the
    /// screen still: the keyboard goes back to it, also from a dialog whose
    /// handle has ended before it.
    pub fn belongs_to(&self, w: &Window) -> Option<Window> {
        parent_of(w).or_else(|| {
            let last = data(w)?.borrow().belonged?;
            self.windows().find(|o| win_id(o) == last).cloned()
        })
    }

    /// Whether a window is a dialog of another app's window, or a dialog of one,
    /// or was last.
    pub fn is_of_another_app(&self, w: &Window) -> bool {
        let client = client_id(w);
        successors(self.belongs_to(w), parent_of).take(PARENTS_MAX + 1).any(|p| client_id(&p) != client)
    }

    /// The window that a dialog holds, if it is on the screen.
    fn held_by(&self, dialog: &Window) -> Option<Window> {
        parent_of(dialog).filter(|_| is_modal(dialog) && self.answering(dialog))
    }

    /// The modal dialog that holds a window: the topmost of those on the screen
    /// whose app answers.
    pub fn holder(&self, w: &Window) -> Option<Window> {
        if data(w)?.borrow().dialogs.is_empty() {
            return None;
        }
        self.windows().rfind(|d| self.held_by(d).as_ref() == Some(w)).cloned()
    }

    /// The dialog that holds a window, the one that holds that, and so on.
    fn holders(&self, w: &Window) -> impl Iterator<Item = Window> {
        successors(self.holder(w), |d| self.holder(d)).take(PARENTS_MAX)
    }

    /// The window that comes forward when this one would: the last of those that
    /// hold it; itself, held by none.
    pub fn front_of(&self, w: &Window) -> Window {
        self.holders(w).last().unwrap_or_else(|| w.clone())
    }

    /// The person pressed on a window: it comes forward, or the dialog that
    /// holds it does, whole on the screen, and each app on the way is asked
    /// whether it is there. A dialog that hangs would otherwise be found out only
    /// by a press on the dialog itself, and its window would stay held.
    pub fn press_on(&mut self, w: &Window) {
        self.focus_window(w);
        self.ping_window(w);
        let holders: Vec<Window> = self.holders(w).collect();
        for d in holders {
            self.ping_window(&d);
            self.put_inside(&d);
        }
    }

    /// The windows on the desktop of this one, or in sight with it, bottom to top, and how they
    /// belong together.
    fn order(&self, with: &Window) -> (Vec<Window>, Order) {
        let windows: Vec<Window> = self.space.of(self.space.away(with)).cloned().collect();
        let over: Vec<Option<(u64, bool)>> =
            windows.iter().map(|w| data(w)?.borrow().over.as_ref().map(|o| (win_id(&o.window), o.through.is_some()))).collect();
        let at: HashMap<u64, usize> =
            if over.iter().all(Option::is_none) { HashMap::new() } else { windows.iter().enumerate().map(|(i, w)| (win_id(w), i)).collect() };
        let parents = over.iter().map(|o| at.get(&o.as_ref()?.0).copied()).collect();
        (windows, Order { parents, by_handle: over.iter().map(|o| o.is_some_and(|o| o.1)).collect() })
    }

    /// A window comes to the front with its group, and it alone is the active
    /// one.
    pub fn raise_group(&mut self, window: &Window) {
        let (windows, order) = self.order(window);
        let Some(target) = windows.iter().rposition(|w| w == window) else { return };
        let group = order.group(target);
        // (Often they are as they should be already.)
        if !group.iter().copied().eq(windows.len() - group.len()..windows.len()) {
            for i in group {
                self.space.raise_element(&windows[i], false);
            }
        }
        for w in self.windows() {
            w.set_activated(w == window);
        }
    }

    /// A window that nobody asked forward, with its dialogs, goes where it covers
    /// nothing that it should not (`Order::slot`). Nothing else changes its order.
    pub fn stack(&mut self, window: &Window) {
        let (windows, order) = self.order(window);
        let at = |w: &Window| windows.iter().rposition(|o| o == w);
        let Some(i) = at(window) else { return };
        let slot = order.slot(i, self.keyboard_window().ok().flatten().as_ref().and_then(at));
        let its: Vec<usize> = (0..windows.len()).filter(|j| order.is_under(*j, i)).collect();
        if its.iter().copied().eq((slot.map_or(0, |s| s + 1)..).take(its.len())) {
            return;
        }
        let mut under = slot;
        for j in its {
            match under {
                Some(u) => self.space.raise_element_above(&windows[j], &windows[u], false),
                None => self.space.lower_element(&windows[j]),
            }
            under = Some(j);
        }
    }

    /// Whether only windows of their own group are between a window and one that
    /// it is above by its parents.
    pub fn stand_together(&self, w: &Window, under: &Window) -> bool {
        let root = root_of(under);
        self.space.of(self.space.away(w)).rev().skip_while(|o| *o != w).take_while(|o| *o != under).all(|o| root_of(o) == root)
    }

    /// **The one place where a window gets a parent, another or none** (rule 3).
    fn set_over(&mut self, w: &Window, over: Option<Over>) {
        let (Some(d), Some(surface)) = (data(w), surface_of(w)) else { return };
        let before = std::mem::replace(&mut d.borrow_mut().over, over.clone());
        // (Which windows are main ones: feed.rs, `isOnly`.)
        self.feed_apps();
        if let Some(of) = before.as_ref().and_then(|o| data(&o.window)) {
            of.borrow_mut().dialogs.retain(|o| o != w);
        }
        if let Some(o) = &over
            && let Some(of) = data(&o.window)
        {
            of.borrow_mut().dialogs.push(w.clone());
            d.borrow_mut().belonged = Some(win_id(&o.window));
        }
        // The library refuses loops by its own record.
        with_states(surface, |s| {
            if let Some(d) = s.data_map.get::<XdgToplevelSurfaceData>() {
                d.lock().unwrap().parent = over.as_ref().and_then(|o| surface_of(&o.window)).cloned();
            }
        });
        // It moved along with the window it had, as far as that went.
        if before.is_some() && is_modal(w) {
            self.put_inside_with_its(w);
        }
        // A dialog is not in the dock's list, and one that is none any more is.
        self.dock_changed();
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    /// A window is to be a dialog of another, or of none: of that one only if it
    /// is on the screen and not too many are above one another. It goes over it,
    /// if it is under it.
    fn put_over(&mut self, w: &Window, over: Option<Over>) {
        let over = over.filter(|o| {
            if !is_shown(&o.window) {
                tracing::debug!("window {}: its parent is not on the screen: it has none", win_id(w));
                return false;
            }
            let is_short = parents(&o.window).count() + 1 + height(w) <= PARENTS_MAX;
            if !is_short {
                tracing::info!("window {}: more than {PARENTS_MAX} windows above one another: it has no parent", win_id(w));
            }
            is_short
        });
        self.set_over(w, over);
        self.go_along(w);
        if let Some(parent) = parent_of(w) {
            let at = |of: &Window| self.space.of(self.space.away(w)).position(|o| o == of);
            if at(w).is_some_and(|i| Some(i) < at(&parent)) {
                self.stack(w);
            }
        }
        self.holds_now(w);
    }

    /// `xdg_toplevel.set_parent` took place.
    pub fn parent_asked(&mut self, toplevel: &ToplevelSurface) {
        let Some(w) = self.window_for_surface(toplevel.wl_surface()) else { return };
        let parent = with_states(toplevel.wl_surface(), |s| s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| d.lock().unwrap().parent.clone()));
        let over = parent.and_then(|p| self.window_for_surface(&p)).map(|window| Over { window, through: None });
        self.put_over(&w, over);
    }

    /// A window is put above another app's through a handle (foreign.rs):
    /// `through`, the use of it that did it. Not over a window that it is itself
    /// above, which neither app can know.
    pub fn put_above_through(&mut self, w: &Window, parent: &WlSurface, through: ObjectId) {
        let Some(window) = self.window_for_surface(parent) else { return };
        if once(window.clone()).chain(parents(&window)).any(|p| p == *w) {
            tracing::debug!("window {}: a handle would put it above itself: nothing changes", win_id(w));
            return;
        }
        self.put_over(w, Some(Over { window, through: Some(through) }));
    }

    /// Every window put above another through this use of a handle is let go.
    pub fn let_go(&mut self, through: &ObjectId) {
        let is_its = |w: &&Window| data(w).is_some_and(|d| d.borrow().over.as_ref().is_some_and(|o| o.through.as_ref() == Some(through)));
        let its: Vec<Window> = self.windows().chain(self.unmapped.iter()).filter(is_its).cloned().collect();
        for w in its {
            self.set_over(&w, None);
        }
    }

    /// A window left the screen: its app's own dialogs are its parent's from now
    /// on, as it was itself, or nobody's; those that a handle put there are
    /// nobody's.
    pub fn dialogs_move_up(&mut self, gone: &Window) {
        let up = data(gone).and_then(|d| d.borrow().over.clone());
        for w in dialogs_of(gone) {
            let is_by_handle = data(&w).is_some_and(|d| d.borrow().over.as_ref().is_some_and(|o| o.through.is_some()));
            self.put_over(&w, up.clone().filter(|_| !is_by_handle));
        }
    }

    /// A window is gone: it is no dialog any more.
    pub fn dialog_gone(&mut self, w: &Window) {
        self.set_over(w, None);
    }

    /// Whether no shortcut of a declared menu is pressed in this window (T2542): it has a parent, it is modal
    /// also with none just now, or a modal dialog holds it.
    pub fn takes_no_chord(&self, w: &Window) -> bool {
        parent_of(w).is_some() || is_modal(w) || self.holder(w).is_some()
    }

    /// A dialog on the screen may hold its window from now on, or no more: it
    /// was marked, has another parent, or its app answers again.
    pub fn holds_now(&mut self, dialog: &Window) {
        // (Where a declared menu's shortcuts are gray: feed.rs.)
        self.feed_apps();
        self.pointer_recheck = true;
        self.schedule_redraw();
        let Some(held) = self.held_by(dialog).filter(|_| is_shown(dialog)) else { return };
        let has_it = self.keyboard_window() == Ok(Some(held));
        let how = self.opens_in_front(dialog).filter(|_| has_it);
        self.hold_begins(dialog, how.is_some());
        match how {
            Some(how) => self.takes_keyboard(dialog, how),
            None if has_it => self.ask_attention(dialog, Refusal::NoToken),
            None => {}
        }
    }

    /// **The one place where a hold begins** (rule 4), if this dialog, on the
    /// screen, holds its window. `takes`: it gets the keyboard, right after this
    /// (`takes_keyboard`); so a menu of the window gives it to the dialog, and
    /// else to its window, where the person types, or to nobody while an app
    /// opens.
    ///
    /// The window's popups close, with the grab of a menu. Everything else the
    /// person began there ends as it began: a button's grab by its release,
    /// resting fingers and a glide as the pointer leaves (`refresh_pointer_focus`).
    pub fn hold_begins(&mut self, dialog: &Window, takes: bool) {
        let Some(held) = self.held_by(dialog) else { return };
        let Some(root) = surface_of(&held).cloned() else { return };
        self.ping_window(dialog);
        self.put_inside(dialog);
        // A finished menu goes too: it is off `client_grab` (finished.rs).
        self.finished_goes();
        let menu = self.client_grab.as_ref().filter(|g| g.popup_root.as_ref() == Some(&root)).and_then(|g| Some((g.serial, g.popup.clone()?)));
        if let Some((serial, grab)) = menu {
            let to = if takes {
                surface_of(dialog)
            } else if self.is_opening() {
                // (No check reaches this: the press or the key that starts an app
                // closes the menu of a window, and one that a window asks for
                // while an app opens is refused its grab, as its serials went with
                // the keyboard.)
                None
            } else {
                Some(&root)
            };
            self.end_menus_to(serial, grab, to);
            self.menu_presses_end(&held);
        }
        let popups: Vec<_> = PopupManager::popups_for_surface(&root).map(|(p, _)| p).collect();
        for p in popups {
            let _ = PopupManager::dismiss_popup(&root, &p);
        }
    }

    /// A window that takes the keyboard by itself (`opens_in_front`) gets it; not
    /// while a grab (a menu, a move) holds the input.
    pub fn takes_keyboard(&mut self, w: &Window, how: InFront) {
        if self.seat.get_keyboard().is_some_and(|k| k.is_grabbed()) || self.seat.get_pointer().is_some_and(|p| p.is_grabbed()) {
            return;
        }
        if how == InFront::Follows {
            self.activation.presses.followed_by_one();
        }
        // Here and not in `focus_window`: that one gives the keyboard back too,
        // after a menu or the launcher, and what the person pressed there counts.
        // Nor while an app opens: the last press is the one that started it.
        let front = self.front_of(w);
        if !self.is_opening()
            && self.is_of_another_app(&front)
            && let Some(client) = client_id(&front)
        {
            self.activation.presses.led_to(&client);
        }
        self.note_came(w);
        self.focus_window(w);
    }

    /// A window's frame on the screen: with its bar, if it has one of ours.
    pub fn whole_of(&self, w: &Window) -> Rectangle<i32, Logical> {
        let loc = self.space.element_location(w).unwrap_or_default();
        self.frame_rect(w).unwrap_or_else(|| Rectangle::new(loc, crate::shape::geometry(w).size))
    }

    /// **The frame to place dialogs over** (rule 5): of the size the window was
    /// last asked to have, which its content may not have yet.
    fn frame_meant(&self, w: &Window) -> Rectangle<i32, Logical> {
        match mode_of(w) {
            Mode::Fullscreen { .. } => self.output_rect(self.window_screen(w)),
            Mode::Maximized => self.usable_rect(self.window_screen(w)),
            Mode::Normal => {
                let mut frame = self.whole_of(w);
                if let Some(asked) = data(w).and_then(|d| d.borrow().asked()) {
                    let bar = frame.size.h.saturating_sub(crate::shape::geometry(w).size.h);
                    frame.size = (asked.w, asked.h.saturating_add(bar)).into();
                }
                frame
            }
        }
    }

    /// Where a dialog's content goes, were it of `size`: over the middle of its
    /// parent, frame on frame, on the first step that none of the parent's
    /// topmost dialogs is on, of whatever size: a smaller one under it would be
    /// hidden. None: it has no parent.
    pub fn place_over(&self, dialog: &Window, size: Size<i32, Logical>) -> Option<Point<i32, Logical>> {
        let parent = parent_of(dialog)?;
        let (over, bar, area) = (self.frame_meant(&parent), Self::bar_of(dialog), self.place_area(self.window_screen(&parent)));
        let frame = Size::from((size.w, size.h.saturating_add(bar)));
        let beside = |d: &&Window| *d != dialog && parent_of(d).as_ref() == Some(&parent);
        let others: Vec<_> = self.windows().rev().filter(beside).take(STEPS).map(|d| self.whole_of(d)).collect();
        let n = (0..STEPS).find(|n| !others.iter().any(|f| f.loc == centered(over, f.size, *n, area))).unwrap_or(0);
        let at = centered(over, frame, n, area);
        Some((at.x, at.y.saturating_add(bar)).into())
    }

    /// A window committed (rule 7). Where its app took another size, a
    /// dialog's top edge and horizontal middle stay, another window's top left
    /// corner, and it is put whole into the usable area if it was whole there
    /// before: one that the person pushed half off stays half off. Not for a
    /// size that was asked of it, nor while the person holds it in a move or a
    /// resize. At every commit of every window: one comparison where the size
    /// is the same.
    pub fn window_sized(&mut self, w: &Window, was_asked: bool) {
        let now = crate::shape::geometry(w).size;
        let normal = mode_of(w) == Mode::Normal;
        let Some(before) = data(w).map(|d| d.borrow_mut().size_seen.replace((now, normal))) else { return };
        let Some((old, true)) = before else { return };
        if old == now {
            return;
        }
        let Some(toplevel) = w.toplevel() else { return };
        if !normal || was_asked || toplevel.with_pending_state(|s| s.size) == Some(now) {
            return;
        }
        let is_moved = |p: &PointerHandle<Comp>| {
            p.with_grab(|_, g| g.downcast_ref::<MoveGrab>().is_some_and(|m| m.window == *w || parents(w).any(|over| over == m.window)))
        };
        if crate::grabs::is_resizing(toplevel.wl_surface()) || self.seat.get_pointer().as_ref().and_then(is_moved) == Some(true) {
            return;
        }
        let Some(at) = self.space.element_location(w) else { return };
        let is_dialog = parent_of(w).is_some();
        // A dialog's screen is the one it is on now; another window grows away from the one it was on.
        let screen = if is_dialog { self.window_screen(w) } else { self.screen_of(Rectangle::new(at, old)) };
        let (bar, area) = (Self::bar_of(w), self.place_area(screen));
        let was = Rectangle::new((at.x, at.y.saturating_sub(bar)).into(), (old.w, old.h.saturating_add(bar)).into());
        let shift = if is_dialog { (old.w - now.w) / 2 } else { 0 };
        let mut to = Point::<i32, Logical>::from((at.x.saturating_add(shift), at.y));
        if area.contains_rect(was) {
            to.x = clamp(to.x as i64, area.loc.x, area.size.w, now.w);
            to.y = clamp((to.y - bar) as i64, area.loc.y, area.size.h, now.h.saturating_add(bar)).saturating_add(bar);
        }
        if !is_dialog && to == at {
            return;
        }
        // A dialog still where the compositor put it, as far as anyone moved it: it stays so, and
        // goes along with its window. Another window that took a size of its own counts as resized.
        if is_dialog
            && let Some(mut d) = data(w).map(RefCell::borrow_mut)
            && !d.touched
            && d.placed_size == Some(old)
        {
            d.placed_size = Some(now);
        }
        self.space.relocate_element(w, to);
        self.pointer_moved = true;
        self.schedule_redraw();
        self.dialogs_again(w);
    }

    /// A window took another place or size by its mode or its bar: its modal
    /// dialogs that nobody moved are over its middle again.
    pub fn dialogs_again(&mut self, w: &Window) {
        for d in along(w) {
            if mode_of(&d) == Mode::Normal && crate::state::untouched(&d) {
                let at = self.place_again(&d);
                self.space.relocate_element(&d, at);
                self.pointer_moved = true;
            }
        }
    }

    /// The screens that a window and the dialogs that go along with it reach, a bit each.
    pub fn screens_of_group(&self, w: &Window) -> u8 {
        along(w).iter().fold(self.window_screens(w), |on, d| on | self.window_screens(d))
    }

    /// A window was moved by the person, by `by`: its modal dialogs go along.
    pub fn dialogs_along(&mut self, w: &Window, by: Point<i32, Logical>) {
        if by == Point::default() {
            return;
        }
        for d in along(w) {
            if let Some(at) = self.space.element_location(&d).filter(|_| mode_of(&d) == Mode::Normal) {
                self.space.relocate_element(&d, Point::from((at.x.saturating_add(by.x), at.y.saturating_add(by.y))));
            }
        }
    }

    /// A window that is not whole on the usable screen comes back there, by as
    /// little as needed.
    fn put_inside(&mut self, w: &Window) {
        let Some(at) = self.space.element_location(w).filter(|_| mode_of(w) == Mode::Normal) else { return };
        let (f, area) = (self.whole_of(w), self.place_area(self.window_screen(w)));
        let x = clamp(f.loc.x as i64, area.loc.x, area.size.w, f.size.w);
        let y = clamp(f.loc.y as i64, area.loc.y, area.size.h, f.size.h);
        if (x, y) != (f.loc.x, f.loc.y) {
            let to = (at.x.saturating_add(x.saturating_sub(f.loc.x)), at.y.saturating_add(y.saturating_sub(f.loc.y)));
            self.space.relocate_element(w, to);
            self.pointer_moved = true;
            self.schedule_redraw();
        }
    }

    fn put_inside_with_its(&mut self, w: &Window) {
        for d in once(w.clone()).chain(along(w)) {
            self.put_inside(&d);
        }
    }

    /// The move of a window ended: its modal dialogs that are not whole on the
    /// usable screen come back. The window stays.
    pub fn dialogs_inside(&mut self, w: &Window) {
        for d in along(w) {
            self.put_inside(&d);
        }
        self.pointer_recheck = true;
    }

    /// What the control socket says of a window's dialogs.
    pub fn dialog_report(&self, w: &Window) -> serde_json::Value {
        serde_json::json!({
            "parent": parent_of(w).map(|p| win_id(&p)),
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
        let window = self.window_for_surface(toplevel.wl_surface());
        if !toplevel.alive() {
            // Such an object: the library's record is put back to the window's
            // own, or what that window asks next could look like no change.
            let own = if window.is_some_and(|w| is_modal(&w)) { ToplevelDialogHint::Modal } else { ToplevelDialogHint::Unknown };
            with_states(toplevel.wl_surface(), |s| {
                if let Some(d) = s.data_map.get::<XdgToplevelSurfaceData>() {
                    d.lock().unwrap().dialog_hint = own;
                }
            });
            return;
        }
        let Some(w) = window else { return };
        let is_modal = hint == ToplevelDialogHint::Modal;
        let was_modal = data(&w).is_some_and(|d| std::mem::replace(&mut d.borrow_mut().modal, is_modal));
        // It moves along with its window no more, and may be off the screen now.
        if was_modal && !is_modal {
            self.put_inside_with_its(&w);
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

    /// The windows' parents, and which of them a handle put there.
    fn order<const N: usize>(parents: [Option<usize>; N], by_handle: &[usize]) -> Order {
        Order { parents: parents.to_vec(), by_handle: (0..N).map(|i| by_handle.contains(&i)).collect() }
    }

    #[test]
    fn a_group_comes_forward_whole_and_in_order() {
        // 0: another app's; 1: a window; 2, 3: its dialogs; 4: a dialog of 2.
        let parents = [None, None, Some(1), Some(1), Some(2)];
        let o = order(parents, &[]);
        assert_eq!(o.group(0), [0]);
        // The window itself: its dialogs as they were, each under its own.
        assert_eq!(o.group(1), [1, 2, 4, 3]);
        // A dialog: over the other one.
        assert_eq!(o.group(3), [1, 2, 4, 3]);
        assert_eq!(o.group(2), [1, 3, 2, 4]);
        // A dialog's dialog brings the dialog too.
        assert_eq!(o.group(4), [1, 3, 2, 4]);
        // One that a handle put there stays above the app's own, whichever of
        // them comes forward; two of those, as before.
        for target in 1..5 {
            assert_eq!(order(parents, &[2]).group(target), [1, 3, 2, 4]);
        }
        assert_eq!(order(parents, &[2, 3]).group(2), [1, 3, 2, 4]);
        assert_eq!(order(parents, &[2, 3]).group(3), [1, 2, 4, 3]);
    }

    #[test]
    fn a_group_ends_even_if_its_parents_went_round() {
        // No way leads there; the walk ends all the same.
        assert!(order([Some(1), Some(0)], &[]).group(0).len() <= 2);
        assert_eq!(order([Some(0)], &[]).climb(0).count(), PARENTS_MAX + 1);
    }

    #[test]
    fn a_window_that_nobody_asked_forward_covers_nothing_it_should_not() {
        // No parent: under the group that has the keyboard, else the front one.
        // 0: a window; 1, 2: another and its dialog; 3: a third; 4: the new one.
        let o = order([None, None, Some(1), None, None], &[]);
        assert_eq!(o.slot(4, Some(2)), Some(0));
        assert_eq!(o.slot(4, Some(0)), None);
        assert_eq!(o.slot(4, None), Some(2));
        // Only what stands together: 1 is between 0 and its dialog 2.
        assert_eq!(order([None, None, Some(0), None], &[]).slot(3, Some(2)), Some(1));
        // A dialog: over its window and that one's others, not over 3.
        let o = order([None, Some(0), Some(1), None, Some(0)], &[]);
        assert_eq!(o.slot(4, None), Some(2));
        assert_eq!(o.slot(4, Some(3)), Some(2));
        // Under the one that has the keyboard, or that a dialog of it has.
        assert_eq!(o.slot(4, Some(2)), Some(0));
        assert_eq!(o.slot(4, Some(0)), Some(2));
        // Under one that a handle put there, also above another dialog; over
        // those before it.
        assert_eq!(order([None, Some(0), Some(0), Some(0)], &[2]).slot(3, None), Some(1));
        assert_eq!(order([None, Some(0), Some(1), Some(0)], &[2]).slot(3, None), Some(0));
        // One that a handle put there itself: over the app's own, whoever has
        // the keyboard; under another of its kind that has it.
        assert_eq!(order([None, Some(0), Some(0)], &[2]).slot(2, Some(1)), Some(1));
        assert_eq!(order([None, Some(0), Some(0)], &[1, 2]).slot(2, Some(1)), Some(0));
        assert_eq!(order([None, Some(0), Some(0)], &[1, 2]).slot(2, None), Some(1));
        // A window that comes with a dialog: that one is not in its own way.
        assert_eq!(order([Some(3), Some(0), None, None], &[1]).slot(0, Some(1)), Some(3));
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
