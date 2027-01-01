// SPDX-License-Identifier: GPL-3.0-only
//! Pure, zero-device, zero-crate Stage 1 speaker protection limiter (`T600`).
//!
//! Safety boundary: ONLY the Stage 1 fixed per-sample ceiling (`ceiling_cdb <= -600`),
//! hard `[-max_sample, +max_sample]` truncation-toward-zero clamp, and post-block
//! [`LimiterError::CeilingViolation`] verification carry the speaker safety claim.
//! An unconditional 2nd-order Butterworth DC-blocking high-pass filter runs before any
//! optional shaping, though asymmetric clipping at the clamp can still introduce a
//! small DC offset within `[-max_sample, +max_sample]`.
//!
//! When `LimiterConfig::dsp` is `Some`, the optional acoustic shaping chain in
//! [`crate::dsp`] runs between the DC blocker and the single Stage 1 ceiling scaling,
//! hard clamp, and post-block check. When `dsp` is `None`, `process_block` produces
//! the exact Stage 1 output bit-for-bit.

use std::error::Error;
use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::fmt;

use crate::dsp::{DspChain, DspConfig};
use crate::protection::{
    ProtectionConfig, ProtectionCore, STAGE1_MAX_UNPROTECTED_CEILING_CDB,
};
use crate::thermal_sense::{SenseElectricalFault, Stage2bRmsDecision, ThermalSenseConfig};

pub const MIN_SAMPLE_RATE_HZ: u32 = 8_000;
pub const MAX_SAMPLE_RATE_HZ: u32 = 192_000;
pub const MIN_CHANNELS: usize = 1;
pub const MAX_CHANNELS: usize = 8;
pub const MIN_PERIOD_FRAMES: usize = 16;
pub const MAX_PERIOD_FRAMES: usize = 4096;
pub const MIN_CEILING_CDB: i32 = -9600;
pub const MAX_CEILING_CDB: i32 = -600;
pub const MIN_DC_BLOCKER_HZ: u32 = 5;
pub const MAX_DC_BLOCKER_HZ: u32 = 500;
pub const MIN_IDLE_RELEASE_MS: u32 = 50;
pub const MAX_IDLE_RELEASE_MS: u32 = 10_000;
pub const SILENCE_THRESHOLD_LSB: u32 = 1;

pub(crate) const SUBNORMAL_FLOOR: f64 = 1.0e-30;

const FULL_SCALE_IN_F64: f64 = 2_147_483_648.0;
const MAX_BIQUAD_COEFF_ABS: f64 = 1.0e6;
const POLE_RADIUS_SAFETY_MARGIN: f64 = 1.0e-9;

/// Errors returned by limiter configuration validation or block processing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimiterError {
    /// Configuration failed bounds or filter stability validation.
    InvalidConfig(String),
    /// Input or output buffer length did not match `period_frames * channels`.
    InvalidBufferLength {
        expected: usize,
        got_in: usize,
        got_out: usize,
    },
    /// Intermediate floating-point sample or filter state became non-finite.
    NonFiniteSample {
        frame_index: usize,
    },
    /// Post-block ceiling check detected a sample above the configured ceiling.
    CeilingViolation {
        sample_index: usize,
        abs_sample: u32,
        max_allowed: u32,
    },
    /// Post-block independent verifier detected per-channel thermal RMS above ceiling.
    ThermalViolation {
        channel: usize,
        measured_rms_cdb: i32,
        max_rms_cdb: i32,
    },
    /// Post-block independent verifier detected sustained sub-highpass or DC energy above ceiling.
    SubHpViolation {
        channel: usize,
        measured_cdb: i32,
        max_cdb: i32,
        is_dc: bool,
    },
}

impl fmt::Display for LimiterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LimiterError::InvalidConfig(msg) => write!(f, "invalid limiter config: {msg}"),
            LimiterError::InvalidBufferLength {
                expected,
                got_in,
                got_out,
            } => write!(
                f,
                "invalid block buffer lengths: expected {expected} samples, got in={got_in} out={got_out}"
            ),
            LimiterError::NonFiniteSample { frame_index } => {
                write!(f, "non-finite intermediate sample at frame {frame_index}")
            }
            LimiterError::CeilingViolation {
                sample_index,
                abs_sample,
                max_allowed,
            } => write!(
                f,
                "ceiling violation at sample {sample_index}: |s|={abs_sample} > max={max_allowed}"
            ),
            LimiterError::ThermalViolation {
                channel,
                measured_rms_cdb,
                max_rms_cdb,
            } => write!(
                f,
                "thermal RMS violation on channel {channel}: {measured_rms_cdb} cdB > max {max_rms_cdb} cdB"
            ),
            LimiterError::SubHpViolation {
                channel,
                measured_cdb,
                max_cdb,
                is_dc,
            } => write!(
                f,
                "{} violation on channel {channel}: {measured_cdb} cdB > max {max_cdb} cdB",
                if *is_dc { "DC" } else { "sub-highpass" }
            ),
        }
    }
}

impl Error for LimiterError {}

/// Convert exact integer hundredths of a decibel (`cdB`, 0.01 dB) to linear amplitude gain.
#[must_use]
pub fn cdb_to_linear(cdb: i32) -> f64 {
    if cdb == 0 {
        1.0
    } else {
        10.0_f64.powf(f64::from(cdb) / 2000.0)
    }
}

