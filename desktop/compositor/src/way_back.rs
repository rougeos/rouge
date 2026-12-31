//! The way back to the desktop that always works (D84, D575; docs/proposals/way-back.md): Command-Escape, or a
//! swipe up with three or four fingers on a touchpad. The compositor takes both before any program, so none
//! can keep them.
//!
//! **What it does.** Every window of the desktop that each screen shows slides out past the screen's side, and
//! the wallpaper, the menu bar and the dock are seen. No app keeps the pointer or the keyboard, and no menu
//! stays. The windows go to a desktop that no screen has (`SHOWN`, desktops.rs): they keep their places, order,
//! sizes and modes, so the same again brings back what was. A window in full screen keeps that mode too: it is
//! out of full screen on the screen, and its app is told `suspended`, no more. Nothing waits for an app.
//!
//! **What ends the shown desktop:** the action again, or a person's act that leads to a window (the dock, the
//! switcher, a link, another desktop, a new window from a press made after the action). All come back, then that
//! one comes forward. A window that nobody asked for, or asked for before the action, joins those away and asks
//! for attention (`way_back_window_came`).
//!
//! **What it does not do:** nothing over the locked screen or a sign-in that arrives. A question of the system
//! stays, with the keyboard it has. Personal setup is put away (personal_setup.rs).
//!
//! **The movement** is the standard Move (kit/docs/motion.md): a spring with no bounce, 0.4 s out and 0.3 s
//! back, turned round midway at the speed it has, and at once with reduced motion. It is only drawn: a window
//! that slides has its place plus a slide (placed.rs, `drawn_location`), and no pointer finds it.

use smithay::{
    desktop::Window,
    input::keyboard::{Keycode, ModifiersState, keysyms},
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    utils::{Logical, Point},
};

use crate::{
    desktops::SHOWN,
    spring::{BACK, IN, Spring},
    state::{Comp, win_id},
};

/// The whole way, as the spring counts it (its "at rest" is in points).
const PATH: f64 = 1000.0;
/// Beyond the screen's edge, so that no shadow is left to be seen.
const BEYOND: i32 = 80;

#[derive(Default)]
pub struct WayBack {
    /// The desktop is shown: the windows are on `SHOWN`, or on their way there.
    is_shown: bool,
    /// Those that slide.
    moving: Vec<Window>,
    /// Who had the keyboard as they went.
    keyboard: Option<WlSurface>,
    /// The number of the person's last press as they went (activation.rs).
    press: u64,
    /// How far they are gone: 0 they stand at their places, 1 they are out.
    at: f64,
    spring: Option<Spring>,
    /// Fingers have them (swipe.rs).
    is_held: bool,
}

impl WayBack {
    pub fn is_shown(&self) -> bool {
        self.is_shown
    }

    /// Whether windows are seen between their places and out of the screen.
    pub fn is_sliding(&self) -> bool {
        self.spring.is_some() || self.is_held
    }

    fn target(&self) -> f64 {
        f64::from(u8::from(self.is_shown))
    }
}

/// Whether the key pressed is Command-Escape. `first`: the key's first-level symbol.
pub fn is_key(first: Option<u32>, held: &ModifiersState) -> bool {
    first == Some(keysyms::KEY_Escape) && held.logo && !(held.ctrl || held.alt || held.shift)
}

/// The same by the keys that are down, by their first-level symbols: for a press that is looked at as it
/// arrives, before what waits in front of it is done (`key_input`).
fn is_chord(first: u32, held: impl Iterator<Item = u32>) -> bool {
    let (mut command, mut other) = (false, false);
    for sym in held {
        match sym {
            keysyms::KEY_Super_L | keysyms::KEY_Super_R => command = true,
            keysyms::KEY_Control_L | keysyms::KEY_Control_R | keysyms::KEY_Alt_L | keysyms::KEY_Alt_R | keysyms::KEY_Shift_L | keysyms::KEY_Shift_R => other = true,
            _ => {}
        }
    }
    first == keysyms::KEY_Escape && command && !other
}

