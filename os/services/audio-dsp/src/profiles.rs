// SPDX-License-Identifier: GPL-3.0-only
//! Strict Stage 1 signal-path speaker protection profile schema, compiled-in
//! per-model safety bounds, validation, and discovery (`T600`).
//!
//! Per-model safety bounds (`KnownModelBounds`) live in this binary, not only in
//! profile JSON files. Any profile whose `id` is unknown or whose fields deviate
//! from the compiled-in bounds (or exceed `max_ceiling_cdb`) is refused at load.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::dsp::{design_eq_biquad, DspConfig, EnvelopeConfig, EqBandConfig, EqBandKind, MAX_EQ_BANDS};
use crate::json::{self, JsonValue};
use crate::limiter::{BiquadCoeffs, LimiterConfig, LimiterError};
use crate::protection::{
    ProtectionConfig, MIN_SUB_HP_BELOW_RMS_CDB, STAGE1_MAX_UNPROTECTED_CEILING_CDB,
};
use crate::thermal_sense::{SpeakerThermalParams, ThermalSenseConfig, MAX_SENSE_SPEAKERS};

pub const MAX_PROFILE_BYTES: usize = 64 * 1024;
pub const MAX_DT_BYTES: usize = 64 * 1024;
pub const MAX_DMI_BYTES: usize = 4 * 1024;
pub const MAX_ALSA_CTL_NAME_LEN: usize = 43;
pub const MAX_ALSA_CARD_ID_LEN: usize = 15;
pub const MAX_ALSA_ENUM_NAME_LEN: usize = 63;
pub const MAX_ALSA_PCM_DEVICE: u32 = 31;
pub const KERNEL_GUARD_KIND_ALSA_SIGNAL_PATH_LEASE: &str = "alsa_signal_path_lease";
pub const MIN_SIGNAL_PATH_LEASE_MS: u32 = 10;
pub const MAX_SIGNAL_PATH_LEASE_MS: u32 = 100;
pub const MIN_SIGNAL_PATH_REFRESH_MS: u32 = 10;
pub const MAX_SIGNAL_PATH_REFRESH_MS: u32 = 50;

pub const DEFAULT_VARIANTS_ROOT: &str = "/usr/share/rouge/variants";
pub const SYSFS_DT_COMPATIBLE: &str = "/sys/firmware/devicetree/base/compatible";
pub const SYSFS_DMI_PRODUCT_NAME: &str = "/sys/class/dmi/id/product_name";

/// Compiled-in Stage 2a protection bounds enforced whenever a profile exceeds
/// Stage 1's `-30.00 dBFS` continuous ceiling (`ceiling_cdb > -3000`), or when
/// a profile opts into `limiter.protection` at `<= -30.00 dBFS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage2aModelBounds {
    /// Absolute Stage 2a peak ceiling cap for this model (for j313: `-1500` = `-15.00 dBFS`).
    pub max_stage2a_ceiling_cdb: i32,
    /// Maximum allowed continuous per-channel RMS cap (for j313: `-1800` = `-18.00 dBFS`).
    pub max_rms_cdb: i32,
    /// Minimum required excursion high-pass frequency in Hz (for j313: `150` Hz).
    pub min_excursion_hp_hz: u32,
    /// Required lookahead window bounds in frames (e.g. `48..=192`).
    pub min_lookahead_frames: usize,
    pub max_lookahead_frames: usize,
    /// Required lookahead release time bounds in milliseconds (for j313: `20..=250`).
    pub min_lookahead_release_ms: u32,
    pub max_lookahead_release_ms: u32,
    /// Required thermal time constant bounds in milliseconds (for j313: `1000..=3000`).
    pub min_thermal_tau_ms: u32,
    pub max_thermal_tau_ms: u32,
    /// Required governor-to-verifier headroom bounds in `cdB` (for j313: `50..=100`).
    pub min_verifier_headroom_cdb: i32,
    pub max_verifier_headroom_cdb: i32,
    /// Maximum allowed sub-HP band ceiling in `cdB` (for j313: `-2200` = `-22.00 dBFS`).
    pub max_sub_hp_cdb: i32,
}

/// Compiled-in per-speaker Stage 2b channel assignment (`is_chan`, `vs_chan`, `playback_chan`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage2bSpeakerChannels {
    pub is_chan: usize,
    pub vs_chan: usize,
    pub playback_chan: usize,
}

/// Compiled-in Stage 2b closed-loop IV-sense thermal protection bounds (`T2921`).
///
/// Uses exact integer milli/ppm units so compiled model bounds remain strictly `Eq`.
/// Every per-speaker and global safety constant is pinned in-binary so a tampered profile
/// JSON cannot weaken thermal resistance, time constants, ADC scales, or channel mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage2bModelBounds {
    /// Hardware ALSA capture device carrying IV-sense (`2` -> `pcmC<H>D2c` on j313).
    pub sense_pcm_device: u32,
    /// Interleaved `S16_LE` channel count on sense PCM (`4` on j313).
    pub sense_channels: usize,
    /// Absolute compiled-in Stage 2b continuous RMS cap (`-1500` = `-15.00 dBFS` on j313).
    pub max_rms_cdb: i32,
    /// Minimum warm closed-machine ambient temperature in milli-°C (`50_000` = `50.0 °C`).
    pub min_t_ambient_mc: i32,
    /// Allowed thermal hysteresis range in milli-°C (`2_000..=15_000` = `2.0..=15.0 °C`).
    pub min_t_hysteresis_mc: i32,
    pub max_t_hysteresis_mc: i32,
    /// Maximum allowed coil temperature limit in milli-°C (`120_000` = `120.0 °C`).
    pub max_t_limit_mc: i32,
    /// Minimum required thermal headroom below `t_limit` in milli-°C (`15_000` = `15.0 °C`).
    pub min_t_headroom_mc: i32,
    /// Allowed above-resonance HPF cutoff range in Hz for live `R_hat` (`300..=800` Hz on j313).
    pub min_sense_hp_hz: u32,
    pub max_sense_hp_hz: u32,
    /// Allowed sense current noise gate in milliamps (`5..=80` mA = `0.005..=0.08 A` on j313).
    pub min_sense_current_ma: u32,
    pub max_sense_current_ma: u32,
    /// Minimum explicit hot-side temperature tolerance margin in milli-°C (`5_000` = `5.0 °C`).
    pub min_r_tolerance_margin_mc: i32,
    /// Allowed short/open impedance ratio bounds in milli-units.
    pub min_r_min_ratio_milli: u32,
    pub max_r_min_ratio_milli: u32,
    pub min_r_max_ratio_milli: u32,
    pub max_r_max_ratio_milli: u32,
    /// Allowed bounds on expected full-scale amp peak voltage in millivolts (`8_000..=9_800` mV).
    pub min_expected_v_full_scale_mv: u32,
    pub max_expected_v_full_scale_mv: u32,
    /// Allowed V-sense vs. playback prediction ratio bounds in milli-units.
    pub min_v_match_min_ratio_milli: u32,
    pub max_v_match_min_ratio_milli: u32,
    pub min_v_match_max_ratio_milli: u32,
    pub max_v_match_max_ratio_milli: u32,
    /// Maximum allowed consecutive missing sense periods before Class A stall fault (`4`).
    pub max_sense_stall_periods: u32,
    /// Exact pinned per-speaker sense and playback channel mapping.
    pub speaker_channels: &'static [Stage2bSpeakerChannels],
    /// Exact pinned ADC full-scale current/voltage calibration (`3_750` mA, `14_000` mV on j313).
    pub exact_is_scale_ma: u32,
    pub exact_vs_scale_mv: u32,
    /// Tight per-speaker physical parameter bounds (milli-K/W, ms, milli-ohm, ppm/°C).
    pub min_tr_coil_mk_per_w: u32,
    pub max_tr_coil_mk_per_w: u32,
    pub min_tr_magnet_mk_per_w: u32,
    pub max_tr_magnet_mk_per_w: u32,
    pub min_tau_coil_ms: u32,
    pub max_tau_coil_ms: u32,
    pub min_tau_magnet_ms: u32,
    pub max_tau_magnet_ms: u32,
    pub min_z_nominal_mohm: u32,
    pub max_z_nominal_mohm: u32,
    pub min_alpha_t_20c_ppm: u32,
    pub max_alpha_t_20c_ppm: u32,
}

/// Compiled-in per-model safety bounds enforced on every loaded profile (`S3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownModelBounds {
    pub id: &'static str,
    pub exact_compatible: &'static str,
    pub max_ceiling_cdb: i32,
    pub stage2a: Stage2aModelBounds,
    pub stage2b: Stage2bModelBounds,
    pub sample_rate_hz: u32,
    pub channels: usize,
    pub period_frames: usize,
    pub hw_buffer_frames: usize,
    pub lease_ms: u32,
    pub refresh_interval_ms: u32,
    pub idle_release_ms: u32,
    pub dc_blocker_hz: u32,
    pub hw_card_id: &'static str,
    pub hw_playback_device: u32,
    pub loopback_card_id: &'static str,
    pub loopback_capture_device: u32,
    pub interface_control: &'static str,
    pub interface_value: &'static str,
    pub lease_control: &'static str,
    pub sleeps_control: &'static str,
    pub route_control: &'static str,
    pub route_value: &'static str,
    pub crossover_control: &'static str,
    pub speaker_switch: &'static str,
    pub volume_controls: &'static [&'static str],
    pub volume_tlv: [u32; 4],
    pub volume_range: (i64, i64),
    pub volume_floor: i64,
    pub volume_operating_gain: i64,
    pub amp_gain_controls: &'static [&'static str],
    pub amp_gain_tlv: [u32; 4],
    pub amp_gain_range: (i64, i64),
    pub amp_gain_fixed: i64,
    pub sense_switches: &'static [&'static str],
}

