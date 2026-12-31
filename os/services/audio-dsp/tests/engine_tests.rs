// SPDX-License-Identifier: GPL-3.0-only
//! Deterministic verification suite for the Stage 1 Signal-Path Speaker Protection
//! Engine (`P1`–`P5`, `F1`–`F9`, `S1`–`S3`), compiled-in `KnownModelBounds`, and real J313 profile.

use std::cell::Cell;
use std::collections::VecDeque;
use std::path::PathBuf;

use rouge_audio_dsp::engine::{
    compute_rate_shift_ppm, ppm_to_rate_shift_raw, run_signal_path_service, HwPlaybackStatus,
    LeaseWriteError, PcmReadError, PcmWriteError, SignalPathBackend, WaitOutcome,
    MAX_CONSECUTIVE_XRUNS, RATE_SHIFT_BASE, STEADY_STEPS_TO_CLEAR_XRUN,
};
use rouge_audio_dsp::limiter::{max_sample_for_cdb, ProcessedBlock, SpeakerLimiter};
use rouge_audio_dsp::profiles::{
    match_profile, SignalPathGuardConfig, SignalPathLimiterParams, SignalPathProfile,
    J313_MODEL_BOUNDS, KERNEL_GUARD_KIND_ALSA_SIGNAL_PATH_LEASE,
};
use rouge_audio_dsp::protection::ProtectionConfig;

const PERIOD_NS_48K_256: u64 = 5_333_333;

fn j313_test_profile() -> SignalPathProfile {
    SignalPathProfile {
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
            protection: None,
            thermal_sense: None,
        },
    }
}

fn full_scale_block(samples: usize, phase_offset: usize) -> Vec<i32> {
    (0..samples)
        .map(|i| {
            let frame = (i / 2 + phase_offset) as f64;
            let s = (2.0 * std::f64::consts::PI * 1000.0 * frame / 48_000.0).sin();
            (s * f64::from(i32::MAX)).round() as i32
        })
        .collect()
}

fn silent_block(samples: usize) -> Vec<i32> {
    vec![0i32; samples]
}

struct ReadStep {
    result: Result<Vec<i32>, PcmReadError>,
    advance_ns: u64,
    set_active_after_read: Option<bool>,
    set_stop_after_read: bool,
    set_sleep_count: Option<u32>,
}

struct FakeSignalPathBackend {
    stop: bool,
    active: bool,
    now_ns: u64,
    lease_held: bool,
    hw_prepared: bool,
    hw_status: HwPlaybackStatus,
    sleep_count: u32,
    wait_script: VecDeque<(WaitOutcome, bool, u64)>,
    read_script: VecDeque<ReadStep>,
    next_grant_results: VecDeque<Result<(), LeaseWriteError>>,
    next_hw_write_results: VecDeque<Result<(), PcmWriteError>>,
    stall_on_boottime_call: Option<(usize, u64)>,
    backward_on_boottime_call: Option<(usize, u64)>,
    fail_now_boottime_on_call: Option<usize>,
    fail_is_active_after_reads: Option<usize>,
    fail_rate_shift_zero_once: bool,
    fail_revoke: bool,
    fail_revoke_always_after_grant: bool,
    fail_drop_hw_after_grant: bool,
    fail_drop_capture: bool,
    jump_on_audio_write_ns: Option<u64>,
    stop_on_sleep_count: Option<usize>,
    sleep_calls: usize,
    reads_seen: usize,
    now_boottime_calls: Cell<usize>,
    ops: Vec<String>,
    written_blocks: Vec<Vec<i32>>,
    rate_shifts: Vec<i32>,
    stop_after_hw_writes: Option<usize>,
    hw_write_ok_count: usize,
}

impl FakeSignalPathBackend {
    fn new(initially_active: bool) -> Self {
        Self {
            stop: false,
            active: initially_active,
            now_ns: 1_000_000_000,
            lease_held: false,
            hw_prepared: false,
            hw_status: HwPlaybackStatus {
                is_running: true,
                delay_frames: 256,
            },
            sleep_count: 0,
            wait_script: VecDeque::new(),
            read_script: VecDeque::new(),
            next_grant_results: VecDeque::new(),
            next_hw_write_results: VecDeque::new(),
            stall_on_boottime_call: None,
            backward_on_boottime_call: None,
            fail_now_boottime_on_call: None,
            fail_is_active_after_reads: None,
            fail_rate_shift_zero_once: false,
            fail_revoke: false,
            fail_revoke_always_after_grant: false,
            fail_drop_hw_after_grant: false,
            fail_drop_capture: false,
            jump_on_audio_write_ns: None,
            stop_on_sleep_count: None,
            sleep_calls: 0,
            reads_seen: 0,
            now_boottime_calls: Cell::new(0),
            ops: Vec::new(),
            written_blocks: Vec::new(),
            rate_shifts: Vec::new(),
            stop_after_hw_writes: None,
            hw_write_ok_count: 0,
        }
    }

    fn push_audio(&mut self, samples: Vec<i32>, advance_ns: u64) {
        self.read_script.push_back(ReadStep {
            result: Ok(samples),
            advance_ns,
            set_active_after_read: None,
            set_stop_after_read: false,
            set_sleep_count: None,
        });
    }
}

impl SignalPathBackend for FakeSignalPathBackend {
    fn stop_requested(&self) -> bool {
        self.stop
    }

    fn now_boottime_ns(&self) -> Result<u64, String> {
        let next = self.now_boottime_calls.get() + 1;
        self.now_boottime_calls.set(next);
        if self.fail_now_boottime_on_call == Some(next) {
            return Err("injected boottime clock error".into());
        }
        if let Some((target, sub)) = self.backward_on_boottime_call {
            if next == target {
                return Ok(self.now_ns.saturating_sub(sub));
            }
        }
        if let Some((target, extra)) = self.stall_on_boottime_call {
            if next >= target {
                return Ok(self.now_ns.saturating_add(extra));
            }
        }
        Ok(self.now_ns)
    }

    fn is_loopback_active(&mut self) -> Result<bool, String> {
        if self.fail_is_active_after_reads == Some(self.reads_seen) {
            self.stop = true;
            return Err("ELEM_READ interrupted by SIGTERM (EINTR)".into());
        }
        Ok(self.active)
    }

    fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
        self.ops.push("wait_idle".into());
        if let Some((outcome, next_active, advance_ns)) = self.wait_script.pop_front() {
            self.now_ns = self.now_ns.saturating_add(advance_ns);
            self.active = next_active;
            if outcome == WaitOutcome::StopRequested {
                self.stop = true;
            }
            Ok(outcome)
        } else {
            self.stop = true;
            Ok(WaitOutcome::StopRequested)
        }
    }

    fn sleep_stoppable_ms(&mut self, ms: u32) -> Result<WaitOutcome, String> {
        self.ops.push(format!("sleep_{ms}ms"));
        self.sleep_calls += 1;
        self.now_ns = self
            .now_ns
            .saturating_add(u64::from(ms).saturating_mul(1_000_000));
        if self.stop || self.stop_on_sleep_count == Some(self.sleep_calls) {
            self.stop = true;
            return Ok(WaitOutcome::StopRequested);
        }
        Ok(WaitOutcome::Wakeup)
    }

    fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
        self.ops.push("prepare_start_lb".into());
        Ok(())
    }

    fn drop_loopback_capture(&mut self) -> Result<(), String> {
        self.ops.push("drop_lb".into());
        if self.fail_drop_capture {
            return Err("injected loopback capture drop failure".into());
        }
        Ok(())
    }

    fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
        let Some(step) = self.read_script.pop_front() else {
            self.stop = true;
            return Err(PcmReadError::Interrupted);
        };
        self.now_ns = self.now_ns.saturating_add(step.advance_ns);
        if let Some(a) = step.set_active_after_read {
            self.active = a;
        }
        if let Some(s) = step.set_sleep_count {
            self.sleep_count = s;
        }
        if step.set_stop_after_read {
            self.stop = true;
        }
        match step.result {
            Ok(data) => {
                buf.copy_from_slice(&data);
                self.reads_seen += 1;
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    fn read_sleep_count(&mut self) -> Result<u32, String> {
        Ok(self.sleep_count)
    }

    fn verify_and_ensure_route(&mut self) -> Result<(), String> {
        self.ops.push("verify_route".into());
        Ok(())
    }

    fn grant_or_renew_lease(&mut self, lease_ms: u32) -> Result<(), LeaseWriteError> {
        self.ops.push(format!("lease:{lease_ms}"));
        if let Some(res) = self.next_grant_results.pop_front() {
            if res.is_ok() {
                self.lease_held = true;
            } else if matches!(res, Err(LeaseWriteError::TimedOut)) {
                self.lease_held = false;
            }
            return res;
        }
        self.lease_held = true;
        Ok(())
    }

    fn revoke_lease(&mut self) -> Result<(), String> {
        self.ops.push("lease:0".into());
        if (self.fail_revoke && self.lease_held)
            || (self.fail_revoke_always_after_grant
                && self.ops.iter().any(|o| o.starts_with("lease:1")))
        {
            return Err("injected revoke failure".into());
        }
        self.lease_held = false;
        Ok(())
    }

    fn prepare_hw_playback(&mut self) -> Result<(), String> {
        self.ops.push("prepare_hw".into());
        self.hw_prepared = true;
        Ok(())
    }

    fn drop_hw_playback(&mut self) -> Result<(), String> {
        self.ops.push("drop_hw".into());
        self.hw_prepared = false;
        if self.fail_drop_hw_after_grant && self.ops.iter().any(|o| o == "lease:100") {
            return Err("injected hw playback drop failure".into());
        }
        Ok(())
    }

    fn write_hw_period(
        &mut self,
        block: &ProcessedBlock<'_>,
        block_deadline_ns: u64,
    ) -> Result<(), PcmWriteError> {
        if let Some(jump) = self.jump_on_audio_write_ns.take() {
            self.now_ns = self.now_ns.saturating_add(jump);
        }
        if self.now_ns >= block_deadline_ns {
            self.ops.push("write_hw_expired".into());
            return Err(PcmWriteError::TimedOut);
        }
        self.ops.push("write_hw".into());
        if let Some(res) = self.next_hw_write_results.pop_front() {
            res?;
        }
        self.written_blocks.push(block.samples().to_vec());
        self.hw_write_ok_count += 1;
        if self.stop_after_hw_writes == Some(self.hw_write_ok_count) {
            self.stop = true;
        }
        Ok(())
    }

    fn write_hw_zero_period(&mut self, block_deadline_ns: u64) -> Result<(), PcmWriteError> {
        if self.now_ns >= block_deadline_ns {
            self.ops.push("write_hw_expired".into());
            return Err(PcmWriteError::TimedOut);
        }
        self.ops.push("write_hw_zero".into());
        if let Some(res) = self.next_hw_write_results.pop_front() {
            res?;
        }
        self.written_blocks.push(vec![0i32; 512]);
        self.hw_write_ok_count += 1;
        if self.stop_after_hw_writes == Some(self.hw_write_ok_count) {
            self.stop = true;
        }
        Ok(())
    }

    fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String> {
        self.ops.push("hw_status".into());
        Ok(self.hw_status)
    }

    fn set_rate_shift_ppm(&mut self, ppm: i32) -> Result<(), String> {
        self.rate_shifts.push(ppm);
        if ppm == 0 && self.fail_rate_shift_zero_once && self.rate_shifts.len() > 1 {
            self.fail_rate_shift_zero_once = false;
            return Err("transient rate shift reset failure".into());
        }
        Ok(())
    }
}

// 1. P1, P2, F1, F3: Idle -> prepare+start capture -> prepare_hw BEFORE grant ->
//    1-period zero prefill BEFORE block #1 -> renewal after 30 ms -> silence release with
//    ZERO re-written stale out_buf!
#[test]
fn test_grant_ordering_zero_prefill_and_no_stale_out_buf_on_release() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;
    let max_sample = max_sample_for_cdb(-3000);

    let mut b = FakeSignalPathBackend::new(false);
    b.wait_script
        .push_back((WaitOutcome::Wakeup, true, 50_000_000));
    for i in 0..10 {
        b.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
    }
    for _ in 0..96 {
        b.push_audio(silent_block(n), PERIOD_NS_48K_256);
    }
    b.read_script.push_back(ReadStep {
        result: Ok(silent_block(n)),
        advance_ns: PERIOD_NS_48K_256,
        set_active_after_read: None,
        set_stop_after_read: true,
        set_sleep_count: None,
    });

    let stats = run_signal_path_service(&profile, &mut b).expect("clean engine run");
    assert_eq!(stats.grants, 1);
    assert!(stats.renewals >= 1 && stats.renewals < 25);
    assert_eq!(stats.silence_releases, 1);
    assert!(!b.lease_held);
    assert!(!b.hw_prepared);

    // Verify F3 + P2 ordering: wait_idle -> prepare_start_lb -> verify_route -> prepare_hw -> lease:100 -> write_hw_zero -> write_hw.
    let wait_pos = b.ops.iter().position(|o| o == "wait_idle").unwrap();
    let lb_pos = b.ops.iter().position(|o| o == "prepare_start_lb").unwrap();
    let route_pos = b.ops.iter().position(|o| o == "verify_route").unwrap();
    let prep_hw_pos = b.ops.iter().position(|o| o == "prepare_hw").unwrap();
    let grant_pos = b.ops.iter().position(|o| o == "lease:100").unwrap();
    let zero_pos = b.ops.iter().position(|o| o == "write_hw_zero").unwrap();
    let audio_pos = b.ops.iter().position(|o| o == "write_hw").unwrap();
    assert!(
        wait_pos < lb_pos
            && lb_pos < route_pos
            && route_pos < prep_hw_pos
            && prep_hw_pos < grant_pos
            && grant_pos < zero_pos
            && zero_pos < audio_pos,
        "unexpected startup/grant order: {:?}",
        &b.ops[..=audio_pos]
    );

    // Every written sample must obey -30.00 dB.
    for blk in &b.written_blocks {
        for &s in blk {
            assert!(
                s.unsigned_abs() <= max_sample,
                "sample |{s}| exceeded -30.00 dB ceiling {max_sample}"
            );
        }
    }
}

// 2. F1: SIGTERM mid-loud-block revokes and drops immediately with ZERO stale out_buf writes.
#[test]
fn test_f1_sigterm_never_writes_stale_out_buf_again() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b.push_audio(full_scale_block(n, 256), PERIOD_NS_48K_256);
    // Stop immediately after: 4 zero-prefills + 2 audio blocks = 6 writes total.
    b.stop_after_hw_writes = Some(6);

    let stats = run_signal_path_service(&profile, &mut b).expect("clean SIGTERM exit");
    assert_eq!(stats.grants, 1);
    assert!(!b.lease_held);
    assert!(!b.hw_prepared);
    // Must have EXACTLY 6 written blocks (4 zero prefills + 2 processed audio blocks), NEVER a 7th stale fade write!
    assert_eq!(b.written_blocks.len(), 6);
    let last_write = b.ops.iter().rposition(|o| o == "write_hw").unwrap();
    let last_revoke = b.ops.iter().rposition(|o| o == "lease:0").unwrap();
    let last_drop = b.ops.iter().rposition(|o| o == "drop_hw").unwrap();
    assert!(last_write < last_revoke && last_revoke < last_drop);
}

