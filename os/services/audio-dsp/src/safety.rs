// SPDX-License-Identifier: MIT
//! IV-Sense Thermal & Mechanical Cone Excursion Protection Engine.
//!
//! Computes smooth, strictly protective hardware gain-reduction targets from live
//! interleaved IV-sense samples:
//! - Dual-time-constant voice-coil + magnet thermal ODE per driver integrated via
//!   unconditionally stable single-step Backward (Implicit) Euler.
//! - Conservative startup state: a newly created engine starts clamped at
//!   `safe_gain_db` with the voice coil initialized at the warning temperature
//!   (`warn_coil_temp_c`) and requires modeled cooling below
//!   `warn_coil_temp_c - 5.0` before lifting toward `max_gain_db`.
//! - Fail-closed handling of any non-finite input sample or arithmetic state:
//!   latches a safety fault that holds `safe_gain_db` and blocks lease renewal.
//! - 2nd-order electromechanical suspension model H_x(s) predicting peak
//!   cone displacement in mm for each driver.
//! - Passive idle cooling (`cool_idle`) credited only on confirmed idle intervals.
//! - Runtime sample-rate updates (`set_sample_rate`) preserving thermal state.

use std::f64::consts::PI;

use crate::profiles::{DriverConfig, SpeakerProfile};

/// Strictly protective hardware gain targets emitted by `SafetyEngine`.
///
/// All dB targets are guaranteed finite and `<= max_gain_db <= 0.0` (attenuation only).
#[derive(Debug, Clone, Copy)]
pub struct SafetyTargets {
    /// Smooth broadband thermal attenuation (`<= 0.0 dB`).
    pub thermal_attenuation_db: f64,
    /// Fast cone-excursion attenuation (`<= 0.0 dB`).
    pub excursion_attenuation_db: f64,
    /// Fast emergency clamp (`<= 0.0 dB`) when critical coil temperature is exceeded.
    pub emergency_clamp_db: f64,
    /// Combined hardware mixer gain target clamped within `safe_gain_db..=max_gain_db`.
    pub hw_gain_target_db: f64,
    /// Highest voice-coil temperature across all drivers (deg C).
    pub max_coil_temp_c: f64,
    /// Highest cone excursion ratio (`peak_mm / x_max_mm`) across all drivers.
    pub max_excursion_ratio: f64,
    /// True if any driver reported an impedance anomaly.
    pub impedance_fault: bool,
    /// True if any non-finite input or arithmetic safety fault is latched.
    pub fault_active: bool,
    /// True only when fresh valid sense frames were processed with no latched fault.
    pub allow_renewal: bool,
}

impl Default for SafetyTargets {
    fn default() -> Self {
        Self {
            thermal_attenuation_db: 0.0,
            excursion_attenuation_db: 0.0,
            emergency_clamp_db: 0.0,
            hw_gain_target_db: -24.0,
            max_coil_temp_c: 80.0,
            max_excursion_ratio: 0.0,
            impedance_fault: false,
            fault_active: false,
            allow_renewal: false,
        }
    }
}

/// Per-driver real-time telemetry snapshot.
#[derive(Debug, Clone)]
pub struct DriverTelemetry {
    pub name: String,
    pub t_coil_c: f64,
    pub t_magnet_c: f64,
    pub t_impedance_c: Option<f64>,
    pub r_measured_ohm: f64,
    pub power_w: f64,
    pub peak_excursion_mm: f64,
    pub excursion_ratio: f64,
    pub impedance_fault: bool,
    pub non_finite_fault: bool,
}

/// Discretized 2nd-order electromechanical suspension filter H_x(s):
///   H_x(s) = k_x * w0^2 / (s^2 + (w0 / Q_ts) * s + w0^2)
/// Computes cone displacement x(t) [mm] from drive signal v(t).
#[derive(Debug, Clone)]
struct ExcursionBiquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl ExcursionBiquad {
    fn new(sample_rate: f64, f0_hz: f64, q_ts: f64, dc_mm_per_v: f64) -> Self {
        let fs = sample_rate.max(8_000.0);
        let f0 = f0_hz.clamp(10.0, fs * 0.45);
        let q = q_ts.clamp(0.1, 20.0);
        let k = (PI * f0 / fs).tan();
        let k2 = k * k;
        let norm = 1.0 / (1.0 + k / q + k2);
        let b0 = dc_mm_per_v * k2 * norm;
        let b1 = 2.0 * b0;
        let b2 = b0;
        let a1 = 2.0 * (k2 - 1.0) * norm;
        let a2 = (1.0 - k / q + k2) * norm;
        Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }

