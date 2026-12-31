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
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;
use std::sync::atomic::{compiler_fence, Ordering};

use crate::limiter::{
    BiquadCoeffs, BiquadState, LimiterError, MAX_CHANNELS, MAX_SAMPLE_RATE_HZ, MIN_CEILING_CDB,
    MIN_SAMPLE_RATE_HZ, SUBNORMAL_FLOOR,
};
use crate::protection::{butterworth_lowpass, BoottimeTracker, ProtectionConfig};

/// Privacy-hardened `i16` buffer for raw IV-sense samples.
///
/// Zeroes every sample using `core::ptr::write_volatile` followed by a `SeqCst`
/// compiler fence on explicit clears AND automatically on `Drop`, ensuring LLVM
/// cannot dead-store-eliminate zeroing and no `?` / early return can leave raw
/// speaker-sense samples resident in heap memory.
#[derive(Debug)]
pub struct ZeroizeI16Buf {
    buf: Vec<i16>,
}

impl ZeroizeI16Buf {
    #[must_use]
    pub fn new(len: usize) -> Self {
        Self {
            buf: vec![0i16; len],
        }
    }

    #[must_use]
    #[inline]
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    #[must_use]
    #[inline]
    pub fn as_slice(&self) -> &[i16] {
        &self.buf
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [i16] {
        &mut self.buf
    }

    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut i16 {
        self.buf.as_mut_ptr()
    }

    /// Volatile-zero every sample in the buffer so the compiler cannot elide scrubbing.
    #[inline]
    pub fn zeroize_volatile(&mut self) {
        for slot in &mut self.buf {
            // SAFETY: `slot` is a valid, aligned `&mut i16` inside `self.buf`.
            unsafe { core::ptr::write_volatile(slot, 0) };
        }
        compiler_fence(Ordering::SeqCst);
    }
}

impl Drop for ZeroizeI16Buf {
    fn drop(&mut self) {
        self.zeroize_volatile();
    }
}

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
/// Minimum high-pass cutoff for above-resonance live impedance estimation.
pub const MIN_SENSE_HP_HZ: u32 = 200;
pub const MAX_SENSE_HP_HZ: u32 = 2_000;
/// 2nd-order Butterworth low-pass corner cascaded with `sense_hp_hz` on BOTH V and I
/// so live resistance, open/short, and inverted-polarity checks operate strictly in the
/// mid-band (`400..2500 Hz` on `j313`), rejecting high-frequency voice-coil inductance
/// and V/I sampling skew while keeping broadband V*I for thermal modeling.
pub const SENSE_LP_HZ: u32 = 2_500;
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

/// Maximum capacity of recent quantized playback block RMS values kept for delay-tolerant
/// V-sense vs. playback prediction verification (`hw_buffer_periods + 2 = 10` periods =
/// `53.3 ms` on `j313`, tightly matching the 8-period / 2048-frame hw buffer + 2-period margin).
pub const MAX_PLAYBACK_DELAY_RING: usize = 10;
/// Reference temperature in °C for `z_nominal_ohm` and `alpha_t_20c` (MIT 2.0.2 `j313.conf`).
const T_REF_C: f64 = 20.0;
/// Full-scale divisor for signed 16-bit PCM sense samples (`S16_LE`).
const S16_FULL_SCALE: f64 = 32_768.0;
/// Minimum normalized V/I power factor required to accept a live impedance measurement.
const MIN_POWER_FACTOR: f64 = 0.50;
/// Minimum valid gated sense blocks per driven speaker before Stage 2b unlocks extra headroom.
const MIN_VALID_SENSE_BLOCKS: u32 = 2;
/// Minimum saturated ADC samples (`i16::MIN` or `i16::MAX`) in one block to flag rail clipping.
const RAIL_SAT_MIN_SAMPLES: usize = 16;
/// Consecutive blocks required to trip Class B rail/ADC saturation fault.
const RAIL_SAT_FAULT_BLOCKS: u32 = 2;
/// Band-limited RMS voltage threshold (Volts) below which high-current sense is classified as a dead short (`R_hat = 0`).
const DEAD_SHORT_MAX_V_BP_V: f64 = 1.0e-6;
/// Minimum band-limited RMS voltage (Volts) to classify near-zero current as an open-circuit fault
/// (active even at `-30 dBFS`, where nominal sine V_rms ~= 0.19-0.20 V).
const V_OPEN_CIRCUIT_MIN_V: f64 = 0.15;
/// True open-circuit apparent impedance multiplier over `z_nominal_ohm` (`~39.2 ohm` on `j313`),
/// detecting genuinely missing/near-zero current without false-tripping on 2-3x inductive/resonant humps.
const OPEN_CIRCUIT_R_MULT: f64 = 8.0;
/// Minimum band-limited RMS voltage (Volts) for adaptive inverted-polarity negative power check
/// (catches inverted polarity at BOTH `-30 dBFS` and `-15 dBFS` while rejecting noise).
const NEG_POWER_MIN_V_BP_V: f64 = 0.10;
/// Minimum negative power magnitude floor (Watts) for level-adaptive inverted-polarity detection.
const NEG_POWER_MIN_FLOOR_W: f64 = 0.002;
/// Fraction of nominal `V_hp_rms^2 / z_nominal_ohm` used for level-adaptive negative power threshold.
const NEG_POWER_RATIO: f64 = 0.25;
/// Consecutive blocks required to trip Class B inverted polarity fault.
const NEG_POWER_FAULT_BLOCKS: u32 = 3;
/// Consecutive fault blocks required to trip Class B shorted/open impedance fault.
const IMPEDANCE_FAULT_BLOCKS: u32 = 4;
/// Maximum elapsed window (ns) between impedance fault hits before resetting the counter
/// so disconnected intermittent hits hours apart cannot accumulate into a false boot latch.
const IMPEDANCE_FAULT_WINDOW_NS: u64 = 500_000_000;
/// Minimum predicted or measured voltage RMS (Volts) for active 7th fault class check.
const V_MATCH_MIN_ACTIVE_V: f64 = 0.15;
/// Consecutive blocks required to trip Class B sense-voltage vs. playback prediction mismatch.
const V_MATCH_FAULT_BLOCKS: u32 = 4;
/// Hot-biased asymmetric EMA smoothing factors for governor `T_meas` (fast rise, slow decay).
const T_MEAS_EMA_UP: f64 = 0.25;
const T_MEAS_EMA_DOWN: f64 = 0.05;
/// Fast upward tracking alpha for independent `SenseSafetyVerifier::t_ver_meas` so restart
/// or sudden overheat catches a hot coil promptly without lagging behind.
const T_VER_MEAS_EMA_UP: f64 = 0.50;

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
        let _ = butterworth_lowpass(sample_rate_hz, SENSE_LP_HZ)?;

        if !self.min_sense_current_a.is_finite()
            || !(0.005..=0.50).contains(&self.min_sense_current_a)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense min_sense_current_a {} outside 0.005..=0.50",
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
        let mut used_playback_ch = [false; MAX_CHANNELS];
        for (idx, spk) in self.speakers.iter().enumerate() {
            spk.validate(idx, self.t_ambient_c, self.sense_channels, playback_channels)?;
            if self.t_hysteresis_c >= spk.t_headroom_c {
                return Err(LimiterError::InvalidConfig(format!(
                    "thermal_sense t_hysteresis_c ({}) must be strictly less than speaker[{idx}].t_headroom_c ({})",
                    self.t_hysteresis_c, spk.t_headroom_c
                )));
            }
            if used_sense_ch[spk.is_chan] || used_sense_ch[spk.vs_chan] {
                return Err(LimiterError::InvalidConfig(format!(
                    "thermal_sense speaker[{idx}] reuses an already-assigned sense channel"
                )));
            }
            if used_playback_ch[spk.playback_chan] {
                return Err(LimiterError::InvalidConfig(format!(
                    "thermal_sense speaker[{idx}] reuses an already-assigned playback_chan {}",
                    spk.playback_chan
                )));
            }
            used_sense_ch[spk.is_chan] = true;
            used_sense_ch[spk.vs_chan] = true;
            used_playback_ch[spk.playback_chan] = true;
        }
        Ok(())
    }

    /// Standalone validation for `SenseSafetyVerifier::new` without requiring a `ProtectionConfig`.
    pub(crate) fn validate_standalone(
        &self,
        sample_rate_hz: u32,
        playback_channels: usize,
        period_frames: usize,
    ) -> Result<(), LimiterError> {
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "sample_rate_hz {sample_rate_hz} outside {MIN_SAMPLE_RATE_HZ}..={MAX_SAMPLE_RATE_HZ}"
            )));
        }
        if playback_channels == 0 || playback_channels > MAX_CHANNELS {
            return Err(LimiterError::InvalidConfig(format!(
                "playback_channels {playback_channels} outside 1..={MAX_CHANNELS}"
            )));
        }
        if period_frames == 0 {
            return Err(LimiterError::InvalidConfig(
                "period_frames must be non-zero".into(),
            ));
        }
        if !(2..=MAX_SENSE_CHANNELS).contains(&self.sense_channels) {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense sense_channels {} outside 2..={MAX_SENSE_CHANNELS}",
                self.sense_channels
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
        if !(MIN_SENSE_HP_HZ..=MAX_SENSE_HP_HZ).contains(&self.sense_hp_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense sense_hp_hz {} outside {MIN_SENSE_HP_HZ}..={MAX_SENSE_HP_HZ}",
                self.sense_hp_hz
            )));
        }
        let _ = BiquadCoeffs::butterworth_highpass(sample_rate_hz, self.sense_hp_hz)?;
        let _ = butterworth_lowpass(sample_rate_hz, SENSE_LP_HZ)?;
        if !self.min_sense_current_a.is_finite()
            || !(0.005..=0.50).contains(&self.min_sense_current_a)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense min_sense_current_a {} outside 0.005..=0.50",
                self.min_sense_current_a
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
        if self.speakers.is_empty() || self.speakers.len() > MAX_SENSE_SPEAKERS {
            return Err(LimiterError::InvalidConfig(format!(
                "thermal_sense speakers count {} outside 1..={MAX_SENSE_SPEAKERS}",
                self.speakers.len()
            )));
        }
        let mut used_sense_ch = [false; MAX_SENSE_CHANNELS];
        let mut used_playback_ch = [false; MAX_CHANNELS];
        for (idx, spk) in self.speakers.iter().enumerate() {
            spk.validate(idx, self.t_ambient_c, self.sense_channels, playback_channels)?;
            if self.t_hysteresis_c >= spk.t_headroom_c {
                return Err(LimiterError::InvalidConfig(format!(
                    "thermal_sense t_hysteresis_c ({}) must be strictly less than speaker[{idx}].t_headroom_c ({})",
                    self.t_hysteresis_c, spk.t_headroom_c
                )));
            }
            if used_sense_ch[spk.is_chan] || used_sense_ch[spk.vs_chan] {
                return Err(LimiterError::InvalidConfig(format!(
                    "thermal_sense speaker[{idx}] reuses an already-assigned sense channel"
                )));
            }
            if used_playback_ch[spk.playback_chan] {
                return Err(LimiterError::InvalidConfig(format!(
                    "thermal_sense speaker[{idx}] reuses an already-assigned playback_chan {}",
                    spk.playback_chan
                )));
            }
            used_sense_ch[spk.is_chan] = true;
            used_sense_ch[spk.vs_chan] = true;
            used_playback_ch[spk.playback_chan] = true;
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
    /// Sense capture returned a read I/O error (`-EIO` / `-ENODEV` / short read).
    IoError,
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
            SenseTransientFault::IoError => f.write_str("sense capture I/O error"),
        }
    }
}

/// Non-latching outcome returned by [`SenseSafetyVerifier::verify_sense_period`] when no
/// Class B electrical fault or verified thermal breach occurred.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SenseVerifyStatus {
    /// Independent verifier confirms both thermal model and measured impedance are within limits.
    Ok { max_t_ver_c: f64 },
    /// Measured impedance temperature (`T_ver_meas`) alone exceeded `t_limit` on a cool coil
    /// (e.g. a tonal resonant impedance hump) without thermal-model corroboration or sustained
    /// high-power heating: immediately withdraws Stage 2b headroom back to Stage 2a floor
    /// without triggering a Class B boot latch.
    WithdrawStage2b { max_t_ver_c: f64 },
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
/// Zero heap allocations; sized to `hw_buffer_periods + 2` (`10` periods = `53.3 ms` on
/// `j313`, clamped to `2..=MAX_PLAYBACK_DELAY_RING`) to align V-sense measurements tightly
/// across the bounded hardware DMA buffer latency for the 7th fault class.
#[derive(Debug, Clone)]
struct PlaybackRmsRing {
    channels: usize,
    capacity: usize,
    ring: [[f64; MAX_CHANNELS]; MAX_PLAYBACK_DELAY_RING],
    pos: usize,
    filled: usize,
}

