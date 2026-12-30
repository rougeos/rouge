//! Another session is in front (T2314; docs/proposals/several-people.md, section 6): nobody sees
//! anything of this one, and it costs next to nothing until it is back.
//!
//! - **Known in one place:** whose the screens are, as the lock has it (`Lock::is_in_front`). That
//!   goes as the card is paused, and is back before the first frame is made.
//! - **No pass** is queued or begun (render.rs). The return draws, and its first frame is a whole one.
//! - **Who asked for a frame hears that it may draw once a second,** all in one wake-up: the windows
//!   of every desktop, the shell's pieces, the program that draws the locked screen. So a program that
//!   does everything in one thread does not stand still, its downloads neither. Where nobody asks,
//!   nothing wakes. (The picture that the last of these makes to come to the front with is no part of
//!   this: between.rs.)
//! - **Each window's app is told** that nobody sees it (desktops.rs, `tell_seen`), so that it can stop
//!   asking; and that somebody does again before the first frame. The shell's pieces need no word of
//!   their own: their feed says that the screen is locked, as a person's session behind always is.
//! - **The login service is told** that nobody is there (idle.rs, `idle_behind`).

use std::time::Duration;

use smithay::reexports::calloop::{
    RegistrationToken,
    timer::{TimeoutAction, Timer},
};

use crate::{render::FRAME_THROTTLE, state::Comp};

#[derive(Default)]
pub struct Unseen {
    /// The next word to who asked, and when the last one went.
    timer: Option<RegistrationToken>,
    last: Duration,
    /// How often that woke us (for the check).
    pub wakes: u64,
}

impl Comp {
    pub fn is_behind(&self) -> bool {
        !self.lock.is_in_front()
    }

    /// We left the front, or are back there (lock.rs, `lock_on`).
    pub fn unseen_moved(&mut self) {
        self.tell_seen(self.windows());
        if !self.is_behind() {
            if let Some(token) = self.unseen.timer.take() {
                self.handle.remove(token);
            }
            // What was asked for meanwhile, or before the first time here.
            self.schedule_redraw();
            return self.idle_in_front();
        }
        // One time for all, in the place of each one's own.
        let own: Vec<_> = self.screens.ids().filter_map(|s| self.screens[s].overdue_timer.take()).chain(self.away_timer.take()).collect();
        for (token, _) in own {
            self.handle.remove(token);
        }
        self.unseen.last = self.start.elapsed();
        self.unseen_asked();
        self.idle_behind();
    }

    /// Somebody may wait for the word to draw: it goes a second after the last one.
    pub fn unseen_asked(&mut self) {
        if self.unseen.timer.is_some() {
            return;
        }
        let wait = (self.unseen.last + FRAME_THROTTLE).saturating_sub(self.start.elapsed());
        match self.handle.insert_source(Timer::from_duration(wait), |_, _, state| {
            (state.unseen.timer, state.unseen.last) = (None, state.start.elapsed());
            state.unseen.wakes += 1;
            for screen in state.screens.ids() {
                state.answer_frames(screen);
            }
            TimeoutAction::Drop
        }) {
            Ok(token) => self.unseen.timer = Some(token),
            Err(e) => tracing::warn!("frame callbacks: the wake-up for a session behind could not be set ({e}); tried again at the next commit"),
        }
    }
}
