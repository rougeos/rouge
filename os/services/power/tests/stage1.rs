// SPDX-License-Identifier: GPL-3.0-only
//! Stage 1 verification suite for `rouge-power` (`com.rougeos.Power`).

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::fs;
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixStream as StdUnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use futures_lite::StreamExt;
use rouge_peer::state::SaveError;
use rouge_power::engine::{
    BrightnessWrite, FADE_STEP_MS, HardwareCapabilities, PowerEngine, SensorState, Target,
    bps_to_raw, display_bps_to_raw, evaluate_curve_bps, exceeds_lux_hysteresis,
    interpolate_fade_bps, raw_to_bps, smooth_ema_mlux,
};
use rouge_power::logind::{
    BrightnessError, BrightnessSink, DesiredHardwareTargets, LogindEvent, LogindWriter,
    WriteOutcome, WriteReport, classify_set_brightness_error, extract_logind_events,
    is_inactive_session_error, run_logind_writer_with_conn, run_writer_with_sink,
    sender_matches_owner,
};
use rouge_power::policy::{self, Preferences};
use rouge_power::profiles::{
    CurvePoint, GENERIC_DISPLAY_MIN_BPS, HardwareProfile, collect_default_profile_dirs,
    load_profiles_from_dirs, load_profiles_strict, match_profile, resolve_profile_lenient,
};
use rouge_power::sensor::{
    CLAIM_TIMEOUT, LightProperties, OwnerChange, ProxySignal, SensorClaim, SensorEvent,
    SensorTransport, ZbusSensorTransport, apply_owner_change, f64_lux_to_mlux,
    run_sensor_with_transport,
};
use rouge_power::service::{ServiceChannels, run_service_loop, sync_fade_deadline};
use rouge_power::state::{
    CommitError, PersistedState, SAVE_DEBOUNCE, STATE_FILE, STATE_MAX, STATE_UNREADABLE_FILE,
    SaveFinish, StateStore, parse_state,
};
use rouge_power::sysfs;
use rouge_power::varlink::{
    self, IncomingCommand, MESSAGE_MAX, NOT_ALLOWED_JSON, ParseRequestError, READ_TIMEOUT,
    SetPreferencesParams, VarlinkReply, VarlinkRequest, WRITE_TIMEOUT, bind_socket,
    effective_reply_json, parse_request, read_varlink_frame, remove_socket, spawn_varlink_server,
    state_reply_json, write_varlink_frame,
};
use rouge_power::wayland::{
    IdleNotifierBackend, WaylandIdleEvent, run_wayland_thread_with_conn, update_idle_notification,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::{mpsc, oneshot, watch};
use zbus::names::OwnedUniqueName;
use zbus::zvariant::OwnedValue;

const J313_PROFILE_JSON: &str = r#"{
  "id": "apple-j313",
  "model_name": "MacBook Air (M1, 2020)",
  "compatibles": ["apple,j313"],
  "devices": {
    "kbd_led_name": "kbd_backlight",
    "panel_backlight_name": "apple-panel-bl"
  },
  "sampling": {
    "als_smoothing_num": 1,
    "als_smoothing_den": 4,
    "lux_hysteresis_pct": 15,
    "lux_hysteresis_min_mlux": 2000,
    "min_change_interval_ms": 1200
  },
  "keyboard": {
    "bright_off_mlux": 45000,
    "bright_on_mlux": 30000,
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

fn confirm_writes(engine: &mut PowerEngine, writes: &[BrightnessWrite]) {
    for w in writes {
        engine.on_write_succeeded(w.target(), w.raw_brightness);
    }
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
        if let Some(pid) = self.child.id() {
            let _ = std::process::Command::new("kill")
                .args(["-TERM", &pid.to_string()])
                .status();
            let _ = tokio::time::timeout(Duration::from_secs(2), self.child.wait()).await;
        }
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
    let utime: u64 = fields[11].parse().expect("utime");
    let stime: u64 = fields[12].parse().expect("stime");
    (utime + stime) * 10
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

    let _ = engine.set_keyboard_idle(true, 1_000);
    assert_eq!(engine.next_fade_delay_ms(), Some(FADE_STEP_MS));

    let w_mid = engine.flush_writes(1_600);
    assert!(!w_mid.is_empty());
    confirm_writes(&mut engine, &w_mid);
    assert_eq!(engine.next_fade_delay_ms(), Some(FADE_STEP_MS));
    assert!(engine.snapshot().keyboard.effective_bps > 0);

    let w_end = engine.flush_writes(2_200);
    assert!(w_end.iter().any(|w| w.subsystem == "leds" && w.raw_brightness == 0));
    confirm_writes(&mut engine, &w_end);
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
    let _ = engine.on_als_lux_mlux(8_000, 1_000);
    let w = engine.flush_writes(2_000);
    confirm_writes(&mut engine, &w);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);
    assert!(engine.snapshot().keyboard.auto_capable);

    // Jump lux within < 1200 ms rate-limit window -> NOT applied yet, but deadline is scheduled!
    let _ = engine.on_als_lux_mlux(0, 1_500);
    let _ = engine.flush_writes(2_100);
    assert_eq!(
        engine.snapshot().keyboard.effective_bps, 5_500,
        "ALS update inside 1200 ms window must be rate-limited"
    );

    // Bright room >= 45 lux suppresses keyboard to 0.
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

    // Dropping below 30 lux (10 lux) re-enables keyboard.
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

    let _ = engine.on_als_lux_mlux(8_000, 1_000);
    let w = engine.flush_writes(2_000);
    confirm_writes(&mut engine, &w);
    assert!(engine.snapshot().prefs.auto_brightness);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);
    assert_eq!(engine.snapshot().display.effective_bps, 1_336);

    // B2: Turning auto_brightness off keeps lights right where they are
    // (updating manual levels) instead of jumping to stale levels from days ago.
    let _ = engine.set_preferences(Some(false), None, 2_100);
    let w = engine.flush_writes(2_900);
    confirm_writes(&mut engine, &w);
    assert!(!engine.snapshot().prefs.auto_brightness);
    assert_eq!(engine.snapshot().display.effective_bps, 1_336);
    assert_eq!(engine.snapshot().display.manual_bps, 1_336);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);
    assert_eq!(engine.snapshot().keyboard.manual_bps, 5_500);

    // Re-enable auto_brightness and feed fresh reading (B1 cleared old ALS history).
    let _ = engine.set_preferences(Some(true), None, 2_950);
    let _ = engine.on_als_lux_mlux(8_000, 3_000);
    let w = engine.flush_writes(3_800);
    confirm_writes(&mut engine, &w);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);

    // Precedence 4 (manual) > Precedence 5 (ALS).
    let (eff, writes) = engine.set_brightness(Target::Keyboard, 8_000, 3_900);
    assert_eq!(eff, 8_000);
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].raw_brightness, bps_to_raw(8_000, 255));
    confirm_writes(&mut engine, &writes);
    assert_eq!(engine.snapshot().keyboard.manual_bps, 8_000);

    // Small ALS wobble does NOT clear manual override.
    let _ = engine.on_als_lux_mlux(10_000, 5_500);
    let _ = engine.flush_writes(6_500);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 8_000);

    // Major ambient shift (>= 50% and >= 15 lux) clears temporary override.
    assert!(policy::should_clear_manual_override(8_000, 30_000));
    for step in 0..16 {
        let _ = engine.on_als_lux_mlux(35_000, 7_000 + step * 1_500);
    }
    let w = engine.flush_writes(40_000);
    confirm_writes(&mut engine, &w);
    assert_ne!(engine.snapshot().keyboard.effective_bps, 8_000);
    assert_eq!(engine.snapshot().keyboard.manual_bps, 8_000);

    // Losing ALS falls back to remembered manual levels.
    let _ = engine.on_als_no_data(40_200);
    let w = engine.flush_writes(41_000);
    confirm_writes(&mut engine, &w);
    assert_eq!(engine.snapshot().display.effective_bps, 1_336);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 8_000);

    assert_eq!(policy::initial_manual_bps(Some(128), Some(255)), 5_020);
    assert_eq!(policy::initial_manual_bps(None, None), 5_000);

    // Re-set manual keyboard to 7000 bps for idle/lid checks.
    let (_, w) = engine.set_brightness(Target::Keyboard, 7_000, 41_100);
    confirm_writes(&mut engine, &w);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 7_000);

    // Precedence 3 (input idle) > Precedence 4 (manual).
    let _ = engine.set_keyboard_idle(true, 42_000);
    let w = engine.flush_writes(44_000);
    confirm_writes(&mut engine, &w);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);
    assert!(engine.snapshot().keyboard.dimmed);

    // Resume from idle restores manual target smoothly.
    let _ = engine.set_keyboard_idle(false, 45_000);
    let w = engine.flush_writes(46_000);
    confirm_writes(&mut engine, &w);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 7_000);
    assert!(!engine.snapshot().keyboard.dimmed);

    // Precedence 2 (LidClosed) > Precedence 3 (idle) & Precedence 4 (manual).
    let lid_writes = engine.set_lid_closed(true, 47_000);
    assert!(lid_writes.iter().any(|w| w.subsystem == "leds" && w.raw_brightness == 0));
    confirm_writes(&mut engine, &lid_writes);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);
    assert!(engine.snapshot().keyboard.dimmed);

    // Manual SetBrightness while lid is closed records manual_bps but keeps hardware at 0!
    let (eff_while_lid, writes_while_lid) = engine.set_brightness(Target::Keyboard, 9_000, 48_000);
    assert_eq!(eff_while_lid, 0);
    assert!(writes_while_lid.is_empty());
    assert_eq!(engine.snapshot().keyboard.manual_bps, 9_000);

    // Opening lid restores keyboard to 9000 bps.
    let _ = engine.set_lid_closed(false, 49_000);
    let w = engine.flush_writes(50_000);
    confirm_writes(&mut engine, &w);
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
// 3. Profiles (incl. Point 25 skip bad file + strict shipped check & Point 27)
// =========================================================================

