// SPDX-License-Identifier: GPL-3.0-only
//! Stage 2a signal-path speaker protection core (`T600`, `T2886`).
//!
//! Pure, zero-crate, zero-heap-allocation-on-audio-path speaker protection
//! compulsory whenever a profile exceeds Stage 1's `-30.00 dBFS` continuous
//! worst-case ceiling (`ceiling_cdb > -3000`), and opt-in at any ceiling:
//!
//! 1. **Persistent hot-start thermal RMS governor**: tracks per-channel output
//!    energy (`max` across channels, never stereo mean), initializes **HOT**
//!    at the continuous thermal cap on process start (so repeated restarts
//!    cannot bypass thermal limiting), persists across silence releases, lease
//!    releases, and capture re-prepares, and decays ONLY with real elapsed
//!    monotonic `CLOCK_BOOTTIME` (backward or anomalous timestamps fail closed
//!    as 0 decay).
//! 2. **Split stereo-linked lookahead brickwall peak limiter + post-limiter
//!    excursion cleanup HPF**: fixed-capacity pre-allocated rings (`L1 + L2 =
//!    lookahead_frames`, e.g. 96 frames = 2.0 ms @ 48 kHz) smoothly ramp gain
//!    to `ceiling_cdb - verifier_headroom_cdb` so asymmetric waveforms and
//!    +12 dB EQ peaks never hit the emergency hard clamp; a post-Lookahead-1
//!    2nd-order Butterworth high-pass filter at `excursion_hp_hz` strips any
//!    DC or sub-HP energy synthesized by fast gain modulation before Lookahead-2
//!    absorbs phase-dispersion overshoots. Zeroed completely on every `reset()`
//!    (zero-replay invariant) and tracks `oldest_frame_t_capture_ns` (`R1`/`R2`).
//! 3. **Independent integer-sample output safety verifier**: computes peak,
//!    per-channel continuous thermal RMS (with its own independent hot-start
//!    boottime-decayed energy state), and per-channel sub-`excursion_hp_hz`
//!    band + DC energy anew from the final quantized `i32` output samples
//!    before any [`crate::limiter::ProcessedBlock`] token is issued. Any
//!    violation zeroes the output buffer and fails closed.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use crate::limiter::{
    cdb_to_linear, max_sample_for_cdb, BiquadCoeffs, BiquadState, LimiterError, MAX_CHANNELS,
    MAX_SAMPLE_RATE_HZ, MIN_CEILING_CDB, MIN_SAMPLE_RATE_HZ, SUBNORMAL_FLOOR,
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
struct BoottimeTracker {
    last_ns: Option<u64>,
}

impl BoottimeTracker {
    const fn new() -> Self {
        Self { last_ns: None }
    }

    #[inline]
    fn last_ns(&self) -> Option<u64> {
        self.last_ns
    }

