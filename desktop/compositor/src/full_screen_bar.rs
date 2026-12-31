//! The menu bar over an app in full screen (T1639, D488): it comes down when the pointer is at
//! the top of the screen, or at the menu's key, and crops the app, which is told nothing.
//!
//! - **What is moved**: the top layer's surfaces that keep room at the top edge (the bar), drawn
//!   above the window that fills the screen and moved down as one thing with the desktop's two top
//!   corners (corners.rs). The app's picture, size and state do not change.
//! - **It comes** `WAIT` after the pointer arrives on the screen's top row with no button held. A
//!   press before that is the app's, and calls the coming off until the pointer arrives anew.
//! - **A held pointer** (T1672; [`Comp::bar_pointer_held`]) does not bring it: the menu's key does.
//! - **It goes** `LINGER` after the pointer has left it, if no menu of its is open; at a press in
//!   the app; and, when the key brought it, as soon as its menu is closed.
//! - **While it is out** its strip at the top is nobody's but its own: no press there reaches the
//!   app, also not where the bar takes none itself (`surface_under`).
//! - **The lock, a question of the system**: it is away at once.
//! - **Out or not is kept whether or not a window fills the screen**, so that an app that leaves
//!   full screen and comes back under a pointer at the top cannot keep it away.
//! - **The movement** is the standard Move (kit/docs/motion.md), as the desktop's edge has it
//!   (edge.rs). With reduced motion it is there at once.
//! - **The bar** is on one screen (the main one), and comes only there.

use std::time::Duration;

use smithay::{
    desktop::{LayerSurface, PopupKind, PopupManager, Window, find_popup_root_surface, layer_map_for_output},
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point},
    wayland::{compositor::get_parent, shell::wlr_layer::Layer},
};

use crate::{
    corners::reserves_top,
    screens::ScreenId,
    spring::{BACK, IN, Spring},
    state::{Comp, has_buffer, win_id},
};

/// How long the pointer stays on the top row before the bar comes.
const WAIT: Duration = Duration::from_millis(150);
/// How long it stays after the pointer has left it.
const LINGER: Duration = Duration::from_millis(300);
/// The screen's top row, in points from its top edge.
const TOP_ROWS: f64 = 2.0;

/// What the bar's button to leave full screen says (feed.rs), at a press:
/// `{"full_screen":"leave","window":12}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    pub full_screen: Leave,
    pub window: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Leave {
    Leave,
}

#[derive(Debug, Default)]
pub struct FullScreenBar {
    /// The screen it is over while it is out, or on its way.
    screen: Option<ScreenId>,
    is_out: bool,
    /// Its height, in points: the room it keeps.
    height: f64,
    way: Option<Spring>,
    /// The menu's key brought it: it goes as its menu closes.
    is_by_key: bool,
    /// The screen on whose top row the pointer is: only an arrival there counts.
    at_top: Option<ScreenId>,
    comes: Option<RegistrationToken>,
    goes: Option<RegistrationToken>,
    /// Whether the feed last said that the window with the keyboard is over its whole screen (feed.rs).
    told_full: bool,
}

impl FullScreenBar {
    /// How much of it is down, in points.
    fn down(&self) -> f64 {
        let to = if self.is_out { self.height } else { 0.0 };
        (to + self.way.map_or(0.0, |w| w.left)).clamp(0.0, self.height)
    }
}

impl Comp {
    /// Whether a window holds the pointer by a lock (pointer_hold.rs), so that it has no place on the
    /// screen. A confined one has its place, and reaches the top and the bar there.
    fn bar_pointer_held(&self) -> bool {
        self.hold.is_locked()
    }

    /// The bar's surfaces on a screen: those that keep room at its top edge.
    fn bar_surfaces(&self, screen: ScreenId) -> Vec<LayerSurface> {
        let map = layer_map_for_output(&self.screens[screen].output);
        map.layers_on(Layer::Top).filter(|l| reserves_top(&l.cached_state()) && has_buffer(l.wl_surface())).cloned().collect()
    }

    /// How much of the bar is down over `screen`, in points, and its height. None: it is away.
    pub(crate) fn bar_down(&self, screen: ScreenId) -> Option<(f64, f64)> {
        let bar = &self.full_screen_bar;
        let down = bar.down();
        (bar.screen == Some(screen) && down > 0.0).then_some((down, bar.height))
    }

    /// Whether the bar is down over a full screen window of `screen` and takes the pointer there:
    /// how far its strip reaches from the screen's top, and how far above its place it is, in
    /// points. While it comes the strip is all of it, so that nothing under it is pressed.
    pub(crate) fn bar_reach(&self, screen: ScreenId) -> Option<(f64, f64)> {
        let bar = &self.full_screen_bar;
        if bar.screen != Some(screen) || !self.mode_front_fullscreen(screen) {
            return None;
        }
        let down = bar.down();
        let strip = if bar.is_out { bar.height } else { down };
        (strip > 0.0).then_some((strip, bar.height - down))
    }

