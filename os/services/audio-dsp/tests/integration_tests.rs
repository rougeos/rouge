// SPDX-License-Identifier: MIT
//! Comprehensive verification suite for `rouge-audio-dsp` (Stage C1a).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use rouge_audio_dsp::alsa::{
    apply_gain_to_controls, db_to_ctl_raw, decode_activity_rate, discover_hwmon_temp_paths,
    find_alsa_card_in, parse_hwmon_millicelsius, resolve_gain_write_raw, unlock_magic_for_range,
    validate_ctl_slot_count, verify_safe_gain_representable, SndCtlElemId, SndCtlElemInfo,
    SndCtlElemInfoInteger, SndCtlElemInfoValue, SndCtlElemValue, SndPcmHwParams, SndPcmSwParams,
    VolumeControl, HW_PARAM_INTERVAL_CHANNELS, HW_PARAM_INTERVAL_RATE, SNDRV_CTL_ELEM_TYPE_BOOLEAN,
    SNDRV_CTL_ELEM_TYPE_INTEGER, SNDRV_CTL_ELEM_TYPE_INTEGER64, SNDRV_PCM_FORMAT_S32_LE,
};
use rouge_audio_dsp::json;
use rouge_audio_dsp::profiles::{
    collect_default_profile_dirs, load_profiles, load_profiles_from_dirs, match_profile,
    parse_dt_compatible_bytes, read_machine_ids_from, SpeakerProfile, MAX_PROFILE_BYTES,
};
use rouge_audio_dsp::safety::SafetyEngine;

const TEST_UNLOCK_MAGIC: u32 = 0x5a5a_c3c3;

fn temp_test_dir(tag: &str) -> PathBuf {
    let mut dir = std::env::temp_dir();
    dir.push(format!(
        "rouge-audio-dsp-test-{}-{}-{}",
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
            unlock_control: "Synthetic Guard Unlock",
            activity_control: None,
            unlock_magic: TEST_UNLOCK_MAGIC,
            ping_interval_ms: 80,
            lease_timeout_ms: 250,
            poll_timeout_ms: 120,
            extra_guard_field: "",
        }
    }
}