// 3. F4 & P5: Read timeout while granted releases AT ONCE (even at 5 ms < 30 ms refresh!),
//    and PcmReadError::Inactive drops lease and returns to idle cleanly.
#[test]
fn test_f4_read_timeout_and_p5_inactive_release_immediately() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    // Only 5 ms later (< 30 ms refresh_interval_ms!), read times out -> MUST release AT ONCE!
    b.read_script.push_back(ReadStep {
        result: Err(PcmReadError::Timeout),
        advance_ns: PERIOD_NS_48K_256,
        set_active_after_read: None,
        set_stop_after_read: false,
        set_sleep_count: None,
    });
    // Next block grants again, then loopback reports Inactive -> drops lease and goes idle.
    b.push_audio(full_scale_block(n, 256), PERIOD_NS_48K_256);
    b.read_script.push_back(ReadStep {
        result: Err(PcmReadError::Inactive),
        advance_ns: PERIOD_NS_48K_256,
        set_active_after_read: Some(false),
        set_stop_after_read: false,
        set_sleep_count: None,
    });
    b.wait_script
        .push_back((WaitOutcome::StopRequested, false, 10_000_000));

    let stats = run_signal_path_service(&profile, &mut b).expect("clean timeout/inactive run");
    assert_eq!(stats.grants, 2, "timeout at 5 ms must have forced a fresh grant");
    assert!(!b.lease_held);
    assert!(!b.hw_prepared);
}

// 4. F5: Refuses renewal if SIGSTOP stalled 33 ms after write OR hw PCM is not running/empty.
#[test]
fn test_f5_refuses_renewal_on_stale_write_age_or_drained_pcm() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // Case A: 33 ms SIGSTOP stall right after block #1 write (age > 25 ms cap).
    // Calls: 1=t_capture, 2=now(pre-grant), 3=now_grant, 4..7=prefill(x4), 8=now_wr,
    // 9=now_after (+33 ms -> triggers renewal check), 10=now_renew (33 ms > 25 ms -> refused!).
    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b.stall_on_boottime_call = Some((9, 33_000_000));
    b.read_script.push_back(ReadStep {
        result: Ok(full_scale_block(n, 256)),
        advance_ns: PERIOD_NS_48K_256,
        set_active_after_read: None,
        set_stop_after_read: true,
        set_sleep_count: None,
    });

    let stats = run_signal_path_service(&profile, &mut b).expect("stale write handled");
    assert_eq!(stats.grants, 1);
    assert_eq!(stats.renewals, 0, "MUST NOT renew after 33 ms SIGSTOP stall!");
    assert!(!b.lease_held);

    // Case B: hw PCM status reports delay == 0 (already drained) at renewal time.
    let mut b2 = FakeSignalPathBackend::new(true);
    b2.hw_status = HwPlaybackStatus {
        is_running: true,
        delay_frames: 0,
    };
    b2.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b2.push_audio(full_scale_block(n, 256), 35_000_000);
    b2.read_script.push_back(ReadStep {
        result: Ok(full_scale_block(n, 512)),
        advance_ns: PERIOD_NS_48K_256,
        set_active_after_read: None,
        set_stop_after_read: true,
        set_sleep_count: None,
    });

    let stats2 = run_signal_path_service(&profile, &mut b2).expect("drained pcm handled");
    assert_eq!(stats2.grants, 1);
    assert_eq!(stats2.renewals, 0, "MUST NOT renew when hw_pcm delay == 0!");
    assert!(!b2.lease_held);
}

// 5. F9: Incremented "Speaker Protection Sleeps" counter revokes lease instead of renewing.
#[test]
fn test_f9_sleep_counter_increment_revokes_and_refuses_renewal() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b.read_script.push_back(ReadStep {
        result: Ok(full_scale_block(n, 256)),
        advance_ns: 35_000_000,
        set_active_after_read: None,
        set_stop_after_read: false,
        set_sleep_count: Some(1), // System slept!
    });
    b.read_script.push_back(ReadStep {
        result: Ok(full_scale_block(n, 512)),
        advance_ns: PERIOD_NS_48K_256,
        set_active_after_read: None,
        set_stop_after_read: true,
        set_sleep_count: Some(1),
    });

    let stats = run_signal_path_service(&profile, &mut b).expect("sleep revoke ok");
    assert_eq!(stats.grants, 1);
    assert_eq!(stats.renewals, 0, "MUST NOT renew across system sleep");
    assert_eq!(stats.sleep_releases, 1);
    assert!(!b.lease_held);
}

// 6. F6: Any `?` error while lease is held still revokes lease and drops hw PCM via outer wrapper.
#[test]
fn test_f6_error_while_granted_always_revokes_and_drops() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    // Call 9 = `now_after` right after block #1 write (while lease is held!).
    b.fail_now_boottime_on_call = Some(9);

    let err = run_signal_path_service(&profile, &mut b).unwrap_err();
    assert!(err.contains("boottime"), "got: {err}");
    assert!(!b.lease_held, "lease MUST be revoked even on `?` exit while granted");
    assert!(!b.hw_prepared, "hw PCM MUST be dropped even on `?` exit while granted");
}

// 7. F7: Non-underrun hw write I/O error exits Err immediately; repeated xruns exit Err after bound.
#[test]
fn test_f7_io_write_error_and_repeated_xruns_exit_with_error() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // 7a. Fatal PcmWriteError::Io exits Err on the very first failure (no tight loop).
    let mut b_io = FakeSignalPathBackend::new(true);
    b_io.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    for _ in 0..4 {
        b_io.next_hw_write_results.push_back(Ok(())); // zero prefill
    }
    b_io.next_hw_write_results
        .push_back(Err(PcmWriteError::Io("EIO".into())));
    let err = run_signal_path_service(&profile, &mut b_io).unwrap_err();
    assert!(err.contains("EIO"), "got: {err}");
    assert!(!b_io.lease_held);
    assert!(!b_io.hw_prepared);

    // 7b. MAX_CONSECUTIVE_XRUNS consecutive underruns exit Err so systemd backoff takes over.
    let mut b_xrun = FakeSignalPathBackend::new(true);
    for i in 0..(MAX_CONSECUTIVE_XRUNS as usize + 2) {
        b_xrun.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
        for _ in 0..4 {
            b_xrun.next_hw_write_results.push_back(Ok(())); // zero prefill
        }
        b_xrun
            .next_hw_write_results
            .push_back(Err(PcmWriteError::Underrun));
    }
    let err2 = run_signal_path_service(&profile, &mut b_xrun).unwrap_err();
    assert!(err2.contains("consecutive"), "got: {err2}");
    assert!(!b_xrun.lease_held);
    assert!(!b_xrun.hw_prepared);
}

// 8. -EBUSY route moved takes 1 s backoff (no immediate retry burst); -ETIMEDOUT drops and regrants cleanly.
#[test]
fn test_ebusy_and_etimedout_handling() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b.push_audio(full_scale_block(n, 256), PERIOD_NS_48K_256);
    b.next_grant_results
        .push_back(Err(LeaseWriteError::RouteMoved));
    b.next_grant_results.push_back(Ok(()));
    b.stop_after_hw_writes = Some(5); // 4 zero prefills + block #2

    let stats = run_signal_path_service(&profile, &mut b).expect("route retry ok");
    assert_eq!(stats.route_retries, 1);
    assert_eq!(stats.grants, 1);
    assert_eq!(
        b.ops.iter().filter(|o| o.as_str() == "sleep_1000ms").count(),
        1,
        "A5: single RouteMoved must wait 1 s before next attempt"
    );
    assert_eq!(
        b.ops.iter().filter(|o| o.as_str() == "verify_route").count(),
        2
    );

    let mut b2 = FakeSignalPathBackend::new(true);
    b2.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b2.next_grant_results.push_back(Ok(()));
    b2.push_audio(full_scale_block(n, 256), 35_000_000);
    b2.next_grant_results
        .push_back(Err(LeaseWriteError::TimedOut));
    b2.push_audio(full_scale_block(n, 512), PERIOD_NS_48K_256);
    b2.next_grant_results.push_back(Ok(()));
    b2.stop_after_hw_writes = Some(11); // 5 + 1 + 5

    let stats2 = run_signal_path_service(&profile, &mut b2).expect("lapse recovery ok");
    assert_eq!(stats2.lease_lapses, 1);
    assert_eq!(stats2.grants, 2);
}

// 9. P3: Drift correction scaling maps ±200 ppm to ±20 units (99_980..=100_020, 10 ppm/unit),
//    with true `aloop.c` sign (+ppm faster -> < 100_000; -ppm slower -> > 100_000).
#[test]
fn test_p3_drift_trim_scaling_is_10_ppm_per_unit() {
    assert_eq!(ppm_to_rate_shift_raw(0), RATE_SHIFT_BASE);
    assert_eq!(ppm_to_rate_shift_raw(200), 99_980);
    assert_eq!(ppm_to_rate_shift_raw(-200), 100_020);
    assert_eq!(ppm_to_rate_shift_raw(500), 99_980);
    assert_eq!(ppm_to_rate_shift_raw(-500), 100_020);
    assert_eq!(ppm_to_rate_shift_raw(20), 99_998);
    assert_eq!(ppm_to_rate_shift_raw(-20), 100_002);

    assert_eq!(compute_rate_shift_ppm(1024, 1024), 0);
    assert_eq!(compute_rate_shift_ppm(920, 1024), 0); // inside ±128 deadband
    assert_eq!(compute_rate_shift_ppm(1120, 1024), 0); // inside ±128 deadband
    assert_eq!(compute_rate_shift_ppm(0, 1024), 200);
    assert_eq!(compute_rate_shift_ppm(2048, 1024), -200);
    assert_eq!(compute_rate_shift_ppm(824, 1024), 100);
    assert_eq!(compute_rate_shift_ppm(1224, 1024), -100);

    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;
    let mut b = FakeSignalPathBackend::new(true);
    b.hw_status = HwPlaybackStatus {
        is_running: true,
        delay_frames: 1500, // well above 1024-frame midpoint -> request -200 ppm (slower = 100_020)
    };
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b.push_audio(full_scale_block(n, 256), 210_000_000);
    b.stop_after_hw_writes = Some(6); // 4 zero prefills + 2 blocks

    let _ = run_signal_path_service(&profile, &mut b).expect("drift trim run ok");
    assert!(b.rate_shifts.contains(&-200));
    assert!(b.rate_shifts.iter().all(|&p| (-200..=200).contains(&p)));
    assert_eq!(*b.rate_shifts.last().unwrap(), 0);
}

// 10. S2 & S3: Compiled-in KnownModelBounds rejects -23 dB, unknown IDs, family compatibles,
//     optional/missing controls, and legacy alsa_volume_lock profiles.
#[test]
fn test_s3_compiled_model_bounds_refuses_all_deviations() {
    const TEST_J313_JSON: &str = r#"{
  "id": "j313",
  "compatibles": ["apple,j313"],
  "model_name": "MacBook Air (M1, 2020)",
  "kernel_guard": {
    "kind": "alsa_signal_path_lease",
    "hw_card_id": "AppleJ313",
    "hw_playback_device": 1,
    "loopback_card_id": "RougeSpkLoop",
    "loopback_capture_device": 1,
    "interface_control": "Speaker Protection Interface",
    "interface_value": "Speaker Protection",
    "lease_control": "Speaker Protection",
    "sleeps_control": "Speaker Protection Sleeps",
    "lease_ms": 100,
    "refresh_interval_ms": 30,
    "route_control": "Speaker Playback Mux",
    "route_value": "Secondary",
    "crossover_control": "Speaker Protection Crossover",
    "speaker_switch": "Speaker Switch",
    "volume_controls": [
      "Left Speaker Playback Volume",
      "Right Speaker Playback Volume"
    ],
    "amp_gain_controls": [
      "Left Amp Gain Volume",
      "Right Amp Gain Volume"
    ],
    "sense_switches": [
      "Left ISENSE Switch",
      "Left VSENSE Switch",
      "Right ISENSE Switch",
      "Right VSENSE Switch"
    ]
  },
  "limiter": {
    "sample_rate_hz": 48000,
    "channels": 2,
    "period_frames": 256,
    "hw_buffer_frames": 2048,
    "ceiling_db": "-30.00",
    "dc_blocker_hz": 20,
    "idle_release_ms": 500,
    "dsp": {
      "excursion_hp_hz": 150,
      "eq": [
        {
          "kind": "low_shelf",
          "freq_hz": 220.0,
          "q": 0.7071,
          "gain_db": 2.0
        },
        {
          "kind": "peaking",
          "freq_hz": 450.0,
          "q": 1.4,
          "gain_db": -2.5
        },
        {
          "kind": "peaking",
          "freq_hz": 2800.0,
          "q": 1.6,
          "gain_db": -1.5
        },
        {
          "kind": "high_shelf",
          "freq_hz": 7500.0,
          "q": 0.7071,
          "gain_db": 2.0
        }
      ],
      "envelope": {
        "peak_threshold_db": "-30.50",
        "attack_ms": 2,
        "release_ms": 80,
        "rms_target_db": "-33.00",
        "rms_window_ms": 2000
      }
    }
  }
}
"#;
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let j313_path = manifest_dir.join("../../files/variants/apple/audio-dsp/j313.json");
    let raw = if let Ok(on_disk) = std::fs::read_to_string(&j313_path) {
        assert_eq!(on_disk.trim(), TEST_J313_JSON.trim());
        on_disk
    } else {
        TEST_J313_JSON.to_string()
    };

    // Real j313.json loads cleanly at -30.00 dB with Phase 2 acoustic DSP enabled.
    let loaded = SignalPathProfile::from_json_str(&raw).expect("j313.json must validate");
    assert_eq!(loaded.id, J313_MODEL_BOUNDS.id);
    assert_eq!(loaded.limiter.ceiling_cdb, -3000);
    assert!(loaded.limiter.dsp.is_some());

    // Lower ceiling (-36.00 dB) without lowering envelope thresholds is refused fail-closed,
    // while lowering ceiling + envelope thresholds together is allowed; louder ceilings are REFUSED!
    assert!(
        SignalPathProfile::from_json_str(&raw.replace("\"-30.00\"", "\"-36.00\"")).is_err(),
        "must refuse ceiling below envelope peak_threshold_db"
    );
    let lower_all = raw
        .replace("\"-30.00\"", "\"-36.00\"")
        .replace("\"-30.50\"", "\"-36.50\"")
        .replace("\"-33.00\"", "\"-39.00\"");
    assert!(SignalPathProfile::from_json_str(&lower_all).is_ok());
    for louder in ["\"-29.99\"", "\"-23.00\"", "\"-20.00\"", "\"0.00\""] {
        assert!(
            SignalPathProfile::from_json_str(&raw.replace("\"-30.00\"", louder)).is_err(),
            "must refuse ceiling {louder} > -30.00 dB"
        );
    }

    // Unknown model ID refused.
    assert!(SignalPathProfile::from_json_str(&raw.replace("\"j313\"", "\"j999\"")).is_err());

    // Family compatible ("apple,t8103") or extra compatible refused.
    assert!(SignalPathProfile::from_json_str(
        &raw.replace("[\"apple,j313\"]", "[\"apple,t8103\"]")
    )
    .is_err());
    assert!(SignalPathProfile::from_json_str(
        &raw.replace("[\"apple,j313\"]", "[\"apple,j313\", \"apple,t8103\"]")
    )
    .is_err());

    // Any omitted or altered required control refused.
    assert!(SignalPathProfile::from_json_str(
        &raw.replace("\"crossover_control\": \"Speaker Protection Crossover\",\n", "")
    )
    .is_err());
    assert!(SignalPathProfile::from_json_str(
        &raw.replace("\"speaker_switch\": \"Speaker Switch\",\n", "")
    )
    .is_err());
    assert!(SignalPathProfile::from_json_str(
        &raw.replace("\"Left ISENSE Switch\",", "")
    )
    .is_err());

    // Altered geometry or lease timing refused.
    assert!(SignalPathProfile::from_json_str(&raw.replace("2048", "1024")).is_err());
    assert!(SignalPathProfile::from_json_str(&raw.replace("\"lease_ms\": 100", "\"lease_ms\": 80")).is_err());

    // S2: Legacy alsa_volume_lock profile refused.
    let legacy = r#"{
      "id": "j313",
      "compatibles": ["apple,j313"],
      "model_name": "Legacy",
      "card_id_match": "AppleJ313",
      "kernel_guard": {
        "kind": "alsa_volume_lock",
        "unlock_control": "Speaker Volume Unlock",
        "activity_control": null,
        "unlock_magic": 1234,
        "ping_interval_ms": 80,
        "lease_timeout_ms": 250,
        "poll_timeout_ms": 120
      },
      "safe_gain_db": -24.0,
      "max_gain_db": -11.0,
      "amp_step_db": 0.5,
      "drivers": [{"name": "left", "mixer_volume_control": "Left Speaker Playback Volume"}]
    }"#;
    assert!(SignalPathProfile::from_json_str(legacy).is_err());

    // Exact machine matching: matches apple,j313, NEVER apple,t8103 alone.
    let list = vec![loaded.clone()];
    assert!(match_profile(&list, &["apple,j313".into(), "apple,t8103".into()])
        .unwrap()
        .is_some());
    assert!(match_profile(&list, &["apple,t8103".into()])
        .unwrap()
        .is_none());

    // Real j313.json constructs a working Stage 1 limiter enforcing -30.00 dB.
    let lcfg = loaded.to_limiter_config().expect("LimiterConfig ok");
    let mut limiter = SpeakerLimiter::new(lcfg).expect("SpeakerLimiter ok");
    let n = loaded.limiter.period_frames * loaded.limiter.channels;
    let input = full_scale_block(n, 0);
    let mut output = vec![0i32; n];
    let blk = limiter.process_block(&input, &mut output).expect("process");
    let max_30db = max_sample_for_cdb(-3000);
    assert!(blk.peak_abs() > 0 && blk.peak_abs() <= max_30db);
}

