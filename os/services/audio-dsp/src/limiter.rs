// SPDX-License-Identifier: MIT
//! Pure, zero-device, zero-crate speaker ceiling limiter and optional Phase 2
//! acoustic DSP shaping chain (`T600`).
//!
//! Safety boundary: ONLY the Stage 1 fixed per-sample ceiling (`ceiling_cdb <= -600`),
//! hard `[-max_sample, +max_sample]` truncation-toward-zero clamp, and post-block
//! [`LimiterError::CeilingViolation`] verification carry the speaker safety claim.
//!
//! When `LimiterConfig::dsp` is `None`, `SpeakerLimiter::process_block` executes the
//! exact Stage 1 path (2nd-order Butterworth DC-blocking high-pass + fixed ceiling
//! scaling + hard clamp + post-block check) bit-for-bit.
//!
//! When `LimiterConfig::dsp` is `Some`, bounded acoustic shaping stages (optional
//! 4th-order Linkwitz-Riley excursion high-pass, up to 8 parametric `f64` biquad EQ
//! bands, and optional stereo-linked soft peak + slow RMS envelope shaper) run before
//! the unchanged Stage 1 hard ceiling clamp and post-block verifier.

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

pub const MAX_EQ_BANDS: usize = 8;
pub const MIN_EXCURSION_HP_HZ: u32 = 20;
pub const MAX_EXCURSION_HP_HZ: u32 = 500;
pub const MIN_EQ_FREQ_HZ: f64 = 10.0;
pub const MAX_EQ_FREQ_NYQUIST_RATIO: f64 = 0.45;
pub const MIN_EQ_Q: f64 = 0.1;
pub const MAX_EQ_Q: f64 = 20.0;
pub const MIN_EQ_GAIN_DB: f64 = -18.0;
pub const MAX_EQ_GAIN_DB: f64 = 12.0;
pub const MIN_ENVELOPE_ATTACK_MS: u32 = 1;
pub const MAX_ENVELOPE_ATTACK_MS: u32 = 50;
pub const MIN_ENVELOPE_RELEASE_MS: u32 = 10;
pub const MAX_ENVELOPE_RELEASE_MS: u32 = 1_000;
pub const MIN_RMS_WINDOW_MS: u32 = 500;
pub const MAX_RMS_WINDOW_MS: u32 = 30_000;

const FULL_SCALE_IN_F64: f64 = 2_147_483_648.0;
const MAX_BIQUAD_COEFF_ABS: f64 = 1.0e6;
const POLE_RADIUS_SAFETY_MARGIN: f64 = 1.0e-9;
const DENORMAL_FLOOR: f64 = 1.0e-30;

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

/// Supported declarative parametric EQ biquad filter types (Audio EQ Cookbook).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqBandKind {
    Peaking,
    LowShelf,
    HighShelf,
    HighPass,
    LowPass,
}

impl EqBandKind {
    /// Parse a JSON filter kind string.
    #[must_use]
    pub fn from_json_name(name: &str) -> Option<Self> {
        match name {
            "peaking" => Some(Self::Peaking),
            "low_shelf" => Some(Self::LowShelf),
            "high_shelf" => Some(Self::HighShelf),
            "high_pass" => Some(Self::HighPass),
            "low_pass" => Some(Self::LowPass),
            _ => None,
        }
    }

    /// Returns `true` for filter kinds that take a `gain_db` boost/cut.
    #[must_use]
    pub const fn uses_gain(self) -> bool {
        matches!(self, Self::Peaking | Self::LowShelf | Self::HighShelf)
    }
}

/// One declarative per-channel parametric EQ biquad section.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EqBandConfig {
    pub kind: EqBandKind,
    pub freq_hz: f64,
    pub q: f64,
    pub gain_db: f64,
}

impl EqBandConfig {
    /// Validate EQ band parameter bounds against `sample_rate_hz`.
    pub fn validate(&self, sample_rate_hz: u32) -> Result<(), LimiterError> {
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "sample_rate_hz {sample_rate_hz} outside {MIN_SAMPLE_RATE_HZ}..={MAX_SAMPLE_RATE_HZ}"
            )));
        }
        let max_freq = f64::from(sample_rate_hz) * MAX_EQ_FREQ_NYQUIST_RATIO;
        if !self.freq_hz.is_finite() || !(MIN_EQ_FREQ_HZ..=max_freq).contains(&self.freq_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "eq freq_hz {} outside {MIN_EQ_FREQ_HZ}..={max_freq}",
                self.freq_hz
            )));
        }
        if !self.q.is_finite() || !(MIN_EQ_Q..=MAX_EQ_Q).contains(&self.q) {
            return Err(LimiterError::InvalidConfig(format!(
                "eq q {} outside {MIN_EQ_Q}..={MAX_EQ_Q}",
                self.q
            )));
        }
        if !self.gain_db.is_finite() {
            return Err(LimiterError::InvalidConfig(
                "eq gain_db must be finite".into(),
            ));
        }
        if self.kind.uses_gain() {
            if !(MIN_EQ_GAIN_DB..=MAX_EQ_GAIN_DB).contains(&self.gain_db) {
                return Err(LimiterError::InvalidConfig(format!(
                    "eq gain_db {} outside {MIN_EQ_GAIN_DB}..={MAX_EQ_GAIN_DB}",
                    self.gain_db
                )));
            }
        } else if self.gain_db != 0.0 {
            return Err(LimiterError::InvalidConfig(format!(
                "eq gain_db {} must be 0.0 for {:?}",
                self.gain_db, self.kind
            )));
        }
        Ok(())
    }
}

/// Optional stereo-linked soft peak + slow RMS envelope shaper parameters.
///
/// Both `peak_threshold_cdb` and `rms_target_cdb` are specified in output dBFS
/// (the same reference frame as `ceiling_cdb`) and must satisfy
/// `MIN_CEILING_CDB <= threshold <= ceiling_cdb`. The envelope shaper applies
/// attenuation-only gain in `(0.0, 1.0]` before the Stage 1 hard ceiling clamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvelopeConfig {
    pub peak_threshold_cdb: i32,
    pub attack_ms: u32,
    pub release_ms: u32,
    pub rms_target_cdb: i32,
    pub rms_window_ms: u32,
}

