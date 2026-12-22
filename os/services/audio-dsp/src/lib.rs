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

/// Explicit three-state monitor tracking for capture freshness and passive cooling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonitorState {
    /// `activity_control` is configured and just confirmed idle (`== 0`).
    /// Passive zero-power cooling may be credited only for elapsed time between
    /// consecutive confirmed-idle observations.
    IdleConfirmed,
    /// Fresh valid IV-sense frames were just read and validated.
    CaptureValid,
    /// Capture state is unknown (session startup before first frame, poll timeout
    /// without confirmed idle, XRUN/suspend recovery, or capture error).
    /// Hardware is clamped to `safe_gain_db`, lease renewal is halted, and ZERO
    /// passive cooling is credited.
    Unknown,
}

/// Outcome of polling one sense capture period from a `GuardBackend`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensePoll {
    /// `n` interleaved sense frames were written into the provided buffer.
    Frames(usize),
    /// Poll timed out with no frames (unknown capture state; never credits cooling).
    IdleTimeout,
    /// Playback confirmed stopped (`activity_control == 0`).
    PlaybackStopped,
    /// Sense capture stalled or failed while playback was active.
    Stalled(String),
}

/// Backend interface for the simplified `GuardController` state machine.
pub trait GuardBackend {
    /// Wait for and read one period of normalized `f32` interleaved IV-sense samples.
    fn poll_sense_period(&mut self, sense_interleaved: &mut [f32]) -> SensePoll;
    /// Send the profile's `unlock_magic` keepalive to the configured unlock control.
    fn ping_unlock(&mut self, unlock_magic: u32) -> Result<(), String>;
    /// Apply a hardware mixer gain target (`<= max_gain_db <= 0.0 dB`) to all driver controls.
    fn apply_hw_gain_db(&mut self, gain_db: f64) -> Result<(), String>;
    /// Optionally read amplifier die/board temperature (deg C) for ambient tracking.
    fn read_hwmon_die_temp_c(&mut self) -> Option<f64>;
}

/// Stateful speaker-protection guard controller driving `SafetyEngine` and a `GuardBackend`.
///
/// Safety invariants:
/// - Protective gain writes ALWAYS precede watchdog lease renewals.
/// - Lease renewal and any gain lift above `safe_gain_db` are gated on
///   `!stop_requested && safety.allows_renewal() && last_gain_write_ok`.
/// - `SensePoll::IdleTimeout` enters `MonitorState::Unknown`: clamps to `safe_gain_db`,
///   stops pinging unlock, and credits ZERO passive cooling.
/// - `SensePoll::PlaybackStopped` enters `MonitorState::IdleConfirmed`: clamps to
///   `safe_gain_db`, stops pinging unlock, and credits passive cooling ONLY for the
///   explicit `dt_s` supplied to `step_with_dt`.
pub struct GuardController {
    profile: SpeakerProfile,
    pub safety: SafetyEngine,
    sense_buf: Vec<f32>,
    frames_per_period: usize,
    ms_since_ping: f64,
    ms_since_hwmon: f64,
    ping_active: bool,
    monitor_state: MonitorState,
    stop_requested: bool,
    last_gain_write_ok: bool,
    periods_processed: u64,
}

impl GuardController {
    pub fn new(profile: SpeakerProfile, frames_per_period: usize) -> Self {
        let frames = frames_per_period.clamp(32, 4096);
        let sense_ch = profile.sense_channels.clamp(2, 64);
        let buf_len = frames.saturating_mul(sense_ch);
        let safety = SafetyEngine::new(&profile);
        Self {
            profile,
            safety,
            sense_buf: vec![0.0; buf_len],
            frames_per_period: frames,
            ms_since_ping: 0.0,
            ms_since_hwmon: 0.0,
            ping_active: false,
            monitor_state: MonitorState::Unknown,
            stop_requested: false,
            last_gain_write_ok: false,
            periods_processed: 0,
        }
    }

    pub fn profile(&self) -> &SpeakerProfile {
        &self.profile
    }

    pub fn periods_processed(&self) -> u64 {
        self.periods_processed
    }

    pub fn monitor_state(&self) -> MonitorState {
        self.monitor_state
    }

    pub fn is_idle(&self) -> bool {
        self.monitor_state != MonitorState::CaptureValid
    }

    pub fn request_stop(&mut self) {
        self.stop_requested = true;
    }

    /// Execute one step without crediting fabricated idle elapsed time.
    pub fn step<B: GuardBackend>(&mut self, backend: &mut B) -> Result<SafetyTargets, String> {
        self.step_with_dt(backend, 0.0)
    }