    /// Filter one sample. Returns `None` on any non-finite input, coefficient, or state
    /// so the caller latches a fail-closed safety fault rather than substituting zero.
    #[inline(always)]
    fn process(&mut self, voltage_v: f64) -> Option<f64> {
        if !voltage_v.is_finite()
            || !self.b0.is_finite()
            || !self.b1.is_finite()
            || !self.b2.is_finite()
            || !self.a1.is_finite()
            || !self.a2.is_finite()
            || !self.z1.is_finite()
            || !self.z2.is_finite()
        {
            self.z1 = 0.0;
            self.z2 = 0.0;
            return None;
        }
        let y = self.b0 * voltage_v + self.z1;
        let z1_next = self.b1 * voltage_v - self.a1 * y + self.z2;
        let z2_next = self.b2 * voltage_v - self.a2 * y;
        if y.is_finite() && z1_next.is_finite() && z2_next.is_finite() {
            self.z1 = z1_next;
            self.z2 = z2_next;
            Some(y)
        } else {
            self.z1 = 0.0;
            self.z2 = 0.0;
            None
        }
    }
}

#[derive(Debug, Clone)]
struct DriverState {
    config: DriverConfig,
    t_coil_c: f64,
    t_magnet_c: f64,
    t_ambient_c: f64,
    r_est_ohm: f64,
    t_imp_c: Option<f64>,
    last_power_w: f64,
    peak_excursion_mm: f64,
    excursion_filter: ExcursionBiquad,
    impedance_fault: bool,
    non_finite_fault: bool,
}

impl DriverState {
    /// Conservative hot-start initialization: start at `warn_coil_temp_c` (coil) and
    /// midpoint `(ambient + warn) / 2` (magnet) so a process restart never assumes
    /// cold speakers and must observe modeled cooling before lifting hardware gain.
    fn new(config: DriverConfig, sample_rate: f64) -> Self {
        let amb = config.thermal.ambient_temp_c;
        let warn = config.thermal.warn_coil_temp_c;
        let r_dc = config.thermal.r_dc_25c;
        let excursion_filter = ExcursionBiquad::new(
            sample_rate,
            config.excursion.f0_hz,
            config.excursion.q_ts,
            config.excursion.bl_over_kms_mm_per_v,
        );
        Self {
            config,
            t_coil_c: warn,
            t_magnet_c: (amb + warn) * 0.5,
            t_ambient_c: amb,
            r_est_ohm: r_dc,
            t_imp_c: None,
            last_power_w: 0.0,
            peak_excursion_mm: 0.0,
            excursion_filter,
            impedance_fault: false,
            non_finite_fault: false,
        }
    }

    fn latch_non_finite_fault(&mut self) {
        self.non_finite_fault = true;
        self.t_coil_c = self.config.thermal.emergency_coil_temp_c;
        self.t_magnet_c = self.config.thermal.max_coil_temp_c;
        self.excursion_filter.reset();
    }

    fn set_sample_rate(&mut self, sample_rate: f64) {
        self.excursion_filter = ExcursionBiquad::new(
            sample_rate,
            self.config.excursion.f0_hz,
            self.config.excursion.q_ts,
            self.config.excursion.bl_over_kms_mm_per_v,
        );
    }

