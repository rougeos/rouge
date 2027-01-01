// SPDX-License-Identifier: GPL-3.0-only
//! Stage 2a signal-path speaker protection core (`T600`, `T2886`).
//!
//! Pure, zero-crate, zero-heap-allocation-on-audio-path speaker protection
//! compulsory whenever a profile exceeds Stage 1's `-30.00 dBFS` continuous
//! worst-case ceiling (`ceiling_cdb > -3000`), and opt-in at any ceiling:
//!
//! 1. **Persistent hot-start thermal RMS governor**: tracks per-channel output
//!    energy (`max` across channels, never stereo mean), initializes **HOT**
//!    at `rms_target_sq = cdb_to_linear(rms_ceiling_cdb - verifier_headroom_cdb)^2`
//!    (e.g., `89.1%` of the hard thermal cap at `50 cdB` headroom on `j313`) on
//!    process start (so repeated restarts cannot bypass thermal limiting), persists
//!    across silence releases, lease releases, and capture re-prepares, and decays
//!    ONLY with real elapsed monotonic `CLOCK_BOOTTIME` (backward or anomalous
//!    timestamps fail closed as 0 decay; first block grants 0 pre-elapsed cooling).
//! 2. **Split stereo-linked lookahead brickwall peak limiter + post-limiter
//!    excursion cleanup HPF**: fixed-capacity pre-allocated rings (`L1 + L2 =
//!    lookahead_frames`, e.g. 96 frames = 2.0 ms @ 48 kHz) in the order
//!    `Lookahead-1 -> ThermalGovernor -> PostHP2 -> Lookahead-2`. Lookahead-1
//!    smoothly ramps peaks to `ceiling_cdb - verifier_headroom_cdb` so asymmetric
//!    waveforms and +12 dB EQ peaks never hit the emergency hard clamp; the
//!    thermal governor runs before the post-limiter 2nd-order Butterworth high-pass
//!    filter at `excursion_hp_hz` so all slow thermal gain modulation and fast
//!    Lookahead-1 gain modulation are stripped of DC and sub-HP products before
//!    Lookahead-2 absorbs any phase-dispersion overshoots. Zeroed completely on
//!    every `reset()` (zero-replay invariant) and tracks `oldest_frame_t_capture_ns`
//!    (`R1`/`R2`).
//! 3. **Independent integer-sample output safety verifier**: computes peak,
//!    per-channel continuous thermal RMS (with its own independent hot-start
//!    boottime-decayed energy state initialized at `rms_target_sq`), an
//!    LR4-weighted low-pass RMS check at `excursion_hp_hz` (`-6.02 dB` at
//!    crossover, `-24 dB/oct` rolloff above crossover), and an independent leaky
//!    DC mean anew from the final quantized `i32` output samples before any
//!    [`crate::limiter::ProcessedBlock`] borrow-checked verified output token is
//!    issued. Any violation zeroes the output buffer and fails closed.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use crate::limiter::{
    cdb_to_linear, max_sample_for_cdb, BiquadCoeffs, BiquadState, LimiterError, MAX_CHANNELS,
    MAX_SAMPLE_RATE_HZ, MIN_CEILING_CDB, MIN_SAMPLE_RATE_HZ, SILENCE_THRESHOLD_LSB,
    SUBNORMAL_FLOOR,
};
use crate::thermal_sense::{
    SenseElectricalFault, Stage2bRmsDecision, ThermalSenseConfig, ThermalSenseCore,
};

/// Maximum ceiling allowed under Stage 1 alone (`-30.00 dBFS`).
/// Any ceiling above this value REQUIRES the full Stage 2a protection core.
pub const STAGE1_MAX_UNPROTECTED_CEILING_CDB: i32 = -3000;

pub const MIN_EXCURSION_HP_HZ: u32 = 20;
pub const MAX_EXCURSION_HP_HZ: u32 = 500;
pub const MIN_LOOKAHEAD_FRAMES: usize = 32;
pub const MAX_LOOKAHEAD_FRAMES: usize = 192;
pub const DEFAULT_LOOKAHEAD_FRAMES: usize = 96;
pub const MIN_LOOKAHEAD_RELEASE_MS: u32 = 10;
pub const MAX_LOOKAHEAD_RELEASE_MS: u32 = 500;
pub const MIN_THERMAL_TAU_MS: u32 = 500;
pub const MAX_THERMAL_TAU_MS: u32 = 30_000;
pub const MIN_VERIFIER_HEADROOM_CDB: i32 = 25;
pub const MAX_VERIFIER_HEADROOM_CDB: i32 = 300;
pub const DEFAULT_VERIFIER_HEADROOM_CDB: i32 = 50;
pub const MIN_SUB_HP_BELOW_RMS_CDB: i32 = 400;
pub const DC_BELOW_SUB_HP_CDB: i32 = 600;

/// Maximum forward `CLOCK_BOOTTIME` step accepted for thermal decay (365 days).
/// Any larger forward jump or any backward clock step fails closed as 0 decay.
pub const MAX_VALID_THERMAL_DT_NS: u64 = 365 * 24 * 3600 * 1_000_000_000;

const MAX_STAGE_LOOKAHEAD_FRAMES: usize = MAX_LOOKAHEAD_FRAMES.div_ceil(2);
const DEQUE_CAPACITY: usize = MAX_STAGE_LOOKAHEAD_FRAMES + 2;
const THERMAL_SHORT_TAU_MS: f64 = 15.0;
const THERMAL_GAIN_ATTACK_MS: f64 = 10.0;
const THERMAL_GAIN_RELEASE_MS: f64 = 250.0;
const VERIFIER_SUB_HP_TAU_MS: f64 = 200.0;
const VERIFIER_DC_TAU_MS: f64 = 150.0;

/// Validated Stage 2a speaker protection configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtectionConfig {
    /// Mandatory excursion high-pass cutoff in Hz (`20..=500`; `>= 150` for j313).
    pub excursion_hp_hz: u32,
    /// Hard per-channel continuous RMS ceiling in output dBFS `cdB` (e.g. `-1800` = `-18.00 dBFS`).
    pub rms_ceiling_cdb: i32,
    /// Persistent boottime-decayed thermal time constant in milliseconds (e.g. `3000`).
    pub thermal_tau_ms: u32,
    /// Total stereo-linked lookahead window in frames (`32..=192`; default `96` = 2.0 ms @ 48 kHz).
    pub lookahead_frames: usize,
    /// Smooth release time constant for the lookahead peak limiter in milliseconds (e.g. `60`).
    pub lookahead_release_ms: u32,
    /// Headroom in `cdB` by which the governor targets below the verifier's hard peak and
    /// continuous RMS ceilings (default `50` = 0.50 dB).
    pub verifier_headroom_cdb: i32,
    /// Hard per-channel ceiling for the entire sub-`excursion_hp_hz` band (including DC)
    /// in output dBFS `cdB` (must be `<= rms_ceiling_cdb - 400`).
    pub sub_hp_ceiling_cdb: i32,
}

impl ProtectionConfig {
    /// Strictly validate every Stage 2a protection parameter against `sample_rate_hz`
    /// and `ceiling_cdb`.
    pub fn validate(&self, sample_rate_hz: u32, ceiling_cdb: i32) -> Result<(), LimiterError> {
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "sample_rate_hz {sample_rate_hz} outside {MIN_SAMPLE_RATE_HZ}..={MAX_SAMPLE_RATE_HZ}"
            )));
        }
        if !(MIN_EXCURSION_HP_HZ..=MAX_EXCURSION_HP_HZ).contains(&self.excursion_hp_hz) {
            return Err(LimiterError::InvalidConfig(format!(
                "protection excursion_hp_hz {} outside {MIN_EXCURSION_HP_HZ}..={MAX_EXCURSION_HP_HZ}",
                self.excursion_hp_hz
            )));
        }
        let _ = BiquadCoeffs::butterworth_highpass(sample_rate_hz, self.excursion_hp_hz)?;
        let _ = butterworth_lowpass(sample_rate_hz, self.excursion_hp_hz)?;

        if !(MIN_VERIFIER_HEADROOM_CDB..=MAX_VERIFIER_HEADROOM_CDB)
            .contains(&self.verifier_headroom_cdb)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "protection verifier_headroom_cdb {} outside {MIN_VERIFIER_HEADROOM_CDB}..={MAX_VERIFIER_HEADROOM_CDB}",
                self.verifier_headroom_cdb
            )));
        }
        let min_rms = MIN_CEILING_CDB.saturating_add(self.verifier_headroom_cdb);
        if !(min_rms..=ceiling_cdb).contains(&self.rms_ceiling_cdb) {
            return Err(LimiterError::InvalidConfig(format!(
                "protection rms_ceiling_cdb {} outside {min_rms}..={ceiling_cdb}",
                self.rms_ceiling_cdb
            )));
        }
        if ceiling_cdb.saturating_sub(self.verifier_headroom_cdb) < MIN_CEILING_CDB {
            return Err(LimiterError::InvalidConfig(format!(
                "ceiling_cdb {ceiling_cdb} minus verifier_headroom_cdb {} below {MIN_CEILING_CDB}",
                self.verifier_headroom_cdb
            )));
        }
        if !(MIN_THERMAL_TAU_MS..=MAX_THERMAL_TAU_MS).contains(&self.thermal_tau_ms) {
            return Err(LimiterError::InvalidConfig(format!(
                "protection thermal_tau_ms {} outside {MIN_THERMAL_TAU_MS}..={MAX_THERMAL_TAU_MS}",
                self.thermal_tau_ms
            )));
        }
        if !(MIN_LOOKAHEAD_FRAMES..=MAX_LOOKAHEAD_FRAMES).contains(&self.lookahead_frames) {
            return Err(LimiterError::InvalidConfig(format!(
                "protection lookahead_frames {} outside {MIN_LOOKAHEAD_FRAMES}..={MAX_LOOKAHEAD_FRAMES}",
                self.lookahead_frames
            )));
        }
        if !(MIN_LOOKAHEAD_RELEASE_MS..=MAX_LOOKAHEAD_RELEASE_MS)
            .contains(&self.lookahead_release_ms)
        {
            return Err(LimiterError::InvalidConfig(format!(
                "protection lookahead_release_ms {} outside {MIN_LOOKAHEAD_RELEASE_MS}..={MAX_LOOKAHEAD_RELEASE_MS}",
                self.lookahead_release_ms
            )));
        }
        let max_sub_hp = self
            .rms_ceiling_cdb
            .saturating_sub(MIN_SUB_HP_BELOW_RMS_CDB);
        if self.sub_hp_ceiling_cdb < MIN_CEILING_CDB || self.sub_hp_ceiling_cdb > max_sub_hp {
            return Err(LimiterError::InvalidConfig(format!(
                "protection sub_hp_ceiling_cdb {} outside {MIN_CEILING_CDB}..={max_sub_hp}",
                self.sub_hp_ceiling_cdb
            )));
        }
        Ok(())
    }
}

/// Design a 2nd-order Butterworth low-pass filter (`Q = 1 / sqrt(2)`) used by the
/// independent sub-highpass verifier.
pub(crate) fn butterworth_lowpass(
    sample_rate_hz: u32,
    cutoff_hz: u32,
) -> Result<BiquadCoeffs, LimiterError> {
    if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate_hz) {
        return Err(LimiterError::InvalidConfig(format!(
            "sample_rate_hz {sample_rate_hz} outside {MIN_SAMPLE_RATE_HZ}..={MAX_SAMPLE_RATE_HZ}"
        )));
    }
    if cutoff_hz == 0 || u64::from(cutoff_hz) * 2 >= u64::from(sample_rate_hz) {
        return Err(LimiterError::InvalidConfig(format!(
            "lowpass cutoff_hz {cutoff_hz} invalid for sample_rate_hz {sample_rate_hz}"
        )));
    }
    let w0 = 2.0 * PI * f64::from(cutoff_hz) / f64::from(sample_rate_hz);
    let cos_w0 = w0.cos();
    let sin_w0 = w0.sin();
    let alpha = sin_w0 * FRAC_1_SQRT_2;
    let a0 = 1.0 + alpha;
    if !a0.is_finite() || a0 <= 0.0 {
        return Err(LimiterError::InvalidConfig(
            "non-finite lowpass normalization".into(),
        ));
    }
    let b0 = ((1.0 - cos_w0) * 0.5) / a0;
    let b1 = (1.0 - cos_w0) / a0;
    let b2 = b0;
    let a1 = (-2.0 * cos_w0) / a0;
    let a2 = (1.0 - alpha) / a0;
    let coeffs = BiquadCoeffs { b0, b1, b2, a1, a2 };
    coeffs.validate()?;
    Ok(coeffs)
}

/// Fail-closed monotonic boottime delta tracker.
///
/// Backward jumps (`now < prev`) and anomalous forward jumps (`> MAX_VALID_THERMAL_DT_NS`)
/// return `0` elapsed decay and NEVER move the high-water mark backward.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BoottimeTracker {
    last_ns: Option<u64>,
}

impl BoottimeTracker {
    pub(crate) const fn new() -> Self {
        Self { last_ns: None }
    }

    #[inline]
    pub(crate) fn last_ns(&self) -> Option<u64> {
        self.last_ns
    }

    /// Advance the clock for an idle/non-audio interval. Returns elapsed `dt_ns`
    /// (`0` on initial sample, backward jump, or anomalous forward jump).
    #[inline]
    pub(crate) fn advance_idle(&mut self, now_ns: u64) -> u64 {
        let Some(prev) = self.last_ns else {
            self.last_ns = Some(now_ns);
            return 0;
        };
        let Some(dt) = now_ns.checked_sub(prev) else {
            // Backward clock jump: fail closed as 0 decay, retain high-water mark.
            return 0;
        };
        if dt > MAX_VALID_THERMAL_DT_NS {
            // Anomalous forward jump: fail closed as 0 decay, retain high-water mark.
            return 0;
        }
        self.last_ns = Some(now_ns);
        dt
    }