/// J313 Stage 1 compiled-in safety bounds (`-30.00 dB` max ceiling for first soak).
pub const J313_MODEL_BOUNDS: KnownModelBounds = KnownModelBounds {
    id: "j313",
    exact_compatible: "apple,j313",
    max_ceiling_cdb: -3000,
    stage2a: Stage2aModelBounds {
        max_stage2a_ceiling_cdb: -1500,
        max_rms_cdb: -1800,
        min_excursion_hp_hz: 150,
        min_lookahead_frames: 48,
        max_lookahead_frames: 192,
        min_lookahead_release_ms: 20,
        max_lookahead_release_ms: 250,
        min_thermal_tau_ms: 1_000,
        max_thermal_tau_ms: 3_000,
        min_verifier_headroom_cdb: 50,
        max_verifier_headroom_cdb: 100,
        max_sub_hp_cdb: -2200,
    },
    stage2b: Stage2bModelBounds {
        // MIT 2.0.2 j313.conf (`visense_pcm = 2`, `channels = 4`, `t_ambient = 50.0`,
        // `t_limit = 120.0`, `t_headroom = 15.0`, `tr_coil = 29.0`, `tr_magnet = 36.0`,
        // `tau_coil = 2.4`, `tau_magnet = 80.0`, `z_nominal = 4.9`, `a_t_20c = 0.0037`,
        // `is_scale = 3.75`, `vs_scale = 14.0`) + tas2770/macaudio fixed amp gain (8.92 Vpeak).
        sense_pcm_device: 2,
        sense_channels: 4,
        max_rms_cdb: -1500,
        min_t_ambient_mc: 50_000,
        min_t_hysteresis_mc: 2_000,
        max_t_hysteresis_mc: 15_000,
        max_t_limit_mc: 120_000,
        min_t_headroom_mc: 15_000,
        min_sense_hp_hz: 300,
        max_sense_hp_hz: 800,
        min_sense_current_ma: 5,
        max_sense_current_ma: 80,
        min_r_tolerance_margin_mc: 5_000,
        min_r_min_ratio_milli: 500,
        max_r_min_ratio_milli: 750,
        min_r_max_ratio_milli: 2_000,
        max_r_max_ratio_milli: 3_000,
        min_expected_v_full_scale_mv: 8_000,
        max_expected_v_full_scale_mv: 9_800,
        min_v_match_min_ratio_milli: 600,
        max_v_match_min_ratio_milli: 800,
        min_v_match_max_ratio_milli: 1_250,
        max_v_match_max_ratio_milli: 1_600,
        max_sense_stall_periods: 4,
        speaker_channels: &[
            Stage2bSpeakerChannels {
                is_chan: 0,
                vs_chan: 1,
                playback_chan: 0,
            },
            Stage2bSpeakerChannels {
                is_chan: 2,
                vs_chan: 3,
                playback_chan: 1,
            },
        ],
        exact_is_scale_ma: 3_750,
        exact_vs_scale_mv: 14_000,
        min_tr_coil_mk_per_w: 25_000,
        max_tr_coil_mk_per_w: 35_000,
        min_tr_magnet_mk_per_w: 30_000,
        max_tr_magnet_mk_per_w: 45_000,
        min_tau_coil_ms: 1_500,
        max_tau_coil_ms: 4_000,
        min_tau_magnet_ms: 50_000,
        max_tau_magnet_ms: 120_000,
        min_z_nominal_mohm: 4_400,
        max_z_nominal_mohm: 5_400,
        min_alpha_t_20c_ppm: 3_300,
        max_alpha_t_20c_ppm: 4_200,
    },
    sample_rate_hz: 48_000,
    channels: 2,
    period_frames: 256,
    hw_buffer_frames: 2048,
    lease_ms: 100,
    refresh_interval_ms: 30,
    idle_release_ms: 500,
    dc_blocker_hz: 20,
    hw_card_id: "AppleJ313",
    hw_playback_device: 1,
    loopback_card_id: "RougeSpkLoop",
    loopback_capture_device: 1,
    interface_control: "Speaker Protection Interface",
    interface_value: "Speaker Protection",
    lease_control: "Speaker Protection",
    sleeps_control: "Speaker Protection Sleeps",
    route_control: "Speaker Playback Mux",
    route_value: "Secondary",
    crossover_control: "Speaker Protection Crossover",
    speaker_switch: "Speaker Switch",
    volume_controls: &[
        "Left Speaker Playback Volume",
        "Right Speaker Playback Volume",
    ],
    // tas2770.c:843,848 / macaudio.c:686,1422,2186:
    // macaudio_spk_enter_lease() calls macaudio_vlimit_unlock(ma, true), restoring
    // tas2770's open range 0..=201 (TAS5770_0DB = 201), while macaudio_spk_gain(ma, granted)
    // sets floor 0 when ungranted and operating gain 201 (0.00 dB) when granted.
    volume_tlv: [1, 8, (-10050i32) as u32, 50],
    volume_range: (0, 201),
    volume_floor: 0,
    volume_operating_gain: 201,
    amp_gain_controls: &["Left Amp Gain Volume", "Right Amp Gain Volume"],
    // tas2770.c:842,850 / macaudio.c:2088-2129,3102-3137,5515:
    // macaudio_limit_amp_levels() caps at J313 ADT level 10; macaudio_spk_fix_amp_gains()
    // fixes each amp gain at its max (10) on entering lease mode.
    amp_gain_tlv: [1, 8, 1100, 50],
    amp_gain_range: (0, 10),
    amp_gain_fixed: 10,
    sense_switches: &[
        "Left ISENSE Switch",
        "Left VSENSE Switch",
        "Right ISENSE Switch",
        "Right VSENSE Switch",
    ],
};

pub const KNOWN_MODEL_BOUNDS: &[KnownModelBounds] = &[J313_MODEL_BOUNDS];

#[must_use]
pub fn known_model_bounds(id: &str) -> Option<&'static KnownModelBounds> {
    KNOWN_MODEL_BOUNDS.iter().find(|b| b.id == id)
}

const SIGNAL_PATH_TOP_FIELDS: &[&str] =
    &["id", "compatibles", "model_name", "kernel_guard", "limiter"];
const SIGNAL_PATH_GUARD_FIELDS: &[&str] = &[
    "kind",
    "hw_card_id",
    "hw_playback_device",
    "loopback_card_id",
    "loopback_capture_device",
    "interface_control",
    "interface_value",
    "lease_control",
    "sleeps_control",
    "lease_ms",
    "refresh_interval_ms",
    "route_control",
    "route_value",
    "crossover_control",
    "speaker_switch",
    "volume_controls",
    "amp_gain_controls",
    "sense_switches",
];
const SIGNAL_PATH_LIMITER_FIELDS: &[&str] = &[
    "sample_rate_hz",
    "channels",
    "period_frames",
    "hw_buffer_frames",
    "ceiling_db",
    "dc_blocker_hz",
    "idle_release_ms",
    "dsp",
    "protection",
    "thermal_sense",
];
const SIGNAL_PATH_PROTECTION_FIELDS: &[&str] = &[
    "excursion_hp_hz",
    "rms_ceiling_db",
    "thermal_tau_ms",
    "lookahead_frames",
    "lookahead_release_ms",
    "verifier_headroom_db",
    "sub_hp_ceiling_db",
];
const SIGNAL_PATH_THERMAL_SENSE_FIELDS: &[&str] = &[
    "sense_pcm_device",
    "sense_channels",
    "max_rms_db",
    "t_ambient_c",
    "t_hysteresis_c",
    "sense_hp_hz",
    "min_sense_current_a",
    "r_tolerance_margin_c",
    "r_min_ratio",
    "r_max_ratio",
    "expected_v_full_scale_v",
    "v_match_min_ratio",
    "v_match_max_ratio",
    "max_sense_stall_periods",
    "speakers",
];
const SIGNAL_PATH_THERMAL_SPEAKER_FIELDS: &[&str] = &[
    "tr_coil_k_per_w",
    "tr_magnet_k_per_w",
    "tau_coil_s",
    "tau_magnet_s",
    "t_limit_c",
    "t_headroom_c",
    "z_nominal_ohm",
    "alpha_t_20c",
    "is_scale_a",
    "vs_scale_v",
    "is_chan",
    "vs_chan",
    "playback_chan",
];
const SIGNAL_PATH_DSP_FIELDS: &[&str] = &["excursion_hp_hz", "eq", "envelope"];
const SIGNAL_PATH_EQ_BAND_FIELDS: &[&str] = &["kind", "freq_hz", "q", "gain_db"];
const SIGNAL_PATH_ENVELOPE_FIELDS: &[&str] = &[
    "peak_threshold_db",
    "attack_ms",
    "release_ms",
    "rms_target_db",
    "rms_window_ms",
];

fn check_ctl_name(name: &str, field: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > MAX_ALSA_CTL_NAME_LEN || name.contains('\0') {
        return Err(format!(
            "{field} must be 1..={MAX_ALSA_CTL_NAME_LEN} bytes without NUL"
        ));
    }
    Ok(())
}

fn check_card_id(id: &str, field: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > MAX_ALSA_CARD_ID_LEN || id.contains('\0') {
        return Err(format!(
            "{field} must be 1..={MAX_ALSA_CARD_ID_LEN} bytes without NUL"
        ));
    }
    Ok(())
}

fn check_enum_value(val: &str, field: &str) -> Result<(), String> {
    if val.is_empty() || val.len() > MAX_ALSA_ENUM_NAME_LEN || val.contains('\0') {
        return Err(format!(
            "{field} must be 1..={MAX_ALSA_ENUM_NAME_LEN} bytes without NUL"
        ));
    }
    Ok(())
}

fn parse_str_array(v: &JsonValue, key: &str) -> Result<Vec<String>, String> {
    v.get_array(key)?
        .iter()
        .map(|s| s.as_str().map(str::to_string))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{key}: {e}"))
}

