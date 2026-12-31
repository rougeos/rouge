//! The key that switches between apps, and the one between an app's windows (T2208, D264).
//!
//! - **Command-Tab** goes between apps, the one used last first: held, each Tab steps on and
//!   Shift-Tab back, the arrows step, Escape or period takes it back, and Command up switches. A tap
//!   goes to the app before. All the chosen app's windows come forward, the one used last on top and
//!   with the keyboard; on another desktop, that desktop comes.
//! - **Command with the key above Tab** (by its place, evdev 41, whatever it types) goes on to the
//!   next window of the app in front at once: the one in front goes behind the others, so that all
//!   come round. With Shift, back.
//! - **With Control chosen** (shortcut_key.rs) Alt does the same, and Windows-Tab too.
//! - **No client sees these keys.** While an app is being chosen nobody has the keyboard, so that no
//!   client is told of Command pressed and let go with nothing between, which some answer.
//! - **A window is used when it gets the keyboard**; a panel is no window, and a dialog counts for
//!   its window. One never used comes after all that were.
//! - **Who is one app** is as apps.rs has it.
//!
//! Nothing here goes to the log: how a person goes between apps is theirs alone.

use std::{cmp::Reverse, time::Duration};

use smithay::{
    desktop::Window,
    input::keyboard::{Keysym, ModifiersState, keysyms},
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    utils::{IsAlive, SERIAL_COUNTER},
};

use crate::{
    apps::Which,
    dialogs::root_of,
    row::Going,
    shortcut_key::ShortcutKey,
    state::{Comp, REPEAT_DELAY_MS, REPEAT_RATE, WinData},
};

/// The key above Tab, as the kernel numbers it (KEY_GRAVE).
const ABOVE_TAB: u32 = 41;
/// The key that has the period on the American layout (KEY_DOT). It cancels too where it types what is not ASCII,
/// as on a layout without Latin letters.
const PERIOD: u32 = 52;
/// Why the launcher goes, as the log has it.
const KEY: &str = "the key that switches apps";

#[derive(Default)]
pub struct Switcher {
    /// An app is being chosen: Command is held since a Tab.
    gesture: Option<Gesture>,
    /// How many times a window has got the keyboard: what `WinData::used` is counted by.
    used: i64,
}

impl Switcher {
    /// Whether an app is being chosen (taken.rs).
    pub fn is_choosing(&self) -> bool {
        self.gesture.is_some()
    }
}

struct Gesture {
    /// The apps as they were when it began, the one used last first.
    order: Vec<Which>,
    at: usize,
    by: By,
    /// Who had the keyboard.
    had: Option<WlSurface>,
    /// The repeat of a Tab that is held, and the key.
    repeat: Option<(u32, RegistrationToken)>,
}

/// The modifier that is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Command,
    Alt,
}

impl By {
    /// Its modifier is down, whatever else is.
    fn is_down(self, held: &ModifiersState) -> bool {
        match self {
            By::Command => held.logo,
            By::Alt => held.alt,
        }
    }

    /// Its modifier alone, or with Shift: what begins.
    fn is_held(self, held: &ModifiersState) -> bool {
        match self {
            By::Command => held.logo && !held.ctrl && !held.alt,
            By::Alt => held.alt && !held.ctrl && !held.logo,
        }
    }
}

/// What a press asks of the switcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// An app is chosen, or one step further: 1 on, -1 back.
    Tab(By, isize),
    /// The next window of the app in front.
    Window(By, isize),
    Step(isize),
    Cancel,
    /// Nothing, but it is nobody else's.
    Swallow,
}

/// What the press of the key `number` (the kernel's), with the symbol `first` on its first level and
/// the modifiers that are `held`, asks. `on`: the modifier of the choice in progress. None: it is
/// not the switcher's. A modifier never is.
pub fn act_of(number: u32, first: Option<u32>, held: &ModifiersState, chosen: ShortcutKey, on: Option<By>) -> Option<Act> {
    let way = if held.shift { -1 } else { 1 };
    let is_tab = matches!(first, Some(keysyms::KEY_Tab | keysyms::KEY_ISO_Left_Tab));
    if let Some(by) = on {
        if !by.is_down(held) {
            return None;
        }
        return Some(match first {
            _ if is_tab => Act::Tab(by, way),
            Some(keysyms::KEY_Left) => Act::Step(-1),
            Some(keysyms::KEY_Right) => Act::Step(1),
            Some(keysyms::KEY_Escape | keysyms::KEY_period) => Act::Cancel,
            Some(sym) if number == PERIOD && Keysym::new(sym).key_char().is_some_and(|c| !c.is_ascii()) => Act::Cancel,
            _ => Act::Swallow,
        });
    }
    let is_control = chosen == ShortcutKey::Control;
    if is_tab {
        let by = [By::Command, By::Alt].into_iter().find(|by| by.is_held(held) && (*by == By::Command || is_control));
        return by.map(|by| Act::Tab(by, way));
    }
    let by = if is_control { By::Alt } else { By::Command };
    (number == ABOVE_TAB && by.is_held(held)).then_some(Act::Window(by, way))
}

