// SPDX-License-Identifier: MIT
//! Stage 1 verification suite for `rouge-power` (`com.rougeos.Power`).

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::fs;
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use rouge_peer::state::SaveError;
use rouge_power::engine::{
    BrightnessWrite, FADE_STEP_MS, HardwareCapabilities, PowerEngine, SensorState, Target,
    bps_to_raw, evaluate_curve_bps, exceeds_lux_hysteresis, interpolate_fade_bps, raw_to_bps,
    smooth_ema_mlux,
};
use rouge_power::logind::{
    BrightnessError, BrightnessSink, LogindEvent, LogindWriter, WriteOutcome,
    extract_logind_events, is_inactive_session_error,
};
use rouge_power::policy::{self, Preferences};
use rouge_power::profiles::{
    CurvePoint, HardwareProfile, collect_default_profile_dirs, load_profiles_from_dirs,
    match_profile,
};
use rouge_power::sensor::{
    CLAIM_TIMEOUT, LightProperties, ProxySignal, SensorEvent, SensorTransport, f64_lux_to_mlux,
    run_sensor_with_transport,
};
use rouge_power::state::{
    CommitError, PersistedState, STATE_FILE, STATE_MAX, StateStore, parse_state,
};
use rouge_power::sysfs;
use rouge_power::varlink::{
    self, IncomingCommand, MESSAGE_MAX, NOT_ALLOWED_JSON, ParseRequestError, READ_TIMEOUT,
    SetPreferencesParams, VarlinkRequest, WRITE_TIMEOUT, bind_socket, parse_request,
    read_varlink_frame, remove_socket, spawn_varlink_server, state_reply_json, write_varlink_frame,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::{mpsc, watch};
use zbus::zvariant::OwnedValue;

const J313_PROFILE_TOML: &str = r#"
id = "apple-j313"
model_name = "MacBook Air (M1, 2020)"
compatibles = ["apple,j313"]

[devices]
kbd_led_name = "kbd_backlight"
panel_backlight_name = "apple-panel-bl"
als_iio_name = "aop-sensors-als"

[sampling]
poll_interval_ms = 250
als_smoothing_num = 1
als_smoothing_den = 4
lux_hysteresis_pct = 15
lux_hysteresis_min_lux = 2.0
min_change_interval_ms = 1200

[keyboard]
bright_off_lux = 45.0
bright_on_lux = 30.0
default_idle_timeout_sec = 30
fade_in_ms = 350
fade_out_ms = 1200
ramp_ms = 500
min_visible_pct = 4.0

[[keyboard.curve]]
lux = 0.0
brightness_pct = 18.0

[[keyboard.curve]]
lux = 8.0
brightness_pct = 55.0

[[keyboard.curve]]
lux = 45.0
brightness_pct = 0.0

[display]
enabled_by_default = false
fade_ms = 800
min_brightness_pct = 6.0
max_brightness_pct = 100.0
lux_hysteresis_pct = 18
lux_hysteresis_min_lux = 5.0
min_change_interval_ms = 1500

[[display.curve]]
lux = 0.0
brightness_pct = 10.0

[[display.curve]]
lux = 100.0
brightness_pct = 52.0

[[display.curve]]
lux = 3000.0
brightness_pct = 100.0
"#;

fn unique_temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "rouge-power-test-{}-{}-{n}",
        label,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn j313_engine(session_active: bool, lid_closed: bool) -> PowerEngine {
    let profile = HardwareProfile::from_toml_str(J313_PROFILE_TOML).expect("valid j313 profile");
    let persisted = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let caps = HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(bps_to_raw(4_000, 255)),
        panel_max_brightness: Some(512),
        panel_initial_raw: Some(bps_to_raw(5_000, 512)),
    };
    PowerEngine::new(profile, persisted, caps, session_active, lid_closed, 0).expect("engine")
}

// =========================================================================
// 1. Curve, EMA, hysteresis, fade math, and timer disarming
// =========================================================================

#[test]
fn integer_curve_ema_hysteresis_and_fade_math() {
    let curve = [
        CurvePoint { lux_mlux: 0, brightness_bps: 1_000 },
        CurvePoint { lux_mlux: 100_000, brightness_bps: 5_000 },
        CurvePoint { lux_mlux: 1_000_000, brightness_bps: 10_000 },
    ];
    assert_eq!(evaluate_curve_bps(&curve, 0), 1_000);
    assert_eq!(evaluate_curve_bps(&curve, 50_000), 3_000);
    assert_eq!(evaluate_curve_bps(&curve, 100_000), 5_000);
    assert_eq!(evaluate_curve_bps(&curve, 2_000_000), 10_000);

    // Half-up rounding between bps and raw.
    assert_eq!(bps_to_raw(0, 255), 0);
    assert_eq!(bps_to_raw(10_000, 255), 255);
    assert_eq!(bps_to_raw(5_000, 255), 128);
    assert_eq!(raw_to_bps(128, 255), 5_020);

    // Pure integer EMA (alpha = 1/4).
    assert_eq!(smooth_ema_mlux(None, 20_000, 1, 4), 20_000);
    assert_eq!(smooth_ema_mlux(Some(20_000), 60_000, 1, 4), 30_000);

    // Hysteresis deadband.
    assert!(!exceeds_lux_hysteresis(10_000, 11_000, 15, 2_000));
    assert!(exceeds_lux_hysteresis(10_000, 12_000, 15, 2_000));
    assert!(!exceeds_lux_hysteresis(100_000, 114_000, 15, 2_000));
    assert!(exceeds_lux_hysteresis(100_000, 115_000, 15, 2_000));

    // Linear fade interpolation.
    assert_eq!(interpolate_fade_bps(1_000, 5_000, 0, 400), 1_000);
    assert_eq!(interpolate_fade_bps(1_000, 5_000, 200, 400), 3_000);
    assert_eq!(interpolate_fade_bps(1_000, 5_000, 400, 400), 5_000);
    assert_eq!(interpolate_fade_bps(5_000, 1_000, 200, 400), 3_000);
    assert_eq!(interpolate_fade_bps(5_000, 1_000, 999, 400), 1_000);
}

