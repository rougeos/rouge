//! xkbcommon keysyms (from smithay-client-toolkit) to W3C keyboard events (ui-events).

use masonry::core::keyboard::{Code, Key, KeyState, KeyboardEvent, Location, Modifiers, NamedKey};
use smithay_client_toolkit::seat::keyboard::{KeyEvent, Keysym, Modifiers as SctkModifiers};

pub fn modifiers(m: &SctkModifiers) -> Modifiers {
    let mut out = Modifiers::empty();
    out.set(Modifiers::CONTROL, m.ctrl);
    out.set(Modifiers::ALT, m.alt);
    out.set(Modifiers::SHIFT, m.shift);
    out.set(Modifiers::META, m.logo);
    out.set(Modifiers::CAPS_LOCK, m.caps_lock);
    out.set(Modifiers::NUM_LOCK, m.num_lock);
    out
}

fn named(sym: Keysym) -> Option<NamedKey> {
    use NamedKey as N;
    Some(match sym {
        Keysym::BackSpace => N::Backspace,
        Keysym::Tab | Keysym::ISO_Left_Tab => N::Tab,
        Keysym::Return | Keysym::KP_Enter => N::Enter,
        Keysym::Escape => N::Escape,
        Keysym::Delete | Keysym::KP_Delete => N::Delete,
        Keysym::Insert => N::Insert,
        Keysym::Home | Keysym::KP_Home => N::Home,
        Keysym::End | Keysym::KP_End => N::End,
        Keysym::Page_Up | Keysym::KP_Page_Up => N::PageUp,
        Keysym::Page_Down | Keysym::KP_Page_Down => N::PageDown,
        Keysym::Left | Keysym::KP_Left => N::ArrowLeft,
        Keysym::Right | Keysym::KP_Right => N::ArrowRight,
        Keysym::Up | Keysym::KP_Up => N::ArrowUp,
        Keysym::Down | Keysym::KP_Down => N::ArrowDown,
        Keysym::Shift_L | Keysym::Shift_R => N::Shift,
        Keysym::Control_L | Keysym::Control_R => N::Control,
        Keysym::Alt_L | Keysym::Alt_R => N::Alt,
        Keysym::Super_L | Keysym::Super_R => N::Meta,
        Keysym::Caps_Lock => N::CapsLock,
        Keysym::F1 => N::F1,
        Keysym::F2 => N::F2,
        Keysym::F3 => N::F3,
        Keysym::F4 => N::F4,
        Keysym::F5 => N::F5,
        Keysym::F6 => N::F6,
        Keysym::F7 => N::F7,
        Keysym::F8 => N::F8,
        Keysym::F9 => N::F9,
        Keysym::F10 => N::F10,
        Keysym::F11 => N::F11,
        Keysym::F12 => N::F12,
        _ => return None,
    })
}

/// Physical key from the evdev scancode, for the keys Masonry's text editing cares about.
fn code(raw: u32) -> Code {
    // evdev codes, see linux/input-event-codes.h
    match raw {
        14 => Code::Backspace,
        15 => Code::Tab,
        28 => Code::Enter,
        1 => Code::Escape,
        111 => Code::Delete,
        102 => Code::Home,
        107 => Code::End,
        105 => Code::ArrowLeft,
        106 => Code::ArrowRight,
        103 => Code::ArrowUp,
        108 => Code::ArrowDown,
        30 => Code::KeyA,
        46 => Code::KeyC,
        47 => Code::KeyV,
        45 => Code::KeyX,
        44 => Code::KeyZ,
        57 => Code::Space,
        _ => Code::Unidentified,
    }
}

pub fn key_event(ev: &KeyEvent, state: KeyState, mods: Modifiers, repeat: bool) -> KeyboardEvent {
    let key = match named(ev.keysym) {
        Some(n) => Key::Named(n),
        None => match &ev.utf8 {
            // Control characters (Ctrl+A gives "\u{1}") are not text: report the base letter.
            Some(s) if !s.is_empty() && !s.chars().any(char::is_control) => Key::Character(s.clone()),
            _ => match ev.keysym.key_char() {
                Some(c) if !c.is_control() => Key::Character(c.to_lowercase().to_string()),
                _ => Key::Named(NamedKey::Unidentified),
            },
        },
    };
    KeyboardEvent {
        state,
        key,
        code: code(ev.raw_code),
        location: Location::Standard,
        modifiers: mods,
        repeat,
        is_composing: false,
    }
}
