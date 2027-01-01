//! Minimizing (T780, T2390, D202): a window goes to the dock, and comes back as it was.
//!
//! - **Where it is meanwhile.** With the windows of a desktop that no screen has (`MINIMIZED`, placed.rs),
//!   its dialogs with it. So it is a window out of sight as any other (desktops.rs): it keeps its place,
//!   its size and its mode, its app is told that it has left the screen and is `suspended`, its frame
//!   callbacks go on once a second, and it asks for attention where it would else come forward by itself.
//!   The desktop it was on is kept on it, and is not empty while it is away.
//! - **Who minimizes:** the person, by the window's button or Command-M, and an app its own window
//!   (`set_minimized`). Not a window that fills the screen, nor one whose app said that it may not be (the
//!   window shape's `minimize`), nor a dialog by itself: Command-M in one takes its window.
//! - **Only while the dock is there** (`dock_is_there`): the piece with the `dock` runs, its feed is open and its
//!   surface is on the screen. Otherwise the button is drawn switched off, nothing is minimized, and the apps are
//!   told that the desktop has no minimizing (`wm_capabilities`).
//! - **Who brings it back:** a press in the dock (dock.rs), the key that switches apps (switcher.rs), and a
//!   press that leads to it from elsewhere (activation.rs), if it was made after the window was minimized:
//!   what an app still had to answer then, as with a dialog, does not undo it. It comes to its desktop, on
//!   top there, and that desktop comes into sight. An app whose windows are asked to close before the session ends has them
//!   back to ask its question; they go again if the end is called off (closing.rs).
//! - **Hiding an app** (T2537): Command-H, Option-Command-H (every other app) and the bar's menu under the
//!   app's name. All its windows that are on a desktop go the same way, one in full screen too, but with no
//!   picture and no way to the dock: the dock is not told that they are minimized, so the app has its icon
//!   alone there. A press on it, the switcher, a press that leads to one of them and Show All bring back
//!   those that hiding took, and none that the person had minimized. Who is one app is the compositor's own
//!   word (apps.rs), never what a window says of itself. Only while the dock is there; not while the screen is
//!   locked, a question stands or the session ends.
//! - **None is lost.** When the dock goes, they wait `DOCK_WAITS` for its next start, and Command-Tab
//!   reaches them all the while. Then all come back to their desktops, behind what is there, and the
//!   keyboard stays where it is.

use std::{cell::RefCell, time::Duration};

use smithay::{
    desktop::{Window, layer_map_for_output},
    input::keyboard::ModifiersState,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_protocols::xdg::shell::server::xdg_toplevel::WmCapabilities,
        wayland_server::Resource,
    },
    utils::IsAlive,
};

use crate::{
    apps::Which,
    desktops::{DesktopId, MINIMIZED},
    dialogs::{parent_of, root_of},
    mode::{Mode, mode_of},
    state::{Comp, WinData, has_buffer, win_id},
};

/// So long the minimized windows wait for a dock that has gone.
const DOCK_WAITS: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct Minimizing {
    /// The dock is there.
    is_on: bool,
    /// It has gone, and they come back then.
    back: Option<RegistrationToken>,
}

/// The key that minimizes: Command-M, by the letter as the key that locks (lock.rs).
pub fn is_key(letter: impl FnOnce() -> Option<char>, held: &ModifiersState) -> bool {
    held.logo && !(held.ctrl || held.alt || held.shift) && letter() == Some('m')
}

/// What the apps are told that the desktop can do with a window.
pub fn capabilities(minimizes: bool) -> impl Iterator<Item = WmCapabilities> {
    let always = [WmCapabilities::Fullscreen, WmCapabilities::Maximize, WmCapabilities::WindowMenu];
    always.into_iter().chain(minimizes.then_some(WmCapabilities::Minimize))
}

/// The keys that hide the app in front, by the letter as `is_key`'s: Command-H, and with Option every
/// other app (true).
pub fn hide_key(letter: impl FnOnce() -> Option<char>, held: &ModifiersState) -> Option<bool> {
    (held.logo && !(held.ctrl || held.shift) && letter() == Some('h')).then_some(held.alt)
}

/// What the bar's menu says (feed.rs), at a press: `{"hide":"app","window":12}` hides the app whose window
/// that is, `"others"` every other app, and `{"hide":"none"}` brings back every hidden window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    pub hide: Hide,
    pub window: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hide {
    App,
    Others,
    None,
}