    /// Execute one step, crediting `dt_s` of passive cooling ONLY on confirmed idle
    /// (`SensePoll::PlaybackStopped`).
    pub fn step_with_dt<B: GuardBackend>(
        &mut self,
        backend: &mut B,
        dt_s: f64,
    ) -> Result<SafetyTargets, String> {
        let safe_gain_db = self.profile.safe_gain_db.min(self.profile.max_gain_db);
        let max_gain_db = self.profile.max_gain_db.min(0.0);

        if self.stop_requested {
            self.ping_active = false;
            self.ms_since_ping = 0.0;
            self.monitor_state = MonitorState::Unknown;
            self.last_gain_write_ok = backend.apply_hw_gain_db(safe_gain_db).is_ok();
            return Ok(self.safety.targets());
        }

        match backend.poll_sense_period(&mut self.sense_buf) {
            SensePoll::Frames(raw_frames) => {
                let frames = raw_frames.min(self.frames_per_period);
                if frames == 0 {
                    self.ping_active = false;
                    self.monitor_state = MonitorState::Unknown;
                    self.last_gain_write_ok = backend.apply_hw_gain_db(safe_gain_db).is_ok();
                    return Err("sense backend returned 0 frames".to_string());
                }
                let sense_ch = self.profile.sense_channels;
                let targets = self
                    .safety
                    .process_sense_f32(&self.sense_buf[..frames * sense_ch]);
                let dt_ms = (frames as f64 / f64::from(self.safety.sample_rate())) * 1000.0;
                self.ms_since_ping += dt_ms;
                self.ms_since_hwmon += dt_ms;

                if self.ms_since_hwmon >= 500.0 {
                    if let Some(die_c) = backend.read_hwmon_die_temp_c() {
                        self.safety
                            .update_hwmon_die_temp(die_c, self.ms_since_hwmon / 1000.0);
                    }
                    self.ms_since_hwmon = 0.0;
                }

                // Single gate: apply protective gain FIRST; renew ONLY if gain write succeeded,
                // stop was not requested, and SafetyEngine authorizes renewal.
                let allow_lift = !self.stop_requested && self.safety.allows_renewal();
                let target_db = if allow_lift {
                    targets.hw_gain_target_db.min(max_gain_db)
                } else {
                    safe_gain_db
                };

                if let Err(err) = backend.apply_hw_gain_db(target_db) {
                    self.last_gain_write_ok = false;
                    self.ping_active = false;
                    self.monitor_state = MonitorState::Unknown;
                    return Err(err);
                }
                self.last_gain_write_ok = true;

                if allow_lift && self.last_gain_write_ok {
                    let ping_interval_ms = self.profile.kernel_guard.ping_interval_ms as f64;
                    if !self.ping_active || self.ms_since_ping >= ping_interval_ms {
                        backend.ping_unlock(self.profile.kernel_guard.unlock_magic)?;
                        self.ms_since_ping = 0.0;
                        self.ping_active = true;
                    }
                    self.monitor_state = MonitorState::CaptureValid;
                } else {
                    self.ping_active = false;
                    self.ms_since_ping = 0.0;
                    self.monitor_state = MonitorState::Unknown;
                }

                self.periods_processed = self.periods_processed.saturating_add(1);
                Ok(targets)
            }
            SensePoll::IdleTimeout => {
                // Unknown capture state: clamp, halt renewals, and credit ZERO passive cooling.
                self.ping_active = false;
                self.ms_since_ping = 0.0;
                self.monitor_state = MonitorState::Unknown;
                if let Err(err) = backend.apply_hw_gain_db(safe_gain_db) {
                    self.last_gain_write_ok = false;
                    return Err(err);
                }
                self.last_gain_write_ok = true;
                Ok(self.safety.targets())
            }
            SensePoll::PlaybackStopped => {
                // Confirmed idle: clamp, halt renewals, and cool ONLY by explicit elapsed `dt_s`.
                self.ping_active = false;
                self.ms_since_ping = 0.0;
                self.monitor_state = MonitorState::IdleConfirmed;
                if let Err(err) = backend.apply_hw_gain_db(safe_gain_db) {
                    self.last_gain_write_ok = false;
                    return Err(err);
                }
                self.last_gain_write_ok = true;
                let targets = if dt_s.is_finite() && dt_s > 0.0 {
                    self.ms_since_hwmon += dt_s * 1000.0;
                    if self.ms_since_hwmon >= 500.0 {
                        if let Some(die_c) = backend.read_hwmon_die_temp_c() {
                            self.safety
                                .update_hwmon_die_temp(die_c, self.ms_since_hwmon / 1000.0);
                        }
                        self.ms_since_hwmon = 0.0;
                    }
                    self.safety.cool_idle(dt_s)
                } else {
                    self.safety.targets()
                };
                Ok(targets)
            }
            SensePoll::Stalled(err) => {
                self.ping_active = false;
                self.ms_since_ping = 0.0;
                self.monitor_state = MonitorState::Unknown;
                self.last_gain_write_ok = backend.apply_hw_gain_db(safe_gain_db).is_ok();
                Err(err)
            }
        }
    }
}