#[test]
fn fade_timer_arms_on_demand_and_disarms_completely_when_steady() {
    let mut engine = j313_engine(true, false);
    assert_eq!(engine.next_fade_delay_ms(), None, "steady at startup -> no timer");

    // Idle dimming starts a 1200 ms fade out.
    let _ = engine.set_keyboard_idle(true, 1_000);
    assert_eq!(engine.next_fade_delay_ms(), Some(FADE_STEP_MS));

    // Mid-fade still armed and emitting monotonic steps.
    let w_mid = engine.flush_writes(1_600);
    assert!(!w_mid.is_empty());
    assert_eq!(engine.next_fade_delay_ms(), Some(FADE_STEP_MS));
    assert!(engine.snapshot().keyboard.effective_bps > 0);

    // At completion (1000 + 1200 = 2200), hits 0 and disarms completely.
    let w_end = engine.flush_writes(2_200);
    assert!(w_end.iter().any(|w| w.subsystem == "leds" && w.raw_brightness == 0));
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);
    assert_eq!(
        engine.next_fade_delay_ms(),
        None,
        "timer must disarm completely when current == target"
    );
}

#[test]
fn als_rate_limiting_and_bright_room_cutoff_hysteresis() {
    let mut engine = j313_engine(true, false);
    // Initial calibrated reading at 8 lux -> keyboard target 5500 bps (55%).
    let _ = engine.on_als_lux_mlux(8_000, 1_000);
    let _ = engine.flush_writes(2_000);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);
    assert!(engine.snapshot().keyboard.auto_capable);

    // Jump lux within < 1200 ms rate-limit window -> must NOT re-anchor yet.
    let _ = engine.on_als_lux_mlux(0, 1_500);
    let _ = engine.flush_writes(2_100);
    assert_eq!(
        engine.snapshot().keyboard.effective_bps, 5_500,
        "ALS update inside 1200 ms window must be rate-limited"
    );

    // Bright room >= 45 lux suppresses keyboard to 0 (even after EMA catches up).
    for step in 0..20 {
        let _ = engine.on_als_lux_mlux(80_000, 4_000 + step * 1_500);
    }
    let _ = engine.flush_writes(40_000);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);

    // Dropping to 35 lux (between bright_on=30 and bright_off=45) keeps keyboard off.
    for step in 0..20 {
        let _ = engine.on_als_lux_mlux(35_000, 45_000 + step * 1_500);
    }
    let _ = engine.flush_writes(80_000);
    assert_eq!(
        engine.snapshot().keyboard.effective_bps, 0,
        "hysteresis band 30..45 lux keeps keyboard suppressed"
    );

    // Dropping below 30 lux (e.g. 10 lux) re-enables keyboard.
    for step in 0..20 {
        let _ = engine.on_als_lux_mlux(10_000, 85_000 + step * 1_500);
    }
    let _ = engine.flush_writes(120_000);
    assert!(engine.snapshot().keyboard.effective_bps > 0);
}

// =========================================================================
// 2. Strict precedence: inactive > lid > idle > manual > ALS
// =========================================================================

