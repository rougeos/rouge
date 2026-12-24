// SPDX-License-Identifier: MIT
//! Strict declarative hardware profile schema (pure whole-number JSON),
//! validation, machine discovery, and generic linear fallback.
//!
//! Hardware profiles (`*.json`) live under `/usr/share/rouge/variants/*/power`
//! and `/usr/share/rouge/power/profiles`. Per-user preferences stay strictly
//! outside hardware profiles.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

pub const MAX_PROFILE_BYTES: usize = 64 * 1024;
pub const MAX_DT_BYTES: usize = 64 * 1024;
pub const MAX_DMI_BYTES: usize = 4 * 1024;
pub const MAX_SYSFS_NAME_LEN: usize = 64;
pub const MAX_CURVE_POINTS: usize = 32;
pub const BPS_MAX: u16 = 10_000;
pub const MLUX_PER_LUX: u64 = 1_000;
/// Generic display minimum brightness floor (5.00% == 500 bps) used when no
/// hardware profile display section specifies a higher floor.
pub const GENERIC_DISPLAY_MIN_BPS: u16 = 500;

pub const DEFAULT_VARIANTS_ROOT: &str = "/usr/share/rouge/variants";
pub const DEFAULT_PROFILES_DIR: &str = "/usr/share/rouge/power/profiles";
pub const SYSFS_DT_COMPATIBLE: &str = "/sys/firmware/devicetree/base/compatible";
pub const SYSFS_DMI_PRODUCT_NAME: &str = "/sys/class/dmi/id/product_name";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurvePoint {
    /// Ambient illuminance in integer millilux (`1 lux = 1000 mlux`).
    pub lux_mlux: u64,
    /// Target brightness in integer basis points (`0..=10_000`, where `10_000 == 100.00%`).
    pub brightness_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeviceNames {
    /// LED name for `org.freedesktop.login1.Session.SetBrightness("leds", name, raw)`.
    pub kbd_led_name: Option<String>,
    /// Backlight name for `org.freedesktop.login1.Session.SetBrightness("backlight", name, raw)`.
    pub panel_backlight_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SamplingConfig {
    pub als_smoothing_num: u32,
    pub als_smoothing_den: u32,
    pub lux_hysteresis_pct: u16,
    pub lux_hysteresis_min_mlux: u64,
    pub min_change_interval_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardCurveConfig {
    pub bright_off_mlux: u64,
    pub bright_on_mlux: u64,
    pub fade_in_ms: u64,
    pub fade_out_ms: u64,
    pub ramp_ms: u64,
    pub min_visible_bps: u16,
    pub curve: Vec<CurvePoint>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayCurveConfig {
    pub fade_ms: u64,
    pub min_brightness_bps: u16,
    pub max_brightness_bps: u16,
    pub lux_hysteresis_pct: u16,
    pub lux_hysteresis_min_mlux: u64,
    pub min_change_interval_ms: u64,
    pub curve: Vec<CurvePoint>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareProfile {
    pub id: String,
    pub model_name: String,
    pub compatibles: Vec<String>,
    pub devices: DeviceNames,
    pub sampling: SamplingConfig,
    pub keyboard: Option<KeyboardCurveConfig>,
    pub display: Option<DisplayCurveConfig>,
}

/// Generate a strict object-only `serde::Deserialize` implementation that
/// rejects unknown fields, duplicate keys, array-form structs, null values,
/// and missing required fields.
macro_rules! impl_strict_json_object {
    (
        $ty:ident, $expecting:literal {
            req: [ $( $req_field:ident : $req_ty:ty ),* $(,)? ],
            opt: [ $( $opt_field:ident : $opt_ty:ty ),* $(,)? ]
        }
    ) => {
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                struct V;
                impl<'de> Visitor<'de> for V {
                    type Value = $ty;

                    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                        f.write_str($expecting)
                    }

                    fn visit_map<A: MapAccess<'de>>(
                        self,
                        mut map: A,
                    ) -> Result<$ty, A::Error> {
                        const FIELDS: &[&str] = &[
                            $( stringify!($req_field), )*
                            $( stringify!($opt_field), )*
                        ];
                        $( let mut $req_field: Option<$req_ty> = None; )*
                        $( let mut $opt_field: Option<$opt_ty> = None; )*

                        while let Some(key) = map.next_key::<String>()? {
                            match key.as_str() {
                                $(
                                    stringify!($req_field) => {
                                        if $req_field.is_some() {
                                            return Err(de::Error::duplicate_field(stringify!($req_field)));
                                        }
                                        $req_field = Some(map.next_value::<$req_ty>()?);
                                    }
                                )*
                                $(
                                    stringify!($opt_field) => {
                                        if $opt_field.is_some() {
                                            return Err(de::Error::duplicate_field(stringify!($opt_field)));
                                        }
                                        $opt_field = Some(map.next_value::<$opt_ty>()?);
                                    }
                                )*
                                _ => return Err(de::Error::unknown_field(&key, FIELDS)),
                            }
                        }

                        Ok($ty {
                            $(
                                $req_field: $req_field.ok_or_else(|| {
                                    de::Error::missing_field(stringify!($req_field))
                                })?,
                            )*
                            $( $opt_field, )*
                        })
                    }
                }
                d.deserialize_map(V)
            }
        }
    };
}

impl_strict_json_object!(CurvePoint, "a curve point JSON object" {
    req: [
        lux_mlux: u64,
        brightness_bps: u16,
    ],
    opt: []
});

impl_strict_json_object!(DeviceNames, "a devices JSON object" {
    req: [],
    opt: [
        kbd_led_name: String,
        panel_backlight_name: String,
    ]
});

impl_strict_json_object!(SamplingConfig, "a sampling JSON object" {
    req: [
        als_smoothing_num: u32,
        als_smoothing_den: u32,
        lux_hysteresis_pct: u16,
        lux_hysteresis_min_mlux: u64,
        min_change_interval_ms: u64,
    ],
    opt: []
});

impl_strict_json_object!(KeyboardCurveConfig, "a keyboard curve JSON object" {
    req: [
        bright_off_mlux: u64,
        bright_on_mlux: u64,
        fade_in_ms: u64,
        fade_out_ms: u64,
        ramp_ms: u64,
        min_visible_bps: u16,
        curve: Vec<CurvePoint>,
    ],
    opt: []
});

impl_strict_json_object!(DisplayCurveConfig, "a display curve JSON object" {
    req: [
        fade_ms: u64,
        min_brightness_bps: u16,
        max_brightness_bps: u16,
        lux_hysteresis_pct: u16,
        lux_hysteresis_min_mlux: u64,
        min_change_interval_ms: u64,
        curve: Vec<CurvePoint>,
    ],
    opt: []
});

impl_strict_json_object!(HardwareProfile, "a hardware profile JSON object" {
    req: [
        id: String,
        model_name: String,
        compatibles: Vec<String>,
        devices: DeviceNames,
        sampling: SamplingConfig,
    ],
    opt: [
        keyboard: KeyboardCurveConfig,
        display: DisplayCurveConfig,
    ]
});

pub fn validate_sysfs_name(name: &str, field: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > MAX_SYSFS_NAME_LEN {
        return Err(format!("{field} must be 1..={MAX_SYSFS_NAME_LEN} bytes"));
    }
    if name == "." || name == ".." || name.contains("..") {
        return Err(format!("{field} must not contain path traversal"));
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
    {
        return Err(format!("{field} contains invalid characters: '{name}'"));
    }
    Ok(())
}

impl HardwareProfile {
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        if src.len() > MAX_PROFILE_BYTES {
            return Err(format!("profile exceeds {MAX_PROFILE_BYTES} bytes"));
        }
        let profile: Self =
            serde_json::from_str(src).map_err(|e| format!("invalid profile JSON: {e}"))?;
        profile.validate()?;
        Ok(profile)
    }

    pub fn from_json_file(path: &Path) -> Result<Self, String> {
        let bytes = read_regular_file_bounded(path, MAX_PROFILE_BYTES)?;
        let text =
            String::from_utf8(bytes).map_err(|_| format!("{} not UTF-8", path.display()))?;
        Self::from_json_str(&text)
            .map_err(|e| format!("invalid profile {}: {e}", path.display()))
    }

    /// Minimum display brightness floor in basis points (never black screen).
    pub fn display_min_brightness_bps(&self) -> u16 {
        self.display
            .as_ref()
            .map(|d| d.min_brightness_bps)
            .unwrap_or(GENERIC_DISPLAY_MIN_BPS)
    }

    /// Generic linear fallback when no hardware-specific profile matches.
    /// Supports zero, one, or both backlight devices so desktops without
    /// internal backlights still run cleanly.
    pub fn generic_fallback(
        kbd_led_name: Option<String>,
        panel_backlight_name: Option<String>,
    ) -> Self {
        let keyboard = kbd_led_name.as_ref().map(|_| KeyboardCurveConfig {
            bright_off_mlux: 45_000,
            bright_on_mlux: 30_000,
            fade_in_ms: 350,
            fade_out_ms: 1_200,
            ramp_ms: 500,
            min_visible_bps: 400,
            curve: vec![
                CurvePoint { lux_mlux: 0, brightness_bps: 4_000 },
                CurvePoint { lux_mlux: 45_000, brightness_bps: 0 },
            ],
        });
        let display = panel_backlight_name.as_ref().map(|_| DisplayCurveConfig {
            fade_ms: 800,
            min_brightness_bps: GENERIC_DISPLAY_MIN_BPS,
            max_brightness_bps: BPS_MAX,
            lux_hysteresis_pct: 18,
            lux_hysteresis_min_mlux: 5_000,
            min_change_interval_ms: 1_500,
            curve: vec![
                CurvePoint { lux_mlux: 0, brightness_bps: 1_000 },
                CurvePoint { lux_mlux: 50_000, brightness_bps: 4_000 },
                CurvePoint { lux_mlux: 500_000, brightness_bps: 7_500 },
                CurvePoint { lux_mlux: 2_000_000, brightness_bps: BPS_MAX },
            ],
        });
        Self {
            id: "generic-linear".to_string(),
            model_name: "Generic Linear Fallback".to_string(),
            compatibles: vec!["generic".to_string()],
            devices: DeviceNames {
                kbd_led_name,
                panel_backlight_name,
            },
            sampling: SamplingConfig {
                als_smoothing_num: 1,
                als_smoothing_den: 4,
                lux_hysteresis_pct: 15,
                lux_hysteresis_min_mlux: 2_000,
                min_change_interval_ms: 1_200,
            },
            keyboard,
            display,
        }
    }

    /// Strict validation for loaded JSON hardware profiles (requires at least
    /// one configured channel).
    pub fn validate(&self) -> Result<(), String> {
        self.validate_common()?;
        if self.devices.kbd_led_name.is_none() && self.devices.panel_backlight_name.is_none() {
            return Err("profile must define kbd_led_name and/or panel_backlight_name".into());
        }
        if self.keyboard.is_none() && self.display.is_none() {
            return Err("profile must define keyboard and/or display".into());
        }
        Ok(())
    }

    /// Validation for runtime engine construction (allows generic fallback on
    /// machines with zero backlight devices).
    pub fn validate_for_runtime(&self) -> Result<(), String> {
        self.validate_common()
    }

    fn validate_common(&self) -> Result<(), String> {
        if self.id.is_empty()
            || self.id.len() > 64
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err(format!("invalid profile id '{}'", self.id));
        }
        if self.model_name.is_empty() || self.model_name.len() > 128 {
            return Err("invalid model_name".into());
        }
        if self.compatibles.is_empty() || self.compatibles.iter().any(|c| c.is_empty()) {
            return Err("compatibles must be a non-empty list of non-empty strings".into());
        }
        if let Some(ref k) = self.devices.kbd_led_name {
            validate_sysfs_name(k, "devices.kbd_led_name")?;
        }
        if let Some(ref p) = self.devices.panel_backlight_name {
            validate_sysfs_name(p, "devices.panel_backlight_name")?;
        }

        let s = &self.sampling;
        if s.als_smoothing_num == 0
            || s.als_smoothing_den == 0
            || s.als_smoothing_num > s.als_smoothing_den
            || s.als_smoothing_den > 64
        {
            return Err(
                "invalid sampling ALS smoothing ratio (require 1 <= num <= den <= 64)".into(),
            );
        }
        if s.lux_hysteresis_pct > 100 || s.lux_hysteresis_min_mlux > 100_000_000 {
            return Err("sampling lux hysteresis out of bounds".into());
        }
        if s.min_change_interval_ms > 60_000 {
            return Err("sampling.min_change_interval_ms exceeds 60000".into());
        }

        if let Some(ref k) = self.keyboard {
            if self.devices.kbd_led_name.is_none() {
                return Err("keyboard requires devices.kbd_led_name".into());
            }
            if k.bright_off_mlux == 0 || k.bright_on_mlux >= k.bright_off_mlux {
                return Err("keyboard requires 0 <= bright_on_mlux < bright_off_mlux".into());
            }
            if k.fade_in_ms > 10_000 || k.fade_out_ms > 10_000 || k.ramp_ms > 10_000 {
                return Err("keyboard fade/ramp durations exceed 10000 ms".into());
            }
            if k.min_visible_bps > 5_000 {
                return Err("keyboard.min_visible_bps exceeds 5000".into());
            }
            validate_curve(&k.curve, "keyboard.curve", false, 0, BPS_MAX)?;
        }

        if let Some(ref d) = self.display {
            if self.devices.panel_backlight_name.is_none() {
                return Err("display requires devices.panel_backlight_name".into());
            }
            if d.fade_ms > 10_000 {
                return Err("display.fade_ms exceeds 10000 ms".into());
            }
            if d.min_brightness_bps < 100
                || d.min_brightness_bps > d.max_brightness_bps
                || d.max_brightness_bps > BPS_MAX
            {
                return Err(
                    "display brightness bounds must satisfy 100 <= min <= max <= 10000 bps".into(),
                );
            }
            if d.lux_hysteresis_pct > 100 || d.lux_hysteresis_min_mlux > 100_000_000 {
                return Err("display lux hysteresis out of bounds".into());
            }
            if d.min_change_interval_ms > 60_000 {
                return Err("display.min_change_interval_ms exceeds 60000".into());
            }
            validate_curve(
                &d.curve,
                "display.curve",
                true,
                d.min_brightness_bps,
                d.max_brightness_bps,
            )?;
        }

        Ok(())
    }
}

