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
//! **A window that is somewhere else:**
//! - A press leads to it: its desktop comes into sight (activation.rs, `activation_follow`), as for a
//!   link into another app. For an app that the shell names, one of its windows in sight comes first.
//! - The person was on its desktop as they pressed, and has gone to another since: that is their later
//!   wish, so it asks for attention and nothing moves. A new window opens there, where they asked for
//!   it (`desktop_at`), and not where they are by now.
//! - An app that asks by itself gets the mark and no more.
//!
//! **How long the row is:** past the last desktop that has windows there is an empty one, for who goes
//! there. Empty ones at the end go once they are left; one in the middle stays, so that no desktop's
//! position changes by itself.
//!
//! **How the person goes there:** Super and Control with the left or the right arrow, on the pointer's
//! screen, one desktop a press; with three or four fingers on a touchpad (swipe.rs); and through the
//! shell, which is told of the main screen's row (feed.rs). None of them while the screen is locked. What
//! the pointer holds goes along (carried.rs).

use std::{
    collections::VecDeque,
    sync::atomic::{AtomicU32, Ordering},
};

use smithay::{
    desktop::Window,
    input::keyboard::{ModifiersState, keysyms},
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
};

use crate::{
    dialogs::{parent_of, parents, root_of},
    minimize::desktop_before,
    row::{Fade, Going},
    screens::ScreenId,
    spring::Spring,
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

/// Where the minimized windows are (minimize.rs): a desktop of no screen's row, so never shown.
pub const MINIMIZED: DesktopId = DesktopId(0);

/// Where the windows are while the desktop is shown (way_back.rs): a desktop of no screen's row too. One on it
/// counts as of the desktop in sight where it lies.
pub const SHOWN: DesktopId = DesktopId(u32::MAX);

/// The changes of desktop that are remembered, for the windows that are still to come from a press
/// before them.
const CHANGES: usize = 32;

/// Which desktop a screen showed until a change, and the number of the person's last press then.
#[derive(Default)]
pub struct Changes(VecDeque<(u64, DesktopId)>);

impl Changes {
    fn add(&mut self, press: u64, from: DesktopId) {
        self.0.truncate(CHANGES - 1);
        self.0.push_front((press, from));
    }

    /// What `row` showed at that press: until its first change since. None: what it shows now.
    fn at(&self, press: u64, row: &Row) -> Option<DesktopId> {
        self.0.iter().take_while(|(p, _)| *p >= press).map(|(_, from)| *from).filter(|d| row.position(*d).is_some()).last()
    }
}

/// The desktops of a screen, left to right: one at least.
pub struct Row {
    desktops: Vec<DesktopId>,
    /// The one in sight, by its position.
    at: usize,
    /// For the check: empty ones at the end stay.
    pub is_kept: bool,
    /// Where it stands while it moves, in desktops from the first (row.rs); none: at rest.
    pub stands: Option<f64>,
    /// Its way from there to the desktop in sight.
    pub way: Option<Spring>,
    /// With reduced motion: the desktop that was in sight, over the one that is.
    pub fades: Option<Fade>,
}

impl Default for Row {
    fn default() -> Row {
        Row { desktops: vec![DesktopId::new()], at: 0, is_kept: false, stands: None, way: None, fades: None }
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

    /// Those at the end that are left and empty go, once none of them is seen. Whether any did.
    fn tidy(&mut self, is_empty: impl Fn(DesktopId) -> bool) -> bool {
        let before = self.desktops.len();
        while !self.is_kept && !self.is_moving() && self.desktops.len() > self.at + 1 && self.desktops.last().is_some_and(|d| is_empty(*d)) {
            self.desktops.pop();
        }
        self.desktops.len() != before
    }

    /// The desktops of a screen that goes come to the end, but the one it showed: the windows of that
    /// one are among those in sight, so on the one that this row shows.
    pub fn join(&mut self, gone: Row) {
        let shown = gone.in_sight();
        self.desktops.extend(gone.desktops.into_iter().filter(|d| *d != shown));
    }
}

/// Which way a key goes along the row, if it is one of the desktops'. `first` is the key's first-level
/// symbol, as for the system keys.
pub fn way_of_key(first: Option<u32>, held: &ModifiersState) -> Option<Way> {
    let is_ours = held.logo && held.ctrl && !(held.alt || held.shift);
    match first.filter(|_| is_ours)? {
        keysyms::KEY_Left => Some(Way::Left),
        keysyms::KEY_Right => Some(Way::Right),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Left,
    Right,
}

/// What the shell says at a press on one of the bar's dots: `{"desktop":3}`, the desktop's number.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    pub desktop: u32,
}

impl Comp {
    /// The next desktop of a screen's row is shown, or the one before. Past the last there is an empty
    /// one, unless that one is empty itself.
    pub fn step_desktop(&mut self, screen: ScreenId, way: Way) {
        // (Nor while fingers have the row.)
        if self.input_is_taken() || !self.row_is_free() || self.swipe.as_ref().is_some_and(|s| s.screen == screen) {
            return;
        }
        // Another desktop is wished for: the windows are back first.
        self.way_back_ends_now();
        let row = &self.screens[screen].row;
        let to = match way {
            Way::Left => row.at.checked_sub(1).map(|n| row.desktops[n]),
            Way::Right => row.desktops.get(row.at + 1).copied(),
        };
        let to = match way {
            Way::Right if to.is_none() => self.empty_past(screen),
            _ => to,
        };
        let Some(to) = to else { return };
        if let Err(why) = self.go_to_desktop(to, Going::Seen) {
            tracing::debug!("desktop {} is not shown: {why}", to.0);
        }
    }

    /// An empty desktop past the last one, which is in sight; none if that one is empty itself, but for
    /// what the pointer takes along.
    pub fn empty_past(&mut self, screen: ScreenId) -> Option<DesktopId> {
        let last = self.screens[screen].row.in_sight();
        let root = self.carried(screen).map(|(_, root)| root);
        if !self.windows_in_sight().any(|w| self.desktop_of(w) == last && root.as_ref() != Some(&root_of(w))) {
            return None;
        }
        let new = self.screens[screen].row.add();
        self.feed_area();
        Some(new)
    }

    /// The row begins to move. What lies beside the desktop goes back as at a press on it, and the
    /// keyboard with it. No menu stays on any screen: one left open would keep the keyboard.
    pub fn row_begins(&mut self) {
        self.edge_back(crate::edge::Why::Desktop);
        self.glide_end();
        for s in self.screens.ids() {
            self.end_menus_on(s, "another desktop is shown");
        }
    }

    /// The desktop of that number.
    pub fn desktop_numbered(&self, number: u32) -> Option<DesktopId> {
        self.screens.ids().find_map(|s| self.screens[s].row.desktops.iter().copied().find(|d| d.0 == number))
    }

    /// The shell asks for a desktop, at the person's press.
    pub fn desktop_said(&mut self, say: Say) {
        let to = self.desktop_numbered(say.desktop).filter(|_| !self.input_is_taken()).ok_or("no such desktop, or the screen is locked");
        if let Err(why) = to.and_then(|to| self.go_to_desktop(to, Going::Seen)) {
            tracing::debug!("desktop {}, asked for by the shell, is not shown: {why}", say.desktop);
        }
    }

    /// The main screen's row, as the shell is told.
    pub fn desktops_told(&self) -> serde_json::Value {
        let row = &self.screens[self.main_screen()].row;
        serde_json::json!({"all": row.desktops.iter().map(|d| d.0).collect::<Vec<_>>(), "inSight": row.in_sight().0})
    }

    /// Windows went from a desktop out of sight, or another is in sight: the empty ones at the end go.
    pub fn tidy_desktops(&mut self) {
        let mut has_gone = false;
        for s in self.screens.ids() {
            // (One that a minimized window goes back to is not empty.)
            has_gone |= self.screens[s].row.tidy(|d| self.space.of(Some(d)).next().is_none() && !self.space.of(Some(MINIMIZED)).any(|w| desktop_before(w) == Some(d)));
        }
        if has_gone {
            self.feed_area();
        }
    }

    /// The desktop that a window is on: a dialog's is its window's, whichever screen it lies on. A
    /// minimized one's is that which it goes back to: if that has gone, the one in sight where it lies.
    pub fn desktop_of(&self, w: &Window) -> DesktopId {
        let on = match self.space.away(w) {
            Some(MINIMIZED) => desktop_before(&root_of(w)).filter(|d| self.screens.ids().any(|s| self.screens[s].row.position(*d).is_some())),
            Some(SHOWN) => None,
            on => on,
        };
        on.unwrap_or_else(|| self.screens[self.window_screen(&root_of(w))].row.in_sight())
    }

    /// Its position in its screen's row.
    pub fn desktop_position(&self, w: &Window) -> usize {
        let desktop = self.desktop_of(w);
        self.screens.ids().find_map(|s| self.screens[s].row.position(desktop)).unwrap_or(0)
    }

    /// A screen shows another desktop of its row. It is the one in sight from now on, wherever the row
    /// is still seen on its way there (`going`). The keyboard goes to that one's front window. Where it
    /// has none, a window of another screen keeps the keyboard, and one that is out of sight now leaves
    /// it to nobody.
    pub fn go_to_desktop(&mut self, to: DesktopId, going: Going) -> Result<(), &'static str> {
        self.show_desktop(to, None, going)
    }

    /// The same. `first`: the window there that comes forward, in place of its front one.
    pub(crate) fn show_desktop(&mut self, to: DesktopId, first: Option<&Window>, going: Going) -> Result<(), &'static str> {
        let found = self.screens.ids().find_map(|s| Some((s, self.screens[s].row.position(to)?)));
        let Some((screen, position)) = found else { return Err("no such desktop") };
        let from = self.screens[screen].row.in_sight();
        if from == to {
            return Ok(());
        }
        if !self.row_is_free() {
            return Err("a button is held");
        }
        self.way_back_ends_now();
        let was = self.screens[screen].row.place();
        self.row_begins();
        // What the pointer moves comes along, and keeps the keyboard (carried.rs).
        let (held, root) = self.carried(screen).unzip();
        let first = held.as_ref().or(first);
        let leaving: Vec<Window> = self.windows_in_sight().filter(|w| self.desktop_of(w) == from && root.as_ref() != Some(&root_of(w))).cloned().collect();
        let coming: Vec<Window> = self.space.of(Some(to)).cloned().collect();
        self.screens[screen].row.at = position;
        self.desktop_changes.add(self.activation.presses.number(), from);
        self.hide(&leaving, from);
        self.show(&coming);
        if going == Going::Seen {
            self.row_goes(screen, was, from);
        } else {
            self.row_rests(screen);
        }
        // (No menu that closed above fades on the desktop that comes, nor a window that has gone.)
        self.leaving.screen_goes(screen);
        self.ways.end(screen);
        tracing::debug!("desktop {} is shown, and {} no longer: {} windows come and {} go", to.0, from.0, coming.len(), leaving.len());
        if let Some(front) = first.or_else(|| crate::state::next_of(coming.iter())) {
            self.focus_window(front);
        } else if self.keyboard_had().and_then(|s| self.window_for_surface(&s)).is_some_and(|w| self.space.away(&w).is_some()) {
            self.opening_ends();
            if self.keyboard_is_kept() {
                self.focus_return = None;
                self.none_active();
            } else {
                self.windows_inactive();
            }
        } else {
            self.opening_over("another desktop is shown");
        }
        // (Told once, with who is active now.)
        self.configure_all(leaving.iter().chain(&coming));
        self.tidy_desktops();
        self.feed_area();
        self.pointer_recheck = true;
        self.schedule_redraw();
        Ok(())
    }

    /// The person's `press` leads to a window. Whether it can have the keyboard now: its desktop is in
    /// sight, or comes, and then the screen and the desktop that this shows (else none). Not if they were there as they pressed, and have gone since, or have minimized it.
    /// `moved`: a screen and a desktop that we showed for this press (activation.rs, `take_link`): while
    /// that screen shows it, they are elsewhere there because we took them.
    pub fn go_to_window(&mut self, w: &Window, press: u64, moved: Option<(ScreenId, DesktopId)>) -> Result<Option<(ScreenId, DesktopId)>, ()> {
        if self.is_minimized_since(w, press) {
            return Err(());
        }
        // While the desktop is shown: a later press brings all back, an earlier one brings nothing.
        if self.way_back.is_shown() {
            if !self.way_back_is_after(press) {
                return if self.space.away(w).is_none() { Ok(None) } else { Err(()) };
            }
            self.way_back_ends();
        }
        self.unhide_app_of(w);
        self.unminimize(w, false);
        let Some(desktop) = self.space.away(w) else { return Ok(None) };
        let screen = self.screens.ids().find(|s| self.screens[*s].row.position(desktop).is_some());
        let Some(screen) = screen.filter(|&s| moved == Some((s, self.screens[s].row.in_sight())) || self.desktop_at(s, press) != desktop) else {
            return Err(());
        };
        match self.show_desktop(desktop, Some(w), Going::Seen) {
            Ok(()) => Ok(Some((screen, desktop))),
            Err(why) => {
                tracing::debug!("window {}: its desktop does not come: {why}", crate::state::win_id(w));
                Err(())
            }
        }
    }

    /// The desktop that a screen showed as the person made that press.
    pub(crate) fn desktop_at(&self, screen: ScreenId, press: u64) -> DesktopId {
        let row = &self.screens[screen].row;
        self.desktop_changes.at(press, row).unwrap_or(row.in_sight())
    }

    /// A new window that the person's `press` asked for, just shown, is on the desktop where they
    /// were then. (A dialog is on its window's: `go_along`.)
    pub fn open_where_asked(&mut self, w: &Window, press: u64) {
        let screen = self.window_screen(w);
        let desktop = self.desktop_at(screen, press);
        if parent_of(w).is_none() && desktop != self.screens[screen].row.in_sight() {
            tracing::debug!("window {}: opens on desktop {}, where the person asked for it", crate::state::win_id(w), desktop.0);
            self.hide(std::slice::from_ref(w), desktop);
            // (Nothing that follows need send it.)
            self.configure_all(std::iter::once(w));
        }
    }

    /// A window that has just been given a parent, or has just come with one, is on that one's
    /// desktop, with its own dialogs. It covers nothing there that it should not.
    pub fn go_along(&mut self, w: &Window) {
        let Some(to) = parent_of(w).map(|p| self.space.away(&p)) else { return };
        let from = self.space.away(w);
        if self.space.element_location(w).is_none() || from == to {
            return;
        }
        let its = self.with_dialogs(w);
        let Some(desktop) = to else {
            self.send_back(&its, None);
            self.tidy_desktops();
            return self.stack(w);
        };
        self.send_away(w, &its, desktop);
        self.stack(w);
    }

    /// A window and its dialogs, in their order, bottom to top.
    pub fn with_dialogs(&self, w: &Window) -> Vec<Window> {
        self.space.of(self.space.away(w)).filter(|o| *o == w || parents(o).any(|p| p == *w)).cloned().collect()
    }

    /// A window and `its` dialogs go to a desktop out of sight. What the person holds of them is let
    /// go, and the keyboard goes on if one of them had it.
    pub fn send_away(&mut self, w: &Window, its: &[Window], desktop: DesktopId) {
        let had = its.iter().any(|o| self.keyboard_on(o));
        let was_active = its.iter().filter_map(|o| o.toplevel()).any(|t| t.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Activated)));
        for o in its {
            self.end_move_resize(o);
        }
        if had && let Some(client) = crate::state::client_id(w) {
            self.release_input(its, Some(&client));
        }
        self.hide(its, desktop);
        // (Not left to the next one that has the keyboard: there may be none.)
        if was_active {
            self.none_active();
        }
        if had {
            self.keyboard_to_top();
        }
        self.configure_all(its.iter());
    }

    /// Windows that were out of sight come to a desktop (none: into sight), on top there.
    pub fn send_back(&mut self, its: &[Window], desktop: Option<DesktopId>) {
        match desktop {
            Some(_) => its.iter().for_each(|w| self.space.put(w, desktop)),
            None => self.show(its),
        }
        self.configure_all(its.iter());
    }

    /// Windows go to a desktop that is out of sight, on top of those there, in their order.
    pub(crate) fn hide(&mut self, windows: &[Window], desktop: DesktopId) {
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
            tell(w, !self.is_behind());
        }
    }

    /// The apps of these windows are told whether anybody sees them: on the desktop in sight, and while
    /// no other session is in front (unseen.rs).
    pub fn tell_seen<'a>(&self, windows: impl Iterator<Item = &'a Window>) {
        self.configure_all(windows.inspect(|w| tell(w, self.space.is_in_sight(w) && !self.is_behind())));
    }

    /// What those windows' apps are to be told goes out now, if anything changed. A window that has not
    /// had its first configure gets it with that.
    pub fn configure_all<'a>(&self, windows: impl Iterator<Item = &'a Window>) {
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
    fn a_press_was_on_the_desktop_in_sight_then() {
        let (mut row, other, mut changes) = (Row::default(), Row::default(), Changes::default());
        let (a, b, c) = (row.in_sight(), row.add(), row.add());
        assert_eq!(changes.at(3, &row), None, "none has changed");
        // After press 3 from a to b, and at once on to c; after press 5 back to a.
        changes.add(3, a);
        changes.add(3, b);
        changes.add(4, other.in_sight());
        changes.add(5, c);
        assert_eq!([2, 3, 4, 5, 6].map(|n| changes.at(n, &row)), [Some(a), Some(a), Some(c), Some(c), None]);
        assert_eq!(changes.at(4, &other), Some(other.in_sight()));
        for _ in 0..2 * CHANGES {
            changes.add(6, a);
        }
        assert_eq!(changes.0.len(), CHANGES);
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

    #[test]
    fn empty_ones_at_the_end_go_once_they_are_left() {
        let mut row = Row::default();
        let (a, b, c, d) = (row.in_sight(), row.add(), row.add(), row.add());
        row.at = 2;
        assert!(row.tidy(|_| true));
        assert_eq!(row.desktops(), [a, b, c], "not the one in sight, nor what is before it");
        row.at = 0;
        assert!(!row.tidy(|e| e == b), "one in the middle stays");
        row.is_kept = true;
        assert!(!row.tidy(|_| true));
        row.is_kept = false;
        assert!(row.tidy(|_| true) && row.position(d).is_none());
        assert_eq!(row.desktops(), [a], "one stays");
    }

    #[test]
    fn the_keys_are_super_and_control_with_an_arrow() {
        let held = |logo, ctrl, shift| ModifiersState { logo, ctrl, shift, ..Default::default() };
        let left = Some(keysyms::KEY_Left);
        assert_eq!(way_of_key(left, &held(true, true, false)), Some(Way::Left));
        assert_eq!(way_of_key(Some(keysyms::KEY_Right), &held(true, true, false)), Some(Way::Right));
        assert_eq!([held(false, true, false), held(true, false, false), held(true, true, true)].map(|h| way_of_key(left, &h)), [None; 3]);
        assert_eq!(way_of_key(Some(keysyms::KEY_Up), &held(true, true, false)), None);
    }
}