impl PlaybackRmsRing {
    fn new(channels: usize) -> Self {
        Self {
            channels,
            capacity: MAX_PLAYBACK_DELAY_RING,
            ring: [[0.0; MAX_CHANNELS]; MAX_PLAYBACK_DELAY_RING],
            pos: 0,
            filled: 0,
        }
    }

    fn set_capacity(&mut self, cap: usize) {
        self.capacity = cap.clamp(2, MAX_PLAYBACK_DELAY_RING);
        self.reset();
    }

    fn reset(&mut self) {
        self.ring = [[0.0; MAX_CHANNELS]; MAX_PLAYBACK_DELAY_RING];
        self.pos = 0;
        self.filled = 0;
    }

    /// Record one period of digital zeros (e.g. hardware grant prefill) so startup delay
    /// in `PlaybackRmsRing` matches the exact DAC output pipeline.
    fn push_zero_block(&mut self) {
        if self.channels == 0 {
            return;
        }
        self.ring[self.pos] = [0.0; MAX_CHANNELS];
        self.pos = (self.pos + 1) % self.capacity;
        if self.filled < self.capacity {
            self.filled += 1;
        }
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
        self.pos = (self.pos + 1) % self.capacity;
        if self.filled < self.capacity {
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
        let full = self.filled == self.capacity;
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
    /// Returns the validated elapsed monotonic nanoseconds (`0` on initial sample or
    /// backward/anomalous clock jumps).
    fn advance_idle(&mut self, now_boottime_ns: u64) -> u64 {
        let dt_ns = self.clock.advance_idle(now_boottime_ns);
        self.apply_cooling_ns(dt_ns);
        dt_ns
    }

    /// Update coil and magnet temperatures for one sense block with measured non-negative
    /// electrical power `p_heat_w[i] >= 0.0` at `now_boottime_ns`.
    /// Returns `Some((idle_ns, active_cool_ns))` on success, or `None` on non-finite input.
    fn update_block(
        &mut self,
        p_heat_w: &[f64; MAX_SENSE_SPEAKERS],
        now_boottime_ns: u64,
    ) -> Option<(u64, u64)> {
        let (idle_ns, active_cool_ns) =
            self.clock
                .advance_for_block(now_boottime_ns, self.block_dur_ns, false);
        self.apply_cooling_ns(idle_ns);
        let active_cool_sec = (active_cool_ns as f64) * 1.0e-9;

        for i in 0..self.num_speakers {
            let p = p_heat_w[i];
            if !p.is_finite() || p < 0.0 {
                return None;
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
                return None;
            }
            self.dt_coil[i] = if next_c < SUBNORMAL_FLOOR { 0.0 } else { next_c };
            self.dt_magnet[i] = if next_m < SUBNORMAL_FLOOR { 0.0 } else { next_m };
        }
        Some((idle_ns, active_cool_ns))
    }

    #[inline]
    fn temp_c(&self, spk: usize) -> f64 {
        self.t_ambient_c + self.dt_coil[spk] + self.dt_magnet[spk]
    }
}

/// Independent band-limiting (`sense_hp_hz..SENSE_LP_HZ`, `400..2500 Hz` on `j313`)
/// 2nd-order Butterworth HPF + 2nd-order Butterworth LPF cascade applied identically to
/// both V and I sense channels (zero relative phase shift in-band, steep rolloff above 2.5 kHz).
#[derive(Debug, Clone)]
struct SenseBandpassBank {
    v_hp: [BiquadState; MAX_SENSE_SPEAKERS],
    v_lp: [BiquadState; MAX_SENSE_SPEAKERS],
    i_hp: [BiquadState; MAX_SENSE_SPEAKERS],
    i_lp: [BiquadState; MAX_SENSE_SPEAKERS],
}

impl SenseBandpassBank {
    fn new(sample_rate_hz: u32, sense_hp_hz: u32) -> Result<Self, LimiterError> {
        let hp_coeffs = BiquadCoeffs::butterworth_highpass(sample_rate_hz, sense_hp_hz)?;
        let lp_coeffs = butterworth_lowpass(sample_rate_hz, SENSE_LP_HZ)?;
        Ok(Self {
            v_hp: [BiquadState::new(hp_coeffs); MAX_SENSE_SPEAKERS],
            v_lp: [BiquadState::new(lp_coeffs); MAX_SENSE_SPEAKERS],
            i_hp: [BiquadState::new(hp_coeffs); MAX_SENSE_SPEAKERS],
            i_lp: [BiquadState::new(lp_coeffs); MAX_SENSE_SPEAKERS],
        })
    }

    fn reset(&mut self) {
        for f in &mut self.v_hp {
            f.reset();
        }
        for f in &mut self.v_lp {
            f.reset();
        }
        for f in &mut self.i_hp {
            f.reset();
        }
        for f in &mut self.i_lp {
            f.reset();
        }
    }
}

/// Per-speaker metrics extracted from one raw `S16_LE` sense period.
///
/// Broadband `v_rms`, `p_elec_w`, and `saturated_samples` are computed from raw `V`/`I`,
/// while `v_bp_rms`, `i_bp_rms`, `p_bp_w`, and `r_hat_ohm` are computed strictly from the
/// band-limited (`sense_hp_hz..SENSE_LP_HZ`) V and I streams.
#[derive(Debug, Clone, Copy, Default)]
struct SenseBlockMetrics {
    v_rms: f64,
    v_bp_rms: f64,
    i_bp_rms: f64,
    p_elec_w: f64,
    p_bp_w: f64,
    saturated_samples: usize,
    r_hat_ohm: Option<f64>,
}

/// Extract electrical metrics from raw interleaved `S16_LE` sense samples for one speaker
/// using the caller's own independent `SenseBandpassBank`.
fn analyze_speaker_sense_block(
    sense_samples: &[i16],
    sense_channels: usize,
    period_frames: usize,
    spk_idx: usize,
    spk: &SpeakerThermalParams,
    min_sense_current_a: f64,
    bp: &mut SenseBandpassBank,
) -> Option<SenseBlockMetrics> {
    if sense_samples.len() != period_frames.saturating_mul(sense_channels) || period_frames == 0 {
        return None;
    }
    let mut sum_v_sq = 0.0_f64;
    let mut sum_p = 0.0_f64;
    let mut sum_i_bp_sq = 0.0_f64;
    let mut sum_v_bp_sq = 0.0_f64;
    let mut sum_p_bp = 0.0_f64;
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

        let i_hp = bp.i_hp[spk_idx].process_checked(i_a)?;
        let i_f = bp.i_lp[spk_idx].process_checked(i_hp)?;
        let v_hp = bp.v_hp[spk_idx].process_checked(v_v)?;
        let v_f = bp.v_lp[spk_idx].process_checked(v_hp)?;
        sum_i_bp_sq += i_f * i_f;
        sum_v_bp_sq += v_f * v_f;
        sum_p_bp += v_f * i_f;
    }

    let inv_n = 1.0 / (period_frames as f64);
    let v_rms = (sum_v_sq * inv_n).sqrt();
    let p_elec_w = sum_p * inv_n;
    let i_bp_mean_sq = sum_i_bp_sq * inv_n;
    let v_bp_mean_sq = sum_v_bp_sq * inv_n;
    let p_bp_w = sum_p_bp * inv_n;

    if !v_rms.is_finite()
        || !p_elec_w.is_finite()
        || !i_bp_mean_sq.is_finite()
        || !v_bp_mean_sq.is_finite()
        || !p_bp_w.is_finite()
    {
        return None;
    }

    let i_bp_rms = i_bp_mean_sq.sqrt();
    let v_bp_rms = v_bp_mean_sq.sqrt();
    let r_hat_ohm = if i_bp_rms >= min_sense_current_a {
        if v_bp_rms <= DEAD_SHORT_MAX_V_BP_V {
            // Dead short across speaker terminals (V ~= 0, I > min_sense_current_a):
            // report R_hat = 0.0 ohm so ImpedanceOutOfRange trips immediately!
            Some(0.0)
        } else {
            let pf = p_bp_w / (v_bp_rms * i_bp_rms);
            if pf.is_finite() && (MIN_POWER_FACTOR..=1.05).contains(&pf) {
                let r = p_bp_w / i_bp_mean_sq;
                if r.is_finite() && r >= 0.0 {
                    Some(r)
                } else {
                    None
                }
            } else {
                None
            }
        }
    } else {
        None
    };

    Some(SenseBlockMetrics {
        v_rms,
        v_bp_rms,
        i_bp_rms,
        p_elec_w,
        p_bp_w,
        saturated_samples: saturated,
        r_hat_ohm,
    })
}

/// Decay a measured coil temperature estimate toward `t_ambient_c` with time constant `tau_coil_s`.
#[inline]
fn decay_temp_toward_ambient(temp_c: &mut f64, t_ambient_c: f64, tau_coil_s: f64, dt_ns: u64) {
    if dt_ns == 0 {
        return;
    }
    let dt_sec = (dt_ns as f64) * 1.0e-9;
    let decay = (-dt_sec / tau_coil_s).exp();
    if decay.is_finite() && (0.0..=1.0).contains(&decay) {
        let next = t_ambient_c + (*temp_c - t_ambient_c) * decay;
        if next.is_finite() {
            *temp_c = next;
        }
    }
}

/// Completely independent Stage 2b sense safety verifier.
///
/// Owns its OWN two-stage thermal ODE, its OWN monotonic `CLOCK_BOOTTIME` tracker,
/// its OWN above-resonance HPF, its OWN recent playback RMS ring, and its OWN fault
/// counters. Reads ONLY raw `S16_LE` sense samples and final quantized `i32` playback
/// samples — NEVER reading governor `T_eff`, `T_model`, `T_meas`, or gain!
///
/// Hot-start quantitative headroom: BOTH the independent two-stage thermal ODE and
/// `t_ver_meas` initialize **HOT** at exact `t_target = t_limit - t_headroom`
/// (`105.0 °C` for `j313`, leaving `15.0 °C` below hard `t_limit = 120.0 °C`), matching
/// Stage 2a's `verifier_headroom` hot-start design so fresh process restarts never
/// false-trip at Stage 2a floor yet immediately catch a genuinely hot coil (`> 120 °C`)
/// or a bypassed/cold governor.
#[derive(Debug, Clone)]
pub struct SenseSafetyVerifier {
    num_speakers: usize,
    sense_channels: usize,
    period_frames: usize,
    speakers: [SpeakerThermalParams; MAX_SENSE_SPEAKERS],
    t_hysteresis_c: f64,
    min_sense_current_a: f64,
    r_min_ratio: f64,
    r_max_ratio: f64,
    expected_v_full_scale_v: f64,
    v_match_min_ratio: f64,
    v_match_max_ratio: f64,

    thermal: TwoStageThermalState,
    bp: SenseBandpassBank,
    playback_ring: PlaybackRmsRing,
    t_ver_meas: [f64; MAX_SENSE_SPEAKERS],
    p_sustained_w: [f64; MAX_SENSE_SPEAKERS],
    over_temp_high_power_ns: [u64; MAX_SENSE_SPEAKERS],
    verifier_withdraw_active: [bool; MAX_SENSE_SPEAKERS],
    rail_sat_consec: [u32; MAX_SENSE_SPEAKERS],
    neg_power_consec: [u32; MAX_SENSE_SPEAKERS],
    impedance_bad_consec: [u32; MAX_SENSE_SPEAKERS],
    impedance_last_bad_ns: [Option<u64>; MAX_SENSE_SPEAKERS],
    v_mismatch_consec: [u32; MAX_SENSE_SPEAKERS],
}

impl SenseSafetyVerifier {
    pub fn new(
        cfg: &ThermalSenseConfig,
        sample_rate_hz: u32,
        playback_channels: usize,
        period_frames: usize,
    ) -> Result<Self, LimiterError> {
        cfg.validate_standalone(sample_rate_hz, playback_channels, period_frames)?;
        let mut spk_arr = [SpeakerThermalParams::zeroed(); MAX_SENSE_SPEAKERS];
        let mut t_ver_meas = [cfg.t_ambient_c; MAX_SENSE_SPEAKERS];
        for (i, &s) in cfg.speakers.iter().enumerate() {
            spk_arr[i] = s;
            // Initialize verifier measured temp HOT at `t_target = t_limit - t_headroom`
            // (105.0 C on j313) so restart immediately catches a hot coil without lagging at 50 C.
            t_ver_meas[i] = s.t_limit_c - s.t_headroom_c;
        }
        let thermal = TwoStageThermalState::new_hot(
            &cfg.speakers,
            cfg.t_ambient_c,
            sample_rate_hz,
            period_frames,
            true,
        );
        let bp = SenseBandpassBank::new(sample_rate_hz, cfg.sense_hp_hz)?;
        Ok(Self {
            num_speakers: cfg.speakers.len(),
            sense_channels: cfg.sense_channels,
            period_frames,
            speakers: spk_arr,
            t_hysteresis_c: cfg.t_hysteresis_c,
            min_sense_current_a: cfg.min_sense_current_a,
            r_min_ratio: cfg.r_min_ratio,
            r_max_ratio: cfg.r_max_ratio,
            expected_v_full_scale_v: cfg.expected_v_full_scale_v,
            v_match_min_ratio: cfg.v_match_min_ratio,
            v_match_max_ratio: cfg.v_match_max_ratio,
            thermal,
            bp,
            playback_ring: PlaybackRmsRing::new(playback_channels),
            t_ver_meas,
            p_sustained_w: [0.0; MAX_SENSE_SPEAKERS],
            over_temp_high_power_ns: [0; MAX_SENSE_SPEAKERS],
            verifier_withdraw_active: [false; MAX_SENSE_SPEAKERS],
            rail_sat_consec: [0; MAX_SENSE_SPEAKERS],
            neg_power_consec: [0; MAX_SENSE_SPEAKERS],
            impedance_bad_consec: [0; MAX_SENSE_SPEAKERS],
            impedance_last_bad_ns: [None; MAX_SENSE_SPEAKERS],
            v_mismatch_consec: [0; MAX_SENSE_SPEAKERS],
        })
    }