fn validate_curve(
    points: &[CurvePoint],
    ctx: &str,
    require_non_decreasing: bool,
    min_bps: u16,
    max_bps: u16,
) -> Result<(), String> {
    if points.len() < 2 || points.len() > MAX_CURVE_POINTS {
        return Err(format!("{ctx} must have 2..={MAX_CURVE_POINTS} points"));
    }
    for (i, p) in points.iter().enumerate() {
        if p.brightness_bps < min_bps || p.brightness_bps > max_bps {
            return Err(format!(
                "{ctx}[{i}] brightness {} bps outside {}..={}",
                p.brightness_bps, min_bps, max_bps
            ));
        }
        if i > 0 {
            let prev = points[i - 1];
            if p.lux_mlux <= prev.lux_mlux {
                return Err(format!("{ctx} lux_mlux values must be strictly ascending"));
            }
            if require_non_decreasing && p.brightness_bps < prev.brightness_bps {
                return Err(format!(
                    "{ctx} brightness_bps values must be monotonically non-decreasing"
                ));
            }
        }
    }
    Ok(())
}

/// Read a regular file with symlink rejection (`symlink_metadata` + `O_NOFOLLOW`) and byte cap.
pub fn read_regular_file_bounded(path: &Path, max_bytes: usize) -> Result<Vec<u8>, String> {
    let lmeta =
        fs::symlink_metadata(path).map_err(|e| format!("stat {}: {e}", path.display()))?;
    if lmeta.file_type().is_symlink()
        || !lmeta.file_type().is_file()
        || lmeta.len() > max_bytes as u64
    {
        return Err(format!(
            "refusing symlink, non-regular, or oversized file {}",
            path.display()
        ));
    }
    let nofollow = rustix::fs::OFlags::NOFOLLOW.bits() as i32;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(nofollow)
        .open(path)
        .map_err(|e| format!("open {}: {e}", path.display()))?;
    let fmeta = file
        .metadata()
        .map_err(|e| format!("fstat {}: {e}", path.display()))?;
    if !fmeta.file_type().is_file() || fmeta.len() > max_bytes as u64 {
        return Err(format!(
            "refusing non-regular or oversized file {}",
            path.display()
        ));
    }
    let mut buf = Vec::with_capacity((fmeta.len() as usize).min(max_bytes));
    file.take(max_bytes as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("read {}: {e}", path.display()))?;
    if buf.len() > max_bytes {
        return Err(format!("{} exceeds {max_bytes} bytes", path.display()));
    }
    Ok(buf)
}

