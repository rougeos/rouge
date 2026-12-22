// SPDX-License-Identifier: MIT
//! Strict speaker protection profile schema, validation, and discovery.
//!
//! No maker profiles are embedded in this binary. Profiles are loaded from
//! read-only system directories (variant drop-ins under
//! `/usr/share/rouge/variants/*/audio-dsp` and `/usr/share/rouge-audio-dsp/profiles`)
//! or an explicit `--profiles-dir` override.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::json::{self, JsonValue};

/// Maximum allowed profile JSON size (64 KiB).
pub const MAX_PROFILE_BYTES: usize = 64 * 1024;
/// Maximum allowed Device Tree `compatible` file size (64 KiB).
pub const MAX_DT_BYTES: usize = 64 * 1024;
/// Maximum allowed DMI `product_name` file size (4 KiB).
pub const MAX_DMI_BYTES: usize = 4 * 1024;
/// Maximum length of an ALSA control element name (`snd_ctl_elem_id.name[44]`, NUL-terminated).
pub const MAX_ALSA_CTL_NAME_LEN: usize = 43;
/// The only supported kernel guard kind.
pub const KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK: &str = "alsa_volume_lock";

pub const DEFAULT_VARIANTS_ROOT: &str = "/usr/share/rouge/variants";
pub const DEFAULT_PROFILES_DIR: &str = "/usr/share/rouge-audio-dsp/profiles";
pub const SYSFS_DT_COMPATIBLE: &str = "/sys/firmware/devicetree/base/compatible";
pub const SYSFS_DMI_PRODUCT_NAME: &str = "/sys/class/dmi/id/product_name";

const TOP_LEVEL_FIELDS: &[&str] = &[
    "id",
    "compatibles",
    "model_name",
    "sample_rate",
    "sense_channels",
    "sense_pcm_device",
    "card_id_match",
    "kernel_guard",
    "safe_gain_db",
    "max_gain_db",
    "amp_step_db",
    "amp_hwmon_name",
    "drivers",
];

const KERNEL_GUARD_FIELDS: &[&str] = &[
    "kind",
    "unlock_control",
    "activity_control",
    "unlock_magic",
    "ping_interval_ms",
    "lease_timeout_ms",
    "poll_timeout_ms",
];

const DRIVER_FIELDS: &[&str] = &[
    "name",
    "mixer_volume_control",
    "sense_v_slot",
    "sense_i_slot",
    "thermal",
    "excursion",
];

const THERMAL_FIELDS: &[&str] = &[
    "v_scale",
    "i_scale",
    "r_dc_25c",
    "tempco_alpha",
    "r_th_coil_to_mag",
    "c_th_coil",
    "r_th_mag_to_amb",
    "c_th_mag",
    "warn_coil_temp_c",
    "max_coil_temp_c",
    "emergency_coil_temp_c",
    "ambient_temp_c",
];

const EXCURSION_FIELDS: &[&str] = &[
    "f0_hz",
    "q_ts",
    "bl_over_kms_mm_per_v",
    "x_warn_mm",
    "x_max_mm",
];

/// Declarative kernel-driver guard configuration carried by every speaker profile.
///
/// Every profile MUST declare a supported kernel guard (`kind = "alsa_volume_lock"`).
/// Profiles for hardware whose kernel does not hold a safe default state are refused
/// at load time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelGuardConfig {
    /// Guard mechanism identifier; MUST be `"alsa_volume_lock"`.
    pub kind: String,
    /// ALSA control element name used to renew the hardware volume watchdog lease.
    pub unlock_control: String,
    /// Optional ALSA control element reporting active playback sample rate (`> 0`) or idle (`0`).
    pub activity_control: Option<String>,
    /// Non-trivial 32-bit keepalive word written to `unlock_control` (must not be `0` or `1`).
    pub unlock_magic: u32,
    /// Maximum interval between watchdog keepalive pings while capture is active (ms).
    pub ping_interval_ms: u64,
    /// Kernel watchdog lease expiration timeout (ms).
    pub lease_timeout_ms: u64,
    /// Sense PCM poll timeout (ms); must satisfy `ping_interval_ms <= poll_timeout_ms < lease_timeout_ms`.
    pub poll_timeout_ms: u64,
}