    /// Exact single-step Backward (Implicit) Euler for the coupled 2x2 coil/magnet ODE:
    ///   (I + dt * A) * [T_c_next, T_m_next]^T = [T_c + dt * P / C_c, T_m + dt * T_amb / (R_ma * C_m)]^T
    ///
    /// Unconditionally stable for any `dt > 0` and any positive thermal constants with
    /// zero substepping loop. Any non-finite input, parameter, or result latches a
    /// fail-closed safety fault.
    fn integrate_thermal(&mut self, p_diss: f64, dt_total: f64) {
        if !dt_total.is_finite()
            || dt_total <= 0.0
            || !p_diss.is_finite()
            || p_diss < 0.0
            || !self.t_coil_c.is_finite()
            || !self.t_magnet_c.is_finite()
            || !self.t_ambient_c.is_finite()
        {
            self.latch_non_finite_fault();
            return;
        }
        let r_cm = self.config.thermal.r_th_coil_to_mag;
        let c_c = self.config.thermal.c_th_coil;
        let r_ma = self.config.thermal.r_th_mag_to_amb;
        let c_m = self.config.thermal.c_th_mag;
        if !r_cm.is_finite()
            || r_cm <= 0.0
            || !c_c.is_finite()
            || c_c <= 0.0
            || !r_ma.is_finite()
            || r_ma <= 0.0
            || !c_m.is_finite()
            || c_m <= 0.0
        {
            self.latch_non_finite_fault();
            return;
        }

        let g_cc = dt_total / (r_cm * c_c);
        let g_mc = dt_total / (r_cm * c_m);
        let g_ma = dt_total / (r_ma * c_m);

        let a11 = 1.0 + g_cc;
        let a22 = 1.0 + g_mc + g_ma;
        // Exact expanded determinant without cancellation:
        // (1 + g_cc)(1 + g_mc + g_ma) - g_cc * g_mc = 1 + g_cc + g_mc + g_ma + g_cc * g_ma > 0.
        let det = 1.0 + g_cc + g_mc + g_ma + g_cc * g_ma;

        let b1 = self.t_coil_c + (dt_total * p_diss) / c_c;
        let b2 = self.t_magnet_c + g_ma * self.t_ambient_c;

        let t_c_next = (a22 * b1 + g_cc * b2) / det;
        let t_m_next = (a11 * b2 + g_mc * b1) / det;

        if !det.is_finite() || det <= 0.0 || !t_c_next.is_finite() || !t_m_next.is_finite() {
            self.latch_non_finite_fault();
            return;
        }

        self.t_coil_c = t_c_next.clamp(-20.0, 220.0);
        self.t_magnet_c = t_m_next.clamp(-20.0, 180.0);
    }

    fn cool_idle(&mut self, dt_s: f64) {
        if self.non_finite_fault {
            return;
        }
        self.last_power_w = 0.0;
        self.peak_excursion_mm = 0.0;
        self.impedance_fault = false;
        self.excursion_filter.reset();
        self.integrate_thermal(0.0, dt_s);
    }

    fn process_block(&mut self, sense_interleaved: &[f32], sense_channels: usize, sample_rate: f64) {
        if sense_channels == 0 || sense_interleaved.len() < sense_channels {
            return;
        }
        let frames = sense_interleaved.len() / sense_channels;
        if frames == 0 {
            return;
        }
        let v_slot = self.config.sense_v_slot;
        let i_slot = self.config.sense_i_slot;
        let v_scale = self.config.thermal.v_scale;
        let i_scale = self.config.thermal.i_scale;

        let mut sum_vi = 0.0_f64;
        let mut sum_i2 = 0.0_f64;
        let mut peak_x = 0.0_f64;

        for f in 0..frames {
            let base = f * sense_channels;
            let v_raw = sense_interleaved[base + v_slot];
            let i_raw = sense_interleaved[base + i_slot];
            if !v_raw.is_finite() || !i_raw.is_finite() {
                self.latch_non_finite_fault();
                return;
            }
            let v_norm = f64::from(v_raw.clamp(-1.0, 1.0));
            let i_norm = f64::from(i_raw.clamp(-1.0, 1.0));

            let v = v_norm * v_scale;
            let i = i_norm * i_scale;

            sum_vi += (v * i).max(0.0);
            sum_i2 += i * i;

            let Some(x_signed) = self.excursion_filter.process(v) else {
                self.latch_non_finite_fault();
                return;
            };
            let x_mm = x_signed.abs();
            if x_mm > peak_x {
                peak_x = x_mm;
            }
        }

        let inv_n = 1.0 / frames as f64;
        let mean_p_vi = sum_vi * inv_n;
        let mean_i2 = sum_i2 * inv_n;
        let i_rms = mean_i2.sqrt();

        let r_model = self.config.thermal.r_dc_25c
            * (1.0 + self.config.thermal.tempco_alpha * (self.t_coil_c - 25.0)).max(0.5);
        let p_joule = mean_i2 * r_model;
        let p_diss = mean_p_vi.max(p_joule);
        if !mean_p_vi.is_finite()
            || !mean_i2.is_finite()
            || !p_diss.is_finite()
            || !peak_x.is_finite()
        {
            self.latch_non_finite_fault();
            return;
        }

        self.last_power_w = p_diss;
        self.peak_excursion_mm = peak_x;

        let dt_total = frames as f64 / sample_rate;
        self.integrate_thermal(p_diss, dt_total);
        if self.non_finite_fault {
            return;
        }

        if i_rms > 0.035 && mean_p_vi > 0.01 {
            let r_inst = mean_p_vi / mean_i2;
            let r_dc = self.config.thermal.r_dc_25c;
            if !r_inst.is_finite() || r_inst < r_dc * 0.35 || r_inst > r_dc * 3.5 {
                self.impedance_fault = true;
            } else {
                self.impedance_fault = false;
                let alpha_r = 1.0 - (-dt_total / 0.10).exp();
                self.r_est_ohm += (r_inst - self.r_est_ohm) * alpha_r;
                if self.config.thermal.tempco_alpha > 1e-6 {
                    let t_imp =
                        25.0 + (self.r_est_ohm / r_dc - 1.0) / self.config.thermal.tempco_alpha;
                    if t_imp.is_finite() && (15.0..=160.0).contains(&t_imp) {
                        self.t_imp_c = Some(t_imp);
                        if t_imp > self.t_coil_c {
                            let pull = 1.0 - (-dt_total / 0.25).exp();
                            self.t_coil_c += (t_imp - self.t_coil_c) * pull;
                        }
                    }
                }
            }
        }
    }

