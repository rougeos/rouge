// SPDX-License-Identifier: MIT
//! Stage 1 verification suite for `rouge-power` (`com.rougeos.Power`).

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::fs;
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use futures_lite::StreamExt;
use rouge_peer::state::SaveError;
use rouge_power::engine::{
    BrightnessWrite, FADE_STEP_MS, HardwareCapabilities, PowerEngine, SensorState, Target,
    bps_to_raw, evaluate_curve_bps, exceeds_lux_hysteresis, interpolate_fade_bps, raw_to_bps,
    smooth_ema_mlux,
};
use rouge_power::logind::{
    BrightnessError, BrightnessSink, LogindEvent, LogindWriter, WriteOutcome,
    classify_set_brightness_error, connect_logind_with_conn, extract_logind_events,
    is_inactive_session_error, sender_matches_owner,
};
use rouge_power::policy::{self, Preferences};
use rouge_power::profiles::{
    CurvePoint, GENERIC_DISPLAY_MIN_BPS, HardwareProfile, collect_default_profile_dirs,
    load_profiles_from_dirs, match_profile,
};
use rouge_power::sensor::{
    CLAIM_TIMEOUT, LightProperties, ProxySignal, SensorEvent, SensorTransport, ZbusSensorTransport,
    f64_lux_to_mlux, run_sensor_with_transport,
};
use rouge_power::state::{
    CommitError, PersistedState, SAVE_DEBOUNCE, STATE_FILE, STATE_MAX, STATE_UNREADABLE_FILE,
    StateStore, parse_state,
};
use rouge_power::sysfs;
use rouge_power::varlink::{
    self, IncomingCommand, MESSAGE_MAX, NOT_ALLOWED_JSON, ParseRequestError, READ_TIMEOUT,
    SetPreferencesParams, VarlinkRequest, WRITE_TIMEOUT, bind_socket, effective_reply_json,
    parse_request, read_varlink_frame, remove_socket, spawn_varlink_server, state_reply_json,
    write_varlink_frame,
};
use rouge_power::wayland::{IdleNotifierBackend, WaylandIdleEvent, update_idle_notification};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::{mpsc, watch};
use zbus::names::OwnedUniqueName;
use zbus::zvariant::OwnedValue;

const J313_PROFILE_JSON: &str = r#"{
  "id": "apple-j313",
  "model_name": "MacBook Air (M1, 2020)",
  "compatibles": ["apple,j313"],
  "devices": {
    "kbd_led_name": "kbd_backlight",
    "panel_backlight_name": "apple-panel-bl",
    "als_iio_name": "aop-sensors-als"
  },
  "sampling": {
    "poll_interval_ms": 250,
    "als_smoothing_num": 1,
    "als_smoothing_den": 4,
    "lux_hysteresis_pct": 15,
    "lux_hysteresis_min_mlux": 2000,
    "min_change_interval_ms": 1200
  },
  "keyboard": {
    "bright_off_mlux": 45000,
    "bright_on_mlux": 30000,
    "default_idle_timeout_sec": 30,
    "fade_in_ms": 350,
    "fade_out_ms": 1200,
    "ramp_ms": 500,
    "min_visible_bps": 400,
    "curve": [
      { "lux_mlux": 0, "brightness_bps": 1800 },
      { "lux_mlux": 8000, "brightness_bps": 5500 },
      { "lux_mlux": 45000, "brightness_bps": 0 }
    ]
  },
  "display": {
    "enabled_by_default": false,
    "fade_ms": 800,
    "min_brightness_bps": 600,
    "max_brightness_bps": 10000,
    "lux_hysteresis_pct": 18,
    "lux_hysteresis_min_mlux": 5000,
    "min_change_interval_ms": 1500,
    "curve": [
      { "lux_mlux": 0, "brightness_bps": 1000 },
      { "lux_mlux": 100000, "brightness_bps": 5200 },
      { "lux_mlux": 3000000, "brightness_bps": 10000 }
    ]
  }
}"#;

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
    let profile = HardwareProfile::from_json_str(J313_PROFILE_JSON).expect("valid j313 profile");
    let persisted = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let caps = HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(bps_to_raw(4_000, 255)),
        panel_max_brightness: Some(512),
        panel_initial_raw: Some(bps_to_raw(5_000, 512)),
    };
    PowerEngine::new(profile, persisted, caps, session_active, lid_closed, 0).expect("engine")
}

/// Spawn an isolated private `dbus-broker-launch` bus inside `dir` and return
/// its address (`unix:path=...`) and the child handle.
struct PrivateDbus {
    addr: String,
    child: tokio::process::Child,
    dir: PathBuf,
}

