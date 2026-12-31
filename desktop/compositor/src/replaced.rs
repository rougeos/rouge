//! A menu that another replaces, as along a menu bar (T2931). Its client destroys the one popup and
//! then makes the next, which has nothing to show until it has been told its size and has answered
//! with a picture: a frame drawn in between has neither menu. So no frame is drawn then: the screen
//! keeps the last one, and the next has the new menu.
//!
//! - **When.** A popup that was given a menu's grab is destroyed, and at the pass another popup of
//!   the same surface has no picture yet. A menu that only closes has none, and goes at once.
//! - **How long.** Until that one has its picture, `MOST` at most; then the screen is drawn as it
//!   is. After a wait that ran out, no other begins for `MOST`: an app cannot stop the screen.

use std::time::{Duration, Instant};

use smithay::{
    desktop::{PopupKind, PopupManager},
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    utils::IsAlive,
    wayland::shell::xdg::PopupSurface,
};

use crate::screens::ScreenId;
use crate::state::{Comp, has_buffer};

/// The longest that the screen waits for the next menu: several times what one of ours takes.
const MOST: Duration = Duration::from_millis(50);

#[derive(Default)]
pub struct Replaced {
    /// The surface that the menu which went had opened from, and until when it is waited for.
    waits: Option<(WlSurface, Instant)>,
    /// A wait ran out: none begins before this.
    not_before: Option<Instant>,
    /// The check's: a new popup is told its size this long after it asks, as by a slow compositor.
    #[cfg(feature = "test-hooks")]
    pub late: Option<Duration>,
}

impl Comp {
    /// A popup is being destroyed, its grab not yet looked at.
    pub fn menu_may_be_replaced(&mut self, popup: &PopupSurface) {
        let was_menu = self.client_grab.as_ref().is_some_and(|g| g.given.iter().any(|p| p.wl_surface() == popup.wl_surface()));
        let now = Instant::now();
        if !was_menu || self.replaced.not_before.is_some_and(|t| now < t) {
            return;
        }
        if let Some(parent) = popup.get_parent_surface() {
            self.replaced.waits = Some((parent, now + MOST));
        }
    }

    /// The check's: whether `popup`'s first configure is left for later (`Replaced::late`).
    #[cfg(feature = "test-hooks")]
    pub fn configure_popup_late(&mut self, popup: &PopupSurface) -> bool {
        let Some(late) = self.replaced.late else { return false };
        let popup = popup.clone();
        self.handle
            .insert_source(Timer::from_duration(late), move |_, _, _: &mut Comp| {
                if popup.alive() && !popup.is_initial_configure_sent() {
                    let _ = popup.send_configure();
                }
                TimeoutAction::Drop
            })
            .is_ok()
    }

    /// Whether this pass of `screen` is left out, for a menu that is on its way.
    pub fn waits_for_menu(&mut self, screen: ScreenId) -> bool {
        let Some((parent, until)) = self.replaced.waits.clone() else { return false };
        let is_coming = parent.is_alive() && {
            let root = std::iter::successors(Some(parent.clone()), crate::state::popup_parent).last().unwrap_or_else(|| parent.clone());
            PopupManager::popups_for_surface(&root).any(|(p, _)| {
                let PopupKind::Xdg(p) = p else { return false };
                p.alive() && p.get_parent_surface().as_ref() == Some(&parent) && !has_buffer(p.wl_surface())
            })
        };
        let now = Instant::now();
        if !is_coming || now >= until {
            if is_coming {
                self.replaced.not_before = Some(now + MOST);
            }
            self.replaced.waits = None;
            return false;
        }
        // (A commit asks for the pass that finds the menu there; this one, for the end of the wait.)
        self.handle
            .insert_source(Timer::from_deadline(until), move |_, _, state: &mut Comp| {
                if state.screens.has(screen) && state.screens[screen].dirty {
                    state.pass_due(screen);
                }
                TimeoutAction::Drop
            })
            .is_ok()
    }
}
