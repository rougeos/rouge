//! The key that goes to what waits for the person: Control-Command-N (T2431).
//!
//! A question of the system (questions.rs) and a notification's banner come by themselves and take
//! no keyboard. This key gives it to the question while one stands, else to the banners; with
//! neither, the piece opens the column where the notifications stay.
//!
//! - **Which surface**: the question's, once it is drawn; the banners' is the one whose namespace the
//!   piece's file gives (`banners = …`, pieces.rs), of that piece's process that runs now.
//! - **What the piece hears**: a line of its own on its feed, `{"waiting":"question"}`, `"banner"` or
//!   `"nothing"`. It puts the focus on the first control there, or opens the column. (The column's
//!   piece is told `"nothing"` for two fingers from the touchpad's edge too: edge_swipe.rs.)
//! - **The key is kept**: no client is sent it, and it is no press of the person's on a question. What
//!   counts there as an answer is as without it (questions.rs).
//! - **Again**: the keyboard goes back to the window that had it; from a banner or the column (edge.rs)
//!   to what waits first, if something does. The column goes away as the keyboard leaves it. Escape
//!   gives it back from the banners. On a question Escape is the question's.
//! - **A question of the last half second** does not take the key from a banner: the banner is what
//!   the person saw.
//! - **Not now**: when the menu's key does nothing either (menu_key.rs), or with no piece that has
//!   banners. The key then goes where keys go.

use smithay::{desktop::{LayerSurface, layer_map_for_output}, input::keyboard::Keycode, reexports::wayland_server::protocol::wl_surface::WlSurface};

use crate::state::{Comp, has_buffer};

/// Where the key goes.
#[derive(Debug, PartialEq)]
pub enum Goes {
    To(&'static str, WlSurface),
    /// The keyboard is given back.
    Back,
    /// Nothing waits.
    Nowhere,
}

impl Comp {
    /// Where the key goes, if `code`, pressed now, is it: by the letter, as the key that locks
    /// (lock.rs). None: it is another key, or goes where keys go. (Asked before the key is
    /// routed: the seat's keyboard is held then.)
    pub fn waiting_key_goes(&mut self, code: Keycode) -> Option<Goes> {
        if self.is_waiting_key(code) { self.waiting_place() } else { None }
    }

    /// Whether `code`, pressed now, is Control-Command-N, wherever it may go.
    pub fn is_waiting_key(&mut self, code: Keycode) -> bool {
        let keyboard = self.seat.get_keyboard().unwrap();
        let held = keyboard.modifier_state();
        if !(held.ctrl && held.logo) || held.alt || held.shift {
            return false;
        }
        let letter = keyboard.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().unwrap();
            // SAFETY: neither is kept.
            let (keymap, state) = unsafe { (xkb.keymap(), xkb.state()) };
            crate::layout::latin_letter(keymap, state.key_get_layout(code), code)
        });
        letter == Some('n')
    }

    /// Whether `surface` is that of the banners, on the screen.
    pub fn is_banners(&self, surface: &WlSurface) -> bool {
        self.banners().as_ref() == Some(surface)
    }

    /// Whether `layer` is one the banners' piece shows them on: the running process of the piece
    /// whose file names it. (The column is the same program's, under the file's other name.)
    pub(crate) fn is_banners_layer(&self, layer: &LayerSurface) -> bool {
        self.shell.iter().position(|p| p.banners.is_some()).is_some_and(|i| crate::launcher::is_of(self, layer, i, self.shell[i].banners.as_deref()) == Some(true))
    }

    fn banners(&self) -> Option<WlSurface> {
        self.screens.ids().find_map(|s| {
            let map = layer_map_for_output(&self.screens[s].output);
            map.layers().find(|l| self.is_banners_layer(l) && has_buffer(l.wl_surface())).map(|l| l.wl_surface().clone())
        })
    }

    fn waiting_place(&self) -> Option<Goes> {
        self.shell.iter().position(|p| p.banners.is_some())?;
        if !self.takes_system_key() {
            return None;
        }
        let has = self.seat.get_keyboard().unwrap().current_focus();
        let is_column_open = self.exclusive_layer().is_some();
        let is_seen = |surface: &WlSurface| !self.mode_front_fullscreen(self.surface_screen(surface));
        let banners = self.banners().filter(is_seen);
        let question = self.question_in_sight().filter(|(surface, is_settled)| is_seen(surface) && (*is_settled || banners.is_none()));
        match (question, banners) {
            (Some((surface, _)), _) if has.as_ref() == Some(&surface) => Some(Goes::Back),
            (Some((surface, _)), _) => Some(Goes::To("question", surface)),
            (None, Some(surface)) if has.as_ref() == Some(&surface) => Some(Goes::Back),
            (None, Some(surface)) => Some(Goes::To("banner", surface)),
            (None, None) if is_column_open => Some(Goes::Back),
            (None, None) => self.screens.ids().any(|s| !self.mode_front_fullscreen(s)).then_some(Goes::Nowhere),
        }
    }

    /// The key was pressed, and is kept.
    pub fn waiting_key(&mut self, goes: Goes) {
        if self.exclusive_layer().is_some() {
            // The column: with it the keyboard goes back.
            self.edge_back(crate::edge::Why::Keyboard);
            if goes == Goes::Back {
                return;
            }
        }
        let to = match goes {
            Goes::Back => return self.waiting_back(),
            Goes::To(to, surface) => {
                self.focus_layer(&surface);
                to
            }
            Goes::Nowhere => "nothing",
        };
        if let Some(i) = self.shell.iter().position(|p| p.banners.is_some()) {
            self.feed_event(i, &serde_json::json!({"waiting": to}));
        }
    }

    /// The keyboard goes back to who had it.
    pub fn waiting_back(&mut self) {
        let had = self.focus_return.take();
        if !self.give_back(had.as_ref()) {
            self.keyboard_to_nobody();
        }
    }
}
