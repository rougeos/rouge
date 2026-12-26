//! Trial (T1796): what a text field does on Linux when the runtime is told the Mac's set of keys,
//! with key events made as the Linux host makes them (rune-host, window/keys.rs): a letter with
//! the logo key is `Text` with `logo`; a letter with Control is `Command` with `cmd` and `ctrl`.
use rune_edit::{Key, KeyEvent, KeyPlatform, Mods, TextEdit};

const TEXT: &str = "one two\nthree four";

fn mods(held: &str) -> Mods {
    Mods {
        logo: held.contains("logo"),
        ctrl: held.contains("ctrl"),
        cmd: held.contains("ctrl"),
        alt: held.contains("alt"),
        shift: held.contains("shift"),
    }
}

fn letter(c: &str, held: &str) -> KeyEvent {
    let m = mods(held);
    let key = if m.cmd { Key::Command(c.chars().next().unwrap()) } else { Key::Text(c.to_string()) };
    KeyEvent { key, mods: m }
}

fn named(key: Key, held: &str) -> KeyEvent {
    KeyEvent { key, mods: mods(held) }
}

fn main() {
    let cases = [
        ("logo+a", letter("a", "logo")),
        ("logo+c", letter("c", "logo")),
        ("logo+x", letter("x", "logo")),
        ("logo+с (Cyrillic)", letter("с", "logo")),
        ("ctrl+a", letter("a", "ctrl")),
        ("ctrl+e", letter("e", "ctrl")),
        ("ctrl+k", letter("k", "ctrl")),
        ("ctrl+c", letter("c", "ctrl")),
        ("logo+Left", named(Key::Left, "logo")),
        ("logo+Up", named(Key::Up, "logo")),
        ("alt+Left", named(Key::Left, "alt")),
        ("ctrl+Left", named(Key::Left, "ctrl")),
        ("alt+Backspace", named(Key::Backspace, "alt")),
        ("logo+Backspace", named(Key::Backspace, "logo")),
        ("Home", named(Key::Home, "")),
        ("End", named(Key::End, "")),
    ];
    let mut count = 0;
    for platform in [KeyPlatform::Linux, KeyPlatform::Mac] {
        println!("--- {platform:?}: text {TEXT:?}, caret before 'four' (14)");
        for (name, ev) in &cases {
            let mut edit = TextEdit::new(TEXT);
            edit.set_selection(14, 14);
            // Copy and Cut with nothing selected tell nothing: select "two" for them.
            if name.ends_with("+c") || name.ends_with("+x") || name.contains("Cyrillic") {
                edit.set_selection(4, 7);
            }
            let out = edit.key_in_on(ev, None, platform);
            println!(
                "{name:20} edit_command={:?} selection={}..{} copied={:?} text={:?}",
                ev.edit_command_on(platform),
                edit.anchor,
                edit.focus,
                out.copy,
                edit.text
            );
            count += 1;
        }
        // Undo: type a letter, then the platform's undo keys.
        for held in ["logo", "ctrl"] {
            let mut edit = TextEdit::new(TEXT);
            edit.set_selection(14, 14);
            edit.key_in_on(&letter("z", ""), None, platform);
            edit.key_in_on(&letter("z", held), None, platform);
            println!("typed z, then {held}+z: text={:?}", edit.text);
            count += 1;
        }
    }
    println!("PASS: {count} cases run");
}
