// SPDX-License-Identifier: MIT
//! `rouge-power` binary entry point.
//!
//! Startup order:
//! 1. Load hardware profiles & discover sysfs read-only.
//! 2. Load/initialize persisted state (`state.json`).
//! 3. Install `SIGTERM`/`SIGINT` signal handlers.
//! 4. Acquire single-instance `flock` (`$XDG_RUNTIME_DIR/rouge-power/lock`).
//! 5. Bind Varlink socket (`$XDG_RUNTIME_DIR/rouge-power/power`, `0700`/`0600`).
//! 6. Spawn `varlink`, `logind` writer, `sensor`, and optional `wayland`
//!    tasks beside the event-only main loop (never waiting on D-Bus/Wayland
//!    before the socket is bound and serving).

#![forbid(unsafe_code)]

use std::process::ExitCode;
use std::time::Duration;

use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::{mpsc, oneshot, watch};

use rouge_power::engine::{HardwareCapabilities, PowerEngine};
use rouge_power::logind::{DesiredHardwareTargets, LogindEvent, spawn_logind_writer_task};
use rouge_power::policy::{self, Preferences};
use rouge_power::profiles::{
    HardwareProfile, default_profile_dirs, load_profiles_from_dirs, match_profile,
    read_system_machine_ids,
};
use rouge_power::sensor::{SensorEvent, spawn_sensor_task};
use rouge_power::service::{ServiceChannels, run_service_loop};
use rouge_power::state::{PersistedState, StateStore, resolve_state_dir};
use rouge_power::sysfs;
use rouge_power::varlink::{
    INSTANCE_LOCK_WAIT, IncomingCommand, acquire_instance_lock, bind_socket, remove_socket,
    resolve_socket_path, spawn_varlink_server,
};
use rouge_power::wayland::{WaylandIdleEvent, spawn_wayland_idle_thread};

fn main() -> ExitCode {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .thread_keep_alive(Duration::from_millis(1))
        .build()
        .expect("single-threaded tokio runtime");
    let code = runtime.block_on(run());
    // Bound Tokio shutdown so a hung external peer never hangs exit forever.
    runtime.shutdown_timeout(Duration::from_secs(2));
    code
}