fn push_dir_no_symlink(dirs: &mut Vec<PathBuf>, p: PathBuf) -> Result<(), String> {
    match fs::symlink_metadata(&p) {
        Ok(m) if m.file_type().is_symlink() => Err(format!("refusing symlink dir {}", p.display())),
        Ok(m) if m.file_type().is_dir() => {
            dirs.push(p);
            Ok(())
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("stat {}: {e}", p.display())),
    }
}

/// Default search directories: `/usr/share/rouge/variants/*/power` and
/// `/usr/share/rouge/power/profiles`.
pub fn default_profile_dirs() -> Result<Vec<PathBuf>, String> {
    collect_default_profile_dirs(
        Path::new(DEFAULT_VARIANTS_ROOT),
        Path::new(DEFAULT_PROFILES_DIR),
    )
}

pub fn collect_default_profile_dirs(
    variants_root: &Path,
    fallback_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    let mut dirs = Vec::new();
    match fs::read_dir(variants_root) {
        Ok(entries) => {
            let mut vnames = Vec::new();
            for e in entries {
                let e = e.map_err(|err| format!("read {}: {err}", variants_root.display()))?;
                let p = e.path();
                if fs::symlink_metadata(&p)
                    .map_err(|err| format!("stat {}: {err}", p.display()))?
                    .file_type()
                    .is_dir()
                    && let Some(n) = e.file_name().to_str()
                {
                    vnames.push((n.to_string(), p.join("power")));
                }
            }
            vnames.sort_by(|a, b| a.0.cmp(&b.0));
            for (_, c) in vnames {
                push_dir_no_symlink(&mut dirs, c)?;
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("list {}: {e}", variants_root.display())),
    }
    push_dir_no_symlink(&mut dirs, fallback_dir.to_path_buf())?;
    Ok(dirs)
}

/// Runtime profile loader: loads valid `*.json` profiles from `dirs`, logging
/// ONE line and skipping any single unreadable, symlinked, oversized, invalid,
/// or duplicate-id file so the service still starts cleanly.
pub fn load_profiles_from_dirs(
    dirs: &[PathBuf],
    require_exist: bool,
) -> Result<Vec<HardwareProfile>, String> {
    load_profiles_inner(dirs, require_exist, false)
}

/// Strict build/test profile loader: fails on ANY invalid, symlinked,
/// oversized, unreadable, or duplicate-id `.json` file.
pub fn load_profiles_strict(
    dirs: &[PathBuf],
    require_exist: bool,
) -> Result<Vec<HardwareProfile>, String> {
    load_profiles_inner(dirs, require_exist, true)
}

fn load_profiles_inner(
    dirs: &[PathBuf],
    require_exist: bool,
    strict: bool,
) -> Result<Vec<HardwareProfile>, String> {
    let (mut profiles, mut seen) = (Vec::new(), HashSet::new());
    for dir in dirs {
        let meta = match fs::symlink_metadata(dir) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound && !require_exist => continue,
            Err(e) if !strict => {
                eprintln!("rouge-power: skipping unreadable profile dir {}: {e}", dir.display());
                continue;
            }
            Err(e) => return Err(format!("dir {}: {e}", dir.display())),
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            let msg = format!("refusing non-directory or symlink {}", dir.display());
            if !strict {
                eprintln!("rouge-power: skipping profile dir ({msg})");
                continue;
            }
            return Err(msg);
        }
        let entries = match fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(e) if !strict => {
                eprintln!("rouge-power: skipping unreadable profile dir {}: {e}", dir.display());
                continue;
            }
            Err(e) => return Err(format!("list {}: {e}", dir.display())),
        };
        let mut paths = Vec::new();
        for e in entries {
            let entry = match e {
                Ok(entry) => entry,
                Err(e) if !strict => {
                    eprintln!("rouge-power: skipping unreadable entry in {}: {e}", dir.display());
                    continue;
                }
                Err(e) => return Err(format!("read {}: {e}", dir.display())),
            };
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("json") {
                paths.push(p);
            }
        }
        paths.sort();
        for p in paths {
            let loaded = match HardwareProfile::from_json_file(&p) {
                Ok(prof) => prof,
                Err(e) if !strict => {
                    eprintln!("rouge-power: skipping bad profile {}: {e}", p.display());
                    continue;
                }
                Err(e) => return Err(e),
            };
            if !seen.insert(loaded.id.clone()) {
                let msg = format!("duplicate profile id '{}' in {}", loaded.id, p.display());
                if !strict {
                    eprintln!("rouge-power: skipping {msg}");
                    continue;
                }
                return Err(msg);
            }
            profiles.push(loaded);
        }
    }
    Ok(profiles)
}

