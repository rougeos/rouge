//! The key that brings the keyboard to the dock: Control-F3 (T2613), and on a keyboard whose F3 sends
//! its picture's key without Fn (a Mac's), Control with that key.
//!
//! The dock never takes the keyboard by itself, so it is given it as the menu bar is for its menu
//! (menu_key.rs): first the keyboard, then the key, which the dock is sent as any key. The dock is told
//! on its feed (`"dockKeys"`, how often it was brought the keyboard) and shows where it is.
//!
//! - **The key is the desktop's** whenever a piece has a dock: no window is sent it, also where the dock
//!   can not have the keyboard (the front window there is fullscreen; a menu or another grab is open; a
//!   button is held; a surface holds the keyboard exclusively). Behind the lock and under a question for
//!   an administrator it is any key.
//! - **It stays** while the dock has the keyboard, or a popup of the dock's: a folder, a menu. As that
//!   one closes the dock has it again (`keyboard_after_menu`). A dock that hides is out for as long
//!   (hiding.rs).
//! - **It leaves** at the key again, at Escape, at a press elsewhere, and at the dock's word
//!   `{"dock":"leave"}` (it opened something): the keyboard goes back to the window that had it. It is
//!   gone too as soon as anything else has the keyboard.

use smithay::{
    desktop::find_popup_root_surface,
    input::keyboard::{Keycode, keysyms},
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
};

use crate::state::{Comp, has_buffer};

#[derive(Debug, Default)]
pub struct DockKeys {
    /// The dock's surface, while it has the keyboard by the key.
    on: Option<WlSurface>,
    /// How often the key brought it.
    times: u64,
}

impl DockKeys {
    /// The number that the dock is told; none while it has not the keyboard.
    pub fn told(&self) -> Option<u64> {
        self.on.as_ref().map(|_| self.times)
    }
}

impl Comp {
    /// Whether `code`, pressed now, is Control-F3 with nothing else held, and there is a dock to mean.
    pub fn is_dock_key(&mut self, code: Keycode) -> bool {
        if !self.shell.iter().any(|p| p.dock.is_some()) {
            return false;
        }
        let keyboard = self.seat.get_keyboard().unwrap();
        let held = keyboard.modifier_state();
        if !held.ctrl || held.alt || held.logo || held.shift {
            return false;
        }
        keyboard.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().unwrap();
            // SAFETY: the state is not kept.
            let sym = unsafe { xkb.state() }.key_get_one_sym(code).raw();
            sym == keysyms::KEY_F3 || sym == keysyms::KEY_XF86LaunchA
        })
    }

    /// The key was pressed, and is about to be routed. True: the dock has the keyboard now, and the key
    /// is its. False: the key is nobody's.
    pub fn dock_key_pressed(&mut self) -> bool {
        if self.dock_keys.on.is_some() {
            self.dock_keys_leave();
            return false;
        }
        self.dock_keys_take()
    }

    /// The keyboard to the dock, if it may have it now.
    pub fn dock_keys_take(&mut self) -> bool {
        if !self.takes_system_key() || self.exclusive_layer().is_some() {
            return false;
        }
        let Some(l) = self.dock_surface() else { return false };
        let dock = l.wl_surface().clone();
        let is_seen = has_buffer(&dock) && !self.mode_front_fullscreen(self.surface_screen(&dock));
        if !is_seen || dock.client().is_none_or(|c| self.client_stuck(&c.id())) {
            return false;
        }
        self.focus_layer(&dock);
        if self.seat.get_keyboard().unwrap().current_focus().as_ref() != Some(&dock) {
            return false;
        }
        self.dock_keys.on = Some(dock);
        self.dock_keys.times += 1;
        self.dock_keys_changed();
        true
    }

    /// Whether `surface` is the dock that has the keyboard by the key.
    pub fn dock_keys_has(&self, surface: &WlSurface) -> bool {
        self.dock_keys.on.as_ref() == Some(surface)
    }

    /// Whether the dock's own surface has the keyboard by the key, with nothing open over it: Escape
    /// leaves then.
    pub fn dock_keys_in_front(&self) -> bool {
        self.seat.get_keyboard().and_then(|k| k.current_focus()).is_some_and(|f| self.dock_keys_has(&f))
    }

    /// Whether `surface` is the dock's, or of a popup of its.
    fn is_of_dock(&self, surface: &WlSurface, dock: &WlSurface) -> bool {
        let root = crate::state::tree_root(surface);
        root == *dock || self.popups.find_popup(&root).and_then(|p| find_popup_root_surface(&p).ok()).is_some_and(|r| r == *dock)
    }

    /// The keyboard from the dock back to who had it; its open folder or menu goes.
    pub fn dock_keys_leave(&mut self) {
        let Some(dock) = self.dock_keys.on.take() else { return };
        self.dock_keys_changed();
        let keyboard = self.seat.get_keyboard().unwrap();
        if let Some((serial, grab)) = self.client_grab.as_ref().filter(|g| g.popup_root.as_ref() == Some(&dock)).and_then(|g| Some((g.serial, g.popup.clone()?))) {
            // (The grab's end gives it back: `keyboard_after_menu`, from a dock that takes none.)
            self.end_menus(serial, grab);
        } else if keyboard.current_focus().as_ref() == Some(&dock) {
            let had = self.focus_return.take();
            if !self.give_back(had.as_ref()) {
                self.keyboard_to_nobody();
            }
        }
        // (A dock that hides goes: looked at again now that the keyboard is elsewhere.)
        self.hiding_rule();
    }

    /// A press of the pointer on `surface`, or on nothing: one that is not the dock's takes the keyboard
    /// back. What is open over the dock is closed by the press itself, as any menu is.
    pub fn dock_keys_press(&mut self, surface: Option<&WlSurface>) {
        let Some(dock) = self.dock_keys.on.clone() else { return };
        if surface.is_some_and(|s| self.is_of_dock(s, &dock)) {
            return;
        }
        if self.dock_keys_in_front() {
            self.dock_keys_leave();
        } else {
            self.dock_keys.on = None;
            self.dock_keys_changed();
        }
    }

    /// Who has the keyboard is another: the dock has it no more if that is not the dock's.
    pub fn dock_keys_moved(&mut self, focused: Option<&WlSurface>) {
        let Some(dock) = self.dock_keys.on.clone() else { return };
        if focused.is_none_or(|f| !self.is_of_dock(f, &dock)) {
            self.dock_keys.on = None;
            self.dock_keys_changed();
        }
    }

    fn dock_keys_changed(&mut self) {
        self.hiding_rule();
        self.feed_dock();
    }
}
