// SPDX-License-Identifier: MIT
//! Read-only discovery of backlight and keyboard LED devices under `/sys/class`.
//!
//! `rouge-power` NEVER writes to `/sys`. Hardware brightness writes go
//! exclusively through `org.freedesktop.login1.Session.SetBrightness`.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use crate::profiles::validate_sysfs_name;

const SYS_CLASS_ROOT: &str = "/sys/class";
const MAX_SYSFS_INT_BYTES: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredChannel {
    pub name: String,
    pub max_brightness: u32,
    pub initial_raw: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiscoveredDevices {
    pub panel: Option<DiscoveredChannel>,
    pub keyboard: Option<DiscoveredChannel>,
}

/// Discover display backlight and keyboard LED devices from `/sys/class`.
/// Matches profile device names first, then falls back to deterministic sorted
/// generic discovery (`backlight/*`, `leds/*kbd_backlight`).
pub fn discover(
    preferred_panel: Option<&str>,
    preferred_kbd: Option<&str>,
) -> DiscoveredDevices {
    discover_in(Path::new(SYS_CLASS_ROOT), preferred_panel, preferred_kbd)
}

/// Testable read-only discovery rooted at an arbitrary `sys_class_root`.
pub fn discover_in(
    sys_class_root: &Path,
    preferred_panel: Option<&str>,
    preferred_kbd: Option<&str>,
) -> DiscoveredDevices {
    let panel = discover_channel(
        &sys_class_root.join("backlight"),
        preferred_panel,
        |_| true,
    );
    let keyboard = discover_channel(
        &sys_class_root.join("leds"),
        preferred_kbd,
        |name| name.ends_with("kbd_backlight"),
    );
    DiscoveredDevices { panel, keyboard }
}

fn discover_channel(
    class_dir: &Path,
    preferred: Option<&str>,
    generic_filter: impl Fn(&str) -> bool,
) -> Option<DiscoveredChannel> {
    if let Some(name) = preferred
        && validate_sysfs_name(name, "preferred_device").is_ok()
        && let Some(ch) = probe_device(class_dir, name)
    {
        return Some(ch);
    }

    let entries = fs::read_dir(class_dir).ok()?;
    let mut names = Vec::new();
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str()
            && validate_sysfs_name(name, "sysfs_device").is_ok()
            && generic_filter(name)
        {
            names.push(name.to_string());
        }
    }
    names.sort();
    for name in names {
        if let Some(ch) = probe_device(class_dir, &name) {
            return Some(ch);
        }
    }
    None
}

fn probe_device(class_dir: &Path, name: &str) -> Option<DiscoveredChannel> {
    let dev_dir = class_dir.join(name);
    let max_brightness = read_u32_file(&dev_dir.join("max_brightness"))?;
    if max_brightness == 0 {
        return None;
    }
    let initial_raw = read_u32_file(&dev_dir.join("brightness")).map(|v| v.min(max_brightness));
    Some(DiscoveredChannel {
        name: name.to_string(),
        max_brightness,
        initial_raw,
    })
}

fn read_u32_file(path: &Path) -> Option<u32> {
    let file = File::open(path).ok()?;
    let mut buf = Vec::new();
    file.take(MAX_SYSFS_INT_BYTES as u64 + 1)
        .read_to_end(&mut buf)
        .ok()?;
    if buf.len() > MAX_SYSFS_INT_BYTES {
        return None;
    }
    let text = std::str::from_utf8(&buf).ok()?.trim();
    text.parse::<u32>().ok()
}
