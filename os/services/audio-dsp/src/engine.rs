// SPDX-License-Identifier: GPL-3.0-only
//! Unified Stage 1 Signal-Path Speaker Protection Engine (`T600`).
//!
//! Single-loop state machine (`run_signal_path_service`) with zero separate heartbeat
//! threads and zero heap allocations in the active audio loop. Enforces `P1`–`P5`,
//! `F1`–`F9`, and G2 `R1`–`R11` identically across Linux ALSA and deterministic mock tests.

use std::fmt;

use crate::limiter::{ProcessedBlock, SpeakerLimiter, SILENCE_THRESHOLD_LSB};
use crate::profiles::SignalPathProfile;
use crate::thermal_sense::{SenseElectricalFault, SenseTransientFault, ZeroizeI16Buf};

/// Dedicated terminal exit status (`EX_CONFIG` = 78) returned after a Class B electrical
/// fault so systemd's `RestartPreventExitStatus=78` NEVER restarts the service and
/// re-energizes a faulted speaker coil even if the disk latch file could not be written.
pub const ELECTRICAL_FAULT_EXIT_CODE: u8 = 78;

/// Service error carrying the intended process exit code (`1` for recoverable/general
/// failures, [`ELECTRICAL_FAULT_EXIT_CODE`] = `78` for terminal Class B electrical faults).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceError {
    pub exit_code: u8,
    pub message: String,
}