#[test]
fn profile_dirs_json_loading_strict_validation_skip_bad_and_sysfs_discovery() {
    let root = unique_temp_dir("profiles");
    let variants = root.join("variants");
    let apple_power = variants.join("apple").join("power");
    let fallback_dir = root.join("power").join("profiles");
    fs::create_dir_all(&apple_power).unwrap();
    fs::create_dir_all(&fallback_dir).unwrap();
    fs::write(apple_power.join("j313.json"), J313_PROFILE_JSON).unwrap();

    let dirs = collect_default_profile_dirs(&variants, &fallback_dir).unwrap();
    assert_eq!(dirs, vec![apple_power.clone(), fallback_dir.clone()]);

    let loaded = load_profiles_strict(&dirs, true).unwrap();
    assert_eq!(loaded.len(), 1);
    let matched = match_profile(&loaded, &["apple,j313".to_string()]).unwrap();
    assert_eq!(matched.unwrap().id, "apple-j313");
    assert!(match_profile(&loaded, &["unknown,board".to_string()]).unwrap().is_none());

    // Strict validation rejects unknown fields (including dropped unread fields!),
    // duplicate keys, floats, non-monotonic display curves, and symlinks.
    assert!(
        HardwareProfile::from_json_str(
            &J313_PROFILE_JSON.replace(r#""id": "apple-j313","#, r#""id": "apple-j313", "extra": 1,"#)
        )
        .is_err()
    );
    assert!(
        HardwareProfile::from_json_str(
            &J313_PROFILE_JSON.replace(r#""als_smoothing_num": 1,"#, r#""poll_interval_ms": 250, "als_smoothing_num": 1,"#)
        )
        .is_err(),
        "dropped unread field poll_interval_ms must be rejected"
    );
    assert!(
        HardwareProfile::from_json_str(
            &J313_PROFILE_JSON.replace(r#""id": "apple-j313","#, r#""id": "apple-j313", "id": "apple-j313","#)
        )
        .is_err()
    );
    assert!(
        HardwareProfile::from_json_str(
            &J313_PROFILE_JSON.replace(r#""bright_off_mlux": 45000,"#, r#""bright_off_mlux": 45.5,"#)
        )
        .is_err()
    );
    assert!(
        HardwareProfile::from_json_str(
            &J313_PROFILE_JSON.replace(r#""brightness_bps": 5200"#, r#""brightness_bps": 800"#)
        )
        .is_err()
    );

    // Point 25: runtime loader skips ONE bad profile file (corrupt or symlink)
    // while still loading valid siblings; strict loader rejects it!
    fs::write(fallback_dir.join("broken.json"), b"{ not valid json").unwrap();
    let sym_dir = root.join("sym_profiles");
    fs::create_dir_all(&sym_dir).unwrap();
    symlink(apple_power.join("j313.json"), sym_dir.join("link.json")).unwrap();
    assert!(
        load_profiles_strict(std::slice::from_ref(&sym_dir), true).is_err(),
        "strict loader must reject symlinked profile"
    );
    assert!(
        load_profiles_strict(&dirs, true).is_err(),
        "strict loader must reject broken.json"
    );
    let runtime_loaded = load_profiles_from_dirs(&[apple_power.clone(), fallback_dir.clone(), sym_dir], false).unwrap();
    assert_eq!(runtime_loaded.len(), 1, "runtime loader skips bad/symlink files and keeps valid j313");
    assert_eq!(runtime_loaded[0].id, "apple-j313");

    // Point 25: Build test strictly validates EVERY shipped profile in the repo.
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repo root");
    let shipped_dirs = collect_default_profile_dirs(
        &repo_root.join("os/files/variants"),
        &repo_root.join("os/files/power/profiles"),
    )
    .expect("collect repo shipped profile dirs");
    let _shipped = load_profiles_strict(&shipped_dirs, false)
        .expect("every shipped hardware profile must pass strict validation");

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

    // Read-only sysfs discovery.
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

    assert_eq!(sysfs::discover_in(&sys, None, None).panel.unwrap().name, "z_fw_panel");
    assert_eq!(
        sysfs::discover_in(&sys, Some("intel_backlight"), None).panel.unwrap().name,
        "intel_backlight"
    );
    fs::remove_dir_all(bl.join("z_fw_panel")).unwrap();
    assert_eq!(sysfs::discover_in(&sys, None, None).panel.unwrap().name, "acpi_video0");
    fs::remove_dir_all(bl.join("acpi_video0")).unwrap();
    assert_eq!(sysfs::discover_in(&sys, None, None).panel.unwrap().name, "a_raw");
    fs::remove_dir_all(bl.join("a_raw")).unwrap();
    fs::remove_dir_all(bl.join("b_raw")).unwrap();
    fs::remove_dir_all(bl.join("intel_backlight")).unwrap();
    assert_eq!(sysfs::discover_in(&sys, None, None).panel.unwrap().name, "0_missing");

    let _ = fs::remove_dir_all(&sys);
}

// =========================================================================
// Points 5, 6, 12: Display floor ceiling math, startup panel=0, & curve hold
// =========================================================================

#[test]
fn point_05_display_bps_to_raw_never_rounds_down_to_zero_or_below_floor() {
    // max_brightness = 9, floor = 500 bps -> ceil(500 * 9 / 10_000) == 1 (NEVER 0!).
    assert_eq!(display_bps_to_raw(0, 500, 9), 1);
    assert_eq!(display_bps_to_raw(500, 500, 9), 1);
    assert_eq!(display_bps_to_raw(10_000, 500, 9), 9);

    // max_brightness = 255, floor = 500 bps -> ceil(500 * 255 / 10_000) == 13 (not 12!).
    assert_eq!(display_bps_to_raw(0, 500, 255), 13);
    assert_eq!(display_bps_to_raw(500, 500, 255), 13);

    // Through PowerEngine on max_brightness = 9: SetBrightness(Display, 0) writes raw == 1.
    let generic = HardwareProfile::generic_fallback(
        Some("kbd_backlight".into()),
        Some("acpi_video0".into()),
    );
    let state = PersistedState::from_parts(
        Preferences { auto_brightness: false, keyboard_idle_timeout_sec: 30 },
        5_000,
        4_000,
    );
    let caps = HardwareCapabilities {
        kbd_max_brightness: Some(9),
        kbd_initial_raw: Some(4),
        panel_max_brightness: Some(9),
        panel_initial_raw: Some(5),
    };
    let mut eng = PowerEngine::new(generic, state, caps, true, false, 0).unwrap();
    let (eff, writes) = eng.set_brightness(Target::Display, 0, 100);
    assert_eq!(eff, 500);
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].raw_brightness, 1, "display raw must be >= 1 on max=9");

    // Keyboard MUST still reach 0.
    let (kbd_eff, kbd_writes) = eng.set_brightness(Target::Keyboard, 0, 200);
    assert_eq!(kbd_eff, 0);
    assert!(kbd_writes.iter().any(|w| w.subsystem == "leds" && w.raw_brightness == 0));
}

#[test]
fn point_06_and_12_startup_panel_zero_writes_floor_immediately_and_no_curve_no_hold() {
    let profile = HardwareProfile::from_json_str(J313_PROFILE_JSON).unwrap();
    let persisted = PersistedState::from_parts(
        Preferences { auto_brightness: true, keyboard_idle_timeout_sec: 30 },
        5_000,
        4_000,
    );
    // Point 6: panel starts at raw 0 with auto_brightness = true -> MUST emit floor
    // IMMEDIATELY at startup (never hold 0 for 3 s!).
    let caps_zero = HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(bps_to_raw(4_000, 255)),
        panel_max_brightness: Some(1_000),
        panel_initial_raw: Some(0),
    };
    let mut eng0 = PowerEngine::new(profile.clone(), persisted, caps_zero, true, false, 0).unwrap();
    assert_eq!(
        eng0.initial_als_deadline_ms(),
        None,
        "must NOT hold 0 for 3 s startup ALS wait"
    );
    let startup_writes = eng0.flush_writes(0);
    let disp_write = startup_writes
        .iter()
        .find(|w| w.subsystem == "backlight")
        .expect("must emit immediate display floor write at startup");
    let min_raw = display_bps_to_raw(600, 600, 1_000);
    assert_eq!(disp_write.raw_brightness, min_raw);
    assert!(disp_write.raw_brightness >= 1);
    confirm_writes(&mut eng0, &startup_writes);

    // Very first step of any subsequent display fade also never writes below floor!
    let w_als = eng0.on_als_lux_mlux(100_000, 500);
    for w in w_als.iter().filter(|w| w.subsystem == "backlight") {
        assert!(w.raw_brightness >= min_raw, "first fade step fell below floor");
    }
    let w_step1 = eng0.flush_writes(525);
    for w in w_step1.iter().filter(|w| w.subsystem == "backlight") {
        assert!(w.raw_brightness >= min_raw, "fade step fell below floor");
    }

    // Also test under-floor non-zero startup (e.g. raw 20 < min_raw 60 on max=1000).
    let caps_under = HardwareCapabilities {
        panel_initial_raw: Some(20),
        ..caps_zero
    };
    let mut eng_under =
        PowerEngine::new(profile.clone(), persisted, caps_under, true, false, 0).unwrap();
    assert_eq!(eng_under.initial_als_deadline_ms(), None);
    let w_under = eng_under.flush_writes(0);
    assert!(
        w_under
            .iter()
            .any(|w| w.subsystem == "backlight" && w.raw_brightness == min_raw)
    );

    // Point 12: profile with NO display curve does NOT hold for 3 s; applies
    // remembered display_manual_bps immediately at startup!
    let mut no_disp_curve = profile;
    no_disp_curve.display = None;
    let caps_mid = HardwareCapabilities {
        panel_max_brightness: Some(1_000),
        panel_initial_raw: Some(800),
        ..caps_zero
    };
    let mut eng_nc =
        PowerEngine::new(no_disp_curve, persisted, caps_mid, true, false, 0).unwrap();
    assert_eq!(
        eng_nc.initial_als_deadline_ms(),
        None,
        "startup hold must NOT activate when profile has no display curve"
    );
    let w_nc = eng_nc.flush_writes(0);
    assert!(
        w_nc.iter()
            .any(|w| w.subsystem == "backlight" && w.raw_brightness == display_bps_to_raw(5_000, 500, 1_000))
    );
}

#[test]
fn startup_auto_brightness_holds_initial_sysfs_until_als_or_timeout() {
    let profile = HardwareProfile::from_json_str(J313_PROFILE_JSON).unwrap();
    let persisted = PersistedState::from_parts(
        Preferences { auto_brightness: true, keyboard_idle_timeout_sec: 30 },
        3_000,
        4_000,
    );
    let caps = HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(bps_to_raw(4_000, 255)),
        panel_max_brightness: Some(1_000),
        panel_initial_raw: Some(800),
    };

    let mut eng_als = PowerEngine::new(profile.clone(), persisted, caps, true, false, 0).unwrap();
    assert!(
        eng_als.flush_writes(0).iter().all(|w| w.subsystem != "backlight")
    );
    assert_eq!(eng_als.initial_als_deadline_ms(), Some(3_000));

    let _ = eng_als.on_als_lux_mlux(100_000, 500);
    assert_eq!(eng_als.initial_als_deadline_ms(), None);
    let _ = eng_als.flush_writes(900);
    assert_eq!(eng_als.snapshot().display.effective_bps, 6_600);
    let _ = eng_als.flush_writes(1_300);
    assert_eq!(eng_als.snapshot().display.effective_bps, 5_200);

    let mut eng_to = PowerEngine::new(profile, persisted, caps, true, false, 0).unwrap();
    let _ = eng_to.on_initial_als_timeout(3_000);
    assert_eq!(eng_to.initial_als_deadline_ms(), None);
    let _ = eng_to.flush_writes(3_800);
    assert_eq!(eng_to.snapshot().display.effective_bps, 3_000);
}

// =========================================================================
// Points 7, 8, 9, 10, 11, 14, 15: Engine level & override invariants
// =========================================================================

#[test]
fn point_07_last_written_raw_updated_only_after_writer_success() {
    let mut engine = j313_engine(true, false);
    let (_, writes1) = engine.set_brightness(Target::Display, 8_000, 100);
    assert_eq!(writes1.len(), 1);
    let raw = writes1[0].raw_brightness;

    // Writer failed (never called on_write_succeeded): next flush_writes MUST
    // still emit the same write so the next event retries it!
    let writes2 = engine.flush_writes(200);
    assert_eq!(writes2.len(), 1);
    assert_eq!(writes2[0].raw_brightness, raw);

    // Now writer reports Written -> subsequent flush_writes emits NOTHING!
    engine.on_write_succeeded(Target::Display, raw);
    assert!(engine.flush_writes(300).is_empty());
}

#[test]
fn point_08_rate_limited_als_reading_retained_and_applied_at_deadline() {
    let mut engine = j313_engine(true, false);
    // Initial reading at t=1_000 (8 lux -> display 1336 bps).
    let _ = engine.on_als_lux_mlux(8_000, 1_000);
    let _ = engine.flush_writes(2_000);
    assert_eq!(engine.snapshot().display.effective_bps, 1_336);
    assert_eq!(engine.next_als_deadline_ms(), None);

    // Jump arrives at t=1_500 (inside 1500 ms display / 1200 ms kbd windows).
    // Smoothed = (3 * 8_000 + 100_000) / 4 = 31_000 mlux (< bright_off 45_000),
    // exceeding hysteresis on both channels without triggering bright-room cutoff.
    let _ = engine.on_als_lux_mlux(100_000, 1_500);
    // Earliest deadline is kbd: 1_000 + 1_200 = 2_200!
    assert_eq!(engine.next_als_deadline_ms(), Some(2_200));

    // Fire kbd deadline at 2_200 -> display deadline remains at 1_000 + 1_500 = 2_500!
    let _ = engine.on_als_deadline(2_200);
    assert_eq!(engine.next_als_deadline_ms(), Some(2_500));

    // Fire display deadline at 2_500 with ZERO new ALS readings!
    let _ = engine.on_als_deadline(2_500);
    assert_eq!(engine.next_als_deadline_ms(), None);
    let _ = engine.flush_writes(3_500);
    assert!(
        engine.snapshot().display.effective_bps > 1_336,
        "retained rate-limited reading must be applied at deadline; got {}",
        engine.snapshot().display.effective_bps
    );
    assert_ne!(
        engine.snapshot().keyboard.effective_bps, 5_500,
        "retained keyboard rate-limited reading must also apply at its deadline"
    );
}

#[test]
fn point_09_key_before_first_als_or_while_sensor_away_holds() {
    // Case A: key pressed BEFORE first ALS reading arrives.
    let mut engine = j313_engine(true, false);
    let (eff, _) = engine.set_brightness(Target::Display, 7_500, 100);
    assert_eq!(eff, 7_500);

    // First ALS reading arrives (20 lux, where curve would be ~1840 bps):
    // MUST anchor the hold without clobbering 7_500!
    let _ = engine.on_als_lux_mlux(20_000, 500);
    let _ = engine.flush_writes(2_000);
    assert_eq!(
        engine.snapshot().display.effective_bps, 7_500,
        "first ALS reading must anchor hold instead of clobbering user choice"
    );

    // Small shift (25 lux) still holds.
    let _ = engine.on_als_lux_mlux(25_000, 3_000);
    let _ = engine.flush_writes(4_500);
    assert_eq!(engine.snapshot().display.effective_bps, 7_500);

    // Subsequent major shift (>= 50% and >= 15 lux from 20 lux anchor -> 80 lux)
    // clears hold and resumes automatic!
    for step in 0..16 {
        let _ = engine.on_als_lux_mlux(80_000, 5_000 + step * 1_600);
    }
    let _ = engine.flush_writes(40_000);
    assert_ne!(engine.snapshot().display.effective_bps, 7_500);

    // Case B: sensor goes away (NoData), user presses key, sensor returns -> holds!
    let _ = engine.on_als_no_data(41_000);
    let (eff2, _) = engine.set_brightness(Target::Display, 9_000, 41_500);
    assert_eq!(eff2, 9_000);
    let _ = engine.on_als_lux_mlux(10_000, 42_000);
    let _ = engine.flush_writes(44_000);
    assert_eq!(
        engine.snapshot().display.effective_bps, 9_000,
        "key pressed while sensor away must hold when sensor returns"
    );
}

#[test]
fn point_10_sensor_loss_clears_anchors_so_return_at_same_lux_applies() {
    let mut engine = j313_engine(true, false);
    // Establish 8 lux -> display 1336 bps, keyboard 5500 bps.
    let _ = engine.on_als_lux_mlux(8_000, 1_000);
    let _ = engine.flush_writes(2_000);
    assert_eq!(engine.snapshot().display.effective_bps, 1_336);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);

    // Sensor goes away -> falls back to manual (display 5000, kbd 4000).
    let _ = engine.on_als_no_data(3_000);
    let _ = engine.flush_writes(4_000);
    assert_eq!(engine.snapshot().display.effective_bps, 5_000);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 4_000);

    // Sensor returns at the EXACT SAME 8 lux (even within < 1200 ms of before!) ->
    // MUST set automatic curve targets again because anchors & last_auto_update_ms cleared!
    let _ = engine.on_als_lux_mlux(8_000, 4_100);
    let _ = engine.flush_writes(5_200);
    assert_eq!(engine.snapshot().display.effective_bps, 1_336);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);

    // Same check for on_als_unavailable.
    let _ = engine.on_als_unavailable(6_000);
    let _ = engine.flush_writes(7_000);
    assert_eq!(engine.snapshot().display.effective_bps, 5_000);
    let _ = engine.on_als_lux_mlux(8_000, 7_100);
    let _ = engine.flush_writes(8_200);
    assert_eq!(engine.snapshot().display.effective_bps, 1_336);
}

#[test]
fn point_11_and_14_unchanged_auto_pref_preserves_hold_and_step_starts_from_current() {
    let mut engine = j313_engine(true, false);
    let _ = engine.on_als_lux_mlux(8_000, 1_000);
    let _ = engine.flush_writes(2_000);

    // User sets manual display override to 7000 bps while auto_brightness == true.
    let _ = engine.set_brightness(Target::Display, 7_000, 2_500);
    assert_eq!(engine.snapshot().display.effective_bps, 7_000);

    // Point 11: SetPreferences with auto_brightness ALREADY true (or only changing timeout)
    // MUST preserve the active manual hold!
    let _ = engine.set_preferences(Some(true), Some(60), 2_600);
    let _ = engine.flush_writes(3_600);
    assert_eq!(
        engine.snapshot().display.effective_bps, 7_000,
        "unchanged auto_brightness=true must NOT end manual hold"
    );

    // Point 14: StepBrightness(Display, -500) during an upward automatic fade starts
    // from current_bps (NOT fade_target_bps)!
    // Start a fade from 1000 bps up toward 5200 bps over 800 ms.
    let _ = engine.set_preferences(Some(false), None, 4_000);
    let _ = engine.set_brightness(Target::Display, 1_000, 4_100);
    let _ = engine.set_preferences(Some(true), None, 4_200);
    let _ = engine.on_als_lux_mlux(100_000, 10_000); // EMA moves up, starts 800 ms fade
    // Actually trigger a clean fresh upward fade from 1000 -> 5200:
    let mut eng2 = j313_engine(true, false);
    let _ = eng2.on_als_lux_mlux(0, 1_000); // 1000 bps
    let _ = eng2.flush_writes(2_000);
    assert_eq!(eng2.snapshot().display.effective_bps, 1_000);
    // Jump smoothly to 100_000 mlux (since EMA alpha=1/4, send 400_000 so smoothed=100_000 -> target 5200).
    let _ = eng2.on_als_lux_mlux(400_000, 5_000);
    // Mid-fade at t=5_200 (25% of 800 ms): current_bps = 1000 + 25% of 4200 = 2050, target = 5200.
    let _ = eng2.flush_writes(5_200);
    assert_eq!(eng2.snapshot().display.effective_bps, 2_050);
    // Pressing "darker" (-500 bps) MUST lower to 1550 (2050 - 500), NOT jump brighter to 4700!
    let (stepped, _) = eng2.step_brightness(Target::Display, -500, 5_200);
    assert_eq!(stepped, 1_550);
}

#[test]
fn point_15_keyboard_set_while_idle_stays_dim_and_wayland_disconnect_resumes() {
    let mut engine = j313_engine(true, false);
    let _ = engine.set_keyboard_idle(true, 1_000);
    let w_dim = engine.flush_writes(3_000);
    confirm_writes(&mut engine, &w_dim);
    assert!(engine.snapshot().keyboard.dimmed);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);

    // Calling SetBrightness(Keyboard, 8500) while idle remembers 8500 WITHOUT
    // clearing keyboard_idle and WITHOUT lighting the keyboard (0 writes)!
    let (eff, writes) = engine.set_brightness(Target::Keyboard, 8_500, 3_500);
    assert_eq!(eff, 0);
    assert!(writes.is_empty(), "must emit 0 writes while keyboard is idle");
    assert!(engine.snapshot().keyboard.dimmed);
    assert_eq!(engine.snapshot().keyboard.manual_bps, 8_500);

    // Wayland disconnect emits WaylandIdleEvent::Resumed on a plain std::thread!
    let (client_end, server_end) = StdUnixStream::pair().expect("unix socketpair");
    drop(server_end); // Simulate compositor crash / Wayland disconnect!
    let wl_conn = wayland_client::Connection::from_socket(client_end).expect("wl conn");
    let (_to_tx, to_rx) = watch::channel(30u32);
    let (ev_tx, mut ev_rx) = mpsc::channel(8);
    let (_shut_tx, shut_rx) = watch::channel(false);

    let handle = std::thread::spawn(move || {
        run_wayland_thread_with_conn(wl_conn, to_rx, ev_tx, shut_rx);
    });
    handle.join().expect("wayland thread joins cleanly on disconnect");
    assert_eq!(
        ev_rx.try_recv().expect("disconnect must send Resumed"),
        WaylandIdleEvent::Resumed
    );

    // Delivering that Resumed restores keyboard to the remembered 8500 bps!
    let _ = engine.set_keyboard_idle(false, 4_000);
    let _ = engine.flush_writes(5_000);
    assert!(!engine.snapshot().keyboard.dimmed);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 8_500);
}

