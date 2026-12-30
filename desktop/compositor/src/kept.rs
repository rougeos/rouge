//! A surface that a piece of the desktop draws and the compositor alone puts on the screen: the row of apps
//! (switcher_row.rs) and the list of words (word_list.rs). The launcher's panel is older, waits for its piece and has a copy of its own of some of
//! this (launcher.rs).
//!
//! - **Which surface**: the one whose namespace the piece's file gives (pieces.rs), made by that piece's
//!   process that runs now. The newest counts, and goes with its process.
//! - **What it shows has a number**: the piece is told a state on the feed, with a number that is new at each
//!   change and never used again, and says `drawn` with it once its picture of that is committed. So an empty
//!   or an old picture is known (`Kept::is_drawn`).
//! - **Off the screen** it is told its size and its scale all the same, which screen they are for and that it is
//!   not on it (launcher.rs, `tell_drawn_for`), and is called for its next frame.
//! - **On the screen** it stands where it is put, whatever it asks for, and never has the keyboard.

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
        wayland_server::{
            Resource,
            protocol::{wl_output::WlOutput, wl_surface::WlSurface},
        },
    },
    utils::{IsAlive, Logical, Size},
    wayland::{
        compositor::with_states,
        shell::wlr_layer::{KeyboardInteractivity, LayerSurfaceCachedState},
    },
};