    fn update_ambient(&mut self, die_temp_c: f64, dt_s: f64) {
        if die_temp_c.is_finite()
            && dt_s.is_finite()
            && dt_s > 0.0
            && (5.0..=85.0).contains(&die_temp_c)
        {
            let target_amb = (die_temp_c - 5.0).clamp(15.0, 45.0);
            let alpha = 1.0 - (-dt_s / 60.0).exp();
            self.t_ambient_c += (target_amb - self.t_ambient_c) * alpha;
        }
    }
}

/// IV-sense thermal & excursion protection engine.
pub struct SafetyEngine {
    sample_rate: f64,
    sense_channels: usize,
    safe_gain_db: f64,
    max_gain_db: f64,
    drivers: Vec<DriverState>,
    targets: SafetyTargets,
    hw_clamp_engaged: bool,
    sense_f32_scratch: Vec<f32>,
}

impl SafetyEngine {
    pub fn new(profile: &SpeakerProfile) -> Self {
        let sample_rate = f64::from(profile.sample_rate);
        let drivers: Vec<DriverState> = profile
            .drivers
            .iter()
            .cloned()
            .map(|cfg| DriverState::new(cfg, sample_rate))
            .collect();
        let max_gain_db = profile.max_gain_db.min(0.0);
        let safe_gain_db = profile.safe_gain_db.min(max_gain_db);
        let initial_coil = drivers
            .iter()
            .map(|d| d.t_coil_c)
            .fold(f64::NEG_INFINITY, f64::max);
        let initial_coil = if initial_coil.is_finite() {
            initial_coil
        } else {
            180.0
        };
        Self {
            sample_rate,
            sense_channels: profile.sense_channels,
            safe_gain_db,
            max_gain_db,
            drivers,
            targets: SafetyTargets {
                thermal_attenuation_db: safe_gain_db,
                excursion_attenuation_db: 0.0,
                emergency_clamp_db: 0.0,
                hw_gain_target_db: safe_gain_db,
                max_coil_temp_c: initial_coil,
                max_excursion_ratio: 0.0,
                impedance_fault: false,
                fault_active: false,
                allow_renewal: false,
            },
            hw_clamp_engaged: true,
            sense_f32_scratch: Vec::with_capacity(profile.sense_channels * 512),
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate as u32
    }

    pub fn max_gain_db(&self) -> f64 {
        self.max_gain_db
    }

    pub fn allows_renewal(&self) -> bool {
        self.targets.allow_renewal && !self.targets.fault_active
    }

    /// Update the active sense sample rate and cleanly re-initialize each driver's
    /// `ExcursionBiquad` while preserving voice-coil and magnet thermal state.
    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        if !(8_000..=192_000).contains(&sample_rate) {
            return;
        }
        let next_rate = f64::from(sample_rate);
        if (self.sample_rate - next_rate).abs() < 0.5 {
            return;
        }
        self.sample_rate = next_rate;
        for drv in &mut self.drivers {
            drv.set_sample_rate(next_rate);
        }
    }