// =========================================================================
// Points 1, 13, 26: Real event loop non-blocking, steady fade deadline, & Unsure flush
// =========================================================================

#[tokio::test]
async fn point_01_nonblocking_main_loop_during_3s_save_and_3s_dbus_write() {
    struct SlowSink3s {
        calls: Arc<AtomicUsize>,
    }
    impl BrightnessSink for SlowSink3s {
        async fn set_brightness<'a>(
            &'a mut self,
            _sub: &'a str,
            _name: &'a str,
            _raw: u32,
        ) -> Result<(), BrightnessError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_secs(3)).await;
            Ok(())
        }
    }

    fn slow_save_3s(dir: &Path, name: &str, data: &[u8], max: usize) -> Result<(), SaveError> {
        std::thread::sleep(Duration::from_secs(3));
        rouge_peer::state::save(dir, name, data, max)
    }

    let dir = unique_temp_dir("p01-nonblock");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver = StateStore::with_save_fn(dir.clone(), init, slow_save_3s).into_saver();
    let engine = j313_engine(true, false);

    let (desired_tx, desired_rx) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _idle_timeout_rx) = watch::channel(30u32);
    let (auto_claim_tx, _auto_claim_rx) = watch::channel(SensorClaim::from(true));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(32);
    let (logind_tx, logind_rx) = mpsc::channel::<LogindEvent>(32);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let (shut_tx, shut_rx) = watch::channel(false);

    let dbus_calls = Arc::new(AtomicUsize::new(0));
    let writer_task = tokio::spawn(run_writer_with_sink(
        LogindWriter::new(
            SlowSink3s {
                calls: dbus_calls.clone(),
            },
            true,
        ),
        desired_rx,
        logind_tx,
        shut_rx.clone(),
    ));
    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: Some(logind_rx),
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));

    // 1. Fire SetPreferences (starts a 3 s disk save on the saver std::thread!).
    let (pref_reply_tx, pref_reply_rx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::SetPreferences(SetPreferencesParams {
                auto_brightness: Some(false),
                keyboard_idle_timeout_sec: None,
            }),
            reply_tx: pref_reply_tx,
        })
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(30)).await;

    // 2. While 3 s SetPreferences save is in flight, send SetBrightness AND
    //    StepBrightness (which also triggers a 3 s D-Bus SetBrightness in the
    //    writer task!). BOTH must reply in < 200 ms!
    let t0 = Instant::now();
    let (b1_tx, b1_rx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::SetBrightness {
                target: Target::Display,
                level_bps: 7_800,
            },
            reply_tx: b1_tx,
        })
        .await
        .unwrap();
    let r1 = tokio::time::timeout(Duration::from_millis(200), b1_rx)
        .await
        .expect("SetBrightness must complete in < 200 ms during 3 s SetPreferences")
        .unwrap();
    assert!(r1.json.contains("\"effective_bps\":7800"));

    // Wait briefly so writer task starts its 3 s D-Bus call for 7800, then step!
    tokio::time::sleep(Duration::from_millis(20)).await;
    let (b2_tx, b2_rx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::StepBrightness {
                target: Target::Display,
                delta_bps: 200,
            },
            reply_tx: b2_tx,
        })
        .await
        .unwrap();
    let r2 = tokio::time::timeout(Duration::from_millis(200), b2_rx)
        .await
        .expect("StepBrightness must complete in < 200 ms during 3 s D-Bus + 3 s save")
        .unwrap();
    assert!(r2.json.contains("\"effective_bps\":8000"));
    assert!(t0.elapsed() < Duration::from_millis(200));

    // 3. When the 3 s SetPreferences finishes, it replies cleanly AND the
    //    concurrently edited display_manual_bps (8000) is KEPT (never overwritten)!
    let pref_reply = tokio::time::timeout(Duration::from_secs(5), pref_reply_rx)
        .await
        .expect("SetPreferences completes")
        .unwrap();
    assert!(pref_reply.json.contains("\"auto_brightness\":false"));
    let snap = *state_rx.borrow();
    assert!(!snap.prefs.auto_brightness);
    assert_eq!(
        snap.display.manual_bps, 8_000,
        "concurrent brightness change during SetPreferences must be preserved"
    );

    let _ = stop_tx.send(());
    let _ = shut_tx.send(true);
    let _ = loop_task.await;
    writer_task.abort();
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn point_13_fade_deadline_does_not_reset_on_unrelated_events() {
    // Direct unit check on sync_fade_deadline: already-armed deadline is preserved.
    let mut eng_check = j313_engine(true, false);
    let _ = eng_check.set_keyboard_idle(true, 0);
    let mut dl = None;
    sync_fade_deadline(&mut dl, &eng_check);
    let first_dl = dl.expect("fade deadline armed");
    tokio::time::sleep(Duration::from_millis(10)).await;
    sync_fade_deadline(&mut dl, &eng_check);
    assert_eq!(
        dl,
        Some(first_dl),
        "sync_fade_deadline must NEVER reset an already-armed fade deadline"
    );

    // Live loop check: bombard the main loop with unrelated GetState requests
    // every 5 ms while a 1200 ms fade runs; fade MUST still advance on its 25 ms
    // cadence instead of being starved by 5 ms events!
    let dir = unique_temp_dir("p13-fade-steady");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver = StateStore::load_or_init(dir.clone(), init).unwrap().into_saver();
    let engine = j313_engine(true, false);

    let (desired_tx, _desired_rx) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(true));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(64);
    let (idle_tx, idle_rx) = mpsc::channel::<WaylandIdleEvent>(8);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();

    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: None,
            sensor_rx: None,
            idle_rx: Some(idle_rx),
            stop_rx,
        },
    ));

    idle_tx.send(WaylandIdleEvent::Idled).await.unwrap();
    // Send unrelated GetState commands every 5 ms for 150 ms.
    // If fade_fut were recreated on every select! loop, the 25 ms sleep would
    // reset every 5 ms and effective_bps would stay stuck at 4000!
    for _ in 0..30 {
        let (tx, rx) = oneshot::channel();
        cmd_tx
            .send(IncomingCommand {
                request: VarlinkRequest::GetState,
                reply_tx: tx,
            })
            .await
            .unwrap();
        let _ = rx.await;
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    let kbd_after = state_rx.borrow().keyboard.effective_bps;
    assert!(
        kbd_after < 3_800,
        "fade must advance smoothly despite 5 ms unrelated events; got {kbd_after}"
    );

    let _ = stop_tx.send(());
    let _ = loop_task.await;
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn point_26_unsure_flushes_failed_reply_before_exit_and_shutdown_unsure_fails() {
    fn fail_unsure(_: &Path, _: &str, _: &[u8], _: usize) -> Result<(), SaveError> {
        Err(SaveError::Unsure(io::Error::other("dir fsync failed")))
    }

    // Sub-case A: SetPreferences hits Unsure -> caller receives Failed BEFORE loop exits!
    let dir = unique_temp_dir("p26-unsure");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver = StateStore::with_save_fn(dir.clone(), init, fail_unsure).into_saver();
    let engine = j313_engine(true, false);

    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(true));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let (_shut_tx, shut_rx) = watch::channel(false);
    let permits = Arc::new(tokio::sync::Semaphore::new(varlink::MAX_SUBSCRIBERS));

    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: None,
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));

    let (server_end, mut client) = UnixStream::pair().unwrap();
    tokio::spawn(varlink::handle_authorized_connection(
        server_end,
        cmd_tx.clone(),
        state_rx,
        permits,
        shut_rx,
    ));
    write_varlink_frame(
        &mut client,
        br#"{"method":"com.rougeos.Power.SetPreferences","parameters":{"auto_brightness":false}}"#,
        WRITE_TIMEOUT,
    )
    .await
    .unwrap();
    let exit_failure = loop_task.await.unwrap();
    assert!(exit_failure, "Unsure must trigger non-zero exit");
    let reply = read_varlink_frame(&mut client, MESSAGE_MAX, READ_TIMEOUT)
        .await
        .expect("Failed reply must be flushed to caller before exit");
    assert!(
        String::from_utf8(reply)
            .unwrap()
            .contains("com.rougeos.Power.Failed")
    );
    drop(stop_tx);

    // Sub-case B: Shutdown flush hits Unsure -> run_service_loop returns exit_failure == true!
    let saver_b = StateStore::with_save_fn(dir.clone(), init, fail_unsure).into_saver();
    let engine_b = j313_engine(true, false);
    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, _) = watch::channel(engine_b.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(true));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();

    let loop_b = tokio::spawn(run_service_loop(
        engine_b,
        saver_b,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: None,
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));
    let (tx, rx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::SetBrightness {
                target: Target::Display,
                level_bps: 7_500,
            },
            reply_tx: tx,
        })
        .await
        .unwrap();
    let _ = rx.await;
    let _ = stop_tx.send(());
    assert!(
        loop_b.await.unwrap(),
        "Unsure on shutdown flush must return non-zero exit"
    );

    let _ = fs::remove_dir_all(&dir);
}

// =========================================================================
// Points 3: Single-instance lock file (2 s wait, non-zero exit, socket intact)
// =========================================================================