/// `at` moved by `way` among `len`, around the ends.
fn around(at: usize, way: isize, len: usize) -> usize {
    (at as isize + way).rem_euclid(len.max(1) as isize) as usize
}

impl Comp {
    /// The modifier of the choice in progress.
    pub fn switching(&self) -> Option<By> {
        self.switcher.gesture.as_ref().map(|g| g.by)
    }

    /// The keyboard has gone to this surface: its window is the one used last.
    pub fn switcher_used(&mut self, surface: &WlSurface) {
        let Some(window) = self.window_for_surface(surface) else { return };
        self.switcher.used += 1;
        set_used(&root_of(&window), self.switcher.used);
    }

    /// What a press asked. `number`: its key, the kernel's.
    pub fn switcher_act(&mut self, act: Act, number: u32) {
        match act {
            Act::Tab(by, way) => {
                if self.switcher.gesture.is_some() {
                    self.switcher_step(way);
                } else {
                    self.switcher_begin(by, way);
                }
                self.switcher_repeat(number, way);
            }
            Act::Window(_, way) => self.switcher_window(way),
            Act::Step(way) => self.switcher_step(way),
            Act::Cancel => self.switcher_cancel(),
            Act::Swallow => {}
        }
    }

    /// After each key: with its modifier up, the choice is made. `held`: what is held now.
    pub fn switcher_modifiers(&mut self, held: &ModifiersState) {
        if self.switching().is_some_and(|by| !by.is_down(held)) {
            self.switcher_choose();
        }
    }

    /// A key came up.
    pub fn switcher_up(&mut self, number: u32) {
        if self.switcher.gesture.as_ref().is_some_and(|g| g.repeat.is_some_and(|(n, _)| n == number)) {
            self.switcher_repeat_ends();
        }
    }

    /// Nothing is chosen: the keyboard goes back.
    pub fn switcher_cancel(&mut self) {
        self.switcher_repeat_ends();
        let Some(gesture) = self.switcher.gesture.take() else { return };
        self.feed_area();
        self.switcher_keyboard_back(gesture.had);
    }

    /// The keyboard to the window that waits for it, else to who had it.
    fn switcher_keyboard_back(&mut self, had: Option<WlSurface>) {
        let Some(to) = self.focus_return.take().or_else(|| had.clone()) else { return };
        match self.window_for_surface(&to) {
            Some(w) if self.space.away(&w).is_none() => {
                if had.as_ref() == Some(&to) {
                    self.focus_in_place(&w);
                } else {
                    self.focus_window(&w);
                }
            }
            None if to.alive() && self.layer_takes_keyboard(&to) => self.give_keyboard(Some(to), SERIAL_COUNTER.next_serial()),
            _ => self.keyboard_to_top(),
        }
    }

    /// Whether a window may be chosen now, by the switcher's key or in the dock, which it may not be in the
    /// middle of another choice; the launcher goes first if it is open.
    pub fn switcher_is_free(&mut self, by: &str) -> bool {
        self.launcher_close(by);
        self.switcher.gesture.is_none() && !self.input_is_taken() && !self.lock.is_greeter && self.exclusive_over_edge().is_none()
    }

    /// The windows there are, on every desktop, with who each one's app is: the ones used last first,
    /// then those never used, the top one first. Dialogs are their window's.
    pub fn switch_windows(&self) -> Vec<(Which, Window)> {
        let who = self.apps_who();
        let mut windows: Vec<(Which, Window)> = self
            .windows()
            .rev()
            .filter(|w| w.alive() && root_of(w) == **w)
            .filter_map(|w| Some((self.shown_as(w, &who)?, w.clone())))
            .collect();
        windows.sort_by_key(|(_, w)| Reverse(used(w)));
        windows
    }