    /// Advance passive thermal cooling with zero input power while confirmed idle.
    ///
    /// Integrates each driver's voice-coil and magnet temperatures toward ambient
    /// and clears clamp hysteresis once all drivers have cooled below
    /// `warn_coil_temp_c - 5.0`. Does not authorize lease renewal until fresh
    /// valid sense frames are processed.
    pub fn cool_idle(&mut self, dt_s: f64) -> SafetyTargets {
        if !dt_s.is_finite() || dt_s <= 0.0 {
            return self.targets;
        }
        for drv in &mut self.drivers {
            drv.cool_idle(dt_s);
        }
        self.recompute_targets(dt_s, false)
    }

    /// Process raw `S16_LE` interleaved sense PCM samples.
    pub fn process_sense_i16(&mut self, sense_i16: &[i16]) -> SafetyTargets {
        self.sense_f32_scratch.clear();
        if self.sense_f32_scratch.capacity() < sense_i16.len() {
            self.sense_f32_scratch
                .reserve(sense_i16.len() - self.sense_f32_scratch.capacity());
        }
        const INV_I16: f32 = 1.0 / 32768.0;
        for &s in sense_i16 {
            self.sense_f32_scratch.push(f32::from(s) * INV_I16);
        }
        let buf = std::mem::take(&mut self.sense_f32_scratch);
        let targets = self.process_sense_f32(&buf);
        self.sense_f32_scratch = buf;
        targets
    }

    /// Process raw `S32_LE` interleaved sense PCM samples.
    pub fn process_sense_i32(&mut self, sense_i32: &[i32]) -> SafetyTargets {
        self.sense_f32_scratch.clear();
        if self.sense_f32_scratch.capacity() < sense_i32.len() {
            self.sense_f32_scratch
                .reserve(sense_i32.len() - self.sense_f32_scratch.capacity());
        }
        const INV_I32: f32 = 1.0 / 2_147_483_648.0;
        for &s in sense_i32 {
            self.sense_f32_scratch.push((s as f32) * INV_I32);
        }
        let buf = std::mem::take(&mut self.sense_f32_scratch);
        let targets = self.process_sense_f32(&buf);
        self.sense_f32_scratch = buf;
        targets
    }

    /// Process normalized `f32` (`-1.0..=1.0`) interleaved sense samples.
    pub fn process_sense_f32(&mut self, sense_interleaved: &[f32]) -> SafetyTargets {
        let frames = if self.sense_channels > 0 {
            sense_interleaved.len() / self.sense_channels
        } else {
            0
        };
        if frames == 0 {
            self.targets.allow_renewal = false;
            return self.targets;
        }
        let dt_s = frames as f64 / self.sample_rate;
        for drv in &mut self.drivers {
            drv.process_block(sense_interleaved, self.sense_channels, self.sample_rate);
        }
        self.recompute_targets(dt_s, true)
    }