    /// Compute `(idle_ns, active_decay_ns)` for a block of duration `block_dur_ns`.
    ///
    /// On the very first call after process start (`last_ns == None`), returns `(0, 0)`
    /// (ZERO cooling before any real elapsed `CLOCK_BOOTTIME` is observed).
    /// On backward or anomalous timestamps, returns `(0, 0)` (zero cooling, fail-closed).
    #[inline]
    pub(crate) fn advance_for_block(
        &mut self,
        now_ns: u64,
        block_dur_ns: u64,
        is_silent: bool,
    ) -> (u64, u64) {
        let Some(prev) = self.last_ns else {
            self.last_ns = Some(now_ns);
            return (0, 0);
        };
        let Some(dt) = now_ns.checked_sub(prev) else {
            return (0, 0);
        };
        if dt > MAX_VALID_THERMAL_DT_NS {
            return (0, 0);
        }
        self.last_ns = Some(now_ns);
        if is_silent {
            (dt, 0)
        } else {
            (dt.saturating_sub(block_dur_ns), dt.min(block_dur_ns))
        }
    }
}

/// Convert mean-square power in `[0, ..)` to integer `cdB` (0.01 dB) for diagnostics.
#[inline]
fn power_to_cdb(power: f64) -> i32 {
    if !power.is_finite() || power <= 0.0 {
        return MIN_CEILING_CDB;
    }
    let db = 10.0 * power.log10();
    (db * 100.0).round().clamp(-12_000.0, 12_000.0) as i32
}

/// Convert linear amplitude in `[0, ..)` to integer `cdB` (0.01 dB) for diagnostics.
#[inline]
fn amp_to_cdb(amp: f64) -> i32 {
    if !amp.is_finite() || amp <= 0.0 {
        return MIN_CEILING_CDB;
    }
    let db = 20.0 * amp.log10();
    (db * 100.0).round().clamp(-12_000.0, 12_000.0) as i32
}

/// Fixed-capacity stereo-linked lookahead brickwall peak limiter stage.
///
/// Uses a pre-allocated audio delay line of exact length `delay_frames`, an $O(1)$
/// amortized monotonic deque tracking the peak across the `delay_frames + 1` window,
/// and a `delay_frames`-tap moving-average gain smoother over an instantaneous-attack /
/// smooth-release hold envelope.
///
/// Mathematical brickwall guarantee: any peak entering at step `t` stays inside the
/// monotonic deque for steps `t ..= t + delay_frames`, so every entry of the
/// `delay_frames`-tap moving average is `<= peak_limit_lin / peak` by the exact step
/// `t + delay_frames` when that frame exits the delay line.
#[derive(Debug, Clone)]
struct LookaheadPeakStage {
    delay_frames: usize,
    peak_limit_lin: f64,
    release_coeff: f64,
    audio_ring: [[f64; MAX_CHANNELS]; MAX_STAGE_LOOKAHEAD_FRAMES],
    ts_ring: [Option<u64>; MAX_STAGE_LOOKAHEAD_FRAMES],
    write_pos: usize,
    seq: u64,
    deque_seq: [u64; DEQUE_CAPACITY],
    deque_val: [f64; DEQUE_CAPACITY],
    deque_head: usize,
    deque_len: usize,
    g_hold: f64,
    avg_ring: [f64; MAX_STAGE_LOOKAHEAD_FRAMES],
    avg_pos: usize,
    avg_sum: f64,
}

impl LookaheadPeakStage {
    fn new(
        delay_frames: usize,
        peak_limit_lin: f64,
        release_ms: u32,
        sample_rate_hz: u32,
    ) -> Result<Self, LimiterError> {
        if delay_frames == 0 || delay_frames > MAX_STAGE_LOOKAHEAD_FRAMES {
            return Err(LimiterError::InvalidConfig(format!(
                "lookahead stage delay_frames {delay_frames} outside 1..={MAX_STAGE_LOOKAHEAD_FRAMES}"
            )));
        }
        let fs = f64::from(sample_rate_hz);
        let release_coeff = 1.0 - (-1.0 / (f64::from(release_ms) * 1.0e-3 * fs)).exp();
        if !peak_limit_lin.is_finite()
            || peak_limit_lin <= 0.0
            || peak_limit_lin > 1.0
            || !release_coeff.is_finite()
            || release_coeff <= 0.0
            || release_coeff > 1.0
        {
            return Err(LimiterError::InvalidConfig(
                "non-finite lookahead stage parameters".into(),
            ));
        }

        let mut avg_ring = [0.0_f64; MAX_STAGE_LOOKAHEAD_FRAMES];
        for slot in avg_ring.iter_mut().take(delay_frames) {
            *slot = 1.0;
        }
        Ok(Self {
            delay_frames,
            peak_limit_lin,
            release_coeff,
            audio_ring: [[0.0; MAX_CHANNELS]; MAX_STAGE_LOOKAHEAD_FRAMES],
            ts_ring: [None; MAX_STAGE_LOOKAHEAD_FRAMES],
            write_pos: 0,
            seq: 0,
            deque_seq: [0; DEQUE_CAPACITY],
            deque_val: [0.0; DEQUE_CAPACITY],
            deque_head: 0,
            deque_len: 0,
            g_hold: 1.0,
            avg_ring,
            avg_pos: 0,
            avg_sum: delay_frames as f64,
        })
    }

    /// Zero the entire audio delay buffer, timestamp ring, deque, and gain smoother
    /// (zero-replay invariant).
    fn reset(&mut self) {
        for slot in self.audio_ring.iter_mut().take(self.delay_frames) {
            *slot = [0.0; MAX_CHANNELS];
        }
        for slot in self.ts_ring.iter_mut().take(self.delay_frames) {
            *slot = None;
        }
        self.write_pos = 0;
        self.seq = 0;
        self.deque_head = 0;
        self.deque_len = 0;
        self.g_hold = 1.0;
        for slot in self.avg_ring.iter_mut().take(self.delay_frames) {
            *slot = 1.0;
        }
        self.avg_pos = 0;
        self.avg_sum = self.delay_frames as f64;
    }

    /// Recompute `avg_sum` directly from `avg_ring[..delay_frames]` once per block
    /// to eliminate cumulative floating-point drift over long uptime.
    fn refresh_avg_sum(&mut self) {
        let mut sum = 0.0_f64;
        for &g in self.avg_ring.iter().take(self.delay_frames) {
            sum += g;
        }
        self.avg_sum = sum;
    }

    /// Returns `true` if every sample currently buffered in this lookahead ring is within
    /// `threshold_lin` of zero.
    fn is_silent(&self, ch_count: usize, threshold_lin: f64) -> bool {
        self.audio_ring[..self.delay_frames]
            .iter()
            .all(|f| f[..ch_count].iter().all(|&s| s.abs() <= threshold_lin))
    }

    /// Attenuate all frames currently queued in this lookahead delay line by `scale` in `(0, 1]`
    /// (used on Stage 2b -> Stage 2a fallback so already-buffered lookahead2 frames exit at
    /// Stage 2a's floor immediately).
    fn scale_queued_audio(&mut self, ch_count: usize, scale: f64) {
        if !scale.is_finite() || !(0.0..1.0).contains(&scale) {
            return;
        }
        for frame in self.audio_ring.iter_mut().take(self.delay_frames) {
            for s in frame.iter_mut().take(ch_count) {
                let y = *s * scale;
                *s = if y.abs() < SUBNORMAL_FLOOR { 0.0 } else { y };
            }
        }
        for idx in 0..self.deque_len {
            let slot = (self.deque_head + idx) % DEQUE_CAPACITY;
            self.deque_val[slot] *= scale;
        }
    }

    /// Process one multi-channel frame through this lookahead delay + gain stage.
    ///
    /// Replaces `frame` in place with the delayed, smoothly brickwall-limited frame
    /// and returns `Some(exiting_frame_ts)`, or `None` on any non-finite value.
    #[inline]
    fn process_frame(
        &mut self,
        frame: &mut [f64],
        in_ts: Option<u64>,
    ) -> Option<Option<u64>> {
        let ch_count = frame.len();
        let mut in_peak = 0.0_f64;
        for &s in frame.iter() {
            if !s.is_finite() {
                return None;
            }
            let a = s.abs();
            if a > in_peak {
                in_peak = a;
            }
        }

        // Update monotonic decreasing deque over [seq - delay_frames ..= seq].
        let cur_seq = self.seq;
        while self.deque_len > 0 {
            let back_idx = (self.deque_head + self.deque_len - 1) % DEQUE_CAPACITY;
            if self.deque_val[back_idx] <= in_peak {
                self.deque_len -= 1;
            } else {
                break;
            }
        }
        let push_idx = (self.deque_head + self.deque_len) % DEQUE_CAPACITY;
        self.deque_seq[push_idx] = cur_seq;
        self.deque_val[push_idx] = in_peak;
        self.deque_len += 1;

        let expire_before = cur_seq.saturating_sub(self.delay_frames as u64);
        while self.deque_len > 0 && self.deque_seq[self.deque_head] < expire_before {
            self.deque_head = (self.deque_head + 1) % DEQUE_CAPACITY;
            self.deque_len -= 1;
        }
        let win_peak = self.deque_val[self.deque_head];
        let g_req = if win_peak > self.peak_limit_lin {
            self.peak_limit_lin / win_peak
        } else {
            1.0
        };
        if !g_req.is_finite() || g_req <= 0.0 || g_req > 1.0 {
            return None;
        }

        // Instantaneous attack on hold envelope, smooth exponential release.
        if g_req < self.g_hold {
            self.g_hold = g_req;
        } else {
            self.g_hold += self.release_coeff * (g_req - self.g_hold);
        }
        if !self.g_hold.is_finite() || self.g_hold <= 0.0 || self.g_hold > 1.0 {
            return None;
        }

        // Boxcar moving average over `delay_frames` steps.
        let old_g = self.avg_ring[self.avg_pos];
        self.avg_ring[self.avg_pos] = self.g_hold;
        self.avg_pos += 1;
        if self.avg_pos == self.delay_frames {
            self.avg_pos = 0;
        }
        self.avg_sum += self.g_hold - old_g;
        let g_smooth = (self.avg_sum / self.delay_frames as f64).clamp(0.0, 1.0);

        // Pop exiting delayed frame and push incoming frame into the same slot.
        let slot = self.write_pos;
        let out_ts = self.ts_ring[slot];
        let mut out_frame = [0.0_f64; MAX_CHANNELS];
        let mut out_peak = 0.0_f64;
        for ch in 0..ch_count {
            let delayed = self.audio_ring[slot][ch];
            out_frame[ch] = delayed;
            let a = delayed.abs();
            if a > out_peak {
                out_peak = a;
            }
            self.audio_ring[slot][ch] = if frame[ch].abs() < SUBNORMAL_FLOOR {
                0.0
            } else {
                frame[ch]
            };
        }
        self.ts_ring[slot] = in_ts;
        self.write_pos += 1;
        if self.write_pos == self.delay_frames {
            self.write_pos = 0;
        }
        self.seq = self.seq.wrapping_add(1);

        // Belt-and-suspenders exact cap so floating-point rounding never exceeds peak_limit_lin.
        let g_exact = if out_peak > self.peak_limit_lin {
            self.peak_limit_lin / out_peak
        } else {
            1.0
        };
        let g_apply = g_smooth.min(g_exact);
        if !g_apply.is_finite() || g_apply <= 0.0 || g_apply > 1.0 {
            return None;
        }
        for ch in 0..ch_count {
            let y = out_frame[ch] * g_apply;
            if !y.is_finite() {
                return None;
            }
            frame[ch] = if y.abs() < SUBNORMAL_FLOOR { 0.0 } else { y };
        }
        Some(out_ts)
    }
}

/// Persistent hot-start stereo-linked per-channel thermal RMS governor.
///
/// Tracks per-channel true output energy (`max` across channels, never stereo mean),
/// initializes **HOT** at `rms_target_lin^2`, persists across silence/lease/re-prepare
/// resets, and decays ONLY with real elapsed monotonic `CLOCK_BOOTTIME`.
#[derive(Debug, Clone)]
struct ThermalGovernor {
    tau_sec: f64,
    alpha_heat: f64,
    rms_target_sq: f64,
    short_coeff: f64,
    gain_attack_coeff: f64,
    gain_release_coeff: f64,
    clock: BoottimeTracker,
    /// Persistent per-channel coil thermal energy proxy (mean-square output amplitude).
    thermal_energy: [f64; MAX_CHANNELS],
    /// Symmetric short-term pre-thermal mean-square power estimator per channel.
    in_short_power: [f64; MAX_CHANNELS],
    /// Smoothly slewed stereo-linked attenuation gain in `(0.0, 1.0]`.
    gain: f64,
}