impl EnvelopeConfig {
    /// Validate envelope parameter bounds against `ceiling_cdb`.
    pub fn validate(&self, ceiling_cdb: i32) -> Result<(), LimiterError> {
        if !(MIN_CEILING_CDB..=ceiling_cdb).contains(&self.peak_threshold_cdb) {
            return Err(LimiterError::InvalidConfig(format!(
                "envelope peak_threshold_cdb {} outside {MIN_CEILING_CDB}..={ceiling_cdb}",
                self.peak_threshold_cdb
            )));
        }
        if !(MIN_ENVELOPE_ATTACK_MS..=MAX_ENVELOPE_ATTACK_MS).contains(&self.attack_ms) {
            return Err(LimiterError::InvalidConfig(format!(
                "envelope attack_ms {} outside {MIN_ENVELOPE_ATTACK_MS}..={MAX_ENVELOPE_ATTACK_MS}",
                self.attack_ms
            )));
        }
        if !(MIN_ENVELOPE_RELEASE_MS..=MAX_ENVELOPE_RELEASE_MS).contains(&self.release_ms) {
            return Err(LimiterError::InvalidConfig(format!(
                "envelope release_ms {} outside {MIN_ENVELOPE_RELEASE_MS}..={MAX_ENVELOPE_RELEASE_MS}",
                self.release_ms
            )));
        }
        if !(MIN_CEILING_CDB..=ceiling_cdb).contains(&self.rms_target_cdb) {
            return Err(LimiterError::InvalidConfig(format!(
                "envelope rms_target_cdb {} outside {MIN_CEILING_CDB}..={ceiling_cdb}",
                self.rms_target_cdb
            )));
        }
        if !(MIN_RMS_WINDOW_MS..=MAX_RMS_WINDOW_MS).contains(&self.rms_window_ms) {
            return Err(LimiterError::InvalidConfig(format!(
                "envelope rms_window_ms {} outside {MIN_RMS_WINDOW_MS}..={MAX_RMS_WINDOW_MS}",
                self.rms_window_ms
            )));
        }
        Ok(())
    }
}

/// Optional Phase 2 acoustic DSP shaping configuration.
///
/// Every section is strictly validated at load; invalid parameters fail closed.
/// Acoustic shaping runs strictly before the Stage 1 hard ceiling clamp and
/// post-block ceiling check, which remain the sole speaker safety backstop.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DspConfig {
    /// Optional 4th-order Linkwitz-Riley excursion high-pass cutoff in Hz
    /// (`20..=500`, strictly `< sample_rate_hz / 2`), implemented as two cascaded
    /// 2nd-order Butterworth high-pass sections (`24 dB/oct`). When `None`, the
    /// single 2nd-order `dc_blocker_hz` high-pass is used unchanged.
    pub excursion_hp_hz: Option<u32>,
    /// Up to `MAX_EQ_BANDS` (8) declarative per-channel parametric biquad bands.
    pub eq: Vec<EqBandConfig>,
    /// Optional stereo-linked soft peak + slow RMS envelope shaper (output-dBFS
    /// referenced, strictly `<= ceiling_cdb`, attenuation-only in `(0.0, 1.0]`).
    pub envelope: Option<EnvelopeConfig>,
}

impl DspConfig {
    /// Validate every Phase 2 DSP stage and verify biquad pole stability.
    pub fn validate(&self, sample_rate_hz: u32, ceiling_cdb: i32) -> Result<(), LimiterError> {
        if let Some(hp_hz) = self.excursion_hp_hz {
            if !(MIN_EXCURSION_HP_HZ..=MAX_EXCURSION_HP_HZ).contains(&hp_hz) {
                return Err(LimiterError::InvalidConfig(format!(
                    "excursion_hp_hz {hp_hz} outside {MIN_EXCURSION_HP_HZ}..={MAX_EXCURSION_HP_HZ}"
                )));
            }
            let _ = BiquadCoeffs::butterworth_highpass(sample_rate_hz, hp_hz)?;
        }
        if self.eq.len() > MAX_EQ_BANDS {
            return Err(LimiterError::InvalidConfig(format!(
                "eq band count {} exceeds MAX_EQ_BANDS ({MAX_EQ_BANDS})",
                self.eq.len()
            )));
        }
        for band in &self.eq {
            let _ = BiquadCoeffs::from_eq_band(sample_rate_hz, band)?;
        }
        if let Some(env) = &self.envelope {
            env.validate(ceiling_cdb)?;
            let _ = EnvelopeState::new(*env, sample_rate_hz)?;
        }
        Ok(())
    }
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

    /// Design an Audio EQ Cookbook biquad section from an [`EqBandConfig`],
    /// validating both parameter ranges and pole stability (`validate()`).
    pub fn from_eq_band(sample_rate_hz: u32, band: &EqBandConfig) -> Result<Self, LimiterError> {
        band.validate(sample_rate_hz)?;
        let w0 = 2.0 * PI * band.freq_hz / f64::from(sample_rate_hz);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * band.q);

        let (b0, b1, b2, a0, a1, a2) = match band.kind {
            EqBandKind::Peaking => {
                let a = 10.0_f64.powf(band.gain_db / 40.0);
                (
                    1.0 + alpha * a,
                    -2.0 * cos_w0,
                    1.0 - alpha * a,
                    1.0 + alpha / a,
                    -2.0 * cos_w0,
                    1.0 - alpha / a,
                )
            }
            EqBandKind::LowShelf => {
                let a = 10.0_f64.powf(band.gain_db / 40.0);
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0),
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                    (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0),
                    (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
                )
            }
            EqBandKind::HighShelf => {
                let a = 10.0_f64.powf(band.gain_db / 40.0);
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0),
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                    (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos_w0),
                    (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
                )
            }
            EqBandKind::HighPass => (
                (1.0 + cos_w0) * 0.5,
                -(1.0 + cos_w0),
                (1.0 + cos_w0) * 0.5,
                1.0 + alpha,
                -2.0 * cos_w0,
                1.0 - alpha,
            ),
            EqBandKind::LowPass => (
                (1.0 - cos_w0) * 0.5,
                1.0 - cos_w0,
                (1.0 - cos_w0) * 0.5,
                1.0 + alpha,
                -2.0 * cos_w0,
                1.0 - alpha,
            ),
        };

        if !a0.is_finite() || a0 <= 0.0 {
            return Err(LimiterError::InvalidConfig(
                "non-finite or non-positive biquad normalization a0".into(),
            ));
        }
        let coeffs = Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        };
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
}

impl LimiterConfig {
    /// Number of interleaved `i32` samples in one block (`period_frames * channels`).
    #[must_use]
    pub const fn block_samples(&self) -> usize {
        self.period_frames.saturating_mul(self.channels)
    }

