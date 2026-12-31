// SPDX-License-Identifier: GPL-3.0-only
//! Stage 2b closed-loop IV-sense speaker thermal protection & independent
//! sense verifier (`T2921`, parent `T600`).
//!
//! Zero external crates, zero heap allocations on the active audio/sense loop.
//!
//! Safety architecture invariants:
//! 1. **Stage 2a is ALWAYS the floor; Stage 2b only adds**: Stage 2b grants
//!    extra continuous RMS headroom above Stage 2a's qualified `rms_ceiling_cdb`
//!    (up to `thermal_sense.max_rms_cdb`, never above the Stage 2a peak/excursion
//!    ceiling) ONLY while fresh, verified IV-sense data is actively arriving.
//!    Whenever sense has not yet confirmed valid (startup, below noise gate too
//!    long, transient sense loss, or latched Stage 2a fallback), effective RMS
//!    immediately falls back to Stage 2a's qualified `protection.rms_ceiling_cdb`.
//! 2. **Completely independent `SenseSafetyVerifier`**: owns its own two-stage
//!    coil+magnet thermal ODE state, its own monotonic `CLOCK_BOOTTIME` tracker,
//!    its own above-resonance HPF, its own recent quantized-playback RMS ring,
//!    and its own fault counters. It reads ONLY raw `S16_LE` sense samples and
//!    final quantized `i32` playback samples — NEVER reading governor `T_eff`,
//!    `T_model`, `T_meas`, or gain.
//! 3. **Strict maximum thermal state (`T_eff = max(T_model, T_meas)`)**:
//!    per-speaker two-stage coil+magnet ODE initialized **HOT** at worst-case
//!    limits over a warm closed-machine ambient (`t_ambient >= 45 °C`, `50 °C`
//!    on j313), combined strictly via `max` with live above-resonance impedance
//!    temperature plus explicit hot-side tolerance margin (`r_tolerance_margin_c`),
//!    stereo-linked via `MAX` across all speaker coils (never averaged).
//! 4. **Seven fail-closed sense fault classes** split cleanly into Class A
//!    transient faults (stall > `max_sense_stall_periods`, desync, overrun ->
//!    revoke+drop+resume at Stage 2a floor; 3 in 10 minutes latches permanently
//!    at Stage 2a floor until restart) and Class B electrical faults (short/open
//!    impedance, rail/ADC saturation, inverted polarity / negative power,
//!    sense-voltage vs playback-prediction mismatch, plus independent verifier
//!    thermal breach -> immediate mute/revoke/drop + persistent boot latch file
//!    under `/run/rouge-audio-dsp/electrical-fault.latch`).

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;

use crate::limiter::{
    BiquadCoeffs, BiquadState, LimiterError, MAX_CHANNELS, MAX_SAMPLE_RATE_HZ, MIN_CEILING_CDB,
    MIN_SAMPLE_RATE_HZ, SUBNORMAL_FLOOR,
};
use crate::protection::{BoottimeTracker, ProtectionConfig};

/// Default runtime state directory for the persistent boot-scoped electrical fault latch.
pub const DEFAULT_STATE_DIR: &str = "/run/rouge-audio-dsp";
/// Persistent boot-scoped latch filename written on Class B electrical faults.
pub const ELECTRICAL_FAULT_LATCH_FILE: &str = "electrical-fault.latch";

pub const MAX_SENSE_SPEAKERS: usize = 4;
pub const MAX_SENSE_CHANNELS: usize = 8;
pub const MAX_ALSA_SENSE_PCM_DEVICE: u32 = 31;

pub const MIN_T_AMBIENT_C: f64 = 45.0;
pub const MAX_T_AMBIENT_C: f64 = 75.0;
pub const MIN_T_LIMIT_C: f64 = 70.0;
pub const MAX_T_LIMIT_C: f64 = 150.0;
pub const MIN_T_HEADROOM_C: f64 = 5.0;
pub const MAX_T_HEADROOM_C: f64 = 40.0;
pub const MIN_T_HYSTERESIS_C: f64 = 2.0;
pub const MAX_T_HYSTERESIS_C: f64 = 25.0;
pub const MIN_SENSE_HP_HZ: u32 = 200;
pub const MAX_SENSE_HP_HZ: u32 = 2_000;
pub const MIN_R_TOLERANCE_MARGIN_C: f64 = 2.0;
pub const MAX_R_TOLERANCE_MARGIN_C: f64 = 35.0;
pub const MIN_R_MIN_RATIO: f64 = 0.40;
pub const MAX_R_MIN_RATIO: f64 = 0.80;
pub const MIN_R_MAX_RATIO: f64 = 1.80;
pub const MAX_R_MAX_RATIO: f64 = 4.00;
pub const MIN_V_MATCH_MIN_RATIO: f64 = 0.55;
pub const MAX_V_MATCH_MIN_RATIO: f64 = 0.85;
pub const MIN_V_MATCH_MAX_RATIO: f64 = 1.20;
pub const MAX_V_MATCH_MAX_RATIO: f64 = 1.80;
pub const MAX_SENSE_STALL_PERIODS_LIMIT: u32 = 8;

/// Maximum consecutive transient sense faults allowed within `TRANSIENT_FAULT_WINDOW_NS`
/// before latching permanently at Stage 2a floor until the next service restart.
pub const MAX_TRANSIENT_FAULTS_IN_WINDOW: usize = 3;
/// 10-minute sliding window (`CLOCK_BOOTTIME`) for Class A transient sense fault latching.
pub const TRANSIENT_FAULT_WINDOW_NS: u64 = 10 * 60 * 1_000_000_000;
/// Maximum allowed elapsed time below noise gate before Stage 2b falls back to Stage 2a floor.
pub const MAX_BELOW_NOISE_GATE_NS: u64 = 2_000_000_000;
/// Maximum allowed sense-vs-playback period counter drift before Class A desync fault.
pub const MAX_SENSE_DESYNC_PERIODS: u32 = 4;

/// Fixed capacity of recent quantized playback block RMS values kept for delay-tolerant
/// V-sense vs. playback prediction verification (covers 2048-frame / 8-period hw buffer + margin).
const PLAYBACK_DELAY_RING: usize = 16;
/// Reference temperature in °C for `z_nominal_ohm` and `alpha_t_20c` (MIT 2.0.2 `j313.conf`).
const T_REF_C: f64 = 20.0;
/// Full-scale divisor for signed 16-bit PCM sense samples (`S16_LE`).
const S16_FULL_SCALE: f64 = 32_768.0;
/// Minimum normalized V/I power factor required to accept a live impedance measurement.
const MIN_POWER_FACTOR: f64 = 0.50;
/// Minimum valid gated sense blocks required before Stage 2b unlocks extra headroom.
const MIN_VALID_SENSE_BLOCKS: u32 = 2;
/// Minimum saturated ADC samples (`i16::MIN` or `i16::MAX`) in one block to flag rail clipping.
const RAIL_SAT_MIN_SAMPLES: usize = 16;
/// Consecutive blocks required to trip Class B rail/ADC saturation fault.
const RAIL_SAT_FAULT_BLOCKS: u32 = 2;
/// Negative electrical power threshold (Watts) for inverted polarity fault detection.
const NEG_POWER_THRESH_W: f64 = 0.05;
/// Consecutive blocks required to trip Class B inverted polarity fault.
const NEG_POWER_FAULT_BLOCKS: u32 = 3;
/// Consecutive valid high-current blocks required to trip Class B shorted/open impedance fault.
const IMPEDANCE_FAULT_BLOCKS: u32 = 4;
/// Minimum predicted or measured voltage RMS (Volts) for active 7th fault class check.
const V_MATCH_MIN_ACTIVE_V: f64 = 0.15;
/// Consecutive blocks required to trip Class B sense-voltage vs. playback prediction mismatch.
const V_MATCH_FAULT_BLOCKS: u32 = 4;
/// Hot-biased asymmetric EMA smoothing factors for `T_meas` (fast rise, slow decay).
const T_MEAS_EMA_UP: f64 = 0.25;
const T_MEAS_EMA_DOWN: f64 = 0.05;

/// Per-speaker thermal and IV-sense calibration parameters.
///
/// For `j313`, physical constants (`tr_coil`, `tr_magnet`, `tau_coil`, `tau_magnet`,
/// `t_limit`, `t_headroom`, `z_nominal`, `a_t_20c`, `is_scale`, `vs_scale`, `is_chan`,
/// `vs_chan`) are converted from AsahiLinux `speakersafetyd` tag `2.0.2` (MIT) `j313.conf`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeakerThermalParams {
    pub tr_coil_k_per_w: f64,
    pub tr_magnet_k_per_w: f64,
    pub tau_coil_s: f64,
    pub tau_magnet_s: f64,
    pub t_limit_c: f64,
    pub t_headroom_c: f64,
    pub z_nominal_ohm: f64,
    pub alpha_t_20c: f64,
    pub is_scale_a: f64,
    pub vs_scale_v: f64,
    pub is_chan: usize,
    pub vs_chan: usize,
    pub playback_chan: usize,
}

impl SpeakerThermalParams {
    const fn zeroed() -> Self {
        Self {
            tr_coil_k_per_w: 0.0,
            tr_magnet_k_per_w: 0.0,
            tau_coil_s: 0.0,
            tau_magnet_s: 0.0,
            t_limit_c: 0.0,
            t_headroom_c: 0.0,
            z_nominal_ohm: 0.0,
            alpha_t_20c: 0.0,
            is_scale_a: 0.0,
            vs_scale_v: 0.0,
            is_chan: 0,
            vs_chan: 0,
            playback_chan: 0,
        }
    }

    pub fn validate(
        &self,
        idx: usize,
        t_ambient_c: f64,
        sense_channels: usize,
        playback_channels: usize,
    ) -> Result<(), LimiterError> {
        let finite_pos = |v: f64, min: f64, max: f64, name: &str| -> Result<(), LimiterError> {
            if !v.is_finite() || v < min || v > max {
                return Err(LimiterError::InvalidConfig(format!(
                    "thermal_sense speaker[{idx}].{name} {v} outside {min}..={max}"
                )));
            }
            Ok(())
        };
        finite_pos(self.tr_coil_k_per_w, 1.0, 200.0, "tr_coil_k_per_w")?;
        finite_pos(self.tr_magnet_k_per_w, 1.0, 200.0, "tr_magnet_k_per_w")?;
        finite_pos(self.tau_coil_s, 0.1, 60.0, "tau_coil_s")?;
        finite_pos(self.tau_magnet_s, 1.0, 600.0, "tau_magnet_s")?;
        finite_pos(self.t_limit_c, MIN_T_LIMIT_C, MAX_T_LIMIT_C, "t_limit_c")?;
        finite_pos(
            self.t_headroom_c,
            MIN_T_HEADROOM_C,
            MAX_T_HEADROOM_C,
            "t_headroom_c",
        )?;
        if self.t_limit_c - self.t_headroom_c <= t_ambient_c + 5.0 {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense speaker[{idx}] t_target ({}) too close to t_ambient ({t_ambient_c})",
                self.t_limit_c - self.t_headroom_c
            )));
        }
        finite_pos(self.z_nominal_ohm, 1.0, 32.0, "z_nominal_ohm")?;
        finite_pos(self.alpha_t_20c, 0.001, 0.01, "alpha_t_20c")?;
        finite_pos(self.is_scale_a, 0.5, 20.0, "is_scale_a")?;
        finite_pos(self.vs_scale_v, 1.0, 50.0, "vs_scale_v")?;
        if self.is_chan >= sense_channels || self.vs_chan >= sense_channels {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense speaker[{idx}] sense channel ({}/{}) >= sense_channels ({sense_channels})",
                self.is_chan, self.vs_chan
            )));
        }
        if self.is_chan == self.vs_chan {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense speaker[{idx}] is_chan and vs_chan must differ"
            )));
        }
        if self.playback_chan >= playback_channels {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense speaker[{idx}] playback_chan {} >= channels ({playback_channels})",
                self.playback_chan
            )));
        }
        Ok(())
    }
}

/// Validated Stage 2b closed-loop IV-sense thermal protection configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct ThermalSenseConfig {
    pub sense_pcm_device: u32,
    pub sense_channels: usize,
    pub max_rms_cdb: i32,
    pub t_ambient_c: f64,
    pub t_hysteresis_c: f64,
    pub sense_hp_hz: u32,
    pub min_sense_current_a: f64,
    pub r_tolerance_margin_c: f64,
    pub r_min_ratio: f64,
    pub r_max_ratio: f64,
    pub expected_v_full_scale_v: f64,
    pub v_match_min_ratio: f64,
    pub v_match_max_ratio: f64,
    pub max_sense_stall_periods: u32,
    pub speakers: Vec<SpeakerThermalParams>,
}