async fn run() -> ExitCode {
    // 1. Load matching hardware profile and discover sysfs devices read-only.
    let (profile, caps) = match load_profile_and_hardware() {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("rouge-power: hardware/profile initialization failed: {e}");
            return ExitCode::FAILURE;
        }
    };

    // 2. Load or initialize persisted state ($XDG_STATE_HOME/rouge-power/state.json).
    let state_dir = match resolve_state_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("rouge-power: state directory error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let default_display_bps =
        policy::initial_manual_bps(caps.panel_initial_raw, caps.panel_max_brightness)
            .max(profile.display_min_brightness_bps());
    let default_state = PersistedState::from_parts(
        Preferences::default(),
        default_display_bps,
        policy::initial_manual_bps(caps.kbd_initial_raw, caps.kbd_max_brightness),
    );
    let store = match StateStore::load_or_init(state_dir, default_state) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("rouge-power: failed to initialize state store: {e}");
            return ExitCode::FAILURE;
        }
    };
    let initial_persisted = store.current();

    // 3. Install SIGTERM / SIGINT handlers before binding the socket.
    let mut sigterm = match signal(SignalKind::terminate()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("rouge-power: failed to install SIGTERM handler: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut sigint = match signal(SignalKind::interrupt()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("rouge-power: failed to install SIGINT handler: {e}");
            return ExitCode::FAILURE;
        }
    };

    // 4. Acquire single-instance lock file BEFORE touching the socket.
    let socket_path = match resolve_socket_path() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("rouge-power: runtime socket path error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let instance_lock = match acquire_instance_lock(&socket_path, INSTANCE_LOCK_WAIT) {
        Ok(lock) => lock,
        Err(e) => {
            eprintln!("rouge-power: {e}; exiting");
            return ExitCode::FAILURE;
        }
    };

    // 5. Bind the Varlink Unix socket ($XDG_RUNTIME_DIR/rouge-power/power, 0700 / 0600).
    let listener = match bind_socket(&socket_path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!(
                "rouge-power: failed to bind Varlink socket {}: {e}",
                socket_path.display()
            );
            return ExitCode::FAILURE;
        }
    };

    let engine = match PowerEngine::new(profile, initial_persisted, caps, true, false, 0) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("rouge-power: engine initialization failed: {e}");
            remove_socket(&socket_path);
            return ExitCode::FAILURE;
        }
    };
    let saver = store.into_saver();

    // 6. Spawn Varlink, logind writer, sensor, and (if keyboard backlight
    //    exists) Wayland idle thread BESIDE the main loop.
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let (state_tx, state_rx) = watch::channel(engine.snapshot());
    let (desired_tx, desired_rx) = watch::channel(DesiredHardwareTargets::default());
    let (idle_timeout_tx, idle_timeout_rx) =
        watch::channel(engine.preferences().keyboard_idle_timeout_sec);
    let (auto_claim_tx, auto_claim_rx) = watch::channel(engine.wants_sensor_claim());

    let (cmd_tx, cmd_rx) = mpsc::channel::<IncomingCommand>(64);
    let (logind_tx, logind_rx) = mpsc::channel::<LogindEvent>(32);
    let (sensor_tx, sensor_rx) = mpsc::channel::<SensorEvent>(32);

    let my_uid = rustix::process::geteuid().as_raw();
    spawn_varlink_server(listener, my_uid, cmd_tx, state_rx, shutdown_rx.clone());
    spawn_logind_writer_task(desired_rx, logind_tx, shutdown_rx.clone());
    spawn_sensor_task(auto_claim_rx, sensor_tx, shutdown_rx.clone());

    let idle_rx = if caps.kbd_max_brightness.is_some() {
        let (idle_tx, idle_rx) = mpsc::channel::<WaylandIdleEvent>(16);
        spawn_wayland_idle_thread(idle_timeout_rx, idle_tx, shutdown_rx.clone());
        Some(idle_rx)
    } else {
        None
    };

    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    tokio::spawn(async move {
        tokio::select! {
            _ = sigterm.recv() => {
                eprintln!("rouge-power: received SIGTERM; shutting down cleanly");
            }
            _ = sigint.recv() => {
                eprintln!("rouge-power: received SIGINT; shutting down cleanly");
            }
        }
        let _ = stop_tx.send(());
    });

    eprintln!(
        "rouge-power: ready on {} (display={}, keyboard={})",
        socket_path.display(),
        engine.snapshot().display.available,
        engine.snapshot().keyboard.available
    );

    let exit_failure = run_service_loop(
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
            idle_rx,
            stop_rx,
        },
    )
    .await;

    let _ = shutdown_tx.send(true);
    remove_socket(&socket_path);
    drop(instance_lock);

    if exit_failure {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn load_profile_and_hardware() -> Result<(HardwareProfile, HardwareCapabilities), String> {
    let dirs = default_profile_dirs()?;
    let loaded = load_profiles_from_dirs(&dirs, false)?;
    let machine_ids = read_system_machine_ids().unwrap_or_default();
    let matched = match_profile(&loaded, &machine_ids)?;

    let (pref_panel, pref_kbd) = match matched {
        Some(p) => (
            p.devices.panel_backlight_name.as_deref(),
            p.devices.kbd_led_name.as_deref(),
        ),
        None => (None, None),
    };

    let discovered = sysfs::discover(pref_panel, pref_kbd);
    let caps = HardwareCapabilities {
        kbd_max_brightness: discovered.keyboard.as_ref().map(|d| d.max_brightness),
        kbd_initial_raw: discovered.keyboard.as_ref().and_then(|d| d.initial_raw),
        panel_max_brightness: discovered.panel.as_ref().map(|d| d.max_brightness),
        panel_initial_raw: discovered.panel.as_ref().and_then(|d| d.initial_raw),
    };

    let mut profile = match matched {
        Some(p) => {
            eprintln!(
                "rouge-power: matched hardware profile '{}' ({})",
                p.id, p.model_name
            );
            p.clone()
        }
        None => {
            eprintln!("rouge-power: no machine profile matched; using generic linear fallback");
            HardwareProfile::generic_fallback(
                discovered.keyboard.as_ref().map(|d| d.name.clone()),
                discovered.panel.as_ref().map(|d| d.name.clone()),
            )
        }
    };

    if let Some(ref k) = discovered.keyboard {
        profile.devices.kbd_led_name = Some(k.name.clone());
    }
    if let Some(ref p) = discovered.panel {
        profile.devices.panel_backlight_name = Some(p.name.clone());
    }

    Ok((profile, caps))
}
