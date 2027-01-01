//! What the dock is told of the person's windows, and the three words it says back (T780, T2390; feed.rs
//! has the feed itself).
//!
//! - **Who**: the piece whose file gives a `dock` (`dock = NAMESPACE`, pieces.rs), the layer surface of
//!   its that shows them. No other piece's feed has any of this, and no client's.
//! - **What it is told**: `"windows":[{"window":12,"id":"org.example.Mail","title":"Inbox",
//!   "front":true}]`, whole at each change: the windows on every desktop, `WINDOWS_MAX` at most, the one
//!   used last first, as the switcher has them (switcher.rs). `program` in place of `id` for what is no
//!   app (apps.rs). `front` is there for the one with the keyboard alone, and `"minimized":true` for one
//!   that is in the dock (minimize.rs), with `"picture":[96,64]`, the size in pixels of the small picture
//!   there is of it (pictures.rs), and `"coming":true` while it is still on its way there and far from it
//!   (to_dock.rs): the dock draws no icon for it then. `"fullscreen":true` is there for one that is, and `"moving":true` for the
//!   one that is moved from the dock now (dock_move.rs). Dialogs are their window's and not listed. A
//!   window's number is never used again.
//! - **A title is private**, and a claim: cleaned as every string of the feed, cut at `TITLE_MAX`, and in
//!   no log, no error and no answer of the control socket.
//! - **When**: the list is made at once as another window is in front, and else `LIST_EVERY` at most,
//!   whatever changed (a title, a dialog, a window that came or went) and however often. A state line for
//!   another reason has it as it was last made. While the screen is locked it is not made and no line has it;
//!   the screen opens with a new one.
//! - **It says** `{"bring":12}`: that window comes forward with the keyboard, and its desktop with it,
//!   out of the dock if it was minimized. Of the window that is in front already, it brings the newest
//!   window in sight that its program made since on another connection, and else does nothing (T2968).
//!   A window brought so that covers an older one of its program, on another connection, brings that
//!   one right beneath it: the one used last, and the newest if none of them ever was; none that is out
//!   of sight. So does an ordinary window of a second connection: a dialog that names no parent cannot
//!   be told from one.
//!   That needs a press of the person's on the piece, one for each (`feed_is_pressed`), and does nothing
//!   where the key that switches windows would not (`switcher_is_free`: the screen is locked, a question of
//!   the system's has the keyboard, or Command-Tab is held), nor for a number that no window has.
//! - **It says** `{"move":12}`, by the same rules: that window comes forward too, and the pointer moves it from
//!   then on, until a press puts it down (dock_move.rs).
//! - **The keyboard**: `"dockKeys":2` while the dock has it by its key (dock_keys.rs), how often it was
//!   brought it; `{"dock":"leave"}` gives it back.
//! - **It says** `{"dock":"look"}` too, once for each app that could not open: a dock that hides is seen for a
//!   while (hiding.rs). For one that does not hide it is nothing.
//! - **It says** `{"starts":7}` at a press on it that starts or opens something, 7 being its own number for
//!   that, and `{"unopened":7}` if nothing comes of it: the wait for its window ends (opening.rs).

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use smithay::{
    desktop::Window,
    reexports::calloop::{
        RegistrationToken,
        timer::{TimeoutAction, Timer},
    },
    utils::IsAlive,
};

use crate::{
    activation::is_of_same_app,
    apps::Which,
    dialogs::root_of,
    feed::title_of,
    mode::{Mode, mode_of},
    state::{Comp, client_id, win_id},
    switcher::used,
};

/// The windows it is told of, at most.
const WINDOWS_MAX: usize = 64;
/// The longest title it is told, in characters.
const TITLE_MAX: usize = 128;
/// How often the list is made while the same window is in front, at most.
pub const LIST_EVERY: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct Dock {
    /// The state line's `windows`; none before the first is made.
    told: Option<Value>,
    /// The window that was in front then, by its own number and not that of the one it is a dialog of: an
    /// app that makes it one and none in turn changes nothing here.
    front: Option<u64>,
    /// When it was made, how often it was, and whether something may be another since.
    at: Option<Instant>,
    made: u64,
    is_old: bool,
    /// Makes it again, as its time has come.
    due: Option<RegistrationToken>,
    /// What the piece last said that it starts: its own number, and the person's press that it was.
    started: Option<(u64, u64)>,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(untagged)]
