// SPDX-License-Identifier: GPL-3.0-only
//! What the computer has to type and to point with besides Bluetooth, and
//! whether a switch holds Bluetooth off: read from /sys, never from a device.

use std::fs;
use std::path::Path;

use crate::model::Besides;

/// The kernel's word for a device on a Bluetooth bus (input.h).
const BLUETOOTH: u16 = 0x05;
/// And for one that a program made: nobody types a password on it.
const VIRTUAL: u16 = 0x06;

/// A capability mask of /sys/class/input/*/capabilities: hexadecimal words,
/// the highest first, each as wide as a long (64 bits on both of our
/// architectures).
fn has_bit(mask: &str, bit: usize) -> bool {
    mask.split_whitespace().rev().nth(bit / 64).and_then(|w| u64::from_str_radix(w, 16).ok()).is_some_and(|w| w >> (bit % 64) & 1 == 1)
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default().trim().to_owned()
}

pub fn besides(sys: &Path) -> Besides {
    let mut found = Besides::default();
    for entry in fs::read_dir(sys.join("class/input")).into_iter().flatten().flatten() {
        let dir = entry.path();
        if !entry.file_name().to_string_lossy().starts_with("input") || matches!(u16::from_str_radix(&read(&dir.join("id/bustype")), 16), Ok(BLUETOOTH | VIRTUAL)) {
            continue;
        }
        let cap = |name: &str| read(&dir.join("capabilities").join(name));
        let (key, rel, abs) = (cap("key"), cap("rel"), cap("abs"));
        // Letters, as KEY_Q to KEY_P: a power button has keys too.
        found.has_keyboard |= (16..=25).all(|k| has_bit(&key, k));
        // A mouse (moves and has a left button), a pad or a touch screen.
        let moves = has_bit(&rel, 0) && has_bit(&rel, 1) && has_bit(&key, 0x110);
        let touches = has_bit(&abs, 0) && has_bit(&abs, 1) && has_bit(&key, 0x14a);
        found.has_pointer |= moves || touches;
    }
    for entry in fs::read_dir(sys.join("class/rfkill")).into_iter().flatten().flatten() {
        let dir = entry.path();
        if read(&dir.join("type")) == "bluetooth" && (read(&dir.join("soft")) == "1" || read(&dir.join("hard")) == "1") {
            found.is_held_off = true;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_keyboard_a_mouse_and_a_power_button() {
        let root = std::env::temp_dir().join(format!("rouge-bluetooth-sys-{}", std::process::id()));
        let add = |name: &str, bus: &str, key: &str, rel: &str| {
            let d = root.join("class/input").join(name);
            fs::create_dir_all(d.join("id")).unwrap();
            fs::create_dir_all(d.join("capabilities")).unwrap();
            fs::write(d.join("id/bustype"), bus).unwrap();
            fs::write(d.join("capabilities/key"), key).unwrap();
            fs::write(d.join("capabilities/rel"), rel).unwrap();
        };
        // KEY_POWER alone; a keyboard over Bluetooth; a USB mouse.
        add("input0", "0019", "10000000000000 0", "0");
        add("input1", "0005", "fffffffffffffffe", "0");
        add("input2", "0003", "70000 0 0 0 0", "3");
        add("input4", "0006", "fffffffffffffffe", "0");
        let b = besides(&root);
        assert!(!b.has_keyboard && b.has_pointer && !b.is_held_off);
        add("input3", "0011", "fffffffffffffffe", "0");
        let rf = root.join("class/rfkill/rfkill0");
        fs::create_dir_all(&rf).unwrap();
        fs::write(rf.join("type"), "bluetooth\n").unwrap();
        fs::write(rf.join("soft"), "1\n").unwrap();
        fs::write(rf.join("hard"), "0\n").unwrap();
        let b = besides(&root);
        assert!(b.has_keyboard && b.is_held_off);
        let _ = fs::remove_dir_all(root);
    }
}