impl PrivateDbus {
    async fn start(label: &str) -> Self {
        let dir = unique_temp_dir(label);
        let sock = dir.join("bus");
        let cfg = dir.join("bus.conf");
        fs::write(
            &cfg,
            format!(
                r#"<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-BUS Bus Configuration 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:path={}</listen>
  <policy context="default">
    <allow send_destination="*"/>
    <allow receive_sender="*"/>
    <allow own="*"/>
  </policy>
</busconfig>
"#,
                sock.display()
            ),
        )
        .expect("write bus.conf");

        let py = r#"
import os, signal, socket, subprocess, sys
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.bind(sys.argv[1])
s.listen(32)
if s.fileno() != 3:
    os.dup2(s.fileno(), 3)
os.set_inheritable(3, True)
def pre():
    os.environ["LISTEN_PID"] = str(os.getpid())
    os.environ["LISTEN_FDS"] = "1"
p = subprocess.Popen(
    ["dbus-broker-launch", "--scope", "user", "--config-file", sys.argv[2]],
    pass_fds=(3,),
    preexec_fn=pre,
)
def stop(*_):
    p.terminate()
    try:
        p.wait(timeout=2)
    except Exception:
        p.kill()
    sys.exit(0)
signal.signal(signal.SIGTERM, stop)
signal.signal(signal.SIGINT, stop)
p.wait()
"#;
        let child = tokio::process::Command::new("python3")
            .args(["-c", py, sock.to_str().unwrap(), cfg.to_str().unwrap()])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawn private dbus-broker-launch");

        let addr = format!("unix:path={}", sock.display());
        for _ in 0..80 {
            if sock.exists()
                && let Ok(builder) = zbus::connection::Builder::address(addr.as_str())
                && let Ok(conn) = builder.build().await
            {
                drop(conn);
                return Self { addr, child, dir };
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("private dbus-broker failed to start at {}", sock.display());
    }

    async fn stop(mut self) {
        let _ = self.child.kill().await;
        let _ = self.child.wait().await;
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Read total user + kernel CPU time in milliseconds for `pid` from
/// `/proc/<pid>/stat` (fields 14 `utime` + 15 `stime` at `USER_HZ = 100`).
fn read_proc_cpu_ms(pid: u32) -> u64 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("read /proc/<pid>/stat");
    let after_comm = stat.rsplit_once(')').expect("comm suffix").1;
    let fields: Vec<&str> = after_comm.split_whitespace().collect();
    // fields[0] is field 3 (state), so utime (14) = fields[11], stime (15) = fields[12].
    let utime: u64 = fields[11].parse().expect("utime");
    let stime: u64 = fields[12].parse().expect("stime");
    let ticks = utime + stime;
    // Linux USER_HZ is 100 on x86_64/aarch64 (10 ms per tick).
    ticks * 10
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
// 3. Strict whole-number JSON profiles, generic fallback, & sysfs discovery
// =========================================================================

#[test]
fn profile_dirs_json_loading_strict_validation_and_sysfs_discovery() {
    let root = unique_temp_dir("profiles");
    let variants = root.join("variants");
    let apple_power = variants.join("apple").join("power");
    let fallback_dir = root.join("power").join("profiles");
    fs::create_dir_all(&apple_power).unwrap();
    fs::create_dir_all(&fallback_dir).unwrap();
    fs::write(apple_power.join("j313.json"), J313_PROFILE_JSON).unwrap();

    let dirs = collect_default_profile_dirs(&variants, &fallback_dir).unwrap();
    assert_eq!(dirs, vec![apple_power.clone(), fallback_dir.clone()]);

    let loaded = load_profiles_from_dirs(&dirs, true).unwrap();
    assert_eq!(loaded.len(), 1);
    let matched = match_profile(&loaded, &["apple,j313".to_string()]).unwrap();
    assert_eq!(matched.unwrap().id, "apple-j313");
    assert!(match_profile(&loaded, &["unknown,board".to_string()]).unwrap().is_none());

    // Strict JSON profile validation rejects unknown fields, duplicate keys,
    // floats, non-monotonic display curves, invalid ranges, and symlinks.
    assert!(
        HardwareProfile::from_json_str(
            &J313_PROFILE_JSON.replace(r#""id": "apple-j313","#, r#""id": "apple-j313", "extra": 1,"#)
        )
        .is_err(),
        "unknown field must be rejected"
    );
    assert!(
        HardwareProfile::from_json_str(
            &J313_PROFILE_JSON.replace(r#""id": "apple-j313","#, r#""id": "apple-j313", "id": "apple-j313","#)
        )
        .is_err(),
        "duplicate key must be rejected"
    );
    assert!(
        HardwareProfile::from_json_str(
            &J313_PROFILE_JSON.replace(r#""bright_off_mlux": 45000,"#, r#""bright_off_mlux": 45.5,"#)
        )
        .is_err(),
        "floating-point number must be rejected"
    );
    assert!(
        HardwareProfile::from_json_str(
            &J313_PROFILE_JSON.replace(r#""brightness_bps": 5200"#, r#""brightness_bps": 800"#)
        )
        .is_err(),
        "non-monotonic display curve must be rejected"
    );
    let sym_dir = root.join("sym_profiles");
    fs::create_dir_all(&sym_dir).unwrap();
    symlink(apple_power.join("j313.json"), sym_dir.join("link.json")).unwrap();
    assert!(
        load_profiles_from_dirs(&[sym_dir], true).is_err(),
        "symlinked JSON profile must be rejected"
    );

    // Generic linear fallback works with or without devices.
    let gen_both = HardwareProfile::generic_fallback(
        Some("tpacpi::kbd_backlight".into()),
        Some("intel_backlight".into()),
    );
    assert!(gen_both.validate().is_ok());
    assert_eq!(gen_both.display_min_brightness_bps(), GENERIC_DISPLAY_MIN_BPS);
    let gen_empty = HardwareProfile::generic_fallback(None, None);
    assert!(gen_empty.validate_for_runtime().is_ok());
    assert_eq!(gen_empty.display_min_brightness_bps(), GENERIC_DISPLAY_MIN_BPS);

    // Read-only sysfs discovery: preferred device first, then type-ranked fallback.
    let sys = root.join("sys_class");
    fs::create_dir_all(sys.join("backlight/acpi_video0")).unwrap();
    fs::write(sys.join("backlight/acpi_video0/max_brightness"), "100\n").unwrap();
    fs::write(sys.join("backlight/acpi_video0/brightness"), "50\n").unwrap();
    fs::write(sys.join("backlight/acpi_video0/type"), "firmware\n").unwrap();
    fs::create_dir_all(sys.join("backlight/apple-panel-bl")).unwrap();
    fs::write(sys.join("backlight/apple-panel-bl/max_brightness"), "512\n").unwrap();
    fs::write(sys.join("backlight/apple-panel-bl/brightness"), "256\n").unwrap();
    fs::write(sys.join("backlight/apple-panel-bl/type"), "raw\n").unwrap();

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
// Repair 11: Backlight discovery `type` priority (firmware > platform > raw)
// =========================================================================

#[test]
fn backlight_discovery_ranks_firmware_platform_raw_then_alphabetical() {
    let sys = unique_temp_dir("sysfs-type-rank");
    let bl = sys.join("backlight");

    let mk = |name: &str, kind: Option<&str>| {
        let d = bl.join(name);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("max_brightness"), "100\n").unwrap();
        fs::write(d.join("brightness"), "50\n").unwrap();
        if let Some(t) = kind {
            fs::write(d.join("type"), format!("{t}\n")).unwrap();
        }
    };

    mk("0_missing", None);
    mk("a_raw", Some("raw"));
    mk("b_raw", Some("raw"));
    mk("intel_backlight", Some("raw"));
    mk("acpi_video0", Some("platform"));
    mk("z_fw_panel", Some("firmware"));

    // 1. firmware beats platform and raw even when alphabetically last.
    assert_eq!(
        sysfs::discover_in(&sys, None, None).panel.unwrap().name,
        "z_fw_panel"
    );

    // 2. preferred_panel still wins over type ranking when present.
    assert_eq!(
        sysfs::discover_in(&sys, Some("intel_backlight"), None)
            .panel
            .unwrap()
            .name,
        "intel_backlight"
    );

    // 3. platform beats raw (even if platform is alphabetically after raw).
    fs::remove_dir_all(bl.join("z_fw_panel")).unwrap();
    assert_eq!(
        sysfs::discover_in(&sys, None, None).panel.unwrap().name,
        "acpi_video0"
    );

    // 4. Within raw tier, ties break alphabetically (`a_raw` < `b_raw` < `intel_backlight`),
    //    and `raw` still beats missing `type` (`0_missing`).
    fs::remove_dir_all(bl.join("acpi_video0")).unwrap();
    assert_eq!(
        sysfs::discover_in(&sys, None, None).panel.unwrap().name,
        "a_raw"
    );

    // 5. Only missing `type` left -> falls back cleanly.
    fs::remove_dir_all(bl.join("a_raw")).unwrap();
    fs::remove_dir_all(bl.join("b_raw")).unwrap();
    fs::remove_dir_all(bl.join("intel_backlight")).unwrap();
    assert_eq!(
        sysfs::discover_in(&sys, None, None).panel.unwrap().name,
        "0_missing"
    );

    let _ = fs::remove_dir_all(&sys);
}

// =========================================================================
// Repair 4: Display brightness minimum floor (never black screen!)
// =========================================================================

#[test]
fn display_brightness_minimum_floor_prevents_black_screen() {
    // 1. J313 profile (min_brightness_bps = 600): loading state.json with display_manual_bps = 0
    //    clamps to 600 bps, SetBrightness(Display, 0) clamps to 600, StepBrightness(Display, -10000)
    //    clamps to 600, while keyboard still reaches 0!
    let j313 = HardwareProfile::from_json_str(J313_PROFILE_JSON).unwrap();
    let zero_state = PersistedState::from_parts(
        Preferences {
            auto_brightness: false,
            keyboard_idle_timeout_sec: 30,
        },
        0,
        4_000,
    );
    let caps = HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(100),
        panel_max_brightness: Some(1000),
        panel_initial_raw: Some(500),
    };
    let mut eng_j313 = PowerEngine::new(j313, zero_state, caps, true, false, 0).unwrap();
    assert_eq!(eng_j313.snapshot().display.manual_bps, 600);
    assert_eq!(eng_j313.snapshot().display.effective_bps, 600);

    let (eff_set, _) = eng_j313.set_brightness(Target::Display, 0, 100);
    assert_eq!(eff_set, 600);
    assert_eq!(eng_j313.snapshot().display.manual_bps, 600);

    let (eff_step, _) = eng_j313.step_brightness(Target::Display, -10_000, 200);
    assert_eq!(eff_step, 600);

    // Keyboard MUST still reach 0.
    let (kbd_zero, _) = eng_j313.set_brightness(Target::Keyboard, 0, 300);
    assert_eq!(kbd_zero, 0);
    assert_eq!(eng_j313.snapshot().keyboard.manual_bps, 0);

    // 2. Generic fallback profile (min_brightness_bps = 500): clamps display to 500 bps.
    let generic = HardwareProfile::generic_fallback(
        Some("kbd_backlight".into()),
        Some("intel_backlight".into()),
    );
    let mut eng_gen = PowerEngine::new(generic, zero_state, caps, true, false, 0).unwrap();
    assert_eq!(eng_gen.snapshot().display.manual_bps, 500);
    assert_eq!(eng_gen.snapshot().display.effective_bps, 500);
    assert_eq!(eng_gen.set_brightness(Target::Display, 0, 100).0, 500);
    assert_eq!(eng_gen.step_brightness(Target::Display, -10_000, 200).0, 500);
    assert_eq!(eng_gen.set_brightness(Target::Keyboard, 0, 300).0, 0);

    // 3. Profile with NO [display] section still enforces generic 500 bps floor.
    let mut no_disp_cfg = HardwareProfile::generic_fallback(
        Some("kbd_backlight".into()),
        Some("intel_backlight".into()),
    );
    no_disp_cfg.display = None;
    let mut eng_nodisp = PowerEngine::new(no_disp_cfg, zero_state, caps, true, false, 0).unwrap();
    assert_eq!(eng_nodisp.snapshot().display.effective_bps, 500);
    assert_eq!(eng_nodisp.set_brightness(Target::Display, 0, 100).0, 500);
}

// =========================================================================
// Repair 10: Startup with auto_brightness == true holds initial sysfs level
// =========================================================================

#[test]
fn startup_auto_brightness_holds_initial_sysfs_until_als_or_timeout() {
    let profile = HardwareProfile::from_json_str(J313_PROFILE_JSON).unwrap();
    let persisted = PersistedState::from_parts(
        Preferences {
            auto_brightness: true,
            keyboard_idle_timeout_sec: 30,
        },
        3_000,
        4_000,
    );
    let caps = HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(bps_to_raw(4_000, 255)),
        panel_max_brightness: Some(1_000),
        panel_initial_raw: Some(800), // 8000 bps initial sysfs
    };

    // Case A: ALS arrives at 500 ms -> fades directly from 8000 bps to ALS target (never 3000!).
    let mut eng_als = PowerEngine::new(profile.clone(), persisted, caps, true, false, 0).unwrap();
    let startup_writes = eng_als.flush_writes(0);
    assert!(
        startup_writes.iter().all(|w| w.subsystem != "backlight"),
        "must emit ZERO display writes at startup when auto_brightness == true: {startup_writes:?}"
    );
    assert_eq!(eng_als.snapshot().display.effective_bps, 8_000);
    assert_eq!(eng_als.snapshot().display.manual_bps, 3_000);
    assert_eq!(eng_als.initial_als_deadline_ms(), Some(3_000));

    // At 500 ms, 100 lux arrives -> display curve target is 5200 bps over 800 ms fade.
    let _ = eng_als.on_als_lux_mlux(100_000, 500);
    assert_eq!(eng_als.initial_als_deadline_ms(), None);
    // Mid-fade at 500 + 400 = 900 ms -> half-way between 8000 and 5200 == 6600 bps (never 3000!).
    let _ = eng_als.flush_writes(900);
    assert_eq!(eng_als.snapshot().display.effective_bps, 6_600);
    // End of fade at 1300 ms -> 5200 bps.
    let _ = eng_als.flush_writes(1_300);
    assert_eq!(eng_als.snapshot().display.effective_bps, 5_200);

    // Case B: on_als_no_data arrives -> fades smoothly from 8000 bps to display_manual_bps = 3000.
    let mut eng_nodata =
        PowerEngine::new(profile.clone(), persisted, caps, true, false, 0).unwrap();
    assert!(
        eng_nodata
            .flush_writes(0)
            .iter()
            .all(|w| w.subsystem != "backlight")
    );
    let _ = eng_nodata.on_als_no_data(500);
    assert_eq!(eng_nodata.initial_als_deadline_ms(), None);
    // Mid-fade at 900 ms -> half-way between 8000 and 3000 == 5500 bps.
    let _ = eng_nodata.flush_writes(900);
    assert_eq!(eng_nodata.snapshot().display.effective_bps, 5_500);
    // End of fade at 1300 ms -> 3000 bps.
    let _ = eng_nodata.flush_writes(1_300);
    assert_eq!(eng_nodata.snapshot().display.effective_bps, 3_000);

    // Case C: 3 s startup timeout fires -> transitions smoothly to display_manual_bps = 3000.
    let mut eng_to = PowerEngine::new(profile, persisted, caps, true, false, 0).unwrap();
    let _ = eng_to.on_initial_als_timeout(3_000);
    assert_eq!(eng_to.initial_als_deadline_ms(), None);
    let _ = eng_to.flush_writes(3_800);
    assert_eq!(eng_to.snapshot().display.effective_bps, 3_000);
}

// =========================================================================
// 4 & Repair 6: State persistence + unreadable state.json recovery
// =========================================================================

#[test]
fn state_persistence_strict_load_save_unreadable_recovery_and_error_semantics() {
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

    // Repair 6: Corrupt JSON -> moved to state.json.unreadable, starts cleanly with default.
    fs::write(dir.join(STATE_FILE), b"{corrupt").unwrap();
    let rec1 = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(rec1.current(), default);
    assert!(!dir.join(STATE_FILE).exists());
    assert_eq!(fs::read(dir.join(STATE_UNREADABLE_FILE)).unwrap(), b"{corrupt");

    // Oversized (> 4 KiB) -> moved to state.json.unreadable (replacing prior), starts with default.
    fs::write(dir.join(STATE_FILE), vec![b'x'; STATE_MAX + 1]).unwrap();
    let rec2 = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(rec2.current(), default);
    assert!(!dir.join(STATE_FILE).exists());
    assert_eq!(fs::metadata(dir.join(STATE_UNREADABLE_FILE)).unwrap().len(), (STATE_MAX + 1) as u64);

    // Unknown schema version -> moved to state.json.unreadable, starts cleanly with default.
    let bad_ver = br#"{"version":99,"auto_brightness":true,"keyboard_idle_timeout_sec":30,"display_manual_bps":5000,"keyboard_manual_bps":4000}"#;
    fs::write(dir.join(STATE_FILE), bad_ver).unwrap();
    let rec3 = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(rec3.current(), default);
    assert!(!dir.join(STATE_FILE).exists());
    assert_eq!(fs::read(dir.join(STATE_UNREADABLE_FILE)).unwrap(), bad_ver);

    // Symlinked state.json -> symlink itself moved to state.json.unreadable (target untouched!),
    // starts cleanly with default.
    let target = dir.join("other.json");
    fs::write(&target, serde_json::to_vec(&updated).unwrap()).unwrap();
    symlink(&target, dir.join(STATE_FILE)).unwrap();
    let rec4 = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(rec4.current(), default);
    assert!(fs::symlink_metadata(dir.join(STATE_FILE)).is_err());
    assert!(
        fs::symlink_metadata(dir.join(STATE_UNREADABLE_FILE))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(target.exists(), "symlink target must never be deleted");

    // NotSaved keeps prior in-memory state untouched.
    fn fail_not_saved(_: &Path, _: &str, _: &[u8], _: usize) -> Result<(), SaveError> {
        Err(SaveError::NotSaved(io::Error::other("disk full")))
    }
    let mut store_ns = StateStore::with_save_fn(dir.clone(), default, fail_not_saved);
    assert!(matches!(store_ns.commit(updated), Err(CommitError::NotSaved(_))));
    assert_eq!(store_ns.current(), default, "NotSaved must keep prior memory");
    assert!(!store_ns.is_broken());

    // Unsure marks store permanently broken so no further saves ever run.
    static SAVE_CALLS: AtomicUsize = AtomicUsize::new(0);
    fn fail_unsure(_: &Path, _: &str, _: &[u8], _: usize) -> Result<(), SaveError> {
        SAVE_CALLS.fetch_add(1, Ordering::SeqCst);
        Err(SaveError::Unsure(io::Error::other("dir fsync failed")))
    }
    let mut store_un = StateStore::with_save_fn(dir.clone(), default, fail_unsure);
    assert!(matches!(store_un.commit(updated), Err(CommitError::Unsure(_))));
    assert!(store_un.is_broken());
    assert_eq!(store_un.current(), default);
    assert!(matches!(store_un.commit(updated), Err(CommitError::Unsure(_))));
    assert_eq!(SAVE_CALLS.load(Ordering::SeqCst), 1, "no save after Unsure");

    let _ = fs::remove_dir_all(&dir);
}

// =========================================================================
// Repair 3: Debounced non-blocking brightness saves (3 s injected save!)
// =========================================================================

#[tokio::test]
async fn debounced_nonblocking_brightness_saves_with_3s_save_fn() {
    static SLOW_SAVE_CALLS: AtomicUsize = AtomicUsize::new(0);
    static LAST_WRITTEN_DISPLAY_BPS: AtomicUsize = AtomicUsize::new(0);
    static LAST_WRITTEN_AUTO: AtomicBool = AtomicBool::new(true);

    fn slow_save_3s(dir: &Path, name: &str, data: &[u8], max: usize) -> Result<(), SaveError> {
        SLOW_SAVE_CALLS.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(Duration::from_secs(3));
        if let Ok(parsed) = parse_state(data) {
            LAST_WRITTEN_DISPLAY_BPS.store(usize::from(parsed.display_manual_bps), Ordering::SeqCst);
            LAST_WRITTEN_AUTO.store(parsed.auto_brightness, Ordering::SeqCst);
        }
        rouge_peer::state::save(dir, name, data, max)
    }

    let dir = unique_temp_dir("debounce-3s");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let mut engine = j313_engine(true, false);
    let mut saver = StateStore::with_save_fn(dir.clone(), init, slow_save_3s).into_debounced();
    assert_eq!(SAVE_DEBOUNCE, Duration::from_secs(1));

    // Fire 20 rapid StepBrightness / SetBrightness updates -> ALL 20 must take
    // effect and reply immediately (well under 500 ms total, NOT 60 s!).
    let t0 = Instant::now();
    for step in 1..=20u16 {
        let (eff, _) = if step % 2 == 0 {
            engine.step_brightness(Target::Display, 100, u64::from(step) * 10)
        } else {
            engine.set_brightness(Target::Display, 5_000 + step * 100, u64::from(step) * 10)
        };
        assert_eq!(eff, 5_000 + step * 100);
        saver.schedule_brightness(engine.persisted_state());
    }
    let burst_elapsed = t0.elapsed();
    assert!(
        burst_elapsed < Duration::from_millis(500),
        "20 rapid brightness calls must reply immediately (< 500 ms), took {burst_elapsed:?}"
    );
    assert_eq!(
        SLOW_SAVE_CALLS.load(Ordering::SeqCst),
        0,
        "no disk save before 1 s debounce elapses"
    );

    // Wait for the 1 s debounce deadline, then start background save (non-blocking!).
    let dl = saver.debounce_deadline().expect("debounce armed");
    tokio::time::sleep_until(dl).await;
    saver.start_save_if_due();
    assert!(saver.has_in_flight());

    // While the 3 s background save is in flight, send one more brightness update
    // AND verify it still takes effect immediately, then SetPreferences serializes
    // cleanly after the in-flight save so disk never moves backward!
    let t_mid = Instant::now();
    let (eff21, _) = engine.set_brightness(Target::Display, 8_200, 1_500);
    assert_eq!(eff21, 8_200);
    saver.schedule_brightness(engine.persisted_state());
    assert!(t_mid.elapsed() < Duration::from_millis(100));

    // Wait for first in-flight save to complete; it should auto-save once more or
    // allow SetPreferences to serialize cleanly.
    let mut pref_candidate = engine.persisted_state();
    pref_candidate.auto_brightness = false;
    saver.commit_preferences(pref_candidate).await.unwrap();

    let calls = SLOW_SAVE_CALLS.load(Ordering::SeqCst);
    assert!(
        (1..=2).contains(&calls),
        "expected 1 or 2 serialized saves total (debounced brightness + serialized prefs), got {calls}"
    );
    assert_eq!(LAST_WRITTEN_DISPLAY_BPS.load(Ordering::SeqCst), 8_200);
    assert!(!LAST_WRITTEN_AUTO.load(Ordering::SeqCst));
    assert_eq!(saver.last_saved(), pref_candidate);

    // Verify flush_on_shutdown flushes any remaining dirty brightness state cleanly.
    let (eff22, _) = engine.set_brightness(Target::Display, 9_100, 9_000);
    assert_eq!(eff22, 9_100);
    saver.schedule_brightness(engine.persisted_state());
    // Fast saver for shutdown flush check:
    let mut fast_saver = StateStore::load_or_init(dir.clone(), init)
        .unwrap()
        .into_debounced();
    fast_saver.schedule_brightness(engine.persisted_state());
    fast_saver.flush_on_shutdown().await.unwrap();
    let reloaded = StateStore::load_or_init(dir.clone(), init).unwrap();
    assert_eq!(reloaded.current().display_manual_bps, 9_100);

    let _ = fs::remove_dir_all(&dir);
}

// =========================================================================
// 5. Varlink strict parsing, oversized refusal, Subscribe coalescing,
//    Repair 5 (disconnect detection + 8-subscriber cap), & live rouge_peer
// =========================================================================

#[test]
fn varlink_strict_parsing_and_rejection() {
    assert_eq!(varlink::MAX_SUBSCRIBERS, 8);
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
async fn subscriber_disconnect_releases_slots_and_caps_at_8() {
    let dir = unique_temp_dir("varlink-sub-cap");
    let sock_path = dir.join("rouge-power").join("power");
    let listener = bind_socket(&sock_path).expect("bind socket");

    let initial_snap = j313_engine(true, false).snapshot();
    let (_state_tx, state_rx) = watch::channel(initial_snap);
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<IncomingCommand>(32);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let my_uid = rustix::process::geteuid().as_raw();
    spawn_varlink_server(listener, my_uid, cmd_tx, state_rx, shutdown_rx);

    let handler = tokio::spawn(async move {
        while let Some(cmd) = cmd_rx.recv().await {
            match cmd.request {
                VarlinkRequest::GetState => {
                    let _ = cmd.reply_tx.send(state_reply_json(initial_snap, false));
                }
                VarlinkRequest::SetBrightness { level_bps, .. } => {
                    let _ = cmd.reply_tx.send(effective_reply_json(level_bps));
                }
                _ => {}
            }
        }
    });

    // Run inside user-<uid>.slice so real rouge_peer::caller + Slots::new(16, 32)
    // + Semaphore::new(8) are all exercised live!
    let py = r#"
import socket, sys, time

sock_path = sys.argv[1]

def recv_frame(s):
    buf = b""
    while True:
        chunk = s.recv(4096)
        if not chunk:
            raise RuntimeError(f"unexpected EOF; partial={buf!r}")
        buf += chunk
        if b"\0" in buf:
            return buf.split(b"\0", 1)[0].decode()

def connect():
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(3.0)
    s.connect(sock_path)
    return s

# 1. Connect 20 subscribers that subscribe & disconnect WITHOUT any state change!
for i in range(20):
    s = connect()
    s.sendall(b'{"method":"com.rougeos.Power.Subscribe","more":true}\0')
    frame = recv_frame(s)
    assert '"continues":true' in frame, f"sub {i} bad frame: {frame}"
    s.close()

# Give server a tiny moment to process final EOFs.
time.sleep(0.05)

# Verify SetBrightness and GetState both succeed promptly (ZERO leaked Slots/permits).
s = connect()
s.sendall(b'{"method":"com.rougeos.Power.SetBrightness","parameters":{"target":"display","level_bps":6500}}\0')
rep = recv_frame(s)
assert '"effective_bps":6500' in rep, f"SetBrightness failed after 20 sub disconnects: {rep}"
s.close()

# 2. Hold 8 concurrent active subscribers -> 9th must get TooManySubscribers,
#    while a normal SetBrightness / GetState still succeeds!
subs = []
for i in range(8):
    s = connect()
    s.sendall(b'{"method":"com.rougeos.Power.Subscribe","more":true}\0')
    frame = recv_frame(s)
    assert '"continues":true' in frame, f"active sub {i} bad frame: {frame}"
    subs.append(s)

s9 = connect()
s9.sendall(b'{"method":"com.rougeos.Power.Subscribe","more":true}\0')
rep9 = recv_frame(s9)
assert 'com.rougeos.Power.TooManySubscribers' in rep9, f"9th sub expected TooManySubscribers, got: {rep9}"
s9.close()

sg = connect()
sg.sendall(b'{"method":"com.rougeos.Power.GetState","parameters":{}}\0')
repg = recv_frame(sg)
assert '"effective_bps":5000' in repg, f"GetState failed while 8 subs active: {repg}"
sg.close()

for s in subs:
    s.close()
print("OK")
"#;

    let out = tokio::process::Command::new("systemd-run")
        .args([
            "--user",
            "--scope",
            "--quiet",
            "--",
            "python3",
            "-c",
            py,
            sock_path.to_str().unwrap(),
        ])
        .output()
        .await
        .expect("run subscriber cap/disconnect probe");
    assert!(
        out.status.success(),
        "subscriber disconnect/cap probe failed: stdout={}, stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let _ = shutdown_tx.send(true);
    handler.abort();
    remove_socket(&sock_path);
    let _ = fs::remove_dir_all(&dir);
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

    let mut refused_client = UnixStream::connect(&refuse_sock)
        .await
        .expect("connect refused");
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
// 6 & Repair 8: Mock logind + narrowed is_inactive_session_error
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
        self.calls
            .push((subsystem.to_string(), name.to_string(), raw));
        match &self.fail_with {
            Some(err) => Err(err.clone()),
            None => Ok(()),
        }
    }
}

#[tokio::test]
async fn mock_logind_inactive_session_zero_retry_and_narrow_error_classification() {
    // 1. Repair 8: AccessDenied("not authorized by polkit") is NOT an inactive
    //    session error; returns WriteOutcome::Failed and does NOT wedge writes!
    let polkit_denied = zbus::Error::MethodError(
        zbus::names::OwnedErrorName::try_from("org.freedesktop.DBus.Error.AccessDenied").unwrap(),
        Some("not authorized by polkit".into()),
        zbus::message::Message::method_call("/", "Ping")
            .unwrap()
            .build(&())
            .unwrap(),
    );
    assert!(!is_inactive_session_error(&polkit_denied));
    assert!(matches!(
        classify_set_brightness_error(&polkit_denied, Some(true)),
        BrightnessError::Other(_)
    ));
    assert!(matches!(
        classify_set_brightness_error(&polkit_denied, Some(false)),
        BrightnessError::SessionInactive(_)
    ));

    let mut polkit_writer = LogindWriter::new(
        MockLogindSink {
            calls: Vec::new(),
            fail_with: Some(classify_set_brightness_error(&polkit_denied, Some(true))),
        },
        true,
    );
    let w_probe = BrightnessWrite {
        subsystem: "backlight",
        device_name: "apple-panel-bl".into(),
        raw_brightness: 256,
    };
    assert!(matches!(
        polkit_writer.write(&w_probe).await,
        WriteOutcome::Failed(_)
    ));
    assert!(
        polkit_writer.is_active(),
        "polkit denial must NOT mark session inactive"
    );
    // Clear the transient error -> next SetBrightness MUST still write!
    polkit_writer.sink_mut().fail_with = None;
    assert_eq!(polkit_writer.write(&w_probe).await, WriteOutcome::Written);
    assert_eq!(polkit_writer.sink().calls.len(), 2);

    // 2. AccessDenied("Session is not in foreground, refusing.") DOES enter
    //    inactive cleanly with zero retries and zero per-call log spam.
    let fg_denied = zbus::Error::MethodError(
        zbus::names::OwnedErrorName::try_from("org.freedesktop.DBus.Error.AccessDenied").unwrap(),
        Some("Session is not in foreground, refusing.".into()),
        zbus::message::Message::method_call("/", "Ping")
            .unwrap()
            .build(&())
            .unwrap(),
    );
    assert!(is_inactive_session_error(&fg_denied));
    let not_active_msg = zbus::Error::MethodError(
        zbus::names::OwnedErrorName::try_from("org.freedesktop.DBus.Error.Failed").unwrap(),
        Some("Session is not active".into()),
        zbus::message::Message::method_call("/", "Ping")
            .unwrap()
            .build(&())
            .unwrap(),
    );
    assert!(is_inactive_session_error(&not_active_msg));

    let sink = MockLogindSink {
        calls: Vec::new(),
        fail_with: Some(classify_set_brightness_error(&fg_denied, None)),
    };
    let mut writer = LogindWriter::new(sink, true);
    let mut engine = j313_engine(true, false);

    let (_, writes1) = engine.set_brightness(Target::Display, 8_000, 100);
    assert_eq!(writes1.len(), 1);

    let outcome1 = writer.write(&writes1[0]).await;
    assert_eq!(outcome1, WriteOutcome::EnteredInactive);
    engine.on_inactive_session_race(100);
    assert!(!writer.is_active());
    assert_eq!(writer.sink().calls.len(), 1, "zero retries on SessionInactive");
    assert_eq!(writer.log_lines(), 1, "logged once on transition");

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
// Repair 2: D-Bus signal sender verification (unit + live private bus)
// =========================================================================

#[tokio::test]
async fn dbus_signal_sender_verification_rejects_broadcast_and_unicast_spoofs() {
    // 1. Unit tests for sender-match helper.
    let owner = OwnedUniqueName::try_from(":1.42").unwrap();
    assert!(sender_matches_owner(Some(":1.42"), Some(&owner)));
    assert!(!sender_matches_owner(Some(":1.99"), Some(&owner)));
    assert!(!sender_matches_owner(None, Some(&owner)));
    assert!(!sender_matches_owner(Some(":1.42"), None));

    // 2. Live private dbus-broker bus with real legit owner + real spoofer peer!
    let bus = PrivateDbus::start("dbus-sender").await;

    struct MockLogindManager;
    #[zbus::interface(name = "org.freedesktop.login1.Manager")]
    impl MockLogindManager {
        fn get_session(&self, _id: &str) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31")
                .unwrap()
        }
        fn get_session_by_pid(&self, _pid: u32) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31")
                .unwrap()
        }
        #[zbus(property)]
        fn lid_closed(&self) -> bool {
            false
        }
    }

    struct MockLogindSession;
    #[zbus::interface(name = "org.freedesktop.login1.Session")]
    impl MockLogindSession {
        fn set_brightness(&self, _sub: &str, _name: &str, _raw: u32) {}
        #[zbus(property)]
        fn active(&self) -> bool {
            true
        }
    }

    struct MockSensorProxy;
    #[zbus::interface(name = "net.hadess.SensorProxy")]
    impl MockSensorProxy {
        fn claim_light(&self) {}
        fn release_light(&self) {}
        #[zbus(property)]
        fn has_ambient_light(&self) -> bool {
            true
        }
        #[zbus(property)]
        fn light_level_unit(&self) -> String {
            "lux".to_string()
        }
        #[zbus(property)]
        fn light_level(&self) -> f64 {
            10.0
        }
    }

    let legit_owner = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .name("org.freedesktop.login1")
        .unwrap()
        .name("net.hadess.SensorProxy")
        .unwrap()
        .serve_at("/org/freedesktop/login1", MockLogindManager)
        .unwrap()
        .serve_at("/org/freedesktop/login1/session/_31", MockLogindSession)
        .unwrap()
        .serve_at("/net/hadess/SensorProxy", MockSensorProxy)
        .unwrap()
        .build()
        .await
        .expect("legit owner conn");

    // Connect our real logind & sensor clients to the private bus.
    let logind_conn = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .build()
        .await
        .expect("logind client conn");
    let logind_unique = logind_conn.unique_name().unwrap().to_string();
    let mut logind = connect_logind_with_conn(logind_conn)
        .await
        .expect("connect_logind_with_conn");
    assert!(logind.initial_active);
    assert!(!logind.initial_lid_closed);

    let sensor_conn = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .build()
        .await
        .expect("sensor client conn");
    let sensor_unique = sensor_conn.unique_name().unwrap().to_string();
    let sensor_transport = ZbusSensorTransport::connect_with_conn(sensor_conn)
        .await
        .expect("ZbusSensorTransport::connect_with_conn");
    let (sensor_tx, mut sensor_rx) = mpsc::channel(16);
    let (shut_tx, shut_rx) = watch::channel(false);
    let sensor_task = tokio::spawn(run_sensor_with_transport(
        sensor_transport,
        sensor_tx,
        shut_rx,
    ));
    // Initial reading from legit owner (10.0 lux == 10_000 mlux).
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), sensor_rx.recv())
            .await
            .unwrap(),
        Some(SensorEvent::LuxMlux(10_000))
    );

    // Spoofer connection (different unique bus name, owns neither service).
    let spoofer = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .build()
        .await
        .expect("spoofer conn");
    let empty: Vec<&str> = Vec::new();

    // Send BOTH broadcast AND direct-to-unique-name unicast spoofed signals!
    for dest in [None, Some(logind_unique.as_str())] {
        let mut lid_map: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
        lid_map.insert("LidClosed", zbus::zvariant::Value::Bool(true));
        spoofer
            .emit_signal(
                dest,
                "/org/freedesktop/login1",
                "org.freedesktop.DBus.Properties",
                "PropertiesChanged",
                &("org.freedesktop.login1.Manager", lid_map, &empty),
            )
            .await
            .unwrap();

        let mut act_map: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
        act_map.insert("Active", zbus::zvariant::Value::Bool(false));
        spoofer
            .emit_signal(
                dest,
                "/org/freedesktop/login1/session/_31",
                "org.freedesktop.DBus.Properties",
                "PropertiesChanged",
                &("org.freedesktop.login1.Session", act_map, &empty),
            )
            .await
            .unwrap();
    }

    for dest in [None, Some(sensor_unique.as_str())] {
        let mut als_map: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
        als_map.insert("LightLevel", zbus::zvariant::Value::F64(999.0));
        spoofer
            .emit_signal(
                dest,
                "/net/hadess/SensorProxy",
                "org.freedesktop.DBus.Properties",
                "PropertiesChanged",
                &("net.hadess.SensorProxy", als_map, &empty),
            )
            .await
            .unwrap();
    }

    // Assert ZERO spoofed events are accepted!
    assert!(
        tokio::time::timeout(Duration::from_millis(250), logind.events_rx.recv())
            .await
            .is_err(),
        "spoofed logind PropertiesChanged must be ignored"
    );
    assert!(
        tokio::time::timeout(Duration::from_millis(250), sensor_rx.recv())
            .await
            .is_err(),
        "spoofed SensorProxy PropertiesChanged must be ignored"
    );

    // Now emit REAL signals from `legit_owner` -> ALL MUST be received!
    let mut real_lid: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
    real_lid.insert("LidClosed", zbus::zvariant::Value::Bool(true));
    legit_owner
        .emit_signal(
            Option::<&str>::None,
            "/org/freedesktop/login1",
            "org.freedesktop.DBus.Properties",
            "PropertiesChanged",
            &("org.freedesktop.login1.Manager", real_lid, &empty),
        )
        .await
        .unwrap();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), logind.events_rx.recv())
            .await
            .unwrap(),
        Some(LogindEvent::LidClosed(true))
    );

    let mut real_act: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
    real_act.insert("Active", zbus::zvariant::Value::Bool(false));
    legit_owner
        .emit_signal(
            Option::<&str>::None,
            "/org/freedesktop/login1/session/_31",
            "org.freedesktop.DBus.Properties",
            "PropertiesChanged",
            &("org.freedesktop.login1.Session", real_act, &empty),
        )
        .await
        .unwrap();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), logind.events_rx.recv())
            .await
            .unwrap(),
        Some(LogindEvent::SessionActive(false))
    );

    let mut real_als: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
    real_als.insert("LightLevel", zbus::zvariant::Value::F64(42.0));
    legit_owner
        .emit_signal(
            Option::<&str>::None,
            "/net/hadess/SensorProxy",
            "org.freedesktop.DBus.Properties",
            "PropertiesChanged",
            &("net.hadess.SensorProxy", real_als, &empty),
        )
        .await
        .unwrap();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), sensor_rx.recv())
            .await
            .unwrap(),
        Some(SensorEvent::LuxMlux(42_000))
    );

    let _ = shut_tx.send(true);
    let _ = sensor_task.await;
    drop(spoofer);
    drop(legit_owner);
    bus.stop().await;
}