impl ThermalSenseConfig {
    /// Strictly validate every Stage 2b parameter against Stage 2a `ProtectionConfig`,
    /// audio stream geometry, and peak `ceiling_cdb`.
    pub fn validate(
        &self,
        prot: &ProtectionConfig,
        sample_rate_hz: u32,
        playback_channels: usize,
        ceiling_cdb: i32,
    ) -> Result<(), LimiterError> {
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "sample_rate_hz {sample_rate_hz} outside {MIN_SAMPLE_RATE_HZ}..={MAX_SAMPLE_RATE_HZ}"
            )));
        }
        if self.sense_pcm_device > MAX_ALSA_SENSE_PCM_DEVICE {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense sense_pcm_device {} exceeds {MAX_ALSA_SENSE_PCM_DEVICE}",
                self.sense_pcm_device
            )));
        }
        if !(2..=MAX_SENSE_CHANNELS).contains(&self.sense_channels) {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense sense_channels {} outside 2..={MAX_SENSE_CHANNELS}",
                self.sense_channels
            )));
        }
        if self.max_rms_cdb < prot.rms_ceiling_cdb
            || self.max_rms_cdb > ceiling_cdb
            || self.max_rms_cdb < MIN_CEILING_CDB
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense max_rms_cdb {} must lie in Stage 2a rms_ceiling_cdb ({})..=ceiling_cdb ({ceiling_cdb})",
                self.max_rms_cdb, prot.rms_ceiling_cdb
            )));
        }
        if !self.t_ambient_c.is_finite()
            || !(MIN_T_AMBIENT_C..=MAX_T_AMBIENT_C).contains(&self.t_ambient_c)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense t_ambient_c {} outside {MIN_T_AMBIENT_C}..={MAX_T_AMBIENT_C}",
                self.t_ambient_c
            )));
        }
        if !self.t_hysteresis_c.is_finite()
            || !(MIN_T_HYSTERESIS_C..=MAX_T_HYSTERESIS_C).contains(&self.t_hysteresis_c)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense t_hysteresis_c {} outside {MIN_T_HYSTERESIS_C}..={MAX_T_HYSTERESIS_C}",
                self.t_hysteresis_c
            )));
        }
        let min_hp = MIN_SENSE_HP_HZ.max(prot.excursion_hp_hz.saturating_mul(2));
        if self.sense_hp_hz < min_hp || self.sense_hp_hz > MAX_SENSE_HP_HZ {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense sense_hp_hz {} outside {min_hp}..={MAX_SENSE_HP_HZ}",
                self.sense_hp_hz
            )));
        }
        let _ = BiquadCoeffs::butterworth_highpass(sample_rate_hz, self.sense_hp_hz)?;

        if !self.min_sense_current_a.is_finite()
            || !(0.01..=0.50).contains(&self.min_sense_current_a)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense min_sense_current_a {} outside 0.01..=0.50",
                self.min_sense_current_a
            )));
        }
        if !self.r_tolerance_margin_c.is_finite()
            || !(MIN_R_TOLERANCE_MARGIN_C..=MAX_R_TOLERANCE_MARGIN_C)
                .contains(&self.r_tolerance_margin_c)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense r_tolerance_margin_c {} outside {MIN_R_TOLERANCE_MARGIN_C}..={MAX_R_TOLERANCE_MARGIN_C}",
                self.r_tolerance_margin_c
            )));
        }
        if !self.r_min_ratio.is_finite()
            || !(MIN_R_MIN_RATIO..=MAX_R_MIN_RATIO).contains(&self.r_min_ratio)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense r_min_ratio {} outside {MIN_R_MIN_RATIO}..={MAX_R_MIN_RATIO}",
                self.r_min_ratio
            )));
        }
        if !self.r_max_ratio.is_finite()
            || !(MIN_R_MAX_RATIO..=MAX_R_MAX_RATIO).contains(&self.r_max_ratio)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense r_max_ratio {} outside {MIN_R_MAX_RATIO}..={MAX_R_MAX_RATIO}",
                self.r_max_ratio
            )));
        }
        if !self.expected_v_full_scale_v.is_finite()
            || !(1.0..=40.0).contains(&self.expected_v_full_scale_v)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense expected_v_full_scale_v {} outside 1.0..=40.0",
                self.expected_v_full_scale_v
            )));
        }
        if !self.v_match_min_ratio.is_finite()
            || !(MIN_V_MATCH_MIN_RATIO..=MAX_V_MATCH_MIN_RATIO).contains(&self.v_match_min_ratio)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense v_match_min_ratio {} outside {MIN_V_MATCH_MIN_RATIO}..={MAX_V_MATCH_MIN_RATIO}",
                self.v_match_min_ratio
            )));
        }
        if !self.v_match_max_ratio.is_finite()
            || !(MIN_V_MATCH_MAX_RATIO..=MAX_V_MATCH_MAX_RATIO).contains(&self.v_match_max_ratio)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense v_match_max_ratio {} outside {MIN_V_MATCH_MAX_RATIO}..={MAX_V_MATCH_MAX_RATIO}",
                self.v_match_max_ratio
            )));
        }
        if !(1..=MAX_SENSE_STALL_PERIODS_LIMIT).contains(&self.max_sense_stall_periods) {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense max_sense_stall_periods {} outside 1..={MAX_SENSE_STALL_PERIODS_LIMIT}",
                self.max_sense_stall_periods
            )));
        }
        if self.speakers.is_empty() || self.speakers.len() > MAX_SENSE_SPEAKERS {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense speakers count {} outside 1..={MAX_SENSE_SPEAKERS}",
                self.speakers.len()
            )));
        }

        let mut used_sense_ch = [false; MAX_SENSE_CHANNELS];
        for (idx, spk) in self.speakers.iter().enumerate() {
            spk.validate(idx, self.t_ambient_c, self.sense_channels, playback_channels)?;
            if used_sense_ch[spk.is_chan] || used_sense_ch[spk.vs_chan] {
                return Err(LimiterError::InvalidConfig(format!(
                    "thermal_sense speaker[{idx}] reuses an already-assigned sense channel"
                )));
            }
            used_sense_ch[spk.is_chan] = true;
            used_sense_ch[spk.vs_chan] = true;
        }
        Ok(())
    }
}

/// Class A transient sense faults (revoke + drop + resume at Stage 2a floor;
/// 3 within 10 minutes latches permanently at Stage 2a floor until restart).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SenseTransientFault {
    /// No sense period arrived for `> max_sense_stall_periods` while granted and active.
    Stall { missing_periods: u32 },
    /// Sense capture fell out of sync with playback period counter.
    Desync { playback_periods: u64, sense_periods: u64 },
    /// Sense capture suffered ALSA overrun (`-EPIPE`) or suspend (`-ESTRPIPE`).
    Overrun,
    /// Sense capture failed to prepare/start cleanly on grant.
    StartFailed,
}

impl fmt::Display for SenseTransientFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SenseTransientFault::Stall { missing_periods } => {
                write!(f, "sense capture stall ({missing_periods} missing periods)")
            }
            SenseTransientFault::Desync {
                playback_periods,
                sense_periods,
            } => write!(
                f,
                "sense-playback desync (playback={playback_periods}, sense={sense_periods})"
            ),
            SenseTransientFault::Overrun => f.write_str("sense capture overrun/suspend"),
            SenseTransientFault::StartFailed => f.write_str("sense capture start failed"),
        }
    }
}

/// Class B electrical faults & independent verifier hard thermal breach.
///
/// Zero-heap-allocation `Copy` enum so hot-path fail-closed mute/revoke/drop
/// executes before any string formatting or logging. Every Class B fault writes
/// the persistent boot latch file (`electrical-fault.latch`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SenseElectricalFault {
    /// Coil impedance fell below `R_min` (shorted coil) or exceeded `R_max` (open circuit).
    ImpedanceOutOfRange {
        speaker: usize,
        r_hat_ohm: f64,
        r_min_ohm: f64,
        r_max_ohm: f64,
    },
    /// Sense ADC samples pinned at `i16::MIN` / `i16::MAX` rails continuously.
    RailSaturation { speaker: usize, saturated_samples: usize },
    /// Active electrical power is negative (inverted I/V polarity or wiring fault).
    InvertedPolarity { speaker: usize, power_w: f64 },
    /// 7th fault class: measured `V_sense_rms` mismatches predicted voltage from quantized
    /// playback samples + fixed amp gain (e.g. 6 dB scale error or dead V-sense channel).
    VoltagePredictionMismatch {
        speaker: usize,
        v_meas_rms: f64,
        v_pred_min_rms: f64,
        v_pred_max_rms: f64,
    },
    /// Independent `SenseSafetyVerifier` detected coil temperature above hard `t_limit`.
    ThermalLimitBreach {
        speaker: usize,
        t_ver_c: f64,
        t_limit_c: f64,
    },
    /// Sense buffer length mismatch or non-finite intermediate value.
    InvalidSenseData,
}

impl SenseElectricalFault {
    /// Short, privacy-safe latch tag (contains zero raw sense samples).
    #[must_use]
    pub const fn latch_code(&self) -> &'static str {
        match self {
            SenseElectricalFault::ImpedanceOutOfRange { .. } => "impedance_out_of_range",
            SenseElectricalFault::RailSaturation { .. } => "rail_saturation",
            SenseElectricalFault::InvertedPolarity { .. } => "inverted_polarity",
            SenseElectricalFault::VoltagePredictionMismatch { .. } => "voltage_prediction_mismatch",
            SenseElectricalFault::ThermalLimitBreach { .. } => "thermal_limit_breach",
            SenseElectricalFault::InvalidSenseData => "invalid_sense_data",
        }
    }
}

impl fmt::Display for SenseElectricalFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SenseElectricalFault::ImpedanceOutOfRange {
                speaker,
                r_hat_ohm,
                r_min_ohm,
                r_max_ohm,
            } => write!(
                f,
                "speaker[{speaker}] impedance out of range ({r_hat_ohm:.2} ohm outside {r_min_ohm:.2}..={r_max_ohm:.2} ohm)"
            ),
            SenseElectricalFault::RailSaturation {
                speaker,
                saturated_samples,
            } => write!(
                f,
                "speaker[{speaker}] sense rail saturation ({saturated_samples} rail samples)"
            ),
            SenseElectricalFault::InvertedPolarity { speaker, power_w } => write!(
                f,
                "speaker[{speaker}] inverted IV polarity / negative power ({power_w:.3} W)"
            ),
            SenseElectricalFault::VoltagePredictionMismatch {
                speaker,
                v_meas_rms,
                v_pred_min_rms,
                v_pred_max_rms,
            } => write!(
                f,
                "speaker[{speaker}] sense voltage mismatch (measured {v_meas_rms:.3} Vrms vs predicted {v_pred_min_rms:.3}..={v_pred_max_rms:.3} Vrms)"
            ),
            SenseElectricalFault::ThermalLimitBreach {
                speaker,
                t_ver_c,
                t_limit_c,
            } => write!(
                f,
                "speaker[{speaker}] independent verifier thermal limit breach ({t_ver_c:.1} C > {t_limit_c:.1} C)"
            ),
            SenseElectricalFault::InvalidSenseData => f.write_str("invalid sense buffer or non-finite state"),
        }
    }
}

/// Sliding-window tracker for Class A transient sense faults (`3` within `10` minutes
/// latches Stage 2b permanently to Stage 2a floor until service restart).
#[derive(Debug, Clone)]
pub struct TransientFaultTracker {
    timestamps_ns: [u64; MAX_TRANSIENT_FAULTS_IN_WINDOW],
    count: usize,
    latched_to_stage2a: bool,
}

