// SPDX-License-Identifier: MIT
//! `rouge-audio-dsp` — Hardware-agnostic speaker thermal and cone-excursion
//! protection library.
//!
//! Scope: speaker protection ONLY (IV-sense thermal/excursion modelling and
//! kernel-guarded ALSA mixer volume protection).

pub mod alsa;
pub mod json;
pub mod profiles;
pub mod safety;

use profiles::SpeakerProfile;
use safety::{SafetyEngine, SafetyTargets};

/// Outcome of polling one sense capture period from a `GuardBackend`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensePoll {
    /// `n` interleaved sense frames were written into the provided buffer.
    Frames(usize),
    /// Poll timed out with no active playback (idle silence).
    IdleTimeout,
    /// Playback stopped cleanly (e.g. `activity_control` transitioned to `0`).
    PlaybackStopped,
    /// Sense capture stalled or failed while playback was active.
    Stalled(String),
}

/// Backend interface matching the real service's sense-and-mixer state machine.
pub trait GuardBackend {
    /// Wait for and read one period of normalized `f32` interleaved IV-sense samples.
    fn poll_sense_period(&mut self, sense_interleaved: &mut [f32]) -> SensePoll;
    /// Send the profile's `unlock_magic` keepalive to the configured unlock control.
    fn ping_unlock(&mut self, unlock_magic: u32) -> Result<(), String>;
    /// Apply a hardware mixer gain target (`<= 0.0 dB`) to all driver volume controls.
    fn apply_hw_gain_db(&mut self, gain_db: f64) -> Result<(), String>;
    /// Optionally read amplifier die/board temperature (deg C) for ambient tracking.
    fn read_hwmon_die_temp_c(&mut self) -> Option<f64>;
}

/// Stateful speaker-protection guard controller driving `SafetyEngine` and a `GuardBackend`.
///
/// Matches the real service's idle vs. active state machine:
/// - `SensePoll::Frames(n)`: runs `SafetyEngine`, pings `unlock_control` with `unlock_magic`
///   at `<= ping_interval_ms`, and applies `hw_gain_target_db <= 0.0`.
/// - `SensePoll::IdleTimeout | SensePoll::PlaybackStopped`: clamps hardware gain to
///   `safe_gain_db`, stops pinging unlock so the kernel holds the safe ceiling, advances
///   passive cooling via `safety.cool_idle(dt_s)`, and does NOT exit or error.
/// - `SensePoll::Stalled(err)`: immediately clamps hardware gain to `safe_gain_db`, stops
///   pinging unlock, and returns `Err(err)`.
pub struct GuardController {
    profile: SpeakerProfile,
    pub safety: SafetyEngine,
    sense_buf: Vec<f32>,
    frames_per_period: usize,
    ms_since_ping: f64,
    ms_since_hwmon: f64,
    ping_active: bool,
    idle_clamped: bool,
    periods_processed: u64,
}

impl GuardController {
    pub fn new(profile: SpeakerProfile, frames_per_period: usize) -> Self {
        let frames = frames_per_period.max(32);
        let sense_ch = profile.sense_channels;
        let safety = SafetyEngine::new(&profile);
        Self {
            profile,
            safety,
            sense_buf: vec![0.0; frames * sense_ch],
            frames_per_period: frames,
            ms_since_ping: 0.0,
            ms_since_hwmon: 0.0,
            ping_active: false,
            idle_clamped: false,
            periods_processed: 0,
        }
    }

    pub fn profile(&self) -> &SpeakerProfile {
        &self.profile
    }

    pub fn periods_processed(&self) -> u64 {
        self.periods_processed
    }

    pub fn is_idle(&self) -> bool {
        self.idle_clamped
    }