#[tokio::test]
async fn point_03_second_instance_waits_2s_exits_nonzero_without_touching_socket() {
    let dir = unique_temp_dir("p03-lock");
    let state_dir = dir.join("state");
    let run_dir = dir.join("run");
    fs::create_dir_all(&state_dir).unwrap();
    fs::create_dir_all(&run_dir).unwrap();

    let mut first = std::process::Command::new(env!("CARGO_BIN_EXE_rouge-power"))
        .env("XDG_STATE_HOME", &state_dir)
        .env("XDG_RUNTIME_DIR", &run_dir)
        .env(
            "DBUS_SYSTEM_BUS_ADDRESS",
            "unix:path=/nonexistent/rouge-power-lock-test",
        )
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn first rouge-power");

    let sock = run_dir.join("rouge-power").join("power");
    let lock = run_dir.join("rouge-power").join("lock");
    for _ in 0..100 {
        if sock.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(sock.exists(), "first instance must bind socket");
    assert!(lock.exists(), "first instance must hold lock file");
    assert_eq!(fs::metadata(&lock).unwrap().permissions().mode() & 0o777, 0o600);

    // Spawn a second instance against the SAME $XDG_RUNTIME_DIR.
    let t0 = Instant::now();
    let second = tokio::process::Command::new(env!("CARGO_BIN_EXE_rouge-power"))
        .env("XDG_STATE_HOME", &state_dir)
        .env("XDG_RUNTIME_DIR", &run_dir)
        .env(
            "DBUS_SYSTEM_BUS_ADDRESS",
            "unix:path=/nonexistent/rouge-power-lock-test",
        )
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .await
        .expect("run second rouge-power");
    let elapsed = t0.elapsed();

    assert!(
        !second.status.success(),
        "second instance must exit non-zero when lock is held"
    );
    assert!(
        elapsed >= Duration::from_millis(1_800),
        "second instance should wait ~2 s before failing, waited {elapsed:?}"
    );
    assert!(
        sock.exists(),
        "second instance must NEVER unlink the first instance's socket"
    );
    assert!(
        first.try_wait().unwrap().is_none(),
        "first instance must keep running undisturbed"
    );

    // First instance's socket must still answer GetState!
    let py = r#"
import socket, sys
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.settimeout(3.0)
s.connect(sys.argv[1])
s.sendall(b'{"method":"com.rougeos.Power.GetState","parameters":{}}\0')
data = s.recv(4096)
assert b'"prefs"' in data, f"bad reply: {data!r}"
"#;
    let probe = tokio::process::Command::new("systemd-run")
        .args([
            "--user",
            "--scope",
            "--quiet",
            "--",
            "python3",
            "-c",
            py,
            sock.to_str().unwrap(),
        ])
        .output()
        .await
        .expect("probe first instance");
    assert!(
        probe.status.success(),
        "first instance must remain responsive: {}",
        String::from_utf8_lossy(&probe.stderr)
    );

    let _ = std::process::Command::new("kill")
        .args(["-TERM", &first.id().to_string()])
        .status();
    let _ = first.wait();
    let _ = fs::remove_dir_all(&dir);
}

// =========================================================================
// Points 23 & 24: State persistence, last_saved=None, failed save, quarantine
// =========================================================================

#[test]
fn point_24_state_quarantine_only_on_content_errors_not_permission_denied() {
    let dir = unique_temp_dir("p24-state");
    let default = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let mut store = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(store.current(), default);
    assert_eq!(store.last_saved(), None, "absent state.json -> last_saved is None");
    assert!(!store.is_read_only());

    // Point 23: First user choice EQUAL to startup default STILL writes state.json!
    store.commit(default).unwrap();
    assert!(dir.join(STATE_FILE).exists(), "first choice equal to default must write state.json");
    assert_eq!(store.last_saved(), Some(default));

    // Commit updated state and reload.
    let updated = PersistedState::from_parts(
        Preferences { auto_brightness: false, keyboard_idle_timeout_sec: 120 },
        7_500,
        2_000,
    );
    store.commit(updated).unwrap();
    let reloaded = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(reloaded.current(), updated);
    assert_eq!(reloaded.last_saved(), Some(updated));

    // Point 24: PermissionDenied (`chmod 0000`) leaves state.json UNTOUCHED
    // (NOT renamed to .unreadable!) and enters read_only_memory_mode saving nothing!
    fs::set_permissions(dir.join(STATE_FILE), fs::Permissions::from_mode(0o000)).unwrap();
    let mut ro_store = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert!(ro_store.is_read_only(), "PermissionDenied must enter read_only_memory_mode");
    assert_eq!(ro_store.current(), default);
    assert!(dir.join(STATE_FILE).exists(), "PermissionDenied must leave state.json intact");
    assert!(
        !dir.join(STATE_UNREADABLE_FILE).exists(),
        "PermissionDenied must NOT rename state.json to .unreadable"
    );
    // Saving in read_only_memory_mode updates memory only and never touches disk.
    ro_store.commit(updated).unwrap();
    assert!(dir.join(STATE_FILE).exists());
    assert!(!dir.join(STATE_UNREADABLE_FILE).exists());
    // Restore permissions and verify original contents were never overwritten!
    fs::set_permissions(dir.join(STATE_FILE), fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(
        parse_state(&fs::read(dir.join(STATE_FILE)).unwrap()).unwrap(),
        updated
    );

    // Content/type errors DO rename to state.json.unreadable:
    // 1. Corrupt JSON.
    fs::write(dir.join(STATE_FILE), b"{corrupt").unwrap();
    let rec1 = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(rec1.current(), default);
    assert!(!rec1.is_read_only());
    assert!(!dir.join(STATE_FILE).exists());
    assert_eq!(fs::read(dir.join(STATE_UNREADABLE_FILE)).unwrap(), b"{corrupt");

    // 2. Oversized (> 4 KiB -> InvalidData).
    fs::write(dir.join(STATE_FILE), vec![b'x'; STATE_MAX + 1]).unwrap();
    let rec2 = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(rec2.current(), default);
    assert!(!dir.join(STATE_FILE).exists());
    assert_eq!(fs::metadata(dir.join(STATE_UNREADABLE_FILE)).unwrap().len(), (STATE_MAX + 1) as u64);

    // 3. Unknown schema version.
    let bad_ver = br#"{"version":99,"auto_brightness":true,"keyboard_idle_timeout_sec":30,"display_manual_bps":5000,"keyboard_manual_bps":4000}"#;
    fs::write(dir.join(STATE_FILE), bad_ver).unwrap();
    let rec3 = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(rec3.current(), default);
    assert!(!dir.join(STATE_FILE).exists());
    assert_eq!(fs::read(dir.join(STATE_UNREADABLE_FILE)).unwrap(), bad_ver);

    // 4. Symlinked state.json -> symlink itself moved, target untouched.
    let target = dir.join("other.json");
    fs::write(&target, serde_json::to_vec(&updated).unwrap()).unwrap();
    symlink(&target, dir.join(STATE_FILE)).unwrap();
    let rec4 = StateStore::load_or_init(dir.clone(), default).unwrap();
    assert_eq!(rec4.current(), default);
    assert!(fs::symlink_metadata(dir.join(STATE_FILE)).is_err());
    assert!(fs::symlink_metadata(dir.join(STATE_UNREADABLE_FILE)).unwrap().file_type().is_symlink());
    assert!(target.exists());

    // Reject invalid payloads.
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

    // NotSaved / Unsure semantics.
    fn fail_not_saved(_: &Path, _: &str, _: &[u8], _: usize) -> Result<(), SaveError> {
        Err(SaveError::NotSaved(io::Error::other("disk full")))
    }
    let mut store_ns = StateStore::with_save_fn(dir.clone(), default, fail_not_saved);
    assert!(matches!(store_ns.commit(updated), Err(CommitError::NotSaved(_))));
    assert_eq!(store_ns.current(), default);
    assert!(!store_ns.is_broken());

    static SAVE_CALLS: AtomicUsize = AtomicUsize::new(0);
    fn fail_unsure(_: &Path, _: &str, _: &[u8], _: usize) -> Result<(), SaveError> {
        SAVE_CALLS.fetch_add(1, Ordering::SeqCst);
        Err(SaveError::Unsure(io::Error::other("dir fsync failed")))
    }
    let mut store_un = StateStore::with_save_fn(dir.clone(), default, fail_unsure);
    assert!(matches!(store_un.commit(updated), Err(CommitError::Unsure(_))));
    assert!(store_un.is_broken());
    assert!(matches!(store_un.commit(updated), Err(CommitError::Unsure(_))));
    assert_eq!(SAVE_CALLS.load(Ordering::SeqCst), 1);

    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn point_23_failed_save_preserves_newer_debounce_and_none_last_saved_writes_first_choice() {
    static FAIL_FIRST: AtomicBool = AtomicBool::new(true);
    static CALL_COUNT: AtomicUsize = AtomicUsize::new(0);

    fn fail_once_slow(dir: &Path, name: &str, data: &[u8], max: usize) -> Result<(), SaveError> {
        CALL_COUNT.fetch_add(1, Ordering::SeqCst);
        if FAIL_FIRST.swap(false, Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(80));
            return Err(SaveError::NotSaved(io::Error::other("transient error")));
        }
        rouge_peer::state::save(dir, name, data, max)
    }

    let dir = unique_temp_dir("p23-saver");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    assert_eq!(SAVE_DEBOUNCE, Duration::from_secs(1));

    // Part A: last_saved == None -> scheduling brightness EQUAL to `init` still arms
    // debounce and writes state.json!
    let mut saver_first =
        StateStore::with_save_fn_unsaved(dir.clone(), init, rouge_peer::state::save)
            .into_saver_with_debounce(Duration::from_millis(20));
    assert_eq!(saver_first.last_saved(), None);
    saver_first.schedule_brightness(init);
    let dl = saver_first
        .debounce_deadline()
        .expect("first choice matching startup level must still arm save when last_saved == None");
    tokio::time::sleep_until(dl).await;
    saver_first.start_save_if_due();
    let raw = saver_first.wait_raw().await;
    assert!(matches!(saver_first.finish_raw(raw), SaveFinish::Ok));
    assert_eq!(saver_first.last_saved(), Some(init));
    assert!(dir.join(STATE_FILE).exists());

    // Part B: Failed save (NotSaved) MUST NOT clear a newer waiting debounce!
    FAIL_FIRST.store(true, Ordering::SeqCst);
    CALL_COUNT.store(0, Ordering::SeqCst);
    let mut saver = StateStore::with_save_fn(dir.clone(), init, fail_once_slow)
        .into_saver_with_debounce(Duration::from_millis(40));

    let s1 = PersistedState::from_parts(Preferences::default(), 6_000, 4_000);
    saver.schedule_brightness(s1);
    let dl1 = saver.debounce_deadline().unwrap();
    tokio::time::sleep_until(dl1).await;
    saver.start_save_if_due();
    assert!(saver.has_in_flight());

    // While s1's failing save is in flight, a newer target s2 arrives!
    let s2 = PersistedState::from_parts(Preferences::default(), 7_700, 4_000);
    saver.schedule_brightness(s2);

    // Wait for s1 to fail with NotSaved.
    let raw1 = saver.wait_raw().await;
    assert!(matches!(saver.finish_raw(raw1), SaveFinish::NotSaved));
    // Newer waiting debounce MUST still be armed!
    let dl2 = saver
        .debounce_deadline()
        .expect("failed save must NOT clear newer waiting debounce deadline");
    tokio::time::sleep_until(dl2).await;
    saver.start_save_if_due();
    let raw2 = saver.wait_raw().await;
    assert!(matches!(saver.finish_raw(raw2), SaveFinish::Ok));
    assert_eq!(saver.last_saved(), Some(s2));
    assert_eq!(CALL_COUNT.load(Ordering::SeqCst), 2);
    let on_disk = StateStore::load_or_init(dir.clone(), init).unwrap().current();
    assert_eq!(on_disk, s2);

    let _ = fs::remove_dir_all(&dir);
}

// =========================================================================
// 5. Varlink parsing, oversized refusal, Subscribe coalescing, & rouge_peer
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
        Ok(VarlinkRequest::SetBrightness { target: Target::Display, level_bps: 7_500 })
    );
    assert_eq!(
        parse_request(
            br#"{"method":"com.rougeos.Power.StepBrightness","parameters":{"target":"keyboard","delta_bps":-500}}"#
        ),
        Ok(VarlinkRequest::StepBrightness { target: Target::Keyboard, delta_bps: -500 })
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
    let initial_snap = j313_engine(true, false).snapshot();
    let (state_tx, state_rx) = watch::channel(initial_snap);
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let permits = Arc::new(tokio::sync::Semaphore::new(varlink::MAX_SUBSCRIBERS));

    let handler = tokio::spawn(async move {
        while let Some(cmd) = cmd_rx.recv().await {
            if matches!(cmd.request, VarlinkRequest::GetState) {
                let _ = cmd
                    .reply_tx
                    .send(VarlinkReply::plain(state_reply_json(initial_snap, false)));
            }
        }
    });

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
    let reply = read_varlink_frame(&mut client, MESSAGE_MAX, READ_TIMEOUT).await.unwrap();
    assert!(String::from_utf8(reply).unwrap().contains("\"effective_bps\":5000"));
    drop(client);

    let (server_end, mut big_client) = UnixStream::pair().expect("socketpair");
    tokio::spawn(varlink::handle_authorized_connection(
        server_end,
        cmd_tx.clone(),
        state_rx.clone(),
        permits.clone(),
        shutdown_rx.clone(),
    ));
    let _ = big_client.write_all(&vec![b'a'; MESSAGE_MAX + 64]).await;
    let _ = big_client.write_all(&[0]).await;
    let err_reply = read_varlink_frame(&mut big_client, MESSAGE_MAX, READ_TIMEOUT).await.unwrap();
    assert!(String::from_utf8(err_reply).unwrap().contains("com.rougeos.Power.BadRequest"));
    drop(big_client);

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
    let first = read_varlink_frame(&mut sub, MESSAGE_MAX, READ_TIMEOUT).await.unwrap();
    assert!(String::from_utf8(first).unwrap().contains("\"continues\":true"));

    for i in 1u16..=20 {
        let mut s = initial_snap;
        s.display.effective_bps = 5_000 + i * 100;
        let _ = state_tx.send(s);
    }
    let coalesced = read_varlink_frame(&mut sub, MESSAGE_MAX, READ_TIMEOUT).await.unwrap();
    assert!(String::from_utf8(coalesced).unwrap().contains("\"effective_bps\":7000"));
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
                    let _ = cmd
                        .reply_tx
                        .send(VarlinkReply::plain(state_reply_json(initial_snap, false)));
                }
                VarlinkRequest::SetBrightness { level_bps, .. } => {
                    let _ = cmd
                        .reply_tx
                        .send(VarlinkReply::plain(effective_reply_json(level_bps)));
                }
                _ => {}
            }
        }
    });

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
for i in range(20):
    s = connect()
    s.sendall(b'{"method":"com.rougeos.Power.Subscribe","more":true}\0')
    assert '"continues":true' in recv_frame(s)
    s.close()
time.sleep(0.05)
s = connect()
s.sendall(b'{"method":"com.rougeos.Power.SetBrightness","parameters":{"target":"display","level_bps":6500}}\0')
assert '"effective_bps":6500' in recv_frame(s)
s.close()
subs = []
for i in range(8):
    s = connect()
    s.sendall(b'{"method":"com.rougeos.Power.Subscribe","more":true}\0')
    assert '"continues":true' in recv_frame(s)
    subs.append(s)
s9 = connect()
s9.sendall(b'{"method":"com.rougeos.Power.Subscribe","more":true}\0')
assert 'com.rougeos.Power.TooManySubscribers' in recv_frame(s9)
s9.close()
sg = connect()
sg.sendall(b'{"method":"com.rougeos.Power.GetState","parameters":{}}\0')
assert '"effective_bps":5000' in recv_frame(sg)
sg.close()
for s in subs:
    s.close()
"#;
    let out = tokio::process::Command::new("systemd-run")
        .args(["--user", "--scope", "--quiet", "--", "python3", "-c", py, sock_path.to_str().unwrap()])
        .output()
        .await
        .unwrap();
    assert!(out.status.success(), "stderr={}", String::from_utf8_lossy(&out.stderr));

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
    assert_eq!(fs::metadata(sock_path.parent().unwrap()).unwrap().permissions().mode() & 0o777, 0o700);
    assert_eq!(fs::metadata(&sock_path).unwrap().permissions().mode() & 0o777, 0o600);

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
                let _ = cmd
                    .reply_tx
                    .send(VarlinkReply::plain(state_reply_json(initial_snap, false)));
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

    let allow_out = tokio::process::Command::new("systemd-run")
        .args(["--user", "--scope", "--quiet", "--", "python3", "-c", py_client, sock_path.to_str().unwrap(), "call"])
        .output()
        .await
        .unwrap();
    assert!(allow_out.status.success());
    let allow_reply = String::from_utf8(allow_out.stdout).unwrap();
    assert!(allow_reply.contains("\"effective_bps\":5000") && allow_reply.ends_with('\0'));
    assert_eq!(handled_count.load(Ordering::SeqCst), 1);

    let fake_flatpak_unit = format!("app-flatpak-org.rouge.SandboxTest-{}", std::process::id());
    let refuse_sandbox = tokio::process::Command::new("systemd-run")
        .args(["--user", "--scope", "--quiet", "--unit", &fake_flatpak_unit, "--", "python3", "-c", py_client, sock_path.to_str().unwrap(), "silent"])
        .output()
        .await
        .unwrap();
    assert!(refuse_sandbox.status.success());
    assert_eq!(refuse_sandbox.stdout, format!("{NOT_ALLOWED_JSON}\0").as_bytes());
    assert_eq!(handled_count.load(Ordering::SeqCst), 1);

    let refuse_sock = dir.join("rouge-power").join("power-other-uid");
    let refuse_listener = bind_socket(&refuse_sock).unwrap();
    let (r_cmd_tx, mut r_cmd_rx) = mpsc::channel::<IncomingCommand>(4);
    let (_r_state_tx, r_state_rx) = watch::channel(initial_snap);
    let (r_shut_tx, r_shut_rx) = watch::channel(false);
    spawn_varlink_server(refuse_listener, my_uid.wrapping_add(1), r_cmd_tx, r_state_rx, r_shut_rx);

    let mut refused_client = UnixStream::connect(&refuse_sock).await.unwrap();
    let mut buf = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(2), refused_client.read_to_end(&mut buf))
        .await
        .unwrap();
    assert_eq!(buf, format!("{NOT_ALLOWED_JSON}\0").as_bytes());
    assert!(r_cmd_rx.try_recv().is_err());

    let _ = shutdown_tx.send(true);
    let _ = r_shut_tx.send(true);
    handler.abort();
    remove_socket(&sock_path);
    remove_socket(&refuse_sock);
    let _ = fs::remove_dir_all(&dir);
}

// =========================================================================
// Points 21 & 22: logind narrow inactive check, absent-at-start + restart, & spoof rejection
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
async fn point_22_mock_logind_inactive_session_and_narrow_error_classification() {
    let mk_err = |name: &str, text: &str| {
        zbus::Error::MethodError(
            zbus::names::OwnedErrorName::try_from(name).unwrap(),
            Some(text.into()),
            zbus::message::Message::method_call("/", "Ping").unwrap().build(&()).unwrap(),
        )
    };

    // Point 22: ONLY exact "Session is not in foreground" counts by text.
    let fg_denied = mk_err("org.freedesktop.DBus.Error.AccessDenied", "Session is not in foreground, refusing.");
    assert!(is_inactive_session_error(&fg_denied));

    // Other texts (even "Session is not active" or polkit denial) do NOT count by text;
    // AccessDenied re-reads Session.Active to decide!
    let other_text = mk_err("org.freedesktop.DBus.Error.AccessDenied", "Session is not active");
    assert!(!is_inactive_session_error(&other_text));
    assert!(matches!(
        classify_set_brightness_error(&other_text, Some(true)),
        BrightnessError::Other(_)
    ));
    assert!(matches!(
        classify_set_brightness_error(&other_text, Some(false)),
        BrightnessError::SessionInactive(_)
    ));

    let polkit_denied = mk_err("org.freedesktop.DBus.Error.AccessDenied", "not authorized by polkit");
    assert!(!is_inactive_session_error(&polkit_denied));
    assert!(matches!(
        classify_set_brightness_error(&polkit_denied, Some(true)),
        BrightnessError::Other(_)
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
    assert!(matches!(polkit_writer.write(&w_probe).await, WriteOutcome::Failed(_)));
    assert!(polkit_writer.is_active());
    polkit_writer.sink_mut().fail_with = None;
    assert_eq!(polkit_writer.write(&w_probe).await, WriteOutcome::Written);

    // Racing inactive enters inactive-wait with zero retries and one log line.
    let mut writer = LogindWriter::new(
        MockLogindSink {
            calls: Vec::new(),
            fail_with: Some(classify_set_brightness_error(&fg_denied, None)),
        },
        true,
    );
    let mut engine = j313_engine(true, false);
    let (_, writes1) = engine.set_brightness(Target::Display, 8_000, 100);
    assert_eq!(writer.write(&writes1[0]).await, WriteOutcome::EnteredInactive);
    engine.on_inactive_session_race(100);
    assert!(!writer.is_active());
    assert_eq!(writer.sink().calls.len(), 1);
    assert_eq!(writer.log_lines(), 1);
    for _ in 0..5 {
        assert_eq!(writer.write(&w_probe).await, WriteOutcome::SkippedInactive);
    }
    assert_eq!(writer.sink().calls.len(), 1);

    let mut map = HashMap::new();
    map.insert("Active".to_string(), OwnedValue::from(false));
    assert_eq!(
        extract_logind_events("org.freedesktop.login1.Session", &map),
        vec![LogindEvent::SessionActive(false)]
    );
}

#[tokio::test]
async fn point_21_logind_absent_at_start_and_restart_reconnects_and_writes_once() {
    let bus = PrivateDbus::start("p21-logind-reconnect").await;

    struct MockMgr {
        lid_closed: bool,
    }
    #[zbus::interface(name = "org.freedesktop.login1.Manager")]
    impl MockMgr {
        fn get_session(&self, _id: &str) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31").unwrap()
        }
        fn get_session_by_pid(&self, _pid: u32) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31").unwrap()
        }
        #[zbus(property)]
        fn lid_closed(&self) -> bool {
            self.lid_closed
        }
    }
    struct MockSess {
        writes: Arc<std::sync::Mutex<Vec<(String, String, u32)>>>,
    }
    #[zbus::interface(name = "org.freedesktop.login1.Session")]
    impl MockSess {
        fn set_brightness(&self, sub: &str, name: &str, raw: u32) {
            self.writes.lock().unwrap().push((sub.into(), name.into(), raw));
        }
        #[zbus(property)]
        fn active(&self) -> bool {
            true
        }
    }

    // Start logind writer BEFORE org.freedesktop.login1 exists on the bus!
    let client_conn = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .build()
        .await
        .unwrap();
    let (desired_tx, desired_rx) = watch::channel(DesiredHardwareTargets::default());
    let (ev_tx, mut ev_rx) = mpsc::channel(32);
    let (shut_tx, shut_rx) = watch::channel(false);

    let writer_task = tokio::spawn(run_logind_writer_with_conn(
        client_conn,
        desired_rx,
        ev_tx,
        shut_rx,
    ));
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert!(!writer_task.is_finished(), "writer task must stay alive watching NameOwnerChanged");

    let mut engine = j313_engine(true, false);
    let mut seq = 0u64;

    // 1. First org.freedesktop.login1 owner appears!
    let writes1 = Arc::new(std::sync::Mutex::new(Vec::new()));
    let owner1 = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .name("org.freedesktop.login1")
        .unwrap()
        .serve_at("/org/freedesktop/login1", MockMgr { lid_closed: false })
        .unwrap()
        .serve_at("/org/freedesktop/login1/session/_31", MockSess { writes: writes1.clone() })
        .unwrap()
        .build()
        .await
        .unwrap();

    let ev = tokio::time::timeout(Duration::from_secs(2), ev_rx.recv())
        .await
        .unwrap();
    assert_eq!(ev, Some(LogindEvent::Reconnected { active: true, lid_closed: false }));

    // Engine clears last_written_raw and emits targets once -> writer writes once!
    let to_write = engine.on_logind_reconnected(true, false, 100);
    assert_eq!(to_write.len(), 1, "display is in startup ALS hold; keyboard emitted once");
    seq += 1;
    desired_tx.send_modify(|s| {
        for w in &to_write {
            s.update_from_write(w, seq);
        }
    });
    let rep = tokio::time::timeout(Duration::from_secs(2), ev_rx.recv())
        .await
        .unwrap();
    assert!(matches!(rep, Some(LogindEvent::Write(WriteReport::Written { target: Target::Keyboard, .. }))));
    assert_eq!(writes1.lock().unwrap().len(), 1);

    // 2. Kill owner1 and start owner2 (simulates logind restart with LidClosed = true)!
    drop(owner1);
    tokio::time::sleep(Duration::from_millis(50)).await;
    let writes2 = Arc::new(std::sync::Mutex::new(Vec::new()));
    let owner2 = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .name("org.freedesktop.login1")
        .unwrap()
        .serve_at("/org/freedesktop/login1", MockMgr { lid_closed: true })
        .unwrap()
        .serve_at("/org/freedesktop/login1/session/_31", MockSess { writes: writes2.clone() })
        .unwrap()
        .build()
        .await
        .unwrap();

    let ev2 = tokio::time::timeout(Duration::from_secs(2), ev_rx.recv())
        .await
        .unwrap();
    assert_eq!(ev2, Some(LogindEvent::Reconnected { active: true, lid_closed: true }));
    let to_write2 = engine.on_logind_reconnected(true, true, 200);
    seq += 1;
    desired_tx.send_modify(|s| {
        for w in &to_write2 {
            s.update_from_write(w, seq);
        }
    });
    let rep2 = tokio::time::timeout(Duration::from_secs(2), ev_rx.recv())
        .await
        .unwrap();
    assert_eq!(
        rep2,
        Some(LogindEvent::Write(WriteReport::Written { target: Target::Keyboard, raw: 0 }))
    );
    assert_eq!(writes2.lock().unwrap().as_slice(), &[("leds".into(), "kbd_backlight".into(), 0)]);

    let _ = shut_tx.send(true);
    let _ = writer_task.await;
    drop(owner2);
    bus.stop().await;
}

