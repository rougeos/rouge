//! The row of apps that the desktop's program draws while an app is being chosen (T2208, D264;
//! switcher.rs has the key, the order and the choice). Without it, or while it is late, the key
//! does the same unseen.
//!
//! - **Which surface**: the one whose namespace the piece's file gives (`switcher = NAMESPACE`;
//!   kept.rs has the surface). None is kept between two choices: the piece makes it as the feed
//!   tells it of one, and lets it go after.
//! - **What it is told** (feed.rs): `"switcher":{"n":7,"at":1,"apps":[{"id":"…","stuck":false,
//!   "asks":false}]}` while one chooses, the apps in the order of the steps, `APPS_MAX` at most;
//!   else `"switcher":null`. `n` is new at each change of the rest, and never used again.
//! - **It says** `{"switcher":"drawn","n":7}` once its picture of that is committed, and
//!   `{"switcher":"choose","n":7,"at":2}` for a press on an app.
//! - **It is seen** `AFTER` the first key at the soonest, and not before it has drawn the newest
//!   state: never an empty or an old picture. It is on the main screen, in the middle, over all
//!   windows, and never has the keyboard. Once seen it stays until the choice is over.
//! - **The pointer**: a press on it is its own; one beside it ends the choice and does nothing
//!   else. Before it is seen a press is as without it (switcher.rs).
//! - Nothing of the list is written to the log, or told to anyone else.

use std::time::Duration;

use serde_json::{Value, json};
use smithay::{
    reexports::calloop::{
        RegistrationToken,
        timer::{TimeoutAction, Timer},
    },
    utils::{Logical, Point},
};

use crate::{
    apps::Which,
    kept::{Kept, Whose},
    state::Comp,
};

/// How long a key is held before the row is there: a tap shows nothing.
pub const AFTER: Duration = Duration::from_millis(150);
/// The apps it is told of, at most.
pub const APPS_MAX: usize = 64;

#[derive(Default)]
pub struct SwitcherRow {
    pub kept: Kept,
    /// What the piece is told of the choice, without its number. None: nobody chooses.
    told: Option<Value>,
    /// `AFTER`, unless a check says otherwise.
    pub after: Option<Duration>,
    /// `AFTER` is over, for this choice; and the timer that says so.
    is_due: bool,
    due: Option<RegistrationToken>,
    /// A button was pressed on it, in this choice: a word of a choice by the pointer counts.
    is_pressed: bool,
}

impl SwitcherRow {
    /// The feed's `switcher`.
    pub fn told(&self) -> Value {
        let mut told = self.told.clone().unwrap_or_default();
        if told.is_object() {
            told["n"] = self.kept.number().into();
        }
        told
    }
}

impl Comp {
    /// The control socket's `switcher`.
    pub fn switcher_row_report(&self) -> Value {
        let mut report = self.switcher_row.kept.report();
        report["choosing"] = json!(self.switcher_row.told.is_some());
        report
    }

    /// At the end of each turn of the loop, when what came in it is done: its commits before what
    /// the piece says of them, and all of a change in one state.
    pub fn switcher_row_turn(&mut self) {
        if self.kept_piece(Whose::Row).is_none() {
            return;
        }
        let now = self.switcher_told();
        if now != self.switcher_row.told {
            let had = std::mem::replace(&mut self.switcher_row.told, now).is_some();
            self.switcher_row.kept.changes();
            if self.switcher_row.told.is_none() {
                self.switcher_row_ends();
            } else if !had {
                self.switcher_row_begins();
            }
            self.feed_switcher();
        }
        self.kept_turn(Whose::Row);
        let r = &self.switcher_row;
        if r.is_due && r.told.is_some() && r.kept.is_drawn() {
            self.kept_show(Whose::Row);
        }
    }

    fn switcher_row_begins(&mut self) {
        (self.switcher_row.is_due, self.switcher_row.is_pressed) = (false, false);
        let timer = self.handle.insert_source(Timer::from_duration(self.switcher_row.after.unwrap_or(AFTER)), |_, _, state: &mut Comp| {
            (state.switcher_row.due, state.switcher_row.is_due) = (None, true);
            TimeoutAction::Drop
        });
        match timer {
            Ok(t) => self.switcher_row.due = Some(t),
            // Better at once than never.
            Err(_) => self.switcher_row.is_due = true,
        }
    }

    fn switcher_row_ends(&mut self) {
        if let Some(t) = self.switcher_row.due.take() {
            self.handle.remove(t);
        }
        (self.switcher_row.is_due, self.switcher_row.is_pressed) = (false, false);
        self.kept_hide(Whose::Row);
    }

    /// The piece says that the app at `at` of the state `n` was pressed on.
    pub fn switcher_row_chosen(&mut self, n: u64, at: usize) {
        if self.switcher_row.kept.is_shown() && self.switcher_row.is_pressed && n == self.switcher_row.kept.number() {
            self.switcher_choose_at(at);
        }
    }

    /// A button goes down at `pos`, while one chooses. True: it was beside the row, ends the choice
    /// and is nobody's. A press on the row, or with no row seen, is left to the caller.
    pub fn switcher_row_press(&mut self, pos: Point<f64, Logical>) -> bool {
        if !self.switcher_row.kept.is_shown() {
            self.switcher_cancel();
            return false;
        }
        if self.surface_under(pos).is_some_and(|(under, _)| self.switcher_row.kept.is_it(&under)) {
            self.switcher_row.is_pressed = true;
            return false;
        }
        let was = self.switching().is_some();
        self.switcher_cancel();
        was
    }
}

/// Who an app is, as the piece is told it: its id, or what its window says of itself (a claim,
/// shown and never trusted).
pub fn id_of_app(app: &Which, claim: impl FnOnce() -> String) -> String {
    match app {
        Which::App(id) => id.clone(),
        Which::Program(_) => claim(),
    }
}
