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
    read_machine_ids_from, read_system_machine_ids, DriverConfig,
    KernelGuardConfig, SpeakerProfile, KERNEL_GUARD_KIND_ALSA_VOLUME_LOCK, MAX_PROFILE_BYTES,
};
use rouge_audio_dsp::{
    lease_lapse_cutoff_ms, remaining_lease_hold_ms, run_lease_loop, LeaseError, LeaseEvent,
    LeaseExit, LeaseOps,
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
    fail_revoke: Option<LeaseError>,
    fail_ping_once: Option<LeaseError>,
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
            fail_revoke: None,
            fail_ping_once: None,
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

    fn poll_control(&mut self, _timeout_ms: u64) -> Result<LeaseEvent, LeaseError> {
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

    // Verify via remaining_lease_hold_ms helper for unrevocable lease hold duration.
    assert_eq!(remaining_lease_hold_ms(true, false, Some(1000), 1080, 250), 170);
    assert_eq!(remaining_lease_hold_ms(true, false, Some(1000), 1300, 250), 0);
    assert_eq!(remaining_lease_hold_ms(true, true, Some(1000), 1080, 250), 0);
    assert_eq!(remaining_lease_hold_ms(false, false, Some(1000), 1080, 250), 0);
    assert_eq!(remaining_lease_hold_ms(true, false, None, 1080, 250), 250);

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

    // Higher-priority unique match wins cleanly; no match returns Ok(None).
    let pair = [p_dmi.clone(), p1.clone()];
    let matched = match_profile(
        &pair,
        &["vendor,shared".to_string(), "Generic PC".to_string()],
    )
    .unwrap()
    .unwrap();
    assert_eq!(matched.id, "prof-1");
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
        drain_ctl_events, monotonic_ms, wait_monotonic, write_safe_ctl_with, AlsaControlGuard,
        CtlBackend, DrainOutcome,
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
        mono_ms: u64,
        ops: Vec<String>,
        values: std::collections::HashMap<u32, i64>,
        fail_vol_write_einval_once: bool,
        shrink_vol_max_on_einval: Option<i64>,
        fail_revoke_eio: bool,
        readback_override: Option<(u32, i64)>,
        held_monotonic_ms: Vec<u64>,
    }

    impl FakeCtlState {
        fn new(unlock_min: i64) -> Rc<RefCell<Self>> {
            Rc::new(RefCell::new(Self {
                card: 0,
                card_id: "SynthCard".to_string(),
                unlock_min,
                vol_max: 201,
                mono_ms: 5000,
                ops: Vec::new(),
                values: std::collections::HashMap::new(),
                fail_vol_write_einval_once: false,
                shrink_vol_max_on_einval: None,
                fail_revoke_eio: false,
                readback_override: None,
                held_monotonic_ms: Vec::new(),
            }))
        }
    }

    struct FakeCtlBackend(Rc<RefCell<FakeCtlState>>);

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

        fn monotonic_ms(&self) -> Result<u64, String> {
            Ok(self.0.borrow().mono_ms)
        }

        fn wait_monotonic(&self, ms: u64) {
            let mut s = self.0.borrow_mut();
            s.ops.push(format!("wait_monotonic:{ms}"));
            s.held_monotonic_ms.push(ms);
            s.mono_ms = s.mono_ms.saturating_add(ms);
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
        assert_eq!(g_a.last_grant_mono_ms(), None);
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

        // Case B (F3): Unrevocable unlock (unlock_min = 1 => !unlock_accepts_zero) ->
        // revoke_unlock returns Ok(false), so lease_active MUST remain true with last_grant_mono_ms = None,
        // and safe_shutdown BEFORE any ping_unlock MUST hold ELEM_LOCK for full lease_timeout_ms (250 ms)!
        let st_b = FakeCtlState::new(1);
        let mut g_b = AlsaControlGuard::open_with(
            FakeCtlBackend(st_b.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .unwrap();
        assert!(g_b.lease_active(), "F3: unconfirmed revoke must leave lease_active=true");
        assert_eq!(g_b.last_grant_mono_ms(), None);
        st_b.borrow_mut().ops.clear();
        g_b.safe_shutdown().unwrap();
        assert_eq!(
            st_b.borrow().ops,
            vec![
                "write:10=153",
                "write:11=153",
                "wait_monotonic:250",
                "unlock:11",
                "unlock:10",
                "unlock:1",
            ]
        );

        // Case C (F3): open_with fails AFTER locking controls (startup clamp readback fails) when
        // revoke cannot confirm Ok(true) -> Drop runs safe_shutdown and MUST hold full 250 ms BEFORE unlock!
        let st_c = FakeCtlState::new(1);
        st_c.borrow_mut().readback_override = Some((10, 200)); // fail open()'s verified clamp!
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
            .position(|o| o == "wait_monotonic:250")
            .expect("F3: Drop after open() failure must hold full lease_timeout_ms");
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
        assert_eq!(g_a.last_grant_mono_ms(), Some(5000));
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

        // Subcase B (F4): Active unrevocable lease -> monotonic clock advances 70 ms after ping_unlock
        // -> exact order: clamp(10), clamp(11), wait_monotonic(180), unlock(11), unlock(10), unlock(1)!
        let st_b = FakeCtlState::new(1);
        let mut g_b = AlsaControlGuard::open_with(
            FakeCtlBackend(st_b.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .unwrap();
        g_b.ping_unlock().unwrap();
        assert_eq!(g_b.last_grant_mono_ms(), Some(5000));
        st_b.borrow_mut().mono_ms = 5070; // 70 ms elapsed on CLOCK_MONOTONIC => 180 ms remaining
        st_b.borrow_mut().ops.clear();
        g_b.safe_shutdown().unwrap();
        assert_eq!(
            st_b.borrow().ops,
            vec![
                "write:10=153",
                "write:11=153",
                "wait_monotonic:180",
                "unlock:11",
                "unlock:10",
                "unlock:1",
            ]
        );
        // Idempotent second call does nothing.
        st_b.borrow_mut().ops.clear();
        g_b.safe_shutdown().unwrap();
        assert!(st_b.borrow().ops.is_empty());

        // Subcase C: Active revocable lease where revoke returns EIO ->
        // exact order: clamp(10), clamp(11), revoke_fail, wait_monotonic(remaining), unlock(11..1), returns Err!
        let st_c = FakeCtlState::new(0);
        let mut g_c = AlsaControlGuard::open_with(
            FakeCtlBackend(st_c.clone()),
            0,
            "/dev/snd/controlC0",
            &profile,
        )
        .unwrap();
        g_c.ping_unlock().unwrap();
        st_c.borrow_mut().mono_ms = 5100; // 100 ms elapsed => 150 ms remaining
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
                "wait_monotonic:150",
                "unlock:11",
                "unlock:10",
                "unlock:1",
            ]
        );

        // Real Linux CLOCK_MONOTONIC smoke test: wait_monotonic(40) waits >= 35 ms on monotonic_ms().
        let t0 = monotonic_ms().unwrap();
        wait_monotonic(40);
        assert!(monotonic_ms().unwrap().saturating_sub(t0) >= 35);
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
}