#[tokio::test]
async fn dbus_signal_sender_verification_rejects_broadcast_and_unicast_spoofs() {
    let owner = OwnedUniqueName::try_from(":1.42").unwrap();
    assert!(sender_matches_owner(Some(":1.42"), Some(&owner)));
    assert!(!sender_matches_owner(Some(":1.99"), Some(&owner)));
    assert!(!sender_matches_owner(None, Some(&owner)));
    assert!(!sender_matches_owner(Some(":1.42"), None));

    let bus = PrivateDbus::start("dbus-sender").await;

    struct MockLogindManager;
    #[zbus::interface(name = "org.freedesktop.login1.Manager")]
    impl MockLogindManager {
        fn get_session(&self, _id: &str) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31").unwrap()
        }
        fn get_session_by_pid(&self, _pid: u32) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31").unwrap()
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
        .unwrap();

    let logind_conn = zbus::connection::Builder::address(bus.addr.as_str()).unwrap().build().await.unwrap();
    let logind_unique = logind_conn.unique_name().unwrap().to_string();
    let (_des_tx, des_rx) = watch::channel(DesiredHardwareTargets::default());
    let (logind_tx, mut logind_rx) = mpsc::channel(32);
    let (shut_tx, shut_rx) = watch::channel(false);
    let logind_task = tokio::spawn(run_logind_writer_with_conn(
        logind_conn,
        des_rx,
        logind_tx,
        shut_rx.clone(),
    ));
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), logind_rx.recv()).await.unwrap(),
        Some(LogindEvent::Reconnected { active: true, lid_closed: false })
    );

    let sensor_conn = zbus::connection::Builder::address(bus.addr.as_str()).unwrap().build().await.unwrap();
    let sensor_unique = sensor_conn.unique_name().unwrap().to_string();
    let sensor_transport = ZbusSensorTransport::connect_with_conn(sensor_conn).await.unwrap();
    let (_auto_tx, auto_rx) = watch::channel(SensorClaim::from(true));
    let (sensor_tx, mut sensor_rx) = mpsc::channel(16);
    let sensor_task = tokio::spawn(run_sensor_with_transport(
        sensor_transport,
        auto_rx,
        sensor_tx,
        shut_rx,
    ));
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), sensor_rx.recv()).await.unwrap(),
        Some(SensorEvent::Present(true))
    );
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), sensor_rx.recv()).await.unwrap(),
        Some(SensorEvent::LuxMlux(10_000))
    );

    // Spoofer sends broadcast + unicast spoofed signals -> ALL MUST be ignored!
    let spoofer = zbus::connection::Builder::address(bus.addr.as_str()).unwrap().build().await.unwrap();
    let empty: Vec<&str> = Vec::new();
    for dest in [None, Some(logind_unique.as_str())] {
        let mut lid_map: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
        lid_map.insert("LidClosed", zbus::zvariant::Value::Bool(true));
        spoofer
            .emit_signal(dest, "/org/freedesktop/login1", "org.freedesktop.DBus.Properties", "PropertiesChanged", &("org.freedesktop.login1.Manager", lid_map, &empty))
            .await
            .unwrap();
        let mut act_map: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
        act_map.insert("Active", zbus::zvariant::Value::Bool(false));
        spoofer
            .emit_signal(dest, "/org/freedesktop/login1/session/_31", "org.freedesktop.DBus.Properties", "PropertiesChanged", &("org.freedesktop.login1.Session", act_map, &empty))
            .await
            .unwrap();
    }
    for dest in [None, Some(sensor_unique.as_str())] {
        let mut als_map: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
        als_map.insert("LightLevel", zbus::zvariant::Value::F64(999.0));
        spoofer
            .emit_signal(dest, "/net/hadess/SensorProxy", "org.freedesktop.DBus.Properties", "PropertiesChanged", &("net.hadess.SensorProxy", als_map, &empty))
            .await
            .unwrap();
    }
    assert!(tokio::time::timeout(Duration::from_millis(250), logind_rx.recv()).await.is_err());
    assert!(tokio::time::timeout(Duration::from_millis(250), sensor_rx.recv()).await.is_err());

    // Legit owner signals MUST be accepted!
    let mut real_lid: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
    real_lid.insert("LidClosed", zbus::zvariant::Value::Bool(true));
    legit_owner
        .emit_signal(Option::<&str>::None, "/org/freedesktop/login1", "org.freedesktop.DBus.Properties", "PropertiesChanged", &("org.freedesktop.login1.Manager", real_lid, &empty))
        .await
        .unwrap();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), logind_rx.recv()).await.unwrap(),
        Some(LogindEvent::LidClosed(true))
    );

    let mut real_als: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
    real_als.insert("LightLevel", zbus::zvariant::Value::F64(42.0));
    legit_owner
        .emit_signal(Option::<&str>::None, "/net/hadess/SensorProxy", "org.freedesktop.DBus.Properties", "PropertiesChanged", &("net.hadess.SensorProxy", real_als, &empty))
        .await
        .unwrap();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), sensor_rx.recv()).await.unwrap(),
        Some(SensorEvent::LuxMlux(42_000))
    );

    let _ = shut_tx.send(true);
    let _ = logind_task.await;
    let _ = sensor_task.await;
    drop(spoofer);
    drop(legit_owner);
    bus.stop().await;
}

// =========================================================================
// Points 16, 17, 18, 19, 20: Sensor claim lifetime, duplicate owner, gating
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
async fn point_16_18_19_20_sensor_keeps_claim_past_3s_auto_gate_no_shutdown_release_and_lux_cap() {
    // Point 20: reject > 1_000_000 lux, NaN, negative, infinite.
    assert_eq!(f64_lux_to_mlux(12.345), Some(12_345));
    assert_eq!(f64_lux_to_mlux(0.0), Some(0));
    assert_eq!(f64_lux_to_mlux(1_000_000.0), Some(1_000_000_000));
    assert_eq!(f64_lux_to_mlux(1_000_000.1), None);
    assert_eq!(f64_lux_to_mlux(-1.0), None);
    assert_eq!(f64_lux_to_mlux(f64::NAN), None);
    assert_eq!(f64_lux_to_mlux(f64::INFINITY), None);

    // Point 18: auto_claim = false -> ZERO ClaimLight calls until flipped to true!
    let (sig_tx, sig_rx) = mpsc::channel(16);
    let stats = SensorStats::default();
    let mock = MockSensor {
        has_als: true,
        claim_hangs: false,
        initial_props: LightProperties {
            has_ambient_light: true,
            unit: "lux".into(),
            level: Some(0.0), // dark room / unpopulated initial reading
        },
        signals: sig_rx,
        stats: stats.clone(),
    };
    let (auto_tx, auto_rx) = watch::channel(SensorClaim::from(false));
    let (ev_tx, mut ev_rx) = mpsc::channel(16);
    let (shut_tx, shut_rx) = watch::channel(false);

    let task = tokio::spawn(run_sensor_with_transport(mock, auto_rx, ev_tx, shut_rx));
    // Read-only HasAmbientLight probe runs once even with auto_claim == false,
    // emitting Present(true) with ZERO ClaimLight calls!
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::Present(true)));
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(stats.has_als_calls.load(Ordering::SeqCst), 1);
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 0, "no ClaimLight when auto_claim == false");

    // Flip auto_claim = true -> claims ONCE (without re-reading HasAmbientLight)!
    auto_tx.send(SensorClaim::from(true)).unwrap();

    // Point 16: initial 0.0 lux waits 3 s, emits NoData ONCE, and KEEPS the claim alive!
    let start = tokio::time::Instant::now();
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::NoData));
    assert_eq!(start.elapsed(), CLAIM_TIMEOUT);
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 1);
    assert_eq!(stats.release_calls.load(Ordering::SeqCst), 0, "claim must stay alive past 3 s NoData");

    // Another 0.0 lux before first > 0 is ignored; then first reading > 0 starts automatic!
    sig_tx
        .send(ProxySignal::PropertiesChanged { has_ambient_light: None, unit: None, level: Some(0.0) })
        .await
        .unwrap();
    sig_tx
        .send(ProxySignal::PropertiesChanged { has_ambient_light: None, unit: None, level: Some(35.0) })
        .await
        .unwrap();
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::LuxMlux(35_000)));

    // Subsequent 0.0 lux IS emitted like any other reading (dark room)!
    sig_tx
        .send(ProxySignal::PropertiesChanged { has_ambient_light: None, unit: None, level: Some(0.0) })
        .await
        .unwrap();
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::LuxMlux(0)));

    // Point 19: Shutdown does NOT call ReleaseLight (closing D-Bus connection releases it).
    let _ = shut_tx.send(true);
    task.await.unwrap();
    assert_eq!(stats.release_calls.load(Ordering::SeqCst), 0, "no explicit ReleaseLight on shutdown");
}

#[tokio::test]
async fn point_17_duplicate_name_owner_changed_is_noop_and_restart_reclaims() {
    // 1. Unit check on apply_owner_change: duplicate owner is Unchanged!
    let mut tracked: Option<OwnedUniqueName> = None;
    assert_eq!(apply_owner_change(&mut tracked, ":1.10"), OwnerChange::Appeared);
    assert_eq!(apply_owner_change(&mut tracked, ":1.10"), OwnerChange::Unchanged);
    assert_eq!(apply_owner_change(&mut tracked, ""), OwnerChange::Lost);
    assert_eq!(apply_owner_change(&mut tracked, ""), OwnerChange::Unchanged);
    assert_eq!(apply_owner_change(&mut tracked, ":1.11"), OwnerChange::Appeared);

    // 2. Live private dbus-broker: verify no spurious Unavailable/re-claim when
    //    SensorProxy is already owned or restarts with a new unique name!
    let bus = PrivateDbus::start("p17-sensor").await;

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
        .serve_at("/net/hadess/SensorProxy", LiveSensor { initial_lux: 12.0, claims: claims1.clone() })
        .unwrap()
        .build()
        .await
        .unwrap();

    let client_conn = zbus::connection::Builder::address(bus.addr.as_str()).unwrap().build().await.unwrap();
    let transport = ZbusSensorTransport::connect_with_conn(client_conn).await.unwrap();
    let (_auto_tx, auto_rx) = watch::channel(SensorClaim::from(true));
    let (live_tx, mut live_rx) = mpsc::channel(16);
    let (live_shut_tx, live_shut_rx) = watch::channel(false);
    let live_task = tokio::spawn(run_sensor_with_transport(transport, auto_rx, live_tx, live_shut_rx));

    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), live_rx.recv()).await.unwrap(),
        Some(SensorEvent::Present(true))
    );
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), live_rx.recv()).await.unwrap(),
        Some(SensorEvent::LuxMlux(12_000))
    );
    assert_eq!(claims1.load(Ordering::SeqCst), 1);

    // Kill owner1 -> emits Unavailable, stays alive.
    drop(owner1);
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), live_rx.recv()).await.unwrap(),
        Some(SensorEvent::Unavailable)
    );

    // New owner2 appears -> probes HasAmbientLight, re-claims ONCE, and streams readings!
    let claims2 = Arc::new(AtomicUsize::new(0));
    let owner2 = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .name("net.hadess.SensorProxy")
        .unwrap()
        .serve_at("/net/hadess/SensorProxy", LiveSensor { initial_lux: 64.0, claims: claims2.clone() })
        .unwrap()
        .build()
        .await
        .unwrap();

    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), live_rx.recv()).await.unwrap(),
        Some(SensorEvent::Present(true))
    );
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), live_rx.recv()).await.unwrap(),
        Some(SensorEvent::LuxMlux(64_000))
    );
    assert_eq!(claims2.load(Ordering::SeqCst), 1);

    // No spurious events or re-claim after settling!
    assert!(tokio::time::timeout(Duration::from_millis(200), live_rx.recv()).await.is_err());
    assert_eq!(claims2.load(Ordering::SeqCst), 1);

    let _ = live_shut_tx.send(true);
    let _ = live_task.await;
    drop(owner2);
    bus.stop().await;
}