    pub(crate) fn set_playback_delay_periods(&mut self, periods: usize) {
        self.playback_ring.set_capacity(periods);
    }

    /// Reset transient audio/sense filters and per-grant fault streaks (NEVER resets
    /// persistent two-stage coil+magnet temperatures, sustained power, or leaky
    /// high-power over-temperature duration accumulator!).
    pub fn reset_audio_path(&mut self) {
        self.bp.reset();
        self.playback_ring.reset();
        self.rail_sat_consec = [0; MAX_SENSE_SPEAKERS];
        self.neg_power_consec = [0; MAX_SENSE_SPEAKERS];
        self.impedance_bad_consec = [0; MAX_SENSE_SPEAKERS];
        self.impedance_last_bad_ns = [None; MAX_SENSE_SPEAKERS];
        self.v_mismatch_consec = [0; MAX_SENSE_SPEAKERS];
    }

    /// Advance independent verifier thermal clock during idle silence / sleep, decaying
    /// `thermal` ODE, `t_ver_meas` (toward `t_ambient`), `p_sustained_w` (toward `0`),
    /// and `over_temp_high_power_ns` smoothly by elapsed idle boottime.
    pub fn advance_clock(&mut self, now_boottime_ns: u64) {
        let dt_ns = self.thermal.advance_idle(now_boottime_ns);
        let t_amb = self.thermal.t_ambient_c;
        let dt_sec = (dt_ns as f64) * 1.0e-9;
        for i in 0..self.num_speakers {
            let spk = &self.speakers[i];
            decay_temp_toward_ambient(&mut self.t_ver_meas[i], t_amb, spk.tau_coil_s, dt_ns);
            if self.t_ver_meas[i] <= spk.t_limit_c - self.t_hysteresis_c {
                self.verifier_withdraw_active[i] = false;
            }
            if dt_ns > 0 {
                self.over_temp_high_power_ns[i] =
                    self.over_temp_high_power_ns[i].saturating_sub(dt_ns);
                let tau_p = 0.5 * spk.tau_coil_s;
                let decay = (-dt_sec / tau_p).exp();
                if decay.is_finite() && (0.0..=1.0).contains(&decay) {
                    let next = self.p_sustained_w[i] * decay;
                    self.p_sustained_w[i] = if next < SUBNORMAL_FLOOR { 0.0 } else { next };
                }
            }
        }
    }

    /// Record one period of digital zeros (e.g. hardware grant prefill) into verifier's ring.
    pub fn record_playback_zero_block(&mut self) {
        self.playback_ring.push_zero_block();
    }

    /// Record final quantized `i32` playback samples directly into verifier's own ring.
    pub fn record_playback_block(&mut self, quantized_playback: &[i32]) {
        self.playback_ring.push_quantized_block(quantized_playback);
    }

    /// Independently verify one raw `S16_LE` sense period at monotonic `now_boottime_ns`.
    ///
    /// Returns:
    /// - `Err(SenseElectricalFault)` on any Class B electrical fault or verified hard thermal
    ///   limit breach (`T_ver_model > t_limit`, `T_ver_meas > t_limit` corroborated by
    ///   `T_ver_model >= t_limit - t_hysteresis_c`, or `T_ver_meas > t_limit` sustained
    ///   continuously for `>= 2 * tau_coil` under high electrical heating power).
    /// - `Ok(SenseVerifyStatus::WithdrawStage2b { .. })` when `T_ver_meas > t_limit` alone on
    ///   a cool coil (e.g. tonal resonant impedance hump) — immediately withdraws Stage 2b
    ///   headroom back to Stage 2a floor without triggering a Class B boot latch.
    /// - `Ok(SenseVerifyStatus::Ok { .. })` when all checks pass cleanly.
    pub fn verify_sense_period(
        &mut self,
        sense_samples: &[i16],
        now_boottime_ns: u64,
    ) -> Result<SenseVerifyStatus, SenseElectricalFault> {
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
                &mut self.bp,
            ) else {
                return Err(SenseElectricalFault::InvalidSenseData);
            };

            // 1. Rail / ADC saturation check (broadband raw samples).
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

            // 2. Level-adaptive inverted polarity / negative electrical power check
            //    on band-limited V_bp / I_bp (active at BOTH -30 dBFS and -15 dBFS in-band,
            //    immune to high-frequency V/I ADC sampling skew).
            let neg_thresh = (NEG_POWER_RATIO * m.v_bp_rms * m.v_bp_rms / spk.z_nominal_ohm)
                .max(NEG_POWER_MIN_FLOOR_W);
            if m.v_bp_rms >= NEG_POWER_MIN_V_BP_V && m.p_bp_w < -neg_thresh {
                self.neg_power_consec[i] = self.neg_power_consec[i].saturating_add(1);
                if self.neg_power_consec[i] >= NEG_POWER_FAULT_BLOCKS {
                    return Err(SenseElectricalFault::InvertedPolarity {
                        speaker: i,
                        power_w: m.p_bp_w,
                    });
                }
            } else {
                self.neg_power_consec[i] = 0;
            }

            // 3. 7th fault class: broadband sense voltage vs. playback prediction mismatch check.
            let (pb_min, pb_max, pb_full) = self.playback_ring.window_min_max(spk.playback_chan);
            let v_pred_min = pb_min * self.expected_v_full_scale_v;
            let v_pred_max = pb_max * self.expected_v_full_scale_v;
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

            // 4. Out-of-range coil impedance check strictly in the band-limited (400..2500 Hz)
            //    window with true near-zero open-circuit threshold (8.0 * z_nominal) and bounded
            //    500 ms fault window so intermittent hits hours apart never latch.
            let r_min = spk.z_nominal_ohm * self.r_min_ratio;
            let r_max = spk.z_nominal_ohm * self.r_max_ratio;
            let r_open = spk.z_nominal_ohm * OPEN_CIRCUIT_R_MULT.max(self.r_max_ratio);
            let open_circuit =
                m.v_bp_rms >= V_OPEN_CIRCUIT_MIN_V && m.i_bp_rms < (m.v_bp_rms / r_open);
            let dead_short_apparent = m.r_hat_ohm.is_none()
                && m.i_bp_rms >= self.min_sense_current_a
                && (m.v_bp_rms / m.i_bp_rms) < r_min;
            let fault_r: Option<f64> = if open_circuit {
                Some(if m.i_bp_rms > 1.0e-9 {
                    (m.v_bp_rms / m.i_bp_rms).min(1.0e6)
                } else {
                    1.0e6
                })
            } else if dead_short_apparent {
                Some(m.v_bp_rms / m.i_bp_rms)
            } else {
                m.r_hat_ohm.filter(|&r_hat| r_hat < r_min || r_hat > r_max)
            };

            if let Some(r_bad) = fault_r {
                if let Some(prev_bad) = self.impedance_last_bad_ns[i] {
                    if matches!(
                        now_boottime_ns.checked_sub(prev_bad),
                        Some(dt) if dt > IMPEDANCE_FAULT_WINDOW_NS
                    ) {
                        self.impedance_bad_consec[i] = 0;
                    }
                }
                self.impedance_last_bad_ns[i] = Some(now_boottime_ns);
                self.impedance_bad_consec[i] = self.impedance_bad_consec[i].saturating_add(1);
                if self.impedance_bad_consec[i] >= IMPEDANCE_FAULT_BLOCKS {
                    return Err(SenseElectricalFault::ImpedanceOutOfRange {
                        speaker: i,
                        r_hat_ohm: r_bad,
                        r_min_ohm: r_min,
                        r_max_ohm: r_max,
                    });
                }
            } else if let Some(r_hat) = m.r_hat_ohm {
                self.impedance_bad_consec[i] = 0;
                self.impedance_last_bad_ns[i] = None;
                let t_raw = T_REF_C + (r_hat / spk.z_nominal_ohm - 1.0) / spk.alpha_t_20c;
                if t_raw.is_finite() {
                    let alpha = if t_raw > spk.t_limit_c || t_raw > self.t_ver_meas[i] {
                        T_VER_MEAS_EMA_UP
                    } else {
                        T_MEAS_EMA_DOWN
                    };
                    self.t_ver_meas[i] += alpha * (t_raw - self.t_ver_meas[i]);
                }
            }

            // Never allow negative power to cool the thermal model (broadband P_elec).
            p_heat_w[i] = m.p_elec_w.max(0.0);
        }

        // 5. Independent two-stage thermal ODE update (broadband P_elec) & tiered enforcement.
        let Some((idle_ns, _active_cool_ns)) = self.thermal.update_block(&p_heat_w, now_boottime_ns)
        else {
            return Err(SenseElectricalFault::InvalidSenseData);
        };

        let idle_sec = (idle_ns as f64) * 1.0e-9;

        let mut max_t_ver = 0.0_f64;
        let mut withdraw_stage2b = false;

        for i in 0..self.num_speakers {
            let spk = &self.speakers[i];
            let tau_p = 0.5 * spk.tau_coil_s;
            if idle_ns > 0 {
                let idle_decay = (-idle_sec / tau_p).exp();
                if idle_decay.is_finite() && (0.0..=1.0).contains(&idle_decay) {
                    let next = self.p_sustained_w[i] * idle_decay;
                    self.p_sustained_w[i] = if next < SUBNORMAL_FLOOR { 0.0 } else { next };
                }
                self.over_temp_high_power_ns[i] =
                    self.over_temp_high_power_ns[i].saturating_sub(idle_ns);
            }
            // Unit-DC-gain per-block EMA (`cool_p + heat_p == 1.0`) so back-to-back burst drains
            // never overshoot `p_sustained_w` above true electrical heating power.
            let cool_p = (-self.thermal.block_dur_sec / tau_p).exp().clamp(0.0, 1.0);
            let heat_p = 1.0 - cool_p;
            let next_p = self.p_sustained_w[i] * cool_p + p_heat_w[i] * heat_p;
            if !next_p.is_finite() || next_p < 0.0 {
                return Err(SenseElectricalFault::InvalidSenseData);
            }
            self.p_sustained_w[i] = if next_p < SUBNORMAL_FLOOR {
                0.0
            } else {
                next_p
            };

            let t_model = self.thermal.temp_c(i);
            let t_meas = self.t_ver_meas[i];
            if !t_model.is_finite() || !t_meas.is_finite() {
                return Err(SenseElectricalFault::InvalidSenseData);
            }
            let t_ver = t_model.max(t_meas);
            if t_ver > max_t_ver {
                max_t_ver = t_ver;
            }

            // Class B (1): Independent power-integrated thermal model exceeded t_limit -> immediate boot latch.
            if t_model > spk.t_limit_c {
                return Err(SenseElectricalFault::ThermalLimitBreach {
                    speaker: i,
                    t_ver_c: t_model,
                    t_limit_c: spk.t_limit_c,
                });
            }

            // Class B (2): T_ver_meas > t_limit corroborated by T_ver_model >= t_limit - t_hysteresis_c
            // (genuinely hot coil, strictly above hot-start t_target because t_hysteresis_c < t_headroom_c).
            if t_meas > spk.t_limit_c && t_model >= spk.t_limit_c - self.t_hysteresis_c {
                return Err(SenseElectricalFault::ThermalLimitBreach {
                    speaker: i,
                    t_ver_c: t_ver,
                    t_limit_c: spk.t_limit_c,
                });
            }

            // Class B (3): Leaky active-duration accumulator increments ONLY while T_ver_meas > t_limit
            // AND sustained electrical heating power >= 0.5 * (t_limit - t_ambient) / (tr_coil + tr_magnet),
            // and decays smoothly on idle/cool/low-power blocks (resisting low-power pre-arming while
            // still catching pulsed high-power overheats across brief gaps).
            let min_sustained_ns = (2.0 * spk.tau_coil_s * 1.0e9).round() as u64;
            let p_heat_thresh_w = 0.5 * (spk.t_limit_c - self.thermal.t_ambient_c)
                / (spk.tr_coil_k_per_w + spk.tr_magnet_k_per_w);
            if t_meas > spk.t_limit_c && self.p_sustained_w[i] >= p_heat_thresh_w {
                self.over_temp_high_power_ns[i] = self.over_temp_high_power_ns[i]
                    .saturating_add(self.thermal.block_dur_ns);
                if self.over_temp_high_power_ns[i] >= min_sustained_ns {
                    return Err(SenseElectricalFault::ThermalLimitBreach {
                        speaker: i,
                        t_ver_c: t_meas,
                        t_limit_c: spk.t_limit_c,
                    });
                }
            } else {
                self.over_temp_high_power_ns[i] = self.over_temp_high_power_ns[i]
                    .saturating_sub(self.thermal.block_dur_ns);
            }

            // Class A withdrawal (4) with hysteresis: set immediately when T_ver_meas > t_limit,
            // cleared ONLY once T_ver_meas <= t_limit - t_hysteresis_c.
            if t_meas > spk.t_limit_c {
                self.verifier_withdraw_active[i] = true;
            } else if t_meas <= spk.t_limit_c - self.t_hysteresis_c {
                self.verifier_withdraw_active[i] = false;
            }
            if self.verifier_withdraw_active[i] {
                withdraw_stage2b = true;
            }
        }

