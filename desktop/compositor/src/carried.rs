//! What the pointer holds goes along to another desktop (T629; docs/proposals/several-desktops.md, "What is
//! under way").
//!
//! **A window that is moved** stays under the pointer, over the row that moves, with its dialogs and the
//! window that they belong to. It is on the desktop in sight at every moment, so also when it is let go,
//! and it keeps the keyboard. The key, the swipe and the shell move the row as ever.
//!
//! **Held at a side of the screen** for a moment, it moves the row by itself, one desktop, and again as long
//! as it stays there. Not where another screen lies beside: it crosses to that one.
//!
//! **Something dragged out of an app** goes along too. What is under it hears of it once the row is at rest;
//! let go before that it is over nothing, and lands nowhere.
//!
//! Any other press holds the row where it is: an app is in the middle of something with it.

use std::time::Duration;

use smithay::{
    backend::input::InputTime,
    desktop::Window,
    reexports::calloop::{
        RegistrationToken,
        timer::{TimeoutAction, Timer},
    },
    utils::{Logical, Point},
};

use crate::{desktops::Way, dialogs::root_of, screens::ScreenId, state::Comp};

/// How long a window is held at a side before the row moves, and how much longer each time after.
const DWELL: Duration = Duration::from_millis(500);
const AGAIN: Duration = Duration::from_millis(1000);

/// A window held at a side of a screen.
pub struct Dwell {
    at: (ScreenId, Way),
    timer: RegistrationToken,
}

/// The windows that a pass has while something is carried, by the one that all of them belong to.
#[derive(Clone)]
pub struct Carried {
    pub root: Window,
    /// It alone, or all the others.
    pub is_it: bool,
}

impl Carried {
    pub fn has(&self, w: &Window) -> bool {
        (root_of(w) == self.root) == self.is_it
    }
}

impl Comp {
    /// The window that the pointer moves.
    fn moved_window(&self) -> Option<&Window> {
        let moves = self.seat.get_pointer()?.with_grab(|_, g| g.is::<crate::grabs::MoveGrab>()).unwrap_or(false);
        self.grab_window.as_ref().filter(|_| moves)
    }

    /// The window that goes along when the row of `screen` moves, and the one it belongs to.
    pub fn carried(&self, screen: ScreenId) -> Option<(Window, Window)> {
        let w = self.moved_window()?;
        let root = root_of(w);
        (self.window_screen(&root) == screen).then(|| (w.clone(), root))
    }

    /// The same for a pass: what is carried is on no desktop's picture.
    pub fn carried_over(&self, screen: ScreenId) -> Option<Carried> {
        self.screens[screen].row.is_moving().then(|| self.carried(screen))?.map(|(_, root)| Carried { root, is_it: false })
    }

    /// Whether the row may move: no button is held, or what it holds comes along.
    pub fn row_is_free(&self) -> bool {
        self.buttons_down.is_empty() || self.drag.is_some() || self.moved_window().is_some()
    }

    /// The window that the pointer moves is at `pos` now.
    pub fn dwells(&mut self, pos: Point<f64, Logical>) {
        let at = self.side_at(pos);
        if self.dwell.as_ref().map(|d| d.at) == at {
            return;
        }
        self.dwell_ends();
        let Some(at) = at else { return };
        let timer = self.handle.insert_source(Timer::from_duration(DWELL), |_, _, state| match state.dwell.as_ref().map(|d| d.at) {
            Some((screen, way)) if state.moved_window().is_some() && state.screens.has(screen) => {
                state.step_desktop(screen, way);
                TimeoutAction::ToDuration(AGAIN)
            }
            _ => {
                state.dwell = None;
                TimeoutAction::Drop
            }
        });
        match timer {
            Ok(timer) => self.dwell = Some(Dwell { at, timer }),
            Err(e) => tracing::warn!("a window held at the screen's side has no timer, and stays: {e}"),
        }
    }

    /// The window is let go, or away from the side.
    pub fn dwell_ends(&mut self) {
        if let Some(d) = self.dwell.take() {
            self.handle.remove(d.timer);
        }
    }

    /// The side of a screen that a point is at, if no screen lies beyond it.
    fn side_at(&self, pos: Point<f64, Logical>) -> Option<(ScreenId, Way)> {
        let screen = self.screen_at(pos);
        let area = self.output_rect(screen).to_f64();
        let (way, beyond) = if pos.x < area.loc.x + 1.0 {
            (Way::Left, area.loc.x - 1.0)
        } else if pos.x >= area.loc.x + area.size.w - 1.0 {
            (Way::Right, area.loc.x + area.size.w + 1.0)
        } else {
            return None;
        };
        let is_open = !self.screens.ids().any(|s| self.output_rect(s).to_f64().contains((beyond, pos.y)));
        is_open.then_some((screen, way))
    }

    /// From the loop's pass: what is dragged is over something else since the row moved.
    pub fn drag_recheck(&mut self) {
        if std::mem::take(&mut self.drag_passed) && self.drag.is_some() {
            let pos = self.seat.get_pointer().unwrap().current_location();
            self.pointer_to(pos, InputTime::now());
        }
    }
}
