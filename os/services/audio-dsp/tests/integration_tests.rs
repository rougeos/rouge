// SPDX-License-Identifier: MIT
//! Comprehensive deterministic verification suite for `rouge-audio-dsp` (Stage C1a, I1–I8).

use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use rouge_audio_dsp::alsa::{
    clamp_controls_to_safe, decode_activity_rate, find_alsa_card_in, gain_cdb_checked,
    parse_tlv_db_scale, raise_controls_to_ceiling, resolve_gain_write_raw_cdb,
    unlock_magic_for_range, validate_ctl_slot_count, validate_volume_mapping, verify_ctl_readback,
    SndCtlElemId, SndCtlElemInfo, SndCtlElemInfoInteger, SndCtlElemInfoValue, SndCtlElemValue,
    TlvDbScale, VolumeControl, SNDRV_CTL_ELEM_TYPE_BOOLEAN, SNDRV_CTL_ELEM_TYPE_INTEGER,
    SNDRV_CTL_ELEM_TYPE_INTEGER64, SNDRV_CTL_TLVD_DB_SCALE_MUTE, SNDRV_CTL_TLVT_CONTAINER,
    SNDRV_CTL_TLVT_DB_SCALE,
};
use rouge_audio_dsp::json::{self, parse_cdb_decimal};
use rouge_audio_dsp::profiles::{
    collect_default_profile_dirs, load_profiles, load_profiles_from_dirs, match_profile,
    parse_dt_compatible_bytes, read_machine_ids_from, read_system_machine_ids, DriverConfig,
    KernelGuardConfig, SpeakerProfile, KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK, MAX_DMI_BYTES,
    MAX_DT_BYTES, MAX_PROFILE_BYTES,
};
use rouge_audio_dsp::{
    lease_lapse_cutoff_ms, remaining_lease_hold_ms, remaining_lease_hold_ns, run_lease_loop,
    shutdown_hold_margin_ms, LeaseError, LeaseEvent, LeaseExit, LeaseOps,
};

const TEST_UNLOCK_MAGIC: u32 = 0x5a5a_c3c3;