// =========================================================================
// 7 & Repair 7: SensorProxy tests + restart recovery on NameOwnerChanged
// =========================================================================

#[derive(Clone, Default)]
struct SensorStats {
    claim_calls: Arc<AtomicUsize>,
    release_calls: Arc<AtomicUsize>,
    has_als_calls: Arc<AtomicUsize>,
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
        self.stats.has_als_calls.fetch_add(1, Ordering::SeqCst);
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
    let (shut_tx, shut_rx) = watch::channel(false);

    let task = tokio::spawn(run_sensor_with_transport(mock, ev_tx, shut_rx));

    assert_eq!(ev_rx.recv().await, Some(SensorEvent::Unavailable));
    assert_eq!(
        stats.claim_calls.load(Ordering::SeqCst),
        0,
        "must never call ClaimLight when HasAmbientLight == false"
    );
    assert_eq!(stats.release_calls.load(Ordering::SeqCst), 0);
    let _ = shut_tx.send(true);
    task.await.unwrap();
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
    let (shut_tx, shut_rx) = watch::channel(false);

    let start = tokio::time::Instant::now();
    let task = tokio::spawn(run_sensor_with_transport(mock, ev_tx, shut_rx));

    assert_eq!(ev_rx.recv().await, Some(SensorEvent::NoData));
    let elapsed = start.elapsed();
    assert_eq!(elapsed, CLAIM_TIMEOUT);
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        stats.release_calls.load(Ordering::SeqCst),
        1,
        "must call ReleaseLight immediately on 3 s timeout"
    );
    let _ = shut_tx.send(true);
    task.await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn mock_sensor_no_initial_reading_times_out_at_3s_and_releases_light() {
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
    let (shut_tx, shut_rx) = watch::channel(false);

    let start = tokio::time::Instant::now();
    let task = tokio::spawn(run_sensor_with_transport(mock, ev_tx, shut_rx));

    assert_eq!(ev_rx.recv().await, Some(SensorEvent::NoData));
    assert_eq!(start.elapsed(), CLAIM_TIMEOUT);
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        stats.release_calls.load(Ordering::SeqCst),
        1,
        "must call ReleaseLight immediately on 3 s no-data timeout"
    );
    let _ = shut_tx.send(true);
    task.await.unwrap();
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