    /// Strictly validate every configuration bound, DC-blocker filter stability,
    /// and any optional Phase 2 acoustic DSP configuration.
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
    const fn new(coeffs: BiquadCoeffs) -> Self {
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

    #[inline]
    fn process_checked(&mut self, x: f64) -> Option<f64> {
        if !x.is_finite() || !self.z1.is_finite() || !self.z2.is_finite() {
            self.reset();
            return None;
        }
        let y = self.coeffs.b0 * x + self.z1;
        self.z1 = self.coeffs.b1 * x - self.coeffs.a1 * y + self.z2;
        self.z2 = self.coeffs.b2 * x - self.coeffs.a2 * y;
        if !y.is_finite() || !self.z1.is_finite() || !self.z2.is_finite() {
            self.reset();
            return None;
        }
        if self.z1.abs() < DENORMAL_FLOOR {
            self.z1 = 0.0;
        }
        if self.z2.abs() < DENORMAL_FLOOR {
            self.z2 = 0.0;
        }
        Some(y)
    }
}

/// Fixed-size stereo-linked soft peak + slow RMS envelope shaper state.
///
/// Operates on output-referenced `f64` samples (after `gain_lin` scaling) and
/// returns an attenuation-only gain strictly in `(0.0, 1.0]` applied immediately
/// before the Stage 1 hard ceiling clamp.
#[derive(Debug, Clone, Copy)]
struct EnvelopeState {
    peak_threshold_lin: f64,
    rms_target_lin: f64,
    attack_coeff: f64,
    release_coeff: f64,
    rms_coeff: f64,
    peak_env: f64,
    rms_ms: [f64; MAX_CHANNELS],
}

impl EnvelopeState {
    fn new(cfg: EnvelopeConfig, sample_rate_hz: u32) -> Result<Self, LimiterError> {
        let fs = f64::from(sample_rate_hz);
        let peak_threshold_lin = cdb_to_linear(cfg.peak_threshold_cdb);
        let rms_target_lin = cdb_to_linear(cfg.rms_target_cdb);
        let attack_coeff = 1.0 - (-1.0 / (f64::from(cfg.attack_ms) * 1.0e-3 * fs)).exp();
        let release_coeff = 1.0 - (-1.0 / (f64::from(cfg.release_ms) * 1.0e-3 * fs)).exp();
        let rms_coeff = 1.0 - (-1.0 / (f64::from(cfg.rms_window_ms) * 1.0e-3 * fs)).exp();

        let valid_lin = |v: f64| v.is_finite() && v > 0.0 && v <= 1.0;
        if !valid_lin(peak_threshold_lin)
            || !valid_lin(rms_target_lin)
            || !valid_lin(attack_coeff)
            || !valid_lin(release_coeff)
            || !valid_lin(rms_coeff)
        {
            return Err(LimiterError::InvalidConfig(
                "non-finite or out-of-range envelope coefficients".into(),
            ));
        }

        Ok(Self {
            peak_threshold_lin,
            rms_target_lin,
            attack_coeff,
            release_coeff,
            rms_coeff,
            peak_env: 0.0,
            rms_ms: [0.0; MAX_CHANNELS],
        })
    }

    fn reset(&mut self) {
        self.peak_env = 0.0;
        self.rms_ms = [0.0; MAX_CHANNELS];
    }

    /// Update linked peak and slow RMS followers for one frame and return the
    /// attenuation-only gain in `(0.0, 1.0]`, or `None` on any non-finite value.
    #[inline]
    fn process_frame(&mut self, frame: &[f64]) -> Option<f64> {
        if !self.peak_env.is_finite() || self.peak_env < 0.0 {
            return None;
        }
        let mut frame_peak = 0.0_f64;
        let mut max_ms = 0.0_f64;
        for (ch, &s) in frame.iter().enumerate() {
            if !s.is_finite() {
                return None;
            }
            let a = s.abs();
            if a > frame_peak {
                frame_peak = a;
            }
            let prev_ms = self.rms_ms[ch];
            if !prev_ms.is_finite() || prev_ms < 0.0 {
                return None;
            }
            let sq = s * s;
            if !sq.is_finite() {
                return None;
            }
            let mut next_ms = prev_ms + self.rms_coeff * (sq - prev_ms);
            if !next_ms.is_finite() || next_ms < 0.0 {
                return None;
            }
            if next_ms < DENORMAL_FLOOR {
                next_ms = 0.0;
            }
            self.rms_ms[ch] = next_ms;
            if next_ms > max_ms {
                max_ms = next_ms;
            }
        }

        let coeff = if frame_peak > self.peak_env {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.peak_env += coeff * (frame_peak - self.peak_env);
        if !self.peak_env.is_finite() || self.peak_env < 0.0 {
            return None;
        }
        if self.peak_env < DENORMAL_FLOOR {
            self.peak_env = 0.0;
        }

        let g_peak = if self.peak_env > self.peak_threshold_lin {
            self.peak_threshold_lin / self.peak_env
        } else {
            1.0
        };
        let rms = max_ms.sqrt();
        let g_rms = if rms > self.rms_target_lin {
            self.rms_target_lin / rms
        } else {
            1.0
        };
        let g_env = g_peak.min(g_rms);
        if !g_env.is_finite() || g_env <= 0.0 || g_env > 1.0 {
            return None;
        }
        Some(g_env)
    }
}

/// Deterministic, zero-device, zero-allocation-in-loop speaker ceiling limiter
/// with optional Phase 2 acoustic DSP shaping.
///
/// The Stage 1 fixed ceiling scaling, hard `[-max_allowed_sample, +max_allowed_sample]`
/// clamp, and post-block [`LimiterError::CeilingViolation`] verification remain the
/// final mandatory gate and sole safety backstop before issuing [`ProcessedBlock`].
#[derive(Debug, Clone)]
pub struct SpeakerLimiter {
    config: LimiterConfig,
    gain_lin: f64,
    max_allowed_sample_i32: i32,
    max_allowed_sample_u32: u32,
    idle_release_frames: u64,
    hp_stage1: [BiquadState; MAX_CHANNELS],
    hp_stage2: Option<[BiquadState; MAX_CHANNELS]>,
    eq_bands: [[BiquadState; MAX_EQ_BANDS]; MAX_CHANNELS],
    eq_len: usize,
    envelope: Option<EnvelopeState>,
    has_dsp: bool,
    consecutive_silent_frames: u64,
}

impl SpeakerLimiter {
    /// Construct a validated limiter (Stage 1 fixed ceiling plus optional Phase 2 DSP).
    pub fn new(config: LimiterConfig) -> Result<Self, LimiterError> {
        config.validate()?;
        let gain_lin = cdb_to_linear(config.ceiling_cdb).clamp(0.0, 1.0);
        let max_allowed_sample_u32 = max_sample_for_cdb(config.ceiling_cdb);
        let max_allowed_sample_i32 = max_allowed_sample_u32.min(i32::MAX as u32) as i32;
        let idle_release_frames = u64::from(config.idle_release_ms)
            .saturating_mul(u64::from(config.sample_rate_hz))
            .div_ceil(1000);

        let (hp_stage1, hp_stage2) = match config.dsp.as_ref().and_then(|d| d.excursion_hp_hz) {
            Some(excursion_hz) => {
                let hp = BiquadCoeffs::butterworth_highpass(config.sample_rate_hz, excursion_hz)?;
                (
                    [BiquadState::new(hp); MAX_CHANNELS],
                    Some([BiquadState::new(hp); MAX_CHANNELS]),
                )
            }
            None => {
                let dc = BiquadCoeffs::butterworth_highpass(
                    config.sample_rate_hz,
                    config.dc_blocker_hz,
                )?;
                ([BiquadState::new(dc); MAX_CHANNELS], None)
            }
        };

        let mut eq_bands = [[BiquadState::new(BiquadCoeffs::identity()); MAX_EQ_BANDS]; MAX_CHANNELS];
        let mut eq_len = 0;
        let mut envelope = None;

        if let Some(dsp) = &config.dsp {
            eq_len = dsp.eq.len();
            for (idx, band) in dsp.eq.iter().enumerate() {
                let coeffs = BiquadCoeffs::from_eq_band(config.sample_rate_hz, band)?;
                for ch_bands in &mut eq_bands {
                    ch_bands[idx] = BiquadState::new(coeffs);
                }
            }
            if let Some(env_cfg) = dsp.envelope {
                envelope = Some(EnvelopeState::new(env_cfg, config.sample_rate_hz)?);
            }
        }

        let has_dsp = hp_stage2.is_some() || eq_len > 0 || envelope.is_some();

        Ok(Self {
            config,
            gain_lin,
            max_allowed_sample_i32,
            max_allowed_sample_u32,
            idle_release_frames,
            hp_stage1,
            hp_stage2,
            eq_bands,
            eq_len,
            envelope,
            has_dsp,
            consecutive_silent_frames: 0,
        })
    }

