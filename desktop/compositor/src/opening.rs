//! Nobody has the keyboard while an app opens (T455, its first landing;
//! docs/proposals/type-ahead.md).
//!
//! The person opens an app from the launcher and types on at once. Its window is
//! not there yet, and the one behind is not what they type for. So no window
//! has the keyboard until the app's does, and what is typed meanwhile goes to
//! nobody.
//!
//! The rules:
//! - **Who had it** is noted once, as the app is started (`Comp::keyboard_had`):
//!   whether somebody had the keyboard, and which window. Somebody had it, also
//!   if that window goes since, or went under the launcher or a menu.
//! - **It is given back** (`Comp::give_back`) to that window if it is on the
//!   screen, where it stands (its dialogs stay over it), else to the next one
//!   (`next_window`), and to nobody if nobody had it. A dialog that holds the
//!   window by then has it in its place (dialogs.rs).
//! - **A window that nobody asked for** takes the keyboard meanwhile only if
//!   nobody had it.
//! - **One press starts one wait.** A token asked for later for the same press
//!   starts none, however the wait ended; nor does one that is asked for
//!   `OPENING` after its press.
//!
//! - **It begins** when a piece of the shell gets a good token for a press on
//!   one of its own surfaces (activation.rs): the launcher, the strip. Never
//!   for an app's own token: any app may ask for one at each key it is sent;
//!   nor while a surface has the keyboard exclusively that is not the
//!   launcher's. The window that had the keyboard is drawn as not active; the
//!   feed names it on (feed.rs), so that the bar does not change twice. While
//!   the launcher or a menu is still there, the keyboard is taken as that goes,
//!   whatever would have had it then.
//! - **A key is dropped,** and is no press of the person's: it does not end the
//!   token. Also while the launcher's panel, where the app was started, is
//!   still there. Its release is kept too, whoever has the keyboard by then. A
//!   modifier acts on the keyboard as always, so that a window that comes is
//!   told what is held. The compositor's own keys act as always.
//! - **A key typed before the token** went to the launcher's panel, and the
//!   token may name it, as the last event the shell had. No app starts by a
//!   plain key, so the person types already as this begins.
//! - **The second press of a double click** on an app in the launcher goes to
//!   nobody, with its release, and is no press of the person's: the panel has
//!   gone, and it would fall on what was behind. It is one of the first button
//!   by the rule of a bar's double press (decorations.rs, `DOUBLE_PRESS`),
//!   counted from the press that the app was started by. Any other counts.
//! - **It ends** as a window takes the keyboard: the one that the token brings
//!   forward, or one that the person presses. Escape, any other press that
//!   counts (a button, the launcher's key, a VT switch), the session's pause
//!   and `OPENING`, counted from the press, end it too, and the keyboard is
//!   given back. A button does first what it does to what is under the pointer:
//!   what it gives the keyboard to has it, and after a press on the desktop
//!   nobody. A press on the bar or the dock is good for a menu all the same
//!   (state.rs, `bar_keeps_press`). A surface that takes the keyboard
//!   exclusively (a system prompt) ends it, and it is given back after.
//! - **What does not open:** the piece that started it says so, and the wait ends
//!   at once, with the keyboard given back. Only the wait of its own press: not
//!   one that another press started since. The dock says `{"starts":N}` at the
//!   press and `{"unopened":N}` when nothing comes (dock.rs), N its own number,
//!   and only of the last thing it started. Said before the token is asked for,
//!   no wait starts.
//! - **An app that does not open from the launcher:** it may have its panel back
//!   to say so, as long as nothing was typed (launcher.rs, `launcher_asked`), for an
//!   app that was started from the panel, and only for that one. Nobody has the
//!   keyboard then, so it is taken from nobody.
//! - The token is as good as before after `OPENING`, until its press's own end.

use std::time::{Duration, Instant};

use smithay::{
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point, Serial},
};

use crate::{
    decorations::{DOUBLE_PRESS, DOUBLE_PRESS_MOVE},
    state::Comp,
};