    /// Whether the surface is the bar's, or of a popup of it.
    fn bar_has(&self, screen: ScreenId, surface: &WlSurface) -> bool {
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        if let Some(popup) = self.popups.find_popup(&root)
            && let Ok(of) = find_popup_root_surface(&popup)
        {
            root = of;
        }
        self.bar_surfaces(screen).iter().any(|l| l.wl_surface() == &root)
    }

    /// Whether a menu of the bar's is open, or one is about to be (menu_key.rs).
    fn bar_is_used(&self, screen: ScreenId) -> bool {
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        if focus.is_some_and(|f| self.bar_has(screen, &f)) {
            return true;
        }
        // (A menu of its that is told to go is no open one.)
        self.bar_surfaces(screen).iter().any(|l| {
            PopupManager::popups_for_surface(l.wl_surface()).any(|(p, _)| matches!(&p, PopupKind::Xdg(x) if x.alive() && !self.popup_is_gone(x)))
        })
    }

    fn bar_is_under(&self, screen: ScreenId, pos: Point<f64, Logical>) -> bool {
        if self.screen_at(pos) != screen {
            return false;
        }
        pos.y < f64::from(self.output_rect(screen).loc.y) + self.full_screen_bar.height
            || self.surface_under(pos).is_some_and(|(s, _)| self.bar_has(screen, &s))
    }

    /// The pointer moved to `pos`.
    pub fn bar_pointer(&mut self, pos: Point<f64, Logical>) {
        let screen = self.screen_at(pos);
        let is_top = pos.y < f64::from(self.output_rect(screen).loc.y) + TOP_ROWS;
        let was = std::mem::replace(&mut self.full_screen_bar.at_top, is_top.then_some(screen));
        if was != self.full_screen_bar.at_top {
            self.bar_comes_not();
            if is_top && self.buttons_down.is_empty() && self.drag.is_none() && !self.bar_pointer_held() {
                self.bar_waits(screen);
            }
        }
    }

    fn bar_waits(&mut self, screen: ScreenId) {
        let timer = self.handle.insert_source(Timer::from_duration(WAIT), move |_, _, state: &mut Comp| {
            state.full_screen_bar.comes = None;
            if state.full_screen_bar.at_top == Some(screen) && state.buttons_down.is_empty() && state.drag.is_none() && !state.bar_pointer_held() {
                state.bar_comes(screen, false);
            }
            TimeoutAction::Drop
        });
        match timer {
            Ok(t) => self.full_screen_bar.comes = Some(t),
            Err(e) => tracing::warn!("the menu bar's timer could not be set ({e})"),
        }
    }

    fn bar_comes_not(&mut self) {
        if let Some(t) = self.full_screen_bar.comes.take() {
            self.handle.remove(t);
        }
    }

    fn bar_stays(&mut self) {
        if let Some(t) = self.full_screen_bar.goes.take() {
            self.handle.remove(t);
        }
    }

    /// The bar over `screen`, if it may be there and has one.
    fn bar_comes(&mut self, screen: ScreenId, by_key: bool) {
        let height = f64::from(self.corners_top(screen));
        if height <= 0.0 || self.input_is_taken() || self.paused.question().is_some() {
            return;
        }
        if self.full_screen_bar.screen != Some(screen) {
            self.bar_resets();
        }
        self.bar_stays();
        let bar = &mut self.full_screen_bar;
        (bar.screen, bar.height, bar.is_by_key) = (Some(screen), height, by_key);
        if !bar.is_out {
            self.bar_moves(true);
        }
    }

    /// The menu's key opened a menu of the bar of `screen`.
    pub fn bar_comes_for_the_key(&mut self, screen: ScreenId) {
        self.bar_comes(screen, true);
    }

    fn bar_moves(&mut self, is_out: bool) {
        let bar = &mut self.full_screen_bar;
        let at = bar.down();
        bar.is_out = is_out;
        let (to, time) = if is_out { (bar.height, IN) } else { (0.0, BACK) };
        bar.way = (!self.reduced_motion).then(|| Spring::new(at - to, time, bar.way));
        self.bar_moved();
    }

    /// What is under a pointer that stands still may be another now.
    fn bar_moved(&mut self) {
        self.pointer_recheck = true;
        if let Some(screen) = self.full_screen_bar.screen {
            self.schedule_redraw_on(screen.bit());
        }
    }

    fn bar_leaves(&mut self) {
        self.bar_stays();
        if self.full_screen_bar.is_out {
            self.bar_moves(false);
        }
    }

    /// Away at once, with all that was waited for.
    fn bar_resets(&mut self) {
        self.bar_comes_not();
        self.bar_stays();
        let screen = self.full_screen_bar.screen.take();
        let bar = &mut self.full_screen_bar;
        (bar.is_out, bar.way, bar.is_by_key) = (false, None, false);
        if let Some(screen) = screen.filter(|s| self.screens.ids().any(|o| o == *s)) {
            self.pointer_recheck = true;
            self.schedule_redraw_on(screen.bit());
        }
    }

    /// A button went down where the pointer is.
    pub fn bar_pressed(&mut self, pos: Point<f64, Logical>) {
        self.bar_comes_not();
        let Some(screen) = self.full_screen_bar.screen.filter(|_| self.full_screen_bar.is_out) else { return };
        if !self.bar_is_used(screen) && !self.bar_is_under(screen, pos) {
            self.bar_leaves();
        }
    }

