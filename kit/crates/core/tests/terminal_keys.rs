//! What a key does in a terminal (kit_core::terminal::keys; T2349), in both shortcut settings.

use kit_core::terminal::engine::{KeyMods, KeyName, KeyPress};
use kit_core::terminal::keys::{Action, action};

fn press(key: KeyName, mods: &str) -> KeyPress {
    let mods = KeyMods { shift: mods.contains('s'), ctrl: mods.contains('c'), alt: mods.contains('a'), meta: mods.contains('m') };
    KeyPress { key, mods, is_repeat: false }
}

fn letter(c: char, mods: &str) -> KeyPress {
    press(KeyName::Char(c), mods)
}

#[test]
fn control_c_copies_a_selection_and_otherwise_is_the_programs() {
    for is_command in [true, false] {
        assert_eq!(action(letter('c', "c"), true, is_command), Action::Copy { then_clear: true });
        assert_eq!(action(letter('c', "c"), false, is_command), Action::Send);
        assert_eq!(action(letter('v', "c"), false, is_command), Action::Paste);
        assert_eq!(action(letter('C', "cs"), false, is_command), Action::Copy { then_clear: false });
        assert_eq!(action(letter('V', "cs"), false, is_command), Action::Paste);
        for c in ['a', 'd', 'w', 'q', 't', 'z'] {
            assert_eq!(action(letter(c, "c"), true, is_command), Action::Send, "Control-{c}");
        }
    }
}

#[test]
fn command_copies_and_pastes_only_where_command_is_chosen() {
    assert_eq!(action(letter('c', "m"), true, true), Action::Copy { then_clear: false });
    assert_eq!(action(letter('c', "m"), false, true), Action::Pass);
    assert_eq!(action(letter('v', "m"), false, true), Action::Paste);
    assert_eq!(action(letter('c', "m"), true, false), Action::Pass);
    assert_eq!(action(letter('v', "m"), false, false), Action::Pass);
    assert_eq!(action(letter('w', "m"), false, true), Action::Pass);
    assert_eq!(action(press(KeyName::Left, "m"), false, false), Action::Pass);
}

#[test]
fn shift_scrolls_and_our_apps_commands_pass_with_control_chosen() {
    assert_eq!(action(press(KeyName::PageUp, "s"), false, true), Action::Page(1));
    assert_eq!(action(press(KeyName::End, "s"), false, true), Action::End { is_oldest: false });
    assert_eq!(action(press(KeyName::PageUp, ""), false, true), Action::Send);
    assert_eq!(action(press(KeyName::Insert, "s"), false, true), Action::Paste);
    for c in ['W', 'Q', 'T', 'N'] {
        assert_eq!(action(letter(c, "cs"), false, false), Action::Pass);
        assert_eq!(action(letter(c, "cs"), false, true), Action::Send);
    }
}