pub enum Say {
    Bring(Bring),
    Move(Move),
    Look(Look),
    Leave(Leave),
    Starts(Starts),
    Unopened(Unopened),
}

/// `{"bring":12}`.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bring {
    bring: u64,
}

/// `{"move":12}`.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    #[serde(rename = "move")]
    window: u64,
}

/// `{"dock":"look"}`.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    #[serde(rename = "dock")]
    _look: Word,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Word {
    Look,
}

/// `{"dock":"leave"}`: it opened something, and the keyboard it was brought (dock_keys.rs) is done with.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leave {
    #[serde(rename = "dock")]
    _leave: Left,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Left {
    Leave,
}

/// `{"starts":7}`, at a press on the piece that starts or opens something; 7 is the piece's own number for it.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Starts {
    starts: u64,
}

/// `{"unopened":7}`: nothing comes of what it started as 7 (opening.rs).
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unopened {
    unopened: u64,
}

impl Dock {
    pub fn told(&self) -> Option<Value> {
        self.told.clone()
    }

    /// How often the list was made for this start of the piece.
    pub fn made(&self) -> u64 {
        self.made
    }

    /// When it may be made again, if that is still to come.
    fn next(&self) -> Option<Instant> {
        self.at.map(|t| t + LIST_EVERY).filter(|t| *t > Instant::now())
    }
}

impl Comp {
    /// Before the piece's state line is made: the list again, if something changed and it is time.
    pub fn dock_look(&mut self) {
        let focused = self.feed_focused().and_then(|s| self.window_for_surface(s));
        let front = focused.as_ref().map(win_id);
        let is_time = self.dock.told.is_none() || self.dock.front != front || self.dock.is_old && self.dock.next().is_none();
        if self.lock.is_shut() || !is_time {
            return;
        }
        let its_root = focused.map(|w| root_of(&w));
        let mut told = Vec::new();
        for (app, w) in self.switch_windows().into_iter().take(WINDOWS_MAX) {
            let mut one = match app {
                Which::App(id) => json!({"id": id}),
                Which::Program(n) => json!({"program": n}),
            };
            one["window"] = win_id(&w).into();
            one["title"] = w.toplevel().map(|t| title_of(t.wl_surface(), TITLE_MAX)).unwrap_or_default().into();
            if its_root.as_ref() == Some(&w) {
                one["front"] = true.into();
            }
            if matches!(mode_of(&w), Mode::Fullscreen { .. }) {
                one["fullscreen"] = true.into();
            }
            if self.dock_move.as_ref().is_some_and(|m| m.window == w) {
                one["moving"] = true.into();
            }
            // (A hidden one has its app's icon alone: minimize.rs.)
            if self.is_minimized(&w) && !self.is_hidden(&w) {
                one["minimized"] = true.into();
                if self.ways.is_coming(win_id(&w)) {
                    one["coming"] = true.into();
                }
                if let Some((w, h)) = self.window_pictures.size_of(win_id(&w)) {
                    one["picture"] = json!([w, h]);
                }
            }
            told.push(one);
        }
        let dock = &mut self.dock;
        (dock.told, dock.front, dock.at, dock.is_old) = (Some(told.into()), front, Some(Instant::now()), false);
        dock.made += 1;
    }

    /// As `dock_changed`, and the line now: the icon of a window that arrives has no time to wait.
    pub fn dock_changed_at_once(&mut self) {
        self.dock.at = None;
        if let Some(due) = self.dock.due.take() {
            self.handle.remove(due);
        }
        self.dock_changed();
    }

    /// Something in the list may be another: a line once it is time, however often this is called.
    pub fn dock_changed(&mut self) {
        self.dock.is_old = true;
        if self.lock.is_shut() || self.dock.due.is_some() {
            return;
        }
        let Some(next) = self.dock.next() else { return self.feed_dock() };
        let timer = self.handle.insert_source(Timer::from_deadline(next), |_, _, state| {
            state.dock.due = None;
            if state.dock.is_old {
                state.dock_changed();
            }
            TimeoutAction::Drop
        });
        // (Without it the list is made with a later change.)
        self.dock.due = timer.ok();
    }

