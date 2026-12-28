//! The row of apps that the desktop's program draws while an app is being chosen (T2208, D264;
//! switcher.rs has the key, the order and the choice). Without it, or while it is late, the key
//! does the same unseen.
//!
//! - **Which surface**: the one whose namespace the piece's file gives (`switcher = NAMESPACE`,
//!   pieces.rs), made by that piece's process that runs now. None is kept between two choices: the
//!   piece makes it as the feed tells it of one, and lets it go after.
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
    desktop::{LayerSurface, layer_map_for_output},
    output::Output,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{IsAlive, Logical, Point, Size},
    wayland::{
        compositor::with_states,
        shell::wlr_layer::{KeyboardInteractivity, LayerSurfaceCachedState},
    },
};

use crate::{
    apps::Which,
    launcher::{call_off_screen, fitted, in_the_middle, is_configured, is_of, tell_size},
    state::{Comp, has_buffer},
};

/// How long a key is held before the row is there: a tap shows nothing.
pub const AFTER: Duration = Duration::from_millis(150);
/// The apps it is told of, at most.
pub const APPS_MAX: usize = 64;

#[derive(Default)]
pub struct SwitcherRow {
    surface: Option<LayerSurface>,
    /// The output in whose layer map it is, while it is on the screen. The main one may be another
    /// by the time it goes.
    shown_on: Option<Output>,
    /// How often it came on the screen.
    shows: u64,
    /// What the piece is told of the choice, without its number. None: nobody chooses.
    told: Option<Value>,
    /// `AFTER`, unless a check says otherwise.
    pub after: Option<Duration>,
    /// The number of that; the newest the piece says it has drawn, and the newest that counts,
    /// as the commits before it are here.
    number: u64,
    said: u64,
    drawn: u64,
    /// `AFTER` is over, for this choice; and the timer that says so.
    is_due: bool,
    due: Option<RegistrationToken>,
    /// A button was pressed on it, in this choice: a word of a choice by the pointer counts.
    is_pressed: bool,
    asked: Size<i32, Logical>,
    had_buffer: bool,
    /// As launcher.rs, for the frame callbacks while it is off the screen.
    called: Option<Duration>,
    tick: Option<RegistrationToken>,
}

impl SwitcherRow {
    /// Its surface, while it is off the screen: what goes to every surface of the output goes to
    /// it too.
    pub fn kept(&self) -> Option<&LayerSurface> {
        self.surface.as_ref().filter(|_| self.shown_on.is_none())
    }

    /// The feed's `switcher`.
    pub fn told(&self) -> Value {
        let mut told = self.told.clone().unwrap_or_default();
        if told.is_object() {
            told["n"] = self.number.into();
        }
        told
    }
}

impl Comp {
    fn switcher_row_piece(&self) -> Option<usize> {
        self.shell.iter().position(|p| p.switcher.is_some())
    }

    /// The control socket's `switcher`.
    pub fn switcher_row_report(&self) -> Value {
        let r = &self.switcher_row;
        json!({"surface": r.surface.is_some(), "shown": r.shown_on.is_some(), "shows": r.shows, "number": r.number, "drawn": r.drawn, "choosing": r.told.is_some()})
    }

    /// At the end of each turn of the loop, when what came in it is done: its commits before what
    /// the piece says of them, and all of a change in one state.
    pub fn switcher_row_turn(&mut self) {
        let Some(i) = self.switcher_row_piece() else { return };
        let now = self.switcher_told();
        if now != self.switcher_row.told {
            let had = std::mem::replace(&mut self.switcher_row.told, now).is_some();
            self.switcher_row.number += 1;
            if self.switcher_row.told.is_none() {
                self.switcher_row_ends();
            } else if !had {
                self.switcher_row_begins();
            }
            self.feed_switcher();
        }
        let is_held = self.shell[i].client.as_ref().is_some_and(|c| self.held.has(c));
        if !is_held {
            self.switcher_row.drawn = self.switcher_row.said;
        }
        self.switcher_row_show();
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
        self.switcher_row_hide();
    }

    /// On the screen, if it may be now.
    fn switcher_row_show(&mut self) {
        let r = &self.switcher_row;
        if r.shown_on.is_some() || !r.is_due || r.told.is_none() || r.drawn != r.number {
            return;
        }
        let Some(l) = r.surface.clone().filter(|l| l.alive() && has_buffer(l.wl_surface())) else { return };
        self.switcher_row_place(l.wl_surface());
        let output = self.screens[self.main_screen()].output.clone();
        if let Err(e) = layer_map_for_output(&output).map_layer(&l) {
            tracing::warn!("the row of apps does not come: {e}");
            return;
        }
        self.switcher_row.shown_on = Some(output);
        self.switcher_row.shows += 1;
        self.layers_changed();
    }

    fn switcher_row_hide(&mut self) {
        let Some(output) = self.switcher_row.shown_on.take() else { return };
        let Some(l) = self.switcher_row.surface.clone() else { return };
        layer_map_for_output(&output).unmap_layer(&l);
        self.layers_changed();
    }

    /// In the middle, and with no keyboard whatever it asks for: that is nobody's while one
    /// chooses.
    fn switcher_row_place(&self, surface: &WlSurface) {
        in_the_middle(surface, self.switcher_row_size());
        with_states(surface, |states| states.cached_state.get::<LayerSurfaceCachedState>().current().keyboard_interactivity = KeyboardInteractivity::None);
    }

