//! A shortcut that an app's declared menu names, and the person chose (T2542;
//! kit/docs/proposals/declared-menus.md, section 3): which chords the desktop presses, where the
//! person's layouts have their keys, and the pressing, in the app's own window alone. What may be
//! pressed is checked here, whoever read the file that names it.

use smithay::{
    input::keyboard::{Keysym, xkb},
    reexports::wayland_server::{
        Resource,
        protocol::{wl_keyboard::KeyState, wl_surface::WlSurface},
    },
    utils::SERIAL_COUNTER,
};

use crate::state::Comp;

/// The keys a shortcut may end with, beside a letter, a digit and `F1` to `F12`.
const KEYS: [&str; 18] = [
    "Left", "Right", "Up", "Down", "Home", "End", "PageUp", "PageDown", "Tab", "Delete", "plus", "minus", "equal", "comma", "period", "slash",
    "bracketleft", "bracketright",
];
/// The keys of the typing block and what is around it. Those above are of other devices: one of them that
/// gives a sign is on no keyboard the person types on.
const CODES: std::ops::Range<u32> = 9..128;

/// One chord that may be pressed.
#[derive(Debug, PartialEq, Eq)]
pub struct Chord {
    is_control: bool,
    is_alt: bool,
    is_shift: bool,
    /// As the format names it.
    key: String,
}

impl Chord {
    /// `["Control", "Shift", "N"]`. None for any that the desktop does not press: one with no `Control`
    /// or `Alt` and no `F` key (it would be text), one with another modifier or key than the format's
    /// (no `Command`, `Return`, `Escape`, space or `Backspace`), and the desktop's own.
    pub fn new(keys: &[String]) -> Option<Chord> {
        let (key, modifiers) = keys.split_last()?;
        let mut chord = Chord { is_control: false, is_alt: false, is_shift: false, key: key.clone() };
        for modifier in modifiers {
            let held = match modifier.as_str() {
                "Control" => &mut chord.is_control,
                "Alt" => &mut chord.is_alt,
                "Shift" => &mut chord.is_shift,
                _ => return None,
            };
            if std::mem::replace(held, true) {
                return None;
            }
        }
        let f = f_key(key);
        let is_key = f.is_some() || KEYS.contains(&key.as_str()) || matches!(key.as_bytes(), [b'A'..=b'Z' | b'0'..=b'9']);
        let is_text = f.is_none() && !chord.is_control && !chord.is_alt;
        // With `Shift` or without it, but for the dock's key (dock_keys.rs).
        let is_the_desktops = (chord.is_alt && !chord.is_control && (key == "Tab" || f == Some(4)))
            || (chord.is_control && !chord.is_alt && !chord.is_shift && f == Some(3))
            || (chord.is_control && chord.is_alt && (f.is_some() || key == "Delete"));
        (is_key && !is_text && !is_the_desktops).then_some(chord)
    }

    /// Whether `Shift` is held for it, where its key gives the sign only with `Shift` (`only_shifted`). Not for a
    /// digit: where the digits are on the shifted level (French, Czech), people press the digit's key alone, and
    /// apps take it so.
    fn takes_shift(&self, only_shifted: bool) -> bool {
        self.is_shift || only_shifted && !matches!(self.key.as_bytes(), [b'0'..=b'9'])
    }
}

fn f_key(key: &str) -> Option<u8> {
    let n = key.strip_prefix('F')?;
    n.parse::<u8>().ok().filter(|f| (1..=12).contains(f) && n == f.to_string())
}

/// The sign that a key's name stands for. A letter is the one that its key types with no modifier.
fn sym_of(key: &str) -> Keysym {
    let name = match key {
        "PageUp" => "Prior".to_string(),
        "PageDown" => "Next".to_string(),
        _ if key.len() == 1 => key.to_ascii_lowercase(),
        _ => key.to_string(),
    };
    xkb::keysym_from_name(&name, xkb::KEYSYM_NO_FLAGS)
}

