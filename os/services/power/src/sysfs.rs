// SPDX-License-Identifier: GPL-3.0-only
//! Read-only discovery of backlight and keyboard LED devices under `/sys/class`.
//!
//! `rouge-power` NEVER writes to `/sys`. Hardware brightness writes go
//! exclusively through `org.freedesktop.login1.Session.SetBrightness`.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use crate::profiles::validate_sysfs_name;

const SYS_CLASS_ROOT: &str = "/sys/class";
const MAX_SYSFS_LINE_BYTES: usize = 64;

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
/// Matches profile device names first, then falls back to deterministic
/// discovery (`backlight/*` ranked by `type`: `firmware` < `platform` < `raw`
/// < other/missing, tie-broken alphabetically; `leds/*kbd_backlight` sorted
/// alphabetically).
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
        backlight_type_rank,
    );
    let keyboard = discover_channel(
        &sys_class_root.join("leds"),
        preferred_kbd,
        |name| name.ends_with("kbd_backlight"),
        |_, _| 0,
    );
    DiscoveredDevices { panel, keyboard }
}

/// Rank `/sys/class/backlight/<name>/type`:
/// `firmware` (0) < `platform` (1) < `raw` (2) < other/missing (3).
fn backlight_type_rank(class_dir: &Path, name: &str) -> u8 {
    let Some(kind) = read_trimmed_file(&class_dir.join(name).join("type")) else {
        return 3;
    };
    match kind.as_str() {
        "firmware" => 0,
        "platform" => 1,
        "raw" => 2,
        _ => 3,
    }
}

fn discover_channel(
    class_dir: &Path,
    preferred: Option<&str>,
    generic_filter: impl Fn(&str) -> bool,
    rank_fn: impl Fn(&Path, &str) -> u8,
) -> Option<DiscoveredChannel> {
    if let Some(name) = preferred
        && validate_sysfs_name(name, "preferred_device").is_ok()
        && let Some(ch) = probe_device(class_dir, name)
    {
        return Some(ch);
    }

    let entries = fs::read_dir(class_dir).ok()?;
    let mut candidates: Vec<(u8, String)> = Vec::new();
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str()
            && validate_sysfs_name(name, "sysfs_device").is_ok()
            && generic_filter(name)
        {
            let rank = rank_fn(class_dir, name);
            candidates.push((rank, name.to_string()));
        }
    }
    candidates.sort();
    for (_, name) in candidates {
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

fn read_trimmed_file(path: &Path) -> Option<String> {
    let file = File::open(path).ok()?;
    let mut buf = Vec::new();
    file.take(MAX_SYSFS_LINE_BYTES as u64 + 1)
        .read_to_end(&mut buf)
        .ok()?;
    if buf.len() > MAX_SYSFS_LINE_BYTES {
        return None;
    }
    let text = std::str::from_utf8(&buf).ok()?.trim();
    Some(text.to_string())
}

fn read_u32_file(path: &Path) -> Option<u32> {
    read_trimmed_file(path)?.parse::<u32>().ok()
}
