//! A menu that another replaces, as along a menu bar (T2931). Its client destroys the one popup and
//! then makes the next, which has nothing to show until it has been told its size and has answered
//! with a picture: a frame drawn in between has neither menu. So no frame is drawn then: the screen
//! keeps the last one, and the next has the new menu.
//!
//! - **When.** A popup that was given a menu's grab is destroyed, its client having said that it goes
//!   at once (`rouge_popup_exit_v1`), as ours do for a menu that another replaces. The next one may
//!   not have been asked for yet. A menu that closes by itself fades, and waits for nothing, and so
//!   does one of an app that says nothing of how its popups go.
//! - **How long.** Until a popup made since, of the same surface, has its picture; `MOST` at most, then
//!   the screen is drawn as it is (a menu that went with its page has none coming). After a wait that
//!   ran out, no other begins for `MOST`: an app cannot stop the screen.

use std::time::{Duration, Instant};

use smithay::{
    desktop::{PopupKind, PopupManager},
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    wayland::shell::xdg::PopupSurface,
};

use crate::leaving::told_at_once;
use crate::screens::ScreenId;
use crate::menus::popup_parent;
use crate::state::{Comp, has_buffer};

/// The longest that the screen waits for the next menu: several times what one of ours takes.
const MOST: Duration = Duration::from_millis(50);

struct Wait {
    /// The surface that the menu which went had opened from.
    parent: WlSurface,
    /// The popups it had then: the next menu is none of these.
    before: Vec<WlSurface>,
    until: Instant,
}

#[derive(Default)]
pub struct Replaced {
    waits: Option<Wait>,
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
        if !was_menu || !told_at_once(popup.wl_surface()) || self.replaced.not_before.is_some_and(|t| now < t) {
            return;
        }
        if let Some(parent) = popup.get_parent_surface() {
            let before = popups_of(&parent).map(|p| p.wl_surface().clone()).collect();
            self.replaced.waits = Some(Wait { parent, before, until: now + MOST });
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
        let Some(wait) = &self.replaced.waits else { return false };
        let is_here = popups_of(&wait.parent).any(|p| !wait.before.contains(p.wl_surface()) && has_buffer(p.wl_surface()));
        let (now, until) = (Instant::now(), wait.until);
        if is_here || !wait.parent.is_alive() || now >= until {
            if !is_here && now >= until {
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

/// The popups that opened from `parent`.
fn popups_of(parent: &WlSurface) -> impl Iterator<Item = PopupSurface> + '_ {
    let root = std::iter::successors(Some(parent.clone()), popup_parent).last().unwrap_or_else(|| parent.clone());
    PopupManager::popups_for_surface(&root).filter_map(move |(p, _)| {
        let PopupKind::Xdg(p) = p else { return None };
        (p.alive() && p.get_parent_surface().as_ref() == Some(parent)).then_some(p)
    })
}
