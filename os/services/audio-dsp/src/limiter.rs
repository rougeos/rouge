// SPDX-License-Identifier: MIT
//! Pure, zero-device, zero-crate Stage 1 speaker protection limiter (`T600`).
//!
//! Stage 1 enforces ONE limit: a fixed per-sample ceiling (`ceiling_cdb <= -600`)
//! preceded by a 2nd-order Butterworth DC-blocking high-pass filter, plus digital
//! silence tracking and an unforgeable [`ProcessedBlock`] token.

use std::error::Error;
use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::fmt;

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
    /// Post-block ceiling check detected a sample above the configured ceiling.
    CeilingViolation {
        sample_index: usize,
        abs_sample: u32,
        max_allowed: u32,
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
            LimiterError::CeilingViolation {
                sample_index,
                abs_sample,
                max_allowed,
            } => write!(
                f,
                "ceiling violation at sample {sample_index}: |s|={abs_sample} > max={max_allowed}"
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

/// Complete validated Stage 1 configuration for [`SpeakerLimiter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimiterConfig {
    pub sample_rate_hz: u32,
    pub channels: usize,
    pub period_frames: usize,
    pub ceiling_cdb: i32,
    pub dc_blocker_hz: u32,
    pub idle_release_ms: u32,
}

impl LimiterConfig {
    /// Number of interleaved `i32` samples in one block (`period_frames * channels`).
    #[must_use]
    pub const fn block_samples(&self) -> usize {
        self.period_frames.saturating_mul(self.channels)
    }

    /// Strictly validate every configuration bound and DC-blocker filter stability criterion.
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
        Ok(())
    }
}

/// Unforgeable single-use token returned solely by [`SpeakerLimiter::process_block`].
///
/// Private fields and absence of `Clone`/`Copy` guarantee no caller can forge or reuse a
/// processed-block token.
#[derive(Debug, PartialEq, Eq)]
pub struct ProcessedBlock {
    is_silent: bool,
    should_release_for_silence: bool,
    peak_abs: u32,
}

impl ProcessedBlock {
    /// `true` if every input sample in this block satisfied `|sample| <= 1` LSB.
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
}

#[derive(Debug, Clone, Copy)]
struct BiquadState {
    coeffs: BiquadCoeffs,
    z1: f64,
    z2: f64,
}

impl BiquadState {
    fn new(coeffs: BiquadCoeffs) -> Self {
        Self {
            coeffs,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        if !x.is_finite() {
            self.reset();
            return 0.0;
        }
        let y = self.coeffs.b0 * x + self.z1;
        self.z1 = self.coeffs.b1 * x - self.coeffs.a1 * y + self.z2;
        self.z2 = self.coeffs.b2 * x - self.coeffs.a2 * y;
        if !y.is_finite() || !self.z1.is_finite() || !self.z2.is_finite() {
            self.reset();
            return 0.0;
        }
        y
    }
}

/// Deterministic, zero-device Stage 1 speaker protection limiter.
///
/// Applies a 2nd-order Butterworth DC-blocking high-pass filter, scales every sample by the
/// exact fixed `ceiling_cdb` gain, hard-clamps to `[-max_allowed_sample, +max_allowed_sample]`,
/// and verifies every output sample before issuing a [`ProcessedBlock`].
#[derive(Debug, Clone)]
pub struct SpeakerLimiter {
    config: LimiterConfig,
    gain_lin: f64,
    max_allowed_sample_i32: i32,
    max_allowed_sample_u32: u32,
    idle_release_frames: u64,
    dc_blockers: Vec<BiquadState>,
    consecutive_silent_frames: u64,
}

impl SpeakerLimiter {
    /// Construct a validated Stage 1 fixed-ceiling limiter.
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
        let dc_blockers = vec![BiquadState::new(dc_coeffs); config.channels];

        Ok(Self {
            config,
            gain_lin,
            max_allowed_sample_i32,
            max_allowed_sample_u32,
            idle_release_frames,
            dc_blockers,
            consecutive_silent_frames: 0,
        })
    }

    /// Clear DC-blocker filter states and digital silence counter (e.g. on grant release/start).
    pub fn reset_state(&mut self) {
        for dc in &mut self.dc_blockers {
            dc.reset();
        }
        self.consecutive_silent_frames = 0;
    }

    /// Process one interleaved `i32` block through the DC blocker and fixed per-sample ceiling,
    /// returning an unforgeable [`ProcessedBlock`] token.
    ///
    /// Performs zero heap allocations and verifies every output sample against `ceiling_cdb`.
    pub fn process_block(
        &mut self,
        input: &[i32],
        output: &mut [i32],
    ) -> Result<ProcessedBlock, LimiterError> {
        let expected = self.config.block_samples();
        if input.len() != expected || output.len() != expected {
            output.fill(0);
            return Err(LimiterError::InvalidBufferLength {
                expected,
                got_in: input.len(),
                got_out: output.len(),
            });
        }

        let is_silent = input
            .iter()
            .all(|&s| s.unsigned_abs() <= SILENCE_THRESHOLD_LSB);

        if is_silent {
            self.consecutive_silent_frames = self
                .consecutive_silent_frames
                .saturating_add(self.config.period_frames as u64);
        } else {
            self.consecutive_silent_frames = 0;
        }
        let should_release_for_silence = self.consecutive_silent_frames >= self.idle_release_frames;

        let ch_count = self.config.channels;
        let mut peak_abs: u32 = 0;

        for (in_frame, out_frame) in input
            .chunks_exact(ch_count)
            .zip(output.chunks_exact_mut(ch_count))
        {
            for (dc, (&in_s, out_s)) in self
                .dc_blockers
                .iter_mut()
                .zip(in_frame.iter().zip(out_frame.iter_mut()))
            {
                let x = f64::from(in_s) / FULL_SCALE_IN_F64;
                let q = f64_to_clamped_i32(
                    dc.process(x) * self.gain_lin,
                    self.max_allowed_sample_i32,
                );
                *out_s = q;
                let abs_q = q.unsigned_abs();
                if abs_q > peak_abs {
                    peak_abs = abs_q;
                }
            }
        }

        if should_release_for_silence {
            for dc in &mut self.dc_blockers {
                dc.reset();
            }
        }

        // Explicit post-block ceiling verification before issuing a ProcessedBlock token.
        for (idx, &sample) in output.iter().enumerate() {
            let abs_sample = sample.unsigned_abs();
            if abs_sample > self.max_allowed_sample_u32 {
                output.fill(0);
                return Err(LimiterError::CeilingViolation {
                    sample_index: idx,
                    abs_sample,
                    max_allowed: self.max_allowed_sample_u32,
                });
            }
        }

        Ok(ProcessedBlock {
            is_silent,
            should_release_for_silence,
            peak_abs,
        })
    }

    /// Hard per-sample ceiling as maximum `sample.unsigned_abs()`.
    #[must_use]
    pub const fn max_allowed_sample_u32(&self) -> u32 {
        self.max_allowed_sample_u32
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