impl TransientFaultTracker {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            timestamps_ns: [0; MAX_TRANSIENT_FAULTS_IN_WINDOW],
            count: 0,
            latched_to_stage2a: false,
        }
    }

    #[must_use]
    pub const fn is_latched_to_stage2a(&self) -> bool {
        self.latched_to_stage2a
    }

    /// Record one Class A transient sense fault at monotonic `now_boottime_ns`.
    /// Returns `true` if this fault triggers (or maintains) the permanent Stage 2a latch.
    /// Backward clock jumps fail closed as `dt = 0` (always inside the 10-minute window).
    pub fn record_fault(&mut self, now_boottime_ns: u64) -> bool {
        if self.latched_to_stage2a {
            return true;
        }
        // Keep only timestamps within TRANSIENT_FAULT_WINDOW_NS of `now_boottime_ns`.
        let mut kept = [0u64; MAX_TRANSIENT_FAULTS_IN_WINDOW];
        let mut kept_n = 0usize;
        for &ts in self.timestamps_ns.iter().take(self.count) {
            let within = match now_boottime_ns.checked_sub(ts) {
                Some(dt) => dt <= TRANSIENT_FAULT_WINDOW_NS,
                // Backward clock jump: fail closed (keep fault inside window).
                None => true,
            };
            if within && kept_n < MAX_TRANSIENT_FAULTS_IN_WINDOW {
                kept[kept_n] = ts;
                kept_n += 1;
            }
        }
        if kept_n >= MAX_TRANSIENT_FAULTS_IN_WINDOW - 1 {
            // This new fault is the 3rd within 10 minutes -> permanent Stage 2a latch.
            self.latched_to_stage2a = true;
            if kept_n < MAX_TRANSIENT_FAULTS_IN_WINDOW {
                kept[kept_n] = now_boottime_ns;
                kept_n += 1;
            }
            self.timestamps_ns = kept;
            self.count = kept_n;
            return true;
        }
        kept[kept_n] = now_boottime_ns;
        self.timestamps_ns = kept;
        self.count = kept_n + 1;
        false
    }
}

impl Default for TransientFaultTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Fixed-capacity ring of recent quantized playback block RMS values per channel.
///
/// Zero heap allocations; used to align V-sense measurements across the bounded hardware
/// DMA buffer latency for the 7th fault class (`VoltagePredictionMismatch`).
#[derive(Debug, Clone)]
struct PlaybackRmsRing {
    channels: usize,
    ring: [[f64; MAX_CHANNELS]; PLAYBACK_DELAY_RING],
    pos: usize,
    filled: usize,
}

impl PlaybackRmsRing {
    fn new(channels: usize) -> Self {
        Self {
            channels,
            ring: [[0.0; MAX_CHANNELS]; PLAYBACK_DELAY_RING],
            pos: 0,
            filled: 0,
        }
    }

    fn reset(&mut self) {
        self.ring = [[0.0; MAX_CHANNELS]; PLAYBACK_DELAY_RING];
        self.pos = 0;
        self.filled = 0;
    }

    /// Record per-channel normalized RMS (`[0.0, 1.0]`) computed directly from the final
    /// quantized `&[i32]` playback samples written to hardware PCM.
    fn push_quantized_block(&mut self, playback_samples: &[i32]) {
        if self.channels == 0 || playback_samples.is_empty() {
            return;
        }
        let frames = playback_samples.len() / self.channels;
        if frames == 0 {
            return;
        }
        let inv_fs = 1.0 / f64::from(i32::MAX);
        let mut sum_sq = [0.0_f64; MAX_CHANNELS];
        for frame in playback_samples.chunks_exact(self.channels) {
            for ch in 0..self.channels {
                let y = f64::from(frame[ch]) * inv_fs;
                sum_sq[ch] += y * y;
            }
        }
        let inv_frames = 1.0 / (frames as f64);
        for ch in 0..self.channels {
            self.ring[self.pos][ch] = (sum_sq[ch] * inv_frames).sqrt();
        }
        self.pos = (self.pos + 1) % PLAYBACK_DELAY_RING;
        if self.filled < PLAYBACK_DELAY_RING {
            self.filled += 1;
        }
    }

    /// Return `(min_rms, max_rms, window_full)` across the bounded recent playback window
    /// for channel `ch`.
    fn window_min_max(&self, ch: usize) -> (f64, f64, bool) {
        if self.filled == 0 || ch >= self.channels {
            return (0.0, 0.0, false);
        }
        let mut lo = f64::INFINITY;
        let mut hi = 0.0_f64;
        for slot in self.ring.iter().take(self.filled) {
            let v = slot[ch];
            if v < lo {
                lo = v;
            }
            if v > hi {
                hi = v;
            }
        }
        let full = self.filled == PLAYBACK_DELAY_RING;
        if !full {
            // While DMA pipeline is still filling from silence, 0.0 is also a valid delayed sample.
            lo = 0.0;
        }
        (lo, hi, full)
    }
}

/// Independent two-stage Foster coil+magnet thermal RC ODE per speaker.
///
/// Tracks `dt_coil` and `dt_magnet` above warm closed-machine `t_ambient_c`.
/// Decays strictly via real elapsed monotonic `CLOCK_BOOTTIME` (`dt_cool = 0` on
/// initial sample, backward jump, or anomalous forward jump) while always applying
/// active heating over `block_dur_sec`.
#[derive(Debug, Clone)]
struct TwoStageThermalState {
    num_speakers: usize,
    t_ambient_c: f64,
    block_dur_ns: u64,
    block_dur_sec: f64,
    speakers: [SpeakerThermalParams; MAX_SENSE_SPEAKERS],
    dt_coil: [f64; MAX_SENSE_SPEAKERS],
    dt_magnet: [f64; MAX_SENSE_SPEAKERS],
    clock: BoottimeTracker,
}

impl TwoStageThermalState {
    /// Construct and initialize **HOT** at `init_temp_c` (e.g. `t_limit` for governor,
    /// `t_limit - t_headroom` for independent verifier), split proportionally by thermal
    /// resistance between coil and magnet stages.
    fn new_hot(
        speakers: &[SpeakerThermalParams],
        t_ambient_c: f64,
        sample_rate_hz: u32,
        period_frames: usize,
        init_at_target: bool,
    ) -> Self {
        let mut spk_arr = [SpeakerThermalParams::zeroed(); MAX_SENSE_SPEAKERS];
        let mut dt_coil = [0.0_f64; MAX_SENSE_SPEAKERS];
        let mut dt_magnet = [0.0_f64; MAX_SENSE_SPEAKERS];
        let num_speakers = speakers.len();
        for (i, &s) in speakers.iter().enumerate() {
            spk_arr[i] = s;
            let init_t = if init_at_target {
                s.t_limit_c - s.t_headroom_c
            } else {
                s.t_limit_c
            };
            let rise = (init_t - t_ambient_c).max(0.0);
            let r_tot = s.tr_coil_k_per_w + s.tr_magnet_k_per_w;
            dt_coil[i] = rise * (s.tr_coil_k_per_w / r_tot);
            dt_magnet[i] = rise * (s.tr_magnet_k_per_w / r_tot);
        }
        let block_dur_ns =
            (period_frames as u64).saturating_mul(1_000_000_000) / u64::from(sample_rate_hz);
        let block_dur_sec = (period_frames as f64) / f64::from(sample_rate_hz);
        Self {
            num_speakers,
            t_ambient_c,
            block_dur_ns,
            block_dur_sec,
            speakers: spk_arr,
            dt_coil,
            dt_magnet,
            clock: BoottimeTracker::new(),
        }
    }

    fn apply_cooling_ns(&mut self, cool_ns: u64) {
        if cool_ns == 0 {
            return;
        }
        let dt_sec = (cool_ns as f64) * 1.0e-9;
        for i in 0..self.num_speakers {
            let dc = (-dt_sec / self.speakers[i].tau_coil_s).exp();
            let dm = (-dt_sec / self.speakers[i].tau_magnet_s).exp();
            if dc.is_finite() && (0.0..=1.0).contains(&dc) {
                let next = self.dt_coil[i] * dc;
                self.dt_coil[i] = if next < SUBNORMAL_FLOOR { 0.0 } else { next };
            }
            if dm.is_finite() && (0.0..=1.0).contains(&dm) {
                let next = self.dt_magnet[i] * dm;
                self.dt_magnet[i] = if next < SUBNORMAL_FLOOR { 0.0 } else { next };
            }
        }
    }

    /// Decay strictly during genuine idle/silence/sleep intervals via `CLOCK_BOOTTIME`.
    fn advance_idle(&mut self, now_boottime_ns: u64) {
        let dt_ns = self.clock.advance_idle(now_boottime_ns);
        self.apply_cooling_ns(dt_ns);
    }

    /// Update coil and magnet temperatures for one sense block with measured non-negative
    /// electrical power `p_heat_w[i] >= 0.0` at `now_boottime_ns`.
    fn update_block(&mut self, p_heat_w: &[f64; MAX_SENSE_SPEAKERS], now_boottime_ns: u64) -> bool {
        let (idle_ns, active_cool_ns) =
            self.clock
                .advance_for_block(now_boottime_ns, self.block_dur_ns, false);
        self.apply_cooling_ns(idle_ns);
        let active_cool_sec = (active_cool_ns as f64) * 1.0e-9;

        for i in 0..self.num_speakers {
            let p = p_heat_w[i];
            if !p.is_finite() || p < 0.0 {
                return false;
            }
            let spk = &self.speakers[i];
            let cool_c = if active_cool_ns == 0 {
                1.0
            } else {
                (-active_cool_sec / spk.tau_coil_s).exp().clamp(0.0, 1.0)
            };
            let cool_m = if active_cool_ns == 0 {
                1.0
            } else {
                (-active_cool_sec / spk.tau_magnet_s).exp().clamp(0.0, 1.0)
            };
            let heat_c = (1.0 - (-self.block_dur_sec / spk.tau_coil_s).exp()).clamp(0.0, 1.0);
            let heat_m = (1.0 - (-self.block_dur_sec / spk.tau_magnet_s).exp()).clamp(0.0, 1.0);

            let next_c = self.dt_coil[i] * cool_c + p * spk.tr_coil_k_per_w * heat_c;
            let next_m = self.dt_magnet[i] * cool_m + p * spk.tr_magnet_k_per_w * heat_m;
            if !next_c.is_finite() || !next_m.is_finite() || next_c < 0.0 || next_m < 0.0 {
                return false;
            }
            self.dt_coil[i] = if next_c < SUBNORMAL_FLOOR { 0.0 } else { next_c };
            self.dt_magnet[i] = if next_m < SUBNORMAL_FLOOR { 0.0 } else { next_m };
        }
        true
    }

    #[inline]
    fn temp_c(&self, spk: usize) -> f64 {
        self.t_ambient_c + self.dt_coil[spk] + self.dt_magnet[spk]
    }
}

/// Independent above-resonance 2nd-order Butterworth HPF pair for V and I sense channels.
#[derive(Debug, Clone)]
struct SenseHpfBank {
    v_hp: [BiquadState; MAX_SENSE_SPEAKERS],
    i_hp: [BiquadState; MAX_SENSE_SPEAKERS],
}

impl SenseHpfBank {
    fn new(sample_rate_hz: u32, sense_hp_hz: u32) -> Result<Self, LimiterError> {
        let coeffs = BiquadCoeffs::butterworth_highpass(sample_rate_hz, sense_hp_hz)?;
        Ok(Self {
            v_hp: [BiquadState::new(coeffs); MAX_SENSE_SPEAKERS],
            i_hp: [BiquadState::new(coeffs); MAX_SENSE_SPEAKERS],
        })
    }

    fn reset(&mut self) {
        for f in &mut self.v_hp {
            f.reset();
        }
        for f in &mut self.i_hp {
            f.reset();
        }
    }
}

/// Per-speaker metrics extracted from one raw `S16_LE` sense period.
#[derive(Debug, Clone, Copy, Default)]
struct SenseBlockMetrics {
    v_rms: f64,
    p_elec_w: f64,
    saturated_samples: usize,
    r_hat_ohm: Option<f64>,
}

