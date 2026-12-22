// SPDX-License-Identifier: MIT
//! Comprehensive verification suite for `rouge-audio-dsp` (Stage C1a).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use rouge_audio_dsp::alsa::{
    db_to_ctl_raw, decode_activity_rate, discover_hwmon_temp_paths, find_alsa_card_in,
    parse_hwmon_millicelsius, unlock_magic_for_range, SndCtlElemInfo, SndCtlElemInfoInteger,
    SndCtlElemInfoValue, SndCtlElemValue, SndPcmHwParams, SndPcmSwParams,
    HW_PARAM_INTERVAL_CHANNELS, HW_PARAM_INTERVAL_RATE, SNDRV_CTL_ELEM_TYPE_INTEGER,
    SNDRV_CTL_ELEM_TYPE_INTEGER64, SNDRV_PCM_FORMAT_S32_LE,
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
    guard: &GuardParams<'_>,
    extra_top_field: &str,
) -> String {
    let activity_json = match guard.activity_control {
        Some(name) => format!(r#""{name}""#),
        None => "null".to_string(),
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
  "safe_gain_db": {safe_gain_db},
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
}

#[test]
fn test_profile_kernel_guard_validation_and_deny_unknown_fields() {
    // Positive control 1: valid alsa_volume_lock profile with activity_control = null.
    let p_lock =
        SpeakerProfile::from_json_str(&valid_profile_json("gen-lock", "vendor,locked")).unwrap();
    assert_eq!(p_lock.kernel_guard.kind_str(), "alsa_volume_lock");
    assert_eq!(p_lock.kernel_guard.activity_control, None);
    assert_eq!(p_lock.kernel_guard.unlock_magic, TEST_UNLOCK_MAGIC);

    // Positive control 2: valid alsa_volume_lock profile with activity_control set.
    let with_act = build_profile_json(
        "gen-act",
        "vendor,locked",
        "Left Speaker Volume",
        "TestCard",
        -24.0,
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

    // Negative control: kernel_guard.kind = "none" MUST be refused.
    let bad_none = build_profile_json(
        "bad-none",
        "vendor,gen",
        "Left Speaker Volume",
        "TestCard",
        -20.0,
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
        (5, 250, 120),    // ping < 10
        (250, 250, 120),  // ping >= lease
        (80, 6000, 120),  // lease > 5000
        (80, 250, 60),    // poll < ping
        (80, 250, 250),   // poll >= lease
        (5001, 5002, 5001),
    ];
    for (ping, lease, poll) in bad_timings {
        let s = build_profile_json(
            "bad-timing",
            "vendor,gen",
            "Left Speaker Volume",
            "TestCard",
            -20.0,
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

    // Missing directories return empty cleanly.
    let missing_dirs =
        collect_default_profile_dirs(&root.join("no-variants"), &root.join("no-fallback"))
            .expect("missing dirs should not error");
    assert!(missing_dirs.is_empty());

    // Default search order: variants sorted by name, then fallback.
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

    // Duplicate profile ID across directories MUST fail closed.
    fs::write(
        v_b.join("dup.json"),
        valid_profile_json("prof-a", "vendor,b"),
    )
    .unwrap();
    assert!(load_profiles_from_dirs(&dirs, false).is_err());
    fs::remove_file(v_b.join("dup.json")).unwrap();

    // Oversized file (> 64 KiB) MUST fail closed.
    let big_dir = root.join("oversized");
    fs::create_dir_all(&big_dir).unwrap();
    let pad = " ".repeat(MAX_PROFILE_BYTES + 100);
    fs::write(big_dir.join("big.json"), format!("{pad}{{}}")).unwrap();
    assert!(load_profiles(Some(&big_dir)).is_err());

    // Symlinked JSON profile MUST fail closed.
    #[cfg(unix)]
    {
        let sym_dir = root.join("symlink");
        fs::create_dir_all(&sym_dir).unwrap();
        std::os::unix::fs::symlink(v_a.join("a.json"), sym_dir.join("link.json")).unwrap();
        assert!(load_profiles(Some(&sym_dir)).is_err());
    }

    // Corrupt JSON file in an existing directory MUST fail closed.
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

    // DT compatible has higher priority than DMI when both exist.
    let list = [p_dmi, p_dt];
    let matched = match_profile(&list, &ids).expect("should match");
    assert_eq!(matched.id, "dt-prof");

    // DMI matches when DT file is absent.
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
    assert_eq!(safety.targets().hw_gain_target_db, 0.0);

    let hot_sense: Vec<f32> = (0..256)
        .flat_map(|_| [0.95_f32, 0.95_f32, 0.0, 0.0])
        .collect();
    let mut saw_pre_emergency_attenuation = false;
    for _ in 0..450 {
        let t = safety.process_sense_f32(&hot_sense);
        assert!(t.thermal_attenuation_db <= 0.0);
        assert!(t.excursion_attenuation_db <= 0.0);
        assert!(t.emergency_clamp_db <= 0.0);
        assert!(t.hw_gain_target_db <= 0.0);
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
    for _ in 0..40 {
        safety.cool_idle(1.0);
    }
    assert!(!safety.hw_clamp_engaged());
    assert!(
        safety.targets().max_coil_temp_c < 45.0,
        "coil should cool toward ambient: {}",
        safety.targets().max_coil_temp_c
    );
    assert!(
        safety.targets().hw_gain_target_db <= 0.0 && safety.targets().hw_gain_target_db > -0.05,
        "expected cooled recovery near 0.0 dB, got {}",
        safety.targets().hw_gain_target_db
    );

    // Non-finite sense inputs never poison SafetyEngine state.
    let nan_sense = vec![f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0].repeat(64);
    let t = safety.process_sense_f32(&nan_sense);
    assert!(t.max_coil_temp_c.is_finite());
    assert!(t.thermal_attenuation_db.is_finite() && t.thermal_attenuation_db <= 0.0);
    assert!(t.excursion_attenuation_db.is_finite() && t.excursion_attenuation_db <= 0.0);
    assert!(t.emergency_clamp_db.is_finite() && t.emergency_clamp_db <= 0.0);
    assert!(t.hw_gain_target_db.is_finite() && t.hw_gain_target_db <= 0.0);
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

    // Unlock magic range adaptation & activity rate decoding.
    assert_eq!(
        unlock_magic_for_range(TEST_UNLOCK_MAGIC, 0, i64::from(u32::MAX)),
        i64::from(TEST_UNLOCK_MAGIC)
    );
    assert_eq!(
        unlock_magic_for_range(TEST_UNLOCK_MAGIC, i64::from(i32::MIN), i64::from(i32::MAX)),
        i64::from(TEST_UNLOCK_MAGIC as i32)
    );
    assert_eq!(decode_activity_rate(0, 48_000), 0);
    assert_eq!(decode_activity_rate(-1, 48_000), 0);
    assert_eq!(decode_activity_rate(1, 48_000), 48_000);
    assert_eq!(decode_activity_rate(44_100, 48_000), 44_100);
    assert_eq!(decode_activity_rate(96_000, 48_000), 96_000);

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

    // --help exits 0.
    let help = Command::new(bin).arg("--help").output().expect("run --help");
    assert_eq!(help.status.code(), Some(0));

    // Unknown flag exits 2.
    let unk = Command::new(bin).arg("--mock").output().expect("run unknown");
    assert_eq!(unk.status.code(), Some(2));

    // Non-UTF-8 arg exits 2 cleanly without panicking.
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let bad_arg = OsStr::from_bytes(&[0xff, 0xfe]);
        let res = Command::new(bin).arg(bad_arg).output().expect("run non-utf8");
        assert_eq!(res.status.code(), Some(2));
    }

    // Empty profiles dir: --check-profile prints "none" and exits 0.
    let chk = Command::new(bin)
        .args(["--profiles-dir", dir.to_str().unwrap(), "--check-profile"])
        .output()
        .expect("run --check-profile");
    assert_eq!(chk.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&chk.stdout).trim(), "none");

    // Empty profiles dir: default run exits 0 with no-profile log line.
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

    // Corrupt profile exits 1.
    fs::write(dir.join("broken.json"), "{").unwrap();
    let bad = Command::new(bin)
        .args(["--profiles-dir", dir.to_str().unwrap(), "--check-profile"])
        .output()
        .expect("run corrupt");
    assert_eq!(bad.status.code(), Some(1));

    let _ = fs::remove_dir_all(&dir);
}