fn build_profile_json(
    id: &str,
    compat: &str,
    mixer_ctl: &str,
    card_id: &str,
    safe_gain_db: f64,
    max_gain_db: Option<f64>,
    guard: &GuardParams<'_>,
    extra_top_field: &str,
) -> String {
    let activity_json = match guard.activity_control {
        Some(name) => format!(r#""{name}""#),
        None => "null".to_string(),
    };
    let max_gain_line = match max_gain_db {
        Some(v) => format!("\n  \"max_gain_db\": {v},"),
        None => String::new(),
    };
    format!(
        r#"{{
  "id": "{id}",
  "compatibles": ["{compat}"],
  "model_name": "Generic Test Speaker",
  "sample_rate": 48000,
  "sense_channels": 4,
  "sense_pcm_device": 2,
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
  "safe_gain_db": {safe_gain_db},{max_gain_line}
  "amp_step_db": 0.5,
  "amp_hwmon_name": null,{extra_top_field}
  "drivers": [
    {{
      "name": "left",
      "mixer_volume_control": "{mixer_ctl}",
      "sense_v_slot": 0,
      "sense_i_slot": 1,
      "thermal": {{
        "v_scale": 16.0,
        "i_scale": 4.0,
        "r_dc_25c": 6.0,
        "tempco_alpha": 0.00393,
        "r_th_coil_to_mag": 14.0,
        "c_th_coil": 0.08,
        "r_th_mag_to_amb": 12.0,
        "c_th_mag": 3.5,
        "warn_coil_temp_c": 80.0,
        "max_coil_temp_c": 95.0,
        "emergency_coil_temp_c": 105.0,
        "ambient_temp_c": 25.0
      }},
      "excursion": {{
        "f0_hz": 110.0,
        "q_ts": 0.9,
        "bl_over_kms_mm_per_v": 0.14,
        "x_warn_mm": 0.40,
        "x_max_mm": 0.55
      }}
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
        "Left Speaker Volume",
        "TestCard",
        -24.0,
        Some(0.0),
        &GuardParams::default(),
        "",
    )
}

#[test]
fn test_strict_json_parser_hardening() {
    // Reject duplicate keys.
    assert!(json::parse(r#"{"a": 1, "a": 2}"#).is_err());
    // Reject trailing garbage.
    assert!(json::parse(r#"{"a": 1} extra"#).is_err());
    // Reject non-finite overflow float.
    assert!(json::parse(r#"{"a": 1e999}"#).is_err());
    // Reject excessive nesting depth.
    let deep = "[".repeat(40) + &"]".repeat(40);
    assert!(json::parse(&deep).is_err());
    // Reject integer beyond exact f64 range in get_usize.
    let huge = json::parse(r#"{"n": 18446744073709551616}"#).unwrap();
    assert!(huge.get_usize("n").is_err());
}

#[test]
fn test_profile_kernel_guard_validation_and_deny_unknown_fields() {
    // Positive control 1: valid alsa_volume_lock profile with activity_control = null.
    let p_lock =
        SpeakerProfile::from_json_str(&valid_profile_json("gen-lock", "vendor,locked")).unwrap();
    assert_eq!(p_lock.kernel_guard.kind_str(), "alsa_volume_lock");
    assert_eq!(p_lock.kernel_guard.activity_control, None);
    assert_eq!(p_lock.kernel_guard.unlock_magic, TEST_UNLOCK_MAGIC);
    assert_eq!(p_lock.max_gain_db, 0.0);

    // Positive control 2: valid alsa_volume_lock profile with activity_control set.
    let with_act = build_profile_json(
        "gen-act",
        "vendor,locked",
        "Left Speaker Volume",
        "TestCard",
        -24.0,
        Some(-6.0),
        &GuardParams {
            activity_control: Some("Speaker Active Rate"),
            ..GuardParams::default()
        },
        "",
    );
    let p_act = SpeakerProfile::from_json_str(&with_act).unwrap();
    assert_eq!(
        p_act.kernel_guard.activity_control.as_deref(),
        Some("Speaker Active Rate")
    );
    assert_eq!(p_act.max_gain_db, -6.0);

    // Negative control: kernel_guard.kind = "none" MUST be refused.
    let bad_none = build_profile_json(
        "bad-none",
        "vendor,gen",
        "Left Speaker Volume",
        "TestCard",
        -20.0,
        Some(0.0),
        &GuardParams {
            kind: "none",
            ..GuardParams::default()
        },
        "",
    );
    assert!(SpeakerProfile::from_json_str(&bad_none).is_err());

    // Negative control: unlock_magic = 0 or 1 refused.
    for bad_magic in [0u32, 1u32] {
        let s = build_profile_json(
            "bad-magic",
            "vendor,gen",
            "Left Speaker Volume",
            "TestCard",
            -20.0,
            Some(0.0),
            &GuardParams {
                unlock_magic: bad_magic,
                ..GuardParams::default()
            },
            "",
        );
        assert!(SpeakerProfile::from_json_str(&s).is_err());
    }

    // Negative controls: invalid lease timing bounds refused.
    let bad_timings = [
        (5, 250, 120),
        (250, 250, 120),
        (80, 6000, 120),
        (80, 250, 60),
        (80, 250, 250),
        (5001, 5002, 5001),
    ];
    for (ping, lease, poll) in bad_timings {
        let s = build_profile_json(
            "bad-timing",
            "vendor,gen",
            "Left Speaker Volume",
            "TestCard",
            -20.0,
            Some(0.0),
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
            "timing ({ping}, {lease}, {poll}) must fail validation"
        );
    }

    // Negative controls: empty or > 43 byte unlock_control / activity_control refused.
    let long_ctl = "A".repeat(44);
    for ctl in ["", long_ctl.as_str()] {
        let s = build_profile_json(
            "bad-uctl",
            "vendor,gen",
            "Left Speaker Volume",
            "TestCard",
            -20.0,
            Some(0.0),
            &GuardParams {
                unlock_control: ctl,
                ..GuardParams::default()
            },
            "",
        );
        assert!(SpeakerProfile::from_json_str(&s).is_err());

        let s_act = build_profile_json(
            "bad-actl",
            "vendor,gen",
            "Left Speaker Volume",
            "TestCard",
            -20.0,
            Some(0.0),
            &GuardParams {
                activity_control: Some(ctl),
                ..GuardParams::default()
            },
            "",
        );
        assert!(SpeakerProfile::from_json_str(&s_act).is_err());
    }

    // Negative control: positive safe_gain_db MUST be refused.
    let bad_gain = build_profile_json(
        "bad-gain",
        "vendor,gen",
        "Left Speaker Volume",
        "TestCard",
        3.0,
        Some(0.0),
        &GuardParams::default(),
        "",
    );
    assert!(SpeakerProfile::from_json_str(&bad_gain).is_err());

    // Negative control: unknown field at top level or inside kernel_guard MUST be refused.
    let bad_unknown_top = build_profile_json(
        "bad-unk",
        "vendor,gen",
        "Left Speaker Volume",
        "TestCard",
        -20.0,
        Some(0.0),
        &GuardParams::default(),
        r#"
  "unexpected_field": true,"#,
    );
    assert!(SpeakerProfile::from_json_str(&bad_unknown_top).is_err());

    let bad_unknown_guard = build_profile_json(
        "bad-unk-guard",
        "vendor,gen",
        "Left Speaker Volume",
        "TestCard",
        -20.0,
        Some(0.0),
        &GuardParams {
            extra_guard_field: r#",
    "unexpected_guard_option": 1"#,
            ..GuardParams::default()
        },
        "",
    );
    assert!(SpeakerProfile::from_json_str(&bad_unknown_guard).is_err());

    // Negative control: removed legacy audio-path fields are rejected as unknown fields.
    let legacy_field = build_profile_json(
        "bad-legacy",
        "vendor,gen",
        "Left Speaker Volume",
        "TestCard",
        -20.0,
        Some(0.0),
        &GuardParams::default(),
        r#"
  "playback_channels": 2,"#,
    );
    assert!(SpeakerProfile::from_json_str(&legacy_field).is_err());

    // Negative control: empty mixer_volume_control or card_id_match refused.
    let bad_ctl = build_profile_json(
        "bad-ctl",
        "vendor,gen",
        "",
        "TestCard",
        -20.0,
        Some(0.0),
        &GuardParams::default(),
        "",
    );
    assert!(SpeakerProfile::from_json_str(&bad_ctl).is_err());

    let bad_card = build_profile_json(
        "bad-card",
        "vendor,gen",
        "Left Speaker Volume",
        "",
        -20.0,
        Some(0.0),
        &GuardParams::default(),
        "",
    );
    assert!(SpeakerProfile::from_json_str(&bad_card).is_err());
}

#[test]
fn test_profile_directory_security_and_search_order() {
    let root = temp_test_dir("dirs");
    let variants = root.join("variants");
    let v_b = variants.join("beta").join("audio-dsp");
    let v_a = variants.join("alpha").join("audio-dsp");
    let fallback = root.join("fallback");
    fs::create_dir_all(&v_b).unwrap();
    fs::create_dir_all(&v_a).unwrap();
    fs::create_dir_all(&fallback).unwrap();

    let missing_dirs =
        collect_default_profile_dirs(&root.join("no-variants"), &root.join("no-fallback"))
            .expect("missing dirs should not error");
    assert!(missing_dirs.is_empty());

    let dirs = collect_default_profile_dirs(&variants, &fallback).unwrap();
    assert_eq!(dirs, vec![v_a.clone(), v_b.clone(), fallback.clone()]);

    fs::write(v_a.join("a.json"), valid_profile_json("prof-a", "vendor,a")).unwrap();
    fs::write(
        fallback.join("f.json"),
        valid_profile_json("prof-f", "vendor,f"),
    )
    .unwrap();

    let loaded = load_profiles_from_dirs(&dirs, false).expect("load valid profiles");
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0].id, "prof-a");
    assert_eq!(loaded[1].id, "prof-f");

    fs::write(
        v_b.join("dup.json"),
        valid_profile_json("prof-a", "vendor,b"),
    )
    .unwrap();
    assert!(load_profiles_from_dirs(&dirs, false).is_err());
    fs::remove_file(v_b.join("dup.json")).unwrap();

    let big_dir = root.join("oversized");
    fs::create_dir_all(&big_dir).unwrap();
    let pad = " ".repeat(MAX_PROFILE_BYTES + 100);
    fs::write(big_dir.join("big.json"), format!("{pad}{{}}")).unwrap();
    assert!(load_profiles(Some(&big_dir)).is_err());

    #[cfg(unix)]
    {
        let sym_dir = root.join("symlink");
        fs::create_dir_all(&sym_dir).unwrap();
        std::os::unix::fs::symlink(v_a.join("a.json"), sym_dir.join("link.json")).unwrap();
        assert!(load_profiles(Some(&sym_dir)).is_err());
    }

    let corrupt_dir = root.join("corrupt");
    fs::create_dir_all(&corrupt_dir).unwrap();
    fs::write(corrupt_dir.join("bad.json"), "{not valid json").unwrap();
    assert!(load_profiles(Some(&corrupt_dir)).is_err());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_machine_id_dt_and_dmi_matching() {
    let dir = temp_test_dir("machine-id");
    let dt_path = dir.join("compatible");
    let dmi_path = dir.join("product_name");

    fs::write(&dt_path, b"vendor,board-x\0vendor,soc-1\0").unwrap();
    fs::write(&dmi_path, b"Standard PC (Q35 + ICH9, 2009)\n").unwrap();

    let ids = read_machine_ids_from(&dt_path, &dmi_path);
    assert_eq!(
        ids,
        vec![
            "vendor,board-x".to_string(),
            "vendor,soc-1".to_string(),
            "Standard PC (Q35 + ICH9, 2009)".to_string(),
        ]
    );
    assert_eq!(
        parse_dt_compatible_bytes(b"a,1\0\0b,2\0"),
        vec!["a,1".to_string(), "b,2".to_string()]
    );

    let p_dmi = SpeakerProfile::from_json_str(&valid_profile_json(
        "dmi-prof",
        "Standard PC (Q35 + ICH9, 2009)",
    ))
    .unwrap();
    let p_dt =
        SpeakerProfile::from_json_str(&valid_profile_json("dt-prof", "vendor,board-x")).unwrap();

    let list = [p_dmi, p_dt];
    let matched = match_profile(&list, &ids).expect("should match");
    assert_eq!(matched.id, "dt-prof");

    let dmi_only = read_machine_ids_from(&dir.join("missing-dt"), &dmi_path);
    let matched_dmi = match_profile(&list, &dmi_only).expect("should match DMI");
    assert_eq!(matched_dmi.id, "dmi-prof");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_safety_engine_thermal_excursion_cool_idle_and_sample_rate() {
    let profile =
        SpeakerProfile::from_json_str(&valid_profile_json("lock-therm", "vendor,lock")).unwrap();
    let mut safety = SafetyEngine::new(&profile);
    assert_eq!(safety.sample_rate(), 48_000);
    // Conservative hot-start begins clamped at safe_gain_db.
    assert!(safety.hw_clamp_engaged());
    assert_eq!(safety.targets().hw_gain_target_db, profile.safe_gain_db);

    // Cool down to ambient so we can test the full warm-up ramp.
    for _ in 0..80 {
        safety.cool_idle(1.0);
    }
    assert!(!safety.hw_clamp_engaged());
    assert!(safety.targets().hw_gain_target_db <= profile.max_gain_db);

    let hot_sense: Vec<f32> = (0..256)
        .flat_map(|_| [0.95_f32, 0.95_f32, 0.0, 0.0])
        .collect();
    let mut saw_pre_emergency_attenuation = false;
    for _ in 0..450 {
        let t = safety.process_sense_f32(&hot_sense);
        assert!(t.thermal_attenuation_db <= 0.0);
        assert!(t.excursion_attenuation_db <= 0.0);
        assert!(t.emergency_clamp_db <= 0.0);
        assert!(t.hw_gain_target_db <= profile.max_gain_db);
        if !safety.hw_clamp_engaged() && t.max_coil_temp_c > 82.0 && t.hw_gain_target_db < -0.5 {
            saw_pre_emergency_attenuation = true;
        }
    }
    assert!(
        saw_pre_emergency_attenuation,
        "must smoothly attenuate hardware gain above warn_coil_temp_c before emergency"
    );
    assert!(safety.hw_clamp_engaged());
    let clamped_db = safety.targets().hw_gain_target_db;
    assert!(
        clamped_db <= -24.0,
        "expected clamp <= safe_gain_db (-24 dB), got {clamped_db}"
    );
    let temp_before_rate_change = safety.targets().max_coil_temp_c;

    // Runtime sample-rate switch updates biquad cleanly while preserving thermal state.
    safety.set_sample_rate(96_000);
    assert_eq!(safety.sample_rate(), 96_000);
    assert!((safety.targets().max_coil_temp_c - temp_before_rate_change).abs() < 1e-6);

    // Passive idle cooling brings coil back toward ambient and clears emergency hysteresis.
    for _ in 0..60 {
        safety.cool_idle(1.0);
    }
    assert!(!safety.hw_clamp_engaged());
    assert!(
        safety.targets().max_coil_temp_c < 45.0,
        "coil should cool toward ambient: {}",
        safety.targets().max_coil_temp_c
    );
    assert!(
        safety.targets().hw_gain_target_db <= profile.max_gain_db
            && safety.targets().hw_gain_target_db > profile.max_gain_db - 0.05,
        "expected cooled recovery near max_gain_db, got {}",
        safety.targets().hw_gain_target_db
    );

    // Non-finite sense inputs latch a safety fault (fail CLOSED, block renewal).
    let nan_sense = vec![f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0].repeat(64);
    let t = safety.process_sense_f32(&nan_sense);
    assert!(t.max_coil_temp_c.is_finite());
    assert!(t.fault_active);
    assert!(!t.allow_renewal);
    assert!(safety.hw_clamp_engaged());
    assert!(t.hw_gain_target_db <= profile.safe_gain_db);
}

#[test]
fn test_alsa_helpers_and_sysfs_discovery() {
    // db_to_ctl_raw mapping & fail-safe bounds.
    assert_eq!(db_to_ctl_raw(0.0, 0, 201, 0.5), 201);
    assert_eq!(db_to_ctl_raw(-20.0, 0, 201, 0.5), 161);
    assert_eq!(db_to_ctl_raw(-120.0, 0, 201, 0.5), 0);
    assert_eq!(db_to_ctl_raw(6.0, 0, 201, 0.5), 201); // NEVER boosts!
    assert_eq!(db_to_ctl_raw(f64::NAN, 0, 201, 0.5), 0); // fail-safe min
    assert_eq!(db_to_ctl_raw(f64::INFINITY, 0, 201, 0.5), 0);

    // Representability check.
    assert!(verify_safe_gain_representable(0, 201, -24.0, 0.5).is_ok());
    assert!(verify_safe_gain_representable(0, 20, -24.0, 0.5).is_err());
    assert!(verify_safe_gain_representable(100, 100, -24.0, 0.5).is_err());

    // Slot count validation (1..=128 INTEGER, 1..=64 INTEGER64).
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

    // Unlock magic range validation & out-of-range rejection.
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

    // Activity control decoding: boolean vs integer rate.
    assert_eq!(
        decode_activity_rate(SNDRV_CTL_ELEM_TYPE_BOOLEAN, 0, 48_000).unwrap(),
        0
    );
    assert_eq!(
        decode_activity_rate(SNDRV_CTL_ELEM_TYPE_BOOLEAN, 1, 48_000).unwrap(),
        48_000
    );
    assert_eq!(
        decode_activity_rate(SNDRV_CTL_ELEM_TYPE_INTEGER, 0, 48_000).unwrap(),
        0
    );
    assert_eq!(
        decode_activity_rate(SNDRV_CTL_ELEM_TYPE_INTEGER, 44_100, 48_000).unwrap(),
        44_100
    );
    assert_eq!(
        decode_activity_rate(SNDRV_CTL_ELEM_TYPE_INTEGER, 96_000, 48_000).unwrap(),
        96_000
    );
    assert!(decode_activity_rate(SNDRV_CTL_ELEM_TYPE_INTEGER, 123, 48_000).is_err());

    // ALSA struct helpers.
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
    let mut val = SndCtlElemValue::default();
    val.set_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER, 0, 161);
    val.set_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER64, 1, 201);
    assert_eq!(val.get_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER, 0), 161);
    assert_eq!(val.get_int_slot(SNDRV_CTL_ELEM_TYPE_INTEGER64, 1), 201);
    let hw = SndPcmHwParams::for_capture_refine(SNDRV_PCM_FORMAT_S32_LE, 48_000, 8);
    assert_eq!(hw.intervals[HW_PARAM_INTERVAL_CHANNELS].min, 8);
    assert_eq!(hw.intervals[HW_PARAM_INTERVAL_RATE].max, 48_000);
    let sw = SndPcmSwParams::for_capture(256, 1024);
    assert_eq!(sw.avail_min, 256);
    assert!(sw.boundary >= 1024);

    // hwmon millicelsius parsing.
    assert_eq!(parse_hwmon_millicelsius("34500\n"), Some(34.5));
    assert_eq!(parse_hwmon_millicelsius("-93000\n"), None);
    assert_eq!(parse_hwmon_millicelsius("not-a-num"), None);

    // Fake sysfs discovery.
    let dir = temp_test_dir("sysfs");
    let sound = dir.join("sound");
    fs::create_dir_all(sound.join("card1")).unwrap();
    fs::create_dir_all(sound.join("card0")).unwrap();
    fs::write(sound.join("card0/id"), "PCH\n").unwrap();
    fs::write(sound.join("card1/id"), "TestSpeakerCard\n").unwrap();
    assert_eq!(find_alsa_card_in(&sound, "TestSpeakerCard").unwrap(), 1);
    assert!(find_alsa_card_in(&sound, "NoSuchCard").is_err());

    let hwmon = dir.join("hwmon");
    fs::create_dir_all(hwmon.join("hwmon0")).unwrap();
    fs::create_dir_all(hwmon.join("hwmon1")).unwrap();
    fs::write(hwmon.join("hwmon0/name"), "coretemp\n").unwrap();
    fs::write(hwmon.join("hwmon0/temp1_input"), "45000\n").unwrap();
    fs::write(hwmon.join("hwmon1/name"), "amp-sensor\n").unwrap();
    fs::write(hwmon.join("hwmon1/temp1_input"), "31200\n").unwrap();
    let paths = discover_hwmon_temp_paths(&hwmon, "amp-sensor");
    assert_eq!(paths, vec![hwmon.join("hwmon1/temp1_input")]);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_cli_behavior_and_exit_codes() {
    let bin = env!("CARGO_BIN_EXE_rouge-audio-dsp");
    let dir = temp_test_dir("cli");

    let help = Command::new(bin).arg("--help").output().expect("run --help");
    assert_eq!(help.status.code(), Some(0));

    let unk = Command::new(bin).arg("--mock").output().expect("run unknown");
    assert_eq!(unk.status.code(), Some(2));

    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let bad_arg = OsStr::from_bytes(&[0xff, 0xfe]);
        let res = Command::new(bin).arg(bad_arg).output().expect("run non-utf8");
        assert_eq!(res.status.code(), Some(2));
    }

    let chk = Command::new(bin)
        .args(["--profiles-dir", dir.to_str().unwrap(), "--check-profile"])
        .output()
        .expect("run --check-profile");
    assert_eq!(chk.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&chk.stdout).trim(), "none");

    let run = Command::new(bin)
        .args(["--profiles-dir", dir.to_str().unwrap()])
        .output()
        .expect("run no-profile");
    assert_eq!(run.status.code(), Some(0));
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(
        combined.contains("no matching speaker protection profile for this machine; exiting"),
        "unexpected output: {combined}"
    );

    fs::write(dir.join("broken.json"), "{").unwrap();
    let bad = Command::new(bin)
        .args(["--profiles-dir", dir.to_str().unwrap(), "--check-profile"])
        .output()
        .expect("run corrupt");
    assert_eq!(bad.status.code(), Some(1));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_finding0_max_gain_db_required_and_enforced() {
    // Missing max_gain_db MUST be rejected (no default).
    let without_max = build_profile_json(
        "no-max",
        "vendor,nomax",
        "Left Speaker Volume",
        "TestCard",
        -24.0,
        None,
        &GuardParams::default(),
        "",
    );
    assert!(
        SpeakerProfile::from_json_str(&without_max).is_err(),
        "profile missing required max_gain_db must be rejected"
    );

    // Invalid max_gain_db (> 0.0 or <= safe_gain_db) MUST be rejected.
    for bad_max in [0.5, -24.0, -30.0] {
        let bad = build_profile_json(
            "bad-max",
            "vendor,badmax",
            "Left Speaker Volume",
            "TestCard",
            -24.0,
            Some(bad_max),
            &GuardParams::default(),
            "",
        );
        assert!(
            SpeakerProfile::from_json_str(&bad).is_err(),
            "max_gain_db={bad_max} with safe_gain_db=-24.0 must be rejected"
        );
    }

    // Valid continuous-safe ceiling max_gain_db = -11.0 is accepted and never exceeded even when cool.
    let with_max = build_profile_json(
        "with-max",
        "vendor,withmax",
        "Left Speaker Volume",
        "TestCard",
        -24.0,
        Some(-11.0),
        &GuardParams::default(),
        "",
    );
    let profile = SpeakerProfile::from_json_str(&with_max).expect("valid max_gain_db");
    assert_eq!(profile.max_gain_db, -11.0);

    let mut safety = SafetyEngine::new(&profile);
    for _ in 0..100 {
        safety.cool_idle(1.0);
    }
    assert!(!safety.hw_clamp_engaged());
    assert!(
        safety.targets().hw_gain_target_db <= -11.0 + 1e-9,
        "cool SafetyEngine must never exceed max_gain_db (-11.0), got {}",
        safety.targets().hw_gain_target_db
    );
}

#[test]
fn test_single_gain_write_point_enforces_max_gain_db_on_garbage_inputs() {
    // Control range 0..=201 with 0.5 dB step, safe_gain_db = -24.0 (raw 153),
    // continuous-safe ceiling max_gain_db = -11.0 (raw 179).
    let safe_db = -24.0;
    let max_db = -11.0;
    let min = 0;
    let max = 201;
    let step = 0.5;
    let expected_ceiling_raw = 179; // 201 - ceil(11.0 / 0.5) = 201 - 22
    let expected_safe_raw = 153; // 201 - ceil(24.0 / 0.5) = 201 - 48

    assert_eq!(
        resolve_gain_write_raw(5.0, safe_db, max_db, min, max, step),
        expected_ceiling_raw
    );
    assert_eq!(
        resolve_gain_write_raw(0.0, safe_db, max_db, min, max, step),
        expected_ceiling_raw
    );
    assert_eq!(
        resolve_gain_write_raw(f64::NAN, safe_db, max_db, min, max, step),
        expected_safe_raw
    );
    assert_eq!(
        resolve_gain_write_raw(f64::INFINITY, safe_db, max_db, min, max, step),
        expected_safe_raw
    );
    assert_eq!(
        resolve_gain_write_raw(f64::NEG_INFINITY, safe_db, max_db, min, max, step),
        expected_safe_raw
    );
    // Non-integral attenuation below ceiling rounds toward MORE attenuation.
    assert_eq!(
        resolve_gain_write_raw(-11.1, safe_db, max_db, min, max, step),
        178
    );

    // Feed the exact same garbage targets through apply_gain_to_controls (the single write point),
    // including a pre-seeded stale cache, and verify every written raw value directly.
    let mut ctls = vec![VolumeControl {
        id: SndCtlElemId {
            numid: 1,
            ..SndCtlElemId::default()
        },
        elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
        count: 2,
        min,
        max,
        last_written_raw: Some(201), // stale cache above ceiling
    }];
    let cases = [
        (5.0, expected_ceiling_raw),
        (0.0, expected_ceiling_raw),
        (f64::NAN, expected_safe_raw),
        (f64::INFINITY, expected_safe_raw),
        (f64::NEG_INFINITY, expected_safe_raw),
    ];
    for (target, want_raw) in cases {
        ctls[0].last_written_raw = Some(201);
        let mut written: Vec<i64> = Vec::new();
        apply_gain_to_controls(&mut ctls, target, safe_db, max_db, step, false, |c, val| {
            for s in 0..c.count {
                written.push(val.get_int_slot(c.elem_type, s));
            }
            Ok(())
        })
        .expect("write ok");
        assert_eq!(
            written,
            vec![want_raw, want_raw],
            "target {target:?} must write raw {want_raw} across all slots"
        );
    }
}

#[test]
fn test_finding6_multi_control_partial_failure_writes_all_controls_and_all_slots() {
    let mut ctls = vec![
        VolumeControl {
            id: SndCtlElemId {
                numid: 10,
                ..SndCtlElemId::default()
            },
            elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
            count: 96, // > 64 slots supported for INTEGER
            min: 0,
            max: 201,
            last_written_raw: Some(190),
        },
        VolumeControl {
            id: SndCtlElemId {
                numid: 11,
                ..SndCtlElemId::default()
            },
            elem_type: SNDRV_CTL_ELEM_TYPE_INTEGER64,
            count: 64,
            min: 0,
            max: 201,
            last_written_raw: None,
        },
    ];

    let mut attempted_numids = Vec::new();
    let res = apply_gain_to_controls(&mut ctls, -24.0, -24.0, -6.0, 0.5, true, |ctl, val| {
        attempted_numids.push(ctl.id.numid);
        for slot in 0..ctl.count {
            assert_eq!(
                val.get_int_slot(ctl.elem_type, slot),
                153,
                "every slot 0..{} must be populated with safe raw 153",
                ctl.count
            );
        }
        if ctl.id.numid == 10 {
            Err("control 10 write failed".to_string())
        } else {
            Ok(())
        }
    });

    assert!(res.is_err(), "partial write failure must return Err");
    assert_eq!(
        attempted_numids,
        vec![10, 11],
        "control 10 failure must not short-circuit clamping control 11"
    );
    assert_eq!(
        ctls[0].last_written_raw, None,
        "failed control cache must be invalidated"
    );
    assert_eq!(
        ctls[1].last_written_raw,
        Some(153),
        "succeeded control must cache exact raw value"
    );
}

#[test]
fn test_finding1_euler_instability_and_nan_fail_closed() {
    // safe_gain_db == 0.0 and > -6.0 must be rejected.
    let bad_safe_zero = build_profile_json(
        "bad-safe-zero",
        "vendor,gen",
        "Left Speaker Volume",
        "TestCard",
        0.0,
        Some(0.0),
        &GuardParams::default(),
        "",
    );
    assert!(
        SpeakerProfile::from_json_str(&bad_safe_zero).is_err(),
        "safe_gain_db == 0.0 must be rejected"
    );

    let bad_safe_minus3 = build_profile_json(
        "bad-safe-m3",
        "vendor,gen",
        "Left Speaker Volume",
        "TestCard",
        -3.0,
        Some(0.0),
        &GuardParams::default(),
        "",
    );
    assert!(
        SpeakerProfile::from_json_str(&bad_safe_minus3).is_err(),
        "safe_gain_db > -6.0 must be rejected"
    );

    let extreme_c_coil = valid_profile_json("bad-ccoil", "vendor,gen")
        .replace("\"c_th_coil\": 0.08", "\"c_th_coil\": 0.0001");
    assert!(
        SpeakerProfile::from_json_str(&extreme_c_coil).is_err(),
        "tiny c_th_coil below physical bound must be rejected"
    );

    let extreme_v_scale = valid_profile_json("bad-vscale", "vendor,gen")
        .replace("\"v_scale\": 16.0", "\"v_scale\": 1e200");
    assert!(
        SpeakerProfile::from_json_str(&extreme_v_scale).is_err(),
        "huge v_scale above physical bound must be rejected"
    );

    // Backward Euler stays unconditionally finite and stable even on huge dt (25_000 s)
    // and minimum valid time constants (r_th=0.1, c_th=1e-3 -> tau=1e-4 s).
    let stiff_json = valid_profile_json("stiff", "vendor,stiff")
        .replace("\"r_th_coil_to_mag\": 14.0", "\"r_th_coil_to_mag\": 0.1")
        .replace("\"c_th_coil\": 0.08", "\"c_th_coil\": 0.001")
        .replace("\"c_th_mag\": 3.5", "\"c_th_mag\": 0.001");
    let stiff_prof = SpeakerProfile::from_json_str(&stiff_json).expect("valid stiff profile");
    let mut stiff_safety = SafetyEngine::new(&stiff_prof);
    let t_huge_dt = stiff_safety.cool_idle(25_000.0);
    assert!(t_huge_dt.max_coil_temp_c.is_finite());
    assert!((t_huge_dt.max_coil_temp_c - 25.0).abs() < 1e-3);
    assert!(!t_huge_dt.fault_active);

    // Non-finite sense samples must fail CLOSED (engage clamp, target <= safe_gain_db, block renewal).
    let profile =
        SpeakerProfile::from_json_str(&valid_profile_json("nan-fail", "vendor,nan")).unwrap();
    let mut safety = SafetyEngine::new(&profile);
    for _ in 0..80 {
        safety.cool_idle(1.0);
    }
    assert!(!safety.hw_clamp_engaged());
    let nan_sense = vec![f32::NAN, 0.5, 0.0, 0.0].repeat(64);
    let t = safety.process_sense_f32(&nan_sense);
    assert!(
        safety.hw_clamp_engaged(),
        "NaN sense input must engage hw clamp (fail closed)"
    );
    assert!(t.fault_active);
    assert!(!t.allow_renewal);
    assert!(
        t.hw_gain_target_db <= profile.safe_gain_db,
        "NaN sense input must clamp target <= safe_gain_db, got {}",
        t.hw_gain_target_db
    );
}

#[test]
fn test_finding3_conservative_hot_start_on_restart() {
    let profile =
        SpeakerProfile::from_json_str(&valid_profile_json("hot-start", "vendor,hot")).unwrap();
    let safety = SafetyEngine::new(&profile);
    assert!(
        safety.hw_clamp_engaged(),
        "fresh SafetyEngine must start conservatively clamped"
    );
    assert!(
        safety.targets().max_coil_temp_c >= profile.drivers[0].thermal.warn_coil_temp_c,
        "fresh SafetyEngine must start with conservative hot coil estimate, got {}",
        safety.targets().max_coil_temp_c
    );
    assert!(
        safety.targets().hw_gain_target_db <= profile.safe_gain_db,
        "fresh SafetyEngine must start clamped <= safe_gain_db, got {}",
        safety.targets().hw_gain_target_db
    );
    assert!(
        !safety.allows_renewal(),
        "fresh SafetyEngine must not allow renewal before fresh valid sense frames"
    );
}

#[test]
fn test_finding5_conservative_gain_conversion_ceil_and_no_overflow() {
    // -24.1 dB with 0.5 dB step = 48.2 steps -> must round UP to 49 steps (201 - 49 = 152).
    assert_eq!(
        db_to_ctl_raw(-24.1, 0, 201, 0.5),
        152,
        "db_to_ctl_raw must round toward greater attenuation"
    );
    // Wide INTEGER64 range must not overflow i64 subtraction.
    assert_eq!(db_to_ctl_raw(-6.0, i64::MIN, 0, 0.5), -12);
    assert_eq!(db_to_ctl_raw(-6.0, i64::MIN, i64::MAX, 0.5), i64::MAX - 12);
}

#[test]
fn test_finding10_exact_card_match_and_duplicate_controls_rejected() {
    // Substring match must not match; duplicate exact IDs must fail.
    let dir = temp_test_dir("card-exact");
    let sound = dir.join("sound");
    fs::create_dir_all(sound.join("card0")).unwrap();
    fs::create_dir_all(sound.join("card1")).unwrap();
    fs::write(sound.join("card0/id"), "TestSpeakerCardHDMI\n").unwrap();
    fs::write(sound.join("card1/id"), "TestSpeakerCard\n").unwrap();
    assert_eq!(
        find_alsa_card_in(&sound, "TestSpeakerCard").unwrap(),
        1,
        "exact card match must not be shadowed by lower-index substring card"
    );
    assert!(
        find_alsa_card_in(&sound, "SpeakerCard").is_err(),
        "substring-only card match must be refused"
    );
    fs::write(sound.join("card0/id"), "TestSpeakerCard\n").unwrap();
    assert!(
        find_alsa_card_in(&sound, "TestSpeakerCard").is_err(),
        "ambiguous duplicate card IDs must be refused"
    );
    let _ = fs::remove_dir_all(&dir);

    // JSON unicode escape must reject leading '+' sign.
    assert!(
        json::parse(r#""\u+041""#).is_err(),
        "unicode escape with '+' sign must be rejected"
    );

    // Duplicate mixer_volume_control across two drivers must be rejected.
    let dup_drivers = r#"{
  "id": "dup-drv",
  "compatibles": ["vendor,dup"],
  "model_name": "Dup Test",
  "sample_rate": 48000,
  "sense_channels": 4,
  "sense_pcm_device": 2,
  "card_id_match": "TestCard",
  "kernel_guard": {
    "kind": "alsa_volume_lock",
    "unlock_control": "Synthetic Guard Unlock",
    "activity_control": null,
    "unlock_magic": 1515897795,
    "ping_interval_ms": 80,
    "lease_timeout_ms": 250,
    "poll_timeout_ms": 120
  },
  "safe_gain_db": -24.0,
  "max_gain_db": -6.0,
  "amp_step_db": 0.5,
  "amp_hwmon_name": null,
  "drivers": [
    {
      "name": "left",
      "mixer_volume_control": "Shared Volume",
      "sense_v_slot": 0,
      "sense_i_slot": 1,
      "thermal": {
        "v_scale": 16.0, "i_scale": 4.0, "r_dc_25c": 6.0, "tempco_alpha": 0.00393,
        "r_th_coil_to_mag": 14.0, "c_th_coil": 0.08, "r_th_mag_to_amb": 12.0, "c_th_mag": 3.5,
        "warn_coil_temp_c": 80.0, "max_coil_temp_c": 95.0, "emergency_coil_temp_c": 105.0, "ambient_temp_c": 25.0
      },
      "excursion": {
        "f0_hz": 110.0, "q_ts": 0.9, "bl_over_kms_mm_per_v": 0.14, "x_warn_mm": 0.40, "x_max_mm": 0.55
      }
    },
    {
      "name": "right",
      "mixer_volume_control": "Shared Volume",
      "sense_v_slot": 2,
      "sense_i_slot": 3,
      "thermal": {
        "v_scale": 16.0, "i_scale": 4.0, "r_dc_25c": 6.0, "tempco_alpha": 0.00393,
        "r_th_coil_to_mag": 14.0, "c_th_coil": 0.08, "r_th_mag_to_amb": 12.0, "c_th_mag": 3.5,
        "warn_coil_temp_c": 80.0, "max_coil_temp_c": 95.0, "emergency_coil_temp_c": 105.0, "ambient_temp_c": 25.0
      },
      "excursion": {
        "f0_hz": 110.0, "q_ts": 0.9, "bl_over_kms_mm_per_v": 0.14, "x_warn_mm": 0.40, "x_max_mm": 0.55
      }
    }
  ]
}"#;
    assert!(
        SpeakerProfile::from_json_str(dup_drivers).is_err(),
        "duplicate mixer_volume_control across drivers must be rejected"
    );

    // Overlapping sense slots across two drivers must be rejected.
    let dup_slots = dup_drivers
        .replace(
            "\"name\": \"right\",\n      \"mixer_volume_control\": \"Shared Volume\",\n      \"sense_v_slot\": 2,",
            "\"name\": \"right\",\n      \"mixer_volume_control\": \"Right Volume\",\n      \"sense_v_slot\": 1,",
        );
    assert!(
        SpeakerProfile::from_json_str(&dup_slots).is_err(),
        "overlapping sense slots across drivers must be rejected"
    );
}