// --- G2 Ruling Mandatory Test-First Checks (C1, C3) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JumpAfter {
    Read,
    Limit,
    Grant,
    Prefill(usize),
    BlockWrite,
    SleepCount,
    HwStatus,
}

struct FreshnessProbeBackend {
    stop: bool,
    active: bool,
    now_ns: Cell<u64>,
    lease_held: bool,
    hw_prepared: bool,
    hw_status: HwPlaybackStatus,
    sleep_count: u32,
    read_script: VecDeque<ReadStep>,
    reads_completed: usize,
    last_capture_ns: Option<u64>,
    post_read_active_checked: bool,
    prefills_for_current_block: usize,
    target_read: usize,
    jump_every_read: bool,
    jump_point: JumpAfter,
    jump_ns: u64,
    jumped: Cell<bool>,
    stale_lease_writes: Vec<(u64, String)>,
    stale_hw_writes: Vec<(u64, bool, String)>,
    timeouts_delivered: usize,
    ops: Vec<String>,
}

impl FreshnessProbeBackend {
    fn new(target_read: usize, jump_point: JumpAfter, jump_ns: u64) -> Self {
        Self {
            stop: false,
            active: true,
            now_ns: Cell::new(1_000_000_000),
            lease_held: false,
            hw_prepared: false,
            hw_status: HwPlaybackStatus {
                is_running: true,
                delay_frames: 1024,
            },
            sleep_count: 0,
            read_script: VecDeque::new(),
            reads_completed: 0,
            last_capture_ns: None,
            post_read_active_checked: false,
            prefills_for_current_block: 0,
            target_read,
            jump_every_read: false,
            jump_point,
            jump_ns,
            jumped: Cell::new(false),
            stale_lease_writes: Vec::new(),
            stale_hw_writes: Vec::new(),
            timeouts_delivered: 0,
            ops: Vec::new(),
        }
    }

    fn push_audio(&mut self, samples: Vec<i32>, advance_ns: u64) {
        self.read_script.push_back(ReadStep {
            result: Ok(samples),
            advance_ns,
            set_active_after_read: None,
            set_stop_after_read: false,
            set_sleep_count: None,
        });
    }

    fn maybe_jump(&self, point: JumpAfter) {
        let on_target = self.jump_every_read || self.reads_completed == self.target_read;
        if !self.jumped.get() && on_target && self.jump_point == point {
            self.now_ns.set(self.now_ns.get().saturating_add(self.jump_ns));
            self.jumped.set(true);
        }
    }

    fn current_block_age_ns(&self) -> u64 {
        self.last_capture_ns
            .map(|t| self.now_ns.get().saturating_sub(t))
            .unwrap_or(0)
    }
}

impl SignalPathBackend for FreshnessProbeBackend {
    fn stop_requested(&self) -> bool {
        self.stop
    }

    fn now_boottime_ns(&self) -> Result<u64, String> {
        // AfterLimit fires on the first clock read after the post-read active check
        // (i.e. after `process_block` and after any immediate post-read `t_capture` sample).
        if !self.jumped.get()
            && self.reads_completed == self.target_read
            && self.post_read_active_checked
            && self.jump_point == JumpAfter::Limit
        {
            self.now_ns.set(self.now_ns.get().saturating_add(self.jump_ns));
            self.jumped.set(true);
        }
        Ok(self.now_ns.get())
    }

    fn is_loopback_active(&mut self) -> Result<bool, String> {
        let on_target = self.jump_every_read || self.reads_completed == self.target_read;
        if on_target && self.last_capture_ns.is_some() && !self.post_read_active_checked {
            self.post_read_active_checked = true;
            self.maybe_jump(JumpAfter::Read);
        }
        Ok(self.active)
    }

    fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
        self.stop = true;
        Ok(WaitOutcome::StopRequested)
    }

    fn sleep_stoppable_ms(&mut self, ms: u32) -> Result<WaitOutcome, String> {
        self.now_ns.set(
            self.now_ns
                .get()
                .saturating_add(u64::from(ms).saturating_mul(1_000_000)),
        );
        if self.stop {
            Ok(WaitOutcome::StopRequested)
        } else {
            Ok(WaitOutcome::Wakeup)
        }
    }

    fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
        self.ops.push("prepare_start_lb".into());
        Ok(())
    }

    fn drop_loopback_capture(&mut self) -> Result<(), String> {
        self.ops.push("drop_lb".into());
        Ok(())
    }

    fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
        let Some(step) = self.read_script.pop_front() else {
            self.stop = true;
            return Err(PcmReadError::Interrupted);
        };
        self.now_ns
            .set(self.now_ns.get().saturating_add(step.advance_ns));
        if let Some(a) = step.set_active_after_read {
            self.active = a;
        }
        if let Some(s) = step.set_sleep_count {
            self.sleep_count = s;
        }
        if step.set_stop_after_read {
            self.stop = true;
        }
        match step.result {
            Ok(data) => {
                buf.copy_from_slice(&data);
                self.reads_completed += 1;
                self.last_capture_ns = Some(self.now_ns.get());
                self.post_read_active_checked = false;
                self.prefills_for_current_block = 0;
                if self.jump_every_read {
                    self.jumped.set(false);
                }
                Ok(())
            }
            Err(e) => {
                if matches!(e, PcmReadError::Timeout) {
                    self.timeouts_delivered += 1;
                }
                Err(e)
            }
        }
    }

    fn read_sleep_count(&mut self) -> Result<u32, String> {
        // Materialize AfterLimit jump into `self.now_ns` if engine reached grant/renewal after it.
        if !self.jumped.get()
            && self.reads_completed == self.target_read
            && self.post_read_active_checked
            && self.jump_point == JumpAfter::Limit
        {
            self.now_ns.set(self.now_ns.get().saturating_add(self.jump_ns));
            self.jumped.set(true);
        }
        let s = self.sleep_count;
        self.maybe_jump(JumpAfter::SleepCount);
        Ok(s)
    }

    fn verify_and_ensure_route(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn grant_or_renew_lease(&mut self, lease_ms: u32) -> Result<(), LeaseWriteError> {
        if !self.jumped.get()
            && self.reads_completed == self.target_read
            && self.post_read_active_checked
            && self.jump_point == JumpAfter::Limit
        {
            self.now_ns.set(self.now_ns.get().saturating_add(self.jump_ns));
            self.jumped.set(true);
        }
        let age = self.current_block_age_ns();
        if age > 25_000_000 {
            self.stale_lease_writes.push((
                age,
                format!(
                    "read={} point={:?} jump_ms={} lease={lease_ms}",
                    self.reads_completed,
                    self.jump_point,
                    self.jump_ns / 1_000_000
                ),
            ));
        }
        self.lease_held = true;
        self.maybe_jump(JumpAfter::Grant);
        Ok(())
    }

    fn revoke_lease(&mut self) -> Result<(), String> {
        self.lease_held = false;
        Ok(())
    }

    fn prepare_hw_playback(&mut self) -> Result<(), String> {
        self.hw_prepared = true;
        Ok(())
    }

    fn drop_hw_playback(&mut self) -> Result<(), String> {
        self.hw_prepared = false;
        Ok(())
    }

    fn write_hw_period(
        &mut self,
        _block: &ProcessedBlock<'_>,
        block_deadline_ns: u64,
    ) -> Result<(), PcmWriteError> {
        if !self.jumped.get()
            && self.reads_completed == self.target_read
            && self.post_read_active_checked
            && self.jump_point == JumpAfter::Limit
        {
            self.now_ns.set(self.now_ns.get().saturating_add(self.jump_ns));
            self.jumped.set(true);
        }
        if self.now_ns.get() >= block_deadline_ns {
            return Err(PcmWriteError::TimedOut);
        }
        let age = self.current_block_age_ns();
        if age > 25_000_000 {
            self.stale_hw_writes.push((
                age,
                false,
                format!(
                    "read={} point={:?} jump_ms={}",
                    self.reads_completed,
                    self.jump_point,
                    self.jump_ns / 1_000_000
                ),
            ));
        }
        self.maybe_jump(JumpAfter::BlockWrite);
        Ok(())
    }

    fn write_hw_zero_period(&mut self, block_deadline_ns: u64) -> Result<(), PcmWriteError> {
        if !self.jumped.get()
            && self.reads_completed == self.target_read
            && self.post_read_active_checked
            && self.jump_point == JumpAfter::Limit
        {
            self.now_ns.set(self.now_ns.get().saturating_add(self.jump_ns));
            self.jumped.set(true);
        }
        if self.now_ns.get() >= block_deadline_ns {
            return Err(PcmWriteError::TimedOut);
        }
        let age = self.current_block_age_ns();
        if age > 25_000_000 {
            self.stale_hw_writes.push((
                age,
                true,
                format!(
                    "read={} point={:?} jump_ms={}",
                    self.reads_completed,
                    self.jump_point,
                    self.jump_ns / 1_000_000
                ),
            ));
        }
        let idx = self.prefills_for_current_block;
        self.prefills_for_current_block += 1;
        self.maybe_jump(JumpAfter::Prefill(idx));
        Ok(())
    }

    fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String> {
        let st = self.hw_status;
        self.maybe_jump(JumpAfter::HwStatus);
        Ok(st)
    }

    fn set_rate_shift_ppm(&mut self, _ppm: i32) -> Result<(), String> {
        Ok(())
    }
}

// C1: Clock jumps of 26, 33, 60, 105 ms and 5 s after EACH step of the loop
// (read, limit, grant, each prefill, block write, sleep count, hw status).
// Never a lease write for a block older than 25 ms, never such a block written to the speaker.
#[test]
fn test_c1_clock_jumps_after_every_step_never_grant_renew_or_write_stale_block() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;
    let jumps_ns = [
        26_000_000_u64,
        33_000_000_u64,
        60_000_000_u64,
        105_000_000_u64,
        5_000_000_000_u64,
    ];

    // Points during initial grant (target_read = 1) and steady-state renewal (target_read = 7, >= 30 ms).
    let cases: &[(usize, JumpAfter)] = &[
        (1, JumpAfter::Read),
        (1, JumpAfter::Limit),
        (1, JumpAfter::Grant),
        (1, JumpAfter::Prefill(0)),
        (1, JumpAfter::Prefill(1)),
        (1, JumpAfter::Prefill(2)),
        (1, JumpAfter::Prefill(3)),
        (7, JumpAfter::Read),
        (7, JumpAfter::Limit),
        (7, JumpAfter::BlockWrite),
        (7, JumpAfter::SleepCount),
        (7, JumpAfter::HwStatus),
    ];

    for &(target_read, point) in cases {
        for &jump_ns in &jumps_ns {
            let mut b = FreshnessProbeBackend::new(target_read, point, jump_ns);
            for i in 0..10 {
                b.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
            }
            let stats = run_signal_path_service(&profile, &mut b)
                .unwrap_or_else(|e| panic!("unexpected error at read={target_read} {point:?} jump={jump_ns}: {e}"));
            assert!(
                b.stale_lease_writes.is_empty(),
                "C1 FAIL: lease written for stale block (>25 ms): {:?}",
                b.stale_lease_writes
            );
            assert!(
                b.stale_hw_writes.is_empty(),
                "C1 FAIL: hw_pcm written for stale block (>25 ms): {:?}",
                b.stale_hw_writes
            );
            if target_read == 7 {
                assert_eq!(
                    stats.renewals, 0,
                    "C1 FAIL: renewed across {} ms jump at {point:?}",
                    jump_ns / 1_000_000
                );
            }
            assert!(!b.lease_held);
            assert!(!b.hw_prepared);
        }
    }
}

// C3: Persistent capture timeouts while source remains active must exit Err after bounded count.
#[test]
fn test_c3_persistent_capture_timeout_while_active_exits_err() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // Case 1: Active source times out repeatedly while ungranted.
    let mut b1 = FreshnessProbeBackend::new(999, JumpAfter::Read, 0);
    for _ in 0..20 {
        b1.read_script.push_back(ReadStep {
            result: Err(PcmReadError::Timeout),
            advance_ns: 20_000_000,
            set_active_after_read: None,
            set_stop_after_read: false,
            set_sleep_count: None,
        });
    }
    let err1 = run_signal_path_service(&profile, &mut b1)
        .expect_err("C3 FAIL: persistent capture timeouts while ungranted must exit Err");
    assert!(
        b1.timeouts_delivered <= MAX_CONSECUTIVE_XRUNS as usize,
        "C3 FAIL: delivered {} timeouts before exiting (bound={MAX_CONSECUTIVE_XRUNS}), err={err1}",
        b1.timeouts_delivered
    );
    assert!(!b1.lease_held && !b1.hw_prepared);

    // Case 2: Active source grants on block #1 then times out repeatedly.
    let mut b2 = FreshnessProbeBackend::new(999, JumpAfter::Read, 0);
    b2.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    for _ in 0..20 {
        b2.read_script.push_back(ReadStep {
            result: Err(PcmReadError::Timeout),
            advance_ns: 20_000_000,
            set_active_after_read: None,
            set_stop_after_read: false,
            set_sleep_count: None,
        });
    }
    let err2 = run_signal_path_service(&profile, &mut b2)
        .expect_err("C3 FAIL: persistent capture timeouts after grant must exit Err");
    assert!(
        b2.timeouts_delivered <= MAX_CONSECUTIVE_XRUNS as usize,
        "C3 FAIL: delivered {} timeouts before exiting (bound={MAX_CONSECUTIVE_XRUNS}), err={err2}",
        b2.timeouts_delivered
    );
    assert!(!b2.lease_held && !b2.hw_prepared);
}

