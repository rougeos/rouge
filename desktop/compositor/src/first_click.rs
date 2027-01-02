//! The first click on a window behind, for an app that draws with GTK 3 (T1683; README, "The first
//! click on an app that draws with GTK 3").
//!
//! A press on a window behind goes to its app first, and the window comes forward at the release
//! (D213, pointer.rs): the app is sent the release, then the keyboard, then the offer of what is copied.
//! An app that pastes at the release has then not heard of the copy. Most ask for it once the offer is
//! there. One on GTK 3 may paste nothing, or what it copied itself before: GTK 3 answers a request for
//! the types twice when the news of a new copy comes while it waits for them, and the content that is
//! asked for next gets the surplus answer.
//!
//! So such an app has the keyboard and the offer first, and the release `WAIT` later.
//!
//! - **Who waits:** an app on GTK 3 (toolkit.rs), when what is copied is another app's and it does not
//!   have the keyboard yet. Every other release is sent as the hand lets go.
//! - **Its time** is the hand's, so that two quick clicks count as two.
//! - **Nothing overtakes it.** A key, a button, a scroll, a pinch and the pointer leaving the window
//!   send it first. So do the lock, a session that goes behind, and what the app asks for with the
//!   press: a menu, a drag, a move or a resize.
//! - **The pointer moving in the window** is told after it: before, it would be a drag.

use std::time::Duration;

use smithay::{
    backend::input::{ButtonState, InputTime},
    desktop::Window,
    input::pointer::ButtonEvent,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point, SERIAL_COUNTER},
};

use crate::{
    state::{Comp, client_id},
    toolkit::{self, Toolkit},
};

/// From the keyboard and the offer to the release. LibreOffice Writer pasted the right text with 10 ms,
/// also with every processor busy with 30 ms (T1683).
const WAIT: Duration = Duration::from_millis(30);

/// A release that the hand has made and the app has not been sent.
struct Held {
    button: u32,
    time: InputTime,
    window: Window,
    /// When the pointer last moved in the window since.
    moved: Option<InputTime>,
    timer: Option<RegistrationToken>,
}

pub struct FirstClick {
    held: Option<Held>,
    /// `WAIT`; longer for the check, through a test-only variable.
    pub wait: Duration,
}

impl FirstClick {
    /// Whether a release waits (taken.rs).
    pub fn is_waiting(&self) -> bool {
        self.held.is_some()
    }
}

impl Default for FirstClick {
    fn default() -> Self {
        Self { held: None, wait: WAIT }
    }
}

impl Comp {
    /// Whether the app of a window behind is to know of the copy before a click's release.
    pub fn is_told_of_copy_first(&self, window: &Window) -> bool {
        let Some(surface) = window.toplevel().map(|t| t.wl_surface()) else { return false };
        matches!(toolkit::of(surface), Toolkit::Gtk3 | Toolkit::Wx)
            && client_id(window).is_some_and(|c| self.clipboard.is_news_to(&c))
            && !self.keyboard_is_kept()
            && self.space.element_location(window).is_some()
    }

    /// The hand let go: the window comes forward now, and its app is sent the release in a moment.
    pub fn release_waits(&mut self, window: Window, button: u32, time: InputTime) {
        self.first_click.held = Some(Held { button, time, window: window.clone(), moved: None, timer: None });
        self.focus_window(&window);
        // (The wait is from when the app is told, however long this pass of the loop takes.)
        let _ = self.dh.flush_clients();
        let timer = self.handle.insert_source(Timer::from_duration(self.first_click.wait), |_, _, state| {
            state.release_is_sent();
            TimeoutAction::Drop
        });
        match (timer, &mut self.first_click.held) {
            (Ok(t), Some(held)) => held.timer = Some(t),
            (Ok(t), None) => self.handle.remove(t),
            (Err(e), _) => {
                tracing::warn!("a first click's release is sent at once: no timer ({e})");
                self.release_is_sent();
            }
        }
    }

    /// Something else is about to be sent, or to be taken: a release that waits is sent before it.
    pub fn release_comes(&mut self) {
        if let Some(timer) = self.first_click.held.as_mut().and_then(|h| h.timer.take()) {
            self.handle.remove(timer);
        }
        self.release_is_sent();
    }

    fn release_is_sent(&mut self) {
        let Some(Held { button, time, moved, .. }) = self.first_click.held.take() else { return };
        let pointer = self.seat.get_pointer().unwrap();
        let serial = SERIAL_COUNTER.next_serial();
        let to = pointer.current_focus().and_then(|f| f.0.client());
        pointer.button(self, &ButtonEvent { button, state: ButtonState::Released, serial, time });
        pointer.frame(self);
        self.menu_takes_pointer_back();
        if let Some(c) = to {
            self.activation.presses.followed(&c.id(), serial.into());
        }
        if let Some(time) = moved {
            let at = pointer.current_location();
            let under = self.surface_under(at);
            self.pointer_motion(&pointer, at, under, time);
        }
    }

    /// The pointer moves to `at`, over `under`. True if a release waits and it is still in that window:
    /// the app is told after the release. Anywhere else the release is sent first.
    pub fn motion_waits(&mut self, at: Point<f64, Logical>, under: Option<&WlSurface>, time: InputTime) -> bool {
        let Some(held) = &self.first_click.held else { return false };
        if under.and_then(|s| self.window_of(s)).as_ref() != Some(&held.window) {
            self.release_comes();
            return false;
        }
        self.seat.get_pointer().unwrap().set_location(at);
        if let Some(held) = &mut self.first_click.held {
            held.moved = Some(time);
        }
        true
    }
}