/// Maximum allowed `sample.unsigned_abs()` in `i32` PCM for a ceiling in `cdB` (`<= 0`).
#[must_use]
pub fn max_sample_for_cdb(cdb: i32) -> u32 {
    if cdb >= 0 {
        return i32::MAX as u32;
    }
    let lin = cdb_to_linear(cdb).clamp(0.0, 1.0);
    (lin * f64::from(i32::MAX))
        .floor()
        .clamp(0.0, f64::from(i32::MAX)) as u32
}

/// Normalized second-order IIR biquad section:
/// `H(z) = (b0 + b1*z^-1 + b2*z^-2) / (1 + a1*z^-1 + a2*z^-2)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiquadCoeffs {
    pub b0: f64,
    pub b1: f64,
    pub b2: f64,
    pub a1: f64,
    pub a2: f64,
}

impl BiquadCoeffs {
    /// Unity pass-through coefficients used for unused fixed-array slots.
    #[must_use]
    pub const fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }

    /// Design a 2nd-order Butterworth high-pass filter (`Q = 1 / sqrt(2)`).
    pub fn butterworth_highpass(
        sample_rate_hz: u32,
        cutoff_hz: u32,
    ) -> Result<Self, LimiterError> {
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "sample_rate_hz {sample_rate_hz} outside {MIN_SAMPLE_RATE_HZ}..={MAX_SAMPLE_RATE_HZ}"
            )));
        }
        if cutoff_hz == 0 || u64::from(cutoff_hz) * 2 >= u64::from(sample_rate_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "highpass cutoff_hz {cutoff_hz} invalid for sample_rate_hz {sample_rate_hz}"
            )));
        }
        let w0 = 2.0 * PI * f64::from(cutoff_hz) / f64::from(sample_rate_hz);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * FRAC_1_SQRT_2;
        let a0 = 1.0 + alpha;
        if !a0.is_finite() || a0 <= 0.0 {
            return Err(LimiterError::InvalidConfig(
                "non-finite highpass normalization".into(),
            ));
        }
        let b0 = ((1.0 + cos_w0) * 0.5) / a0;
        let b1 = -(1.0 + cos_w0) / a0;
        let b2 = b0;
        let a1 = (-2.0 * cos_w0) / a0;
        let a2 = (1.0 - alpha) / a0;
        let coeffs = Self { b0, b1, b2, a1, a2 };
        coeffs.validate()?;
        Ok(coeffs)
    }

    /// Maximum pole magnitude of `z^2 + a1*z + a2 = 0`.
    #[must_use]
    pub fn pole_radius(&self) -> f64 {
        let disc = self.a1 * self.a1 - 4.0 * self.a2;
        if disc <= 0.0 {
            self.a2.max(0.0).sqrt()
        } else {
            (self.a1.abs() + disc.sqrt()) * 0.5
        }
    }

    /// Validate that all coefficients are finite, bounded, and strictly stable (`|pole| < 1.0`).
    pub fn validate(&self) -> Result<(), LimiterError> {
        let all = [self.b0, self.b1, self.b2, self.a1, self.a2];
        if all.iter().any(|c| !c.is_finite()) {
            return Err(LimiterError::InvalidConfig(
                "biquad contains non-finite coefficient".into(),
            ));
        }
        if self.b0.abs() > MAX_BIQUAD_COEFF_ABS
            || self.b1.abs() > MAX_BIQUAD_COEFF_ABS
            || self.b2.abs() > MAX_BIQUAD_COEFF_ABS
        {
            return Err(LimiterError::InvalidConfig(
                "biquad numerator coefficient exceeds safe bound".into(),
            ));
        }
        if !(self.a2 < 1.0 && (1.0 + self.a1 + self.a2) > 0.0 && (1.0 - self.a1 + self.a2) > 0.0) {
            return Err(LimiterError::InvalidConfig(format!(
                "unstable biquad denominator a1={} a2={}",
                self.a1, self.a2
            )));
        }
        let r = self.pole_radius();
        if !r.is_finite() || r >= 1.0 - POLE_RADIUS_SAFETY_MARGIN {
            return Err(LimiterError::InvalidConfig(format!(
                "biquad pole radius {r} not strictly inside unit circle"
            )));
        }
        Ok(())
    }
}

/// Complete validated configuration for [`SpeakerLimiter`].
#[derive(Debug, Clone, PartialEq)]
pub struct LimiterConfig {
    pub sample_rate_hz: u32,
    pub channels: usize,
    pub period_frames: usize,
    pub ceiling_cdb: i32,
    pub dc_blocker_hz: u32,
    pub idle_release_ms: u32,
    pub dsp: Option<DspConfig>,
    pub protection: Option<ProtectionConfig>,
    pub thermal_sense: Option<ThermalSenseConfig>,
}

impl LimiterConfig {
    /// Number of interleaved `i32` samples in one block (`period_frames * channels`).
    #[must_use]
    pub const fn block_samples(&self) -> usize {
        self.period_frames.saturating_mul(self.channels)
    }