// R2: Every non-silence release drops and restarts loopback capture; silence release keeps capture running.
#[test]
fn test_r2_non_silence_releases_drop_capture_while_silence_keeps_capture() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // 1. Hardware underrun drops loopback capture and restarts it before next read.
    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    for _ in 0..4 {
        b.next_hw_write_results.push_back(Ok(()));
    }
    b.next_hw_write_results
        .push_back(Err(PcmWriteError::Underrun));
    b.push_audio(full_scale_block(n, 256), PERIOD_NS_48K_256);
    b.stop_after_hw_writes = Some(9); // 4 prefills (first attempt) + 4 prefills + 1 block (second attempt)

    let stats = run_signal_path_service(&profile, &mut b).expect("xrun recovery ok");
    assert_eq!(stats.underrun_count, 1);
    assert_eq!(stats.grants, 2);
    let drop_hw = b.ops.iter().position(|o| o == "drop_hw").unwrap();
    let drop_lb = b.ops[drop_hw..].iter().position(|o| o == "drop_lb");
    assert!(
        drop_lb.is_some(),
        "R2 FAIL: hw underrun must drop loopback capture: {:?}",
        b.ops
    );
    assert!(
        b.ops.iter().filter(|o| o.as_str() == "prepare_start_lb").count() >= 2,
        "R2 FAIL: capture must be restarted after drop: {:?}",
        b.ops
    );

    // 2. Normal idle silence release does NOT drop loopback capture until shutdown.
    let mut b_sil = FakeSignalPathBackend::new(true);
    b_sil.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    for _ in 0..95 {
        b_sil.push_audio(silent_block(n), PERIOD_NS_48K_256);
    }
    b_sil.push_audio(full_scale_block(n, 256), PERIOD_NS_48K_256);

    let stats_sil = run_signal_path_service(&profile, &mut b_sil).expect("silence ok");
    assert_eq!(stats_sil.silence_releases, 1);
    assert_eq!(stats_sil.grants, 2);
    assert_eq!(
        b_sil
            .ops
            .iter()
            .filter(|o| o.as_str() == "prepare_start_lb")
            .count(),
        1,
        "R2 FAIL: idle silence release must NOT restart capture: {:?}",
        b_sil.ops
    );
}

// R3: Stall counter clears on inactive source and sustained healthy silent reads; system sleep does not count.
#[test]
fn test_r3_stall_counter_clears_on_inactive_and_silence_and_ignores_sleep() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // 1. 4 timeouts (< 5) -> 12 healthy silent reads (clears stalls) -> 4 more timeouts -> Inactive (clears stalls) -> 4 more timeouts -> stop cleanly!
    let mut b = FakeSignalPathBackend::new(true);
    for _ in 0..4 {
        b.read_script.push_back(ReadStep {
            result: Err(PcmReadError::Timeout),
            advance_ns: 20_000_000,
            set_active_after_read: None,
            set_stop_after_read: false,
            set_sleep_count: None,
        });
    }
    for _ in 0..STEADY_STEPS_TO_CLEAR_XRUN {
        b.push_audio(silent_block(n), PERIOD_NS_48K_256);
    }
    for _ in 0..4 {
        b.read_script.push_back(ReadStep {
            result: Err(PcmReadError::Timeout),
            advance_ns: 20_000_000,
            set_active_after_read: None,
            set_stop_after_read: false,
            set_sleep_count: None,
        });
    }
    b.read_script.push_back(ReadStep {
        result: Err(PcmReadError::Inactive),
        advance_ns: PERIOD_NS_48K_256,
        set_active_after_read: Some(false),
        set_stop_after_read: false,
        set_sleep_count: None,
    });
    b.wait_script
        .push_back((WaitOutcome::Wakeup, true, 50_000_000));
    for _ in 0..4 {
        b.read_script.push_back(ReadStep {
            result: Err(PcmReadError::Timeout),
            advance_ns: 20_000_000,
            set_active_after_read: None,
            set_stop_after_read: false,
            set_sleep_count: None,
        });
    }
    run_signal_path_service(&profile, &mut b).expect("R3: cleared stalls must not exit Err");

    // 2. 10 consecutive system sleeps (sleep_count incrementing on Suspended) must NOT hit MAX_CONSECUTIVE_XRUNS (5)!
    let mut b_sleep = FakeSignalPathBackend::new(true);
    for s in 1..=10_u32 {
        b_sleep.read_script.push_back(ReadStep {
            result: Err(PcmReadError::Suspended),
            advance_ns: PERIOD_NS_48K_256,
            set_active_after_read: None,
            set_stop_after_read: false,
            set_sleep_count: Some(s),
        });
    }
    let stats = run_signal_path_service(&profile, &mut b_sleep)
        .expect("R3: system sleeps must not trip consecutive stall limit");
    assert_eq!(stats.sleep_releases, 10);
}

// R8: Repeated route refusal waits 1 s stop-responsively; rate-shift cache only updates on Ok.
#[test]
fn test_r8_route_refusal_throttles_1s_and_rate_shift_cache_preserves_on_err() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // 1. Repeated RouteMoved exhausts retries and sleeps 1000 ms (stop-responsive).
    let mut b = FakeSignalPathBackend::new(true);
    for i in 0..4 {
        b.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
    }
    for _ in 0..10 {
        b.next_grant_results
            .push_back(Err(LeaseWriteError::RouteMoved));
    }
    b.stop_on_sleep_count = Some(2);
    let stats = run_signal_path_service(&profile, &mut b).expect("R8 route throttle clean stop");
    assert_eq!(stats.grants, 0);
    assert_eq!(
        b.ops.iter().filter(|o| o.as_str() == "sleep_1000ms").count(),
        2,
        "R8 FAIL: expected 1 s sleep on each refused grant attempt: {:?}",
        b.ops
    );

    // 2. If set_rate_shift_ppm(0) fails on release, cache must NOT lie that it is 0 (retries on next trim).
    let mut b2 = FakeSignalPathBackend::new(true);
    b2.hw_status = HwPlaybackStatus {
        is_running: true,
        delay_frames: 1500, // requests -200 ppm
    };
    b2.fail_rate_shift_zero_once = true;
    b2.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b2.push_audio(full_scale_block(n, 256), 210_000_000); // triggers -200 ppm trim
    // Trigger release via timeout (set_rate_shift_ppm(0) fails once here -> cache stays at -200!)
    b2.read_script.push_back(ReadStep {
        result: Err(PcmReadError::Timeout),
        advance_ns: 20_000_000,
        set_active_after_read: None,
        set_stop_after_read: false,
        set_sleep_count: None,
    });
    // Next grant: hw_delay is now centered (1024 -> wants 0 ppm). Because cache did NOT lie,
    // engine MUST write 0 ppm at the next drift trim!
    b2.push_audio(full_scale_block(n, 512), PERIOD_NS_48K_256);
    b2.read_script.push_back(ReadStep {
        result: Ok(full_scale_block(n, 768)),
        advance_ns: 210_000_000,
        set_active_after_read: None,
        set_stop_after_read: false,
        set_sleep_count: None,
    });
    b2.hw_status = HwPlaybackStatus {
        is_running: true,
        delay_frames: 1500,
    };
    // Actually test directly: after failed reset, final teardown retries set_rate_shift_ppm(0)!
    let _ = run_signal_path_service(&profile, &mut b2).expect("rate shift cache run ok");
    let zero_calls = b2.rate_shifts.iter().filter(|&&p| p == 0).count();
    assert!(
        zero_calls >= 3,
        "R8 FAIL: expected startup(0) + failed release(0) + retry(0), got {:?}",
        b2.rate_shifts
    );
}

// R10: SIGTERM interrupting an ioctl returns Ok when teardown is clean, Err if revoke fails.
#[test]
fn test_r10_sigterm_during_ioctl_exits_ok_when_teardown_clean() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // Clean teardown -> Ok!
    let mut b_ok = FakeSignalPathBackend::new(true);
    b_ok.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b_ok.fail_is_active_after_reads = Some(1);
    let stats = run_signal_path_service(&profile, &mut b_ok)
        .expect("R10 FAIL: clean SIGTERM mid-ioctl must return Ok");
    assert_eq!(stats.grants, 0);
    assert!(!b_ok.lease_held && !b_ok.hw_prepared);

    // Failed revoke during teardown -> still Err!
    let mut b_err = FakeSignalPathBackend::new(true);
    b_err.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b_err.push_audio(full_scale_block(n, 256), PERIOD_NS_48K_256);
    b_err.fail_is_active_after_reads = Some(2);
    b_err.fail_revoke = true;
    let err = run_signal_path_service(&profile, &mut b_err)
        .expect_err("R10: failed revoke on SIGTERM must still return Err");
    assert!(err.contains("teardown revoke failed"), "got: {err}");
}

// Follow-up 3: 5 consecutive stale blocks at pre-grant, prefill, or pre-write exit Err.
#[test]
fn test_consecutive_stale_blocks_exit_err() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    for (label, point) in [
        ("pre-grant", JumpAfter::Read),
        ("prefill", JumpAfter::Grant),
        ("pre-write", JumpAfter::Prefill(3)),
    ] {
        let mut b = FreshnessProbeBackend::new(1, point, 30_000_000);
        b.jump_every_read = true;
        for i in 0..10 {
            b.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
        }
        let err = run_signal_path_service(&profile, &mut b)
            .expect_err(&format!("5 consecutive stale blocks ({label}) must exit Err"));
        assert!(
            err.contains("consecutive audio stalls") && err.contains("stale block"),
            "{label}: unexpected err: {err}"
        );
        assert_eq!(
            b.reads_completed, MAX_CONSECUTIVE_XRUNS as usize,
            "{label}: must stop at exact MAX_CONSECUTIVE_XRUNS"
        );
        assert!(!b.lease_held && !b.hw_prepared);
    }
}

// Follow-up 4: PcmWriteError::TimedOut counts as a stall (exits Err after 5);
// LeaseWriteError::Interrupted during acquire_new_grant explicitly revokes lease (write 0).
#[test]
fn test_hw_write_timeout_stall_count_and_interrupted_grant_revokes() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // 1. 5 consecutive PcmWriteError::TimedOut exit Err (bounded stall limit).
    let mut b_to = FakeSignalPathBackend::new(true);
    for i in 0..(MAX_CONSECUTIVE_XRUNS as usize + 2) {
        b_to.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
        for _ in 0..4 {
            b_to.next_hw_write_results.push_back(Ok(())); // zero prefill
        }
        b_to.next_hw_write_results
            .push_back(Err(PcmWriteError::TimedOut));
    }
    let err = run_signal_path_service(&profile, &mut b_to)
        .expect_err("5 consecutive hw write timeouts must exit Err");
    assert!(
        err.contains("consecutive") && err.contains("timed out"),
        "unexpected err: {err}"
    );
    assert!(!b_to.lease_held && !b_to.hw_prepared);

    // 2. LeaseWriteError::Interrupted on initial grant explicitly calls revoke_lease() before drop_hw.
    let mut b_int = FakeSignalPathBackend::new(true);
    b_int.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b_int
        .next_grant_results
        .push_back(Err(LeaseWriteError::Interrupted));
    let _ = run_signal_path_service(&profile, &mut b_int).expect("interrupted grant ok");
    let grant_pos = b_int.ops.iter().position(|o| o == "lease:100").unwrap();
    let revoke_after = b_int.ops[grant_pos..]
        .iter()
        .position(|o| o == "lease:0")
        .expect("Interrupted initial grant must call revoke_lease()");
    let drop_after = b_int.ops[grant_pos..]
        .iter()
        .position(|o| o == "drop_hw")
        .expect("Interrupted initial grant must drop hw_pcm");
    assert!(
        revoke_after < drop_after,
        "revoke must precede drop_hw after Interrupted grant: {:?}",
        &b_int.ops[grant_pos..]
    );
    assert!(!b_int.lease_held && !b_int.hw_prepared);
}

// Section A2: Failed revoke keeps st.granted=true so outer teardown retries revoking and cannot
// turn a failed revoke into Ok on stop; uncertain Io error during acquire_new_grant revokes too.
#[test]
fn test_a2_failed_revoke_keeps_granted_and_retries_and_never_exits_ok() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // (a) Clean stop where revoke fails: st.granted stays true so outer teardown retries revoke
    // and returns Err (never Ok despite stop_requested() == true).
    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b.stop_after_hw_writes = Some(5); // stop right after block #1 while granted
    b.fail_revoke_always_after_grant = true;
    let err = run_signal_path_service(&profile, &mut b)
        .expect_err("A2 FAIL: clean stop after failed revoke must NEVER return Ok");
    assert!(err.contains("teardown revoke failed"), "got: {err}");
    let revokes_after_grant = b.ops[b.ops.iter().position(|o| o == "lease:100").unwrap()..]
        .iter()
        .filter(|o| o.as_str() == "lease:0")
        .count();
    assert!(
        revokes_after_grant >= 2,
        "A2 FAIL: outer teardown must retry revoke when earlier revoke failed (got {revokes_after_grant}): {:?}",
        b.ops
    );

    // (b) Initial grant fails with Io after positive write attempt -> st.granted was already true,
    // so outer teardown invokes revoke_lease() uniformly.
    let mut b_io = FakeSignalPathBackend::new(true);
    b_io.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b_io.next_grant_results
        .push_back(Err(LeaseWriteError::Io("uncertain EIO".into())));
    let err_io = run_signal_path_service(&profile, &mut b_io).unwrap_err();
    assert!(err_io.contains("uncertain EIO"), "got: {err_io}");
    let gpos = b_io.ops.iter().position(|o| o == "lease:100").unwrap();
    assert!(
        b_io.ops[gpos..].iter().any(|o| o == "lease:0"),
        "A2 FAIL: Io error during acquire_new_grant must still invoke revoke_lease(): {:?}",
        &b_io.ops[gpos..]
    );
}

// Section A3: Clock jump right before write_hw_period triggers block_deadline_ns inside
// write_hw_period (returning TimedOut with zero audio samples written, revoking & dropping).
#[test]
fn test_a3_write_hw_period_enforces_block_deadline_on_pre_write_pause() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b.jump_on_audio_write_ns = Some(26_000_000); // pause hits right as write_hw_period starts
    let stats = run_signal_path_service(&profile, &mut b).expect("single expired write handled");
    assert_eq!(stats.underrun_count, 1);
    assert!(
        b.ops.iter().any(|o| o == "write_hw_expired"),
        "A3 FAIL: write_hw_period must reject expired block: {:?}",
        b.ops
    );
    assert!(
        b.written_blocks.iter().all(|blk| blk.iter().all(|&s| s == 0)),
        "A3 FAIL: expired audio block must NEVER be written to hw_pcm"
    );
    assert!(!b.lease_held && !b.hw_prepared);
}