#[test]
fn strict_precedence_inactive_lid_idle_manual_als() {
    let mut engine = j313_engine(true, false);

    // Establish calibrated ALS (8 lux -> kbd 5500 bps; default auto_brightness=true drives display too).
    let _ = engine.on_als_lux_mlux(8_000, 1_000);
    let _ = engine.flush_writes(2_000);
    assert!(engine.snapshot().prefs.auto_brightness);
    assert!(engine.snapshot().display.auto_enabled);
    assert!(engine.snapshot().keyboard.auto_enabled);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);
    // Display curve at 8 lux interpolates linearly between (0, 1000) and (100, 5200) -> 1336 bps.
    assert_eq!(engine.snapshot().display.effective_bps, 1_336);

    // Turning auto_brightness off restores remembered per-user manual levels for both
    // display and keyboard while keeping keys and 30 s idle dimming active.
    let _ = engine.set_preferences(Some(false), None, 2_100);
    let _ = engine.flush_writes(2_900);
    assert!(!engine.snapshot().prefs.auto_brightness);
    assert_eq!(engine.snapshot().display.effective_bps, 5_000);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 4_000);
    // Re-enable auto_brightness for precedence checks below.
    let _ = engine.set_preferences(Some(true), None, 2_950);
    let _ = engine.flush_writes(3_800);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);

    // Precedence 4 (manual) > Precedence 5 (ALS).
    let (eff, writes) = engine.set_brightness(Target::Keyboard, 8_000, 3_900);
    assert_eq!(eff, 8_000);
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].raw_brightness, bps_to_raw(8_000, 255));
    assert_eq!(engine.snapshot().keyboard.manual_bps, 8_000);

    // Small ALS wobble does NOT clear manual override.
    let _ = engine.on_als_lux_mlux(10_000, 5_500);
    let _ = engine.flush_writes(6_500);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 8_000);

    // Major ambient shift (>= 50% and >= 15 lux) clears temporary override per D300 policy,
    // while keeping keyboard_manual_bps remembered for when auto is disabled or ALS is absent.
    assert!(policy::should_clear_manual_override(8_000, 30_000));
    for step in 0..16 {
        let _ = engine.on_als_lux_mlux(35_000, 7_000 + step * 1_500);
    }
    let _ = engine.flush_writes(40_000);
    assert_ne!(engine.snapshot().keyboard.effective_bps, 8_000);
    assert_eq!(engine.snapshot().keyboard.manual_bps, 8_000);

    // Losing ALS falls back to remembered manual levels for BOTH display and keyboard.
    let _ = engine.on_als_no_data(40_200);
    let _ = engine.flush_writes(41_000);
    assert_eq!(engine.snapshot().display.effective_bps, 5_000);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 8_000);

    // First sign-in default helper: reads sysfs level when present, 50% fallback otherwise.
    assert_eq!(policy::initial_manual_bps(Some(128), Some(255)), 5_020);
    assert_eq!(policy::initial_manual_bps(None, None), 5_000);

    // Re-set manual keyboard to 7000 bps for idle/lid checks.
    let _ = engine.set_brightness(Target::Keyboard, 7_000, 41_100);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 7_000);

    // Precedence 3 (input idle) > Precedence 4 (manual).
    let _ = engine.set_keyboard_idle(true, 42_000);
    let _ = engine.flush_writes(44_000);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);
    assert!(engine.snapshot().keyboard.dimmed);

    // Resume from idle restores manual target smoothly.
    let _ = engine.set_keyboard_idle(false, 45_000);
    let _ = engine.flush_writes(46_000);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 7_000);
    assert!(!engine.snapshot().keyboard.dimmed);

    // Precedence 2 (LidClosed) > Precedence 3 (idle) & Precedence 4 (manual).
    let lid_writes = engine.set_lid_closed(true, 47_000);
    assert!(lid_writes.iter().any(|w| w.subsystem == "leds" && w.raw_brightness == 0));
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);
    assert!(engine.snapshot().keyboard.dimmed);

    // Manual SetBrightness while lid is closed records manual_bps but keeps hardware at 0!
    let (eff_while_lid, writes_while_lid) = engine.set_brightness(Target::Keyboard, 9_000, 48_000);
    assert_eq!(eff_while_lid, 0);
    assert!(writes_while_lid.is_empty());
    assert_eq!(engine.snapshot().keyboard.manual_bps, 9_000);

    // Opening lid restores keyboard to 9000 bps.
    let _ = engine.set_lid_closed(false, 49_000);
    let _ = engine.flush_writes(50_000);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 9_000);

    // Precedence 1 (Session.Active == false) > everything: ZERO writes emitted!
    let w_inactive = engine.set_session_active(false, 51_000);
    assert!(w_inactive.is_empty());
    assert_eq!(engine.next_fade_delay_ms(), None);

    let (_, w_disp) = engine.set_brightness(Target::Display, 2_500, 52_000);
    assert!(w_disp.is_empty(), "zero hardware writes while session inactive");
    let w_lid2 = engine.set_lid_closed(true, 53_000);
    assert!(w_lid2.is_empty(), "zero hardware writes while session inactive");

    // Foregrounding (`Active: false -> true`) emits current targets ONCE.
    let w_fg = engine.set_session_active(true, 54_000);
    assert_eq!(w_fg.len(), 2, "display and keyboard applied once on foreground");
    assert!(w_fg.iter().any(|w| w.subsystem == "backlight" && w.raw_brightness == bps_to_raw(2_500, 512)));
    assert!(w_fg.iter().any(|w| w.subsystem == "leds" && w.raw_brightness == 0));
}

// =========================================================================
// 3. Profiles, generic fallback, and read-only sysfs discovery
// =========================================================================

#[test]
fn profile_dirs_loading_matching_and_sysfs_discovery() {
    let root = unique_temp_dir("profiles");
    let variants = root.join("variants");
    let apple_power = variants.join("apple").join("power");
    let fallback_dir = root.join("power").join("profiles");
    fs::create_dir_all(&apple_power).unwrap();
    fs::create_dir_all(&fallback_dir).unwrap();
    fs::write(apple_power.join("j313.toml"), J313_PROFILE_TOML).unwrap();

    let dirs = collect_default_profile_dirs(&variants, &fallback_dir).unwrap();
    assert_eq!(dirs, vec![apple_power.clone(), fallback_dir.clone()]);

    let loaded = load_profiles_from_dirs(&dirs, true).unwrap();
    assert_eq!(loaded.len(), 1);
    let matched = match_profile(&loaded, &["apple,j313".to_string()]).unwrap();
    assert_eq!(matched.unwrap().id, "apple-j313");
    assert!(match_profile(&loaded, &["unknown,board".to_string()]).unwrap().is_none());

    // Generic linear fallback works with or without devices.
    let gen_both = HardwareProfile::generic_fallback(
        Some("tpacpi::kbd_backlight".into()),
        Some("intel_backlight".into()),
    );
    assert!(gen_both.validate().is_ok());
    let gen_empty = HardwareProfile::generic_fallback(None, None);
    assert!(gen_empty.validate_for_runtime().is_ok());

    // Read-only sysfs discovery: preferred device first, then sorted generic fallback.
    let sys = root.join("sys_class");
    fs::create_dir_all(sys.join("backlight/acpi_video0")).unwrap();
    fs::write(sys.join("backlight/acpi_video0/max_brightness"), "100\n").unwrap();
    fs::write(sys.join("backlight/acpi_video0/brightness"), "50\n").unwrap();
    fs::create_dir_all(sys.join("backlight/apple-panel-bl")).unwrap();
    fs::write(sys.join("backlight/apple-panel-bl/max_brightness"), "512\n").unwrap();
    fs::write(sys.join("backlight/apple-panel-bl/brightness"), "256\n").unwrap();

    fs::create_dir_all(sys.join("leds/capslock")).unwrap();
    fs::write(sys.join("leds/capslock/max_brightness"), "1\n").unwrap();
    fs::create_dir_all(sys.join("leds/tpacpi::kbd_backlight")).unwrap();
    fs::write(sys.join("leds/tpacpi::kbd_backlight/max_brightness"), "2\n").unwrap();
    fs::write(sys.join("leds/tpacpi::kbd_backlight/brightness"), "1\n").unwrap();

    let pref = sysfs::discover_in(&sys, Some("apple-panel-bl"), Some("missing_kbd"));
    assert_eq!(pref.panel.as_ref().unwrap().name, "apple-panel-bl");
    assert_eq!(pref.panel.as_ref().unwrap().max_brightness, 512);
    assert_eq!(pref.keyboard.as_ref().unwrap().name, "tpacpi::kbd_backlight");
    assert_eq!(pref.keyboard.as_ref().unwrap().initial_raw, Some(1));

    let _ = fs::remove_dir_all(&root);
}