/// The key of `layout` that gives `sym` with no modifier, or else with `Shift`.
fn key_of(keymap: &xkb::Keymap, layout: xkb::LayoutIndex, sym: Keysym) -> Option<(xkb::Keycode, bool)> {
    let codes = || CODES.start.max(keymap.min_keycode().raw())..CODES.end.min(keymap.max_keycode().raw() + 1);
    [0, 1].into_iter().find_map(|level| {
        let code = codes().find(|&code| keymap.key_get_syms_by_level(code.into(), layout, level) == [sym])?;
        Some((code.into(), level == 1))
    })
}

/// Where `sym` is in the keymap's layouts, the one typed with first: the layout, the key, and whether
/// it takes `Shift` there.
fn find(keymap: &xkb::Keymap, typed: xkb::LayoutIndex, sym: Keysym) -> Option<(xkb::LayoutIndex, xkb::Keycode, bool)> {
    let others = (0..keymap.num_layouts()).filter(|&layout| layout != typed);
    std::iter::once(typed).chain(others).find_map(|layout| key_of(keymap, layout, sym).map(|(code, shift)| (layout, code, shift)))
}

/// The names of the format's keys that no layout of `keymap` gives: a row with one of them is gray.
pub fn lacks(keymap: &xkb::Keymap) -> Vec<String> {
    let letters = ('A'..='Z').chain('0'..='9').map(String::from);
    let all = KEYS.iter().map(|key| key.to_string()).chain(letters).chain((1..=12).map(|n| format!("F{n}")));
    all.filter(|key| find(keymap, 0, sym_of(key)).is_none()).collect()
}