// Section A4: Renewal failures (not-running/empty status and RouteMoved) count as stalls and exit
// Err after 5; 4 healthy writes (< STEADY_STEPS_TO_CLEAR_XRUN = 12) do NOT clear the stall count.
#[test]
fn test_a4_renewal_stalls_exit_err_and_four_writes_do_not_clear_stalls() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // (a) 5 consecutive renewal refusals from empty hw_playback_status (delay == 0) exit Err.
    let mut b_empty = FakeSignalPathBackend::new(true);
    b_empty.hw_status = HwPlaybackStatus {
        is_running: true,
        delay_frames: 0,
    };
    for cycle in 0..7 {
        b_empty.push_audio(full_scale_block(n, cycle * 512), PERIOD_NS_48K_256);
        b_empty.push_audio(full_scale_block(n, cycle * 512 + 256), 35_000_000);
    }
    let err_empty = run_signal_path_service(&profile, &mut b_empty)
        .expect_err("A4 FAIL: 5 consecutive empty-status renewal failures must exit Err");
    assert!(err_empty.contains("consecutive audio stalls"), "got: {err_empty}");

    // (b) 5 consecutive RouteMoved renewal failures exit Err.
    let mut b_rm = FakeSignalPathBackend::new(true);
    for cycle in 0..7 {
        b_rm.push_audio(full_scale_block(n, cycle * 512), PERIOD_NS_48K_256);
        b_rm.push_audio(full_scale_block(n, cycle * 512 + 256), 35_000_000);
        b_rm.next_grant_results.push_back(Ok(())); // initial grant
        b_rm.next_grant_results
            .push_back(Err(LeaseWriteError::RouteMoved)); // renewal fails
    }
    let err_rm = run_signal_path_service(&profile, &mut b_rm)
        .expect_err("A4 FAIL: 5 consecutive RouteMoved renewal failures must exit Err");
    assert!(err_rm.contains("consecutive audio stalls"), "got: {err_rm}");

    // (c) 4 healthy writes (< 12) between stalls do NOT reset the stall counter!
    assert_eq!(STEADY_STEPS_TO_CLEAR_XRUN, 12);
    let mut b_no_clear = FakeSignalPathBackend::new(true);
    // 4 consecutive underruns (stall count = 4)
    for i in 0..4 {
        b_no_clear.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
        for _ in 0..4 {
            b_no_clear.next_hw_write_results.push_back(Ok(())); // prefill
        }
        b_no_clear
            .next_hw_write_results
            .push_back(Err(PcmWriteError::Underrun));
    }
    // 4 healthy writes (less than 12 -> MUST NOT clear stall count!)
    for i in 4..8 {
        b_no_clear.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
    }
    for _ in 0..(4 + 4) {
        b_no_clear.next_hw_write_results.push_back(Ok(())); // 4 prefill + 4 audio writes
    }
    // 1 more underrun -> stall count reaches 5 -> MUST exit Err!
    b_no_clear.push_audio(full_scale_block(n, 8 * 256), PERIOD_NS_48K_256);
    b_no_clear
        .next_hw_write_results
        .push_back(Err(PcmWriteError::Underrun));
    let err_nc = run_signal_path_service(&profile, &mut b_no_clear)
        .expect_err("A4 FAIL: 4 healthy writes (< 12) must NOT clear stall counter");
    assert!(err_nc.contains("consecutive audio stalls"), "got: {err_nc}");

    // Conversely, 12 healthy writes DO clear the stall counter!
    let mut b_clear = FakeSignalPathBackend::new(true);
    for i in 0..4 {
        b_clear.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
        for _ in 0..4 {
            b_clear.next_hw_write_results.push_back(Ok(()));
        }
        b_clear
            .next_hw_write_results
            .push_back(Err(PcmWriteError::Underrun));
    }
    for i in 4..(4 + STEADY_STEPS_TO_CLEAR_XRUN as usize) {
        b_clear.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
    }
    for _ in 0..(4 + STEADY_STEPS_TO_CLEAR_XRUN as usize) {
        b_clear.next_hw_write_results.push_back(Ok(()));
    }
    b_clear.push_audio(full_scale_block(n, 20 * 256), PERIOD_NS_48K_256);
    b_clear
        .next_hw_write_results
        .push_back(Err(PcmWriteError::Underrun));
    run_signal_path_service(&profile, &mut b_clear)
        .expect("A4: 12 healthy writes must clear stall counter");
}

// Section A5: Single RouteMoved on initial grant waits 1 s with ZERO immediate retry burst.
#[test]
fn test_a5_single_route_refusal_waits_1s_without_immediate_retries() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b.next_grant_results
        .push_back(Err(LeaseWriteError::RouteMoved));
    b.stop_on_sleep_count = Some(1);

    let stats = run_signal_path_service(&profile, &mut b).expect("A5 single refusal clean stop");
    assert_eq!(stats.grants, 0);
    assert_eq!(
        b.ops.iter().filter(|o| o.as_str() == "lease:100").count(),
        1,
        "A5 FAIL: must make exactly ONE grant attempt before 1 s wait, got: {:?}",
        b.ops
    );
    assert_eq!(
        b.ops.iter().filter(|o| o.as_str() == "sleep_1000ms").count(),
        1,
        "A5 FAIL: must wait 1 s after single RouteMoved, got: {:?}",
        b.ops
    );
}

// Post-first-grant volume check failure (returned as LeaseWriteError::Io by backend) must
// immediately revoke lease, drop hw_pcm, play ZERO audio blocks, and exit Err.
#[test]
fn test_post_first_grant_volume_mismatch_revokes_and_exits_err() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    let mut b = FakeSignalPathBackend::new(true);
    b.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b.next_grant_results.push_back(Err(LeaseWriteError::Io(
        "post-grant volume 'Left Speaker Playback Volume'[0] value 0 != expected 201".into(),
    )));

    let err = run_signal_path_service(&profile, &mut b)
        .expect_err("post-grant volume mismatch must exit Err");
    assert!(err.contains("201"), "unexpected err: {err}");
    assert!(
        b.written_blocks.is_empty(),
        "must write ZERO samples when post-grant volume check fails"
    );
    let gpos = b.ops.iter().position(|o| o == "lease:100").unwrap();
    assert!(
        b.ops[gpos..].iter().any(|o| o == "lease:0"),
        "must revoke lease after post-grant volume mismatch: {:?}",
        &b.ops[gpos..]
    );
    assert!(!b.lease_held && !b.hw_prepared);
}

// Drop errors during release_lease_and_drop (hw playback OR loopback capture) must propagate
// and exit the service Err rather than continuing to a next grant over un-dropped frames.
#[test]
fn test_drop_failure_on_release_propagates_err_and_prevents_next_grant() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // 1. Hardware playback drop fails after an underrun release -> service exits Err, never re-grants.
    let mut b_hw = FakeSignalPathBackend::new(true);
    b_hw.fail_drop_hw_after_grant = true;
    b_hw.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b_hw.push_audio(full_scale_block(n, 256), PERIOD_NS_48K_256);
    b_hw.push_audio(full_scale_block(n, 512), PERIOD_NS_48K_256);
    // 4 prefill zeros + 1st block ok, 2nd block hits Underrun triggering release_lease_and_drop.
    for _ in 0..5 {
        b_hw.next_hw_write_results.push_back(Ok(()));
    }
    b_hw.next_hw_write_results
        .push_back(Err(PcmWriteError::Underrun));

    let err_hw = run_signal_path_service(&profile, &mut b_hw)
        .expect_err("hw playback drop error must exit Err");
    assert!(
        err_hw.contains("injected hw playback drop failure"),
        "unexpected err: {err_hw}"
    );
    assert_eq!(
        b_hw.ops.iter().filter(|o| o.as_str() == "lease:100").count(),
        1,
        "must NOT start a second grant after hw drop failure: {:?}",
        b_hw.ops
    );
    assert!(!b_hw.lease_held);

    // 2. Loopback capture drop fails on overrun release -> service exits Err, never re-grants.
    let mut b_cap = FakeSignalPathBackend::new(true);
    b_cap.fail_drop_capture = true;
    b_cap.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b_cap.read_script.push_back(ReadStep {
        result: Err(PcmReadError::Overrun),
        advance_ns: PERIOD_NS_48K_256,
        set_active_after_read: None,
        set_stop_after_read: false,
        set_sleep_count: None,
    });
    b_cap.push_audio(full_scale_block(n, 256), PERIOD_NS_48K_256);

    let err_cap = run_signal_path_service(&profile, &mut b_cap)
        .expect_err("loopback capture drop error must exit Err");
    assert!(
        err_cap.contains("injected loopback capture drop failure"),
        "unexpected err: {err_cap}"
    );
    assert_eq!(
        b_cap
            .ops
            .iter()
            .filter(|o| o.as_str() == "lease:100")
            .count(),
        1,
        "must NOT start a second grant after capture drop failure: {:?}",
        b_cap.ops
    );
    assert!(!b_cap.lease_held);
}

fn j313_stage2a_optin_profile() -> SignalPathProfile {
    let mut p = j313_test_profile();
    p.limiter.protection = Some(ProtectionConfig {
        excursion_hp_hz: 150,
        rms_ceiling_cdb: -3300,
        thermal_tau_ms: 3_000,
        lookahead_frames: 96,
        lookahead_release_ms: 60,
        verifier_headroom_cdb: 50,
        sub_hp_ceiling_cdb: -3700,
    });
    p
}

// Stage 2a Requirement 2: Oldest-frame 25 ms freshness rejection & lookahead zero-replay
// on stall/release/re-prepare inside the real signal-path engine.
#[test]
fn test_stage2a_oldest_frame_freshness_rejection_and_lookahead_zero_replay() {
    let profile = j313_stage2a_optin_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // (a) Block #1 captured at t1 fills the 96-frame lookahead buffer with t1 frames.
    //     Then a 26 ms stall happens BEFORE block #2 arrives at t2 = t1 + 26 ms.
    //     Even though t2 itself is 0 ms old, oldest_frame_t_capture_ns == t1 (26 ms > 25 ms),
    //     so the engine MUST reject block #2, revoke lease, drop capture, and ZERO lookahead!
    //     Then block #3 (pure silence) after recovery must emit ZERO samples from block #1/#2!
    let mut b = FakeSignalPathBackend::new(true);
    let loud_sq: Vec<i32> = (0..n)
        .map(|i| if ((i / 2) / 4).is_multiple_of(2) { i32::MAX } else { -i32::MAX })
        .collect();
    b.push_audio(loud_sq.clone(), PERIOD_NS_48K_256); // block #1 (granted & written)
    b.push_audio(loud_sq.clone(), 26_000_000);        // block #2 (oldest frame from block #1 is 26 ms old!)
    b.push_audio(silent_block(n), PERIOD_NS_48K_256); // block #3 (silence after release: ungranted silence skipped)
    b.push_audio(loud_sq.clone(), PERIOD_NS_48K_256); // block #4 (fresh grant after stall: first 96 frames MUST be 0!)

    let stats = run_signal_path_service(&profile, &mut b).expect("clean run");
    // Only 2 audio blocks written (block #1 and block #4); block #2 was rejected stale!
    // Each grant writes 4 prefill zero periods + 1 audio period (10 total written_blocks).
    assert_eq!(stats.grants, 2, "expected revoke on stale oldest frame then fresh re-grant");
    assert_eq!(
        b.ops.iter().filter(|o| o.as_str() == "write_hw").count(),
        2,
        "stale block #2 carrying 26 ms old lookahead frames must NEVER be written to hw_pcm"
    );
    assert_eq!(b.written_blocks.len(), 10);
    // Block #4 (last written block, index 9) starts fresh after reset -> first 96 frames MUST be 0!
    assert!(
        b.written_blocks[9][..96 * 2].iter().all(|&s| s == 0),
        "zero-replay violation: pre-stall lookahead frames leaked into post-stall block #4!"
    );

    // (b) Explicit loopback Overrun stall after loud block #1 zeroes lookahead buffer:
    //     when block #2 (pure impulse at frame 200, zeros before) starts after recovery,
    //     the first 96 frames MUST be exact digital zeros (zero replay of block #1!).
    let mut b_ov = FakeSignalPathBackend::new(true);
    b_ov.push_audio(loud_sq, PERIOD_NS_48K_256);
    b_ov.read_script.push_back(ReadStep {
        result: Err(PcmReadError::Overrun),
        advance_ns: PERIOD_NS_48K_256,
        set_active_after_read: None,
        set_stop_after_read: false,
        set_sleep_count: None,
    });
    let mut late_impulse = vec![0_i32; n];
    late_impulse[200 * 2] = i32::MAX;
    late_impulse[200 * 2 + 1] = i32::MAX;
    b_ov.push_audio(late_impulse, PERIOD_NS_48K_256);

    let stats_ov = run_signal_path_service(&profile, &mut b_ov).expect("overrun recovery ok");
    assert_eq!(stats_ov.grants, 2);
    assert_eq!(
        b_ov.ops.iter().filter(|o| o.as_str() == "write_hw").count(),
        2
    );
    assert_eq!(b_ov.written_blocks.len(), 10);
    assert!(
        b_ov.written_blocks[9][..96 * 2].iter().all(|&s| s == 0),
        "zero-replay violation after Overrun: block #1 lookahead tail emerged in block #2!"
    );
}

// Stage 2a Requirement 1: Persistent thermal state survives 500 ms silence release inside engine.
#[test]
fn test_stage2a_persistent_thermal_bounds_across_silence_release_in_engine() {
    let profile = j313_stage2a_optin_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;
    let loud_sq: Vec<i32> = (0..n)
        .map(|i| if ((i / 2) / 4).is_multiple_of(2) { i32::MAX } else { -i32::MAX })
        .collect();

    let mut b = FakeSignalPathBackend::new(true);
    // Burst 1 (50 blocks = ~267 ms) -> silence until lookahead tail flushes + 500 ms release (105 blocks) -> Burst 2 (200 blocks = ~1.07 s)
    for _ in 0..50 {
        b.push_audio(loud_sq.clone(), PERIOD_NS_48K_256);
    }
    for _ in 0..105 {
        b.push_audio(silent_block(n), PERIOD_NS_48K_256);
    }
    for _ in 0..200 {
        b.push_audio(loud_sq.clone(), PERIOD_NS_48K_256);
    }

    let stats = run_signal_path_service(&profile, &mut b).expect("Stage 2a burst-silence-burst ok");
    assert_eq!(stats.silence_releases, 1);
    assert_eq!(stats.grants, 2);
    // Verify EVERY written block satisfies -30.00 dBFS peak, continuous thermal energy stays
    // strictly <= -33.00 dBFS across the entire run, and Burst 2 settles <= -33.00 dBFS RMS!
    let hard_max = max_sample_for_cdb(-3000);
    let alpha = 1.0 - (-1.0 / (3.0 * 48_000.0_f64)).exp();
    let cap_e = 10.0_f64.powf(-33.0 / 10.0);
    let mut indep_e = 10.0_f64.powf(-33.5 / 10.0);
    for blk in &b.written_blocks {
        assert!(blk.iter().all(|&s| s.unsigned_abs() <= hard_max));
        for f in blk.as_chunks::<2>().0 {
            let s = f64::from(f[0]) / f64::from(i32::MAX);
            indep_e = (1.0 - alpha) * indep_e + alpha * s * s;
            assert!(
                indep_e <= cap_e,
                "continuous thermal energy exceeded -33.00 dBFS cap across burst-silence-burst"
            );
        }
    }
    let burst2_settled_start = b.written_blocks.len() - 100;
    let mut sum_sq_l = 0.0_f64;
    let mut cnt = 0_usize;
    for blk in &b.written_blocks[burst2_settled_start..] {
        for f in blk.as_chunks::<2>().0 {
            let s = f64::from(f[0]) / f64::from(i32::MAX);
            sum_sq_l += s * s;
            cnt += 1;
        }
    }
    let burst2_rms_db = 10.0 * (sum_sq_l / cnt as f64).log10();
    assert!(
        burst2_rms_db <= -33.0,
        "Burst 2 after 500 ms silence release exceeded -33.00 dBFS RMS cap: {burst2_rms_db:.2} dBFS"
    );
}