fn eq_str_slice(actual: &[String], expected: &[&str]) -> bool {
    actual.len() == expected.len() && actual.iter().zip(expected).all(|(a, b)| a == b)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignalPathGuardConfig {
    pub kind: String,
    pub hw_card_id: String,
    pub hw_playback_device: u32,
    pub loopback_card_id: String,
    pub loopback_capture_device: u32,
    pub interface_control: String,
    pub interface_value: String,
    pub lease_control: String,
    pub sleeps_control: String,
    pub lease_ms: u32,
    pub refresh_interval_ms: u32,
    pub route_control: String,
    pub route_value: String,
    pub crossover_control: String,
    pub speaker_switch: String,
    pub volume_controls: Vec<String>,
    pub amp_gain_controls: Vec<String>,
    pub sense_switches: Vec<String>,
}

impl SignalPathGuardConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.kind != KERNEL_GUARD_KIND_ALSA_SIGNAL_PATH_LEASE {
            return Err(format!("unsupported kernel_guard.kind '{}'", self.kind));
        }
        check_card_id(&self.hw_card_id, "hw_card_id")?;
        check_card_id(&self.loopback_card_id, "loopback_card_id")?;
        if self.hw_card_id == self.loopback_card_id {
            return Err("loopback_card_id must differ from hw_card_id".into());
        }
        if self.hw_playback_device > MAX_ALSA_PCM_DEVICE {
            return Err(format!(
                "hw_playback_device {} exceeds {MAX_ALSA_PCM_DEVICE}",
                self.hw_playback_device
            ));
        }
        if self.loopback_capture_device > MAX_ALSA_PCM_DEVICE {
            return Err(format!(
                "loopback_capture_device {} exceeds {MAX_ALSA_PCM_DEVICE}",
                self.loopback_capture_device
            ));
        }
        check_ctl_name(&self.interface_control, "interface_control")?;
        check_enum_value(&self.interface_value, "interface_value")?;
        check_ctl_name(&self.lease_control, "lease_control")?;
        check_ctl_name(&self.sleeps_control, "sleeps_control")?;
        check_ctl_name(&self.route_control, "route_control")?;
        check_enum_value(&self.route_value, "route_value")?;
        check_ctl_name(&self.crossover_control, "crossover_control")?;
        check_ctl_name(&self.speaker_switch, "speaker_switch")?;

        if !(MIN_SIGNAL_PATH_LEASE_MS..=MAX_SIGNAL_PATH_LEASE_MS).contains(&self.lease_ms) {
            return Err(format!(
                "lease_ms {} outside {MIN_SIGNAL_PATH_LEASE_MS}..={MAX_SIGNAL_PATH_LEASE_MS}",
                self.lease_ms
            ));
        }
        if !(MIN_SIGNAL_PATH_REFRESH_MS..=MAX_SIGNAL_PATH_REFRESH_MS)
            .contains(&self.refresh_interval_ms)
        {
            return Err(format!(
                "refresh_interval_ms {} outside {MIN_SIGNAL_PATH_REFRESH_MS}..={MAX_SIGNAL_PATH_REFRESH_MS}",
                self.refresh_interval_ms
            ));
        }
        if self.refresh_interval_ms >= self.lease_ms / 2 {
            return Err(format!(
                "refresh_interval_ms {} must be strictly < lease_ms / 2 ({})",
                self.refresh_interval_ms,
                self.lease_ms / 2
            ));
        }
        if self.volume_controls.is_empty()
            || self.amp_gain_controls.is_empty()
            || self.sense_switches.is_empty()
        {
            return Err("volume_controls, amp_gain_controls, and sense_switches must not be empty".into());
        }

        let mut ctls = HashSet::new();
        for (name, field) in [
            (self.interface_control.as_str(), "interface_control"),
            (self.lease_control.as_str(), "lease_control"),
            (self.sleeps_control.as_str(), "sleeps_control"),
            (self.route_control.as_str(), "route_control"),
            (self.crossover_control.as_str(), "crossover_control"),
            (self.speaker_switch.as_str(), "speaker_switch"),
        ] {
            if !ctls.insert(name) {
                return Err(format!("duplicate control '{name}' in {field}"));
            }
        }
        for (list, field) in [
            (&self.volume_controls, "volume_controls"),
            (&self.amp_gain_controls, "amp_gain_controls"),
            (&self.sense_switches, "sense_switches"),
        ] {
            for name in list {
                check_ctl_name(name, field)?;
                if !ctls.insert(name.as_str()) {
                    return Err(format!("duplicate control '{name}' in {field}"));
                }
            }
        }
        Ok(())
    }

    fn validate_against_bounds(&self, b: &KnownModelBounds) -> Result<(), String> {
        if self.hw_card_id != b.hw_card_id {
            return Err(format!("hw_card_id '{}' != expected '{}'", self.hw_card_id, b.hw_card_id));
        }
        if self.hw_playback_device != b.hw_playback_device {
            return Err(format!(
                "hw_playback_device {} != expected {}",
                self.hw_playback_device, b.hw_playback_device
            ));
        }
        if self.loopback_card_id != b.loopback_card_id {
            return Err(format!(
                "loopback_card_id '{}' != expected '{}'",
                self.loopback_card_id, b.loopback_card_id
            ));
        }
        if self.loopback_capture_device != b.loopback_capture_device {
            return Err(format!(
                "loopback_capture_device {} != expected {}",
                self.loopback_capture_device, b.loopback_capture_device
            ));
        }
        if self.interface_control != b.interface_control
            || self.interface_value != b.interface_value
            || self.lease_control != b.lease_control
            || self.sleeps_control != b.sleeps_control
            || self.route_control != b.route_control
            || self.route_value != b.route_value
            || self.crossover_control != b.crossover_control
            || self.speaker_switch != b.speaker_switch
        {
            return Err(format!("kernel_guard controls do not match compiled bounds for '{}'", b.id));
        }
        if self.lease_ms != b.lease_ms || self.refresh_interval_ms != b.refresh_interval_ms {
            return Err(format!(
                "lease timing ({}/{}) != compiled bounds ({}/{}) for '{}'",
                self.lease_ms, self.refresh_interval_ms, b.lease_ms, b.refresh_interval_ms, b.id
            ));
        }
        if !eq_str_slice(&self.volume_controls, b.volume_controls) {
            return Err(format!("volume_controls do not match compiled bounds for '{}'", b.id));
        }
        if !eq_str_slice(&self.amp_gain_controls, b.amp_gain_controls) {
            return Err(format!("amp_gain_controls do not match compiled bounds for '{}'", b.id));
        }
        if !eq_str_slice(&self.sense_switches, b.sense_switches) {
            return Err(format!("sense_switches do not match compiled bounds for '{}'", b.id));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SignalPathLimiterParams {
    pub sample_rate_hz: u32,
    pub channels: usize,
    pub period_frames: usize,
    pub hw_buffer_frames: usize,
    pub ceiling_cdb: i32,
    pub dc_blocker_hz: u32,
    pub idle_release_ms: u32,
    pub dsp: Option<DspConfig>,
    pub protection: Option<ProtectionConfig>,
    pub thermal_sense: Option<ThermalSenseConfig>,
}

impl SignalPathLimiterParams {
    pub fn to_limiter_config(&self) -> Result<LimiterConfig, LimiterError> {
        let cfg = LimiterConfig {
            sample_rate_hz: self.sample_rate_hz,
            channels: self.channels,
            period_frames: self.period_frames,
            ceiling_cdb: self.ceiling_cdb,
            dc_blocker_hz: self.dc_blocker_hz,
            idle_release_ms: self.idle_release_ms,
            dsp: self.dsp.clone(),
            protection: self.protection,
            thermal_sense: self.thermal_sense.clone(),
        };
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn validate(&self) -> Result<(), String> {
        self.to_limiter_config().map_err(|e| e.to_string())?;
        let min_buf = self.period_frames.saturating_mul(2);
        let max_buf = self.period_frames.saturating_mul(8);
        if !(min_buf..=max_buf).contains(&self.hw_buffer_frames)
            || !self.hw_buffer_frames.is_multiple_of(self.period_frames)
        {
            return Err(format!(
                "hw_buffer_frames {} must be a multiple of period_frames ({}) in {min_buf}..={max_buf}",
                self.hw_buffer_frames, self.period_frames
            ));
        }
        Ok(())
    }

    fn validate_protection_against_bounds(
        &self,
        prot: &ProtectionConfig,
        b: &KnownModelBounds,
    ) -> Result<(), String> {
        let s2 = &b.stage2a;
        if prot.excursion_hp_hz < s2.min_excursion_hp_hz {
            return Err(format!(
                "protection excursion_hp_hz {} Hz below compiled min {} Hz for '{}'",
                prot.excursion_hp_hz, s2.min_excursion_hp_hz, b.id
            ));
        }
        if prot.rms_ceiling_cdb > s2.max_rms_cdb {
            return Err(format!(
                "protection rms_ceiling_db {} cdB exceeds compiled max {} cdB for '{}'",
                prot.rms_ceiling_cdb, s2.max_rms_cdb, b.id
            ));
        }
        if prot.rms_ceiling_cdb > self.ceiling_cdb {
            return Err(format!(
                "protection rms_ceiling_db {} cdB exceeds ceiling_db {} cdB for '{}'",
                prot.rms_ceiling_cdb, self.ceiling_cdb, b.id
            ));
        }
        if !(s2.min_lookahead_frames..=s2.max_lookahead_frames).contains(&prot.lookahead_frames) {
            return Err(format!(
                "protection lookahead_frames {} outside compiled {}..={} for '{}'",
                prot.lookahead_frames, s2.min_lookahead_frames, s2.max_lookahead_frames, b.id
            ));
        }
        if prot.lookahead_frames >= self.period_frames {
            return Err(format!(
                "protection lookahead_frames {} must be strictly less than period_frames {} for '{}'",
                prot.lookahead_frames, self.period_frames, b.id
            ));
        }
        if !(s2.min_lookahead_release_ms..=s2.max_lookahead_release_ms)
            .contains(&prot.lookahead_release_ms)
        {
            return Err(format!(
                "protection lookahead_release_ms {} outside compiled {}..={} for '{}'",
                prot.lookahead_release_ms,
                s2.min_lookahead_release_ms,
                s2.max_lookahead_release_ms,
                b.id
            ));
        }
        if !(s2.min_thermal_tau_ms..=s2.max_thermal_tau_ms).contains(&prot.thermal_tau_ms) {
            return Err(format!(
                "protection thermal_tau_ms {} outside compiled {}..={} for '{}'",
                prot.thermal_tau_ms, s2.min_thermal_tau_ms, s2.max_thermal_tau_ms, b.id
            ));
        }
        if !(s2.min_verifier_headroom_cdb..=s2.max_verifier_headroom_cdb)
            .contains(&prot.verifier_headroom_cdb)
        {
            return Err(format!(
                "protection verifier_headroom_db {} cdB outside compiled {}..={} cdB for '{}'",
                prot.verifier_headroom_cdb,
                s2.min_verifier_headroom_cdb,
                s2.max_verifier_headroom_cdb,
                b.id
            ));
        }
        if let Some(dsp) = &self.dsp {
            let hp_f = f64::from(prot.excursion_hp_hz);
            let mut biquads: Vec<BiquadCoeffs> = Vec::with_capacity(dsp.eq.len());
            for (idx, band) in dsp.eq.iter().enumerate() {
                if band.freq_hz < hp_f && band.gain_db > 0.0 {
                    return Err(format!(
                        "dsp eq[{idx}] boosts below protection excursion_hp_hz ({} Hz < {} Hz, gain_db={}) for '{}'",
                        band.freq_hz, prot.excursion_hp_hz, band.gain_db, b.id
                    ));
                }
                if band.kind == EqBandKind::LowShelf
                    && band.freq_hz < hp_f * 2.0
                    && band.gain_db > 3.0
                {
                    return Err(format!(
                        "dsp eq[{idx}] low_shelf boost ({} dB at {} Hz) exceeds +3.0 dB near excursion_hp_hz ({} Hz) for '{}'",
                        band.gain_db, band.freq_hz, prot.excursion_hp_hz, b.id
                    ));
                }
                biquads.push(
                    design_eq_biquad(self.sample_rate_hz, band)
                        .map_err(|e| format!("dsp eq[{idx}]: {e}"))?,
                );
            }
            if !biquads.is_empty() {
                // Verify composite EQ magnitude response at/below excursion_hp_hz never boosts >= +6.0 dB
                // (catches high-corner LowShelf boosts like 500 Hz +10 dB while allowing j313's 220 Hz +2 dB).
                for probe_hz in [20.0_f64, 40.0, 80.0, hp_f] {
                    if probe_hz > hp_f {
                        continue;
                    }
                    let mut total_mag_sq = 1.0_f64;
                    for c in &biquads {
                        total_mag_sq *= biquad_mag_sq(c, self.sample_rate_hz, probe_hz);
                    }
                    let total_db = 10.0 * total_mag_sq.max(1e-30).log10();
                    if total_db >= 6.0 {
                        return Err(format!(
                            "dsp composite EQ boosts +{total_db:.2} dB at {probe_hz:.0} Hz (<= excursion_hp_hz {} Hz, limit < +6.0 dB) for '{}'",
                            prot.excursion_hp_hz, b.id
                        ));
                    }
                }
            }
        }
        let max_sub_for_rms = prot
            .rms_ceiling_cdb
            .saturating_sub(MIN_SUB_HP_BELOW_RMS_CDB);
        if prot.sub_hp_ceiling_cdb > s2.max_sub_hp_cdb || prot.sub_hp_ceiling_cdb > max_sub_for_rms
        {
            return Err(format!(
                "protection sub_hp_ceiling_db {} cdB exceeds compiled limit (min({}, {})) for '{}'",
                prot.sub_hp_ceiling_cdb, s2.max_sub_hp_cdb, max_sub_for_rms, b.id
            ));
        }
        Ok(())
    }

    fn validate_thermal_sense_against_bounds(
        &self,
        ts: &ThermalSenseConfig,
        prot: &ProtectionConfig,
        b: &KnownModelBounds,
    ) -> Result<(), String> {
        let s2b = &b.stage2b;
        if ts.sense_pcm_device != s2b.sense_pcm_device {
            return Err(format!(
                "thermal_sense sense_pcm_device {} != compiled {} for '{}'",
                ts.sense_pcm_device, s2b.sense_pcm_device, b.id
            ));
        }
        if ts.sense_channels != s2b.sense_channels {
            return Err(format!(
                "thermal_sense sense_channels {} != compiled {} for '{}'",
                ts.sense_channels, s2b.sense_channels, b.id
            ));
        }
        if ts.max_rms_cdb > s2b.max_rms_cdb || ts.max_rms_cdb > self.ceiling_cdb {
            return Err(format!(
                "thermal_sense max_rms_db {} cdB exceeds compiled Stage 2b cap {} cdB / ceiling {} cdB for '{}'",
                ts.max_rms_cdb, s2b.max_rms_cdb, self.ceiling_cdb, b.id
            ));
        }
        if ts.max_rms_cdb < prot.rms_ceiling_cdb {
            return Err(format!(
                "thermal_sense max_rms_db {} cdB below Stage 2a floor {} cdB for '{}'",
                ts.max_rms_cdb, prot.rms_ceiling_cdb, b.id
            ));
        }
        let min_amb_c = f64::from(s2b.min_t_ambient_mc) * 1.0e-3;
        if ts.t_ambient_c < min_amb_c {
            return Err(format!(
                "thermal_sense t_ambient_c {} C below compiled warm-machine min {min_amb_c} C for '{}'",
                ts.t_ambient_c, b.id
            ));
        }
        let min_hyst_c = f64::from(s2b.min_t_hysteresis_mc) * 1.0e-3;
        let max_hyst_c = f64::from(s2b.max_t_hysteresis_mc) * 1.0e-3;
        if !(min_hyst_c..=max_hyst_c).contains(&ts.t_hysteresis_c) {
            return Err(format!(
                "thermal_sense t_hysteresis_c {} C outside compiled {min_hyst_c}..={max_hyst_c} C for '{}'",
                ts.t_hysteresis_c, b.id
            ));
        }
        if !(s2b.min_sense_hp_hz..=s2b.max_sense_hp_hz).contains(&ts.sense_hp_hz) {
            return Err(format!(
                "thermal_sense sense_hp_hz {} Hz outside compiled {}..={} Hz for '{}'",
                ts.sense_hp_hz, s2b.min_sense_hp_hz, s2b.max_sense_hp_hz, b.id
            ));
        }
        let min_cur_a = f64::from(s2b.min_sense_current_ma) * 1.0e-3;
        let max_cur_a = f64::from(s2b.max_sense_current_ma) * 1.0e-3;
        if !(min_cur_a..=max_cur_a).contains(&ts.min_sense_current_a) {
            return Err(format!(
                "thermal_sense min_sense_current_a {} A outside compiled {min_cur_a}..={max_cur_a} A for '{}'",
                ts.min_sense_current_a, b.id
            ));
        }
        let min_margin_c = f64::from(s2b.min_r_tolerance_margin_mc) * 1.0e-3;
        if ts.r_tolerance_margin_c < min_margin_c {
            return Err(format!(
                "thermal_sense r_tolerance_margin_c {} C below compiled min {min_margin_c} C for '{}'",
                ts.r_tolerance_margin_c, b.id
            ));
        }
        let min_r_min = f64::from(s2b.min_r_min_ratio_milli) * 1.0e-3;
        let max_r_min = f64::from(s2b.max_r_min_ratio_milli) * 1.0e-3;
        if !(min_r_min..=max_r_min).contains(&ts.r_min_ratio) {
            return Err(format!(
                "thermal_sense r_min_ratio {} outside compiled {min_r_min}..={max_r_min} for '{}'",
                ts.r_min_ratio, b.id
            ));
        }
        let min_r_max = f64::from(s2b.min_r_max_ratio_milli) * 1.0e-3;
        let max_r_max = f64::from(s2b.max_r_max_ratio_milli) * 1.0e-3;
        if !(min_r_max..=max_r_max).contains(&ts.r_max_ratio) {
            return Err(format!(
                "thermal_sense r_max_ratio {} outside compiled {min_r_max}..={max_r_max} for '{}'",
                ts.r_max_ratio, b.id
            ));
        }
        let min_v = f64::from(s2b.min_expected_v_full_scale_mv) * 1.0e-3;
        let max_v = f64::from(s2b.max_expected_v_full_scale_mv) * 1.0e-3;
        if !(min_v..=max_v).contains(&ts.expected_v_full_scale_v) {
            return Err(format!(
                "thermal_sense expected_v_full_scale_v {} V outside compiled {min_v}..={max_v} V for '{}'",
                ts.expected_v_full_scale_v, b.id
            ));
        }
        let min_vmin = f64::from(s2b.min_v_match_min_ratio_milli) * 1.0e-3;
        let max_vmin = f64::from(s2b.max_v_match_min_ratio_milli) * 1.0e-3;
        if !(min_vmin..=max_vmin).contains(&ts.v_match_min_ratio) {
            return Err(format!(
                "thermal_sense v_match_min_ratio {} outside compiled {min_vmin}..={max_vmin} for '{}'",
                ts.v_match_min_ratio, b.id
            ));
        }
        let min_vmax = f64::from(s2b.min_v_match_max_ratio_milli) * 1.0e-3;
        let max_vmax = f64::from(s2b.max_v_match_max_ratio_milli) * 1.0e-3;
        if !(min_vmax..=max_vmax).contains(&ts.v_match_max_ratio) {
            return Err(format!(
                "thermal_sense v_match_max_ratio {} outside compiled {min_vmax}..={max_vmax} for '{}'",
                ts.v_match_max_ratio, b.id
            ));
        }
        if ts.max_sense_stall_periods == 0 || ts.max_sense_stall_periods > s2b.max_sense_stall_periods
        {
            return Err(format!(
                "thermal_sense max_sense_stall_periods {} outside 1..={} for '{}'",
                ts.max_sense_stall_periods, s2b.max_sense_stall_periods, b.id
            ));
        }
        if ts.speakers.len() != s2b.speaker_channels.len() {
            return Err(format!(
                "thermal_sense speakers count {} != compiled {} for '{}'",
                ts.speakers.len(),
                s2b.speaker_channels.len(),
                b.id
            ));
        }
        let max_limit_c = f64::from(s2b.max_t_limit_mc) * 1.0e-3;
        let min_headroom_c = f64::from(s2b.min_t_headroom_mc) * 1.0e-3;
        let exact_is_a = f64::from(s2b.exact_is_scale_ma) * 1.0e-3;
        let exact_vs_v = f64::from(s2b.exact_vs_scale_mv) * 1.0e-3;
        let min_tr_c = f64::from(s2b.min_tr_coil_mk_per_w) * 1.0e-3;
        let max_tr_c = f64::from(s2b.max_tr_coil_mk_per_w) * 1.0e-3;
        let min_tr_m = f64::from(s2b.min_tr_magnet_mk_per_w) * 1.0e-3;
        let max_tr_m = f64::from(s2b.max_tr_magnet_mk_per_w) * 1.0e-3;
        let min_tau_c = f64::from(s2b.min_tau_coil_ms) * 1.0e-3;
        let max_tau_c = f64::from(s2b.max_tau_coil_ms) * 1.0e-3;
        let min_tau_m = f64::from(s2b.min_tau_magnet_ms) * 1.0e-3;
        let max_tau_m = f64::from(s2b.max_tau_magnet_ms) * 1.0e-3;
        let min_z = f64::from(s2b.min_z_nominal_mohm) * 1.0e-3;
        let max_z = f64::from(s2b.max_z_nominal_mohm) * 1.0e-3;
        let min_alpha = f64::from(s2b.min_alpha_t_20c_ppm) * 1.0e-6;
        let max_alpha = f64::from(s2b.max_alpha_t_20c_ppm) * 1.0e-6;

        let mut seen_pb_ch = HashSet::new();
        for (idx, (spk, exp_ch)) in ts.speakers.iter().zip(s2b.speaker_channels).enumerate() {
            if spk.is_chan != exp_ch.is_chan
                || spk.vs_chan != exp_ch.vs_chan
                || spk.playback_chan != exp_ch.playback_chan
            {
                return Err(format!(
                    "thermal_sense speakers[{idx}] channels (is={}, vs={}, pb={}) != compiled ({}, {}, {}) for '{}'",
                    spk.is_chan,
                    spk.vs_chan,
                    spk.playback_chan,
                    exp_ch.is_chan,
                    exp_ch.vs_chan,
                    exp_ch.playback_chan,
                    b.id
                ));
            }
            if !seen_pb_ch.insert(spk.playback_chan) {
                return Err(format!(
                    "thermal_sense speakers[{idx}] duplicate playback_chan {} for '{}'",
                    spk.playback_chan, b.id
                ));
            }
            if (spk.is_scale_a - exact_is_a).abs() > 1.0e-3 {
                return Err(format!(
                    "thermal_sense speakers[{idx}].is_scale_a {} A != compiled {exact_is_a} A for '{}'",
                    spk.is_scale_a, b.id
                ));
            }
            if (spk.vs_scale_v - exact_vs_v).abs() > 1.0e-3 {
                return Err(format!(
                    "thermal_sense speakers[{idx}].vs_scale_v {} V != compiled {exact_vs_v} V for '{}'",
                    spk.vs_scale_v, b.id
                ));
            }
            if !(min_tr_c..=max_tr_c).contains(&spk.tr_coil_k_per_w) {
                return Err(format!(
                    "thermal_sense speakers[{idx}].tr_coil_k_per_w {} outside compiled {min_tr_c}..={max_tr_c} for '{}'",
                    spk.tr_coil_k_per_w, b.id
                ));
            }
            if !(min_tr_m..=max_tr_m).contains(&spk.tr_magnet_k_per_w) {
                return Err(format!(
                    "thermal_sense speakers[{idx}].tr_magnet_k_per_w {} outside compiled {min_tr_m}..={max_tr_m} for '{}'",
                    spk.tr_magnet_k_per_w, b.id
                ));
            }
            if !(min_tau_c..=max_tau_c).contains(&spk.tau_coil_s) {
                return Err(format!(
                    "thermal_sense speakers[{idx}].tau_coil_s {} outside compiled {min_tau_c}..={max_tau_c} for '{}'",
                    spk.tau_coil_s, b.id
                ));
            }
            if !(min_tau_m..=max_tau_m).contains(&spk.tau_magnet_s) {
                return Err(format!(
                    "thermal_sense speakers[{idx}].tau_magnet_s {} outside compiled {min_tau_m}..={max_tau_m} for '{}'",
                    spk.tau_magnet_s, b.id
                ));
            }
            if !(min_z..=max_z).contains(&spk.z_nominal_ohm) {
                return Err(format!(
                    "thermal_sense speakers[{idx}].z_nominal_ohm {} outside compiled {min_z}..={max_z} for '{}'",
                    spk.z_nominal_ohm, b.id
                ));
            }
            if !(min_alpha..=max_alpha).contains(&spk.alpha_t_20c) {
                return Err(format!(
                    "thermal_sense speakers[{idx}].alpha_t_20c {} outside compiled {min_alpha}..={max_alpha} for '{}'",
                    spk.alpha_t_20c, b.id
                ));
            }
            if spk.t_limit_c > max_limit_c {
                return Err(format!(
                    "thermal_sense speakers[{idx}].t_limit_c {} C exceeds compiled max {max_limit_c} C for '{}'",
                    spk.t_limit_c, b.id
                ));
            }
            if spk.t_headroom_c < min_headroom_c {
                return Err(format!(
                    "thermal_sense speakers[{idx}].t_headroom_c {} C below compiled min {min_headroom_c} C for '{}'",
                    spk.t_headroom_c, b.id
                ));
            }
        }
        Ok(())
    }

    fn validate_against_bounds(&self, b: &KnownModelBounds) -> Result<(), String> {
        if self.ceiling_cdb > b.max_ceiling_cdb {
            return Err(format!(
                "ceiling_db {} cdB exceeds compiled max {} cdB for '{}'",
                self.ceiling_cdb, b.max_ceiling_cdb, b.id
            ));
        }
        if self.sample_rate_hz != b.sample_rate_hz
            || self.channels != b.channels
            || self.period_frames != b.period_frames
            || self.hw_buffer_frames != b.hw_buffer_frames
            || self.dc_blocker_hz != b.dc_blocker_hz
            || self.idle_release_ms != b.idle_release_ms
        {
            return Err(format!(
                "limiter geometry/timings do not match compiled bounds for '{}'",
                b.id
            ));
        }
        if self.ceiling_cdb > STAGE1_MAX_UNPROTECTED_CEILING_CDB {
            if self.ceiling_cdb > b.stage2a.max_stage2a_ceiling_cdb {
                return Err(format!(
                    "ceiling_db {} cdB exceeds compiled Stage 2a cap {} cdB for '{}'",
                    self.ceiling_cdb, b.stage2a.max_stage2a_ceiling_cdb, b.id
                ));
            }
            let prot = self.protection.as_ref().ok_or_else(|| {
                format!(
                    "ceiling_db {} cdB exceeds Stage 1 limit ({STAGE1_MAX_UNPROTECTED_CEILING_CDB} cdB) and requires Stage 2a protection for '{}'",
                    self.ceiling_cdb, b.id
                )
            })?;
            self.validate_protection_against_bounds(prot, b)?;
        } else if let Some(prot) = &self.protection {
            self.validate_protection_against_bounds(prot, b)?;
        }
        if let Some(ts) = &self.thermal_sense {
            let prot = self.protection.as_ref().ok_or_else(|| {
                format!(
                    "thermal_sense requires Stage 2a protection to be present as the floor for '{}'",
                    b.id
                )
            })?;
            self.validate_thermal_sense_against_bounds(ts, prot, b)?;
        }
        Ok(())
    }
}

fn parse_protection_config(v: &JsonValue) -> Result<ProtectionConfig, String> {
    v.require_known_fields(SIGNAL_PATH_PROTECTION_FIELDS, "limiter.protection")?;
    Ok(ProtectionConfig {
        excursion_hp_hz: v.get_u32("excursion_hp_hz")?,
        rms_ceiling_cdb: v.get_cdb_str_or_num("rms_ceiling_db")?,
        thermal_tau_ms: v.get_u32("thermal_tau_ms")?,
        lookahead_frames: v.get_u32("lookahead_frames")? as usize,
        lookahead_release_ms: v.get_u32("lookahead_release_ms")?,
        verifier_headroom_cdb: v.get_cdb_str_or_num("verifier_headroom_db")?,
        sub_hp_ceiling_cdb: v.get_cdb_str_or_num("sub_hp_ceiling_db")?,
    })
}

fn parse_thermal_sense_config(v: &JsonValue) -> Result<ThermalSenseConfig, String> {
    v.require_known_fields(SIGNAL_PATH_THERMAL_SENSE_FIELDS, "limiter.thermal_sense")?;
    let spk_items = v.get_array("speakers")?;
    if spk_items.is_empty() || spk_items.len() > MAX_SENSE_SPEAKERS {
        return Err(format!(
            "limiter.thermal_sense.speakers count {} outside 1..={MAX_SENSE_SPEAKERS}",
            spk_items.len()
        ));
    }
    let mut speakers = Vec::with_capacity(spk_items.len());
    for (idx, item) in spk_items.iter().enumerate() {
        let ctx = format!("limiter.thermal_sense.speakers[{idx}]");
        item.require_known_fields(SIGNAL_PATH_THERMAL_SPEAKER_FIELDS, &ctx)?;
        speakers.push(SpeakerThermalParams {
            tr_coil_k_per_w: item
                .get_decimal_f64("tr_coil_k_per_w")
                .map_err(|e| format!("{ctx}: {e}"))?,
            tr_magnet_k_per_w: item
                .get_decimal_f64("tr_magnet_k_per_w")
                .map_err(|e| format!("{ctx}: {e}"))?,
            tau_coil_s: item
                .get_decimal_f64("tau_coil_s")
                .map_err(|e| format!("{ctx}: {e}"))?,
            tau_magnet_s: item
                .get_decimal_f64("tau_magnet_s")
                .map_err(|e| format!("{ctx}: {e}"))?,
            t_limit_c: item
                .get_decimal_f64("t_limit_c")
                .map_err(|e| format!("{ctx}: {e}"))?,
            t_headroom_c: item
                .get_decimal_f64("t_headroom_c")
                .map_err(|e| format!("{ctx}: {e}"))?,
            z_nominal_ohm: item
                .get_decimal_f64("z_nominal_ohm")
                .map_err(|e| format!("{ctx}: {e}"))?,
            alpha_t_20c: item
                .get_decimal_f64("alpha_t_20c")
                .map_err(|e| format!("{ctx}: {e}"))?,
            is_scale_a: item
                .get_decimal_f64("is_scale_a")
                .map_err(|e| format!("{ctx}: {e}"))?,
            vs_scale_v: item
                .get_decimal_f64("vs_scale_v")
                .map_err(|e| format!("{ctx}: {e}"))?,
            is_chan: item
                .get_u32("is_chan")
                .map_err(|e| format!("{ctx}: {e}"))? as usize,
            vs_chan: item
                .get_u32("vs_chan")
                .map_err(|e| format!("{ctx}: {e}"))? as usize,
            playback_chan: item
                .get_u32("playback_chan")
                .map_err(|e| format!("{ctx}: {e}"))? as usize,
        });
    }
    Ok(ThermalSenseConfig {
        sense_pcm_device: v.get_u32("sense_pcm_device")?,
        sense_channels: v.get_u32("sense_channels")? as usize,
        max_rms_cdb: v.get_cdb_str_or_num("max_rms_db")?,
        t_ambient_c: v.get_decimal_f64("t_ambient_c")?,
        t_hysteresis_c: v.get_decimal_f64("t_hysteresis_c")?,
        sense_hp_hz: v.get_u32("sense_hp_hz")?,
        min_sense_current_a: v.get_decimal_f64("min_sense_current_a")?,
        r_tolerance_margin_c: v.get_decimal_f64("r_tolerance_margin_c")?,
        r_min_ratio: v.get_decimal_f64("r_min_ratio")?,
        r_max_ratio: v.get_decimal_f64("r_max_ratio")?,
        expected_v_full_scale_v: v.get_decimal_f64("expected_v_full_scale_v")?,
        v_match_min_ratio: v.get_decimal_f64("v_match_min_ratio")?,
        v_match_max_ratio: v.get_decimal_f64("v_match_max_ratio")?,
        max_sense_stall_periods: v.get_u32("max_sense_stall_periods")?,
        speakers,
    })
}

fn parse_dsp_config(v: &JsonValue) -> Result<DspConfig, String> {
    v.require_known_fields(SIGNAL_PATH_DSP_FIELDS, "limiter.dsp")?;
    let excursion_hp_hz = v.get_opt_u32("excursion_hp_hz")?;

    let eq = match v.get_opt("eq")? {
        None => Vec::new(),
        Some(arr_val) => {
            let items = arr_val
                .as_array()
                .map_err(|e| format!("limiter.dsp.eq: {e}"))?;
            if items.is_empty() {
                return Err("limiter.dsp.eq: must not be empty when present".into());
            }
            if items.len() > MAX_EQ_BANDS {
                return Err(format!(
                    "limiter.dsp.eq: {} bands exceeds MAX_EQ_BANDS ({MAX_EQ_BANDS})",
                    items.len()
                ));
            }
            let mut bands = Vec::with_capacity(items.len());
            for (idx, item) in items.iter().enumerate() {
                let ctx = format!("limiter.dsp.eq[{idx}]");
                item.require_known_fields(SIGNAL_PATH_EQ_BAND_FIELDS, &ctx)?;
                let kind_str = item.get_str("kind").map_err(|e| format!("{ctx}: {e}"))?;
                let kind = EqBandKind::from_json_name(kind_str)
                    .ok_or_else(|| format!("{ctx}: unsupported eq kind '{kind_str}'"))?;
                let freq_hz = item
                    .get_decimal_f64("freq_hz")
                    .map_err(|e| format!("{ctx}: {e}"))?;
                let q = item
                    .get_decimal_f64("q")
                    .map_err(|e| format!("{ctx}: {e}"))?;
                let gain_db = if kind.uses_gain() {
                    item.get_decimal_f64("gain_db")
                        .map_err(|e| format!("{ctx}: {e}"))?
                } else {
                    item.get_opt_decimal_f64("gain_db")
                        .map_err(|e| format!("{ctx}: {e}"))?
                        .unwrap_or(0.0)
                };
                bands.push(EqBandConfig {
                    kind,
                    freq_hz,
                    q,
                    gain_db,
                });
            }
            bands
        }
    };

    let envelope = match v.get_opt("envelope")? {
        None => None,
        Some(env_val) => {
            env_val.require_known_fields(SIGNAL_PATH_ENVELOPE_FIELDS, "limiter.dsp.envelope")?;
            Some(EnvelopeConfig {
                peak_threshold_cdb: env_val.get_cdb_str_or_num("peak_threshold_db")?,
                attack_ms: env_val.get_u32("attack_ms")?,
                release_ms: env_val.get_u32("release_ms")?,
                rms_target_cdb: env_val.get_cdb_str_or_num("rms_target_db")?,
                rms_window_ms: env_val.get_u32("rms_window_ms")?,
            })
        }
    };

    let dsp = DspConfig {
        excursion_hp_hz,
        eq,
        envelope,
    };
    if dsp.is_empty() {
        return Err(
            "limiter.dsp: must specify at least one of excursion_hp_hz, eq, or envelope".into(),
        );
    }
    Ok(dsp)
}

#[derive(Debug, Clone, PartialEq)]
pub struct SignalPathProfile {
    pub id: String,
    pub compatibles: Vec<String>,
    pub model_name: String,
    pub kernel_guard: SignalPathGuardConfig,
    pub limiter: SignalPathLimiterParams,
}

impl SignalPathProfile {
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        if src.len() > MAX_PROFILE_BYTES {
            return Err(format!("profile exceeds {MAX_PROFILE_BYTES} bytes"));
        }
        Self::from_json_value(&json::parse(src).map_err(|e| e.to_string())?)
    }

    pub fn from_json_file(path: &Path) -> Result<Self, String> {
        let bytes = read_regular_file_bounded(path, MAX_PROFILE_BYTES)?;
        let text =
            String::from_utf8(bytes).map_err(|_| format!("{} not UTF-8", path.display()))?;
        Self::from_json_str(&text).map_err(|e| format!("invalid profile {}: {e}", path.display()))
    }

    fn from_json_value_with_bounds(
        v: &JsonValue,
        bounds_override: Option<&KnownModelBounds>,
    ) -> Result<Self, String> {
        v.require_known_fields(SIGNAL_PATH_TOP_FIELDS, "profile")?;
        let compatibles = parse_str_array(v, "compatibles")?;
        let kg = v.get("kernel_guard")?;
        kg.require_known_fields(SIGNAL_PATH_GUARD_FIELDS, "kernel_guard")?;
        let volume_controls = parse_str_array(kg, "volume_controls")?;
        let amp_gain_controls = parse_str_array(kg, "amp_gain_controls")?;
        let sense_switches = parse_str_array(kg, "sense_switches")?;
        let lim = v.get("limiter")?;
        lim.require_known_fields(SIGNAL_PATH_LIMITER_FIELDS, "limiter")?;
        let dsp = match lim.get_opt("dsp")? {
            Some(dsp_val) => Some(parse_dsp_config(dsp_val)?),
            None => None,
        };
        let protection = match lim.get_opt("protection")? {
            Some(prot_val) => Some(parse_protection_config(prot_val)?),
            None => None,
        };
        let thermal_sense = match lim.get_opt("thermal_sense")? {
            Some(ts_val) => Some(parse_thermal_sense_config(ts_val)?),
            None => None,
        };

        let profile = Self {
            id: v.get_str("id")?.to_string(),
            compatibles,
            model_name: v.get_str("model_name")?.to_string(),
            kernel_guard: SignalPathGuardConfig {
                kind: kg.get_str("kind")?.to_string(),
                hw_card_id: kg.get_str("hw_card_id")?.to_string(),
                hw_playback_device: kg.get_u32("hw_playback_device")?,
                loopback_card_id: kg.get_str("loopback_card_id")?.to_string(),
                loopback_capture_device: kg.get_u32("loopback_capture_device")?,
                interface_control: kg.get_str("interface_control")?.to_string(),
                interface_value: kg.get_str("interface_value")?.to_string(),
                lease_control: kg.get_str("lease_control")?.to_string(),
                sleeps_control: kg.get_str("sleeps_control")?.to_string(),
                lease_ms: kg.get_u32("lease_ms")?,
                refresh_interval_ms: kg.get_u32("refresh_interval_ms")?,
                route_control: kg.get_str("route_control")?.to_string(),
                route_value: kg.get_str("route_value")?.to_string(),
                crossover_control: kg.get_str("crossover_control")?.to_string(),
                speaker_switch: kg.get_str("speaker_switch")?.to_string(),
                volume_controls,
                amp_gain_controls,
                sense_switches,
            },
            limiter: SignalPathLimiterParams {
                sample_rate_hz: lim.get_u32("sample_rate_hz")?,
                channels: lim.get_u32("channels")? as usize,
                period_frames: lim.get_u32("period_frames")? as usize,
                hw_buffer_frames: lim.get_u32("hw_buffer_frames")? as usize,
                ceiling_cdb: lim.get_cdb_str_or_num("ceiling_db")?,
                dc_blocker_hz: lim.get_u32("dc_blocker_hz")?,
                idle_release_ms: lim.get_u32("idle_release_ms")?,
                dsp,
                protection,
                thermal_sense,
            },
        };
        match bounds_override {
            Some(bounds) => profile.validate_with_bounds(bounds)?,
            None => profile.validate()?,
        }
        Ok(profile)
    }

    fn from_json_value(v: &JsonValue) -> Result<Self, String> {
        Self::from_json_value_with_bounds(v, None)
    }

    #[cfg(test)]
    pub(crate) fn from_json_str_with_bounds(
        src: &str,
        bounds: &KnownModelBounds,
    ) -> Result<Self, String> {
        if src.len() > MAX_PROFILE_BYTES {
            return Err(format!("profile exceeds {MAX_PROFILE_BYTES} bytes"));
        }
        Self::from_json_value_with_bounds(
            &json::parse(src).map_err(|e| e.to_string())?,
            Some(bounds),
        )
    }

    pub fn validate(&self) -> Result<(), String> {
        let bounds = known_model_bounds(&self.id).ok_or_else(|| {
            format!(
                "unknown model profile id '{}' (not in compiled-in safety bounds)",
                self.id
            )
        })?;
        self.validate_with_bounds(bounds)
    }

    pub fn validate_with_bounds(&self, bounds: &KnownModelBounds) -> Result<(), String> {
        if self.id.is_empty()
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err(format!("invalid profile id '{}'", self.id));
        }
        if self.id != bounds.id {
            return Err(format!(
                "profile id '{}' does not match bounds '{}'",
                self.id, bounds.id
            ));
        }
        if self.model_name.is_empty()
            || self.compatibles.is_empty()
            || self.compatibles.iter().any(|c| c.is_empty())
        {
            return Err("invalid model_name or compatibles".into());
        }
        if self.compatibles.len() != 1 || self.compatibles[0] != bounds.exact_compatible {
            return Err(format!(
                "profile '{}' compatibles {:?} must equal exact [\"{}\"]",
                self.id, self.compatibles, bounds.exact_compatible
            ));
        }

        self.kernel_guard.validate()?;
        self.limiter.validate()?;
        self.kernel_guard.validate_against_bounds(bounds)?;
        self.limiter.validate_against_bounds(bounds)?;

        if let Some(prot) = &self.limiter.protection {
            if prot.lookahead_frames >= self.limiter.period_frames {
                return Err(format!(
                    "protection lookahead_frames {} must be strictly less than period_frames {}",
                    prot.lookahead_frames, self.limiter.period_frames
                ));
            }
        }

        // Defense-in-depth timing cross-check: period must fit well inside refresh, and
        // hardware DMA buffer must fit strictly inside the lease duration.
        let period_ms_num = (self.limiter.period_frames as u64).saturating_mul(1000);
        let refresh_frames =
            u64::from(self.limiter.sample_rate_hz).saturating_mul(u64::from(self.kernel_guard.refresh_interval_ms));
        if period_ms_num >= refresh_frames {
            return Err("period duration must be strictly less than refresh_interval_ms".into());
        }
        let buf_ms_num = (self.limiter.hw_buffer_frames as u64).saturating_mul(1000);
        let lease_frames =
            u64::from(self.limiter.sample_rate_hz).saturating_mul(u64::from(self.kernel_guard.lease_ms));
        if buf_ms_num >= lease_frames {
            return Err("hw_buffer_frames duration must be strictly less than lease_ms".into());
        }

        Ok(())
    }

    pub fn to_limiter_config(&self) -> Result<LimiterConfig, LimiterError> {
        self.limiter.to_limiter_config()
    }
}

fn biquad_mag_sq(c: &BiquadCoeffs, sample_rate_hz: u32, freq_hz: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * freq_hz / f64::from(sample_rate_hz);
    let cw = w.cos();
    let sw = w.sin();
    let c2w = (2.0 * w).cos();
    let s2w = (2.0 * w).sin();
    let nr = c.b0 + c.b1 * cw + c.b2 * c2w;
    let ni = -(c.b1 * sw + c.b2 * s2w);
    let dr = 1.0 + c.a1 * cw + c.a2 * c2w;
    let di = -(c.a1 * sw + c.a2 * s2w);
    (nr * nr + ni * ni) / (dr * dr + di * di).max(1.0e-30)
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const O_NOFOLLOW_FLAG: i32 = 0o400_000;
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const O_NOFOLLOW_FLAG: i32 = 0o100_000;
#[cfg(target_os = "macos")]
const O_NOFOLLOW_FLAG: i32 = 0x0100;

#[cfg(target_os = "linux")]
const O_NONBLOCK_FLAG: i32 = 0o4000;
#[cfg(target_os = "macos")]
const O_NONBLOCK_FLAG: i32 = 0x0004;

#[cfg(all(
    unix,
    not(any(
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
        target_os = "macos"
    ))
))]
compile_error!("O_NOFOLLOW_FLAG / O_NONBLOCK_FLAG must be defined for this Unix target");

