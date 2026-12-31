//! What the web engine's program on Linux is told of the physical key behind a key event. Chromium takes the
//! place of a key (a page's `event.code`) from the X keycode, which is the kernel's (evdev) code and 8, and not
//! from the character the layout makes of it (`event.key`). The Windows key code (`event.keyCode`) comes from the
//! character where it says one, and from the place otherwise.

/// What Chromium is told of one key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Physical {
    /// The X keycode; 0 where the place is not known.
    pub native: i32,
    pub windows: i32,
    /// The Embedded Framework's flags for which of a key's places it is: the number pad, a left or a right one.
    pub flags: u32,
}

const IS_KEY_PAD: u32 = 512;
const IS_LEFT: u32 = 1024;
const IS_RIGHT: u32 = 2048;

/// The key of the kernel's code `evdev` (0: not known), whose character or name says `windows` (0: nothing).
pub fn physical(evdev: u32, windows: i32) -> Physical {
    if evdev == 0 {
        return Physical { native: 0, windows, flags: 0 };
    }
    let pad = pad(evdev);
    let windows = match pad {
        // A pad's digit is told as the pad's, and not as the digit above the letters.
        Some(pad) if windows == 0 || (0x30..=0x39).contains(&windows) => pad,
        _ => function(evdev).or((windows == 0).then(|| by_place(evdev)).flatten()).unwrap_or(windows),
    };
    let flags = match evdev {
        _ if pad.is_some() => IS_KEY_PAD,
        29 | 42 | 56 | 125 => IS_LEFT,
        54 | 97 | 100 | 126 => IS_RIGHT,
        _ => 0,
    };
    Physical { native: evdev as i32 + 8, windows, flags }
}

/// The number pad's keys, with Num Lock on.
fn pad(evdev: u32) -> Option<i32> {
    Some(match evdev {
        55 => 0x6A,
        71..=73 => 0x67 + (evdev as i32 - 71),
        74 => 0x6D,
        75..=77 => 0x64 + (evdev as i32 - 75),
        78 => 0x6B,
        79..=81 => 0x61 + (evdev as i32 - 79),
        82 => 0x60,
        83 => 0x6E,
        96 => 0x0D,
        98 => 0x6F,
        117 => 0xBB,
        121 => 0x6C,
        _ => return None,
    })
}

/// F1 to F24.
fn function(evdev: u32) -> Option<i32> {
    let number = match evdev {
        59..=68 => evdev - 59,
        87 | 88 => evdev - 87 + 10,
        183..=194 => evdev - 183 + 12,
        _ => return None,
    };
    Some(0x70 + number as i32)
}

/// What a US layout has in this place, and the keys that have no character.
fn by_place(evdev: u32) -> Option<i32> {
    let letter = |row: &str, at: u32| row.as_bytes().get(at as usize).map(|c| i32::from(*c));
    match evdev {
        2..=10 => Some(0x31 + (evdev as i32 - 2)),
        11 => Some(0x30),
        16..=25 => letter("QWERTYUIOP", evdev - 16),
        30..=38 => letter("ASDFGHJKL", evdev - 30),
        44..=50 => letter("ZXCVBNM", evdev - 44),
        12 => Some(0xBD),
        13 => Some(0xBB),
        26 => Some(0xDB),
        27 => Some(0xDD),
        39 => Some(0xBA),
        40 => Some(0xDE),
        41 => Some(0xC0),
        43 => Some(0xDC),
        51 => Some(0xBC),
        52 => Some(0xBE),
        53 => Some(0xBF),
        86 => Some(0xE2),
        42 | 54 => Some(0x10),
        29 | 97 => Some(0x11),
        56 | 100 => Some(0x12),
        125 => Some(0x5B),
        126 => Some(0x5C),
        58 => Some(0x14),
        69 => Some(0x90),
        70 => Some(0x91),
        99 => Some(0x2C),
        110 => Some(0x2D),
        119 => Some(0x13),
        127 => Some(0x5D),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_key_is_told_by_its_place() {
        // (the kernel's code, what the character says, the X keycode, the Windows code, the flags)
        let table = [
            (16, 0x51, 24, 0x51, 0),       // Q
            (16, 0x41, 24, 0x41, 0),       // the same place on a French layout, which has `a` there
            (30, 0, 38, 0x41, 0),          // a letter of a layout without Latin ones
            (2, 0x31, 10, 0x31, 0),        // 1
            (3, 0, 11, 0x32, 0),           // é on a French layout
            (103, 0x26, 111, 0x26, 0),     // Up
            (42, 0, 50, 0x10, IS_LEFT),    // Shift
            (54, 0, 62, 0x10, IS_RIGHT),
            (29, 0, 37, 0x11, IS_LEFT),    // Control
            (97, 0, 105, 0x11, IS_RIGHT),
            (56, 0, 64, 0x12, IS_LEFT),    // Alt
            (100, 0, 108, 0x12, IS_RIGHT),
            (125, 0, 133, 0x5B, IS_LEFT),  // the logo key
            (126, 0, 134, 0x5C, IS_RIGHT),
            (79, 0x31, 87, 0x61, IS_KEY_PAD), // the pad's 1
            (79, 0x23, 87, 0x23, IS_KEY_PAD), // the same with Num Lock off: End
            (78, 0, 86, 0x6B, IS_KEY_PAD),
            (96, 0x0D, 104, 0x0D, IS_KEY_PAD),
            (59, 0x70, 67, 0x70, 0),       // F1
            (88, 0x7B, 96, 0x7B, 0),       // F12
            (183, 0x7B, 191, 0x7C, 0),     // F13
            (110, 0, 118, 0x2D, 0),        // Insert
        ];
        for (evdev, said, native, windows, flags) in table {
            assert_eq!(physical(evdev, said), Physical { native, windows, flags }, "evdev {evdev} with {said:#x}");
        }
    }

    #[test]
    fn an_unknown_place_is_told_as_none() {
        assert_eq!(physical(0, 0x51), Physical { native: 0, windows: 0x51, flags: 0 });
    }
}