/// The desktop that a minimized window goes back to.
pub fn desktop_before(w: &Window) -> Option<DesktopId> {
    Some(w.user_data().get::<RefCell<WinData>>()?.borrow().minimized_from?.0)
}

/// The number of the person's last press as the window was minimized (activation.rs).
fn press_before(w: &Window) -> Option<u64> {
    Some(w.user_data().get::<RefCell<WinData>>()?.borrow().minimized_from?.1)
}

/// Whether hiding was what last took the window off the screen.
fn was_hidden(w: &Window) -> bool {
    w.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().is_hidden)
}

fn set_hidden(w: &Window, to: bool) {
    if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
        d.borrow_mut().is_hidden = to;
    }
}

fn set_before(w: &Window, to: Option<(DesktopId, u64)>) {
    if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
        d.borrow_mut().minimized_from = to;
    }
}

impl Comp {
    pub fn is_minimized(&self, w: &Window) -> bool {
        self.space.away(w) == Some(MINIMIZED)
    }

    /// Minimized by hiding its app: it is no item of the dock's.
    pub fn is_hidden(&self, w: &Window) -> bool {
        self.is_minimized(w) && was_hidden(&root_of(w))
    }

    /// Whether the window was minimized since the person made that press: then it leads there no more, as to
    /// a desktop that they have left since (`go_to_window`). An app may answer a press late, as with the
    /// dialog for a file's name, and the person has put its window away by then.
    pub fn is_minimized_since(&self, w: &Window, press: u64) -> bool {
        self.is_minimized(w) && press_before(&root_of(w)).is_some_and(|before| press <= before)
    }

    /// Whether a window can be minimized now, and its button is live.
    pub fn can_minimize(&self, w: &Window) -> bool {
        self.minimizing.is_on && parent_of(w).is_none() && !matches!(mode_of(w), Mode::Fullscreen { .. }) && !self.is_minimize_disabled(w)
    }

    /// The window goes to the dock, or the one it is a dialog of, with all its dialogs. The keyboard
    /// goes on as when it closes.
    pub fn minimize(&mut self, w: &Window) {
        let root = root_of(w);
        if self.space.element_location(&root).is_none() || self.is_minimized(&root) || !self.can_minimize(&root) {
            tracing::debug!("window {}: it is not minimized: it cannot be, or not now", win_id(&root));
            return;
        }
        self.put_away(&root, false);
        self.minimized_changed();
    }

    /// A window that is on a desktop goes off the screen, with its dialogs: to the dock, or hidden.
    fn put_away(&mut self, root: &Window, is_hidden: bool) {
        let its = self.with_dialogs(root);
        let before = self.desktop_of(root);
        if self.space.is_in_sight(root) {
            self.end_menus_on(self.window_screen(root), "a window is minimized");
            for o in &its {
                self.window_is_put_away(o);
            }
            if !is_hidden {
                self.picture_window(root);
                self.goes_to_dock(root, &its);
            }
        }
        set_before(root, Some((before, self.activation.presses.number())));
        set_hidden(root, is_hidden);
        self.send_away(root, &its, MINIMIZED);
    }

    /// A window that was brought back for a while (closing.rs) goes again as it had gone.
    pub fn minimize_back(&mut self, w: &Window) {
        let root = root_of(w);
        if !was_hidden(&root) {
            return self.minimize(&root);
        }
        if self.space.element_location(&root).is_some() && !self.is_minimized(&root) {
            self.put_away(&root, true);
            self.minimized_changed();
        }
    }

    /// Whether an app may be hidden, or be brought back by the order to show all, now.
    fn hiding_is_free(&mut self) -> bool {
        self.minimizing.is_on && self.closing.is_none() && !self.restore.is_ending() && self.switcher_is_free("hiding")
    }

