//! What a key does in a terminal: the control's own (copy, paste, scrolling), the program's, or
//! neither, so that the app and the desktop have it (docs/terminal.md, "Keys"; T2349).

use super::engine::{KeyMods, KeyName, KeyPress};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The selection goes to the clipboard. `then_clear`: it is let go, so that the same key
    /// pressed again is the program's.
    Copy {
        then_clear: bool,
    },
    Paste,
    /// The view goes up (positive) or down by screens.
    Page(isize),
    /// To the oldest line or to the newest.
    End {
        is_oldest: bool,
    },
    /// The program's.
    Send,
    /// Not the terminal's: it goes on to the window.
    Pass,
}

/// `is_command_chosen`: the person's shortcuts are with Command (the logo key, D257, D277), not
/// with Control. On a Mac they always are.
pub fn action(press: KeyPress, has_selection: bool, is_command_chosen: bool) -> Action {
    let KeyMods { shift, ctrl, alt, meta } = press.mods;
    let letter = match press.key {
        KeyName::Char(c) => Some(c.to_ascii_lowercase()),
        _ => None,
    };
    if meta {
        // The logo key is never the program's.
        return match letter {
            Some('c') if is_command_chosen && !ctrl && !alt && has_selection => Action::Copy { then_clear: false },
            Some('v') if is_command_chosen && !ctrl && !alt => Action::Paste,
            _ => Action::Pass,
        };
    }
    if ctrl && !alt {
        match letter {
            Some('c') if shift => return Action::Copy { then_clear: false },
            Some('c') if has_selection => return Action::Copy { then_clear: true },
            Some('v') => return Action::Paste,
            // With Control chosen, our apps' own commands in a terminal take Shift too.
            Some('w' | 'q' | 't' | 'n') if shift && !is_command_chosen => return Action::Pass,
            _ => {}
        }
    }
    if shift && !ctrl && !alt {
        match press.key {
            KeyName::PageUp => return Action::Page(1),
            KeyName::PageDown => return Action::Page(-1),
            KeyName::Home => return Action::End { is_oldest: true },
            KeyName::End => return Action::End { is_oldest: false },
            KeyName::Insert => return Action::Paste,
            _ => {}
        }
    }
    Action::Send
}