    /// Each app once, the one used last first.
    fn switch_apps(windows: &[(Which, Window)]) -> Vec<Which> {
        let mut apps: Vec<(Which, i64)> = Vec::new();
        for (app, w) in windows {
            match apps.iter_mut().find(|(a, _)| a == app) {
                Some((_, most)) => *most = (*most).max(used(w)),
                None => apps.push((app.clone(), used(w))),
            }
        }
        // (One of whose windows none was used since it went behind is below zero, and still used.)
        apps.sort_by_key(|(_, most)| (*most == 0, Reverse(*most)));
        apps.into_iter().map(|(a, _)| a).collect()
    }

    /// The window that has the keyboard, or had it before a panel took it.
    pub fn switch_front(&self) -> Option<Window> {
        Some(root_of(&self.window_of(&self.keyboard_had()?)?))
    }

    fn switcher_begin(&mut self, by: By, way: isize) {
        if !self.switcher_is_free(KEY) {
            return;
        }
        let windows = self.switch_windows();
        let order = Self::switch_apps(&windows);
        if order.is_empty() {
            return;
        }
        let had = self.keyboard_had();
        let front = self.switch_front();
        let is_first_front = front.is_some_and(|f| windows.iter().any(|(a, w)| *w == f && *a == order[0]));
        // With the app in front first, one on is the second; with nobody in front, the first.
        let at = match (is_first_front, way) {
            (true, _) => around(0, way, order.len()),
            (false, 1) => 0,
            (false, _) => order.len() - 1,
        };
        self.switcher.gesture = Some(Gesture { order, at, by, had: had.clone(), repeat: None });
        // No question over a choice (questions.rs).
        self.feed_area();
        self.switcher_takes_keyboard();
        self.focus_return = had;
    }