/// Parse NUL-delimited Device Tree `compatible` bytes; rejects invalid UTF-8 or empty entries.
pub fn parse_dt_compatible_bytes(bytes: &[u8]) -> Result<Vec<String>, String> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    let body = bytes.strip_suffix(b"\0").unwrap_or(bytes);
    let mut out = Vec::new();
    for part in body.split(|&b| b == 0) {
        let s = std::str::from_utf8(part)
            .map_err(|_| "invalid UTF-8 in DT compatible".to_string())?;
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err("empty entry in DT compatible".to_string());
        }
        out.push(trimmed.to_string());
    }
    Ok(out)
}

fn read_sysfs_bounded(path: &Path, max_bytes: usize) -> Result<Option<Vec<u8>>, String> {
    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut buf = Vec::new();
    file.take(max_bytes as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if buf.len() > max_bytes {
        return Err(format!("{} exceeds {max_bytes} bytes", path.display()));
    }
    Ok(Some(buf))
}

/// Read machine identifiers from DT and DMI; returns empty `Vec` if neither exists.
pub fn read_machine_ids_from(dt_path: &Path, dmi_path: &Path) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    if let Some(b) = read_sysfs_bounded(dt_path, MAX_DT_BYTES)? {
        ids.extend(
            parse_dt_compatible_bytes(&b).map_err(|e| format!("{}: {e}", dt_path.display()))?,
        );
    }
    if let Some(b) = read_sysfs_bounded(dmi_path, MAX_DMI_BYTES)? {
        let t = std::str::from_utf8(&b)
            .map_err(|_| format!("{}: invalid UTF-8", dmi_path.display()))?;
        let s = t.trim();
        if !s.is_empty() && !ids.iter().any(|x| x == s) {
            ids.push(s.to_string());
        }
    }
    Ok(ids)
}