    /// The app whose window `w` is goes off the screen, or with `others` every other app. The app after it
    /// in the order of use comes to the front; with `others`, the window's own app does.
    pub fn hide_app(&mut self, w: &Window, others: bool) {
        if !self.hiding_is_free() {
            return;
        }
        let root = root_of(w);
        let windows = self.switch_windows();
        let Some(app) = windows.iter().find(|(_, o)| *o == root).map(|(a, _)| a.clone()) else { return };
        // (The one used last goes last, so that the keyboard passes none of those that go.)
        let goes: Vec<Window> = windows.iter().rev().filter(|(a, o)| (*a != app) == others && !self.is_minimized(o)).map(|(_, o)| o.clone()).collect();
        if goes.is_empty() {
            return;
        }
        let front = self.switch_front();
        let is_front_going = front.as_ref().is_none_or(|f| goes.contains(f));
        let next = if !is_front_going {
            None
        } else if others {
            Some(root.clone())
        } else {
            windows.iter().find(|(a, o)| *a != app && self.space.away(o).is_none()).map(|(_, o)| o.clone())
        };
        // (The menu that the order came from goes first, as ended later it would give the keyboard back to a
        // window that is hidden by then.)
        if let Some((serial, grab)) = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?))) {
            self.end_menus(serial, grab);
        }
        for o in &goes {
            self.put_away(o, true);
        }
        self.minimized_changed();
        self.focus_return = None;
        match next {
            Some(n) => {
                let top = self.front_of(&n);
                self.raise_group(&top);
                self.focus_window(&n);
                self.ping_window(&n);
            }
            None if is_front_going => self.keyboard_to_top(),
            None => {}
        }
    }

    /// The hidden windows of the app come back to their desktops, on top in the order they were used.
    pub fn unhide_app(&mut self, app: &Which) {
        let its: Vec<Window> = self.switch_windows().into_iter().rev().filter(|(a, w)| a == app && self.is_hidden(w)).map(|(_, w)| w).collect();
        for w in &its {
            self.comes_back(w, false, false);
        }
    }

    /// As `unhide_app`, for the app whose window `w` is.
    pub fn unhide_app_of(&mut self, w: &Window) {
        let root = root_of(w);
        if let Some((app, _)) = self.switch_windows().into_iter().find(|(_, o)| *o == root) {
            self.unhide_app(&app);
        }
    }

    /// Show All: every hidden window is back, behind what is there, and the keyboard stays where it is.
    fn all_shown(&mut self) {
        let hidden: Vec<Window> = self.switch_windows().into_iter().map(|(_, w)| w).filter(|w| self.is_hidden(w)).collect();
        // (The one used last first, so that each goes under those before it.)
        for w in &hidden {
            self.comes_back(w, true, false);
        }
    }

    /// The bar's word, which counts with a press of the person's on it.
    pub fn hide_said(&mut self, i: usize, say: Say) {
        tracing::debug!("the bar says: hide {:?}, window {:?}", say.hide, say.window);
        if !self.feed_is_pressed(i, "apps to hide") {
            return;
        }
        let window = say.window.and_then(|n| self.windows().find(|w| win_id(w) == n && w.alive()).cloned());
        match (say.hide, window) {
            (Hide::None, _) if self.hiding_is_free() => self.all_shown(),
            (Hide::App, Some(w)) => self.hide_app(&w, false),
            (Hide::Others, Some(w)) => self.hide_app(&w, true),
            _ => tracing::debug!("nothing is hidden or shown: the window is gone, or not now"),
        }
    }

    /// A minimized window is on its desktop again, with its dialogs: on top there, or behind all.
    /// Nothing for one that is not minimized.
    pub fn unminimize(&mut self, w: &Window, is_behind: bool) {
        self.comes_back(w, is_behind, true);
    }

    /// `unminimize`, with `from_dock` false for one that was never seen to go there.
    fn comes_back(&mut self, w: &Window, is_behind: bool, from_dock: bool) {
        let root = root_of(w);
        if !self.is_minimized(&root) {
            return;
        }
        let its = self.with_dialogs(&root);
        let to = self.desktop_of(&root);
        set_before(&root, None);
        self.picture_ends(&root);
        let is_in_sight = self.screens.ids().any(|s| self.screens[s].row.in_sight() == to);
        self.send_back(&its, (!is_in_sight).then_some(to));
        if is_behind {
            // (The top one first, so that they keep their order.)
            for o in its.iter().rev() {
                self.space.lower_element(o);
            }
        }
        if is_in_sight {
            for o in &its {
                if let Some(tl) = o.toplevel() {
                    self.leaving.is_back(tl.wl_surface());
                }
                self.window_enters(o);
            }
            if !is_behind && from_dock {
                self.comes_from_dock(&root, &its);
            }
        }
        self.minimized_changed();
    }

    fn minimized_changed(&mut self) {
        self.tidy_desktops();
        self.dock_changed();
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    /// At each turn of the loop: whether the dock is there may be another matter than before.
    pub fn minimizing_follow(&mut self) {
        // (A window that has come near its place in the dock: its icon.)
        if self.ways.coming_changed() {
            self.dock_changed_at_once();
        }
        let is_on = self.dock_is_there();
        if is_on == self.minimizing.is_on {
            return;
        }
        self.minimizing.is_on = is_on;
        self.xdg_shell_state.replace_capabilities(capabilities(is_on));
        let all: Vec<Window> = self.windows().chain(&self.unmapped).cloned().collect();
        for tl in all.iter().filter_map(Window::toplevel) {
            tl.with_pending_state(|s| s.capabilities.replace(capabilities(is_on)));
        }
        self.configure_all(all.iter());
        // (The buttons.)
        self.schedule_redraw();
        if let Some(token) = self.minimizing.back.take() {
            self.handle.remove(token);
        }
        if is_on || self.space.of(Some(MINIMIZED)).next().is_none() {
            return;
        }
        let timer = self.handle.insert_source(Timer::from_duration(DOCK_WAITS), |_, _, state| {
            state.minimizing.back = None;
            state.all_unminimized();
            TimeoutAction::Drop
        });
        match timer {
            Ok(token) => self.minimizing.back = Some(token),
            Err(_) => self.all_unminimized(),
        }
    }

    fn all_unminimized(&mut self) {
        let roots: Vec<Window> = self.space.of(Some(MINIMIZED)).filter(|w| parent_of(w).is_none()).cloned().collect();
        if !roots.is_empty() {
            tracing::warn!("the dock has gone: {} minimized windows come back", roots.len());
        }
        for w in roots.iter().rev() {
            self.unminimize(w, true);
        }
    }

    fn dock_is_there(&self) -> bool {
        let Some(i) = self.shell.iter().position(|p| p.dock.is_some()).filter(|i| self.feed_has_dock(*i)) else { return false };
        let (dock, client) = (self.shell[i].dock.as_deref(), self.shell[i].client.as_ref());
        self.screens.ids().any(|s| {
            let map = layer_map_for_output(&self.screens[s].output);
            map.layers().any(|l| Some(l.namespace()) == dock && has_buffer(l.wl_surface()) && l.wl_surface().client().map(|c| c.id()).as_ref() == client)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_command_with_the_letter_alone() {
        let held = |logo, ctrl, shift| ModifiersState { logo, ctrl, shift, ..Default::default() };
        assert!(is_key(|| Some('m'), &held(true, false, false)));
        assert!(!is_key(|| Some('n'), &held(true, false, false)));
        for other in [held(false, false, false), held(true, true, false), held(true, false, true), ModifiersState { alt: true, ..held(true, false, false) }] {
            assert!(!is_key(|| Some('m'), &other));
        }
    }

    #[test]
    fn the_keys_that_hide_are_command_and_the_letter_with_or_without_option() {
        let held = |logo, ctrl, alt, shift| ModifiersState { logo, ctrl, alt, shift, ..Default::default() };
        assert_eq!(hide_key(|| Some('h'), &held(true, false, false, false)), Some(false));
        assert_eq!(hide_key(|| Some('h'), &held(true, false, true, false)), Some(true));
        assert_eq!(hide_key(|| Some('g'), &held(true, false, false, false)), None);
        for other in [held(false, false, false, false), held(true, true, false, false), held(true, false, false, true), held(false, false, true, false)] {
            assert_eq!(hide_key(|| Some('h'), &other), None);
        }
    }

    #[test]
    fn the_bar_says_what_is_hidden() {
        let said = |line: &str| serde_json::from_str::<Say>(line).ok().map(|s| (s.hide, s.window));
        assert_eq!(said(r#"{"hide":"app","window":12}"#), Some((Hide::App, Some(12))));
        assert_eq!(said(r#"{"hide":"none"}"#), Some((Hide::None, None)));
        assert_eq!(said(r#"{"hide":"app","window":12,"id":"a"}"#), None);
    }

    #[test]
    fn minimizing_is_told_only_where_it_is() {
        assert!(capabilities(true).any(|c| c == WmCapabilities::Minimize));
        assert_eq!(capabilities(false).filter(|c| *c == WmCapabilities::Minimize).count(), 0);
        assert_eq!((capabilities(false).count(), capabilities(true).count()), (3, 4));
    }
}