#[test]
fn test_round1_backward_clock_fails_closed_and_repeated_etimedout_exits_err() {
    let profile = j313_test_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;

    // 1. Engine #3 (red-before-fix): backward CLOCK_BOOTTIME jump right at the renewal check
    //    (now_after < last_boottime_ns) must fail closed (revoke lease & drop hw PCM), NOT
    //    silently saturate to 0 and keep the lease held!
    let mut b_back = FakeSignalPathBackend::new(true);
    // Block 1: t_capture(1), now(2), now_grant(3), 4*now_pre(4..7), now_wr(8), now_after(9)
    // Block 2 (35 ms later, renewal due!): t_capture(10), now(11), now_wr(12), now_after(13)
    b_back.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b_back.push_audio(full_scale_block(n, 256), 35_000_000);
    b_back.backward_on_boottime_call = Some((13, 50_000_000)); // jump 50 ms backward at now_after!
    let stats_back = run_signal_path_service(&profile, &mut b_back).expect("single backward clock handled");
    assert_eq!(stats_back.renewals, 0, "backward clock must never renew");
    // After block 2's write_hw, engine must have immediately revoked lease (lease:0) and dropped capture (drop_lb)
    // BEFORE reading the next step (which triggers stop/teardown).
    let second_write_pos = b_back
        .ops
        .iter()
        .enumerate()
        .filter(|(_, o)| o.as_str() == "write_hw")
        .nth(1)
        .map(|(idx, _)| idx)
        .expect("expected 2 write_hw calls");
    assert!(
        b_back.ops[second_write_pos..].iter().any(|o| o == "lease:0")
            && b_back.ops[second_write_pos..].iter().any(|o| o == "drop_lb"),
        "Engine #3 FAIL: backward clock at now_after must immediately release lease and drop capture: {:?}",
        &b_back.ops[second_write_pos..]
    );
    // And verify 2 revokes total? Startup(1) + backward-clock immediate release(1) = 2 (teardown sees granted=false).
    // If backward clock was ignored, release only happened at teardown (after read_script ended),
    // which we detect by adding a 3rd audio block and asserting a fresh grant (grants == 2)!
    let mut b_back2 = FakeSignalPathBackend::new(true);
    b_back2.push_audio(full_scale_block(n, 0), PERIOD_NS_48K_256);
    b_back2.push_audio(full_scale_block(n, 256), 35_000_000);
    b_back2.push_audio(full_scale_block(n, 512), PERIOD_NS_48K_256);
    b_back2.backward_on_boottime_call = Some((13, 50_000_000));
    let stats_back2 = run_signal_path_service(&profile, &mut b_back2).expect("recovery ok");
    assert_eq!(
        stats_back2.grants, 2,
        "Engine #3 FAIL: backward clock at renewal must release lease so block 3 requires a fresh grant (got grants={})",
        stats_back2.grants
    );

    // 2. Engine #4 (red-before-fix): 5 consecutive LeaseWriteError::TimedOut on initial grant
    //    must exit Err (no tight spin-loop!).
    let mut b_to_init = FakeSignalPathBackend::new(true);
    for i in 0..(MAX_CONSECUTIVE_XRUNS as usize + 2) {
        b_to_init.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
        b_to_init
            .next_grant_results
            .push_back(Err(LeaseWriteError::TimedOut));
    }
    let err_init = run_signal_path_service(&profile, &mut b_to_init)
        .expect_err("Engine #4 FAIL: 5 consecutive initial -ETIMEDOUT must exit Err");
    assert!(
        err_init.contains("consecutive audio stalls") && err_init.contains("-ETIMEDOUT"),
        "unexpected err: {err_init}"
    );

    // 3. Engine #4 (red-before-fix): 5 consecutive LeaseWriteError::TimedOut on renewal
    //    must exit Err!
    let mut b_to_ren = FakeSignalPathBackend::new(true);
    for cycle in 0..(MAX_CONSECUTIVE_XRUNS as usize + 2) {
        b_to_ren.push_audio(full_scale_block(n, cycle * 512), PERIOD_NS_48K_256);
        b_to_ren.push_audio(full_scale_block(n, cycle * 512 + 256), 35_000_000);
        b_to_ren.next_grant_results.push_back(Ok(())); // initial grant
        b_to_ren
            .next_grant_results
            .push_back(Err(LeaseWriteError::TimedOut)); // renewal timeout
    }
    let err_ren = run_signal_path_service(&profile, &mut b_to_ren)
        .expect_err("Engine #4 FAIL: 5 consecutive renewal -ETIMEDOUT must exit Err");
    assert!(
        err_ren.contains("consecutive audio stalls") && err_ren.contains("-ETIMEDOUT"),
        "unexpected err: {err_ren}"
    );
}

#[test]
fn test_round1_pipewire_512f_burst_delivery_with_stage2a_lookahead_and_engine_hardening() {
    let profile = j313_stage2a_optin_profile();
    let n = profile.limiter.period_frames * profile.limiter.channels;
    let loud_sq: Vec<i32> = (0..n)
        .map(|i| {
            if ((i / 2) / 4).is_multiple_of(2) {
                i32::MAX
            } else {
                -i32::MAX
            }
        })
        .collect();

    // 1. PipeWire 512-frame quantum burst delivery (2 periods per 10.67 ms quantum:
    //    [10_566_666 ns, 100_000 ns]) with Stage 2a 96-frame lookahead in the real engine:
    //    zero stalls, single grant, multiple clean renewals, zero thermal/peak violations.
    let mut b_512 = FakeSignalPathBackend::new(true);
    b_512.hw_status = HwPlaybackStatus {
        is_running: true,
        delay_frames: 1024,
    };
    let dts_512 = [10_566_666_u64, 100_000_u64];
    for blk in 0..300_usize {
        b_512.push_audio(loud_sq.clone(), dts_512[blk % 2]);
    }
    let stats_512 = run_signal_path_service(&profile, &mut b_512)
        .expect("PipeWire 512-frame burst delivery with Stage 2a must run cleanly");
    assert_eq!(stats_512.grants, 1, "expected 1 uninterrupted grant under 512f bursts");
    assert!(stats_512.renewals >= 40, "expected steady renewals, got {}", stats_512.renewals);
    assert_eq!(stats_512.underrun_count, 0);
    assert_eq!(stats_512.blocks_processed, 300);

    // 2. Also verify 3-period PipeWire bursts [15.8 ms, 0.1 ms, 0.1 ms] inside the real engine
    //    (H1 + Stage 2a lookahead oldest_frame_t_capture <= 25 ms stays fresh!).
    let mut b_768 = FakeSignalPathBackend::new(true);
    b_768.hw_status = HwPlaybackStatus {
        is_running: true,
        delay_frames: 1024,
    };
    let dts_768 = [15_800_000_u64, 100_000_u64, 100_000_u64];
    for blk in 0..300_usize {
        b_768.push_audio(loud_sq.clone(), dts_768[blk % 3]);
    }
    let stats_768 = run_signal_path_service(&profile, &mut b_768)
        .expect("3-period burst delivery with Stage 2a must run cleanly");
    assert_eq!(stats_768.grants, 1, "expected 1 uninterrupted grant under 3-period bursts");
    assert!(stats_768.renewals >= 40);

    // 3. Engine #8: 11 healthy writes followed by a 12th write whose renewal FAILS must NOT
    //    clear consecutive_xruns (because record_healthy_step runs AFTER renewal succeeds!).
    let plain_profile = j313_test_profile();
    let mut b_h8 = FakeSignalPathBackend::new(true);
    // 4 initial underruns -> consecutive_xruns = 4.
    for i in 0..4 {
        b_h8.push_audio(full_scale_block(n, i * 256), PERIOD_NS_48K_256);
        for _ in 0..4 {
            b_h8.next_hw_write_results.push_back(Ok(())); // prefill
        }
        b_h8.next_hw_write_results
            .push_back(Err(PcmWriteError::Underrun));
    }
    // Now 11 healthy writes (< 12 -> stalls stay at 4) with small dt (no renewal yet: 10 * 2 ms = 20 ms < 30 ms),
    // then 12th write crosses refresh_interval_ms (35 ms) AND its renewal hits RouteMoved!
    // If record_healthy_step ran BEFORE renewal, step 12 would clear consecutive_xruns to 0 and
    // RouteMoved would only set it to 1 (returning Ok). Because record_healthy_step runs AFTER
    // renewal, RouteMoved increments 4 -> 5 and MUST exit Err!
    for i in 0..11 {
        b_h8.push_audio(full_scale_block(n, (4 + i) * 256), 2_000_000);
    }
    b_h8.push_audio(full_scale_block(n, 15 * 256), 15_000_000); // total 35 ms -> renewal due!
    b_h8.next_grant_results.push_back(Ok(())); // grant 1 (underrun 1)
    b_h8.next_grant_results.push_back(Ok(())); // grant 2 (underrun 2)
    b_h8.next_grant_results.push_back(Ok(())); // grant 3 (underrun 3)
    b_h8.next_grant_results.push_back(Ok(())); // grant 4 (underrun 4)
    b_h8.next_grant_results.push_back(Ok(())); // grant 5 (11 healthy writes)
    b_h8.next_grant_results
        .push_back(Err(LeaseWriteError::RouteMoved)); // renewal fails on step 12!
    let err_h8 = run_signal_path_service(&plain_profile, &mut b_h8)
        .expect_err("Engine #8 FAIL: failed renewal on step 12 must NOT clear stall counter");
    assert!(
        err_h8.contains("consecutive audio stalls"),
        "unexpected err: {err_h8}"
    );
}

// =========================================================================
// Stage 2b Closed-Loop IV-Sense Engine Tests (T2921)
// =========================================================================

fn j313_stage2b_optin_profile() -> SignalPathProfile {
    use rouge_audio_dsp::thermal_sense::{SpeakerThermalParams, ThermalSenseConfig};
    let mut p = j313_test_profile();
    p.limiter.protection = Some(ProtectionConfig {
        excursion_hp_hz: 150,
        rms_ceiling_cdb: -3300,
        thermal_tau_ms: 3_000,
        lookahead_frames: 96,
        lookahead_release_ms: 60,
        verifier_headroom_cdb: 50,
        sub_hp_ceiling_cdb: -3700,
    });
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
    p.limiter.thermal_sense = Some(ThermalSenseConfig {
        sense_pcm_device: 2,
        sense_channels: 4,
        max_rms_cdb: -3000,
        t_ambient_c: 50.0,
        t_hysteresis_c: 5.0,
        sense_hp_hz: 400,
        min_sense_current_a: 0.05,
        r_tolerance_margin_c: 8.0,
        r_min_ratio: 0.60,
        r_max_ratio: 2.50,
        expected_v_full_scale_v: 8.92,
        v_match_min_ratio: 0.65,
        v_match_max_ratio: 1.50,
        max_sense_stall_periods: 4,
        speakers: vec![left, right],
    });
    p
}

struct Stage2bMockBackend {
    state_dir: PathBuf,
    stop: bool,
    now_ns: u64,
    lease_held: bool,
    sense_running: bool,
    sense_starts: u32,
    sense_drops: u32,
    grants: u32,
    revokes: u32,
    last_written_block: Vec<i32>,
    queue: VecDeque<(Vec<i32>, u64)>,
    sense_mode: Stage2bSenseMode,
    step: usize,
    pending_sense_periods: u32,
    overrun_steps: Vec<usize>,
    stall_mode: bool,
    desync_burst: bool,
}

#[derive(Clone, Copy)]
enum Stage2bSenseMode {
    Nominal,
    ScaleMismatchHalf,
    ShortedCoil,
}

impl Stage2bMockBackend {
    fn new(state_dir: PathBuf, sense_mode: Stage2bSenseMode) -> Self {
        Self {
            state_dir,
            stop: false,
            now_ns: 1_000_000_000,
            lease_held: false,
            sense_running: false,
            sense_starts: 0,
            sense_drops: 0,
            grants: 0,
            revokes: 0,
            last_written_block: vec![0i32; 512],
            queue: VecDeque::new(),
            sense_mode,
            step: 0,
            pending_sense_periods: 0,
            overrun_steps: Vec::new(),
            stall_mode: false,
            desync_burst: false,
        }
    }
}