#[tokio::test]
async fn sensor_proxy_restart_recovery_reclaims_and_streams_lux() {
    // 1. Mock transport recovery: owner drops -> Unavailable (task stays alive!),
    //    then ServiceAppeared -> re-reads HasAmbientLight, re-claims, streams lux.
    let (sig_tx, sig_rx) = mpsc::channel(8);
    let stats = SensorStats::default();
    let mock = MockSensor {
        has_als: true,
        claim_hangs: false,
        initial_props: LightProperties {
            has_ambient_light: true,
            unit: "lux".into(),
            level: Some(15.0),
        },
        signals: sig_rx,
        stats: stats.clone(),
    };
    let (ev_tx, mut ev_rx) = mpsc::channel(16);
    let (shut_tx, shut_rx) = watch::channel(false);
    let task = tokio::spawn(run_sensor_with_transport(mock, ev_tx, shut_rx));

    assert_eq!(ev_rx.recv().await, Some(SensorEvent::LuxMlux(15_000)));
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 1);

    // Owner disappears -> emits Unavailable and STAYS ALIVE!
    sig_tx.send(ProxySignal::ServiceLost).await.unwrap();
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::Unavailable));
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(!task.is_finished(), "sensor task must stay alive on ServiceLost");

    // New owner appears -> automatically re-reads HasAmbientLight & re-claims!
    sig_tx.send(ProxySignal::ServiceAppeared).await.unwrap();
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::LuxMlux(15_000)));
    assert_eq!(stats.has_als_calls.load(Ordering::SeqCst), 2);
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 2);

    // New readings stream cleanly after restart!
    sig_tx
        .send(ProxySignal::PropertiesChanged {
            has_ambient_light: None,
            unit: None,
            level: Some(77.5),
        })
        .await
        .unwrap();
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::LuxMlux(77_500)));

    let _ = shut_tx.send(true);
    task.await.unwrap();

    // 2. Live private dbus-broker restart recovery with TWO distinct unique owners!
    let bus = PrivateDbus::start("sensor-restart").await;

    struct LiveSensor {
        initial_lux: f64,
        claims: Arc<AtomicUsize>,
    }
    #[zbus::interface(name = "net.hadess.SensorProxy")]
    impl LiveSensor {
        fn claim_light(&self) {
            self.claims.fetch_add(1, Ordering::SeqCst);
        }
        fn release_light(&self) {}
        #[zbus(property)]
        fn has_ambient_light(&self) -> bool {
            true
        }
        #[zbus(property)]
        fn light_level_unit(&self) -> String {
            "lux".to_string()
        }
        #[zbus(property)]
        fn light_level(&self) -> f64 {
            self.initial_lux
        }
    }

    let claims1 = Arc::new(AtomicUsize::new(0));
    let owner1 = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .name("net.hadess.SensorProxy")
        .unwrap()
        .serve_at(
            "/net/hadess/SensorProxy",
            LiveSensor {
                initial_lux: 12.0,
                claims: claims1.clone(),
            },
        )
        .unwrap()
        .build()
        .await
        .unwrap();

    let client_conn = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .build()
        .await
        .unwrap();
    let transport = ZbusSensorTransport::connect_with_conn(client_conn)
        .await
        .unwrap();
    let (live_tx, mut live_rx) = mpsc::channel(16);
    let (live_shut_tx, live_shut_rx) = watch::channel(false);
    let live_task = tokio::spawn(run_sensor_with_transport(transport, live_tx, live_shut_rx));

    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), live_rx.recv())
            .await
            .unwrap(),
        Some(SensorEvent::LuxMlux(12_000))
    );
    assert_eq!(claims1.load(Ordering::SeqCst), 1);

    // Kill first SensorProxy owner (simulates iio-sensor-proxy crash/restart).
    drop(owner1);
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), live_rx.recv())
            .await
            .unwrap(),
        Some(SensorEvent::Unavailable)
    );

    // Start second SensorProxy owner with a NEW unique bus name!
    let claims2 = Arc::new(AtomicUsize::new(0));
    let owner2 = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .name("net.hadess.SensorProxy")
        .unwrap()
        .serve_at(
            "/net/hadess/SensorProxy",
            LiveSensor {
                initial_lux: 64.0,
                claims: claims2.clone(),
            },
        )
        .unwrap()
        .build()
        .await
        .unwrap();

    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), live_rx.recv())
            .await
            .unwrap(),
        Some(SensorEvent::LuxMlux(64_000))
    );
    assert_eq!(claims2.load(Ordering::SeqCst), 1);

    // Emit a signal from the NEW owner -> accepted because owner tracking updated!
    let mut changed: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
    changed.insert("LightLevel", zbus::zvariant::Value::F64(88.0));
    let empty: Vec<&str> = Vec::new();
    owner2
        .emit_signal(
            Option::<&str>::None,
            "/net/hadess/SensorProxy",
            "org.freedesktop.DBus.Properties",
            "PropertiesChanged",
            &("net.hadess.SensorProxy", changed, &empty),
        )
        .await
        .unwrap();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), live_rx.recv())
            .await
            .unwrap(),
        Some(SensorEvent::LuxMlux(88_000))
    );

    let _ = live_shut_tx.send(true);
    let _ = live_task.await;
    drop(owner2);
    bus.stop().await;
}

