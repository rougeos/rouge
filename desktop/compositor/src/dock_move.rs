//! A window is moved from the dock (T2456, D202), also one whose app has stopped answering.
//!
//! - **It begins** at the dock's word, `{"move":12}` (dock.rs has who may say it, and when). The window comes
//!   forward, and the pointer goes to the middle of its top edge: it is in the dock then, at the screen's
//!   end, and a window that follows it could go up from there and never down. Nothing for a window that is
//!   full screen or minimized.
//! - **From there it is the drag of a title bar** (grabs.rs) with no button held: it lines up, goes to other
//!   screens and desktops (carried.rs), and its dialogs go along. Nothing is asked of the app.
//! - **A press or Return** puts the window down. **Escape** puts it back where it was: its place, its desktop,
//!   and maximized if it was. **The arrow keys** move it by `STEP`, with Shift by one point, and the pointer
//!   with it: exactly so far, as nothing holds it at a line then, and not on to another desktop. One that is
//!   held repeats.
//! - **No app gets any of these**, nor any other key: those do nothing, but for the ones that are the
//!   desktop's wherever the keyboard is (its desktops, sound and light, the lock, another terminal).
//! - **What ends a drag ends it**: the lock, a question for an administrator, the session that goes behind, a
//!   screen that goes or changes, a window that closes, is minimized or changes its mode. The window stays where
//!   it is, which is in reach at every moment (`mode_reach`). What is kept here goes with the grab
//!   (`MoveGrab::unset`).
//! - **A surface of the shell that takes the keyboard ends it too**, as one that asks for a password: what is
//!   typed there moves no window (`focus_layer`). A question that comes by itself takes none (questions.rs).
//!   It stands beside the move, whose keys these still are, and the press that puts the window down is no
//!   answer to it, wherever it falls.
//! - The dock is told which window it is (`"moving":true`), for what a screen reader says.

use smithay::{
    backend::input::InputTime,
    desktop::Window,
    input::{
        keyboard::{ModifiersState, keysyms},
        pointer::{Focus, GrabStartData},
    },
    utils::{Logical, Point, SERIAL_COUNTER},
};

use crate::{
    decorations::BAR,
    desktops::DesktopId,
    grabs::MoveGrab,
    mode::{Ask, Mode, mode_of, saved_of},
    row::Going,
    state::{Comp, win_id},
};

/// How far an arrow key moves the window, in points.
const STEP: i32 = 10;

/// The move under way: there while the pointer has its grab, and no longer.
#[derive(Clone)]
pub struct DockMove {
    pub window: Window,
    /// Where Escape puts it: its place, that before it was maximized for one that is.
    from: Point<i32, Logical>,
    was_maximized: bool,
    desktop: DesktopId,
    /// Where an arrow key has it: the pointer's next motion puts it there, whatever its way.
    pub step_to: Option<Point<i32, Logical>>,
}

/// What a key does to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Step(Point<i32, Logical>),
    PutDown,
    PutBack,
    Nothing,
}

pub fn act_of(sym: u32, held: &ModifiersState) -> Act {
    if held.ctrl || held.alt || held.logo {
        return Act::Nothing;
    }
    let by = if held.shift { 1 } else { STEP };
    match sym {
        keysyms::KEY_Left | keysyms::KEY_KP_Left => Act::Step((-by, 0).into()),
        keysyms::KEY_Right | keysyms::KEY_KP_Right => Act::Step((by, 0).into()),
        keysyms::KEY_Up | keysyms::KEY_KP_Up => Act::Step((0, -by).into()),
        keysyms::KEY_Down | keysyms::KEY_KP_Down => Act::Step((0, by).into()),
        keysyms::KEY_Return | keysyms::KEY_KP_Enter => Act::PutDown,
        keysyms::KEY_Escape => Act::PutBack,
        _ => Act::Nothing,
    }
}