impl Comp {
    /// Presses `chord` once in the window of `surface`: modifiers down, the key down and up, and the
    /// modifiers as they are. To its client's keyboards alone, past everything that the desktop's own
    /// keys do. False: nothing was pressed. The caller has seen that what the person types goes there.
    pub fn chord_press(&mut self, surface: &WlSurface, chord: &Chord) -> bool {
        let Some(client) = surface.client() else { return false };
        let Some(keyboard) = self.seat.get_keyboard() else { return false };
        let real = keyboard.modifier_state().serialized;
        let found = keyboard.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().unwrap();
            // SAFETY: it is not kept.
            let keymap = unsafe { xkb.keymap() };
            let (layout, code, is_shifted) = find(keymap, real.layout_effective, sym_of(&chord.key))?;
            // (None for a keymap that has no such modifier: nothing is pressed.)
            let bit = |name| Some(keymap.mod_get_index(name)).filter(|&index| index < u32::BITS).map(|index| 1u32 << index);
            let mut held = 0;
            for (is_held, name) in [
                (chord.is_control, xkb::MOD_NAME_CTRL),
                (chord.is_alt, xkb::MOD_NAME_ALT),
                (chord.takes_shift(is_shifted), xkb::MOD_NAME_SHIFT),
            ] {
                if is_held {
                    held |= bit(name)?;
                }
            }
            Some((layout, code, held))
        });
        let Some((layout, code, held)) = found else { return false };
        // (The same key held down by the person: its release would be told twice.)
        if keyboard.pressed_keys().contains(&code) {
            return false;
        }
        let keyboards: Vec<_> = keyboard.client_keyboards(&client).collect();
        if keyboards.is_empty() {
            return false;
        }
        self.typing_breaks_off();
        let serial = || SERIAL_COUNTER.next_serial();
        let (before, down, up, after) = (serial(), serial(), serial(), serial());
        let time = std::time::Duration::from(self.clock.now()).as_millis() as u32;
        // The kernel's number of the key, which is what a client is told.
        let number = code.raw() - 8;
        for to in &keyboards {
            to.modifiers(before.into(), held, 0, 0, layout);
            to.key(down.into(), time, number, KeyState::Pressed);
            to.key(up.into(), time, number, KeyState::Released);
            to.modifiers(after.into(), real.depressed, real.latched, real.locked, real.layout_effective);
        }
        // What the app may name, to open a menu of its own by this key.
        self.note_input(down, Some(surface));
        if let Some(window) = self.window_for_surface(surface) {
            self.ping_window(&window);
        }
        // (A translated app is told what is held in its own shape.)
        self.translate_sync();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chord(keys: &[&str]) -> Option<Chord> {
        Chord::new(&keys.iter().map(|k| k.to_string()).collect::<Vec<_>>())
    }

    fn keymap(layouts: &str) -> xkb::Keymap {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        xkb::Keymap::new_from_names(&context, "", "", layouts, "", None, xkb::KEYMAP_COMPILE_NO_FLAGS).expect("a layout")
    }

    #[test]
    fn what_would_be_text_or_is_the_desktop_s_is_not_pressed() {
        for good in [&["Control", "A"][..], &["Alt", "0"], &["F1"], &["Shift", "F12"], &["Control", "Alt", "Shift", "Z"], &["Control", "Tab"], &["Control", "F4"], &["Alt", "F3"], &["Control", "Delete"]] {
            assert!(chord(good).is_some(), "{good:?}");
        }
        for bad in [
            &[][..], &["A"], &["Shift", "A"], &["Tab"], &["Delete"], &["Command", "A"], &["Super", "F1"], &["Control", "Control", "A"],
            &["Control", "a"], &["Control", "F0"], &["Control", "F13"], &["Control", "Return"], &["Control", "Escape"], &["Control", "space"],
            &["Control", "BackSpace"], &["Alt", "Tab"], &["Alt", "Shift", "Tab"], &["Alt", "F4"], &["Control", "F3"], &["Shift", "Alt", "F4"],
            &["Control", "Alt", "F1"], &["Control", "Alt", "Shift", "F7"], &["Control", "Alt", "Delete"], &["Control"],
        ] {
            assert!(chord(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn a_key_is_found_in_the_layout_typed_with_first() {
        let at = |layouts, typed, key| find(&keymap(layouts), typed, sym_of(key)).map(|(layout, code, shift)| (layout, code.raw() - 8, shift));
        assert_eq!(at("us", 0, "T"), Some((0, 20, false)));
        assert_eq!(at("us", 0, "plus"), Some((0, 13, true)));
        assert_eq!(at("us", 0, "minus"), Some((0, 12, false)));
        assert_eq!(at("us", 0, "PageDown"), Some((0, 109, false)));
        assert_eq!(at("de", 0, "plus"), Some((0, 27, false)));
        assert_eq!(at("fr", 0, "A"), Some((0, 16, false)));
        assert_eq!(at("fr", 0, "1"), Some((0, 2, true)));
        // Russian is typed with and has no Latin letter: the other layout's key. What both have is the one typed with.
        assert_eq!(at("us,ru", 1, "T"), Some((0, 20, false)));
        assert_eq!(at("us,ru", 1, "F5"), Some((1, 63, false)));
        assert_eq!(at("de,us", 1, "plus"), Some((1, 13, true)));
    }

    #[test]
    fn a_digit_is_pressed_without_shift() {
        let of = |keys: &[&str], only_shifted| chord(keys).expect("a chord").takes_shift(only_shifted);
        assert!(!of(&["Control", "1"], true) && of(&["Control", "Shift", "1"], true) && of(&["Control", "plus"], true) && !of(&["Control", "plus"], false));
    }

    #[test]
    fn what_no_layout_gives_is_named() {
        assert!(lacks(&keymap("us")).is_empty(), "{:?}", lacks(&keymap("us")));
        // Only with the third level there.
        let german = lacks(&keymap("de"));
        assert!(german.iter().any(|k| k == "bracketleft") && !german.iter().any(|k| k == "A"), "{german:?}");
        assert!(lacks(&keymap("de,us")).is_empty());
    }
}