    /// Whether `w` is the window in front over the whole of the screen that has the bar: what the bar
    /// over it can leave.
    pub fn is_under_the_bar(&self, w: &Window) -> bool {
        self.front_fullscreen(self.main_screen()).as_ref() == Some(w)
    }

    /// The bar's button: the window in front leaves full screen by the person's way out (mode.rs,
    /// `take_out`), goes back to where it was and keeps the keyboard. Nothing for another window than
    /// that one, while locked or while a question of the system stands.
    pub fn full_screen_said(&mut self, i: usize, say: Say) {
        if !self.feed_is_pressed(i, "full screen to be left") || self.input_is_taken() || self.paused.question().is_some() {
            return;
        }
        let Some(window) = self.front_fullscreen(self.main_screen()).filter(|w| win_id(w) == say.window) else {
            return tracing::debug!("full screen is not left: that window is not the one under the bar");
        };
        self.take_out_with(false);
        self.bar_resets();
        self.focus_window(&window);
    }

    /// Looked at after every turn of the loop: whether it may stay, and whether it is wanted.
    pub fn full_screen_bar_look(&mut self) {
        let full = self.feed_focused().and_then(|s| self.window_for_surface(s)).is_some_and(|w| self.is_under_the_bar(&w));
        if std::mem::replace(&mut self.full_screen_bar.told_full, full) != full {
            self.feed_update();
        }
        if self.input_is_taken() || self.paused.question().is_some() {
            return self.bar_resets();
        }
        let Some(screen) = self.full_screen_bar.screen else { return };
        if !self.screens.ids().any(|s| s == screen) || self.corners_top(screen) <= 0 {
            return self.bar_resets();
        }
        let is_used = self.bar_is_used(screen);
        if !self.full_screen_bar.is_out {
            // A menu that was opened from another, after a moment with none.
            if is_used && self.full_screen_bar.down() > 0.0 {
                self.bar_stays();
                self.bar_moves(true);
            }
            return;
        }
        if is_used {
            return self.bar_stays();
        }
        if self.full_screen_bar.is_by_key {
            return self.bar_leaves();
        }
        let pos = self.seat.get_pointer().map(|p| p.current_location()).unwrap_or_default();
        if self.bar_is_under(screen, pos) || !self.buttons_down.is_empty() {
            return self.bar_stays();
        }
        if self.full_screen_bar.goes.is_some() {
            return;
        }
        let timer = self.handle.insert_source(Timer::from_duration(LINGER), |_, _, state: &mut Comp| {
            state.full_screen_bar.goes = None;
            let Some(screen) = state.full_screen_bar.screen else { return TimeoutAction::Drop };
            let pos = state.seat.get_pointer().map(|p| p.current_location()).unwrap_or_default();
            if !state.bar_is_used(screen) && !state.bar_is_under(screen, pos) && state.buttons_down.is_empty() {
                state.bar_leaves();
            }
            TimeoutAction::Drop
        });
        match timer {
            Ok(t) => self.full_screen_bar.goes = Some(t),
            Err(e) => {
                tracing::warn!("the menu bar's timer could not be set ({e}): it goes now");
                self.bar_leaves();
            }
        }
    }

    /// Whether the bar is on its way on that screen: the next frame has its next step.
    pub fn bar_is_moving(&self, screen: ScreenId) -> bool {
        self.full_screen_bar.screen == Some(screen) && self.full_screen_bar.way.is_some()
    }

    /// A frame of `screen` begins: the bar's next step.
    pub fn bar_frame(&mut self, screen: ScreenId) {
        if !self.bar_is_moving(screen) {
            return;
        }
        let (now, frame) = (self.refresh_us(screen), self.frame_duration(screen));
        self.full_screen_bar.way = self.full_screen_bar.way.and_then(|w| w.step(now, frame));
        // (Gone: nothing is kept of it.)
        if self.full_screen_bar.way.is_none() && !self.full_screen_bar.is_out {
            self.full_screen_bar.screen = None;
        }
        self.pointer_recheck = true;
    }

    /// For the control socket.
    pub fn full_screen_bar_report(&self) -> serde_json::Value {
        let bar = &self.full_screen_bar;
        serde_json::json!({
            "down": bar.down(),
            "height": bar.height,
            "out": bar.is_out,
            "by_key": bar.is_by_key,
            "screen": bar.screen.map(ScreenId::number),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Leave, Say};

    #[test]
    fn the_buttons_word_and_no_other() {
        let said = |line: &str| serde_json::from_str::<Say>(line).ok().map(|s| (s.full_screen, s.window));
        assert_eq!(said(r#"{"full_screen":"leave","window":12}"#), Some((Leave::Leave, 12)));
        assert_eq!(said(r#"{"full_screen":"leave"}"#), None);
        assert_eq!(said(r#"{"full_screen":"enter","window":12}"#), None);
        assert_eq!(said(r#"{"full_screen":"leave","window":12,"id":"a"}"#), None);
    }
}