/// Read a regular file with symlink/FIFO rejection (`symlink_metadata` + `O_NOFOLLOW | O_NONBLOCK`)
/// and strict byte cap.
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
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(O_NOFOLLOW_FLAG | O_NONBLOCK_FLAG);
    }
    let file = opts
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
        Ok(m) if m.file_type().is_symlink() => {
            Err(format!("refusing symlink dir {}", p.display()))
        }
        Ok(m) if m.file_type().is_dir() => {
            dirs.push(p);
            Ok(())
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("stat {}: {e}", p.display())),
    }
}

pub fn default_profile_dirs() -> Result<Vec<PathBuf>, String> {
    collect_default_profile_dirs(Path::new(DEFAULT_VARIANTS_ROOT))
}

pub fn collect_default_profile_dirs(variants_root: &Path) -> Result<Vec<PathBuf>, String> {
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
                {
                    if let Some(n) = e.file_name().to_str() {
                        vnames.push((n.to_string(), p.join("audio-dsp")));
                    }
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
    Ok(dirs)
}

pub fn load_profiles_from_dirs(
    dirs: &[PathBuf],
    require_exist: bool,
) -> Result<Vec<SignalPathProfile>, String> {
    let (mut profiles, mut seen) = (Vec::new(), HashSet::new());
    for dir in dirs {
        let meta = match fs::symlink_metadata(dir) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound && !require_exist => continue,
            Err(e) => return Err(format!("dir {}: {e}", dir.display())),
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(format!(
                "refusing non-directory or symlink {}",
                dir.display()
            ));
        }
        let mut paths = Vec::new();
        for e in fs::read_dir(dir).map_err(|e| format!("list {}: {e}", dir.display()))? {
            let p = e
                .map_err(|e| format!("read {}: {e}", dir.display()))?
                .path();
            if p.extension().and_then(|s| s.to_str()) == Some("json") {
                paths.push(p);
            }
        }
        paths.sort();
        for p in paths {
            let loaded = SignalPathProfile::from_json_file(&p)?;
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

pub fn load_profiles(override_dir: Option<&Path>) -> Result<Vec<SignalPathProfile>, String> {
    match override_dir {
        Some(dir) => load_profiles_from_dirs(&[dir.to_path_buf()], true),
        None => load_profiles_from_dirs(&default_profile_dirs()?, false),
    }
}

/// Parse NUL-delimited Device Tree `compatible` bytes; rejects invalid UTF-8 or empty entries.
pub fn parse_dt_compatible_bytes(bytes: &[u8]) -> Result<Vec<String>, String> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    let body = bytes.strip_suffix(b"\0").unwrap_or(bytes);
    let mut out = Vec::new();
    for part in body.split(|&b| b == 0) {
        let s =
            std::str::from_utf8(part).map_err(|_| "invalid UTF-8 in DT compatible".to_string())?;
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

/// Read machine identifiers from DT and DMI; fails non-zero on any read error other than
/// `NotFound`, oversized/malformed content, or if neither source yields an ID.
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
    if ids.is_empty() {
        Err(format!(
            "could not read machine identity from {} or {}",
            dt_path.display(),
            dmi_path.display()
        ))
    } else {
        Ok(ids)
    }
}

pub fn read_system_machine_ids() -> Result<Vec<String>, String> {
    read_machine_ids_from(
        Path::new(SYSFS_DT_COMPATIBLE),
        Path::new(SYSFS_DMI_PRODUCT_NAME),
    )
}

/// Select the unique profile claiming this machine across ALL its identifiers.
pub fn match_profile<'a>(
    profiles: &'a [SignalPathProfile],
    machine_ids: &[String],
) -> Result<Option<&'a SignalPathProfile>, String> {
    let hits: Vec<&SignalPathProfile> = profiles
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

#[cfg(test)]
mod tests {
    use super::*;

    fn profile_json_with_dsp(dsp_field: &str) -> String {
        format!(
            r#"{{
  "id": "j313",
  "compatibles": ["apple,j313"],
  "model_name": "MacBook Air (M1, 2020)",
  "kernel_guard": {{
    "kind": "alsa_signal_path_lease",
    "hw_card_id": "AppleJ313",
    "hw_playback_device": 1,
    "loopback_card_id": "RougeSpkLoop",
    "loopback_capture_device": 1,
    "interface_control": "Speaker Protection Interface",
    "interface_value": "Speaker Protection",
    "lease_control": "Speaker Protection",
    "sleeps_control": "Speaker Protection Sleeps",
    "lease_ms": 100,
    "refresh_interval_ms": 30,
    "route_control": "Speaker Playback Mux",
    "route_value": "Secondary",
    "crossover_control": "Speaker Protection Crossover",
    "speaker_switch": "Speaker Switch",
    "volume_controls": [
      "Left Speaker Playback Volume",
      "Right Speaker Playback Volume"
    ],
    "amp_gain_controls": [
      "Left Amp Gain Volume",
      "Right Amp Gain Volume"
    ],
    "sense_switches": [
      "Left ISENSE Switch",
      "Left VSENSE Switch",
      "Right ISENSE Switch",
      "Right VSENSE Switch"
    ]
  }},
  "limiter": {{
    "sample_rate_hz": 48000,
    "channels": 2,
    "period_frames": 256,
    "hw_buffer_frames": 2048,
    "ceiling_db": "-30.00",
    "dc_blocker_hz": 20,
    "idle_release_ms": 500{dsp_field}
  }}
}}"#
        )
    }

    #[test]
    fn parses_profile_without_dsp_as_none() {
        let p = SignalPathProfile::from_json_str(&profile_json_with_dsp("")).expect("parse");
        assert!(p.limiter.dsp.is_none());
        let lcfg = p.to_limiter_config().expect("limiter config");
        assert!(lcfg.dsp.is_none());
    }

    #[test]
    fn parses_valid_full_dsp_profile() {
        let dsp = r#",
    "dsp": {
      "excursion_hp_hz": 120,
      "eq": [
        {"kind": "low_shelf", "freq_hz": 180.0, "q": 0.7071, "gain_db": -3.5},
        {"kind": "peaking", "freq_hz": 420, "q": 1.4, "gain_db": -2.25},
        {"kind": "peaking", "freq_hz": 1250.5, "q": 2.0, "gain_db": 3.0},
        {"kind": "high_shelf", "freq_hz": 6500.0, "q": 0.7071, "gain_db": 2.0},
        {"kind": "high_pass", "freq_hz": 80.0, "q": 0.7071},
        {"kind": "low_pass", "freq_hz": 18000.0, "q": 0.7071, "gain_db": 0}
      ],
      "envelope": {
        "peak_threshold_db": "-31.00",
        "attack_ms": 2,
        "release_ms": 80,
        "rms_target_db": "-34.50",
        "rms_window_ms": 3000
      }
    }"#;
        let p = SignalPathProfile::from_json_str(&profile_json_with_dsp(dsp)).expect("parse");
        let parsed_dsp = p.limiter.dsp.as_ref().expect("dsp present");
        assert_eq!(parsed_dsp.excursion_hp_hz, Some(120));
        assert_eq!(parsed_dsp.eq.len(), 6);
        assert_eq!(parsed_dsp.eq[0].kind, EqBandKind::LowShelf);
        assert_eq!(parsed_dsp.eq[4].kind, EqBandKind::HighPass);
        assert_eq!(parsed_dsp.eq[4].gain_db, 0.0);
        let env = parsed_dsp.envelope.expect("envelope present");
        assert_eq!(env.peak_threshold_cdb, -3100);
        assert_eq!(env.attack_ms, 2);
        assert_eq!(env.release_ms, 80);
        assert_eq!(env.rms_target_cdb, -3450);
        assert_eq!(env.rms_window_ms, 3000);
        let _ = p.to_limiter_config().expect("valid limiter config");
    }

    #[test]
    fn refuses_every_invalid_dsp_json_fail_closed() {
        let nine_bands = [
            r#"{"kind": "peaking", "freq_hz": 1000, "q": 1.0, "gain_db": 0}"#;
            MAX_EQ_BANDS + 1
        ]
        .join(",");
        let nine_bands_dsp = format!(r#", "dsp": {{"eq": [{nine_bands}]}}"#);

        let bad_cases: &[(&str, &str)] = &[
            ("dsp null", r#", "dsp": null"#),
            ("empty dsp object", r#", "dsp": {}"#),
            ("explicit empty eq array", r#", "dsp": {"excursion_hp_hz": 120, "eq": []}"#),
            ("unknown dsp key", r#", "dsp": {"bogus": 1}"#),
            ("excursion_hp_hz too low", r#", "dsp": {"excursion_hp_hz": 19}"#),
            ("excursion_hp_hz too high", r#", "dsp": {"excursion_hp_hz": 501}"#),
            ("excursion_hp_hz float", r#", "dsp": {"excursion_hp_hz": 120.5}"#),
            ("unknown eq kind", r#", "dsp": {"eq": [{"kind": "notch", "freq_hz": 1000, "q": 1.0, "gain_db": 0}]}"#),
            ("unknown eq field", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 1000, "q": 1.0, "gain_db": 0, "extra": 1}]}"#),
            ("eq freq string refused", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": "1000", "q": 1.0, "gain_db": 0}]}"#),
            ("eq q string refused", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 1000, "q": "1.0", "gain_db": 0}]}"#),
            ("eq gain_db string refused", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 1000, "q": 1.0, "gain_db": "0"}]}"#),
            ("eq freq too low", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 9.5, "q": 1.0, "gain_db": 0}]}"#),
            ("eq freq above 0.45*fs", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 21601, "q": 1.0, "gain_db": 0}]}"#),
            ("eq freq scientific notation", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 1e3, "q": 1.0, "gain_db": 0}]}"#),
            ("eq freq NaN string", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": "NaN", "q": 1.0, "gain_db": 0}]}"#),
            ("eq q too low", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 1000, "q": 0.05, "gain_db": 0}]}"#),
            ("eq q too high", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 1000, "q": 20.5, "gain_db": 0}]}"#),
            ("low_shelf q above 1.0", r#", "dsp": {"eq": [{"kind": "low_shelf", "freq_hz": 200, "q": 1.01, "gain_db": 2.0}]}"#),
            ("high_pass q above 1.0", r#", "dsp": {"eq": [{"kind": "high_pass", "freq_hz": 120, "q": 1.5}]}"#),
            ("eq gain too low", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 1000, "q": 1.0, "gain_db": -18.5}]}"#),
            ("eq gain too high", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 1000, "q": 1.0, "gain_db": 12.5}]}"#),
            ("eq total boost above 12 dB", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 500, "q": 1.0, "gain_db": 7.0}, {"kind": "peaking", "freq_hz": 2000, "q": 1.0, "gain_db": 6.0}]}"#),
            ("peaking missing gain_db", r#", "dsp": {"eq": [{"kind": "peaking", "freq_hz": 1000, "q": 1.0}]}"#),
            ("high_pass non-zero gain", r#", "dsp": {"eq": [{"kind": "high_pass", "freq_hz": 120, "q": 0.707, "gain_db": 2.0}]}"#),
            ("low_pass non-zero gain", r#", "dsp": {"eq": [{"kind": "low_pass", "freq_hz": 10000, "q": 0.707, "gain_db": -1.0}]}"#),
            ("envelope unknown field", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 2, "release_ms": 80, "rms_target_db": "-34.00", "rms_window_ms": 3000, "extra": 1}}"#),
            ("peak_threshold above ceiling", r#", "dsp": {"envelope": {"peak_threshold_db": "-29.99", "attack_ms": 2, "release_ms": 80, "rms_target_db": "-34.00", "rms_window_ms": 3000}}"#),
            ("rms_target above ceiling", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 2, "release_ms": 80, "rms_target_db": "-29.00", "rms_window_ms": 3000}}"#),
            ("rms_target above peak_threshold", r#", "dsp": {"envelope": {"peak_threshold_db": "-34.00", "attack_ms": 2, "release_ms": 80, "rms_target_db": "-31.00", "rms_window_ms": 3000}}"#),
            ("attack_ms exceeds release_ms", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 20, "release_ms": 15, "rms_target_db": "-34.00", "rms_window_ms": 3000}}"#),
            ("attack_ms 0", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 0, "release_ms": 80, "rms_target_db": "-34.00", "rms_window_ms": 3000}}"#),
            ("attack_ms 51", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 51, "release_ms": 80, "rms_target_db": "-34.00", "rms_window_ms": 3000}}"#),
            ("release_ms 9", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 2, "release_ms": 9, "rms_target_db": "-34.00", "rms_window_ms": 3000}}"#),
            ("release_ms 1001", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 2, "release_ms": 1001, "rms_target_db": "-34.00", "rms_window_ms": 3000}}"#),
            ("rms_window_ms 499", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 2, "release_ms": 80, "rms_target_db": "-34.00", "rms_window_ms": 499}}"#),
            ("rms_window_ms 30001", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 2, "release_ms": 80, "rms_target_db": "-34.00", "rms_window_ms": 30001}}"#),
            ("missing envelope field", r#", "dsp": {"envelope": {"peak_threshold_db": "-31.00", "attack_ms": 2, "release_ms": 80, "rms_target_db": "-34.00"}}"#),
            ("more than 8 eq bands", nine_bands_dsp.as_str()),
        ];

        for &(label, dsp_snippet) in bad_cases {
            let json = profile_json_with_dsp(dsp_snippet);
            assert!(
                SignalPathProfile::from_json_str(&json).is_err(),
                "must fail closed on {label}"
            );
        }
    }

    fn profile_json_with_ceiling_and_extra(ceiling_db: &str, extra_fields: &str) -> String {
        format!(
            r#"{{
  "id": "j313",
  "compatibles": ["apple,j313"],
  "model_name": "MacBook Air (M1, 2020)",
  "kernel_guard": {{
    "kind": "alsa_signal_path_lease",
    "hw_card_id": "AppleJ313",
    "hw_playback_device": 1,
    "loopback_card_id": "RougeSpkLoop",
    "loopback_capture_device": 1,
    "interface_control": "Speaker Protection Interface",
    "interface_value": "Speaker Protection",
    "lease_control": "Speaker Protection",
    "sleeps_control": "Speaker Protection Sleeps",
    "lease_ms": 100,
    "refresh_interval_ms": 30,
    "route_control": "Speaker Playback Mux",
    "route_value": "Secondary",
    "crossover_control": "Speaker Protection Crossover",
    "speaker_switch": "Speaker Switch",
    "volume_controls": [
      "Left Speaker Playback Volume",
      "Right Speaker Playback Volume"
    ],
    "amp_gain_controls": [
      "Left Amp Gain Volume",
      "Right Amp Gain Volume"
    ],
    "sense_switches": [
      "Left ISENSE Switch",
      "Left VSENSE Switch",
      "Right ISENSE Switch",
      "Right VSENSE Switch"
    ]
  }},
  "limiter": {{
    "sample_rate_hz": 48000,
    "channels": 2,
    "period_frames": 256,
    "hw_buffer_frames": 2048,
    "ceiling_db": "{ceiling_db}",
    "dc_blocker_hz": 20,
    "idle_release_ms": 500{extra_fields}
  }}
}}"#
        )
    }

    #[test]
    fn stage2a_protection_is_compulsory_above_minus_30_db_and_caps_j313_at_minus_15_peak_minus_18_rms() {
        // 1. Shipped compiled bounds STILL strictly cap j313 at -30.00 dBFS!
        assert_eq!(J313_MODEL_BOUNDS.max_ceiling_cdb, -3000);
        assert_eq!(J313_MODEL_BOUNDS.stage2a.max_stage2a_ceiling_cdb, -1500);
        assert_eq!(J313_MODEL_BOUNDS.stage2a.max_rms_cdb, -1800);
        assert_eq!(J313_MODEL_BOUNDS.stage2a.min_excursion_hp_hz, 150);

        let valid_stage2a_block = r#",
    "protection": {
      "excursion_hp_hz": 150,
      "rms_ceiling_db": "-18.00",
      "thermal_tau_ms": 3000,
      "lookahead_frames": 96,
      "lookahead_release_ms": 60,
      "verifier_headroom_db": "0.50",
      "sub_hp_ceiling_db": "-22.00"
    }"#;
        let louder_json = profile_json_with_ceiling_and_extra("-15.00", valid_stage2a_block);
        assert!(
            SignalPathProfile::from_json_str(&louder_json).is_err(),
            "shipped J313_MODEL_BOUNDS must still refuse -15.00 dBFS until owner approval"
        );

        // 2. Opt-in Stage 2a protection at -30.00 dBFS is accepted by shipped J313_MODEL_BOUNDS.
        let opt_in_30 = r#",
    "protection": {
      "excursion_hp_hz": 150,
      "rms_ceiling_db": "-33.00",
      "thermal_tau_ms": 3000,
      "lookahead_frames": 96,
      "lookahead_release_ms": 60,
      "verifier_headroom_db": "0.50",
      "sub_hp_ceiling_db": "-37.00"
    }"#;
        let p30 = SignalPathProfile::from_json_str(&profile_json_with_ceiling_and_extra(
            "-30.00", opt_in_30,
        ))
        .expect("opt-in Stage 2a at -30.00 dBFS must validate");
        assert!(p30.limiter.protection.is_some());
        let _ = p30.to_limiter_config().expect("construct limiter config");

        // 3. With test bounds permitting up to -15.00 dBFS, -15.00 peak / -18.00 RMS validates,
        //    while ANY omission or weakening of Stage 2a protection fails closed!
        let mut stage2a_bounds = J313_MODEL_BOUNDS;
        stage2a_bounds.max_ceiling_cdb = -1500;
        let p15 = SignalPathProfile::from_json_str_with_bounds(&louder_json, &stage2a_bounds)
            .expect("-15.00 peak / -18.00 RMS with full Stage 2a must validate");
        assert_eq!(p15.limiter.ceiling_cdb, -1500);
        assert_eq!(p15.limiter.protection.unwrap().rms_ceiling_cdb, -1800);

        // Even if test bounds tried to set max_ceiling_cdb = -1200, stage2a.max_stage2a_ceiling_cdb (-1500)
        // STILL caps j313 strictly at -15.00 dBFS!
        let mut higher_bounds = J313_MODEL_BOUNDS;
        higher_bounds.max_ceiling_cdb = -1200;
        let minus_12 = profile_json_with_ceiling_and_extra("-12.00", valid_stage2a_block);
        assert!(
            SignalPathProfile::from_json_str_with_bounds(&minus_12, &higher_bounds).is_err(),
            "j313 Stage 2a cap must strictly refuse -12.00 dBFS (> -15.00 dBFS)"
        );

        let bad_stage2a_cases: &[(&str, &str, &str)] = &[
            ("omitted protection above -30 dB", "-29.99", ""),
            ("omitted protection at -15 dB", "-15.00", ""),
            (
                "ceiling above -15.00 dB",
                "-14.99",
                valid_stage2a_block,
            ),
            (
                "rms_ceiling_db above -18.00 dB",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-17.99", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "excursion_hp_hz below 150 Hz",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 149, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "dsp excursion_hp_hz weaker than protection",
                "-15.00",
                r#", "dsp": {"excursion_hp_hz": 120}, "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "lookahead disabled (0 frames)",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 0, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "lookahead below compiled min 48",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 32, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "thermal_tau_ms too short (500 < 1000)",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 500, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "thermal_tau_ms above compiled max (3001 > 3000)",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3001, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "verifier headroom below 0.50 dB",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.25", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "sub_hp_ceiling_db above -22.00 dB",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-21.99"}"#,
            ),
            (
                "unknown protection field",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00", "extra": 1}"#,
            ),
            (
                "missing required protection field",
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50"}"#,
            ),
        ];

        for &(label, ceiling, snippet) in bad_stage2a_cases {
            let json = profile_json_with_ceiling_and_extra(ceiling, snippet);
            assert!(
                SignalPathProfile::from_json_str_with_bounds(&json, &stage2a_bounds).is_err(),
                "Stage 2a validation must fail closed on {label}"
            );
        }
    }

    #[test]
    fn stage2a_rejects_positive_eq_boost_below_excursion_hp_hz() {
        let mut stage2a_bounds = J313_MODEL_BOUNDS;
        stage2a_bounds.max_ceiling_cdb = -1500;

        let bad_sub_hp_boost = r#",
    "dsp": {
      "excursion_hp_hz": 150,
      "eq": [{"kind": "peaking", "freq_hz": 100.0, "q": 1.0, "gain_db": 3.0}]
    },
    "protection": {
      "excursion_hp_hz": 150,
      "rms_ceiling_db": "-18.00",
      "thermal_tau_ms": 3000,
      "lookahead_frames": 96,
      "lookahead_release_ms": 60,
      "verifier_headroom_db": "0.50",
      "sub_hp_ceiling_db": "-22.00"
    }"#;
        let bad_json = profile_json_with_ceiling_and_extra("-15.00", bad_sub_hp_boost);
        assert!(
            SignalPathProfile::from_json_str_with_bounds(&bad_json, &stage2a_bounds).is_err(),
            "positive EQ boost below excursion_hp_hz must be rejected"
        );

        let ok_sub_hp_cut = r#",
    "dsp": {
      "excursion_hp_hz": 150,
      "eq": [{"kind": "peaking", "freq_hz": 100.0, "q": 1.0, "gain_db": -3.0}]
    },
    "protection": {
      "excursion_hp_hz": 150,
      "rms_ceiling_db": "-18.00",
      "thermal_tau_ms": 3000,
      "lookahead_frames": 96,
      "lookahead_release_ms": 60,
      "verifier_headroom_db": "0.50",
      "sub_hp_ceiling_db": "-22.00"
    }"#;
        let ok_json = profile_json_with_ceiling_and_extra("-15.00", ok_sub_hp_cut);
        SignalPathProfile::from_json_str_with_bounds(&ok_json, &stage2a_bounds)
            .expect("negative EQ cut below excursion_hp_hz must remain allowed");
    }

    #[test]
    fn stage2a_bounds_enforce_lookahead_release_ms_verifier_headroom_max_and_period_relation() {
        let mut stage2a_bounds = J313_MODEL_BOUNDS;
        stage2a_bounds.max_ceiling_cdb = -1500;
        assert_eq!(J313_MODEL_BOUNDS.stage2a.min_thermal_tau_ms, 1_000);
        assert_eq!(J313_MODEL_BOUNDS.stage2a.max_thermal_tau_ms, 3_000);
        assert_eq!(J313_MODEL_BOUNDS.stage2a.min_lookahead_release_ms, 20);
        assert_eq!(J313_MODEL_BOUNDS.stage2a.max_lookahead_release_ms, 250);
        assert_eq!(J313_MODEL_BOUNDS.stage2a.min_verifier_headroom_cdb, 50);
        assert_eq!(J313_MODEL_BOUNDS.stage2a.max_verifier_headroom_cdb, 100);

        let bad_cases: &[(&str, &str)] = &[
            (
                "lookahead_release_ms below compiled min 20",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 19, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "lookahead_release_ms above compiled max 250",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 251, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            (
                "verifier_headroom_db above compiled max 1.00 dB",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "1.01", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
        ];
        for &(label, snippet) in bad_cases {
            let json = profile_json_with_ceiling_and_extra("-15.00", snippet);
            assert!(
                SignalPathProfile::from_json_str_with_bounds(&json, &stage2a_bounds).is_err(),
                "Stage 2a bounds must reject {label}"
            );
        }

        // Edge values 20 ms, 250 ms, and 1.00 dB headroom must validate cleanly.
        for snippet in [
            r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 20, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 250, "verifier_headroom_db": "1.00", "sub_hp_ceiling_db": "-22.00"}"#,
        ] {
            let json = profile_json_with_ceiling_and_extra("-15.00", snippet);
            SignalPathProfile::from_json_str_with_bounds(&json, &stage2a_bounds)
                .expect("boundary release_ms / headroom must validate");
        }

        // lookahead_frames >= period_frames must fail closed in validate_with_bounds!
        let mut small_period_bounds = stage2a_bounds;
        small_period_bounds.period_frames = 96;
        small_period_bounds.hw_buffer_frames = 768;
        let mut p = SignalPathProfile::from_json_str_with_bounds(
            &profile_json_with_ceiling_and_extra(
                "-15.00",
                r#", "protection": {"excursion_hp_hz": 150, "rms_ceiling_db": "-18.00", "thermal_tau_ms": 3000, "lookahead_frames": 96, "lookahead_release_ms": 60, "verifier_headroom_db": "0.50", "sub_hp_ceiling_db": "-22.00"}"#,
            ),
            &stage2a_bounds,
        )
        .expect("construct base profile");
        p.limiter.period_frames = 96;
        p.limiter.hw_buffer_frames = 768;
        assert!(
            p.validate_with_bounds(&small_period_bounds).is_err(),
            "lookahead_frames >= period_frames must fail closed"
        );
    }

    #[test]
    fn stage2b_thermal_sense_requires_stage2a_floor_and_enforces_compiled_bounds() {
        assert_eq!(J313_MODEL_BOUNDS.max_ceiling_cdb, -3000);
        assert_eq!(J313_MODEL_BOUNDS.stage2b.sense_pcm_device, 2);
        assert_eq!(J313_MODEL_BOUNDS.stage2b.sense_channels, 4);
        assert_eq!(J313_MODEL_BOUNDS.stage2b.max_rms_cdb, -1500);
        assert_eq!(J313_MODEL_BOUNDS.stage2b.min_t_ambient_mc, 50_000);
        assert_eq!(J313_MODEL_BOUNDS.stage2b.max_t_limit_mc, 120_000);
        assert_eq!(J313_MODEL_BOUNDS.stage2b.min_t_headroom_mc, 15_000);

        let prot_15 = r#",
    "protection": {
      "excursion_hp_hz": 150,
      "rms_ceiling_db": "-18.00",
      "thermal_tau_ms": 3000,
      "lookahead_frames": 96,
      "lookahead_release_ms": 60,
      "verifier_headroom_db": "0.50",
      "sub_hp_ceiling_db": "-22.00"
    }"#;
        let ts_15 = r#",
    "thermal_sense": {
      "sense_pcm_device": 2,
      "sense_channels": 4,
      "max_rms_db": "-15.00",
      "t_ambient_c": 50.0,
      "t_hysteresis_c": 5.0,
      "sense_hp_hz": 400,
      "min_sense_current_a": 0.05,
      "r_tolerance_margin_c": 8.0,
      "r_min_ratio": 0.60,
      "r_max_ratio": 2.50,
      "expected_v_full_scale_v": 8.92,
      "v_match_min_ratio": 0.65,
      "v_match_max_ratio": 1.50,
      "max_sense_stall_periods": 4,
      "speakers": [
        {
          "tr_coil_k_per_w": 29.00,
          "tr_magnet_k_per_w": 36.00,
          "tau_coil_s": 2.40,
          "tau_magnet_s": 80.00,
          "t_limit_c": 120.0,
          "t_headroom_c": 15.0,
          "z_nominal_ohm": 4.90,
          "alpha_t_20c": 0.0037,
          "is_scale_a": 3.75,
          "vs_scale_v": 14.0,
          "is_chan": 0,
          "vs_chan": 1,
          "playback_chan": 0
        },
        {
          "tr_coil_k_per_w": 29.00,
          "tr_magnet_k_per_w": 36.00,
          "tau_coil_s": 2.40,
          "tau_magnet_s": 80.00,
          "t_limit_c": 120.0,
          "t_headroom_c": 15.0,
          "z_nominal_ohm": 4.90,
          "alpha_t_20c": 0.0037,
          "is_scale_a": 3.75,
          "vs_scale_v": 14.0,
          "is_chan": 2,
          "vs_chan": 3,
          "playback_chan": 1
        }
      ]
    }"#;

        let valid_15 = profile_json_with_ceiling_and_extra("-15.00", &format!("{prot_15}{ts_15}"));
        // Shipped bounds MUST still refuse -15.00 dBFS!
        assert!(SignalPathProfile::from_json_str(&valid_15).is_err());

        // With Stage 2b test bounds (-15.00), validates cleanly!
        let mut s2b_bounds = J313_MODEL_BOUNDS;
        s2b_bounds.max_ceiling_cdb = -1500;
        let parsed = SignalPathProfile::from_json_str_with_bounds(&valid_15, &s2b_bounds)
            .expect("valid Stage 2b j313 profile must pass");
        assert!(parsed.limiter.thermal_sense.is_some());
        let _ = parsed.to_limiter_config().expect("build Stage 2b limiter cfg");

        // Opt-in Stage 2b at -30.00 dBFS validates under shipped J313_MODEL_BOUNDS!
        let prot_30 = prot_15
            .replace("\"-18.00\"", "\"-33.00\"")
            .replace("\"-22.00\"", "\"-37.00\"");
        let ts_30 = ts_15.replace("\"-15.00\"", "\"-30.00\"");
        let valid_30 = profile_json_with_ceiling_and_extra("-30.00", &format!("{prot_30}{ts_30}"));
        let p30 = SignalPathProfile::from_json_str(&valid_30)
            .expect("opt-in Stage 2b at -30.00 dBFS must pass shipped bounds");
        assert!(p30.limiter.thermal_sense.is_some());

        // Omitting protection while specifying thermal_sense MUST fail closed!
        let ts_without_prot = profile_json_with_ceiling_and_extra("-30.00", &ts_30);
        assert!(
            SignalPathProfile::from_json_str(&ts_without_prot).is_err(),
            "thermal_sense without Stage 2a protection must be refused"
        );

        // Mutated Stage 2b fields MUST all fail closed!
        for (label, from, to) in [
            ("room-temp ambient 25 C", "\"t_ambient_c\": 50.0", "\"t_ambient_c\": 25.0"),
            ("excessive t_limit 121 C", "\"t_limit_c\": 120.0", "\"t_limit_c\": 121.0"),
            ("insufficient t_headroom 10 C", "\"t_headroom_c\": 15.0", "\"t_headroom_c\": 10.0"),
            ("sense_hp_hz below 300 Hz", "\"sense_hp_hz\": 400", "\"sense_hp_hz\": 250"),
            ("wrong sense_pcm_device", "\"sense_pcm_device\": 2", "\"sense_pcm_device\": 1"),
            ("wrong sense_channels", "\"sense_channels\": 4", "\"sense_channels\": 2"),
            ("low r_tolerance_margin_c", "\"r_tolerance_margin_c\": 8.0", "\"r_tolerance_margin_c\": 4.0"),
            ("excessive stall periods", "\"max_sense_stall_periods\": 4", "\"max_sense_stall_periods\": 5"),
            ("max_rms above ceiling", "\"max_rms_db\": \"-15.00\"", "\"max_rms_db\": \"-14.99\""),
            ("max_rms below Stage 2a floor", "\"max_rms_db\": \"-15.00\"", "\"max_rms_db\": \"-19.00\""),
            ("out-of-range expected_v_full_scale", "\"expected_v_full_scale_v\": 8.92", "\"expected_v_full_scale_v\": 20.0"),
            ("v_match_min_ratio too loose (misses 6 dB)", "\"v_match_min_ratio\": 0.65", "\"v_match_min_ratio\": 0.45"),
            ("v_match_max_ratio too loose (misses 6 dB)", "\"v_match_max_ratio\": 1.50", "\"v_match_max_ratio\": 2.10"),
            ("expected_v_full_scale outside tight 8.0..9.8 V", "\"expected_v_full_scale_v\": 8.92", "\"expected_v_full_scale_v\": 10.50"),
            ("sense_hp_hz above 800 Hz", "\"sense_hp_hz\": 400", "\"sense_hp_hz\": 900"),
            ("min_sense_current_a above 0.08 A", "\"min_sense_current_a\": 0.05", "\"min_sense_current_a\": 0.10"),
            ("tampered is_scale_a", "\"is_scale_a\": 3.75", "\"is_scale_a\": 4.50"),
            ("tampered vs_scale_v", "\"vs_scale_v\": 14.0", "\"vs_scale_v\": 16.0"),
            ("tampered tr_coil_k_per_w", "\"tr_coil_k_per_w\": 29.00", "\"tr_coil_k_per_w\": 10.00"),
            ("tampered tr_magnet_k_per_w", "\"tr_magnet_k_per_w\": 36.00", "\"tr_magnet_k_per_w\": 10.00"),
            ("tampered tau_coil_s", "\"tau_coil_s\": 2.40", "\"tau_coil_s\": 10.00"),
            ("tampered tau_magnet_s", "\"tau_magnet_s\": 80.00", "\"tau_magnet_s\": 200.00"),
            ("tampered z_nominal_ohm", "\"z_nominal_ohm\": 4.90", "\"z_nominal_ohm\": 8.00"),
            ("tampered alpha_t_20c", "\"alpha_t_20c\": 0.0037", "\"alpha_t_20c\": 0.0060"),
            ("swapped sense channels", "\"is_chan\": 0", "\"is_chan\": 1"),
            ("t_hysteresis_c above 15 C", "\"t_hysteresis_c\": 5.0", "\"t_hysteresis_c\": 20.0"),
            ("r_min_ratio too loose", "\"r_min_ratio\": 0.60", "\"r_min_ratio\": 0.45"),
            ("r_max_ratio too loose", "\"r_max_ratio\": 2.50", "\"r_max_ratio\": 3.50"),
        ] {
            let mutated = valid_15.replace(from, to);
            assert!(
                SignalPathProfile::from_json_str_with_bounds(&mutated, &s2b_bounds).is_err(),
                "Stage 2b validation must fail closed on {label}"
            );
        }

        // LowShelf near/above excursion_hp_hz: +2 dB at 220 Hz (j313.json) MUST pass,
        // while +4 dB at 220 Hz or +10 dB at 500 Hz MUST fail closed!
        let ok_ls = r#",
    "dsp": {
      "excursion_hp_hz": 150,
      "eq": [{"kind": "low_shelf", "freq_hz": 220.0, "q": 0.7071, "gain_db": 2.0}]
    }"#;
        let ok_ls_json =
            profile_json_with_ceiling_and_extra("-15.00", &format!("{ok_ls}{prot_15}"));
        SignalPathProfile::from_json_str_with_bounds(&ok_ls_json, &s2b_bounds)
            .expect("j313-style low_shelf 220 Hz +2.0 dB must remain allowed");

        let bad_ls_near = r#",
    "dsp": {
      "excursion_hp_hz": 150,
      "eq": [{"kind": "low_shelf", "freq_hz": 220.0, "q": 0.7071, "gain_db": 4.0}]
    }"#;
        let bad_ls_high = r#",
    "dsp": {
      "excursion_hp_hz": 150,
      "eq": [{"kind": "low_shelf", "freq_hz": 500.0, "q": 0.7071, "gain_db": 10.0}]
    }"#;
        for (label, snippet) in [
            ("low_shelf +4 dB at 220 Hz (< 2*excursion_hp_hz)", bad_ls_near),
            ("low_shelf +10 dB at 500 Hz (composite sub-HP >= +6 dB)", bad_ls_high),
        ] {
            let j = profile_json_with_ceiling_and_extra("-15.00", &format!("{snippet}{prot_15}"));
            assert!(
                SignalPathProfile::from_json_str_with_bounds(&j, &s2b_bounds).is_err(),
                "Stage 2a protection must refuse {label}"
            );
        }
    }
}