impl KernelGuardConfig {
    pub fn kind_str(&self) -> &str {
        &self.kind
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.kind != KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK {
            return Err(format!(
                "kernel_guard.kind '{}' is not supported (only '{}' is accepted; \
                 hardware without a kernel safe-state guard is refused)",
                self.kind, KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK
            ));
        }
        validate_alsa_ctl_name(&self.unlock_control, "kernel_guard.unlock_control")?;
        if let Some(ref act) = self.activity_control {
            validate_alsa_ctl_name(act, "kernel_guard.activity_control")?;
        }
        if self.unlock_magic == 0 || self.unlock_magic == 1 {
            return Err(format!(
                "kernel_guard.unlock_magic must not be 0 or 1, got {}",
                self.unlock_magic
            ));
        }
        if !(10..=5000).contains(&self.ping_interval_ms) {
            return Err(format!(
                "kernel_guard.ping_interval_ms must be within 10..=5000, got {}",
                self.ping_interval_ms
            ));
        }
        if !(self.ping_interval_ms < self.lease_timeout_ms && self.lease_timeout_ms <= 5000) {
            return Err(format!(
                "kernel_guard.lease_timeout_ms ({}) must satisfy ping_interval_ms ({}) < lease_timeout_ms <= 5000",
                self.lease_timeout_ms, self.ping_interval_ms
            ));
        }
        if !(self.ping_interval_ms <= self.poll_timeout_ms
            && self.poll_timeout_ms < self.lease_timeout_ms)
        {
            return Err(format!(
                "kernel_guard.poll_timeout_ms ({}) must satisfy ping_interval_ms ({}) <= poll_timeout_ms < lease_timeout_ms ({})",
                self.poll_timeout_ms, self.ping_interval_ms, self.lease_timeout_ms
            ));
        }
        Ok(())
    }
}

