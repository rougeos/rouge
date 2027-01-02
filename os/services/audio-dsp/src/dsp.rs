// SPDX-License-Identifier: GPL-3.0-only
//! Optional Phase 2 acoustic DSP shaping chain (`T600`).
//!
//! Provides bounded acoustic shaping stages (zero heap allocations on every
//! successful `process_block` call) run after the unconditional Stage 1 DC blocker
//! and strictly before the Stage 1 fixed ceiling scaling, hard
//! `[-max_sample, +max_sample]` clamp, and post-block
//! [`LimiterError::CeilingViolation`] verifier in [`crate::limiter`]:
//! - Optional 4th-order Linkwitz-Riley excursion high-pass (`excursion_hp_hz`)
//! - Up to `MAX_EQ_BANDS` (8) Audio EQ Cookbook parametric `f64` biquad bands
//! - Optional stereo-linked peak follower with a hard knee + slow RMS leveler
//!   (exponential time constant `rms_window_ms`, attenuation-only)
//!
//! Safety boundary: ONLY the Stage 1 hard ceiling clamp and post-block ceiling check
//! in [`crate::limiter`] carry the speaker safety claim; this module provides acoustic
//! shaping only.

use std::f64::consts::PI;

use crate::limiter::{
    cdb_to_linear, BiquadCoeffs, BiquadState, LimiterError, MAX_CHANNELS, MAX_SAMPLE_RATE_HZ,
    MIN_CEILING_CDB, MIN_SAMPLE_RATE_HZ, SUBNORMAL_FLOOR,
};