impl Comp {
    /// The dock's word for a window that may come forward now.
    pub fn dock_move_begin(&mut self, w: &Window) {
        if self.is_minimized(w) || matches!(mode_of(w), Mode::Fullscreen { .. }) {
            tracing::debug!("window {}: it is not moved from the dock: it is minimized or full screen", win_id(w));
            return;
        }
        self.switcher_to(w);
        // (Its desktop may not have come.)
        let Some(at) = self.space.element_location(w).filter(|_| self.space.is_in_sight(w)) else { return };
        let was_maximized = mode_of(w) == Mode::Maximized;
        let from = saved_of(w).filter(|_| was_maximized).map_or(at, |(r, _)| r.loc);
        let desktop = self.desktop_of(w);
        // On its title bar, and on what is seen of it: a part of it may be past the screen's side.
        let frame = self.whole_of(w);
        let seen = frame.intersection(self.output_rect(self.window_screen(w))).unwrap_or(frame);
        let pos = self.in_screens((f64::from(seen.loc.x) + f64::from(seen.size.w) / 2.0, f64::from(seen.loc.y + BAR / 2)).into());
        // As every grab of ours (T449).
        self.cancel_hold();
        let start_data = GrabStartData { focus: None, button: 0, location: pos };
        let pointer = self.seat.get_pointer().unwrap();
        pointer.set_grab(self, MoveGrab::new(start_data, w.clone(), at, None), SERIAL_COUNTER.next_serial(), Focus::Clear);
        self.grab_window = Some(w.clone());
        self.dock_move = Some(DockMove { window: w.clone(), from, was_maximized, desktop, step_to: None });
        // (After the grab, so that no app under it is told of the pointer.)
        self.pointer_to(pos, InputTime::now());
        self.dock_changed();
    }

    /// An arrow key. False: nothing is moved, and a held key repeats no more.
    pub fn dock_move_step(&mut self, by: Point<i32, Logical>) -> bool {
        let Some(w) = self.dock_move.as_ref().map(|m| m.window.clone()) else { return false };
        let pos = self.seat.get_pointer().unwrap().current_location();
        // (Out of maximized, if it still is, as by the pointer.)
        let at = self.mode_take_out(&w, pos);
        let to = self.mode_reach(&w, at + by);
        // The row does not go on for a pointer that stands at the side by a key.
        self.dwell_ends();
        if let Some(m) = &mut self.dock_move {
            m.step_to = Some(to);
        }
        self.pointer_to(self.in_screens(pos + (to - at).to_f64()), InputTime::now());
        true
    }

    /// The window stays where it is.
    pub fn dock_move_ends(&mut self) {
        self.seat.get_pointer().unwrap().unset_grab(self, SERIAL_COUNTER.next_serial(), InputTime::now());
    }

    /// Escape.
    pub fn dock_move_back(&mut self) {
        let Some(DockMove { window: w, from, was_maximized, desktop, .. }) = self.dock_move.clone() else { return };
        // (Else nothing has moved yet.)
        let has_left = mode_of(&w) == Mode::Normal;
        if has_left {
            self.window_moves(&w, from);
            // While the pointer has it still, so that it goes along, with the keyboard.
            if self.desktop_of(&w) != desktop {
                let is_there = self.screens.ids().any(|s| self.screens[s].row.position(desktop).is_some());
                // One at the row's end that this left empty has gone: a new one is as it was.
                let screen = self.window_screen(&w);
                let to = if is_there { desktop } else { self.screens[screen].row.add() };
                if let Err(why) = self.go_to_desktop(to, Going::Seen) {
                    tracing::debug!("window {}: its desktop does not come back: {why}", win_id(&w));
                }
            }
        }
        self.dock_move_ends();
        if has_left && was_maximized && let Some(tl) = w.toplevel().cloned() {
            self.mode_ask(&tl, Ask::Maximize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_of_a_move() {
        let held = ModifiersState::default();
        let shift = ModifiersState { shift: true, ..held };
        let step = |x, y| Act::Step((x, y).into());
        for (sym, long, short) in [
            (keysyms::KEY_Left, step(-10, 0), step(-1, 0)),
            (keysyms::KEY_Right, step(10, 0), step(1, 0)),
            (keysyms::KEY_Up, step(0, -10), step(0, -1)),
            (keysyms::KEY_KP_Down, step(0, 10), step(0, 1)),
            (keysyms::KEY_Return, Act::PutDown, Act::PutDown),
            (keysyms::KEY_KP_Enter, Act::PutDown, Act::PutDown),
            (keysyms::KEY_Escape, Act::PutBack, Act::PutBack),
            (keysyms::KEY_a, Act::Nothing, Act::Nothing),
        ] {
            assert_eq!((act_of(sym, &held), act_of(sym, &shift)), (long, short));
        }
        // A shortcut is none of them: Command-Return puts nothing down.
        for held in [ModifiersState { ctrl: true, ..held }, ModifiersState { alt: true, ..held }, ModifiersState { logo: true, ..held }] {
            assert!([keysyms::KEY_Left, keysyms::KEY_Return, keysyms::KEY_Escape].iter().all(|s| act_of(*s, &held) == Act::Nothing));
        }
    }
}