use crate::{
    launcher::{call_off_screen, fitted, in_the_middle, is_configured, is_of, tell_drawn_for, tell_size},
    screens::ScreenId,
    state::{Comp, has_buffer},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whose {
    Row,
    Words,
}

const ALL: [Whose; 2] = [Whose::Row, Whose::Words];

#[derive(Default)]
pub struct Kept {
    surface: Option<LayerSurface>,
    /// It is in the layer map of a screen.
    is_shown: bool,
    /// How often it came on the screen.
    shows: u64,
    /// The number of the state; the newest that the piece says it has drawn, and the newest that counts, as
    /// the commits before it are here.
    number: u64,
    said: u64,
    drawn: u64,
    /// What its last commit asked for and had.
    asked: Size<i32, Logical>,
    had_buffer: bool,
    /// When its last frame callbacks went out while it was off the screen, and the wake-up for the next.
    called: Option<Duration>,
    tick: Option<RegistrationToken>,
}

impl Kept {
    pub fn is_shown(&self) -> bool {
        self.is_shown
    }

    pub fn number(&self) -> u64 {
        self.number
    }

    /// The state is another one.
    pub fn changes(&mut self) {
        self.number += 1;
    }

    /// Its picture is of the state as it is.
    pub fn is_drawn(&self) -> bool {
        self.drawn == self.number
    }

    /// The piece says that it has drawn the state `n`.
    pub fn draws(&mut self, n: u64) {
        if n <= self.number {
            self.said = n;
        }
    }

    /// Whether `surface` is it, or a part of it.
    pub fn is_it(&self, surface: &WlSurface) -> bool {
        let mut is_it = false;
        if let Some(l) = &self.surface {
            l.with_surfaces(|s, _| is_it |= s == surface);
        }
        is_it
    }

    /// (For the check.)
    pub fn report(&self) -> Value {
        json!({"surface": self.surface.is_some(), "shown": self.is_shown, "shows": self.shows, "number": self.number, "drawn": self.drawn})
    }

    /// Its surface, while it is off the screen: what goes to every surface of an output goes to it too.
    pub fn off_screen(&self) -> Option<&LayerSurface> {
        self.surface.as_ref().filter(|_| !self.is_shown)
    }
}

impl Comp {
    fn kept(&self, whose: Whose) -> &Kept {
        match whose {
            Whose::Row => &self.switcher_row.kept,
            Whose::Words => &self.word_list.kept,
        }
    }

    fn kept_mut(&mut self, whose: Whose) -> &mut Kept {
        match whose {
            Whose::Row => &mut self.switcher_row.kept,
            Whose::Words => &mut self.word_list.kept,
        }
    }

    /// The namespace that piece `i` gives for it.
    fn kept_name(&self, whose: Whose, i: usize) -> Option<&str> {
        match whose {
            Whose::Row => self.shell[i].switcher.as_deref(),
            Whose::Words => self.shell[i].words.as_deref(),
        }
    }

    /// The piece that draws it.
    pub fn kept_piece(&self, whose: Whose) -> Option<usize> {
        (0..self.shell.len()).find(|i| self.kept_name(whose, *i).is_some())
    }

    fn kept_screen(&self, whose: Whose) -> ScreenId {
        match whose {
            Whose::Row => self.main_screen(),
            Whose::Words => self.word_list_screen(),
        }
    }

    fn kept_size(&self, whose: Whose) -> Size<i32, Logical> {
        let room = match whose {
            Whose::Row => self.output_rect(self.kept_screen(whose)).size,
            Whose::Words => self.usable_rect(self.kept_screen(whose)).size,
        };
        fitted(self.kept(whose).asked, room)
    }

    /// It stands where it belongs now. Whether that is another place than before.
    fn kept_place(&mut self, whose: Whose, surface: &WlSurface) -> bool {
        let size = self.kept_size(whose);
        let moves = match whose {
            Whose::Row => {
                in_the_middle(surface, size);
                false
            }
            Whose::Words => self.word_list_place(surface, size),
        };
        with_states(surface, |states| states.cached_state.get::<LayerSurfaceCachedState>().current().keyboard_interactivity = KeyboardInteractivity::None);
        moves
    }

    /// At the end of a turn of the loop: what the piece says it has drawn counts once its commits are done.
    pub fn kept_turn(&mut self, whose: Whose) {
        let Some(i) = self.kept_piece(whose) else { return };
        let is_held = self.shell[i].client.as_ref().is_some_and(|c| self.held.has(c));
        let kept = self.kept_mut(whose);
        if !is_held {
            kept.drawn = kept.said;
        }
    }

    /// On the screen, if it has a picture.
    pub fn kept_show(&mut self, whose: Whose) {
        let kept = self.kept(whose);
        let Some(l) = kept.off_screen().filter(|l| l.alive() && has_buffer(l.wl_surface())).cloned() else { return };
        self.kept_place(whose, l.wl_surface());
        let output = self.screens[self.kept_screen(whose)].output.clone();
        if let Err(e) = layer_map_for_output(&output).map_layer(&l) {
            tracing::warn!("a surface that was off the screen does not come ({whose:?}): {e}");
            return;
        }
        let kept = self.kept_mut(whose);
        kept.is_shown = true;
        kept.shows += 1;
        self.layers_changed();
    }

    /// It is on the screen, and may belong somewhere else by now.
    pub fn kept_follow(&mut self, whose: Whose) {
        let Some(l) = self.kept(whose).surface.clone().filter(IsAlive::alive) else { return };
        let output = self.screens[self.kept_screen(whose)].output.clone();
        if !layer_map_for_output(&output).layers().any(|other| *other == l) {
            self.kept_hide(whose);
            return self.kept_show(whose);
        }
        if self.kept_place(whose, l.wl_surface()) {
            layer_map_for_output(&output).arrange();
            self.pointer_recheck = true;
            self.schedule_redraw();
        }
    }

    pub fn kept_hide(&mut self, whose: Whose) {
        let kept = self.kept_mut(whose);
        if !std::mem::take(&mut kept.is_shown) {
            return;
        }
        let Some(l) = kept.surface.clone() else { return };
        for screen in self.screens.ids() {
            let output = &self.screens[screen].output;
            let mut map = layer_map_for_output(output);
            if map.layers().any(|other| *other == l) {
                map.unmap_layer(&l);
                tell_drawn_for(&l, output, true);
            }
        }
        self.layers_changed();
        // A frame callback it asked for on the screen is in no screen's pass now, and a program waits for it
        // before it draws again: here the empty list, or the next one.
        self.kept_call(whose);
    }

    /// A layer surface was made: whether it is one of these, which is then not put on the screen yet.
    pub fn kept_made(&mut self, layer: &LayerSurface) -> bool {
        for whose in ALL {
            let is_its = self.kept_piece(whose).and_then(|i| is_of(self, layer, i, self.kept_name(whose, i)));
            match is_its {
                None => continue,
                // Of a process that ended: not taken.
                Some(false) => return true,
                Some(true) => {}
            }
            self.kept_hide(whose);
            let kept = self.kept_mut(whose);
            (kept.asked, kept.had_buffer, kept.called) = (Size::default(), false, None);
            if let Some(before) = kept.surface.replace(layer.clone()) {
                before.layer_surface().send_close();
            }
            return true;
        }
        false
    }

    /// A layer surface goes, or the surface under one.
    pub fn kept_gone(&mut self, is_it: impl Fn(&LayerSurface) -> bool) {
        for whose in ALL {
            if self.kept(whose).surface.as_ref().is_some_and(&is_it) {
                self.kept_hide(whose);
                self.kept_mut(whose).surface = None;
            }
        }
    }

    /// Shell process `i` ended: its surfaces with it.
    pub fn kept_died(&mut self, i: usize) {
        for whose in ALL {
            if self.kept_piece(whose) == Some(i) {
                self.kept_hide(whose);
                let kept = self.kept_mut(whose);
                (kept.surface, kept.said, kept.drawn) = (None, 0, 0);
            }
        }
    }

    /// A surface committed. True if it is one of these and off the screen: nothing more is to be done for it.
    pub fn kept_commit(&mut self, surface: &WlSurface) -> bool {
        let is_its = |w: &Whose| self.kept(*w).surface.as_ref().is_some_and(|l| l.wl_surface() == surface);
        let Some(whose) = ALL.into_iter().find(is_its) else { return false };
        let Some(l) = self.kept(whose).surface.clone() else { return false };
        let has = has_buffer(surface);
        let kept = self.kept_mut(whose);
        let had = std::mem::replace(&mut kept.had_buffer, has);
        kept.asked = l.cached_state().size;
        if kept.is_shown {
            if has {
                self.kept_place(whose, surface);
                return false;
            }
            self.kept_hide(whose);
        }
        // As the launcher's: the commit that takes its picture away begins it anew.
        let is_unmapped = had && !has;
        let first = !is_unmapped && !is_configured(surface);
        if !is_unmapped {
            let answers = self.take_size_asked(l.layer_surface());
            tell_size(&l, self.kept_size(whose), answers);
        }
        if let Some(i) = self.kept_piece(whose) {
            crate::shell::layer_committed(self, i, l.namespace(), first, has, None);
        }
        self.kept_call(whose);
        true
    }

    /// The screen changed: each is told the size that it may have now.
    pub fn kept_lay(&mut self) {
        for whose in ALL {
            let Some(l) = self.kept(whose).surface.clone().filter(IsAlive::alive) else { continue };
            if self.kept(whose).is_shown {
                self.kept_place(whose, l.wl_surface());
            } else if is_configured(l.wl_surface()) {
                tell_size(&l, self.kept_size(whose), false);
                tell_drawn_for(&l, &self.screens[self.kept_screen(whose)].output, false);
            }
        }
    }

    /// A client bound a screen. What it has off the screen is on none, and is told of this one too where that is the
    /// one it is drawn for: that it came on it and left it.
    pub fn kept_bound(&self, output: &Output, bound: &WlOutput) {
        let panel = self.launcher.kept().map(|l| (l, self.main_screen()));
        for (l, screen) in panel.into_iter().chain(self.kept_off_screen()) {
            if self.screens[screen].output == *output && l.wl_surface().client() == bound.client() {
                l.with_surfaces(|s, _| {
                    s.enter(bound);
                    s.leave(bound);
                });
            }
        }
    }

    /// Those that are off the screen, with the screen that they would come to.
    pub fn kept_off_screen(&self) -> impl Iterator<Item = (&LayerSurface, ScreenId)> {
        ALL.into_iter().filter_map(move |whose| Some((self.kept(whose).off_screen()?, self.kept_screen(whose))))
    }

    /// What it is owed while it is off the screen (launcher.rs, `launcher_call`).
    fn kept_call(&mut self, whose: Whose) {
        let Some(l) = self.kept(whose).off_screen().cloned() else { return };
        let screen = self.kept_screen(whose);
        let time = self.start.elapsed();
        let due = self.kept(whose).called.map_or(Duration::ZERO, |c| c + self.frame_duration(screen));
        let output = self.screens[screen].output.clone();
        let (sent, owed) = call_off_screen(&l, &output, time, due);
        if sent {
            self.kept_mut(whose).called = Some(time);
        }
        if owed && self.kept(whose).tick.is_none() {
            let timer = self.handle.insert_source(Timer::from_duration(due.saturating_sub(time)), move |_, _, state| {
                state.kept_mut(whose).tick = None;
                state.kept_call(whose);
                TimeoutAction::Drop
            });
            self.kept_mut(whose).tick = timer.ok();
        }
    }
}