    pub fn step<B: GuardBackend>(&mut self, backend: &mut B) -> Result<SafetyTargets, String> {
        let safe_gain_db = self.profile.safe_gain_db.min(0.0);
        match backend.poll_sense_period(&mut self.sense_buf) {
            SensePoll::Frames(raw_frames) => {
                let frames = raw_frames.min(self.frames_per_period);
                if frames == 0 {
                    self.ping_active = false;
                    self.idle_clamped = true;
                    let _ = backend.apply_hw_gain_db(safe_gain_db);
                    return Err("sense backend returned 0 frames".to_string());
                }
                let sense_ch = self.profile.sense_channels;
                let targets = self
                    .safety
                    .process_sense_f32(&self.sense_buf[..frames * sense_ch]);
                let dt_ms = (frames as f64 / f64::from(self.safety.sample_rate())) * 1000.0;
                self.ms_since_ping += dt_ms;
                self.ms_since_hwmon += dt_ms;
                self.idle_clamped = false;

                if self.ms_since_hwmon >= 500.0 {
                    if let Some(die_c) = backend.read_hwmon_die_temp_c() {
                        self.safety
                            .update_hwmon_die_temp(die_c, self.ms_since_hwmon / 1000.0);
                    }
                    self.ms_since_hwmon = 0.0;
                }

                let ping_interval_ms = self.profile.kernel_guard.ping_interval_ms as f64;
                if !self.ping_active || self.ms_since_ping >= ping_interval_ms {
                    backend.ping_unlock(self.profile.kernel_guard.unlock_magic)?;
                    self.ms_since_ping = 0.0;
                    self.ping_active = true;
                }
                backend.apply_hw_gain_db(targets.hw_gain_target_db.min(0.0))?;
                self.periods_processed = self.periods_processed.saturating_add(1);
                Ok(targets)
            }
            SensePoll::IdleTimeout | SensePoll::PlaybackStopped => {
                // Clamp hardware gain to safe_gain_db, stop pinging unlock, and cool passively.
                backend.apply_hw_gain_db(safe_gain_db)?;
                self.ping_active = false;
                self.ms_since_ping = 0.0;
                self.idle_clamped = true;

                let dt_ms = self.profile.kernel_guard.poll_timeout_ms as f64;
                let dt_s = dt_ms / 1000.0;
                self.ms_since_hwmon += dt_ms;
                if self.ms_since_hwmon >= 500.0 {
                    if let Some(die_c) = backend.read_hwmon_die_temp_c() {
                        self.safety
                            .update_hwmon_die_temp(die_c, self.ms_since_hwmon / 1000.0);
                    }
                    self.ms_since_hwmon = 0.0;
                }
                let targets = self.safety.cool_idle(dt_s);
                Ok(targets)
            }
            SensePoll::Stalled(err) => {
                // Fail closed immediately: clamp hardware gain to safe_gain_db, stop pinging.
                self.ping_active = false;
                self.ms_since_ping = 0.0;
                self.idle_clamped = true;
                let _ = backend.apply_hw_gain_db(safe_gain_db);
                Err(err)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::{
        DriverConfig, ExcursionModel, KernelGuardConfig, ThermalCalibration,
        KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK,
    };

    #[derive(Clone)]
    enum MockMode {
        Active { v_norm: f32, i_norm: f32 },
        IdleTimeout,
        PlaybackStopped,
        Stalled(&'static str),
    }

    struct MockBackend {
        profile: SpeakerProfile,
        mode: MockMode,
        unlock_pings: u64,
        last_unlock_magic: Option<u32>,
        hw_gain_writes: u64,
        last_hw_gain_db: Option<f64>,
    }

    impl MockBackend {
        fn new(profile: &SpeakerProfile, mode: MockMode) -> Self {
            Self {
                profile: profile.clone(),
                mode,
                unlock_pings: 0,
                last_unlock_magic: None,
                hw_gain_writes: 0,
                last_hw_gain_db: None,
            }
        }
    }

    impl GuardBackend for MockBackend {
        fn poll_sense_period(&mut self, sense_interleaved: &mut [f32]) -> SensePoll {
            match self.mode {
                MockMode::Active { v_norm, i_norm } => {
                    let ch = self.profile.sense_channels;
                    let frames = sense_interleaved.len() / ch;
                    sense_interleaved.fill(0.0);
                    for drv in &self.profile.drivers {
                        for f in 0..frames {
                            sense_interleaved[f * ch + drv.sense_v_slot] = v_norm;
                            sense_interleaved[f * ch + drv.sense_i_slot] = i_norm;
                        }
                    }
                    SensePoll::Frames(frames)
                }
                MockMode::IdleTimeout => SensePoll::IdleTimeout,
                MockMode::PlaybackStopped => SensePoll::PlaybackStopped,
                MockMode::Stalled(msg) => SensePoll::Stalled(msg.to_string()),
            }
        }

        fn ping_unlock(&mut self, unlock_magic: u32) -> Result<(), String> {
            self.unlock_pings += 1;
            self.last_unlock_magic = Some(unlock_magic);
            Ok(())
        }

        fn apply_hw_gain_db(&mut self, gain_db: f64) -> Result<(), String> {
            self.hw_gain_writes += 1;
            self.last_hw_gain_db = Some(gain_db);
            Ok(())
        }

        fn read_hwmon_die_temp_c(&mut self) -> Option<f64> {
            Some(30.0)
        }
    }

    fn sample_profile() -> SpeakerProfile {
        SpeakerProfile {
            id: "unit-test-speaker".to_string(),
            compatibles: vec!["vendor,test-machine".to_string()],
            model_name: "Test Machine".to_string(),
            sample_rate: 48_000,
            sense_channels: 4,
            sense_pcm_device: 2,
            card_id_match: "TestCard".to_string(),
            kernel_guard: KernelGuardConfig {
                kind: KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK.to_string(),
                unlock_control: "Synthetic Guard Unlock".to_string(),
                activity_control: Some("Synthetic Activity Rate".to_string()),
                unlock_magic: 0x5a5a_c3c3,
                ping_interval_ms: 80,
                lease_timeout_ms: 250,
                poll_timeout_ms: 120,
            },
            safe_gain_db: -24.0,
            amp_step_db: 0.5,
            amp_hwmon_name: None,
            drivers: vec![DriverConfig {
                name: "left".to_string(),
                mixer_volume_control: "Left Speaker Volume".to_string(),
                sense_v_slot: 0,
                sense_i_slot: 1,
                thermal: ThermalCalibration {
                    v_scale: 16.0,
                    i_scale: 4.0,
                    r_dc_25c: 6.0,
                    tempco_alpha: 0.00393,
                    r_th_coil_to_mag: 14.0,
                    c_th_coil: 0.08,
                    r_th_mag_to_amb: 12.0,
                    c_th_mag: 3.5,
                    warn_coil_temp_c: 80.0,
                    max_coil_temp_c: 95.0,
                    emergency_coil_temp_c: 105.0,
                    ambient_temp_c: 25.0,
                },
                excursion: ExcursionModel {
                    f0_hz: 110.0,
                    q_ts: 0.9,
                    bl_over_kms_mm_per_v: 0.14,
                    x_warn_mm: 0.40,
                    x_max_mm: 0.55,
                },
            }],
        }
    }

    #[test]
    fn test_active_thermal_ramp_pre_emergency_clamp_and_recovery() {
        let profile = sample_profile();
        profile.validate().expect("valid profile");
        let mut ctrl = GuardController::new(profile.clone(), 256);
        let mut mock = MockBackend::new(
            &profile,
            MockMode::Active {
                v_norm: 0.95,
                i_norm: 0.95,
            },
        );

        let mut saw_pre_emergency = false;
        for _ in 0..450 {
            let targets = ctrl.step(&mut mock).expect("active step ok");
            assert!(targets.hw_gain_target_db <= 0.0);
            if !ctrl.safety.hw_clamp_engaged()
                && targets.max_coil_temp_c > 82.0
                && targets.hw_gain_target_db < -0.5
            {
                saw_pre_emergency = true;
            }
        }
        assert!(
            saw_pre_emergency,
            "expected smooth pre-emergency thermal attenuation above warn_coil_temp_c"
        );
        assert!(ctrl.safety.hw_clamp_engaged());
        assert!(mock.last_hw_gain_db.unwrap() <= profile.safe_gain_db);
        assert!(mock.unlock_pings > 0);
        assert_eq!(mock.last_unlock_magic, Some(0x5a5a_c3c3));

        // Active quiet playback cools down and clears emergency clamp back near 0 dB.
        mock.mode = MockMode::Active {
            v_norm: 0.0,
            i_norm: 0.0,
        };
        for _ in 0..8000 {
            let targets = ctrl.step(&mut mock).expect("cooling step ok");
            if !ctrl.safety.hw_clamp_engaged() && targets.hw_gain_target_db > -0.05 {
                break;
            }
        }
        assert!(!ctrl.safety.hw_clamp_engaged());
        assert!(
            mock.last_hw_gain_db.unwrap() <= 0.0 && mock.last_hw_gain_db.unwrap() > -0.05,
            "expected recovery near 0.0 dB, got {:?}",
            mock.last_hw_gain_db
        );
    }

    #[test]
    fn test_no_sense_frames_idle_timeout_clamps_stops_pings_and_cools() {
        let profile = sample_profile();
        profile.validate().expect("valid profile");
        let mut ctrl = GuardController::new(profile.clone(), 256);
        let mut mock = MockBackend::new(
            &profile,
            MockMode::Active {
                v_norm: 0.95,
                i_norm: 0.95,
            },
        );

        // Heat speakers up during active playback.
        for _ in 0..450 {
            ctrl.step(&mut mock).expect("active heating ok");
        }
        let hot_temp = ctrl.safety.targets().max_coil_temp_c;
        assert!(hot_temp > 105.0);
        assert!(ctrl.safety.hw_clamp_engaged());
        let pings_before_idle = mock.unlock_pings;
        assert!(pings_before_idle > 0);

        // Transition to idle timeout (no sense frames arriving):
        // must clamp to safe_gain_db, send 0 new unlock pings, cool passively, and never error.
        mock.mode = MockMode::IdleTimeout;
        for _ in 0..250 {
            let t = ctrl.step(&mut mock).expect("idle timeout must not error");
            assert!(ctrl.is_idle());
            assert_eq!(mock.last_hw_gain_db, Some(profile.safe_gain_db));
            assert!(t.max_coil_temp_c.is_finite());
        }
        assert_eq!(
            mock.unlock_pings, pings_before_idle,
            "idle timeout must send zero new unlock pings"
        );
        let cooled_temp = ctrl.safety.targets().max_coil_temp_c;
        assert!(
            cooled_temp < hot_temp - 20.0,
            "coil must cool significantly during idle: hot={hot_temp}, cooled={cooled_temp}"
        );
        assert!(
            !ctrl.safety.hw_clamp_engaged(),
            "emergency clamp hysteresis must clear once cooled during idle (temp={cooled_temp})"
        );

        // PlaybackStopped behaves the same way cleanly.
        mock.mode = MockMode::PlaybackStopped;
        let t_stop = ctrl
            .step(&mut mock)
            .expect("playback stopped must not error");
        assert!(t_stop.max_coil_temp_c <= cooled_temp);
        assert_eq!(mock.unlock_pings, pings_before_idle);
        assert_eq!(mock.last_hw_gain_db, Some(profile.safe_gain_db));
    }

    #[test]
    fn test_active_playback_sense_stall_clamps_stops_pings_and_errors() {
        let profile = sample_profile();
        profile.validate().expect("valid profile");
        let mut ctrl = GuardController::new(profile.clone(), 256);
        let mut mock = MockBackend::new(
            &profile,
            MockMode::Active {
                v_norm: 0.1,
                i_norm: 0.1,
            },
        );

        // Establish active playback with hardware gain near 0.0 dB.
        for _ in 0..20 {
            ctrl.step(&mut mock).expect("active ok");
        }
        assert_eq!(mock.last_hw_gain_db, Some(0.0));
        let pings_before_stall = mock.unlock_pings;
        assert!(pings_before_stall > 0);

        // Sense PCM stalls while playback is active -> immediate clamp, 0 new pings, clean Err.
        mock.mode = MockMode::Stalled("sense PCM stalled during active playback");
        let err = ctrl
            .step(&mut mock)
            .expect_err("stall during active playback must return Err");
        assert!(err.contains("stalled"));
        assert_eq!(mock.last_hw_gain_db, Some(profile.safe_gain_db));
        assert_eq!(
            mock.unlock_pings, pings_before_stall,
            "stall must not send any unlock ping"
        );
    }
}