    /// Clear all filter and envelope states (keeping the silence frame counter unchanged).
    fn reset_dsp_states(&mut self) {
        for hp in &mut self.hp_stage1 {
            hp.reset();
        }
        if let Some(hp2) = self.hp_stage2.as_mut() {
            for hp in hp2 {
                hp.reset();
            }
        }
        for ch_bands in &mut self.eq_bands {
            for band in &mut ch_bands[..self.eq_len] {
                band.reset();
            }
        }
        if let Some(env) = self.envelope.as_mut() {
            env.reset();
        }
    }

    /// Clear all filter states, envelope followers, and the digital silence counter
    /// (e.g. on lease release, error teardown, or capture/playback re-prepare).
    pub fn reset(&mut self) {
        self.reset_dsp_states();
        self.consecutive_silent_frames = 0;
    }

    /// Alias for [`Self::reset`] preserving Stage 1 call sites.
    pub fn reset_state(&mut self) {
        self.reset();
    }

    /// Process one interleaved `i32` block through the active DSP stages and Stage 1
    /// hard per-sample ceiling, returning an unforgeable [`ProcessedBlock`] token.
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

        if !self.has_dsp {
            // Exact Stage 1 path (bit-for-bit identical when `dsp` is omitted).
            for (in_frame, out_frame) in input
                .chunks_exact(ch_count)
                .zip(output.chunks_exact_mut(ch_count))
            {
                for (dc, (&in_s, out_s)) in self.hp_stage1[..ch_count]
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
        } else {
            // Phase 2 acoustic shaping path -> Stage 1 fixed scaling & hard ceiling clamp.
            let mut frame_buf = [0.0_f64; MAX_CHANNELS];
            for (in_frame, out_frame) in input
                .chunks_exact(ch_count)
                .zip(output.chunks_exact_mut(ch_count))
            {
                let mut frame_non_finite = false;
                for ch in 0..ch_count {
                    let x = f64::from(in_frame[ch]) / FULL_SCALE_IN_F64;
                    let mut y = match self.hp_stage1[ch].process_checked(x) {
                        Some(v) => v,
                        None => {
                            frame_non_finite = true;
                            break;
                        }
                    };
                    if let Some(hp2) = self.hp_stage2.as_mut() {
                        y = match hp2[ch].process_checked(y) {
                            Some(v) => v,
                            None => {
                                frame_non_finite = true;
                                break;
                            }
                        };
                    }
                    for band in &mut self.eq_bands[ch][..self.eq_len] {
                        y = match band.process_checked(y) {
                            Some(v) => v,
                            None => {
                                frame_non_finite = true;
                                break;
                            }
                        };
                    }
                    if frame_non_finite {
                        break;
                    }
                    let scaled = y * self.gain_lin;
                    if !scaled.is_finite() {
                        frame_non_finite = true;
                        break;
                    }
                    frame_buf[ch] = scaled;
                }

                if frame_non_finite {
                    self.reset_dsp_states();
                    out_frame.fill(0);
                    continue;
                }

                if let Some(env) = self.envelope.as_mut() {
                    match env.process_frame(&frame_buf[..ch_count]) {
                        Some(g_env) => {
                            for s in &mut frame_buf[..ch_count] {
                                *s *= g_env;
                                if !s.is_finite() {
                                    frame_non_finite = true;
                                    break;
                                }
                            }
                        }
                        None => {
                            frame_non_finite = true;
                        }
                    }
                    if frame_non_finite {
                        self.reset_dsp_states();
                        out_frame.fill(0);
                        continue;
                    }
                }

                for (ch, out_s) in out_frame.iter_mut().enumerate() {
                    let q = f64_to_clamped_i32(frame_buf[ch], self.max_allowed_sample_i32);
                    *out_s = q;
                    let abs_q = q.unsigned_abs();
                    if abs_q > peak_abs {
                        peak_abs = abs_q;
                    }
                }
            }
        }

        if should_release_for_silence {
            self.reset_dsp_states();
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

#[cfg(test)]
mod tests {
    use super::*;

    fn base_cfg(dsp: Option<DspConfig>) -> LimiterConfig {
        LimiterConfig {
            sample_rate_hz: 48_000,
            channels: 2,
            period_frames: 256,
            ceiling_cdb: -3000,
            dc_blocker_hz: 20,
            idle_release_ms: 500,
            dsp,
        }
    }

    fn full_dsp_cfg() -> DspConfig {
        DspConfig {
            excursion_hp_hz: Some(120),
            eq: vec![
                EqBandConfig {
                    kind: EqBandKind::LowShelf,
                    freq_hz: 200.0,
                    q: FRAC_1_SQRT_2,
                    gain_db: 3.0,
                },
                EqBandConfig {
                    kind: EqBandKind::Peaking,
                    freq_hz: 1_000.0,
                    q: 1.5,
                    gain_db: -4.0,
                },
                EqBandConfig {
                    kind: EqBandKind::HighShelf,
                    freq_hz: 6_000.0,
                    q: FRAC_1_SQRT_2,
                    gain_db: 2.5,
                },
            ],
            envelope: Some(EnvelopeConfig {
                peak_threshold_cdb: -3100,
                attack_ms: 2,
                release_ms: 80,
                rms_target_cdb: -3400,
                rms_window_ms: 1_000,
            }),
        }
    }

    fn fill_sine(
        buf: &mut [i32],
        channels: usize,
        sample_rate_hz: u32,
        freq_hz: f64,
        amplitude: f64,
        start_frame: u64,
    ) {
        let omega = 2.0 * PI * freq_hz / f64::from(sample_rate_hz);
        for (f, frame) in buf.chunks_exact_mut(channels).enumerate() {
            let phase = omega * (start_frame + f as u64) as f64;
            let sample = (phase.sin() * amplitude * f64::from(i32::MAX)).round() as i32;
            frame.fill(sample);
        }
    }

    /// Measure steady-state gain in dB relative to the Stage 1 fixed ceiling gain
    /// (`gain_lin`) at a given sine frequency.
    fn measure_steady_gain_db(cfg: LimiterConfig, freq_hz: f64, settle_blocks: usize) -> f64 {
        let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct limiter");
        let n = cfg.block_samples();
        let mut in_buf = vec![0i32; n];
        let mut out_buf = vec![0i32; n];
        let amp = 0.20; // -14 dBFS input so even +12 dB EQ stays strictly below hard clamp
        let gain_lin = cdb_to_linear(cfg.ceiling_cdb);

        for blk in 0..settle_blocks {
            fill_sine(
                &mut in_buf,
                cfg.channels,
                cfg.sample_rate_hz,
                freq_hz,
                amp,
                (blk * cfg.period_frames) as u64,
            );
            lim.process_block(&in_buf, &mut out_buf).expect("settle");
        }

        let measure_blocks = 40;
        let mut sum_in_sq = 0.0_f64;
        let mut sum_out_sq = 0.0_f64;
        for blk in settle_blocks..(settle_blocks + measure_blocks) {
            fill_sine(
                &mut in_buf,
                cfg.channels,
                cfg.sample_rate_hz,
                freq_hz,
                amp,
                (blk * cfg.period_frames) as u64,
            );
            lim.process_block(&in_buf, &mut out_buf).expect("measure");
            for (&i, &o) in in_buf.iter().zip(out_buf.iter()) {
                let xi = f64::from(i) / FULL_SCALE_IN_F64;
                let xo = f64::from(o) / f64::from(i32::MAX);
                sum_in_sq += xi * xi;
                sum_out_sq += xo * xo;
            }
        }
        let rms_in = (sum_in_sq / (measure_blocks * n) as f64).sqrt();
        let rms_out = (sum_out_sq / (measure_blocks * n) as f64).sqrt();
        20.0 * (rms_out / (rms_in * gain_lin)).log10()
    }

    #[test]
    fn stage1_bit_for_bit_identity_when_dsp_is_none() {
        let cfg = base_cfg(None);
        let mut limiter = SpeakerLimiter::new(cfg.clone()).expect("limiter");

        // Independent Stage 1 reference formula (2nd-order Butterworth DC blocker +
        // fixed ceiling gain + truncation-toward-zero clamp).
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
            limiter
                .process_block(input, &mut out_actual)
                .expect("process_block");
            for (in_f, out_f) in input.chunks_exact(2).zip(out_ref.chunks_exact_mut(2)) {
                for ch in 0..2 {
                    let x = f64::from(in_f[ch]) / FULL_SCALE_IN_F64;
                    let y = b0 * x + ref_z1[ch];
                    ref_z1[ch] = b1 * x - a1 * y + ref_z2[ch];
                    ref_z2[ch] = b2 * x - a2 * y;
                    let scaled = y * gain_lin;
                    out_f[ch] = (scaled * f64::from(i32::MAX))
                        .trunc()
                        .clamp(-max_f, max_f) as i32;
                }
            }
            assert_eq!(out_actual, out_ref, "Stage 1 sample-for-sample mismatch");
            if reset_ref_after {
                ref_z1 = [0.0; 2];
                ref_z2 = [0.0; 2];
            }
        };

        // 1. Multi-frequency sines (30 Hz, 120 Hz, 1 kHz, 12 kHz) across multiple blocks.
        let mut frame = 0_u64;
        for &freq in &[30.0, 120.0, 1_000.0, 12_000.0] {
            for _ in 0..8 {
                fill_sine(&mut in_buf, 2, cfg.sample_rate_hz, freq, 1.0, frame);
                frame += cfg.period_frames as u64;
                run_and_compare(&in_buf, false);
            }
        }

        // 2. Full-scale DC extremes (i32::MAX, i32::MIN) and impulses.
        in_buf.fill(i32::MAX);
        run_and_compare(&in_buf, false);
        in_buf.fill(i32::MIN);
        run_and_compare(&in_buf, false);
        in_buf.fill(0);
        in_buf[0] = i32::MAX;
        in_buf[1] = i32::MIN;
        run_and_compare(&in_buf, false);

        // 3. Asymmetric L/R multi-tone signal.
        for f in 0..cfg.period_frames {
            let t = f as f64 / f64::from(cfg.sample_rate_hz);
            in_buf[2 * f] = ((2.0 * PI * 440.0 * t).sin() * f64::from(i32::MAX)) as i32;
            in_buf[2 * f + 1] = ((2.0 * PI * 3_500.0 * t).cos() * f64::from(i32::MAX)) as i32;
        }
        run_and_compare(&in_buf, false);

        // 4. Silence through release (94 blocks at 48k/256 = 501.3 ms >= 500 ms).
        in_buf.fill(0);
        for blk in 0..94 {
            run_and_compare(&in_buf, blk == 93);
        }

        // 5. Post-silence wake verifies identical reset behavior.
        fill_sine(&mut in_buf, 2, cfg.sample_rate_hz, 1_000.0, 1.0, 0);
        run_and_compare(&in_buf, false);
    }

    #[test]
    fn excursion_lr4_highpass_frequency_response_and_dc_rejection() {
        let cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: Some(120),
            eq: vec![],
            envelope: None,
        }));

