//! Our keys to the Embedded Framework's key events. On macOS it rebuilds a native key event
//! from `native_key_code` (a virtual key code) and `character`, so both must be right; Windows
//! key codes are filled too. Text keys are mapped by their character on a US layout, which is
//! what a proof needs; our own embedding will take the platform's key event as it came.
//! On Linux the key's place comes from the input itself (`kit_web::physical`), and the virtual
//! key code here is not used.

use kit_core::surface::{Key, Mods};

/// (macOS virtual key code, Windows key code, the character a key down carries).
pub fn codes(key: &Key) -> (i32, i32, u16) {
    match key {
        Key::Enter => (0x24, 0x0D, 0x0D),
        Key::Tab => (0x30, 0x09, 0x09),
        Key::Backspace => (0x33, 0x08, 0x7F),
        Key::Delete => (0x75, 0x2E, 0xF728),
        Key::Escape => (0x35, 0x1B, 0x1B),
        Key::Space => (0x31, 0x20, 0x20),
        Key::Left => (0x7B, 0x25, 0xF702),
        Key::Right => (0x7C, 0x27, 0xF703),
        Key::Up => (0x7E, 0x26, 0xF700),
        Key::Down => (0x7D, 0x28, 0xF701),
        Key::Home => (0x73, 0x24, 0xF729),
        Key::End => (0x77, 0x23, 0xF72B),
        Key::PageUp => (0x74, 0x21, 0xF72C),
        Key::PageDown => (0x79, 0x22, 0xF72D),
        Key::F(n) => {
            const MAC: [i32; 12] = [0x7A, 0x78, 0x63, 0x76, 0x60, 0x61, 0x62, 0x64, 0x65, 0x6D, 0x67, 0x6F];
            let i = (*n as usize).clamp(1, 12) - 1;
            (MAC[i], 0x70 + i as i32, 0xF704 + i as u16)
        }
        Key::Text(t) => {
            let c = t.chars().next().unwrap_or('\0');
            (mac_text(c.to_ascii_lowercase()), win_text(c), c as u32 as u16)
        }
        Key::Other => (0, 0, 0),
    }
}

fn mac_text(c: char) -> i32 {
    match c {
        'a' => 0x00, 's' => 0x01, 'd' => 0x02, 'f' => 0x03, 'h' => 0x04, 'g' => 0x05, 'z' => 0x06, 'x' => 0x07,
        'c' => 0x08, 'v' => 0x09, 'b' => 0x0B, 'q' => 0x0C, 'w' => 0x0D, 'e' => 0x0E, 'r' => 0x0F, 'y' => 0x10,
        't' => 0x11, '1' | '!' => 0x12, '2' | '@' => 0x13, '3' | '#' => 0x14, '4' | '$' => 0x15, '6' | '^' => 0x16,
        '5' | '%' => 0x17, '=' | '+' => 0x18, '9' | '(' => 0x19, '7' | '&' => 0x1A, '-' | '_' => 0x1B, '8' | '*' => 0x1C,
        '0' | ')' => 0x1D, ']' | '}' => 0x1E, 'o' => 0x1F, 'u' => 0x20, '[' | '{' => 0x21, 'i' => 0x22, 'p' => 0x23,
        'l' => 0x25, 'j' => 0x26, '\'' | '"' => 0x27, 'k' => 0x28, ';' | ':' => 0x29, '\\' | '|' => 0x2A, ',' | '<' => 0x2B,
        '/' | '?' => 0x2C, 'n' => 0x2D, 'm' => 0x2E, '.' | '>' => 0x2F, '`' | '~' => 0x32, ' ' => 0x31,
        _ => 0,
    }
}

fn win_text(c: char) -> i32 {
    match c {
        'a'..='z' => c.to_ascii_uppercase() as i32,
        'A'..='Z' | '0'..='9' => c as i32,
        ' ' => 0x20,
        _ => 0,
    }
}

/// The Embedded Framework's modifier flags.
pub fn flags(m: Mods) -> u32 {
    (if m.shift { 2 } else { 0 }) | (if m.ctrl { 4 } else { 0 }) | (if m.alt { 8 } else { 0 }) | (if m.meta { 128 } else { 0 })
}