impl ThermalGovernor {
    fn new(
        peak_gov_lin: f64,
        rms_gov_lin: f64,
        thermal_tau_ms: u32,
        sample_rate_hz: u32,
    ) -> Result<Self, LimiterError> {
        let fs = f64::from(sample_rate_hz);
        let tau_sec = f64::from(thermal_tau_ms) * 1.0e-3;
        let alpha_heat = 1.0 - (-1.0 / (tau_sec * fs)).exp();
        let short_coeff = 1.0 - (-1.0 / (THERMAL_SHORT_TAU_MS * 1.0e-3 * fs)).exp();
        let gain_attack_coeff = 1.0 - (-1.0 / (THERMAL_GAIN_ATTACK_MS * 1.0e-3 * fs)).exp();
        let gain_release_coeff = 1.0 - (-1.0 / (THERMAL_GAIN_RELEASE_MS * 1.0e-3 * fs)).exp();
        let rms_target_sq = rms_gov_lin * rms_gov_lin;
        let peak_sq = peak_gov_lin * peak_gov_lin;

        if !tau_sec.is_finite()
            || tau_sec <= 0.0
            || !alpha_heat.is_finite()
            || alpha_heat <= 0.0
            || !rms_target_sq.is_finite()
            || rms_target_sq <= 0.0
            || !peak_sq.is_finite()
            || peak_sq <= 0.0
        {
            return Err(LimiterError::InvalidConfig(
                "non-finite thermal governor coefficients".into(),
            ));
        }

        // HOT START: initialize thermal energy at the continuous cap AND initial gain
        // at the conservative square-wave ratio `rms_gov_lin / peak_gov_lin` so repeated
        // process restarts cannot slip loud bursts past the thermal limit.
        let hot_gain = (rms_gov_lin / peak_gov_lin).clamp(1.0e-6, 1.0);
        Ok(Self {
            tau_sec,
            alpha_heat,
            rms_target_sq,
            short_coeff,
            gain_attack_coeff,
            gain_release_coeff,
            clock: BoottimeTracker::new(),
            thermal_energy: [rms_target_sq; MAX_CHANNELS],
            in_short_power: [peak_sq; MAX_CHANNELS],
            gain: hot_gain,
        })
    }

    #[inline]
    fn last_boottime_ns(&self) -> Option<u64> {
        self.clock.last_ns()
    }

    fn set_rms_target_sq(&mut self, target_sq: f64, instantaneous_pullback: bool) {
        if !target_sq.is_finite() || target_sq <= 0.0 {
            return;
        }
        let lowered = target_sq < self.rms_target_sq;
        self.rms_target_sq = target_sq;
        if lowered && instantaneous_pullback {
            let mut max_in = 0.0_f64;
            for &p in &self.in_short_power {
                if p > max_in {
                    max_in = p;
                }
            }
            if max_in > target_sq {
                let g_req = (target_sq / max_in).sqrt().clamp(1.0e-6, 1.0);
                self.gain = self.gain.min(g_req);
            }
        }
    }

    fn apply_thermal_decay(&mut self, idle_ns: u64) {
        if idle_ns == 0 {
            return;
        }
        let dt_sec = (idle_ns as f64) * 1.0e-9;
        let decay = (-dt_sec / self.tau_sec).exp();
        if !decay.is_finite() || !(0.0..=1.0).contains(&decay) {
            return;
        }
        for e in &mut self.thermal_energy {
            let next = *e * decay;
            *e = if next < SUBNORMAL_FLOOR { 0.0 } else { next };
        }
    }

    fn apply_short_power_decay(&mut self, idle_ns: u64) {
        if idle_ns == 0 {
            return;
        }
        let dt_sec = (idle_ns as f64) * 1.0e-9;
        let short_decay = (-dt_sec / (THERMAL_SHORT_TAU_MS * 1.0e-3)).exp();
        if short_decay.is_finite() && (0.0..=1.0).contains(&short_decay) {
            for p in &mut self.in_short_power {
                let next = *p * short_decay;
                *p = if next < SUBNORMAL_FLOOR { 0.0 } else { next };
            }
        }
    }

    /// Decay thermal energy and short-term estimator purely by real elapsed monotonic
    /// boottime during genuine idle silence (fail-closed = 0).
    fn advance_clock(&mut self, now_boottime_ns: u64) {
        let dt_ns = self.clock.advance_idle(now_boottime_ns);
        self.apply_thermal_decay(dt_ns);
        self.apply_short_power_decay(dt_ns);
    }

    /// Prepare per-sample cooling factor for one block of `period_frames` frames.
    /// Applies any preceding idle boottime decay to thermal energy first and returns
    /// `beta_cool` per frame. Decays `in_short_power` ONLY on genuine silent blocks
    /// (`is_silent == true`), NEVER on non-silent inter-burst delivery gaps (`H1`).
    fn begin_block(
        &mut self,
        now_boottime_ns: u64,
        period_frames: usize,
        block_dur_ns: u64,
        is_silent: bool,
    ) -> f64 {
        let (idle_ns, active_decay_ns) =
            self.clock
                .advance_for_block(now_boottime_ns, block_dur_ns, is_silent);
        self.apply_thermal_decay(idle_ns);
        if is_silent {
            self.apply_short_power_decay(idle_ns);
        }
        if active_decay_ns == 0 || period_frames == 0 {
            1.0
        } else {
            let per_frame_sec = (active_decay_ns as f64) * 1.0e-9 / (period_frames as f64);
            (-per_frame_sec / self.tau_sec).exp().clamp(0.0, 1.0)
        }
    }

    /// Process one multi-channel frame in place, driving stereo-linked attenuation
    /// from the per-channel MAX thermal energy and updating persistent per-channel
    /// output thermal energy.
    #[inline]
    fn process_frame(&mut self, frame: &mut [f64], beta_cool: f64) -> bool {
        let mut max_in_short = 0.0_f64;
        let mut max_thermal = 0.0_f64;

        for (ch, &s) in frame.iter().enumerate() {
            if !s.is_finite() || !self.thermal_energy[ch].is_finite() || !self.in_short_power[ch].is_finite() {
                return false;
            }
            let p_in = s * s;
            if !p_in.is_finite() {
                return false;
            }
            let prev_short = self.in_short_power[ch];
            let next_short = prev_short + self.short_coeff * (p_in - prev_short);
            self.in_short_power[ch] = if next_short < SUBNORMAL_FLOOR {
                0.0
            } else {
                next_short
            };
            if self.in_short_power[ch] > max_in_short {
                max_in_short = self.in_short_power[ch];
            }
            if self.thermal_energy[ch] > max_thermal {
                max_thermal = self.thermal_energy[ch];
            }
        }

        let g_steady = if max_in_short > self.rms_target_sq {
            (self.rms_target_sq / max_in_short).sqrt()
        } else {
            1.0
        };
        let g_pullback = if max_thermal > self.rms_target_sq {
            let ratio = self.rms_target_sq / max_thermal;
            ratio * ratio
        } else {
            1.0
        };
        let heat_ratio = max_thermal / self.rms_target_sq;
        let engagement = ((heat_ratio - 0.75) / 0.20).clamp(0.0, 1.0);
        let g_desired = ((1.0 - engagement + engagement * g_steady) * g_pullback).clamp(1.0e-6, 1.0);

        let gc = if g_desired < self.gain {
            self.gain_attack_coeff
        } else {
            self.gain_release_coeff
        };
        self.gain += gc * (g_desired - self.gain);
        if max_thermal >= self.rms_target_sq {
            // Emergency instantaneous pullback bypassing the 10 ms attack smoother so
            // legal step transitions (even at high crest ratios) cannot overshoot the verifier.
            self.gain = self.gain.min(g_desired).min(g_pullback).clamp(1.0e-6, 1.0);
        }
        if !self.gain.is_finite() || self.gain <= 0.0 || self.gain > 1.0 {
            return false;
        }
        let g_apply = if max_thermal >= self.rms_target_sq {
            self.gain.min(g_pullback)
        } else {
            self.gain
        };

        for (ch, s) in frame.iter_mut().enumerate() {
            let y = *s * g_apply;
            if !y.is_finite() {
                return false;
            }
            let y_clean = if y.abs() < SUBNORMAL_FLOOR { 0.0 } else { y };
            *s = y_clean;
            let next_e = beta_cool * self.thermal_energy[ch] + self.alpha_heat * (y_clean * y_clean);
            if !next_e.is_finite() || next_e < 0.0 {
                return false;
            }
            self.thermal_energy[ch] = if next_e < SUBNORMAL_FLOOR { 0.0 } else { next_e };
        }
        true
    }
}

/// Completely independent integer-sample output safety verifier.
///
/// Reads ONLY the final quantized `&[i32]` output samples (never sharing filter,
/// thermal, or clock state with the governor) and independently enforces:
/// 1. Per-sample integer peak bound (`|sample| <= max_allowed_sample_u32`).
/// 2. Per-channel persistent hot-start boottime-decayed continuous thermal RMS cap.
/// 3. Per-channel sub-`excursion_hp_hz` band (4th-order LR low-pass) + DC accumulator cap.
#[derive(Debug, Clone)]
pub(crate) struct OutputSafetyVerifier {
    channels: usize,
    period_frames: usize,
    block_dur_ns: u64,
    max_allowed_sample_u32: u32,
    stage2a_rms_ceiling_cdb: i32,
    stage2a_rms_cap_sq: f64,
    stage2b_max_rms_cdb: Option<i32>,
    stage2b_active: bool,
    rms_ceiling_cdb: i32,
    rms_cap_sq: f64,
    /// Smoothly decaying active thermal cap envelope: equals `rms_cap_sq` in steady state,
    /// and decays smoothly at `thermal_tau_sec` from Stage 2b's cap down to Stage 2a's cap
    /// on `Active -> Fallback` so accumulated `thermal_energy` is NEVER discarded.
    active_rms_cap_sq: f64,
    thermal_tau_sec: f64,
    thermal_alpha_heat: f64,
    clock: BoottimeTracker,
    /// Independent persistent hot-start per-channel thermal energy state.
    thermal_energy: [f64; MAX_CHANNELS],

    /// Independent sub-HP 4th-order LR low-pass filter (two cascaded 2nd-order Butterworth LPFs).
    sub_hp_lpf1: [BiquadState; MAX_CHANNELS],
    sub_hp_lpf2: [BiquadState; MAX_CHANNELS],
    sub_hp_tau_sec: f64,
    sub_hp_alpha_heat: f64,
    sub_hp_ceiling_cdb: i32,
    sub_hp_cap_sq: f64,
    sub_hp_energy: [f64; MAX_CHANNELS],

    /// Independent per-channel leaky DC accumulator.
    dc_tau_sec: f64,
    dc_alpha: f64,
    dc_ceiling_cdb: i32,
    dc_cap_lin: f64,
    dc_mean: [f64; MAX_CHANNELS],
}

impl OutputSafetyVerifier {
    pub(crate) fn new(
        prot: &ProtectionConfig,
        stage2b_max_rms_cdb: Option<i32>,
        sample_rate_hz: u32,
        channels: usize,
        period_frames: usize,
        ceiling_cdb: i32,
    ) -> Result<Self, LimiterError> {
        let fs = f64::from(sample_rate_hz);
        let block_dur_ns =
            (period_frames as u64).saturating_mul(1_000_000_000) / u64::from(sample_rate_hz);
        let max_allowed_sample_u32 = max_sample_for_cdb(ceiling_cdb);
        let rms_cap_lin = cdb_to_linear(prot.rms_ceiling_cdb);
        let rms_cap_sq = rms_cap_lin * rms_cap_lin;
        let thermal_tau_sec = f64::from(prot.thermal_tau_ms) * 1.0e-3;
        let thermal_alpha_heat = 1.0 - (-1.0 / (thermal_tau_sec * fs)).exp();

        // HOT START: initialize verifier thermal state at exact governor target
        // `rms_target_sq = cdb_to_linear(rms_ceiling_cdb - verifier_headroom_cdb)^2`
        // (89.1% of hard cap at 50 cdB headroom on j313; 94.4% at 25 cdB headroom).
        // Matches ThermalGovernor's exact hot-start level, immediately catches any
        // cold-start bypass within the first burst, and preserves full headroom against
        // back-to-back startup bursts even at tau = 500 ms / 25 cdB headroom.
        let hot_start_cdb = prot
            .rms_ceiling_cdb
            .saturating_sub(prot.verifier_headroom_cdb);
        let hot_start_lin = cdb_to_linear(hot_start_cdb);
        let hot_start_sq = (hot_start_lin * hot_start_lin).min(rms_cap_sq);

        let lp_coeffs = butterworth_lowpass(sample_rate_hz, prot.excursion_hp_hz)?;
        let sub_hp_tau_sec = VERIFIER_SUB_HP_TAU_MS * 1.0e-3;
        let sub_hp_alpha_heat = 1.0 - (-1.0 / (sub_hp_tau_sec * fs)).exp();
        let sub_hp_cap_lin = cdb_to_linear(prot.sub_hp_ceiling_cdb);
        let sub_hp_cap_sq = sub_hp_cap_lin * sub_hp_cap_lin;

        let dc_ceiling_cdb = prot
            .sub_hp_ceiling_cdb
            .saturating_sub(DC_BELOW_SUB_HP_CDB)
            .max(MIN_CEILING_CDB);
        let dc_cap_lin = cdb_to_linear(dc_ceiling_cdb);
        let dc_tau_sec = VERIFIER_DC_TAU_MS * 1.0e-3;
        let dc_alpha = 1.0 - (-1.0 / (dc_tau_sec * fs)).exp();

        if !rms_cap_sq.is_finite()
            || rms_cap_sq <= 0.0
            || !sub_hp_cap_sq.is_finite()
            || sub_hp_cap_sq <= 0.0
            || !dc_cap_lin.is_finite()
            || dc_cap_lin <= 0.0
        {
            return Err(LimiterError::InvalidConfig(
                "non-finite output verifier thresholds".into(),
            ));
        }

        let compiled_stage2b_max = stage2b_max_rms_cdb
            .map(|c| c.clamp(prot.rms_ceiling_cdb, ceiling_cdb));

        Ok(Self {
            channels,
            period_frames,
            block_dur_ns,
            max_allowed_sample_u32,
            stage2a_rms_ceiling_cdb: prot.rms_ceiling_cdb,
            stage2a_rms_cap_sq: rms_cap_sq,
            stage2b_max_rms_cdb: compiled_stage2b_max,
            stage2b_active: false,
            rms_ceiling_cdb: prot.rms_ceiling_cdb,
            rms_cap_sq,
            active_rms_cap_sq: rms_cap_sq,
            thermal_tau_sec,
            thermal_alpha_heat,
            clock: BoottimeTracker::new(),
            thermal_energy: [hot_start_sq; MAX_CHANNELS],
            sub_hp_lpf1: [BiquadState::new(lp_coeffs); MAX_CHANNELS],
            sub_hp_lpf2: [BiquadState::new(lp_coeffs); MAX_CHANNELS],
            sub_hp_tau_sec,
            sub_hp_alpha_heat,
            sub_hp_ceiling_cdb: prot.sub_hp_ceiling_cdb,
            sub_hp_cap_sq,
            sub_hp_energy: [0.0; MAX_CHANNELS],
            dc_tau_sec,
            dc_alpha,
            dc_ceiling_cdb,
            dc_cap_lin,
            dc_mean: [0.0; MAX_CHANNELS],
        })
    }

