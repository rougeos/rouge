// SPDX-License-Identifier: MIT
//! Strict declarative hardware profile schema, validation, machine discovery,
//! and generic linear fallback.
//!
//! Hardware profiles live under `/usr/share/rouge/variants/*/power` and
//! `/usr/share/rouge/power/profiles`. Per-user preferences stay strictly
//! outside hardware profiles.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use crate::toml::{self, TomlTable};

pub const MAX_PROFILE_BYTES: usize = 64 * 1024;
pub const MAX_DT_BYTES: usize = 64 * 1024;
pub const MAX_DMI_BYTES: usize = 4 * 1024;
pub const MAX_SYSFS_NAME_LEN: usize = 64;
pub const MAX_CURVE_POINTS: usize = 32;
pub const BPS_MAX: u16 = 10_000;
pub const MLUX_PER_LUX: u64 = 1_000;

pub const DEFAULT_VARIANTS_ROOT: &str = "/usr/share/rouge/variants";
pub const DEFAULT_PROFILES_DIR: &str = "/usr/share/rouge/power/profiles";
pub const SYSFS_DT_COMPATIBLE: &str = "/sys/firmware/devicetree/base/compatible";
pub const SYSFS_DMI_PRODUCT_NAME: &str = "/sys/class/dmi/id/product_name";