        if withdraw_stage2b {
            Ok(SenseVerifyStatus::WithdrawStage2b {
                max_t_ver_c: max_t_ver,
            })
        } else {
            Ok(SenseVerifyStatus::Ok {
                max_t_ver_c: max_t_ver,
            })
        }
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
/// Stage 2a's qualified `rms_ceiling_cdb` ONLY while EVERY recently driven speaker has
/// fresh, verified IV-sense data arriving within `max_sense_stall_periods`.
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
    expected_v_full_scale_v: f64,
    max_sense_stall_ns: u64,
    speakers: [SpeakerThermalParams; MAX_SENSE_SPEAKERS],

    thermal: TwoStageThermalState,
    bp: SenseBandpassBank,
    t_meas: [f64; MAX_SENSE_SPEAKERS],
    t_meas_valid: [bool; MAX_SENSE_SPEAKERS],
    valid_gated_blocks: [u32; MAX_SENSE_SPEAKERS],
    last_valid_gated_ns: [Option<u64>; MAX_SENSE_SPEAKERS],
    last_driven_ns: [Option<u64>; MAX_SENSE_SPEAKERS],
    chan_driven_pending: [bool; MAX_CHANNELS],
    last_sense_period_ns: Option<u64>,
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
    /// Persisted Stage 2b withdrawal flag updated exclusively from `SenseVerifyStatus`.
    verifier_withdraw_stage2b: bool,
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
        let max_sense_stall_ns =
            u64::from(cfg.max_sense_stall_periods).saturating_mul(thermal.block_dur_ns);
        let bp = SenseBandpassBank::new(sample_rate_hz, cfg.sense_hp_hz)?;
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
            expected_v_full_scale_v: cfg.expected_v_full_scale_v,
            max_sense_stall_ns,
            speakers: spk_arr,
            thermal,
            bp,
            t_meas: [cfg.t_ambient_c; MAX_SENSE_SPEAKERS],
            t_meas_valid: [false; MAX_SENSE_SPEAKERS],
            valid_gated_blocks: [0; MAX_SENSE_SPEAKERS],
            last_valid_gated_ns: [None; MAX_SENSE_SPEAKERS],
            last_driven_ns: [None; MAX_SENSE_SPEAKERS],
            chan_driven_pending: [false; MAX_CHANNELS],
            last_sense_period_ns: None,
            sense_capture_active: false,
            t_eff_max_c: max_limit,
            t_meas_max_c: cfg.t_ambient_c,
            effective_rms_cdb: stage2a_rms_cdb,
            emergency_pullback_cdb: 0,
            stage2b_active: false,
            verifier_withdraw_stage2b: false,
            #[cfg(test)]
            forced_cold_for_test: false,
        })
    }

    fn reset_audio_path(&mut self) {
        self.bp.reset();
        self.valid_gated_blocks = [0; MAX_SENSE_SPEAKERS];
        self.last_valid_gated_ns = [None; MAX_SENSE_SPEAKERS];
        self.last_driven_ns = [None; MAX_SENSE_SPEAKERS];
        self.chan_driven_pending = [false; MAX_CHANNELS];
        self.last_sense_period_ns = None;
        self.sense_capture_active = false;
        self.stage2b_active = false;
        self.effective_rms_cdb = self.stage2a_rms_cdb;
        self.emergency_pullback_cdb = 0;
    }

    fn note_sense_started(&mut self) {
        self.bp.reset();
        self.valid_gated_blocks = [0; MAX_SENSE_SPEAKERS];
        self.last_valid_gated_ns = [None; MAX_SENSE_SPEAKERS];
        self.last_driven_ns = [None; MAX_SENSE_SPEAKERS];
        self.chan_driven_pending = [false; MAX_CHANNELS];
        self.last_sense_period_ns = None;
        self.sense_capture_active = true;
        self.stage2b_active = false;
        self.effective_rms_cdb = self.stage2a_rms_cdb;
        self.emergency_pullback_cdb = 0;
    }

    fn note_sense_stopped(&mut self) {
        self.sense_capture_active = false;
        self.valid_gated_blocks = [0; MAX_SENSE_SPEAKERS];
        self.last_valid_gated_ns = [None; MAX_SENSE_SPEAKERS];
        self.last_driven_ns = [None; MAX_SENSE_SPEAKERS];
        self.chan_driven_pending = [false; MAX_CHANNELS];
        self.last_sense_period_ns = None;
        self.stage2b_active = false;
        self.effective_rms_cdb = self.stage2a_rms_cdb;
        self.emergency_pullback_cdb = 0;
    }

    fn note_playback_activity(
        &mut self,
        quantized_playback: &[i32],
        playback_channels: usize,
        now_boottime_ns: Option<u64>,
    ) {
        if playback_channels == 0 || playback_channels > MAX_CHANNELS || quantized_playback.is_empty()
        {
            return;
        }
        let frames = quantized_playback.len() / playback_channels;
        if frames == 0 {
            return;
        }
        let inv_fs = 1.0 / f64::from(i32::MAX);
        let mut sum_sq = [0.0_f64; MAX_CHANNELS];
        for frame in quantized_playback.chunks_exact(playback_channels) {
            for ch in 0..playback_channels {
                let y = f64::from(frame[ch]) * inv_fs;
                sum_sq[ch] += y * y;
            }
        }
        let inv_frames = 1.0 / (frames as f64);
        for i in 0..self.num_speakers {
            let spk = &self.speakers[i];
            if spk.playback_chan >= playback_channels {
                continue;
            }
            let pb_rms = (sum_sq[spk.playback_chan] * inv_frames).sqrt();
            let v_pred_rms = pb_rms * self.expected_v_full_scale_v;
            // Mark speaker as actively driven whenever predicted RMS current reaches the sense gate.
            if v_pred_rms >= spk.z_nominal_ohm * self.min_sense_current_a {
                if let Some(ts) = now_boottime_ns {
                    self.last_driven_ns[i] = Some(ts);
                } else {
                    self.chan_driven_pending[spk.playback_chan] = true;
                }
            }
        }
    }

    fn is_speaker_sense_fresh(&self, i: usize, now_boottime_ns: u64) -> bool {
        self.valid_gated_blocks[i] >= MIN_VALID_SENSE_BLOCKS
            && matches!(
                self.last_valid_gated_ns[i],
                Some(prev) if matches!(
                    now_boottime_ns.checked_sub(prev),
                    Some(dt) if dt <= MAX_BELOW_NOISE_GATE_NS
                )
            )
    }

    fn is_speaker_recently_driven(&self, i: usize, now_boottime_ns: u64) -> bool {
        match self.last_driven_ns[i] {
            Some(prev) => match now_boottime_ns.checked_sub(prev) {
                Some(dt) => dt <= MAX_BELOW_NOISE_GATE_NS,
                // Backward clock jump: fail closed (treat speaker as driven).
                None => true,
            },
            None => false,
        }
    }

    fn sense_arrivals_fresh(&self, now_boottime_ns: u64) -> bool {
        matches!(
            self.last_sense_period_ns,
            Some(prev) if matches!(
                now_boottime_ns.checked_sub(prev),
                Some(dt) if dt <= self.max_sense_stall_ns
            )
        )
    }

    /// Stage 2b unlocks extra headroom ONLY when sense periods are actively arriving AND
    /// EVERY recently driven speaker has fresh valid gated sense AND at least one speaker
    /// has valid fresh gated sense overall.
    fn all_driven_speakers_fresh(&self, now_boottime_ns: u64) -> bool {
        if !self.sense_arrivals_fresh(now_boottime_ns) {
            return false;
        }
        let mut any_valid = false;
        for i in 0..self.num_speakers {
            let fresh = self.is_speaker_sense_fresh(i, now_boottime_ns);
            if fresh {
                any_valid = true;
            }
            if self.is_speaker_recently_driven(i, now_boottime_ns) && !fresh {
                return false;
            }
        }
        any_valid
    }

    fn advance_clock(&mut self, now_boottime_ns: u64) {
        let dt_ns = self.thermal.advance_idle(now_boottime_ns);
        let t_amb = self.thermal.t_ambient_c;
        for i in 0..self.num_speakers {
            if self.t_meas_valid[i] {
                decay_temp_toward_ambient(
                    &mut self.t_meas[i],
                    t_amb,
                    self.speakers[i].tau_coil_s,
                    dt_ns,
                );
            }
        }
        self.check_freshness(now_boottime_ns);
    }

    fn check_freshness(&mut self, now_boottime_ns: u64) {
        #[cfg(test)]
        if self.forced_cold_for_test {
            if !self.sense_capture_active {
                self.stage2b_active = false;
                self.effective_rms_cdb = self.stage2a_rms_cdb;
            }
            return;
        }
        if self.verifier_withdraw_stage2b
            || !self.sense_capture_active
            || !self.all_driven_speakers_fresh(now_boottime_ns)
        {
            self.stage2b_active = false;
            self.effective_rms_cdb = self.stage2a_rms_cdb;
            self.emergency_pullback_cdb = 0;
        }
    }

    fn ingest_sense_period(
        &mut self,
        sense_samples: &[i16],
        now_boottime_ns: u64,
        latched_to_stage2a: bool,
        withdraw_stage2b: bool,
    ) -> bool {
        self.verifier_withdraw_stage2b = withdraw_stage2b;
        let mut p_heat_w = [0.0_f64; MAX_SENSE_SPEAKERS];

        for i in 0..self.num_speakers {
            let spk = self.speakers[i];
            if self.chan_driven_pending[spk.playback_chan] {
                self.last_driven_ns[i] = Some(now_boottime_ns);
                self.chan_driven_pending[spk.playback_chan] = false;
            }
            let Some(m) = analyze_speaker_sense_block(
                sense_samples,
                self.sense_channels,
                self.period_frames,
                i,
                &spk,
                self.min_sense_current_a,
                &mut self.bp,
            ) else {
                return false;
            };
            p_heat_w[i] = m.p_elec_w.max(0.0);

            if let Some(r_hat) = m.r_hat_ohm {
                let r_min = spk.z_nominal_ohm * self.r_min_ratio;
                let r_max = spk.z_nominal_ohm * self.r_max_ratio;
                if r_hat >= r_min && r_hat <= r_max {
                    self.valid_gated_blocks[i] = self.valid_gated_blocks[i].saturating_add(1);
                    self.last_valid_gated_ns[i] = Some(now_boottime_ns);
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

        if self.thermal.update_block(&p_heat_w, now_boottime_ns).is_none() {
            return false;
        }
        self.last_sense_period_ns = Some(now_boottime_ns);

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

        if latched_to_stage2a
            || self.verifier_withdraw_stage2b
            || !self.sense_capture_active
            || !self.all_driven_speakers_fresh(now_boottime_ns)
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
    playback_channels: usize,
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
            playback_channels,
            stage2b_max_rms_cdb: cfg.max_rms_cdb,
            sense_channels: cfg.sense_channels,
            max_sense_stall_periods: cfg.max_sense_stall_periods,
        })
    }

    pub(crate) fn set_playback_delay_periods(&mut self, periods: usize) {
        self.verifier.set_playback_delay_periods(periods);
    }

    /// Check wall-clock & per-speaker sense freshness BEFORE processing the next playback block
    /// so stalled or stale sense immediately withdraws Stage 2b elevated RMS headroom!
    pub(crate) fn check_freshness(&mut self, now_boottime_ns: u64) {
        self.governor.check_freshness(now_boottime_ns);
    }

    /// Record which playback channels are actively driven in a verified quantized output block.
    pub(crate) fn note_playback_activity(&mut self, quantized_playback: &[i32], now_boottime_ns: u64) {
        self.governor
            .note_playback_activity(quantized_playback, self.playback_channels, Some(now_boottime_ns));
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
        self.governor.stage2b_active
            && !self.governor.verifier_withdraw_stage2b
            && !self.transient_faults.is_latched_to_stage2a()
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

    /// Record one period of digital zeros (e.g. hardware grant prefill) into verifier's delay ring.
    pub fn record_playback_zero_block(&mut self) {
        self.verifier.record_playback_zero_block();
    }

    /// Record final quantized `i32` playback samples into the independent verifier's
    /// bounded delay ring (used for 7th fault class V-sense vs. playback prediction check)
    /// and update per-speaker driven state.
    pub fn record_playback_block(&mut self, quantized_playback: &[i32]) {
        self.verifier.record_playback_block(quantized_playback);
        self.governor
            .note_playback_activity(quantized_playback, self.playback_channels, None);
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
        let status = self
            .verifier
            .verify_sense_period(sense_samples, now_boottime_ns)?;
        let withdraw_stage2b = matches!(status, SenseVerifyStatus::WithdrawStage2b { .. });

        // 2. Governor updates its own independent thermal model + T_meas + headroom.
        //    If the verifier requested Stage 2b withdrawal (T_ver_meas > t_limit alone on a
        //    cool coil), Stage 2b immediately drops back to Stage 2a's qualified floor!
        let latched = self.transient_faults.is_latched_to_stage2a();
        if !self
            .governor
            .ingest_sense_period(sense_samples, now_boottime_ns, latched, withdraw_stage2b)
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
        self.governor
            .recompute_headroom(0, self.transient_faults.is_latched_to_stage2a());
    }
}

// --- Persistent boot-scoped electrical-fault latch file helpers (`O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK`) ---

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

#[cfg(target_os = "linux")]
const LATCH_O_NONBLOCK: i32 = 0o4000;
#[cfg(target_os = "macos")]
const LATCH_O_NONBLOCK: i32 = 0x0004;

#[cfg(all(
    unix,
    not(any(
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
        target_os = "macos"
    ))
))]
compile_error!("LATCH_O_NOFOLLOW / LATCH_O_CLOEXEC / LATCH_O_NONBLOCK must be defined for this Unix target");