    fn recompute_targets(&mut self, dt_s: f64, from_valid_sense: bool) -> SafetyTargets {
        let mut max_temp = f64::NEG_INFINITY;
        let mut max_excursion_ratio = 0.0_f64;
        let mut desired_excursion_db = 0.0_f64;
        let mut desired_thermal_db = 0.0_f64;
        let mut desired_emergency_db = 0.0_f64;
        let mut any_imp_fault = false;
        let mut any_emergency_temp = false;
        let mut any_non_finite_fault = false;
        let mut all_cooled_for_recovery = true;

        for drv in &self.drivers {
            let th = &drv.config.thermal;
            let ex = &drv.config.excursion;

            if !drv.t_coil_c.is_finite()
                || !drv.t_magnet_c.is_finite()
                || !drv.peak_excursion_mm.is_finite()
                || drv.non_finite_fault
            {
                any_non_finite_fault = true;
                any_emergency_temp = true;
                all_cooled_for_recovery = false;
                if th.emergency_coil_temp_c > max_temp {
                    max_temp = th.emergency_coil_temp_c;
                }
                continue;
            }

            if drv.t_coil_c > max_temp {
                max_temp = drv.t_coil_c;
            }
            if drv.impedance_fault {
                any_imp_fault = true;
            }

            let exc_ratio = drv.peak_excursion_mm / ex.x_max_mm;
            if exc_ratio.is_finite() && exc_ratio > max_excursion_ratio {
                max_excursion_ratio = exc_ratio;
            }
            if drv.peak_excursion_mm > ex.x_warn_mm {
                let over_ratio = drv.peak_excursion_mm / ex.x_warn_mm;
                let exc_db = (-20.0 * over_ratio.log10() * 1.35).clamp(-24.0, 0.0);
                desired_excursion_db = desired_excursion_db.min(exc_db);
                if drv.peak_excursion_mm > ex.x_max_mm * 1.25 {
                    desired_thermal_db = desired_thermal_db.min((exc_db * 0.5).clamp(-12.0, 0.0));
                }
            }

            if drv.t_coil_c > th.warn_coil_temp_c {
                let span = (th.max_coil_temp_c - th.warn_coil_temp_c).max(1.0);
                let frac = ((drv.t_coil_c - th.warn_coil_temp_c) / span).clamp(0.0, 2.0);
                let broad_db = -(frac * 12.0).min(24.0);
                desired_thermal_db = desired_thermal_db.min(broad_db);
            }

            if drv.t_coil_c >= th.emergency_coil_temp_c {
                any_emergency_temp = true;
                let overshoot = drv.t_coil_c - th.emergency_coil_temp_c;
                let em_db = -(18.0 + overshoot * 1.5).clamp(18.0, 42.0);
                desired_emergency_db = desired_emergency_db.min(em_db);
            }

            if drv.t_coil_c > th.warn_coil_temp_c - 5.0 {
                all_cooled_for_recovery = false;
            }
        }

        self.targets.excursion_attenuation_db = smooth_db(
            self.targets.excursion_attenuation_db,
            desired_excursion_db,
            dt_s,
            0.0025,
            0.140,
        )
        .min(0.0);
        self.targets.thermal_attenuation_db = smooth_db(
            self.targets.thermal_attenuation_db,
            desired_thermal_db,
            dt_s,
            0.050,
            0.800,
        )
        .min(0.0);
        self.targets.emergency_clamp_db = smooth_db(
            self.targets.emergency_clamp_db,
            desired_emergency_db,
            dt_s,
            0.005,
            1.200,
        )
        .min(0.0);

        if any_non_finite_fault || any_emergency_temp || any_imp_fault {
            self.hw_clamp_engaged = true;
        } else if self.hw_clamp_engaged
            && all_cooled_for_recovery
            && !any_imp_fault
            && !any_non_finite_fault
        {
            self.hw_clamp_engaged = false;
        }

        self.targets.hw_gain_target_db = if self.hw_clamp_engaged || any_non_finite_fault {
            self.safe_gain_db
        } else {
            self.targets
                .thermal_attenuation_db
                .min(self.targets.excursion_attenuation_db)
                .min(self.targets.emergency_clamp_db)
                .min(self.max_gain_db)
                .clamp(self.safe_gain_db, self.max_gain_db)
        };

        self.targets.max_coil_temp_c = if max_temp.is_finite() {
            max_temp
        } else {
            180.0
        };
        self.targets.max_excursion_ratio = max_excursion_ratio;
        self.targets.impedance_fault = any_imp_fault;
        self.targets.fault_active = any_non_finite_fault;
        self.targets.allow_renewal = from_valid_sense && !any_non_finite_fault;
        self.targets
    }

    pub fn update_hwmon_die_temp(&mut self, die_temp_c: f64, dt_s: f64) {
        for drv in &mut self.drivers {
            drv.update_ambient(die_temp_c, dt_s);
        }
    }

    pub fn targets(&self) -> SafetyTargets {
        self.targets
    }

    pub fn hw_clamp_engaged(&self) -> bool {
        self.hw_clamp_engaged
    }

    pub fn telemetry(&self) -> Vec<DriverTelemetry> {
        self.drivers
            .iter()
            .map(|d| DriverTelemetry {
                name: d.config.name.clone(),
                t_coil_c: d.t_coil_c,
                t_magnet_c: d.t_magnet_c,
                t_impedance_c: d.t_imp_c,
                r_measured_ohm: d.r_est_ohm,
                power_w: d.last_power_w,
                peak_excursion_mm: d.peak_excursion_mm,
                excursion_ratio: d.peak_excursion_mm / d.config.excursion.x_max_mm,
                impedance_fault: d.impedance_fault,
                non_finite_fault: d.non_finite_fault,
            })
            .collect()
    }
}

#[inline]
fn smooth_db(current: f64, target: f64, dt_s: f64, tau_attack_s: f64, tau_release_s: f64) -> f64 {
    let target = if target.is_finite() {
        target.min(0.0)
    } else {
        -60.0
    };
    let tau = if target < current {
        tau_attack_s
    } else {
        tau_release_s
    };
    let alpha = 1.0 - (-dt_s / tau.max(1e-5)).exp();
    (current + (target - current) * alpha).min(0.0)
}
