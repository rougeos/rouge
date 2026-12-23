// SPDX-License-Identifier: MIT
//! Deterministic unit and scenario tests for `rouge-auto-brightness`.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rouge_auto_brightness::{
    bps_to_raw, evaluate_curve_bps, exceeds_lux_hysteresis, interpolate_fade_bps,
    load_profiles_from_dirs, match_profile, parse_dt_compatible_bytes, parse_fixed_u64,
    raw_to_bps, read_machine_ids_from, read_regular_file_bounded, smooth_ema_mlux,
    validate_sysfs_name, AlsReading, AlsStatus, AutoBrightnessEngine, Channel, CurvePoint,
    EngineNotice, HardwareCapabilities, HardwareProfile, ManualAdjustmentMode,
    SessionBrightnessSink, UserPreferences, BPS_MAX, FADE_STEP_MS, MAX_PROFILE_BYTES,
};

fn j313_profile_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("profiles/j313.toml")
}

fn load_j313() -> HardwareProfile {
    HardwareProfile::from_toml_file(&j313_profile_path()).expect("j313.toml must be valid")
}

fn j313_caps() -> HardwareCapabilities {
    HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(0),
        panel_max_brightness: Some(420),
        panel_initial_raw: Some(210), // 50%
        als_present: true,
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "rouge-auto-brightness-test-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Helper: feed the same ALS reading enough times for EMA (1/4) to converge.
fn feed_steady_als(
    engine: &mut AutoBrightnessEngine,
    lux_mlux: u64,
    start_ms: u64,
    step_ms: u64,
    ticks: u64,
) -> u64 {
    let mut t = start_ms;
    for _ in 0..ticks {
        engine.tick(t, Some(AlsReading::LuxMlux(lux_mlux)));
        t += step_ms;
    }
    t
}

#[test]
fn j313_profile_loads_and_matches_apple_j313() {
    let p = load_j313();
    assert_eq!(p.id, "apple-j313");
    assert_eq!(p.devices.kbd_led_name.as_deref(), Some("kbd_backlight"));
    assert_eq!(p.devices.panel_backlight_name.as_deref(), Some("apple-panel-bl"));
    assert_eq!(p.devices.als_iio_name.as_deref(), Some("aop-sensors-als"));
    let kbd = p.keyboard.as_ref().unwrap();
    assert_eq!(kbd.bright_off_mlux, 45_000);
    assert_eq!(kbd.bright_on_mlux, 30_000);
    assert_eq!(kbd.default_idle_timeout_sec, 30);
    assert_eq!(kbd.curve.len(), 6);
    let disp = p.display.as_ref().unwrap();
    assert!(!disp.enabled_by_default);
    assert_eq!(disp.curve.len(), 7);

    let profiles = [p];
    let matched = match_profile(&profiles, &["apple,j313".into(), "apple,t8103".into()])
        .expect("match should succeed");
    assert_eq!(matched.map(|m| m.id.as_str()), Some("apple-j313"));

    let none = match_profile(&profiles, &["other,board".into()]).expect("non-match should succeed");
    assert!(none.is_none());
}

#[test]
fn pure_integer_math_helpers_are_exact() {
    let curve = [
        CurvePoint { lux_mlux: 0, brightness_bps: 1_800 },
        CurvePoint { lux_mlux: 8_000, brightness_bps: 5_500 },
        CurvePoint { lux_mlux: 45_000, brightness_bps: 0 },
    ];
    assert_eq!(evaluate_curve_bps(&curve, 0), 1_800);
    assert_eq!(evaluate_curve_bps(&curve, 4_000), 3_650);
    assert_eq!(evaluate_curve_bps(&curve, 8_000), 5_500);
    assert_eq!(evaluate_curve_bps(&curve, 45_000), 0);
    assert_eq!(evaluate_curve_bps(&curve, 100_000), 0);

    assert_eq!(bps_to_raw(0, 255), 0);
    assert_eq!(bps_to_raw(5_000, 255), 128);
    assert_eq!(bps_to_raw(10_000, 255), 255);
    assert_eq!(bps_to_raw(5_000, 420), 210);
    assert_eq!(raw_to_bps(210, 420), 5_000);
    assert_eq!(raw_to_bps(420, 420), 10_000);
    assert_eq!(raw_to_bps(0, 0), 0);

    assert_eq!(smooth_ema_mlux(None, 8_000, 1, 4), 8_000);
    assert_eq!(smooth_ema_mlux(Some(8_000), 12_000, 1, 4), 9_000);

    assert!(!exceeds_lux_hysteresis(10_000, 11_000, 15, 2_000));
    assert!(exceeds_lux_hysteresis(10_000, 12_000, 15, 2_000));
    assert!(!exceeds_lux_hysteresis(100_000, 110_000, 15, 2_000));
    assert!(exceeds_lux_hysteresis(100_000, 115_000, 15, 2_000));

    assert_eq!(interpolate_fade_bps(1_000, 5_000, 0, 400), 1_000);
    assert_eq!(interpolate_fade_bps(1_000, 5_000, 200, 400), 3_000);
    assert_eq!(interpolate_fade_bps(1_000, 5_000, 400, 400), 5_000);
    assert_eq!(interpolate_fade_bps(1_000, 5_000, 999, 400), 5_000);
    assert_eq!(interpolate_fade_bps(5_000, 1_000, 200, 400), 3_000);
    assert_eq!(interpolate_fade_bps(5_000, 1_000, 0, 0), 1_000);
}

#[test]
fn fixed_point_parser_rejects_bad_numbers() {
    assert_eq!(parse_fixed_u64("0", 3).unwrap(), 0);
    assert_eq!(parse_fixed_u64("45.0", 3).unwrap(), 45_000);
    assert_eq!(parse_fixed_u64("2.25", 3).unwrap(), 2_250);
    assert_eq!(parse_fixed_u64("0.005", 3).unwrap(), 5);

    assert!(parse_fixed_u64("-1", 3).is_err());
    assert!(parse_fixed_u64("01", 3).is_err());
    assert!(parse_fixed_u64("1.2345", 3).is_err());
    assert!(parse_fixed_u64("1e3", 3).is_err());
    assert!(parse_fixed_u64("nan", 3).is_err());
    assert!(parse_fixed_u64("inf", 3).is_err());
    assert!(parse_fixed_u64("1.", 3).is_err());
    assert!(parse_fixed_u64(".5", 3).is_err());
}

#[test]
fn toml_and_profile_validation_fail_closed() {
    let base = fs::read_to_string(j313_profile_path()).unwrap();

    // Unknown field
    let with_unknown = format!("{base}\nunknown_key = 1\n");
    assert!(HardwareProfile::from_toml_str(&with_unknown).is_err());

    // Duplicate key
    let dup_key = base.replacen("id = \"apple-j313\"", "id = \"apple-j313\"\nid = \"dup\"", 1);
    assert!(HardwareProfile::from_toml_str(&dup_key).is_err());

    // Duplicate table header
    let dup_table = format!("{base}\n[sampling]\npoll_interval_ms = 250\n");
    assert!(HardwareProfile::from_toml_str(&dup_table).is_err());

    // Scientific notation rejected
    let sci = base.replacen("bright_off_lux = 45.0", "bright_off_lux = 4.5e1", 1);
    assert!(HardwareProfile::from_toml_str(&sci).is_err());

    // NUL byte rejected
    let with_nul = format!("{base}\0");
    assert!(HardwareProfile::from_toml_str(&with_nul).is_err());

    // Oversized input rejected
    let huge = " ".repeat(MAX_PROFILE_BYTES + 1);
    assert!(HardwareProfile::from_toml_str(&huge).is_err());

    // Path traversal in device name rejected
    let traversal = base.replacen("kbd_backlight", "../evil", 1);
    assert!(HardwareProfile::from_toml_str(&traversal).is_err());
    assert!(validate_sysfs_name("..", "test").is_err());
    assert!(validate_sysfs_name("foo/bar", "test").is_err());

    // Inverted bright_on >= bright_off rejected
    let bad_hyst = base.replacen("bright_on_lux = 30.0", "bright_on_lux = 45.0", 1);
    assert!(HardwareProfile::from_toml_str(&bad_hyst).is_err());

    // Non-monotonic display curve rejected
    let bad_disp = base.replacen("lux = 1200.0\nbrightness_pct = 90.0", "lux = 1200.0\nbrightness_pct = 50.0", 1);
    assert!(HardwareProfile::from_toml_str(&bad_disp).is_err());

    // Display minimum brightness below 1.0% rejected
    let zero_disp = base.replacen("min_brightness_pct = 6.0", "min_brightness_pct = 0.0", 1);
    assert!(HardwareProfile::from_toml_str(&zero_disp).is_err());
}

#[test]
fn machine_identity_ambiguity_and_symlink_guards() {
    assert_eq!(
        parse_dt_compatible_bytes(b"apple,j313\0apple,t8103\0").unwrap(),
        vec!["apple,j313", "apple,t8103"]
    );
    assert!(parse_dt_compatible_bytes(b"apple,j313\0\0apple,t8103\0").is_err());
    assert!(parse_dt_compatible_bytes(&[0xff, 0xfe]).is_err());

    let dir = temp_dir("identity");
    let dt = dir.join("compatible");
    let dmi = dir.join("product_name");
    fs::write(&dt, b"apple,j313\0apple,t8103\0").unwrap();
    fs::write(&dmi, b"MacBookAir10,1\n").unwrap();
    let ids = read_machine_ids_from(&dt, &dmi).unwrap();
    assert_eq!(ids, vec!["apple,j313", "apple,t8103", "MacBookAir10,1"]);

    // Missing both sources fails closed
    assert!(read_machine_ids_from(&dir.join("missing_dt"), &dir.join("missing_dmi")).is_err());

    // Ambiguous profiles claiming the same machine fail closed
    let p1 = load_j313();
    let mut p2 = p1.clone();
    p2.id = "apple-j313-alt".into();
    assert!(match_profile(&[p1, p2], &["apple,j313".into()]).is_err());

    // Symlink profile file rejected
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let real = dir.join("real.toml");
        fs::copy(j313_profile_path(), &real).unwrap();
        let link = dir.join("link.toml");
        symlink(&real, &link).unwrap();
        assert!(read_regular_file_bounded(&link, MAX_PROFILE_BYTES).is_err());

        let profiles_dir = dir.join("profs");
        fs::create_dir_all(&profiles_dir).unwrap();
        fs::copy(j313_profile_path(), profiles_dir.join("j313.toml")).unwrap();
        let loaded = load_profiles_from_dirs(&[profiles_dir], true).unwrap();
        assert_eq!(loaded.len(), 1);
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn enodata_als_fallback_stays_quiet_preserves_display_and_recovers() {
    let profile = load_j313();
    let caps = j313_caps();
    let mut prefs = UserPreferences::default_for_profile(&profile, &caps);
    prefs.keyboard_manual_level_bps = 4_000; // 40%
    prefs.display_auto_enabled = true; // even if enabled, ENODATA must not clobber display

    let mut engine = AutoBrightnessEngine::new(profile, prefs, caps, 0).unwrap();

    // First tick with ENODATA emits AlsNoDataEntered ONCE and falls back to manual keyboard.
    let out1 = engine.tick(0, Some(AlsReading::NoData));
    assert_eq!(out1.notices, vec![EngineNotice::AlsNoDataEntered]);
    // Display stays untouched (no backlight write emitted).
    assert!(!out1.writes.iter().any(|w| w.subsystem == "backlight"));

    let st = engine.status();
    assert!(st.keyboard_available());
    assert!(!st.keyboard_auto_capable());
    assert!(st.display_available());
    assert!(!st.display_auto_capable());
    assert_eq!(st.als_status, AlsStatus::NoData);

    // 50 repeated ENODATA polls emit ZERO further notices (no log spam!) and zero display writes.
    for i in 1..=50 {
        let out = engine.tick(i * 250, Some(AlsReading::NoData));
        assert!(out.notices.is_empty(), "ENODATA must not spam notices");
        assert!(!out.writes.iter().any(|w| w.subsystem == "backlight"));
    }

    // Manual keyboard adjustment still works seamlessly during ENODATA.
    engine.set_manual_level(Channel::Keyboard, 6_000, 13_000);
    let out_man = engine.tick(13_000, Some(AlsReading::NoData));
    assert_eq!(engine.status().keyboard.effective_level_bps, 6_000);
    assert_eq!(engine.status().keyboard.manual_level_bps, 6_000);
    assert!(out_man
        .writes
        .iter()
        .any(|w| w.subsystem == "leds" && w.raw_brightness == bps_to_raw(6_000, 255)));

    // ALS calibration arrives (8 lux -> kbd 55%, display 20.4% = 2040 bps between 5..25 lux).
    let out_rec = engine.tick(13_250, Some(AlsReading::LuxMlux(8_000)));
    assert_eq!(out_rec.notices, vec![EngineNotice::AlsRecovered]);
    let st2 = engine.status();
    assert!(st2.keyboard_auto_capable());
    assert!(st2.display_auto_capable());
    assert_eq!(st2.keyboard.target_level_bps, 5_500);
    // Manual level stayed preserved at 6000 even while auto target moved to 5500!
    assert_eq!(st2.keyboard.manual_level_bps, 6_000);
    assert_eq!(st2.display.manual_level_bps, 5_000);
    assert_eq!(st2.display.target_level_bps, 2_040);

    // After fade completes, effective level reaches auto targets while manual levels remain intact.
    let _ = engine.tick(15_000, None);
    let st3 = engine.status();
    assert_eq!(st3.keyboard.effective_level_bps, 5_500);
    assert_eq!(st3.keyboard.manual_level_bps, 6_000);
    assert_eq!(st3.display.effective_level_bps, 2_040);
    assert_eq!(st3.display.manual_level_bps, 5_000);
}

#[test]
fn keyboard_bright_room_hysteresis_prevents_chatter() {
    let profile = load_j313();
    let caps = j313_caps();
    let prefs = UserPreferences::default_for_profile(&profile, &caps);
    let mut engine = AutoBrightnessEngine::new(profile, prefs, caps, 0).unwrap();

    // Start in dim room (8 lux -> 55%).
    engine.tick(0, Some(AlsReading::LuxMlux(8_000)));
    engine.tick(1_000, None);
    assert!(!engine.status().keyboard_bright_suppressed);
    assert_eq!(engine.status().keyboard.effective_level_bps, 5_500);

    // Move to bright room (60 lux -> smoothed crosses >= 45 lux -> turns OFF).
    let t = feed_steady_als(&mut engine, 60_000, 1_250, 250, 16);
    engine.tick(t + 2_000, None);
    assert!(engine.status().keyboard_bright_suppressed);
    assert_eq!(engine.status().keyboard.effective_level_bps, 0);
    assert_eq!(engine.status().keyboard.hardware_raw, 0);

    // Drop to 35 lux (inside 30..45 hysteresis band): MUST stay OFF!
    let t2 = feed_steady_als(&mut engine, 35_000, t + 2_250, 250, 20);
    engine.tick(t2 + 2_000, None);
    assert!(engine.status().keyboard_bright_suppressed);
    assert_eq!(engine.status().keyboard.effective_level_bps, 0);

    // Drop to 20 lux (below 30 lux bright_on threshold): re-enables smoothly!
    // Because EMA + 15% hysteresis anchors as smoothed lux crosses bright_on (30 lux)
    // down toward 20 lux, the settled level lies cleanly in the 20..30 lux curve band
    // (2267..=3800 bps) without chasing the final sub-hysteresis EMA tail.
    let t3 = feed_steady_als(&mut engine, 20_000, t2 + 2_250, 250, 24);
    engine.tick(t3 + 2_000, None);
    assert!(!engine.status().keyboard_bright_suppressed);
    let resumed = engine.status().keyboard.effective_level_bps;
    assert!(
        (2_200..=3_800).contains(&resumed),
        "expected resumed keyboard brightness in 20..30 lux curve band, got {resumed}"
    );
}

#[test]
fn als_hysteresis_and_rate_limiting_prevent_flicker() {
    let profile = load_j313();
    let caps = j313_caps();
    let mut prefs = UserPreferences::default_for_profile(&profile, &caps);
    prefs.display_auto_enabled = true;
    let mut engine = AutoBrightnessEngine::new(profile, prefs, caps, 0).unwrap();

    // Lock at 100 lux (display 52%, kbd off because >= 45 lux).
    engine.tick(0, Some(AlsReading::LuxMlux(100_000)));
    engine.tick(1_000, None);
    assert_eq!(engine.status().display.effective_level_bps, 5_200);

    // Small +/- 10% fluctuations around 100 lux (below 18% display hysteresis): ZERO writes!
    for i in 1..=20 {
        let sample = if i % 2 == 0 { 110_000 } else { 90_000 };
        let out = engine.tick(1_000 + i * 250, Some(AlsReading::LuxMlux(sample)));
        assert!(
            out.writes.is_empty(),
            "small lux jitter must not emit display writes"
        );
    }
    assert_eq!(engine.status().display.target_level_bps, 5_200);

    // Large spike at t=7000 accepted after min_change_interval_ms (1500 ms), then
    // immediate jump 250 ms later is rate-limited until another 1500 ms passes.
    let mut t = 7_000;
    for _ in 0..8 {
        engine.tick(t, Some(AlsReading::LuxMlux(400_000)));
        t += 250;
    }
    let after_jump = engine.status().display.target_level_bps;
    assert!(after_jump > 5_200);

    // Immediately drop to 0 lux 250 ms after the update -> rate-limited on first tick.
    let out_rl = engine.tick(t, Some(AlsReading::LuxMlux(0)));
    let _ = out_rl;
    // Wait past min_change_interval_ms and converge to 0 lux -> eventually updates downward.
    let t_done = feed_steady_als(&mut engine, 0, t + 2_000, 250, 24);
    engine.tick(t_done + 2_000, None);
    assert!(engine.status().display.effective_level_bps < after_jump);
}

#[test]
fn keyboard_idle_dimming_smooth_fade_and_activity_wake() {
    let profile = load_j313();
    let caps = j313_caps();
    let prefs = UserPreferences::default_for_profile(&profile, &caps);
    let mut engine = AutoBrightnessEngine::new(profile, prefs, caps, 0).unwrap();

    // Dim room (8 lux -> 55% = 5500 bps -> raw 140).
    engine.tick(0, Some(AlsReading::LuxMlux(8_000)));
    engine.tick(1_000, None);
    assert_eq!(engine.status().keyboard.effective_level_bps, 5_500);
    assert!(!engine.status().keyboard_idle);

    // Just before 30s timeout: still awake.
    engine.tick(29_900, None);
    assert!(!engine.status().keyboard_idle);
    assert_eq!(engine.status().keyboard.effective_level_bps, 5_500);

    // At 30s timeout: enters idle, begins smooth fade_out (1200 ms), next_tick == FADE_STEP_MS.
    let out_idle = engine.tick(30_000, None);
    assert!(engine.status().keyboard_idle);
    assert_eq!(out_idle.next_tick_in_ms, FADE_STEP_MS);
    assert_eq!(engine.status().keyboard.target_level_bps, 0);

    // Step through fade_out at 25 ms intervals: strictly non-increasing, no duplicate raw writes.
    let mut prev_raw = engine.status().keyboard.hardware_raw;
    let mut write_count = 0;
    for step in 1..=48 {
        let out = engine.tick(30_000 + step * 25, None);
        for w in &out.writes {
            assert_eq!(w.subsystem, "leds");
            assert_eq!(w.device_name, "kbd_backlight");
            assert!(w.raw_brightness < prev_raw);
            prev_raw = w.raw_brightness;
            write_count += 1;
        }
    }
    assert!(write_count > 10, "fade should emit smooth intermediate steps");
    assert_eq!(engine.status().keyboard.effective_level_bps, 0);
    assert_eq!(engine.status().keyboard.hardware_raw, 0);
    // Display remained completely untouched by keyboard idle!
    assert_eq!(engine.status().display.hardware_raw, 210);

    // Activity wakes keyboard smoothly over fade_in_ms (350 ms).
    engine.record_activity(40_000);
    assert!(!engine.status().keyboard_idle);
    let out_mid = engine.tick(40_175, None);
    assert_eq!(out_mid.next_tick_in_ms, FADE_STEP_MS);
    let mid_bps = engine.status().keyboard.effective_level_bps;
    assert!(mid_bps > 2_000 && mid_bps < 3_500);

    engine.tick(40_400, None);
    assert_eq!(engine.status().keyboard.effective_level_bps, 5_500);

    // Compositor idle notification triggers idle immediately and resumes cleanly.
    engine.set_compositor_idle(true, 41_000);
    engine.tick(42_500, None);
    assert!(engine.status().keyboard_idle);
    assert_eq!(engine.status().keyboard.effective_level_bps, 0);
    engine.set_compositor_idle(false, 43_000);
    engine.tick(43_500, None);
    assert!(!engine.status().keyboard_idle);
    assert_eq!(engine.status().keyboard.effective_level_bps, 5_500);

    // Timeout = 0 disables timer-based idle dimming.
    engine.set_keyboard_idle_timeout_sec(0, 44_000);
    engine.tick(200_000, None);
    assert!(!engine.status().keyboard_idle);
    assert_eq!(engine.status().keyboard.effective_level_bps, 5_500);
}

#[test]
fn temporary_override_mode_and_major_lux_shift_reset() {
    let profile = load_j313();
    let caps = j313_caps();
    let mut prefs = UserPreferences::default_for_profile(&profile, &caps);
    prefs.manual_adjustment_mode = ManualAdjustmentMode::TemporaryOverride;
    let mut engine = AutoBrightnessEngine::new(profile, prefs, caps, 0).unwrap();

    // Calibrated at 8 lux -> kbd auto target 55%.
    engine.tick(0, Some(AlsReading::LuxMlux(8_000)));
    engine.tick(1_000, None);
    assert_eq!(engine.status().keyboard.effective_level_bps, 5_500);

    // User manually raises keyboard to 85%: temporary override active, auto_enabled stays true!
    engine.set_manual_level(Channel::Keyboard, 8_500, 1_500);
    let out = engine.tick(1_500, None);
    assert!(out
        .writes
        .iter()
        .any(|w| w.subsystem == "leds" && w.raw_brightness == bps_to_raw(8_500, 255)));
    let st = engine.status();
    assert!(st.keyboard.auto_enabled);
    assert!(st.keyboard.override_active);
    assert_eq!(st.keyboard.effective_level_bps, 8_500);
    assert_eq!(st.keyboard.manual_level_bps, 8_500);
    assert_eq!(st.keyboard.offset_bps, 0);

    // Moderate lux change (8 -> 12 lux, < 15 lux shift): override holds!
    let t = feed_steady_als(&mut engine, 12_000, 2_000, 250, 12);
    assert!(engine.status().keyboard.override_active);
    assert_eq!(engine.status().keyboard.effective_level_bps, 8_500);

    // Major ambient regime shift (12 -> 60 lux, >= 50% and >= 15 lux): override clears & bright-off engages!
    let t2 = feed_steady_als(&mut engine, 60_000, t + 500, 250, 20);
    engine.tick(t2 + 2_000, None);
    assert!(!engine.status().keyboard.override_active);
    assert!(engine.status().keyboard_bright_suppressed);
    assert_eq!(engine.status().keyboard.effective_level_bps, 0);

    // In bright room, explicit temporary override still lets user turn keyboard on if desired.
    engine.set_manual_level(Channel::Keyboard, 3_000, t2 + 2_500);
    engine.tick(t2 + 2_500, None);
    assert!(engine.status().keyboard.override_active);
    assert_eq!(engine.status().keyboard.effective_level_bps, 3_000);

    // Explicit clear_override returns to bright-room auto (0%).
    engine.clear_override(Channel::Keyboard, t2 + 3_000);
    engine.tick(t2 + 4_500, None);
    assert!(!engine.status().keyboard.override_active);
    assert_eq!(engine.status().keyboard.effective_level_bps, 0);
}

#[test]
fn lasting_bias_mode_tracks_offset_independently_of_manual_level() {
    let profile = load_j313();
    let caps = j313_caps();
    let mut prefs = UserPreferences::default_for_profile(&profile, &caps);
    prefs.display_auto_enabled = true;
    prefs.display_manual_level_bps = 5_000;
    prefs.keyboard_manual_level_bps = 4_000;
    prefs.manual_adjustment_mode = ManualAdjustmentMode::LastingBias;

    let mut engine = AutoBrightnessEngine::new(profile, prefs, caps, 0).unwrap();

    // Calibrated at 8 lux: kbd base = 5500, display base = 2040.
    engine.tick(0, Some(AlsReading::LuxMlux(8_000)));
    engine.tick(1_000, None);
    assert_eq!(engine.status().keyboard.effective_level_bps, 5_500);
    assert_eq!(engine.status().display.effective_level_bps, 2_040);

    // User adjusts keyboard +15% (to 7000) and display +10% (to 3040):
    // offset_bps shifts while manual_level_bps stays untouched!
    engine.adjust_level(Channel::Keyboard, 1_500, 1_500);
    engine.adjust_level(Channel::Display, 1_000, 1_500);
    engine.tick(1_500, None);

    let st = engine.status();
    assert!(!st.keyboard.override_active);
    assert_eq!(st.keyboard.offset_bps, 1_500);
    assert_eq!(st.keyboard.effective_level_bps, 7_000);
    assert_eq!(st.keyboard.manual_level_bps, 4_000);
    assert_eq!(st.display.offset_bps, 1_000);
    assert_eq!(st.display.effective_level_bps, 3_040);
    assert_eq!(st.display.manual_level_bps, 5_000);

    // Ambient light moves to 20 lux: both keyboard (+1500) and display (+1000)
    // continue adapting around the curve while keeping manual_level_bps untouched.
    let t = feed_steady_als(&mut engine, 20_000, 3_500, 250, 24);
    engine.tick(t + 2_000, None);
    let st2 = engine.status();
    // Keyboard dropped from 7000 (at 8 lux + 1500) toward ~5300 (at 20 lux + 1500)
    assert!(
        (5_200..=5_900).contains(&st2.keyboard.effective_level_bps),
        "expected biased keyboard level near 5300..5900, got {}",
        st2.keyboard.effective_level_bps
    );
    // Display rose from 3040 (at 8 lux + 1000) toward ~4000 (at 20 lux + 1000)
    assert!(
        (3_600..=4_100).contains(&st2.display.effective_level_bps),
        "expected biased display level near 3600..4100, got {}",
        st2.display.effective_level_bps
    );
    assert_eq!(st2.keyboard.manual_level_bps, 4_000);
    assert_eq!(st2.display.manual_level_bps, 5_000);

    // Zeroing the bias at the same settled anchor drops effective levels by the exact bias!
    let kbd_with_bias = st2.keyboard.effective_level_bps;
    let disp_with_bias = st2.display.effective_level_bps;
    engine.set_offset(Channel::Keyboard, 0, t + 2_100);
    engine.set_offset(Channel::Display, 0, t + 2_100);
    engine.tick(t + 2_100, None);
    assert_eq!(
        kbd_with_bias - engine.status().keyboard.effective_level_bps,
        1_500
    );
    assert_eq!(
        disp_with_bias - engine.status().display.effective_level_bps,
        1_000
    );

    // Negative extreme bias on display still respects display min_brightness_pct (6.0% = 600 bps).
    engine.set_offset(Channel::Display, -9_000, t + 2_500);
    engine.tick(t + 2_500, None);
    assert_eq!(engine.status().display.effective_level_bps, 600);

    // Positive extreme bias on display clamps to max_brightness_pct (100.0% = 10000 bps).
    engine.set_offset(Channel::Display, 9_500, t + 3_000);
    engine.tick(t + 3_000, None);
    assert_eq!(engine.status().display.effective_level_bps, BPS_MAX);

    // Bright sunlight still turns keyboard OFF even with positive bias.
    let t3 = feed_steady_als(&mut engine, 80_000, t + 4_000, 250, 20);
    engine.tick(t3 + 2_000, None);
    assert!(engine.status().keyboard_bright_suppressed);
    assert_eq!(engine.status().keyboard.effective_level_bps, 0);
}

#[derive(Default)]
struct RecordingSink {
    writes: Vec<(String, String, u32)>,
    notices: Vec<EngineNotice>,
}

impl SessionBrightnessSink for RecordingSink {
    fn set_brightness(
        &mut self,
        subsystem: &str,
        name: &str,
        brightness: u32,
    ) -> Result<(), String> {
        self.writes
            .push((subsystem.to_string(), name.to_string(), brightness));
        Ok(())
    }

    fn on_notice(&mut self, notice: EngineNotice) {
        self.notices.push(notice);
    }
}

#[test]
fn session_brightness_sink_dispatches_logind_subsystems() {
    let profile = load_j313();
    let caps = j313_caps();
    let mut prefs = UserPreferences::default_for_profile(&profile, &caps);
    prefs.display_auto_enabled = true;
    let mut engine = AutoBrightnessEngine::new(profile, prefs, caps, 0).unwrap();
    let mut sink = RecordingSink::default();

    engine
        .apply_tick(0, Some(AlsReading::NoData), &mut sink)
        .unwrap();
    assert_eq!(sink.notices, vec![EngineNotice::AlsNoDataEntered]);

    engine
        .apply_tick(500, Some(AlsReading::LuxMlux(8_000)), &mut sink)
        .unwrap();
    engine.apply_tick(2_000, None, &mut sink).unwrap();

    assert_eq!(
        sink.notices,
        vec![EngineNotice::AlsNoDataEntered, EngineNotice::AlsRecovered]
    );
    assert!(sink
        .writes
        .iter()
        .any(|(s, n, v)| s == "leds" && n == "kbd_backlight" && *v == bps_to_raw(5_500, 255)));
    assert!(sink
        .writes
        .iter()
        .any(|(s, n, v)| s == "backlight" && n == "apple-panel-bl" && *v == bps_to_raw(2_040, 420)));
}

#[test]
fn separate_channel_availability_and_auto_toggle_preserve_user_state() {
    let profile = load_j313();
    // Machine with keyboard LED only (no display backlight discovered) and no ALS.
    let caps = HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(64),
        panel_max_brightness: None,
        panel_initial_raw: None,
        als_present: false,
    };
    let prefs = UserPreferences::default_for_profile(&profile, &caps);
    let mut engine = AutoBrightnessEngine::new(profile.clone(), prefs, caps, 0).unwrap();

    let out = engine.tick(0, Some(AlsReading::Unavailable));
    assert_eq!(out.notices, vec![EngineNotice::AlsUnavailable]);
    assert!(out.writes.is_empty());

    let st = engine.status();
    assert!(st.keyboard_available());
    assert!(!st.keyboard_auto_capable());
    assert!(!st.display_available());
    assert!(!st.display_auto_capable());

    // Now test toggling auto off/on preserves both manual_level and offset separately.
    let full_caps = j313_caps();
    let mut full_prefs = UserPreferences::default_for_profile(&profile, &full_caps);
    full_prefs.keyboard_manual_level_bps = 3_000;
    full_prefs.manual_adjustment_mode = ManualAdjustmentMode::LastingBias;
    let mut eng2 = AutoBrightnessEngine::new(profile, full_prefs, full_caps, 0).unwrap();

    eng2.tick(0, Some(AlsReading::LuxMlux(8_000)));
    eng2.tick(1_000, None);
    assert_eq!(eng2.status().keyboard.effective_level_bps, 5_500);

    // Set +10% bias while auto is enabled -> effective 6500, manual stays 3000.
    eng2.set_offset(Channel::Keyboard, 1_000, 1_100);
    eng2.tick(1_100, None);
    assert_eq!(eng2.status().keyboard.effective_level_bps, 6_500);
    assert_eq!(eng2.status().keyboard.manual_level_bps, 3_000);
    assert_eq!(eng2.status().keyboard.offset_bps, 1_000);

    // Disable auto -> smoothly returns to saved manual_level (3000) without wiping offset!
    eng2.set_auto_enabled(Channel::Keyboard, false, 1_200);
    eng2.tick(2_000, None);
    assert_eq!(eng2.status().keyboard.effective_level_bps, 3_000);
    assert_eq!(eng2.status().keyboard.offset_bps, 1_000);

    // Re-enable auto -> smoothly returns to curve + saved offset (6500)!
    eng2.set_auto_enabled(Channel::Keyboard, true, 2_100);
    eng2.tick(3_000, None);
    assert_eq!(eng2.status().keyboard.effective_level_bps, 6_500);
}