    /// Strictly validate every Stage 1 bound, DC-blocker stability, and any
    /// optional Phase 2 acoustic DSP configuration.
    pub fn validate(&self) -> Result<(), LimiterError> {
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&self.sample_rate_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "sample_rate_hz {} outside {MIN_SAMPLE_RATE_HZ}..={MAX_SAMPLE_RATE_HZ}",
                self.sample_rate_hz
            )));
        }
        if !(MIN_CHANNELS..=MAX_CHANNELS).contains(&self.channels) {
            return Err(LimiterError::InvalidConfig(format!(
                "channels {} outside {MIN_CHANNELS}..={MAX_CHANNELS}",
                self.channels
            )));
        }
        if !(MIN_PERIOD_FRAMES..=MAX_PERIOD_FRAMES).contains(&self.period_frames) {
            return Err(LimiterError::InvalidConfig(format!(
                "period_frames {} outside {MIN_PERIOD_FRAMES}..={MAX_PERIOD_FRAMES}",
                self.period_frames
            )));
        }
        if self.period_frames.checked_mul(self.channels).is_none() {
            return Err(LimiterError::InvalidConfig(
                "block sample count overflow".into(),
            ));
        }
        if !(MIN_CEILING_CDB..=MAX_CEILING_CDB).contains(&self.ceiling_cdb) {
            return Err(LimiterError::InvalidConfig(format!(
                "ceiling_cdb {} outside {MIN_CEILING_CDB}..={MAX_CEILING_CDB}",
                self.ceiling_cdb
            )));
        }
        if !(MIN_DC_BLOCKER_HZ..=MAX_DC_BLOCKER_HZ).contains(&self.dc_blocker_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "dc_blocker_hz {} outside {MIN_DC_BLOCKER_HZ}..={MAX_DC_BLOCKER_HZ}",
                self.dc_blocker_hz
            )));
        }
        let _ = BiquadCoeffs::butterworth_highpass(self.sample_rate_hz, self.dc_blocker_hz)?;
        if !(MIN_IDLE_RELEASE_MS..=MAX_IDLE_RELEASE_MS).contains(&self.idle_release_ms) {
            return Err(LimiterError::InvalidConfig(format!(
                "idle_release_ms {} outside {MIN_IDLE_RELEASE_MS}..={MAX_IDLE_RELEASE_MS}",
                self.idle_release_ms
            )));
        }
        if let Some(dsp) = &self.dsp {
            dsp.validate(self.sample_rate_hz, self.ceiling_cdb)?;
        }
        if self.ceiling_cdb > STAGE1_MAX_UNPROTECTED_CEILING_CDB && self.protection.is_none() {
            return Err(LimiterError::InvalidConfig(format!(
                "ceiling_cdb {} exceeds Stage 1 limit ({STAGE1_MAX_UNPROTECTED_CEILING_CDB}) and requires Stage 2a protection",
                self.ceiling_cdb
            )));
        }
        if self.thermal_sense.is_some() && self.protection.is_none() {
            return Err(LimiterError::InvalidConfig(
                "Stage 2b thermal_sense requires Stage 2a protection to be enabled as the floor"
                    .into(),
            ));
        }
        if let Some(prot) = &self.protection {
            prot.validate(self.sample_rate_hz, self.ceiling_cdb)?;
            if prot.lookahead_frames >= self.period_frames {
                return Err(LimiterError::InvalidConfig(format!(
                    "protection lookahead_frames {} must be strictly less than period_frames {}",
                    prot.lookahead_frames, self.period_frames
                )));
            }
            if let Some(ts) = &self.thermal_sense {
                ts.validate(prot, self.sample_rate_hz, self.channels, self.ceiling_cdb)?;
            }
            if let Some(dsp) = &self.dsp {
                if let Some(dsp_hp) = dsp.excursion_hp_hz {
                    if dsp_hp < prot.excursion_hp_hz {
                        return Err(LimiterError::InvalidConfig(format!(
                            "dsp excursion_hp_hz {dsp_hp} is weaker than protection excursion_hp_hz {}",
                            prot.excursion_hp_hz
                        )));
                    }
                }
                for (idx, band) in dsp.eq.iter().enumerate() {
                    if band.freq_hz < f64::from(prot.excursion_hp_hz) && band.gain_db > 0.0 {
                        return Err(LimiterError::InvalidConfig(format!(
                            "dsp eq[{idx}] boosts below protection excursion_hp_hz ({} Hz < {} Hz, gain_db={})",
                            band.freq_hz, prot.excursion_hp_hz, band.gain_db
                        )));
                    }
                }
            }
        }
        Ok(())
    }
}

/// Borrow-checked verified output token returned solely by
/// [`SpeakerLimiter::process_block`] / [`SpeakerLimiter::process_block_at`],
/// borrowing the verified output samples directly.
///
/// Private fields and absence of `Clone`/`Copy` ensure callers within safe Rust
/// cannot construct, mutate, or duplicate a verified output token outside the limiter.
#[derive(Debug, PartialEq, Eq)]
pub struct ProcessedBlock<'a> {
    samples: &'a [i32],
    is_silent: bool,
    should_release_for_silence: bool,
    peak_abs: u32,
    oldest_frame_t_capture_ns: Option<u64>,
}