pub fn read_system_machine_ids() -> Result<Vec<String>, String> {
    read_machine_ids_from(
        Path::new(SYSFS_DT_COMPATIBLE),
        Path::new(SYSFS_DMI_PRODUCT_NAME),
    )
}

/// Fault-tolerant runtime profile resolver (B7): logs ONE line and returns
/// `None` (generic fallback) on any unreadable profile directory or ambiguous
/// multi-profile match, so the service NEVER fails to start.
pub fn resolve_profile_lenient(dirs: &[PathBuf], machine_ids: &[String]) -> Option<HardwareProfile> {
    let loaded = match load_profiles_from_dirs(dirs, false) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("rouge-power: {e}; falling back to generic profile");
            return None;
        }
    };
    match match_profile(&loaded, machine_ids) {
        Ok(matched) => matched.cloned(),
        Err(e) => {
            eprintln!("rouge-power: {e}; falling back to generic profile");
            None
        }
    }
}

/// Fault-tolerant runtime loader for default system profile directories (B7).
pub fn load_profile_for_machine() -> Option<HardwareProfile> {
    let dirs = match default_profile_dirs() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("rouge-power: profile directory discovery failed ({e}); falling back to generic profile");
            return None;
        }
    };
    let machine_ids = read_system_machine_ids().unwrap_or_default();
    resolve_profile_lenient(&dirs, &machine_ids)
}

/// Select the unique profile claiming this machine across all its identifiers.
pub fn match_profile<'a>(
    profiles: &'a [HardwareProfile],
    machine_ids: &[String],
) -> Result<Option<&'a HardwareProfile>, String> {
    let hits: Vec<&HardwareProfile> = profiles
        .iter()
        .filter(|p| {
            p.compatibles
                .iter()
                .any(|c| machine_ids.iter().any(|id| id == c))
        })
        .collect();
    match hits.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(*one)),
        many => {
            let names: Vec<&str> = many.iter().map(|p| p.id.as_str()).collect();
            Err(format!(
                "ambiguous profiles claiming this machine: {}",
                names.join(", ")
            ))
        }
    }
}