    /// The piece's feed has gone: nothing is kept of the windows for it.
    pub fn dock_forget(&mut self) {
        if let Some(due) = std::mem::take(&mut self.dock).due {
            self.handle.remove(due);
        }
    }

    /// The piece's word.
    pub fn dock_said(&mut self, i: usize, say: Say) {
        let (number, is_moved) = match say {
            Say::Bring(Bring { bring }) => (bring, false),
            Say::Move(Move { window }) => (window, true),
            Say::Look(_) => return self.hiding_shows(),
            Say::Leave(_) => return self.dock_keys_leave(),
            Say::Starts(Starts { starts }) => return self.dock_starts(i, starts),
            Say::Unopened(Unopened { unopened }) => return self.dock_unopened(unopened),
        };
        if !self.feed_is_pressed(i, "a window") {
            return;
        }
        let its = |w: &&Window| win_id(w) == number && w.alive() && root_of(w) == **w;
        let Some(w) = self.windows().find(its).cloned() else {
            tracing::debug!("the dock asks for window {number}, which is gone");
            return;
        };
        if !self.switcher_is_free("a window out of the dock") {
            tracing::debug!("the dock asks for window {number}, and no window may come forward now");
            return;
        }
        // Its window is in front already, as the piece is told it: nothing moves, but for a dialog
        // that its program shows from another connection (T2968).
        let front = self.feed_focused().and_then(|s| self.window_for_surface(s));
        if !is_moved && front.is_some_and(|f| root_of(&f) == w) {
            if let Some(own) = self.own_since(&w) {
                self.switcher_to(&own);
                self.bring_under(&own);
                self.pointer_recheck = true;
            }
            return;
        }
        // (The dock's own menu is open still as a line of it is chosen, and goes with this.)
        // (A press that leads to a hidden app brings back all that hiding took.)
        self.unhide_app_of(&w);
        if is_moved {
            self.dock_move_begin(&w);
        } else {
            self.switcher_to(&w);
            self.bring_under(&w);
        }
        self.pointer_recheck = true;
    }

    /// The window that `w` was made over comes right beneath it: a toolkit's dialog with no parent,
    /// brought alone, would leave its app's window behind, and the keyboard would go elsewhere as it
    /// closes. Not Command-Tab's to do, which brings all of an app's windows.
    fn bring_under(&mut self, w: &Window) {
        if !self.space.is_in_sight(w) {
            return;
        }
        let Some(under) = self.made_over(w) else { return };
        let front = self.front_of(&under);
        self.raise_group(&front);
        // Over it again, with the keyboard.
        self.focus_window(w);
    }

    /// Of the older windows in sight that the program of `w` has on another connection, the one used
    /// last, and the newest of those never used.
    fn made_over(&self, w: &Window) -> Option<Window> {
        let older = self.windows_in_sight().filter(|o| win_id(o) < win_id(w) && root_of(o) == **o);
        let its = older.filter(|o| client_id(o) != client_id(w) && is_of_same_app(o, w));
        its.max_by_key(|o| (used(o) != 0, used(o), win_id(o))).cloned()
    }

    /// The newest window in sight that the program of `w` has made since it, on another connection:
    /// a toolkit's dialog with no parent, which a press on `w` covers and nothing else brings back.
    fn own_since(&self, w: &Window) -> Option<Window> {
        let is_other = |o: &&Window| client_id(o) != client_id(w) && is_of_same_app(o, w);
        let since = self.windows_in_sight().filter(|o| win_id(o) > win_id(w) && root_of(o) == **o);
        since.filter(is_other).max_by_key(|o| win_id(o)).cloned()
    }

    /// The person's last press is what the piece starts something with, if it went to it.
    fn dock_starts(&mut self, i: usize, number: u64) {
        let presses = &self.activation.presses;
        let is_its = self.shell[i].client.as_ref().is_some_and(|c| presses.to() == Some(c));
        self.dock.started = is_its.then(|| (number, presses.number()));
    }

    fn dock_unopened(&mut self, number: u64) {
        match self.dock.started {
            Some((n, press)) if n == number => self.opening_unopened(press),
            _ => tracing::debug!("the piece says that nothing opens of what is not the last thing it started"),
        }
    }
}
