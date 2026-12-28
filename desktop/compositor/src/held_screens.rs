//! **A screen that leaves while dark is not taken for an unplugged one** (T2261). Some monitors,
//! above all on DisplayPort, leave the bus when their signal stops, and are some seconds in coming
//! back. Unplugged, their windows would move to another screen.
//!
//! - A screen that goes while the screens are dark is **held**: its output, windows and desktops
//!   stay as they are, and nothing of it is touched.
//! - It is no longer held once it is back.
//! - Lit again, the held ones have `GRACE` to come back, and one that goes within it is held too.
//!   Then, or as the lock opens if that is sooner, those still gone go as an unplugged screen does.
//! - Behind another session the hold ends, and the screens are followed at the return.
//!
//! The udev backend says what went and came (`sync_screens`); the check says it itself
//! (`test_screen_leaves`, `test_screen_back`). While one is held and the screens are dark, a new
//! monitor is not lit: that would light the room.

use smithay::reexports::calloop::RegistrationToken;

use crate::screens::ScreenId;
use crate::state::Comp;

/// Seconds of the times of unused.rs (shorter for the check) after the screens are lit.
const GRACE: u32 = 10;

#[derive(Default)]
pub struct HeldScreens {
    screens: Vec<ScreenId>,
    /// Runs from the lighting.
    grace: Option<RegistrationToken>,
}

impl Comp {
    /// A screen is gone from the bus. True: it is held, and the caller leaves it as it is.
    pub fn held_gone(&mut self, screen: ScreenId) -> bool {
        if !self.unused.is_off() && self.held_screens.grace.is_none() {
            return false;
        }
        if !self.held_screens.screens.contains(&screen) {
            self.held_screens.screens.push(screen);
            tracing::info!("the screen {} is gone while dark: it is kept", self.screens[screen].output.name());
            self.held_told();
        }
        true
    }

    /// It is there. True: it was held.
    pub fn held_back(&mut self, screen: ScreenId) -> bool {
        let Some(at) = self.held_screens.screens.iter().position(|s| *s == screen) else { return false };
        self.held_screens.screens.remove(at);
        tracing::info!("the screen {} is back", self.screens[screen].output.name());
        self.held_told();
        true
    }

    /// Whether it is away, and kept.
    pub fn is_held(&self, screen: ScreenId) -> bool {
        self.held_screens.screens.contains(&screen)
    }

    /// The lock waits for nothing on one that is away.
    fn held_told(&mut self) {
        let away = self.held_screens.screens.iter().fold(0, |all, s| all | s.bit());
        self.lock.screens_away(away);
    }

    pub fn is_holding(&self) -> bool {
        !self.held_screens.screens.is_empty()
    }

    fn held_clock_off(&mut self) {
        if let Some(t) = self.held_screens.grace.take() {
            self.handle.remove(t);
        }
    }

    /// The screens went dark: what is held stays so until they are lit.
    pub fn held_dark(&mut self) {
        self.held_clock_off();
    }

    /// The screens are lit: the time to come back runs.
    pub fn held_lit(&mut self) {
        self.held_clock_off();
        self.held_screens.grace = self.after(self.unused.seconds(GRACE), |state| {
            state.held_screens.grace = None;
            state.held_over();
        });
        if self.is_holding() {
            // A new monitor waited for this. (Not from here: a screen being added lights too.)
            self.handle.insert_idle(|state| state.sync_screens(true));
        }
    }

    /// What is still gone goes, as unplugged.
    pub fn held_over(&mut self) {
        self.held_clock_off();
        let gone = std::mem::take(&mut self.held_screens.screens);
        if gone.is_empty() {
            return;
        }
        self.held_told();
        for screen in gone {
            if self.screens.has(screen)
                && let Err(e) = self.remove_screen(screen)
            {
                tracing::warn!("a screen that is gone stays: {e}");
            }
        }
        // Its CRTC is switched off, and another monitor may have it.
        self.sync_screens(false);
    }

    /// The screens are no longer ours to say: nothing is held.
    pub fn held_drop(&mut self) {
        self.held_clock_off();
        self.held_screens.screens.clear();
        self.held_told();
    }
}