    /// Nobody has the keyboard: a menu goes, and nothing that was pressed before opens another.
    fn switcher_takes_keyboard(&mut self) {
        self.copy_late_noted();
        if let Some((serial, grab)) = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?))) {
            self.end_menus(serial, grab);
        }
        self.recent_input.clear();
        self.give_keyboard(None, SERIAL_COUNTER.next_serial());
        // The library calls `focus_changed` for no unset focus, and it is not called here as
        // `keyboard_to_nobody` calls it: the feed goes on naming the app, so that the bar does not
        // change at every tap. What else it would do is done: the press's serials above, and what
        // may be copied and by whom below (pasted.rs).
        self.copy_follows(None);
    }

    /// The choice without the apps that have gone, the same one still selected, else the one after.
    fn switcher_prune(&mut self) -> Vec<(Which, Window)> {
        let windows = self.switch_windows();
        let Some(g) = self.switcher.gesture.as_mut() else { return windows };
        let selected = g.order.get(g.at).cloned();
        g.order.retain(|a| windows.iter().any(|(b, _)| a == b));
        g.at = g.order.iter().position(|a| Some(a) == selected.as_ref()).unwrap_or_else(|| g.at.min(g.order.len().saturating_sub(1)));
        windows
    }

    fn switcher_step(&mut self, way: isize) {
        self.switcher_prune();
        if let Some(g) = self.switcher.gesture.as_mut() {
            g.at = around(g.at, way, g.order.len());
        }
    }

    /// A Tab that is held steps again, after the keyboard's delay and at its rate, and stops at the
    /// end of the list.
    fn switcher_repeat(&mut self, number: u32, way: isize) {
        self.switcher_repeat_ends();
        if self.switcher.gesture.is_none() {
            return;
        }
        let every = Duration::from_millis(1000 / REPEAT_RATE as u64);
        let delay = Timer::from_duration(Duration::from_millis(REPEAT_DELAY_MS as u64));
        let t = self.handle.insert_source(delay, move |_, _, state: &mut Comp| {
            let is_at_end = state.switcher.gesture.as_ref().is_none_or(|g| if way == 1 { g.at + 1 >= g.order.len() } else { g.at == 0 });
            if !is_at_end {
                state.switcher_step(way);
            }
            TimeoutAction::ToDuration(every)
        });
        if let (Ok(t), Some(g)) = (t, self.switcher.gesture.as_mut()) {
            g.repeat = Some((number, t));
        }
    }

    fn switcher_repeat_ends(&mut self) {
        if let Some((_, t)) = self.switcher.gesture.as_mut().and_then(|g| g.repeat.take()) {
            self.handle.remove(t);
        }
    }

    /// The selected app's windows come forward.
    fn switcher_choose(&mut self) {
        self.switcher_repeat_ends();
        let windows = self.switcher_prune();
        let Some(mut gesture) = self.switcher.gesture.take() else { return };
        self.feed_area();
        let Some(app) = gesture.order.get(gesture.at) else { return self.switcher_keyboard_back(gesture.had.take()) };
        self.way_back_ends();
        self.unhide_app(app);
        let its: Vec<&Window> = windows.iter().filter(|(a, _)| a == app).map(|(_, w)| w).collect();
        // (A minimized one comes back only for an app that has no other.)
        let Some(top) = its.iter().find(|w| !self.is_minimized(w)).or(its.first()) else { return self.switcher_keyboard_back(gesture.had) };
        // A window that opened meanwhile and waits for the keyboard gives way to the choice.
        self.focus_return = None;
        if !self.switcher_bring(top) {
            // (A button is held, so no other desktop comes.)
            self.focus_return = None;
            return self.switcher_keyboard_back(gesture.had);
        }
        // The others under it, in the order they were used.
        let under: Vec<&Window> = its.iter().rev().filter(|w| *w != top && self.space.away(w).is_none()).copied().collect();
        for w in under {
            let front = self.front_of(w);
            self.raise_group(&front);
        }
        self.focus_window(top);
        self.ping_window(top);
    }

    /// The choice as the row is told of it (switcher_row.rs), while there is one.
    pub fn switcher_told(&mut self) -> Option<serde_json::Value> {
        self.switcher.gesture.as_ref()?;
        let windows = self.switcher_prune();
        let g = self.switcher.gesture.as_ref()?;
        let apps = g.order.iter().take(crate::switcher_row::APPS_MAX).map(|app| {
            let its: Vec<&Window> = windows.iter().filter(|(a, _)| a == app).map(|(_, w)| w).collect();
            let surfaces = || its.iter().filter_map(|w| w.toplevel()).map(|t| t.wl_surface());
            serde_json::json!({
                "id": crate::switcher_row::id_of_app(app, || surfaces().next().map(crate::feed::app_id_of).unwrap_or_default()),
                "stuck": surfaces().any(|s| s.client().is_some_and(|c| self.client_stuck(&c.id()))),
                "asks": its.iter().any(|w| w.user_data().get::<std::cell::RefCell<WinData>>().is_some_and(|d| d.borrow().attention)),
            })
        });
        Some(serde_json::json!({"at": g.at, "apps": apps.collect::<Vec<_>>()}))
    }

    /// The app at `at` is the choice, and made now.
    pub fn switcher_choose_at(&mut self, at: usize) {
        match self.switcher.gesture.as_mut() {
            Some(g) if at < g.order.len() => g.at = at,
            _ => return,
        }
        self.switcher_choose();
    }

    /// `w` comes back if it is minimized, and its desktop comes, if it is out of sight. False: it cannot.
    pub fn switcher_bring(&mut self, w: &Window) -> bool {
        self.way_back_ends();
        self.unminimize(w, false);
        let Some(desktop) = self.space.away(w) else { return true };
        self.show_desktop(desktop, Some(w), Going::Seen).is_ok()
    }

    /// The menu that is open goes, before a window is given the keyboard: ended later, it would give it back to who
    /// had it before.
    pub fn menu_goes(&mut self) {
        if let Some((serial, grab)) = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?))) {
            self.end_menus(serial, grab);
        }
    }

    /// The window that the key above Tab goes to, or the dock, comes forward with the keyboard.
    pub fn switcher_to(&mut self, w: &Window) {
        // (It may be another client's.)
        self.copy_late_noted();
        self.menu_goes();
        if self.switcher_bring(w) {
            self.focus_window(w);
            self.ping_window(w);
        }
    }

    /// The next window of the app in front, or with `way` -1 the one before.
    fn switcher_window(&mut self, way: isize) {
        if !self.switcher_is_free(KEY) {
            return;
        }
        let windows = self.switch_windows();
        let front = self.switch_front();
        let app = match &front {
            Some(f) => windows.iter().find(|(_, w)| w == f).map(|(a, _)| a.clone()),
            None => Self::switch_apps(&windows).into_iter().next(),
        };
        let its = windows.iter().filter(|(a, _)| Some(a) == app.as_ref()).map(|(_, w)| w);
        // (The minimized ones are passed over, but for the last used of an app that has no other.)
        let mut ring: Vec<Window> = its.clone().filter(|w| !self.is_minimized(w)).cloned().collect();
        if ring.is_empty() {
            ring.extend(its.take(1).cloned());
        }
        if let Some(i) = ring.iter().position(|w| Some(w) == front.as_ref()) {
            ring[..=i].rotate_right(1);
        }
        let has_menu = self.client_grab.as_ref().is_some_and(|g| g.popup.is_some() && self.seat.get_keyboard().is_some_and(|k| k.with_grab(|s, _| s) == Some(g.serial)));
        match (ring.len(), front) {
            (0, _) => {}
            // Nothing to go to: its keyboard leaves and comes back, so that it is told of no Command
            // or Alt with nothing between. Not with a menu open, which that would close.
            (1, Some(front)) => {
                if !has_menu && self.keyboard_on(&front) {
                    self.give_keyboard(None, SERIAL_COUNTER.next_serial());
                    self.focus_in_place(&front);
                }
            }
            (len, front) => {
                let to = match front {
                    None => ring[0].clone(),
                    Some(front) if way == 1 => {
                        // Behind all the others of its app, so that each comes round.
                        let least = ring.iter().map(used).min().unwrap_or(0);
                        set_used(&front, least.min(0) - 1);
                        ring[1].clone()
                    }
                    Some(_) => ring[len - 1].clone(),
                };
                self.switcher_to(&to);
            }
        }
    }
}

