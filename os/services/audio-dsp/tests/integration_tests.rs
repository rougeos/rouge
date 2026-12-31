// SPDX-License-Identifier: GPL-3.0-only
//! Integration tests for strict JSON / exact `cdB` parsing, machine identity,
//! profile discovery security, card discovery, CLI, and unit hardening.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use rouge_audio_dsp::find_alsa_card_in;
use rouge_audio_dsp::json::{self, parse_cdb_decimal};
use rouge_audio_dsp::profiles::{
    collect_default_profile_dirs, load_profiles, load_profiles_from_dirs, match_profile,
    parse_dt_compatible_bytes, read_machine_ids_from, read_system_machine_ids, SignalPathProfile,
    J313_MODEL_BOUNDS, MAX_DMI_BYTES, MAX_DT_BYTES, MAX_PROFILE_BYTES,
};

fn temp_test_dir(tag: &str) -> PathBuf {
    let mut dir = std::env::temp_dir();
    dir.push(format!(
        "rouge-audio-dsp-s1-{}-{}-{}",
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

fn real_j313_json() -> String {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let j313_path = manifest_dir.join("../../files/variants/apple/audio-dsp/j313.json");
    if let Ok(on_disk) = fs::read_to_string(&j313_path) {
        assert_eq!(
            on_disk.trim(),
            TEST_J313_JSON.trim(),
            "shipped j313.json drifted from integration test fixture"
        );
        on_disk
    } else {
        // Inside the hardware-agnostic audio-dsp.bst sandbox only services/audio-dsp
        // is staged; use the exact verified fixture.
        TEST_J313_JSON.to_string()
    }
}

#[test]
fn test_exact_cdb_parsing_and_strict_json_rejection() {
    assert_eq!(parse_cdb_decimal("-30").unwrap(), -3000);
    assert_eq!(parse_cdb_decimal("-30.0").unwrap(), -3000);
    assert_eq!(parse_cdb_decimal("-30.00").unwrap(), -3000);
    assert_eq!(parse_cdb_decimal("-11.25").unwrap(), -1125);
    assert_eq!(parse_cdb_decimal("0").unwrap(), 0);
    assert_eq!(parse_cdb_decimal("-0.0").unwrap(), 0);
    assert_eq!(parse_cdb_decimal("0.5").unwrap(), 50);
    assert_eq!(parse_cdb_decimal("0.05").unwrap(), 5);

    for bad in [
        "-30.001",
        "-30.0000000005",
        "-5e-324",
        "1e2",
        "-1E1",
        "NaN",
        "Inf",
        "-Infinity",
        "+0.5",
        "-30.",
        "01.0",
        "",
    ] {
        assert!(
            parse_cdb_decimal(bad).is_err(),
            "must reject invalid decimal '{bad}'"
        );
    }

    // Strict JSON parser: duplicate keys, trailing data, deep nesting, control chars rejected.
    assert!(json::parse(r#"{"a": 1, "a": 2}"#).is_err());
    assert!(json::parse(r#"{"a": 1} trailing"#).is_err());
    assert!(json::parse(&format!("{}{}", "[".repeat(40), "]".repeat(40))).is_err());
    assert!(json::parse("{\"a\": \"hello\x07\"}").is_err());
}

#[test]
fn test_j313_compiled_tlv_and_range_constants() {
    assert_eq!(J313_MODEL_BOUNDS.volume_tlv, [1, 8, (-10050i32) as u32, 50]);
    assert_eq!(J313_MODEL_BOUNDS.volume_range, (0, 201));
    assert_eq!(J313_MODEL_BOUNDS.volume_floor, 0);
    assert_eq!(J313_MODEL_BOUNDS.volume_operating_gain, 201);
    assert_eq!(J313_MODEL_BOUNDS.amp_gain_tlv, [1, 8, 1100, 50]);
    assert_eq!(J313_MODEL_BOUNDS.amp_gain_range, (0, 10));
    assert_eq!(J313_MODEL_BOUNDS.amp_gain_fixed, 10);
}

#[test]
fn test_profile_directory_security_and_variants_only_discovery() {
    let dir = temp_test_dir("dirs");
    let variants = dir.join("variants");
    let v_b = variants.join("beta").join("audio-dsp");
    let v_a = variants.join("alpha").join("audio-dsp");
    fs::create_dir_all(&v_b).unwrap();
    fs::create_dir_all(&v_a).unwrap();

    // Sorted variant dirs only — no secondary override directory.
    let dirs = collect_default_profile_dirs(&variants).unwrap();
    assert_eq!(dirs, vec![v_a.clone(), v_b.clone()]);

    // Symlinked profile file refused.
    let real_file = dir.join("real.json");
    fs::write(&real_file, real_j313_json()).unwrap();
    let sym_dir = dir.join("sym-profiles");
    fs::create_dir_all(&sym_dir).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&real_file, sym_dir.join("j313.json")).unwrap();
    assert!(load_profiles(Some(&sym_dir)).is_err());

    // Symlinked profile dir refused.
    let sym_sub = dir.join("sym-dir");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&v_a, &sym_sub).unwrap();
    assert!(load_profiles(Some(&sym_sub)).is_err());

    // Oversized profile refused.
    let big_dir = dir.join("big");
    fs::create_dir_all(&big_dir).unwrap();
    fs::write(big_dir.join("big.json"), " ".repeat(MAX_PROFILE_BYTES + 1)).unwrap();
    assert!(load_profiles(Some(&big_dir)).is_err());

    // Duplicate profile IDs across directories refused.
    fs::write(v_a.join("j313.json"), real_j313_json()).unwrap();
    fs::write(v_b.join("j313.json"), real_j313_json()).unwrap();
    assert!(load_profiles_from_dirs(&[v_a, v_b], true).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_machine_identity_parsing_and_error_handling() {
    assert_eq!(
        parse_dt_compatible_bytes(b"apple,j313\0apple,t8103\0").unwrap(),
        vec!["apple,j313", "apple,t8103"]
    );
    assert!(parse_dt_compatible_bytes(b"apple,j313\0\0apple,t8103\0").is_err());
    assert!(parse_dt_compatible_bytes(&[0xff, 0xfe, 0x00]).is_err());

    let dir = temp_test_dir("ident");
    let dt = dir.join("compatible");
    let dmi = dir.join("product_name");
    assert!(read_machine_ids_from(&dt, &dmi).is_err());

    // Oversized DT / DMI rejected.
    fs::write(&dt, vec![b'a'; MAX_DT_BYTES + 1]).unwrap();
    assert!(read_machine_ids_from(&dt, &dmi).is_err());
    let _ = fs::remove_file(&dt);

    fs::write(&dmi, vec![b'b'; MAX_DMI_BYTES + 1]).unwrap();
    assert!(read_machine_ids_from(&dt, &dmi).is_err());

    // Valid DMI product name read cleanly.
    fs::write(&dmi, b"apple,j313\n").unwrap();
    assert_eq!(
        read_machine_ids_from(&dt, &dmi).unwrap(),
        vec!["apple,j313".to_string()]
    );

    // Non-NotFound read error on DT is NOT hidden by valid DMI.
    fs::create_dir_all(&dt).unwrap();
    assert!(read_machine_ids_from(&dt, &dmi).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_ambiguous_profile_refusal_and_card_discovery() {
    let p1 = SignalPathProfile::from_json_str(&real_j313_json()).unwrap();
    let p2 = p1.clone();
    assert!(match_profile(&[p1, p2], &["apple,j313".into()])
        .unwrap_err()
        .contains("ambiguous"));

    let dir = temp_test_dir("cards");
    fs::create_dir_all(dir.join("card0")).unwrap();
    fs::create_dir_all(dir.join("card1")).unwrap();
    fs::write(dir.join("card0/id"), "RougeSpkLoop\n").unwrap();
    fs::write(dir.join("card1/id"), "AppleJ313\n").unwrap();

    assert_eq!(find_alsa_card_in(&dir, "RougeSpkLoop").unwrap(), 0);
    assert_eq!(find_alsa_card_in(&dir, "AppleJ313").unwrap(), 1);
    assert!(find_alsa_card_in(&dir, "Missing").is_err());

    // Duplicate card IDs refused.
    fs::write(dir.join("card0/id"), "AppleJ313\n").unwrap();
    assert!(find_alsa_card_in(&dir, "AppleJ313").is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_cli_behavior_and_unit_hardening() {
    let bin = env!("CARGO_BIN_EXE_rouge-audio-dsp");

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(help.status.success());
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(help_text.contains("--check"));
    assert!(help_text.contains("--state-dir"));

    let bad_arg = Command::new(bin).arg("--bogus").output().unwrap();
    assert_eq!(bad_arg.status.code(), Some(2));
    let bad_state = Command::new(bin).args(["--state-dir", ""]).output().unwrap();
    assert_eq!(bad_state.status.code(), Some(2));

    let empty_dir = temp_test_dir("cli-empty");
    let check = Command::new(bin)
        .args(["--profiles-dir", empty_dir.to_str().unwrap(), "--check-profile"])
        .output()
        .unwrap();
    if read_system_machine_ids().is_ok() {
        assert!(check.status.success());
        assert_eq!(String::from_utf8_lossy(&check.stdout).trim(), "none");
        // --check with no matching profile must exit non-zero (never silently pass).
        let silent_check = Command::new(bin)
            .args(["--profiles-dir", empty_dir.to_str().unwrap(), "--check"])
            .output()
            .unwrap();
        assert!(!silent_check.status.success());
    }
    let _ = fs::remove_dir_all(&empty_dir);

    // Verify systemd unit stays hardened and has no [Install] section.
    let unit_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("units/rouge-audio-dsp.service");
    let unit = fs::read_to_string(&unit_path).expect("read unit");
    assert!(!unit.lines().any(|l| l.trim() == "[Install]"));
    for required in [
        "User=rouge-audio-dsp",
        "Group=rouge-audio-dsp",
        "NoNewPrivileges=yes",
        "ProtectSystem=strict",
        "PrivateNetwork=yes",
        "PrivateIPC=yes",
        "DevicePolicy=closed",
        "DeviceAllow=char-alsa rw",
        "TasksMax=2",
        "MemoryMax=32M",
        "MemorySwapMax=0",
        "RuntimeDirectory=rouge-audio-dsp",
        "RuntimeDirectoryMode=0700",
        "RuntimeDirectoryPreserve=yes",
        "RestartPreventExitStatus=78",
    ] {
        assert!(unit.contains(required), "unit missing {required}");
    }
    assert!(
        !unit.contains("ReadOnlyPaths=/run"),
        "unit must not carry redundant ReadOnlyPaths=/run that can conflict with RuntimeDirectory"
    );

    // Privacy invariant: when repo tree is present, verify udev default-denies all
    // macaudio pcmC* nodes first, isolates speaker IV-sense node `pcmC*D2c` strictly to
    // `0660 root:rouge-audio-dsp` with `TAG-="uaccess"`, and scopes RougeSpkLoop to snd_aloop.
    let rules_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../files/variants/apple/udev/72-audio-rouge-apple.rules");
    if let Ok(rules) = fs::read_to_string(&rules_path) {
        let active_rules: Vec<&str> = rules
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        let default_deny_pos = active_rules
            .iter()
            .position(|l| {
                l.contains("DRIVERS==\"snd-soc-macaudio\"")
                    && l.contains("KERNEL==\"pcmC*\"")
                    && l.contains("MODE=\"0600\"")
                    && l.contains("TAG-=\"uaccess\"")
            })
            .expect("missing default-deny pcmC* macaudio udev rule");
        let d2c_pos = active_rules
            .iter()
            .position(|l| l.contains("KERNEL==\"pcmC*D2c\""))
            .expect("missing pcmC*D2c udev rule");
        assert!(
            default_deny_pos < d2c_pos,
            "default-deny pcmC* rule must precede allowlist rules"
        );
        let d2c_rule = active_rules[d2c_pos];
        for required in [
            "DRIVERS==\"snd-soc-macaudio\"",
            "OWNER:=\"root\"",
            "GROUP:=\"rouge-audio-dsp\"",
            "MODE:=\"0660\"",
            "TAG-=\"uaccess\"",
        ] {
            assert!(
                d2c_rule.contains(required),
                "pcmC*D2c udev rule missing privacy isolation clause {required}: {d2c_rule}"
            );
        }
        let aloop_platform_pos = active_rules
            .iter()
            .position(|l| {
                l.contains("SUBSYSTEMS==\"platform\"")
                    && l.contains("DRIVERS==\"snd_aloop\"")
                    && l.contains("ENV{ROUGE_ALOOP_PLATFORM}=\"1\"")
            })
            .expect("missing platform snd_aloop ENV{ROUGE_ALOOP_PLATFORM}=\"1\" gating rule");
        let loop_rules: Vec<(usize, &&str)> = active_rules
            .iter()
            .enumerate()
            .filter(|(_, l)| l.contains("ATTRS{id}==\"RougeSpkLoop\""))
            .collect();
        assert!(
            !loop_rules.is_empty(),
            "missing ATTRS{{id}}==\"RougeSpkLoop\" udev rules"
        );
        for (pos, loop_rule) in loop_rules {
            assert!(
                aloop_platform_pos < pos,
                "platform snd_aloop ENV{{ROUGE_ALOOP_PLATFORM}}=\"1\" rule must precede RougeSpkLoop rule: {loop_rule}"
            );
            assert!(
                loop_rule.contains("ENV{ROUGE_ALOOP_PLATFORM}==\"1\""),
                "RougeSpkLoop rule must be gated by ENV{{ROUGE_ALOOP_PLATFORM}}==\"1\": {loop_rule}"
            );
        }
    }
}

#[test]
fn test_other_apple_models_stay_muted_no_profile_match() {
    let j313 = SignalPathProfile::from_json_str(&real_j313_json()).unwrap();
    assert_eq!(
        match_profile(std::slice::from_ref(&j313), &["apple,j313".to_string()])
            .unwrap()
            .unwrap()
            .id,
        "j313"
    );
    // Every other Apple Silicon model has no shipped profile and must match None
    // so rouge-audio-dsp exits 0 without ever unlocking speakers.
    for other in [
        "apple,j314",
        "apple,j316",
        "apple,j413",
        "apple,j415",
        "apple,j613",
        "apple,j813",
        "apple,t8103",
    ] {
        assert!(
            match_profile(std::slice::from_ref(&j313), &[other.to_string()])
                .unwrap()
                .is_none(),
            "unexpected speaker profile match for untested model {other}"
        );
    }
}
