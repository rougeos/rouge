//! The key that opens the system menu: Control-Escape (T2200; T1790).
//!
//! The menu is a popup of the menu bar, which never takes the keyboard, and a
//! popup is given its grab only for a serial of input that its client was sent.
//! So the key is not kept and told on the feed: the bar is given the keyboard
//! first, and the key then goes to it as any key does.
//!
//! - **Which surface**: the one whose namespace the piece's file gives
//!   (`menu = …`, pieces.rs), of that piece's process that runs now, on the
//!   screen with the pointer, else on any.
//! - **Not now**: locked; a surface holds the keyboard exclusively; a menu or
//!   another grab is open (the key goes into it); a button is held, or a window
//!   moved from the dock (dock_move.rs); the bar's process is not answering. The
//!   key then goes where keys go.
//! - **Over a full screen window** the bar comes down for its menu and goes as
//!   the menu closes (full_screen_bar.rs). With the keyboard in such a window
//!   its screen is asked first.
//!   While an app is being chosen (switcher.rs) its modifier is held, so this
//!   is another key: the switcher takes its Escape and ends the choice.
//! - **A menu that does not come** (`PATIENCE`): the keyboard goes back to the
//!   window that had it, and the key's serial is forgotten, so that a menu asked
//!   for later is refused. It never opens late over another app.

use std::time::Duration;

use smithay::{
    desktop::layer_map_for_output,
    input::keyboard::{Keycode, keysyms},
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
};

use crate::state::{Comp, has_buffer};

/// How long the bar has to open its menu.
pub const PATIENCE: Duration = Duration::from_millis(250);

#[derive(Debug, Default)]
pub struct MenuKey {
    /// The bar that has the keyboard and has not opened its menu yet, and the
    /// timer of its patience.
    waits: Option<(WlSurface, RegistrationToken)>,
    /// The check's, in place of `PATIENCE`.
    pub patience: Option<Duration>,
}

impl Comp {
    /// Whether `code`, pressed now, is Control-Escape with nothing else held.
    pub fn is_menu_key(&mut self, code: Keycode) -> bool {
        let keyboard = self.seat.get_keyboard().unwrap();
        let held = keyboard.modifier_state();
        if !held.ctrl || held.alt || held.logo || held.shift {
            return false;
        }
        keyboard.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().unwrap();
            // SAFETY: the state is not kept.
            unsafe { xkb.state() }.key_get_one_sym(code).raw() == keysyms::KEY_Escape
        })
    }

    /// Whether a key of the system may move the keyboard now: not locked, no question for an
    /// administrator stands, no surface but the column beside the desktop (edge.rs) holds it for
    /// itself, no menu or other grab is open, nothing is dragged, no window is moved from the dock
    /// (dock_move.rs) and no button is held.
    pub fn takes_system_key(&self) -> bool {
        !self.input_is_taken()
            && self.exclusive_over_edge().is_none()
            && self.drag.is_none()
            && self.dock_move.is_none()
            && self.buttons_down.is_empty()
            && !self.seat.get_keyboard().unwrap().is_grabbed()
    }

    /// The bar's surface to open the menu from, if the key may open it now.
    fn menu_surface(&self) -> Option<WlSurface> {
        if !self.takes_system_key() || self.exclusive_layer().is_some() {
            return None;
        }
        let i = self.shell.iter().position(|p| p.menu.is_some())?;
        let namespace = self.shell[i].menu.as_deref();
        let keyed = self.seat.get_keyboard().unwrap().current_focus().and_then(|f| self.window_of(&f));
        let full = keyed.and_then(|w| self.screens.ids().find(|s| self.front_fullscreen(*s).as_ref() == Some(&w)));
        let first = full.unwrap_or_else(|| self.pointer_screen());
        let mut screens: Vec<_> = self.screens.ids().collect();
        screens.sort_by_key(|s| *s != first);
        screens.into_iter().find_map(|s| {
            let map = layer_map_for_output(&self.screens[s].output);
            let bar = map.layers().find(|l| crate::launcher::is_of(self, l, i, namespace) == Some(true) && has_buffer(l.wl_surface()))?;
            let client = bar.wl_surface().client()?.id();
            (!self.client_stuck(&client)).then(|| bar.wl_surface().clone())
        })
    }

    /// The key was pressed, and is about to be routed.
    pub fn menu_key_pressed(&mut self) {
        let Some(bar) = self.menu_surface() else { return };
        self.menu_key_forget();
        // The visit does not cost the window its press (pointer_hold.rs).
        self.hold_lends();
        self.focus_layer(&bar);
        self.bar_comes_for_the_key(self.surface_screen(&bar));
        let timer = self.handle.insert_source(Timer::from_duration(self.menu_key.patience.unwrap_or(PATIENCE)), |_, _, state| {
            // Once what came in the same turn is done: the popup's grab may be in it.
            state.handle.insert_idle(|state| state.menu_key_overdue());
            TimeoutAction::Drop
        });
        match timer {
            Ok(timer) => self.menu_key.waits = Some((bar, timer)),
            Err(e) => {
                tracing::warn!("the menu's key does nothing: no timer ({e})");
                self.menu_key_give_back(&bar);
            }
        }
    }

    /// Whether `surface` is a bar that has the keyboard for its menu to come.
    pub fn menu_key_waits_on(&self, surface: &WlSurface) -> bool {
        self.menu_key.waits.as_ref().is_some_and(|(bar, _)| bar == surface)
    }

    fn menu_key_forget(&mut self) {
        if let Some((_, timer)) = self.menu_key.waits.take() {
            self.handle.remove(timer);
        }
    }

    fn menu_key_overdue(&mut self) {
        let Some((bar, _)) = self.menu_key.waits.take() else { return };
        let keyboard = self.seat.get_keyboard().unwrap();
        // Still the bar's own surface: no menu took the keyboard from it.
        if keyboard.current_focus().as_ref() == Some(&bar) {
            tracing::debug!("the menu's key: no menu came");
            self.menu_key_give_back(&bar);
        }
    }

    /// The keyboard from `bar` back to who had it, and the bar's input forgotten.
    fn menu_key_give_back(&mut self, bar: &WlSurface) {
        if let Some(client) = bar.client().map(|c| c.id()) {
            self.recent_input.retain(|(_, c)| *c != client);
        }
        let had = self.focus_return.take();
        if !self.give_back(had.as_ref()) {
            self.keyboard_to_nobody();
        }
    }
}