fn validate_alsa_ctl_name(name: &str, field: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > MAX_ALSA_CTL_NAME_LEN || name.contains('\0') {
        return Err(format!(
            "{field} must be non-empty, <= {MAX_ALSA_CTL_NAME_LEN} bytes, and contain no NUL (got '{name}')"
        ));
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct ThermalCalibration {
    /// Full-scale voltage sense calibration (Volts at normalized +/-1.0).
    pub v_scale: f64,
    /// Full-scale current sense calibration (Amps at normalized +/-1.0).
    pub i_scale: f64,
    /// Voice-coil DC resistance at 25 deg C (Ohms).
    pub r_dc_25c: f64,
    /// Copper temperature coefficient of resistance (typically 0.00393 / K).
    pub tempco_alpha: f64,
    /// Thermal resistance from voice coil to magnet structure (K/W).
    pub r_th_coil_to_mag: f64,
    /// Voice-coil thermal capacitance (J/K).
    pub c_th_coil: f64,
    /// Thermal resistance from magnet structure to ambient (K/W).
    pub r_th_mag_to_amb: f64,
    /// Magnet/basket thermal capacitance (J/K).
    pub c_th_mag: f64,
    /// Temperature at which smooth thermal attenuation begins (deg C).
    pub warn_coil_temp_c: f64,
    /// Target maximum steady-state coil temperature (deg C).
    pub max_coil_temp_c: f64,
    /// Critical threshold triggering emergency clamp (deg C).
    pub emergency_coil_temp_c: f64,
    /// Initial nominal ambient temperature (deg C).
    pub ambient_temp_c: f64,
}

#[derive(Debug, Clone)]
pub struct ExcursionModel {
    /// Fundamental electromechanical resonance frequency f0 (Hz).
    pub f0_hz: f64,
    /// Total driver Q factor at resonance.
    pub q_ts: f64,
    /// DC cone displacement sensitivity Bl / (Re * Kms) in mm/V.
    pub bl_over_kms_mm_per_v: f64,
    /// Soft-knee excursion threshold (mm) where excursion attenuation starts.
    pub x_warn_mm: f64,
    /// Hard excursion ceiling (mm).
    pub x_max_mm: f64,
}

#[derive(Debug, Clone)]
pub struct DriverConfig {
    pub name: String,
    pub mixer_volume_control: String,
    pub sense_v_slot: usize,
    pub sense_i_slot: usize,
    pub thermal: ThermalCalibration,
    pub excursion: ExcursionModel,
}

#[derive(Debug, Clone)]
pub struct SpeakerProfile {
    pub id: String,
    pub compatibles: Vec<String>,
    pub model_name: String,
    /// Default/nominal sense sample rate (overridden at runtime if `activity_control` reports an active rate).
    pub sample_rate: u32,
    pub sense_channels: usize,
    pub sense_pcm_device: u32,
    pub card_id_match: String,
    pub kernel_guard: KernelGuardConfig,
    pub safe_gain_db: f64,
    /// Continuous-safe hardware gain ceiling (`safe_gain_db < max_gain_db <= 0.0`).
    pub max_gain_db: f64,
    pub amp_step_db: f64,
    pub amp_hwmon_name: Option<String>,
    pub drivers: Vec<DriverConfig>,
}

impl SpeakerProfile {
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        if src.len() > MAX_PROFILE_BYTES {
            return Err(format!(
                "profile exceeds maximum size of {MAX_PROFILE_BYTES} bytes"
            ));
        }
        let root = json::parse(src).map_err(|e| e.to_string())?;
        Self::from_json_value(&root)
    }

    pub fn from_json_file(path: &Path) -> Result<Self, String> {
        let bytes = read_regular_file_bounded(path, MAX_PROFILE_BYTES)?;
        let text = String::from_utf8(bytes)
            .map_err(|_| format!("profile {} is not valid UTF-8", path.display()))?;
        Self::from_json_str(&text).map_err(|e| format!("invalid profile {}: {e}", path.display()))
    }

    fn from_json_value(v: &JsonValue) -> Result<Self, String> {
        v.require_known_fields(TOP_LEVEL_FIELDS, "profile")?;

        let id = v.get_str("id")?.to_string();
        let compatibles = v
            .get_array("compatibles")?
            .iter()
            .map(|c| c.as_str().map(str::to_string))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("field 'compatibles': {e}"))?;
        let model_name = v.get_str("model_name")?.to_string();
        let sample_rate = v.get_u32("sample_rate")?;
        let sense_channels = v.get_usize("sense_channels")?;
        let sense_pcm_device = v.get_u32("sense_pcm_device")?;
        let card_id_match = v.get_str("card_id_match")?.to_string();

        let kg = v.get("kernel_guard")?;
        kg.require_known_fields(KERNEL_GUARD_FIELDS, "kernel_guard")?;
        let kernel_guard = KernelGuardConfig {
            kind: kg.get_str("kind")?.to_string(),
            unlock_control: kg.get_str("unlock_control")?.to_string(),
            activity_control: kg.get_optional_str("activity_control")?,
            unlock_magic: kg.get_u32("unlock_magic")?,
            ping_interval_ms: kg.get_u64("ping_interval_ms")?,
            lease_timeout_ms: kg.get_u64("lease_timeout_ms")?,
            poll_timeout_ms: kg.get_u64("poll_timeout_ms")?,
        };

        let safe_gain_db = v.get_f64("safe_gain_db")?;
        let max_gain_db = v.get_f64("max_gain_db")?;
        let amp_step_db = v.get_f64("amp_step_db")?;
        let amp_hwmon_name = v.get_optional_str("amp_hwmon_name")?;

        let drivers = v
            .get_array("drivers")?
            .iter()
            .enumerate()
            .map(|(idx, d)| {
                let d_ctx = format!("drivers[{idx}]");
                d.require_known_fields(DRIVER_FIELDS, &d_ctx)?;

                let th = d.get("thermal")?;
                th.require_known_fields(THERMAL_FIELDS, &format!("{d_ctx}.thermal"))?;
                let thermal = ThermalCalibration {
                    v_scale: th.get_f64("v_scale")?,
                    i_scale: th.get_f64("i_scale")?,
                    r_dc_25c: th.get_f64("r_dc_25c")?,
                    tempco_alpha: th.get_f64("tempco_alpha")?,
                    r_th_coil_to_mag: th.get_f64("r_th_coil_to_mag")?,
                    c_th_coil: th.get_f64("c_th_coil")?,
                    r_th_mag_to_amb: th.get_f64("r_th_mag_to_amb")?,
                    c_th_mag: th.get_f64("c_th_mag")?,
                    warn_coil_temp_c: th.get_f64("warn_coil_temp_c")?,
                    max_coil_temp_c: th.get_f64("max_coil_temp_c")?,
                    emergency_coil_temp_c: th.get_f64("emergency_coil_temp_c")?,
                    ambient_temp_c: th.get_f64("ambient_temp_c")?,
                };

                let ex = d.get("excursion")?;
                ex.require_known_fields(EXCURSION_FIELDS, &format!("{d_ctx}.excursion"))?;
                let excursion = ExcursionModel {
                    f0_hz: ex.get_f64("f0_hz")?,
                    q_ts: ex.get_f64("q_ts")?,
                    bl_over_kms_mm_per_v: ex.get_f64("bl_over_kms_mm_per_v")?,
                    x_warn_mm: ex.get_f64("x_warn_mm")?,
                    x_max_mm: ex.get_f64("x_max_mm")?,
                };

                Ok(DriverConfig {
                    name: d.get_str("name")?.to_string(),
                    mixer_volume_control: d.get_str("mixer_volume_control")?.to_string(),
                    sense_v_slot: d.get_usize("sense_v_slot")?,
                    sense_i_slot: d.get_usize("sense_i_slot")?,
                    thermal,
                    excursion,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;

        let profile = Self {
            id,
            compatibles,
            model_name,
            sample_rate,
            sense_channels,
            sense_pcm_device,
            card_id_match,
            kernel_guard,
            safe_gain_db,
            max_gain_db,
            amp_step_db,
            amp_hwmon_name,
            drivers,
        };
        profile.validate()?;
        Ok(profile)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty()
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err(format!("invalid profile id '{}'", self.id));
        }
        if self.model_name.is_empty() {
            return Err("model_name must not be empty".to_string());
        }
        if self.compatibles.is_empty() || self.compatibles.iter().any(|c| c.is_empty()) {
            return Err("compatibles must be a non-empty list of non-empty strings".to_string());
        }
        if !(8_000..=192_000).contains(&self.sample_rate) {
            return Err(format!("invalid sample_rate {}", self.sample_rate));
        }
        if self.sense_channels < 2 || self.sense_channels > 64 {
            return Err(format!("invalid sense_channels {}", self.sense_channels));
        }
        if self.sense_pcm_device > 64 {
            return Err(format!(
                "invalid sense_pcm_device {}",
                self.sense_pcm_device
            ));
        }
        if self.card_id_match.is_empty() || self.card_id_match.contains('\0') {
            return Err("card_id_match must be non-empty and contain no NUL".to_string());
        }
        self.kernel_guard.validate()?;
        if !self.safe_gain_db.is_finite() || !(-60.0..=-6.0).contains(&self.safe_gain_db) {
            return Err(format!(
                "safe_gain_db must be finite and within [-60.0, -6.0], got {}",
                self.safe_gain_db
            ));
        }
        if !self.max_gain_db.is_finite()
            || !(self.safe_gain_db < self.max_gain_db && self.max_gain_db <= 0.0)
        {
            return Err(format!(
                "max_gain_db ({}) must be finite and satisfy safe_gain_db ({}) < max_gain_db <= 0.0",
                self.max_gain_db, self.safe_gain_db
            ));
        }
        if !self.amp_step_db.is_finite() || !(0.05..=6.0).contains(&self.amp_step_db) {
            return Err(format!(
                "amp_step_db must be finite and within [0.05, 6.0], got {}",
                self.amp_step_db
            ));
        }
        if let Some(ref hwmon) = self.amp_hwmon_name {
            if hwmon.is_empty() || hwmon.contains('/') || hwmon.contains('\0') {
                return Err(format!("invalid amp_hwmon_name '{hwmon}'"));
            }
        }
        if self
            .kernel_guard
            .activity_control
            .as_deref()
            .is_some_and(|act| act == self.kernel_guard.unlock_control)
        {
            return Err("kernel_guard.activity_control must not equal unlock_control".to_string());
        }
        let nyquist_cap = f64::from(self.sample_rate) * 0.45;
        if self.drivers.is_empty() {
            return Err("profile must define at least one driver".to_string());
        }

        let mut seen_driver_names: HashSet<&str> = HashSet::new();
        let mut seen_mixer_ctls: HashSet<&str> = HashSet::new();
        let mut seen_sense_slots: HashSet<usize> = HashSet::new();

        for d in &self.drivers {
            if d.name.is_empty() {
                return Err("driver name must not be empty".to_string());
            }
            if !seen_driver_names.insert(d.name.as_str()) {
                return Err(format!("duplicate driver name '{}'", d.name));
            }
            validate_alsa_ctl_name(
                &d.mixer_volume_control,
                &format!("driver '{}'.mixer_volume_control", d.name),
            )?;
            if !seen_mixer_ctls.insert(d.mixer_volume_control.as_str()) {
                return Err(format!(
                    "duplicate mixer_volume_control '{}' across drivers",
                    d.mixer_volume_control
                ));
            }
            if d.mixer_volume_control == self.kernel_guard.unlock_control
                || self
                    .kernel_guard
                    .activity_control
                    .as_deref()
                    .is_some_and(|act| act == d.mixer_volume_control)
            {
                return Err(format!(
                    "driver '{}'.mixer_volume_control '{}' overlaps kernel_guard control",
                    d.name, d.mixer_volume_control
                ));
            }
            if d.sense_v_slot >= self.sense_channels
                || d.sense_i_slot >= self.sense_channels
                || d.sense_v_slot == d.sense_i_slot
            {
                return Err(format!(
                    "driver '{}' sense slots ({}, {}) invalid for sense_channels {}",
                    d.name, d.sense_v_slot, d.sense_i_slot, self.sense_channels
                ));
            }
            if !seen_sense_slots.insert(d.sense_v_slot) || !seen_sense_slots.insert(d.sense_i_slot)
            {
                return Err(format!(
                    "driver '{}' sense slots ({}, {}) overlap another driver",
                    d.name, d.sense_v_slot, d.sense_i_slot
                ));
            }
            let th = &d.thermal;
            let th_vals = [
                th.v_scale,
                th.i_scale,
                th.r_dc_25c,
                th.tempco_alpha,
                th.r_th_coil_to_mag,
                th.c_th_coil,
                th.r_th_mag_to_amb,
                th.c_th_mag,
                th.warn_coil_temp_c,
                th.max_coil_temp_c,
                th.emergency_coil_temp_c,
                th.ambient_temp_c,
            ];
            if th_vals.iter().any(|x| !x.is_finite()) {
                return Err(format!(
                    "driver '{}' has non-finite thermal calibration",
                    d.name
                ));
            }
            if !(0.1..=200.0).contains(&th.v_scale)
                || !(0.05..=100.0).contains(&th.i_scale)
                || !(0.5..=100.0).contains(&th.r_dc_25c)
                || !(0.0..=0.02).contains(&th.tempco_alpha)
                || !(0.1..=1000.0).contains(&th.r_th_coil_to_mag)
                || !(1e-3..=1000.0).contains(&th.c_th_coil)
                || !(0.1..=1000.0).contains(&th.r_th_mag_to_amb)
                || !(1e-3..=1000.0).contains(&th.c_th_mag)
            {
                return Err(format!(
                    "driver '{}' has out-of-range thermal constants",
                    d.name
                ));
            }
            if !(-20.0..=85.0).contains(&th.ambient_temp_c)
                || !(th.ambient_temp_c + 5.0..=150.0).contains(&th.warn_coil_temp_c)
                || !(th.warn_coil_temp_c + 1.0..=170.0).contains(&th.max_coil_temp_c)
                || !(th.max_coil_temp_c + 1.0..=180.0).contains(&th.emergency_coil_temp_c)
            {
                return Err(format!(
                    "driver '{}' thermal thresholds outside physical bounds",
                    d.name
                ));
            }
            let ex = &d.excursion;
            if !ex.f0_hz.is_finite()
                || !ex.q_ts.is_finite()
                || !ex.bl_over_kms_mm_per_v.is_finite()
                || !ex.x_warn_mm.is_finite()
                || !ex.x_max_mm.is_finite()
            {
                return Err(format!(
                    "driver '{}' has non-finite excursion model",
                    d.name
                ));
            }
            if !(10.0..=10_000.0).contains(&ex.f0_hz)
                || ex.f0_hz >= nyquist_cap
                || !(0.1..=20.0).contains(&ex.q_ts)
                || !(1e-4..=100.0).contains(&ex.bl_over_kms_mm_per_v)
                || !(1e-3..=50.0).contains(&ex.x_warn_mm)
                || !(ex.x_warn_mm + 1e-4..=50.0).contains(&ex.x_max_mm)
            {
                return Err(format!(
                    "driver '{}' excursion limits outside physical bounds",
                    d.name
                ));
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
#[cfg(all(
    unix,
    not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        target_os = "macos"
    ))
))]
const O_NOFOLLOW_FLAG: i32 = 0o400_000;

/// Read a regular file with symlink rejection (`symlink_metadata` + `O_NOFOLLOW`) and a strict byte cap.
pub fn read_regular_file_bounded(path: &Path, max_bytes: usize) -> Result<Vec<u8>, String> {
    let lmeta = fs::symlink_metadata(path)
        .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
    if lmeta.file_type().is_symlink() {
        return Err(format!("refusing symlink profile {}", path.display()));
    }
    if !lmeta.file_type().is_file() {
        return Err(format!("refusing non-regular file {}", path.display()));
    }
    if lmeta.len() > max_bytes as u64 {
        return Err(format!(
            "file {} exceeds maximum size of {max_bytes} bytes",
            path.display()
        ));
    }

    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(O_NOFOLLOW_FLAG);
    }
    let file = opts
        .open(path)
        .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    let fmeta = file
        .metadata()
        .map_err(|e| format!("failed to fstat {}: {e}", path.display()))?;
    if !fmeta.file_type().is_file() {
        return Err(format!("refusing non-regular file {}", path.display()));
    }
    if fmeta.len() > max_bytes as u64 {
        return Err(format!(
            "file {} exceeds maximum size of {max_bytes} bytes",
            path.display()
        ));
    }

    let mut buf = Vec::with_capacity((fmeta.len() as usize).min(max_bytes));
    file.take((max_bytes as u64) + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    if buf.len() > max_bytes {
        return Err(format!(
            "file {} exceeds maximum size of {max_bytes} bytes",
            path.display()
        ));
    }
    Ok(buf)
}

/// Discover default profile search directories in deterministic priority order:
/// 1. `/usr/share/rouge/variants/*/audio-dsp` (sorted by variant directory name)
/// 2. `/usr/share/rouge-audio-dsp/profiles`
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
            let mut variant_names: Vec<(String, PathBuf)> = Vec::new();
            for entry in entries {
                let entry = entry
                    .map_err(|e| format!("failed to read {}: {e}", variants_root.display()))?;
                let path = entry.path();
                let meta = fs::symlink_metadata(&path)
                    .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
                if meta.file_type().is_dir() {
                    if let Some(name) = entry.file_name().to_str() {
                        variant_names.push((name.to_string(), path.join("audio-dsp")));
                    }
                }
            }
            variant_names.sort_by(|a, b| a.0.cmp(&b.0));
            for (_, candidate) in variant_names {
                match fs::symlink_metadata(&candidate) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        return Err(format!(
                            "refusing symlink profile directory {}",
                            candidate.display()
                        ));
                    }
                    Ok(meta) if meta.file_type().is_dir() => dirs.push(candidate),
                    Ok(_) => {}
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => {
                        return Err(format!("failed to stat {}: {e}", candidate.display()));
                    }
                }
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(format!("failed to list {}: {e}", variants_root.display()));
        }
    }

    match fs::symlink_metadata(fallback_dir) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(format!(
                "refusing symlink profile directory {}",
                fallback_dir.display()
            ));
        }
        Ok(meta) if meta.file_type().is_dir() => dirs.push(fallback_dir.to_path_buf()),
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(format!("failed to stat {}: {e}", fallback_dir.display()));
        }
    }
    Ok(dirs)
}