impl SignalPathBackend for Stage2bMockBackend {
    fn stop_requested(&self) -> bool {
        self.stop
    }
    fn now_boottime_ns(&self) -> Result<u64, String> {
        Ok(self.now_ns)
    }
    fn is_loopback_active(&mut self) -> Result<bool, String> {
        Ok(!self.queue.is_empty())
    }
    fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
        self.stop = true;
        Ok(WaitOutcome::StopRequested)
    }
    fn sleep_stoppable_ms(&mut self, _ms: u32) -> Result<WaitOutcome, String> {
        self.stop = true;
        Ok(WaitOutcome::StopRequested)
    }
    fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn drop_loopback_capture(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
        let Some((blk, dt)) = self.queue.pop_front() else {
            self.stop = true;
            return Err(PcmReadError::Interrupted);
        };
        self.now_ns += dt;
        buf.copy_from_slice(&blk);
        Ok(())
    }
    fn read_sleep_count(&mut self) -> Result<u32, String> {
        Ok(0)
    }
    fn verify_and_ensure_route(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn grant_or_renew_lease(&mut self, _lease_ms: u32) -> Result<(), LeaseWriteError> {
        self.lease_held = true;
        self.grants += 1;
        Ok(())
    }
    fn revoke_lease(&mut self) -> Result<(), String> {
        self.lease_held = false;
        self.revokes += 1;
        Ok(())
    }
    fn prepare_hw_playback(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn drop_hw_playback(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn write_hw_period(
        &mut self,
        block: &ProcessedBlock<'_>,
        _block_deadline_ns: u64,
    ) -> Result<(), PcmWriteError> {
        self.last_written_block.copy_from_slice(block.samples());
        if self.sense_running {
            self.pending_sense_periods = self
                .pending_sense_periods
                .saturating_add(if self.desync_burst { 6 } else { 1 });
        }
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
    fn has_sense_pcm(&self) -> bool {
        true
    }
    fn prepare_and_start_sense_capture(&mut self) -> Result<(), String> {
        assert!(
            self.lease_held,
            "PRIVACY VIOLATION: sense capture started without held lease!"
        );
        self.sense_running = true;
        self.sense_starts += 1;
        Ok(())
    }
    fn drop_sense_capture(&mut self) -> Result<(), String> {
        self.sense_running = false;
        self.pending_sense_periods = 0;
        self.sense_drops += 1;
        Ok(())
    }
    fn read_sense_period_nonblocking(
        &mut self,
        buf: &mut [i16],
    ) -> Result<rouge_audio_dsp::engine::SenseReadStatus, rouge_audio_dsp::engine::SenseReadError>
    {
        use rouge_audio_dsp::engine::{SenseReadError, SenseReadStatus};
        if self.stall_mode {
            return Ok(SenseReadStatus::WouldBlock);
        }
        if self.pending_sense_periods == 0 {
            return Ok(SenseReadStatus::WouldBlock);
        }
        self.pending_sense_periods -= 1;
        self.step += 1;
        if self.overrun_steps.contains(&self.step) {
            return Err(SenseReadError::Overrun);
        }
        // Synthesize sense samples from last written playback block.
        let inv_fs = 1.0 / f64::from(i32::MAX);
        let (v_mult, i_mult, r_ohm) = match self.sense_mode {
            Stage2bSenseMode::Nominal => (1.0, 1.0, 5.45),
            Stage2bSenseMode::ScaleMismatchHalf => (0.5, 0.5, 5.45), // 6 dB scale error (R_hat unchanged!)
            Stage2bSenseMode::ShortedCoil => (1.0, 1.0, 1.2),        // shorted coil!
        };
        for (f, pb) in self.last_written_block.as_chunks::<2>().0.iter().enumerate() {
            let off = f * 4;
            for ch in 0..2 {
                let v = f64::from(pb[ch]) * inv_fs * 8.92;
                let i = (v / r_ohm) * i_mult;
                let qi = ((i / 3.75) * 32_768.0).round().clamp(-32_768.0, 32_767.0) as i16;
                let qv = (((v * v_mult) / 14.0) * 32_768.0)
                    .round()
                    .clamp(-32_768.0, 32_767.0) as i16;
                buf[off + ch * 2] = qi;
                buf[off + ch * 2 + 1] = qv;
            }
        }
        Ok(SenseReadStatus::Ready)
    }
    fn check_electrical_fault_latch(&self) -> Result<bool, String> {
        rouge_audio_dsp::thermal_sense::check_electrical_fault_latch_in(&self.state_dir)
    }
    fn write_electrical_fault_latch(&mut self, reason_code: &str) -> Result<(), String> {
        rouge_audio_dsp::thermal_sense::write_electrical_fault_latch_in(
            &self.state_dir,
            reason_code,
        )
    }
}

#[test]
fn stage2b_class_a_transient_sense_faults_latch_stage2a_after_three_in_ten_minutes() {
    let profile = j313_stage2b_optin_profile();
    let n = 256 * 2;
    let state_dir = std::env::temp_dir().join(format!(
        "rouge-s2b-eng-classa-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));

    // Inject 3 Class A sense stalls (each > 4 consecutive WouldBlock periods = 5 periods)
    // followed by 30 more loud blocks: after 3rd transient fault, Stage 2b MUST latch
    // permanently at Stage 2a floor (never starting sense capture again!) while music
    // continues cleanly at Stage 2a floor!
    let mut b = Stage2bMockBackend::new(state_dir.clone(), Stage2bSenseMode::Nominal);
    b.stall_mode = true;
    for i in 0..50 {
        b.queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }

    let stats = run_signal_path_service(&profile, &mut b)
        .expect("Class A transient sense faults must recover cleanly at Stage 2a floor");
    assert_eq!(stats.sense_transient_faults, 3);
    assert!(
        stats.sense_latched_to_stage2a,
        "3 transient faults in 10 minutes must latch permanently at Stage 2a floor"
    );
    assert_eq!(
        b.sense_starts, 3,
        "must stop trying to start sense capture once latched to Stage 2a floor"
    );
    // 1 defensive startup drop + 3 matching fault drops = 4 total.
    assert_eq!(b.sense_drops, 4, "startup + every sense start must have a matching drop");
    assert!(!b.sense_running);
    assert!(!b.lease_held);
    assert!(
        !rouge_audio_dsp::thermal_sense::check_electrical_fault_latch_in(&state_dir).unwrap(),
        "Class A transient sense faults must NOT write the permanent electrical-fault boot latch"
    );

    // Also verify sense overrun (-EPIPE) and desync are classified as Class A transient faults.
    let mut b_ovr = Stage2bMockBackend::new(state_dir.clone(), Stage2bSenseMode::Nominal);
    b_ovr.overrun_steps = vec![3];
    for i in 0..20 {
        b_ovr
            .queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }
    let stats_ovr = run_signal_path_service(&profile, &mut b_ovr)
        .expect("single sense overrun must recover cleanly at Stage 2a floor");
    assert_eq!(stats_ovr.sense_transient_faults, 1);
    assert!(!stats_ovr.sense_latched_to_stage2a);

    let mut b_desync = Stage2bMockBackend::new(state_dir.clone(), Stage2bSenseMode::Nominal);
    b_desync.desync_burst = true;
    for i in 0..40 {
        b_desync
            .queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }
    let stats_desync = run_signal_path_service(&profile, &mut b_desync)
        .expect("sense desync bursts must recover and latch Stage 2a after 3 faults");
    assert_eq!(stats_desync.sense_transient_faults, 3);
    assert!(stats_desync.sense_latched_to_stage2a);
    let _ = std::fs::remove_dir_all(&state_dir);
}

#[test]
fn stage2b_class_b_electrical_fault_writes_persistent_boot_latch_and_restart_stays_silent() {
    let profile = j313_stage2b_optin_profile();
    let n = 256 * 2;
    let state_dir = std::env::temp_dir().join(format!(
        "rouge-s2b-eng-classb-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));

    // 1. Run 1: 6 dB sense-voltage vs. playback mismatch (7th fault class!) must revoke lease,
    //    drop sense capture, exit Err, and write `<state_dir>/electrical-fault.latch`.
    let mut b1 = Stage2bMockBackend::new(state_dir.clone(), Stage2bSenseMode::ScaleMismatchHalf);
    for i in 0..80 {
        b1.queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }
    let err = run_signal_path_service(&profile, &mut b1)
        .expect_err("6 dB scale mismatch must fail closed with electrical fault");
    assert!(
        err.contains("sense voltage mismatch"),
        "unexpected error: {err}"
    );
    assert!(!b1.lease_held);
    assert!(!b1.sense_running);
    assert!(
        rouge_audio_dsp::thermal_sense::check_electrical_fault_latch_in(&state_dir).unwrap(),
        "Class B electrical fault must write persistent boot latch file"
    );

    // 2. Run 2 (simulated systemd Restart=on-failure): even with loud audio waiting on loopback,
    //    service MUST detect the latch BEFORE granting any lease, keep speakers muted (0 grants,
    //    0 sense starts), and exit cleanly when stopped!
    let mut b2 = Stage2bMockBackend::new(state_dir.clone(), Stage2bSenseMode::Nominal);
    for i in 0..40 {
        b2.queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }
    let stats2 = run_signal_path_service(&profile, &mut b2)
        .expect("restarted service with boot latch must park silently and exit Ok on stop");
    assert!(stats2.electrical_fault_latched);
    assert_eq!(b2.grants, 0, "latched restart MUST NEVER grant a lease!");
    assert_eq!(
        b2.sense_starts, 0,
        "latched restart MUST NEVER start sense capture!"
    );
    assert!(b2.revokes >= 1, "latched restart must enforce lease revoke=0");
    assert!(!b2.lease_held);
    let _ = std::fs::remove_dir_all(&state_dir);

    // 3. Also verify shorted coil (Class B impedance fault) writes persistent boot latch.
    let state_dir_short = std::env::temp_dir().join(format!(
        "rouge-s2b-eng-short-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut b_short = Stage2bMockBackend::new(state_dir_short.clone(), Stage2bSenseMode::ShortedCoil);
    for i in 0..80 {
        b_short
            .queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }
    let err_short = run_signal_path_service(&profile, &mut b_short)
        .expect_err("shorted coil must fail closed and write boot latch");
    assert!(err_short.contains("impedance out of range"), "unexpected err: {err_short}");
    assert!(
        rouge_audio_dsp::thermal_sense::check_electrical_fault_latch_in(&state_dir_short).unwrap()
    );
    let _ = std::fs::remove_dir_all(&state_dir_short);
}

#[test]
fn stage2b_privacy_invariant_drops_sense_capture_immediately_on_silence_release() {
    let profile = j313_stage2b_optin_profile();
    let n = 256 * 2;
    let state_dir = std::env::temp_dir().join(format!(
        "rouge-s2b-eng-priv-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));

    let mut b = Stage2bMockBackend::new(state_dir.clone(), Stage2bSenseMode::Nominal);
    // 10 loud blocks -> lease granted + sense started; then 140 silent blocks (covering
    // HPF/lookahead tail decay + 94 blocks = 500 ms silence release + trailing silence) ->
    // silence release MUST immediately drop sense capture and keep it dropped while idle!
    for i in 0..10 {
        b.queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }
    for _ in 0..140 {
        b.queue.push_back((silent_block(n), PERIOD_NS_48K_256));
    }

    let stats = run_signal_path_service(&profile, &mut b).expect("clean silence release");
    assert_eq!(stats.silence_releases, 1);
    assert_eq!(b.sense_starts, 1);
    // 1 defensive startup drop + 1 immediate silence-release drop = 2 total.
    assert_eq!(
        b.sense_drops, 2,
        "silence release MUST immediately drop sense capture (privacy invariant)"
    );
    assert!(!b.sense_running);
    let _ = std::fs::remove_dir_all(&state_dir);
}

#[test]
fn r1_failed_latch_write_parks_muted_in_process_and_never_regrants() {
    struct FailLatchBackend {
        inner: Stage2bMockBackend,
        park_waits: u32,
        grants_after_latch_fail: u32,
        latch_failed: bool,
    }
    impl SignalPathBackend for FailLatchBackend {
        fn stop_requested(&self) -> bool {
            self.inner.stop_requested()
        }
        fn now_boottime_ns(&self) -> Result<u64, String> {
            self.inner.now_boottime_ns()
        }
        fn is_loopback_active(&mut self) -> Result<bool, String> {
            self.inner.is_loopback_active()
        }
        fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
            self.inner.wait_for_active_or_stop()
        }
        fn sleep_stoppable_ms(&mut self, _ms: u32) -> Result<WaitOutcome, String> {
            self.park_waits += 1;
            assert!(!self.inner.lease_held, "must stay revoked while parked");
            assert!(!self.inner.sense_running, "must keep sense dropped while parked");
            if self.park_waits >= 2 {
                self.inner.stop = true;
                Ok(WaitOutcome::StopRequested)
            } else {
                Ok(WaitOutcome::Wakeup)
            }
        }
        fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_loopback_capture()
        }
        fn drop_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.drop_loopback_capture()
        }
        fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
            self.inner.read_loopback_period(buf)
        }
        fn read_sleep_count(&mut self) -> Result<u32, String> {
            self.inner.read_sleep_count()
        }
        fn verify_and_ensure_route(&mut self) -> Result<(), String> {
            self.inner.verify_and_ensure_route()
        }
        fn grant_or_renew_lease(&mut self, lease_ms: u32) -> Result<(), LeaseWriteError> {
            if self.latch_failed {
                self.grants_after_latch_fail += 1;
            }
            self.inner.grant_or_renew_lease(lease_ms)
        }
        fn revoke_lease(&mut self) -> Result<(), String> {
            self.inner.revoke_lease()
        }
        fn prepare_hw_playback(&mut self) -> Result<(), String> {
            self.inner.prepare_hw_playback()
        }
        fn drop_hw_playback(&mut self) -> Result<(), String> {
            self.inner.drop_hw_playback()
        }
        fn write_hw_period(
            &mut self,
            block: &ProcessedBlock<'_>,
            block_deadline_ns: u64,
        ) -> Result<(), PcmWriteError> {
            self.inner.write_hw_period(block, block_deadline_ns)
        }
        fn write_hw_zero_period(&mut self, block_deadline_ns: u64) -> Result<(), PcmWriteError> {
            self.inner.write_hw_zero_period(block_deadline_ns)
        }
        fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String> {
            self.inner.hw_playback_status()
        }
        fn set_rate_shift_ppm(&mut self, ppm: i32) -> Result<(), String> {
            self.inner.set_rate_shift_ppm(ppm)
        }
        fn has_sense_pcm(&self) -> bool {
            true
        }
        fn prepare_and_start_sense_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_sense_capture()
        }
        fn drop_sense_capture(&mut self) -> Result<(), String> {
            self.inner.drop_sense_capture()
        }
        fn read_sense_period_nonblocking(
            &mut self,
            buf: &mut [i16],
        ) -> Result<rouge_audio_dsp::engine::SenseReadStatus, rouge_audio_dsp::engine::SenseReadError>
        {
            self.inner.read_sense_period_nonblocking(buf)
        }
        fn check_electrical_fault_latch(&self) -> Result<bool, String> {
            Ok(false)
        }
        fn write_electrical_fault_latch(&mut self, _reason_code: &str) -> Result<(), String> {
            self.latch_failed = true;
            Err("ENOSPC: no space left on /run".into())
        }
    }

    let profile = j313_stage2b_optin_profile();
    let n = 256 * 2;
    let mut b = FailLatchBackend {
        inner: Stage2bMockBackend::new(
            std::env::temp_dir().join("rouge-r1-unused"),
            Stage2bSenseMode::ShortedCoil,
        ),
        park_waits: 0,
        grants_after_latch_fail: 0,
        latch_failed: false,
    };
    for i in 0..80 {
        b.inner
            .queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }

    let err = rouge_audio_dsp::engine::run_signal_path_service_status(&profile, &mut b)
        .expect_err("Class B electrical fault with ENOSPC latch failure must still exit Err");
    assert_eq!(
        err.exit_code,
        rouge_audio_dsp::engine::ELECTRICAL_FAULT_EXIT_CODE,
        "Class B electrical fault must exit with dedicated status code 78 (RestartPreventExitStatus=78)"
    );
    assert!(b.latch_failed);
    assert_eq!(b.grants_after_latch_fail, 0, "must NEVER re-grant after latch write failure");
    assert!(
        b.park_waits >= 2,
        "when latch write fails (ENOSPC), service MUST park silently in-process until stop instead of exiting immediately (park_waits={})",
        b.park_waits
    );
    assert!(
        err.message.contains("holding terminal muted state in-process"),
        "error should distinguish failed disk latch: {}",
        err.message
    );

    // Also verify Class B electrical fault when disk latch write SUCCEEDS exits with status 78
    // and clearly reports "latched to disk"!
    let state_dir_ok = std::env::temp_dir().join(format!(
        "rouge-r1-exit78-ok-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut b_ok = Stage2bMockBackend::new(state_dir_ok.clone(), Stage2bSenseMode::ShortedCoil);
    for i in 0..80 {
        b_ok.queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }
    let err_ok = rouge_audio_dsp::engine::run_signal_path_service_status(&profile, &mut b_ok)
        .expect_err("Class B electrical fault must exit Err with status 78");
    assert_eq!(
        err_ok.exit_code,
        rouge_audio_dsp::engine::ELECTRICAL_FAULT_EXIT_CODE
    );
    assert!(
        err_ok.message.contains("latched to disk"),
        "expected 'latched to disk' in error: {}",
        err_ok.message
    );
    let _ = std::fs::remove_dir_all(&state_dir_ok);
}

#[test]
fn r1_4_period_pipewire_burst_delivery_has_zero_false_class_a_faults() {
    // Wall-clock driven sense mock: sense hardware produces 1 period per 5_333_333 ns
    // of real elapsed boottime while PipeWire delivers 4 playback periods in a burst
    // [21 ms, 0.1 ms, 0.1 ms, 0.1 ms].
    struct BurstSenseBackend {
        inner: Stage2bMockBackend,
        sense_started_ns: u64,
        sense_emitted: u64,
    }
    impl SignalPathBackend for BurstSenseBackend {
        fn stop_requested(&self) -> bool {
            self.inner.stop_requested()
        }
        fn now_boottime_ns(&self) -> Result<u64, String> {
            self.inner.now_boottime_ns()
        }
        fn is_loopback_active(&mut self) -> Result<bool, String> {
            self.inner.is_loopback_active()
        }
        fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
            self.inner.wait_for_active_or_stop()
        }
        fn sleep_stoppable_ms(&mut self, ms: u32) -> Result<WaitOutcome, String> {
            self.inner.sleep_stoppable_ms(ms)
        }
        fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_loopback_capture()
        }
        fn drop_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.drop_loopback_capture()
        }
        fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
            self.inner.read_loopback_period(buf)
        }
        fn read_sleep_count(&mut self) -> Result<u32, String> {
            self.inner.read_sleep_count()
        }
        fn verify_and_ensure_route(&mut self) -> Result<(), String> {
            self.inner.verify_and_ensure_route()
        }
        fn grant_or_renew_lease(&mut self, lease_ms: u32) -> Result<(), LeaseWriteError> {
            self.inner.grant_or_renew_lease(lease_ms)
        }
        fn revoke_lease(&mut self) -> Result<(), String> {
            self.inner.revoke_lease()
        }
        fn prepare_hw_playback(&mut self) -> Result<(), String> {
            self.inner.prepare_hw_playback()
        }
        fn drop_hw_playback(&mut self) -> Result<(), String> {
            self.inner.drop_hw_playback()
        }
        fn write_hw_period(
            &mut self,
            block: &ProcessedBlock<'_>,
            _block_deadline_ns: u64,
        ) -> Result<(), PcmWriteError> {
            self.inner.last_written_block.copy_from_slice(block.samples());
            Ok(())
        }
        fn write_hw_zero_period(&mut self, block_deadline_ns: u64) -> Result<(), PcmWriteError> {
            self.inner.write_hw_zero_period(block_deadline_ns)
        }
        fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String> {
            self.inner.hw_playback_status()
        }
        fn set_rate_shift_ppm(&mut self, ppm: i32) -> Result<(), String> {
            self.inner.set_rate_shift_ppm(ppm)
        }
        fn has_sense_pcm(&self) -> bool {
            true
        }
        fn prepare_and_start_sense_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_sense_capture()?;
            self.sense_started_ns = self.inner.now_ns;
            self.sense_emitted = 0;
            Ok(())
        }
        fn drop_sense_capture(&mut self) -> Result<(), String> {
            self.inner.drop_sense_capture()
        }
        fn read_sense_period_nonblocking(
            &mut self,
            buf: &mut [i16],
        ) -> Result<rouge_audio_dsp::engine::SenseReadStatus, rouge_audio_dsp::engine::SenseReadError>
        {
            use rouge_audio_dsp::engine::SenseReadStatus;
            // Realistic hardware DMA pipeline latency (~2 periods = 10.67 ms after START before first
            // sense period completes in the capture ring).
            let dma_latency_ns = PERIOD_NS_48K_256 * 2;
            let elapsed = self
                .inner
                .now_ns
                .saturating_sub(self.sense_started_ns)
                .saturating_sub(dma_latency_ns);
            let available_total = elapsed / PERIOD_NS_48K_256;
            if self.sense_emitted >= available_total {
                return Ok(SenseReadStatus::WouldBlock);
            }
            self.sense_emitted += 1;
            let inv_fs = 1.0 / f64::from(i32::MAX);
            for (f, pb) in self.inner.last_written_block.as_chunks::<2>().0.iter().enumerate() {
                let off = f * 4;
                for ch in 0..2 {
                    let v = f64::from(pb[ch]) * inv_fs * 8.92;
                    let i = v / 5.45;
                    buf[off + ch * 2] = ((i / 3.75) * 32_768.0).round() as i16;
                    buf[off + ch * 2 + 1] = ((v / 14.0) * 32_768.0).round() as i16;
                }
            }
            Ok(SenseReadStatus::Ready)
        }
        fn check_electrical_fault_latch(&self) -> Result<bool, String> {
            Ok(false)
        }
        fn write_electrical_fault_latch(&mut self, _reason_code: &str) -> Result<(), String> {
            Ok(())
        }
    }

    let profile = j313_stage2b_optin_profile();
    let n = 256 * 2;
    let mut b = BurstSenseBackend {
        inner: Stage2bMockBackend::new(
            std::env::temp_dir().join("rouge-r1-burst"),
            Stage2bSenseMode::Nominal,
        ),
        sense_started_ns: 0,
        sense_emitted: 0,
    };
    // 4-period PipeWire burst delivery: [21.033 ms, 0.1 ms, 0.1 ms, 0.1 ms] = 21.333 ms per 4 periods.
    let dts = [21_033_332_u64, 100_000_u64, 100_000_u64, 100_000_u64];
    for i in 0..120_usize {
        b.inner
            .queue
            .push_back((full_scale_block(n, i * 256), dts[i % 4]));
    }
    let stats = run_signal_path_service(&profile, &mut b)
        .expect("4-period PipeWire burst delivery with healthy sense must succeed");
    assert_eq!(
        stats.sense_transient_faults, 0,
        "4-period PipeWire burst delivery MUST have 0 false Class A sense faults, got {}",
        stats.sense_transient_faults
    );
    assert!(
        stats.sense_periods_processed >= 100,
        "expected >= 100 sense periods processed, got {}",
        stats.sense_periods_processed
    );
}

#[test]
fn r1_privacy_drops_sense_on_first_silent_block_not_after_500ms_tail() {
    struct SilentObserveBackend {
        inner: Stage2bMockBackend,
        silent_writes_seen: u32,
        sense_was_running_during_silent_write: bool,
    }
    impl SignalPathBackend for SilentObserveBackend {
        fn stop_requested(&self) -> bool {
            self.inner.stop_requested()
        }
        fn now_boottime_ns(&self) -> Result<u64, String> {
            self.inner.now_boottime_ns()
        }
        fn is_loopback_active(&mut self) -> Result<bool, String> {
            self.inner.is_loopback_active()
        }
        fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
            self.inner.wait_for_active_or_stop()
        }
        fn sleep_stoppable_ms(&mut self, ms: u32) -> Result<WaitOutcome, String> {
            self.inner.sleep_stoppable_ms(ms)
        }
        fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_loopback_capture()
        }
        fn drop_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.drop_loopback_capture()
        }
        fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
            self.inner.read_loopback_period(buf)
        }
        fn read_sleep_count(&mut self) -> Result<u32, String> {
            self.inner.read_sleep_count()
        }
        fn verify_and_ensure_route(&mut self) -> Result<(), String> {
            self.inner.verify_and_ensure_route()
        }
        fn grant_or_renew_lease(&mut self, lease_ms: u32) -> Result<(), LeaseWriteError> {
            self.inner.grant_or_renew_lease(lease_ms)
        }
        fn revoke_lease(&mut self) -> Result<(), String> {
            self.inner.revoke_lease()
        }
        fn prepare_hw_playback(&mut self) -> Result<(), String> {
            self.inner.prepare_hw_playback()
        }
        fn drop_hw_playback(&mut self) -> Result<(), String> {
            self.inner.drop_hw_playback()
        }
        fn write_hw_period(
            &mut self,
            block: &ProcessedBlock<'_>,
            block_deadline_ns: u64,
        ) -> Result<(), PcmWriteError> {
            if block.is_silent() {
                self.silent_writes_seen += 1;
                if self.inner.sense_running {
                    self.sense_was_running_during_silent_write = true;
                }
            }
            self.inner.write_hw_period(block, block_deadline_ns)
        }
        fn write_hw_zero_period(&mut self, block_deadline_ns: u64) -> Result<(), PcmWriteError> {
            self.inner.write_hw_zero_period(block_deadline_ns)
        }
        fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String> {
            self.inner.hw_playback_status()
        }
        fn set_rate_shift_ppm(&mut self, ppm: i32) -> Result<(), String> {
            self.inner.set_rate_shift_ppm(ppm)
        }
        fn has_sense_pcm(&self) -> bool {
            true
        }
        fn prepare_and_start_sense_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_sense_capture()
        }
        fn drop_sense_capture(&mut self) -> Result<(), String> {
            self.inner.drop_sense_capture()
        }
        fn read_sense_period_nonblocking(
            &mut self,
            buf: &mut [i16],
        ) -> Result<rouge_audio_dsp::engine::SenseReadStatus, rouge_audio_dsp::engine::SenseReadError>
        {
            self.inner.read_sense_period_nonblocking(buf)
        }
        fn check_electrical_fault_latch(&self) -> Result<bool, String> {
            Ok(false)
        }
        fn write_electrical_fault_latch(&mut self, _reason_code: &str) -> Result<(), String> {
            Ok(())
        }
    }

    let profile = j313_stage2b_optin_profile();
    let n = 256 * 2;
    let mut b = SilentObserveBackend {
        inner: Stage2bMockBackend::new(
            std::env::temp_dir().join("rouge-r1-priv"),
            Stage2bSenseMode::Nominal,
        ),
        silent_writes_seen: 0,
        sense_was_running_during_silent_write: false,
    };
    // 10 loud blocks, then 30 silent blocks (160 ms << 500 ms idle_release_ms), then 10 loud blocks!
    for i in 0..10 {
        b.inner
            .queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }
    for _ in 0..30 {
        b.inner.queue.push_back((silent_block(n), PERIOD_NS_48K_256));
    }
    for i in 0..10 {
        b.inner
            .queue
            .push_back((full_scale_block(n, (40 + i) * 256), PERIOD_NS_48K_256));
    }

    let stats = run_signal_path_service(&profile, &mut b).expect("clean run");
    assert_eq!(stats.silence_releases, 0, "30 silent blocks < 500 ms should not release lease");
    assert!(b.silent_writes_seen > 0, "test must observe silent output blocks");
    assert!(
        !b.sense_was_running_during_silent_write,
        "PRIVACY VIOLATION: sense capture MUST be dropped immediately when block.is_silent(), not kept open for 500 ms tail!"
    );
    assert_eq!(
        b.inner.sense_starts, 2,
        "sense capture must cleanly restart when non-silent audio resumes before silence release"
    );
}

