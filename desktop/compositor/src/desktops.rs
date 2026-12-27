//! Several desktops (T629; docs/proposals/several-desktops.md): each screen has a row of them, and
//! shows one.
//!
//! **Where the windows are.** Those in sight are all in the library's list, whichever screen they
//! are on: such a window is on the desktop that its screen shows, wherever it is dragged. Those of
//! each desktop out of sight are in a list of its own (placed.rs), which keeps their places and
//! their order. So `windows_in_sight` and `windows` (screens.rs) are the two questions to ask, and
//! whoever moves, sizes or stacks a window need not know which it is.
//!
//! **What holds at every moment:**
//! 1. A window is on one desktop, and its dialogs are on the same. One that lies mostly on a screen
//!    that came while it was out of sight belongs to the desktop it is seen on first: that screen's.
//! 2. None that is out of sight has the keyboard, the pointer or a menu. One that would come forward
//!    asks for attention where it is.
//! 3. A desktop's number is never used again. Its position in the row may change.
//!
//! **What an app is told** of its window that goes out of sight: that it has left the screen
//! (`wl_surface.leave`, by the library), and that it is `suspended`, a state of xdg-shell for a window
//! that nobody sees, so that it can stop drawing. Its frame callbacks go on once a second, as a
//! covered window's do (render.rs, `answer_away`): one that waits for them does not hang. It is not
//! told why, nor that there are desktops.
//!
//! **Not yet:** nobody can reach a second desktop but by the check's commands. A window that comes, or
//! that the person goes to, does not bring its desktop into sight.

use std::sync::atomic::{AtomicU32, Ordering};

use smithay::{backend::input::InputTime, desktop::Window, reexports::wayland_protocols::xdg::shell::server::xdg_toplevel};

use crate::{
    dialogs::{parent_of, parents, root_of},
    state::Comp,
};

/// A desktop's number: another for each that is ever made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesktopId(u32);

impl DesktopId {
    fn new() -> DesktopId {
        static LAST: AtomicU32 = AtomicU32::new(0);
        DesktopId(LAST.fetch_add(1, Ordering::Relaxed) + 1)
    }

    pub fn number(self) -> u32 {
        self.0
    }
}

/// The desktops of a screen, left to right: one at least.
pub struct Row {
    desktops: Vec<DesktopId>,
    /// The one in sight, by its position.
    at: usize,
}

impl Default for Row {
    fn default() -> Row {
        Row { desktops: vec![DesktopId::new()], at: 0 }
    }
}

impl Row {
    pub fn desktops(&self) -> &[DesktopId] {
        &self.desktops
    }

    pub fn in_sight(&self) -> DesktopId {
        self.desktops[self.at]
    }

    pub fn position(&self, desktop: DesktopId) -> Option<usize> {
        self.desktops.iter().position(|d| *d == desktop)
    }

    /// An empty one more, at the end.
    pub fn add(&mut self) -> DesktopId {
        let new = DesktopId::new();
        self.desktops.push(new);
        new
    }

    /// The desktops of a screen that goes come to the end, but the one it showed: the windows of that
    /// one are among those in sight, so on the one that this row shows.
    pub fn join(&mut self, gone: Row) {
        let shown = gone.in_sight();
        self.desktops.extend(gone.desktops.into_iter().filter(|d| *d != shown));
    }
}

impl Comp {
    /// The desktop that a window is on: a dialog's is its window's, whichever screen it lies on.
    pub fn desktop_of(&self, w: &Window) -> DesktopId {
        self.space.away(w).unwrap_or_else(|| self.screens[self.window_screen(&root_of(w))].row.in_sight())
    }

    /// Its position in its screen's row.
    pub fn desktop_position(&self, w: &Window) -> usize {
        let desktop = self.desktop_of(w);
        self.screens.ids().find_map(|s| self.screens[s].row.position(desktop)).unwrap_or(0)
    }