impl Comp {
    /// Whether this press, as it arrives, is the way back: what is down is what will be down once all that
    /// waits is done (typing.rs, `Waiting`).
    pub fn is_way_back_arriving(&mut self, code: Keycode) -> bool {
        let kb = self.seat.get_keyboard().unwrap();
        let mut down = kb.pressed_keys();
        self.typing.lets_be_down(&mut down);
        kb.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().unwrap();
            // SAFETY: the state is not kept.
            let state = unsafe { xkb.state() };
            let keymap = state.get_keymap();
            let first = |code: Keycode| keymap.key_get_syms_by_level(code, state.key_get_layout(code), 0).first().map_or(0, |s| s.raw());
            is_chord(first(code), down.iter().map(|k| first(*k)))
        })
    }

    /// Whether the way back may be taken at all now.
    pub fn way_back_is_free(&self) -> bool {
        !self.lock.is_shut() && !self.lock.is_arriving()
    }

    /// The action: the desktop is shown, or the windows come back.
    pub fn way_back(&mut self) {
        if !self.way_back_is_free() {
            return;
        }
        if self.personal_setup_in_front() {
            return self.personal_setup_puts_away();
        }
        // What is held for a typing method is done first, by the rule of a shortcut.
        self.typing_settles();
        if self.way_back.is_shown {
            self.way_back_returns(true);
        } else {
            self.way_back_takes();
        }
    }

    /// Every window in sight goes.
    fn way_back_takes(&mut self) {
        // (Personal setup with a question over it: what is under it stays.)
        if self.desktop_is_covered() {
            return;
        }
        self.swipe_ends_for_good();
        if self.dock_move.is_some() {
            self.dock_move_back();
        }
        self.launcher_forget();
        self.launcher_close("the way back to the desktop");
        self.row_begins();
        self.rows_rest();
        self.hold_leaves();
        let windows: Vec<Window> = self.windows_in_sight().cloned().collect();
        if windows.is_empty() {
            return;
        }
        for w in &windows {
            self.end_move_resize(w);
        }
        self.release_input(&windows, None);
        let had = self.keyboard_had().filter(|s| self.window_for_surface(s).is_some_and(|w| windows.contains(&w)));
        self.opening_ends();
        let w = &mut self.way_back;
        (w.is_shown, w.keyboard, w.press) = (true, had, self.activation.presses.number());
        self.way_back_moving(windows.clone());
        self.hide(&windows, SHOWN);
        // A layer's keyboard, a question's say, stays with it.
        self.focus_return = None;
        let focus = self.seat.get_keyboard().unwrap().current_focus();
        if focus.is_none_or(|f| self.window_of(&f).is_some()) {
            self.keyboard_to_nobody();
            self.none_active();
        }
        tracing::info!("the desktop is shown: {} windows are away", windows.len());
        self.configure_all(windows.iter());
        self.way_back_moves();
    }

    /// Every window that is away comes back, seen or at once.
    fn way_back_returns(&mut self, is_seen: bool) {
        let windows: Vec<Window> = self.space.of(Some(SHOWN)).cloned().collect();
        let had = self.way_back.keyboard.take().and_then(|s| self.window_for_surface(&s));
        self.way_back.is_shown = false;
        self.way_back_moving(windows.clone());
        self.send_back(&windows, None);
        match had.filter(|w| self.space.is_in_sight(w)) {
            Some(w) => self.focus_in_place(&w),
            None if !windows.is_empty() && self.keyboard_had().is_none() => self.keyboard_to_top(),
            None => {}
        }
        tracing::info!("the desktop is shown no longer: {} windows are back", windows.len());
        self.configure_all(windows.iter());
        if !is_seen {
            (self.way_back.at, self.way_back.spring) = (0.0, None);
        }
        self.way_back_moves();
    }

    /// A person's act leads to a window, or elsewhere: the windows are back before it is done.
    pub fn way_back_ends(&mut self) {
        if self.way_back.is_shown && self.way_back_is_free() {
            self.way_back_returns(true);
        }
    }

    /// The same with nothing seen to move: the row, or the session's end, takes over.
    pub fn way_back_ends_now(&mut self) {
        if self.way_back.is_shown || self.way_back.is_sliding() {
            self.way_back.spring = None;
            if self.way_back.is_shown {
                self.way_back_returns(false);
            } else {
                self.way_back_rests();
            }
        }
    }

    /// Whether the person made that press after the windows went: their later wish.
    pub fn way_back_is_after(&self, press: u64) -> bool {
        press > self.way_back.press
    }

    /// A window has just been shown while the desktop is, or on its way there. One that a press made since then
    /// asked for brings all back; any other joins those away and asks for attention. While they slide, or
    /// fingers have them, it goes with them from the first frame.
    pub fn way_back_window_came(&mut self, w: &Window, press: Option<u64>) {
        if self.way_back.is_shown && press.is_some_and(|p| self.way_back_is_after(p)) {
            return self.way_back_ends();
        }
        if !self.way_back.is_shown && !self.way_back.is_held {
            return;
        }
        let its = self.with_dialogs(w);
        if self.way_back.is_shown && self.space.is_in_sight(w) {
            self.hide(&its, SHOWN);
            self.ask_attention(w, crate::activation::Refusal::OutOfSight);
            self.configure_all(its.iter());
            tracing::debug!("window {}: opens with the others, away from the desktop", win_id(w));
        }
        if self.way_back.is_sliding() {
            let new: Vec<Window> = its.into_iter().filter(|o| !self.way_back.moving.contains(o)).collect();
            self.way_back.moving.extend(new);
            self.way_back_places();
        }
    }

    /// The fingers have the windows, `up` of the way (0 to 1) from where they were as they came down.
    pub fn way_back_follows(&mut self, up: f64) {
        if !self.way_back.is_held {
            let windows = match self.way_back.is_shown {
                true => self.space.of(Some(SHOWN)).cloned().collect(),
                false => self.windows_in_sight().cloned().collect(),
            };
            self.way_back_moving(windows);
            self.way_back.spring = None;
            self.way_back.is_held = true;
        }
        let up = up.clamp(0.0, 1.0);
        self.way_back.at = if self.way_back.is_shown { 1.0 - up } else { up };
        self.way_back_places();
    }

    /// The fingers let go. `is_taken`: they went far enough, and the action is done; else it all goes back.
    /// `speed`: in whole ways a second, upwards.
    pub fn way_back_lifts(&mut self, is_taken: bool, speed: f64) {
        self.way_back.is_held = false;
        let speed = if self.way_back.is_shown { -speed } else { speed };
        self.way_back.spring = Some(Spring::at_speed(speed * PATH));
        if is_taken {
            self.way_back();
            // Nothing to take: it rests.
            if self.way_back.spring.is_some_and(|s| s.left == 0.0) {
                self.way_back_moves();
            }
        } else {
            self.way_back_moves();
        }
    }

    /// The windows set off for where they belong, or are there at once.
    fn way_back_moves(&mut self) {
        let w = &mut self.way_back;
        let left = (w.at - w.target()) * PATH;
        if self.reduced_motion || left == 0.0 && w.spring.is_none_or(|s| s.speed == 0.0) {
            return self.way_back_rests();
        }
        let time = if w.is_shown { IN } else { BACK };
        w.spring = Some(Spring::new(left, time, w.spring));
        self.way_back_places();
    }

    fn way_back_rests(&mut self) {
        let w = &mut self.way_back;
        (w.at, w.spring, w.is_held) = (w.target(), None, false);
        self.way_back_moving(Vec::new());
        self.way_back_places();
    }

    /// The windows that slide from here on. One that no longer does stands at its place: minimized or gone to
    /// another desktop on the way, it would be drawn off it for good.
    fn way_back_moving(&mut self, windows: Vec<Window>) {
        for o in std::mem::replace(&mut self.way_back.moving, windows) {
            if !self.way_back.moving.contains(&o) {
                self.space.set_slide(&o, Point::default());
            }
        }
    }

    /// Each window that slides where it is drawn now: out past the nearer side of its screen.
    fn way_back_places(&mut self) {
        let at = self.way_back.at;
        for w in &self.way_back.moving {
            let Some(loc) = self.space.element_location(w) else { continue };
            let out = self.output_rect(self.window_screen(w));
            let width = crate::shape::geometry(w).size.w;
            let way = if 2 * (loc.x - out.loc.x) + width < out.size.w {
                out.loc.x - (loc.x + width + BEYOND)
            } else {
                out.loc.x + out.size.w + BEYOND - loc.x
            };
            self.space.set_slide(w, Point::<i32, Logical>::from(((f64::from(way) * at).round() as i32, 0)));
        }
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    /// A frame of `screen` begins: the next step, one for all screens.
    pub fn way_back_frame(&mut self, screen: crate::screens::ScreenId) {
        if screen != self.main_screen() {
            return;
        }
        let Some(spring) = self.way_back.spring else { return };
        match spring.step(self.refresh_us(screen), self.frame_duration(screen)) {
            Some(next) => {
                self.way_back.spring = Some(next);
                self.way_back.at = self.way_back.target() + next.left / PATH;
                self.way_back_places();
            }
            None => self.way_back_rests(),
        }
    }

    /// The windows of `screen` that are drawn over the bar and the dock as they slide, back to front: a full
    /// screen one that is in front of those that slide, and what is in front of it. It uncovers them as it
    /// goes, and covers them as it comes. None at rest.
    pub fn way_back_over_the_bar(&self, screen: crate::screens::ScreenId) -> Vec<Window> {
        if !self.way_back.is_sliding() {
            return Vec::new();
        }
        let is_full = |w: &Window| matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. });
        let mut its: Vec<Window> = (self.space.of(Some(SHOWN)).chain(self.space.elements()))
            .filter(|w| self.way_back.moving.contains(w) && self.window_screen(w) == screen)
            .cloned()
            .collect();
        let full = its.last().and_then(|front| if is_full(front) { Some(front.clone()) } else { crate::dialogs::parents(front).find(|w| is_full(w)) });
        match full.and_then(|full| its.iter().position(|w| *w == full)) {
            Some(from) => its.split_off(from),
            None => Vec::new(),
        }
    }

    /// For the check.
    pub fn way_back_report(&self) -> serde_json::Value {
        let w = &self.way_back;
        let away: Vec<u64> = self.space.of(Some(SHOWN)).map(win_id).collect();
        // Every window that is drawn off its place, and by how far across.
        let slid: Vec<(u64, i32)> = self.windows().map(|o| (win_id(o), self.space.slide(o).x)).filter(|s| s.1 != 0).collect();
        serde_json::json!({
            "shown": w.is_shown, "at": w.at, "sliding": w.is_sliding(), "away": away, "slid": slid,
            "keyboard": w.keyboard.as_ref().map(|s| s.id().protocol_id()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_and_escape_and_nothing_else_held() {
        let held = |logo, ctrl, alt, shift| ModifiersState { logo, ctrl, alt, shift, ..Default::default() };
        let escape = Some(keysyms::KEY_Escape);
        assert!(is_key(escape, &held(true, false, false, false)));
        for (logo, ctrl, alt, shift) in [(false, false, false, false), (true, true, false, false), (true, false, true, false), (true, false, false, true)] {
            assert!(!is_key(escape, &held(logo, ctrl, alt, shift)), "{logo} {ctrl} {alt} {shift}");
        }
        assert!(!is_key(Some(keysyms::KEY_q), &held(true, false, false, false)));
        assert!(!is_key(None, &held(true, false, false, false)));
    }

    #[test]
    fn the_same_by_the_keys_that_are_down() {
        let chord = |held: &[u32]| is_chord(keysyms::KEY_Escape, held.iter().copied());
        assert!(chord(&[keysyms::KEY_Super_L]) && chord(&[keysyms::KEY_Super_R, keysyms::KEY_a]));
        assert!(!chord(&[]) && !chord(&[keysyms::KEY_Super_L, keysyms::KEY_Shift_L]));
        assert!(!is_chord(keysyms::KEY_q, [keysyms::KEY_Super_L].into_iter()));
    }
}
