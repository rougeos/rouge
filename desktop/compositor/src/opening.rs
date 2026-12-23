//! Nobody has the keyboard while an app opens (T455, its first landing;
//! docs/proposals/type-ahead.md).
//!
//! The person opens an app from the launcher and types on at once. Its window is
//! not there yet, and the one behind is not what they type for. So no window
//! has the keyboard until the app's does, and what is typed meanwhile goes to
//! nobody.
//!
//! - **It begins** when a piece of the shell gets a good token for a press on
//!   one of its own surfaces (activation.rs): the launcher, the strip. Never
//!   for an app's own token: any app may ask for one at each key it is sent.
//!   The window that had the keyboard is drawn as not active; the feed names it
//!   on (feed.rs), so that the bar does not change twice. While the launcher or
//!   a menu is still there, it begins as that goes.
//! - **A key is dropped,** and is no press of the person's: it does not end the
//!   token. Its release is kept too, whoever has the keyboard by then. A
//!   modifier acts on the keyboard as always, so that a window that comes is
//!   told what is held. The compositor's own keys act as always.
//! - **It ends** as a window takes the keyboard: the one that the token brings
//!   forward, or one that the person presses. Escape, any other press that
//!   counts (a button, the launcher's key, a VT switch), the session's pause
//!   and `OPENING`, counted from the press, end it too, and the keyboard goes
//!   back to the window that had it. A surface that takes the keyboard
//!   exclusively (a system prompt) ends it, and gives it back there after.
//! - **Another window that opens** meanwhile does not take the keyboard, unless
//!   nobody had it before.
//! - **An app that does not open:** the shell may have its launcher back to say
//!   so, as long as nothing was typed (launcher.rs, `launcher_asked`). Nobody
//!   has the keyboard then, so it is taken from nobody.
//! - The token is as good as before after `OPENING`, until its press's own end.

use std::time::Duration;

use smithay::{
    desktop::Window,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::protocol::wl_surface::WlSurface,
    },
};

use crate::state::Comp;

/// How long after its press an app's window is waited for. To be tuned: the
/// slowest start measured took 3 s.
pub const OPENING: Duration = Duration::from_secs(5);

struct Wait {
    /// The person's press that it is for.
    press: u64,
    /// The keyboard was taken from who had it: the window, or nobody.
    taken: Option<Option<WlSurface>>,
    /// Something was typed for it, and dropped.
    is_typed: bool,
    /// It did not open: the shell asked for its launcher, to say so.
    is_asked: bool,
    timer: Option<RegistrationToken>,
}

pub struct Opening {
    wait: Option<Wait>,
    /// `OPENING`, shorter for the check.
    pub life: Duration,
}

impl Default for Opening {
    fn default() -> Self {
        Self { wait: None, life: OPENING }
    }
}

impl Comp {
    /// A piece of the shell got a good token for the person's `press`.
    pub fn opening_begins(&mut self, press: u64) {
        if self.opening.wait.as_ref().is_some_and(|w| w.press == press) {
            return;
        }
        let Some(until) = self.activation.presses.made(press).map(|at| at + self.opening.life) else { return };
        self.opening_over("another app opens");
        let timer = self.handle.insert_source(Timer::from_deadline(until), |_, _, state| {
            if let Some(w) = &mut state.opening.wait {
                w.timer = None;
            }
            state.opening_over("no window came");
            TimeoutAction::Drop
        });
        let timer = match timer {
            Ok(t) => Some(t),
            // It could last for ever.
            Err(e) => return tracing::warn!("the keyboard stays where it is while an app opens: no timer ({e})"),
        };
        self.opening.wait = Some(Wait { press, taken: None, is_typed: false, is_asked: false, timer });
        self.opening_take();
    }

    /// A key was dropped: the person types for the window that comes.
    pub fn opening_typed(&mut self) {
        if let Some(w) = &mut self.opening.wait {
            w.is_typed = true;
        }
    }

    /// The shell asks for its launcher, as the app did not open. Whether this
    /// is the first time, nobody has the keyboard and nothing was typed.
    pub fn opening_ask(&mut self) -> bool {
        let first = self.opening.wait.as_mut().filter(|w| w.taken.is_some() && !w.is_typed && !w.is_asked);
        first.map(|w| w.is_asked = true).is_some()
    }

    /// Whether the launcher may still come for that.
    pub fn is_opening_asked(&self) -> bool {
        self.opening.wait.as_ref().is_some_and(|w| w.is_asked && !w.is_typed)
    }

    /// Whether an app opens.
    pub fn is_opening(&self) -> bool {
        self.opening.wait.is_some()
    }

    /// The keyboard to nobody while an app opens, once neither a layer surface
    /// that takes it exclusively nor a menu has it.
    pub fn opening_take(&mut self) {
        let kb = self.seat.get_keyboard().unwrap();
        if self.opening.wait.is_none() || self.exclusive_layer().is_some() || kb.is_grabbed() {
            return;
        }
        let focus = kb.current_focus();
        let returns = self.focus_return.take();
        // A menu of the bar's had it over the window that stayed active.
        let active = || self.space.elements().next_back().filter(|_| self.top_is_active()).cloned();
        let had = focus.as_ref().and_then(|f| self.window_of(f)).or_else(|| returns.and_then(|s| self.window_for_surface(&s))).or_else(active);
        let had = had.and_then(|w| Some(w.toplevel()?.wl_surface().clone()));
        // Taken again: the first answer stays, as no window is active any more.
        if let Some(w) = &mut self.opening.wait {
            w.taken.get_or_insert(had);
        }
        self.windows_inactive();
    }

    /// Who had the keyboard before it was taken for an app that opens, if it
    /// was: a window, or nobody.
    pub fn opening_taken(&self) -> Option<Option<Window>> {
        let taken = self.opening.wait.as_ref()?.taken.as_ref()?;
        // One that went: it goes to the window on top.
        Some(taken.as_ref().and_then(|s| self.window_for_surface(s).or_else(|| self.next_window())))
    }

    /// It ends, and whoever calls sees to the keyboard: the surface of the
    /// window that had it.
    pub fn opening_ends(&mut self) -> Option<WlSurface> {
        let w = self.opening.wait.take()?;
        if let Some(t) = w.timer {
            self.handle.remove(t);
        }
        w.taken.flatten()
    }

    /// It ends with no window: the keyboard goes back.
    pub fn opening_over(&mut self, by: &str) {
        if !self.is_opening() {
            return;
        }
        tracing::debug!("an app opens no longer: {by}");
        let back = self.opening_taken().flatten().filter(|w| self.space.element_location(w).is_some());
        self.opening_ends();
        match back {
            Some(w) => self.focus_window(&w),
            None => self.feed_sync(),
        }
    }
}