// =========================================================================
// Repair 9: Wayland idle timeout change while dark emits Resumed
// =========================================================================

#[test]
fn wayland_idle_recreate_emits_resumed_and_restores_keyboard() {
    #[derive(Default)]
    struct MockIdleBackend {
        next_id: u32,
        created_ms: Vec<(u32, u32)>,
        destroyed: Vec<u32>,
    }
    impl IdleNotifierBackend for MockIdleBackend {
        type Handle = u32;
        fn destroy(&mut self, handle: u32) {
            self.destroyed.push(handle);
        }
        fn create(&mut self, timeout_ms: u32) -> u32 {
            self.next_id += 1;
            self.created_ms.push((self.next_id, timeout_ms));
            self.next_id
        }
    }

    let mut backend = MockIdleBackend::default();
    let mut active = Some(backend.create(30_000));
    let (ev_tx, mut ev_rx) = mpsc::channel(8);

    // Keyboard dims to 0 on idle.
    let mut engine = j313_engine(true, false);
    let _ = engine.set_keyboard_idle(true, 1_000);
    let _ = engine.flush_writes(3_000);
    assert!(engine.snapshot().keyboard.dimmed);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);

    // Changing idle timeout from 30 s to 60 s destroys old notification,
    // creates new 60_000 ms notification, and emits Resumed!
    update_idle_notification(&mut backend, &mut active, 60, &ev_tx);
    assert_eq!(backend.destroyed, vec![1]);
    assert_eq!(active, Some(2));
    assert_eq!(backend.created_ms, vec![(1, 30_000), (2, 60_000)]);
    assert_eq!(ev_rx.try_recv().unwrap(), WaylandIdleEvent::Resumed);

    // Delivering that Resumed event restores keyboard brightness!
    let _ = engine.set_keyboard_idle(false, 4_000);
    let _ = engine.flush_writes(5_000);
    assert!(!engine.snapshot().keyboard.dimmed);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 4_000);

    // Re-idle, then disable idle timeout (60 s -> 0 s) -> destroys old, emits Resumed.
    let _ = engine.set_keyboard_idle(true, 6_000);
    let _ = engine.flush_writes(8_000);
    assert!(engine.snapshot().keyboard.dimmed);
    update_idle_notification(&mut backend, &mut active, 0, &ev_tx);
    assert_eq!(backend.destroyed, vec![1, 2]);
    assert_eq!(active, None);
    assert_eq!(ev_rx.try_recv().unwrap(), WaylandIdleEvent::Resumed);
    let _ = engine.set_keyboard_idle(false, 9_000);
    let _ = engine.flush_writes(10_000);
    assert!(!engine.snapshot().keyboard.dimmed);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 4_000);
}