impl ServiceError {
    #[must_use]
    pub fn general(message: impl Into<String>) -> Self {
        Self {
            exit_code: 1,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn electrical_fault(message: impl Into<String>) -> Self {
        Self {
            exit_code: ELECTRICAL_FAULT_EXIT_CODE,
            message: message.into(),
        }
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<String> for ServiceError {
    fn from(message: String) -> Self {
        Self::general(message)
    }
}

const DRIFT_TRIM_INTERVAL_NS: u64 = 200_000_000;
const DRIFT_DEADBAND_FRAMES: u64 = 128;
const MAX_BLOCK_AGE_CAP_NS: u64 = 25_000_000;
const ROUTE_REFUSAL_BACKOFF_MS: u32 = 1_000;
pub const RATE_SHIFT_BASE: i64 = 100_000;
pub const RATE_SHIFT_UNIT_PPM: i32 = 10;
pub const MAX_RATE_SHIFT_PPM: i32 = 200;
pub const MAX_CONSECUTIVE_XRUNS: u32 = 5;
pub const STEADY_STEPS_TO_CLEAR_XRUN: u32 = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseWriteError {
    /// Kernel returned `-EBUSY` (`spk_route_moved` or active route conflict).
    RouteMoved,
    /// Kernel returned `-ETIMEDOUT` (active lease lapsed before renewal).
    TimedOut,
    /// Interrupted by stop request (`SIGTERM`/`SIGINT`).
    Interrupted,
    /// Unrecoverable or unexpected control write error.
    Io(String),
}

impl fmt::Display for LeaseWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LeaseWriteError::RouteMoved => f.write_str("speaker route moved (-EBUSY)"),
            LeaseWriteError::TimedOut => {
                f.write_str("speaker protection lease timed out (-ETIMEDOUT)")
            }
            LeaseWriteError::Interrupted => f.write_str("lease write interrupted by stop"),
            LeaseWriteError::Io(m) => f.write_str(m),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PcmReadError {
    /// Loopback playback client went inactive (`PCM Slave Active == 0`).
    Inactive,
    /// Loopback capture xrun (`-EPIPE`); recover with prepare + start.
    Overrun,
    /// System suspended (`-ESTRPIPE`); drop & recover with prepare + start (never RESUME).
    Suspended,
    /// Bounded wait genuinely timed out without a full period arriving.
    Timeout,
    /// Interrupted by stop request.
    Interrupted,
    /// Short/invalid read, control hangup/error, or unrecoverable I/O error.
    Io(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PcmWriteError {
    /// Hardware playback underrun (`-EPIPE`).
    Underrun,
    /// Hardware playback suspended (`-ESTRPIPE`).
    Suspended,
    /// Fewer than `period_frames` frames were accepted (stream already dropped).
    ShortWrite { written: usize, expected: usize },
    /// Bounded wait timed out before any frames were accepted (stream already dropped).
    TimedOut,
    /// Interrupted by stop request.
    Interrupted,
    /// Unrecoverable I/O error (ends the service non-zero).
    Io(String),
}

impl fmt::Display for PcmWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PcmWriteError::Underrun => f.write_str("hardware PCM underrun (-EPIPE)"),
            PcmWriteError::Suspended => f.write_str("hardware PCM suspended (-ESTRPIPE)"),
            PcmWriteError::ShortWrite { written, expected } => {
                write!(f, "hardware PCM short write ({written}/{expected} frames)")
            }
            PcmWriteError::TimedOut => f.write_str("hardware PCM write timed out"),
            PcmWriteError::Interrupted => f.write_str("hardware PCM write interrupted"),
            PcmWriteError::Io(m) => f.write_str(m),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitOutcome {
    /// Loopback control event, activity wakeup, or elapsed timer.
    Wakeup,
    /// Stop requested (`SIGTERM`/`SIGINT`).
    StopRequested,
}

/// Non-blocking IV-sense capture read outcome (`T2921`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SenseReadStatus {
    /// One full `period_frames * sense_channels` `S16_LE` sense period was written into `buf`.
    Ready,
    /// Fewer than one full sense period is currently available (`EAGAIN`).
    WouldBlock,
}

/// Errors returned by non-blocking IV-sense capture reads (`T2921`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SenseReadError {
    /// Sense capture overrun (`-EPIPE`).
    Overrun,
    /// Sense capture suspended (`-ESTRPIPE`).
    Suspended,
    /// Interrupted by stop request.
    Interrupted,
    /// Unrecoverable sense capture I/O error.
    Io(String),
}

/// Live hardware playback PCM state and queued delay (`F5`, `P2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HwPlaybackStatus {
    pub is_running: bool,
    pub delay_frames: i64,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EngineStats {
    pub grants: u64,
    pub renewals: u64,
    pub blocks_processed: u64,
    pub underrun_count: u64,
    pub route_retries: u64,
    pub lease_lapses: u64,
    pub silence_releases: u64,
    pub sleep_releases: u64,
    pub sense_periods_processed: u64,
    pub sense_transient_faults: u64,
    pub sense_latched_to_stage2a: bool,
    pub electrical_fault_latched: bool,
}

/// Hardware & loopback backend seam for the signal-path speaker protection engine.
pub trait SignalPathBackend {
    fn stop_requested(&self) -> bool;
    fn now_boottime_ns(&self) -> Result<u64, String>;

    /// Returns `true` when loopback playback client is active (`"PCM Slave Active" != 0`).
    fn is_loopback_active(&mut self) -> Result<bool, String>;

    /// Sleep in `poll(2)` on loopback `controlC<L>` until active/event or stop requested.
    fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String>;

    /// Stop-responsive wait for `ms` milliseconds (`R8` route refusal throttle).
    fn sleep_stoppable_ms(&mut self, ms: u32) -> Result<WaitOutcome, String>;

    /// Prepare AND start loopback capture PCM (`PREPARE` + `START`, `P1`).
    fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String>;

    /// Drop loopback capture PCM (discards buffered audio; keeps `cable->valid` locked).
    fn drop_loopback_capture(&mut self) -> Result<(), String>;

    /// Read one period (`period_frames * channels` `i32` samples) from loopback capture.
    fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError>;

    /// Read `"Speaker Protection Sleeps"` (`u32`) to detect system suspend/resume (`F9`).
    fn read_sleep_count(&mut self) -> Result<u32, String>;

    /// Ensure `route_control == route_value` (`"Secondary"`) and verify by readback.
    fn verify_and_ensure_route(&mut self) -> Result<(), String>;

    /// Write `lease_ms` (`> 0`) to `lease_control` (`"Speaker Protection"`).
    fn grant_or_renew_lease(&mut self, lease_ms: u32) -> Result<(), LeaseWriteError>;

    /// Write `0` to `lease_control` (`"Speaker Protection"`), revoking immediately.
    fn revoke_lease(&mut self) -> Result<(), String>;

    /// Prepare hardware playback PCM (`SNDRV_PCM_IOCTL_PREPARE`).
    fn prepare_hw_playback(&mut self) -> Result<(), String>;

    /// Immediately halt hardware playback PCM (`SNDRV_PCM_IOCTL_DROP`).
    fn drop_hw_playback(&mut self) -> Result<(), String>;

    /// Write one verified [`ProcessedBlock`] period to hardware playback
    /// before `block_deadline_ns` (`CLOCK_BOOTTIME`).
    fn write_hw_period(
        &mut self,
        block: &ProcessedBlock<'_>,
        block_deadline_ns: u64,
    ) -> Result<(), PcmWriteError>;

    /// Write one period of digital zeros (grant prefill) to hardware playback
    /// before `block_deadline_ns` (`CLOCK_BOOTTIME`).
    fn write_hw_zero_period(&mut self, block_deadline_ns: u64) -> Result<(), PcmWriteError>;

    /// Query live hardware playback state (`RUNNING`) and queued delay in frames (`F5`, `P2`).
    fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String>;

    /// Adjust loopback `PCM Rate Shift 100000` by `ppm` (strictly `±200 ppm` -> `99980..=100020`).
    fn set_rate_shift_ppm(&mut self, ppm: i32) -> Result<(), String>;

    // --- Optional Stage 2b IV-sense capture & persistent electrical-fault latch hooks ---

    /// Returns `true` if a verified `S16_LE` IV-sense capture PCM (`pcmC<H>D2c`) is attached.
    fn has_sense_pcm(&self) -> bool {
        false
    }

    /// Prepare and start IV-sense capture PCM ONLY while a lease is granted and audio is active.
    fn prepare_and_start_sense_capture(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// Immediately halt IV-sense capture PCM (privacy invariant: called on every silence/release/stop).
    fn drop_sense_capture(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// Non-blocking single-loop read of one `period_frames * sense_channels` `S16_LE` sense period.
    fn read_sense_period_nonblocking(
        &mut self,
        _buf: &mut [i16],
    ) -> Result<SenseReadStatus, SenseReadError> {
        Ok(SenseReadStatus::WouldBlock)
    }

    /// Check whether the persistent boot-scoped electrical fault latch file is present.
    fn check_electrical_fault_latch(&self) -> Result<bool, String> {
        Ok(false)
    }

    /// Persist and `fsync` the boot-scoped electrical fault latch file (contains zero raw sense data).
    fn write_electrical_fault_latch(&mut self, _reason_code: &str) -> Result<(), String> {
        Ok(())
    }
}

/// Compute bounded `±200 ppm` desired loopback speed change from hardware playback delay
/// measured right BEFORE a write (aiming at `target_delay_frames` = midpoint of hw buffer).
#[must_use]
pub fn compute_rate_shift_ppm(hw_delay_frames: i64, target_delay_frames: i64) -> i32 {
    let err = target_delay_frames.saturating_sub(hw_delay_frames);
    if err.unsigned_abs() <= DRIFT_DEADBAND_FRAMES {
        return 0;
    }
    (err / 2).clamp(i64::from(-MAX_RATE_SHIFT_PPM), i64::from(MAX_RATE_SHIFT_PPM)) as i32
}

/// Convert desired loopback speed change in `ppm` (`±200`) to Linux `sound/drivers/aloop.c`
/// `"PCM Rate Shift 100000"` units (`NO_PITCH = 100_000`, 1 unit = 10 ppm, `99_980..=100_020`).
/// Values below `100_000` run faster (`+ppm`); values above `100_000` run slower (`-ppm`).
#[must_use]
pub fn ppm_to_rate_shift_raw(ppm: i32) -> i64 {
    let units = ppm.clamp(-MAX_RATE_SHIFT_PPM, MAX_RATE_SHIFT_PPM) / RATE_SHIFT_UNIT_PPM;
    RATE_SHIFT_BASE - i64::from(units)
}

/// R1: Fail-closed freshness check anchored to a capture timestamp.
/// Rejects both stale blocks (`age > max_age_ns`) and backward clock anomalies (`now < t_capture`).
#[inline]
fn block_is_fresh(t_capture_ns: u64, now_ns: u64, max_age_ns: u64) -> bool {
    matches!(now_ns.checked_sub(t_capture_ns), Some(age) if age <= max_age_ns)
}

/// R1 + Stage 2a lookahead freshness: checks BOTH the oldest audio frame carried in the
/// processed output block (from the lookahead delay line) AND the newest capture timestamp,
/// failing closed on either age `> max_age_ns` or backward clock anomalies.
#[inline]
fn frames_are_fresh(
    oldest_t_capture_ns: u64,
    newest_t_capture_ns: u64,
    now_ns: u64,
    max_age_ns: u64,
) -> bool {
    block_is_fresh(oldest_t_capture_ns, now_ns, max_age_ns)
        && block_is_fresh(newest_t_capture_ns, now_ns, max_age_ns)
}

struct EngineState {
    granted: bool,
    last_grant_ns: u64,
    last_trim_ns: u64,
    last_boottime_ns: Option<u64>,
    last_rate_shift_raw: i64,
    grant_sleeps: Option<u32>,
    last_sleep_count: Option<u32>,
    loopback_running: bool,
    sense_running: bool,
    sense_start_ns: Option<u64>,
    last_sense_rx_ns: Option<u64>,
    sense_stall_periods: u32,
    sense_periods_this_grant: u64,
    playback_periods_this_grant: u64,
    route_refused: bool,
    fatal_safety_violation: bool,
    consecutive_xruns: u32,
    steady_steps: u32,
    stats: EngineStats,
}

impl EngineState {
    fn new(initial_sleeps: u32) -> Self {
        Self {
            granted: false,
            last_grant_ns: 0,
            last_trim_ns: 0,
            last_boottime_ns: None,
            last_rate_shift_raw: RATE_SHIFT_BASE,
            grant_sleeps: None,
            last_sleep_count: Some(initial_sleeps),
            // T5: open() only runs PREPARE (locking cable format); loop starts capture when active.
            loopback_running: false,
            sense_running: false,
            sense_start_ns: None,
            last_sense_rx_ns: None,
            sense_stall_periods: 0,
            sense_periods_this_grant: 0,
            playback_periods_this_grant: 0,
            route_refused: false,
            fatal_safety_violation: false,
            consecutive_xruns: 0,
            steady_steps: 0,
            stats: EngineStats::default(),
        }
    }

    /// Read `CLOCK_BOOTTIME` enforcing strict monotonic non-decreasing progress across the engine.
    /// Returns `Ok(Some(now))` when `now >= prev`, `Ok(None)` on any backward clock jump
    /// (retaining the high-water mark so callers fail closed), or `Err` on clock I/O error.
    fn read_monotonic_boottime<B: SignalPathBackend>(
        &mut self,
        backend: &mut B,
    ) -> Result<Option<u64>, String> {
        let now = backend.now_boottime_ns()?;
        if let Some(prev) = self.last_boottime_ns {
            if now < prev {
                return Ok(None);
            }
        }
        self.last_boottime_ns = Some(now);
        Ok(Some(now))
    }

    /// Unified fail-safe release (`F1`, `F2`, `F6`, `R2`, `R8`): revokes lease (`write 0`) and
    /// drops `hw_pcm` FIRST; drops loopback capture on every non-silence release (`R2`); updates
    /// `last_rate_shift_raw` cache ONLY when `set_rate_shift_ppm(0)` succeeds (`R8`).
    /// Propagates any revoke or PCM drop error (preserving revoke error first) so the service
    /// exits non-zero rather than starting a new grant over un-dropped frames.
    fn release_lease_and_drop<B: SignalPathBackend>(
        &mut self,
        backend: &mut B,
        limiter: &mut SpeakerLimiter,
        drop_capture: bool,
    ) -> Result<(), String> {
        let mut first_err: Option<String> = None;
        if self.granted {
            match backend.revoke_lease() {
                Ok(()) => self.granted = false,
                Err(e) => first_err = Some(e),
            }
            if let Err(e) = backend.drop_hw_playback() {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
            self.last_grant_ns = 0;
            self.last_trim_ns = 0;
            self.grant_sleeps = None;
            self.steady_steps = 0;
            if self.last_rate_shift_raw != RATE_SHIFT_BASE
                && backend.set_rate_shift_ppm(0).is_ok()
            {
                self.last_rate_shift_raw = RATE_SHIFT_BASE;
            }
        }
        // Privacy invariant: ALWAYS drop IV-sense capture immediately on every silence,
        // lease release, stall, stop, or error teardown so sense never captures idle room audio.
        if self.sense_running {
            if let Err(e) = backend.drop_sense_capture() {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
            self.clear_sense_running_state(limiter);
        }
        if drop_capture && self.loopback_running {
            if let Err(e) = backend.drop_loopback_capture() {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
            self.loopback_running = false;
        }
        limiter.reset();
        match first_err {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    fn clear_sense_running_state(&mut self, limiter: &mut SpeakerLimiter) {
        self.sense_running = false;
        self.sense_start_ns = None;
        self.last_sense_rx_ns = None;
        self.sense_stall_periods = 0;
        self.sense_periods_this_grant = 0;
        self.playback_periods_this_grant = 0;
        limiter.note_sense_capture_stopped();
    }

    /// R3: Count a stall/xrun/timeout; exits `Err` once `MAX_CONSECUTIVE_XRUNS` is reached.
    fn record_stall(&mut self, context: &str) -> Result<(), String> {
        self.steady_steps = 0;
        self.consecutive_xruns = self.consecutive_xruns.saturating_add(1);
        if self.consecutive_xruns >= MAX_CONSECUTIVE_XRUNS {
            return Err(format!(
                "exceeded {MAX_CONSECUTIVE_XRUNS} consecutive audio stalls ({context})"
            ));
        }
        Ok(())
    }

    /// R3: Clear stall counter after sustained healthy writes or silent reads.
    fn record_healthy_step(&mut self) {
        self.steady_steps = self.steady_steps.saturating_add(1);
        if self.steady_steps >= STEADY_STEPS_TO_CLEAR_XRUN {
            self.consecutive_xruns = 0;
        }
    }

    /// R3: Clear stall counter immediately when source goes inactive.
    fn clear_stalls(&mut self) {
        self.consecutive_xruns = 0;
        self.steady_steps = 0;
    }

    /// R3: Check whether a `-ESTRPIPE` reflects a system sleep (does NOT count as a stall).
    fn check_system_sleep<B: SignalPathBackend>(&mut self, backend: &mut B) -> Result<bool, String> {
        let sleeps = backend.read_sleep_count()?;
        if self.last_sleep_count != Some(sleeps) {
            self.last_sleep_count = Some(sleeps);
            self.stats.sleep_releases = self.stats.sleep_releases.saturating_add(1);
            return Ok(true);
        }
        Ok(false)
    }
}

fn block_is_silent(samples: &[i32]) -> bool {
    samples
        .iter()
        .all(|&s| s.unsigned_abs() <= SILENCE_THRESHOLD_LSB)
}

/// Run the single-loop signal-path speaker protection engine until stop or unrecoverable error,
/// returning a structured [`ServiceError`] carrying exit code `78` on terminal Class B electrical faults.
pub fn run_signal_path_service_status<B: SignalPathBackend>(
    profile: &SignalPathProfile,
    backend: &mut B,
) -> Result<EngineStats, ServiceError> {
    profile.validate().map_err(ServiceError::general)?;
    let limiter_cfg = profile
        .to_limiter_config()
        .map_err(|e| ServiceError::general(e.to_string()))?;
    let limiter =
        SpeakerLimiter::new(limiter_cfg).map_err(|e| ServiceError::general(e.to_string()))?;
    run_signal_path_service_with_limiter(profile, backend, limiter)
}

/// Run the single-loop signal-path speaker protection engine until stop or unrecoverable error.
///
/// Guarantees via the outer wrapper (`F6`) that NO error path can return with a held lease or
/// running hardware PCM, and returns `Ok` when `SIGTERM` interrupted an ioctl cleanly (`R10`).
pub fn run_signal_path_service<B: SignalPathBackend>(
    profile: &SignalPathProfile,
    backend: &mut B,
) -> Result<EngineStats, String> {
    run_signal_path_service_status(profile, backend).map_err(|e| e.message)
}

fn run_signal_path_service_with_limiter<B: SignalPathBackend>(
    profile: &SignalPathProfile,
    backend: &mut B,
    mut limiter: SpeakerLimiter,
) -> Result<EngineStats, ServiceError> {
    // Tighten Stage 2b PlaybackRmsRing capacity to `hw_buffer_periods + 2` (10 periods = 53.3 ms on j313).
    let hw_buffer_periods = (profile.limiter.hw_buffer_frames / profile.limiter.period_frames).max(2);
    limiter.set_playback_delay_periods(hw_buffer_periods.saturating_add(2));

    // Safe floor at startup before entering idle/active loop.
    backend.revoke_lease().map_err(ServiceError::general)?;
    let _ = backend.drop_hw_playback();
    if backend.has_sense_pcm() {
        let _ = backend.drop_sense_capture();
    }
    let _ = backend.set_rate_shift_ppm(0);

    // Check persistent boot-scoped electrical fault latch BEFORE ever granting a lease.
    if backend
        .check_electrical_fault_latch()
        .map_err(ServiceError::general)?
    {
        log!(
            "rouge-audio-dsp: electrical fault latch present; keeping speakers muted until next boot"
        );
        let mut latched_stats = EngineStats {
            electrical_fault_latched: true,
            ..EngineStats::default()
        };
        // Park cleanly waiting for stop signal without retrying or re-energizing speakers.
        while !backend.stop_requested() {
            match backend
                .sleep_stoppable_ms(60_000)
                .map_err(ServiceError::general)?
            {
                WaitOutcome::StopRequested => break,
                WaitOutcome::Wakeup => {
                    // Keep floor enforced defensively if woken by backstop.
                    let _ = backend.revoke_lease();
                }
            }
        }
        latched_stats.electrical_fault_latched = true;
        return Ok(latched_stats);
    }

    let initial_sleeps = match backend.read_sleep_count() {
        Ok(s) => s,
        Err(_) if backend.stop_requested() => return Ok(EngineStats::default()),
        Err(e) => return Err(ServiceError::general(e)),
    };
    let mut st = EngineState::new(initial_sleeps);

    let loop_res = run_signal_path_loop(profile, backend, &mut limiter, &mut st);
    let teardown_res = st.release_lease_and_drop(backend, &mut limiter, true);

    match (loop_res, teardown_res) {
        (Ok(()), Ok(())) => Ok(st.stats),
        // R10: Clean SIGTERM/SIGINT mid-ioctl ends with success once teardown succeeded,
        // EXCEPT fatal limiter safety violations / electrical faults MUST NEVER be masked as exit 0.
        (Err(_), Ok(())) if backend.stop_requested() && !st.fatal_safety_violation => Ok(st.stats),
        (Ok(()), Err(t)) => Err(ServiceError::general(format!("teardown revoke failed: {t}"))),
        (Err(e), Ok(())) => Err(e),
        (Err(e), Err(t)) => Err(ServiceError {
            exit_code: e.exit_code,
            message: format!("{}; teardown revoke failed: {t}", e.message),
        }),
    }
}

fn run_signal_path_loop<B: SignalPathBackend>(
    profile: &SignalPathProfile,
    backend: &mut B,
    limiter: &mut SpeakerLimiter,
    st: &mut EngineState,
) -> Result<(), ServiceError> {
    let block_samples = profile.limiter.period_frames.saturating_mul(profile.limiter.channels);
    let target_delay_frames =
        (profile.limiter.hw_buffer_frames / 2).max(profile.limiter.period_frames) as i64;
    let prefill_periods =
        (profile.limiter.hw_buffer_frames / (2 * profile.limiter.period_frames)).max(1);
    let hw_buffer_periods =
        (profile.limiter.hw_buffer_frames / profile.limiter.period_frames).max(2) as u64;
    let lease_ms = profile.kernel_guard.lease_ms;
    let refresh_interval_ns = u64::from(profile.kernel_guard.refresh_interval_ms)
        .saturating_mul(1_000_000);
    let period_dur_ns = (profile.limiter.period_frames as u64)
        .saturating_mul(1_000_000_000)
        / u64::from(profile.limiter.sample_rate_hz);
    let hw_buf_ns = (profile.limiter.hw_buffer_frames as u64)
        .saturating_mul(1_000_000_000)
        / u64::from(profile.limiter.sample_rate_hz);
    let max_block_age_ns = hw_buf_ns.min(MAX_BLOCK_AGE_CAP_NS);

    let mut in_buf = vec![0i32; block_samples];
    let mut out_buf = vec![0i32; block_samples];
    let sense_block_samples = limiter
        .sense_channels()
        .map_or(0, |sc| profile.limiter.period_frames.saturating_mul(sc));
    let mut sense_buf = ZeroizeI16Buf::new(sense_block_samples);
    let max_sense_stall_periods = limiter.max_sense_stall_periods().unwrap_or(4);
    let max_sense_stall_ns = u64::from(max_sense_stall_periods).saturating_mul(period_dur_ns);
    let sense_startup_grace_ns = hw_buf_ns.saturating_add(period_dur_ns.saturating_mul(2));
    let max_desync_periods = hw_buffer_periods;

    loop {
        sense_buf.zeroize_volatile();

        if backend.stop_requested() {
            st.release_lease_and_drop(backend, limiter, true)?;
            return Ok(());
        }

        if !backend.is_loopback_active()? {
            st.release_lease_and_drop(backend, limiter, true)?;
            st.clear_stalls();
            st.route_refused = false;
            match backend.wait_for_active_or_stop()? {
                WaitOutcome::StopRequested => return Ok(()),
                WaitOutcome::Wakeup => continue,
            }
        }

        if !st.loopback_running {
            backend.prepare_and_start_loopback_capture()?;
            limiter.reset();
            st.loopback_running = true;
        }

        match backend.read_loopback_period(&mut in_buf) {
            Ok(()) => {}
            Err(PcmReadError::Inactive) => {
                st.release_lease_and_drop(backend, limiter, true)?;
                st.clear_stalls();
                st.route_refused = false;
                continue;
            }
            Err(PcmReadError::Overrun) => {
                st.release_lease_and_drop(backend, limiter, true)?;
                log!("rouge-audio-dsp: loopback overrun; released lease and restarting capture");
                st.record_stall("loopback overrun")?;
                continue;
            }
            Err(PcmReadError::Suspended) => {
                st.release_lease_and_drop(backend, limiter, true)?;
                if st.check_system_sleep(backend)? {
                    log!("rouge-audio-dsp: loopback suspended on system sleep; released lease");
                } else {
                    log!("rouge-audio-dsp: loopback suspended; released lease");
                    st.record_stall("loopback suspended")?;
                }
                continue;
            }
            Err(PcmReadError::Timeout) => {
                let was_granted = st.granted;
                st.release_lease_and_drop(backend, limiter, true)?;
                if was_granted {
                    log!("rouge-audio-dsp: loopback read timeout while granted; released lease");
                }
                if backend.is_loopback_active()? {
                    st.record_stall("loopback read timeout")?;
                } else {
                    st.clear_stalls();
                }
                continue;
            }
            Err(PcmReadError::Interrupted) => {
                st.release_lease_and_drop(backend, limiter, true)?;
                if backend.stop_requested() {
                    return Ok(());
                }
                continue;
            }
            Err(PcmReadError::Io(msg)) => {
                return Err(ServiceError::general(format!(
                    "loopback capture read failed: {msg}"
                )));
            }
        }

        // R1: Single capture timestamp for this block; EVERY freshness check uses this value
        // (and, when Stage 2a lookahead is active, the oldest buffered frame's capture timestamp).
        let Some(t_capture_ns) = st.read_monotonic_boottime(backend)? else {
            st.release_lease_and_drop(backend, limiter, true)?;
            log!("rouge-audio-dsp: backward CLOCK_BOOTTIME jump at capture; released lease");
            st.record_stall("backward CLOCK_BOOTTIME jump")?;
            continue;
        };

        if backend.stop_requested() {
            st.release_lease_and_drop(backend, limiter, true)?;
            return Ok(());
        }

        if !backend.is_loopback_active()? {
            st.release_lease_and_drop(backend, limiter, true)?;
            st.clear_stalls();
            st.route_refused = false;
            continue;
        }

        // Do not grant a lease for digital silence while ungranted (`R3`: counts as healthy read).
        // Still advance persistent Stage 2a/2b thermal clocks strictly by real elapsed boottime.
        if !st.granted && block_is_silent(&in_buf) {
            limiter.advance_thermal_clock(t_capture_ns);
            st.record_healthy_step();
            continue;
        }

        // Sense-before-playback ordering: drain ready IV-sense periods BEFORE running
        // `process_block_at` / `write_hw_period` so electrical faults, coil temperature rise,
        // or fresh sense arrivals take effect before the next audio block is emitted!
        let mut pre_drained: u32 = 0;
        if st.granted && st.sense_running && !sense_buf.is_empty() {
            match drain_ready_sense_periods(
                max_desync_periods,
                &mut out_buf,
                &mut sense_buf,
                backend,
                limiter,
                st,
            )? {
                SenseDrainOutcome::Continue { drained } => pre_drained = drained,
                SenseDrainOutcome::Stop => return Ok(()),
                SenseDrainOutcome::RestartLoop => continue,
            }
        }

        let starting_new_grant = !st.granted;
        if starting_new_grant {
            limiter.reset();
        }

        let block: ProcessedBlock<'_> =
            match limiter.process_block_at(&in_buf, &mut out_buf, t_capture_ns) {
                Ok(b) => b,
                Err(e) => {
                    // Immediately revoke lease and drop hardware playback BEFORE any heap
                    // allocation / error formatting (zero-alloc fail-closed safety path).
                    st.fatal_safety_violation = true;
                    let drop_res = st.release_lease_and_drop(backend, limiter, true);
                    log!("rouge-audio-dsp: fatal limiter safety violation: {e}");
                    return match drop_res {
                        Ok(()) => Err(ServiceError::general(format!(
                            "limiter processing failed: {e}"
                        ))),
                        Err(t) => Err(ServiceError::general(format!(
                            "limiter processing failed: {e}; immediate revoke failed: {t}"
                        ))),
                    };
                }
            };
        st.stats.blocks_processed = st.stats.blocks_processed.saturating_add(1);

        if block.should_release_for_silence() {
            st.stats.silence_releases = st.stats.silence_releases.saturating_add(1);
            // Normal idle silence release: keep capture running (`R2`) and count healthy (`R3`).
            st.release_lease_and_drop(backend, limiter, false)?;
            st.record_healthy_step();
            continue;
        }

        // Privacy invariant (Codex P1 H9): immediately drop IV-sense capture as soon as
        // `block.is_silent()` becomes true instead of keeping sense open for the 500 ms tail!
        if block.is_silent() && st.sense_running {
            sense_buf.zeroize_volatile();
            backend.drop_sense_capture()?;
            st.clear_sense_running_state(limiter);
        }

        let oldest_t_capture_ns = block.oldest_frame_t_capture_ns().unwrap_or(t_capture_ns);
        let block_deadline_ns = t_capture_ns
            .saturating_add(max_block_age_ns)
            .min(oldest_t_capture_ns.saturating_add(max_block_age_ns));

        // R1: Freshness check before grant or drift trim (anchored to oldest buffered frame).
        let Some(now) = st.read_monotonic_boottime(backend)? else {
            st.release_lease_and_drop(backend, limiter, true)?;
            log!("rouge-audio-dsp: backward CLOCK_BOOTTIME jump before grant/write; released lease");
            st.record_stall("backward CLOCK_BOOTTIME jump")?;
            continue;
        };
        if !frames_are_fresh(oldest_t_capture_ns, t_capture_ns, now, max_block_age_ns) {
            st.release_lease_and_drop(backend, limiter, true)?;
            log!(
                "rouge-audio-dsp: stale block before grant/write; released lease and restarting capture"
            );
            st.record_stall("stale block before grant/write")?;
            continue;
        }

        if starting_new_grant {
            match acquire_new_grant(
                backend,
                lease_ms,
                oldest_t_capture_ns,
                t_capture_ns,
                max_block_age_ns,
                st,
            )? {
                GrantOutcome::Granted => {}
                GrantOutcome::BackwardClock => {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: backward CLOCK_BOOTTIME jump before lease grant; released lease"
                    );
                    st.record_stall("backward CLOCK_BOOTTIME jump")?;
                    continue;
                }
                GrantOutcome::Stale => {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: stale block before lease grant; released lease and restarting capture"
                    );
                    st.record_stall("stale block before lease grant")?;
                    continue;
                }
                GrantOutcome::TimedOut => {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: initial speaker protection lease timed out (-ETIMEDOUT); dropped hw PCM (lapses={})",
                        st.stats.lease_lapses
                    );
                    st.record_stall("speaker protection lease timed out (-ETIMEDOUT)")?;
                    continue;
                }
                GrantOutcome::Retry => {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    continue;
                }
                GrantOutcome::RouteRefused => {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    if !st.route_refused {
                        st.route_refused = true;
                        log!(
                            "rouge-audio-dsp: speaker route refused (-EBUSY); waiting 1 s before retry"
                        );
                    }
                    if backend.sleep_stoppable_ms(ROUTE_REFUSAL_BACKOFF_MS)?
                        == WaitOutcome::StopRequested
                    {
                        return Ok(());
                    }
                    continue;
                }
            }
            let mut prefill_aborted = false;
            for _ in 0..prefill_periods {
                if backend.stop_requested() {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    return Ok(());
                }
                // R1: Freshness check before EVERY prefill write.
                let Some(now_pre) = st.read_monotonic_boottime(backend)? else {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: backward CLOCK_BOOTTIME jump during prefill; released lease"
                    );
                    st.record_stall("backward CLOCK_BOOTTIME jump")?;
                    prefill_aborted = true;
                    break;
                };
                if !frames_are_fresh(oldest_t_capture_ns, t_capture_ns, now_pre, max_block_age_ns) {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: stale block during prefill; released lease and restarting capture"
                    );
                    st.record_stall("stale block during prefill")?;
                    prefill_aborted = true;
                    break;
                }
                if let Err(err) = backend.write_hw_zero_period(block_deadline_ns) {
                    match handle_hw_write_error(err, backend, limiter, st)? {
                        WriteRecovery::Stop => return Ok(()),
                        WriteRecovery::Continue => {
                            prefill_aborted = true;
                            break;
                        }
                    }
                }
            }
            if prefill_aborted {
                continue;
            }
            // Stage 2b privacy & closed-loop start: start IV-sense capture ONLY when granted
            // AND `!block.is_silent()` (never during idle silence or when latched to Stage 2a).
            if !block.is_silent()
                && limiter.has_thermal_sense()
                && !limiter.is_stage2b_latched_to_2a()
                && backend.has_sense_pcm()
                && !start_sense_capture(
                    prefill_periods,
                    &mut sense_buf,
                    backend,
                    limiter,
                    st,
                )?
            {
                continue;
            }
        } else {
            let Some(since_trim) = now.checked_sub(st.last_trim_ns) else {
                st.release_lease_and_drop(backend, limiter, true)?;
                log!(
                    "rouge-audio-dsp: backward CLOCK_BOOTTIME anomaly against last_trim_ns; released lease"
                );
                st.record_stall("backward CLOCK_BOOTTIME jump")?;
                continue;
            };
            if since_trim >= DRIFT_TRIM_INTERVAL_NS {
                st.last_trim_ns = now;
                let status = backend.hw_playback_status()?;
                let ppm = compute_rate_shift_ppm(status.delay_frames, target_delay_frames);
                let raw = ppm_to_rate_shift_raw(ppm);
                if raw != st.last_rate_shift_raw {
                    backend.set_rate_shift_ppm(ppm)?;
                    st.last_rate_shift_raw = raw;
                }
            }
            // If non-silent audio resumed on an active grant after sense was dropped on silence,
            // cleanly restart sense capture with a fresh PlaybackRmsRing and startup grace window.
            if !block.is_silent()
                && !st.sense_running
                && limiter.has_thermal_sense()
                && !limiter.is_stage2b_latched_to_2a()
                && backend.has_sense_pcm()
                && !start_sense_capture(0, &mut sense_buf, backend, limiter, st)?
            {
                continue;
            }
        }

        if backend.stop_requested() {
            st.release_lease_and_drop(backend, limiter, true)?;
            return Ok(());
        }
        // R1: Freshness check right before writing the processed block to the speaker.
        let Some(now_wr) = st.read_monotonic_boottime(backend)? else {
            st.release_lease_and_drop(backend, limiter, true)?;
            log!("rouge-audio-dsp: backward CLOCK_BOOTTIME jump before speaker write; released lease");
            st.record_stall("backward CLOCK_BOOTTIME jump")?;
            continue;
        };
        if !frames_are_fresh(oldest_t_capture_ns, t_capture_ns, now_wr, max_block_age_ns) {
            st.release_lease_and_drop(backend, limiter, true)?;
            log!(
                "rouge-audio-dsp: stale block before speaker write; released lease and restarting capture"
            );
            st.record_stall("stale block before speaker write")?;
            continue;
        }

        if let Err(err) = backend.write_hw_period(&block, block_deadline_ns) {
            match handle_hw_write_error(err, backend, limiter, st)? {
                WriteRecovery::Stop => return Ok(()),
                WriteRecovery::Continue => continue,
            }
        }

        // Stage 2b single-loop non-blocking IV-sense ingestion, wall-clock stall detection,
        // and burst-safe desync verification.
        if limiter.has_thermal_sense() {
            limiter.record_playback_block(block.samples());
        }
        if st.granted && st.sense_running && !sense_buf.is_empty() {
            st.playback_periods_this_grant = st.playback_periods_this_grant.saturating_add(1);
            let post_drained = match drain_ready_sense_periods(
                max_desync_periods,
                &mut out_buf,
                &mut sense_buf,
                backend,
                limiter,
                st,
            )? {
                SenseDrainOutcome::Continue { drained } => drained,
                SenseDrainOutcome::Stop => return Ok(()),
                SenseDrainOutcome::RestartLoop => continue,
            };

            let total_drained = pre_drained.saturating_add(post_drained);
            if total_drained > 0 {
                st.sense_stall_periods = 0;
            } else {
                st.sense_stall_periods = st.sense_stall_periods.saturating_add(1);
                let Some(now_stall) = st.read_monotonic_boottime(backend)? else {
                    sense_buf.zeroize_volatile();
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: backward CLOCK_BOOTTIME jump during sense stall check; released lease"
                    );
                    st.record_stall("backward CLOCK_BOOTTIME jump")?;
                    continue;
                };
                let stalled = if let Some(last_rx) = st.last_sense_rx_ns {
                    match now_stall.checked_sub(last_rx) {
                        Some(elapsed) => elapsed > max_sense_stall_ns,
                        None => {
                            sense_buf.zeroize_volatile();
                            st.release_lease_and_drop(backend, limiter, true)?;
                            log!(
                                "rouge-audio-dsp: backward CLOCK_BOOTTIME anomaly against last_sense_rx_ns; released lease"
                            );
                            st.record_stall("backward CLOCK_BOOTTIME jump")?;
                            continue;
                        }
                    }
                } else if let Some(started) = st.sense_start_ns {
                    match now_stall.checked_sub(started) {
                        Some(elapsed) => elapsed > sense_startup_grace_ns,
                        None => {
                            sense_buf.zeroize_volatile();
                            st.release_lease_and_drop(backend, limiter, true)?;
                            log!(
                                "rouge-audio-dsp: backward CLOCK_BOOTTIME anomaly against sense_start_ns; released lease"
                            );
                            st.record_stall("backward CLOCK_BOOTTIME jump")?;
                            continue;
                        }
                    }
                } else {
                    false
                };
                if stalled {
                    handle_transient_sense_fault(
                        SenseTransientFault::Stall {
                            missing_periods: st.sense_stall_periods,
                        },
                        now_stall,
                        &mut sense_buf,
                        backend,
                        limiter,
                        st,
                    )?;
                    continue;
                }
            }

            let sense_ahead = st.sense_periods_this_grant
                > st.playback_periods_this_grant
                    .saturating_add(max_desync_periods);
            let pb_ahead = st.playback_periods_this_grant > max_desync_periods
                && st.playback_periods_this_grant
                    > st.sense_periods_this_grant.saturating_add(max_desync_periods);
            if sense_ahead || pb_ahead {
                let Some(now_desync) = st.read_monotonic_boottime(backend)? else {
                    sense_buf.zeroize_volatile();
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: backward CLOCK_BOOTTIME jump during sense desync check; released lease"
                    );
                    st.record_stall("backward CLOCK_BOOTTIME jump")?;
                    continue;
                };
                handle_transient_sense_fault(
                    SenseTransientFault::Desync {
                        playback_periods: st.playback_periods_this_grant,
                        sense_periods: st.sense_periods_this_grant,
                    },
                    now_desync,
                    &mut sense_buf,
                    backend,
                    limiter,
                    st,
                )?;
                continue;
            }
        }

        // Conditional lease renewal (`R1`, `F5`, `F9`): read sleep_count and hw_playback_status,
        // THEN read `now_renew` AFTER both and verify oldest & newest frames are <= max_block_age_ns.
        let Some(now_after) = st.read_monotonic_boottime(backend)? else {
            st.release_lease_and_drop(backend, limiter, true)?;
            log!("rouge-audio-dsp: backward CLOCK_BOOTTIME jump before renewal check; released lease");
            st.record_stall("backward CLOCK_BOOTTIME jump")?;
            continue;
        };
        if st.granted {
            let Some(since_grant) = now_after.checked_sub(st.last_grant_ns) else {
                st.release_lease_and_drop(backend, limiter, true)?;
                log!(
                    "rouge-audio-dsp: backward CLOCK_BOOTTIME anomaly against last_grant_ns; released lease"
                );
                st.record_stall("backward CLOCK_BOOTTIME jump")?;
                continue;
            };
            if since_grant >= refresh_interval_ns {
                let sleeps = backend.read_sleep_count()?;
                if Some(sleeps) != st.grant_sleeps {
                    let prev_sleeps = st.grant_sleeps;
                    st.last_sleep_count = Some(sleeps);
                    st.stats.sleep_releases = st.stats.sleep_releases.saturating_add(1);
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: system sleep counter changed ({prev_sleeps:?} -> {sleeps}); released lease",
                    );
                    continue;
                }

                let status = backend.hw_playback_status()?;
                if !status.is_running || status.delay_frames <= 0 {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: refusing renewal on non-running/empty hw PCM (running={} delay={})",
                        status.is_running, status.delay_frames
                    );
                    st.record_stall("hw PCM not running or empty at renewal")?;
                    continue;
                }

                if backend.stop_requested() {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    return Ok(());
                }

                let Some(now_renew) = st.read_monotonic_boottime(backend)? else {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: backward CLOCK_BOOTTIME jump at renewal; released lease"
                    );
                    st.record_stall("backward CLOCK_BOOTTIME jump")?;
                    continue;
                };
                if !frames_are_fresh(oldest_t_capture_ns, t_capture_ns, now_renew, max_block_age_ns)
                {
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!("rouge-audio-dsp: refusing renewal on stale block; released lease");
                    st.record_stall("stale block at renewal")?;
                    continue;
                }

                match backend.grant_or_renew_lease(lease_ms) {
                    Ok(()) => {
                        st.last_grant_ns = now_renew;
                        st.stats.renewals = st.stats.renewals.saturating_add(1);
                    }
                    Err(LeaseWriteError::TimedOut) => {
                        st.stats.lease_lapses = st.stats.lease_lapses.saturating_add(1);
                        st.release_lease_and_drop(backend, limiter, true)?;
                        log!(
                            "rouge-audio-dsp: speaker protection lease lapsed (-ETIMEDOUT); dropped hw PCM (lapses={})",
                            st.stats.lease_lapses
                        );
                        st.record_stall("speaker protection lease timed out (-ETIMEDOUT)")?;
                        continue;
                    }
                    Err(LeaseWriteError::RouteMoved) => {
                        st.release_lease_and_drop(backend, limiter, true)?;
                        log!(
                            "rouge-audio-dsp: route conflict (-EBUSY) during renewal; released lease"
                        );
                        st.record_stall("route conflict (-EBUSY) during renewal")?;
                        continue;
                    }
                    Err(LeaseWriteError::Interrupted) => {
                        st.release_lease_and_drop(backend, limiter, true)?;
                        if backend.stop_requested() {
                            return Ok(());
                        }
                        continue;
                    }
                    Err(LeaseWriteError::Io(msg)) => {
                        return Err(ServiceError::general(format!(
                            "lease renewal failed: {msg}"
                        )));
                    }
                }
            }
        }

        // Only count the step healthy AFTER both hardware write and any due lease renewal succeeded.
        st.record_healthy_step();
    }
}

enum SenseDrainOutcome {
    Continue { drained: u32 },
    Stop,
    RestartLoop,
}

/// Start IV-sense capture cleanly while a speaker protection lease is granted and audio is non-silent.
/// Marks `st.sense_running = true` BEFORE invoking `prepare_and_start_sense_capture` so any partial
/// start failure always drops sense capture cleanly, and logs strictly AFTER revoking the lease.
fn start_sense_capture<B: SignalPathBackend>(
    prefill_zeros: usize,
    sense_buf: &mut ZeroizeI16Buf,
    backend: &mut B,
    limiter: &mut SpeakerLimiter,
    st: &mut EngineState,
) -> Result<bool, ServiceError> {
    st.sense_running = true;
    match backend.prepare_and_start_sense_capture() {
        Ok(()) => {
            let Some(now_start) = st.read_monotonic_boottime(backend)? else {
                sense_buf.zeroize_volatile();
                st.release_lease_and_drop(backend, limiter, true)?;
                log!(
                    "rouge-audio-dsp: backward CLOCK_BOOTTIME jump after sense start; released lease"
                );
                st.record_stall("backward CLOCK_BOOTTIME jump")?;
                return Ok(false);
            };
            st.sense_start_ns = Some(now_start);
            st.last_sense_rx_ns = None;
            st.sense_stall_periods = 0;
            st.sense_periods_this_grant = 0;
            st.playback_periods_this_grant = 0;
            limiter.note_sense_capture_started();
            for _ in 0..prefill_zeros {
                limiter.record_playback_zero_block();
            }
            Ok(true)
        }
        Err(e) => {
            sense_buf.zeroize_volatile();
            // Revoke lease and drop hw + sense FIRST, then log and record fault!
            st.release_lease_and_drop(backend, limiter, true)?;
            let Some(now_f) = st.read_monotonic_boottime(backend)? else {
                log!(
                    "rouge-audio-dsp: sense capture start error ({e}) with backward CLOCK_BOOTTIME jump; released lease"
                );
                st.record_stall("backward CLOCK_BOOTTIME jump")?;
                return Ok(false);
            };
            log!("rouge-audio-dsp: sense capture start error ({e}); lease revoked");
            handle_transient_sense_fault(
                SenseTransientFault::StartFailed,
                now_f,
                sense_buf,
                backend,
                limiter,
                st,
            )?;
            Ok(false)
        }
    }
}

/// Drain all currently ready non-blocking IV-sense periods, immediately scrubbing `sense_buf`
/// via volatile writes after each period and on every error path.
fn drain_ready_sense_periods<B: SignalPathBackend>(
    max_desync_periods: u64,
    out_buf: &mut [i32],
    sense_buf: &mut ZeroizeI16Buf,
    backend: &mut B,
    limiter: &mut SpeakerLimiter,
    st: &mut EngineState,
) -> Result<SenseDrainOutcome, ServiceError> {
    let mut drained: u32 = 0;
    let max_drain = max_desync_periods.saturating_add(2);

    for _ in 0..max_drain {
        match backend.read_sense_period_nonblocking(sense_buf.as_mut_slice()) {
            Ok(SenseReadStatus::WouldBlock) => break,
            Ok(SenseReadStatus::Ready) => {
                drained = drained.saturating_add(1);
                st.sense_periods_this_grant = st.sense_periods_this_grant.saturating_add(1);
                st.stats.sense_periods_processed =
                    st.stats.sense_periods_processed.saturating_add(1);
                let Some(now_sense) = st.read_monotonic_boottime(backend)? else {
                    sense_buf.zeroize_volatile();
                    st.release_lease_and_drop(backend, limiter, true)?;
                    log!(
                        "rouge-audio-dsp: backward CLOCK_BOOTTIME jump on sense read; released lease"
                    );
                    st.record_stall("backward CLOCK_BOOTTIME jump")?;
                    return Ok(SenseDrainOutcome::RestartLoop);
                };
                st.last_sense_rx_ns = Some(now_sense);
                let sense_res = limiter.process_sense_period(sense_buf.as_slice(), now_sense);
                // Privacy invariant: volatile-zero raw sense samples immediately after processing!
                sense_buf.zeroize_volatile();
                if let Err(fault) = sense_res {
                    return Err(handle_electrical_sense_fault(
                        fault, out_buf, sense_buf, backend, limiter, st,
                    ));
                }
            }
            Err(SenseReadError::Overrun) => {
                sense_buf.zeroize_volatile();
                st.release_lease_and_drop(backend, limiter, true)?;
                let Some(now_f) = st.read_monotonic_boottime(backend)? else {
                    log!(
                        "rouge-audio-dsp: sense overrun with backward CLOCK_BOOTTIME jump; released lease"
                    );
                    st.record_stall("backward CLOCK_BOOTTIME jump")?;
                    return Ok(SenseDrainOutcome::RestartLoop);
                };
                handle_transient_sense_fault(
                    SenseTransientFault::Overrun,
                    now_f,
                    sense_buf,
                    backend,
                    limiter,
                    st,
                )?;
                return Ok(SenseDrainOutcome::RestartLoop);
            }
            Err(SenseReadError::Suspended) => {
                sense_buf.zeroize_volatile();
                st.release_lease_and_drop(backend, limiter, true)?;
                if st.check_system_sleep(backend)? {
                    // Lid-close / system suspend MUST NOT count as a Class A sense overrun!
                    log!("rouge-audio-dsp: sense capture suspended on system sleep; released lease");
                    return Ok(SenseDrainOutcome::RestartLoop);
                }
                let Some(now_f) = st.read_monotonic_boottime(backend)? else {
                    log!(
                        "rouge-audio-dsp: sense suspend with backward CLOCK_BOOTTIME jump; released lease"
                    );
                    st.record_stall("backward CLOCK_BOOTTIME jump")?;
                    return Ok(SenseDrainOutcome::RestartLoop);
                };
                handle_transient_sense_fault(
                    SenseTransientFault::Overrun,
                    now_f,
                    sense_buf,
                    backend,
                    limiter,
                    st,
                )?;
                return Ok(SenseDrainOutcome::RestartLoop);
            }
            Err(SenseReadError::Interrupted) => {
                sense_buf.zeroize_volatile();
                st.release_lease_and_drop(backend, limiter, true)?;
                if backend.stop_requested() {
                    return Ok(SenseDrainOutcome::Stop);
                }
                return Ok(SenseDrainOutcome::RestartLoop);
            }
            Err(SenseReadError::Io(msg)) => {
                sense_buf.zeroize_volatile();
                st.release_lease_and_drop(backend, limiter, true)?;
                let Some(now_f) = st.read_monotonic_boottime(backend)? else {
                    log!(
                        "rouge-audio-dsp: sense capture read error ({msg}) with backward CLOCK_BOOTTIME jump; released lease"
                    );
                    st.record_stall("backward CLOCK_BOOTTIME jump")?;
                    return Ok(SenseDrainOutcome::RestartLoop);
                };
                log!("rouge-audio-dsp: sense capture read error ({msg}); lease revoked");
                handle_transient_sense_fault(
                    SenseTransientFault::IoError,
                    now_f,
                    sense_buf,
                    backend,
                    limiter,
                    st,
                )?;
                return Ok(SenseDrainOutcome::RestartLoop);
            }
        }
    }

    Ok(SenseDrainOutcome::Continue { drained })
}

enum WriteRecovery {
    Stop,
    Continue,
}

/// Class A transient sense fault handler: immediately revokes lease, drops hw PCM + sense
/// capture, volatile-zeroes `sense_buf`, and resumes cleanly at Stage 2a floor (latching
/// permanently at Stage 2a floor after 3 transient faults within 10 minutes).
fn handle_transient_sense_fault<B: SignalPathBackend>(
    fault: SenseTransientFault,
    now_boottime_ns: u64,
    sense_buf: &mut ZeroizeI16Buf,
    backend: &mut B,
    limiter: &mut SpeakerLimiter,
    st: &mut EngineState,
) -> Result<(), ServiceError> {
    sense_buf.zeroize_volatile();
    st.stats.sense_transient_faults = st.stats.sense_transient_faults.saturating_add(1);
    st.release_lease_and_drop(backend, limiter, true)?;
    let latched = limiter.record_transient_sense_fault(now_boottime_ns);
    if latched {
        st.stats.sense_latched_to_stage2a = true;
        log!(
            "rouge-audio-dsp: Stage 2b latched to Stage 2a floor until restart after 3 transient sense faults in 10 minutes ({fault})"
        );
    } else {
        log!(
            "rouge-audio-dsp: transient sense fault ({fault}); revoked lease and falling back to Stage 2a floor"
        );
    }
    Ok(())
}

/// Class B electrical fault / independent sense verifier hard breach handler (`C1`):
/// immediately zeroes output & sense buffers, revokes lease, drops hw PCM + sense capture,
/// persists the boot-scoped electrical-fault latch, and ALWAYS returns terminal exit code
/// `78` (`RestartPreventExitStatus=78`). If persisting the latch file fails (e.g. `ENOSPC`
/// / read-only `/run`), parks silently in-process until `SIGTERM`/`SIGINT` so `Restart=on-failure`
/// can NEVER re-energize a faulted speaker coil!
fn handle_electrical_sense_fault<B: SignalPathBackend>(
    fault: SenseElectricalFault,
    out_buf: &mut [i32],
    sense_buf: &mut ZeroizeI16Buf,
    backend: &mut B,
    limiter: &mut SpeakerLimiter,
    st: &mut EngineState,
) -> ServiceError {
    out_buf.fill(0);
    sense_buf.zeroize_volatile();
    st.fatal_safety_violation = true;
    st.stats.electrical_fault_latched = true;
    let drop_res = st.release_lease_and_drop(backend, limiter, true);
    let latch_res = backend.write_electrical_fault_latch(fault.latch_code());
    match (drop_res, latch_res) {
        (Ok(()), Ok(())) => {
            log!("rouge-audio-dsp: electrical fault latched to disk: {fault}");
            ServiceError::electrical_fault(format!("electrical fault latched to disk: {fault}"))
        }
        (Err(d), Ok(())) => {
            log!(
                "rouge-audio-dsp: electrical fault latched to disk: {fault}; immediate revoke failed: {d}"
            );
            ServiceError::electrical_fault(format!(
                "electrical fault latched to disk: {fault}; immediate revoke failed: {d}"
            ))
        }
        (drop_r, Err(l)) => {
            log!(
                "rouge-audio-dsp: electrical fault ({fault}); latch write failed ({l}); holding terminal muted state in-process"
            );
            // Park silently in-process until SIGTERM/SIGINT; NEVER return to the playback loop!
            while !backend.stop_requested() {
                match backend.sleep_stoppable_ms(60_000) {
                    Ok(WaitOutcome::StopRequested) => break,
                    Ok(WaitOutcome::Wakeup) => {
                        let _ = backend.revoke_lease();
                    }
                    Err(_) => break,
                }
            }
            match drop_r {
                Ok(()) => ServiceError::electrical_fault(format!(
                    "electrical fault ({fault}); latch write failed ({l}); holding terminal muted state in-process"
                )),
                Err(d) => ServiceError::electrical_fault(format!(
                    "electrical fault ({fault}); immediate revoke failed: {d}; latch write failed ({l}); holding terminal muted state in-process"
                )),
            }
        }
    }
}

fn handle_hw_write_error<B: SignalPathBackend>(
    err: PcmWriteError,
    backend: &mut B,
    limiter: &mut SpeakerLimiter,
    st: &mut EngineState,
) -> Result<WriteRecovery, String> {
    match err {
        PcmWriteError::Interrupted => {
            st.release_lease_and_drop(backend, limiter, true)?;
            if backend.stop_requested() {
                Ok(WriteRecovery::Stop)
            } else {
                Ok(WriteRecovery::Continue)
            }
        }
        PcmWriteError::Io(msg) => Err(format!("hardware PCM write failed: {msg}")),
        PcmWriteError::Suspended => {
            st.release_lease_and_drop(backend, limiter, true)?;
            if st.check_system_sleep(backend)? {
                log!("rouge-audio-dsp: hardware PCM suspended on system sleep; released lease");
            } else {
                st.stats.underrun_count = st.stats.underrun_count.saturating_add(1);
                log!(
                    "rouge-audio-dsp: hardware PCM suspended (-ESTRPIPE); released speaker lease (underrun_count={})",
                    st.stats.underrun_count
                );
                st.record_stall("hardware PCM suspended (-ESTRPIPE)")?;
            }
            Ok(WriteRecovery::Continue)
        }
        err @ (PcmWriteError::Underrun
        | PcmWriteError::TimedOut
        | PcmWriteError::ShortWrite { .. }) => {
            st.stats.underrun_count = st.stats.underrun_count.saturating_add(1);
            st.release_lease_and_drop(backend, limiter, true)?;
            log!(
                "rouge-audio-dsp: {err}; released speaker lease (underrun_count={})",
                st.stats.underrun_count
            );
            st.record_stall(&err.to_string())?;
            Ok(WriteRecovery::Continue)
        }
    }
}

enum GrantOutcome {
    Granted,
    BackwardClock,
    Stale,
    TimedOut,
    RouteRefused,
    Retry,
}

/// F3, F9, R1, R8: Verify route, read sleep counter, PREPARE hardware PCM BEFORE writing
/// the grant, re-check freshness right before the ioctl, mark `st.granted = true` before the
/// positive write so every error path revokes uniformly, and make one attempt per grant.
fn acquire_new_grant<B: SignalPathBackend>(
    backend: &mut B,
    lease_ms: u32,
    oldest_t_capture_ns: u64,
    newest_t_capture_ns: u64,
    max_block_age_ns: u64,
    st: &mut EngineState,
) -> Result<GrantOutcome, String> {
    let sleeps = backend.read_sleep_count()?;
    st.last_sleep_count = Some(sleeps);
    backend.verify_and_ensure_route()?;
    backend.prepare_hw_playback()?;

    let Some(now_grant) = st.read_monotonic_boottime(backend)? else {
        backend.drop_hw_playback()?;
        return Ok(GrantOutcome::BackwardClock);
    };
    if !frames_are_fresh(oldest_t_capture_ns, newest_t_capture_ns, now_grant, max_block_age_ns) {
        backend.drop_hw_playback()?;
        return Ok(GrantOutcome::Stale);
    }

    st.granted = true;
    match backend.grant_or_renew_lease(lease_ms) {
        Ok(()) => {
            st.route_refused = false;
            st.last_grant_ns = now_grant;
            st.last_trim_ns = now_grant;
            st.grant_sleeps = Some(sleeps);
            st.stats.grants = st.stats.grants.saturating_add(1);
            Ok(GrantOutcome::Granted)
        }
        Err(LeaseWriteError::RouteMoved) => {
            st.stats.route_retries = st.stats.route_retries.saturating_add(1);
            Ok(GrantOutcome::RouteRefused)
        }
        Err(LeaseWriteError::TimedOut) => {
            st.stats.lease_lapses = st.stats.lease_lapses.saturating_add(1);
            Ok(GrantOutcome::TimedOut)
        }
        Err(LeaseWriteError::Interrupted) => Ok(GrantOutcome::Retry),
        Err(LeaseWriteError::Io(msg)) => Err(format!("initial lease grant failed: {msg}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::{
        SignalPathGuardConfig, SignalPathLimiterParams, KERNEL_GUARD_KIND_ALSA_SIGNAL_PATH_LEASE,
    };
    use crate::protection::ProtectionConfig;

    struct ViolationStopBackend {
        stop: bool,
        now_ns: u64,
        lease_held: bool,
        hw_prepared: bool,
        reads: usize,
        ops: Vec<&'static str>,
        set_stop_on_revoke_after_grant: bool,
    }

    impl ViolationStopBackend {
        fn new() -> Self {
            Self {
                stop: false,
                now_ns: 1_000_000_000,
                lease_held: false,
                hw_prepared: false,
                reads: 0,
                ops: Vec::new(),
                set_stop_on_revoke_after_grant: true,
            }
        }
    }

    impl SignalPathBackend for ViolationStopBackend {
        fn stop_requested(&self) -> bool {
            self.stop
        }
        fn now_boottime_ns(&self) -> Result<u64, String> {
            Ok(self.now_ns)
        }
        fn is_loopback_active(&mut self) -> Result<bool, String> {
            Ok(true)
        }
        fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
            Ok(WaitOutcome::StopRequested)
        }
        fn sleep_stoppable_ms(&mut self, _ms: u32) -> Result<WaitOutcome, String> {
            Ok(WaitOutcome::StopRequested)
        }
        fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
            self.ops.push("prepare_start_lb");
            Ok(())
        }
        fn drop_loopback_capture(&mut self) -> Result<(), String> {
            self.ops.push("drop_lb");
            Ok(())
        }
        fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
            if self.reads >= 200 {
                self.stop = true;
                return Err(PcmReadError::Interrupted);
            }
            self.now_ns += 5_333_333;
            for (idx, s) in buf.iter_mut().enumerate() {
                *s = if ((idx / 2) / 4).is_multiple_of(2) {
                    i32::MAX
                } else {
                    -i32::MAX
                };
            }
            self.reads += 1;
            Ok(())
        }
        fn read_sleep_count(&mut self) -> Result<u32, String> {
            Ok(0)
        }
        fn verify_and_ensure_route(&mut self) -> Result<(), String> {
            Ok(())
        }
        fn grant_or_renew_lease(&mut self, _lease_ms: u32) -> Result<(), LeaseWriteError> {
            self.ops.push("lease_grant");
            self.lease_held = true;
            Ok(())
        }
        fn revoke_lease(&mut self) -> Result<(), String> {
            self.ops.push("lease_revoke");
            if self.lease_held && self.set_stop_on_revoke_after_grant {
                // Simulate concurrent SIGTERM arriving right as the safety violation revokes.
                self.stop = true;
            }
            self.lease_held = false;
            Ok(())
        }
        fn prepare_hw_playback(&mut self) -> Result<(), String> {
            self.hw_prepared = true;
            Ok(())
        }
        fn drop_hw_playback(&mut self) -> Result<(), String> {
            self.ops.push("drop_hw");
            self.hw_prepared = false;
            Ok(())
        }
        fn write_hw_period(
            &mut self,
            _block: &ProcessedBlock<'_>,
            _block_deadline_ns: u64,
        ) -> Result<(), PcmWriteError> {
            self.ops.push("write_hw");
            Ok(())
        }
        fn write_hw_zero_period(&mut self, _block_deadline_ns: u64) -> Result<(), PcmWriteError> {
            Ok(())
        }
        fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String> {
            Ok(HwPlaybackStatus {
                is_running: true,
                delay_frames: 1024,
            })
        }
        fn set_rate_shift_ppm(&mut self, _ppm: i32) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn fatal_limiter_safety_violation_revokes_immediately_and_is_not_masked_by_sigterm() {
        let profile = SignalPathProfile {
            id: "j313".to_string(),
            compatibles: vec!["apple,j313".to_string()],
            model_name: "MacBook Air (M1, 2020)".to_string(),
            kernel_guard: SignalPathGuardConfig {
                kind: KERNEL_GUARD_KIND_ALSA_SIGNAL_PATH_LEASE.to_string(),
                hw_card_id: "AppleJ313".to_string(),
                hw_playback_device: 1,
                loopback_card_id: "RougeSpkLoop".to_string(),
                loopback_capture_device: 1,
                interface_control: "Speaker Protection Interface".to_string(),
                interface_value: "Speaker Protection".to_string(),
                lease_control: "Speaker Protection".to_string(),
                sleeps_control: "Speaker Protection Sleeps".to_string(),
                lease_ms: 100,
                refresh_interval_ms: 30,
                route_control: "Speaker Playback Mux".to_string(),
                route_value: "Secondary".to_string(),
                crossover_control: "Speaker Protection Crossover".to_string(),
                speaker_switch: "Speaker Switch".to_string(),
                volume_controls: vec![
                    "Left Speaker Playback Volume".to_string(),
                    "Right Speaker Playback Volume".to_string(),
                ],
                amp_gain_controls: vec![
                    "Left Amp Gain Volume".to_string(),
                    "Right Amp Gain Volume".to_string(),
                ],
                sense_switches: vec![
                    "Left ISENSE Switch".to_string(),
                    "Left VSENSE Switch".to_string(),
                    "Right ISENSE Switch".to_string(),
                    "Right VSENSE Switch".to_string(),
                ],
            },
            limiter: SignalPathLimiterParams {
                sample_rate_hz: 48_000,
                channels: 2,
                period_frames: 256,
                hw_buffer_frames: 2048,
                ceiling_cdb: -3000,
                dc_blocker_hz: 20,
                idle_release_ms: 500,
                dsp: None,
                protection: Some(ProtectionConfig {
                    excursion_hp_hz: 150,
                    rms_ceiling_cdb: -3300,
                    thermal_tau_ms: 3_000,
                    lookahead_frames: 96,
                    lookahead_release_ms: 60,
                    verifier_headroom_cdb: 50,
                    sub_hp_ceiling_cdb: -3700,
                }),
                thermal_sense: None,
            },
        };
        let mut limiter =
            SpeakerLimiter::new(profile.to_limiter_config().unwrap()).expect("construct");
        // Force a cold-start governor bug so the independent verifier triggers ThermalViolation
        // while the lease is granted, AND concurrent SIGTERM arrives during revoke.
        limiter
            .protection_mut_for_test()
            .unwrap()
            .force_cold_governor_for_test();
        let mut backend = ViolationStopBackend::new();

        let err = run_signal_path_service_with_limiter(&profile, &mut backend, limiter)
            .expect_err("fatal limiter safety violation must NEVER be masked by SIGTERM as Ok");
        assert_eq!(err.exit_code, 1);
        assert!(
            err.message.contains("thermal RMS violation"),
            "unexpected error: {err}"
        );
        assert!(backend.stop_requested(), "test requires concurrent SIGTERM");
        assert!(!backend.lease_held && !backend.hw_prepared);
        let grant_pos = backend.ops.iter().position(|&o| o == "lease_grant").unwrap();
        let revoke_pos = backend.ops[grant_pos..]
            .iter()
            .position(|&o| o == "lease_revoke")
            .expect("must revoke immediately on fatal safety violation");
        let drop_pos = backend.ops[grant_pos..]
            .iter()
            .position(|&o| o == "drop_hw")
            .expect("must drop hw immediately on fatal safety violation");
        assert!(revoke_pos < drop_pos, "revoke must precede drop_hw");
    }
}