        // 4th-order Linkwitz-Riley theoretical magnitude: |H(f)| = 1 / (1 + (fc/f)^4)
        // At 1000 Hz: ~0.00 dB
        // At 120 Hz (fc): -6.02 dB
        // At 60 Hz (-1 oct): -24.61 dB
        // At 30 Hz (-2 oct): -48.20 dB
        let g_1k = measure_steady_gain_db(cfg.clone(), 1_000.0, 40);
        let g_120 = measure_steady_gain_db(cfg.clone(), 120.0, 120);
        let g_60 = measure_steady_gain_db(cfg.clone(), 60.0, 160);
        let g_30 = measure_steady_gain_db(cfg.clone(), 30.0, 200);

        assert!(g_1k.abs() < 0.1, "1 kHz gain {g_1k:.3} dB expected ~0 dB");
        assert!(
            (g_120 - (-6.02)).abs() < 0.2,
            "120 Hz gain {g_120:.3} dB expected -6.02 dB"
        );
        assert!(
            (g_60 - (-24.61)).abs() < 0.2,
            "60 Hz gain {g_60:.3} dB expected -24.61 dB"
        );
        assert!(
            (g_30 - (-48.20)).abs() < 0.2,
            "30 Hz gain {g_30:.3} dB expected -48.20 dB"
        );
        // Verify 24 dB/oct roll-off slope between 60 Hz and 30 Hz.
        let slope = g_60 - g_30;
        assert!(
            (slope - 23.59).abs() < 0.25,
            "LR4 roll-off 60->30 Hz was {slope:.3} dB"
        );

        // Full-scale DC must decay to 0.
        let mut lim = SpeakerLimiter::new(cfg.clone()).expect("limiter");
        let in_dc = vec![i32::MAX; cfg.block_samples()];
        let mut out = vec![0i32; cfg.block_samples()];
        let mut last_peak = u32::MAX;
        for _ in 0..80 {
            let b = lim.process_block(&in_dc, &mut out).expect("dc");
            last_peak = b.peak_abs();
        }
        assert_eq!(last_peak, 0, "LR4 HP must reject DC completely");
    }