impl<'a> ProcessedBlock<'a> {
    /// Verified interleaved `i32` output samples guaranteed to satisfy `|s| <= max_allowed`.
    #[must_use]
    pub const fn samples(&self) -> &'a [i32] {
        self.samples
    }

    /// `true` if this block is digitally silent (`<= 1` LSB): evaluated on the input in
    /// Stage 1 and on the verified output in Stage 2a (so a flushing lookahead tail is
    /// never reported as silent).
    #[must_use]
    pub const fn is_silent(&self) -> bool {
        self.is_silent
    }

    /// `true` once consecutive digital silence has reached or exceeded `idle_release_ms`.
    #[must_use]
    pub const fn should_release_for_silence(&self) -> bool {
        self.should_release_for_silence
    }

    /// Maximum `sample.unsigned_abs()` across all output samples of this block.
    #[must_use]
    pub const fn peak_abs(&self) -> u32 {
        self.peak_abs
    }

    /// `CLOCK_BOOTTIME` capture timestamp of the oldest audio frame carried in this
    /// output block (accounting for lookahead delay when Stage 2a protection is active).
    #[must_use]
    pub const fn oldest_frame_t_capture_ns(&self) -> Option<u64> {
        self.oldest_frame_t_capture_ns
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct BiquadState {
    coeffs: BiquadCoeffs,
    pub(crate) z1: f64,
    pub(crate) z2: f64,
}

impl BiquadState {
    pub(crate) const fn new(coeffs: BiquadCoeffs) -> Self {
        Self {
            coeffs,
            z1: 0.0,
            z2: 0.0,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }

    #[inline]
    pub(crate) fn process_checked(&mut self, x: f64) -> Option<f64> {
        if !x.is_finite() || !self.z1.is_finite() || !self.z2.is_finite() {
            self.reset();
            return None;
        }
        let y = self.coeffs.b0 * x + self.z1;
        let next_z1 = self.coeffs.b1 * x - self.coeffs.a1 * y + self.z2;
        let next_z2 = self.coeffs.b2 * x - self.coeffs.a2 * y;
        if !y.is_finite() || !next_z1.is_finite() || !next_z2.is_finite() {
            self.reset();
            return None;
        }
        self.z1 = if next_z1.abs() < SUBNORMAL_FLOOR {
            0.0
        } else {
            next_z1
        };
        self.z2 = if next_z2.abs() < SUBNORMAL_FLOOR {
            0.0
        } else {
            next_z2
        };
        Some(if y.abs() < SUBNORMAL_FLOOR { 0.0 } else { y })
    }
}

fn reset_audio_states_refs(
    dc_blockers: &mut [BiquadState; MAX_CHANNELS],
    dsp: Option<&mut DspChain>,
    protection: Option<&mut ProtectionCore>,
) {
    for dc in dc_blockers.iter_mut() {
        dc.reset();
    }
    if let Some(dsp) = dsp {
        dsp.reset();
    }
    if let Some(prot) = protection {
        // Resets acoustic filters and zeroes lookahead delay buffers (zero-replay),
        // while NEVER resetting persistent thermal energy in governor or verifier.
        prot.reset_audio_path();
    }
}

/// Deterministic, zero-device Stage 1 speaker protection limiter.
///
/// Always applies the 2nd-order Butterworth DC blocker, optionally runs [`crate::dsp::DspChain`],
/// then scales every sample by the fixed `ceiling_cdb` gain, hard-clamps to
/// `[-max_allowed_sample, +max_allowed_sample]`, and verifies every output sample before
/// issuing a [`ProcessedBlock`].
#[derive(Debug, Clone)]
pub struct SpeakerLimiter {
    config: LimiterConfig,
    gain_lin: f64,
    max_allowed_sample_i32: i32,
    max_allowed_sample_u32: u32,
    idle_release_frames: u64,
    dc_blockers: [BiquadState; MAX_CHANNELS],
    dsp: Option<DspChain>,
    protection: Option<ProtectionCore>,
    consecutive_silent_frames: u64,
}

impl SpeakerLimiter {
    /// Construct a validated speaker ceiling limiter (plus optional Phase 2 DSP chain
    /// and Stage 2a signal-path speaker protection core).
    pub fn new(config: LimiterConfig) -> Result<Self, LimiterError> {
        config.validate()?;
        let dc_coeffs =
            BiquadCoeffs::butterworth_highpass(config.sample_rate_hz, config.dc_blocker_hz)?;
        let gain_lin = cdb_to_linear(config.ceiling_cdb).clamp(0.0, 1.0);
        let max_allowed_sample_u32 = max_sample_for_cdb(config.ceiling_cdb);
        let max_allowed_sample_i32 = max_allowed_sample_u32.min(i32::MAX as u32) as i32;
        let idle_release_frames = u64::from(config.idle_release_ms)
            .saturating_mul(u64::from(config.sample_rate_hz))
            .div_ceil(1000);
        let dsp = match config.dsp.as_ref() {
            Some(dsp_cfg) => Some(DspChain::new(
                dsp_cfg,
                config.sample_rate_hz,
                config.ceiling_cdb,
                gain_lin,
            )?),
            None => None,
        };
        let dsp_has_excursion_hp = config
            .dsp
            .as_ref()
            .and_then(|d| d.excursion_hp_hz)
            .is_some();
        let protection = match config.protection.as_ref() {
            Some(prot_cfg) => Some(ProtectionCore::new(
                prot_cfg,
                config.thermal_sense.as_ref(),
                config.sample_rate_hz,
                config.channels,
                config.period_frames,
                config.ceiling_cdb,
                dsp_has_excursion_hp,
            )?),
            None => None,
        };

        Ok(Self {
            config,
            gain_lin,
            max_allowed_sample_i32,
            max_allowed_sample_u32,
            idle_release_frames,
            dc_blockers: [BiquadState::new(dc_coeffs); MAX_CHANNELS],
            dsp,
            protection,
            consecutive_silent_frames: 0,
        })
    }

    fn reset_dsp_states(&mut self) {
        reset_audio_states_refs(
            &mut self.dc_blockers,
            self.dsp.as_mut(),
            self.protection.as_mut(),
        );
    }

    /// Clear all acoustic filter states, lookahead audio delay lines (zero-replay),
    /// Phase 2 envelope followers, and the digital silence counter (e.g. on lease
    /// release, error teardown, silence release, or capture re-prepare).
    ///
    /// Persistent Stage 2a thermal energy is **intentionally preserved** so heat is
    /// never forgotten across silence releases, lease releases, or re-prepares.
    pub fn reset(&mut self) {
        self.reset_dsp_states();
        self.consecutive_silent_frames = 0;
    }

    /// Advance Stage 2a/2b persistent thermal clocks purely by real elapsed monotonic
    /// `CLOCK_BOOTTIME` (e.g. during ungranted silence or system sleep). Backward or
    /// anomalous timestamp jumps fail closed as 0 decay.
    pub fn advance_thermal_clock(&mut self, now_boottime_ns: u64) {
        if let Some(prot) = self.protection.as_mut() {
            prot.advance_thermal_clock(now_boottime_ns);
        }
    }

    #[must_use]
    pub fn has_thermal_sense(&self) -> bool {
        self.protection
            .as_ref()
            .is_some_and(ProtectionCore::has_thermal_sense)
    }

    #[must_use]
    pub fn sense_channels(&self) -> Option<usize> {
        self.protection
            .as_ref()
            .and_then(ProtectionCore::sense_channels)
    }

    #[must_use]
    pub fn max_sense_stall_periods(&self) -> Option<u32> {
        self.protection
            .as_ref()
            .and_then(ProtectionCore::max_sense_stall_periods)
    }

    #[must_use]
    pub fn is_stage2b_latched_to_2a(&self) -> bool {
        self.protection
            .as_ref()
            .is_some_and(ProtectionCore::is_stage2b_latched_to_2a)
    }

    pub fn note_sense_capture_started(&mut self) {
        if let Some(prot) = self.protection.as_mut() {
            prot.note_sense_capture_started();
        }
    }

    pub fn note_sense_capture_stopped(&mut self) {
        if let Some(prot) = self.protection.as_mut() {
            prot.note_sense_capture_stopped();
        }
    }

    /// Configure the Stage 2b verifier's playback-delay ring capacity (e.g. `hw_buffer_periods + 2`).
    pub fn set_playback_delay_periods(&mut self, periods: usize) {
        if let Some(prot) = self.protection.as_mut() {
            prot.set_playback_delay_periods(periods);
        }
    }

    /// Record one period of digital zeros (e.g. hardware grant prefill) into the independent
    /// Stage 2b verifier's bounded playback-delay ring.
    pub fn record_playback_zero_block(&mut self) {
        if let Some(prot) = self.protection.as_mut() {
            prot.record_playback_zero_block();
        }
    }

    /// Record final quantized `i32` playback samples written to hardware PCM into the
    /// independent Stage 2b verifier's bounded playback-delay ring.
    pub fn record_playback_block(&mut self, quantized_playback: &[i32]) {
        if let Some(prot) = self.protection.as_mut() {
            prot.record_playback_block(quantized_playback);
        }
    }

    /// Record a Class A transient sense fault; snaps immediately to Stage 2a floor and
    /// returns `true` if 3 transient faults occurred within 10 minutes (permanent Stage 2a latch).
    pub fn record_transient_sense_fault(&mut self, now_boottime_ns: u64) -> bool {
        if let Some(prot) = self.protection.as_mut() {
            prot.record_transient_sense_fault(now_boottime_ns)
        } else {
            false
        }
    }

    /// Ingest one raw `S16_LE` sense period into the independent Stage 2b verifier and
    /// governor. Zero heap allocations on every call.
    pub(crate) fn process_sense_period(
        &mut self,
        sense_samples: &[i16],
        now_boottime_ns: u64,
    ) -> Result<Stage2bRmsDecision, SenseElectricalFault> {
        if let Some(prot) = self.protection.as_mut() {
            prot.process_sense_period(sense_samples, now_boottime_ns)
        } else {
            Ok(Stage2bRmsDecision {
                stage2b_active: false,
                governor_rms_cap_cdb: self.config.ceiling_cdb,
                verifier_rms_cap_cdb: self.config.ceiling_cdb,
                instantaneous_pullback: false,
            })
        }
    }

    /// Public zero-allocation Stage 2b sense ingestion helper for benchmarks and integration tests.
    pub fn ingest_sense_period(
        &mut self,
        sense_samples: &[i16],
        now_boottime_ns: u64,
    ) -> Result<(), SenseElectricalFault> {
        self.process_sense_period(sense_samples, now_boottime_ns)
            .map(|_| ())
    }

    /// Process one interleaved `i32` block at `now_boottime_ns` (`CLOCK_BOOTTIME`)
    /// through the unconditional DC blocker, optional acoustic DSP chain, optional
    /// Stage 2a protection core (lookahead brickwall peak limiter + post-limiter
    /// excursion cleanup HP + persistent hot-start thermal RMS governor), and Stage 1
    /// hard clamp + independent post-block safety verification.
    ///
    /// Performs zero heap allocations on every successful call, fails closed on any
    /// non-finite value or verifier violation (zeroing `output`), and tracks the
    /// oldest buffered frame's `t_capture` timestamp for `R1`/`R2` freshness checks.
    pub fn process_block_at<'a>(
        &mut self,
        input: &[i32],
        output: &'a mut [i32],
        now_boottime_ns: u64,
    ) -> Result<ProcessedBlock<'a>, LimiterError> {
        let Self {
            config,
            gain_lin,
            max_allowed_sample_i32,
            max_allowed_sample_u32,
            idle_release_frames,
            dc_blockers,
            dsp,
            protection,
            consecutive_silent_frames,
        } = self;

        let expected = config.block_samples();
        if input.len() != expected || output.len() != expected {
            output.fill(0);
            return Err(LimiterError::InvalidBufferLength {
                expected,
                got_in: input.len(),
                got_out: output.len(),
            });
        }

        let in_is_silent = input
            .iter()
            .all(|&s| s.unsigned_abs() <= SILENCE_THRESHOLD_LSB);

        let ch_count = config.channels;
        let mut frame_buf = [0.0_f64; MAX_CHANNELS];

        if let Some(prot) = protection.as_mut() {
            // M5: detect strictly backward clock jumps against the previous block's timestamp
            // even if lookahead rings were emptied by reset().
            let prev_boottime_ns = prot.last_boottime_ns();
            let backward_clock = matches!(prev_boottime_ns, Some(prev) if now_boottime_ns < prev);

            // M3: only take the idle-silence governor branch when input is silent AND no
            // audible lookahead tail remains, maintaining governor/verifier silence parity.
            let gov_is_silent = in_is_silent && prot.is_tail_silent();
            let beta_cool = prot.begin_block(now_boottime_ns, gov_is_silent);
            let mut min_emitted_ts: Option<u64> = None;
            let mut backward_ts = false;

            for (frame_idx, (in_frame, out_frame)) in input
                .chunks_exact(ch_count)
                .zip(output.chunks_exact_mut(ch_count))
                .enumerate()
            {
                for ch in 0..ch_count {
                    let x = f64::from(in_frame[ch]) / FULL_SCALE_IN_F64;
                    let Some(v) = dc_blockers[ch].process_checked(x) else {
                        output.fill(0);
                        reset_audio_states_refs(dc_blockers, dsp.as_mut(), Some(prot));
                        *consecutive_silent_frames = 0;
                        return Err(LimiterError::NonFiniteSample {
                            frame_index: frame_idx,
                        });
                    };
                    frame_buf[ch] = v;
                }

                if !prot.process_pre_excursion_hp(&mut frame_buf[..ch_count]) {
                    output.fill(0);
                    reset_audio_states_refs(dc_blockers, dsp.as_mut(), Some(prot));
                    *consecutive_silent_frames = 0;
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                }

                if let Some(dsp_chain) = dsp.as_mut() {
                    if !dsp_chain.process_frame(&mut frame_buf[..ch_count]) {
                        output.fill(0);
                        reset_audio_states_refs(dc_blockers, Some(dsp_chain), Some(prot));
                        *consecutive_silent_frames = 0;
                        return Err(LimiterError::NonFiniteSample {
                            frame_index: frame_idx,
                        });
                    }
                }

                for sample in &mut frame_buf[..ch_count] {
                    *sample *= *gain_lin;
                    if !sample.is_finite() {
                        output.fill(0);
                        reset_audio_states_refs(dc_blockers, dsp.as_mut(), Some(prot));
                        *consecutive_silent_frames = 0;
                        return Err(LimiterError::NonFiniteSample {
                            frame_index: frame_idx,
                        });
                    }
                }

                let Some(exiting_ts) = prot.process_post_scale_frame(
                    &mut frame_buf[..ch_count],
                    now_boottime_ns,
                    beta_cool,
                ) else {
                    output.fill(0);
                    reset_audio_states_refs(dc_blockers, dsp.as_mut(), Some(prot));
                    *consecutive_silent_frames = 0;
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                };

                if let Some(ts) = exiting_ts {
                    if ts > now_boottime_ns {
                        backward_ts = true;
                    } else {
                        min_emitted_ts = Some(min_emitted_ts.map_or(ts, |m| m.min(ts)));
                    }
                }

                for (ch, out_s) in out_frame.iter_mut().enumerate() {
                    let y = frame_buf[ch];
                    if !y.is_finite() {
                        output.fill(0);
                        reset_audio_states_refs(dc_blockers, dsp.as_mut(), Some(prot));
                        *consecutive_silent_frames = 0;
                        return Err(LimiterError::NonFiniteSample {
                            frame_index: frame_idx,
                        });
                    }
                    *out_s = f64_to_clamped_i32(y, *max_allowed_sample_i32);
                }
            }

            // Independent integer-sample safety verification BEFORE issuing ProcessedBlock!
            let peak_abs = prot.verify_output_block(output, now_boottime_ns)?;

            // M3: evaluate silence on the verified output so ProcessedBlock::is_silent()
            // never claims true while flushing a loud lookahead tail, and count silence
            // release from verified output silence.
            let out_is_silent = peak_abs <= SILENCE_THRESHOLD_LSB;
            prot.note_output_silence(out_is_silent);
            if out_is_silent {
                *consecutive_silent_frames = consecutive_silent_frames
                    .saturating_add(config.period_frames as u64);
            } else {
                *consecutive_silent_frames = 0;
            }
            let should_release_for_silence = *consecutive_silent_frames >= *idle_release_frames;
            if should_release_for_silence {
                reset_audio_states_refs(dc_blockers, dsp.as_mut(), Some(prot));
            }

            let oldest_frame_t_capture_ns = if backward_clock || backward_ts {
                Some(u64::MAX)
            } else {
                min_emitted_ts.or(Some(now_boottime_ns))
            };
            return Ok(ProcessedBlock {
                samples: &output[..],
                is_silent: out_is_silent,
                should_release_for_silence,
                peak_abs,
                oldest_frame_t_capture_ns,
            });
        }

        // Exact Stage 1 (+ optional Phase 2 DSP) path bit-for-bit when protection is None.
        if in_is_silent {
            *consecutive_silent_frames = consecutive_silent_frames
                .saturating_add(config.period_frames as u64);
        } else {
            *consecutive_silent_frames = 0;
        }
        let should_release_for_silence = *consecutive_silent_frames >= *idle_release_frames;

        let mut peak_abs: u32 = 0;

        for (frame_idx, (in_frame, out_frame)) in input
            .chunks_exact(ch_count)
            .zip(output.chunks_exact_mut(ch_count))
            .enumerate()
        {
            for ch in 0..ch_count {
                let x = f64::from(in_frame[ch]) / FULL_SCALE_IN_F64;
                let Some(v) = dc_blockers[ch].process_checked(x) else {
                    output.fill(0);
                    reset_audio_states_refs(dc_blockers, dsp.as_mut(), None);
                    *consecutive_silent_frames = 0;
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                };
                frame_buf[ch] = v;
            }

            if let Some(dsp_chain) = dsp.as_mut() {
                if !dsp_chain.process_frame(&mut frame_buf[..ch_count]) {
                    output.fill(0);
                    reset_audio_states_refs(dc_blockers, Some(dsp_chain), None);
                    *consecutive_silent_frames = 0;
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                }
            }

            for (ch, out_s) in out_frame.iter_mut().enumerate() {
                let scaled = frame_buf[ch] * *gain_lin;
                if !scaled.is_finite() {
                    output.fill(0);
                    reset_audio_states_refs(dc_blockers, dsp.as_mut(), None);
                    *consecutive_silent_frames = 0;
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                }
                let q = f64_to_clamped_i32(scaled, *max_allowed_sample_i32);
                *out_s = q;
                let abs_q = q.unsigned_abs();
                if abs_q > peak_abs {
                    peak_abs = abs_q;
                }
            }
        }

        if should_release_for_silence {
            reset_audio_states_refs(dc_blockers, dsp.as_mut(), None);
        }

        // Explicit post-block ceiling verification before issuing a ProcessedBlock token.
        for (idx, &sample) in output.iter().enumerate() {
            let abs_sample = sample.unsigned_abs();
            if abs_sample > *max_allowed_sample_u32 {
                output.fill(0);
                return Err(LimiterError::CeilingViolation {
                    sample_index: idx,
                    abs_sample,
                    max_allowed: *max_allowed_sample_u32,
                });
            }
        }

        Ok(ProcessedBlock {
            samples: &output[..],
            is_silent: in_is_silent,
            should_release_for_silence,
            peak_abs,
            oldest_frame_t_capture_ns: Some(now_boottime_ns),
        })
    }

    /// Process one interleaved `i32` block without supplying a new `CLOCK_BOOTTIME`
    /// timestamp. For Stage 1 / Phase 2 (`protection: None`) this is identical to
    /// [`Self::process_block_at`]. When Stage 2a protection is active, it reuses the
    /// last known boottime high-water mark (fail-closed: 0 elapsed thermal decay
    /// unless [`Self::advance_thermal_clock`] was called first).
    pub fn process_block<'a>(
        &mut self,
        input: &[i32],
        output: &'a mut [i32],
    ) -> Result<ProcessedBlock<'a>, LimiterError> {
        let now_ns = self
            .protection
            .as_ref()
            .and_then(ProtectionCore::last_boottime_ns)
            .unwrap_or(0);
        self.process_block_at(input, output, now_ns)
    }

    /// Hard per-sample ceiling as maximum `sample.unsigned_abs()`.
    #[must_use]
    pub const fn max_allowed_sample_u32(&self) -> u32 {
        self.max_allowed_sample_u32
    }

    #[cfg(test)]
    pub(crate) fn dc_blockers_mut_for_test(&mut self) -> &mut [BiquadState; MAX_CHANNELS] {
        &mut self.dc_blockers
    }

    #[cfg(test)]
    pub(crate) fn dsp_mut_for_test(&mut self) -> Option<&mut DspChain> {
        self.dsp.as_mut()
    }

    #[cfg(test)]
    pub(crate) fn protection_ref_for_test(&self) -> Option<&ProtectionCore> {
        self.protection.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn protection_mut_for_test(&mut self) -> Option<&mut ProtectionCore> {
        self.protection.as_mut()
    }
}