fn temp_test_dir(tag: &str) -> PathBuf {
    let mut dir = std::env::temp_dir();
    dir.push(format!(
        "rouge-audio-dsp-c1a-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

struct GuardParams<'a> {
    kind: &'a str,
    unlock_control: &'a str,
    activity_control: Option<&'a str>,
    unlock_magic: u32,
    ping_interval_ms: u64,
    lease_timeout_ms: u64,
    poll_timeout_ms: u64,
    extra_guard_field: &'a str,
}

impl Default for GuardParams<'static> {
    fn default() -> Self {
        Self {
            kind: "alsa_volume_lock",
            unlock_control: "Synth Guard Unlock",
            activity_control: None,
            unlock_magic: TEST_UNLOCK_MAGIC,
            ping_interval_ms: 80,
            lease_timeout_ms: 250,
            poll_timeout_ms: 120,
            extra_guard_field: "",
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_profile_json(
    id: &str,
    compat: &str,
    mixer_ctl: &str,
    card_id: &str,
    safe_gain_raw: &str,
    max_gain_raw: Option<&str>,
    amp_step_raw: &str,
    guard: &GuardParams<'_>,
    extra_top_field: &str,
) -> String {
    let activity_json = match guard.activity_control {
        Some(name) => format!(r#""{name}""#),
        None => "null".to_string(),
    };
    let max_gain_line = match max_gain_raw {
        Some(v) => format!("\n  \"max_gain_db\": {v},"),
        None => String::new(),
    };
    format!(
        r#"{{
  "id": "{id}",
  "compatibles": ["{compat}"],
  "model_name": "Synthetic Test Machine",
  "card_id_match": "{card_id}",
  "kernel_guard": {{
    "kind": "{kind}",
    "unlock_control": "{unlock_ctl}",
    "activity_control": {activity_json},
    "unlock_magic": {magic},
    "ping_interval_ms": {ping},
    "lease_timeout_ms": {lease},
    "poll_timeout_ms": {poll}{extra_guard}
  }},
  "safe_gain_db": {safe_gain_raw},{max_gain_line}
  "amp_step_db": {amp_step_raw},{extra_top_field}
  "drivers": [
    {{
      "name": "left",
      "mixer_volume_control": "{mixer_ctl}"
    }}
  ]
}}"#,
        kind = guard.kind,
        unlock_ctl = guard.unlock_control,
        magic = guard.unlock_magic,
        ping = guard.ping_interval_ms,
        lease = guard.lease_timeout_ms,
        poll = guard.poll_timeout_ms,
        extra_guard = guard.extra_guard_field,
    )
}

fn valid_profile_json(id: &str, compat: &str) -> String {
    build_profile_json(
        id,
        compat,
        "Synth Speaker Playback Volume",
        "SynthCard",
        "-24.0",
        Some("-11.0"),
        "0.5",
        &GuardParams::default(),
        "",
    )
}

fn make_ctl_id(numid: u32, name: &str) -> SndCtlElemId {
    let mut id = SndCtlElemId {
        numid,
        ..SndCtlElemId::default()
    };
    let bytes = name.as_bytes();
    let len = bytes.len().min(id.name.len() - 1);
    id.name[..len].copy_from_slice(&bytes[..len]);
    id
}

fn sample_two_driver_profile(with_activity: bool) -> SpeakerProfile {
    SpeakerProfile {
        id: "synth-two-driver".to_string(),
        compatibles: vec!["vendor,synth-machine".to_string()],
        model_name: "Synthetic Two-Driver Machine".to_string(),
        card_id_match: "SynthCard".to_string(),
        kernel_guard: KernelGuardConfig {
            kind: KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK.to_string(),
            unlock_control: "Synth Guard Unlock".to_string(),
            activity_control: with_activity.then(|| "Synth Playback Active".to_string()),
            unlock_magic: TEST_UNLOCK_MAGIC,
            ping_interval_ms: 80,
            lease_timeout_ms: 250,
            poll_timeout_ms: 120,
        },
        safe_gain_cdb: -2400,
        max_gain_cdb: -1100,
        amp_step_cdb: 50,
        drivers: vec![
            DriverConfig {
                name: "left".to_string(),
                mixer_volume_control: "Synth Left Volume".to_string(),
            },
            DriverConfig {
                name: "right".to_string(),
                mixer_volume_control: "Synth Right Volume".to_string(),
            },
        ],
    }
}

// ============================================================================
// I1: Pure integer cdB parsing, ALSA TLV verification, step > 1, zero tolerance
// ============================================================================

#[test]
fn test_i1_exact_cdb_parsing_no_floats_and_strict_rejection() {
    assert_eq!(parse_cdb_decimal("-24").unwrap(), -2400);
    assert_eq!(parse_cdb_decimal("-24.0").unwrap(), -2400);
    assert_eq!(parse_cdb_decimal("-24.00").unwrap(), -2400);
    assert_eq!(parse_cdb_decimal("-11.25").unwrap(), -1125);
    assert_eq!(parse_cdb_decimal("0").unwrap(), 0);
    assert_eq!(parse_cdb_decimal("-0.0").unwrap(), 0);
    assert_eq!(parse_cdb_decimal("0.5").unwrap(), 50);
    assert_eq!(parse_cdb_decimal("0.05").unwrap(), 5);

    // Reject > 2 fractional digits, subnormals, scientific notation, NaN/Inf, malformed.
    for bad in [
        "-24.001",
        "-24.0000000005",
        "-5e-324",
        "1e2",
        "-1E1",
        "NaN",
        "Inf",
        "-Infinity",
        "+0.5",
        "-24.",
        "01.0",
        "",
    ] {
        assert!(
            parse_cdb_decimal(bad).is_err(),
            "must reject invalid decimal '{bad}'"
        );
    }

    // Profile schema rejects bad gain/step relations and scientific notation.
    assert!(SpeakerProfile::from_json_str(&build_profile_json(
        "sci",
        "v,m",
        "Synth Vol",
        "SynthCard",
        "-24.0",
        Some("-5e-324"),
        "0.5",
        &GuardParams::default(),
        "",
    ))
    .is_err());

    assert!(SpeakerProfile::from_json_str(&build_profile_json(
        "prec",
        "v,m",
        "Synth Vol",
        "SynthCard",
        "-24.005",
        Some("-11.0"),
        "0.5",
        &GuardParams::default(),
        "",
    ))
    .is_err());

    // safe_gain_cdb > max_gain_cdb rejected.
    assert!(SpeakerProfile::from_json_str(&build_profile_json(
        "inv",
        "v,m",
        "Synth Vol",
        "SynthCard",
        "-10.0",
        Some("-12.0"),
        "0.5",
        &GuardParams::default(),
        "",
    ))
    .is_err());

    // max_gain_cdb > 0 rejected.
    assert!(SpeakerProfile::from_json_str(&build_profile_json(
        "posmax",
        "v,m",
        "Synth Vol",
        "SynthCard",
        "-24.0",
        Some("0.5"),
        "0.5",
        &GuardParams::default(),
        "",
    ))
    .is_err());

    // amp_step_cdb <= 0 rejected.
    for bad_step in ["0", "0.0", "-0.5"] {
        assert!(SpeakerProfile::from_json_str(&build_profile_json(
            "badstep",
            "v,m",
            "Synth Vol",
            "SynthCard",
            "-24.0",
            Some("-11.0"),
            bad_step,
            &GuardParams::default(),
            "",
        ))
        .is_err());
    }
}

#[test]
fn test_i1_tlv_parsing_and_mapping_invariants() {
    // Plain DB_SCALE: min = -100.50 dB (-10050 cdB), step = 0.50 dB (50 cdB), mute = true.
    let raw_tlv = [
        SNDRV_CTL_TLVT_DB_SCALE,
        8,
        (-10050i32) as u32,
        50 | SNDRV_CTL_TLVD_DB_SCALE_MUTE,
    ];
    let parsed = parse_tlv_db_scale(&raw_tlv).unwrap();
    assert_eq!(
        parsed,
        TlvDbScale {
            min_cdb: -10050,
            step_cdb: 50,
            min_is_mute: true
        }
    );

    // Single-item CONTAINER wrapping DB_SCALE.
    let cont_tlv = [
        SNDRV_CTL_TLVT_CONTAINER,
        16,
        SNDRV_CTL_TLVT_DB_SCALE,
        8,
        (-6000i32) as u32,
        50,
    ];
    let parsed_c = parse_tlv_db_scale(&cont_tlv).unwrap();
    assert_eq!(
        parsed_c,
        TlvDbScale {
            min_cdb: -6000,
            step_cdb: 50,
            min_is_mute: false
        }
    );

    // Multi-item CONTAINER, non-DB_SCALE type, zero step, unknown flags -> all rejected.
    assert!(parse_tlv_db_scale(&[
        SNDRV_CTL_TLVT_CONTAINER,
        32,
        SNDRV_CTL_TLVT_DB_SCALE,
        8,
        (-6000i32) as u32,
        50,
        SNDRV_CTL_TLVT_DB_SCALE,
        8,
        (-3000i32) as u32,
        50,
    ])
    .is_err());
    assert!(parse_tlv_db_scale(&[2, 8, (-6000i32) as u32, 50]).is_err()); // DB_LINEAR
    assert!(parse_tlv_db_scale(&[SNDRV_CTL_TLVT_DB_SCALE, 8, (-6000i32) as u32, 0]).is_err());
    assert!(
        parse_tlv_db_scale(&[SNDRV_CTL_TLVT_DB_SCALE, 8, (-6000i32) as u32, 0x20050]).is_err()
    );

    // TLV step mismatch refused.
    let tlv_half = TlvDbScale {
        min_cdb: -10050,
        step_cdb: 50,
        min_is_mute: false,
    };
    assert!(validate_volume_mapping(0, 201, 1, tlv_half, 100, -2400, -1100, true).is_err());

    // Unlocked non-0 dB top-of-scale refused (e.g. max=201 gives +6.00 dB -> MUST fail!).
    let tlv_boost = TlvDbScale {
        min_cdb: -9450,
        step_cdb: 50,
        min_is_mute: false,
    };
    assert_eq!(gain_cdb_checked(201, 0, tlv_boost).unwrap(), 600);
    assert!(validate_volume_mapping(0, 201, 1, tlv_boost, 50, -2400, -1100, true).is_err());

    // Locked range with max < 0 dB (e.g. locked [0, 153] => max is -24.00 dB) is VALID when unlocked=false!
    assert_eq!(gain_cdb_checked(153, 0, tlv_half).unwrap(), -2400);
    assert_eq!(
        validate_volume_mapping(0, 153, 1, tlv_half, 50, -2400, -1100, false).unwrap(),
        1
    );
    assert_eq!(
        resolve_gain_write_raw_cdb(-2400, -2400, -1100, 0, 153, 1, tlv_half).unwrap(),
        153
    );

    // Zero-tolerance representability refusal: min_cdb = -2400, !min_is_mute, target = -2401 -> Err!
    let tlv_exact_24 = TlvDbScale {
        min_cdb: -2400,
        step_cdb: 50,
        min_is_mute: false,
    };
    assert!(validate_volume_mapping(0, 48, 1, tlv_exact_24, 50, -2400, -1100, true).is_ok());
    assert!(validate_volume_mapping(0, 48, 1, tlv_exact_24, 50, -2401, -1100, true).is_err());
    assert!(resolve_gain_write_raw_cdb(-2401, -2401, -1100, 0, 48, 1, tlv_exact_24).is_err());

    // With min_is_mute = true, target below min_cdb resolves safely to min (mute).
    let tlv_mute = TlvDbScale {
        min_cdb: -2400,
        step_cdb: 50,
        min_is_mute: true,
    };
    assert!(validate_volume_mapping(0, 48, 1, tlv_mute, 50, -3000, -1100, true).is_ok());
    assert_eq!(
        resolve_gain_write_raw_cdb(-3000, -3000, -1100, 0, 48, 1, tlv_mute).unwrap(),
        0
    );

    // info.step > 1 honoured: grid is min + k*2, step_cdb = 50 -> 100 cdB per legal grid step.
    let tlv_step2 = TlvDbScale {
        min_cdb: -5000,
        step_cdb: 50,
        min_is_mute: false,
    };
    assert_eq!(
        validate_volume_mapping(0, 100, 2, tlv_step2, 50, -2400, -1150, true).unwrap(),
        2
    );
    // Target -1150 cdB: grid values around it are raw 76 (-1200 cdB) and raw 78 (-1100 cdB).
    // Must pick raw 76 (-1200 cdB <= -1150 cdB), NEVER raw 77 (off-grid) or 78 (too loud!).
    let raw = resolve_gain_write_raw_cdb(-1150, -2400, -1150, 0, 100, 2, tlv_step2).unwrap();
    assert_eq!(raw, 76);
    assert_eq!(gain_cdb_checked(raw, 0, tlv_step2).unwrap(), -1200);

    // Negative step or inverted range refused.
    assert!(validate_volume_mapping(0, 100, -1, tlv_step2, 50, -2400, -1100, true).is_err());
    assert!(validate_volume_mapping(10, 5, 1, tlv_step2, 50, -2400, -1100, false).is_err());

    // Single gain-write gate clamps any caller request above max_gain_cdb or > 0 to max_gain_cdb.
    let raw_clamped =
        resolve_gain_write_raw_cdb(500, -2400, -1100, 0, 201, 1, tlv_half).unwrap();
    assert_eq!(raw_clamped, 179); // -10050 + 179*50 = -1100 cdB
    assert_eq!(gain_cdb_checked(raw_clamped, 0, tlv_half).unwrap(), -1100);
}

// ============================================================================
// I2: Zero write cache; locked->unlocked->relocked range transitions without EINVAL
// ============================================================================

#[test]
fn test_i2_zero_cache_and_einval_refresh_on_relock() {
    let tlv = TlvDbScale {
        min_cdb: -10050,
        step_cdb: 50,
        min_is_mute: false,
    };
    let mut ctls = vec![VolumeControl {
        id: make_ctl_id(10, "Synth Left Volume"),
        elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
        count: 2,
        min: 0,
        max: 201, // stale unlocked range
        raw_step: 1,
        tlv,
    }];

    // Simulate kernel re-locking control to max = 140 (-3050 cdB) mid-clamp:
    // first attempt with stale max=201 computes raw=153 (>140 -> EINVAL), refreshes to 140, retries -> 140!
    let mut writes: Vec<i64> = Vec::new();
    let mut attempts = 0usize;
    clamp_controls_to_safe(
        &mut ctls,
        -2400,
        -1100,
        true,
        |ctl, safe_cdb, max_cdb| {
            attempts += 1;
            let raw = resolve_gain_write_raw_cdb(
                safe_cdb,
                safe_cdb,
                max_cdb,
                ctl.min,
                ctl.max,
                ctl.raw_step,
                ctl.tlv,
            )?;
            if raw > 140 {
                // Simulate EINVAL refresh to locked max = 140 and retry.
                ctl.max = 140;
                let retry_raw = resolve_gain_write_raw_cdb(
                    safe_cdb,
                    safe_cdb,
                    max_cdb,
                    ctl.min,
                    ctl.max,
                    ctl.raw_step,
                    ctl.tlv,
                )?;
                writes.push(retry_raw);
                Ok(retry_raw)
            } else {
                writes.push(raw);
                Ok(raw)
            }
        },
        |ctl| {
            let mut v = SndCtlElemValue {
                id: ctl.id,
                ..SndCtlElemValue::default()
            };
            v.set_int_slot(ctl.elem_type, 0, 140);
            v.set_int_slot(ctl.elem_type, 1, 140);
            Ok(v)
        },
    )
    .expect("EINVAL refresh+retry should succeed cleanly");
    assert_eq!(attempts, 1);
    assert_eq!(writes, vec![140]);
    assert_eq!(ctls[0].max, 140);

    // Zero write cache: calling raise_controls_to_ceiling twice writes and reads back EVERY control EVERY time.
    ctls[0].max = 201;
    let mut ceiling_writes = Vec::new();
    let mut ceiling_reads = 0usize;
    for _ in 0..2 {
        raise_controls_to_ceiling(
            &ctls,
            -2400,
            -1100,
            |_ctl, val| {
                ceiling_writes.push(val.get_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER, 0));
                Ok(())
            },
            |ctl| {
                ceiling_reads += 1;
                let mut v = SndCtlElemValue {
                    id: ctl.id,
                    ..SndCtlElemValue::default()
                };
                v.set_int_slot(ctl.elem_type, 0, 179);
                v.set_int_slot(ctl.elem_type, 1, 179);
                Ok(v)
            },
        )
        .expect("ceiling write + readback ok");
    }
    assert_eq!(ceiling_writes, vec![179, 179]);
    assert_eq!(ceiling_reads, 2);
}

// ============================================================================
// Unified FakeLeaseOps harness for testing I2, I3, I4, I5, I6, I7 on run_lease_loop
// ============================================================================

struct ScriptStep {
    advance_ms: u64,
    event: LeaseEvent,
    set_activity: Option<bool>,
    set_stop: bool,
}

struct FakeLeaseOps {
    has_activity: bool,
    activity_active: bool,
    stop: bool,
    boottime_ms: u64,
    lease_timeout_ms: u64,
    kernel_unlocked: bool,
    kernel_grant_ms: Option<u64>,
    in_i4_safe_verified: bool,
    unlock_accepts_zero: bool,
    steps: VecDeque<ScriptStep>,
    ops: Vec<String>,
    fail_refresh_unlocked: Option<LeaseError>,
    fail_ceiling_write: Option<LeaseError>,
    fail_clamp_safe: Option<LeaseError>,
    fail_clamp_queue: VecDeque<Option<LeaseError>>,
    fail_revoke: Option<LeaseError>,
    fail_ping_once: Option<LeaseError>,
    poll_timeouts: Vec<u64>,
    stop_after_ping: bool,
    stop_on_ping_call: Option<u32>,
    stop_on_refresh_unlocked_call: Option<usize>,
    refresh_unlocked_calls: usize,
    advance_ms_on_refresh_unlocked: VecDeque<u64>,
    advance_ms_on_ceiling_write: VecDeque<u64>,
    advance_ms_on_ping: VecDeque<u64>,
    unlocked_count: u32,
    revoked_count: u32,
    backoff_sleeps: Vec<u64>,
}

impl FakeLeaseOps {
    fn new(has_activity: bool) -> Self {
        Self {
            has_activity,
            activity_active: true,
            stop: false,
            boottime_ms: 1000,
            lease_timeout_ms: 250,
            kernel_unlocked: false,
            kernel_grant_ms: None,
            in_i4_safe_verified: false,
            unlock_accepts_zero: true,
            steps: VecDeque::new(),
            ops: Vec::new(),
            fail_refresh_unlocked: None,
            fail_ceiling_write: None,
            fail_clamp_safe: None,
            fail_clamp_queue: VecDeque::new(),
            fail_revoke: None,
            fail_ping_once: None,
            poll_timeouts: Vec::new(),
            stop_after_ping: false,
            stop_on_ping_call: None,
            stop_on_refresh_unlocked_call: None,
            refresh_unlocked_calls: 0,
            advance_ms_on_refresh_unlocked: VecDeque::new(),
            advance_ms_on_ceiling_write: VecDeque::new(),
            advance_ms_on_ping: VecDeque::new(),
            unlocked_count: 0,
            revoked_count: 0,
            backoff_sleeps: Vec::new(),
        }
    }

    fn kernel_is_live(&self) -> bool {
        if !self.kernel_unlocked {
            return false;
        }
        match self.kernel_grant_ms {
            Some(g) => self.boottime_ms < g.saturating_add(self.lease_timeout_ms),
            None => true,
        }
    }

    fn push(&mut self, advance_ms: u64, event: LeaseEvent) {
        self.steps.push_back(ScriptStep {
            advance_ms,
            event,
            set_activity: None,
            set_stop: false,
        });
    }
}

impl LeaseOps for FakeLeaseOps {
    fn stop_requested(&self) -> bool {
        self.stop
    }

    fn has_activity_control(&self) -> bool {
        self.has_activity
    }

    fn now_boottime_ms(&self) -> Result<u64, LeaseError> {
        Ok(self.boottime_ms)
    }

    fn read_activity_active(&mut self) -> Result<Option<bool>, LeaseError> {
        if self.has_activity {
            Ok(Some(self.activity_active))
        } else {
            Ok(None)
        }
    }

    fn refresh_ranges(&mut self, require_zero_db_top: bool) -> Result<(), LeaseError> {
        self.ops.push(if require_zero_db_top {
            "refresh_unlocked".to_string()
        } else {
            "refresh_locked".to_string()
        });
        if require_zero_db_top {
            if let Some(err) = self.fail_refresh_unlocked.clone() {
                return Err(err);
            }
            if !self.kernel_is_live() {
                return Err(LeaseError::Fatal(
                    "unlocked top != 0 dB while locked/expired".to_string(),
                ));
            }
            self.refresh_unlocked_calls += 1;
            let adv = self.advance_ms_on_refresh_unlocked.pop_front().unwrap_or(0);
            self.boottime_ms = self.boottime_ms.saturating_add(adv);
            if self.stop_on_refresh_unlocked_call == Some(self.refresh_unlocked_calls) {
                self.stop = true;
            }
        }
        Ok(())
    }

    fn clamp_all_safe(&mut self, verify_readback: bool) -> Result<(), LeaseError> {
        self.ops.push(if verify_readback {
            "clamp_verify".to_string()
        } else {
            "clamp_safe".to_string()
        });
        if !verify_readback {
            if let Some(item) = self.fail_clamp_queue.pop_front() {
                if let Some(err) = item {
                    return Err(err);
                }
            }
        }
        if let Some(err) = self.fail_clamp_safe.clone() {
            return Err(err);
        }
        if verify_readback && !self.kernel_is_live() {
            self.in_i4_safe_verified = true;
        }
        Ok(())
    }

    fn write_ceiling_gain(&mut self) -> Result<(), LeaseError> {
        self.ops.push("write_ceiling".to_string());
        assert!(
            self.kernel_is_live(),
            "BUG: write_ceiling ran after kernel lease expired (now={}, grant={:?}, timeout={})",
            self.boottime_ms,
            self.kernel_grant_ms,
            self.lease_timeout_ms
        );
        self.in_i4_safe_verified = false;
        let adv = self.advance_ms_on_ceiling_write.pop_front().unwrap_or(0);
        self.boottime_ms = self.boottime_ms.saturating_add(adv);
        if let Some(err) = self.fail_ceiling_write.clone() {
            return Err(err);
        }
        Ok(())
    }

    fn ping_unlock(&mut self) -> Result<(), LeaseError> {
        self.ops.push("ping_unlock".to_string());
        if let Some(err) = self.fail_ping_once.take() {
            return Err(err);
        }
        if self.stop {
            return Err(LeaseError::Fatal("stop requested before ping".to_string()));
        }
        let was_i4 = self.in_i4_safe_verified;
        self.in_i4_safe_verified = false;
        if !was_i4 {
            assert!(
                self.kernel_is_live(),
                "BUG: bare ping_unlock ran after kernel lease expired (now={}, grant={:?}, timeout={})",
                self.boottime_ms,
                self.kernel_grant_ms,
                self.lease_timeout_ms
            );
        }
        self.kernel_unlocked = true;
        self.kernel_grant_ms = Some(self.boottime_ms);
        self.unlocked_count += 1;
        let adv = self.advance_ms_on_ping.pop_front().unwrap_or(0);
        self.boottime_ms = self.boottime_ms.saturating_add(adv);
        if self.stop_after_ping || self.stop_on_ping_call == Some(self.unlocked_count) {
            self.stop = true;
        }
        Ok(())
    }

    fn revoke_unlock(&mut self) -> Result<bool, LeaseError> {
        self.ops.push("revoke_unlock".to_string());
        self.in_i4_safe_verified = false;
        if let Some(err) = self.fail_revoke.clone() {
            return Err(err);
        }
        if self.unlock_accepts_zero {
            self.kernel_unlocked = false;
            self.kernel_grant_ms = None;
            self.revoked_count += 1;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn poll_control(&mut self, timeout_ms: u64) -> Result<LeaseEvent, LeaseError> {
        self.poll_timeouts.push(timeout_ms);
        let Some(step) = self.steps.pop_front() else {
            self.stop = true;
            return Ok(LeaseEvent::StopRequested);
        };
        self.boottime_ms = self.boottime_ms.saturating_add(step.advance_ms);
        if let Some(act) = step.set_activity {
            self.activity_active = act;
        }
        if step.set_stop {
            self.stop = true;
        }
        Ok(step.event)
    }

    fn sleep_backoff(&mut self, duration_ms: u64) -> bool {
        self.ops.push(format!("backoff:{duration_ms}"));
        self.backoff_sleeps.push(duration_ms);
        self.boottime_ms = self.boottime_ms.saturating_add(duration_ms);
        self.stop
    }
}

// ============================================================================
// I3: At start, clamp (with readback verify) and revoke FIRST before waiting
// ============================================================================

#[test]
fn test_i3_startup_clamps_verifies_and_revokes_before_idle_wait() {
    let profile = sample_two_driver_profile(true);
    let mut ops = FakeLeaseOps::new(true);
    ops.activity_active = false; // Idle at startup!
    ops.kernel_unlocked = true; // Simulate leftover crashed lease!
    ops.steps.push_back(ScriptStep {
        advance_ms: 50,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops).expect("clean stop");
    assert_eq!(exit, LeaseExit::Stop);
    assert!(!ops.kernel_unlocked, "crashed lease must be revoked at start");
    assert_eq!(ops.unlocked_count, 0);
    assert_eq!(
        ops.ops,
        vec!["refresh_locked", "clamp_verify", "revoke_unlock"]
    );
}

// ============================================================================
// I4: First unlock is a transaction; partial write failure stops raising & rolls back
// ============================================================================

#[test]
fn test_i4_first_unlock_transaction_and_rollback_on_partial_failure() {
    let profile = sample_two_driver_profile(false);

    // Part A: raise_controls_to_ceiling stops IMMEDIATELY on first failed control (never raises 2nd!).
    let tlv = TlvDbScale {
        min_cdb: -10050,
        step_cdb: 50,
        min_is_mute: false,
    };
    let ctls = vec![
        VolumeControl {
            id: make_ctl_id(1, "Synth Left Volume"),
            elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
            count: 1,
            min: 0,
            max: 201,
            raw_step: 1,
            tlv,
        },
        VolumeControl {
            id: make_ctl_id(2, "Synth Right Volume"),
            elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
            count: 1,
            min: 0,
            max: 201,
            raw_step: 1,
            tlv,
        },
    ];
    let mut attempted_ids = Vec::new();
    let err = raise_controls_to_ceiling(
        &ctls,
        -2400,
        -1100,
        |ctl, _val| {
            attempted_ids.push(ctl.id.numid);
            Err("first control write failed".to_string())
        },
        |_ctl| unreachable!("must not read back after failed write"),
    )
    .expect_err("first failure must abort immediately");
    assert!(err.contains("first control write failed"));
    assert_eq!(
        attempted_ids,
        vec![1],
        "must stop raising immediately after first control fails"
    );

    // Part B: state machine rollback when unlocked range refresh fails after ping_unlock.
    let mut ops_r = FakeLeaseOps::new(false);
    ops_r.fail_refresh_unlocked = Some(LeaseError::Fatal("TLV top != 0 dB".to_string()));
    let err_r = run_lease_loop(&profile, &mut ops_r).expect_err("must fail on bad unlocked TLV");
    assert!(err_r.contains("TLV top != 0 dB"));
    assert!(!ops_r.kernel_unlocked, "must revoke lease on refresh failure");
    assert_eq!(
        ops_r.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "clamp_safe",
            "revoke_unlock",
        ]
    );

    // Part C: state machine rollback when write_ceiling_gain fails after ping_unlock.
    let mut ops_w = FakeLeaseOps::new(false);
    ops_w.fail_ceiling_write = Some(LeaseError::Fatal("partial write EIO".to_string()));
    let err_w = run_lease_loop(&profile, &mut ops_w).expect_err("must fail on write failure");
    assert!(err_w.contains("partial write EIO"));
    assert!(!ops_w.kernel_unlocked, "must revoke lease on write failure");
    assert_eq!(
        ops_w.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

// ============================================================================
// I5: Stop and failure end safe (EINTR+stop, failed revoke -> non-zero, lock hold)
// ============================================================================

#[test]
fn test_i5_stop_after_ping_rolls_back_and_failed_emergency_revoke_errors() {
    let profile = sample_two_driver_profile(false);

    // Stop arriving right after ping_unlock MUST rollback (clamp + revoke) and NEVER raise ceiling!
    let mut ops = FakeLeaseOps::new(false);
    ops.stop_after_ping = true;
    let exit = run_lease_loop(&profile, &mut ops).expect("clean stop rollback ok");
    assert_eq!(exit, LeaseExit::Stop);
    assert!(!ops.kernel_unlocked);
    assert!(
        !ops.ops.contains(&"write_ceiling".to_string()),
        "must not raise gain after stop arrives: {:?}",
        ops.ops
    );

    // Verify via remaining_lease_hold_ms helper for unrevocable lease hold duration (with 50 ms margin for 250 ms lease).
    assert_eq!(remaining_lease_hold_ms(true, false, Some(1_000_000_000), 1_080_000_000, 250), 220);
    assert_eq!(remaining_lease_hold_ms(true, false, Some(1_000_000_000), 1_300_000_000, 250), 0);
    assert_eq!(remaining_lease_hold_ms(true, true, Some(1_000_000_000), 1_080_000_000, 250), 0);
    assert_eq!(remaining_lease_hold_ms(false, false, Some(1_000_000_000), 1_080_000_000, 250), 0);
    assert_eq!(remaining_lease_hold_ms(true, false, None, 1_080_000_000, 250), 300);

    // Verify stop during active lease when clamp OR revoke fails returns Err (never Ok(Stop))!
    struct FailOnStop {
        inner: FakeLeaseOps,
        fail_clamp: bool,
        fail_revoke: bool,
    }
    impl LeaseOps for FailOnStop {
        fn stop_requested(&self) -> bool { self.inner.stop_requested() }
        fn has_activity_control(&self) -> bool { self.inner.has_activity_control() }
        fn now_boottime_ms(&self) -> Result<u64, LeaseError> { self.inner.now_boottime_ms() }
        fn read_activity_active(&mut self) -> Result<Option<bool>, LeaseError> { self.inner.read_activity_active() }
        fn refresh_ranges(&mut self, r: bool) -> Result<(), LeaseError> { self.inner.refresh_ranges(r) }
        fn clamp_all_safe(&mut self, v: bool) -> Result<(), LeaseError> {
            if self.fail_clamp && self.inner.stop {
                return Err(LeaseError::Fatal("clamp EIO on stop".to_string()));
            }
            self.inner.clamp_all_safe(v)
        }
        fn write_ceiling_gain(&mut self) -> Result<(), LeaseError> { self.inner.write_ceiling_gain() }
        fn ping_unlock(&mut self) -> Result<(), LeaseError> { self.inner.ping_unlock() }
        fn revoke_unlock(&mut self) -> Result<bool, LeaseError> {
            if self.fail_revoke && self.inner.stop {
                return Err(LeaseError::Fatal("revoke EIO on stop".to_string()));
            }
            self.inner.revoke_unlock()
        }
        fn poll_control(&mut self, t: u64) -> Result<LeaseEvent, LeaseError> { self.inner.poll_control(t) }
        fn sleep_backoff(&mut self, d: u64) -> bool { self.inner.sleep_backoff(d) }
    }

    let mut active_clamp_fail = FailOnStop {
        inner: FakeLeaseOps::new(false),
        fail_clamp: true,
        fail_revoke: false,
    };
    active_clamp_fail.inner.steps.push_back(ScriptStep {
        advance_ms: 20,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });
    let res_c = run_lease_loop(&profile, &mut active_clamp_fail);
    assert!(
        res_c.is_err(),
        "must not exit Ok when emergency clamp fails during active lease"
    );

    let mut active_revoke_fail = FailOnStop {
        inner: FakeLeaseOps::new(false),
        fail_clamp: false,
        fail_revoke: true,
    };
    active_revoke_fail.inner.steps.push_back(ScriptStep {
        advance_ms: 20,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });
    let err_r = run_lease_loop(&profile, &mut active_revoke_fail)
        .expect_err("must not exit Ok when emergency revoke fails during active lease");
    assert!(
        err_r.contains("revoke EIO on stop"),
        "expected revoke failure message, got: {err_r}"
    );
}

#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_endian = "little",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
#[test]
fn test_i5_eintr_plus_stop_aborts_renewal_without_retry() {
    use rouge_audio_dsp::alsa::linux::retry_unlock_ioctl;
    use std::io;

    // EINTR with stop=false retries and succeeds.
    let mut calls = 0;
    retry_unlock_ioctl(
        || {
            calls += 1;
            if calls == 1 {
                Err(io::Error::from_raw_os_error(4)) // EINTR
            } else {
                Ok(())
            }
        },
        || false,
    )
    .expect("EINTR without stop must retry");
    assert_eq!(calls, 2);

    // EINTR with stop becoming true during ioctl MUST NOT retry!
    use std::cell::Cell;
    let mut calls2 = 0;
    let stop = Cell::new(false);
    let err = retry_unlock_ioctl(
        || {
            calls2 += 1;
            stop.set(true);
            Err(io::Error::from_raw_os_error(4)) // EINTR
        },
        || stop.get(),
    )
    .expect_err("EINTR with stop=true must abort immediately");
    assert_eq!(err.raw_os_error(), Some(4));
    assert_eq!(calls2, 1, "must never retry EINTR once stop is set");
}

// ============================================================================
// I6: Lease timing validation & CLOCK_BOOTTIME suspend jump lapsing lease
// ============================================================================

#[test]
fn test_i6_lease_timing_validation_and_boottime_suspend_lapse() {
    // Reject bad timing combos (Astra B7 counterexample & boundary cases).
    let bad_timings = [
        (19, 250, 120),  // ping < 20
        (80, 250, 9),    // poll < 10
        (80, 100, 90),   // ping + poll >= lease AND margin < 50
        (80, 200, 120),  // ping + poll == lease (not strictly <)
        (80, 129, 40),   // lease - ping == 49 < 50
        (80, 5001, 120), // lease > 5000
    ];
    for (ping, lease, poll) in bad_timings {
        let s = build_profile_json(
            "bad-time",
            "v,m",
            "Synth Vol",
            "SynthCard",
            "-24.0",
            Some("-11.0"),
            "0.5",
            &GuardParams {
                ping_interval_ms: ping,
                lease_timeout_ms: lease,
                poll_timeout_ms: poll,
                ..GuardParams::default()
            },
            "",
        );
        assert!(
            SpeakerProfile::from_json_str(&s).is_err(),
            "timing ({ping}, {lease}, {poll}) must be rejected"
        );
    }

    // Valid timing: 80 + 120 = 200 < 250, margin = 170 >= 50.
    assert_eq!(lease_lapse_cutoff_ms(80, 250), 225);

    // CLOCK_BOOTTIME jumps +5000 ms across suspend during poll -> lease treated as lapsed,
    // clamps to safe, and runs a FULL locked-to-unlocked transaction before raising again!
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    // 1. Steady-state renewal at +85 ms (no lapse).
    ops.push(85, LeaseEvent::Timeout);
    // 2. System suspends for 5000 ms on CLOCK_BOOTTIME!
    ops.push(5000, LeaseEvent::Timeout);
    // 3. Stop cleanly after full re-unlock transaction completes.
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops).expect("suspend lapse recovery ok");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(
        ops.unlocked_count, 3,
        "expected initial unlock + 1 steady renewal + 1 post-suspend full re-unlock"
    );
    // Verify the exact transition across the 5000 ms suspend jump:
    // after the 2nd ping_unlock, lapse triggers refresh_locked -> clamp_safe -> revoke_unlock -> full I4 (refresh_locked, clamp_verify, ping_unlock, refresh_unlocked, write_ceiling).
    let second_ping_idx = ops
        .ops
        .iter()
        .enumerate()
        .filter(|(_, op)| *op == "ping_unlock")
        .nth(1)
        .unwrap()
        .0;
    let after_suspend = &ops.ops[second_ping_idx + 1..];
    assert_eq!(
        &after_suspend[..8],
        &[
            "refresh_locked",
            "clamp_safe",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
        ],
        "post-suspend sequence must re-lock, clamp, revoke, and execute full I4 transaction: {after_suspend:?}"
    );
}

// ============================================================================
// I7: Unreadable machine identity fails non-zero; transient ALSA faults back off
// ============================================================================

#[test]
fn test_i7_unreadable_machine_identity_and_transient_backoff() {
    let dir = temp_test_dir("ident");
    let missing_dt = dir.join("no-dt");
    let missing_dmi = dir.join("no-dmi");

    // Neither DT nor DMI exists -> MUST return Err (never Ok(empty) -> exit 0!).
    assert!(read_machine_ids_from(&missing_dt, &missing_dmi).is_err());

    // Empty files also return Err.
    let empty_dt = dir.join("empty-dt");
    let empty_dmi = dir.join("empty-dmi");
    fs::write(&empty_dt, b"\0\0").unwrap();
    fs::write(&empty_dmi, b"   \n").unwrap();
    assert!(read_machine_ids_from(&empty_dt, &empty_dmi).is_err());

    // Valid DT + DMI reads cleanly in priority order.
    let dt = dir.join("dt");
    let dmi = dir.join("dmi");
    fs::write(&dt, b"vendor,board-1\0vendor,soc\0").unwrap();
    fs::write(&dmi, b"Synthetic VM\n").unwrap();
    let ids = read_machine_ids_from(&dt, &dmi).unwrap();
    assert_eq!(ids, vec!["vendor,board-1", "vendor,soc", "Synthetic VM"]);

    // Transient ALSA fault stays in-service clamped with bounded backoff and recovers!
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    ops.fail_ping_once = Some(LeaseError::Transient("ESTRPIPE during resume".to_string()));
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });
    let exit = run_lease_loop(&profile, &mut ops).expect("transient fault must recover");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(ops.backoff_sleeps, vec![100]);
    assert_eq!(ops.unlocked_count, 1, "recovered and unlocked after backoff");

    let _ = fs::remove_dir_all(&dir);
}

// ============================================================================
// I8: Ambiguous profiles refused, unreadable card IDs refused, negative activity rejected
// ============================================================================

#[test]
fn test_i8_ambiguous_profiles_card_discovery_and_activity_decoding() {
    // Two profiles claiming the same machine identifier -> MUST return Err!
    let p1 = SpeakerProfile::from_json_str(&valid_profile_json("prof-1", "vendor,shared")).unwrap();
    let p2 = SpeakerProfile::from_json_str(&valid_profile_json("prof-2", "vendor,shared")).unwrap();
    let p_dmi =
        SpeakerProfile::from_json_str(&valid_profile_json("prof-dmi", "Generic PC")).unwrap();

    let err = match_profile(&[p1.clone(), p2.clone()], &["vendor,shared".to_string()])
        .expect_err("duplicate machine claim must be refused");
    assert!(err.contains("ambiguous"));

    // Two profiles claiming the same machine via different IDs are refused (F5/I8); unique match & no match work cleanly.
    let pair = [p_dmi.clone(), p1.clone()];
    assert!(
        match_profile(
            &pair,
            &["vendor,shared".to_string(), "Generic PC".to_string()],
        )
        .is_err(),
        "two profiles claiming one machine via different IDs must be refused"
    );
    let single_hit = match_profile(&pair, &["vendor,shared".to_string()])
        .unwrap()
        .unwrap();
    assert_eq!(single_hit.id, "prof-1");
    assert!(match_profile(&[p1], &["vendor,other".to_string()])
        .unwrap()
        .is_none());

    // Activity decoding: ONLY raw == 0 is idle; negative and invalid values rejected!
    assert_eq!(decode_activity_rate(SNDRV_CTL_ELEM_TYPE_BOOLEAN, 0).unwrap(), 0);
    assert_eq!(decode_activity_rate(SNDRV_CTL_ELEM_TYPE_BOOLEAN, 1).unwrap(), 1);
    assert!(decode_activity_rate(SNDRV_CTL_ELEM_TYPE_BOOLEAN, -1).is_err());
    assert!(decode_activity_rate(SNDRV_CTL_ELEM_TYPE_BOOLEAN, 2).is_err());

    assert_eq!(decode_activity_rate(SNDRV_CTL_ELEM_TYPE_INTEGER, 0).unwrap(), 0);
    assert_eq!(
        decode_activity_rate(SNDRV_CTL_ELEM_TYPE_INTEGER, 48_000).unwrap(),
        48_000
    );
    assert!(decode_activity_rate(SNDRV_CTL_ELEM_TYPE_INTEGER, -1).is_err());
    assert!(decode_activity_rate(SNDRV_CTL_ELEM_TYPE_INTEGER, -100).is_err());
    assert!(decode_activity_rate(SNDRV_CTL_ELEM_TYPE_INTEGER, 123).is_err());

    // Card discovery: exact match only, rejects duplicate cards, rejects unreadable card id!
    let dir = temp_test_dir("cards");
    let sound = dir.join("sound");
    fs::create_dir_all(sound.join("card0")).unwrap();
    fs::create_dir_all(sound.join("card1")).unwrap();
    fs::write(sound.join("card0/id"), "SynthCard\n").unwrap();
    // card1 has missing/unreadable `id` -> must NOT be silently skipped!
    assert!(find_alsa_card_in(&sound, "SynthCard").is_err());

    fs::write(sound.join("card1/id"), "OtherCard\n").unwrap();
    assert_eq!(find_alsa_card_in(&sound, "SynthCard").unwrap(), 0);
    assert!(find_alsa_card_in(&sound, "Synth").is_err()); // no substring match

    // Duplicate card ID -> ambiguous Err.
    fs::write(sound.join("card1/id"), "SynthCard\n").unwrap();
    assert!(find_alsa_card_in(&sound, "SynthCard").is_err());

    let _ = fs::remove_dir_all(&dir);
}

// ============================================================================
// JSON, directory security, ALSA helpers, and CLI checks
// ============================================================================

#[test]
fn test_strict_json_and_profile_directory_security() {
    assert!(json::parse(r#"{"a": 1, "a": 2}"#).is_err());
    assert!(json::parse(r#"{"a": 1} extra"#).is_err());
    let deep = "[".repeat(40) + &"]".repeat(40);
    assert!(json::parse(&deep).is_err());

    // Legacy removed thermal/excursion/IV-sense fields rejected as unknown.
    let legacy = build_profile_json(
        "legacy",
        "v,m",
        "Synth Vol",
        "SynthCard",
        "-24.0",
        Some("-11.0"),
        "0.5",
        &GuardParams::default(),
        r#"
  "sense_channels": 4,"#,
    );
    assert!(SpeakerProfile::from_json_str(&legacy).is_err());

    // Missing max_gain_db rejected.
    let no_max = build_profile_json(
        "nomax",
        "v,m",
        "Synth Vol",
        "SynthCard",
        "-24.0",
        None,
        "0.5",
        &GuardParams::default(),
        "",
    );
    assert!(SpeakerProfile::from_json_str(&no_max).is_err());

    // Directory search order, duplicate IDs, oversized, symlink, corrupt JSON.
    let root = temp_test_dir("dirs");
    let variants = root.join("variants");
    let v_b = variants.join("beta").join("audio-dsp");
    let v_a = variants.join("alpha").join("audio-dsp");
    let fallback = root.join("fallback");
    fs::create_dir_all(&v_b).unwrap();
    fs::create_dir_all(&v_a).unwrap();
    fs::create_dir_all(&fallback).unwrap();

    let dirs = collect_default_profile_dirs(&variants, &fallback).unwrap();
    assert_eq!(dirs, vec![v_a.clone(), v_b.clone(), fallback.clone()]);

    fs::write(v_a.join("a.json"), valid_profile_json("prof-a", "vendor,a")).unwrap();
    fs::write(
        fallback.join("f.json"),
        valid_profile_json("prof-f", "vendor,f"),
    )
    .unwrap();
    assert_eq!(load_profiles_from_dirs(&dirs, false).unwrap().len(), 2);

    fs::write(v_b.join("dup.json"), valid_profile_json("prof-a", "vendor,b")).unwrap();
    assert!(load_profiles_from_dirs(&dirs, false).is_err());
    fs::remove_file(v_b.join("dup.json")).unwrap();

    let big_dir = root.join("big");
    fs::create_dir_all(&big_dir).unwrap();
    fs::write(big_dir.join("big.json"), format!("{}{{}}", " ".repeat(MAX_PROFILE_BYTES + 16)))
        .unwrap();
    assert!(load_profiles(Some(&big_dir)).is_err());

    #[cfg(unix)]
    {
        let sym_dir = root.join("sym");
        fs::create_dir_all(&sym_dir).unwrap();
        std::os::unix::fs::symlink(v_a.join("a.json"), sym_dir.join("link.json")).unwrap();
        assert!(load_profiles(Some(&sym_dir)).is_err());
    }

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_alsa_slot_counts_and_unlock_magic() {
    assert_eq!(
        validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER, 128, "vol").unwrap(),
        128
    );
    assert!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER, 0, "vol").is_err());
    assert!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER, 129, "vol").is_err());
    assert_eq!(
        validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER64, 64, "vol64").unwrap(),
        64
    );
    assert!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER64, 65, "vol64").is_err());

    assert_eq!(
        unlock_magic_for_range(TEST_UNLOCK_MAGIC, 0, i64::from(u32::MAX)).unwrap(),
        i64::from(TEST_UNLOCK_MAGIC)
    );
    assert_eq!(
        unlock_magic_for_range(TEST_UNLOCK_MAGIC, i64::from(i32::MIN), i64::from(i32::MAX))
            .unwrap(),
        i64::from(TEST_UNLOCK_MAGIC as i32)
    );
    assert!(unlock_magic_for_range(TEST_UNLOCK_MAGIC, 0, 100).is_err());

    let info = SndCtlElemInfo {
        elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
        value: SndCtlElemInfoValue {
            integer: SndCtlElemInfoInteger {
                min: 0,
                max: 201,
                step: 1,
            },
        },
        ..SndCtlElemInfo::default()
    };
    assert_eq!(info.integer_range(), Some((0, 201, 1)));
}

