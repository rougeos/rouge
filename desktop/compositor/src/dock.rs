//! What the dock is told of the person's windows, and the one word it says back (T780, T2390; feed.rs
//! has the feed itself).
//!
//! - **Who**: the piece whose file gives a `dock` (`dock = NAMESPACE`, pieces.rs), the layer surface of
//!   its that shows them. No other piece's feed has any of this, and no client's.
//! - **What it is told**: `"windows":[{"window":12,"id":"org.example.Mail","title":"Inbox",
//!   "front":true}]`, whole at each change: the windows on every desktop, `WINDOWS_MAX` at most, the one
//!   used last first, as the switcher has them (switcher.rs). `program` in place of `id` for what is no
//!   app (apps.rs). `front` is there for the one with the keyboard alone, and `"minimized":true` for one
//!   that is in the dock (minimize.rs). Dialogs are their window's and not listed. A window's number is
//!   never used again.
//! - **A title is private**, and a claim: cleaned as every string of the feed, cut at `TITLE_MAX`, and in
//!   no log, no error and no answer of the control socket. The one in front is told as it changes; those
//!   behind are read again `TITLES_EVERY` at most, so that one that goes on changing there (a terminal's)
//!   does not have the dock drawn at each.
//! - **It says** `{"bring":12}`: that window comes forward with the keyboard, and its desktop with it,
//!   out of the dock if it was minimized.
//!   That needs a press of the person's on the piece, one for each (`feed_is_pressed`), and does nothing
//!   while the screen is locked, nor for a number that no window has.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use smithay::{
    desktop::Window,
    reexports::calloop::{
        RegistrationToken,
        timer::{TimeoutAction, Timer},
    },
};

use crate::{
    apps::Which,
    dialogs::root_of,
    feed::title_of,
    state::{Comp, win_id},
};

/// The windows it is told of, at most.
const WINDOWS_MAX: usize = 64;
/// The longest title it is told, in characters.
const TITLE_MAX: usize = 256;
/// How often the titles of the windows behind are read, at most.
const TITLES_EVERY: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct Dock {
    /// The state line's `windows`.
    told: Value,
    /// The titles in it, by the window's number, and when those behind were last read.
    titles: HashMap<u64, String>,
    read: Option<Instant>,
    /// Reads them again, as one is another by now.
    due: Option<RegistrationToken>,
}

/// `{"bring":12}`.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    bring: u64,
}

impl Dock {
    pub fn told(&self) -> Value {
        self.told.clone()
    }

    /// The piece's feed has gone: nothing is kept of the windows for it.
    pub fn forget(&mut self) {
        (self.told, self.titles, self.read) = Default::default();
    }
}

impl Comp {
    /// Before the piece's state line is made: the windows as they are now.
    pub fn dock_look(&mut self) {
        let now = Instant::now();
        let next = self.dock.read.map(|t| t + TITLES_EVERY).filter(|t| *t > now);
        let front = self.feed_focused().and_then(|s| self.window_for_surface(s)).map(|w| root_of(&w));
        let (mut told, mut titles, mut is_old) = (Vec::new(), HashMap::new(), false);
        for (app, w) in self.switch_windows().into_iter().take(WINDOWS_MAX) {
            let (id, is_front) = (win_id(&w), front.as_ref() == Some(&w));
            let mut title = w.toplevel().map(|t| title_of(t.wl_surface(), TITLE_MAX)).unwrap_or_default();
            if next.is_some()
                && !is_front
                && let Some(was) = self.dock.titles.get(&id).filter(|was| **was != title)
            {
                (title, is_old) = (was.clone(), true);
            }
            let mut one = match app {
                Which::App(id) => json!({"id": id}),
                Which::Program(n) => json!({"program": n}),
            };
            (one["window"], one["title"]) = (id.into(), title.clone().into());
            if is_front {
                one["front"] = true.into();
            }
            if self.is_minimized(&w) {
                one["minimized"] = true.into();
            }
            told.push(one);
            titles.insert(id, title);
        }
        (self.dock.told, self.dock.titles) = (told.into(), titles);
        let Some(next) = next else {
            self.dock.read = Some(now);
            return;
        };
        if is_old {
            self.dock_reads_at(next);
        }
    }

    /// The title of a window behind the front one is another. Before their time has come this makes no
    /// line, however often an app does it.
    pub fn dock_title(&mut self) {
        match self.dock.read.map(|t| t + TITLES_EVERY).filter(|t| *t > Instant::now()) {
            Some(next) => self.dock_reads_at(next),
            None => self.feed_dock(),
        }
    }

    fn dock_reads_at(&mut self, at: Instant) {
        if self.dock.due.is_some() {
            return;
        }
        let timer = self.handle.insert_source(Timer::from_deadline(at), |_, _, state| {
            state.dock.due = None;
            state.feed_dock();
            TimeoutAction::Drop
        });
        // (Without it they are read with the next line.)
        self.dock.due = timer.ok();
    }

    /// The piece's word.
    pub fn dock_said(&mut self, i: usize, say: Say) {
        if self.lock.is_shut() || !self.feed_is_pressed(i, "a window") {
            return;
        }
        let its = |w: &&Window| win_id(w) == say.bring && root_of(w) == **w;
        let Some(w) = self.windows().find(its).cloned() else {
            tracing::debug!("the dock asks for window {}, which is gone", say.bring);
            return;
        };
        // The dock's own menu is open still as a line of it is chosen. Ended after this, it would give the
        // keyboard back to the window before.
        if let Some((serial, grab)) = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?))) {
            self.end_menus(serial, grab);
        }
        if self.switcher_bring(&w) {
            self.focus_window(&w);
            self.ping_window(&w);
            self.pointer_recheck = true;
        }
    }
}
