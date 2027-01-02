//! What our own touchpad library made (D222, T3198; seat_input.rs), given to
//! the seat the way the input library's events are (udev.rs, `on_input`):
//! pointer motion, buttons, scrolls and their lifts, holds, pinches and swipes
//! go into the same functions, and count as the person's activity.
//!
//! Nothing here writes where a finger is, or that a key was pressed, into a
//! log, an answer or a file.

use rouge_touchpad_pad::{Button, Hold, Pinch, Swipe, What};
use smithay::backend::input::{AxisSource, ButtonState, InputTime};

use crate::{
    backend::Backend,
    edge_swipe,
    pad_reader::Made,
    scroll::{Kind, Scroll, Step},
    seat_input::Told,
    state::Comp,
    touchpad::UNITS_PER_MM,
};

/// The kernel's codes of the three buttons (linux/input-event-codes.h).
fn code(which: Button) -> u32 {
    match which {
        Button::Left => 0x110,
        Button::Right => 0x111,
        Button::Middle => 0x112,
    }
}

/// A scroll's amounts for the fingers' millimeters, in the units of the input
/// library's. An axis that did not move has none: a zero is its stop.
fn amounts(mm: [f64; 2]) -> [Option<f64>; 2] {
    mm.map(|v| (v != 0.0).then_some(v * UNITS_PER_MM))
}

/// The stop of a scroll that moved on these axes; on both, if on neither.
fn stops(axes: [bool; 2]) -> [Option<f64>; 2] {
    let axes = if axes == [false; 2] { [true; 2] } else { axes };
    axes.map(|moved| moved.then_some(0.0))
}

/// Whether a key writes or edits text, by the kernel's number of it: letters,
/// digits, punctuation, Space, Enter, Tab, Backspace, Delete and the number
/// pad's.
fn is_writing_key(key: u32) -> bool {
    matches!(key, 2..=28 | 30..=41 | 43..=53 | 55 | 57 | 71..=83 | 86 | 89 | 92..=96 | 98 | 111 | 117 | 121 | 124)
}

impl Comp {
    /// What our pads made since the last pass of the loop.
    pub fn pads_turn(&mut self) {
        loop {
            let is_gliding = self.glides.is_gliding();
            let Backend::Udev(u) = &mut self.backend else { return };
            u.seat_input.gliding(is_gliding);
            let told = u.seat_input.take();
            if told.is_empty() {
                return;
            }
            let is_natural = u.seat_input.settings().natural_scrolling;
            for told in told {
                match told {
                    Told::Gone(device) => self.hold_device_removed(&device),
                    Told::Event { device, is_live, made } => {
                        static SEEN: std::sync::Mutex<Vec<(String, u64)>> = std::sync::Mutex::new(Vec::new());
                        {
                            let mut seen = SEEN.lock().unwrap();
                            let is_with_another = seen.iter().any(|(d, t)| *d != device && made.event.t.saturating_sub(*t) < 1_000_000);
                            seen.retain(|(d, _)| *d != device);
                            seen.push((device.clone(), made.event.t));
                            if matches!(made.event.what, What::Button { .. }) && is_with_another {
                                continue;
                            }
                        }
                        if matches!(made.event.what, What::Pinch(rouge_touchpad_pad::Pinch::End { .. })) {
                            continue;
                        }
                        // (A touch alone does nothing that the input library tells of either.)
                        if is_live && made.event.what != What::Touched {
                            self.person_input(false);
                        }
                        self.pad_event(&device, is_natural, made);
                    }
                }
            }
        }
    }