/// Event delivered by a single poll step of the active protection session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionEvent {
    /// One valid sense capture period was read and fed into `SafetyEngine`.
    Frames,
    /// Non-blocking capture returned `EAGAIN` (no period ready yet).
    WouldBlock,
    /// Capture overrun (`EPIPE`).
    Xrun,
    /// Capture PCM suspended (`ESTRPIPE`).
    Suspended,
    /// `activity_control` transitioned to `0` (confirmed idle).
    ConfirmedIdle,
    /// `activity_control` transitioned to a new active sample rate.
    RateChanged(u32),
    /// A control event arrived without changing playback state.
    ControlWakeup,
    /// `poll()` timed out with no ready descriptor.
    PollTimeout,
    /// Stop signal requested (`SIGTERM` / `SIGINT`).
    StopRequested,
}

/// Error returned when opening or configuring the sense capture PCM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureOpenError {
    /// Recoverable open or hardware-parameter negotiation error; the outer loop
    /// stays clamped and retries with backoff without exiting.
    Transient(String),
    /// Non-recoverable capture setup error; terminates the service loop.
    Fatal(String),
}

/// Reason an active protection session returned to the outer service loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionExit {
    ReturnToIdle,
    ChangeRate(u32),
    TransientBackoff,
    TransientCaptureError(String),
    Stop,
}

/// Operations required by the shared active-session state machine.
///
/// Implemented by the Linux ALSA ioctl backend in `src/alsa.rs` and by
/// deterministic in-memory test harnesses under `#[cfg(test)]`.
pub trait SessionOps {
    fn stop_requested(&self) -> bool;
    fn has_activity_control(&self) -> bool;
    /// Apply safe gain while the kernel volume ceiling is still engaged.
    fn apply_locked_safe_ceiling(&mut self) -> Result<(), String>;
    /// Open, configure, and start non-blocking sense capture (while still locked).
    fn start_capture(
        &mut self,
        active_rate: u32,
        safety: &mut SafetyEngine,
    ) -> Result<(), CaptureOpenError>;
    /// Wait up to `timeout_ms` on capture + control descriptors and return one event.
    fn poll_once(
        &mut self,
        timeout_ms: u64,
        safety: &mut SafetyEngine,
    ) -> Result<SessionEvent, String>;
    /// Write `target_db` through the single gain-write point (enforcing `max_gain_db`).
    fn apply_gain_db(&mut self, target_db: f64, force: bool) -> Result<(), String>;
    /// Invalidate per-control cached raw values.
    fn invalidate_gain_cache(&mut self);
    /// Refresh volume control ranges after unlocking and verify `safe_gain_db` representability.
    fn refresh_volume_ranges(&mut self) -> Result<(), String>;
    /// Renew the kernel watchdog unlock control.
    fn ping_unlock(&mut self) -> Result<(), String>;
    /// Recover from a capture `EPIPE` overrun (`PREPARE` + `START` with bounded backoff).
    fn recover_xrun(&mut self, attempt: u32) -> Result<(), String>;
    /// Recover from a capture `ESTRPIPE` suspend (`RESUME` or `PREPARE` + `START`).
    /// Returns `Ok(true)` if resumed, `Ok(false)` if caller should back off in clamped idle.
    fn recover_suspend(&mut self) -> Result<bool, String>;
    /// Query `activity_control` directly (`Ok(Some(0))` = idle, `Ok(Some(rate))` = active).
    fn read_activity_rate(&mut self) -> Result<Option<u32>, String>;
    /// Optional hwmon ambient die temperature update.
    fn maybe_update_hwmon(&mut self, safety: &mut SafetyEngine);
    /// Monotonic clock in milliseconds for absolute stall deadlines and ping spacing.
    fn now_ms(&self) -> u64;
}

const MAX_CONSECUTIVE_XRUNS: u32 = 3;