#[test]
fn test_cli_behavior_and_exit_codes() {
    let bin = env!("CARGO_BIN_EXE_rouge-audio-dsp");
    let dir = temp_test_dir("cli");

    let help = Command::new(bin).arg("--help").output().expect("run --help");
    assert_eq!(help.status.code(), Some(0));

    let unk = Command::new(bin).arg("--mock").output().expect("run unknown");
    assert_eq!(unk.status.code(), Some(2));

    let has_sysfs_identity = read_system_machine_ids().is_ok();
    let chk = Command::new(bin)
        .args(["--profiles-dir", dir.to_str().unwrap(), "--check-profile"])
        .output()
        .expect("run --check-profile");
    let run = Command::new(bin)
        .args(["--profiles-dir", dir.to_str().unwrap()])
        .output()
        .expect("run no-profile");

    if has_sysfs_identity {
        assert_eq!(chk.status.code(), Some(0));
        assert_eq!(String::from_utf8_lossy(&chk.stdout).trim(), "none");
        assert_eq!(run.status.code(), Some(0));
        let combined = format!(
            "{}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(combined.contains("no matching speaker protection profile for this machine; exiting"));
    } else {
        // I7: In sandboxes without DT/DMI sysfs, missing machine identity must exit non-zero!
        assert_eq!(chk.status.code(), Some(1));
        assert_eq!(run.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&run.stderr).contains("could not read machine identity"));
    }

    fs::write(dir.join("broken.json"), "{").unwrap();
    let bad = Command::new(bin)
        .args(["--profiles-dir", dir.to_str().unwrap(), "--check-profile"])
        .output()
        .expect("run corrupt");
    assert_eq!(bad.status.code(), Some(1));

    let _ = fs::remove_dir_all(&dir);
}