// =========================================================================
// 4. Strict state.json persistence (load/save/corrupt/oversized/NotSaved/Unsure)
// =========================================================================

#[test]
fn state_persistence_strict_load_save_and_error_semantics() {
    let dir = unique_temp_dir("state");
    let default = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let mut store = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(store.current(), default);

    // Commit writes atomically and updates memory.
    let updated = PersistedState::from_parts(
        Preferences {
            auto_brightness: false,
            keyboard_idle_timeout_sec: 120,
        },
        7_500,
        2_000,
    );
    store.commit(updated).unwrap();
    assert_eq!(store.current(), updated);

    // Reloading reads back exact state.
    let reloaded = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(reloaded.current(), updated);

    // Reject unknown fields (including legacy split auto keys, manual_mode / offset_bps),
    // wrong version, duplicate keys, out-of-range values, and array-form structs.
    for bad in [
        r#"{"version":2,"auto_brightness":true,"keyboard_idle_timeout_sec":30,"display_manual_bps":5000,"keyboard_manual_bps":4000}"#,
        r#"{"version":1,"display_auto":false,"keyboard_auto":true,"keyboard_idle_timeout_sec":30,"display_manual_bps":5000,"keyboard_manual_bps":4000}"#,
        r#"{"version":1,"auto_brightness":true,"keyboard_idle_timeout_sec":30,"display_manual_bps":5000,"keyboard_manual_bps":4000,"manual_mode":"override"}"#,
        r#"{"version":1,"auto_brightness":true,"keyboard_idle_timeout_sec":30,"display_manual_bps":5000,"keyboard_manual_bps":4000,"offset_bps":100}"#,
        r#"{"version":1,"version":1,"auto_brightness":true,"keyboard_idle_timeout_sec":30,"display_manual_bps":5000,"keyboard_manual_bps":4000}"#,
        r#"{"version":1,"auto_brightness":true,"keyboard_idle_timeout_sec":9999,"display_manual_bps":5000,"keyboard_manual_bps":4000}"#,
        r#"{"version":1,"auto_brightness":true,"keyboard_idle_timeout_sec":30,"display_manual_bps":10001,"keyboard_manual_bps":4000}"#,
        r#"[1,true,30,5000,4000]"#,
        r#"{"version":1}"#,
        r#"not json"#,
    ] {
        assert!(parse_state(bad.as_bytes()).is_err(), "should reject: {bad}");
    }

    // Corrupt file on disk prevents silent reset.
    fs::write(dir.join(STATE_FILE), b"{corrupt").unwrap();
    assert!(StateStore::load_or_init(dir.clone(), default).is_err());

    // Oversized (> 4 KiB) file on disk is rejected.
    fs::write(dir.join(STATE_FILE), vec![b' '; STATE_MAX + 1]).unwrap();
    assert!(StateStore::load_or_init(dir.clone(), default).is_err());

    // Symlinked state.json is rejected by rouge_peer::state::load (O_NOFOLLOW).
    let target = dir.join("other.json");
    fs::write(&target, serde_json::to_vec(&updated).unwrap()).unwrap();
    fs::remove_file(dir.join(STATE_FILE)).unwrap();
    symlink(&target, dir.join(STATE_FILE)).unwrap();
    assert!(StateStore::load_or_init(dir.clone(), default).is_err());

    // NotSaved keeps prior in-memory state untouched.
    fn fail_not_saved(_: &std::path::Path, _: &str, _: &[u8], _: usize) -> Result<(), SaveError> {
        Err(SaveError::NotSaved(io::Error::other("disk full")))
    }
    let mut store_ns = StateStore::with_save_fn(dir.clone(), default, fail_not_saved);
    assert!(matches!(store_ns.commit(updated), Err(CommitError::NotSaved(_))));
    assert_eq!(store_ns.current(), default, "NotSaved must keep prior memory");
    assert!(!store_ns.is_broken());

    // Unsure marks store permanently broken so no further saves ever run.
    static SAVE_CALLS: AtomicUsize = AtomicUsize::new(0);
    fn fail_unsure(_: &std::path::Path, _: &str, _: &[u8], _: usize) -> Result<(), SaveError> {
        SAVE_CALLS.fetch_add(1, Ordering::SeqCst);
        Err(SaveError::Unsure(io::Error::other("dir fsync failed")))
    }
    let mut store_un = StateStore::with_save_fn(dir.clone(), default, fail_unsure);
    assert!(matches!(store_un.commit(updated), Err(CommitError::Unsure(_))));
    assert!(store_un.is_broken());
    assert_eq!(store_un.current(), default);
    // Second commit must fail immediately without calling save_fn again!
    assert!(matches!(store_un.commit(updated), Err(CommitError::Unsure(_))));
    assert_eq!(SAVE_CALLS.load(Ordering::SeqCst), 1, "no save after Unsure");

    let _ = fs::remove_dir_all(&dir);
}

// =========================================================================
// 5. Varlink strict parsing, oversized refusal, and Subscribe coalescing
// =========================================================================