#[tokio::test]
async fn auto_brightness_false_reads_has_ambient_light_without_claiming_and_tracks_sensor_loss() {
    let dir = unique_temp_dir("auto-false-presence");
    // Persist state.json with auto_brightness = false.
    let saved = PersistedState::from_parts(
        Preferences {
            auto_brightness: false,
            keyboard_idle_timeout_sec: 30,
        },
        5_000,
        4_000,
    );
    let mut store = StateStore::load_or_init(dir.clone(), saved).unwrap();
    store.commit(saved).unwrap();
    let reloaded = StateStore::load_or_init(dir.clone(), saved).unwrap();
    assert!(!reloaded.current().auto_brightness);

    let profile = HardwareProfile::from_json_str(J313_PROFILE_JSON).unwrap();
    let caps = HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(bps_to_raw(4_000, 255)),
        panel_max_brightness: Some(512),
        panel_initial_raw: Some(bps_to_raw(5_000, 512)),
    };
    let engine = PowerEngine::new(profile, reloaded.current(), caps, true, false, 0).unwrap();
    assert!(!engine.wants_sensor_claim());
    // (a) Before SensorProxy answers -> auto_brightness_capable is None (JSON null).
    assert_eq!(engine.snapshot().auto_brightness_capable, None);
    assert!(
        state_reply_json(engine.snapshot(), false).contains("\"auto_brightness_capable\":null")
    );
    assert!(!engine.snapshot().display.auto_capable);

    // When no available light has a curve, auto_brightness_capable is Some(false) immediately.
    let no_light_eng = PowerEngine::new(
        HardwareProfile::generic_fallback(None, None),
        reloaded.current(),
        HardwareCapabilities::default(),
        true,
        false,
        0,
    )
    .unwrap();
    assert_eq!(no_light_eng.snapshot().auto_brightness_capable, Some(false));

    let (sig_tx, sig_rx) = mpsc::channel(8);
    let stats = SensorStats::default();
    let mock = MockSensor {
        has_als: true,
        claim_hangs: false,
        initial_props: LightProperties {
            has_ambient_light: true,
            unit: "lux".into(),
            level: Some(25.0),
        },
        signals: sig_rx,
        stats: stats.clone(),
    };

    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, mut state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, auto_claim_rx) = watch::channel(SensorClaim::from(engine.wants_sensor_claim()));
    let (_cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (sensor_tx, sensor_rx) = mpsc::channel::<SensorEvent>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let (shut_tx, shut_rx) = watch::channel(false);

    let sensor_task = tokio::spawn(run_sensor_with_transport(
        mock,
        auto_claim_rx,
        sensor_tx,
        shut_rx,
    ));
    let loop_task = tokio::spawn(run_service_loop(
        engine,
        reloaded.into_saver(),
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: None,
            sensor_rx: Some(sensor_rx),
            idle_rx: None,
            stop_rx,
        },
    ));

    // (b) state.json with auto_brightness = false + HasAmbientLight = true ->
    //     auto_brightness_capable == Some(true), display.auto_capable == true, ZERO ClaimLight calls!
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if state_rx.borrow_and_update().auto_brightness_capable == Some(true) {
                break;
            }
            state_rx.changed().await.unwrap();
        }
    })
    .await
    .expect("auto_brightness_capable must become Some(true) when HasAmbientLight == true");
    let snap = *state_rx.borrow();
    assert_eq!(snap.auto_brightness_capable, Some(true));
    assert!(snap.display.auto_capable);
    assert!(snap.keyboard.auto_capable);
    assert!(!snap.prefs.auto_brightness);
    assert_eq!(
        stats.claim_calls.load(Ordering::SeqCst),
        0,
        "must make ZERO ClaimLight calls while auto_brightness == false"
    );
    assert_eq!(stats.has_als_calls.load(Ordering::SeqCst), 1);

    // (c) ServiceLost (SensorProxy restart) MUST keep auto_brightness_capable == Some(true)
    //     so an open Settings page never flickers during a daemon restart, while
    //     sensor_state stays Unavailable!
    sig_tx.send(ProxySignal::ServiceLost).await.unwrap();
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert_eq!(
        state_rx.borrow().auto_brightness_capable,
        Some(true),
        "ServiceLost after HasAmbientLight == true must hold auto_brightness_capable == Some(true)"
    );
    assert!(state_rx.borrow().display.auto_capable);
    assert_eq!(state_rx.borrow().display.sensor_state, SensorState::Unavailable);
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 0);

    // (d) ServiceAppeared + explicit HasAmbientLight = false -> auto_brightness_capable == Some(false)!
    sig_tx.send(ProxySignal::ServiceAppeared).await.unwrap();
    tokio::time::sleep(Duration::from_millis(40)).await;
    sig_tx
        .send(ProxySignal::PropertiesChanged {
            has_ambient_light: Some(false),
            unit: None,
            level: None,
        })
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if state_rx.borrow_and_update().auto_brightness_capable == Some(false) {
                break;
            }
            state_rx.changed().await.unwrap();
        }
    })
    .await
    .expect("auto_brightness_capable must become Some(false) when HasAmbientLight becomes false");
    assert!(!state_rx.borrow().display.auto_capable);
    assert!(!state_rx.borrow().keyboard.auto_capable);
    assert_eq!(stats.claim_calls.load(Ordering::SeqCst), 0);

    // (e) Starting with sensor absent (initial probe Unavailable) -> auto_brightness_capable == Some(false)!
    let mut absent_eng = j313_engine(true, false);
    assert_eq!(absent_eng.snapshot().auto_brightness_capable, None);
    let _ = absent_eng.on_als_unavailable(100);
    assert_eq!(absent_eng.snapshot().auto_brightness_capable, Some(false));
    assert!(!absent_eng.snapshot().display.auto_capable);

    let _ = stop_tx.send(());
    let _ = shut_tx.send(true);
    let _ = loop_task.await;
    let _ = sensor_task.await;
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn varlink_idl_file_matches_service_interface() {
    let idl_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("com.rougeos.Power.varlink");
    let idl = fs::read_to_string(&idl_path).expect("com.rougeos.Power.varlink must exist");
    for required in [
        "interface com.rougeos.Power",
        "method GetState(",
        "method SetBrightness(",
        "method StepBrightness(",
        "method SetPreferences(",
        "method Subscribe(",
        "auto_brightness_capable: ?bool",
        "error NotAllowed ()",
        "error BadRequest ()",
        "error InvalidParameter ()",
        "error TooManySubscribers ()",
        "error Failed ()",
    ] {
        assert!(
            idl.contains(required),
            "com.rougeos.Power.varlink missing required entry: {required}"
        );
    }
}

// =========================================================================
// Wayland idle recreate + Real binary 5 s CPU test + socket path validation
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

    let mut engine = j313_engine(true, false);
    let _ = engine.set_keyboard_idle(true, 1_000);
    let _ = engine.flush_writes(3_000);
    assert!(engine.snapshot().keyboard.dimmed);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);

    update_idle_notification(&mut backend, &mut active, 60, &ev_tx);
    assert_eq!(backend.destroyed, vec![1]);
    assert_eq!(active, Some(2));
    assert_eq!(ev_rx.try_recv().unwrap(), WaylandIdleEvent::Resumed);

    let _ = engine.set_keyboard_idle(false, 4_000);
    let _ = engine.flush_writes(5_000);
    assert!(!engine.snapshot().keyboard.dimmed);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 4_000);

    let _ = engine.set_keyboard_idle(true, 6_000);
    let _ = engine.flush_writes(8_000);
    update_idle_notification(&mut backend, &mut active, 0, &ev_tx);
    assert_eq!(active, None);
    assert_eq!(ev_rx.try_recv().unwrap(), WaylandIdleEvent::Resumed);
}

#[tokio::test]
async fn real_binary_zero_busy_spin_under_50ms_cpu_in_5s() {
    // Sub-case A: NO sensor, NO Wayland, NO logind.
    let dir_a = unique_temp_dir("bin-cpu-nobus");
    let state_a = dir_a.join("state");
    let run_a = dir_a.join("run");
    fs::create_dir_all(&state_a).unwrap();
    fs::create_dir_all(&run_a).unwrap();

    let mut child_a = std::process::Command::new(env!("CARGO_BIN_EXE_rouge-power"))
        .env("XDG_STATE_HOME", &state_a)
        .env("XDG_RUNTIME_DIR", &run_a)
        .env("DBUS_SYSTEM_BUS_ADDRESS", "unix:path=/nonexistent/rouge-power-no-bus")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn rouge-power (no bus)");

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
    assert!(child_a.try_wait().unwrap().is_none());
    let cpu_a_ms = read_proc_cpu_ms(child_a.id()).saturating_sub(cpu_a_before);
    let _ = std::process::Command::new("kill").args(["-TERM", &child_a.id().to_string()]).status();
    let _ = child_a.wait();
    let _ = fs::remove_dir_all(&dir_a);
    assert!(cpu_a_ms < 50, "Sub-case A expected < 50 ms CPU in 5 s, got {cpu_a_ms} ms");

    // Sub-case B: Private system D-Bus with minimal mock org.freedesktop.login1.
    let bus = PrivateDbus::start("bin-cpu-bus").await;
    struct IdleMockMgr;
    #[zbus::interface(name = "org.freedesktop.login1.Manager")]
    impl IdleMockMgr {
        fn get_session(&self, _id: &str) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31").unwrap()
        }
        fn get_session_by_pid(&self, _pid: u32) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/_31").unwrap()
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
        .unwrap();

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
    assert!(child_b.try_wait().unwrap().is_none());
    let cpu_b_ms = read_proc_cpu_ms(child_b.id()).saturating_sub(cpu_b_before);
    let _ = std::process::Command::new("kill").args(["-TERM", &child_b.id().to_string()]).status();
    let _ = child_b.wait();
    let _ = fs::remove_dir_all(&dir_b);
    drop(_owner);
    bus.stop().await;
    assert!(cpu_b_ms < 50, "Sub-case B expected < 50 ms CPU in 5 s, got {cpu_b_ms} ms");
}

#[tokio::test]
async fn inflight_write_race_100_50_100_recovers_for_display_and_keyboard() {
    use std::sync::Mutex;

    struct GatedSlowSink {
        /// Recorded hardware writes in order: (subsystem, raw).
        writes: Arc<Mutex<Vec<(String, u32)>>>,
        /// Per-subsystem gate: first write to each subsystem notifies `entered`
        /// and waits on `release` before completing.
        disp_entered: Arc<tokio::sync::Notify>,
        disp_release: Arc<tokio::sync::Notify>,
        disp_gated: AtomicBool,
        kbd_entered: Arc<tokio::sync::Notify>,
        kbd_release: Arc<tokio::sync::Notify>,
        kbd_gated: AtomicBool,
    }

    impl BrightnessSink for GatedSlowSink {
        async fn set_brightness<'a>(
            &'a mut self,
            subsystem: &'a str,
            _name: &'a str,
            raw: u32,
        ) -> Result<(), BrightnessError> {
            if subsystem == "backlight" && !self.disp_gated.swap(true, Ordering::SeqCst) {
                self.disp_entered.notify_one();
                self.disp_release.notified().await;
            } else if subsystem == "leds" && !self.kbd_gated.swap(true, Ordering::SeqCst) {
                self.kbd_entered.notify_one();
                self.kbd_release.notified().await;
            }
            self.writes.lock().unwrap().push((subsystem.to_string(), raw));
            Ok(())
        }
    }

    let dir = unique_temp_dir("inflight-100-50-100");
    let profile = HardwareProfile::from_json_str(J313_PROFILE_JSON).unwrap();
    // Start both display (raw 512) and keyboard (raw 255) at 100% with auto_brightness = false.
    let init = PersistedState::from_parts(
        Preferences {
            auto_brightness: false,
            keyboard_idle_timeout_sec: 30,
        },
        10_000,
        10_000,
    );
    let caps = HardwareCapabilities {
        kbd_max_brightness: Some(255),
        kbd_initial_raw: Some(255),
        panel_max_brightness: Some(512),
        panel_initial_raw: Some(512),
    };
    let engine = PowerEngine::new(profile, init, caps, true, false, 0).unwrap();
    let saver = StateStore::with_save_fn(dir.clone(), init, rouge_peer::state::save).into_saver();

    let writes_log = Arc::new(Mutex::new(Vec::<(String, u32)>::new()));
    let disp_entered = Arc::new(tokio::sync::Notify::new());
    let disp_release = Arc::new(tokio::sync::Notify::new());
    let kbd_entered = Arc::new(tokio::sync::Notify::new());
    let kbd_release = Arc::new(tokio::sync::Notify::new());

    let sink = GatedSlowSink {
        writes: writes_log.clone(),
        disp_entered: disp_entered.clone(),
        disp_release: disp_release.clone(),
        disp_gated: AtomicBool::new(false),
        kbd_entered: kbd_entered.clone(),
        kbd_release: kbd_release.clone(),
        kbd_gated: AtomicBool::new(false),
    };

    let (desired_tx, desired_rx) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, _state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(false));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(32);
    let (logind_tx, logind_rx) = mpsc::channel::<LogindEvent>(32);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let (shut_tx, shut_rx) = watch::channel(false);

    let writer_task = tokio::spawn(run_writer_with_sink(
        LogindWriter::new(sink, true),
        desired_rx,
        logind_tx,
        shut_rx,
    ));
    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: Some(logind_rx),
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));

    let send_set = |target: Target, level_bps: u16| {
        let tx = cmd_tx.clone();
        async move {
            let (reply_tx, reply_rx) = oneshot::channel();
            tx.send(IncomingCommand {
                request: VarlinkRequest::SetBrightness { target, level_bps },
                reply_tx,
            })
            .await
            .unwrap();
            let _ = reply_rx.await.unwrap();
        }
    };

    // 1. Display: 100% (512) -> 50% (256, held in flight) -> 100% (512) -> release!
    send_set(Target::Display, 5_000).await;
    tokio::time::timeout(Duration::from_secs(2), disp_entered.notified())
        .await
        .expect("display 50% write entered slow sink");
    send_set(Target::Display, 10_000).await;
    disp_release.notify_one();

    // Wait until display's follow-up 100% (raw 512) write lands!
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            let last_disp = writes_log
                .lock()
                .unwrap()
                .iter()
                .rev()
                .find(|(s, _)| s == "backlight")
                .map(|(_, r)| *r);
            if last_disp == Some(512) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("display must recover to 100% (raw 512) after 100 -> 50 -> 100 in-flight race");

    // 2. Keyboard: 100% (255) -> 50% (128, held in flight) -> 100% (255) -> release!
    send_set(Target::Keyboard, 5_000).await;
    tokio::time::timeout(Duration::from_secs(2), kbd_entered.notified())
        .await
        .expect("keyboard 50% write entered slow sink");
    send_set(Target::Keyboard, 10_000).await;
    kbd_release.notify_one();

    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            let last_kbd = writes_log
                .lock()
                .unwrap()
                .iter()
                .rev()
                .find(|(s, _)| s == "leds")
                .map(|(_, r)| *r);
            if last_kbd == Some(255) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("keyboard must recover to 100% (raw 255) after 100 -> 50 -> 100 in-flight race");

    let recorded = writes_log.lock().unwrap().clone();
    assert_eq!(
        recorded,
        vec![
            ("backlight".to_string(), 256),
            ("backlight".to_string(), 512),
            ("leds".to_string(), 128),
            ("leds".to_string(), 255),
        ],
        "expected exact 50% then 100% recovery sequence for both lights"
    );

    let _ = stop_tx.send(());
    let _ = shut_tx.send(true);
    let _ = loop_task.await;
    let _ = writer_task.await;
    let _ = fs::remove_dir_all(&dir);
}

// =========================================================================
// Final-round A (unified saver), B1-B3/B7, C1-C2, and D (bus disconnect)
// =========================================================================