pub(crate) fn used(w: &Window) -> i64 {
    w.user_data().get::<std::cell::RefCell<WinData>>().map_or(0, |d| d.borrow().used)
}

fn set_used(w: &Window, to: i64) {
    if let Some(d) = w.user_data().get::<std::cell::RefCell<WinData>>() {
        d.borrow_mut().used = to;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(logo: bool, alt: bool, shift: bool, ctrl: bool) -> ModifiersState {
        ModifiersState { logo, alt, shift, ctrl, ..Default::default() }
    }

    #[test]
    fn the_keys_follow_the_person_s_choice() {
        let tab = Some(keysyms::KEY_Tab);
        let (command, alt) = (held(true, false, false, false), held(false, true, false, false));
        let of = |number, first, mods: &ModifiersState, chosen| act_of(number, first, mods, chosen, None);
        assert_eq!(of(15, tab, &command, ShortcutKey::Command), Some(Act::Tab(By::Command, 1)));
        assert_eq!(of(15, tab, &alt, ShortcutKey::Command), None);
        assert_eq!(of(15, tab, &alt, ShortcutKey::Control), Some(Act::Tab(By::Alt, 1)));
        assert_eq!(of(15, tab, &command, ShortcutKey::Control), Some(Act::Tab(By::Command, 1)));
        assert_eq!(of(15, tab, &held(true, false, true, false), ShortcutKey::Command), Some(Act::Tab(By::Command, -1)));
        assert_eq!(of(15, tab, &held(true, false, false, true), ShortcutKey::Command), None);
        assert_eq!(of(ABOVE_TAB, None, &command, ShortcutKey::Command), Some(Act::Window(By::Command, 1)));
        assert_eq!(of(ABOVE_TAB, None, &alt, ShortcutKey::Control), Some(Act::Window(By::Alt, 1)));
        assert_eq!(of(ABOVE_TAB, None, &command, ShortcutKey::Control), None);
        // The key that an ISO board has beside its left Shift is not the one above Tab.
        assert_eq!(of(86, None, &command, ShortcutKey::Command), None);
    }

    #[test]
    fn while_an_app_is_chosen_the_other_keys_are_nobody_s() {
        let command = held(true, false, false, false);
        let of = |first| act_of(30, Some(first), &command, ShortcutKey::Command, Some(By::Command));
        assert_eq!(of(keysyms::KEY_q), Some(Act::Swallow));
        assert_eq!(of(keysyms::KEY_Escape), Some(Act::Cancel));
        assert_eq!(of(keysyms::KEY_period), Some(Act::Cancel));
        assert_eq!(of(keysyms::KEY_Left), Some(Act::Step(-1)));
        // Russian types a letter in the period's place, and French a colon, with its period elsewhere.
        let in_its_place = |first| act_of(PERIOD, Some(first), &command, ShortcutKey::Command, Some(By::Command));
        assert_eq!(in_its_place(keysyms::KEY_Cyrillic_yu), Some(Act::Cancel));
        assert_eq!(in_its_place(keysyms::KEY_colon), Some(Act::Swallow));
    }
}