pub const MAX_EQ_BANDS: usize = 8;
pub const MIN_EXCURSION_HP_HZ: u32 = 20;
pub const MAX_EXCURSION_HP_HZ: u32 = 500;
pub const MIN_EQ_FREQ_HZ: f64 = 10.0;
pub const MAX_EQ_FREQ_SAMPLE_RATE_RATIO: f64 = 0.45;
pub const MIN_EQ_Q: f64 = 0.1;
pub const MAX_EQ_Q: f64 = 20.0;
pub const MAX_SHELF_PASS_Q: f64 = 1.0;
pub const MIN_EQ_GAIN_DB: f64 = -18.0;
pub const MAX_EQ_GAIN_DB: f64 = 12.0;
pub const MAX_TOTAL_POSITIVE_GAIN_DB: f64 = 12.0;
pub const MIN_ENVELOPE_ATTACK_MS: u32 = 1;
pub const MAX_ENVELOPE_ATTACK_MS: u32 = 50;
pub const MIN_ENVELOPE_RELEASE_MS: u32 = 10;
pub const MAX_ENVELOPE_RELEASE_MS: u32 = 1_000;
pub const MIN_RMS_WINDOW_MS: u32 = 500;
pub const MAX_RMS_WINDOW_MS: u32 = 30_000;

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

    /// Maximum allowed Q factor for this filter kind.
    #[must_use]
    pub const fn max_q(self) -> f64 {
        match self {
            Self::Peaking => MAX_EQ_Q,
            Self::LowShelf | Self::HighShelf | Self::HighPass | Self::LowPass => MAX_SHELF_PASS_Q,
        }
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
        let max_freq = f64::from(sample_rate_hz) * MAX_EQ_FREQ_SAMPLE_RATE_RATIO;
        if !self.freq_hz.is_finite() || !(MIN_EQ_FREQ_HZ..=max_freq).contains(&self.freq_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "eq freq_hz {} outside {MIN_EQ_FREQ_HZ}..={max_freq}",
                self.freq_hz
            )));
        }
        let max_q = self.kind.max_q();
        if !self.q.is_finite() || !(MIN_EQ_Q..=max_q).contains(&self.q) {
            return Err(LimiterError::InvalidConfig(format!(
                "eq q {} outside {MIN_EQ_Q}..={max_q} for {:?}",
                self.q, self.kind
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

/// Design an Audio EQ Cookbook biquad section from an [`EqBandConfig`],
/// validating both parameter ranges and pole stability (`BiquadCoeffs::validate`).
pub fn design_eq_biquad(
    sample_rate_hz: u32,
    band: &EqBandConfig,
) -> Result<BiquadCoeffs, LimiterError> {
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
    let coeffs = BiquadCoeffs {
        b0: b0 / a0,
        b1: b1 / a0,
        b2: b2 / a0,
        a1: a1 / a0,
        a2: a2 / a0,
    };
    coeffs.validate()?;
    Ok(coeffs)
}

/// Optional stereo-linked peak follower (with a hard knee) + slow RMS leveler
/// parameters.
///
/// Both `peak_threshold_cdb` and `rms_target_cdb` are specified in output dBFS
/// (the same reference frame as `ceiling_cdb`) and must satisfy
/// `MIN_CEILING_CDB <= rms_target_cdb <= peak_threshold_cdb <= ceiling_cdb`.
/// `rms_window_ms` is the exponential time constant of the leaky mean-square
/// integrator. The envelope shaper measures the output-scaled level
/// (`sample * gain_lin`) and applies attenuation-only gain in `(0.0, 1.0]`
/// before Stage 1's final ceiling scaling and hard clamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvelopeConfig {
    pub peak_threshold_cdb: i32,
    pub attack_ms: u32,
    pub release_ms: u32,
    pub rms_target_cdb: i32,
    /// Exponential time constant (ms) for the leaky mean-square RMS estimator.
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
        if self.attack_ms > self.release_ms {
            return Err(LimiterError::InvalidConfig(format!(
                "envelope attack_ms {} exceeds release_ms {}",
                self.attack_ms, self.release_ms
            )));
        }
        if !(MIN_CEILING_CDB..=ceiling_cdb).contains(&self.rms_target_cdb) {
            return Err(LimiterError::InvalidConfig(format!(
                "envelope rms_target_cdb {} outside {MIN_CEILING_CDB}..={ceiling_cdb}",
                self.rms_target_cdb
            )));
        }
        if self.rms_target_cdb > self.peak_threshold_cdb {
            return Err(LimiterError::InvalidConfig(format!(
                "envelope rms_target_cdb {} exceeds peak_threshold_cdb {}",
                self.rms_target_cdb, self.peak_threshold_cdb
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
/// Every section is strictly validated at load; invalid or empty configurations
/// fail closed. Acoustic shaping runs after the unconditional Stage 1 DC blocker
/// and strictly before Stage 1's fixed ceiling scaling, hard clamp, and post-block
/// verifier.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DspConfig {
    /// Optional 4th-order Linkwitz-Riley excursion high-pass cutoff in Hz
    /// (`20..=500`, strictly `< sample_rate_hz / 2`), implemented as two cascaded
    /// 2nd-order Butterworth high-pass sections (`24 dB/oct`).
    pub excursion_hp_hz: Option<u32>,
    /// Up to `MAX_EQ_BANDS` (8) declarative per-channel parametric biquad bands
    /// whose total positive boost sum is at most `MAX_TOTAL_POSITIVE_GAIN_DB` (12 dB).
    pub eq: Vec<EqBandConfig>,
    /// Optional stereo-linked peak follower (hard knee) + slow RMS leveler
    /// (output-dBFS referenced, strictly `<= ceiling_cdb`, attenuation-only in `(0.0, 1.0]`).
    pub envelope: Option<EnvelopeConfig>,
}

impl DspConfig {
    /// Returns `true` when no Phase 2 shaping stage is enabled.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.excursion_hp_hz.is_none() && self.eq.is_empty() && self.envelope.is_none()
    }

    /// Validate every Phase 2 DSP stage and verify biquad pole stability.
    pub fn validate(&self, sample_rate_hz: u32, ceiling_cdb: i32) -> Result<(), LimiterError> {
        if self.is_empty() {
            return Err(LimiterError::InvalidConfig(
                "dsp config must enable at least one stage (excursion_hp_hz, eq, or envelope)"
                    .into(),
            ));
        }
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
        let mut total_positive_gain_db = 0.0_f64;
        for band in &self.eq {
            let _ = design_eq_biquad(sample_rate_hz, band)?;
            if band.gain_db > 0.0 {
                total_positive_gain_db += band.gain_db;
            }
        }
        if !total_positive_gain_db.is_finite()
            || total_positive_gain_db > MAX_TOTAL_POSITIVE_GAIN_DB
        {
            return Err(LimiterError::InvalidConfig(format!(
                "eq total positive boost {total_positive_gain_db} dB exceeds MAX_TOTAL_POSITIVE_GAIN_DB ({MAX_TOTAL_POSITIVE_GAIN_DB} dB)"
            )));
        }
        if let Some(env) = &self.envelope {
            env.validate(ceiling_cdb)?;
            let gain_lin = cdb_to_linear(ceiling_cdb).clamp(0.0, 1.0);
            let _ = EnvelopeState::new(*env, sample_rate_hz, gain_lin)?;
        }
        Ok(())
    }
}

/// Fixed-size stereo-linked peak follower (with a hard knee) + slow RMS leveler
/// state (exponential time constant `rms_window_ms`).
///
/// Measures output-scaled signal amplitude (`sample * gain_lin`) against output-dBFS
/// thresholds and returns an attenuation-only gain strictly in `(0.0, 1.0]`.
#[derive(Debug, Clone, Copy)]
struct EnvelopeState {
    gain_lin: f64,
    peak_threshold_lin: f64,
    rms_target_lin: f64,
    attack_coeff: f64,
    release_coeff: f64,
    rms_coeff: f64,
    peak_env: f64,
    rms_ms: [f64; MAX_CHANNELS],
}

impl EnvelopeState {
    fn new(cfg: EnvelopeConfig, sample_rate_hz: u32, gain_lin: f64) -> Result<Self, LimiterError> {
        let fs = f64::from(sample_rate_hz);
        let peak_threshold_lin = cdb_to_linear(cfg.peak_threshold_cdb);
        let rms_target_lin = cdb_to_linear(cfg.rms_target_cdb);
        let attack_coeff = 1.0 - (-1.0 / (f64::from(cfg.attack_ms) * 1.0e-3 * fs)).exp();
        let release_coeff = 1.0 - (-1.0 / (f64::from(cfg.release_ms) * 1.0e-3 * fs)).exp();
        let rms_coeff = 1.0 - (-1.0 / (f64::from(cfg.rms_window_ms) * 1.0e-3 * fs)).exp();

        let valid_lin = |v: f64| v.is_finite() && v > 0.0 && v <= 1.0;
        if !valid_lin(gain_lin)
            || !valid_lin(peak_threshold_lin)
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
            gain_lin,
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

    /// Update linked peak and slow RMS followers on the output-scaled level
    /// (`sample * gain_lin`) and return attenuation-only gain in `(0.0, 1.0]`,
    /// or `None` on any non-finite value.
    #[inline]
    fn process_frame(&mut self, frame: &[f64]) -> Option<f64> {
        if !self.peak_env.is_finite() || self.peak_env < 0.0 {
            return None;
        }
        let mut frame_peak = 0.0_f64;
        let mut max_ms = 0.0_f64;
        for (ch, &raw_s) in frame.iter().enumerate() {
            if !raw_s.is_finite() {
                return None;
            }
            let s = raw_s * self.gain_lin;
            if !s.is_finite() {
                return None;
            }
            let s_clean = if s.abs() < SUBNORMAL_FLOOR { 0.0 } else { s };
            let a = s_clean.abs();
            if a > frame_peak {
                frame_peak = a;
            }
            let prev_ms = self.rms_ms[ch];
            if !prev_ms.is_finite() || prev_ms < 0.0 {
                return None;
            }
            let sq = s_clean * s_clean;
            if !sq.is_finite() {
                return None;
            }
            let mut next_ms = prev_ms + self.rms_coeff * (sq - prev_ms);
            if !next_ms.is_finite() || next_ms < 0.0 {
                return None;
            }
            if next_ms < SUBNORMAL_FLOOR {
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
        if self.peak_env < SUBNORMAL_FLOOR {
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

/// Fixed-size Phase 2 acoustic shaping cascade called from
/// [`crate::limiter::SpeakerLimiter::process_block`] (zero heap allocations on
/// every successful call).
#[derive(Debug, Clone)]
pub(crate) struct DspChain {
    excursion_hp: Option<([BiquadState; MAX_CHANNELS], [BiquadState; MAX_CHANNELS])>,
    eq_bands: [[BiquadState; MAX_EQ_BANDS]; MAX_CHANNELS],
    eq_len: usize,
    envelope: Option<EnvelopeState>,
}

impl DspChain {
    pub(crate) fn new(
        dsp: &DspConfig,
        sample_rate_hz: u32,
        ceiling_cdb: i32,
        gain_lin: f64,
    ) -> Result<Self, LimiterError> {
        dsp.validate(sample_rate_hz, ceiling_cdb)?;

        let excursion_hp = match dsp.excursion_hp_hz {
            Some(hp_hz) => {
                let hp = BiquadCoeffs::butterworth_highpass(sample_rate_hz, hp_hz)?;
                Some((
                    [BiquadState::new(hp); MAX_CHANNELS],
                    [BiquadState::new(hp); MAX_CHANNELS],
                ))
            }
            None => None,
        };

        let mut eq_bands = [[BiquadState::new(BiquadCoeffs::identity()); MAX_EQ_BANDS]; MAX_CHANNELS];
        let eq_len = dsp.eq.len();
        for (idx, band) in dsp.eq.iter().enumerate() {
            let coeffs = design_eq_biquad(sample_rate_hz, band)?;
            for ch_bands in &mut eq_bands {
                ch_bands[idx] = BiquadState::new(coeffs);
            }
        }

        let envelope = match dsp.envelope {
            Some(env_cfg) => Some(EnvelopeState::new(env_cfg, sample_rate_hz, gain_lin)?),
            None => None,
        };

        Ok(Self {
            excursion_hp,
            eq_bands,
            eq_len,
            envelope,
        })
    }

    pub(crate) fn reset(&mut self) {
        if let Some((hp1, hp2)) = self.excursion_hp.as_mut() {
            for hp in hp1 {
                hp.reset();
            }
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

    /// Process one multi-channel frame in place. Returns `false` if any intermediate
    /// value is non-finite (caller zeroes output, resets all states, and returns
    /// [`LimiterError::NonFiniteSample`]).
    #[inline]
    pub(crate) fn process_frame(&mut self, frame: &mut [f64]) -> bool {
        for (ch, sample) in frame.iter_mut().enumerate() {
            let mut y = *sample;
            if let Some((hp1, hp2)) = self.excursion_hp.as_mut() {
                y = match hp1[ch].process_checked(y) {
                    Some(v) => v,
                    None => return false,
                };
                y = match hp2[ch].process_checked(y) {
                    Some(v) => v,
                    None => return false,
                };
            }
            for band in &mut self.eq_bands[ch][..self.eq_len] {
                y = match band.process_checked(y) {
                    Some(v) => v,
                    None => return false,
                };
            }
            *sample = y;
        }

        if let Some(env) = self.envelope.as_mut() {
            let Some(g_env) = env.process_frame(frame) else {
                return false;
            };
            for sample in frame.iter_mut() {
                *sample *= g_env;
                if !sample.is_finite() {
                    return false;
                }
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_1_SQRT_2;

    use super::*;
    use crate::limiter::{max_sample_for_cdb, LimiterConfig, SpeakerLimiter};

    const FULL_SCALE_IN_F64: f64 = 2_147_483_648.0;

    fn base_cfg(dsp: Option<DspConfig>) -> LimiterConfig {
        LimiterConfig {
            sample_rate_hz: 48_000,
            channels: 2,
            period_frames: 256,
            ceiling_cdb: -3000,
            dc_blocker_hz: 20,
            idle_release_ms: 500,
            dsp,
            protection: None,
            thermal_sense: None,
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

    /// Measure steady-state gain in dB relative to Stage 1's fixed ceiling gain
    /// (`gain_lin`) at a given sine frequency through [`SpeakerLimiter`].
    fn measure_steady_gain_db(cfg: LimiterConfig, freq_hz: f64, settle_blocks: usize) -> f64 {
        let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct limiter");
        let n = cfg.block_samples();
        let mut in_buf = vec![0i32; n];
        let mut out_buf = vec![0i32; n];
        let amp = 0.20;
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
    fn excursion_lr4_highpass_frequency_response_and_dc_rejection() {
        let dsp_only = DspConfig {
            excursion_hp_hz: Some(120),
            eq: vec![],
            envelope: None,
        };

        let measure_chain_db = |freq_hz: f64, settle_frames: usize| -> f64 {
            let mut chain = DspChain::new(&dsp_only, 48_000, -3000, cdb_to_linear(-3000)).unwrap();
            let omega = 2.0 * PI * freq_hz / 48_000.0;
            for idx in 0..settle_frames {
                let s = (omega * idx as f64).sin();
                let mut frame = [s, s];
                assert!(chain.process_frame(&mut frame));
            }
            let measure_frames = 10_240;
            let mut sum_in = 0.0;
            let mut sum_out = 0.0;
            for idx in settle_frames..(settle_frames + measure_frames) {
                let s = (omega * idx as f64).sin();
                let mut frame = [s, s];
                assert!(chain.process_frame(&mut frame));
                sum_in += s * s;
                sum_out += frame[0] * frame[0];
            }
            10.0 * (sum_out / sum_in).log10()
        };

        let c_1k = measure_chain_db(1_000.0, 10_240);
        let c_120 = measure_chain_db(120.0, 30_720);
        let c_60 = measure_chain_db(60.0, 40_960);
        let c_30 = measure_chain_db(30.0, 51_200);
        assert!(c_1k.abs() < 0.1, "LR4 1 kHz gain {c_1k:.3} dB");
        assert!((c_120 - (-6.02)).abs() < 0.2, "LR4 120 Hz gain {c_120:.3} dB");
        assert!((c_60 - (-24.61)).abs() < 0.2, "LR4 60 Hz gain {c_60:.3} dB");
        assert!((c_30 - (-48.20)).abs() < 0.2, "LR4 30 Hz gain {c_30:.3} dB");

        let cfg = base_cfg(Some(dsp_only));
        let g_1k = measure_steady_gain_db(cfg.clone(), 1_000.0, 40);
        let g_120 = measure_steady_gain_db(cfg.clone(), 120.0, 120);
        let g_60 = measure_steady_gain_db(cfg.clone(), 60.0, 160);
        let g_30 = measure_steady_gain_db(cfg.clone(), 30.0, 200);

        assert!(g_1k.abs() < 0.1, "cascade 1 kHz gain {g_1k:.3} dB");
        assert!((g_120 - (-6.02)).abs() < 0.2, "cascade 120 Hz gain {g_120:.3} dB");
        assert!((g_60 - (-24.66)).abs() < 0.2, "cascade 60 Hz gain {g_60:.3} dB");
        assert!((g_30 - (-48.98)).abs() < 0.2, "cascade 30 Hz gain {g_30:.3} dB");

        let mut lim = SpeakerLimiter::new(cfg.clone()).expect("limiter");
        let in_dc = vec![i32::MAX; cfg.block_samples()];
        let mut out = vec![0i32; cfg.block_samples()];
        let mut last_peak = u32::MAX;
        for _ in 0..80 {
            let b = lim.process_block(&in_dc, &mut out).expect("dc");
            last_peak = b.peak_abs();
        }
        assert_eq!(last_peak, 0, "DC blocker + LR4 HP must decay constant DC to 0");
    }

    #[test]
    fn eq_bands_accuracy_within_0_2_db_for_all_five_kinds() {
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
        assert!((g_peak_center - 6.0).abs() < 0.2, "peaking +6 dB measured {g_peak_center:.3} dB");
        assert!(g_peak_far.abs() < 0.2, "peaking far-band measured {g_peak_far:.3} dB");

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
        assert!((g_ls_low - (-6.0)).abs() < 0.2, "low_shelf -6 dB at 100 Hz measured {g_ls_low:.3} dB");
        assert!(g_ls_high.abs() < 0.2, "low_shelf passband at 6 kHz measured {g_ls_high:.3} dB");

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
        assert!(g_hs_low.abs() < 0.2, "high_shelf passband at 300 Hz measured {g_hs_low:.3} dB");
        assert!((g_hs_high - 5.0).abs() < 0.2, "high_shelf +5 dB at 12 kHz measured {g_hs_high:.3} dB");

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
        assert!((g_hp_fc - (-3.01)).abs() < 0.2, "high_pass -3.01 dB at fc measured {g_hp_fc:.3} dB");
        assert!(g_hp_pass.abs() < 0.2, "high_pass passband measured {g_hp_pass:.3} dB");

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
        assert!((g_lp_fc - (-3.01)).abs() < 0.2, "low_pass -3.01 dB at fc measured {g_lp_fc:.3} dB");
        assert!(g_lp_pass.abs() < 0.2, "low_pass passband measured {g_lp_pass:.3} dB");
    }

    #[test]
    fn envelope_peak_and_rms_shaping_and_worst_case_ceiling_invariance() {
        // 1. Peak follower (hard knee) reduces sustained +6 dB boosted sine cleanly toward peak_threshold_cdb.
        let peak_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 1_000.0,
                q: 1.0,
                gain_db: 6.0,
            }],
            envelope: Some(EnvelopeConfig {
                peak_threshold_cdb: -3300,
                attack_ms: 1,
                release_ms: 100,
                rms_target_cdb: -3300,
                rms_window_ms: 30_000,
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
        assert!(
            u64::from(settled_peak) < (u64::from(hard_max) * 85) / 100,
            "peak follower should pull peak well below hard ceiling: {settled_peak} vs {hard_max}"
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
                rms_target_cdb: -3800,
                rms_window_ms: 500,
            }),
        }));
        let mut lim_rms = SpeakerLimiter::new(rms_cfg.clone()).expect("limiter");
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
                in_buf[2 * f] = (phase.sin() * f64::from(i32::MAX)) as i32;
                in_buf[2 * f + 1] = (phase.sin() * 0.05 * f64::from(i32::MAX)) as i32;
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

        // 4. Worst-case allowed +12 dB resonant EQ (Q = 20) + full-scale impulse & sine STILL
        //    strictly obeys Stage 1 hard ceiling |s| <= max_sample (zero CeilingViolation).
        let extreme_cfg = base_cfg(Some(DspConfig {
            excursion_hp_hz: Some(120),
            eq: vec![EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 1_000.0,
                q: 20.0,
                gain_db: 12.0,
            }],
            envelope: Some(EnvelopeConfig {
                peak_threshold_cdb: -3000,
                attack_ms: 50,
                release_ms: 50,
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
            assert!(b.samples().iter().all(|&s| s.unsigned_abs() <= hard_max));
        }
        for blk in 0..40_u64 {
            fill_sine(&mut in_buf, 2, 48_000, 1_000.0, 1.0, blk * 256);
            let b = lim_ext
                .process_block(&in_buf, &mut out_buf)
                .expect("resonant sine must never violate ceiling");
            assert!(b.peak_abs() <= hard_max);
            assert!(b.samples().iter().all(|&s| s.unsigned_abs() <= hard_max));
        }
    }

    #[test]
    fn reset_clears_all_filter_and_envelope_memory_and_non_finite_fails_closed() {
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
        let env_warm = warmed.dsp_mut_for_test().unwrap().envelope.as_ref().unwrap();
        assert!(env_warm.peak_env > 0.0);
        assert!(env_warm.rms_ms[0] > 0.0);

        warmed.reset();
        {
            let dsp = warmed.dsp_mut_for_test().unwrap();
            assert_eq!(dsp.envelope.as_ref().unwrap().peak_env, 0.0);
            assert_eq!(dsp.envelope.as_ref().unwrap().rms_ms, [0.0; MAX_CHANNELS]);
        }
        fill_sine(&mut in_buf, 2, 48_000, 440.0, 0.9, 0);
        warmed.process_block(&in_buf, &mut out_a).expect("after reset");
        fresh.process_block(&in_buf, &mut out_b).expect("fresh");
        assert_eq!(out_a, out_b, "reset() must match fresh limiter bit-for-bit");

        // 2. Silence release resets BOTH DC blockers and all DspChain filter & envelope states.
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
        for ch in 0..2 {
            let dc = &sil.dc_blockers_mut_for_test()[ch];
            assert_eq!(dc.z1, 0.0);
            assert_eq!(dc.z2, 0.0);
        }
        {
            let dsp = sil.dsp_mut_for_test().unwrap();
            assert_eq!(dsp.envelope.as_ref().unwrap().peak_env, 0.0);
            assert_eq!(dsp.envelope.as_ref().unwrap().rms_ms, [0.0; MAX_CHANNELS]);
            let (hp1, hp2) = dsp.excursion_hp.as_ref().unwrap();
            for ch in 0..2 {
                assert_eq!(hp1[ch].z1, 0.0);
                assert_eq!(hp1[ch].z2, 0.0);
                assert_eq!(hp2[ch].z1, 0.0);
                assert_eq!(hp2[ch].z2, 0.0);
                for band in &dsp.eq_bands[ch][..dsp.eq_len] {
                    assert_eq!(band.z1, 0.0);
                    assert_eq!(band.z2, 0.0);
                }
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

        // 3. Non-finite intermediate state in DC blocker or ANY DspChain stage fails closed:
        //    zeroes the ENTIRE output buffer, resets ALL states, and returns NonFiniteSample.
        type Corruptor = (&'static str, fn(&mut SpeakerLimiter));
        let corruptors: &[Corruptor] = &[
            ("dc_blocker NaN", |l| l.dc_blockers_mut_for_test()[0].z1 = f64::NAN),
            ("excursion hp1 NaN", |l| {
                l.dsp_mut_for_test().unwrap().excursion_hp.as_mut().unwrap().0[0].z1 = f64::NAN;
            }),
            ("excursion hp2 Inf", |l| {
                l.dsp_mut_for_test().unwrap().excursion_hp.as_mut().unwrap().1[1].z2 = f64::INFINITY;
            }),
            ("eq_bands NaN", |l| {
                l.dsp_mut_for_test().unwrap().eq_bands[0][1].z1 = f64::NAN;
            }),
            ("envelope peak_env NaN", |l| {
                l.dsp_mut_for_test().unwrap().envelope.as_mut().unwrap().peak_env = f64::NAN;
            }),
            ("envelope rms_ms Inf", |l| {
                l.dsp_mut_for_test().unwrap().envelope.as_mut().unwrap().rms_ms[1] = f64::INFINITY;
            }),
        ];

        for &(label, corrupt) in corruptors {
            let mut lim = SpeakerLimiter::new(cfg.clone()).expect("corrupt test");
            fill_sine(&mut in_buf, 2, 48_000, 1_000.0, 0.8, 0);
            lim.process_block(&in_buf, &mut out_a).expect("prime");

            corrupt(&mut lim);
            out_a.fill(12_345);
            let err = lim
                .process_block(&in_buf, &mut out_a)
                .expect_err(&format!("{label}: must return NonFiniteSample error"));
            assert_eq!(
                err,
                LimiterError::NonFiniteSample { frame_index: 0 },
                "{label}: wrong error variant"
            );
            assert!(
                out_a.iter().all(|&s| s == 0),
                "{label}: entire output buffer must be zeroed"
            );
            for ch in 0..2 {
                let dc = &lim.dc_blockers_mut_for_test()[ch];
                assert_eq!(dc.z1, 0.0, "{label}: dc z1 not reset");
                assert_eq!(dc.z2, 0.0, "{label}: dc z2 not reset");
            }
            {
                let dsp = lim.dsp_mut_for_test().unwrap();
                assert_eq!(dsp.envelope.as_ref().unwrap().peak_env, 0.0);
                assert_eq!(dsp.envelope.as_ref().unwrap().rms_ms, [0.0; MAX_CHANNELS]);
                let (hp1, hp2) = dsp.excursion_hp.as_ref().unwrap();
                for ch in 0..2 {
                    assert_eq!(hp1[ch].z1, 0.0);
                    assert_eq!(hp1[ch].z2, 0.0);
                    assert_eq!(hp2[ch].z1, 0.0);
                    assert_eq!(hp2[ch].z2, 0.0);
                    for band in &dsp.eq_bands[ch][..dsp.eq_len] {
                        assert_eq!(band.z1, 0.0);
                        assert_eq!(band.z2, 0.0);
                    }
                }
            }
            // Subsequent block recovers cleanly and matches fresh limiter.
            let mut fresh_after = SpeakerLimiter::new(cfg.clone()).expect("fresh");
            lim.process_block(&in_buf, &mut out_a).expect("recover");
            fresh_after.process_block(&in_buf, &mut out_b).expect("fresh");
            assert_eq!(out_a, out_b, "{label}: recovery must match fresh limiter");
        }
    }

    #[test]
    fn dsp_validation_fails_closed_on_every_invalid_parameter() {
        // Empty DspConfig refused.
        assert!(base_cfg(Some(DspConfig::default())).validate().is_err());

        for bad_hp in [0, 19, 501, 24_000] {
            let cfg = base_cfg(Some(DspConfig {
                excursion_hp_hz: Some(bad_hp),
                eq: vec![],
                envelope: None,
            }));
            assert!(cfg.validate().is_err(), "must reject excursion_hp_hz={bad_hp}");
        }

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

        // Peaking allows Q up to 20.0 (narrow cuts/peaks); shelves & HP/LP cap Q at 1.0.
        assert!(base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 1_000.0,
                q: 20.0,
                gain_db: -12.0,
            }],
            envelope: None,
        }))
        .validate()
        .is_ok());

        for kind in [
            EqBandKind::LowShelf,
            EqBandKind::HighShelf,
            EqBandKind::HighPass,
            EqBandKind::LowPass,
        ] {
            assert!(
                base_cfg(Some(DspConfig {
                    excursion_hp_hz: None,
                    eq: vec![EqBandConfig {
                        kind,
                        freq_hz: 1_000.0,
                        q: 1.0,
                        gain_db: 0.0,
                    }],
                    envelope: None,
                }))
                .validate()
                .is_ok(),
                "{kind:?} must accept q=1.0"
            );
            for bad_q in [1.01, 20.0] {
                assert!(
                    base_cfg(Some(DspConfig {
                        excursion_hp_hz: None,
                        eq: vec![EqBandConfig {
                            kind,
                            freq_hz: 1_000.0,
                            q: bad_q,
                            gain_db: 0.0,
                        }],
                        envelope: None,
                    }))
                    .validate()
                    .is_err(),
                    "{kind:?} must reject q={bad_q}"
                );
            }
        }

        // Total positive boost across all EQ bands capped at +12.0 dB (cuts do not offset).
        assert!(base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![
                EqBandConfig { kind: EqBandKind::Peaking, freq_hz: 500.0, q: 1.0, gain_db: 6.0 },
                EqBandConfig { kind: EqBandKind::Peaking, freq_hz: 2_000.0, q: 1.0, gain_db: 6.0 },
                EqBandConfig { kind: EqBandKind::Peaking, freq_hz: 1_000.0, q: 2.0, gain_db: -10.0 },
            ],
            envelope: None,
        }))
        .validate()
        .is_ok());
        assert!(base_cfg(Some(DspConfig {
            excursion_hp_hz: None,
            eq: vec![
                EqBandConfig { kind: EqBandKind::Peaking, freq_hz: 500.0, q: 1.0, gain_db: 7.0 },
                EqBandConfig { kind: EqBandKind::Peaking, freq_hz: 2_000.0, q: 1.0, gain_db: 6.0 },
                EqBandConfig { kind: EqBandKind::Peaking, freq_hz: 1_000.0, q: 2.0, gain_db: -10.0 },
            ],
            envelope: None,
        }))
        .validate()
        .is_err());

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
            EnvelopeConfig { peak_threshold_cdb: -2999, ..valid_env },
            EnvelopeConfig { peak_threshold_cdb: MIN_CEILING_CDB - 1, ..valid_env },
            EnvelopeConfig { rms_target_cdb: -2999, ..valid_env },
            EnvelopeConfig { rms_target_cdb: -3099, ..valid_env }, // > peak_threshold_cdb (-3100)
            EnvelopeConfig { rms_target_cdb: MIN_CEILING_CDB - 1, ..valid_env },
            EnvelopeConfig { attack_ms: 0, ..valid_env },
            EnvelopeConfig { attack_ms: 51, ..valid_env },
            EnvelopeConfig { attack_ms: 20, release_ms: 19, ..valid_env }, // attack_ms > release_ms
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