#[tokio::test]
async fn saver_a1_set_preferences_while_brightness_save_in_flight() {
    fn slow_save_200ms(dir: &Path, name: &str, data: &[u8], max: usize) -> Result<(), SaveError> {
        std::thread::sleep(Duration::from_millis(200));
        rouge_peer::state::save(dir, name, data, max)
    }

    let dir = unique_temp_dir("saver-a1");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver = StateStore::with_save_fn(dir.clone(), init, slow_save_200ms)
        .into_saver_with_debounce(Duration::from_millis(20));
    let engine = j313_engine(true, false);

    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(true));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();

    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: None,
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));

    // Trigger brightness save and wait until it is in flight on the saver thread.
    let (b_tx, b_rx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::SetBrightness { target: Target::Display, level_bps: 7_200 },
            reply_tx: b_tx,
        })
        .await
        .unwrap();
    let _ = b_rx.await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;

    // Now send SetPreferences WHILE the brightness save is in flight!
    let (p_tx, p_rx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::SetPreferences(SetPreferencesParams {
                auto_brightness: Some(false),
                keyboard_idle_timeout_sec: Some(90),
            }),
            reply_tx: p_tx,
        })
        .await
        .unwrap();

    // Must reply cleanly once saved (never hangs, never loses the preference).
    let pref_reply = tokio::time::timeout(Duration::from_secs(2), p_rx)
        .await
        .expect("SetPreferences must complete after in-flight brightness save")
        .unwrap();
    assert!(pref_reply.json.contains("\"auto_brightness\":false"));
    assert!(pref_reply.json.contains("\"keyboard_idle_timeout_sec\":90"));
    assert_eq!(state_rx.borrow().display.manual_bps, 7_200);

    let on_disk = StateStore::load_or_init(dir.clone(), init).unwrap().current();
    assert!(!on_disk.auto_brightness);
    assert_eq!(on_disk.keyboard_idle_timeout_sec, 90);
    assert_eq!(on_disk.display_manual_bps, 7_200);

    let _ = stop_tx.send(());
    assert!(!loop_task.await.unwrap());
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn saver_a2_set_brightness_while_preferences_save_in_flight() {
    fn slow_save_250ms(dir: &Path, name: &str, data: &[u8], max: usize) -> Result<(), SaveError> {
        std::thread::sleep(Duration::from_millis(250));
        rouge_peer::state::save(dir, name, data, max)
    }

    let dir = unique_temp_dir("saver-a2");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver = StateStore::with_save_fn(dir.clone(), init, slow_save_250ms)
        .into_saver_with_debounce(Duration::from_millis(30));
    let engine = j313_engine(true, false);

    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(true));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();

    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: None,
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));

    // Start slow SetPreferences save.
    let (p_tx, p_rx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::SetPreferences(SetPreferencesParams {
                auto_brightness: Some(false),
                keyboard_idle_timeout_sec: None,
            }),
            reply_tx: p_tx,
        })
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(30)).await;

    // While SetPreferences is saving, set brightness -> replies immediately AND is persisted!
    let (b_tx, b_rx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::SetBrightness { target: Target::Display, level_bps: 8_400 },
            reply_tx: b_tx,
        })
        .await
        .unwrap();
    let b_reply = tokio::time::timeout(Duration::from_millis(100), b_rx).await.unwrap().unwrap();
    assert!(b_reply.json.contains("\"effective_bps\":8400"));

    // Wait for SetPreferences reply, then wait for follow-up brightness save to land on disk.
    let p_reply = tokio::time::timeout(Duration::from_secs(2), p_rx).await.unwrap().unwrap();
    assert!(p_reply.json.contains("\"auto_brightness\":false"));
    assert_eq!(state_rx.borrow().display.manual_bps, 8_400);

    tokio::time::sleep(Duration::from_millis(400)).await;
    let on_disk = StateStore::load_or_init(dir.clone(), init).unwrap().current();
    assert!(!on_disk.auto_brightness);
    assert_eq!(on_disk.display_manual_bps, 8_400, "brightness changed during pref save must be persisted");

    let _ = stop_tx.send(());
    assert!(!loop_task.await.unwrap());
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn saver_a3_shutdown_flush_during_inflight_brightness_and_preference_saves() {
    fn slow_save_150ms(dir: &Path, name: &str, data: &[u8], max: usize) -> Result<(), SaveError> {
        std::thread::sleep(Duration::from_millis(150));
        rouge_peer::state::save(dir, name, data, max)
    }

    // Case 1: Shutdown during an in-flight brightness save with a newer brightness pending.
    let dir1 = unique_temp_dir("saver-a3-bright");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver1 = StateStore::with_save_fn(dir1.clone(), init, slow_save_150ms)
        .into_saver_with_debounce(Duration::from_millis(15));
    let engine1 = j313_engine(true, false);
    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, _) = watch::channel(engine1.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(true));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();

    let loop1 = tokio::spawn(run_service_loop(
        engine1,
        saver1,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: None,
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));
    let (t1, r1) = oneshot::channel();
    cmd_tx.send(IncomingCommand { request: VarlinkRequest::SetBrightness { target: Target::Display, level_bps: 6_100 }, reply_tx: t1 }).await.unwrap();
    let _ = r1.await;
    tokio::time::sleep(Duration::from_millis(40)).await; // 6100 now in flight
    let (t2, r2) = oneshot::channel();
    cmd_tx.send(IncomingCommand { request: VarlinkRequest::SetBrightness { target: Target::Display, level_bps: 9_300 }, reply_tx: t2 }).await.unwrap();
    let _ = r2.await;
    let _ = stop_tx.send(()); // SIGTERM while 6100 is in flight and 9300 is newest!
    assert!(!loop1.await.unwrap());
    assert_eq!(StateStore::load_or_init(dir1.clone(), init).unwrap().current().display_manual_bps, 9_300);
    let _ = fs::remove_dir_all(&dir1);

    // Case 2: Shutdown during an in-flight SetPreferences save with a newer brightness pending ->
    // waiter is answered AND newest state lands on disk!
    let dir2 = unique_temp_dir("saver-a3-prefs");
    let saver2 = StateStore::with_save_fn(dir2.clone(), init, slow_save_150ms)
        .into_saver_with_debounce(Duration::from_millis(500));
    let engine2 = j313_engine(true, false);
    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, _) = watch::channel(engine2.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(true));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();

    let loop2 = tokio::spawn(run_service_loop(
        engine2,
        saver2,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: None,
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));
    let (ptx, prx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::SetPreferences(SetPreferencesParams {
                auto_brightness: Some(false),
                keyboard_idle_timeout_sec: Some(45),
            }),
            reply_tx: ptx,
        })
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(30)).await;
    let (btx, brx) = oneshot::channel();
    cmd_tx.send(IncomingCommand { request: VarlinkRequest::SetBrightness { target: Target::Display, level_bps: 8_800 }, reply_tx: btx }).await.unwrap();
    let _ = brx.await;
    let _ = stop_tx.send(()); // Shutdown during in-flight SetPreferences!
    assert!(!loop2.await.unwrap());
    let p_reply = tokio::time::timeout(Duration::from_secs(1), prx).await.unwrap().unwrap();
    assert!(p_reply.json.contains("\"auto_brightness\":false"));
    let final_disk = StateStore::load_or_init(dir2.clone(), init).unwrap().current();
    assert!(!final_disk.auto_brightness);
    assert_eq!(final_disk.keyboard_idle_timeout_sec, 45);
    assert_eq!(final_disk.display_manual_bps, 8_800);
    let _ = fs::remove_dir_all(&dir2);
}

#[tokio::test]
async fn saver_a4_not_saved_replies_failed_and_keeps_preference_in_memory() {
    fn always_not_saved(_: &Path, _: &str, _: &[u8], _: usize) -> Result<(), SaveError> {
        Err(SaveError::NotSaved(io::Error::other("ENOSPC")))
    }

    let dir = unique_temp_dir("saver-a4");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver = StateStore::with_save_fn(dir.clone(), init, always_not_saved).into_saver();
    let engine = j313_engine(true, false);

    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(true));
    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();

    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: None,
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));

    let (ptx, prx) = oneshot::channel();
    cmd_tx
        .send(IncomingCommand {
            request: VarlinkRequest::SetPreferences(SetPreferencesParams {
                auto_brightness: Some(false),
                keyboard_idle_timeout_sec: Some(120),
            }),
            reply_tx: ptx,
        })
        .await
        .unwrap();

    let reply = tokio::time::timeout(Duration::from_secs(2), prx).await.unwrap().unwrap();
    assert!(
        reply.json.contains("com.rougeos.Power.Failed"),
        "NotSaved must answer waiter with Failed; got {}",
        reply.json
    );
    // Preference change holds in memory until sign-out!
    assert!(!state_rx.borrow().prefs.auto_brightness);
    assert_eq!(state_rx.borrow().prefs.keyboard_idle_timeout_sec, 120);

    let _ = stop_tx.send(());
    assert!(!loop_task.await.unwrap());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn b1_b2_b3_c2_auto_off_clears_als_and_keeps_levels_kbd_step_uses_target_and_idle_zero_ignores_idled() {
    let mut engine = j313_engine(true, false);

    // Room 1: 100 lux -> display 5200 bps, keyboard suppressed (0 bps after 1200 ms fade_out).
    let _ = engine.on_als_lux_mlux(100_000, 1_000);
    let _ = engine.flush_writes(2_500);
    assert_eq!(engine.snapshot().display.effective_bps, 5_200);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);

    // B2: Turning auto_brightness OFF keeps display at 5200 (never jumps back to 5000).
    let _ = engine.set_preferences(Some(false), None, 2_600);
    assert_eq!(engine.snapshot().display.effective_bps, 5_200);
    assert_eq!(engine.snapshot().display.manual_bps, 5_200);

    // B1: Turning auto_brightness back ON immediately in a dark room (8 lux):
    // because ALS history was cleared on OFF, the VERY FIRST reading at 8 lux
    // locks EMA immediately to 8 lux (zero carryover from 100 lux!) and moves both lights!
    let _ = engine.set_preferences(Some(true), None, 2_700);
    let _ = engine.on_als_lux_mlux(8_000, 2_800);
    let _ = engine.flush_writes(4_000);
    assert_eq!(engine.snapshot().display.effective_bps, 1_336);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_500);

    // B2 while keyboard is idle: turning auto OFF saves awake target (5500), NOT 0!
    let _ = engine.set_keyboard_idle(true, 4_500);
    let _ = engine.flush_writes(6_000);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 0);
    let _ = engine.set_preferences(Some(false), None, 6_100);
    assert_eq!(engine.snapshot().keyboard.manual_bps, 5_500);

    // B3: Keyboard StepBrightness during fade-in from idle (0 -> 5500 over 350 ms)
    // starts from fade_target_bps (5500), NOT current_bps (~786)!
    let _ = engine.set_keyboard_idle(false, 7_000);
    let _ = engine.flush_writes(7_050); // early in fade-in: current_bps ~ 786
    assert!(engine.snapshot().keyboard.effective_bps < 1_500);
    let (stepped_kbd, _) = engine.step_brightness(Target::Keyboard, -500, 7_050);
    assert_eq!(
        stepped_kbd, 5_000,
        "keyboard StepBrightness during wake fade-in must step from fade_target_bps (5500 -> 5000)"
    );

    // C2: When keyboard_idle_timeout_sec == 0, WaylandIdleEvent::Idled is ignored!
    let _ = engine.set_preferences(None, Some(0), 8_000);
    let idle_writes = engine.set_keyboard_idle(true, 8_100);
    assert!(idle_writes.is_empty());
    assert!(!engine.snapshot().keyboard.dimmed);
    assert_eq!(engine.snapshot().keyboard.effective_bps, 5_000);
}

#[test]
fn b7_profiles_ambiguous_match_and_unreadable_dir_fall_back_to_generic() {
    let root = unique_temp_dir("b7-profiles");
    let dir_ok = root.join("ok");
    let dir_bad = root.join("unreadable");
    fs::create_dir_all(&dir_ok).unwrap();
    fs::create_dir_all(&dir_bad).unwrap();

    // Two distinct profile IDs claiming the same compatible ("apple,j313").
    fs::write(dir_ok.join("a.json"), J313_PROFILE_JSON).unwrap();
    fs::write(
        dir_ok.join("b.json"),
        J313_PROFILE_JSON.replace(r#""id": "apple-j313""#, r#""id": "apple-j313-dup""#),
    )
    .unwrap();
    fs::set_permissions(&dir_bad, fs::Permissions::from_mode(0o000)).unwrap();

    // Runtime loader skips the unreadable dir cleanly without failing!
    let loaded = load_profiles_from_dirs(&[dir_bad.clone(), dir_ok.clone()], false)
        .expect("unreadable dir must be skipped at runtime");
    assert_eq!(loaded.len(), 2);

    // Ambiguous match returns None (generic fallback) instead of failing startup!
    let resolved = resolve_profile_lenient(&[dir_bad.clone(), dir_ok.clone()], &["apple,j313".into()]);
    assert!(resolved.is_none(), "ambiguous match must fall back to generic profile");

    fs::set_permissions(&dir_bad, fs::Permissions::from_mode(0o700)).unwrap();
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test(start_paused = true)]
async fn c1_sensor_releases_light_on_claim_timeout_and_auto_off_during_claim() {
    // Sub-case 1: ClaimLight times out at 3 s -> calls release_light once!
    let (_sig_tx1, sig_rx1) = mpsc::channel(4);
    let stats1 = SensorStats::default();
    let mock1 = MockSensor {
        has_als: true,
        claim_hangs: true,
        initial_props: LightProperties { has_ambient_light: true, unit: String::new(), level: None },
        signals: sig_rx1,
        stats: stats1.clone(),
    };
    let (_auto_tx1, auto_rx1) = watch::channel(SensorClaim::from(true));
    let (ev_tx1, mut ev_rx1) = mpsc::channel(8);
    let (shut_tx1, shut_rx1) = watch::channel(false);
    let t1 = tokio::spawn(run_sensor_with_transport(mock1, auto_rx1, ev_tx1, shut_rx1));
    assert_eq!(ev_rx1.recv().await, Some(SensorEvent::Present(true)));
    assert_eq!(ev_rx1.recv().await, Some(SensorEvent::NoData));
    assert_eq!(stats1.release_calls.load(Ordering::SeqCst), 1, "must call release_light on ClaimLight timeout");
    let _ = shut_tx1.send(true);
    let _ = t1.await;

    // Sub-case 2: auto_claim flips false DURING hanging ClaimLight -> calls release_light once!
    let (_sig_tx2, sig_rx2) = mpsc::channel(4);
    let stats2 = SensorStats::default();
    let mock2 = MockSensor {
        has_als: true,
        claim_hangs: true,
        initial_props: LightProperties { has_ambient_light: true, unit: String::new(), level: None },
        signals: sig_rx2,
        stats: stats2.clone(),
    };
    let (auto_tx2, auto_rx2) = watch::channel(SensorClaim::from(true));
    let (ev_tx2, mut ev_rx2) = mpsc::channel(8);
    let (shut_tx2, shut_rx2) = watch::channel(false);
    let t2 = tokio::spawn(run_sensor_with_transport(mock2, auto_rx2, ev_tx2, shut_rx2));
    assert_eq!(ev_rx2.recv().await, Some(SensorEvent::Present(true)));
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(stats2.claim_calls.load(Ordering::SeqCst), 1);
    auto_tx2.send(SensorClaim::from(false)).unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(stats2.release_calls.load(Ordering::SeqCst), 1, "must call release_light when auto turns off during ClaimLight");
    let _ = shut_tx2.send(true);
    let _ = t2.await;
}

#[tokio::test]
async fn d_bus_disconnect_exits_service_loop_with_failure() {
    let bus = PrivateDbus::start("d-bus-drop").await;
    let client_conn = zbus::connection::Builder::address(bus.addr.as_str())
        .unwrap()
        .build()
        .await
        .unwrap();

    let dir = unique_temp_dir("d-bus-drop-state");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver = StateStore::with_save_fn(dir.clone(), init, rouge_peer::state::save).into_saver();
    let engine = j313_engine(true, false);

    let (desired_tx, desired_rx) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, _) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, _) = watch::channel(SensorClaim::from(true));
    let (_cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(8);
    let (logind_tx, logind_rx) = mpsc::channel::<LogindEvent>(16);
    let (_stop_tx, stop_rx) = oneshot::channel::<()>();
    let (shut_tx, shut_rx) = watch::channel(false);

    let writer_task = tokio::spawn(run_logind_writer_with_conn(
        client_conn,
        desired_rx,
        logind_tx,
        shut_rx,
    ));
    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: Some(logind_rx),
            sensor_rx: None,
            idle_rx: None,
            stop_rx,
        },
    ));

    tokio::time::sleep(Duration::from_millis(80)).await;
    // Kill the established private D-Bus broker -> loop MUST exit with failure!
    bus.stop().await;
    let exit_failure = tokio::time::timeout(Duration::from_secs(3), loop_task)
        .await
        .expect("service loop must exit when established D-Bus disconnects")
        .unwrap();
    assert!(exit_failure, "bus disconnect must exit non-zero for restart");

    let _ = shut_tx.send(true);
    let _ = writer_task.await;
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn sensor_toggle_auto_off_and_on_retries_after_claim_failure() {
    struct FailOnceClaimSensor {
        fail_next_claim: AtomicBool,
        claim_calls: Arc<AtomicUsize>,
        has_als_calls: Arc<AtomicUsize>,
        signals: mpsc::Receiver<ProxySignal>,
    }
    impl SensorTransport for FailOnceClaimSensor {
        async fn has_ambient_light(&mut self) -> Result<bool, String> {
            self.has_als_calls.fetch_add(1, Ordering::SeqCst);
            Ok(true)
        }
        async fn claim_light(&mut self) -> Result<(), String> {
            self.claim_calls.fetch_add(1, Ordering::SeqCst);
            if self.fail_next_claim.swap(false, Ordering::SeqCst) {
                Err("transient busy".into())
            } else {
                Ok(())
            }
        }
        async fn release_light(&mut self) -> Result<(), String> {
            Ok(())
        }
        async fn read_light_properties(&mut self) -> Result<LightProperties, String> {
            Ok(LightProperties {
                has_ambient_light: true,
                unit: "lux".into(),
                level: Some(25.0),
            })
        }
        async fn next_signal(&mut self) -> Option<ProxySignal> {
            self.signals.recv().await
        }
    }

    let (sig_tx, sig_rx) = mpsc::channel(8);
    let claim_calls = Arc::new(AtomicUsize::new(0));
    let has_als_calls = Arc::new(AtomicUsize::new(0));
    let sensor = FailOnceClaimSensor {
        fail_next_claim: AtomicBool::new(true),
        claim_calls: claim_calls.clone(),
        has_als_calls: has_als_calls.clone(),
        signals: sig_rx,
    };
    let (auto_tx, auto_rx) = watch::channel(SensorClaim::from(true));
    let (ev_tx, mut ev_rx) = mpsc::channel(16);
    let (shut_tx, shut_rx) = watch::channel(false);

    let task = tokio::spawn(run_sensor_with_transport(sensor, auto_rx, ev_tx, shut_rx));

    // Initial claim fails -> emits Present(true), then NoData, and stays in watch mode without looping.
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::Present(true)));
    assert_eq!(ev_rx.recv().await, Some(SensorEvent::NoData));
    assert_eq!(claim_calls.load(Ordering::SeqCst), 1);

    // Toggling auto_brightness OFF clears the refusal; toggling ON retries ClaimLight
    // without needlessly re-probing HasAmbientLight on the same SensorProxy owner!
    auto_tx.send(SensorClaim::from(false)).unwrap();
    tokio::time::sleep(Duration::from_millis(40)).await;
    assert_eq!(claim_calls.load(Ordering::SeqCst), 1);

    auto_tx.send(SensorClaim::from(true)).unwrap();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), ev_rx.recv()).await.unwrap(),
        Some(SensorEvent::LuxMlux(25_000))
    );
    assert_eq!(claim_calls.load(Ordering::SeqCst), 2);
    assert_eq!(has_als_calls.load(Ordering::SeqCst), 1);

    // Subsequent readings stream cleanly!
    sig_tx
        .send(ProxySignal::PropertiesChanged {
            has_ambient_light: None,
            unit: None,
            level: Some(60.0),
        })
        .await
        .unwrap();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), ev_rx.recv()).await.unwrap(),
        Some(SensorEvent::LuxMlux(60_000))
    );

    let _ = shut_tx.send(true);
    let _ = task.await;
}