    fn switcher_row_size(&self) -> Size<i32, Logical> {
        fitted(self.switcher_row.asked, self.output_rect(self.main_screen()).size)
    }

    /// A layer surface was made: whether it is the row's, which is then not put on the screen yet.
    pub fn switcher_row_made(&mut self, layer: &LayerSurface) -> bool {
        let Some(i) = self.switcher_row_piece() else { return false };
        match is_of(self, layer, i, self.shell[i].switcher.as_deref()) {
            None => return false,
            // Of a process that ended: not taken.
            Some(false) => return true,
            Some(true) => {}
        }
        self.switcher_row_hide();
        if let Some(before) = self.switcher_row.surface.replace(layer.clone()) {
            before.layer_surface().send_close();
        }
        (self.switcher_row.asked, self.switcher_row.had_buffer, self.switcher_row.called) = (Size::default(), false, None);
        true
    }

    /// A layer surface goes, or the surface under one.
    pub fn switcher_row_gone(&mut self, is_it: impl FnOnce(&LayerSurface) -> bool) {
        if self.switcher_row.surface.as_ref().is_some_and(is_it) {
            self.switcher_row_hide();
            self.switcher_row.surface = None;
        }
    }

    /// Shell process `i` ended: its row with it.
    pub fn switcher_row_died(&mut self, i: usize) {
        if self.switcher_row_piece() == Some(i) {
            self.switcher_row_gone(|_| true);
            (self.switcher_row.said, self.switcher_row.drawn) = (0, 0);
        }
    }

    /// A surface committed. True if it is the row's and off the screen: nothing more is to be done
    /// for it.
    pub fn switcher_row_commit(&mut self, surface: &WlSurface) -> bool {
        let Some(l) = self.switcher_row.surface.clone() else { return false };
        if l.wl_surface() != surface {
            return false;
        }
        let has = has_buffer(surface);
        let had = std::mem::replace(&mut self.switcher_row.had_buffer, has);
        self.switcher_row.asked = l.cached_state().size;
        if self.switcher_row.shown_on.is_some() {
            if has {
                self.switcher_row_place(surface);
                return false;
            }
            self.switcher_row_hide();
        }
        // As the launcher's: the commit that takes its picture away begins it anew.
        let is_unmapped = had && !has;
        let first = !is_unmapped && !is_configured(surface);
        if !is_unmapped {
            let answers = self.take_size_asked(l.layer_surface());
            tell_size(&l, self.switcher_row_size(), answers);
        }
        if let Some(i) = self.switcher_row_piece() {
            crate::shell::layer_committed(self, i, l.namespace(), first, has, None);
        }
        self.switcher_row_call();
        true
    }

    /// The screen changed: it is told the size that it may have now.
    pub fn switcher_row_lay(&mut self) {
        let Some(l) = self.switcher_row.surface.clone().filter(IsAlive::alive) else { return };
        if self.switcher_row.shown_on.is_some() {
            self.switcher_row_place(l.wl_surface());
        } else if is_configured(l.wl_surface()) {
            tell_size(&l, self.switcher_row_size(), false);
        }
    }

    /// What it is owed while it is off the screen (launcher.rs, `launcher_call`).
    fn switcher_row_call(&mut self) {
        let Some(l) = self.switcher_row.kept().cloned() else { return };
        let time = self.start.elapsed();
        let due = self.switcher_row.called.map_or(Duration::ZERO, |c| c + self.frame_duration(self.main_screen()));
        let output = self.screens[self.main_screen()].output.clone();
        let (sent, owed) = call_off_screen(&l, &output, time, due);
        if sent {
            self.switcher_row.called = Some(time);
        }
        if owed && self.switcher_row.tick.is_none() {
            let timer = self.handle.insert_source(Timer::from_duration(due.saturating_sub(time)), |_, _, state| {
                state.switcher_row.tick = None;
                state.switcher_row_call();
                TimeoutAction::Drop
            });
            self.switcher_row.tick = timer.ok();
        }
    }

    /// The piece says that it has drawn the state `n`.
    pub fn switcher_row_drawn(&mut self, n: u64) {
        if n <= self.switcher_row.number {
            self.switcher_row.said = n;
        }
    }

    /// The piece says that the app at `at` of the state `n` was pressed on.
    pub fn switcher_row_chosen(&mut self, n: u64, at: usize) {
        if self.switcher_row.shown_on.is_some() && self.switcher_row.is_pressed && n == self.switcher_row.number {
            self.switcher_choose_at(at);
        }
    }

    /// A button goes down at `pos`, while one chooses. True: it was beside the row, ends the choice
    /// and is nobody's. A press on the row, or with no row seen, is left to the caller.
    pub fn switcher_row_press(&mut self, pos: Point<f64, Logical>) -> bool {
        if self.switcher_row.shown_on.is_none() {
            self.switcher_cancel();
            return false;
        }
        let under = self.surface_under(pos).map(|(s, _)| s);
        let mut is_on = false;
        if let (Some(l), Some(under)) = (&self.switcher_row.surface, under) {
            l.with_surfaces(|s, _| is_on |= *s == under);
        }
        if is_on {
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