    /// Reset only audio-path LPF filter memory on release/silence; persistent thermal
    /// energy is NEVER forgotten!
    pub(crate) fn reset_audio_filters(&mut self) {
        for ch in 0..self.channels {
            self.sub_hp_lpf1[ch].reset();
            self.sub_hp_lpf2[ch].reset();
        }
    }

    /// Update the digital RMS ceiling from Stage 2b's active/fallback state.
    ///
    /// - When Stage 2b is active with valid sense, enforces at most the compiled
    ///   `stage2b_max_rms_cdb.min(ceiling_cdb)` (never allowing callers to raise above
    ///   compiled bounds or activate Stage 2b when unconfigured).
    /// - On `Active -> Fallback`, snaps target `rms_cap_sq` immediately back to Stage 2a's
    ///   `stage2a_rms_ceiling_cdb` while preserving 100% of accumulated `thermal_energy`
    ///   intact (zero discarded thermal history!) and decaying `active_rms_cap_sq` smoothly
    ///   at `thermal_tau_sec` down to Stage 2a's cap.
    pub(crate) fn apply_stage2b_cap(&mut self, active: bool, verifier_rms_cap_cdb: i32) {
        if active {
            if let Some(compiled_max) = self.stage2b_max_rms_cdb {
                let eff_cdb = verifier_rms_cap_cdb.clamp(self.stage2a_rms_ceiling_cdb, compiled_max);
                let cap_lin = cdb_to_linear(eff_cdb).clamp(0.0, 1.0);
                let cap_sq = cap_lin * cap_lin;
                if cap_sq.is_finite() && cap_sq > 0.0 {
                    self.rms_ceiling_cdb = eff_cdb;
                    self.rms_cap_sq = cap_sq;
                    self.active_rms_cap_sq = self.active_rms_cap_sq.max(cap_sq);
                    self.stage2b_active = true;
                    return;
                }
            }
        }
        self.rms_ceiling_cdb = self.stage2a_rms_ceiling_cdb;
        self.rms_cap_sq = self.stage2a_rms_cap_sq;
        self.stage2b_active = false;
    }

    fn apply_thermal_idle_decay(&mut self, idle_ns: u64) {
        if idle_ns == 0 {
            return;
        }
        let dt_sec = (idle_ns as f64) * 1.0e-9;
        let th_decay = (-dt_sec / self.thermal_tau_sec).exp();
        if th_decay.is_finite() && (0.0..=1.0).contains(&th_decay) {
            for e in &mut self.thermal_energy[..self.channels] {
                let next = *e * th_decay;
                *e = if next < SUBNORMAL_FLOOR { 0.0 } else { next };
            }
            if self.active_rms_cap_sq > self.rms_cap_sq {
                let next_cap =
                    self.rms_cap_sq + (self.active_rms_cap_sq - self.rms_cap_sq) * th_decay;
                self.active_rms_cap_sq = next_cap.max(self.rms_cap_sq);
            }
        }
    }

    fn apply_spectral_idle_decay(&mut self, idle_ns: u64) {
        if idle_ns == 0 {
            return;
        }
        let dt_sec = (idle_ns as f64) * 1.0e-9;
        let sub_decay = (-dt_sec / self.sub_hp_tau_sec).exp();
        if sub_decay.is_finite() && (0.0..=1.0).contains(&sub_decay) {
            for e in &mut self.sub_hp_energy[..self.channels] {
                let next = *e * sub_decay;
                *e = if next < SUBNORMAL_FLOOR { 0.0 } else { next };
            }
        }
        let dc_decay = (-dt_sec / self.dc_tau_sec).exp();
        if dc_decay.is_finite() && (0.0..=1.0).contains(&dc_decay) {
            for m in &mut self.dc_mean[..self.channels] {
                let next = *m * dc_decay;
                *m = if next.abs() < SUBNORMAL_FLOOR { 0.0 } else { next };
            }
        }
    }

    /// Advance verifier's independent thermal/sub-HP clocks during idle/silence gaps.
    pub(crate) fn advance_clock(&mut self, now_boottime_ns: u64) {
        let dt_ns = self.clock.advance_idle(now_boottime_ns);
        self.apply_thermal_idle_decay(dt_ns);
        self.apply_spectral_idle_decay(dt_ns);
    }

    /// Independently verify one final quantized `i32` output block.
    ///
    /// On ANY slice-length mismatch, peak, thermal RMS, sub-HP, DC, or non-finite violation,
    /// zeroes the entire `output` slice before returning `Err(...)`.
    pub(crate) fn verify_block(
        &mut self,
        output: &mut [i32],
        now_boottime_ns: u64,
    ) -> Result<u32, LimiterError> {
        let expected = self.period_frames.saturating_mul(self.channels);
        if output.len() != expected {
            output.fill(0);
            return Err(LimiterError::InvalidBufferLength {
                expected,
                got_in: expected,
                got_out: output.len(),
            });
        }

        let mut peak_abs = 0_u32;

        // 1. Exact integer per-sample peak verification across all channels.
        for (idx, &sample) in output.iter().enumerate() {
            let abs_s = sample.unsigned_abs();
            if abs_s > peak_abs {
                peak_abs = abs_s;
            }
            if abs_s > self.max_allowed_sample_u32 {
                output.fill(0);
                return Err(LimiterError::CeilingViolation {
                    sample_index: idx,
                    abs_sample: abs_s,
                    max_allowed: self.max_allowed_sample_u32,
                });
            }
        }

        let out_is_silent = peak_abs <= SILENCE_THRESHOLD_LSB;
        let all_zero = peak_abs == 0;

        // Advance verifier's own independent monotonic boottime tracker.
        let (idle_ns, active_decay_ns) =
            self.clock
                .advance_for_block(now_boottime_ns, self.block_dur_ns, out_is_silent);
        self.apply_thermal_idle_decay(idle_ns);
        // Spectral/DC meters run at the emitted sample rate across this block's frames;
        // apply idle decay ONLY on genuine all-zero silence, NEVER on non-silent inter-burst
        // `dt - block_dur_ns` delivery gaps (Codex P1 M1).
        if all_zero {
            let spectral_idle_ns = idle_ns.saturating_sub(self.block_dur_ns);
            self.apply_spectral_idle_decay(spectral_idle_ns);
        }

        // Thermal energy strictly decays via real CLOCK_BOOTTIME (`beta_th`).
        // Sub-HP LR4 energy and leaky DC mean are waveform spectral/DC meters over the
        // emitted sample stream and decay strictly at the audio sample rate during frames.
        let beta_th = if active_decay_ns == 0 || self.period_frames == 0 {
            1.0
        } else {
            let per_frame_sec =
                (active_decay_ns as f64) * 1.0e-9 / (self.period_frames as f64);
            (-per_frame_sec / self.thermal_tau_sec).exp().clamp(0.0, 1.0)
        };
        let beta_sub = 1.0 - self.sub_hp_alpha_heat;
        let beta_dc = 1.0 - self.dc_alpha;

        // 2 & 3. Independent per-channel thermal RMS, sub-HP band, and DC verification.
        let inv_full_scale = 1.0 / f64::from(i32::MAX);
        for (frame_idx, out_frame) in output.chunks_exact(self.channels).enumerate() {
            if self.active_rms_cap_sq > self.rms_cap_sq {
                let next_cap =
                    beta_th * self.active_rms_cap_sq + self.thermal_alpha_heat * self.rms_cap_sq;
                self.active_rms_cap_sq = next_cap.max(self.rms_cap_sq);
            }
            for (ch, &sample) in out_frame.iter().enumerate() {
                let y = f64::from(sample) * inv_full_scale;

                // Per-channel thermal energy (independent arithmetic & state).
                let next_th =
                    beta_th * self.thermal_energy[ch] + self.thermal_alpha_heat * (y * y);
                if !next_th.is_finite() || next_th < 0.0 {
                    output.fill(0);
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                }
                self.thermal_energy[ch] = if next_th < SUBNORMAL_FLOOR {
                    0.0
                } else {
                    next_th
                };
                if self.thermal_energy[ch] > self.active_rms_cap_sq {
                    let measured = power_to_cdb(self.thermal_energy[ch]);
                    output.fill(0);
                    return Err(LimiterError::ThermalViolation {
                        channel: ch,
                        measured_rms_cdb: measured,
                        max_rms_cdb: self.rms_ceiling_cdb,
                    });
                }

                // Per-channel sub-excursion-HP band (4th-order LR low-pass at excursion_hp_hz).
                let Some(lp1) = self.sub_hp_lpf1[ch].process_checked(y) else {
                    output.fill(0);
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                };
                let Some(lp2) = self.sub_hp_lpf2[ch].process_checked(lp1) else {
                    output.fill(0);
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                };
                let next_sub =
                    beta_sub * self.sub_hp_energy[ch] + self.sub_hp_alpha_heat * (lp2 * lp2);
                if !next_sub.is_finite() || next_sub < 0.0 {
                    output.fill(0);
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                }
                self.sub_hp_energy[ch] = if next_sub < SUBNORMAL_FLOOR {
                    0.0
                } else {
                    next_sub
                };
                if self.sub_hp_energy[ch] > self.sub_hp_cap_sq {
                    let measured = power_to_cdb(self.sub_hp_energy[ch]);
                    output.fill(0);
                    return Err(LimiterError::SubHpViolation {
                        channel: ch,
                        measured_cdb: measured,
                        max_cdb: self.sub_hp_ceiling_cdb,
                        is_dc: false,
                    });
                }

                // Per-channel independent DC accumulator.
                let next_dc = beta_dc * self.dc_mean[ch] + self.dc_alpha * y;
                if !next_dc.is_finite() {
                    output.fill(0);
                    return Err(LimiterError::NonFiniteSample {
                        frame_index: frame_idx,
                    });
                }
                self.dc_mean[ch] = if next_dc.abs() < SUBNORMAL_FLOOR {
                    0.0
                } else {
                    next_dc
                };
                if self.dc_mean[ch].abs() > self.dc_cap_lin {
                    let measured = amp_to_cdb(self.dc_mean[ch].abs());
                    output.fill(0);
                    return Err(LimiterError::SubHpViolation {
                        channel: ch,
                        measured_cdb: measured,
                        max_cdb: self.dc_ceiling_cdb,
                        is_dc: true,
                    });
                }
            }
        }

        Ok(peak_abs)
    }
}

/// Complete Stage 2a (+ optional Stage 2b IV-sense) protection core embedded in
/// [`crate::limiter::SpeakerLimiter`].
#[derive(Debug, Clone)]
pub(crate) struct ProtectionCore {
    /// Mandatory pre-limiter 4th-order LR excursion HPF when `DspChain` did not already
    /// provide one at `>= excursion_hp_hz`.
    pre_excursion_hp: Option<([BiquadState; MAX_CHANNELS], [BiquadState; MAX_CHANNELS])>,
    lookahead1: LookaheadPeakStage,
    thermal_gov: ThermalGovernor,
    post_cleanup_hp: [BiquadState; MAX_CHANNELS],
    lookahead2: LookaheadPeakStage,
    verifier: OutputSafetyVerifier,
    thermal_sense: Option<ThermalSenseCore>,
    verifier_headroom_cdb: i32,
    block_dur_ns: u64,
    period_frames: usize,
    channels: usize,
    prev_out_is_silent: bool,
}