/// Load and strictly validate all `*.json` profiles across the given directories.
///
/// Missing directories are skipped when `require_dirs_exist` is `false` (default search
/// paths). Any corrupt, oversized, symlinked, or duplicate-ID `.json` file fails closed.
pub fn load_profiles_from_dirs(
    dirs: &[PathBuf],
    require_dirs_exist: bool,
) -> Result<Vec<SpeakerProfile>, String> {
    let mut profiles = Vec::new();
    let mut seen_ids: HashSet<String> = HashSet::new();

    for dir in dirs {
        let meta = match fs::symlink_metadata(dir) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound && !require_dirs_exist => continue,
            Err(e) => {
                return Err(format!("profile directory {}: {e}", dir.display()));
            }
        };
        if meta.file_type().is_symlink() {
            return Err(format!(
                "refusing symlink profile directory {}",
                dir.display()
            ));
        }
        if !meta.file_type().is_dir() {
            return Err(format!("{} is not a directory", dir.display()));
        }

        let mut json_paths: Vec<PathBuf> = Vec::new();
        let entries = fs::read_dir(dir)
            .map_err(|e| format!("failed to list profile directory {}: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("failed to read {}: {e}", dir.display()))?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                json_paths.push(path);
            }
        }
        json_paths.sort();

        for path in json_paths {
            let loaded = SpeakerProfile::from_json_file(&path)?;
            if !seen_ids.insert(loaded.id.clone()) {
                return Err(format!(
                    "duplicate profile id '{}' in {}",
                    loaded.id,
                    path.display()
                ));
            }
            profiles.push(loaded);
        }
    }
    Ok(profiles)
}