#[test]
fn varlink_strict_parsing_and_rejection() {
    assert_eq!(
        parse_request(br#"{"method":"com.rougeos.Power.GetState"}"#),
        Ok(VarlinkRequest::GetState)
    );
    assert_eq!(
        parse_request(br#"{"method":"com.rougeos.Power.GetState","parameters":{}}"#),
        Ok(VarlinkRequest::GetState)
    );
    assert_eq!(
        parse_request(
            br#"{"method":"com.rougeos.Power.SetBrightness","parameters":{"target":"display","level_bps":7500}}"#
        ),
        Ok(VarlinkRequest::SetBrightness {
            target: Target::Display,
            level_bps: 7_500
        })
    );
    assert_eq!(
        parse_request(
            br#"{"method":"com.rougeos.Power.StepBrightness","parameters":{"target":"keyboard","delta_bps":-500}}"#
        ),
        Ok(VarlinkRequest::StepBrightness {
            target: Target::Keyboard,
            delta_bps: -500
        })
    );
    assert_eq!(
        parse_request(
            br#"{"method":"com.rougeos.Power.SetPreferences","parameters":{"auto_brightness":false,"keyboard_idle_timeout_sec":60}}"#
        ),
        Ok(VarlinkRequest::SetPreferences(SetPreferencesParams {
            auto_brightness: Some(false),
            keyboard_idle_timeout_sec: Some(60),
        }))
    );
    assert_eq!(
        parse_request(br#"{"method":"com.rougeos.Power.Subscribe","more":true}"#),
        Ok(VarlinkRequest::Subscribe)
    );

    // Reject unknown fields, removed settings (display_auto, keyboard_auto, manual_mode, offset_bps),
    // old interface prefix, out-of-range, null values, duplicate keys, wrong `more`, and unknown methods.
    assert_eq!(
        parse_request(br#"{"method":"com.rougeos.Power.NoSuch"}"#),
        Err(ParseRequestError::MethodNotFound)
    );
    assert_eq!(
        parse_request(br#"{"method":"io.rouge.Power.GetState"}"#),
        Err(ParseRequestError::MethodNotFound)
    );
    for bad in [
        r#"{"method":"com.rougeos.Power.GetState","parameters":{"extra":1}}"#,
        r#"{"method":"com.rougeos.Power.GetState","parameters":null}"#,
        r#"{"method":"com.rougeos.Power.GetState","more":true}"#,
        r#"{"method":"com.rougeos.Power.GetState","oneway":true}"#,
        r#"{"method":"com.rougeos.Power.GetState","method":"com.rougeos.Power.GetState"}"#,
        r#"{"method":"com.rougeos.Power.SetBrightness","parameters":{"target":"display","level_bps":10001}}"#,
        r#"{"method":"com.rougeos.Power.SetBrightness","parameters":{"target":"unknown","level_bps":100}}"#,
        r#"{"method":"com.rougeos.Power.StepBrightness","parameters":{"target":"display","delta_bps":10001}}"#,
        r#"{"method":"com.rougeos.Power.StepBrightness","parameters":{"target":"display","delta_bps":-10001}}"#,
        r#"{"method":"com.rougeos.Power.SetPreferences","parameters":{"display_auto":true}}"#,
        r#"{"method":"com.rougeos.Power.SetPreferences","parameters":{"keyboard_auto":true}}"#,
        r#"{"method":"com.rougeos.Power.SetPreferences","parameters":{"manual_mode":"override"}}"#,
        r#"{"method":"com.rougeos.Power.SetPreferences","parameters":{"offset_bps":100}}"#,
        r#"{"method":"com.rougeos.Power.SetPreferences","parameters":{"auto_brightness":null}}"#,
        r#"{"method":"com.rougeos.Power.SetPreferences","parameters":{"keyboard_idle_timeout_sec":3601}}"#,
        r#"{"method":"com.rougeos.Power.Subscribe"}"#,
        r#"{"method":"com.rougeos.Power.Subscribe","more":false}"#,
        r#"{"error":"spoofed","parameters":{}}"#,
        r#"["com.rougeos.Power.GetState",{}]"#,
    ] {
        assert!(parse_request(bad.as_bytes()).is_err(), "should reject: {bad}");
    }
}

#[tokio::test]
async fn varlink_framing_oversized_refusal_and_subscribe_coalescing() {
    let initial_engine = j313_engine(true, false);
    let initial_snap = initial_engine.snapshot();
    let (state_tx, state_rx) = watch::channel(initial_snap);
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let permits = Arc::new(tokio::sync::Semaphore::new(varlink::MAX_SUBSCRIBERS));

    let handler = tokio::spawn(async move {
        while let Some(cmd) = cmd_rx.recv().await {
            if matches!(cmd.request, VarlinkRequest::GetState) {
                let _ = cmd.reply_tx.send(state_reply_json(initial_snap, false));
            }
        }
    });

    // 1. GetState framing roundtrip.
    let (server_end, mut client) = UnixStream::pair().expect("socketpair");
    tokio::spawn(varlink::handle_authorized_connection(
        server_end,
        cmd_tx.clone(),
        state_rx.clone(),
        permits.clone(),
        shutdown_rx.clone(),
    ));
    write_varlink_frame(
        &mut client,
        br#"{"method":"com.rougeos.Power.GetState","parameters":{}}"#,
        WRITE_TIMEOUT,
    )
    .await
    .unwrap();
    let reply = read_varlink_frame(&mut client, MESSAGE_MAX, READ_TIMEOUT)
        .await
        .expect("reply");
    let reply_str = String::from_utf8(reply).unwrap();
    assert!(reply_str.contains("\"effective_bps\":5000"), "reply={reply_str}");
    drop(client);

    // 2. Oversized frame (> 4 KiB) is refused cleanly with BadRequest.
    let (server_end, mut big_client) = UnixStream::pair().expect("socketpair");
    tokio::spawn(varlink::handle_authorized_connection(
        server_end,
        cmd_tx.clone(),
        state_rx.clone(),
        permits.clone(),
        shutdown_rx.clone(),
    ));
    let huge = vec![b'a'; MESSAGE_MAX + 64];
    let _ = big_client.write_all(&huge).await;
    let _ = big_client.write_all(&[0]).await;
    let err_reply = read_varlink_frame(&mut big_client, MESSAGE_MAX, READ_TIMEOUT)
        .await
        .expect("oversized error reply");
    assert!(
        String::from_utf8(err_reply)
            .unwrap()
            .contains("com.rougeos.Power.BadRequest")
    );
    drop(big_client);

    // 3. Subscribe (`more: true`) coalesces rapid 40 Hz fade updates.
    let (server_end, mut sub) = UnixStream::pair().expect("socketpair");
    tokio::spawn(varlink::handle_authorized_connection(
        server_end,
        cmd_tx.clone(),
        state_rx.clone(),
        permits.clone(),
        shutdown_rx.clone(),
    ));
    write_varlink_frame(
        &mut sub,
        br#"{"method":"com.rougeos.Power.Subscribe","more":true}"#,
        WRITE_TIMEOUT,
    )
    .await
    .unwrap();
    let first = read_varlink_frame(&mut sub, MESSAGE_MAX, READ_TIMEOUT)
        .await
        .expect("initial subscribe frame");
    let first_str = String::from_utf8(first).unwrap();
    assert!(first_str.contains("\"continues\":true"), "first={first_str}");

    for i in 1u16..=20 {
        let mut s = initial_snap;
        s.display.effective_bps = 5_000 + i * 100;
        let _ = state_tx.send(s);
    }
    let coalesced = read_varlink_frame(&mut sub, MESSAGE_MAX, READ_TIMEOUT)
        .await
        .expect("coalesced frame");
    let coalesced_str = String::from_utf8(coalesced).unwrap();
    assert!(
        coalesced_str.contains("\"effective_bps\":7000"),
        "expected final coalesced 7000 bps, got: {coalesced_str}"
    );
    drop(sub);

    let _ = shutdown_tx.send(true);
    handler.abort();
}

#[tokio::test]
async fn live_rouge_peer_unix_socket_allow_and_refuse() {
    let dir = unique_temp_dir("varlink-rouge-peer");
    let sock_path = dir.join("rouge-power").join("power");

    let listener = bind_socket(&sock_path).expect("bind socket");
    let dir_mode = fs::metadata(sock_path.parent().unwrap())
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    let sock_mode = fs::metadata(&sock_path).unwrap().permissions().mode() & 0o777;
    assert_eq!(dir_mode, 0o700, "runtime dir must be 0700");
    assert_eq!(sock_mode, 0o600, "socket must be 0600");

    let initial_snap = j313_engine(true, false).snapshot();
    let (_state_tx, state_rx) = watch::channel(initial_snap);
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let my_uid = rustix::process::geteuid().as_raw();
    spawn_varlink_server(listener, my_uid, cmd_tx, state_rx, shutdown_rx);

    let handled_count = Arc::new(AtomicUsize::new(0));
    let handled_clone = handled_count.clone();
    let handler = tokio::spawn(async move {
        while let Some(cmd) = cmd_rx.recv().await {
            handled_clone.fetch_add(1, Ordering::SeqCst);
            if matches!(cmd.request, VarlinkRequest::GetState) {
                let _ = cmd.reply_tx.send(state_reply_json(initial_snap, false));
            }
        }
    });

    // Helper script: connects to the live Unix socket; if argv[2] == "call",
    // sends GetState and prints the reply; if "silent", reads refusal without
    // writing any byte first.
    let py_client = r#"
import socket, sys
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.settimeout(3.0)
s.connect(sys.argv[1])
if sys.argv[2] == "call":
    s.sendall(b'{"method":"com.rougeos.Power.GetState","parameters":{}}\0')
data = b""
while True:
    chunk = s.recv(4096)
    if not chunk:
        break
    data += chunk
    if b"\0" in data:
        break
sys.stdout.buffer.write(data)
"#;

    // 1. REAL LIVE ALLOW: caller inside `user-<uid>.slice` (unsandboxed user).
    let allow_out = tokio::process::Command::new("systemd-run")
        .args([
            "--user",
            "--scope",
            "--quiet",
            "--",
            "python3",
            "-c",
            py_client,
            sock_path.to_str().unwrap(),
            "call",
        ])
        .output()
        .await
        .expect("run allowed caller in user slice");
    assert!(
        allow_out.status.success(),
        "allowed caller failed: stderr={}",
        String::from_utf8_lossy(&allow_out.stderr)
    );
    let allow_reply = String::from_utf8(allow_out.stdout).expect("utf8 allow reply");
    assert!(
        allow_reply.contains("\"effective_bps\":5000") && allow_reply.ends_with('\0'),
        "expected GetState reply from live rouge_peer ALLOW, got: {allow_reply:?}"
    );
    assert_eq!(handled_count.load(Ordering::SeqCst), 1);

    // 2. REAL LIVE REFUSE (Flatpak sandbox scope): connects silently (writes 0 bytes)
    //    from `app-flatpak-org.rouge.SandboxTest-<pid>.scope` and MUST be refused
    //    immediately with com.rougeos.Power.NotAllowed before reading any byte!
    let fake_flatpak_unit = format!("app-flatpak-org.rouge.SandboxTest-{}", std::process::id());
    let refuse_sandbox = tokio::process::Command::new("systemd-run")
        .args([
            "--user",
            "--scope",
            "--quiet",
            "--unit",
            &fake_flatpak_unit,
            "--",
            "python3",
            "-c",
            py_client,
            sock_path.to_str().unwrap(),
            "silent",
        ])
        .output()
        .await
        .expect("run sandboxed caller");
    assert!(
        refuse_sandbox.status.success(),
        "sandbox probe failed: stderr={}",
        String::from_utf8_lossy(&refuse_sandbox.stderr)
    );
    assert_eq!(
        refuse_sandbox.stdout,
        format!("{NOT_ALLOWED_JSON}\0").as_bytes(),
        "sandboxed caller must be refused immediately with NotAllowed"
    );
    assert_eq!(
        handled_count.load(Ordering::SeqCst),
        1,
        "sandboxed caller must never reach command handler"
    );

    // 3. REAL LIVE REFUSE (mismatched UID): server expecting a different UID
    //    refuses even an unsandboxed user-slice caller immediately before read.
    let refuse_sock = dir.join("rouge-power").join("power-other-uid");
    let refuse_listener = bind_socket(&refuse_sock).expect("bind refuse socket");
    let (r_cmd_tx, mut r_cmd_rx) = mpsc::channel::<IncomingCommand>(4);
    let (_r_state_tx, r_state_rx) = watch::channel(initial_snap);
    let (r_shut_tx, r_shut_rx) = watch::channel(false);

    let other_uid = my_uid.wrapping_add(1);
    spawn_varlink_server(refuse_listener, other_uid, r_cmd_tx, r_state_rx, r_shut_rx);

    let mut refused_client = UnixStream::connect(&refuse_sock).await.expect("connect refused");
    let mut buf = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(2), refused_client.read_to_end(&mut buf))
        .await
        .expect("immediate refusal without client write");
    assert_eq!(buf, format!("{NOT_ALLOWED_JSON}\0").as_bytes());
    assert!(
        r_cmd_rx.try_recv().is_err(),
        "mismatched-UID peer must never reach command handler"
    );

    let _ = shutdown_tx.send(true);
    let _ = r_shut_tx.send(true);
    handler.abort();
    remove_socket(&sock_path);
    remove_socket(&refuse_sock);
    assert!(!sock_path.exists(), "clean shutdown removes socket");
    let _ = fs::remove_dir_all(&dir);
}

// =========================================================================
// 6. Mock logind: inactive-session zero-retry, zero log spam, LidClosed
// =========================================================================

struct MockLogindSink {
    calls: Vec<(String, String, u32)>,
    fail_with: Option<BrightnessError>,
}

impl BrightnessSink for MockLogindSink {
    async fn set_brightness<'a>(
        &'a mut self,
        subsystem: &'a str,
        name: &'a str,
        raw: u32,
    ) -> Result<(), BrightnessError> {
        self.calls.push((subsystem.to_string(), name.to_string(), raw));
        match &self.fail_with {
            Some(err) => Err(err.clone()),
            None => Ok(()),
        }
    }
}

#[tokio::test]
async fn mock_logind_inactive_session_zero_retry_and_single_reapply() {
    let sink = MockLogindSink {
        calls: Vec::new(),
        fail_with: Some(BrightnessError::SessionInactive(
            "Session is not in foreground, refusing.".into(),
        )),
    };
    let mut writer = LogindWriter::new(sink, true);
    let mut engine = j313_engine(true, false);

    let (_, writes1) = engine.set_brightness(Target::Display, 8_000, 100);
    assert_eq!(writes1.len(), 1);

    // First write races with VT switch -> receives SessionInactive.
    let outcome1 = writer.write(&writes1[0]).await;
    assert_eq!(outcome1, WriteOutcome::EnteredInactive);
    engine.on_inactive_session_race(100);
    assert!(!writer.is_active());
    assert_eq!(writer.sink().calls.len(), 1, "zero retries on SessionInactive");
    assert_eq!(writer.log_lines(), 1, "logged once on transition");

    // Subsequent writes while inactive make ZERO bus calls and ZERO log lines!
    let extra = BrightnessWrite {
        subsystem: "backlight",
        device_name: "apple-panel-bl".into(),
        raw_brightness: 200,
    };
    for _ in 0..10 {
        assert_eq!(writer.write(&extra).await, WriteOutcome::SkippedInactive);
    }
    assert_eq!(writer.sink().calls.len(), 1, "no bus calls while inactive");
    assert_eq!(writer.log_lines(), 1, "zero per-call log spam");

    // Session becomes active again -> applies target ONCE.
    writer.set_active(true);
    let mut fg_writer = LogindWriter::new(
        MockLogindSink {
            calls: Vec::new(),
            fail_with: None,
        },
        true,
    );
    let fg_writes = engine.set_session_active(true, 500);
    assert_eq!(fg_writes.len(), 2);
    for w in &fg_writes {
        assert_eq!(fg_writer.write(w).await, WriteOutcome::Written);
    }
    assert_eq!(fg_writer.sink().calls.len(), 2);

    // Verify zbus error classification for both AccessDenied and foreground text.
    let access_denied = zbus::Error::MethodError(
        zbus::names::OwnedErrorName::try_from("org.freedesktop.DBus.Error.AccessDenied").unwrap(),
        Some("denied".into()),
        zbus::message::Message::method_call("/", "Ping")
            .unwrap()
            .build(&())
            .unwrap(),
    );
    assert!(is_inactive_session_error(&access_denied));

    let fg_msg = zbus::Error::MethodError(
        zbus::names::OwnedErrorName::try_from("org.freedesktop.DBus.Error.Failed").unwrap(),
        Some("Session is not in foreground, refusing.".into()),
        zbus::message::Message::method_call("/", "Ping")
            .unwrap()
            .build(&())
            .unwrap(),
    );
    assert!(is_inactive_session_error(&fg_msg));

    // Verify PropertiesChanged extraction (missing LidClosed produces no error).
    let mut map = HashMap::new();
    map.insert("Active".to_string(), OwnedValue::from(false));
    assert_eq!(
        extract_logind_events("org.freedesktop.login1.Session", &map),
        vec![LogindEvent::SessionActive(false)]
    );
    let mut lid_map = HashMap::new();
    lid_map.insert("LidClosed".to_string(), OwnedValue::from(true));
    assert_eq!(
        extract_logind_events("org.freedesktop.login1.Manager", &lid_map),
        vec![LogindEvent::LidClosed(true)]
    );
    assert!(extract_logind_events("org.freedesktop.login1.Manager", &HashMap::new()).is_empty());
}

// =========================================================================
// 7. Mock SensorProxy: HasAmbientLight=false, 3 s timeout -> ReleaseLight
// =========================================================================

#[derive(Clone, Default)]
struct SensorStats {
    claim_calls: Arc<AtomicUsize>,
    release_calls: Arc<AtomicUsize>,
}

struct MockSensor {
    has_als: bool,
    claim_hangs: bool,
    initial_props: LightProperties,
    signals: mpsc::Receiver<ProxySignal>,
    stats: SensorStats,
}

impl SensorTransport for MockSensor {
    async fn has_ambient_light(&mut self) -> Result<bool, String> {
        Ok(self.has_als)
    }

    async fn claim_light(&mut self) -> Result<(), String> {
        self.stats.claim_calls.fetch_add(1, Ordering::SeqCst);
        if self.claim_hangs {
            std::future::pending::<()>().await;
        }
        Ok(())
    }

    async fn release_light(&mut self) -> Result<(), String> {
        self.stats.release_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    async fn read_light_properties(&mut self) -> Result<LightProperties, String> {
        Ok(self.initial_props.clone())
    }

    async fn next_signal(&mut self) -> Option<ProxySignal> {
        self.signals.recv().await
    }
}

#[tokio::test(start_paused = true)]
async fn mock_sensor_no_claim_when_has_ambient_light_false() {
    let (_sig_tx, sig_rx) = mpsc::channel(4);
    let stats = SensorStats::default();
    let mock = MockSensor {
        has_als: false,
        claim_hangs: false,
        initial_props: LightProperties {
            has_ambient_light: false,
            unit: String::new(),
            level: None,
        },
        signals: sig_rx,
        stats: stats.clone(),
    };
    let (ev_tx, mut ev_rx) = mpsc::channel(4);
    let (_shut_tx, shut_rx) = watch::channel(false);

    run_sensor_with_transport(mock, ev_tx, shut_rx).await;

    assert_eq!(ev_rx.recv().await, Some(SensorEvent::Unavailable));
    assert_eq!(
        stats.claim_calls.load(Ordering::SeqCst),
        0,
        "must never call ClaimLight when HasAmbientLight == false"
    );
    assert_eq!(stats.release_calls.load(Ordering::SeqCst), 0);
}

#[tokio::test(start_paused = true)]
async fn mock_sensor_claim_hang_times_out_at_3s_and_releases_light() {
    let (_sig_tx, sig_rx) = mpsc::channel(4);
    let stats = SensorStats::default();
    let mock = MockSensor {
        has_als: true,
        claim_hangs: true,
        initial_props: LightProperties {
            has_ambient_light: true,
            unit: String::new(),
            level: None,
        },
        signals: sig_rx,
        stats: stats.clone(),
    };
    let (ev_tx, mut ev_rx) = mpsc::channel(4);
    let (_shut_tx, shut_rx) = watch::channel(false);

    let start = tokio::time::Instant::now();
    run_sensor_with_transport(mock, ev_tx, shut_rx).await;
    let elapsed = start.elapsed();

    assert_eq!(elapsed, CLAIM_TIMEOUT);
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::NoData));
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        stats.release_calls.load(Ordering::SeqCst),
        1,
        "must call ReleaseLight immediately on 3 s timeout"
    );
}

#[tokio::test(start_paused = true)]
async fn mock_sensor_no_initial_reading_times_out_at_3s_and_releases_light() {
    // Simulates uncalibrated M1 ALS: ClaimLight returns Ok, LightLevel stays 0.0
    // with no PropertiesChanged signal within 3 s.
    let (_sig_tx, sig_rx) = mpsc::channel(4);
    let stats = SensorStats::default();
    let mock = MockSensor {
        has_als: true,
        claim_hangs: false,
        initial_props: LightProperties {
            has_ambient_light: true,
            unit: "lux".into(),
            level: Some(0.0),
        },
        signals: sig_rx,
        stats: stats.clone(),
    };
    let (ev_tx, mut ev_rx) = mpsc::channel(4);
    let (_shut_tx, shut_rx) = watch::channel(false);

    let start = tokio::time::Instant::now();
    run_sensor_with_transport(mock, ev_tx, shut_rx).await;
    assert_eq!(start.elapsed(), CLAIM_TIMEOUT);
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::NoData));
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        stats.release_calls.load(Ordering::SeqCst),
        1,
        "must call ReleaseLight immediately on 3 s no-data timeout"
    );
}