/// How long after its press an app's window is waited for. To be tuned: the
/// slowest start measured took 3 s.
pub const OPENING: Duration = Duration::from_secs(5);
/// The first button.
const LEFT: u32 = 0x110;

struct Wait {
    /// The window that had the keyboard, gone or not. None: nobody had it.
    had: Option<WlSurface>,
    /// The keyboard was taken: neither the launcher nor a menu has it any more.
    is_taken: bool,
    /// Which opening of the launcher's panel the app was started from.
    panel: Option<u64>,
    /// Something was typed for it.
    is_typed: bool,
    /// A button is down that may bring a window forward when it is up.
    is_pressed: bool,
    /// It did not open: the shell asked for its launcher, to say so; and the
    /// panel's next picture is there, or is not waited for any more.
    is_asked: bool,
    is_pictured: bool,
    picture: Option<RegistrationToken>,
    timer: Option<RegistrationToken>,
}

pub struct Opening {
    wait: Option<Wait>,
    /// The last press that a wait was asked for.
    press: u64,
    /// The last press of the first button, and where.
    click: Option<(u64, Point<f64, Logical>)>,
    /// `OPENING`, shorter for the check.
    pub life: Duration,
}

impl Default for Opening {
    fn default() -> Self {
        Self { wait: None, press: 0, click: None, life: OPENING }
    }
}

impl Comp {
    /// A piece of the shell got a good token for the person's `press`.
    pub fn opening_begins(&mut self, press: u64) {
        if press <= self.opening.press {
            return;
        }
        self.opening.press = press;
        let panel = self.launcher.opening();
        let until = self.activation.presses.made(press).map(|at| at + self.opening.life).filter(|u| *u > Instant::now());
        let Some(until) = until.filter(|_| panel.is_some() || !self.keyboard_is_kept() || self.question_has_keyboard()) else { return };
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
        let (had, is_typed) = (self.keyboard_had(), self.activation.presses.is_plain());
        self.opening.wait =
            Some(Wait { had, is_taken: false, panel, is_typed, is_pressed: false, is_asked: false, is_pictured: false, picture: None, timer });
        self.opening_take();
    }

    /// Whether the app that opens was started with that press of the person's.
    pub fn opening_is_of(&self, press: u64) -> bool {
        self.is_opening() && self.opening.press == press
    }

    /// Whether an app opens.
    pub fn is_opening(&self) -> bool {
        self.opening.wait.is_some()
    }

    /// Who had the keyboard as the app that opens was started, if one does.
    pub fn opening_had(&self) -> Option<Option<WlSurface>> {
        self.opening.wait.as_ref().map(|w| w.had.clone())
    }

    /// The keyboard to nobody while an app opens, once neither a layer surface
    /// that takes it exclusively nor a menu has it.
    pub fn opening_take(&mut self) {
        let kb = self.seat.get_keyboard().unwrap();
        let is_held = self.keyboard_is_kept() || kb.is_grabbed();
        let Some(w) = self.opening.wait.as_mut().filter(|_| !is_held) else { return };
        if !std::mem::replace(&mut w.is_taken, true) || kb.current_focus().is_some() {
            self.windows_inactive();
        }
    }

    /// A key was dropped: the person types for the window that comes.
    pub fn opening_typed(&mut self) {
        if let Some(w) = &mut self.opening.wait {
            w.is_typed = true;
        }
    }

    /// A press of a button counted as the person's last, where the pointer is.
    pub fn opening_clicked(&mut self, button: u32) {
        if button == LEFT {
            self.opening.click = Some((self.activation.presses.number(), self.seat.get_pointer().unwrap().current_location()));
        }
    }

