//! Command-Escape, the way back to the desktop that always works (D84, D575). The compositor takes it
//! before any program, so one that has stopped cannot keep it.
//!
//! **Today it does one thing:** it puts Personal setup away (personal_setup.rs). T107 builds the rest
//! (full screen, a held pointer, a keyboard grab, the desktop itself) and takes this over: the key is
//! asked for in one place (`is_key`), and what it does in one (`Comp::way_back`).

use smithay::input::keyboard::{ModifiersState, keysyms};

use crate::state::Comp;

/// Whether the key pressed is Command-Escape. `first`: the key's first-level symbol.
pub fn is_key(first: Option<u32>, held: &ModifiersState) -> bool {
    first == Some(keysyms::KEY_Escape) && held.logo && !(held.ctrl || held.alt || held.shift)
}

impl Comp {
    pub fn way_back(&mut self) {
        self.personal_setup_puts_away();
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
}