#[tokio::test(start_paused = true)]
async fn mock_sensor_streams_event_driven_lux_and_releases_on_shutdown() {
    assert_eq!(f64_lux_to_mlux(12.345), Some(12_345));
    assert_eq!(f64_lux_to_mlux(0.0), Some(0));
    assert_eq!(f64_lux_to_mlux(-1.0), None);
    assert_eq!(f64_lux_to_mlux(f64::NAN), None);
    assert_eq!(f64_lux_to_mlux(f64::INFINITY), None);

    let (sig_tx, sig_rx) = mpsc::channel(4);
    let stats = SensorStats::default();
    let mock = MockSensor {
        has_als: true,
        claim_hangs: false,
        initial_props: LightProperties {
            has_ambient_light: true,
            unit: "lux".into(),
            level: Some(25.5),
        },
        signals: sig_rx,
        stats: stats.clone(),
    };
    let (ev_tx, mut ev_rx) = mpsc::channel(8);
    let (shut_tx, shut_rx) = watch::channel(false);

    let task = tokio::spawn(run_sensor_with_transport(mock, ev_tx, shut_rx));

    assert_eq!(ev_rx.recv().await, Some(SensorEvent::LuxMlux(25_500)));
    sig_tx
        .send(ProxySignal::PropertiesChanged {
            has_ambient_light: None,
            unit: None,
            level: Some(100.0),
        })
        .await
        .unwrap();
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::LuxMlux(100_000)));

    let _ = shut_tx.send(true);
    task.await.unwrap();
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 1);
    assert_eq!(stats.release_calls.load(Ordering::SeqCst), 1);
    assert_eq!(SensorState::Ok, SensorState::Ok);
}

// Keep unused import check clean across modules.
#[test]
fn resolve_socket_path_validation() {
    assert!(varlink::resolve_socket_path_from(None).is_err());
    assert!(varlink::resolve_socket_path_from(Some("relative/path".into())).is_err());
    assert!(varlink::resolve_socket_path_from(Some("/run/a:/run/b".into())).is_err());
    assert_eq!(
        varlink::resolve_socket_path_from(Some("/run/user/1000".into())).unwrap(),
        PathBuf::from("/run/user/1000/rouge-power/power")
    );
}