#[test]
fn r1_sense_suspended_on_system_sleep_does_not_count_as_class_a_overrun() {
    struct SleepSuspendSenseBackend {
        inner: Stage2bMockBackend,
        sleeps: u32,
        suspend_at_steps: Vec<usize>,
    }
    impl SignalPathBackend for SleepSuspendSenseBackend {
        fn stop_requested(&self) -> bool {
            self.inner.stop_requested()
        }
        fn now_boottime_ns(&self) -> Result<u64, String> {
            self.inner.now_boottime_ns()
        }
        fn is_loopback_active(&mut self) -> Result<bool, String> {
            self.inner.is_loopback_active()
        }
        fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
            self.inner.wait_for_active_or_stop()
        }
        fn sleep_stoppable_ms(&mut self, ms: u32) -> Result<WaitOutcome, String> {
            self.inner.sleep_stoppable_ms(ms)
        }
        fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_loopback_capture()
        }
        fn drop_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.drop_loopback_capture()
        }
        fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
            self.inner.read_loopback_period(buf)
        }
        fn read_sleep_count(&mut self) -> Result<u32, String> {
            Ok(self.sleeps)
        }
        fn verify_and_ensure_route(&mut self) -> Result<(), String> {
            self.inner.verify_and_ensure_route()
        }
        fn grant_or_renew_lease(&mut self, lease_ms: u32) -> Result<(), LeaseWriteError> {
            self.inner.grant_or_renew_lease(lease_ms)
        }
        fn revoke_lease(&mut self) -> Result<(), String> {
            self.inner.revoke_lease()
        }
        fn prepare_hw_playback(&mut self) -> Result<(), String> {
            self.inner.prepare_hw_playback()
        }
        fn drop_hw_playback(&mut self) -> Result<(), String> {
            self.inner.drop_hw_playback()
        }
        fn write_hw_period(
            &mut self,
            block: &ProcessedBlock<'_>,
            block_deadline_ns: u64,
        ) -> Result<(), PcmWriteError> {
            self.inner.write_hw_period(block, block_deadline_ns)
        }
        fn write_hw_zero_period(&mut self, block_deadline_ns: u64) -> Result<(), PcmWriteError> {
            self.inner.write_hw_zero_period(block_deadline_ns)
        }
        fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String> {
            self.inner.hw_playback_status()
        }
        fn set_rate_shift_ppm(&mut self, ppm: i32) -> Result<(), String> {
            self.inner.set_rate_shift_ppm(ppm)
        }
        fn has_sense_pcm(&self) -> bool {
            true
        }
        fn prepare_and_start_sense_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_sense_capture()
        }
        fn drop_sense_capture(&mut self) -> Result<(), String> {
            self.inner.drop_sense_capture()
        }
        fn read_sense_period_nonblocking(
            &mut self,
            buf: &mut [i16],
        ) -> Result<rouge_audio_dsp::engine::SenseReadStatus, rouge_audio_dsp::engine::SenseReadError>
        {
            use rouge_audio_dsp::engine::SenseReadError;
            if self.inner.pending_sense_periods > 0
                && self.suspend_at_steps.contains(&(self.inner.step + 1))
            {
                self.inner.pending_sense_periods -= 1;
                self.inner.step += 1;
                self.sleeps += 1;
                return Err(SenseReadError::Suspended);
            }
            self.inner.read_sense_period_nonblocking(buf)
        }
        fn check_electrical_fault_latch(&self) -> Result<bool, String> {
            Ok(false)
        }
        fn write_electrical_fault_latch(&mut self, _reason_code: &str) -> Result<(), String> {
            Ok(())
        }
    }

    let profile = j313_stage2b_optin_profile();
    let n = 256 * 2;
    let mut b = SleepSuspendSenseBackend {
        inner: Stage2bMockBackend::new(
            std::env::temp_dir().join("rouge-r1-sleep"),
            Stage2bSenseMode::Nominal,
        ),
        sleeps: 0,
        suspend_at_steps: vec![3, 7, 11, 15],
    };
    for i in 0..30 {
        b.inner
            .queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }

    let stats = run_signal_path_service(&profile, &mut b)
        .expect("lid-close suspends on sense PCM must recover cleanly");
    assert_eq!(stats.sleep_releases, 4);
    assert_eq!(
        stats.sense_transient_faults, 0,
        "system sleep suspends MUST NOT count as Class A sense transient faults!"
    );
    assert!(!stats.sense_latched_to_stage2a);
}

#[test]
fn fix3_sense_io_error_is_class_a_fallback_latches_stage2a_after_three() {
    struct IoErrorSenseBackend {
        inner: Stage2bMockBackend,
        io_error_count: u32,
    }
    impl SignalPathBackend for IoErrorSenseBackend {
        fn stop_requested(&self) -> bool {
            self.inner.stop_requested()
        }
        fn now_boottime_ns(&self) -> Result<u64, String> {
            self.inner.now_boottime_ns()
        }
        fn is_loopback_active(&mut self) -> Result<bool, String> {
            self.inner.is_loopback_active()
        }
        fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
            self.inner.wait_for_active_or_stop()
        }
        fn sleep_stoppable_ms(&mut self, ms: u32) -> Result<WaitOutcome, String> {
            self.inner.sleep_stoppable_ms(ms)
        }
        fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_loopback_capture()
        }
        fn drop_loopback_capture(&mut self) -> Result<(), String> {
            self.inner.drop_loopback_capture()
        }
        fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
            self.inner.read_loopback_period(buf)
        }
        fn read_sleep_count(&mut self) -> Result<u32, String> {
            self.inner.read_sleep_count()
        }
        fn verify_and_ensure_route(&mut self) -> Result<(), String> {
            self.inner.verify_and_ensure_route()
        }
        fn grant_or_renew_lease(&mut self, lease_ms: u32) -> Result<(), LeaseWriteError> {
            self.inner.grant_or_renew_lease(lease_ms)
        }
        fn revoke_lease(&mut self) -> Result<(), String> {
            self.inner.revoke_lease()
        }
        fn prepare_hw_playback(&mut self) -> Result<(), String> {
            self.inner.prepare_hw_playback()
        }
        fn drop_hw_playback(&mut self) -> Result<(), String> {
            self.inner.drop_hw_playback()
        }
        fn write_hw_period(
            &mut self,
            block: &ProcessedBlock<'_>,
            block_deadline_ns: u64,
        ) -> Result<(), PcmWriteError> {
            self.inner.write_hw_period(block, block_deadline_ns)
        }
        fn write_hw_zero_period(&mut self, block_deadline_ns: u64) -> Result<(), PcmWriteError> {
            self.inner.write_hw_zero_period(block_deadline_ns)
        }
        fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String> {
            self.inner.hw_playback_status()
        }
        fn set_rate_shift_ppm(&mut self, ppm: i32) -> Result<(), String> {
            self.inner.set_rate_shift_ppm(ppm)
        }
        fn has_sense_pcm(&self) -> bool {
            true
        }
        fn prepare_and_start_sense_capture(&mut self) -> Result<(), String> {
            self.inner.prepare_and_start_sense_capture()
        }
        fn drop_sense_capture(&mut self) -> Result<(), String> {
            self.inner.drop_sense_capture()
        }
        fn read_sense_period_nonblocking(
            &mut self,
            _buf: &mut [i16],
        ) -> Result<rouge_audio_dsp::engine::SenseReadStatus, rouge_audio_dsp::engine::SenseReadError>
        {
            use rouge_audio_dsp::engine::{SenseReadError, SenseReadStatus};
            if self.inner.pending_sense_periods == 0 {
                return Ok(SenseReadStatus::WouldBlock);
            }
            self.inner.pending_sense_periods -= 1;
            self.io_error_count += 1;
            Err(SenseReadError::Io("EIO".to_string()))
        }
        fn check_electrical_fault_latch(&self) -> Result<bool, String> {
            Ok(false)
        }
        fn write_electrical_fault_latch(&mut self, _reason_code: &str) -> Result<(), String> {
            Ok(())
        }
    }

    let profile = j313_stage2b_optin_profile();
    let n = 256 * 2;
    let mut b = IoErrorSenseBackend {
        inner: Stage2bMockBackend::new(
            std::env::temp_dir().join("rouge-fix3-io"),
            Stage2bSenseMode::Nominal,
        ),
        io_error_count: 0,
    };
    for i in 0..30 {
        b.inner
            .queue
            .push_back((full_scale_block(n, i * 256), PERIOD_NS_48K_256));
    }

    let stats = rouge_audio_dsp::engine::run_signal_path_service_status(&profile, &mut b)
        .expect("SenseReadError::Io must degrade cleanly to Stage 2a floor, NOT exit 1!");
    assert_eq!(b.io_error_count, 3, "must stop restarting sense after 3 I/O errors");
    assert_eq!(stats.sense_transient_faults, 3);
    assert!(
        stats.sense_latched_to_stage2a,
        "3 SenseReadError::Io faults in 10 minutes must latch permanently at Stage 2a floor"
    );
    assert_eq!(
        b.inner.sense_starts, 3,
        "sense capture must not restart after latching at Stage 2a floor"
    );
    assert!(
        stats.blocks_processed >= 25,
        "audio must continue playing safely at Stage 2a floor after sense I/O latch (got {})",
        stats.blocks_processed
    );
}