/// Active protection session state machine shared by the Linux ALSA backend and tests.
///
/// Startup & active ordering invariants:
/// 1. Check stop flag before touching capture or unlock controls.
/// 2. Write safe gain while the kernel ceiling is still engaged.
/// 3. Start non-blocking sense capture (still locked — zero unlock yet).
/// 4. Wait for the first valid `SessionEvent::Frames` under an absolute `poll_timeout_ms`
///    deadline (control wakeups never reset the deadline).
/// 5. Only after fresh valid sense frames arrive and `!stop_requested && safety.allows_renewal()`:
///    unlock, immediately refresh and verify unlocked volume ranges, and apply target gain.
/// 6. On every subsequent valid period: apply protective gain FIRST, then renew lease ONLY
///    if gain writes succeeded, `!stop_requested`, and `safety.allows_renewal()`.
/// 7. On XRUN (`EPIPE`), suspend (`ESTRPIPE`), or unknown timeout: enter `MonitorState::Unknown`,
///    clamp to `safe_gain_db`, invalidate gain cache, stop renewing, preserve thermal state
///    (zero passive cooling), and require fresh valid frames before renewing again.
pub fn run_active_session_loop<O: SessionOps>(
    active_rate: u32,
    profile: &SpeakerProfile,
    ops: &mut O,
    safety: &mut SafetyEngine,
) -> Result<SessionExit, String> {
    if ops.stop_requested() {
        return Ok(SessionExit::Stop);
    }

    safety.set_sample_rate(active_rate);

    // Step 1: Establish safe gain while the kernel lock is still engaged.
    ops.apply_locked_safe_ceiling()?;

    // Step 2: Open, configure, and start non-blocking sense capture (still locked).
    if let Err(err) = ops.start_capture(active_rate, safety) {
        let _ = ops.apply_locked_safe_ceiling();
        return match err {
            CaptureOpenError::Transient(msg) => Ok(SessionExit::TransientCaptureError(msg)),
            CaptureOpenError::Fatal(msg) => Err(msg),
        };
    }

    let ping_interval_ms = profile.kernel_guard.ping_interval_ms;
    let poll_timeout_ms = profile.kernel_guard.poll_timeout_ms;

    let mut session_unlocked = false;
    let mut last_ping_ms: Option<u64> = None;
    let mut last_valid_frame_ms = ops.now_ms();
    let mut state = MonitorState::Unknown;
    let mut consecutive_xruns: u32 = 0;

    loop {
        if ops.stop_requested() {
            let _ = ops.apply_gain_db(profile.safe_gain_db, true);
            return Ok(SessionExit::Stop);
        }

        let elapsed_since_frame = ops.now_ms().saturating_sub(last_valid_frame_ms);
        let remaining_ms = poll_timeout_ms.saturating_sub(elapsed_since_frame);

        let event = if remaining_ms == 0 {
            SessionEvent::PollTimeout
        } else {
            ops.poll_once(remaining_ms, safety)?
        };

        if ops.stop_requested() || event == SessionEvent::StopRequested {
            let _ = ops.apply_gain_db(profile.safe_gain_db, true);
            return Ok(SessionExit::Stop);
        }

        match event {
            SessionEvent::ConfirmedIdle => {
                // Do NOT credit passive cooling for the elapsed window before idle was confirmed.
                ops.apply_gain_db(profile.safe_gain_db, true)?;
                return Ok(SessionExit::ReturnToIdle);
            }
            SessionEvent::RateChanged(next_rate) => {
                ops.apply_gain_db(profile.safe_gain_db, true)?;
                return Ok(SessionExit::ChangeRate(next_rate));
            }
            SessionEvent::Frames => {
                let now = ops.now_ms();
                last_valid_frame_ms = now;
                consecutive_xruns = 0;

                // Single gate controlling both gain lift above safe_gain_db and lease renewal.
                let allow_lift = !ops.stop_requested() && safety.allows_renewal();
                if !allow_lift {
                    state = MonitorState::Unknown;
                    session_unlocked = false;
                    last_ping_ms = None;
                    ops.apply_gain_db(profile.safe_gain_db, true)?;
                    continue;
                }

                if !session_unlocked {
                    // First unlock of this session (or first after Unknown/XRUN/suspend recovery):
                    // occurs strictly AFTER fresh valid sense frames arrived.
                    if ops.stop_requested() || !safety.allows_renewal() {
                        ops.apply_gain_db(profile.safe_gain_db, true)?;
                        return Ok(SessionExit::Stop);
                    }
                    ops.ping_unlock()?;
                    ops.refresh_volume_ranges()?;
                    ops.apply_gain_db(safety.targets().hw_gain_target_db, true)?;
                    session_unlocked = true;
                    last_ping_ms = Some(now);
                } else {
                    // Subsequent periods: apply protective gain FIRST, renew strictly AFTER.
                    let target_db = safety.targets().hw_gain_target_db;
                    ops.apply_gain_db(target_db, false)?;
                    if !ops.stop_requested()
                        && safety.allows_renewal()
                        && last_ping_ms
                            .map_or(true, |prev| now.saturating_sub(prev) >= ping_interval_ms)
                    {
                        ops.ping_unlock()?;
                        last_ping_ms = Some(now);
                    }
                }
                state = MonitorState::CaptureValid;
                ops.maybe_update_hwmon(safety);
                continue;
            }
            SessionEvent::Xrun => {
                // Enter Unknown: clamp, invalidate cache, halt renewals, preserve thermal state.
                state = MonitorState::Unknown;
                session_unlocked = false;
                last_ping_ms = None;
                ops.invalidate_gain_cache();
                ops.apply_gain_db(profile.safe_gain_db, true)?;

                if ops.has_activity_control() && ops.read_activity_rate()? == Some(0) {
                    return Ok(SessionExit::ReturnToIdle);
                }
                consecutive_xruns = consecutive_xruns.saturating_add(1);
                if consecutive_xruns > MAX_CONSECUTIVE_XRUNS {
                    return Ok(SessionExit::TransientBackoff);
                }
                if ops.recover_xrun(consecutive_xruns).is_err() {
                    return Ok(SessionExit::TransientBackoff);
                }
                last_valid_frame_ms = ops.now_ms();
                continue;
            }
            SessionEvent::Suspended => {
                // Enter Unknown: clamp, invalidate cache, halt renewals, preserve thermal state.
                state = MonitorState::Unknown;
                session_unlocked = false;
                last_ping_ms = None;
                ops.invalidate_gain_cache();
                ops.apply_gain_db(profile.safe_gain_db, true)?;

                if ops.has_activity_control() && ops.read_activity_rate()? == Some(0) {
                    return Ok(SessionExit::ReturnToIdle);
                }
                match ops.recover_suspend() {
                    Ok(true) => {
                        consecutive_xruns = 0;
                        last_valid_frame_ms = ops.now_ms();
                        continue;
                    }
                    Ok(false) | Err(_) => return Ok(SessionExit::TransientBackoff),
                }
            }
            SessionEvent::WouldBlock | SessionEvent::ControlWakeup | SessionEvent::PollTimeout => {
                // Fall through to absolute stall deadline check below.
            }
            SessionEvent::StopRequested => {
                let _ = ops.apply_gain_db(profile.safe_gain_db, true);
                return Ok(SessionExit::Stop);
            }
        }

        // Absolute freshness deadline: fires whenever no valid frames arrived within
        // `poll_timeout_ms`, regardless of how many control events or EAGAIN wakeups occurred.
        let now = ops.now_ms();
        if now.saturating_sub(last_valid_frame_ms) >= poll_timeout_ms {
            if ops.has_activity_control() {
                if ops.read_activity_rate()? == Some(0) {
                    ops.apply_gain_db(profile.safe_gain_db, true)?;
                    return Ok(SessionExit::ReturnToIdle);
                }
                ops.invalidate_gain_cache();
                ops.apply_gain_db(profile.safe_gain_db, true)?;
                return Ok(SessionExit::TransientBackoff);
            }

            // No activity_control configured: enter Unknown, clamp, halt renewals, and credit
            // ZERO passive cooling until fresh valid sense frames arrive.
            if state != MonitorState::Unknown || session_unlocked {
                ops.invalidate_gain_cache();
                ops.apply_gain_db(profile.safe_gain_db, true)?;
            }
            state = MonitorState::Unknown;
            session_unlocked = false;
            last_ping_ms = None;
            last_valid_frame_ms = now;
            ops.maybe_update_hwmon(safety);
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
    use std::collections::VecDeque;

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
        fail_gain_writes: bool,
        ops: Vec<&'static str>,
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
                fail_gain_writes: false,
                ops: Vec::new(),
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
            self.ops.push("ping_unlock");
            self.unlock_pings += 1;
            self.last_unlock_magic = Some(unlock_magic);
            Ok(())
        }

        fn apply_hw_gain_db(&mut self, gain_db: f64) -> Result<(), String> {
            self.ops.push("apply_hw_gain");
            if self.fail_gain_writes {
                return Err("injected gain write failure".to_string());
            }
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
            max_gain_db: 0.0,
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

    fn cool_controller_to_ambient(ctrl: &mut GuardController, mock: &mut MockBackend) {
        let prev_mode = mock.mode.clone();
        mock.mode = MockMode::PlaybackStopped;
        for _ in 0..80 {
            ctrl.step_with_dt(mock, 1.0).expect("cool down ok");
        }
        mock.mode = prev_mode;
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
        // Cool past the conservative hot-start clamp so we test the full ambient->hot ramp.
        cool_controller_to_ambient(&mut ctrl, &mut mock);
        assert!(!ctrl.safety.hw_clamp_engaged());

        let mut saw_pre_emergency = false;
        for _ in 0..450 {
            let targets = ctrl.step(&mut mock).expect("active step ok");
            assert!(targets.hw_gain_target_db <= profile.max_gain_db);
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

        // Active quiet playback cools down and clears emergency clamp back near max_gain_db.
        mock.mode = MockMode::Active {
            v_norm: 0.0,
            i_norm: 0.0,
        };
        for _ in 0..10_000 {
            let targets = ctrl.step(&mut mock).expect("cooling step ok");
            if !ctrl.safety.hw_clamp_engaged()
                && targets.hw_gain_target_db > profile.max_gain_db - 0.05
            {
                break;
            }
        }
        assert!(!ctrl.safety.hw_clamp_engaged());
        assert!(
            mock.last_hw_gain_db.unwrap() <= profile.max_gain_db
                && mock.last_hw_gain_db.unwrap() > profile.max_gain_db - 0.05,
            "expected recovery near {} dB, got {:?}",
            profile.max_gain_db,
            mock.last_hw_gain_db
        );
    }

    #[test]
    fn test_confirmed_idle_clamps_stops_pings_and_cools_with_explicit_dt() {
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

        // Confirmed PlaybackStopped with explicit elapsed dt_s cools passively and sends 0 pings.
        mock.mode = MockMode::PlaybackStopped;
        for _ in 0..100 {
            let t = ctrl
                .step_with_dt(&mut mock, 0.5)
                .expect("confirmed idle must not error");
            assert_eq!(ctrl.monitor_state(), MonitorState::IdleConfirmed);
            assert_eq!(mock.last_hw_gain_db, Some(profile.safe_gain_db));
            assert!(t.max_coil_temp_c.is_finite());
        }
        assert_eq!(
            mock.unlock_pings, pings_before_idle,
            "confirmed idle must send zero new unlock pings"
        );
        let cooled_temp = ctrl.safety.targets().max_coil_temp_c;
        assert!(
            cooled_temp < hot_temp - 20.0,
            "coil must cool significantly during confirmed idle: hot={hot_temp}, cooled={cooled_temp}"
        );
        assert!(
            !ctrl.safety.hw_clamp_engaged(),
            "emergency clamp hysteresis must clear once cooled during confirmed idle (temp={cooled_temp})"
        );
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
        cool_controller_to_ambient(&mut ctrl, &mut mock);

        // Establish active playback with hardware gain at max_gain_db.
        for _ in 0..20 {
            ctrl.step(&mut mock).expect("active ok");
        }
        assert!(
            mock.last_hw_gain_db.unwrap() <= profile.max_gain_db
                && mock.last_hw_gain_db.unwrap() > profile.max_gain_db - 0.1
        );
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

    #[test]
    fn test_finding2_gain_applied_before_first_unlock_renewal() {
        let profile = sample_profile();
        let mut ctrl = GuardController::new(profile.clone(), 256);
        let mut mock = MockBackend::new(
            &profile,
            MockMode::Active {
                v_norm: 0.1,
                i_norm: 0.1,
            },
        );
        ctrl.step(&mut mock).expect("step ok");
        assert!(
            mock.ops.len() >= 2,
            "expected gain write and unlock ping, got {:?}",
            mock.ops
        );
        assert_eq!(
            mock.ops[0], "apply_hw_gain",
            "protective gain write must precede lease renewal, ops={:?}",
            mock.ops
        );
    }

    #[test]
    fn test_finding4_unknown_timeout_no_unjustified_cooling() {
        let mut profile = sample_profile();
        profile.kernel_guard.activity_control = None;
        let mut ctrl = GuardController::new(profile.clone(), 256);
        let mut mock = MockBackend::new(
            &profile,
            MockMode::Active {
                v_norm: 0.95,
                i_norm: 0.95,
            },
        );
        for _ in 0..450 {
            ctrl.step(&mut mock).expect("heat ok");
        }
        let hot_temp = ctrl.safety.targets().max_coil_temp_c;
        assert!(hot_temp > 105.0);

        // Without confirmed idle, IdleTimeout is Unknown state and must NOT cool passively.
        mock.mode = MockMode::IdleTimeout;
        for _ in 0..50 {
            ctrl.step(&mut mock).expect("timeout ok");
            assert_eq!(ctrl.monitor_state(), MonitorState::Unknown);
        }
        let after_temp = ctrl.safety.targets().max_coil_temp_c;
        assert!(
            after_temp >= hot_temp - 1e-6,
            "unknown timeout without confirmed idle must not credit passive cooling (hot={hot_temp}, after={after_temp})"
        );
    }

    #[test]
    fn test_finding6_gain_write_failure_prevents_renewal() {
        let profile = sample_profile();
        let mut ctrl = GuardController::new(profile.clone(), 256);
        let mut mock = MockBackend::new(
            &profile,
            MockMode::Active {
                v_norm: 0.1,
                i_norm: 0.1,
            },
        );
        mock.fail_gain_writes = true;
        let res = ctrl.step(&mut mock);
        assert!(res.is_err(), "failed gain write must return Err");
        assert_eq!(
            mock.unlock_pings, 0,
            "lease must NOT be renewed when protective gain write fails"
        );
    }

    #[test]
    fn test_finding9_non_finite_fault_blocks_unlock_renewal() {
        let profile = sample_profile();
        let mut ctrl = GuardController::new(profile.clone(), 256);
        let mut mock = MockBackend::new(
            &profile,
            MockMode::Active {
                v_norm: f32::NAN,
                i_norm: 0.1,
            },
        );
        let _ = ctrl.step(&mut mock);
        assert!(
            ctrl.safety.hw_clamp_engaged(),
            "non-finite input must engage clamp"
        );
        assert_eq!(
            mock.unlock_pings, 0,
            "lease must NOT be renewed while non-finite safety fault is latched"
        );
    }

    struct FakeSessionStep {
        advance_ms: u64,
        event: SessionEvent,
        feed_frames: Option<(f32, f32)>,
        set_stop_after_poll: bool,
    }

    struct FakeSessionOps {
        profile: SpeakerProfile,
        now_ms: u64,
        stop: bool,
        activity_rate: Option<u32>,
        steps: VecDeque<FakeSessionStep>,
        ops: Vec<&'static str>,
        applied_gains: Vec<f64>,
        unlock_count: u32,
        fail_refresh_ranges: bool,
        fail_gain_write: bool,
        start_capture_err: Option<CaptureOpenError>,
    }

    impl FakeSessionOps {
        fn new(profile: &SpeakerProfile) -> Self {
            Self {
                profile: profile.clone(),
                now_ms: 0,
                stop: false,
                activity_rate: Some(48_000),
                steps: VecDeque::new(),
                ops: Vec::new(),
                applied_gains: Vec::new(),
                unlock_count: 0,
                fail_refresh_ranges: false,
                fail_gain_write: false,
                start_capture_err: None,
            }
        }

        fn push(&mut self, advance_ms: u64, event: SessionEvent, feed_frames: Option<(f32, f32)>) {
            self.steps.push_back(FakeSessionStep {
                advance_ms,
                event,
                feed_frames,
                set_stop_after_poll: false,
            });
        }
    }

    impl SessionOps for FakeSessionOps {
        fn stop_requested(&self) -> bool {
            self.stop
        }

        fn has_activity_control(&self) -> bool {
            self.profile.kernel_guard.activity_control.is_some()
        }

        fn apply_locked_safe_ceiling(&mut self) -> Result<(), String> {
            self.ops.push("apply_locked_safe");
            Ok(())
        }

        fn start_capture(
            &mut self,
            _active_rate: u32,
            _safety: &mut SafetyEngine,
        ) -> Result<(), CaptureOpenError> {
            self.ops.push("start_capture");
            if let Some(err) = self.start_capture_err.clone() {
                return Err(err);
            }
            Ok(())
        }

        fn poll_once(
            &mut self,
            _timeout_ms: u64,
            safety: &mut SafetyEngine,
        ) -> Result<SessionEvent, String> {
            let Some(step) = self.steps.pop_front() else {
                self.stop = true;
                return Ok(SessionEvent::StopRequested);
            };
            self.now_ms = self.now_ms.saturating_add(step.advance_ms);
            if let Some((v, i)) = step.feed_frames {
                let mut buf = vec![0.0f32; 256 * self.profile.sense_channels];
                for f in 0..256 {
                    buf[f * self.profile.sense_channels] = v;
                    buf[f * self.profile.sense_channels + 1] = i;
                }
                safety.process_sense_f32(&buf);
            }
            if step.set_stop_after_poll {
                self.stop = true;
            }
            Ok(step.event)
        }

        fn apply_gain_db(&mut self, target_db: f64, _force: bool) -> Result<(), String> {
            self.ops.push("apply_gain");
            if self.fail_gain_write {
                return Err("injected gain write failure".to_string());
            }
            self.applied_gains.push(target_db);
            Ok(())
        }

        fn invalidate_gain_cache(&mut self) {
            self.ops.push("invalidate_cache");
        }

        fn refresh_volume_ranges(&mut self) -> Result<(), String> {
            self.ops.push("refresh_ranges");
            if self.fail_refresh_ranges {
                return Err("range cannot reach safe_gain_db".to_string());
            }
            Ok(())
        }

        fn ping_unlock(&mut self) -> Result<(), String> {
            self.ops.push("ping_unlock");
            self.unlock_count += 1;
            Ok(())
        }

        fn recover_xrun(&mut self, _attempt: u32) -> Result<(), String> {
            self.ops.push("recover_xrun");
            Ok(())
        }

        fn recover_suspend(&mut self) -> Result<bool, String> {
            self.ops.push("recover_suspend");
            Ok(true)
        }

        fn read_activity_rate(&mut self) -> Result<Option<u32>, String> {
            Ok(self.activity_rate)
        }

        fn maybe_update_hwmon(&mut self, _safety: &mut SafetyEngine) {}

        fn now_ms(&self) -> u64 {
            self.now_ms
        }
    }

    #[test]
    fn test_session_startup_withholds_unlock_until_first_valid_frame() {
        let profile = sample_profile();
        let mut safety = SafetyEngine::new(&profile);
        let mut ops = FakeSessionOps::new(&profile);

        // Withhold frame 0: poll times out -> must exit TransientBackoff with ZERO unlocks!
        ops.push(120, SessionEvent::PollTimeout, None);
        let exit = run_active_session_loop(48_000, &profile, &mut ops, &mut safety)
            .expect("session exit ok");
        assert_eq!(exit, SessionExit::TransientBackoff);
        assert_eq!(
            ops.unlock_count, 0,
            "zero unlocks permitted before first valid sense frame"
        );
        assert_eq!(ops.ops[0], "apply_locked_safe");
        assert_eq!(ops.ops[1], "start_capture");
    }

    #[test]
    fn test_session_startup_and_subsequent_period_order() {
        let profile = sample_profile();
        let mut safety = SafetyEngine::new(&profile);
        let mut ops = FakeSessionOps::new(&profile);

        // Period 1: first valid frame -> unlock -> refresh_ranges -> apply_gain (clamped safe).
        ops.push(10, SessionEvent::Frames, Some((0.1, 0.1)));
        // Period 2 after ping_interval_ms (80 ms): apply_gain MUST precede ping_unlock!
        ops.push(85, SessionEvent::Frames, Some((0.1, 0.1)));
        // Clean idle return.
        ops.push(5, SessionEvent::ConfirmedIdle, None);

        let exit = run_active_session_loop(48_000, &profile, &mut ops, &mut safety)
            .expect("session ok");
        assert_eq!(exit, SessionExit::ReturnToIdle);
        assert_eq!(
            ops.ops,
            vec![
                "apply_locked_safe",
                "start_capture",
                "ping_unlock",
                "refresh_ranges",
                "apply_gain",
                "apply_gain",
                "ping_unlock",
                "apply_gain",
            ]
        );
    }

    #[test]
    fn test_session_control_event_storm_does_not_defeat_absolute_stall_deadline() {
        let profile = sample_profile();
        let mut safety = SafetyEngine::new(&profile);
        let mut ops = FakeSessionOps::new(&profile);

        // Control wakeups arrive every 25 ms (much faster than poll_timeout_ms = 120 ms),
        // with NO sense frames arriving. Absolute deadline must fire at 125 ms!
        for _ in 0..10 {
            ops.push(25, SessionEvent::ControlWakeup, None);
        }

        let exit = run_active_session_loop(48_000, &profile, &mut ops, &mut safety)
            .expect("stall backoff ok");
        assert_eq!(exit, SessionExit::TransientBackoff);
        assert_eq!(ops.unlock_count, 0);
        assert!(
            ops.now_ms >= profile.kernel_guard.poll_timeout_ms,
            "deadline must trigger at or after poll_timeout_ms"
        );
        assert!(
            ops.now_ms < 200,
            "control wakeups must not postpone stall deadline indefinitely (now_ms={})",
            ops.now_ms
        );
    }

    #[test]
    fn test_session_xrun_and_suspend_clamp_preserve_thermal_state_and_require_fresh_frame() {
        let profile = sample_profile();
        let mut safety = SafetyEngine::new(&profile);
        // Heat the engine above emergency threshold first.
        let hot = vec![0.95f32, 0.95f32, 0.0, 0.0].repeat(256);
        for _ in 0..450 {
            safety.process_sense_f32(&hot);
        }
        let temp_before = safety.targets().max_coil_temp_c;
        assert!(temp_before > 105.0);

        let mut ops = FakeSessionOps::new(&profile);
        ops.push(5, SessionEvent::Frames, Some((0.05, 0.05)));
        ops.push(5, SessionEvent::Xrun, None);
        ops.push(5, SessionEvent::Suspended, None);
        ops.push(5, SessionEvent::Frames, Some((0.05, 0.05)));
        ops.push(5, SessionEvent::ConfirmedIdle, None);

        let exit = run_active_session_loop(48_000, &profile, &mut ops, &mut safety)
            .expect("recovery ok");
        assert_eq!(exit, SessionExit::ReturnToIdle);
        // Thermal state was preserved across XRUN and suspend (not reset to ambient!).
        assert!(
            safety.targets().max_coil_temp_c > 95.0,
            "thermal state must be preserved across XRUN/suspend, got {}",
            safety.targets().max_coil_temp_c
        );
        assert!(ops.ops.contains(&"recover_xrun"));
        assert!(ops.ops.contains(&"recover_suspend"));
        assert!(ops.ops.contains(&"invalidate_cache"));
    }

    #[test]
    fn test_session_stop_signal_after_frame_blocks_unlock_renewal() {
        let profile = sample_profile();
        let mut safety = SafetyEngine::new(&profile);
        let mut ops = FakeSessionOps::new(&profile);

        // Stop arrives during poll right as frame 0 returns -> ZERO unlocks permitted!
        ops.steps.push_back(FakeSessionStep {
            advance_ms: 5,
            event: SessionEvent::Frames,
            feed_frames: Some((0.1, 0.1)),
            set_stop_after_poll: true,
        });

        let exit = run_active_session_loop(48_000, &profile, &mut ops, &mut safety)
            .expect("stop exit ok");
        assert_eq!(exit, SessionExit::Stop);
        assert_eq!(
            ops.unlock_count, 0,
            "stop signal must block unlock renewal even after frames arrive"
        );
    }

    #[test]
    fn test_transient_capture_open_error_returns_typed_backoff() {
        let profile = sample_profile();
        let mut safety = SafetyEngine::new(&profile);
        let mut ops = FakeSessionOps::new(&profile);
        ops.start_capture_err = Some(CaptureOpenError::Transient(
            "device busy during rate transition".to_string(),
        ));

        let exit = run_active_session_loop(48_000, &profile, &mut ops, &mut safety)
            .expect("transient open error must not exit fatally");
        assert_eq!(
            exit,
            SessionExit::TransientCaptureError("device busy during rate transition".to_string())
        );
        assert_eq!(ops.unlock_count, 0);
        assert_eq!(
            ops.ops,
            vec!["apply_locked_safe", "start_capture", "apply_locked_safe"]
        );
    }

    #[test]
    fn test_fatal_capture_open_error_returns_err() {
        let profile = sample_profile();
        let mut safety = SafetyEngine::new(&profile);
        let mut ops = FakeSessionOps::new(&profile);
        ops.start_capture_err = Some(CaptureOpenError::Fatal(
            "SNDRV_PCM_IOCTL_START failed".to_string(),
        ));

        let res = run_active_session_loop(48_000, &profile, &mut ops, &mut safety);
        assert!(res.is_err(), "fatal open error must return Err");
        assert_eq!(ops.unlock_count, 0);
        assert_eq!(
            ops.ops,
            vec!["apply_locked_safe", "start_capture", "apply_locked_safe"]
        );
    }
}