    /// A screen shows another desktop of its row, at once. The keyboard goes to that one's front
    /// window. Where it has none, a window of another screen keeps the keyboard, and one that is out of
    /// sight now leaves it to nobody.
    pub fn go_to_desktop(&mut self, to: DesktopId) -> Result<(), &'static str> {
        let found = self.screens.ids().find_map(|s| Some((s, self.screens[s].row.position(to)?)));
        let Some((screen, position)) = found else { return Err("no such desktop") };
        let from = self.screens[screen].row.in_sight();
        if from == to {
            return Ok(());
        }
        // (What is dragged is to come along one day: the page's piece 10.)
        if !self.buttons_down.is_empty() {
            return Err("a button is held");
        }
        // Menus on every screen: one left open would keep the keyboard.
        for s in self.screens.ids() {
            self.end_under_way(s, "another desktop is shown", InputTime::now());
        }
        let leaving: Vec<Window> = self.windows_in_sight().filter(|w| self.desktop_of(w) == from).cloned().collect();
        let coming: Vec<Window> = self.space.of(Some(to)).cloned().collect();
        self.screens[screen].row.at = position;
        self.hide(&leaving, from);
        self.show(&coming);
        // (No menu that closed above fades on the desktop that comes.)
        self.leaving.screen_goes(screen);
        tracing::debug!("desktop {} is shown, and {} no longer: {} windows come and {} go", to.0, from.0, coming.len(), leaving.len());
        if let Some(front) = crate::state::next_of(coming.iter()) {
            self.focus_window(front);
        } else if self.keyboard_had().and_then(|s| self.window_for_surface(&s)).is_some_and(|w| self.space.away(&w).is_some()) {
            self.opening_ends();
            if self.keyboard_is_kept() {
                self.focus_return = None;
                self.none_active();
            } else {
                self.windows_inactive();
            }
        }
        // (Told once, with who is active now.)
        self.configure_all(leaving.iter().chain(&coming));
        self.pointer_recheck = true;
        self.schedule_redraw();
        Ok(())
    }

    /// A window that has just been given a parent, or has just come with one, is on that one's
    /// desktop, with its own dialogs. It covers nothing there that it should not.
    pub fn go_along(&mut self, w: &Window) {
        let Some(to) = parent_of(w).map(|p| self.space.away(&p)) else { return };
        let from = self.space.away(w);
        if self.space.element_location(w).is_none() || from == to {
            return;
        }
        let its: Vec<Window> = self.space.of(from).filter(|o| *o == w || parents(o).any(|p| p == *w)).cloned().collect();
        let Some(desktop) = to else {
            self.show(&its);
            self.configure_all(its.iter());
            return self.stack(w);
        };
        let had = its.iter().any(|o| self.keyboard_on(o));
        let was_active = its.iter().filter_map(|o| o.toplevel()).any(|t| t.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Activated)));
        for o in &its {
            self.end_move_resize(o);
        }
        if had && let Some(client) = crate::state::client_id(w) {
            self.release_input(&its, Some(&client));
        }
        self.hide(&its, desktop);
        self.stack(w);
        // (Not left to the next one that has the keyboard: there may be none.)
        if was_active {
            self.none_active();
        }
        if had {
            self.keyboard_to_top();
        }
        self.configure_all(its.iter());
    }

    /// Windows go to a desktop that is out of sight, on top of those there, in their order.
    fn hide(&mut self, windows: &[Window], desktop: DesktopId) {
        for w in windows {
            self.space.put(w, Some(desktop));
            self.forget_window(w);
            tell(w, false);
        }
        self.answer_away(None);
    }

    /// Windows that were out of sight are in sight, on top, in their order.
    fn show(&mut self, windows: &[Window]) {
        for w in windows {
            self.space.put(w, None);
            tell(w, true);
        }
    }

    /// What those windows' apps are to be told goes out now, if anything changed. A window that has not
    /// had its first configure gets it with that.
    fn configure_all<'a>(&self, windows: impl Iterator<Item = &'a Window>) {
        for tl in windows.filter_map(Window::toplevel).filter(|tl| tl.is_initial_configure_sent()) {
            crate::mode::configure(tl, true);
        }
    }
}

/// Whether a window is in sight, for its app's next configure.
pub fn tell(w: &Window, is_in_sight: bool) {
    let Some(tl) = w.toplevel() else { return };
    tl.with_pending_state(|s| if is_in_sight { s.states.unset(xdg_toplevel::State::Suspended) } else { s.states.set(xdg_toplevel::State::Suspended) });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_never_used_again() {
        let mut row = Row::default();
        let first = row.in_sight();
        let (second, third) = (row.add(), row.add());
        assert!(first != second && second != third && Row::default().in_sight().number() > third.number());
        assert_eq!((row.position(third), row.in_sight()), (Some(2), first));
    }

    #[test]
    fn the_desktops_of_a_screen_that_goes_come_to_the_end() {
        let (mut row, mut gone) = (Row::default(), Row::default());
        let (first, last) = (row.in_sight(), row.add());
        let (left, shown, right) = (gone.in_sight(), gone.add(), gone.add());
        gone.at = 1;
        row.join(gone);
        assert_eq!(row.desktops(), [first, last, left, right]);
        assert_eq!((row.in_sight(), row.position(shown)), (first, None));
    }
}