    fn pad_event(&mut self, device: &str, is_natural: bool, made: Made) {
        let (time, pace) = (InputTime::from_micros(made.event.t), InputTime::from_micros(made.event.even));
        let scroll = |amount, is_cancelled| Scroll {
            source: AxisSource::Finger,
            amount,
            v120: [None; 2],
            time,
            pace,
            is_cancelled,
            pad: Some(edge_swipe::Pad { device: device.to_owned(), is_natural, said: None }),
        };
        match made.event.what {
            // A glide stops at the touch.
            What::Touched => self.glide_touched(false),
            What::Motion { points, raw_mm } => {
                // (A screen that was dark is only lit: the pointer stays.)
                if !self.unused.only_lights {
                    let raw = raw_mm.map(|v| v * UNITS_PER_MM);
                    self.pointer_moves((points[0], points[1]).into(), (raw[0], raw[1]).into(), time);
                }
            }
            What::Button { which, is_down } => {
                let state = if is_down { ButtonState::Pressed } else { ButtonState::Released };
                self.button_input(code(which), state, time);
            }
            What::Scroll { mm } => self.scroll_input(scroll(amounts(mm), false)),
            What::ScrollLifted { is_cancelled } => self.scroll_input(scroll(stops(made.axes), is_cancelled)),
            What::Hold(Hold::Begin { fingers }) => self.gesture_input(device, Kind::Hold, Step::Begin { fingers }, time),
            What::Hold(Hold::End { is_cancelled }) => self.gesture_input(device, Kind::Hold, Step::End { cancelled: is_cancelled }, time),
            What::Pinch(Pinch::Begin) => self.gesture_input(device, Kind::Pinch, Step::Begin { fingers: 2 }, time),
            What::Pinch(Pinch::Update { scale, rotation, mm }) => {
                let step = Step::Change { by: mm.map(|v| v * UNITS_PER_MM), scale, turn: rotation };
                self.gesture_input(device, Kind::Pinch, step, time);
            }
            What::Pinch(Pinch::End { is_cancelled }) => self.gesture_input(device, Kind::Pinch, Step::End { cancelled: is_cancelled }, time),
            What::Swipe(Swipe::Begin { fingers }) => self.swipe_begins(device, fingers),
            What::Swipe(Swipe::Update { mm }) => self.swipe_moves(device, mm, time),
            What::Swipe(Swipe::End { is_cancelled }) => self.swipe_lifts(device, is_cancelled, time),
        }
    }

    /// A key of a keyboard of `device` went down, its kernel's number `key`.
    pub fn pads_key(&mut self, device: &str, key: u32) {
        let modifiers = self.seat.get_keyboard().map(|k| k.modifier_state()).unwrap_or_default();
        let is_typing = is_writing_key(key) && !(modifiers.ctrl || modifiers.alt || modifiers.logo);
        if let Backend::Udev(u) = &mut self.backend {
            u.seat_input.key(device, is_typing);
        }
    }

    pub fn pads_sleep(&mut self) {
        if let Backend::Udev(u) = &mut self.backend {
            u.seat_input.sleeps();
        }
    }

    pub fn pads_wake(&mut self) {
        if let Backend::Udev(u) = &mut self.backend {
            u.seat_input.wakes();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_axis_that_did_not_move_is_left_out_and_a_lift_stops_the_ones_that_did() {
        assert_eq!(amounts([0.0, 2.0]), [None, Some(2.0 * UNITS_PER_MM)]);
        assert_eq!(amounts([-1.0, 0.0]), [Some(-UNITS_PER_MM), None]);
        assert_eq!(stops([false, true]), [None, Some(0.0)]);
        assert_eq!(stops([true, true]), [Some(0.0), Some(0.0)]);
        assert_eq!(stops([false, false]), [Some(0.0), Some(0.0)]);
    }

    #[test]
    fn letters_and_editing_write_and_modifiers_and_keys_of_the_system_do_not() {
        // A, 1, Space, Enter, Backspace, Delete, the pad's 5.
        for key in [30, 2, 57, 28, 14, 111, 76] {
            assert!(is_writing_key(key), "{key}");
        }
        // Escape, Control, Shift, Alt, Command, F1, an arrow, a volume key.
        for key in [1, 29, 42, 54, 56, 125, 59, 103, 115] {
            assert!(!is_writing_key(key), "{key}");
        }
    }
}