impl ProtectionCore {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        prot: &ProtectionConfig,
        thermal_sense_cfg: Option<&ThermalSenseConfig>,
        sample_rate_hz: u32,
        channels: usize,
        period_frames: usize,
        ceiling_cdb: i32,
        dsp_already_has_excursion_hp: bool,
    ) -> Result<Self, LimiterError> {
        prot.validate(sample_rate_hz, ceiling_cdb)?;

        let hp_coeffs = BiquadCoeffs::butterworth_highpass(sample_rate_hz, prot.excursion_hp_hz)?;
        let pre_excursion_hp = if dsp_already_has_excursion_hp {
            None
        } else {
            Some((
                [BiquadState::new(hp_coeffs); MAX_CHANNELS],
                [BiquadState::new(hp_coeffs); MAX_CHANNELS],
            ))
        };

        let peak_gov_cdb = ceiling_cdb.saturating_sub(prot.verifier_headroom_cdb);
        let rms_gov_cdb = prot
            .rms_ceiling_cdb
            .saturating_sub(prot.verifier_headroom_cdb);
        let peak_gov_lin = cdb_to_linear(peak_gov_cdb).clamp(0.0, 1.0);
        let rms_gov_lin = cdb_to_linear(rms_gov_cdb).clamp(0.0, 1.0);

        let l1 = prot.lookahead_frames / 2;
        let l2 = prot.lookahead_frames - l1;
        let lookahead1 =
            LookaheadPeakStage::new(l1, peak_gov_lin, prot.lookahead_release_ms, sample_rate_hz)?;
        let lookahead2 =
            LookaheadPeakStage::new(l2, peak_gov_lin, prot.lookahead_release_ms, sample_rate_hz)?;
        let post_cleanup_hp = [BiquadState::new(hp_coeffs); MAX_CHANNELS];
        let thermal_gov = ThermalGovernor::new(
            peak_gov_lin,
            rms_gov_lin,
            prot.thermal_tau_ms,
            sample_rate_hz,
        )?;
        let verifier = OutputSafetyVerifier::new(
            prot,
            thermal_sense_cfg.map(|ts| ts.max_rms_cdb.min(ceiling_cdb)),
            sample_rate_hz,
            channels,
            period_frames,
            ceiling_cdb,
        )?;
        let thermal_sense = match thermal_sense_cfg {
            Some(ts_cfg) => Some(ThermalSenseCore::new(
                ts_cfg,
                prot,
                sample_rate_hz,
                channels,
                period_frames,
                ceiling_cdb,
            )?),
            None => None,
        };
        let block_dur_ns =
            (period_frames as u64).saturating_mul(1_000_000_000) / u64::from(sample_rate_hz);

        Ok(Self {
            pre_excursion_hp,
            lookahead1,
            thermal_gov,
            post_cleanup_hp,
            lookahead2,
            verifier,
            thermal_sense,
            verifier_headroom_cdb: prot.verifier_headroom_cdb,
            block_dur_ns,
            period_frames,
            channels,
            prev_out_is_silent: true,
        })
    }

    fn apply_stage2b_decision(&mut self, dec: Stage2bRmsDecision) {
        let was_active = self.verifier.stage2b_active;
        let prev_ver_cap_cdb = self.verifier.rms_ceiling_cdb;
        let gov_target_cdb = dec
            .governor_rms_cap_cdb
            .saturating_sub(self.verifier_headroom_cdb)
            .max(MIN_CEILING_CDB);
        let gov_target_lin = cdb_to_linear(gov_target_cdb).clamp(0.0, 1.0);
        let falling_back = was_active && !dec.stage2b_active;
        self.thermal_gov.set_rms_target_sq(
            gov_target_lin * gov_target_lin,
            dec.instantaneous_pullback || falling_back,
        );
        if falling_back && prev_ver_cap_cdb > self.verifier.stage2a_rms_ceiling_cdb {
            let scale = cdb_to_linear(self.verifier.stage2a_rms_ceiling_cdb - prev_ver_cap_cdb)
                .clamp(0.0, 1.0);
            self.lookahead2.scale_queued_audio(self.channels, scale);
        }
        self.verifier
            .apply_stage2b_cap(dec.stage2b_active, dec.verifier_rms_cap_cdb);
    }

    pub(crate) fn set_playback_delay_periods(&mut self, periods: usize) {
        if let Some(ts) = self.thermal_sense.as_mut() {
            ts.set_playback_delay_periods(periods);
        }
    }

    pub(crate) fn record_playback_zero_block(&mut self) {
        if let Some(ts) = self.thermal_sense.as_mut() {
            ts.record_playback_zero_block();
        }
    }

    #[inline]
    pub(crate) fn has_thermal_sense(&self) -> bool {
        self.thermal_sense.is_some()
    }

    #[inline]
    pub(crate) fn sense_channels(&self) -> Option<usize> {
        self.thermal_sense.as_ref().map(ThermalSenseCore::sense_channels)
    }

    #[inline]
    pub(crate) fn max_sense_stall_periods(&self) -> Option<u32> {
        self.thermal_sense
            .as_ref()
            .map(ThermalSenseCore::max_sense_stall_periods)
    }

    #[inline]
    pub(crate) fn is_stage2b_latched_to_2a(&self) -> bool {
        self.thermal_sense
            .as_ref()
            .is_some_and(ThermalSenseCore::is_latched_to_stage2a)
    }

    pub(crate) fn note_sense_capture_started(&mut self) {
        if let Some(ts) = self.thermal_sense.as_mut() {
            ts.note_sense_capture_started();
            let dec = ts.current_decision();
            self.apply_stage2b_decision(dec);
        }
    }

    pub(crate) fn note_sense_capture_stopped(&mut self) {
        if let Some(ts) = self.thermal_sense.as_mut() {
            ts.note_sense_capture_stopped();
            let dec = ts.current_decision();
            self.apply_stage2b_decision(dec);
        }
    }

    pub(crate) fn record_playback_block(&mut self, quantized_playback: &[i32]) {
        if let Some(ts) = self.thermal_sense.as_mut() {
            ts.record_playback_block(quantized_playback);
        }
    }

    pub(crate) fn record_transient_sense_fault(&mut self, now_boottime_ns: u64) -> bool {
        if let Some(ts) = self.thermal_sense.as_mut() {
            let latched = ts.record_transient_fault(now_boottime_ns);
            let dec = ts.current_decision();
            self.apply_stage2b_decision(dec);
            latched
        } else {
            false
        }
    }

    pub(crate) fn process_sense_period(
        &mut self,
        sense_samples: &[i16],
        now_boottime_ns: u64,
    ) -> Result<Stage2bRmsDecision, SenseElectricalFault> {
        let Some(ts) = self.thermal_sense.as_mut() else {
            return Ok(Stage2bRmsDecision {
                stage2b_active: false,
                governor_rms_cap_cdb: self.verifier.stage2a_rms_ceiling_cdb,
                verifier_rms_cap_cdb: self.verifier.stage2a_rms_ceiling_cdb,
                instantaneous_pullback: false,
            });
        };
        let res = ts.process_sense_period(sense_samples, now_boottime_ns);
        match res {
            Ok(dec) => {
                self.apply_stage2b_decision(dec);
                Ok(dec)
            }
            Err(fault) => {
                ts.note_sense_capture_stopped();
                let dec = ts.current_decision();
                self.apply_stage2b_decision(dec);
                Err(fault)
            }
        }
    }

    #[inline]
    pub(crate) fn last_boottime_ns(&self) -> Option<u64> {
        self.thermal_gov.last_boottime_ns()
    }

    /// Returns `true` when the previous output block was silent AND both lookahead audio
    /// rings hold only silence, so governor and verifier agree on taking the idle-silence
    /// branch (`M3`).
    #[inline]
    pub(crate) fn is_tail_silent(&self) -> bool {
        let silent_lin = 0.5 / f64::from(i32::MAX);
        self.prev_out_is_silent
            && self.lookahead1.is_silent(self.channels, silent_lin)
            && self.lookahead2.is_silent(self.channels, silent_lin)
    }

    /// Record whether the verified quantized output block was silent (`peak_abs <= 1` LSB).
    #[inline]
    pub(crate) fn note_output_silence(&mut self, out_is_silent: bool) {
        self.prev_out_is_silent = out_is_silent;
    }

    /// Reset acoustic filters and lookahead audio delay lines (zero-replay invariant).
    /// NEVER resets persistent thermal energy in either governor or verifier!
    pub(crate) fn reset_audio_path(&mut self) {
        if let Some((hp1, hp2)) = self.pre_excursion_hp.as_mut() {
            for hp in hp1.iter_mut().take(self.channels) {
                hp.reset();
            }
            for hp in hp2.iter_mut().take(self.channels) {
                hp.reset();
            }
        }
        self.lookahead1.reset();
        for hp in self.post_cleanup_hp.iter_mut().take(self.channels) {
            hp.reset();
        }
        self.lookahead2.reset();
        self.verifier.reset_audio_filters();
        if let Some(ts) = self.thermal_sense.as_mut() {
            ts.reset_audio_path();
            let dec = ts.current_decision();
            self.apply_stage2b_decision(dec);
        }
        self.prev_out_is_silent = true;
    }

    /// Advance persistent thermal clocks on BOTH governor and verifier by real boottime.
    pub(crate) fn advance_thermal_clock(&mut self, now_boottime_ns: u64) {
        self.thermal_gov.advance_clock(now_boottime_ns);
        self.verifier.advance_clock(now_boottime_ns);
        if let Some(ts) = self.thermal_sense.as_mut() {
            ts.advance_thermal_clock(now_boottime_ns);
            let dec = ts.current_decision();
            self.apply_stage2b_decision(dec);
        }
    }

    /// Run mandatory pre-limiter 4th-order LR excursion HPF when `DspChain` did not run it.
    #[inline]
    pub(crate) fn process_pre_excursion_hp(&mut self, frame: &mut [f64]) -> bool {
        let Some((hp1, hp2)) = self.pre_excursion_hp.as_mut() else {
            return true;
        };
        for (ch, sample) in frame.iter_mut().enumerate() {
            let Some(v1) = hp1[ch].process_checked(*sample) else {
                return false;
            };
            let Some(v2) = hp2[ch].process_checked(v1) else {
                return false;
            };
            *sample = v2;
        }
        true
    }

    /// Prepare block-level lookahead drift refresh, Stage 2b wall-clock sense freshness
    /// verification (immediately withdrawing Stage 2b elevated RMS headroom BEFORE processing
    /// the block if sense has stalled or gone stale!), and thermal governor cooling factor.
    pub(crate) fn begin_block(&mut self, now_boottime_ns: u64, is_silent: bool) -> f64 {
        if let Some(ts) = self.thermal_sense.as_mut() {
            ts.check_freshness(now_boottime_ns);
            let dec = ts.current_decision();
            self.apply_stage2b_decision(dec);
        }
        self.lookahead1.refresh_avg_sum();
        self.lookahead2.refresh_avg_sum();
        self.thermal_gov.begin_block(
            now_boottime_ns,
            self.period_frames,
            self.block_dur_ns,
            is_silent,
        )
    }

    /// Process one output-scaled frame through Lookahead1 -> ThermalGovernor -> PostHP2 ->
    /// Lookahead2. All slow thermal gain modulation and Lookahead1 gain modulation are stripped
    /// by PostHP2 and any resulting phase-dispersion overshoot is absorbed by Lookahead2.
    /// Returns `Some(exiting_frame_ts)` or `None` on non-finite error.
    #[inline]
    pub(crate) fn process_post_scale_frame(
        &mut self,
        frame: &mut [f64],
        in_ts: u64,
        beta_cool: f64,
    ) -> Option<Option<u64>> {
        let ts1 = self.lookahead1.process_frame(frame, Some(in_ts))?;
        if !self.thermal_gov.process_frame(frame, beta_cool) {
            return None;
        }
        for (ch, sample) in frame.iter_mut().enumerate() {
            *sample = self.post_cleanup_hp[ch].process_checked(*sample)?;
        }
        let ts2 = self.lookahead2.process_frame(frame, ts1)?;
        Some(ts2)
    }

    /// Run the completely independent integer-sample output verifier on the final `i32` block.
    pub(crate) fn verify_output_block(
        &mut self,
        output: &mut [i32],
        now_boottime_ns: u64,
    ) -> Result<u32, LimiterError> {
        let peak_abs = self.verifier.verify_block(output, now_boottime_ns)?;
        if let Some(ts) = self.thermal_sense.as_mut() {
            ts.note_playback_activity(output, now_boottime_ns);
        }
        Ok(peak_abs)
    }

    /// Expose governor thermal energy per channel for deterministic tests.
    #[cfg(test)]
    pub(crate) fn governor_thermal_energy(&self) -> [f64; MAX_CHANNELS] {
        self.thermal_gov.thermal_energy
    }

    /// Expose verifier thermal energy per channel for deterministic tests.
    #[cfg(test)]
    pub(crate) fn verifier_thermal_energy(&self) -> [f64; MAX_CHANNELS] {
        self.verifier.thermal_energy
    }

    /// Expose governor thermal energy mutably for adversarial cold-start / bypass tests.
    #[cfg(test)]
    pub(crate) fn force_cold_governor_for_test(&mut self) {
        self.thermal_gov.thermal_energy = [0.0; MAX_CHANNELS];
        self.thermal_gov.in_short_power = [0.0; MAX_CHANNELS];
        self.thermal_gov.gain = 1.0;
    }

    /// Expose lookahead1 ring buffer inspection for zero-replay tests.
    #[cfg(test)]
    pub(crate) fn lookahead_buffers_are_zeroed(&self) -> bool {
        let z1 = self.lookahead1.audio_ring[..self.lookahead1.delay_frames]
            .iter()
            .all(|f| f.iter().all(|&s| s == 0.0))
            && self.lookahead1.ts_ring[..self.lookahead1.delay_frames]
                .iter()
                .all(Option::is_none);
        let z2 = self.lookahead2.audio_ring[..self.lookahead2.delay_frames]
            .iter()
            .all(|f| f.iter().all(|&s| s == 0.0))
            && self.lookahead2.ts_ring[..self.lookahead2.delay_frames]
                .iter()
                .all(Option::is_none);
        z1 && z2
    }

    #[cfg(test)]
    pub(crate) fn thermal_sense_ref_for_test(&self) -> Option<&ThermalSenseCore> {
        self.thermal_sense.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn thermal_sense_mut_for_test(&mut self) -> Option<&mut ThermalSenseCore> {
        self.thermal_sense.as_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::{DspConfig, EqBandConfig, EqBandKind};
    use crate::limiter::{LimiterConfig, SpeakerLimiter};

    const BLOCK_NS: u64 = 5_333_333;

    fn j313_stage2a_protection() -> ProtectionConfig {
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

    fn stage2a_limiter_cfg(dsp: Option<DspConfig>) -> LimiterConfig {
        LimiterConfig {
            sample_rate_hz: 48_000,
            channels: 2,
            period_frames: 256,
            ceiling_cdb: -1500,
            dc_blocker_hz: 20,
            idle_release_ms: 500,
            dsp,
            protection: Some(j313_stage2a_protection()),
            thermal_sense: None,
        }
    }

    fn square_block(n: usize, channels: usize, half_period: usize, left_only: bool) -> Vec<i32> {
        let mut buf = vec![0_i32; n];
        for (f, frame) in buf.chunks_exact_mut(channels).enumerate() {
            let v = if (f / half_period).is_multiple_of(2) {
                i32::MAX
            } else {
                -i32::MAX
            };
            frame[0] = v;
            if channels > 1 {
                frame[1] = if left_only { 0 } else { v };
            }
        }
        buf
    }

    #[test]
    fn hot_start_bounds_first_burst_immediately_and_cold_bypass_trips_verifier() {
        let cfg = stage2a_limiter_cfg(None);
        let n = cfg.block_samples();
        // 6 kHz full-scale square wave (40x above 150 Hz HPF -> near-0 dB crest factor,
        // so without thermal limiting its RMS sits at ~-15.5 dBFS, +2.5 dB over -18.00 dBFS).
        let sq = square_block(n, 2, 4, false);
        let mut out = vec![0_i32; n];

        // 1. Freshly constructed Stage 2a limiter starts HOT on both governor and verifier.
        let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct stage2a");
        let prot = lim.protection_ref_for_test().unwrap();
        let gov_target_sq = cdb_to_linear(-1850).powi(2);
        let ver_cap_sq = cdb_to_linear(-1800).powi(2);
        assert!(
            (prot.governor_thermal_energy()[0] - gov_target_sq).abs() < 1e-12,
            "governor must initialize HOT at -18.50 dBFS"
        );
        assert!(
            (prot.verifier_thermal_energy()[0] - gov_target_sq).abs() < 1e-12
                && prot.verifier_thermal_energy()[0] > 0.89 * ver_cap_sq,
            "verifier must initialize HOT at exact rms_target_sq (89.1% of -18.00 dBFS cap)"
        );

        // Process 2 seconds of full-scale square wave from t=0: NEVER violates verifier,
        // and block-by-block RMS stays strictly below -18.00 dBFS from block 0!
        let mut now_ns = 1_000_000_000_u64;
        let max_peak_gov = max_sample_for_cdb(-1500);
        for blk in 0..375_u64 {
            let b = lim
                .process_block_at(&sq, &mut out, now_ns)
                .expect("hot-start square wave must never violate");
            assert!(b.peak_abs() <= max_peak_gov);
            // Codex M5: compute independent per-channel RMS of emitted block from blk >= 0.
            let mut sum_sq_l = 0.0_f64;
            for f in b.samples().as_chunks::<2>().0 {
                let s = f64::from(f[0]) / f64::from(i32::MAX);
                sum_sq_l += s * s;
            }
            let rms_db = 10.0 * (sum_sq_l / 256.0).log10();
            assert!(
                rms_db <= -18.0,
                "hot-start block {blk} RMS {rms_db:.2} dBFS exceeded -18.00 dBFS!"
            );
            now_ns += BLOCK_NS;
        }

        // 2. RED proof: if governor is forced cold (simulating a cold-start bug), a full-scale
        //    square wave runs at -15.5 dBFS RMS and the independent hot-start verifier catches
        //    it fail-closed with ThermalViolation and zeroes the output buffer!
        let mut broken = SpeakerLimiter::new(cfg).expect("construct");
        broken.protection_mut_for_test().unwrap().force_cold_governor_for_test();
        let mut now_bad = 2_000_000_000_u64;
        let mut caught = false;
        for _ in 0..200 {
            match broken.process_block_at(&sq, &mut out, now_bad) {
                Ok(_) => now_bad += BLOCK_NS,
                Err(LimiterError::ThermalViolation { channel, .. }) => {
                    assert_eq!(channel, 0);
                    assert!(out.iter().all(|&s| s == 0), "output must be zeroed on violation");
                    caught = true;
                    break;
                }
                Err(other) => panic!("unexpected error: {other}"),
            }
        }
        assert!(
            caught,
            "independent hot-start verifier MUST catch cold-start governor bypass! (gov_e={:?} ver_e={:?} cap={ver_cap_sq})",
            broken.protection_ref_for_test().unwrap().governor_thermal_energy()[0],
            broken.protection_ref_for_test().unwrap().verifier_thermal_energy()[0],
        );
    }

    #[test]
    fn heat_persists_across_silence_release_and_reset_and_rejects_backward_clock() {
        let cfg = stage2a_limiter_cfg(None);
        let n = cfg.block_samples();
        let sq = square_block(n, 2, 24, false);
        let silence = vec![0_i32; n];
        let mut out = vec![0_i32; n];

        let mut lim = SpeakerLimiter::new(cfg).expect("construct");
        let mut now_ns = 10_000_000_000_u64;

        // Heat up for 2 seconds.
        for _ in 0..375 {
            lim.process_block_at(&sq, &mut out, now_ns).expect("burst 1");
            now_ns += BLOCK_NS;
        }
        let e_gov_before = lim.protection_ref_for_test().unwrap().governor_thermal_energy()[0];
        let e_ver_before = lim.protection_ref_for_test().unwrap().verifier_thermal_energy()[0];

        // 1. Backward clock jump during 500 ms of silence MUST cause ZERO cooling!
        let mut backward_ns = now_ns;
        for _ in 0..94 {
            backward_ns = backward_ns.saturating_sub(BLOCK_NS);
            lim.process_block_at(&silence, &mut out, backward_ns)
                .expect("backward silence");
        }
        let e_gov_back = lim.protection_ref_for_test().unwrap().governor_thermal_energy()[0];
        let e_ver_back = lim.protection_ref_for_test().unwrap().verifier_thermal_energy()[0];
        assert!(
            e_gov_back >= e_gov_before * 0.999,
            "backward clock cooled governor: {e_gov_back} < {e_gov_before}"
        );
        assert!(
            e_ver_back >= e_ver_before * 0.999,
            "backward clock cooled verifier: {e_ver_back} < {e_ver_before}"
        );

        // 2. Anomalous huge forward jump (> 365 days) MUST cause ZERO cooling!
        lim.advance_thermal_clock(now_ns.saturating_add(MAX_VALID_THERMAL_DT_NS + 1_000_000));
        let e_gov_anom = lim.protection_ref_for_test().unwrap().governor_thermal_energy()[0];
        assert!(
            e_gov_anom >= e_gov_before * 0.999,
            "anomalous jump cooled governor: {e_gov_anom} < {e_gov_before}"
        );

        // 3. Explicit reset() (lease release / capture re-prepare) MUST zero lookahead buffers
        //    but NEVER reset persistent thermal energy!
        lim.reset();
        assert!(
            lim.protection_ref_for_test().unwrap().lookahead_buffers_are_zeroed(),
            "reset() must zero lookahead audio delay buffers"
        );
        let e_gov_reset = lim.protection_ref_for_test().unwrap().governor_thermal_energy()[0];
        let e_ver_reset = lim.protection_ref_for_test().unwrap().verifier_thermal_energy()[0];
        assert_eq!(e_gov_reset, e_gov_anom, "reset() must preserve governor thermal state");
        assert_eq!(e_ver_reset, e_ver_back, "reset() must preserve verifier thermal state");

        // 4. Real 500 ms silence release (94 silent blocks advancing boottime by 501.3 ms):
        //    decays strictly by exp(-0.5013 / 3.0) ~= 0.846 (retains ~85% of heat!).
        for blk in 0..94 {
            now_ns += BLOCK_NS;
            let b = lim
                .process_block_at(&silence, &mut out, now_ns)
                .expect("real silence");
            assert_eq!(b.should_release_for_silence(), blk == 93);
        }
        let e_gov_after_500ms = lim.protection_ref_for_test().unwrap().governor_thermal_energy()[0];
        let expected_ratio = (-(94.0 * BLOCK_NS as f64 * 1e-9) / 3.0).exp();
        let actual_ratio = e_gov_after_500ms / e_gov_reset;
        assert!(
            (actual_ratio - expected_ratio).abs() < 0.02,
            "500 ms real silence decay ratio {actual_ratio:.4} != expected {expected_ratio:.4}"
        );
        assert!(
            actual_ratio > 0.80,
            "500 ms silence release must NOT forget heat (ratio={actual_ratio:.4})"
        );

        // 5. Real 30 s system sleep via advance_thermal_clock decays realistically (~exp(-10)).
        now_ns += 30_000_000_000;
        lim.advance_thermal_clock(now_ns);
        let e_gov_after_sleep = lim.protection_ref_for_test().unwrap().governor_thermal_energy()[0];
        assert!(
            e_gov_after_sleep < e_gov_after_500ms * 0.001,
            "30 s real boottime sleep should realistically cool thermal state"
        );
    }

    #[test]
    fn independent_verifier_catches_injected_peak_thermal_sub_hp_and_dc_violations() {
        let prot = j313_stage2a_protection();
        let n = 256 * 2;
        let mut out = vec![0_i32; n];

        // 1. Injected peak violation (> -15.00 dBFS).
        let mut v_peak = OutputSafetyVerifier::new(&prot, None, 48_000, 2, 256, -1500).unwrap();
        let max_s = max_sample_for_cdb(-1500) as i32;
        out.fill(0);
        out[42] = max_s + 1;
        let err = v_peak.verify_block(&mut out, 1_000_000_000).unwrap_err();
        assert_eq!(
            err,
            LimiterError::CeilingViolation {
                sample_index: 42,
                abs_sample: (max_s + 1) as u32,
                max_allowed: max_s as u32,
            }
        );
        assert!(out.iter().all(|&s| s == 0), "output must be zeroed on CeilingViolation");

        // 2. Injected single-channel (mono right-only) thermal RMS violation (-16.00 dBFS > -18.00 dBFS).
        let mut v_th = OutputSafetyVerifier::new(&prot, None, 48_000, 2, 256, -1500).unwrap();
        let amp_minus_16 = (cdb_to_linear(-1600) * f64::from(i32::MAX)) as i32;
        let mut now_ns = 1_000_000_000_u64;
        let mut caught_th = false;
        for _ in 0..200 {
            for (f, frame) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let s = if (f / 24).is_multiple_of(2) { amp_minus_16 } else { -amp_minus_16 };
                frame[0] = 0; // Left silent — proves per-channel MAX, NEVER stereo mean!
                frame[1] = s;
            }
            match v_th.verify_block(&mut out, now_ns) {
                Ok(_) => now_ns += BLOCK_NS,
                Err(LimiterError::ThermalViolation { channel, .. }) => {
                    assert_eq!(channel, 1, "must report overloaded right channel");
                    assert!(out.iter().all(|&s| s == 0), "output must be zeroed on ThermalViolation");
                    caught_th = true;
                    break;
                }
                Err(other) => panic!("unexpected error: {other}"),
            }
        }
        assert!(caught_th, "verifier MUST catch mono-channel thermal overload");

        // 3. Injected sub-HP 40 Hz sine at -19.00 dBFS RMS (within peak & thermal caps,
        //    but ABOVE -22.00 dBFS sub-HP cap!).
        let mut v_sub = OutputSafetyVerifier::new(&prot, None, 48_000, 2, 256, -1500).unwrap();
        let amp_40hz = cdb_to_linear(-1900) * std::f64::consts::SQRT_2 * f64::from(i32::MAX);
        let mut now_sub = 1_000_000_000_u64;
        let mut caught_sub = false;
        for blk in 0..150_u64 {
            for (f, frame) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let t = (blk * 256 + f as u64) as f64 / 48_000.0;
                let s = ((2.0 * PI * 40.0 * t).sin() * amp_40hz).round() as i32;
                frame[0] = s;
                frame[1] = 0;
            }
            match v_sub.verify_block(&mut out, now_sub) {
                Ok(_) => now_sub += BLOCK_NS,
                Err(LimiterError::SubHpViolation { channel, is_dc, .. }) => {
                    assert_eq!(channel, 0);
                    assert!(!is_dc, "40 Hz sine should trip sub-HP band check");
                    assert!(out.iter().all(|&s| s == 0), "output must be zeroed on SubHpViolation");
                    caught_sub = true;
                    break;
                }
                Err(other) => panic!("unexpected error: {other}"),
            }
        }
        assert!(caught_sub, "verifier MUST catch sub-HP 40 Hz energy");

        // 4. Injected pure DC offset at -26.00 dBFS (below -22.00 dBFS sub-HP RMS,
        //    but above -28.00 dBFS DC accumulator cap!).
        let mut v_dc = OutputSafetyVerifier::new(&prot, None, 48_000, 2, 256, -1500).unwrap();
        let dc_val = (cdb_to_linear(-2600) * f64::from(i32::MAX)) as i32;
        let mut now_dc = 1_000_000_000_u64;
        let mut caught_dc = false;
        for _ in 0..150 {
            for frame in out.as_chunks_mut::<2>().0 {
                frame[0] = 0;
                frame[1] = dc_val;
            }
            match v_dc.verify_block(&mut out, now_dc) {
                Ok(_) => now_dc += BLOCK_NS,
                Err(LimiterError::SubHpViolation { channel, is_dc, .. }) => {
                    assert_eq!(channel, 1);
                    assert!(is_dc, "constant DC should trip DC accumulator check");
                    assert!(out.iter().all(|&s| s == 0), "output must be zeroed on DC SubHpViolation");
                    caught_dc = true;
                    break;
                }
                Err(other) => panic!("unexpected error: {other}"),
            }
        }
        assert!(caught_dc, "verifier MUST catch sustained DC offset");
    }

    #[test]
    fn asymmetric_pulses_40hz_sine_and_plus_12db_eq_stay_clean_without_hard_clipping() {
        let dsp = DspConfig {
            excursion_hp_hz: Some(150),
            eq: vec![
                EqBandConfig {
                    kind: EqBandKind::Peaking,
                    freq_hz: 1_000.0,
                    q: 2.0,
                    gain_db: 6.0,
                },
                EqBandConfig {
                    kind: EqBandKind::Peaking,
                    freq_hz: 4_000.0,
                    q: 1.5,
                    gain_db: 6.0,
                },
            ],
            envelope: None,
        };
        let cfg = stage2a_limiter_cfg(Some(dsp));
        let n = cfg.block_samples();
        let mut input = vec![0_i32; n];
        let mut output = vec![0_i32; n];
        let mut lim = SpeakerLimiter::new(cfg).expect("construct");
        let hard_clamp_sample = max_sample_for_cdb(-1500);
        // Governor targets -15.50 dBFS (0.50 dB below hard clamp), proving lookahead smoothly
        // absorbs peaks without ever hitting the emergency hard clamp!
        let gov_peak_upper = max_sample_for_cdb(-1545);
        let mut now_ns = 1_000_000_000_u64;

        // 1. Asymmetric pulses (positive narrow spikes + small negative pedestal, 50 Hz rep rate).
        for blk in 0..200_u64 {
            for (f, frame) in input.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let idx = (blk * 256 + f as u64) % 960; // 50 Hz repetition
                let v = if idx < 80 {
                    i32::MAX
                } else {
                    -(i32::MAX / 11)
                };
                frame[0] = v;
                frame[1] = v;
            }
            let b = lim
                .process_block_at(&input, &mut output, now_ns)
                .expect("asymmetric pulse must pass cleanly");
            assert!(
                b.peak_abs() <= gov_peak_upper && b.peak_abs() < hard_clamp_sample,
                "lookahead must hold asymmetric peaks ({}) strictly below hard clamp ({hard_clamp_sample})",
                b.peak_abs()
            );
            now_ns += BLOCK_NS;
        }

        // 2. Sub-resonance full-scale 40 Hz sine wave.
        for blk in 0..200_u64 {
            for (f, frame) in input.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let t = (blk * 256 + f as u64) as f64 / 48_000.0;
                let s = ((2.0 * PI * 40.0 * t).sin() * f64::from(i32::MAX)).round() as i32;
                frame.fill(s);
            }
            let b = lim
                .process_block_at(&input, &mut output, now_ns)
                .expect("40 Hz sine must pass cleanly");
            assert!(b.peak_abs() <= gov_peak_upper);
            now_ns += BLOCK_NS;
        }

        // 3. Full-scale 1 kHz + 4 kHz chord hitting +12 dB EQ boost.
        for blk in 0..200_u64 {
            for (f, frame) in input.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let t = (blk * 256 + f as u64) as f64 / 48_000.0;
                let s = (0.5 * (2.0 * PI * 1_000.0 * t).sin()
                    + 0.5 * (2.0 * PI * 4_000.0 * t).sin())
                    * f64::from(i32::MAX);
                frame.fill(s.round() as i32);
            }
            let b = lim
                .process_block_at(&input, &mut output, now_ns)
                .expect("+12 dB EQ chord must pass cleanly");
            assert!(
                b.peak_abs() <= gov_peak_upper && b.peak_abs() < hard_clamp_sample,
                "+12 dB EQ peak {} hit hard clamp {hard_clamp_sample}",
                b.peak_abs()
            );
            now_ns += BLOCK_NS;
        }
    }

    #[test]
    fn h1_three_period_burst_delivery_does_not_trip_thermal_violation() {
        // Red-before-fix proof for H1: continuous 0 dBFS 6 kHz square wave delivered in
        // 3-period PipeWire bursts (dt = [15.8 ms, 0.1 ms, 0.1 ms]) on j313 default Stage 2a
        // config must NEVER falsely trip ThermalViolation (also checks 4-period 1024f quantum).
        let cfg = stage2a_limiter_cfg(None);
        let n = cfg.block_samples();
        let sq = square_block(n, 2, 4, false);
        let mut out = vec![0_i32; n];

        let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct stage2a");
        let burst_dts = [15_800_000_u64, 100_000_u64, 100_000_u64];
        let mut now_ns = 1_000_000_000_u64;
        let cap_sq = cdb_to_linear(-1800).powi(2);
        let mut max_ver_ratio = 0.0_f64;
        let mut max_gov_ratio = 0.0_f64;
        let target_sq = cdb_to_linear(-1850).powi(2);
        for blk in 0..2400_usize {
            now_ns += burst_dts[blk % 3];
            lim.process_block_at(&sq, &mut out, now_ns)
                .unwrap_or_else(|e| panic!("H1 3-period burst block {blk} failed: {e}"));
            let p = lim.protection_ref_for_test().unwrap();
            max_ver_ratio = max_ver_ratio.max(p.verifier_thermal_energy()[0] / cap_sq);
            max_gov_ratio = max_gov_ratio.max(p.governor_thermal_energy()[0] / target_sq);
        }
        // Governor thermal energy must stay tightly regulated near target (not inflated by
        // spurious inter-burst in_short_power decay!).
        assert!(
            max_gov_ratio < 1.05 && max_ver_ratio < 1.0,
            "H1: thermal ratio drifted under 3-period bursts (gov={max_gov_ratio:.4}, ver={max_ver_ratio:.4})"
        );

        // Also test 4-period PipeWire 1024-frame quantum bursts [21.0 ms, 0.1 ms, 0.1 ms, 0.1 ms].
        let mut lim4 = SpeakerLimiter::new(cfg).expect("construct stage2a 4p");
        let burst4_dts = [21_000_000_u64, 100_000_u64, 100_000_u64, 100_000_u64];
        let mut now4 = 1_000_000_000_u64;
        for blk in 0..2400_usize {
            now4 += burst4_dts[blk % 4];
            lim4.process_block_at(&sq, &mut out, now4)
                .unwrap_or_else(|e| panic!("H1 4-period burst block {blk} failed: {e}"));
        }
    }

    #[test]
    fn h2_back_to_back_startup_bursts_at_min_tau_and_headroom_pass_and_cold_bypass_still_trips() {
        // Red-before-fix proof for H2: back-to-back startup bursts (dt = 100_000 ns for 4 blocks
        // after block 0) at minimum tau = 500 ms and minimum headroom = 25 cdB must NOT falsely
        // trip ThermalViolation, while cold-start bypass STILL trips ThermalViolation.
        let prot = ProtectionConfig {
            excursion_hp_hz: 150,
            rms_ceiling_cdb: -1800,
            thermal_tau_ms: 500,
            lookahead_frames: 96,
            lookahead_release_ms: 60,
            verifier_headroom_cdb: 25,
            sub_hp_ceiling_cdb: -2200,
        };
        let cfg = LimiterConfig {
            sample_rate_hz: 48_000,
            channels: 2,
            period_frames: 256,
            ceiling_cdb: -1500,
            dc_blocker_hz: 20,
            idle_release_ms: 500,
            dsp: None,
            protection: Some(prot),
            thermal_sense: None,
        };
        let n = cfg.block_samples();
        let sq = square_block(n, 2, 4, false);
        let mut out = vec![0_i32; n];

        let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct min-tau stage2a");
        // Verify first block does NOT grant spurious cooling before real elapsed boottime (Codex M1)
        // and verifier hot-start matches governor's exact rms_target_sq (Codex H1).
        let target_sq = cdb_to_linear(-1825).powi(2);
        let ver_init = lim.protection_ref_for_test().unwrap().verifier_thermal_energy()[0];
        assert!(
            (ver_init - target_sq).abs() < 1e-12,
            "H2/Codex H1: verifier must hot-start at exact rms_target_sq ({target_sq}), got {ver_init}"
        );
        let mut now_ns = 1_000_000_000_u64;
        for blk in 0..5_usize {
            if blk > 0 {
                now_ns += 100_000;
            }
            lim.process_block_at(&sq, &mut out, now_ns)
                .unwrap_or_else(|e| panic!("H2 startup burst block {blk} failed: {e}"));
        }
        for blk in 5..100_usize {
            now_ns += BLOCK_NS;
            lim.process_block_at(&sq, &mut out, now_ns)
                .unwrap_or_else(|e| panic!("H2 post-startup block {blk} failed: {e}"));
        }

        // Cold-start governor bypass MUST still trip ThermalViolation promptly.
        let mut broken = SpeakerLimiter::new(cfg).expect("construct");
        broken
            .protection_mut_for_test()
            .unwrap()
            .force_cold_governor_for_test();
        let mut now_bad = 2_000_000_000_u64;
        let mut caught = false;
        for _ in 0..100 {
            match broken.process_block_at(&sq, &mut out, now_bad) {
                Ok(_) => now_bad += BLOCK_NS,
                Err(LimiterError::ThermalViolation { channel: 0, .. }) => {
                    assert!(out.iter().all(|&s| s == 0));
                    caught = true;
                    break;
                }
                Err(other) => panic!("unexpected error: {other}"),
            }
        }
        assert!(caught, "cold-start governor bypass must still trip ThermalViolation");
    }

    #[test]
    fn m2_sub_hp_and_dc_meters_decay_at_sample_rate_not_burst_dt() {
        // Red-before-fix proof for Codex M2: legal -22.25 dBFS 40 Hz sine (below -22.00 dBFS
        // sub-HP cap) warmed to steady state then delivered in burst timing [0.1 ms x 4, 21.0 ms]
        // must NOT falsely trip SubHpViolation due to beta_sub ~= 1.0 during 0.1 ms bursts.
        let prot = j313_stage2a_protection();
        let mut v = OutputSafetyVerifier::new(&prot, None, 48_000, 2, 256, -1500).unwrap();
        let n = 256 * 2;
        let mut out = vec![0_i32; n];
        let amp = cdb_to_linear(-2225) * std::f64::consts::SQRT_2 * f64::from(i32::MAX);
        let burst_dts = [100_000_u64, 100_000_u64, 100_000_u64, 21_000_000_u64];
        let mut now_ns = 1_000_000_000_u64;
        for blk in 0..400_u64 {
            now_ns += if blk < 150 {
                BLOCK_NS
            } else {
                burst_dts[((blk - 150) as usize) % 4]
            };
            for (f, frame) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let t = (blk * 256 + f as u64) as f64 / 48_000.0;
                let s = ((2.0 * PI * 40.0 * t).sin() * amp).round() as i32;
                frame[0] = s;
                frame[1] = s;
            }
            v.verify_block(&mut out, now_ns)
                .unwrap_or_else(|e| panic!("M2 burst sub-HP block {blk} failed: {e}"));
        }
    }

    #[test]
    fn m2_high_crest_step_transition_does_not_overshoot_verifier() {
        // Red-before-fix proof for M2: high crest ratio (-15 dBFS peak / -25 dBFS RMS),
        // short tau = 500 ms, tight headroom = 25 cdB; warm up at -25.5 dBFS so gain releases
        // toward 1.0 while thermal_energy sits near target, then slam 0 dBFS square wave.
        let prot = ProtectionConfig {
            excursion_hp_hz: 150,
            rms_ceiling_cdb: -2500,
            thermal_tau_ms: 500,
            lookahead_frames: 96,
            lookahead_release_ms: 60,
            verifier_headroom_cdb: 25,
            sub_hp_ceiling_cdb: -2900,
        };
        let cfg = LimiterConfig {
            sample_rate_hz: 48_000,
            channels: 2,
            period_frames: 256,
            ceiling_cdb: -1500,
            dc_blocker_hz: 20,
            idle_release_ms: 500,
            dsp: None,
            protection: Some(prot),
            thermal_sense: None,
        };
        let n = cfg.block_samples();
        let sq = square_block(n, 2, 4, false);
        // Input scaled by -10.5 dB -> after -15 dB Stage 1 gain = -25.5 dBFS (< -25.25 target),
        // keeping thermal_energy at ~0.94 * target while gain releases all the way to 1.0!
        let quiet_scale = cdb_to_linear(-1050);
        let quiet_sq: Vec<i32> = sq
            .iter()
            .map(|&s| (f64::from(s) * quiet_scale).round() as i32)
            .collect();
        let mut out = vec![0_i32; n];
        let mut lim = SpeakerLimiter::new(cfg).expect("construct high-crest limiter");

        let mut now_ns = 1_000_000_000_u64;
        for _ in 0..300 {
            lim.process_block_at(&quiet_sq, &mut out, now_ns)
                .expect("quiet prelude");
            now_ns += BLOCK_NS;
        }
        for blk in 0..150_usize {
            lim.process_block_at(&sq, &mut out, now_ns)
                .unwrap_or_else(|e| panic!("M2 high-crest step block {blk} failed: {e}"));
            now_ns += BLOCK_NS;
        }
    }

    #[test]
    fn verifier_rejects_mismatched_buffer_length_and_zeroes_output() {
        let prot = j313_stage2a_protection();
        let mut v = OutputSafetyVerifier::new(&prot, None, 48_000, 2, 256, -1500).unwrap();
        let mut short_out = vec![123_456_i32; 256]; // expected 512
        let err = v
            .verify_block(&mut short_out, 1_000_000_000)
            .expect_err("mismatched output length must fail closed");
        assert_eq!(
            err,
            LimiterError::InvalidBufferLength {
                expected: 512,
                got_in: 512,
                got_out: 256,
            }
        );
        assert!(
            short_out.iter().all(|&s| s == 0),
            "verify_block must zero mismatched output buffer"
        );
    }

    #[test]
    fn codex_m5_reset_while_lookahead_loud_zeroes_rings_and_preserves_thermal() {
        let cfg = stage2a_limiter_cfg(None);
        let n = cfg.block_samples();
        let sq = square_block(n, 2, 4, false);
        let silence = vec![0_i32; n];
        let mut out = vec![0_i32; n];
        let mut lim = SpeakerLimiter::new(cfg).expect("construct");
        let mut now_ns = 1_000_000_000_u64;

        // Drive loud audio so lookahead1 & lookahead2 are fully populated with loud frames.
        for _ in 0..40 {
            lim.process_block_at(&sq, &mut out, now_ns).expect("loud");
            now_ns += BLOCK_NS;
        }
        assert!(
            !lim.protection_ref_for_test()
                .unwrap()
                .lookahead_buffers_are_zeroed(),
            "lookahead rings must be populated with loud audio before reset()"
        );
        let e_gov_before = lim.protection_ref_for_test().unwrap().governor_thermal_energy()[0];
        let e_ver_before = lim.protection_ref_for_test().unwrap().verifier_thermal_energy()[0];

        // Explicit reset() while lookahead is LOUD: must zero rings (zero-replay) AND preserve heat!
        lim.reset();
        assert!(
            lim.protection_ref_for_test()
                .unwrap()
                .lookahead_buffers_are_zeroed(),
            "reset() while loud must zero both lookahead rings"
        );
        assert_eq!(
            lim.protection_ref_for_test().unwrap().governor_thermal_energy()[0],
            e_gov_before,
            "reset() while loud must preserve governor thermal energy"
        );
        assert_eq!(
            lim.protection_ref_for_test().unwrap().verifier_thermal_energy()[0],
            e_ver_before,
            "reset() while loud must preserve verifier thermal energy"
        );
        let b_sil = lim
            .process_block_at(&silence, &mut out, now_ns)
            .expect("post-reset silence");
        assert!(
            b_sil.samples().iter().all(|&s| s == 0),
            "zero-replay: silence after reset() while loud must emit exact zeros"
        );
    }

    #[test]
    fn codex_m5_independent_dc_and_sub_hp_checks_on_harmonics_transition_band_and_single_plus_12db_eq() {
        // Independent residual DC and sub-HP LR4 RMS evaluator on quantized i32 output.
        let lp_coeffs = butterworth_lowpass(48_000, 150).unwrap();
        let inv_fs = 1.0 / f64::from(i32::MAX);
        let sub_hp_cap_db = -22.0_f64;
        let dc_cap_db = -28.0_f64;

        let check_wave = |label: &str, dsp: Option<DspConfig>, gen: &dyn Fn(u64) -> f64| {
            let cfg = stage2a_limiter_cfg(dsp);
            let n = cfg.block_samples();
            let mut input = vec![0_i32; n];
            let mut output = vec![0_i32; n];
            let mut lim = SpeakerLimiter::new(cfg).expect("construct");
            let hard_clamp = max_sample_for_cdb(-1500);
            let gov_upper = max_sample_for_cdb(-1545);
            let mut lp1 = BiquadState::new(lp_coeffs);
            let mut lp2 = BiquadState::new(lp_coeffs);
            let mut sum_dc = 0.0_f64;
            let mut sum_sub_sq = 0.0_f64;
            let mut measured_frames = 0_usize;
            let mut now_ns = 1_000_000_000_u64;

            for blk in 0..250_u64 {
                for (f, frame) in input.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                    let s = (gen(blk * 256 + f as u64).clamp(-1.0, 1.0) * f64::from(i32::MAX))
                        .round() as i32;
                    frame[0] = s;
                    frame[1] = s;
                }
                let b = lim
                    .process_block_at(&input, &mut output, now_ns)
                    .unwrap_or_else(|e| panic!("{label} block {blk} failed: {e}"));
                assert!(
                    b.peak_abs() <= gov_upper && b.peak_abs() < hard_clamp,
                    "{label}: peak {} hit hard clamp {hard_clamp}",
                    b.peak_abs()
                );
                for frame in b.samples().as_chunks::<2>().0 {
                    let y = f64::from(frame[0]) * inv_fs;
                    let v1 = lp1.process_checked(y).unwrap();
                    let v2 = lp2.process_checked(v1).unwrap();
                    if blk >= 50 {
                        sum_dc += y;
                        sum_sub_sq += v2 * v2;
                        measured_frames += 1;
                    }
                }
                now_ns += BLOCK_NS;
            }
            let dc_abs = (sum_dc / measured_frames as f64).abs();
            let dc_db = if dc_abs > 0.0 {
                20.0 * dc_abs.log10()
            } else {
                -200.0
            };
            let sub_rms_db = 10.0 * ((sum_sub_sq / measured_frames as f64).max(1e-20)).log10();
            assert!(
                dc_db < dc_cap_db,
                "{label}: independent residual DC {dc_db:.2} dBFS exceeded {dc_cap_db:.2} dBFS"
            );
            assert!(
                sub_rms_db < sub_hp_cap_db,
                "{label}: independent sub-HP LR4 RMS {sub_rms_db:.2} dBFS exceeded {sub_hp_cap_db:.2} dBFS"
            );
        };

        // 1. Asymmetric >= 200 Hz harmonic sum: sum_{k=1}^{10} cos(2*pi*200*k*t) (strongly
        //    positive-peaked crest factor with zero input DC, testing nonlinear gain-mod DC!).
        check_wave("asymmetric_200hz_harmonics", None, &|idx| {
            let t = idx as f64 / 48_000.0;
            let mut sum = 0.0_f64;
            for k in 1..=10 {
                sum += (2.0 * PI * 200.0 * (k as f64) * t).cos();
            }
            sum / 10.0
        });

        // 2. Transition-band 110 Hz and 130 Hz sines and squares with j313-style EQ above 150 Hz.
        let j313_eq = DspConfig {
            excursion_hp_hz: Some(150),
            eq: vec![
                EqBandConfig {
                    kind: EqBandKind::Peaking,
                    freq_hz: 220.0,
                    q: 1.5,
                    gain_db: 4.0,
                },
                EqBandConfig {
                    kind: EqBandKind::Peaking,
                    freq_hz: 800.0,
                    q: 2.0,
                    gain_db: -3.0,
                },
                EqBandConfig {
                    kind: EqBandKind::HighShelf,
                    freq_hz: 6_000.0,
                    q: FRAC_1_SQRT_2,
                    gain_db: 3.0,
                },
            ],
            envelope: None,
        };
        check_wave("110hz_sine_j313_eq", Some(j313_eq.clone()), &|idx| {
            (2.0 * PI * 110.0 * idx as f64 / 48_000.0).sin()
        });
        check_wave("130hz_sine_j313_eq", Some(j313_eq.clone()), &|idx| {
            (2.0 * PI * 130.0 * idx as f64 / 48_000.0).sin()
        });
        check_wave("120hz_square_j313_eq", Some(j313_eq), &|idx| {
            if (2.0 * PI * 120.0 * idx as f64 / 48_000.0).sin() >= 0.0 {
                1.0
            } else {
                -1.0
            }
        });

        // 3. Single-frequency +12 dB peaking EQ band at 1 kHz (NOT two separate +6 dB bands!).
        let single_plus_12db_eq = DspConfig {
            excursion_hp_hz: Some(150),
            eq: vec![EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 1_000.0,
                q: 2.0,
                gain_db: 12.0,
            }],
            envelope: None,
        };
        check_wave("single_plus_12db_peaking_1khz", Some(single_plus_12db_eq), &|idx| {
            (2.0 * PI * 1_000.0 * idx as f64 / 48_000.0).sin()
        });
    }

    #[test]
    fn r1_stage2b_fallback_preserves_verifier_thermal_energy_without_false_violation() {
        use crate::thermal_sense::{SpeakerThermalParams, ThermalSenseConfig};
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
        let ts_cfg = ThermalSenseConfig {
            sense_pcm_device: 2,
            sense_channels: 4,
            max_rms_cdb: -1500,
            t_ambient_c: 50.0,
            t_hysteresis_c: 5.0,
            sense_hp_hz: 400,
            min_sense_current_a: 0.02,
            r_tolerance_margin_c: 8.0,
            r_min_ratio: 0.60,
            r_max_ratio: 2.50,
            expected_v_full_scale_v: 8.92,
            v_match_min_ratio: 0.65,
            v_match_max_ratio: 1.50,
            max_sense_stall_periods: 4,
            speakers: vec![left, right],
        };
        let mut cfg = stage2a_limiter_cfg(None);
        cfg.thermal_sense = Some(ts_cfg);
        let n = cfg.block_samples();
        let sq = square_block(n, 2, 4, false);
        let mut out = vec![0i32; n];
        let mut sense = vec![0i16; 256 * 4];
        let mut lim = SpeakerLimiter::new(cfg).expect("construct Stage 2b limiter");

        let mut now_ns = 1_000_000_000_u64;
        lim.advance_thermal_clock(now_ns);
        now_ns += 600_000_000_000;
        lim.advance_thermal_clock(now_ns);
        lim.note_sense_capture_started();

        // Run loud Stage 2b square wave for ~4 s so verifier thermal_energy climbs well above
        // Stage 2a's -18.00 dBFS cap!
        let inv_fs = 1.0 / f64::from(i32::MAX);
        for _ in 0..750 {
            now_ns += BLOCK_NS;
            let b = lim.process_block_at(&sq, &mut out, now_ns).unwrap();
            lim.record_playback_block(b.samples());
            for (f, pb) in b.samples().as_chunks::<2>().0.iter().enumerate() {
                let off = f * 4;
                for ch in 0..2 {
                    let v = f64::from(pb[ch]) * inv_fs * 8.92;
                    let i = v / 5.45;
                    sense[off + ch * 2] = ((i / 3.75) * 32_768.0).round() as i16;
                    sense[off + ch * 2 + 1] = ((v / 14.0) * 32_768.0).round() as i16;
                }
            }
            lim.ingest_sense_period(&sense, now_ns).unwrap();
            sense.fill(0);
        }

        let stage2a_cap_sq = cdb_to_linear(-1800).powi(2);
        let energy_before = lim.protection_ref_for_test().unwrap().verifier_thermal_energy()[0];
        assert!(
            energy_before > stage2a_cap_sq,
            "expected verifier thermal_energy ({energy_before:.6}) > Stage 2a cap ({stage2a_cap_sq:.6}) before fallback"
        );

        // Trigger Active -> Fallback!
        lim.note_sense_capture_stopped();
        let energy_after = lim.protection_ref_for_test().unwrap().verifier_thermal_energy()[0];
        assert!(
            (energy_after - energy_before).abs() < 1e-12,
            "Active -> Fallback MUST NOT discard accumulated verifier thermal_energy ({energy_before:.6} -> {energy_after:.6})!"
        );

        // Continue loud audio at Stage 2a floor: must NEVER false-trip ThermalViolation!
        for _ in 0..200 {
            now_ns += BLOCK_NS;
            lim.process_block_at(&sq, &mut out, now_ns)
                .expect("Stage 2b -> Stage 2a fallback must not false-trip ThermalViolation");
        }
    }

    #[test]
    fn r1_verifier_compiled_stage2b_cap_and_no_spectral_burst_over_decay() {
        let prot = j313_stage2a_protection();
        // 1. OutputSafetyVerifier refuses to exceed compiled stage2b_max_rms_cdb (Neon P2 H3).
        let mut v_no_2b = OutputSafetyVerifier::new(&prot, None, 48_000, 2, 256, -1500).unwrap();
        v_no_2b.apply_stage2b_cap(true, -1500);
        assert_eq!(v_no_2b.rms_ceiling_cdb, -1800);
        assert!(!v_no_2b.stage2b_active);

        let mut v_2b = OutputSafetyVerifier::new(&prot, Some(-1600), 48_000, 2, 256, -1500).unwrap();
        v_2b.apply_stage2b_cap(true, -1200);
        assert_eq!(
            v_2b.rms_ceiling_cdb, -1600,
            "apply_stage2b_cap must clamp strictly to compiled stage2b_max_rms_cdb"
        );

        // 2. Non-silent inter-burst dt gaps MUST NOT over-decay DC/sub-HP spectral meters (Codex P1 M1)!
        //    Feed a small DC signal that violates dc_ceiling (-28 dBFS) under continuous playback,
        //    with large 200 ms non-silent inter-burst gaps between blocks: previously 200 ms gaps
        //    decayed dc_mean by e^(-200/150) = 0.26 per block and hid the DC violation!
        let mut v_dc = OutputSafetyVerifier::new(&prot, None, 48_000, 2, 256, -1500).unwrap();
        let dc_amp = (cdb_to_linear(-2500) * f64::from(i32::MAX)).round() as i32; // -25 dBFS > -28 dBFS DC cap
        let mut blk = vec![dc_amp; 256 * 2];
        let mut now_ns = 1_000_000_000_u64;
        let mut tripped_dc = false;
        for _ in 0..80 {
            blk.fill(dc_amp);
            now_ns += 200_000_000; // 200 ms inter-burst timestamp jump on non-silent blocks!
            if matches!(
                v_dc.verify_block(&mut blk, now_ns),
                Err(LimiterError::SubHpViolation { is_dc: true, .. })
            ) {
                tripped_dc = true;
                break;
            }
        }
        assert!(
            tripped_dc,
            "non-silent inter-burst timestamp gaps must NOT over-decay DC verifier meter!"
        );
    }
}