    /// Whether a press is the second of a double click on the app that opens,
    /// in the launcher.
    pub fn opening_doubles(&self, button: u32) -> bool {
        let Opening { wait: Some(Wait { panel: Some(_), .. }), press, click: Some((clicked, from)), .. } = &self.opening else { return false };
        let went = self.seat.get_pointer().unwrap().current_location() - *from;
        let is_soon = self.activation.presses.made(*press).is_some_and(|at| at.elapsed() < DOUBLE_PRESS);
        button == LEFT && clicked == press && is_soon && went.x.abs() + went.y.abs() < DOUBLE_PRESS_MOVE
    }

    /// A button did all that it does. `waits`: it went down on a window that
    /// comes forward as it is up (the first click). `press`: this one, if it went to a surface, and that
    /// surface's root.
    pub fn opening_button(&mut self, is_down: bool, waits: bool, press: Option<(Serial, WlSurface)>) {
        let Some(w) = &mut self.opening.wait else { return };
        if is_down && waits {
            (w.is_pressed, w.is_typed) = (true, true);
        } else if is_down || (w.is_pressed && self.buttons_down.is_empty()) {
            // The bar's menu is asked for with this press, after the keyboard went back.
            self.bar_keeps_press(press, |state| state.opening_over("a button"));
        }
    }

    /// The shell asks for its launcher, as the app that was started from the
    /// panel at its `opening` did not open. Whether that is the one waited for,
    /// this the first time, and nothing was typed.
    pub fn opening_ask(&mut self, opening: u64) -> bool {
        let first = self.opening.wait.as_mut().filter(|w| w.is_taken && w.panel == Some(opening) && !w.is_typed && !w.is_asked);
        first.map(|w| w.is_asked = true).is_some()
    }

    /// The panel that was asked for has its next picture, or `soon` is over:
    /// the timer goes with the wait.
    pub fn opening_picture_within(&mut self, soon: Duration) {
        let timer = self.handle.insert_source(Timer::from_duration(soon), |_, _, state| {
            if let Some(w) = &mut state.opening.wait {
                w.picture = None;
            }
            state.opening_pictured();
            state.launcher_comes_back();
            TimeoutAction::Drop
        });
        match (timer, &mut self.opening.wait) {
            (Ok(t), Some(w)) => w.picture = Some(t),
            (Ok(t), None) => self.handle.remove(t),
            (Err(e), _) => tracing::warn!("the launcher comes back with its next picture only: no timer ({e})"),
        }
    }

    pub fn opening_pictured(&mut self) {
        if let Some(w) = self.opening.wait.as_mut().filter(|w| w.is_asked) {
            w.is_pictured = true;
        }
    }

    /// Whether the launcher may still come for that, with its picture.
    pub fn is_opening_asked(&self) -> bool {
        self.opening.wait.as_ref().is_some_and(|w| w.is_asked && w.is_pictured && !w.is_typed)
    }

    /// The panel that the app was started from is gone, with its process: the
    /// next one does not come for it.
    pub fn opening_unasked(&mut self) {
        if let Some(w) = &mut self.opening.wait {
            (w.panel, w.is_asked) = (None, false);
        }
    }

    fn opening_end(&mut self) -> Option<Wait> {
        let w = self.opening.wait.take()?;
        for t in [w.timer, w.picture].into_iter().flatten() {
            self.handle.remove(t);
        }
        Some(w)
    }

    /// It ends, and whoever calls sees to the keyboard.
    pub fn opening_ends(&mut self) {
        self.opening_end();
    }

    /// Nothing comes of what was started with `press`: its wait ends, and a token that is only now
    /// asked for starts none.
    pub fn opening_unopened(&mut self, press: u64) {
        if self.opening_is_of(press) {
            self.opening_over("it did not open");
        }
        self.opening.press = self.opening.press.max(press);
    }

    /// It ends with no window: the keyboard is given back, if it was taken.
    pub fn opening_over(&mut self, by: &str) {
        let Some(w) = self.opening_end() else { return };
        tracing::debug!("an app opens no longer: {by}");
        if w.is_taken && !self.give_back(w.had.as_ref()) {
            self.feed_sync();
        }
    }
}
