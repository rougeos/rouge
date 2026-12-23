// SPDX-License-Identifier: MIT
//! Strict Stage C1a speaker protection profile schema, validation, and discovery.
//! No maker profiles are embedded. Gains and steps are exact integer `cdB` (0.01 dB).

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::json::{self, JsonValue};

pub const MAX_PROFILE_BYTES: usize = 64 * 1024;
pub const MAX_DT_BYTES: usize = 64 * 1024;
pub const MAX_DMI_BYTES: usize = 4 * 1024;
pub const MAX_ALSA_CTL_NAME_LEN: usize = 43;
pub const KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK: &str = "alsa_volume_lock";
pub const MIN_LEASE_MARGIN_MS: u64 = 50;

pub const DEFAULT_VARIANTS_ROOT: &str = "/usr/share/rouge/variants";
pub const DEFAULT_PROFILES_DIR: &str = "/usr/share/rouge-audio-dsp/profiles";
pub const SYSFS_DT_COMPATIBLE: &str = "/sys/firmware/devicetree/base/compatible";
pub const SYSFS_DMI_PRODUCT_NAME: &str = "/sys/class/dmi/id/product_name";

const TOP_FIELDS: &[&str] = &[
    "id", "compatibles", "model_name", "card_id_match", "kernel_guard",
    "safe_gain_db", "max_gain_db", "amp_step_db", "drivers",
];
const GUARD_FIELDS: &[&str] = &[
    "kind", "unlock_control", "activity_control", "unlock_magic",
    "ping_interval_ms", "lease_timeout_ms", "poll_timeout_ms",
];
const DRIVER_FIELDS: &[&str] = &["name", "mixer_volume_control"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelGuardConfig {
    pub kind: String,
    pub unlock_control: String,
    pub activity_control: Option<String>,
    pub unlock_magic: u32,
    pub ping_interval_ms: u64,
    pub lease_timeout_ms: u64,
    pub poll_timeout_ms: u64,
}

impl KernelGuardConfig {
    pub fn kind_str(&self) -> &str { &self.kind }

    pub fn validate(&self) -> Result<(), String> {
        if self.kind != KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK {
            return Err(format!("unsupported kernel_guard.kind '{}'", self.kind));
        }
        check_ctl_name(&self.unlock_control, "unlock_control")?;
        if let Some(ref act) = self.activity_control {
            check_ctl_name(act, "activity_control")?;
            if act == &self.unlock_control {
                return Err("activity_control must not equal unlock_control".into());
            }
        }
        if self.unlock_magic <= 1 {
            return Err(format!("unlock_magic must not be 0 or 1 (got {})", self.unlock_magic));
        }
        if !(20..=5000).contains(&self.ping_interval_ms) || !(10..=5000).contains(&self.poll_timeout_ms)
            || self.lease_timeout_ms > 5000
        {
            return Err("kernel_guard timings out of bounds".into());
        }
        let sum = self.ping_interval_ms.checked_add(self.poll_timeout_ms).ok_or("timing overflow")?;
        if sum >= self.lease_timeout_ms || self.lease_timeout_ms - self.ping_interval_ms < MIN_LEASE_MARGIN_MS {
            return Err(format!(
                "invalid lease timing: ping={} poll={} lease={}",
                self.ping_interval_ms, self.poll_timeout_ms, self.lease_timeout_ms
            ));
        }
        Ok(())
    }
}

fn check_ctl_name(name: &str, field: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > MAX_ALSA_CTL_NAME_LEN || name.contains('\0') {
        return Err(format!("{field} must be 1..={MAX_ALSA_CTL_NAME_LEN} bytes without NUL"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriverConfig {
    pub name: String,
    pub mixer_volume_control: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeakerProfile {
    pub id: String,
    pub compatibles: Vec<String>,
    pub model_name: String,
    pub card_id_match: String,
    pub kernel_guard: KernelGuardConfig,
    pub safe_gain_cdb: i32,
    pub max_gain_cdb: i32,
    pub amp_step_cdb: i32,
    pub drivers: Vec<DriverConfig>,
}

impl SpeakerProfile {
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        if src.len() > MAX_PROFILE_BYTES {
            return Err(format!("profile exceeds {MAX_PROFILE_BYTES} bytes"));
        }
        Self::from_json_value(&json::parse(src).map_err(|e| e.to_string())?)
    }

    pub fn from_json_file(path: &Path) -> Result<Self, String> {
        let bytes = read_regular_file_bounded(path, MAX_PROFILE_BYTES)?;
        let text = String::from_utf8(bytes).map_err(|_| format!("{} not UTF-8", path.display()))?;
        Self::from_json_str(&text).map_err(|e| format!("invalid profile {}: {e}", path.display()))
    }

    fn from_json_value(v: &JsonValue) -> Result<Self, String> {
        v.require_known_fields(TOP_FIELDS, "profile")?;
        let compatibles = v.get_array("compatibles")?.iter()
            .map(|c| c.as_str().map(str::to_string))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("compatibles: {e}"))?;
        let kg = v.get("kernel_guard")?;
        kg.require_known_fields(GUARD_FIELDS, "kernel_guard")?;
        let drivers = v.get_array("drivers")?.iter().enumerate().map(|(i, d)| {
            d.require_known_fields(DRIVER_FIELDS, &format!("drivers[{i}]"))?;
            Ok(DriverConfig {
                name: d.get_str("name")?.to_string(),
                mixer_volume_control: d.get_str("mixer_volume_control")?.to_string(),
            })
        }).collect::<Result<Vec<_>, String>>()?;

        let profile = Self {
            id: v.get_str("id")?.to_string(),
            compatibles,
            model_name: v.get_str("model_name")?.to_string(),
            card_id_match: v.get_str("card_id_match")?.to_string(),
            kernel_guard: KernelGuardConfig {
                kind: kg.get_str("kind")?.to_string(),
                unlock_control: kg.get_str("unlock_control")?.to_string(),
                activity_control: kg.get_optional_str("activity_control")?,
                unlock_magic: kg.get_u32("unlock_magic")?,
                ping_interval_ms: kg.get_u64("ping_interval_ms")?,
                lease_timeout_ms: kg.get_u64("lease_timeout_ms")?,
                poll_timeout_ms: kg.get_u64("poll_timeout_ms")?,
            },
            safe_gain_cdb: v.get_cdb("safe_gain_db")?,
            max_gain_cdb: v.get_cdb("max_gain_db")?,
            amp_step_cdb: v.get_cdb("amp_step_db")?,
            drivers,
        };
        profile.validate()?;
        Ok(profile)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || !self.id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')) {
            return Err(format!("invalid profile id '{}'", self.id));
        }
        if self.model_name.is_empty() || self.compatibles.is_empty() || self.compatibles.iter().any(|c| c.is_empty())
            || self.card_id_match.is_empty() || self.card_id_match.contains('\0')
        {
            return Err("invalid model_name, compatibles, or card_id_match".into());
        }
        self.kernel_guard.validate()?;
        if !(-6000..=-600).contains(&self.safe_gain_cdb) {
            return Err(format!("safe_gain_db {} cdB outside -6000..=-600", self.safe_gain_cdb));
        }
        if self.safe_gain_cdb > self.max_gain_cdb || self.max_gain_cdb > 0 {
            return Err(format!("invalid ceiling safe={} max={}", self.safe_gain_cdb, self.max_gain_cdb));
        }
        if !(1..=600).contains(&self.amp_step_cdb) {
            return Err(format!("amp_step_db {} cdB outside 1..=600", self.amp_step_cdb));
        }
        if self.drivers.is_empty() {
            return Err("profile must define at least one driver".into());
        }
        let (mut names, mut ctls) = (HashSet::new(), HashSet::new());
        for d in &self.drivers {
            if d.name.is_empty() || !names.insert(d.name.as_str()) {
                return Err(format!("empty or duplicate driver '{}'", d.name));
            }
            check_ctl_name(&d.mixer_volume_control, "mixer_volume_control")?;
            if !ctls.insert(d.mixer_volume_control.as_str()) {
                return Err(format!("duplicate mixer_volume_control '{}'", d.mixer_volume_control));
            }
            if d.mixer_volume_control == self.kernel_guard.unlock_control
                || self.kernel_guard.activity_control.as_deref() == Some(d.mixer_volume_control.as_str())
            {
                return Err(format!("control '{}' overlaps kernel_guard", d.mixer_volume_control));
            }
        }
        Ok(())
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const O_NOFOLLOW_FLAG: i32 = 0o400_000;
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const O_NOFOLLOW_FLAG: i32 = 0o100_000;
#[cfg(target_os = "macos")]
const O_NOFOLLOW_FLAG: i32 = 0x0100;

/// Read a regular file with symlink rejection (`symlink_metadata` + `O_NOFOLLOW`) and byte cap.
pub fn read_regular_file_bounded(path: &Path, max_bytes: usize) -> Result<Vec<u8>, String> {
    let lmeta = fs::symlink_metadata(path).map_err(|e| format!("stat {}: {e}", path.display()))?;
    if lmeta.file_type().is_symlink() || !lmeta.file_type().is_file() || lmeta.len() > max_bytes as u64 {
        return Err(format!("refusing symlink, non-regular, or oversized file {}", path.display()));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(any(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")), target_os = "macos"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(O_NOFOLLOW_FLAG);
    }
    let file = opts.open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let fmeta = file.metadata().map_err(|e| format!("fstat {}: {e}", path.display()))?;
    if !fmeta.file_type().is_file() || fmeta.len() > max_bytes as u64 {
        return Err(format!("refusing non-regular or oversized file {}", path.display()));
    }
    let mut buf = Vec::with_capacity((fmeta.len() as usize).min(max_bytes));
    file.take(max_bytes as u64 + 1).read_to_end(&mut buf).map_err(|e| format!("read {}: {e}", path.display()))?;
    if buf.len() > max_bytes {
        return Err(format!("{} exceeds {max_bytes} bytes", path.display()));
    }
    Ok(buf)
}

fn push_dir_no_symlink(dirs: &mut Vec<PathBuf>, p: PathBuf) -> Result<(), String> {
    match fs::symlink_metadata(&p) {
        Ok(m) if m.file_type().is_symlink() => Err(format!("refusing symlink dir {}", p.display())),
        Ok(m) if m.file_type().is_dir() => { dirs.push(p); Ok(()) }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("stat {}: {e}", p.display())),
    }
}

pub fn default_profile_dirs() -> Result<Vec<PathBuf>, String> {
    collect_default_profile_dirs(Path::new(DEFAULT_VARIANTS_ROOT), Path::new(DEFAULT_PROFILES_DIR))
}

pub fn collect_default_profile_dirs(variants_root: &Path, fallback_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut dirs = Vec::new();
    match fs::read_dir(variants_root) {
        Ok(entries) => {
            let mut vnames = Vec::new();
            for e in entries {
                let e = e.map_err(|err| format!("read {}: {err}", variants_root.display()))?;
                let p = e.path();
                if fs::symlink_metadata(&p).map_err(|err| format!("stat {}: {err}", p.display()))?.file_type().is_dir() {
                    if let Some(n) = e.file_name().to_str() {
                        vnames.push((n.to_string(), p.join("audio-dsp")));
                    }
                }
            }
            vnames.sort_by(|a, b| a.0.cmp(&b.0));
            for (_, c) in vnames { push_dir_no_symlink(&mut dirs, c)?; }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("list {}: {e}", variants_root.display())),
    }
    push_dir_no_symlink(&mut dirs, fallback_dir.to_path_buf())?;
    Ok(dirs)
}

pub fn load_profiles_from_dirs(dirs: &[PathBuf], require_exist: bool) -> Result<Vec<SpeakerProfile>, String> {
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
            if p.extension().and_then(|s| s.to_str()) == Some("json") { paths.push(p); }
        }
        paths.sort();
        for p in paths {
            let loaded = SpeakerProfile::from_json_file(&p)?;
            if !seen.insert(loaded.id.clone()) {
                return Err(format!("duplicate profile id '{}' in {}", loaded.id, p.display()));
            }
            profiles.push(loaded);
        }
    }
    Ok(profiles)
}

pub fn load_profiles(override_dir: Option<&Path>) -> Result<Vec<SpeakerProfile>, String> {
    match override_dir {
        Some(dir) => load_profiles_from_dirs(&[dir.to_path_buf()], true),
        None => load_profiles_from_dirs(&default_profile_dirs()?, false),
    }
}

/// Parse NUL-delimited Device Tree `compatible` bytes; rejects invalid UTF-8 or empty entries (F6).
pub fn parse_dt_compatible_bytes(bytes: &[u8]) -> Result<Vec<String>, String> {
    if bytes.is_empty() { return Ok(Vec::new()); }
    let body = bytes.strip_suffix(b"\0").unwrap_or(bytes);
    let mut out = Vec::new();
    for part in body.split(|&b| b == 0) {
        let s = std::str::from_utf8(part).map_err(|_| "invalid UTF-8 in DT compatible".to_string())?;
        let trimmed = s.trim();
        if trimmed.is_empty() { return Err("empty entry in DT compatible".to_string()); }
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
    file.take(max_bytes as u64 + 1).read_to_end(&mut buf).map_err(|e| format!("{}: {e}", path.display()))?;
    if buf.len() > max_bytes {
        return Err(format!("{} exceeds {max_bytes} bytes", path.display()));
    }
    Ok(Some(buf))
}

/// Read machine identifiers from DT and DMI; fails non-zero on any read error other than
/// `NotFound`, oversized/malformed content, or if neither source yields an ID (I7, F6).
pub fn read_machine_ids_from(dt_path: &Path, dmi_path: &Path) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    if let Some(b) = read_sysfs_bounded(dt_path, MAX_DT_BYTES)? {
        ids.extend(parse_dt_compatible_bytes(&b).map_err(|e| format!("{}: {e}", dt_path.display()))?);
    }
    if let Some(b) = read_sysfs_bounded(dmi_path, MAX_DMI_BYTES)? {
        let t = std::str::from_utf8(&b)
            .map_err(|_| format!("{}: invalid UTF-8", dmi_path.display()))?;
        let s = t.trim();
        if !s.is_empty() && !ids.iter().any(|x| x == s) {
            ids.push(s.to_string());
        }
    }
    if ids.is_empty() {
        Err(format!("could not read machine identity from {} or {}", dt_path.display(), dmi_path.display()))
    } else {
        Ok(ids)
    }
}

pub fn read_system_machine_ids() -> Result<Vec<String>, String> {
    read_machine_ids_from(Path::new(SYSFS_DT_COMPATIBLE), Path::new(SYSFS_DMI_PRODUCT_NAME))
}

/// Select the unique profile claiming this machine across ALL its identifiers (I8, F5).
pub fn match_profile<'a>(
    profiles: &'a [SpeakerProfile],
    machine_ids: &[String],
) -> Result<Option<&'a SpeakerProfile>, String> {
    let hits: Vec<&SpeakerProfile> = profiles
        .iter()
        .filter(|p| p.compatibles.iter().any(|c| machine_ids.iter().any(|id| id == c)))
        .collect();
    match hits.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(*one)),
        many => {
            let names: Vec<&str> = many.iter().map(|p| p.id.as_str()).collect();
            Err(format!("ambiguous profiles claiming this machine: {}", names.join(", ")))
        }
    }
}
