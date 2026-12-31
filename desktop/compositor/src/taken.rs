//! Who takes the pointer and the keys now, and since when: the control socket's `input`, so that a
//! desktop that seems to hear nothing can be asked (T2807).
//!
//! It reads only, and says names: never a key, a text, a title or an app. A state that is added to
//! what holds or drops the person's input gets its line in `State` and in `holds`.

use std::time::Instant;

use serde_json::{Value, json};
use smithay::desktop::{PopupKeyboardGrab, PopupPointerGrab};

use crate::{
    grabs::{MoveGrab, QuestionGrab, ResizeGrab, SpentGrab},
    state::Comp,
};

macro_rules! states {
    ($($(#[$doc:meta])* $state:ident $name:literal $pointer:literal $keys:literal,)*) => {
        /// In the order in which they are asked: the first that holds one of the two takes it.
        #[derive(Clone, Copy, PartialEq, Debug)]
        enum State { $($(#[$doc])* $state,)* }

        impl State {
            fn name(self) -> &'static str {
                match self { $(State::$state => $name,)* }
            }

            /// Whether it holds the pointer, and whether the keys.
            fn holds(self) -> (bool, bool) {
                match self { $(State::$state => ($pointer, $keys),)* }
            }
        }
    };
}

states! {
    /// Another session is in front.
    Behind "behind" true true,
    /// The input devices are not open.
    NoDevices "no_devices" true true,
    /// The screens are dark: the next input only lights them.
    Dark "dark" true true,
    /// A click or a move waits behind a typing method's question, or an app that reads.
    TypingPointer "typing_holds_pointer" true false,
    /// Keys wait for that.
    TypingKeys "typing_waits" false true,
    Locked "lock" true true,
    /// Personal setup shows: its program has both, and the desktop neither.
    PersonalSetup "personal_setup" true true,
    /// A question for an administrator, with the pointer.
    Question "question" true false,
    QuestionKeys "question_keys" false true,
    /// Just after one that ended by itself.
    QuestionPause "question_pause" false true,
    /// A sign-in's desktop arrives.
    Arriving "arriving" false true,
    /// An app opens, and no window has the keyboard meanwhile.
    AppOpening "app_opening" false true,
    /// The person chooses an app with Command held.
    Switcher "app_switcher" false true,
    /// Arrow keys move a window.
    DockMove "window_moved_by_keys" false true,
    /// A first click's release waits for its app.
    ReleaseWaits "release_waits" true false,
    Move "window_move" true false,
    Resize "window_resize" true false,
    CardMove "question_card_move" true false,
    SpentDrag "ended_drag" true false,
    Drag "drag" true false,
    MenuPointer "menu_grab" true false,
    PointerGrab "pointer_grab" true false,
    MenuKeys "menu_keys" false true,
    KeyboardGrab "keyboard_grab" false true,
}

/// Who takes each, and since when.
#[derive(Default)]
pub struct Taken {
    states: Vec<(State, Instant)>,
    pointer: Option<(&'static str, Instant)>,
    keys: Option<(&'static str, Instant)>,
}

/// The name of who takes one: the first state that holds it, or else `otherwise`.
fn taker(states: &[State], of: fn((bool, bool)) -> bool, otherwise: &'static str) -> &'static str {
    states.iter().find(|s| of(s.holds())).map_or(otherwise, |s| s.name())
}

fn since(was: Option<(&'static str, Instant)>, is: &'static str, now: Instant) -> Option<(&'static str, Instant)> {
    Some(was.filter(|(name, _)| *name == is).unwrap_or((is, now)))
}

impl Comp {
    /// The states that are so now, in `State`'s order.
    fn taken_states(&self) -> impl Iterator<Item = State> + use<> {
        let pointer = self.seat.get_pointer().unwrap();
        let keyboard = self.seat.get_keyboard().unwrap();
        let grab = pointer
            .with_grab(|_, g| {
                if g.is::<MoveGrab>() {
                    State::Move
                } else if g.is::<ResizeGrab>() {
                    State::Resize
                } else if g.is::<QuestionGrab>() {
                    State::CardMove
                } else if g.is::<SpentGrab>() {
                    State::SpentDrag
                } else if g.is::<PopupPointerGrab<Comp>>() {
                    State::MenuPointer
                } else {
                    State::PointerGrab
                }
            })
            .map(|g| if g == State::PointerGrab && self.drag.is_some() { State::Drag } else { g });
        let keys = keyboard.with_grab(|_, g| if g.is::<PopupKeyboardGrab<Comp>>() { State::MenuKeys } else { State::KeyboardGrab });
        [
            (State::Behind, self.is_behind()),
            (State::NoDevices, !self.backend.has_input()),
            (State::Dark, self.unused.is_off()),
            (State::TypingPointer, self.typing.holds_pointer()),
            (State::TypingKeys, self.typing.is_busy()),
            (State::Locked, self.lock.is_shut()),
            (State::PersonalSetup, self.personal_setup_in_front()),
            (State::Question, self.asking.has_input()),
            (State::QuestionKeys, self.asking.has_keys()),
            (State::QuestionPause, !self.keys_are_taken() && self.asking.keys_rest()),
            (State::Arriving, self.lock.is_arriving()),
            (State::AppOpening, self.is_opening() && keyboard.current_focus().is_none()),
            (State::Switcher, self.switcher.is_choosing()),
            (State::DockMove, self.dock_move.is_some()),
            (State::ReleaseWaits, self.first_click.is_waiting()),
        ]
        .into_iter()
        .filter_map(|(state, is)| is.then_some(state))
        .chain(grab)
        .chain(keys)
    }

    /// From the loop's pass: what began and what ended since the last one.
    pub fn taken_turn(&mut self) {
        let now = Instant::now();
        let is: Vec<State> = self.taken_states().collect();
        let focus = self.seat.get_keyboard().unwrap().current_focus();
        let under = self.seat.get_pointer().unwrap().current_focus().map(|f| f.0);
        let kind = |surface: Option<_>| surface.map_or("nobody", |s| if self.window_of(&s).is_some() { "app" } else { "desktop" });
        let (pointer, keys) = (taker(&is, |h| h.0, kind(under)), taker(&is, |h| h.1, kind(focus)));
        let taken = &mut self.taken;
        let was = std::mem::take(&mut taken.states);
        taken.states = is.into_iter().map(|s| (s, was.iter().find(|(w, _)| *w == s).map_or(now, |(_, at)| *at))).collect();
        taken.pointer = since(taken.pointer, pointer, now);
        taken.keys = since(taken.keys, keys, now);
    }

    /// The control socket's `input`.
    pub fn taken_report(&mut self) -> Value {
        self.taken_turn();
        let ago = |at: Instant| (at.elapsed().as_secs_f64() * 10.0).round() / 10.0;
        let by = |taken: Option<(&'static str, Instant)>| taken.map(|(name, at)| json!({"by": name, "since_s": ago(at)}));
        let at = self.seat.get_pointer().unwrap().current_location();
        json!({
            "ok": true,
            "pointer": by(self.taken.pointer),
            "keys": by(self.taken.keys),
            "at": [at.x.round(), at.y.round()],
            "states": self.taken.states.iter().map(|(s, at)| json!({"name": s.name(), "since_s": ago(*at)})).collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_state_that_holds_one_takes_it() {
        let states = [State::TypingKeys, State::Question, State::Move];
        assert_eq!(taker(&states, |h| h.0, "app"), "question");
        assert_eq!(taker(&states, |h| h.1, "app"), "typing_waits");
        assert_eq!(taker(&[State::Arriving], |h| h.0, "app"), "app");
        assert_eq!(taker(&[], |h| h.1, "nobody"), "nobody");
    }

    #[test]
    fn since_is_from_the_change() {
        let first = Instant::now();
        let later = first + std::time::Duration::from_secs(5);
        assert_eq!(since(Some(("app", first)), "app", later), Some(("app", first)));
        assert_eq!(since(Some(("app", first)), "lock", later), Some(("lock", later)));
        assert_eq!(since(None, "app", later), Some(("app", later)));
    }
}
