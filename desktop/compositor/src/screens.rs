//! The screens, and which windows each shows (docs/proposals/several-screens.md, T985). There is one
//! today. Whoever needs windows asks one of two questions, by its name:
//! - **every window there is** ([`Comp::windows`]): a change of scale, the room, a window found by its
//!   number;
//! - **the windows in sight on a screen** ([`Comp::windows_shown`]): drawing, the pointer, the keyboard.

use smithay::{desktop::Window, output::Output};

use crate::state::Comp;

impl Comp {
    /// Every window there is, back to front, but those yet to show their first picture (`unmapped`).
    pub fn windows(&self) -> impl DoubleEndedIterator<Item = &Window> + ExactSizeIterator {
        self.space.elements()
    }

    /// The windows in sight on `screen`, back to front. With one screen, and one desktop on it, that
    /// is every window, those dragged past its edge too.
    pub fn windows_shown(&self, _screen: &Output) -> impl DoubleEndedIterator<Item = &Window> + ExactSizeIterator {
        self.windows()
    }
}