#[test]
fn stale_als_reading_while_auto_off_does_not_pollute_next_room_ema() {
    let mut engine = j313_engine(true, false);
    // Switch auto_brightness OFF.
    let _ = engine.set_preferences(Some(false), None, 100);
    assert!(!engine.snapshot().prefs.auto_brightness);

    // Feed a stale already-queued 500 lux reading while auto is OFF ->
    // notes sensor presence only, zero writes, does NOT pollute smoothed_mlux!
    let w_stale = engine.on_als_lux_mlux(500_000, 200);
    assert!(w_stale.is_empty());
    assert_eq!(engine.snapshot().auto_brightness_capable, Some(true));
    assert_eq!(engine.snapshot().display.effective_bps, 5_000);

    // Switch auto_brightness back ON and feed 10 lux (10_000 mlux) ->
    // MUST lock directly to 10_000 mlux (display 1420 bps), NOT EMA-averaged
    // with 500_000 (which would be 377_500 mlux -> display ~5660 bps, kbd 0)!
    let _ = engine.set_preferences(Some(true), None, 300);
    let _ = engine.on_als_lux_mlux(10_000, 400);
    let _ = engine.flush_writes(1_500);
    assert_eq!(
        engine.snapshot().display.effective_bps, 1_420,
        "first reading after re-enabling auto must lock directly to 10 lux without stale EMA carryover"
    );
    assert!(
        engine.snapshot().keyboard.effective_bps > 4_000,
        "keyboard must not be bright-room suppressed by stale 500 lux reading"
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

#[allow(dead_code)]
fn _use_stream_ext<S: StreamExt>(_s: S) {
    let _ = SensorState::Ok;
}

/// The compositor reads our stderr and can be gone before us: the program
/// must go on, and end as it should at the SIGTERM that follows.
#[test]
fn with_nobody_reading_its_log_it_goes_on_and_ends_with_its_state_saved() {
    let dir = unique_temp_dir("closed-log");
    let (state_dir, run_dir) = (dir.join("state"), dir.join("run"));
    fs::create_dir_all(&state_dir).unwrap();
    fs::create_dir_all(&run_dir).unwrap();
    let (reader, writer) = io::pipe().expect("pipe");
    drop(reader);
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_rouge-power"))
        .env("XDG_STATE_HOME", &state_dir)
        .env("XDG_RUNTIME_DIR", &run_dir)
        .env("DBUS_SYSTEM_BUS_ADDRESS", "unix:path=/nonexistent/rouge-power-test")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .stdout(std::process::Stdio::null())
        .stderr(writer)
        .spawn()
        .expect("spawn rouge-power");

    let sock = run_dir.join("rouge-power").join("power");
    let saved = state_dir.join("rouge-power").join(STATE_FILE);
    let end = Instant::now() + Duration::from_secs(5);
    while !sock.exists() && child.try_wait().unwrap().is_none() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(sock.exists(), "it got no further than its first log lines");
    assert!(!saved.exists(), "nothing is saved before it ends");
    rustix::process::kill_process(
        rustix::process::Pid::from_child(&child),
        rustix::process::Signal::TERM,
    )
    .expect("SIGTERM");
    let status = child.wait().expect("wait for rouge-power");

    assert_eq!(status.code(), Some(0), "{status:?}");
    assert!(!sock.exists(), "the socket is removed");
    assert!(saved.exists(), "the state is saved");
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn t2880_refused_claim_retries_on_session_active_without_loop() {
    struct SessionGatedSensor {
        allow_claim: Arc<AtomicBool>,
        claim_calls: Arc<AtomicUsize>,
        release_calls: Arc<AtomicUsize>,
        signals: mpsc::Receiver<ProxySignal>,
    }
    impl SensorTransport for SessionGatedSensor {
        async fn has_ambient_light(&mut self) -> Result<bool, String> {
            Ok(true)
        }
        async fn claim_light(&mut self) -> Result<(), String> {
            self.claim_calls.fetch_add(1, Ordering::SeqCst);
            if self.allow_claim.load(Ordering::SeqCst) {
                Ok(())
            } else {
                Err("org.freedesktop.DBus.Error.AccessDenied: Not Authorized: Sensor claim not allowed".into())
            }
        }
        async fn release_light(&mut self) -> Result<(), String> {
            self.release_calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
        async fn read_light_properties(&mut self) -> Result<LightProperties, String> {
            Ok(LightProperties {
                has_ambient_light: true,
                unit: "lux".into(),
                level: Some(150.0),
            })
        }
        async fn next_signal(&mut self) -> Option<ProxySignal> {
            self.signals.recv().await
        }
    }

    let dir = unique_temp_dir("t2880-refused-then-active");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver = StateStore::with_save_fn(dir.clone(), init, rouge_peer::state::save).into_saver();
    // Matches main.rs startup: engine begins before logind confirms Active=true.
    let engine = j313_engine(true, false);

    let allow_claim = Arc::new(AtomicBool::new(false));
    let claim_calls = Arc::new(AtomicUsize::new(0));
    let release_calls = Arc::new(AtomicUsize::new(0));
    let (_sig_tx, sig_rx) = mpsc::channel(8);
    let sensor = SessionGatedSensor {
        allow_claim: allow_claim.clone(),
        claim_calls: claim_calls.clone(),
        release_calls: release_calls.clone(),
        signals: sig_rx,
    };

    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, mut state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, auto_claim_rx) = watch::channel(SensorClaim::from(engine.wants_sensor_claim()));
    let (_cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (logind_tx, logind_rx) = mpsc::channel::<LogindEvent>(16);
    let (sensor_tx, sensor_rx) = mpsc::channel::<SensorEvent>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let (shut_tx, shut_rx) = watch::channel(false);

    let sensor_task = tokio::spawn(run_sensor_with_transport(
        sensor,
        auto_claim_rx,
        sensor_tx,
        shut_rx,
    ));
    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: Some(logind_rx),
            sensor_rx: Some(sensor_rx),
            idle_rx: None,
            stop_rx,
        },
    ));

    // 1. Early boot ClaimLight fails with AccessDenied -> sensor_state becomes NoData,
    //    and refusal does NOT spin in a loop.
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if state_rx.borrow_and_update().display.sensor_state == SensorState::NoData {
                break;
            }
            state_rx.changed().await.unwrap();
        }
    })
    .await
    .expect("initial refused ClaimLight must report NoData");
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert_eq!(claim_calls.load(Ordering::SeqCst), 1, "refusal must not loop");

    // 2. Session becomes active on seat0 (even without a prior SessionActive(false)):
    //    ClaimLight MUST be retried once without a timer or SensorProxy restart.
    allow_claim.store(true, Ordering::SeqCst);
    logind_tx.send(LogindEvent::SessionActive(true)).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if state_rx.borrow_and_update().display.sensor_state == SensorState::Ok {
                break;
            }
            state_rx.changed().await.unwrap();
        }
    })
    .await
    .expect("SessionActive(true) must retry refused ClaimLight and reach SensorState::Ok");
    assert_eq!(claim_calls.load(Ordering::SeqCst), 2);
    assert_eq!(release_calls.load(Ordering::SeqCst), 0);

    let _ = stop_tx.send(());
    let _ = shut_tx.send(true);
    let _ = loop_task.await;
    let _ = sensor_task.await;
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn t2880_account_switch_releases_and_reclaims_light_and_active_refusal_does_not_loop() {
    struct SwitchSensor {
        allow_claim: Arc<AtomicBool>,
        claim_calls: Arc<AtomicUsize>,
        release_calls: Arc<AtomicUsize>,
        signals: mpsc::Receiver<ProxySignal>,
    }
    impl SensorTransport for SwitchSensor {
        async fn has_ambient_light(&mut self) -> Result<bool, String> {
            Ok(true)
        }
        async fn claim_light(&mut self) -> Result<(), String> {
            self.claim_calls.fetch_add(1, Ordering::SeqCst);
            if self.allow_claim.load(Ordering::SeqCst) {
                Ok(())
            } else {
                Err("org.freedesktop.DBus.Error.AccessDenied: denied while active".into())
            }
        }
        async fn release_light(&mut self) -> Result<(), String> {
            self.release_calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
        async fn read_light_properties(&mut self) -> Result<LightProperties, String> {
            Ok(LightProperties {
                has_ambient_light: true,
                unit: "lux".into(),
                level: Some(80.0),
            })
        }
        async fn next_signal(&mut self) -> Option<ProxySignal> {
            self.signals.recv().await
        }
    }

    let dir = unique_temp_dir("t2880-account-switch");
    let init = PersistedState::from_parts(Preferences::default(), 5_000, 4_000);
    let saver = StateStore::with_save_fn(dir.clone(), init, rouge_peer::state::save).into_saver();
    let engine = j313_engine(true, false);

    let allow_claim = Arc::new(AtomicBool::new(true));
    let claim_calls = Arc::new(AtomicUsize::new(0));
    let release_calls = Arc::new(AtomicUsize::new(0));
    let (sig_tx, sig_rx) = mpsc::channel(8);
    let sensor = SwitchSensor {
        allow_claim: allow_claim.clone(),
        claim_calls: claim_calls.clone(),
        release_calls: release_calls.clone(),
        signals: sig_rx,
    };

    let (desired_tx, _) = watch::channel(DesiredHardwareTargets::default());
    let (state_tx, mut state_rx) = watch::channel(engine.snapshot());
    let (idle_timeout_tx, _) = watch::channel(30u32);
    let (auto_claim_tx, auto_claim_rx) = watch::channel(SensorClaim::from(engine.wants_sensor_claim()));
    let (_cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(16);
    let (logind_tx, logind_rx) = mpsc::channel::<LogindEvent>(16);
    let (sensor_tx, sensor_rx) = mpsc::channel::<SensorEvent>(16);
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let (shut_tx, shut_rx) = watch::channel(false);

    let sensor_task = tokio::spawn(run_sensor_with_transport(
        sensor,
        auto_claim_rx,
        sensor_tx,
        shut_rx,
    ));
    let loop_task = tokio::spawn(run_service_loop(
        engine,
        saver,
        ServiceChannels {
            desired_tx,
            state_tx,
            idle_timeout_tx,
            auto_claim_tx,
            cmd_rx,
            logind_rx: Some(logind_rx),
            sensor_rx: Some(sensor_rx),
            idle_rx: None,
            stop_rx,
        },
    ));

    // 1. Active session claims light and reaches SensorState::Ok.
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if state_rx.borrow_and_update().display.sensor_state == SensorState::Ok {
                break;
            }
            state_rx.changed().await.unwrap();
        }
    })
    .await
    .expect("active session must claim light");
    assert_eq!(claim_calls.load(Ordering::SeqCst), 1);
    assert_eq!(release_calls.load(Ordering::SeqCst), 0);

    // 2. Account switch away: SessionActive(false) MUST release the claim!
    logind_tx.send(LogindEvent::SessionActive(false)).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        while release_calls.load(Ordering::SeqCst) < 1 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("SessionActive(false) must call ReleaseLight");
    assert_eq!(claim_calls.load(Ordering::SeqCst), 1);

    // 3. Switch back while ClaimLight is refused on an active session: tries ONCE,
    //    reports NoData, and does NOT loop even as unrelated signals arrive.
    allow_claim.store(false, Ordering::SeqCst);
    logind_tx.send(LogindEvent::SessionActive(true)).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if state_rx.borrow_and_update().display.sensor_state == SensorState::NoData {
                break;
            }
            state_rx.changed().await.unwrap();
        }
    })
    .await
    .expect("refused ClaimLight on return must report NoData");
    sig_tx
        .send(ProxySignal::PropertiesChanged {
            has_ambient_light: None,
            unit: None,
            level: Some(90.0),
        })
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert_eq!(
        claim_calls.load(Ordering::SeqCst),
        2,
        "refusal while active must NOT turn into a loop"
    );

    // 4. Switch away and back once sensor permits again -> reclaims cleanly!
    logind_tx.send(LogindEvent::SessionActive(false)).await.unwrap();
    tokio::time::sleep(Duration::from_millis(40)).await;
    allow_claim.store(true, Ordering::SeqCst);
    logind_tx.send(LogindEvent::SessionActive(true)).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if state_rx.borrow_and_update().display.sensor_state == SensorState::Ok {
                break;
            }
            state_rx.changed().await.unwrap();
        }
    })
    .await
    .expect("returning to active session must reclaim light");
    assert_eq!(claim_calls.load(Ordering::SeqCst), 3);

    let _ = stop_tx.send(());
    let _ = shut_tx.send(true);
    let _ = loop_task.await;
    let _ = sensor_task.await;
    let _ = fs::remove_dir_all(&dir);
}
