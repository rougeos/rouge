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
};

use crate::{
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

/// The desktop that a minimized window goes back to.
pub fn desktop_before(w: &Window) -> Option<DesktopId> {
    Some(w.user_data().get::<RefCell<WinData>>()?.borrow().minimized_from?.0)
}

/// The number of the person's last press as the window was minimized (activation.rs).
fn press_before(w: &Window) -> Option<u64> {
    Some(w.user_data().get::<RefCell<WinData>>()?.borrow().minimized_from?.1)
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
        let its = self.with_dialogs(&root);
        let before = self.desktop_of(&root);
        if self.space.is_in_sight(&root) {
            self.end_menus_on(self.window_screen(&root), "a window is minimized");
            for o in &its {
                self.window_is_put_away(o);
            }
            self.picture_window(&root);
            self.goes_to_dock(&root, &its);
        }
        set_before(&root, Some((before, self.activation.presses.number())));
        self.send_away(&root, &its, MINIMIZED);
        self.minimized_changed();
    }

    /// A minimized window is on its desktop again, with its dialogs: on top there, or behind all.
    /// Nothing for one that is not minimized.
    pub fn unminimize(&mut self, w: &Window, is_behind: bool) {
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
            if !is_behind {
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
    fn minimizing_is_told_only_where_it_is() {
        assert!(capabilities(true).any(|c| c == WmCapabilities::Minimize));
        assert_eq!(capabilities(false).filter(|c| *c == WmCapabilities::Minimize).count(), 0);
        assert_eq!((capabilities(false).count(), capabilities(true).count()), (3, 4));
    }
}