const TOP_FIELDS: &[&str] = &[
    "id",
    "model_name",
    "compatibles",
    "devices",
    "sampling",
    "keyboard",
    "display",
];
const DEVICE_FIELDS: &[&str] = &["kbd_led_name", "panel_backlight_name", "als_iio_name"];
const SAMPLING_FIELDS: &[&str] = &[
    "poll_interval_ms",
    "als_smoothing_num",
    "als_smoothing_den",
    "lux_hysteresis_pct",
    "lux_hysteresis_min_lux",
    "min_change_interval_ms",
];
const KEYBOARD_FIELDS: &[&str] = &[
    "bright_off_lux",
    "bright_on_lux",
    "default_idle_timeout_sec",
    "fade_in_ms",
    "fade_out_ms",
    "ramp_ms",
    "min_visible_pct",
    "curve",
];
const DISPLAY_FIELDS: &[&str] = &[
    "enabled_by_default",
    "fade_ms",
    "min_brightness_pct",
    "max_brightness_pct",
    "lux_hysteresis_pct",
    "lux_hysteresis_min_lux",
    "min_change_interval_ms",
    "curve",
];
const CURVE_POINT_FIELDS: &[&str] = &["lux", "brightness_pct"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurvePoint {
    /// Ambient illuminance in millilux (`1 lux = 1000 mlux`).
    pub lux_mlux: u64,
    /// Target brightness in basis points (`0..=10_000`, where `10_000 == 100.00%`).
    pub brightness_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeviceNames {
    /// LED name for `org.freedesktop.login1.Session.SetBrightness("leds", name, raw)`.
    pub kbd_led_name: Option<String>,
    /// Backlight name for `org.freedesktop.login1.Session.SetBrightness("backlight", name, raw)`.
    pub panel_backlight_name: Option<String>,
    /// Expected IIO ambient-light sensor name backing `iio-sensor-proxy`.
    pub als_iio_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SamplingConfig {
    pub poll_interval_ms: u64,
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
    pub default_idle_timeout_sec: u32,
    pub fade_in_ms: u64,
    pub fade_out_ms: u64,
    pub ramp_ms: u64,
    pub min_visible_bps: u16,
    pub curve: Vec<CurvePoint>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayCurveConfig {
    pub enabled_by_default: bool,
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

fn parse_curve_points(tbl: &TomlTable, ctx: &str) -> Result<Vec<CurvePoint>, String> {
    let rows = tbl.get_table_array("curve")?;
    let mut points = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        row.require_known_fields(CURVE_POINT_FIELDS, &format!("{ctx}.curve[{i}]"))?;
        points.push(CurvePoint {
            lux_mlux: row.get_fixed_u64("lux", 3)?,
            brightness_bps: row.get_fixed_u16("brightness_pct", 2, BPS_MAX)?,
        });
    }
    Ok(points)
}

impl HardwareProfile {
    pub fn from_toml_str(src: &str) -> Result<Self, String> {
        if src.len() > MAX_PROFILE_BYTES {
            return Err(format!("profile exceeds {MAX_PROFILE_BYTES} bytes"));
        }
        let root = toml::parse(src).map_err(|e| e.to_string())?;
        Self::from_toml_table(&root)
    }

    pub fn from_toml_file(path: &Path) -> Result<Self, String> {
        let bytes = read_regular_file_bounded(path, MAX_PROFILE_BYTES)?;
        let text =
            String::from_utf8(bytes).map_err(|_| format!("{} not UTF-8", path.display()))?;
        Self::from_toml_str(&text)
            .map_err(|e| format!("invalid profile {}: {e}", path.display()))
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
            default_idle_timeout_sec: 30,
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
            enabled_by_default: false,
            fade_ms: 800,
            min_brightness_bps: 600,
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
                als_iio_name: None,
            },
            sampling: SamplingConfig {
                poll_interval_ms: 250,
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

    fn from_toml_table(root: &TomlTable) -> Result<Self, String> {
        root.require_known_fields(TOP_FIELDS, "profile")?;

        let dev_tbl = root.get_table("devices")?;
        dev_tbl.require_known_fields(DEVICE_FIELDS, "devices")?;
        let devices = DeviceNames {
            kbd_led_name: dev_tbl.get_optional_str("kbd_led_name")?,
            panel_backlight_name: dev_tbl.get_optional_str("panel_backlight_name")?,
            als_iio_name: dev_tbl.get_optional_str("als_iio_name")?,
        };

        let samp_tbl = root.get_table("sampling")?;
        samp_tbl.require_known_fields(SAMPLING_FIELDS, "sampling")?;
        let sampling = SamplingConfig {
            poll_interval_ms: samp_tbl.get_u64("poll_interval_ms")?,
            als_smoothing_num: samp_tbl.get_u32("als_smoothing_num")?,
            als_smoothing_den: samp_tbl.get_u32("als_smoothing_den")?,
            lux_hysteresis_pct: samp_tbl.get_u16("lux_hysteresis_pct")?,
            lux_hysteresis_min_mlux: samp_tbl.get_fixed_u64("lux_hysteresis_min_lux", 3)?,
            min_change_interval_ms: samp_tbl.get_u64("min_change_interval_ms")?,
        };

        let keyboard = match root.get_optional_table("keyboard")? {
            Some(kt) => {
                kt.require_known_fields(KEYBOARD_FIELDS, "keyboard")?;
                Some(KeyboardCurveConfig {
                    bright_off_mlux: kt.get_fixed_u64("bright_off_lux", 3)?,
                    bright_on_mlux: kt.get_fixed_u64("bright_on_lux", 3)?,
                    default_idle_timeout_sec: kt.get_u32("default_idle_timeout_sec")?,
                    fade_in_ms: kt.get_u64("fade_in_ms")?,
                    fade_out_ms: kt.get_u64("fade_out_ms")?,
                    ramp_ms: kt.get_u64("ramp_ms")?,
                    min_visible_bps: kt.get_fixed_u16("min_visible_pct", 2, BPS_MAX)?,
                    curve: parse_curve_points(kt, "keyboard")?,
                })
            }
            None => None,
        };

        let display = match root.get_optional_table("display")? {
            Some(dt) => {
                dt.require_known_fields(DISPLAY_FIELDS, "display")?;
                Some(DisplayCurveConfig {
                    enabled_by_default: dt.get_bool("enabled_by_default")?,
                    fade_ms: dt.get_u64("fade_ms")?,
                    min_brightness_bps: dt.get_fixed_u16("min_brightness_pct", 2, BPS_MAX)?,
                    max_brightness_bps: dt.get_fixed_u16("max_brightness_pct", 2, BPS_MAX)?,
                    lux_hysteresis_pct: dt.get_u16("lux_hysteresis_pct")?,
                    lux_hysteresis_min_mlux: dt.get_fixed_u64("lux_hysteresis_min_lux", 3)?,
                    min_change_interval_ms: dt.get_u64("min_change_interval_ms")?,
                    curve: parse_curve_points(dt, "display")?,
                })
            }
            None => None,
        };

        let profile = Self {
            id: root.get_str("id")?.to_string(),
            model_name: root.get_str("model_name")?.to_string(),
            compatibles: root.get_string_array("compatibles")?,
            devices,
            sampling,
            keyboard,
            display,
        };
        profile.validate()?;
        Ok(profile)
    }

    /// Strict validation for loaded TOML hardware profiles (requires at least
    /// one configured channel).
    pub fn validate(&self) -> Result<(), String> {
        self.validate_common()?;
        if self.devices.kbd_led_name.is_none() && self.devices.panel_backlight_name.is_none() {
            return Err("profile must define kbd_led_name and/or panel_backlight_name".into());
        }
        if self.keyboard.is_none() && self.display.is_none() {
            return Err("profile must define [keyboard] and/or [display]".into());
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
        if let Some(ref a) = self.devices.als_iio_name {
            validate_sysfs_name(a, "devices.als_iio_name")?;
        }

        let s = &self.sampling;
        if !(50..=5_000).contains(&s.poll_interval_ms) {
            return Err(format!(
                "sampling.poll_interval_ms {} outside 50..=5000",
                s.poll_interval_ms
            ));
        }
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
                return Err("[keyboard] requires devices.kbd_led_name".into());
            }
            if k.bright_off_mlux == 0 || k.bright_on_mlux >= k.bright_off_mlux {
                return Err("keyboard requires 0 <= bright_on_lux < bright_off_lux".into());
            }
            if k.default_idle_timeout_sec > 3_600 {
                return Err("keyboard.default_idle_timeout_sec exceeds 3600".into());
            }
            if k.fade_in_ms > 10_000 || k.fade_out_ms > 10_000 || k.ramp_ms > 10_000 {
                return Err("keyboard fade/ramp durations exceed 10000 ms".into());
            }
            if k.min_visible_bps > 5_000 {
                return Err("keyboard.min_visible_pct exceeds 50%".into());
            }
            validate_curve(&k.curve, "keyboard.curve", false, 0, BPS_MAX)?;
        }

        if let Some(ref d) = self.display {
            if self.devices.panel_backlight_name.is_none() {
                return Err("[display] requires devices.panel_backlight_name".into());
            }
            if d.fade_ms > 10_000 {
                return Err("display.fade_ms exceeds 10000 ms".into());
            }
            if d.min_brightness_bps < 100
                || d.min_brightness_bps > d.max_brightness_bps
                || d.max_brightness_bps > BPS_MAX
            {
                return Err(
                    "display brightness bounds must satisfy 1.0% <= min <= max <= 100.0%".into(),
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
                return Err(format!("{ctx} lux values must be strictly ascending"));
            }
            if require_non_decreasing && p.brightness_bps < prev.brightness_bps {
                return Err(format!(
                    "{ctx} brightness values must be monotonically non-decreasing"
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

pub fn load_profiles_from_dirs(
    dirs: &[PathBuf],
    require_exist: bool,
) -> Result<Vec<HardwareProfile>, String> {
    let (mut profiles, mut seen) = (Vec::new(), HashSet::new());
    for dir in dirs {
        let meta = match fs::symlink_metadata(dir) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound && !require_exist => continue,
            Err(e) => return Err(format!("dir {}: {e}", dir.display())),
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(format!("refusing non-directory or symlink {}", dir.display()));
        }
        let mut paths = Vec::new();
        for e in fs::read_dir(dir).map_err(|e| format!("list {}: {e}", dir.display()))? {
            let p = e.map_err(|e| format!("read {}: {e}", dir.display()))?.path();
            if p.extension().and_then(|s| s.to_str()) == Some("toml") {
                paths.push(p);
            }
        }
        paths.sort();
        for p in paths {
            let loaded = HardwareProfile::from_toml_file(&p)?;
            if !seen.insert(loaded.id.clone()) {
                return Err(format!(
                    "duplicate profile id '{}' in {}",
                    loaded.id,
                    p.display()
                ));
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