/// Load profiles either from an explicit `--profiles-dir` or from the default system dirs.
pub fn load_profiles(override_dir: Option<&Path>) -> Result<Vec<SpeakerProfile>, String> {
    match override_dir {
        Some(dir) => load_profiles_from_dirs(&[dir.to_path_buf()], true),
        None => {
            let dirs = default_profile_dirs()?;
            load_profiles_from_dirs(&dirs, false)
        }
    }
}

/// Parse NUL-delimited Device Tree `compatible` bytes into ordered compatible strings.
pub fn parse_dt_compatible_bytes(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .filter_map(|s| std::str::from_utf8(s).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn read_sysfs_bounded(path: &Path, max_bytes: usize) -> Option<Vec<u8>> {
    let file = fs::File::open(path).ok()?;
    let mut buf = Vec::new();
    file.take(max_bytes as u64).read_to_end(&mut buf).ok()?;
    Some(buf)
}

/// Read machine identifiers from Device Tree (`compatible`) and DMI (`product_name`).
pub fn read_machine_ids_from(dt_path: &Path, dmi_path: &Path) -> Vec<String> {
    let mut ids = Vec::new();
    if let Some(bytes) = read_sysfs_bounded(dt_path, MAX_DT_BYTES) {
        ids.extend(parse_dt_compatible_bytes(&bytes));
    }
    if let Some(bytes) = read_sysfs_bounded(dmi_path, MAX_DMI_BYTES) {
        if let Ok(text) = std::str::from_utf8(&bytes) {
            let trimmed = text.trim();
            if !trimmed.is_empty() && !ids.iter().any(|existing| existing == trimmed) {
                ids.push(trimmed.to_string());
            }
        }
    }
    ids
}

/// Read system machine identifiers without touching `/dev/snd/*`, `/sys/class/sound`, or `/sys/class/hwmon`.
pub fn read_system_machine_ids() -> Vec<String> {
    read_machine_ids_from(
        Path::new(SYSFS_DT_COMPATIBLE),
        Path::new(SYSFS_DMI_PRODUCT_NAME),
    )
}

/// Select the first matching profile for this machine's ordered identifiers.
pub fn match_profile<'a>(
    profiles: &'a [SpeakerProfile],
    machine_ids: &[String],
) -> Option<&'a SpeakerProfile> {
    for id in machine_ids {
        if let Some(profile) = profiles
            .iter()
            .find(|p| p.compatibles.iter().any(|c| c == id))
        {
            return Some(profile);
        }
    }
    None
}