// =========================================================================
// Repair 1: Real binary 5 s CPU-time test (no bus AND with mock logind bus)
// =========================================================================

#[tokio::test]
async fn real_binary_zero_busy_spin_under_50ms_cpu_in_5s() {
    // Sub-case A: NO sensor, NO Wayland, NO logind (DBUS_SYSTEM_BUS_ADDRESS invalid).
    let dir_a = unique_temp_dir("bin-cpu-nobus");
    let state_a = dir_a.join("state");
    let run_a = dir_a.join("run");
    fs::create_dir_all(&state_a).unwrap();
    fs::create_dir_all(&run_a).unwrap();

    let mut child_a = std::process::Command::new(env!("CARGO_BIN_EXE_rouge-power"))
        .env("XDG_STATE_HOME", &state_a)
        .env("XDG_RUNTIME_DIR", &run_a)
        .env(
            "DBUS_SYSTEM_BUS_ADDRESS",
            "unix:path=/nonexistent/rouge-power-no-bus",
        )
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn rouge-power (no bus)");

    // Wait for rouge-power to bind its Varlink socket and finish startup tasks
    // before starting the 5 s idle measurement window (excludes debug-binary
    // execve/page-in cost while measuring pure steady-state CPU usage).
    let sock_a = run_a.join("rouge-power").join("power");
    for _ in 0..100 {
        if sock_a.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(sock_a.exists(), "rouge-power did not bind Varlink socket (no bus)");
    tokio::time::sleep(Duration::from_millis(150)).await;
    let cpu_a_before = read_proc_cpu_ms(child_a.id());
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert!(
        child_a.try_wait().unwrap().is_none(),
        "rouge-power exited unexpectedly during 5 s idle test (no bus)"
    );
    let cpu_a_ms = read_proc_cpu_ms(child_a.id()).saturating_sub(cpu_a_before);
    let _ = std::process::Command::new("kill")
        .args(["-TERM", &child_a.id().to_string()])
        .status();
    let _ = child_a.wait();
    let _ = fs::remove_dir_all(&dir_a);
    assert!(
        cpu_a_ms < 50,
        "Sub-case A (no bus/Wayland/sensor): expected < 50 ms CPU in 5 s, got {cpu_a_ms} ms"
    );

    // Sub-case B: Private system D-Bus with minimal mock org.freedesktop.login1
    // and NO net.hadess.SensorProxy (and NO Wayland).
    let bus = PrivateDbus::start("bin-cpu-bus").await;

    struct IdleMockMgr;
    #[zbus::interface(name = "org.freedesktop.login1.Manager")]
    impl IdleMockMgr {
        fn get_session(&self, _id: &str) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31")
                .unwrap()
        }
        fn get_session_by_pid(&self, _pid: u32) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31")
                .unwrap()
        }
        #[zbus(property)]
        fn lid_closed(&self) -> bool {
            false
        }
    }
    struct IdleMockSess;
    #[zbus::interface(name = "org.freedesktop.login1.Session")]
    impl IdleMockSess {
        fn set_brightness(&self, _sub: &str, _name: &str, _raw: u32) {}
        #[zbus(property)]
        fn active(&self) -> bool {
            true
        }
    }
    let _owner = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .name("org.freedesktop.login1")
        .unwrap()
        .serve_at("/org/freedesktop/login1", IdleMockMgr)
        .unwrap()
        .serve_at("/org/freedesktop/login1/session/_31", IdleMockSess)
        .unwrap()
        .build()
        .await
        .expect("mock logind owner");

    let dir_b = unique_temp_dir("bin-cpu-withbus");
    let state_b = dir_b.join("state");
    let run_b = dir_b.join("run");
    fs::create_dir_all(&state_b).unwrap();
    fs::create_dir_all(&run_b).unwrap();

    let mut child_b = std::process::Command::new(env!("CARGO_BIN_EXE_rouge-power"))
        .env("XDG_STATE_HOME", &state_b)
        .env("XDG_RUNTIME_DIR", &run_b)
        .env("DBUS_SYSTEM_BUS_ADDRESS", &bus.addr)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn rouge-power (with mock logind bus)");

    let sock_b = run_b.join("rouge-power").join("power");
    for _ in 0..100 {
        if sock_b.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(sock_b.exists(), "rouge-power did not bind Varlink socket (with bus)");
    tokio::time::sleep(Duration::from_millis(150)).await;
    let cpu_b_before = read_proc_cpu_ms(child_b.id());
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert!(
        child_b.try_wait().unwrap().is_none(),
        "rouge-power exited unexpectedly during 5 s idle test (with bus)"
    );
    let cpu_b_ms = read_proc_cpu_ms(child_b.id()).saturating_sub(cpu_b_before);
    let _ = std::process::Command::new("kill")
        .args(["-TERM", &child_b.id().to_string()])
        .status();
    let _ = child_b.wait();
    let _ = fs::remove_dir_all(&dir_b);
    drop(_owner);
    bus.stop().await;
    assert!(
        cpu_b_ms < 50,
        "Sub-case B (mock logind bus, no SensorProxy, no Wayland): expected < 50 ms CPU in 5 s, got {cpu_b_ms} ms"
    );
}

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

// Keep futures_lite import used when compiling tests.
#[allow(dead_code)]
fn _use_stream_ext<S: StreamExt>(_s: S) {}