/// Check whether `<state_dir>/electrical-fault.latch` exists.
///
/// Fails closed (returns `Err`) on any non-`NotFound` I/O error (e.g. `EACCES`, `ENOTDIR`),
/// symlinked directories, or symlinked / non-regular latch paths.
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

/// Write and `fsync` `<state_dir>/electrical-fault.latch` using `O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK`
/// and mode `0600` (contains ONLY the concise fault code, NEVER raw sense samples).
/// Verifies `file.metadata()` directly on the already-opened descriptor (never re-opening by path).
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
        opts.custom_flags(LATCH_O_NOFOLLOW | LATCH_O_CLOEXEC | LATCH_O_NONBLOCK);
    }

    let mut file = opts
        .open(&latch_path)
        .map_err(|e| format!("open latch file {}: {e}", latch_path.display()))?;
    // Verify regular file directly on the already-opened O_NOFOLLOW fd (no path re-open TOCTOU).
    let meta = file
        .metadata()
        .map_err(|e| format!("fstat latch file {}: {e}", latch_path.display()))?;
    if !meta.file_type().is_file() {
        return Err(format!("latch {} is not a regular file", latch_path.display()));
    }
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
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        dir_opts.custom_flags(LATCH_O_NOFOLLOW | LATCH_O_CLOEXEC | LATCH_O_NONBLOCK);
    }
    if let Ok(dir_file) = dir_opts.open(state_dir) {
        let _ = dir_file.sync_all();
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
        // Low-crest (-16.6 dBFS RMS at -15.5 dBFS peak) pre-tilted 3000 Hz square wave
        // (16 exact full cycles per 256-frame block, zero DC offset, strong 400..2500 Hz
        // sense current > 0.13 A while canceling 150 Hz HPF droop).
        let mut buf = vec![0i32; PERIOD * 2];
        let tilt = 0.35_f64;
        for f in 0..PERIOD {
            let pos = f % 16;
            let x = if pos < 8 {
                (1.0 - tilt) + tilt * (pos as f64 / 7.0)
            } else {
                -(1.0 - tilt) - tilt * ((pos - 8) as f64 / 7.0)
            };
            let s = (x * f64::from(i32::MAX)).round() as i32;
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

        // Brand-new process start (HOT at 120 C in governor, 105 C in verifier ODE and t_ver_meas).
        {
            let ts = lim
                .protection_ref_for_test()
                .unwrap()
                .thermal_sense_ref_for_test()
                .unwrap();
            assert!((ts.governor_model_temp_c(0) - 120.0).abs() < 1e-6);
            assert!((ts.verifier_model_temp_c(0) - 105.0).abs() < 1e-6);
            assert!((ts.verifier_meas_temp_c(0) - 105.0).abs() < 1e-6);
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

        // 2. +5% unit R_cold + cone motion resistive back-EMF + voice-coil inductance lag:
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
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];

        // Helper to warm up a healthy in-band 1 kHz stream for 20 blocks so playback delay ring is full.
        let mut run_fault_case = |configure_sim: &dyn Fn(&mut PhysicalSpeakerSim)| -> SenseElectricalFault {
            let mut lim = stage2b_limiter(ts_cfg.clone());
            let mut sim = PhysicalSpeakerSim::new(ts_cfg.clone(), 50.0, 1.0);
            let mut now_ns = 1_000_000_000_u64;
            lim.advance_thermal_clock(now_ns);
            now_ns += 600_000_000_000;
            lim.advance_thermal_clock(now_ns);
            lim.note_sense_capture_started();
            for blk in 0..20_u64 {
                now_ns += BLOCK_NS;
                let tone = make_tone_block(1_000.0, blk);
                let block = lim.process_block_at(&tone, &mut out, now_ns).unwrap();
                lim.record_playback_block(block.samples());
                sim.synth_sense_block(block.samples(), &mut sense);
                lim.process_sense_period(&sense, now_ns).unwrap();
                sense.fill(0);
            }
            configure_sim(&mut sim);
            for blk in 20..50_u64 {
                now_ns += BLOCK_NS;
                let tone = make_tone_block(1_000.0, blk);
                let block = lim.process_block_at(&tone, &mut out, now_ns).unwrap();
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

    #[test]
    fn r1_dead_short_zero_voltage_high_current_trips_impedance_fault() {
        let mut ts_cfg = j313_thermal_sense_cfg();
        ts_cfg.min_sense_current_a = 0.02;
        let mut lim = stage2b_limiter(ts_cfg.clone());
        let mut sim = PhysicalSpeakerSim::new(ts_cfg, 50.0, 1.0);
        let sq = make_square_block();
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];
        let mut now_ns = 1_000_000_000_u64;
        lim.advance_thermal_clock(now_ns);
        now_ns += 600_000_000_000;
        lim.advance_thermal_clock(now_ns);
        lim.note_sense_capture_started();

        // Warm up with nominal sense so playback ring is populated.
        for _ in 0..16 {
            now_ns += BLOCK_NS;
            let block = lim.process_block_at(&sq, &mut out, now_ns).unwrap();
            lim.record_playback_block(block.samples());
            sim.synth_sense_block(block.samples(), &mut sense);
            lim.process_sense_period(&sense, now_ns).unwrap();
            sense.fill(0);
        }

        // Inject dead short: V == 0.0 V exactly, I = 0.50 A high-frequency alternating current!
        // Note: use a 1 kHz tone and drive sense directly with raw_v = 0, raw_i = +/- 0.50 A
        // on speaker 0 while playback ring is quiet enough not to trip V-mismatch first.
        let quiet = vec![0i32; PERIOD * 2];
        for _ in 0..20 {
            now_ns += BLOCK_NS;
            let block = lim.process_block_at(&quiet, &mut out, now_ns).unwrap();
            lim.record_playback_block(block.samples());
        }
        let mut caught = None;
        for blk in 0..12_u64 {
            now_ns += BLOCK_NS;
            let block = lim.process_block_at(&quiet, &mut out, now_ns).unwrap();
            lim.record_playback_block(block.samples());
            sense.fill(0);
            for f in 0..PERIOD {
                let t = (blk * PERIOD as u64 + f as u64) as f64 / f64::from(FS);
                let i_a = 0.50 * (2.0 * PI * 1_000.0 * t).sin();
                let qi = ((i_a / 3.75) * S16_FULL_SCALE).round() as i16;
                sense[f * 4] = qi; // is_chan = 0
                sense[f * 4 + 1] = 0; // vs_chan = 1 -> DEAD SHORT V == 0!
            }
            let res = lim.process_sense_period(&sense, now_ns);
            sense.fill(0);
            if let Err(fault) = res {
                caught = Some(fault);
                break;
            }
        }
        assert!(
            matches!(caught, Some(SenseElectricalFault::ImpedanceOutOfRange { speaker: 0, .. })),
            "dead short (V == 0, I > min_sense_current_a) MUST trip ImpedanceOutOfRange, got {caught:?}"
        );
    }

    #[test]
    fn r1_true_open_circuit_zero_current_trips_at_both_minus_15_and_minus_30_dbfs() {
        for (label, ceiling_cdb, stage2a_rms_cdb, sub_hp_cdb) in [
            ("-15 dBFS", -1500, -1800, -2200),
            ("-30 dBFS", -3000, -3300, -3700),
        ] {
            let mut ts_cfg = j313_thermal_sense_cfg();
            ts_cfg.max_rms_cdb = ceiling_cdb;
            ts_cfg.min_sense_current_a = 0.02;
            let mut prot = j313_stage2a_prot();
            prot.rms_ceiling_cdb = stage2a_rms_cdb;
            prot.sub_hp_ceiling_cdb = sub_hp_cdb;
            let mut lim = SpeakerLimiter::new(LimiterConfig {
                sample_rate_hz: FS,
                channels: 2,
                period_frames: PERIOD,
                ceiling_cdb,
                dc_blocker_hz: 20,
                idle_release_ms: 500,
                dsp: None,
                protection: Some(prot),
                thermal_sense: Some(ts_cfg.clone()),
            })
            .expect("construct limiter");
            let mut sim = PhysicalSpeakerSim::new(ts_cfg, 50.0, 1.0);
            let mut out = vec![0i32; PERIOD * 2];
            let mut sense = vec![0i16; PERIOD * 4];
            let mut now_ns = 1_000_000_000_u64;
            lim.advance_thermal_clock(now_ns);
            now_ns += 600_000_000_000;
            lim.advance_thermal_clock(now_ns);
            lim.note_sense_capture_started();

            // Warm up with nominal sense.
            for blk in 0..12_u64 {
                now_ns += BLOCK_NS;
                let tone = make_tone_block(1_000.0, blk);
                let block = lim.process_block_at(&tone, &mut out, now_ns).unwrap();
                lim.record_playback_block(block.samples());
                sim.synth_sense_block(block.samples(), &mut sense);
                lim.process_sense_period(&sense, now_ns).unwrap();
                sense.fill(0);
            }

            // Inject TRUE OPEN CIRCUIT: I == 0.0 A (i_scale_fault = 0.0), V nominal!
            sim.i_scale_fault = 0.0;
            let mut caught = None;
            for blk in 12..32_u64 {
                now_ns += BLOCK_NS;
                let tone = make_tone_block(1_000.0, blk);
                let block = lim.process_block_at(&tone, &mut out, now_ns).unwrap();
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
                matches!(caught, Some(SenseElectricalFault::ImpedanceOutOfRange { .. })),
                "true open circuit (I == 0) at {label} MUST trip ImpedanceOutOfRange, got {caught:?}"
            );
        }
    }

    #[test]
    fn r1_inverted_polarity_trips_at_minus_30_dbfs() {
        let mut ts_cfg = j313_thermal_sense_cfg();
        ts_cfg.max_rms_cdb = -3000;
        ts_cfg.min_sense_current_a = 0.02;
        let mut prot = j313_stage2a_prot();
        prot.rms_ceiling_cdb = -3300;
        prot.sub_hp_ceiling_cdb = -3700;
        let mut lim = SpeakerLimiter::new(LimiterConfig {
            sample_rate_hz: FS,
            channels: 2,
            period_frames: PERIOD,
            ceiling_cdb: -3000,
            dc_blocker_hz: 20,
            idle_release_ms: 500,
            dsp: None,
            protection: Some(prot),
            thermal_sense: Some(ts_cfg.clone()),
        })
        .expect("construct -30 dBFS limiter");
        let mut sim = PhysicalSpeakerSim::new(ts_cfg, 50.0, 1.0);
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];
        let mut now_ns = 1_000_000_000_u64;
        lim.advance_thermal_clock(now_ns);
        now_ns += 600_000_000_000;
        lim.advance_thermal_clock(now_ns);
        lim.note_sense_capture_started();

        sim.invert_current = true;
        let mut caught = None;
        for blk in 0..20_u64 {
            now_ns += BLOCK_NS;
            let tone = make_tone_block(1_000.0, blk);
            let block = lim.process_block_at(&tone, &mut out, now_ns).unwrap();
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
            matches!(caught, Some(SenseElectricalFault::InvertedPolarity { .. })),
            "inverted polarity at -30 dBFS MUST trip InvertedPolarity, got {caught:?}"
        );
    }

    #[test]
    fn r1_per_speaker_sense_validity_refuses_unlock_when_one_driven_speaker_lacks_sense() {
        let mut ts_cfg = j313_thermal_sense_cfg();
        ts_cfg.min_sense_current_a = 0.02;
        let mut lim = stage2b_limiter(ts_cfg.clone());
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];
        let mut now_ns = 1_000_000_000_u64;
        lim.advance_thermal_clock(now_ns);
        now_ns += 600_000_000_000;
        lim.advance_thermal_clock(now_ns);
        lim.note_sense_capture_started();

        // Drive BOTH L and R channels with loud 1 kHz tone.
        // Give L nominal in-phase V & I (valid gated sense).
        // Give R nominal V with 90-degree quadrature I (so V matches playback and |I| > V/r_max,
        // meaning no electrical fault, yet R's power factor = 0 < 0.50 -> R has NO valid gated sense!).
        let inv_fs = 1.0 / f64::from(i32::MAX);
        for blk in 0..15_u64 {
            now_ns += BLOCK_NS;
            let tone = make_tone_block(1_000.0, blk);
            let block = lim.process_block_at(&tone, &mut out, now_ns).unwrap();
            lim.record_playback_block(block.samples());
            sense.fill(0);
            for (f, pb) in block.samples().as_chunks::<2>().0.iter().enumerate() {
                let off = f * 4;
                // Left: valid in-phase V and I.
                let v_l = f64::from(pb[0]) * inv_fs * 8.92;
                let i_l = v_l / 5.45;
                sense[off] = ((i_l / 3.75) * S16_FULL_SCALE).round() as i16;
                sense[off + 1] = ((v_l / 14.0) * S16_FULL_SCALE).round() as i16;

                // Right: nominal V at 1 kHz, orthogonal 2.5 kHz I (pf ~= 0 < 0.50 -> un-gated!).
                let v_r = f64::from(pb[1]) * inv_fs * 8.92;
                let t = (blk * PERIOD as u64 + f as u64) as f64 / f64::from(FS);
                let i_r = (0.125 * 8.92 / 5.45) * (2.0 * PI * 2_500.0 * t).sin();
                sense[off + 2] = ((i_r / 3.75) * S16_FULL_SCALE).round() as i16;
                sense[off + 3] = ((v_r / 14.0) * S16_FULL_SCALE).round() as i16;
            }
            lim.process_sense_period(&sense, now_ns).unwrap();
            sense.fill(0);
        }

        let active = lim
            .protection_ref_for_test()
            .unwrap()
            .thermal_sense_ref_for_test()
            .unwrap()
            .is_stage2b_active();
        assert!(
            !active,
            "Stage 2b MUST refuse to unlock extra headroom when both L and R are driven but R lacks valid gated sense!"
        );

        // Now verify pure mono-left (ONLY L driven, R silent) with valid L sense DOES unlock Stage 2b!
        let mut lim_mono = stage2b_limiter(ts_cfg);
        let mut now_m = 1_000_000_000_u64;
        lim_mono.advance_thermal_clock(now_m);
        now_m += 600_000_000_000;
        lim_mono.advance_thermal_clock(now_m);
        lim_mono.note_sense_capture_started();
        for blk in 0..10_u64 {
            now_m += BLOCK_NS;
            let mut mono_tone = make_tone_block(1_000.0, blk);
            for f in 0..PERIOD {
                mono_tone[2 * f + 1] = 0; // R silent (not driven)
            }
            let block = lim_mono.process_block_at(&mono_tone, &mut out, now_m).unwrap();
            lim_mono.record_playback_block(block.samples());
            sense.fill(0);
            for (f, pb) in block.samples().as_chunks::<2>().0.iter().enumerate() {
                let off = f * 4;
                let v_l = f64::from(pb[0]) * inv_fs * 8.92;
                let i_l = v_l / 5.45;
                sense[off] = ((i_l / 3.75) * S16_FULL_SCALE).round() as i16;
                sense[off + 1] = ((v_l / 14.0) * S16_FULL_SCALE).round() as i16;
            }
            lim_mono.process_sense_period(&sense, now_m).unwrap();
            sense.fill(0);
        }
        assert!(
            lim_mono
                .protection_ref_for_test()
                .unwrap()
                .thermal_sense_ref_for_test()
                .unwrap()
                .is_stage2b_active(),
            "pure mono-left (R silent) with fresh valid L sense should unlock Stage 2b"
        );
    }

    #[test]
    fn r1_headroom_withdraws_immediately_before_stale_block_when_sense_stops() {
        let mut ts_cfg = j313_thermal_sense_cfg();
        ts_cfg.min_sense_current_a = 0.02;
        let mut lim = stage2b_limiter(ts_cfg.clone());
        let mut sim = PhysicalSpeakerSim::new(ts_cfg, 50.0, 1.0);
        let sq = make_square_block();
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];
        let mut now_ns = 1_000_000_000_u64;
        lim.advance_thermal_clock(now_ns);
        now_ns += 600_000_000_000;
        lim.advance_thermal_clock(now_ns);
        lim.note_sense_capture_started();

        // Activate Stage 2b with healthy sense.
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
            "Stage 2b must be active before sense stops"
        );

        // Now STOP sense arrivals completely while audio continues past max_sense_stall_periods (4 periods = 21.33 ms)!
        for _ in 0..5 {
            now_ns += BLOCK_NS;
            let _ = lim.process_block_at(&sq, &mut out, now_ns).unwrap();
        }
        let still_active = lim
            .protection_ref_for_test()
            .unwrap()
            .thermal_sense_ref_for_test()
            .unwrap()
            .is_stage2b_active();
        assert!(
            !still_active,
            "Stage 2b headroom MUST withdraw immediately in begin_block when sense arrivals stall!"
        );
    }

    #[test]
    fn r1_hot_coil_120c_with_minus_10_pct_r_cold_stays_conservative_via_power_model() {
        // Hot-coil (~115-120 C) + -10% low-R_cold manufacturing corner:
        // Even though R_hat under-reads temperature by ~27 C due to -10% R_cold,
        // T_model is driven by directly measured electrical power P = V * I (independent of R_cold!)
        // so T_model tracks within < 3 C of true coil temperature and T_eff = max(T_model, T_meas)
        // stays strictly conservative (>= T_actual)!
        let mut ts_cfg = j313_thermal_sense_cfg();
        ts_cfg.min_sense_current_a = 0.02;
        for s in &mut ts_cfg.speakers {
            s.tr_coil_k_per_w = 180.0;
            s.tr_magnet_k_per_w = 36.0;
            s.tau_coil_s = 1.0;
            s.tau_magnet_s = 12.0;
        }
        let mut lim = stage2b_limiter(ts_cfg.clone());
        let mut sim = PhysicalSpeakerSim::new(ts_cfg, 50.0, 0.90);
        // Pre-heat both physical simulator and cooled-to-ambient governor/verifier baseline,
        // then run sustained square wave to drive coil toward ~105-118 C.
        let sq = make_square_block();
        let mut out = vec![0i32; PERIOD * 2];
        let mut sense = vec![0i16; PERIOD * 4];
        let mut now_ns = 1_000_000_000_u64;
        lim.advance_thermal_clock(now_ns);
        now_ns += 600_000_000_000;
        lim.advance_thermal_clock(now_ns);
        lim.note_sense_capture_started();

        // Force governor cold only for the first heating phase? No — use real governor & check
        // direct ODE tracking by driving with SenseSafetyVerifier & Governor simultaneously!
        // First cool verifier+governor to 50 C (already done by 600 s idle).
        for _ in 0..900 {
            now_ns += BLOCK_NS;
            let block = lim.process_block_at(&sq, &mut out, now_ns).unwrap();
            lim.record_playback_block(block.samples());
            sim.synth_sense_block(block.samples(), &mut sense);
            lim.process_sense_period(&sense, now_ns).unwrap();
            sense.fill(0);
        }
        let ts = lim
            .protection_ref_for_test()
            .unwrap()
            .thermal_sense_ref_for_test()
            .unwrap();
        let t_actual = sim.true_coil_temp_c(0);
        let t_model = ts.governor_model_temp_c(0);
        let t_eff = ts.governor_t_eff_c();
        assert!(
            t_actual > 95.0,
            "expected heated coil > 95 C for hot-coil corner test, got {t_actual:.1} C"
        );
        assert!(
            (t_model - t_actual).abs() < 3.0,
            "T_model ({t_model:.2} C) must track true coil temp ({t_actual:.2} C) within < 3 C even at -10% R_cold"
        );
        assert!(
            t_eff >= t_actual - 0.5,
            "T_eff ({t_eff:.2} C) must stay strictly conservative vs true coil temp ({t_actual:.2} C) at -10% R_cold"
        );

        // Also test at exact 120 C hot coil with -10% R_cold in standalone SenseSafetyVerifier
        // (verifier ODE + physical sim both heated from 50 C up to 120 C): verifier catches
        // 120 C breach via P = V*I T_model even though R_hat under-reads!
        let mut ts_cfg2 = j313_thermal_sense_cfg();
        ts_cfg2.min_sense_current_a = 0.02;
        for s in &mut ts_cfg2.speakers {
            s.tr_coil_k_per_w = 200.0;
            s.tr_magnet_k_per_w = 40.0;
            s.tau_coil_s = 0.8;
            s.tau_magnet_s = 8.0;
        }
        let mut ver = SenseSafetyVerifier::new(&ts_cfg2, FS, 2, PERIOD).unwrap();
        let mut sim2 = PhysicalSpeakerSim::new(ts_cfg2, 50.0, 0.90);
        let mut t2 = 1_000_000_000_u64;
        ver.advance_clock(t2);
        t2 += 600_000_000_000;
        ver.advance_clock(t2);
        // Synthesize -15 dBFS square playback directly so P ~= 0.52 W heats coil past 120 C!
        let amp_15 = (crate::limiter::cdb_to_linear(-1500) * f64::from(i32::MAX)).round() as i32;
        let mut pb_15 = vec![0i32; PERIOD * 2];
        for f in 0..PERIOD {
            let v = if (f / 4).is_multiple_of(2) { amp_15 } else { -amp_15 };
            pb_15[2 * f] = v;
            pb_15[2 * f + 1] = v;
        }
        let mut breached = false;
        for _ in 0..1000 {
            t2 += BLOCK_NS;
            ver.record_playback_block(&pb_15);
            sim2.synth_sense_block(&pb_15, &mut sense);
            let res = ver.verify_sense_period(&sense, t2);
            sense.fill(0);
            if matches!(res, Err(SenseElectricalFault::ThermalLimitBreach { .. })) {
                assert!(
                    (ver.model_temp_c(0) - sim2.true_coil_temp_c(0)).abs() < 3.0,
                    "verifier T_model ({:.2} C) vs true ({:.2} C) must stay within < 3 C at 120 C / -10% R_cold",
                    ver.model_temp_c(0),
                    sim2.true_coil_temp_c(0)
                );
                breached = true;
                break;
            }
            res.expect("no spurious non-thermal fault during -10% R_cold heating");
        }
        assert!(
            breached,
            "SenseSafetyVerifier must catch 120 C overheat via P = V*I T_model even at -10% R_cold"
        );
    }

    #[test]
    fn r1_bounded_impedance_window_and_t_meas_idle_decay_and_verifier_validation() {
        // 1. SenseSafetyVerifier::new validates config directly (Codex P1 L1).
        let mut bad_cfg = j313_thermal_sense_cfg();
        bad_cfg.speakers[1].playback_chan = 0; // duplicate playback_chan
        assert!(SenseSafetyVerifier::new(&bad_cfg, FS, 2, PERIOD).is_err());
        let good_cfg = j313_thermal_sense_cfg();
        assert!(SenseSafetyVerifier::new(&good_cfg, 1_000, 2, PERIOD).is_err());
        assert!(SenseSafetyVerifier::new(&good_cfg, FS, 0, PERIOD).is_err());
        assert!(SenseSafetyVerifier::new(&good_cfg, FS, 2, 0).is_err());

        // 2. Idle advance_clock decays BOTH t_ver_meas and governor t_meas toward t_ambient.
        let mut ver = SenseSafetyVerifier::new(&good_cfg, FS, 2, PERIOD).unwrap();
        assert!((ver.meas_temp_c(0) - 105.0).abs() < 1e-6);
        ver.advance_clock(1_000_000_000);
        ver.advance_clock(1_000_000_000 + 60_000_000_000); // 60 s idle (~25 * tau_coil)
        assert!(
            (ver.meas_temp_c(0) - 50.0).abs() < 0.01,
            "t_ver_meas must decay toward t_ambient (50 C) during idle, got {:.2} C",
            ver.meas_temp_c(0)
        );

        // 3. Disconnected intermittent impedance hits > 500 ms apart NEVER accumulate into boot latch!
        let mut ts_cfg = j313_thermal_sense_cfg();
        ts_cfg.min_sense_current_a = 0.02;
        let mut ver2 = SenseSafetyVerifier::new(&ts_cfg, FS, 2, PERIOD).unwrap();
        let mut sense = vec![0i16; PERIOD * 4];
        let mut t = 1_000_000_000_u64;
        // Inject 10 isolated dead-short blocks spaced 1.0 s apart (> 500 ms window): must NOT trip!
        for hit in 0..10_u64 {
            t += 1_000_000_000;
            sense.fill(0);
            for f in 0..PERIOD {
                let tm = (hit * PERIOD as u64 + f as u64) as f64 / f64::from(FS);
                let i_a = 0.50 * (2.0 * PI * 1_000.0 * tm).sin();
                sense[f * 4] = ((i_a / 3.75) * S16_FULL_SCALE).round() as i16;
                sense[f * 4 + 1] = 0;
            }
            ver2.verify_sense_period(&sense, t)
                .expect("intermittent impedance hits > 500 ms apart must not accumulate into boot latch");
        }

        // 4. ZeroizeI16Buf volatile zeroing works cleanly.
        let mut z = ZeroizeI16Buf::new(16);
        z.as_mut_slice().fill(12345);
        z.zeroize_volatile();
        assert!(z.as_slice().iter().all(|&s| s == 0));

        // 5. check_electrical_fault_latch_in fails closed on non-regular latch path & non-dir state_dir.
        let mut dir = std::env::temp_dir();
        dir.push(format!(
            "rouge-stage2b-latch-io-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(dir.join(ELECTRICAL_FAULT_LATCH_FILE)).unwrap();
        assert!(
            check_electrical_fault_latch_in(&dir).is_err(),
            "directory at latch path must fail closed"
        );
        let not_a_dir = dir.join("plainfile");
        fs::write(&not_a_dir, b"x").unwrap();
        assert!(
            check_electrical_fault_latch_in(&not_a_dir).is_err(),
            "non-directory state_dir must fail closed"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn fix1_cold_coil_tonal_hump_withdraws_stage2b_without_boot_latch_and_real_overheat_still_latches() {
        let cfg = j313_thermal_sense_cfg();
        let z = 4.9_f64;
        let amp_15 = 0.1778_f64;

        // 1. Cold-coil 500 Hz tonal resistive humps (x1.3..x2.0) at -15 dBFS for 400 blocks:
        //    MUST NEVER return Err(SenseElectricalFault) (no Class B boot latch!).
        for (label, re_mult) in [
            ("real part x1.3", 1.3_f64),
            ("real part x1.4", 1.4_f64),
            ("real part x1.5", 1.5_f64),
            ("real part x1.6", 1.6_f64),
            ("real part x2.0", 2.0_f64),
        ] {
            let mut v = SenseSafetyVerifier::new(&cfg, FS, 2, PERIOD).unwrap();
            let mut now = 1_000_000_000_u64;
            let mut pb = vec![0i32; PERIOD * 2];
            let mut s = vec![0i16; PERIOD * 4];
            let r = re_mult * z;
            for blk in 0..400_usize {
                for n in 0..PERIOD {
                    let w = 2.0 * PI * 500.0 / f64::from(FS);
                    let a = w * ((blk * PERIOD + n) as f64);
                    let x = amp_15 * a.sin();
                    let q = (x * f64::from(i32::MAX)) as i32;
                    pb[n * 2] = q;
                    pb[n * 2 + 1] = q;
                    let vv = x * 8.92;
                    let ii = vv / r;
                    for ch in 0..2 {
                        s[n * 4 + ch * 2] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                        s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                    }
                }
                v.record_playback_block(&pb);
                now += BLOCK_NS;
                v.verify_sense_period(&s, now).unwrap_or_else(|e| {
                    panic!("cold coil 500 Hz {label} must NOT boot-latch, got {e} at block {}", blk + 1)
                });
            }
        }

        // 2. ThermalSenseCore withdraws Stage 2b immediately to Stage 2a floor on x1.5 hump
        //    without returning Err(SenseElectricalFault)!
        let mut core = ThermalSenseCore::new(&cfg, &j313_stage2a_prot(), FS, 2, PERIOD, -1500).unwrap();
        let mut now = 1_000_000_000_u64;
        core.advance_thermal_clock(now);
        now += 600_000_000_000;
        core.advance_thermal_clock(now);
        core.note_sense_capture_started();
        let mut pb = vec![0i32; PERIOD * 2];
        let mut s = vec![0i16; PERIOD * 4];
        // First activate Stage 2b cleanly with nominal 1 kHz tone (1.0x z_nominal).
        for blk in 0..10_usize {
            for n in 0..PERIOD {
                let w = 2.0 * PI * 1_000.0 / f64::from(FS);
                let a = w * ((blk * PERIOD + n) as f64);
                let x = amp_15 * a.sin();
                let q = (x * f64::from(i32::MAX)) as i32;
                pb[n * 2] = q;
                pb[n * 2 + 1] = q;
                let vv = x * 8.92;
                let ii = vv / z;
                for ch in 0..2 {
                    s[n * 4 + ch * 2] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                    s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                }
            }
            now += BLOCK_NS;
            core.record_playback_block(&pb);
            core.note_playback_activity(&pb, now);
            core.process_sense_period(&s, now).unwrap();
        }
        assert!(core.is_stage2b_active(), "Stage 2b should be active before tonal hump");

        // Now present a 500 Hz x1.5 tonal resistive hump on the cold coil: must withdraw
        // Stage 2b cleanly back to Stage 2a floor (-1800 cdB) with NO Class B Err!
        let mut last_dec = core.current_decision();
        for blk in 10..30_usize {
            for n in 0..PERIOD {
                let w = 2.0 * PI * 500.0 / f64::from(FS);
                let a = w * ((blk * PERIOD + n) as f64);
                let x = amp_15 * a.sin();
                let q = (x * f64::from(i32::MAX)) as i32;
                pb[n * 2] = q;
                pb[n * 2 + 1] = q;
                let vv = x * 8.92;
                let ii = vv / (1.5 * z);
                for ch in 0..2 {
                    s[n * 4 + ch * 2] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                    s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                }
            }
            now += BLOCK_NS;
            core.record_playback_block(&pb);
            core.note_playback_activity(&pb, now);
            last_dec = core
                .process_sense_period(&s, now)
                .expect("x1.5 cold tonal hump must withdraw Stage 2b, NOT Class B latch");
        }
        assert!(
            !core.is_stage2b_active() && !last_dec.stage2b_active && last_dec.verifier_rms_cap_cdb == -1800,
            "x1.5 tonal hump must immediately withdraw Stage 2b back to Stage 2a floor (-1800), got {last_dec:?}"
        );

        // 3a. Real heated coil: T_ver_model >= t_limit - t_hysteresis_c (115 C) AND T_ver_meas > 120 C
        //     -> MUST immediately return Err(ThermalLimitBreach)!
        let mut cfg_hot = cfg.clone();
        for spk in &mut cfg_hot.speakers {
            spk.tr_coil_k_per_w = 180.0;
            spk.tr_magnet_k_per_w = 36.0;
            spk.tau_coil_s = 1.0;
            spk.tau_magnet_s = 20.0;
        }
        let mut v_corrob = SenseSafetyVerifier::new(&cfg_hot, FS, 2, PERIOD).unwrap();
        let mut t_c = 1_000_000_000_u64;
        // Heat T_ver_model from hot-start 105 C up past 115 C (but < 120 C) with nominal 1.0x tone,
        // then inject T_meas > 120 C (1.45x): must immediately Class B latch!
        let mut heated_in_band = false;
        for blk in 0..400_usize {
            for n in 0..PERIOD {
                let w = 2.0 * PI * 1_000.0 / f64::from(FS);
                let a = w * ((blk * PERIOD + n) as f64);
                let x = 0.25 * a.sin();
                let q = (x * f64::from(i32::MAX)) as i32;
                pb[n * 2] = q;
                pb[n * 2 + 1] = q;
                let vv = x * 8.92;
                let ii = vv / z;
                for ch in 0..2 {
                    s[n * 4 + ch * 2] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                    s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                }
            }
            t_c += BLOCK_NS;
            v_corrob.record_playback_block(&pb);
            v_corrob.verify_sense_period(&s, t_c).unwrap();
            if v_corrob.model_temp_c(0) >= 115.5 && v_corrob.model_temp_c(0) < 119.5 {
                heated_in_band = true;
                break;
            }
        }
        assert!(heated_in_band, "test setup failed to heat T_model into 115.5..119.5 C");
        let mut corrob_breached = false;
        for blk in 400..420_usize {
            for n in 0..PERIOD {
                let w = 2.0 * PI * 1_000.0 / f64::from(FS);
                let a = w * ((blk * PERIOD + n) as f64);
                let x = 0.1778 * a.sin();
                let q = (x * f64::from(i32::MAX)) as i32;
                pb[n * 2] = q;
                pb[n * 2 + 1] = q;
                let vv = x * 8.92;
                let ii = vv / (1.45 * z);
                for ch in 0..2 {
                    s[n * 4 + ch * 2] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                    s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                }
            }
            t_c += BLOCK_NS;
            v_corrob.record_playback_block(&pb);
            if matches!(
                v_corrob.verify_sense_period(&s, t_c),
                Err(SenseElectricalFault::ThermalLimitBreach { .. })
            ) {
                corrob_breached = true;
                break;
            }
        }
        assert!(
            corrob_breached,
            "T_ver_meas > t_limit corroborated by T_ver_model >= t_limit - t_hysteresis_c MUST trip Class B!"
        );

        // 3b. Sustained high-power runaway (>= 2 * tau_coil while p_sustained >= 0.5 * (t_limit - t_ambient) / (tr_coil + tr_magnet)):
        //     even when T_ver_model stays below 115 C (underestimated tr_coil), MUST escalate to Class B!
        let mut cfg_under = cfg.clone();
        for spk in &mut cfg_under.speakers {
            // Keep T_model well below 115 C (~85 C at 1.2 W) while p_heat_thresh = 0.5 * 70 / 30 = 1.17 W,
            // OR use realistic j313 tr_coil=29, tr_magnet=36 (p_heat_thresh = 0.538 W) and cool from 50 C
            // at P = 0.90 W so T_model stays < 115 C for 4.8 s while T_meas > 120 C!
            spk.tau_coil_s = 2.4;
            spk.tau_magnet_s = 80.0;
        }
        let mut v_run = SenseSafetyVerifier::new(&cfg_under, FS, 2, PERIOD).unwrap();
        let mut t_r = 1_000_000_000_u64;
        // Cool verifier to ambient 50 C first so T_model starts at 50 C and stays < 115 C during 5 s at 0.95 W!
        v_run.advance_clock(t_r);
        t_r += 600_000_000_000;
        v_run.advance_clock(t_r);
        // At amp = 0.42 sine, V_rms = 2.65 V, R = 1.45 * 4.9 = 7.105 ohm -> P = 0.988 W >= 0.538 W!
        // After 5 s: dt_coil <= 0.988*29 = 28.6 C, dt_magnet <= 0.988*36*(1-e^-5/80) = 2.2 C -> T_model ~= 81 C < 115 C!
        let mut escalated = false;
        let mut escalated_block = 0usize;
        for blk in 0..1300_usize {
            for n in 0..PERIOD {
                let w = 2.0 * PI * 1_000.0 / f64::from(FS);
                let a = w * ((blk * PERIOD + n) as f64);
                let x = 0.42 * a.sin();
                let q = (x * f64::from(i32::MAX)) as i32;
                pb[n * 2] = q;
                pb[n * 2 + 1] = q;
                let vv = x * 8.92;
                let ii = vv / (1.45 * z);
                for ch in 0..2 {
                    s[n * 4 + ch * 2] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                    s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                }
            }
            t_r += BLOCK_NS;
            v_run.record_playback_block(&pb);
            let res = v_run.verify_sense_period(&s, t_r);
            if matches!(res, Err(SenseElectricalFault::ThermalLimitBreach { .. })) {
                escalated = true;
                escalated_block = blk + 1;
                break;
            }
            res.expect("unexpected non-thermal fault during sustained high-power runaway test");
        }
        assert!(
            escalated && escalated_block >= 850,
            "sustained high-power T_ver_meas > t_limit for >= 2*tau_coil (4.8 s ~= 900 blocks) MUST escalate to Class B (escalated={escalated}, block={escalated_block})"
        );
    }

    #[test]
    fn fix2_bandlimited_sense_rejects_hf_inductive_and_skew_false_latches_while_catching_inband_faults() {
        let cfg = j313_thermal_sense_cfg();
        let z = 4.9_f64;

        // 1. Every high-frequency inductive and V/I-skew case at BOTH -15 dBFS and -30 dBFS -> 0 false latches!
        for (amp_label, amp) in [("-15 dBFS", 0.1778_f64), ("-30 dBFS", 0.03162_f64)] {
            for freq in [5_000.0_f64, 10_000.0, 15_000.0, 20_000.0] {
                for (case_label, re, im, skew) in [
                    ("inductive |Z| x2.7", 1.0_f64, 2.5_f64, 0.0_f64),
                    ("inductive |Z| x2.2", 1.0_f64, 1.96_f64, 0.0_f64),
                    ("skew 1.0 sample", 1.0_f64, 0.0_f64, 1.0_f64),
                    ("skew 0.5 sample", 1.0_f64, 0.0_f64, 0.5_f64),
                ] {
                    let mut v = SenseSafetyVerifier::new(&cfg, FS, 2, PERIOD).unwrap();
                    let mag = (re * re + im * im).sqrt() * z;
                    let ph = im.atan2(re);
                    let mut now = 1_000_000_000_u64;
                    let mut pb = vec![0i32; PERIOD * 2];
                    let mut s = vec![0i16; PERIOD * 4];
                    for blk in 0..400_usize {
                        let w = 2.0 * PI * freq / f64::from(FS);
                        for n in 0..PERIOD {
                            let a = w * ((blk * PERIOD + n) as f64);
                            let x = amp * a.sin();
                            let q = (x * f64::from(i32::MAX)) as i32;
                            pb[n * 2] = q;
                            pb[n * 2 + 1] = q;
                            let vv = x * 8.92;
                            let ii = amp * 8.92 / mag * (a - ph + w * skew).sin();
                            for ch in 0..2 {
                                s[n * 4 + ch * 2] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                                s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                            }
                        }
                        v.record_playback_block(&pb);
                        now += BLOCK_NS;
                        v.verify_sense_period(&s, now).unwrap_or_else(|e| {
                            panic!(
                                "HF false latch at {amp_label} {freq} Hz {case_label} on block {}: {e}",
                                blk + 1
                            )
                        });
                    }
                }
            }
        }

        // 2. True in-band (1 kHz) open circuit (I == 0), dead short (V == 0), and inverted
        //    polarity STILL trip Class B immediately at BOTH -15 dBFS and -30 dBFS!
        for (amp_label, amp) in [("-15 dBFS", 0.1778_f64), ("-30 dBFS", 0.03162_f64)] {
            // Open circuit (I == 0)
            let mut v_open = SenseSafetyVerifier::new(&cfg, FS, 2, PERIOD).unwrap();
            let mut now = 1_000_000_000_u64;
            let mut pb = vec![0i32; PERIOD * 2];
            let mut s = vec![0i16; PERIOD * 4];
            let mut open_fault = None;
            for blk in 0..20_usize {
                let w = 2.0 * PI * 1_000.0 / f64::from(FS);
                for n in 0..PERIOD {
                    let a = w * ((blk * PERIOD + n) as f64);
                    let x = amp * a.sin();
                    let q = (x * f64::from(i32::MAX)) as i32;
                    pb[n * 2] = q;
                    pb[n * 2 + 1] = q;
                    let vv = x * 8.92;
                    for ch in 0..2 {
                        s[n * 4 + ch * 2] = 0; // I == 0 (open circuit)
                        s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                    }
                }
                v_open.record_playback_block(&pb);
                now += BLOCK_NS;
                if let Err(e) = v_open.verify_sense_period(&s, now) {
                    open_fault = Some(e);
                    break;
                }
            }
            assert!(
                matches!(open_fault, Some(SenseElectricalFault::ImpedanceOutOfRange { .. })),
                "in-band 1 kHz open circuit at {amp_label} MUST trip ImpedanceOutOfRange, got {open_fault:?}"
            );

            // Inverted polarity (-I)
            let mut v_pol = SenseSafetyVerifier::new(&cfg, FS, 2, PERIOD).unwrap();
            let mut now_p = 1_000_000_000_u64;
            let mut pol_fault = None;
            for blk in 0..20_usize {
                let w = 2.0 * PI * 1_000.0 / f64::from(FS);
                for n in 0..PERIOD {
                    let a = w * ((blk * PERIOD + n) as f64);
                    let x = amp * a.sin();
                    let q = (x * f64::from(i32::MAX)) as i32;
                    pb[n * 2] = q;
                    pb[n * 2 + 1] = q;
                    let vv = x * 8.92;
                    let ii = -vv / z;
                    for ch in 0..2 {
                        s[n * 4 + ch * 2] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                        s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                    }
                }
                v_pol.record_playback_block(&pb);
                now_p += BLOCK_NS;
                if let Err(e) = v_pol.verify_sense_period(&s, now_p) {
                    pol_fault = Some(e);
                    break;
                }
            }
            assert!(
                matches!(pol_fault, Some(SenseElectricalFault::InvertedPolarity { .. })),
                "in-band 1 kHz inverted polarity at {amp_label} MUST trip InvertedPolarity, got {pol_fault:?}"
            );
        }

        // Dead short (V == 0, I = 0.50 A at 1 kHz)
        let mut v_short = SenseSafetyVerifier::new(&cfg, FS, 2, PERIOD).unwrap();
        let mut now_s = 1_000_000_000_u64;
        let mut s = vec![0i16; PERIOD * 4];
        let mut short_fault = None;
        for blk in 0..20_usize {
            let w = 2.0 * PI * 1_000.0 / f64::from(FS);
            for n in 0..PERIOD {
                let a = w * ((blk * PERIOD + n) as f64);
                let ii = 0.50 * a.sin();
                s[n * 4] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                s[n * 4 + 1] = 0;
                s[n * 4 + 2] = 0;
                s[n * 4 + 3] = 0;
            }
            now_s += BLOCK_NS;
            if let Err(e) = v_short.verify_sense_period(&s, now_s) {
                short_fault = Some(e);
                break;
            }
        }
        assert!(
            matches!(short_fault, Some(SenseElectricalFault::ImpedanceOutOfRange { speaker: 0, .. })),
            "in-band 1 kHz dead short MUST trip ImpedanceOutOfRange, got {short_fault:?}"
        );
    }

    #[test]
    fn fix1_leaky_high_power_accumulator_resists_prearm_and_catches_50ms_pulsed_overheat() {
        let cfg = j313_thermal_sense_cfg();
        let z = 4.9_f64;

        // 0. Validate `t_hysteresis_c < spk.t_headroom_c` in both validate & validate_standalone.
        let mut bad_hyst = cfg.clone();
        bad_hyst.t_hysteresis_c = 15.0; // == t_headroom_c (15.0) -> must be rejected!
        assert!(bad_hyst.validate(&j313_stage2a_prot(), FS, 2, -1500).is_err());
        assert!(SenseSafetyVerifier::new(&bad_hyst, FS, 2, PERIOD).is_err());

        let synth = |pb: &mut [i32], s: &mut [i16], blk: usize, freq: f64, amp: f64, r_mult: f64| {
            let w = 2.0 * PI * freq / f64::from(FS);
            let r = r_mult * z;
            for n in 0..PERIOD {
                let a = w * ((blk * PERIOD + n) as f64);
                let x = amp * a.sin();
                let q = (x * f64::from(i32::MAX)) as i32;
                pb[n * 2] = q;
                pb[n * 2 + 1] = q;
                let vv = x * 8.92;
                let ii = vv / r;
                for ch in 0..2 {
                    s[n * 4 + ch * 2] = ((ii / 3.75) * S16_FULL_SCALE).round() as i16;
                    s[n * 4 + ch * 2 + 1] = ((vv / 14.0) * S16_FULL_SCALE).round() as i16;
                }
            }
        };

        // (a) Low-power tonal hump held >= 2 * tau_coil (5.33 s at ~0.17 W < 0.538 W),
        //     immediately followed by a brief high-power swell (~1.13 W for ~1.3 s total):
        //     MUST NOT pre-arm during the low-power phase or instant-latch Class B!
        let mut v_pre = SenseSafetyVerifier::new(&cfg, FS, 2, PERIOD).unwrap();
        let mut t = 1_000_000_000_u64;
        v_pre.advance_clock(t);
        t += 600_000_000_000;
        v_pre.advance_clock(t);
        let mut pb = vec![0i32; PERIOD * 2];
        let mut s = vec![0i16; PERIOD * 4];
        for blk in 0..1000_usize {
            synth(&mut pb, &mut s, blk, 500.0, 0.1778, 1.5);
            t += BLOCK_NS;
            v_pre.record_playback_block(&pb);
            let st = v_pre
                .verify_sense_period(&s, t)
                .expect("5.3 s low-power tonal hump must never Class B latch");
            if blk >= 5 {
                assert!(matches!(st, SenseVerifyStatus::WithdrawStage2b { .. }));
            }
        }
        // Brief high-power swell (250 blocks = 1.33 s << 4.8 s active high-power threshold):
        for blk in 1000..1250_usize {
            synth(&mut pb, &mut s, blk, 1_000.0, 0.45, 1.45);
            t += BLOCK_NS;
            v_pre.record_playback_block(&pb);
            let st = v_pre.verify_sense_period(&s, t).unwrap_or_else(|e| {
                panic!(
                    "low-power hump must NOT pre-arm Class B for brief high-power swell (latched at swell block {}: {e})",
                    blk - 1000 + 1
                )
            });
            assert!(matches!(st, SenseVerifyStatus::WithdrawStage2b { .. }));
        }

        // Hysteresis check on withdrawal: cool T_ver_meas into (115, 120] C (1.36x -> ~117.3 C):
        // must STAY WithdrawStage2b until T_ver_meas drops <= 115.0 C!
        for blk in 1250..1350_usize {
            synth(&mut pb, &mut s, blk, 1_000.0, 0.1778, 1.36);
            t += BLOCK_NS;
            v_pre.record_playback_block(&pb);
            let st = v_pre.verify_sense_period(&s, t).unwrap();
            assert!(
                matches!(st, SenseVerifyStatus::WithdrawStage2b { .. }),
                "withdrawal hysteresis must hold while T_ver_meas ({:.1} C) is in (115, 120] C",
                v_pre.meas_temp_c(0)
            );
        }
        // Now present nominal 1.0x (20 C) until T_ver_meas <= 115 C -> clears back to Ok!
        let mut cleared = false;
        for blk in 1350..1450_usize {
            synth(&mut pb, &mut s, blk, 1_000.0, 0.1778, 1.0);
            t += BLOCK_NS;
            v_pre.record_playback_block(&pb);
            if matches!(v_pre.verify_sense_period(&s, t).unwrap(), SenseVerifyStatus::Ok { .. }) {
                assert!(v_pre.meas_temp_c(0) <= 115.0);
                cleared = true;
                break;
            }
        }
        assert!(cleared, "withdrawal must clear once T_ver_meas cools <= t_limit - t_hysteresis_c");

        // (b) Pulsed high-power overheat with 50 ms gaps (240 ms on / 50 ms off, ~0.99 W when on):
        //     50 ms gaps decay over_temp_high_power_ns smoothly instead of wiping it, so sustained
        //     pulsed high-power runaway STILL accumulates and escalates to Class B!
        let mut v_pulse = SenseSafetyVerifier::new(&cfg, FS, 2, PERIOD).unwrap();
        let mut t_p = 1_000_000_000_u64;
        v_pulse.advance_clock(t_p);
        t_p += 600_000_000_000;
        v_pulse.advance_clock(t_p);
        let mut pulsed_breached = false;
        let mut blk = 0usize;
        for _cycle in 0..40_usize {
            for _ in 0..45_usize {
                synth(&mut pb, &mut s, blk, 1_000.0, 0.42, 1.45);
                t_p += BLOCK_NS;
                blk += 1;
                v_pulse.record_playback_block(&pb);
                let res = v_pulse.verify_sense_period(&s, t_p);
                if matches!(res, Err(SenseElectricalFault::ThermalLimitBreach { .. })) {
                    pulsed_breached = true;
                    break;
                }
                res.expect("no spurious non-thermal fault during pulsed high-power runaway");
            }
            if pulsed_breached {
                break;
            }
            // Inject a 50 ms gap (previously > 42.7 ms wiped over_temp_since_ns!).
            t_p += 50_000_000;
        }
        assert!(
            pulsed_breached,
            "pulsed high-power overheat with 50 ms gaps MUST still accumulate and trip Class B ThermalLimitBreach!"
        );
    }
}