/// Extract electrical metrics from raw interleaved `S16_LE` sense samples for one speaker
/// using the caller's own independent `SenseHpfBank`.
fn analyze_speaker_sense_block(
    sense_samples: &[i16],
    sense_channels: usize,
    period_frames: usize,
    spk_idx: usize,
    spk: &SpeakerThermalParams,
    min_sense_current_a: f64,
    hpf: &mut SenseHpfBank,
) -> Option<SenseBlockMetrics> {
    if sense_samples.len() != period_frames.saturating_mul(sense_channels) || period_frames == 0 {
        return None;
    }
    let mut sum_v_sq = 0.0_f64;
    let mut sum_p = 0.0_f64;
    let mut sum_i_hp_sq = 0.0_f64;
    let mut sum_v_hp_sq = 0.0_f64;
    let mut sum_p_hp = 0.0_f64;
    let mut saturated = 0usize;

    for frame in sense_samples.chunks_exact(sense_channels) {
        let raw_i = frame[spk.is_chan];
        let raw_v = frame[spk.vs_chan];
        if raw_i == i16::MIN || raw_i == i16::MAX || raw_v == i16::MIN || raw_v == i16::MAX {
            saturated += 1;
        }
        let i_a = (f64::from(raw_i) / S16_FULL_SCALE) * spk.is_scale_a;
        let v_v = (f64::from(raw_v) / S16_FULL_SCALE) * spk.vs_scale_v;
        sum_v_sq += v_v * v_v;
        sum_p += v_v * i_a;

        let i_f = hpf.i_hp[spk_idx].process_checked(i_a)?;
        let v_f = hpf.v_hp[spk_idx].process_checked(v_v)?;
        sum_i_hp_sq += i_f * i_f;
        sum_v_hp_sq += v_f * v_f;
        sum_p_hp += v_f * i_f;
    }

    let inv_n = 1.0 / (period_frames as f64);
    let v_rms = (sum_v_sq * inv_n).sqrt();
    let p_elec_w = sum_p * inv_n;
    let i_hp_mean_sq = sum_i_hp_sq * inv_n;
    let v_hp_mean_sq = sum_v_hp_sq * inv_n;
    let p_hp_mean = sum_p_hp * inv_n;

    if !v_rms.is_finite() || !p_elec_w.is_finite() || !i_hp_mean_sq.is_finite() {
        return None;
    }

    let i_hp_rms = i_hp_mean_sq.sqrt();
    let v_hp_rms = v_hp_mean_sq.sqrt();
    let r_hat_ohm = if i_hp_rms >= min_sense_current_a && v_hp_rms > 0.0 {
        let pf = p_hp_mean / (v_hp_rms * i_hp_rms);
        if pf.is_finite() && (MIN_POWER_FACTOR..=1.05).contains(&pf) {
            let r = p_hp_mean / i_hp_mean_sq;
            if r.is_finite() && r > 0.0 {
                Some(r)
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    Some(SenseBlockMetrics {
        v_rms,
        p_elec_w,
        saturated_samples: saturated,
        r_hat_ohm,
    })
}

/// Completely independent Stage 2b sense safety verifier.
///
/// Owns its OWN two-stage thermal ODE, its OWN monotonic `CLOCK_BOOTTIME` tracker,
/// its OWN above-resonance HPF, its OWN recent playback RMS ring, and its OWN fault
/// counters. Reads ONLY raw `S16_LE` sense samples and final quantized `i32` playback
/// samples — NEVER reading governor `T_eff`, `T_model`, `T_meas`, or gain!
#[derive(Debug, Clone)]
pub struct SenseSafetyVerifier {
    num_speakers: usize,
    sense_channels: usize,
    period_frames: usize,
    speakers: [SpeakerThermalParams; MAX_SENSE_SPEAKERS],
    min_sense_current_a: f64,
    r_min_ratio: f64,
    r_max_ratio: f64,
    expected_v_full_scale_v: f64,
    v_match_min_ratio: f64,
    v_match_max_ratio: f64,

    thermal: TwoStageThermalState,
    hpf: SenseHpfBank,
    playback_ring: PlaybackRmsRing,
    t_ver_meas: [f64; MAX_SENSE_SPEAKERS],
    rail_sat_consec: [u32; MAX_SENSE_SPEAKERS],
    neg_power_consec: [u32; MAX_SENSE_SPEAKERS],
    impedance_bad_consec: [u32; MAX_SENSE_SPEAKERS],
    v_mismatch_consec: [u32; MAX_SENSE_SPEAKERS],
}

impl SenseSafetyVerifier {
    pub fn new(
        cfg: &ThermalSenseConfig,
        sample_rate_hz: u32,
        playback_channels: usize,
        period_frames: usize,
    ) -> Result<Self, LimiterError> {
        let mut spk_arr = [SpeakerThermalParams::zeroed(); MAX_SENSE_SPEAKERS];
        for (i, &s) in cfg.speakers.iter().enumerate() {
            spk_arr[i] = s;
        }
        // Verifier initializes HOT at `t_limit - t_headroom` (matching Stage 2a's exact
        // verifier_headroom hot-start principle: never false-trips at Stage 2a floor on
        // block 0, yet immediately catches hot-start bypass or physical overheating!).
        let thermal = TwoStageThermalState::new_hot(
            &cfg.speakers,
            cfg.t_ambient_c,
            sample_rate_hz,
            period_frames,
            true,
        );
        let hpf = SenseHpfBank::new(sample_rate_hz, cfg.sense_hp_hz)?;
        Ok(Self {
            num_speakers: cfg.speakers.len(),
            sense_channels: cfg.sense_channels,
            period_frames,
            speakers: spk_arr,
            min_sense_current_a: cfg.min_sense_current_a,
            r_min_ratio: cfg.r_min_ratio,
            r_max_ratio: cfg.r_max_ratio,
            expected_v_full_scale_v: cfg.expected_v_full_scale_v,
            v_match_min_ratio: cfg.v_match_min_ratio,
            v_match_max_ratio: cfg.v_match_max_ratio,
            thermal,
            hpf,
            playback_ring: PlaybackRmsRing::new(playback_channels),
            t_ver_meas: [cfg.t_ambient_c; MAX_SENSE_SPEAKERS],
            rail_sat_consec: [0; MAX_SENSE_SPEAKERS],
            neg_power_consec: [0; MAX_SENSE_SPEAKERS],
            impedance_bad_consec: [0; MAX_SENSE_SPEAKERS],
            v_mismatch_consec: [0; MAX_SENSE_SPEAKERS],
        })
    }

    /// Reset transient audio/sense filters and per-grant fault streaks (NEVER resets
    /// persistent two-stage coil+magnet temperatures!).
    pub fn reset_audio_path(&mut self) {
        self.hpf.reset();
        self.playback_ring.reset();
        self.rail_sat_consec = [0; MAX_SENSE_SPEAKERS];
        self.neg_power_consec = [0; MAX_SENSE_SPEAKERS];
        self.impedance_bad_consec = [0; MAX_SENSE_SPEAKERS];
        self.v_mismatch_consec = [0; MAX_SENSE_SPEAKERS];
    }

    /// Advance independent verifier thermal clock during idle silence / sleep.
    pub fn advance_clock(&mut self, now_boottime_ns: u64) {
        self.thermal.advance_idle(now_boottime_ns);
    }

    /// Record final quantized `i32` playback samples directly into verifier's own ring.
    pub fn record_playback_block(&mut self, quantized_playback: &[i32]) {
        self.playback_ring.push_quantized_block(quantized_playback);
    }

    /// Independently verify one raw `S16_LE` sense period at monotonic `now_boottime_ns`.
    /// Returns `Ok(max_t_ver_c)` or `Err(SenseElectricalFault)` on ANY Class B fault
    /// or hard thermal limit breach (`T_ver > t_limit`).
    pub fn verify_sense_period(
        &mut self,
        sense_samples: &[i16],
        now_boottime_ns: u64,
    ) -> Result<f64, SenseElectricalFault> {
        let expected_len = self.period_frames.saturating_mul(self.sense_channels);
        if sense_samples.len() != expected_len {
            return Err(SenseElectricalFault::InvalidSenseData);
        }

        let mut p_heat_w = [0.0_f64; MAX_SENSE_SPEAKERS];

        for i in 0..self.num_speakers {
            let spk = self.speakers[i];
            let Some(m) = analyze_speaker_sense_block(
                sense_samples,
                self.sense_channels,
                self.period_frames,
                i,
                &spk,
                self.min_sense_current_a,
                &mut self.hpf,
            ) else {
                return Err(SenseElectricalFault::InvalidSenseData);
            };

            // 1. Rail / ADC saturation check.
            if m.saturated_samples >= RAIL_SAT_MIN_SAMPLES {
                self.rail_sat_consec[i] = self.rail_sat_consec[i].saturating_add(1);
                if self.rail_sat_consec[i] >= RAIL_SAT_FAULT_BLOCKS {
                    return Err(SenseElectricalFault::RailSaturation {
                        speaker: i,
                        saturated_samples: m.saturated_samples,
                    });
                }
            } else {
                self.rail_sat_consec[i] = 0;
            }

            // 2. Inverted polarity / negative electrical power check.
            let (pb_min, pb_max, pb_full) = self.playback_ring.window_min_max(spk.playback_chan);
            let v_pred_min = pb_min * self.expected_v_full_scale_v;
            let v_pred_max = pb_max * self.expected_v_full_scale_v;
            let active_pb = v_pred_max >= V_MATCH_MIN_ACTIVE_V;

            if active_pb && m.p_elec_w < -NEG_POWER_THRESH_W {
                self.neg_power_consec[i] = self.neg_power_consec[i].saturating_add(1);
                if self.neg_power_consec[i] >= NEG_POWER_FAULT_BLOCKS {
                    return Err(SenseElectricalFault::InvertedPolarity {
                        speaker: i,
                        power_w: m.p_elec_w,
                    });
                }
            } else {
                self.neg_power_consec[i] = 0;
            }

            // 3. 7th fault class: sense voltage vs. playback prediction mismatch check.
            let high_mismatch = m.v_rms >= V_MATCH_MIN_ACTIVE_V
                && m.v_rms > v_pred_max * self.v_match_max_ratio + 0.05;
            let low_mismatch = pb_full
                && v_pred_min >= V_MATCH_MIN_ACTIVE_V
                && m.v_rms < v_pred_min * self.v_match_min_ratio;
            if high_mismatch || low_mismatch {
                self.v_mismatch_consec[i] = self.v_mismatch_consec[i].saturating_add(1);
                if self.v_mismatch_consec[i] >= V_MATCH_FAULT_BLOCKS {
                    return Err(SenseElectricalFault::VoltagePredictionMismatch {
                        speaker: i,
                        v_meas_rms: m.v_rms,
                        v_pred_min_rms: v_pred_min,
                        v_pred_max_rms: v_pred_max,
                    });
                }
            } else {
                self.v_mismatch_consec[i] = 0;
            }

            // 4. Out-of-range coil impedance check (shorted coil / open circuit).
            if let Some(r_hat) = m.r_hat_ohm {
                let r_min = spk.z_nominal_ohm * self.r_min_ratio;
                let r_max = spk.z_nominal_ohm * self.r_max_ratio;
                if r_hat < r_min || r_hat > r_max {
                    self.impedance_bad_consec[i] = self.impedance_bad_consec[i].saturating_add(1);
                    if self.impedance_bad_consec[i] >= IMPEDANCE_FAULT_BLOCKS {
                        return Err(SenseElectricalFault::ImpedanceOutOfRange {
                            speaker: i,
                            r_hat_ohm: r_hat,
                            r_min_ohm: r_min,
                            r_max_ohm: r_max,
                        });
                    }
                } else {
                    self.impedance_bad_consec[i] = 0;
                    let t_raw = T_REF_C + (r_hat / spk.z_nominal_ohm - 1.0) / spk.alpha_t_20c;
                    if t_raw.is_finite() {
                        let alpha = if t_raw > self.t_ver_meas[i] {
                            T_MEAS_EMA_UP
                        } else {
                            T_MEAS_EMA_DOWN
                        };
                        self.t_ver_meas[i] += alpha * (t_raw - self.t_ver_meas[i]);
                    }
                }
            }

            // Never allow negative power to cool the thermal model.
            p_heat_w[i] = m.p_elec_w.max(0.0);
        }

        // 5. Independent two-stage thermal ODE update & hard `t_limit` enforcement.
        if !self.thermal.update_block(&p_heat_w, now_boottime_ns) {
            return Err(SenseElectricalFault::InvalidSenseData);
        }

        let mut max_t_ver = 0.0_f64;
        for i in 0..self.num_speakers {
            let t_model = self.thermal.temp_c(i);
            let t_ver = t_model.max(self.t_ver_meas[i]);
            if !t_ver.is_finite() {
                return Err(SenseElectricalFault::InvalidSenseData);
            }
            if t_ver > self.speakers[i].t_limit_c {
                return Err(SenseElectricalFault::ThermalLimitBreach {
                    speaker: i,
                    t_ver_c: t_ver,
                    t_limit_c: self.speakers[i].t_limit_c,
                });
            }
            if t_ver > max_t_ver {
                max_t_ver = t_ver;
            }
        }
        Ok(max_t_ver)
    }

    #[cfg(test)]
    pub(crate) fn model_temp_c(&self, spk: usize) -> f64 {
        self.thermal.temp_c(spk)
    }

    #[cfg(test)]
    pub(crate) fn meas_temp_c(&self, spk: usize) -> f64 {
        self.t_ver_meas[spk]
    }
}

/// Stage 2b closed-loop thermal governor (completely separate from `SenseSafetyVerifier`).
///
/// Tracks per-speaker `T_model` (initialized HOT at `t_limit`), `T_meas` (with explicit
/// hot-side `r_tolerance_margin_c`), enforces `T_eff = max(T_model, T_meas)` stereo-linked
/// via `MAX` across all speaker coils, and computes Stage 2b continuous RMS target above
/// Stage 2a's qualified `rms_ceiling_cdb` ONLY while fresh valid sense is arriving.
#[derive(Debug, Clone)]
struct ThermalSenseGovernor {
    num_speakers: usize,
    sense_channels: usize,
    period_frames: usize,
    stage2a_rms_cdb: i32,
    stage2b_max_rms_cdb: i32,
    t_hysteresis_c: f64,
    min_sense_current_a: f64,
    r_tolerance_margin_c: f64,
    r_min_ratio: f64,
    r_max_ratio: f64,
    speakers: [SpeakerThermalParams; MAX_SENSE_SPEAKERS],

    thermal: TwoStageThermalState,
    hpf: SenseHpfBank,
    t_meas: [f64; MAX_SENSE_SPEAKERS],
    t_meas_valid: [bool; MAX_SENSE_SPEAKERS],
    valid_gated_blocks: u32,
    last_valid_gated_ns: Option<u64>,
    sense_capture_active: bool,
    t_eff_max_c: f64,
    t_meas_max_c: f64,
    /// Effective continuous RMS cap in `cdB` requested by Stage 2b.
    effective_rms_cdb: i32,
    /// Extra pullback below Stage 2a floor in `cdB` (>= 0) only if measured coil temp
    /// itself exceeds `t_target` (never triggered by cool-ambient hot-start alone).
    emergency_pullback_cdb: i32,
    /// True iff Stage 2b is currently actively authorizing headroom above Stage 2a floor.
    stage2b_active: bool,
    #[cfg(test)]
    forced_cold_for_test: bool,
}

impl ThermalSenseGovernor {
    fn new(
        cfg: &ThermalSenseConfig,
        stage2a_rms_cdb: i32,
        sample_rate_hz: u32,
        period_frames: usize,
    ) -> Result<Self, LimiterError> {
        let mut spk_arr = [SpeakerThermalParams::zeroed(); MAX_SENSE_SPEAKERS];
        let mut max_limit = cfg.t_ambient_c;
        for (i, &s) in cfg.speakers.iter().enumerate() {
            spk_arr[i] = s;
            if s.t_limit_c > max_limit {
                max_limit = s.t_limit_c;
            }
        }
        // Governor initializes HOT at `t_limit` so startup grants 0 dB above Stage 2a floor
        // until real cooling + valid IV-sense confirm coil headroom!
        let thermal = TwoStageThermalState::new_hot(
            &cfg.speakers,
            cfg.t_ambient_c,
            sample_rate_hz,
            period_frames,
            false,
        );
        let hpf = SenseHpfBank::new(sample_rate_hz, cfg.sense_hp_hz)?;
        Ok(Self {
            num_speakers: cfg.speakers.len(),
            sense_channels: cfg.sense_channels,
            period_frames,
            stage2a_rms_cdb,
            stage2b_max_rms_cdb: cfg.max_rms_cdb,
            t_hysteresis_c: cfg.t_hysteresis_c,
            min_sense_current_a: cfg.min_sense_current_a,
            r_tolerance_margin_c: cfg.r_tolerance_margin_c,
            r_min_ratio: cfg.r_min_ratio,
            r_max_ratio: cfg.r_max_ratio,
            speakers: spk_arr,
            thermal,
            hpf,
            t_meas: [cfg.t_ambient_c; MAX_SENSE_SPEAKERS],
            t_meas_valid: [false; MAX_SENSE_SPEAKERS],
            valid_gated_blocks: 0,
            last_valid_gated_ns: None,
            sense_capture_active: false,
            t_eff_max_c: max_limit,
            t_meas_max_c: cfg.t_ambient_c,
            effective_rms_cdb: stage2a_rms_cdb,
            emergency_pullback_cdb: 0,
            stage2b_active: false,
            #[cfg(test)]
            forced_cold_for_test: false,
        })
    }

    fn reset_audio_path(&mut self) {
        self.hpf.reset();
        self.valid_gated_blocks = 0;
        self.last_valid_gated_ns = None;
        self.sense_capture_active = false;
        self.stage2b_active = false;
        self.effective_rms_cdb = self.stage2a_rms_cdb;
        self.emergency_pullback_cdb = 0;
    }

    fn note_sense_started(&mut self) {
        self.hpf.reset();
        self.valid_gated_blocks = 0;
        self.last_valid_gated_ns = None;
        self.sense_capture_active = true;
        self.stage2b_active = false;
        self.effective_rms_cdb = self.stage2a_rms_cdb;
        self.emergency_pullback_cdb = 0;
    }

    fn note_sense_stopped(&mut self) {
        self.sense_capture_active = false;
        self.valid_gated_blocks = 0;
        self.last_valid_gated_ns = None;
        self.stage2b_active = false;
        self.effective_rms_cdb = self.stage2a_rms_cdb;
        self.emergency_pullback_cdb = 0;
    }

    fn advance_clock(&mut self, now_boottime_ns: u64) {
        self.thermal.advance_idle(now_boottime_ns);
        // Check if noise-gate freshness expired.
        self.check_freshness(now_boottime_ns);
    }

    fn check_freshness(&mut self, now_boottime_ns: u64) {
        if !self.sense_capture_active {
            self.stage2b_active = false;
            self.effective_rms_cdb = self.stage2a_rms_cdb;
            return;
        }
        let fresh = match self.last_valid_gated_ns {
            Some(prev) => matches!(
                now_boottime_ns.checked_sub(prev),
                Some(dt) if dt <= MAX_BELOW_NOISE_GATE_NS
            ),
            None => false,
        };
        if !fresh || self.valid_gated_blocks < MIN_VALID_SENSE_BLOCKS {
            self.stage2b_active = false;
            self.effective_rms_cdb = self.stage2a_rms_cdb;
        }
    }

    fn ingest_sense_period(
        &mut self,
        sense_samples: &[i16],
        now_boottime_ns: u64,
        latched_to_stage2a: bool,
    ) -> bool {
        let mut p_heat_w = [0.0_f64; MAX_SENSE_SPEAKERS];
        let mut any_gated_valid = false;

        for i in 0..self.num_speakers {
            let spk = self.speakers[i];
            let Some(m) = analyze_speaker_sense_block(
                sense_samples,
                self.sense_channels,
                self.period_frames,
                i,
                &spk,
                self.min_sense_current_a,
                &mut self.hpf,
            ) else {
                return false;
            };
            p_heat_w[i] = m.p_elec_w.max(0.0);

            if let Some(r_hat) = m.r_hat_ohm {
                let r_min = spk.z_nominal_ohm * self.r_min_ratio;
                let r_max = spk.z_nominal_ohm * self.r_max_ratio;
                if r_hat >= r_min && r_hat <= r_max {
                    any_gated_valid = true;
                    let t_raw = T_REF_C + (r_hat / spk.z_nominal_ohm - 1.0) / spk.alpha_t_20c;
                    let t_hot_biased = t_raw + self.r_tolerance_margin_c;
                    if t_hot_biased.is_finite() {
                        if !self.t_meas_valid[i] {
                            self.t_meas[i] = t_hot_biased;
                            self.t_meas_valid[i] = true;
                        } else {
                            let alpha = if t_hot_biased > self.t_meas[i] {
                                T_MEAS_EMA_UP
                            } else {
                                T_MEAS_EMA_DOWN
                            };
                            self.t_meas[i] += alpha * (t_hot_biased - self.t_meas[i]);
                        }
                    }
                }
            }
        }

        if !self.thermal.update_block(&p_heat_w, now_boottime_ns) {
            return false;
        }

        if any_gated_valid {
            self.valid_gated_blocks = self.valid_gated_blocks.saturating_add(1);
            self.last_valid_gated_ns = Some(now_boottime_ns);
        }

        self.recompute_headroom(now_boottime_ns, latched_to_stage2a);
        true
    }

    fn recompute_headroom(&mut self, now_boottime_ns: u64, latched_to_stage2a: bool) {
        #[cfg(test)]
        if self.forced_cold_for_test {
            self.t_eff_max_c = 20.0;
            self.t_meas_max_c = 20.0;
            self.stage2b_active = self.sense_capture_active && !latched_to_stage2a;
            self.effective_rms_cdb = if self.stage2b_active {
                self.stage2b_max_rms_cdb
            } else {
                self.stage2a_rms_cdb
            };
            self.emergency_pullback_cdb = 0;
            return;
        }

        let mut t_eff_max = f64::NEG_INFINITY;
        let mut t_meas_max = f64::NEG_INFINITY;
        let mut min_margin_to_target = f64::INFINITY;
        let mut max_meas_over_target = 0.0_f64;
        let mut min_headroom = f64::INFINITY;

        for i in 0..self.num_speakers {
            let spk = &self.speakers[i];
            let t_model = self.thermal.temp_c(i);
            let t_meas = if self.t_meas_valid[i] {
                self.t_meas[i]
            } else {
                self.thermal.t_ambient_c
            };
            // STRICT MAXIMUM: T_eff = max(T_model, T_meas), never cooled by an observer!
            let t_eff = t_model.max(t_meas);
            let t_target = spk.t_limit_c - spk.t_headroom_c;
            let margin = t_target - t_eff;
            if t_eff > t_eff_max {
                t_eff_max = t_eff;
            }
            if t_meas > t_meas_max {
                t_meas_max = t_meas;
            }
            if margin < min_margin_to_target {
                min_margin_to_target = margin;
            }
            if t_meas > t_target {
                let over = t_meas - t_target;
                if over > max_meas_over_target {
                    max_meas_over_target = over;
                }
            }
            if spk.t_headroom_c < min_headroom {
                min_headroom = spk.t_headroom_c;
            }
        }

        self.t_eff_max_c = t_eff_max;
        self.t_meas_max_c = t_meas_max;

        let fresh = match self.last_valid_gated_ns {
            Some(prev) => matches!(
                now_boottime_ns.checked_sub(prev),
                Some(dt) if dt <= MAX_BELOW_NOISE_GATE_NS
            ),
            None => false,
        };

        if latched_to_stage2a
            || !self.sense_capture_active
            || !fresh
            || self.valid_gated_blocks < MIN_VALID_SENSE_BLOCKS
        {
            self.stage2b_active = false;
            self.effective_rms_cdb = self.stage2a_rms_cdb;
            self.emergency_pullback_cdb = 0;
            return;
        }

        // Stage 2b is verified active! Extra headroom above Stage 2a floor scales smoothly
        // from 1.0 when `T_eff <= t_target - t_hysteresis` down to 0.0 at `T_eff >= t_target`.
        self.stage2b_active = true;
        let extra_max_cdb = (self.stage2b_max_rms_cdb - self.stage2a_rms_cdb).max(0);
        let frac = if min_margin_to_target <= 0.0 {
            0.0
        } else if min_margin_to_target >= self.t_hysteresis_c {
            1.0
        } else {
            min_margin_to_target / self.t_hysteresis_c
        };
        let extra_cdb = ((extra_max_cdb as f64) * frac).floor() as i32;
        self.effective_rms_cdb = (self.stage2a_rms_cdb + extra_cdb)
            .clamp(self.stage2a_rms_cdb, self.stage2b_max_rms_cdb);

        // If real measured coil temperature itself exceeds t_target (not merely hot-start
        // T_model), apply additional protective pullback below Stage 2a floor so the coil
        // stays strictly below t_limit.
        if max_meas_over_target > 0.0 && min_headroom > 0.0 {
            let sev = (max_meas_over_target / min_headroom).clamp(0.0, 1.0);
            self.emergency_pullback_cdb = (sev * 1800.0).round() as i32;
        } else {
            self.emergency_pullback_cdb = 0;
        }
    }
}

/// Complete Stage 2b closed-loop thermal sense subsystem embedded in `ProtectionCore`.
///
/// Combines:
/// - `governor`: Stage 2b headroom controller (`T_eff = max(T_model, T_meas)`),
/// - `verifier`: completely independent `SenseSafetyVerifier`,
/// - `transient_faults`: Class A 3-in-10-min Stage 2a latch tracker.
#[derive(Debug, Clone)]
pub struct ThermalSenseCore {
    governor: ThermalSenseGovernor,
    verifier: SenseSafetyVerifier,
    transient_faults: TransientFaultTracker,
    stage2b_max_rms_cdb: i32,
    sense_channels: usize,
    max_sense_stall_periods: u32,
}

/// Snapshot of the Stage 2b RMS ceiling decision returned to `ProtectionCore`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stage2bRmsDecision {
    /// True iff Stage 2b currently has valid, fresh IV-sense authorizing `verifier_rms_cap_cdb`.
    pub(crate) stage2b_active: bool,
    /// Effective governor RMS target cap (before subtracting `verifier_headroom_cdb`).
    pub(crate) governor_rms_cap_cdb: i32,
    /// Hard digital RMS cap enforced by `OutputSafetyVerifier` (`stage2b.max_rms_cdb` when
    /// active, snapping immediately back to Stage 2a `protection.rms_ceiling_cdb` on fallback).
    pub(crate) verifier_rms_cap_cdb: i32,
    /// True when `T_eff >= t_target` or real measured overheat requires instantaneous pullback.
    pub(crate) instantaneous_pullback: bool,
}

impl ThermalSenseCore {
    pub fn new(
        cfg: &ThermalSenseConfig,
        prot: &ProtectionConfig,
        sample_rate_hz: u32,
        playback_channels: usize,
        period_frames: usize,
        ceiling_cdb: i32,
    ) -> Result<Self, LimiterError> {
        cfg.validate(prot, sample_rate_hz, playback_channels, ceiling_cdb)?;
        let governor =
            ThermalSenseGovernor::new(cfg, prot.rms_ceiling_cdb, sample_rate_hz, period_frames)?;
        let verifier =
            SenseSafetyVerifier::new(cfg, sample_rate_hz, playback_channels, period_frames)?;
        Ok(Self {
            governor,
            verifier,
            transient_faults: TransientFaultTracker::new(),
            stage2b_max_rms_cdb: cfg.max_rms_cdb,
            sense_channels: cfg.sense_channels,
            max_sense_stall_periods: cfg.max_sense_stall_periods,
        })
    }

    #[must_use]
    pub const fn sense_channels(&self) -> usize {
        self.sense_channels
    }

    #[must_use]
    pub const fn max_sense_stall_periods(&self) -> u32 {
        self.max_sense_stall_periods
    }

    #[must_use]
    pub const fn is_latched_to_stage2a(&self) -> bool {
        self.transient_faults.is_latched_to_stage2a()
    }

    #[must_use]
    pub const fn is_stage2b_active(&self) -> bool {
        self.governor.stage2b_active && !self.transient_faults.is_latched_to_stage2a()
    }

    #[must_use]
    pub(crate) fn current_decision(&self) -> Stage2bRmsDecision {
        let active = self.is_stage2b_active();
        let gov_cap = if active {
            self.governor
                .effective_rms_cdb
                .saturating_sub(self.governor.emergency_pullback_cdb)
                .max(MIN_CEILING_CDB)
        } else {
            self.governor.stage2a_rms_cdb
        };
        let ver_cap = if active {
            self.stage2b_max_rms_cdb
        } else {
            self.governor.stage2a_rms_cdb
        };
        let instantaneous_pullback = self.governor.emergency_pullback_cdb > 0
            || (active && self.governor.effective_rms_cdb == self.governor.stage2a_rms_cdb);
        Stage2bRmsDecision {
            stage2b_active: active,
            governor_rms_cap_cdb: gov_cap,
            verifier_rms_cap_cdb: ver_cap,
            instantaneous_pullback,
        }
    }

    /// Reset transient audio/sense filters on release/silence (NEVER resets persistent
    /// two-stage coil+magnet thermal states!).
    pub fn reset_audio_path(&mut self) {
        self.governor.reset_audio_path();
        self.verifier.reset_audio_path();
    }

    pub fn note_sense_capture_started(&mut self) {
        self.governor.note_sense_started();
        self.verifier.reset_audio_path();
    }

    pub fn note_sense_capture_stopped(&mut self) {
        self.governor.note_sense_stopped();
        self.verifier.reset_audio_path();
    }

    /// Advance BOTH governor and independent verifier thermal clocks during idle silence/sleep.
    pub fn advance_thermal_clock(&mut self, now_boottime_ns: u64) {
        self.governor.advance_clock(now_boottime_ns);
        self.verifier.advance_clock(now_boottime_ns);
    }

    /// Record final quantized `i32` playback samples into the independent verifier's
    /// bounded delay ring (used for 7th fault class V-sense vs. playback prediction check).
    pub fn record_playback_block(&mut self, quantized_playback: &[i32]) {
        self.verifier.record_playback_block(quantized_playback);
    }

    /// Record a Class A transient sense fault; immediately snaps Stage 2b back to Stage 2a
    /// floor and returns `true` if 3 transient faults occurred within 10 minutes (permanent
    /// Stage 2a latch until next service restart).
    pub fn record_transient_fault(&mut self, now_boottime_ns: u64) -> bool {
        let latched = self.transient_faults.record_fault(now_boottime_ns);
        self.note_sense_capture_stopped();
        latched
    }

    /// Ingest one raw `S16_LE` sense period at monotonic `now_boottime_ns`.
    ///
    /// Runs the completely independent `SenseSafetyVerifier` FIRST; on ANY electrical
    /// fault or verifier thermal breach, returns `Err(SenseElectricalFault)` immediately.
    pub(crate) fn process_sense_period(
        &mut self,
        sense_samples: &[i16],
        now_boottime_ns: u64,
    ) -> Result<Stage2bRmsDecision, SenseElectricalFault> {
        // 1. Independent SenseSafetyVerifier runs FIRST (never reads governor state!).
        let _t_ver = self
            .verifier
            .verify_sense_period(sense_samples, now_boottime_ns)?;

        // 2. Governor updates its own independent thermal model + T_meas + headroom.
        let latched = self.transient_faults.is_latched_to_stage2a();
        if !self
            .governor
            .ingest_sense_period(sense_samples, now_boottime_ns, latched)
        {
            return Err(SenseElectricalFault::InvalidSenseData);
        }
        Ok(self.current_decision())
    }

    #[cfg(test)]
    pub(crate) fn governor_t_eff_c(&self) -> f64 {
        self.governor.t_eff_max_c
    }

    #[cfg(test)]
    pub(crate) fn governor_model_temp_c(&self, spk: usize) -> f64 {
        self.governor.thermal.temp_c(spk)
    }

    #[cfg(test)]
    pub(crate) fn verifier_model_temp_c(&self, spk: usize) -> f64 {
        self.verifier.model_temp_c(spk)
    }

    #[cfg(test)]
    pub(crate) fn verifier_meas_temp_c(&self, spk: usize) -> f64 {
        self.verifier.meas_temp_c(spk)
    }

    /// Adversarial test hook: force governor to report cold `20 °C` and request full
    /// Stage 2b headroom while leaving independent `SenseSafetyVerifier` untouched!
    #[cfg(test)]
    pub(crate) fn force_cold_governor_for_test(&mut self) {
        self.governor.forced_cold_for_test = true;
        self.governor.recompute_headroom(0, self.transient_faults.is_latched_to_stage2a());
    }
}

// --- Persistent boot-scoped electrical-fault latch file helpers (`O_NOFOLLOW | O_CLOEXEC`) ---

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const LATCH_O_NOFOLLOW: i32 = 0o400_000;
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const LATCH_O_NOFOLLOW: i32 = 0o100_000;
#[cfg(target_os = "macos")]
const LATCH_O_NOFOLLOW: i32 = 0x0100;

#[cfg(target_os = "linux")]
const LATCH_O_CLOEXEC: i32 = 0o2_000_000;
#[cfg(target_os = "macos")]
const LATCH_O_CLOEXEC: i32 = 0x0100_0000;

/// Check whether `<state_dir>/electrical-fault.latch` exists.
///
/// Refuses symlinked directories or symlinked latch paths fail-closed.
pub fn check_electrical_fault_latch_in(state_dir: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(state_dir) {
        Ok(m) => {
            if m.file_type().is_symlink() || !m.file_type().is_dir() {
                return Err(format!(
                    "refusing symlink or non-directory state dir {}",
                    state_dir.display()
                ));
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(format!("stat state dir {}: {e}", state_dir.display())),
    }

    let latch_path = state_dir.join(ELECTRICAL_FAULT_LATCH_FILE);
    match fs::symlink_metadata(&latch_path) {
        Ok(m) => {
            if m.file_type().is_symlink() || !m.file_type().is_file() {
                return Err(format!(
                    "refusing symlink or non-regular latch file {}",
                    latch_path.display()
                ));
            }
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("stat latch file {}: {e}", latch_path.display())),
    }
}

/// Write and `fsync` `<state_dir>/electrical-fault.latch` using `O_NOFOLLOW | O_CLOEXEC`
/// and mode `0600` (contains ONLY the concise fault code, NEVER raw sense samples).
pub fn write_electrical_fault_latch_in(state_dir: &Path, reason_code: &str) -> Result<(), String> {
    match fs::symlink_metadata(state_dir) {
        Ok(m) => {
            if m.file_type().is_symlink() || !m.file_type().is_dir() {
                return Err(format!(
                    "refusing symlink or non-directory state dir {}",
                    state_dir.display()
                ));
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            fs::create_dir_all(state_dir)
                .map_err(|err| format!("create state dir {}: {err}", state_dir.display()))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(state_dir, fs::Permissions::from_mode(0o700))
                    .map_err(|err| format!("chmod state dir {}: {err}", state_dir.display()))?;
            }
        }
        Err(e) => return Err(format!("stat state dir {}: {e}", state_dir.display())),
    }

    let latch_path = state_dir.join(ELECTRICAL_FAULT_LATCH_FILE);
    let mut opts = OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
        #[cfg(any(
            all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
            target_os = "macos"
        ))]
        opts.custom_flags(LATCH_O_NOFOLLOW | LATCH_O_CLOEXEC);
    }

    let mut file = opts
        .open(&latch_path)
        .map_err(|e| format!("open latch file {}: {e}", latch_path.display()))?;
    let sanitized: String = reason_code
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':' | ' '))
        .take(128)
        .collect();
    writeln!(file, "electrical_fault={sanitized}")
        .map_err(|e| format!("write latch file {}: {e}", latch_path.display()))?;
    file.sync_all()
        .map_err(|e| format!("fsync latch file {}: {e}", latch_path.display()))?;

    // Best-effort directory fsync so the directory entry persists cleanly.
    let mut dir_opts = OpenOptions::new();
    dir_opts.read(true);
    #[cfg(any(
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
        target_os = "macos"
    ))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        dir_opts.custom_flags(LATCH_O_NOFOLLOW | LATCH_O_CLOEXEC);
    }
    if let Ok(dir_file) = dir_opts.open(state_dir) {
        let _ = dir_file.sync_all();
    }
    // Verify regular file post-open.
    let meta = File::open(&latch_path)
        .and_then(|f| f.metadata())
        .map_err(|e| format!("verify latch file {}: {e}", latch_path.display()))?;
    if !meta.file_type().is_file() {
        return Err(format!("latch {} is not a regular file", latch_path.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limiter::{max_sample_for_cdb, LimiterConfig, SpeakerLimiter};
    use std::f64::consts::PI;

    const BLOCK_NS: u64 = 5_333_333;
    const FS: u32 = 48_000;
    const PERIOD: usize = 256;

    /// J313 Stage 2b thermal sense config converted from MIT 2.0.2 `j313.conf`.
    pub(crate) fn j313_thermal_sense_cfg() -> ThermalSenseConfig {
        let left = SpeakerThermalParams {
            tr_coil_k_per_w: 29.00,
            tr_magnet_k_per_w: 36.00,
            tau_coil_s: 2.40,
            tau_magnet_s: 80.00,
            t_limit_c: 120.0,
            t_headroom_c: 15.0,
            z_nominal_ohm: 4.90,
            alpha_t_20c: 0.0037,
            is_scale_a: 3.75,
            vs_scale_v: 14.0,
            is_chan: 0,
            vs_chan: 1,
            playback_chan: 0,
        };
        let right = SpeakerThermalParams {
            is_chan: 2,
            vs_chan: 3,
            playback_chan: 1,
            ..left
        };
        ThermalSenseConfig {
            sense_pcm_device: 2,
            sense_channels: 4,
            max_rms_cdb: -1500,
            t_ambient_c: 50.0,
            t_hysteresis_c: 5.0,
            sense_hp_hz: 400,
            min_sense_current_a: 0.05,
            r_tolerance_margin_c: 8.0,
            r_min_ratio: 0.60,
            r_max_ratio: 2.50,
            expected_v_full_scale_v: 8.92,
            v_match_min_ratio: 0.65,
            v_match_max_ratio: 1.50,
            max_sense_stall_periods: 4,
            speakers: vec![left, right],
        }
    }

    pub(crate) fn j313_stage2a_prot() -> ProtectionConfig {
        ProtectionConfig {
            excursion_hp_hz: 150,
            rms_ceiling_cdb: -1800,
            thermal_tau_ms: 3_000,
            lookahead_frames: 96,
            lookahead_release_ms: 60,
            verifier_headroom_cdb: 50,
            sub_hp_ceiling_cdb: -2200,
        }
    }

    /// Deterministic two-stage speaker coil physical simulator with:
    /// - Temperature-dependent resistance `R(T) = R_cold * (1 + alpha * (T - 20))`
    /// - Optional unit-to-unit `R_cold` scaling (`r_cold_scale`, e.g. `0.90` or `1.10`)
    /// - Optional ambient temperature (`t_ambient_actual`, e.g. `0 °C`, `25 °C`, `50 °C`)
    /// - Optional inductive phase shift / motional back-EMF resistive boost
    /// - Optional fault injections (shorted coil, open circuit, rail saturation, inverted
    ///   polarity, voltage scale mismatch).
    struct PhysicalSpeakerSim {
        cfg: ThermalSenseConfig,
        t_ambient_actual: f64,
        r_cold_scale: f64,
        dt_coil: [f64; 2],
        dt_magnet: [f64; 2],
        v_scale_fault: f64,
        i_scale_fault: f64,
        invert_current: bool,
        force_rail_sat: bool,
        override_r_ohm: Option<f64>,
        inductance_lag_alpha: f64,
        motional_extra_r_ohm: f64,
        prev_i: [f64; 2],
    }

    impl PhysicalSpeakerSim {
        fn new(cfg: ThermalSenseConfig, t_ambient_actual: f64, r_cold_scale: f64) -> Self {
            Self {
                cfg,
                t_ambient_actual,
                r_cold_scale,
                dt_coil: [0.0; 2],
                dt_magnet: [0.0; 2],
                v_scale_fault: 1.0,
                i_scale_fault: 1.0,
                invert_current: false,
                force_rail_sat: false,
                override_r_ohm: None,
                inductance_lag_alpha: 0.0,
                motional_extra_r_ohm: 0.0,
                prev_i: [0.0; 2],
            }
        }

        fn true_coil_temp_c(&self, ch: usize) -> f64 {
            self.t_ambient_actual + self.dt_coil[ch] + self.dt_magnet[ch]
        }

        fn synth_sense_block(&mut self, playback_i32: &[i32], out_sense_s16: &mut [i16]) {
            out_sense_s16.fill(0);
            let inv_fs = 1.0 / f64::from(i32::MAX);
            let dt_block = (PERIOD as f64) / f64::from(FS);

            let mut p_sum = [0.0_f64; 2];
            for (f, pb_frame) in playback_i32.as_chunks::<2>().0.iter().enumerate() {
                let s_off = f * 4;
                for ch in 0..2 {
                    let spk = &self.cfg.speakers[ch];
                    let y = f64::from(pb_frame[ch]) * inv_fs;
                    let v_amp = y * self.cfg.expected_v_full_scale_v;
                    let t_c = self.true_coil_temp_c(ch);
                    let r_actual = self.override_r_ohm.unwrap_or_else(|| {
                        let r_cold = spk.z_nominal_ohm * self.r_cold_scale;
                        r_cold * (1.0 + spk.alpha_t_20c * (t_c - T_REF_C))
                            + self.motional_extra_r_ohm
                    });
                    let i_res = v_amp / r_actual;
                    // Optional voice-coil inductance 1-pole lag: i[n] = (1-a)*i_res + a*i[n-1].
                    let i_true = (1.0 - self.inductance_lag_alpha) * i_res
                        + self.inductance_lag_alpha * self.prev_i[ch];
                    self.prev_i[ch] = i_true;
                    p_sum[ch] += v_amp * i_true;

                    let v_sensed = v_amp * self.v_scale_fault;
                    let i_sensed = if self.invert_current {
                        -i_true * self.i_scale_fault
                    } else {
                        i_true * self.i_scale_fault
                    };

                    let (q_i, q_v) = if self.force_rail_sat {
                        (i16::MAX, i16::MAX)
                    } else {
                        let qi = ((i_sensed / spk.is_scale_a) * S16_FULL_SCALE)
                            .round()
                            .clamp(f64::from(i16::MIN), f64::from(i16::MAX))
                            as i16;
                        let qv = ((v_sensed / spk.vs_scale_v) * S16_FULL_SCALE)
                            .round()
                            .clamp(f64::from(i16::MIN), f64::from(i16::MAX))
                            as i16;
                        (qi, qv)
                    };
                    out_sense_s16[s_off + spk.is_chan] = q_i;
                    out_sense_s16[s_off + spk.vs_chan] = q_v;
                }
            }

            // Advance physical two-stage coil+magnet ODE.
            for ch in 0..2 {
                let spk = &self.cfg.speakers[ch];
                let p_avg = (p_sum[ch] / (PERIOD as f64)).max(0.0);
                let dc = (-dt_block / spk.tau_coil_s).exp();
                let dm = (-dt_block / spk.tau_magnet_s).exp();
                self.dt_coil[ch] =
                    self.dt_coil[ch] * dc + p_avg * spk.tr_coil_k_per_w * (1.0 - dc);
                self.dt_magnet[ch] =
                    self.dt_magnet[ch] * dm + p_avg * spk.tr_magnet_k_per_w * (1.0 - dm);
            }
        }
    }

    fn make_tone_block(freq_hz: f64, blk_idx: u64) -> Vec<i32> {
        let mut buf = vec![0i32; PERIOD * 2];
        for f in 0..PERIOD {
            let t = (blk_idx * PERIOD as u64 + f as u64) as f64 / f64::from(FS);
            let s = ((2.0 * PI * freq_hz * t).sin() * f64::from(i32::MAX)).round() as i32;
            buf[2 * f] = s;
            buf[2 * f + 1] = s;
        }
        buf
    }

    fn make_square_block() -> Vec<i32> {
        let mut buf = vec![0i32; PERIOD * 2];
        for f in 0..PERIOD {
            let s = if (f / 4).is_multiple_of(2) {
                i32::MAX
            } else {
                -i32::MAX
            };
            buf[2 * f] = s;
            buf[2 * f + 1] = s;
        }
        buf
    }

    fn stage2b_limiter(ts_cfg: ThermalSenseConfig) -> SpeakerLimiter {
        SpeakerLimiter::new(LimiterConfig {
            sample_rate_hz: FS,
            channels: 2,
            period_frames: PERIOD,
            ceiling_cdb: -1500,
            dc_blocker_hz: 20,
            idle_release_ms: 500,
            dsp: None,
            protection: Some(j313_stage2a_prot()),
            thermal_sense: Some(ts_cfg),
        })
        .expect("construct Stage 2b limiter")
    }

    #[test]
    fn normal_stage2b_opens_headroom_above_stage2a_while_holding_coil_under_target_and_peak_cap() {
        let mut ts_cfg = j313_thermal_sense_cfg();
        // Choose thermal resistances so sustained Stage 2b (-16.5 dBFS, ~0.32 W) heats above
        // t_target (105 C) within ~2 s while Stage 2a floor (-18.5 dBFS, ~0.20 W) stays safely below.
        for s in &mut ts_cfg.speakers {
            s.tr_coil_k_per_w = 185.0;
            s.tr_magnet_k_per_w = 36.0;
            s.tau_coil_s = 1.2;
            s.tau_magnet_s = 15.0;
        }
        let mut lim = stage2b_limiter(ts_cfg.clone());
        let mut sim = PhysicalSpeakerSim::new(ts_cfg, 50.0, 1.0);
        let sq = make_square_block();
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];
        let max_peak = max_sample_for_cdb(-1500);

        // Start after 10 minutes idle so hot-start governor cools to ambient 50 °C.
        let mut now_ns = 1_000_000_000_u64;
        lim.advance_thermal_clock(now_ns);
        now_ns += 600_000_000_000;
        lim.advance_thermal_clock(now_ns);
        lim.note_sense_capture_started();

        let mut saw_above_stage2a = false;
        let mut max_rms_db = -120.0_f64;
        let mut final_rms_db = -120.0_f64;

        // Run 6 seconds of full-scale square wave (1125 blocks).
        for blk in 0..1125_u64 {
            now_ns += BLOCK_NS;
            let block = lim
                .process_block_at(&sq, &mut out, now_ns)
                .expect("Stage 2b normal operation must never trip verifier");
            assert!(block.peak_abs() <= max_peak, "peak cap -15 dBFS exceeded");

            let mut sum_sq = 0.0_f64;
            for f in block.samples().as_chunks::<2>().0 {
                let s = f64::from(f[0]) / f64::from(i32::MAX);
                sum_sq += s * s;
            }
            let rms_db = 10.0 * (sum_sq / (PERIOD as f64)).max(1e-12).log10();
            if blk > 20 && rms_db > max_rms_db {
                max_rms_db = rms_db;
            }
            if rms_db > -17.5 {
                saw_above_stage2a = true;
            }
            final_rms_db = rms_db;

            lim.record_playback_block(block.samples());
            sim.synth_sense_block(block.samples(), &mut sense);
            lim.process_sense_period(&sense, now_ns)
                .expect("valid sense period");
            sense.fill(0);
        }

        assert!(
            saw_above_stage2a,
            "Stage 2b should grant extra continuous RMS headroom above Stage 2a (-18 dBFS) when cool (max_rms={max_rms_db:.2} dBFS)"
        );
        assert!(
            sim.true_coil_temp_c(0) <= 107.0 && sim.true_coil_temp_c(0) < 120.0,
            "physical coil temp {} C exceeded safe target",
            sim.true_coil_temp_c(0)
        );
        assert!(
            final_rms_db < max_rms_db - 0.5,
            "Stage 2b must throttle RMS back down as coil approaches t_target (max={max_rms_db:.2}, final={final_rms_db:.2})"
        );
    }

    #[test]
    fn hot_start_plays_at_stage2a_floor_and_never_silences_music_or_false_trips() {
        let ts_cfg = j313_thermal_sense_cfg();
        let mut lim = stage2b_limiter(ts_cfg.clone());
        let mut sim = PhysicalSpeakerSim::new(ts_cfg, 25.0, 1.0);
        let sq = make_square_block();
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];

        // Brand-new process start (HOT at 120 C in governor, 105 C in verifier).
        {
            let ts = lim
                .protection_ref_for_test()
                .unwrap()
                .thermal_sense_ref_for_test()
                .unwrap();
            assert!((ts.governor_model_temp_c(0) - 120.0).abs() < 1e-6);
            assert!((ts.verifier_model_temp_c(0) - 105.0).abs() < 1e-6);
            assert!((ts.verifier_meas_temp_c(0) - 50.0).abs() < 1e-6);
        }
        let mut now_ns = 10_000_000_000_u64;
        lim.note_sense_capture_started();

        for blk in 0..200_u64 {
            let block = lim
                .process_block_at(&sq, &mut out, now_ns)
                .expect("hot-start must never false-trip verifier");
            let mut sum_sq = 0.0_f64;
            for f in block.samples().as_chunks::<2>().0 {
                let s = f64::from(f[0]) / f64::from(i32::MAX);
                sum_sq += s * s;
            }
            let rms_db = 10.0 * (sum_sq / (PERIOD as f64)).max(1e-12).log10();
            if blk >= 5 {
                // Must stay audible at Stage 2a floor (~-18.5 dBFS), NEVER silenced and NEVER above -18.0 dBFS!
                assert!(
                    rms_db > -21.0 && rms_db <= -18.0,
                    "hot-start block {blk} RMS {rms_db:.2} dBFS should hold Stage 2a floor"
                );
            }
            lim.record_playback_block(block.samples());
            sim.synth_sense_block(block.samples(), &mut sense);
            lim.process_sense_period(&sense, now_ns)
                .expect("hot-start sense must pass cleanly");
            sense.fill(0);
            now_ns += BLOCK_NS;
        }
    }

    #[test]
    fn cold_ambient_0c_and_unit_r_cold_variation_and_motion_inductance_bias_hot_without_false_trip() {
        // 1. 0 °C cold ambient with -10% unit-to-unit R_cold: must NOT false-trip R_min,
        //    and T_eff = max(T_model, T_meas) still tracks safely on the hot side via P_elec!
        let ts_cfg = j313_thermal_sense_cfg();
        let mut lim_cold = stage2b_limiter(ts_cfg.clone());
        let mut sim_cold = PhysicalSpeakerSim::new(ts_cfg.clone(), 0.0, 0.90);
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];
        let mut now_ns = 1_000_000_000_u64;
        lim_cold.advance_thermal_clock(now_ns);
        now_ns += 600_000_000_000;
        lim_cold.advance_thermal_clock(now_ns);
        lim_cold.note_sense_capture_started();

        for blk in 0..100_u64 {
            now_ns += BLOCK_NS;
            let tone = make_tone_block(1_000.0, blk);
            let block = lim_cold.process_block_at(&tone, &mut out, now_ns).unwrap();
            lim_cold.record_playback_block(block.samples());
            sim_cold.synth_sense_block(block.samples(), &mut sense);
            lim_cold
                .process_sense_period(&sense, now_ns)
                .expect("0 C cold ambient with -10% R_cold must NEVER false-trip R_min");
            sense.fill(0);
        }
        let t_eff_cold = lim_cold
            .protection_ref_for_test()
            .unwrap()
            .thermal_sense_ref_for_test()
            .unwrap()
            .governor_t_eff_c();
        assert!(
            t_eff_cold >= sim_cold.true_coil_temp_c(0),
            "T_eff ({t_eff_cold:.1} C) must stay >= true cold coil temp ({:.1} C)",
            sim_cold.true_coil_temp_c(0)
        );

        // 2. +10% unit R_cold + cone motion resistive back-EMF + voice-coil inductance lag:
        //    proves T_meas + r_tolerance_margin_c biases strictly to the HOT side!
        let mut lim_hot_bias = stage2b_limiter(ts_cfg.clone());
        let mut sim_bias = PhysicalSpeakerSim::new(ts_cfg, 50.0, 1.05);
        sim_bias.motional_extra_r_ohm = 0.20;
        sim_bias.inductance_lag_alpha = 0.08;
        let mut now_b = 1_000_000_000_u64;
        lim_hot_bias.advance_thermal_clock(now_b);
        now_b += 600_000_000_000;
        lim_hot_bias.advance_thermal_clock(now_b);
        lim_hot_bias.note_sense_capture_started();

        for blk in 0..80_u64 {
            now_b += BLOCK_NS;
            let tone = make_tone_block(1_000.0, blk);
            let block = lim_hot_bias.process_block_at(&tone, &mut out, now_b).unwrap();
            lim_hot_bias.record_playback_block(block.samples());
            sim_bias.synth_sense_block(block.samples(), &mut sense);
            lim_hot_bias
                .process_sense_period(&sense, now_b)
                .expect("nominal motion/inductance must pass");
            sense.fill(0);
        }
        let t_eff_bias = lim_hot_bias
            .protection_ref_for_test()
            .unwrap()
            .thermal_sense_ref_for_test()
            .unwrap()
            .governor_t_eff_c();
        assert!(
            t_eff_bias > sim_bias.true_coil_temp_c(0) + 5.0,
            "motion/inductance/+R_cold + hot-side margin must bias T_eff ({t_eff_bias:.1} C) strictly HOT of true temp ({:.1} C)",
            sim_bias.true_coil_temp_c(0)
        );
    }

    #[test]
    fn all_four_class_b_electrical_faults_including_6db_scale_mismatch_trip_verifier() {
        let ts_cfg = j313_thermal_sense_cfg();
        let sq = make_square_block();
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];

        // Helper to warm up a healthy stream for 20 blocks so playback delay ring is full.
        let mut run_fault_case = |configure_sim: &dyn Fn(&mut PhysicalSpeakerSim)| -> SenseElectricalFault {
            let mut lim = stage2b_limiter(ts_cfg.clone());
            let mut sim = PhysicalSpeakerSim::new(ts_cfg.clone(), 50.0, 1.0);
            let mut now_ns = 1_000_000_000_u64;
            lim.advance_thermal_clock(now_ns);
            now_ns += 600_000_000_000;
            lim.advance_thermal_clock(now_ns);
            lim.note_sense_capture_started();
            for _ in 0..20 {
                now_ns += BLOCK_NS;
                let block = lim.process_block_at(&sq, &mut out, now_ns).unwrap();
                lim.record_playback_block(block.samples());
                sim.synth_sense_block(block.samples(), &mut sense);
                lim.process_sense_period(&sense, now_ns).unwrap();
                sense.fill(0);
            }
            configure_sim(&mut sim);
            for _ in 0..30 {
                now_ns += BLOCK_NS;
                let block = lim.process_block_at(&sq, &mut out, now_ns).unwrap();
                lim.record_playback_block(block.samples());
                sim.synth_sense_block(block.samples(), &mut sense);
                let res = lim.process_sense_period(&sense, now_ns);
                sense.fill(0);
                if let Err(fault) = res {
                    return fault;
                }
            }
            panic!("expected Class B electrical fault to trip within 30 blocks");
        };

        // 1a. Shorted coil (R = 1.5 ohm < 0.60 * 4.90 = 2.94 ohm).
        let f_short = run_fault_case(&|sim| sim.override_r_ohm = Some(1.5));
        assert!(matches!(
            f_short,
            SenseElectricalFault::ImpedanceOutOfRange { .. }
        ));

        // 1b. Open circuit / high impedance (R = 18.0 ohm > 2.50 * 4.90 = 12.25 ohm).
        let f_open = run_fault_case(&|sim| sim.override_r_ohm = Some(18.0));
        assert!(matches!(
            f_open,
            SenseElectricalFault::ImpedanceOutOfRange { .. }
        ));

        // 2. Rail / ADC saturation (pinned at i16::MAX).
        let f_rail = run_fault_case(&|sim| sim.force_rail_sat = true);
        assert!(matches!(
            f_rail,
            SenseElectricalFault::RailSaturation { .. }
        ));

        // 3. Inverted polarity / negative power.
        let f_pol = run_fault_case(&|sim| sim.invert_current = true);
        assert!(matches!(
            f_pol,
            SenseElectricalFault::InvertedPolarity { .. }
        ));

        // 4a. 7th fault class: -6 dB amp-gain / joint V+I scale mismatch (0.5x V & I, so R_hat
        //     looks completely normal — ONLY playback-voltage prediction mismatch catches it!).
        let f_scale_lo = run_fault_case(&|sim| {
            sim.v_scale_fault = 0.5;
            sim.i_scale_fault = 0.5;
        });
        assert!(
            matches!(f_scale_lo, SenseElectricalFault::VoltagePredictionMismatch { .. }),
            "expected VoltagePredictionMismatch for -6 dB joint scale error, got {f_scale_lo:?}"
        );

        // 4b. 7th fault class: +6 dB amp-gain / joint V+I scale mismatch (2.0x V & I).
        let f_scale_hi = run_fault_case(&|sim| {
            sim.v_scale_fault = 2.0;
            sim.i_scale_fault = 2.0;
        });
        assert!(
            matches!(f_scale_hi, SenseElectricalFault::VoltagePredictionMismatch { .. }),
            "expected VoltagePredictionMismatch for +6 dB joint scale error, got {f_scale_hi:?}"
        );

        // 4c. 7th fault class: -6 dB V-only scale mismatch (0.5x V_sense alone) is also caught
        //     as VoltagePredictionMismatch before impedance check.
        let f_v_only = run_fault_case(&|sim| sim.v_scale_fault = 0.5);
        assert!(
            matches!(f_v_only, SenseElectricalFault::VoltagePredictionMismatch { .. }),
            "expected VoltagePredictionMismatch for -6 dB V-only error, got {f_v_only:?}"
        );
    }

    #[test]
    fn independent_sense_verifier_catches_overheat_even_when_governor_is_forced_cold() {
        let mut ts_cfg = j313_thermal_sense_cfg();
        // Thermal parameters where forced-cold governor at Stage 2b (~0.32 W) drives coil
        // above 120 C within ~3 s while an intact governor throttles cleanly under 105 C.
        for s in &mut ts_cfg.speakers {
            s.tr_coil_k_per_w = 180.0;
            s.tr_magnet_k_per_w = 120.0;
            s.tau_coil_s = 0.8;
            s.tau_magnet_s = 2.0;
        }
        let mut lim = stage2b_limiter(ts_cfg.clone());
        let mut sim = PhysicalSpeakerSim::new(ts_cfg, 50.0, 1.0);
        let sq = make_square_block();
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];
        let mut now_ns = 1_000_000_000_u64;
        lim.note_sense_capture_started();

        // Force governor permanently cold (`20 C`) so it never throttles!
        lim.protection_mut_for_test()
            .unwrap()
            .thermal_sense_mut_for_test()
            .unwrap()
            .force_cold_governor_for_test();

        let mut caught = None;
        for _ in 0..800 {
            now_ns += BLOCK_NS;
            let block = lim.process_block_at(&sq, &mut out, now_ns).unwrap();
            lim.record_playback_block(block.samples());
            sim.synth_sense_block(block.samples(), &mut sense);
            let res = lim.process_sense_period(&sense, now_ns);
            sense.fill(0);
            if let Err(fault) = res {
                caught = Some(fault);
                break;
            }
        }
        assert!(
            matches!(caught, Some(SenseElectricalFault::ThermalLimitBreach { .. })),
            "independent SenseSafetyVerifier MUST catch overheat when governor is broken/cold, got {caught:?}"
        );
    }

    #[test]
    fn transient_fault_tracker_latches_stage2a_after_three_in_ten_minutes_and_handles_clock_rollover() {
        let mut tracker = TransientFaultTracker::new();
        assert!(!tracker.is_latched_to_stage2a());

        // 2 faults inside 10 min -> not latched yet.
        assert!(!tracker.record_fault(100_000_000_000));
        assert!(!tracker.record_fault(200_000_000_000));
        assert!(!tracker.is_latched_to_stage2a());

        // 3rd fault > 10 min after the 1st -> 1st expires, still only 2 in window!
        assert!(!tracker.record_fault(100_000_000_000 + TRANSIENT_FAULT_WINDOW_NS + 1));
        assert!(!tracker.is_latched_to_stage2a());

        // Backward clock jump counts fail-closed as inside window -> 3rd fault latches permanently!
        assert!(tracker.record_fault(150_000_000_000));
        assert!(tracker.is_latched_to_stage2a());
    }

    #[test]
    fn noise_gate_timeout_falls_back_to_stage2a_floor_immediately() {
        let ts_cfg = j313_thermal_sense_cfg();
        let mut lim = stage2b_limiter(ts_cfg.clone());
        let mut sim = PhysicalSpeakerSim::new(ts_cfg, 50.0, 1.0);
        let sq = make_square_block();
        let quiet = vec![0i32; PERIOD * 2];
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];
        let mut now_ns = 1_000_000_000_u64;
        lim.advance_thermal_clock(now_ns);
        now_ns += 600_000_000_000;
        lim.advance_thermal_clock(now_ns);
        lim.note_sense_capture_started();

        // Activate Stage 2b with valid loud sense.
        for _ in 0..10 {
            now_ns += BLOCK_NS;
            let block = lim.process_block_at(&sq, &mut out, now_ns).unwrap();
            lim.record_playback_block(block.samples());
            sim.synth_sense_block(block.samples(), &mut sense);
            lim.process_sense_period(&sense, now_ns).unwrap();
            sense.fill(0);
        }
        assert!(
            lim.protection_ref_for_test()
                .unwrap()
                .thermal_sense_ref_for_test()
                .unwrap()
                .is_stage2b_active(),
            "Stage 2b should be active while valid sense arrives"
        );

        // Stay below noise gate for > MAX_BELOW_NOISE_GATE_NS (2.0 s).
        now_ns += MAX_BELOW_NOISE_GATE_NS + BLOCK_NS;
        let _ = lim.process_block_at(&quiet, &mut out, now_ns).unwrap();
        sim.synth_sense_block(&quiet, &mut sense);
        let dec = lim.process_sense_period(&sense, now_ns).unwrap();
        sense.fill(0);
        assert!(
            !dec.stage2b_active && dec.verifier_rms_cap_cdb == -1800,
            "below-noise-gate timeout must immediately fall back to Stage 2a floor (-18.00 dBFS)"
        );
    }

    #[test]
    fn latch_file_write_check_and_symlink_refusal() {
        let mut dir = std::env::temp_dir();
        dir.push(format!(
            "rouge-stage2b-latch-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        assert!(!check_electrical_fault_latch_in(&dir).unwrap());
        write_electrical_fault_latch_in(&dir, "voltage_prediction_mismatch").unwrap();
        assert!(check_electrical_fault_latch_in(&dir).unwrap());

        let contents = fs::read_to_string(dir.join(ELECTRICAL_FAULT_LATCH_FILE)).unwrap();
        assert_eq!(contents.trim(), "electrical_fault=voltage_prediction_mismatch");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(dir.join(ELECTRICAL_FAULT_LATCH_FILE))
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);

            // Symlink latch file must be refused by both check and write!
            let sym_dir = dir.join("sym");
            fs::create_dir_all(&sym_dir).unwrap();
            let target = dir.join("target.txt");
            fs::write(&target, b"x").unwrap();
            std::os::unix::fs::symlink(&target, sym_dir.join(ELECTRICAL_FAULT_LATCH_FILE)).unwrap();
            assert!(check_electrical_fault_latch_in(&sym_dir).is_err());
            assert!(write_electrical_fault_latch_in(&sym_dir, "short").is_err());
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