// ============================================================================
// F1 / F5 / F6 / F8: Mutation-proof state-machine, readback, and identity tests
// ============================================================================

#[test]
fn test_f1_steady_renewal_refreshes_and_writes_ceiling_before_ping() {
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    ops.push(85, LeaseEvent::Timeout); // triggers steady renewal (85 >= 80, < 225)
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops).expect("steady renewal ok");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(
        ops.ops,
        vec![
            // I3 startup
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            // I4 first unlock
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // Steady renewal MUST refresh unlocked ranges AND write ceiling BEFORE ping_unlock
            "refresh_unlocked",
            "write_ceiling",
            "ping_unlock",
            // Clean stop rollback
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

#[test]
fn test_f1_first_unlock_lapse_after_ping_rolls_back() {
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    // First ping stalls 230 ms (>= lapse_ms=225) -> MUST rollback and re-run I4 without raising!
    ops.advance_ms_on_ping.push_back(230);
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops).expect("first-unlock post-ping lapse recovers");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(
        ops.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            // First attempt: ping_unlock stalls >= lapse_ms -> immediate rollback (NO refresh_unlocked/write_ceiling!)
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_locked",
            "clamp_safe",
            "revoke_unlock",
            // Second attempt: clean full I4 transaction
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // Stop
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

#[test]
fn test_f1_steady_renewal_lapse_before_ceiling_write_rolls_back() {
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    // Call #1 (first unlock) advances 0 ms; Call #2 (steady renewal refresh_ranges(true)) stalls 170 ms
    // after poll (+85 ms) => 85 + 170 = 255 ms >= 250 ms (kernel lease EXPIRED!).
    // F5 lapse check MUST catch this BEFORE write_ceiling_gain() and bare ping_unlock()!
    ops.advance_ms_on_refresh_unlocked.push_back(0);
    ops.advance_ms_on_refresh_unlocked.push_back(170);
    ops.push(85, LeaseEvent::Timeout);
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops).expect("F5 pre-ceiling lapse recovers cleanly");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(
        ops.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // Steady renewal: refresh_unlocked stalls past lapse -> rollback, NO write_ceiling or bare ping!
            "refresh_unlocked",
            "refresh_locked",
            "clamp_safe",
            "revoke_unlock",
            // Full I4 re-unlock
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

#[test]
fn test_f1_steady_renewal_lapse_before_ping_rolls_back() {
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    // Call #1 (first unlock ceiling write) advances 0 ms; Call #2 (steady renewal ceiling write)
    // stalls 170 ms after poll (+85 ms) => 255 ms >= 250 ms (kernel lease EXPIRED!).
    // Pre-ping lapse check MUST rollback BEFORE bare ping_unlock()!
    ops.advance_ms_on_ceiling_write.push_back(0);
    ops.advance_ms_on_ceiling_write.push_back(170);
    ops.push(85, LeaseEvent::Timeout);
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops).expect("pre-ping lapse recovers cleanly");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(
        ops.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // Steady renewal: write_ceiling stalls past lapse -> rollback, NO bare ping_unlock!
            "refresh_unlocked",
            "write_ceiling",
            "refresh_locked",
            "clamp_safe",
            "revoke_unlock",
            // Full I4 re-unlock
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

#[test]
fn test_f1_steady_renewal_lapse_after_ping_and_t_before_choice() {
    let profile = sample_two_driver_profile(false);

    // Part A: Steady renewal ping_unlock stalls 230 ms (>= lapse_ms=225) -> MUST rollback and re-run I4!
    let mut ops = FakeLeaseOps::new(false);
    ops.advance_ms_on_ping.push_back(0);
    ops.advance_ms_on_ping.push_back(230);
    ops.push(85, LeaseEvent::Timeout);
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops).expect("steady post-ping lapse recovers");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(
        ops.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // Steady renewal: ping_unlock stalls >= lapse_ms -> immediate rollback + full I4
            "refresh_unlocked",
            "write_ceiling",
            "ping_unlock",
            "refresh_locked",
            "clamp_safe",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );

    // Part B: Verify conservative pre-ping `t_before` (NOT `t_after`) is recorded!
    // First ping starts at t_before=1000 and takes 50 ms (t_after=1050 < 1225 -> ok).
    // Next poll advances 180 ms -> now=1230:
    //   - relative to t_before (1000): 1230 - 1000 = 230 >= 225 -> MUST treat as lapsed & run full I4!
    //   - relative to t_after (1050): 1230 - 1050 = 180 < 225 -> would NOT lapse!
    let mut ops_tb = FakeLeaseOps::new(false);
    ops_tb.advance_ms_on_ping.push_back(50);
    ops_tb.push(180, LeaseEvent::Timeout);
    ops_tb.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });
    let exit_tb = run_lease_loop(&profile, &mut ops_tb).expect("t_before lapse check ok");
    assert_eq!(exit_tb, LeaseExit::Stop);
    assert_eq!(
        ops_tb.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // Must rollback using t_before (1000), NOT do a steady renewal!
            "refresh_locked",
            "clamp_safe",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );

    // Part C: Prove the post-ping steady-renewal lapse check (lib.rs:222) runs
    // immediately after ping_unlock rather than deferring to the top-of-loop check:
    // when ping #2 stalls >= lapse_ms AND stop arrives during that ping, line 222
    // refreshes locked ranges before rolling back (top-of-loop stop would skip refresh_locked).
    let mut ops_c = FakeLeaseOps::new(false);
    ops_c.advance_ms_on_ping.push_back(0);
    ops_c.advance_ms_on_ping.push_back(230);
    ops_c.stop_on_ping_call = Some(2);
    ops_c.push(85, LeaseEvent::Timeout);
    let exit_c = run_lease_loop(&profile, &mut ops_c).expect("steady post-ping lapse + stop ok");
    assert_eq!(exit_c, LeaseExit::Stop);
    assert!(!ops_c.kernel_unlocked);
    assert_eq!(
        ops_c.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "refresh_unlocked",
            "write_ceiling",
            "ping_unlock",
            "refresh_locked",
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

#[test]
fn test_f1_activity_idle_while_unlocked_rolls_back() {
    let profile = sample_two_driver_profile(true);
    let mut ops = FakeLeaseOps::new(true);
    ops.activity_active = true;
    // Step 1 (while unlocked): playback goes idle!
    ops.steps.push_back(ScriptStep {
        advance_ms: 20,
        event: LeaseEvent::ControlWakeup,
        set_activity: Some(false),
        set_stop: false,
    });
    // Step 2 (while idle): playback resumes!
    ops.steps.push_back(ScriptStep {
        advance_ms: 500,
        event: LeaseEvent::ControlWakeup,
        set_activity: Some(true),
        set_stop: false,
    });
    // Step 3 (while re-unlocked): stop cleanly.
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops).expect("idle rollback and resume ok");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(
        ops.ops,
        vec![
            // I3 startup
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            // First unlock while active
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // Playback flips idle -> MUST immediately rollback (clamp_safe + revoke_unlock)!
            "clamp_safe",
            "revoke_unlock",
            // Playback resumes -> full I4 transaction
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // Stop
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

#[test]
fn test_f1_control_info_changed_refreshes_and_handles_lapse_and_stop() {
    let profile = sample_two_driver_profile(false);

    // Subcase A: normal ControlInfoChanged while lease is live -> refresh_unlocked + write_ceiling.
    let mut ops_a = FakeLeaseOps::new(false);
    ops_a.push(20, LeaseEvent::ControlInfoChanged);
    ops_a.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });
    assert_eq!(run_lease_loop(&profile, &mut ops_a).unwrap(), LeaseExit::Stop);
    assert_eq!(
        ops_a.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // ControlInfoChanged refreshes unlocked ranges and re-writes ceiling!
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );

    // Subcase B: ControlInfoChanged arrives after lapse (300 ms >= 225 ms) -> rollback + full I4 (no write_ceiling!).
    let mut ops_b = FakeLeaseOps::new(false);
    ops_b.push(300, LeaseEvent::ControlInfoChanged);
    ops_b.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });
    assert_eq!(run_lease_loop(&profile, &mut ops_b).unwrap(), LeaseExit::Stop);
    assert_eq!(
        ops_b.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // Lapsed ControlInfoChanged rolls back cleanly without calling refresh_unlocked/write_ceiling
            "refresh_locked",
            "clamp_safe",
            "revoke_unlock",
            // Full I4 re-unlock
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );

    // Subcase C: stop arrives during ControlInfoChanged's refresh_ranges(true) -> rollback, NO write_ceiling, Exit::Stop!
    let mut ops_c = FakeLeaseOps::new(false);
    ops_c.stop_on_refresh_unlocked_call = Some(2); // 1st is first-unlock, 2nd is ControlInfoChanged
    ops_c.push(20, LeaseEvent::ControlInfoChanged);
    assert_eq!(run_lease_loop(&profile, &mut ops_c).unwrap(), LeaseExit::Stop);
    assert_eq!(
        ops_c.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "refresh_unlocked",
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

#[test]
fn test_f1_card_lost_rolls_back_and_returns_card_lost() {
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    ops.push(20, LeaseEvent::CardLost("control removed".to_string()));

    let exit = run_lease_loop(&profile, &mut ops).expect("CardLost returns Ok(LeaseExit::CardLost)");
    assert_eq!(exit, LeaseExit::CardLost("control removed".to_string()));
    assert!(!ops.kernel_unlocked);
    assert_eq!(
        ops.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

#[test]
fn test_f1_transient_fault_event_rolls_back_backs_off_and_recovers() {
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    ops.push(20, LeaseEvent::TransientFault("POLLERR 0x8".to_string()));
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops).expect("TransientFault recovers");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(ops.backoff_sleeps, vec![100]);
    assert_eq!(
        ops.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // TransientFault while unlocked -> rollback + backoff + full I4 re-unlock
            "clamp_safe",
            "revoke_unlock",
            "backoff:100",
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}

#[test]
fn test_f1_readback_verification_mismatches_on_clamp_and_ceiling() {
    let tlv = TlvDbScale {
        min_cdb: -10050,
        step_cdb: 50,
        min_is_mute: false,
    };
    let make_ctls = || {
        vec![
            VolumeControl {
                id: make_ctl_id(10, "Synth Left Volume"),
                elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
                count: 2,
                min: 0,
                max: 201,
                raw_step: 1,
                tlv,
            },
            VolumeControl {
                id: make_ctl_id(11, "Synth Right Volume"),
                elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
                count: 2,
                min: 0,
                max: 201,
                raw_step: 1,
                tlv,
            },
        ]
    };

    // Direct verify_ctl_readback checks: exact match, numid mismatch, slot value mismatch.
    let ctls = make_ctls();
    let mut ok_val = SndCtlElemValue {
        id: ctls[0].id,
        ..SndCtlElemValue::default()
    };
    ok_val.set_int_slot(ctls[0].elem_type, 0, 153);
    ok_val.set_int_slot(ctls[0].elem_type, 1, 153);
    assert!(verify_ctl_readback(&ctls[0], &ok_val, 153).is_ok());

    let mut wrong_numid = ok_val;
    wrong_numid.id.numid = 999;
    assert!(verify_ctl_readback(&ctls[0], &wrong_numid, 153)
        .unwrap_err()
        .contains("numid mismatch"));

    let mut wrong_slot = ok_val;
    wrong_slot.set_int_slot(ctls[0].elem_type, 1, 180);
    assert!(verify_ctl_readback(&ctls[0], &wrong_slot, 153)
        .unwrap_err()
        .contains("readback mismatch"));

    // clamp_controls_to_safe fails on slot mismatch AND on numid mismatch.
    let mut c1 = make_ctls();
    let err_slot = clamp_controls_to_safe(
        &mut c1,
        -2400,
        -1100,
        true,
        |_ctl, _, _| Ok(153),
        |ctl| {
            let mut v = SndCtlElemValue {
                id: ctl.id,
                ..SndCtlElemValue::default()
            };
            v.set_int_slot(ctl.elem_type, 0, 153);
            v.set_int_slot(ctl.elem_type, 1, 200); // wrong slot!
            Ok(v)
        },
    )
    .expect_err("clamp readback slot mismatch must fail");
    assert!(err_slot.contains("readback mismatch"));

    let mut c2 = make_ctls();
    let err_id = clamp_controls_to_safe(
        &mut c2,
        -2400,
        -1100,
        true,
        |_ctl, _, _| Ok(153),
        |ctl| {
            let mut v = SndCtlElemValue {
                id: ctl.id,
                ..SndCtlElemValue::default()
            };
            v.id.numid = 777; // wrong numid!
            v.set_int_slot(ctl.elem_type, 0, 153);
            v.set_int_slot(ctl.elem_type, 1, 153);
            Ok(v)
        },
    )
    .expect_err("clamp readback numid mismatch must fail");
    assert!(err_id.contains("numid mismatch"));

    // F6: raise_controls_to_ceiling fails on slot mismatch & numid mismatch, stopping IMMEDIATELY before control 2!
    let mut written_ids = Vec::new();
    let err_ceil_slot = raise_controls_to_ceiling(
        &ctls,
        -2400,
        -1100,
        |ctl, _| {
            written_ids.push(ctl.id.numid);
            Ok(())
        },
        |ctl| {
            let mut v = SndCtlElemValue {
                id: ctl.id,
                ..SndCtlElemValue::default()
            };
            v.set_int_slot(ctl.elem_type, 0, 179);
            v.set_int_slot(ctl.elem_type, 1, 190); // louder than ceiling!
            Ok(v)
        },
    )
    .expect_err("ceiling readback slot mismatch must fail");
    assert!(err_ceil_slot.contains("readback mismatch"));
    assert_eq!(written_ids, vec![10], "must stop before raising 2nd control");

    let mut written_ids2 = Vec::new();
    let err_ceil_id = raise_controls_to_ceiling(
        &ctls,
        -2400,
        -1100,
        |ctl, _| {
            written_ids2.push(ctl.id.numid);
            Ok(())
        },
        |ctl| {
            let mut v = SndCtlElemValue {
                id: ctl.id,
                ..SndCtlElemValue::default()
            };
            v.id.numid = 888;
            v.set_int_slot(ctl.elem_type, 0, 179);
            v.set_int_slot(ctl.elem_type, 1, 179);
            Ok(v)
        },
    )
    .expect_err("ceiling readback numid mismatch must fail");
    assert!(err_ceil_id.contains("numid mismatch"));
    assert_eq!(written_ids2, vec![10]);
}

#[test]
fn test_f8_machine_id_read_error_not_hidden_by_other_source() {
    let dir = temp_test_dir("f8-ident");
    let valid_dmi = dir.join("dmi");
    let valid_dt = dir.join("dt");
    let unreadable_dir = dir.join("as_dir");
    let missing = dir.join("missing");
    fs::write(&valid_dmi, b"Synthetic VM\n").unwrap();
    fs::write(&valid_dt, b"vendor,board\0").unwrap();
    fs::create_dir_all(&unreadable_dir).unwrap();

    // Reading a directory returns EISDIR (not NotFound) -> MUST fail even when the other source is valid!
    assert!(
        read_machine_ids_from(&unreadable_dir, &valid_dmi).is_err(),
        "DT read error must never be hidden by valid DMI"
    );
    assert!(
        read_machine_ids_from(&valid_dt, &unreadable_dir).is_err(),
        "DMI read error must never be hidden by valid DT"
    );

    // Invalid UTF-8 in DMI MUST fail even when DT succeeded!
    let bad_utf8_dmi = dir.join("bad_utf8_dmi");
    fs::write(&bad_utf8_dmi, [0xff, 0xfe, 0x00]).unwrap();
    assert!(
        read_machine_ids_from(&valid_dt, &bad_utf8_dmi).is_err(),
        "DMI invalid UTF-8 must not be hidden by valid DT"
    );

    // Only NotFound falls back cleanly to the other source.
    assert_eq!(
        read_machine_ids_from(&missing, &valid_dmi).unwrap(),
        vec!["Synthetic VM"]
    );
    assert_eq!(
        read_machine_ids_from(&valid_dt, &missing).unwrap(),
        vec!["vendor,board"]
    );

    let _ = fs::remove_dir_all(&dir);
}

// ============================================================================
// Linux LP64 backend tests (F1 items 11, 13, 14, 15 + F2 + F3 + F4 + F6)
// ============================================================================

#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_endian = "little",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
mod linux_backend_tests {
    use super::*;
    use rouge_audio_dsp::alsa::linux::{
        drain_ctl_events, monotonic_ns, run_service_with_reprobe, wait_monotonic_ns,
        write_safe_ctl_with, AlsaControlGuard, CtlBackend, DrainOutcome,
    };
    use rouge_audio_dsp::alsa::{
        SndCtlCardInfo, SndCtlElemList, SndCtlEvent, SndCtlEventElem, SndCtlTlvBuf,
        SNDRV_CTL_ELEM_ACCESS_TLV_READ, SNDRV_CTL_EVENT_MASK_INFO, SNDRV_CTL_EVENT_MASK_REMOVE,
        SNDRV_CTL_EVENT_MASK_TLV, SNDRV_CTL_EVENT_MASK_VALUE,
    };
    use std::cell::RefCell;
    use std::ffi::c_int;
    use std::fs::File;
    use std::io::{self, Write};
    use std::os::fd::FromRawFd;
    use std::rc::Rc;

    const EINVAL_LINUX: i32 = 22;
    const EIO_LINUX: i32 = 5;
    const O_NONBLOCK_LINUX: c_int = 0o4000;

    extern "C" {
        fn pipe2(fds: *mut c_int, flags: c_int) -> c_int;
        fn read(fd: c_int, buf: *mut std::ffi::c_void, count: usize) -> isize;
    }

    struct FakeCtlState {
        card: i32,
        card_id: String,
        unlock_min: i64,
        vol_max: i64,
        mono_ns: u128,
        ops: Vec<String>,
        values: std::collections::HashMap<u32, i64>,
        fail_vol_write_einval_once: bool,
        shrink_vol_max_on_einval: Option<i64>,
        fail_vol_write_ebusy_id: Option<u32>,
        fail_elem_info_id: Option<u32>,
        fail_revoke_eio: bool,
        readback_override: Option<(u32, i64)>,
        held_monotonic_ns: Vec<u128>,
        fd_open: Rc<std::cell::Cell<bool>>,
    }

    impl FakeCtlState {
        fn new(unlock_min: i64) -> Rc<RefCell<Self>> {
            Rc::new(RefCell::new(Self {
                card: 0,
                card_id: "SynthCard".to_string(),
                unlock_min,
                vol_max: 201,
                mono_ns: 5_000_000_000,
                ops: Vec::new(),
                values: std::collections::HashMap::new(),
                fail_vol_write_einval_once: false,
                shrink_vol_max_on_einval: None,
                fail_vol_write_ebusy_id: None,
                fail_elem_info_id: None,
                fail_revoke_eio: false,
                readback_override: None,
                held_monotonic_ns: Vec::new(),
                fd_open: Rc::new(std::cell::Cell::new(true)),
            }))
        }
    }

    struct FakeCtlBackend(Rc<RefCell<FakeCtlState>>);

    impl Drop for FakeCtlBackend {
        fn drop(&mut self) {
            self.0.borrow().fd_open.set(false);
        }
    }

    impl FakeCtlBackend {
        fn elems() -> Vec<SndCtlElemId> {
            vec![
                make_ctl_id(1, "Synth Guard Unlock"),
                make_ctl_id(10, "Synth Left Volume"),
                make_ctl_id(11, "Synth Right Volume"),
            ]
        }
    }

    impl CtlBackend for FakeCtlBackend {
        fn raw_fd(&self) -> c_int { -1 }

        fn card_info(&self, ci: &mut SndCtlCardInfo) -> io::Result<()> {
            let mut s = self.0.borrow_mut();
            s.ops.push("card_info".to_string());
            ci.card = s.card;
            let b = s.card_id.as_bytes();
            ci.id[..b.len()].copy_from_slice(b);
            Ok(())
        }

        fn elem_list(&self, list: &mut SndCtlElemList) -> io::Result<()> {
            let elems = Self::elems();
            let mut s = self.0.borrow_mut();
            list.count = elems.len() as u32;
            if list.space > 0 {
                s.ops.push("elem_list".to_string());
                let n = (list.space as usize).min(elems.len());
                // SAFETY: `list.pids` points to caller's Vec of length `list.space`.
                unsafe {
                    std::ptr::copy_nonoverlapping(elems.as_ptr(), list.pids, n);
                }
                list.used = n as u32;
            }
            Ok(())
        }

        fn elem_info(&self, info: &mut SndCtlElemInfo) -> io::Result<()> {
            let s = self.0.borrow();
            if s.fail_elem_info_id == Some(info.id.numid) {
                return Err(io::Error::from_raw_os_error(EIO_LINUX));
            }
            match info.id.numid {
                1 => {
                    info.elem_type = SNDRV_CTL_ELEM_TYPE_INTEGER;
                    info.count = 1;
                    info.value.integer = SndCtlElemInfoInteger {
                        min: s.unlock_min,
                        max: i64::from(u32::MAX),
                        step: 1,
                    };
                }
                10 | 11 => {
                    info.elem_type = SNDRV_CTL_ELEM_TYPE_INTEGER;
                    info.access = SNDRV_CTL_ELEM_ACCESS_TLV_READ;
                    info.count = 2;
                    info.value.integer = SndCtlElemInfoInteger {
                        min: 0,
                        max: s.vol_max,
                        step: 1,
                    };
                }
                other => panic!("unexpected elem_info numid {other}"),
            }
            Ok(())
        }

        fn tlv_read(&self, buf: &mut SndCtlTlvBuf) -> io::Result<()> {
            buf.length = 16;
            buf.tlv[0] = SNDRV_CTL_TLVT_DB_SCALE;
            buf.tlv[1] = 8;
            buf.tlv[2] = (-10050i32) as u32;
            buf.tlv[3] = 50;
            Ok(())
        }

        fn elem_read(&self, val: &mut SndCtlElemValue) -> io::Result<()> {
            let mut s = self.0.borrow_mut();
            let numid = val.id.numid;
            s.ops.push(format!("read:{numid}"));
            let v = match s.readback_override {
                Some((ov_id, ov_val)) if ov_id == numid => ov_val,
                _ => *s.values.get(&numid).unwrap_or(&0),
            };
            val.set_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER, 0, v);
            val.set_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER, 1, v);
            Ok(())
        }

        fn elem_write(&self, val: &mut SndCtlElemValue) -> io::Result<()> {
            let mut s = self.0.borrow_mut();
            let numid = val.id.numid;
            let v = val.get_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER, 0);
            if numid == 1 && v == 0 {
                if s.fail_revoke_eio {
                    s.ops.push("revoke_fail".to_string());
                    return Err(io::Error::from_raw_os_error(EIO_LINUX));
                }
                s.ops.push("revoke:0".to_string());
                s.values.insert(numid, v);
                return Ok(());
            }
            if s.fail_vol_write_ebusy_id == Some(numid) {
                s.ops.push(format!("write_ebusy:{numid}={v}"));
                return Err(io::Error::from_raw_os_error(16)); // EBUSY
            }
            if (numid == 10 || numid == 11) && s.fail_vol_write_einval_once {
                s.fail_vol_write_einval_once = false;
                if let Some(new_max) = s.shrink_vol_max_on_einval {
                    s.vol_max = new_max;
                }
                s.ops.push(format!("write_einval:{numid}={v}"));
                return Err(io::Error::from_raw_os_error(EINVAL_LINUX));
            }
            s.ops.push(format!("write:{numid}={v}"));
            s.values.insert(numid, v);
            Ok(())
        }

        fn elem_write_once(&self, val: &mut SndCtlElemValue) -> io::Result<()> {
            let mut s = self.0.borrow_mut();
            let numid = val.id.numid;
            let v = val.get_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER, 0);
            s.ops.push(format!("ping:{numid}={v}"));
            s.values.insert(numid, v);
            Ok(())
        }

        fn elem_lock(&self, id: &mut SndCtlElemId) -> io::Result<()> {
            self.0.borrow_mut().ops.push(format!("lock:{}", id.numid));
            Ok(())
        }

        fn elem_unlock(&self, id: &mut SndCtlElemId) -> io::Result<()> {
            self.0.borrow_mut().ops.push(format!("unlock:{}", id.numid));
            Ok(())
        }

        fn subscribe_events(&self, _sub: &mut c_int) -> io::Result<()> {
            self.0.borrow_mut().ops.push("subscribe".to_string());
            Ok(())
        }

        fn monotonic_ns(&self) -> Result<u128, String> {
            Ok(self.0.borrow().mono_ns)
        }

        fn wait_monotonic_ns(&self, ns: u128) {
            let mut s = self.0.borrow_mut();
            s.ops.push(format!("wait_monotonic_ns:{ns}"));
            s.held_monotonic_ns.push(ns);
            s.mono_ns = s.mono_ns.saturating_add(ns);
        }
    }

    #[test]
    fn test_f1_write_safe_ctl_with_real_einval_refresh_retry() {
        let tlv = TlvDbScale {
            min_cdb: -10050,
            step_cdb: 50,
            min_is_mute: false,
        };
        let mut ctl = VolumeControl {
            id: make_ctl_id(10, "Synth Left Volume"),
            elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
            count: 2,
            min: 0,
            max: 201,
            raw_step: 1,
            tlv,
        };

        // Call real production `write_safe_ctl_with`:
        // attempt 0 sees unlocked max=201 -> writes 153 -> kernel returns EINVAL (relocked to max=140);
        // attempt 1 re-queries max=140 -> writes 140 -> Ok(140)!
        let mut queries = 0usize;
        let mut written = Vec::new();
        let raw = write_safe_ctl_with(
            &mut ctl,
            -2400,
            -1100,
            |id| {
                queries += 1;
                Ok(VolumeControl {
                    id,
                    elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
                    count: 2,
                    min: 0,
                    max: if queries == 1 { 201 } else { 140 },
                    raw_step: 1,
                    tlv,
                })
            },
            |val| {
                let r = val.get_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER, 0);
                written.push(r);
                if written.len() == 1 {
                    Err(io::Error::from_raw_os_error(EINVAL_LINUX))
                } else {
                    Ok(())
                }
            },
        )
        .expect("real EINVAL refresh-and-retry must succeed");
        assert_eq!(queries, 2);
        assert_eq!(written, vec![153, 140]);
        assert_eq!(raw, 140);
        assert_eq!(ctl.max, 140);

        // Second consecutive EINVAL must fail Fatal (bounded to 1 retry).
        let snap = ctl;
        let err = write_safe_ctl_with(
            &mut ctl,
            -2400,
            -1100,
            |id| Ok(VolumeControl { id, ..snap }),
            |_| Err(io::Error::from_raw_os_error(EINVAL_LINUX)),
        )
        .expect_err("persistent EINVAL must fail");
        assert!(matches!(err, LeaseError::Fatal(_)));

        // Also exercise through real AlsaControlGuard::clamp_all_safe!
        let profile = sample_two_driver_profile(false);
        let st = FakeCtlState::new(0);
        let mut g =
            AlsaControlGuard::open_with(FakeCtlBackend(st.clone()), 0, "/dev/snd/controlC0", &profile)
                .unwrap();
        st.borrow_mut().ops.clear();
        st.borrow_mut().fail_vol_write_einval_once = true;
        st.borrow_mut().shrink_vol_max_on_einval = Some(140);
        g.clamp_all_safe(true).expect("guard EINVAL retry + readback ok");
        assert_eq!(
            st.borrow().ops,
            vec![
                "write_einval:10=153",
                "write:10=140",
                "read:10",
                "write:11=140",
                "read:11",
            ]
        );
        let _ = g.safe_shutdown();
    }

    #[test]
    fn test_f1_f6_guard_write_ceiling_readback_verify() {
        let profile = sample_two_driver_profile(false);
        let st = FakeCtlState::new(0);
        let mut g =
            AlsaControlGuard::open_with(FakeCtlBackend(st.clone()), 0, "/dev/snd/controlC0", &profile)
                .unwrap();
        st.borrow_mut().ops.clear();

        // Happy path: write + immediate readback verify on both controls.
        g.write_ceiling().expect("ceiling write + readback ok");
        assert_eq!(
            st.borrow().ops,
            vec!["write:10=179", "read:10", "write:11=179", "read:11"]
        );

        // F6 mismatch on control 10: MUST fail Fatal and NEVER write control 11!
        st.borrow_mut().ops.clear();
        st.borrow_mut().readback_override = Some((10, 195));
        let err = g.write_ceiling().expect_err("ceiling readback mismatch must fail");
        assert!(matches!(err, LeaseError::Fatal(_)));
        assert_eq!(st.borrow().ops, vec!["write:10=179", "read:10"]);
        st.borrow_mut().readback_override = None;
        let _ = g.safe_shutdown();
    }

    #[test]
    fn test_f1_f3_guard_open_startup_and_conservative_lease_state() {
        let profile = sample_two_driver_profile(false);

        // Case A: Revocable unlock (unlock_min = 0) -> open_with clamps+verifies, revokes, subscribes,
        // and clears lease_active to false only after revoke confirms Ok(true).
        let st_a = FakeCtlState::new(0);
        let mut g_a = AlsaControlGuard::open_with(
            FakeCtlBackend(st_a.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .unwrap();
        assert!(!g_a.lease_active());
        assert_eq!(g_a.last_grant_mono_ns(), None);
        assert_eq!(
            st_a.borrow().ops,
            vec![
                "card_info",
                "elem_list",
                "lock:1",
                "lock:10",
                "lock:11",
                "write:10=153",
                "read:10",
                "write:11=153",
                "read:11",
                "revoke:0",
                "subscribe",
            ]
        );
        let _ = g_a.safe_shutdown();

        // Case B: Non-revocable unlock control (unlock_min = 1 => 0 outside range) MUST be refused
        // cleanly at open_with BEFORE locking any controls.
        let st_b = FakeCtlState::new(1);
        let err_b = AlsaControlGuard::open_with(
            FakeCtlBackend(st_b.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .err()
        .expect("unlock control that does not accept revoking write 0 must be refused at open");
        assert!(
            err_b.contains("does not accept revoking write 0"),
            "plain refusal message required, got: {err_b}"
        );
        assert!(
            !st_b.borrow().ops.iter().any(|o| o.starts_with("lock:")),
            "non-revocable device must be refused before locking controls: {:?}",
            st_b.borrow().ops
        );

        // Case C (F3): open_with fails AFTER locking controls (startup clamp readback fails) and
        // revoke_unlock fails (EIO) -> Drop runs safe_shutdown and MUST hold full 300 ms BEFORE unlock!
        let st_c = FakeCtlState::new(0);
        st_c.borrow_mut().readback_override = Some((10, 200)); // fail open()'s verified clamp!
        st_c.borrow_mut().fail_revoke_eio = true; // revoke fails -> unconfirmed predecessor lease!
        let res_c = AlsaControlGuard::open_with(
            FakeCtlBackend(st_c.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        );
        assert!(res_c.is_err());
        let ops_c = st_c.borrow().ops.clone();
        let wait_idx = ops_c
            .iter()
            .position(|o| o == "wait_monotonic_ns:300000000")
            .expect("F3: Drop after open() failure with unconfirmed revoke must hold full lease_timeout_ms + margin");
        let first_unlock_idx = ops_c
            .iter()
            .position(|o| o.starts_with("unlock:"))
            .expect("locks must be released after hold");
        assert!(
            wait_idx < first_unlock_idx,
            "hold must complete BEFORE releasing ELEM_LOCK: {ops_c:?}"
        );
    }

    #[test]
    fn test_f1_f4_safe_shutdown_exact_order_and_monotonic_hold() {
        let profile = sample_two_driver_profile(false);

        // Subcase A: Active revocable lease with 2 volume controls ->
        // exact order: clamp(10), clamp(11), revoke(0), unlock(11), unlock(10), unlock(1); NO hold!
        let st_a = FakeCtlState::new(0);
        let mut g_a = AlsaControlGuard::open_with(
            FakeCtlBackend(st_a.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .unwrap();
        g_a.ping_unlock().unwrap();
        assert!(g_a.lease_active());
        assert_eq!(g_a.last_grant_mono_ns(), Some(5_000_000_000));
        st_a.borrow_mut().ops.clear();
        g_a.safe_shutdown().unwrap();
        assert_eq!(
            st_a.borrow().ops,
            vec![
                "write:10=153",
                "write:11=153",
                "revoke:0",
                "unlock:11",
                "unlock:10",
                "unlock:1",
            ]
        );
        assert_eq!(g_a.locked_count(), 0);
        // Idempotent second call does nothing.
        st_a.borrow_mut().ops.clear();
        g_a.safe_shutdown().unwrap();
        assert!(st_a.borrow().ops.is_empty());

        // Subcase B: Active lease where revoke fails (EIO) after 70 ms ->
        // exact order: clamp(10), clamp(11), revoke_fail, wait_monotonic_ns(230 ms = 180 + 50 margin), unlock(11..1), returns Err!
        let st_b = FakeCtlState::new(0);
        let mut g_b = AlsaControlGuard::open_with(
            FakeCtlBackend(st_b.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .unwrap();
        g_b.ping_unlock().unwrap();
        assert_eq!(g_b.last_grant_mono_ns(), Some(5_000_000_000));
        st_b.borrow_mut().mono_ns = 5_070_000_000; // 70 ms elapsed => 230 ms remaining (incl. 50 ms margin)
        st_b.borrow_mut().fail_revoke_eio = true;
        st_b.borrow_mut().ops.clear();
        let err_b = g_b
            .safe_shutdown()
            .expect_err("failed revoke during active lease must return Err");
        assert!(err_b.contains("revoke failed during active lease"));
        assert_eq!(
            st_b.borrow().ops,
            vec![
                "write:10=153",
                "write:11=153",
                "revoke_fail",
                "wait_monotonic_ns:230000000",
                "unlock:11",
                "unlock:10",
                "unlock:1",
            ]
        );
        // Idempotent second call returns the same cached Err without repeating ioctls.
        st_b.borrow_mut().ops.clear();
        assert!(g_b.safe_shutdown().is_err());
        assert!(st_b.borrow().ops.is_empty());

        // Subcase C: Active revocable lease where revoke returns EIO after 100 ms ->
        // exact order: clamp(10), clamp(11), revoke_fail, wait_monotonic_ns(200 ms), unlock(11..1), returns Err!
        let st_c = FakeCtlState::new(0);
        let mut g_c = AlsaControlGuard::open_with(
            FakeCtlBackend(st_c.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .unwrap();
        g_c.ping_unlock().unwrap();
        st_c.borrow_mut().mono_ns = 5_100_000_000; // 100 ms elapsed => 200 ms remaining (incl. 50 ms margin)
        st_c.borrow_mut().fail_revoke_eio = true;
        st_c.borrow_mut().ops.clear();
        let err_c = g_c
            .safe_shutdown()
            .expect_err("failed revoke during active lease must return Err");
        assert!(err_c.contains("revoke failed during active lease"));
        assert_eq!(
            st_c.borrow().ops,
            vec![
                "write:10=153",
                "write:11=153",
                "revoke_fail",
                "wait_monotonic_ns:200000000",
                "unlock:11",
                "unlock:10",
                "unlock:1",
            ]
        );

        // Real Linux CLOCK_MONOTONIC smoke test: wait_monotonic_ns(25_500_000) waits >= 25_500_000 ns!
        let t0 = monotonic_ns().unwrap();
        wait_monotonic_ns(25_500_000);
        assert!(monotonic_ns().unwrap().saturating_sub(t0) >= 25_500_000);
    }

    #[test]
    fn test_f1_f2_drain_events_info_tlv_value_remove_and_bound() {
        let make_pipe = || -> (File, File) {
            let mut fds = [-1 as c_int; 2];
            assert_eq!(unsafe { pipe2(fds.as_mut_ptr(), O_NONBLOCK_LINUX) }, 0);
            unsafe { (File::from_raw_fd(fds[0]), File::from_raw_fd(fds[1])) }
        };
        let write_ev = |w: &mut File, numid: u32, mask: u32| {
            let ev = SndCtlEvent {
                event_type: 0,
                elem: SndCtlEventElem {
                    mask,
                    id: make_ctl_id(numid, "Synth Left Volume"),
                },
            };
            let bytes = unsafe {
                std::slice::from_raw_parts(
                    (&ev as *const SndCtlEvent) as *const u8,
                    std::mem::size_of::<SndCtlEvent>(),
                )
            };
            w.write_all(bytes).unwrap();
        };

        use std::os::fd::AsRawFd;

        // 1. INFO, TLV, and VALUE masks on our volume control MUST all return DrainOutcome::InfoChanged!
        for mask in [
            SNDRV_CTL_EVENT_MASK_INFO,
            SNDRV_CTL_EVENT_MASK_TLV,
            SNDRV_CTL_EVENT_MASK_VALUE,
        ] {
            let (r, mut w) = make_pipe();
            write_ev(&mut w, 10, mask);
            let out = drain_ctl_events(r.as_raw_fd(), &[10, 11], 1, None, || false).unwrap();
            assert_eq!(
                out,
                DrainOutcome::InfoChanged,
                "mask 0x{mask:x} on volume control must yield InfoChanged"
            );
        }

        // 2. Unrelated control numid with INFO|TLV|VALUE returns Wakeup (not InfoChanged).
        {
            let (r, mut w) = make_pipe();
            write_ev(
                &mut w,
                99,
                SNDRV_CTL_EVENT_MASK_INFO | SNDRV_CTL_EVENT_MASK_TLV | SNDRV_CTL_EVENT_MASK_VALUE,
            );
            let out = drain_ctl_events(r.as_raw_fd(), &[10, 11], 1, None, || false).unwrap();
            assert_eq!(out, DrainOutcome::Wakeup);
        }

        // 3. REMOVE mask on our control MUST return DrainOutcome::CardRemoved (not InfoChanged!).
        {
            let (r, mut w) = make_pipe();
            write_ev(&mut w, 10, SNDRV_CTL_EVENT_MASK_REMOVE);
            let out = drain_ctl_events(r.as_raw_fd(), &[10, 11], 1, None, || false).unwrap();
            assert!(
                matches!(out, DrainOutcome::CardRemoved(_)),
                "REMOVE on volume control must yield CardRemoved, got {out:?}"
            );
        }

        // 4. Drain is bounded to 64 events: writing 80 events leaves unread events in the pipe.
        {
            let (r, mut w) = make_pipe();
            for _ in 0..80 {
                write_ev(&mut w, 99, SNDRV_CTL_EVENT_MASK_VALUE);
            }
            let out = drain_ctl_events(r.as_raw_fd(), &[10, 11], 1, None, || false).unwrap();
            assert_eq!(out, DrainOutcome::Wakeup);
            let mut probe = [0u8; std::mem::size_of::<SndCtlEvent>()];
            let rc = unsafe { read(r.as_raw_fd(), probe.as_mut_ptr() as *mut _, probe.len()) };
            assert_eq!(rc as usize, probe.len(), "events beyond 64 must remain unread");
        }
    }

    #[test]
    fn test_f2_startup_query_failure_still_clamps_all_identified_controls() {
        let profile = sample_two_driver_profile(false);
        let st = FakeCtlState::new(0);
        // Fail elem_info on control 10 during open_with while control 11 is healthy.
        st.borrow_mut().fail_elem_info_id = Some(10);
        let res = AlsaControlGuard::open_with(
            FakeCtlBackend(st.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        );
        assert!(res.is_err(), "open_with must fail when control 10 query fails");
        let ops = st.borrow().ops.clone();
        assert!(
            ops.iter().any(|o| o == "write:11=153"),
            "F2 (A:C5): healthy identified control 11 MUST still be clamped on startup query failure: {ops:?}"
        );
        assert!(
            ops.iter().any(|o| o == "revoke:0"),
            "F2: startup failure must still attempt revoke: {ops:?}"
        );
    }

    #[test]
    fn test_f4_clamp_readback_mismatch_is_always_fatal_with_transient_sibling() {
        let profile = sample_two_driver_profile(false);
        let st = FakeCtlState::new(0);
        let mut g = AlsaControlGuard::open_with(
            FakeCtlBackend(st.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .unwrap();
        // Control 10 gets Transient EBUSY; control 11 succeeds write/read but fails readback verify!
        st.borrow_mut().fail_vol_write_ebusy_id = Some(10);
        st.borrow_mut().readback_override = Some((11, 200));
        let err = g
            .clamp_all_safe(true)
            .expect_err("F4 (N:C6): clamp with readback mismatch must fail");
        assert!(
            matches!(err, LeaseError::Fatal(_)),
            "F4 (N:C6): readback mismatch must ALWAYS be Fatal even with a sibling Transient error, got {err:?}"
        );
        st.borrow_mut().fail_vol_write_ebusy_id = None;
        st.borrow_mut().readback_override = None;
        let _ = g.safe_shutdown();
    }

    #[test]
    fn test_f1_guard_shutdown_hold_sub_ms_and_margin() {
        let profile = sample_two_driver_profile(false);
        let st = FakeCtlState::new(0);
        // Grant at 5000.9 ms; revoke fails (EIO) at 5250.1 ms => 249.2 ms elapsed (< 250 ms, PLUS 50 ms margin = 50.8 ms remaining!).
        st.borrow_mut().mono_ns = 5_000_900_000;
        let mut g = AlsaControlGuard::open_with(
            FakeCtlBackend(st.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .unwrap();
        g.ping_unlock().unwrap();
        st.borrow_mut().mono_ns = 5_250_100_000;
        st.borrow_mut().fail_revoke_eio = true;
        st.borrow_mut().ops.clear();
        let err = g
            .safe_shutdown()
            .expect_err("failed revoke during active lease must return Err");
        assert!(err.contains("revoke failed during active lease"));
        assert_eq!(
            st.borrow().held_monotonic_ns,
            vec![50_800_000],
            "F1 (N:S1/N:C3/A:C7): sub-ms truncation must never shave hold time, and margin must be included"
        );
    }

    #[test]
    fn test_f3_card_lost_service_checks_shutdown_and_closes_old_fd_before_reprobe() {
        let profile = sample_two_driver_profile(false);

        // Part B (N:C5a): CardLost with failing safe_shutdown AND stop_requested()==true MUST return Err (never Ok(()))!
        {
            let st = FakeCtlState::new(0);
            let mut g = AlsaControlGuard::open_with(
                FakeCtlBackend(st.clone()),
                0,
                "/dev/snd/controlC0",
                &profile,
            )
            .unwrap();
            g.ping_unlock().unwrap();
            st.borrow_mut().fail_revoke_eio = true;
            let err = run_service_with_reprobe(
                0,
                g,
                |_| Ok(LeaseExit::CardLost("activity removed".to_string())),
                || unreachable!("must not reprobe after failed shutdown"),
                |_| false,
                || true, // stop_requested == true!
            )
            .expect_err("F3 (N:C5a): failed safe_shutdown on CardLost must NEVER exit 0 even when stop_requested");
            assert!(err.contains("shutdown failed"), "err={err}");
        }

        // Part C (N:C5b): CardLost with clean safe_shutdown MUST drop old guard (closing old fd) BEFORE reprobe_once runs!
        {
            let st1 = FakeCtlState::new(0);
            let old_fd_open = st1.borrow().fd_open.clone();
            let g1 = AlsaControlGuard::open_with(
                FakeCtlBackend(st1.clone()),
                0,
                "/dev/snd/controlC0",
                &profile,
            )
            .unwrap();
            let mut loop_calls = 0usize;
            let mut reprobe_saw_old_closed = false;
            run_service_with_reprobe(
                0,
                g1,
                |_| {
                    loop_calls += 1;
                    if loop_calls == 1 {
                        Ok(LeaseExit::CardLost("driver rebind".to_string()))
                    } else {
                        Ok(LeaseExit::Stop)
                    }
                },
                || {
                    reprobe_saw_old_closed = !old_fd_open.get();
                    let st2 = FakeCtlState::new(0);
                    let g2 = AlsaControlGuard::open_with(
                        FakeCtlBackend(st2),
                        0,
                        "/dev/snd/controlC0",
                        &profile,
                    )?;
                    Ok((0, g2))
                },
                |_| false,
                || false,
            )
            .expect("clean CardLost reprobe and subsequent Stop must succeed");
            assert!(
                reprobe_saw_old_closed,
                "F3 (N:C5b): old ALSA control descriptor MUST be closed before reprobing"
            );
            assert_eq!(loop_calls, 2);
        }
    }
}

#[test]
fn test_f1_shutdown_hold_nanosecond_rounding_and_kernel_timer_margin() {
    // Kernel timer margin covers 10 ms jiffies tick + ~6.25% timer wheel slack, at least 50 ms.
    assert_eq!(shutdown_hold_margin_ms(250), 50);
    assert_eq!(shutdown_hold_margin_ms(1000), 73);
    assert_eq!(shutdown_hold_margin_ms(5000), 323);

    // Astra C7 exact counterexample: t0 = 10.9 ms, now = 1010.1 ms (elapsed = 999.2 ms) on 1000 ms lease.
    // Target = 1000 + 73 = 1073 ms = 1_073_000_000 ns -> remaining = 73_800_000 ns -> rounded UP = 74 ms!
    let rem_ns = remaining_lease_hold_ns(true, false, Some(10_900_000), 1_010_100_000, 1000);
    assert_eq!(rem_ns, 73_800_000);
    assert_eq!(
        remaining_lease_hold_ms(true, false, Some(10_900_000), 1_010_100_000, 1000),
        74
    );

    // Sub-millisecond remaining (0.2 ms) MUST round UP to 1 ms (never truncate to 0)!
    assert_eq!(
        remaining_lease_hold_ns(true, false, Some(10_000_000), 1_082_800_000, 1000),
        200_000
    );
    assert_eq!(
        remaining_lease_hold_ms(true, false, Some(10_000_000), 1_082_800_000, 1000),
        1
    );
    // Missing timestamp falls back conservatively to full lease + margin.
    assert_eq!(
        remaining_lease_hold_ns(true, false, None, 0, 5000),
        5_323_000_000
    );
}

// ============================================================================
// Round-3 Ruling Tests (R1, R2, F3(A), F5, F6, F7)
// ============================================================================

#[test]
fn test_r1_three_state_unconfirmed_retries_and_never_idles_or_unlocks() {
    // Subcase A (N:S2, N:C1, A:C3): Transient fault while unlocked + transient clamp failure on rollback +
    // activity flips idle -> MUST stay in Unconfirmed (NEVER idle-wait or unlock), retry clamp+revoke,
    // and only enter idle-wait after confirmed Locked!
    {
        let profile = sample_two_driver_profile(true);
        let mut ops = FakeLeaseOps::new(true);
        ops.activity_active = true;
        // Trigger transient fault while unlocked AND flip activity to false (idle)!
        ops.steps.push_back(ScriptStep {
            advance_ms: 20,
            event: LeaseEvent::TransientFault("EBUSY poll".to_string()),
            set_activity: Some(false),
            set_stop: false,
        });
        // First rollback clamp fails Transient, retry #1 fails Transient, retry #2 succeeds!
        ops.fail_clamp_queue.push_back(Some(LeaseError::Transient("clamp EBUSY 1".to_string())));
        ops.fail_clamp_queue.push_back(Some(LeaseError::Transient("clamp EBUSY 2".to_string())));
        ops.fail_clamp_queue.push_back(None);
        ops.steps.push_back(ScriptStep {
            advance_ms: 10,
            event: LeaseEvent::StopRequested,
            set_activity: None,
            set_stop: true,
        });

        let exit = run_lease_loop(&profile, &mut ops).expect("recovers once Unconfirmed confirms Locked");
        assert_eq!(exit, LeaseExit::Stop);
        // Must have attempted clamp_safe 3 times (initial rollback + 2 Unconfirmed retries) BEFORE idle wait!
        let clamp_count = ops.ops.iter().filter(|o| *o == "clamp_safe").count();
        assert_eq!(
            clamp_count, 3,
            "R1: must retry clamp_safe in Unconfirmed until confirmed Locked: {:?}",
            ops.ops
        );
        assert_eq!(ops.unlocked_count, 1, "R1: must NEVER start a new unlock from Unconfirmed");
        assert!(
            ops.poll_timeouts.contains(&rouge_audio_dsp::IDLE_POLL_MS),
            "R1: enters idle wait only after Unconfirmed reaches Locked"
        );
    }

    // Subcase B (N:S2, N:C1): Transient triggering error + Fatal rollback error MUST return Err immediately!
    {
        let profile = sample_two_driver_profile(false);
        let mut ops = FakeLeaseOps::new(false);
        ops.steps.push_back(ScriptStep {
            advance_ms: 20,
            event: LeaseEvent::TransientFault("EBUSY".to_string()),
            set_activity: None,
            set_stop: false,
        });
        ops.fail_clamp_queue
            .push_back(Some(LeaseError::Fatal("clamp EIO fatal".to_string())));
        let err = run_lease_loop(&profile, &mut ops)
            .expect_err("R1: Fatal rollback error on Transient trigger must NEVER be swallowed");
        assert!(err.contains("clamp EIO fatal"), "unexpected err: {err}");
    }

    // Subcase C (A:C2): revoke_unlock() returning Ok(false) enters Unconfirmed, NEVER idles or unlocks,
    // retries up to bound, and exits Err (both at startup AND when transitioning Unlocked -> idle!).
    {
        let profile = sample_two_driver_profile(true);
        let mut ops = FakeLeaseOps::new(true);
        ops.activity_active = false;
        ops.unlock_accepts_zero = false;
        let err = run_lease_loop(&profile, &mut ops)
            .expect_err("R1 (A:C2): unrevoked Ok(false) at startup must end non-zero after Unconfirmed bound");
        assert!(
            ops.poll_timeouts.is_empty(),
            "R1 (A:C2): must NEVER enter idle wait while Unconfirmed, polls={:?}, err={err}",
            ops.poll_timeouts
        );
        assert_eq!(ops.unlocked_count, 0, "R1 (A:C2): must NEVER unlock while Unconfirmed");
    }
    {
        // Startup revoke succeeds, enters Unlocked, then playback goes idle while revoke returns Ok(false):
        // rollback MUST enter Unconfirmed (NEVER idle-wait or re-unlock!) and exit Err after bound.
        struct UnrevocableAfterFirst(FakeLeaseOps);
        impl LeaseOps for UnrevocableAfterFirst {
            fn stop_requested(&self) -> bool { self.0.stop_requested() }
            fn has_activity_control(&self) -> bool { self.0.has_activity_control() }
            fn now_boottime_ms(&self) -> Result<u64, LeaseError> { self.0.now_boottime_ms() }
            fn read_activity_active(&mut self) -> Result<Option<bool>, LeaseError> { self.0.read_activity_active() }
            fn refresh_ranges(&mut self, r: bool) -> Result<(), LeaseError> { self.0.refresh_ranges(r) }
            fn clamp_all_safe(&mut self, v: bool) -> Result<(), LeaseError> { self.0.clamp_all_safe(v) }
            fn write_ceiling_gain(&mut self) -> Result<(), LeaseError> { self.0.write_ceiling_gain() }
            fn ping_unlock(&mut self) -> Result<(), LeaseError> {
                let r = self.0.ping_unlock();
                self.0.unlock_accepts_zero = false;
                r
            }
            fn revoke_unlock(&mut self) -> Result<bool, LeaseError> { self.0.revoke_unlock() }
            fn poll_control(&mut self, t: u64) -> Result<LeaseEvent, LeaseError> { self.0.poll_control(t) }
            fn sleep_backoff(&mut self, d: u64) -> bool { self.0.sleep_backoff(d) }
        }
        let profile = sample_two_driver_profile(true);
        let mut inner = FakeLeaseOps::new(true);
        inner.activity_active = true;
        inner.steps.push_back(ScriptStep {
            advance_ms: 20,
            event: LeaseEvent::ControlWakeup,
            set_activity: Some(false),
            set_stop: false,
        });
        inner.steps.push_back(ScriptStep {
            advance_ms: 20,
            event: LeaseEvent::ControlWakeup,
            set_activity: Some(true),
            set_stop: false,
        });
        let mut wrap = UnrevocableAfterFirst(inner);
        let err = run_lease_loop(&profile, &mut wrap)
            .expect_err("R1 (A:C2): Unlocked->idle with Ok(false) revoke must enter Unconfirmed and exit Err");
        assert!(
            !wrap.0.poll_timeouts.contains(&rouge_audio_dsp::IDLE_POLL_MS),
            "R1 (A:C2): must NEVER enter idle wait after Ok(false) revoke; polls={:?} err={err}",
            wrap.0.poll_timeouts
        );
        assert_eq!(wrap.0.unlocked_count, 1, "R1 (A:C2): must NEVER start a second unlock after Ok(false)");
    }

    // Subcase D (A:C3): Persistent transient rollback failure in Unconfirmed exhausts retry bound -> Err!
    {
        let profile = sample_two_driver_profile(false);
        let mut ops = FakeLeaseOps::new(false);
        ops.steps.push_back(ScriptStep {
            advance_ms: 20,
            event: LeaseEvent::TransientFault("POLLERR".to_string()),
            set_activity: None,
            set_stop: false,
        });
        for _ in 0..10 {
            ops.fail_clamp_queue
                .push_back(Some(LeaseError::Transient("persistent EBUSY".to_string())));
        }
        let err = run_lease_loop(&profile, &mut ops)
            .expect_err("R1: persistent Unconfirmed failure must exit non-zero after bound");
        assert!(err.contains("persistent EBUSY") || err.contains("confirm"), "err={err}");
        assert_eq!(ops.unlocked_count, 1, "must never unlock while Unconfirmed");
    }

    // Subcase E (A:C3): StopRequested while Unconfirmed with failing rollback MUST return Err (never Ok(Stop))!
    {
        let profile = sample_two_driver_profile(false);
        let mut ops = FakeLeaseOps::new(false);
        ops.steps.push_back(ScriptStep {
            advance_ms: 20,
            event: LeaseEvent::TransientFault("POLLERR".to_string()),
            set_activity: None,
            set_stop: false,
        });
        ops.fail_clamp_queue
            .push_back(Some(LeaseError::Transient("clamp EBUSY 1".to_string())));
        ops.fail_clamp_queue
            .push_back(Some(LeaseError::Transient("clamp EBUSY on stop".to_string())));
        struct StopOnBackoff(FakeLeaseOps);
        impl LeaseOps for StopOnBackoff {
            fn stop_requested(&self) -> bool { self.0.stop_requested() }
            fn has_activity_control(&self) -> bool { self.0.has_activity_control() }
            fn now_boottime_ms(&self) -> Result<u64, LeaseError> { self.0.now_boottime_ms() }
            fn read_activity_active(&mut self) -> Result<Option<bool>, LeaseError> { self.0.read_activity_active() }
            fn refresh_ranges(&mut self, r: bool) -> Result<(), LeaseError> { self.0.refresh_ranges(r) }
            fn clamp_all_safe(&mut self, v: bool) -> Result<(), LeaseError> { self.0.clamp_all_safe(v) }
            fn write_ceiling_gain(&mut self) -> Result<(), LeaseError> { self.0.write_ceiling_gain() }
            fn ping_unlock(&mut self) -> Result<(), LeaseError> { self.0.ping_unlock() }
            fn revoke_unlock(&mut self) -> Result<bool, LeaseError> { self.0.revoke_unlock() }
            fn poll_control(&mut self, t: u64) -> Result<LeaseEvent, LeaseError> { self.0.poll_control(t) }
            fn sleep_backoff(&mut self, d: u64) -> bool {
                self.0.stop = true;
                self.0.sleep_backoff(d)
            }
        }
        let err = run_lease_loop(&profile, &mut StopOnBackoff(ops))
            .expect_err("R1: stop during Unconfirmed with failing rollback must NEVER exit Ok(Stop)");
        assert!(err.contains("clamp EBUSY on stop"), "err={err}");
    }
}

#[test]
fn test_r2_single_lapse_rule_first_unlock_and_renewal_across_ping() {
    let profile = sample_two_driver_profile(false);

    // Subcase A (A:C1, N:C4): First unlock stalls >= lapse_ms during refresh_ranges(true) BEFORE write_ceiling_gain!
    // Must detect lapse via the single lapse helper and roll back WITHOUT calling write_ceiling_gain!
    {
        let mut ops = FakeLeaseOps::new(false);
        // 1st refresh_unlocked (inside first unlock) stalls 260 ms (>= lease_timeout 250 ms & lapse 225 ms).
        ops.advance_ms_on_refresh_unlocked.push_back(260);
        ops.steps.push_back(ScriptStep {
            advance_ms: 10,
            event: LeaseEvent::StopRequested,
            set_activity: None,
            set_stop: true,
        });
        let exit = run_lease_loop(&profile, &mut ops)
            .expect("R2 (A:C1/N:C4): first-unlock post-refresh lapse must roll back cleanly");
        assert_eq!(exit, LeaseExit::Stop);
        assert_eq!(
            ops.ops,
            vec![
                "refresh_locked",
                "clamp_verify",
                "revoke_unlock",
                // Attempt 1: refresh_unlocked stalls past lapse -> rollback, NO write_ceiling!
                "refresh_locked",
                "clamp_verify",
                "ping_unlock",
                "refresh_unlocked",
                "refresh_locked",
                "clamp_safe",
                "revoke_unlock",
                // Attempt 2: clean full I4 transaction
                "refresh_locked",
                "clamp_verify",
                "ping_unlock",
                "refresh_unlocked",
                "write_ceiling",
                "clamp_safe",
                "revoke_unlock",
            ]
        );
    }

    // Subcase B (A:C4, N:C2): Steady renewal starts at t_before = prev + 200 (< lapse 225),
    // and ping_unlock takes 40 ms -> t_after = prev + 240 (>= lapse 225, even though t_after - t_before = 40 < 225!).
    // Must compare t_after against `prev` (`since`), detect lapse, roll back, and run full I4!
    {
        let mut ops = FakeLeaseOps::new(false);
        ops.advance_ms_on_ping.push_back(0); // first unlock ping: 0 ms
        ops.advance_ms_on_ping.push_back(40); // steady renewal ping: 40 ms (200 + 40 = 240 >= 225!)
        ops.push(200, LeaseEvent::Timeout);
        ops.steps.push_back(ScriptStep {
            advance_ms: 10,
            event: LeaseEvent::StopRequested,
            set_activity: None,
            set_stop: true,
        });
        let exit = run_lease_loop(&profile, &mut ops)
            .expect("R2 (A:C4/N:C2): renewal spanning prev + lapse_ms must roll back cleanly");
        assert_eq!(exit, LeaseExit::Stop);
        assert_eq!(
            ops.ops,
            vec![
                "refresh_locked",
                "clamp_verify",
                "revoke_unlock",
                "refresh_locked",
                "clamp_verify",
                "ping_unlock",
                "refresh_unlocked",
                "write_ceiling",
                // Renewal at +200 ms, ping takes 40 ms -> total 240 >= 225 -> MUST rollback + full I4!
                "refresh_unlocked",
                "write_ceiling",
                "ping_unlock",
                "refresh_locked",
                "clamp_safe",
                "revoke_unlock",
                "refresh_locked",
                "clamp_verify",
                "ping_unlock",
                "refresh_unlocked",
                "write_ceiling",
                "clamp_safe",
                "revoke_unlock",
            ]
        );
    }
}

#[test]
fn test_f3_card_lost_rollback_failure_is_error() {
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    ops.push(20, LeaseEvent::CardLost("control removed".to_string()));
    ops.fail_clamp_queue
        .push_back(Some(LeaseError::Fatal("clamp ENODEV".to_string())));

    let err = run_lease_loop(&profile, &mut ops)
        .expect_err("F3 (A:C3): CardLost rollback failure must NOT be discarded");
    assert!(err.contains("clamp ENODEV"), "err={err}");
}

#[test]
fn test_f5_two_profiles_claiming_one_machine_by_different_names_refused() {
    let p_board =
        SpeakerProfile::from_json_str(&valid_profile_json("prof-board", "vendor,board-a")).unwrap();
    let p_soc =
        SpeakerProfile::from_json_str(&valid_profile_json("prof-soc", "vendor,soc-x")).unwrap();
    let p_dmi =
        SpeakerProfile::from_json_str(&valid_profile_json("prof-dmi", "Generic DMI")).unwrap();

    // Two distinct profiles matching different DT compatibles of the same machine -> MUST refuse!
    let err_dt = match_profile(
        &[p_board.clone(), p_soc.clone()],
        &["vendor,board-a".to_string(), "vendor,soc-x".to_string()],
    )
    .expect_err("F5 (A:C8/N:C7): two profiles claiming one machine via different DT IDs must fail");
    assert!(err_dt.contains("ambiguous"), "err={err_dt}");

    // Two distinct profiles matching DT vs DMI of the same machine -> MUST refuse!
    let err_mix = match_profile(
        &[p_board.clone(), p_dmi.clone()],
        &["vendor,board-a".to_string(), "Generic DMI".to_string()],
    )
    .expect_err("F5 (A:C8/N:C7): two profiles claiming one machine via DT and DMI must fail");
    assert!(err_mix.contains("ambiguous"), "err={err_mix}");

    // Single profile listing both compatibles matches uniquely -> Ok(Some).
    let mut p_both = p_board.clone();
    p_both.compatibles.push("vendor,soc-x".to_string());
    let single = [p_both];
    let matched = match_profile(
        &single,
        &["vendor,board-a".to_string(), "vendor,soc-x".to_string()],
    )
    .unwrap()
    .unwrap();
    assert_eq!(matched.id, "prof-board");
}

#[test]
fn test_f6_oversized_identity_and_invalid_dt_compatible_entries_rejected() {
    let dir = temp_test_dir("f6-ident");
    let missing = dir.join("missing");

    // Oversized DT compatible (> MAX_DT_BYTES) MUST error, never silently truncate!
    let big_dt = dir.join("big_dt");
    let mut big_dt_bytes = b"vendor,board\0".to_vec();
    big_dt_bytes.resize(MAX_DT_BYTES + 1, b'a');
    fs::write(&big_dt, &big_dt_bytes).unwrap();
    assert!(
        read_machine_ids_from(&big_dt, &missing).is_err(),
        "F6 (A:C9): DT compatible exceeding MAX_DT_BYTES must be an error"
    );

    // Oversized DMI product_name (> MAX_DMI_BYTES) MUST error!
    let big_dmi = dir.join("big_dmi");
    fs::write(&big_dmi, vec![b'X'; MAX_DMI_BYTES + 1]).unwrap();
    assert!(
        read_machine_ids_from(&missing, &big_dmi).is_err(),
        "F6 (A:C9): DMI product_name exceeding MAX_DMI_BYTES must be an error"
    );

    // Invalid UTF-8 entry in DT compatible list MUST error (not be silently skipped)!
    let bad_utf8_dt = dir.join("bad_utf8_dt");
    fs::write(&bad_utf8_dt, b"vendor,board\0\xff\xfe\0").unwrap();
    assert!(
        read_machine_ids_from(&bad_utf8_dt, &missing).is_err(),
        "F6 (N note): invalid UTF-8 in DT compatible must be an error"
    );

    // Empty interior entry in DT compatible list MUST error!
    let empty_mid_dt = dir.join("empty_mid_dt");
    fs::write(&empty_mid_dt, b"vendor,board\0\0vendor,soc\0").unwrap();
    assert!(
        read_machine_ids_from(&empty_mid_dt, &missing).is_err(),
        "F6: empty interior entry in DT compatible must be an error"
    );

    // Empty file b"" yields no entries (Ok([])), whereas a lone NUL b"\0" is one empty entry and MUST error!
    assert_eq!(parse_dt_compatible_bytes(b"").unwrap(), Vec::<String>::new());
    assert!(
        parse_dt_compatible_bytes(b"\0").is_err(),
        "F6: single NUL byte in DT compatible represents one empty entry and must be an error"
    );
    let single_nul_dt = dir.join("single_nul_dt");
    let valid_dmi = dir.join("valid_dmi");
    fs::write(&single_nul_dt, b"\0").unwrap();
    fs::write(&valid_dmi, b"Generic DMI\n").unwrap();
    assert!(
        read_machine_ids_from(&single_nul_dt, &valid_dmi).is_err(),
        "F6: single NUL DT compatible must fail closed even when DMI is valid"
    );
    let empty_dt = dir.join("empty_dt");
    fs::write(&empty_dt, b"").unwrap();
    assert_eq!(
        read_machine_ids_from(&empty_dt, &valid_dmi).unwrap(),
        vec!["Generic DMI".to_string()]
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_f7_event_wakeup_burst_is_rate_bounded_and_unit_drops_nice() {
    let profile = sample_two_driver_profile(false);

    // Flood 20 ControlWakeup events at 0 ms elapsed while unlocked -> must pace via sleep_backoff!
    {
        let mut ops = FakeLeaseOps::new(false);
        for _ in 0..20 {
            ops.push(0, LeaseEvent::ControlWakeup);
        }
        ops.steps.push_back(ScriptStep {
            advance_ms: 0,
            event: LeaseEvent::StopRequested,
            set_activity: None,
            set_stop: true,
        });
        let exit = run_lease_loop(&profile, &mut ops).expect("burst wakeup stays healthy");
        assert_eq!(exit, LeaseExit::Stop);
        assert!(
            !ops.backoff_sleeps.is_empty(),
            "F7 (N:S4): back-to-back ControlWakeup flood must be rate-bounded"
        );
    }

    // Flood 20 ControlInfoChanged events at 0 ms elapsed while unlocked -> must pace AND never lapse!
    {
        let mut ops = FakeLeaseOps::new(false);
        for _ in 0..20 {
            ops.push(0, LeaseEvent::ControlInfoChanged);
        }
        ops.steps.push_back(ScriptStep {
            advance_ms: 0,
            event: LeaseEvent::StopRequested,
            set_activity: None,
            set_stop: true,
        });
        let exit = run_lease_loop(&profile, &mut ops).expect("burst ControlInfoChanged stays healthy");
        assert_eq!(exit, LeaseExit::Stop);
        assert!(
            !ops.backoff_sleeps.is_empty(),
            "F7 (N:S4): back-to-back ControlInfoChanged flood must be rate-bounded"
        );
    }

    // Flood 20 ControlWakeup events while idle -> must pace via sleep_backoff!
    {
        let profile_idle = sample_two_driver_profile(true);
        let mut ops = FakeLeaseOps::new(true);
        ops.activity_active = false;
        for _ in 0..20 {
            ops.push(0, LeaseEvent::ControlWakeup);
        }
        ops.steps.push_back(ScriptStep {
            advance_ms: 0,
            event: LeaseEvent::StopRequested,
            set_activity: None,
            set_stop: true,
        });
        let exit = run_lease_loop(&profile_idle, &mut ops).expect("idle burst wakeup stays healthy");
        assert_eq!(exit, LeaseExit::Stop);
        assert!(
            !ops.backoff_sleeps.is_empty(),
            "F7 (N:S4): idle ControlWakeup flood must be rate-bounded"
        );
    }

    // Unit file must NOT set Nice=-10 (N:S4).
    let unit = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/units/rouge-audio-dsp.service"
    ))
    .expect("read unit file");
    assert!(
        !unit.lines().any(|l| l.trim().starts_with("Nice=")),
        "F7 (N:S4): unit must not elevate priority with Nice="
    );
}

// ============================================================================
// Removal-test coverage for handle_err/stop, check_lapse/Fatal, loop-top stop,
// and ControlInfoChanged post-refresh lapse
// ============================================================================

#[test]
fn test_handle_err_failed_rollback_at_stop_returns_err() {
    let profile = sample_two_driver_profile(false);

    // Both Transient and Fatal rollback failures when stop_requested() is true inside handle_err
    // MUST return Err (never Ok(LeaseExit::Stop)).
    for rb_err in [
        LeaseError::Transient("clamp EBUSY on stop".to_string()),
        LeaseError::Fatal("clamp EIO on stop".to_string()),
    ] {
        let mut ops = FakeLeaseOps::new(false);
        ops.steps.push_back(ScriptStep {
            advance_ms: 20,
            event: LeaseEvent::TransientFault("poll transient".to_string()),
            set_activity: None,
            set_stop: true,
        });
        ops.fail_clamp_queue.push_back(Some(rb_err.clone()));
        let err = run_lease_loop(&profile, &mut ops).expect_err(
            "failed rollback during handle_err when stop_requested must NEVER return Ok(Stop)",
        );
        assert!(
            err.contains(&rb_err.into_message()),
            "expected rollback error detail, got: {err}"
        );
    }
}

#[test]
fn test_check_lapse_fatal_rollback_failure_returns_err_immediately() {
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    // Advance across lapse_ms (225 ms) so top-of-Unlocked check_lapse triggers rollback.
    ops.push(240, LeaseEvent::Timeout);
    // First rollback fails Fatal; subsequent retries WOULD succeed if Fatal were swallowed into Lapsed!
    ops.fail_clamp_queue
        .push_back(Some(LeaseError::Fatal("clamp EIO on lapse".to_string())));
    ops.fail_clamp_queue.push_back(None);
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let err = run_lease_loop(&profile, &mut ops)
        .expect_err("Fatal rollback error inside check_lapse must NEVER be swallowed into Lapsed");
    assert!(err.contains("clamp EIO on lapse"), "err={err}");
}

#[test]
fn test_loop_top_stop_while_unlocked_rolls_back_before_exit() {
    let profile = sample_two_driver_profile(false);

    // Case 1: Stop arrives during steady renewal's ping_unlock -> next iteration starts at loop top
    // while still Unlocked -> MUST clamp and revoke before returning Ok(Stop)!
    {
        let mut ops = FakeLeaseOps::new(false);
        ops.push(90, LeaseEvent::Timeout); // >= ping_ms (80), < lapse_ms (225) -> steady renewal
        ops.stop_on_ping_call = Some(2); // stop set during renewal ping #2 -> loop top sees stop while Unlocked!

        let exit = run_lease_loop(&profile, &mut ops)
            .expect("clean stop at loop top after renewal must succeed");
        assert_eq!(exit, LeaseExit::Stop);
        assert!(
            !ops.kernel_unlocked,
            "loop-top stop while Unlocked MUST revoke lease before returning Stop"
        );
        assert_eq!(
            ops.ops.iter().rev().take(2).cloned().collect::<Vec<_>>(),
            vec!["revoke_unlock".to_string(), "clamp_safe".to_string()],
            "loop-top stop while Unlocked MUST end with clamp_safe + revoke_unlock: {:?}",
            ops.ops
        );
    }

    // Case 2: Same loop-top stop while Unlocked, but rollback fails -> MUST return Err (never Ok(Stop))!
    {
        let mut ops = FakeLeaseOps::new(false);
        ops.push(90, LeaseEvent::Timeout);
        ops.stop_on_ping_call = Some(2);
        ops.fail_clamp_queue
            .push_back(Some(LeaseError::Fatal("clamp EIO at loop-top stop".to_string())));

        let err = run_lease_loop(&profile, &mut ops)
            .expect_err("loop-top stop while Unlocked with failing rollback must return Err");
        assert!(err.contains("clamp EIO at loop-top stop"), "err={err}");
    }
}

#[test]
fn test_control_info_changed_post_refresh_lapse_aborts_ceiling_write() {
    let profile = sample_two_driver_profile(false);
    let mut ops = FakeLeaseOps::new(false);
    // 1st refresh_unlocked (inside first unlock): 0 ms.
    ops.advance_ms_on_refresh_unlocked.push_back(0);
    // 2nd refresh_unlocked (inside ControlInfoChanged): stalls 240 ms (20 + 240 = 260 >= lapse 225 & lease 250!).
    ops.advance_ms_on_refresh_unlocked.push_back(240);
    ops.push(20, LeaseEvent::ControlInfoChanged);
    ops.steps.push_back(ScriptStep {
        advance_ms: 10,
        event: LeaseEvent::StopRequested,
        set_activity: None,
        set_stop: true,
    });

    let exit = run_lease_loop(&profile, &mut ops)
        .expect("ControlInfoChanged post-refresh lapse must roll back cleanly and re-run I4");
    assert_eq!(exit, LeaseExit::Stop);
    assert_eq!(
        ops.ops,
        vec![
            "refresh_locked",
            "clamp_verify",
            "revoke_unlock",
            // First unlock
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            // ControlInfoChanged: refresh_unlocked stalls past lapse -> rollback, NO write_ceiling!
            "refresh_unlocked",
            "refresh_locked",
            "clamp_safe",
            "revoke_unlock",
            // Clean full I4 recovery + stop
            "refresh_locked",
            "clamp_verify",
            "ping_unlock",
            "refresh_unlocked",
            "write_ceiling",
            "clamp_safe",
            "revoke_unlock",
        ]
    );
}