#[inline]
fn f64_to_clamped_i32(y: f64, max_sample_i32: i32) -> i32 {
    if !y.is_finite() {
        return 0;
    }
    let max_f = f64::from(max_sample_i32);
    // Truncate toward zero so rounding never exceeds `max_sample_i32`.
    (y * f64::from(i32::MAX)).trunc().clamp(-max_f, max_f) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage1_bit_for_bit_identity_when_dsp_is_none() {
        let cfg = LimiterConfig {
            sample_rate_hz: 48_000,
            channels: 2,
            period_frames: 256,
            ceiling_cdb: -3000,
            dc_blocker_hz: 20,
            idle_release_ms: 500,
            dsp: None,
            protection: None,
            thermal_sense: None,
        };
        let mut limiter = SpeakerLimiter::new(cfg.clone()).expect("limiter");

        // Independent Stage 1 reference formula (2nd-order Butterworth DC blocker +
        // fixed ceiling gain + truncation-toward-zero clamp, with no subnormal flush).
        let w0 = 2.0 * PI * f64::from(cfg.dc_blocker_hz) / f64::from(cfg.sample_rate_hz);
        let cos_w0 = w0.cos();
        let alpha = w0.sin() * FRAC_1_SQRT_2;
        let a0 = 1.0 + alpha;
        let b0 = ((1.0 + cos_w0) * 0.5) / a0;
        let b1 = -(1.0 + cos_w0) / a0;
        let b2 = b0;
        let a1 = (-2.0 * cos_w0) / a0;
        let a2 = (1.0 - alpha) / a0;
        let gain_lin = cdb_to_linear(cfg.ceiling_cdb).clamp(0.0, 1.0);
        let max_i32 = max_sample_for_cdb(cfg.ceiling_cdb).min(i32::MAX as u32) as i32;
        let max_f = f64::from(max_i32);
        let mut ref_z1 = [0.0_f64; 2];
        let mut ref_z2 = [0.0_f64; 2];

        let n = cfg.block_samples();
        let mut in_buf = vec![0i32; n];
        let mut out_actual = vec![0i32; n];
        let mut out_ref = vec![0i32; n];

        let mut run_and_compare = |input: &[i32], reset_ref_after: bool| {
            let blk = limiter
                .process_block(input, &mut out_actual)
                .expect("process_block");
            for (in_f, out_f) in input
                .chunks_exact(cfg.channels)
                .zip(out_ref.chunks_exact_mut(cfg.channels))
            {
                for ch in 0..2 {
                    let x = f64::from(in_f[ch]) / FULL_SCALE_IN_F64;
                    let y = b0 * x + ref_z1[ch];
                    ref_z1[ch] = b1 * x - a1 * y + ref_z2[ch];
                    ref_z2[ch] = b2 * x - a2 * y;
                    out_f[ch] = ((y * gain_lin) * f64::from(i32::MAX))
                        .trunc()
                        .clamp(-max_f, max_f) as i32;
                }
            }
            assert_eq!(blk.samples(), out_ref.as_slice(), "Stage 1 sample-for-sample mismatch");
            if reset_ref_after {
                ref_z1 = [0.0; 2];
                ref_z2 = [0.0; 2];
            }
        };

        let mut frame = 0_u64;
        for &freq in &[30.0, 120.0, 1_000.0, 12_000.0] {
            let omega = 2.0 * PI * freq / f64::from(cfg.sample_rate_hz);
            for _ in 0..8 {
                for (f, dst) in in_buf.chunks_exact_mut(cfg.channels).enumerate() {
                    let s = ((omega * (frame + f as u64) as f64).sin() * f64::from(i32::MAX))
                        .round() as i32;
                    dst.fill(s);
                }
                frame += cfg.period_frames as u64;
                run_and_compare(&in_buf, false);
            }
        }

        in_buf.fill(i32::MAX);
        run_and_compare(&in_buf, false);
        in_buf.fill(i32::MIN);
        run_and_compare(&in_buf, false);
        in_buf.fill(0);
        in_buf[0] = i32::MAX;
        in_buf[1] = i32::MIN;
        run_and_compare(&in_buf, false);

        for f in 0..cfg.period_frames {
            let t = f as f64 / f64::from(cfg.sample_rate_hz);
            in_buf[2 * f] = ((2.0 * PI * 440.0 * t).sin() * f64::from(i32::MAX)) as i32;
            in_buf[2 * f + 1] = ((2.0 * PI * 3_500.0 * t).cos() * f64::from(i32::MAX)) as i32;
        }
        run_and_compare(&in_buf, false);

        in_buf.fill(0);
        for blk in 0..94 {
            run_and_compare(&in_buf, blk == 93);
        }

        for f in 0..cfg.period_frames {
            let s = ((2.0 * PI * 1_000.0 * f as f64 / 48_000.0).sin() * f64::from(i32::MAX))
                .round() as i32;
            in_buf[2 * f] = s;
            in_buf[2 * f + 1] = s;
        }
        run_and_compare(&in_buf, false);
    }
}