    /// Advance the clock for an idle/non-audio interval. Returns elapsed `dt_ns`
    /// (`0` on initial sample, backward jump, or anomalous forward jump).
    #[inline]
    fn advance_idle(&mut self, now_ns: u64) -> u64 {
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
    /// On the very first active (non-silent) block after process start (`last_ns == None`),
    /// grants `active_decay_ns = block_dur_ns` (the block's own playback duration) and
    /// `idle_ns = 0` so hot-start stays hot without spurious heating drift on block #1.
    /// On a silent first block, grants `(0, 0)` so hot-start never cools prematurely.
    /// On backward or anomalous timestamps, returns `(0, 0)` (zero cooling, fail-closed).
    #[inline]
    fn advance_for_block(&mut self, now_ns: u64, block_dur_ns: u64, is_silent: bool) -> (u64, u64) {
        let Some(prev) = self.last_ns else {
            self.last_ns = Some(now_ns);
            return if is_silent { (0, 0) } else { (0, block_dur_ns) };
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

    fn apply_idle_decay(&mut self, idle_ns: u64) {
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
        // Short-term pre-thermal mean-square estimator decays over idle silence too.
        let short_decay = (-dt_sec / (THERMAL_SHORT_TAU_MS * 1.0e-3)).exp();
        if short_decay.is_finite() && (0.0..=1.0).contains(&short_decay) {
            for p in &mut self.in_short_power {
                let next = *p * short_decay;
                *p = if next < SUBNORMAL_FLOOR { 0.0 } else { next };
            }
        }
    }

    /// Decay thermal energy purely by real elapsed monotonic boottime (fail-closed = 0).
    fn advance_clock(&mut self, now_boottime_ns: u64) {
        let dt_ns = self.clock.advance_idle(now_boottime_ns);
        self.apply_idle_decay(dt_ns);
    }

    /// Prepare per-sample cooling factor for one block of `period_frames` frames.
    /// Applies any preceding idle boottime decay first and returns `beta_cool` per frame.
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
        self.apply_idle_decay(idle_ns);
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
        if !self.gain.is_finite() || self.gain <= 0.0 || self.gain > 1.0 {
            return false;
        }
        let g_apply = self.gain;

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
    rms_ceiling_cdb: i32,
    rms_cap_sq: f64,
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

        // HOT START: initialize verifier thermal state at half-headroom below the hard cap
        // (e.g. -0.25 dB below hard cap for 0.50 dB headroom). Legal governor-controlled audio
        // (at -0.50 dB) immediately cools it further, while a bypassed/cold-start governor trips
        // within a fraction of a second on the very first burst.
        let hot_start_cdb = prot
            .rms_ceiling_cdb
            .saturating_sub(prot.verifier_headroom_cdb / 2);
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

        Ok(Self {
            channels,
            period_frames,
            block_dur_ns,
            max_allowed_sample_u32,
            rms_ceiling_cdb: prot.rms_ceiling_cdb,
            rms_cap_sq,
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

    fn apply_idle_decay(&mut self, idle_ns: u64) {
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
        }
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
        self.apply_idle_decay(dt_ns);
    }

    /// Independently verify one final quantized `i32` output block.
    ///
    /// On ANY peak, thermal RMS, sub-HP, DC, or non-finite violation, zeroes the entire
    /// `output` slice before returning `Err(...)`.
    pub(crate) fn verify_block(
        &mut self,
        output: &mut [i32],
        now_boottime_ns: u64,
    ) -> Result<u32, LimiterError> {
        let mut peak_abs = 0_u32;
        let mut all_zero = true;

        // 1. Exact integer per-sample peak verification across all channels.
        for (idx, &sample) in output.iter().enumerate() {
            let abs_s = sample.unsigned_abs();
            if abs_s != 0 {
                all_zero = false;
            }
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

        // Advance verifier's own independent monotonic boottime tracker.
        let (idle_ns, active_decay_ns) =
            self.clock
                .advance_for_block(now_boottime_ns, self.block_dur_ns, all_zero);
        self.apply_idle_decay(idle_ns);

        let (beta_th, beta_sub, beta_dc) = if active_decay_ns == 0 || self.period_frames == 0 {
            (1.0, 1.0, 1.0)
        } else {
            let per_frame_sec =
                (active_decay_ns as f64) * 1.0e-9 / (self.period_frames as f64);
            (
                (-per_frame_sec / self.thermal_tau_sec).exp().clamp(0.0, 1.0),
                (-per_frame_sec / self.sub_hp_tau_sec).exp().clamp(0.0, 1.0),
                (-per_frame_sec / self.dc_tau_sec).exp().clamp(0.0, 1.0),
            )
        };

        // 2 & 3. Independent per-channel thermal RMS, sub-HP band, and DC verification.
        let inv_full_scale = 1.0 / f64::from(i32::MAX);
        for (frame_idx, out_frame) in output.chunks_exact(self.channels).enumerate() {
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
                if self.thermal_energy[ch] > self.rms_cap_sq {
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

/// Complete Stage 2a protection core embedded in [`crate::limiter::SpeakerLimiter`].
#[derive(Debug, Clone)]
pub(crate) struct ProtectionCore {
    /// Mandatory pre-limiter 4th-order LR excursion HPF when `DspChain` did not already
    /// provide one at `>= excursion_hp_hz`.
    pre_excursion_hp: Option<([BiquadState; MAX_CHANNELS], [BiquadState; MAX_CHANNELS])>,
    lookahead1: LookaheadPeakStage,
    post_cleanup_hp: [BiquadState; MAX_CHANNELS],
    lookahead2: LookaheadPeakStage,
    thermal_gov: ThermalGovernor,
    verifier: OutputSafetyVerifier,
    block_dur_ns: u64,
    period_frames: usize,
    channels: usize,
}

impl ProtectionCore {
    pub(crate) fn new(
        prot: &ProtectionConfig,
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
            sample_rate_hz,
            channels,
            period_frames,
            ceiling_cdb,
        )?;
        let block_dur_ns =
            (period_frames as u64).saturating_mul(1_000_000_000) / u64::from(sample_rate_hz);

        Ok(Self {
            pre_excursion_hp,
            lookahead1,
            post_cleanup_hp,
            lookahead2,
            thermal_gov,
            verifier,
            block_dur_ns,
            period_frames,
            channels,
        })
    }

    #[inline]
    pub(crate) fn last_boottime_ns(&self) -> Option<u64> {
        self.thermal_gov.last_boottime_ns()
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
    }

    /// Advance persistent thermal clocks on BOTH governor and verifier by real boottime.
    pub(crate) fn advance_thermal_clock(&mut self, now_boottime_ns: u64) {
        self.thermal_gov.advance_clock(now_boottime_ns);
        self.verifier.advance_clock(now_boottime_ns);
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

    /// Prepare block-level lookahead drift refresh and thermal governor cooling factor.
    pub(crate) fn begin_block(&mut self, now_boottime_ns: u64, is_silent: bool) -> f64 {
        self.lookahead1.refresh_avg_sum();
        self.lookahead2.refresh_avg_sum();
        self.thermal_gov.begin_block(
            now_boottime_ns,
            self.period_frames,
            self.block_dur_ns,
            is_silent,
        )
    }

    /// Process one output-scaled frame through Lookahead1 -> PostHP2 -> Lookahead2 ->
    /// ThermalGovernor. Returns `Some(exiting_frame_ts)` or `None` on non-finite error.
    #[inline]
    pub(crate) fn process_post_scale_frame(
        &mut self,
        frame: &mut [f64],
        in_ts: u64,
        beta_cool: f64,
    ) -> Option<Option<u64>> {
        let ts1 = self.lookahead1.process_frame(frame, Some(in_ts))?;
        for (ch, sample) in frame.iter_mut().enumerate() {
            *sample = self.post_cleanup_hp[ch].process_checked(*sample)?;
        }
        let ts2 = self.lookahead2.process_frame(frame, ts1)?;
        if !self.thermal_gov.process_frame(frame, beta_cool) {
            return None;
        }
        Some(ts2)
    }

    /// Run the completely independent integer-sample output verifier on the final `i32` block.
    pub(crate) fn verify_output_block(
        &mut self,
        output: &mut [i32],
        now_boottime_ns: u64,
    ) -> Result<u32, LimiterError> {
        self.verifier.verify_block(output, now_boottime_ns)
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
            prot.verifier_thermal_energy()[0] > 0.90 * ver_cap_sq,
            "verifier must initialize HOT near -18.00 dBFS"
        );

        // Process 2 seconds of full-scale square wave from t=0: NEVER violates verifier,
        // and block-by-block RMS stays strictly below -18.00 dBFS from block 1!
        let mut now_ns = 1_000_000_000_u64;
        let max_peak_gov = max_sample_for_cdb(-1500);
        for blk in 0..375_u64 {
            let b = lim
                .process_block_at(&sq, &mut out, now_ns)
                .expect("hot-start square wave must never violate");
            assert!(b.peak_abs() <= max_peak_gov);
            if blk >= 2 {
                // Compute independent per-channel RMS of emitted block.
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
            }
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
        let mut v_peak = OutputSafetyVerifier::new(&prot, 48_000, 2, 256, -1500).unwrap();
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
        let mut v_th = OutputSafetyVerifier::new(&prot, 48_000, 2, 256, -1500).unwrap();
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
        let mut v_sub = OutputSafetyVerifier::new(&prot, 48_000, 2, 256, -1500).unwrap();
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
        let mut v_dc = OutputSafetyVerifier::new(&prot, 48_000, 2, 256, -1500).unwrap();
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
}