    #[test]
    fn eq_bands_accuracy_within_0_2_db_for_all_five_kinds() {
        // 1. Peaking +6 dB at 1 kHz, Q = 1.5
        let peaking_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 1_000.0,
                q: 1.5,
                gain_db: 6.0,
            }],
            envelope: None,
        }));
        let g_peak_center = measure_steady_gain_db(peaking_cfg.clone(), 1_000.0, 50);
        let g_peak_far = measure_steady_gain_db(peaking_cfg, 10_000.0, 50);
        assert!(
            (g_peak_center - 6.0).abs() < 0.2,
            "peaking +6 dB measured {g_peak_center:.3} dB"
        );
        assert!(
            g_peak_far.abs() < 0.2,
            "peaking far-band measured {g_peak_far:.3} dB"
        );

        // 2. Low shelf -6 dB at 400 Hz, Q = 0.707
        let ls_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![EqBandConfig {
                kind: EqBandKind::LowShelf,
                freq_hz: 400.0,
                q: FRAC_1_SQRT_2,
                gain_db: -6.0,
            }],
            envelope: None,
        }));
        let g_ls_low = measure_steady_gain_db(ls_cfg.clone(), 100.0, 80);
        let g_ls_high = measure_steady_gain_db(ls_cfg, 6_000.0, 50);
        // At 100 Hz (2 octaves below 400 Hz, with 20 Hz DC blocker ~-0.01 dB), expect ~-5.97 dB
        assert!(
            (g_ls_low - (-6.0)).abs() < 0.2,
            "low_shelf -6 dB at 100 Hz measured {g_ls_low:.3} dB"
        );
        assert!(
            g_ls_high.abs() < 0.2,
            "low_shelf passband at 6 kHz measured {g_ls_high:.3} dB"
        );

        // 3. High shelf +5 dB at 3 kHz, Q = 0.707
        let hs_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![EqBandConfig {
                kind: EqBandKind::HighShelf,
                freq_hz: 3_000.0,
                q: FRAC_1_SQRT_2,
                gain_db: 5.0,
            }],
            envelope: None,
        }));
        let g_hs_low = measure_steady_gain_db(hs_cfg.clone(), 300.0, 50);
        let g_hs_high = measure_steady_gain_db(hs_cfg, 12_000.0, 50);
        assert!(
            g_hs_low.abs() < 0.2,
            "high_shelf passband at 300 Hz measured {g_hs_low:.3} dB"
        );
        assert!(
            (g_hs_high - 5.0).abs() < 0.2,
            "high_shelf +5 dB at 12 kHz measured {g_hs_high:.3} dB"
        );

        // 4. High pass at 500 Hz, Q = 0.707 -> -3.01 dB at 500 Hz, 0 dB at 4 kHz
        let hp_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![EqBandConfig {
                kind: EqBandKind::HighPass,
                freq_hz: 500.0,
                q: FRAC_1_SQRT_2,
                gain_db: 0.0,
            }],
            envelope: None,
        }));
        let g_hp_fc = measure_steady_gain_db(hp_cfg.clone(), 500.0, 80);
        let g_hp_pass = measure_steady_gain_db(hp_cfg, 4_000.0, 50);
        assert!(
            (g_hp_fc - (-3.01)).abs() < 0.2,
            "high_pass -3.01 dB at fc measured {g_hp_fc:.3} dB"
        );
        assert!(
            g_hp_pass.abs() < 0.2,
            "high_pass passband measured {g_hp_pass:.3} dB"
        );

        // 5. Low pass at 2 kHz, Q = 0.707 -> -3.01 dB at 2 kHz, 0 dB at 250 Hz
        let lp_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![EqBandConfig {
                kind: EqBandKind::LowPass,
                freq_hz: 2_000.0,
                q: FRAC_1_SQRT_2,
                gain_db: 0.0,
            }],
            envelope: None,
        }));
        let g_lp_fc = measure_steady_gain_db(lp_cfg.clone(), 2_000.0, 60);
        let g_lp_pass = measure_steady_gain_db(lp_cfg, 250.0, 60);
        assert!(
            (g_lp_fc - (-3.01)).abs() < 0.2,
            "low_pass -3.01 dB at fc measured {g_lp_fc:.3} dB"
        );
        assert!(
            g_lp_pass.abs() < 0.2,
            "low_pass passband measured {g_lp_pass:.3} dB"
        );
    }

    #[test]
    fn envelope_peak_and_rms_shaping_and_worst_case_ceiling_invariance() {
        // 1. Soft peak shaper reduces sustained +6 dB boosted sine cleanly toward peak_threshold_cdb.
        let peak_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 1_000.0,
                q: 1.0,
                gain_db: 6.0,
            }],
            envelope: Some(EnvelopeConfig {
                peak_threshold_cdb: -3300, // -33 dBFS (< -30 dBFS hard ceiling)
                attack_ms: 1,
                release_ms: 100,
                rms_target_cdb: -3000, // higher than peak threshold so only peak acts
                rms_window_ms: 5_000,
            }),
        }));
        let mut lim = SpeakerLimiter::new(peak_cfg.clone()).expect("limiter");
        let n = peak_cfg.block_samples();
        let mut in_buf = vec![0i32; n];
        let mut out_buf = vec![0i32; n];
        let peak_thr_samples = max_sample_for_cdb(-3300);
        let hard_max = max_sample_for_cdb(-3000);

        let mut settled_peak = 0_u32;
        for blk in 0..40_u64 {
            fill_sine(&mut in_buf, 2, 48_000, 1_000.0, 1.0, blk * 256);
            let b = lim.process_block(&in_buf, &mut out_buf).expect("block");
            assert!(b.peak_abs() <= hard_max);
            if blk >= 20 {
                settled_peak = settled_peak.max(b.peak_abs());
            }
        }
        // Soft peak limiter should hold settled peaks well below hard ceiling and near -33 dBFS.
        assert!(
            u64::from(settled_peak) < (u64::from(hard_max) * 85) / 100,
            "soft peak limiter should pull peak well below hard ceiling: {settled_peak} vs {hard_max}"
        );
        assert!(
            u64::from(settled_peak) <= (u64::from(peak_thr_samples) * 112) / 100,
            "settled peak {settled_peak} should stay near threshold {peak_thr_samples}"
        );

        // 2. Slow RMS leveler pulls sustained full-scale sine down toward rms_target_cdb
        //    and never boosts a quiet signal above unity.
        let rms_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![],
            envelope: Some(EnvelopeConfig {
                peak_threshold_cdb: -3000,
                attack_ms: 5,
                release_ms: 100,
                rms_target_cdb: -3800, // -38 dBFS target (full-scale sine post-ceiling is -33.01 dBFS RMS)
                rms_window_ms: 500,
            }),
        }));
        let mut lim_rms = SpeakerLimiter::new(rms_cfg.clone()).expect("limiter");
        // Run ~4 seconds (750 blocks = 8 * rms_window_ms) to settle.
        for blk in 0..750_u64 {
            fill_sine(&mut in_buf, 2, 48_000, 1_000.0, 1.0, blk * 256);
            lim_rms.process_block(&in_buf, &mut out_buf).expect("rms");
        }
        let mut sum_sq = 0.0_f64;
        for blk in 750..780_u64 {
            fill_sine(&mut in_buf, 2, 48_000, 1_000.0, 1.0, blk * 256);
            lim_rms.process_block(&in_buf, &mut out_buf).expect("rms");
            for &o in &out_buf {
                let s = f64::from(o) / f64::from(i32::MAX);
                sum_sq += s * s;
            }
        }
        let out_rms = (sum_sq / (30 * n) as f64).sqrt();
        let out_rms_db = 20.0 * out_rms.log10();
        assert!(
            (out_rms_db - (-38.0)).abs() < 0.25,
            "settled RMS {out_rms_db:.3} dBFS expected ~-38.00 dBFS"
        );

        // Quiet signal (-60 dBFS post-ceiling) must NOT be boosted (attenuation only).
        let quiet_gain = measure_steady_gain_db(rms_cfg, 1_000.0, 30);
        assert!(
            quiet_gain.abs() < 0.1,
            "envelope must not boost quiet signals; got {quiet_gain:.3} dB"
        );

        // 3. Stereo linking: loud signal on L only must attenuate R identically.
        let link_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![],
            envelope: Some(EnvelopeConfig {
                peak_threshold_cdb: -3600,
                attack_ms: 1,
                release_ms: 100,
                rms_target_cdb: -3600,
                rms_window_ms: 500,
            }),
        }));
        let mut lim_link = SpeakerLimiter::new(link_cfg).expect("limiter");
        let mut last_r_peak = 0_u32;
        let expected_unattenuated_r = (0.05 * cdb_to_linear(-3000) * f64::from(i32::MAX)) as u32;
        for blk in 0..40_u64 {
            for f in 0..256 {
                let phase = 2.0 * PI * 1_000.0 * (blk * 256 + f as u64) as f64 / 48_000.0;
                in_buf[2 * f] = (phase.sin() * f64::from(i32::MAX)) as i32; // L full scale
                in_buf[2 * f + 1] = (phase.sin() * 0.05 * f64::from(i32::MAX)) as i32; // R -26 dBFS
            }
            lim_link.process_block(&in_buf, &mut out_buf).expect("link");
            if blk == 39 {
                for f in 0..256 {
                    last_r_peak = last_r_peak.max(out_buf[2 * f + 1].unsigned_abs());
                }
            }
        }
        assert!(
            u64::from(last_r_peak) < (u64::from(expected_unattenuated_r) * 75) / 100,
            "stereo-linked gain should attenuate R with L: r_peak={last_r_peak} vs unattenuated={expected_unattenuated_r}"
        );

        // 4. Worst-case +12 dB resonant EQ (high Q = 20) + full-scale impulse & sine STILL
        //    strictly obeys Stage 1 hard ceiling |s| <= max_sample (zero CeilingViolation).
        let extreme_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: Some(120),
            eq: vec![
                EqBandConfig {
                    kind: EqBandKind::Peaking,
                    freq_hz: 1_000.0,
                    q: 20.0,
                    gain_db: 12.0,
                },
                EqBandConfig {
                    kind: EqBandKind::Peaking,
                    freq_hz: 1_000.0,
                    q: 20.0,
                    gain_db: 12.0,
                },
                EqBandConfig {
                    kind: EqBandKind::LowShelf,
                    freq_hz: 300.0,
                    q: 2.0,
                    gain_db: 12.0,
                },
                EqBandConfig {
                    kind: EqBandKind::HighShelf,
                    freq_hz: 4_000.0,
                    q: 2.0,
                    gain_db: 12.0,
                },
            ],
            envelope: Some(EnvelopeConfig {
                peak_threshold_cdb: -3000,
                attack_ms: 50,
                release_ms: 10,
                rms_target_cdb: -3000,
                rms_window_ms: 30_000,
            }),
        }));
        let mut lim_ext = SpeakerLimiter::new(extreme_cfg).expect("extreme limiter");
        for &imp in &[i32::MAX, i32::MIN] {
            in_buf.fill(0);
            in_buf[0] = imp;
            in_buf[1] = imp;
            let b = lim_ext
                .process_block(&in_buf, &mut out_buf)
                .expect("impulse must never violate ceiling");
            assert!(b.peak_abs() <= hard_max);
            assert!(out_buf.iter().all(|&s| s.unsigned_abs() <= hard_max));
        }
        for blk in 0..40_u64 {
            fill_sine(&mut in_buf, 2, 48_000, 1_000.0, 1.0, blk * 256);
            let b = lim_ext
                .process_block(&in_buf, &mut out_buf)
                .expect("resonant sine must never violate ceiling");
            assert!(b.peak_abs() <= hard_max);
            assert!(out_buf.iter().all(|&s| s.unsigned_abs() <= hard_max));
        }
    }

    #[test]
    fn reset_clears_all_filter_and_envelope_memory_on_explicit_silence_and_non_finite() {
        let cfg = base_cfg(Some(full_dsp_cfg()));
        let n = cfg.block_samples();
        let mut in_buf = vec![0i32; n];
        let mut out_a = vec![0i32; n];
        let mut out_b = vec![0i32; n];

        // 1. Explicit reset() produces identical output to a freshly constructed limiter.
        let mut warmed = SpeakerLimiter::new(cfg.clone()).expect("warmed");
        let mut fresh = SpeakerLimiter::new(cfg.clone()).expect("fresh");
        for blk in 0..30_u64 {
            fill_sine(&mut in_buf, 2, 48_000, 1_000.0, 1.0, blk * 256);
            warmed.process_block(&in_buf, &mut out_a).expect("warm");
        }
        assert!(warmed.envelope.as_ref().unwrap().peak_env > 0.0);
        assert!(warmed.envelope.as_ref().unwrap().rms_ms[0] > 0.0);

        warmed.reset();
        assert_eq!(warmed.envelope.as_ref().unwrap().peak_env, 0.0);
        assert_eq!(warmed.envelope.as_ref().unwrap().rms_ms, [0.0; MAX_CHANNELS]);
        fill_sine(&mut in_buf, 2, 48_000, 440.0, 0.9, 0);
        warmed.process_block(&in_buf, &mut out_a).expect("after reset");
        fresh.process_block(&in_buf, &mut out_b).expect("fresh");
        assert_eq!(out_a, out_b, "reset() must match fresh limiter bit-for-bit");

        // 2. Silence release resets all filter & envelope states.
        let mut sil = SpeakerLimiter::new(cfg.clone()).expect("sil");
        for blk in 0..20_u64 {
            fill_sine(&mut in_buf, 2, 48_000, 1_000.0, 1.0, blk * 256);
            sil.process_block(&in_buf, &mut out_a).expect("warm sil");
        }
        in_buf.fill(0);
        for blk in 0..94 {
            let b = sil.process_block(&in_buf, &mut out_a).expect("silence");
            assert_eq!(b.should_release_for_silence(), blk == 93);
        }
        assert_eq!(sil.envelope.as_ref().unwrap().peak_env, 0.0);
        assert_eq!(sil.envelope.as_ref().unwrap().rms_ms, [0.0; MAX_CHANNELS]);
        for ch in 0..2 {
            assert_eq!(sil.hp_stage1[ch].z1, 0.0);
            assert_eq!(sil.hp_stage1[ch].z2, 0.0);
            assert_eq!(sil.hp_stage2.as_ref().unwrap()[ch].z1, 0.0);
            assert_eq!(sil.hp_stage2.as_ref().unwrap()[ch].z2, 0.0);
            for band in &sil.eq_bands[ch][..sil.eq_len] {
                assert_eq!(band.z1, 0.0);
                assert_eq!(band.z2, 0.0);
            }
        }
        let mut fresh2 = SpeakerLimiter::new(cfg.clone()).expect("fresh2");
        fill_sine(&mut in_buf, 2, 48_000, 750.0, 0.8, 0);
        sil.process_block(&in_buf, &mut out_a).expect("post-silence");
        fresh2.process_block(&in_buf, &mut out_b).expect("fresh2");
        assert_eq!(
            out_a, out_b,
            "silence release must reset all DSP state identically to fresh"
        );

        // 3. Non-finite intermediate state in any stage resets ALL states and zeroes that frame.
        type Corruptor = (&'static str, fn(&mut SpeakerLimiter));
        let corruptors: &[Corruptor] = &[
            ("hp_stage1 NaN", |l| l.hp_stage1[0].z1 = f64::NAN),
            ("hp_stage2 Inf", |l| l.hp_stage2.as_mut().unwrap()[1].z2 = f64::INFINITY),
            ("eq_bands NaN", |l| l.eq_bands[0][1].z1 = f64::NAN),
            ("envelope peak_env NaN", |l| l.envelope.as_mut().unwrap().peak_env = f64::NAN),
            ("envelope rms_ms Inf", |l| l.envelope.as_mut().unwrap().rms_ms[1] = f64::INFINITY),
        ];

        for &(label, corrupt) in corruptors {
            let mut lim = SpeakerLimiter::new(cfg.clone()).expect("corrupt test");
            fill_sine(&mut in_buf, 2, 48_000, 1_000.0, 0.8, 0);
            lim.process_block(&in_buf, &mut out_a).expect("prime");

            corrupt(&mut lim);
            in_buf.fill(0);
            in_buf[0] = i32::MAX / 2;
            in_buf[1] = i32::MAX / 2;
            lim.process_block(&in_buf, &mut out_a)
                .unwrap_or_else(|e| panic!("{label}: unexpected error {e}"));
            // Frame 0 hit the non-finite state -> must output 0 and reset everything!
            assert_eq!(out_a[0], 0, "{label}: frame 0 L must be zeroed");
            assert_eq!(out_a[1], 0, "{label}: frame 0 R must be zeroed");
            assert!(lim.envelope.as_ref().unwrap().peak_env.is_finite());
            assert!(lim.envelope.as_ref().unwrap().rms_ms.iter().all(|v| v.is_finite()));
            for ch in 0..2 {
                assert!(lim.hp_stage1[ch].z1.is_finite() && lim.hp_stage1[ch].z2.is_finite());
                let hp2 = lim.hp_stage2.as_ref().unwrap();
                assert!(hp2[ch].z1.is_finite() && hp2[ch].z2.is_finite());
                for band in &lim.eq_bands[ch][..lim.eq_len] {
                    assert!(band.z1.is_finite() && band.z2.is_finite());
                }
            }
        }
    }

    #[test]
    fn dsp_validation_fails_closed_on_every_invalid_parameter() {
        // Excursion HP out of range
        for bad_hp in [0, 19, 501, 24_000] {
            let cfg = base_cfg(Some(DspConfig {
                excursion_hp_hz: Some(bad_hp),
                eq: vec![],
                envelope: None,
            }));
            assert!(cfg.validate().is_err(), "must reject excursion_hp_hz={bad_hp}");
        }

        // > MAX_EQ_BANDS (9 bands)
        let valid_band = EqBandConfig {
            kind: EqBandKind::Peaking,
            freq_hz: 1_000.0,
            q: 1.0,
            gain_db: 0.0,
        };
        assert!(base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![valid_band; MAX_EQ_BANDS],
            envelope: None,
        }))
        .validate()
        .is_ok());
        assert!(base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![valid_band; MAX_EQ_BANDS + 1],
            envelope: None,
        }))
        .validate()
        .is_err());

        // Invalid EQ bands (freq, Q, gain, NaN/Inf, non-zero gain on HP/LP)
        let bad_bands = [
            EqBandConfig { freq_hz: 9.99, ..valid_band },
            EqBandConfig { freq_hz: 48_000.0 * 0.45 + 0.1, ..valid_band },
            EqBandConfig { freq_hz: f64::NAN, ..valid_band },
            EqBandConfig { freq_hz: f64::INFINITY, ..valid_band },
            EqBandConfig { q: 0.09, ..valid_band },
            EqBandConfig { q: 20.01, ..valid_band },
            EqBandConfig { q: f64::NAN, ..valid_band },
            EqBandConfig { gain_db: -18.01, ..valid_band },
            EqBandConfig { gain_db: 12.01, ..valid_band },
            EqBandConfig { gain_db: f64::NEG_INFINITY, ..valid_band },
            EqBandConfig { kind: EqBandKind::HighPass, gain_db: 1.0, ..valid_band },
            EqBandConfig { kind: EqBandKind::LowPass, gain_db: -1.0, ..valid_band },
        ];
        for bad in bad_bands {
            let cfg = base_cfg(Some(DspConfig {
                excursion_hp_hz: None,
                eq: vec![bad],
                envelope: None,
            }));
            assert!(cfg.validate().is_err(), "must reject bad band {bad:?}");
        }

        // Invalid envelope configs
        let valid_env = EnvelopeConfig {
            peak_threshold_cdb: -3100,
            attack_ms: 2,
            release_ms: 80,
            rms_target_cdb: -3400,
            rms_window_ms: 3_000,
        };
        assert!(base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![],
            envelope: Some(valid_env),
        }))
        .validate()
        .is_ok());

        let bad_envs = [
            EnvelopeConfig { peak_threshold_cdb: -2999, ..valid_env }, // > ceiling_cdb (-3000)
            EnvelopeConfig { peak_threshold_cdb: MIN_CEILING_CDB - 1, ..valid_env },
            EnvelopeConfig { rms_target_cdb: -2999, ..valid_env }, // > ceiling_cdb (-3000)
            EnvelopeConfig { rms_target_cdb: MIN_CEILING_CDB - 1, ..valid_env },
            EnvelopeConfig { attack_ms: 0, ..valid_env },
            EnvelopeConfig { attack_ms: 51, ..valid_env },
            EnvelopeConfig { release_ms: 9, ..valid_env },
            EnvelopeConfig { release_ms: 1_001, ..valid_env },
            EnvelopeConfig { rms_window_ms: 499, ..valid_env },
            EnvelopeConfig { rms_window_ms: 30_001, ..valid_env },
        ];
        for bad in bad_envs {
            let cfg = base_cfg(Some(DspConfig {
                excursion_hp_hz: None,
                eq: vec![],
                envelope: Some(bad),
            }));
            assert!(cfg.validate().is_err(), "must reject bad env {bad:?}");
        }

        // Unstable biquad poles rejected by BiquadCoeffs::validate()
        for bad_bq in [
            BiquadCoeffs { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 1.0 },
            BiquadCoeffs { b0: 1.0, b1: 0.0, b2: 0.0, a1: -2.0, a2: 0.99999999999 },
            BiquadCoeffs { b0: 1.0, b1: 0.0, b2: 0.0, a1: 2.1, a2: 0.5 },
            BiquadCoeffs { b0: 1.0e7, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0 },
        ] {
            assert!(bad_bq.validate().is_err(), "must reject unstable biquad {bad_bq:?}");
        }
    }
}
