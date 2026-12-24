// SPDX-License-Identifier: MIT
//! `rouge-power` binary entry point.
//!
//! Runs on a single-threaded Tokio `current_thread` runtime with on-demand
//! timers only (zero periodic wakeups while steady, zero busy-spin when
//! optional event channels close), debounced non-blocking brightness saves,
//! clean SIGTERM/SIGINT shutdown with state flush, and Varlink socket cleanup.

#![forbid(unsafe_code)]

use std::future::Future;
use std::pin::Pin;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::{mpsc, watch};

use rouge_power::engine::{BrightnessWrite, HardwareCapabilities, PowerEngine};
use rouge_power::logind::{
    LiveBrightnessSink, LogindEvent, LogindWriter, NoopSink, WriteOutcome, connect_logind,
};
use rouge_power::policy::{self, MAX_IDLE_TIMEOUT_SEC, Preferences};
use rouge_power::profiles::{
    self, HardwareProfile, default_profile_dirs, load_profiles_from_dirs, match_profile,
    read_system_machine_ids,
};
use rouge_power::sensor::{SensorEvent, spawn_sensor_task};
use rouge_power::state::{
    CommitError, DebouncedStateSaver, PersistedState, StateStore, resolve_state_dir,
};
use rouge_power::sysfs;
use rouge_power::varlink::{
    self, INTERFACE, IncomingCommand, VarlinkRequest, bind_socket, effective_reply_json,
    error_json, prefs_reply_json, remove_socket, resolve_socket_path, spawn_varlink_server,
    state_reply_json,
};
use rouge_power::wayland::{WaylandIdleEvent, spawn_wayland_idle_task};

fn main() -> ExitCode {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .thread_keep_alive(Duration::from_millis(1))
        .build()
        .expect("single-threaded tokio runtime");
    runtime.block_on(run())
}

async fn recv_opt<T>(rx: &mut Option<mpsc::Receiver<T>>) -> Option<T> {
    match rx {
        Some(r) => r.recv().await,
        None => std::future::pending().await,
    }
}

async fn run() -> ExitCode {
    let start_instant = Instant::now();
    let now_ms = || start_instant.elapsed().as_millis() as u64;

    // 1. Load optional hardware profile matching this machine, then discover
    //    sysfs backlight / keyboard LED devices (strictly read-only).
    let (profile, caps) = match load_profile_and_hardware() {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("rouge-power: hardware/profile initialization failed: {e}");
            return ExitCode::FAILURE;
        }
    };

    // 2. Load or initialize persisted state from $XDG_STATE_HOME/rouge-power/state.json.
    //    Unreadable state files are moved to state.json.unreadable with defaults.
    let state_dir = match resolve_state_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("rouge-power: state directory error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let default_prefs = Preferences::default();
    let default_display_bps = policy::initial_manual_bps(
        caps.panel_initial_raw,
        caps.panel_max_brightness,
    )
    .max(profile.display_min_brightness_bps());
    let default_state = PersistedState::from_parts(
        default_prefs,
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
    let mut saver = store.into_debounced();

    // 3. Connect to org.freedesktop.login1 for Session.SetBrightness, Session.Active,
    //    and Manager.LidClosed. Degrade gracefully if logind is unavailable.
    let (mut writer, initial_active, initial_lid_closed, mut logind_rx) =
        match connect_logind().await {
            Ok(init) => (
                LogindWriter::new(init.sink, init.initial_active),
                init.initial_active,
                init.initial_lid_closed,
                Some(init.events_rx),
            ),
            Err(e) => {
                eprintln!(
                    "rouge-power: logind unavailable ({e}); continuing with noop brightness sink"
                );
                (
                    LogindWriter::new(LiveBrightnessSink::Noop(NoopSink), true),
                    true,
                    false,
                    None,
                )
            }
        };

    // 4. Construct the pure integer-math state machine.
    let mut engine = match PowerEngine::new(
        profile,
        initial_persisted,
        caps,
        initial_active,
        initial_lid_closed,
        now_ms(),
    ) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("rouge-power: engine initialization failed: {e}");
            return ExitCode::FAILURE;
        }
    };

    // Apply remembered levels once at startup (when session is active and hardware differs;
    // when auto_brightness == true, display holds its initial sysfs level until ALS or 3 s).
    let startup_writes = engine.flush_writes(now_ms());
    apply_writes(&mut writer, &mut engine, &startup_writes, now_ms()).await;

    // 5. Bind the Varlink Unix socket ($XDG_RUNTIME_DIR/rouge-power/power, 0700 / 0600).
    let socket_path = match resolve_socket_path() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("rouge-power: runtime socket path error: {e}");
            return ExitCode::FAILURE;
        }
    };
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

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let (state_tx, state_rx) = watch::channel(engine.snapshot());
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<IncomingCommand>(64);
    let (sensor_tx, sensor_rx) = mpsc::channel::<SensorEvent>(32);
    let (idle_tx, idle_rx) = mpsc::channel::<WaylandIdleEvent>(16);
    let (idle_timeout_tx, idle_timeout_rx) = mpsc::channel::<u32>(16);
    let mut sensor_rx = Some(sensor_rx);
    let mut idle_rx = Some(idle_rx);

    let my_uid = rustix::process::geteuid().as_raw();
    spawn_varlink_server(listener, my_uid, cmd_tx, state_rx, shutdown_rx.clone());
    spawn_sensor_task(sensor_tx, shutdown_rx.clone());
    spawn_wayland_idle_task(
        engine.preferences().keyboard_idle_timeout_sec,
        idle_timeout_rx,
        idle_tx,
        shutdown_rx.clone(),
    );

    let mut sigterm = match signal(SignalKind::terminate()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("rouge-power: failed to install SIGTERM handler: {e}");
            remove_socket(&socket_path);
            return ExitCode::FAILURE;
        }
    };
    let mut sigint = match signal(SignalKind::interrupt()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("rouge-power: failed to install SIGINT handler: {e}");
            remove_socket(&socket_path);
            return ExitCode::FAILURE;
        }
    };

    eprintln!(
        "rouge-power: ready on {} (display={}, keyboard={})",
        socket_path.display(),
        engine.snapshot().display.available,
        engine.snapshot().keyboard.available
    );

    let mut exit_code = ExitCode::SUCCESS;

    // 6. Main event loop: ZERO periodic timer while steady and ZERO busy-spin
    //    when optional event channels close.
    loop {
        let fade_fut: Pin<Box<dyn Future<Output = ()>>> = match engine.next_fade_delay_ms() {
            Some(ms) => Box::pin(tokio::time::sleep(Duration::from_millis(ms))),
            None => Box::pin(std::future::pending()),
        };
        let init_als_fut: Pin<Box<dyn Future<Output = ()>>> = match engine.initial_als_deadline_ms()
        {
            Some(deadline_ms) => {
                let wait = deadline_ms.saturating_sub(now_ms());
                Box::pin(tokio::time::sleep(Duration::from_millis(wait)))
            }
            None => Box::pin(std::future::pending()),
        };
        let save_debounce_fut: Pin<Box<dyn Future<Output = ()>>> = match saver.debounce_deadline() {
            Some(deadline) => Box::pin(tokio::time::sleep_until(deadline)),
            None => Box::pin(std::future::pending()),
        };

        tokio::select! {
            _ = sigterm.recv() => {
                eprintln!("rouge-power: received SIGTERM; shutting down cleanly");
                break;
            }
            _ = sigint.recv() => {
                eprintln!("rouge-power: received SIGINT; shutting down cleanly");
                break;
            }
            _ = fade_fut => {
                let t = now_ms();
                let writes = engine.flush_writes(t);
                apply_writes(&mut writer, &mut engine, &writes, t).await;
                publish_snapshot(&state_tx, engine.snapshot());
            }
            _ = init_als_fut => {
                let t = now_ms();
                let writes = engine.on_initial_als_timeout(t);
                apply_writes(&mut writer, &mut engine, &writes, t).await;
                publish_snapshot(&state_tx, engine.snapshot());
            }
            _ = save_debounce_fut => {
                saver.start_save_if_due();
            }
            res = saver.wait_in_flight(), if saver.has_in_flight() => {
                match res {
                    Ok(()) => {}
                    Err(CommitError::NotSaved(e)) => {
                        eprintln!("rouge-power: failed to save state.json: {e}");
                    }
                    Err(CommitError::Unsure(e)) => {
                        eprintln!("rouge-power: unsure state.json save ({e}); exiting cleanly to restart from disk");
                        exit_code = ExitCode::FAILURE;
                        break;
                    }
                }
            }
            ev = recv_opt(&mut logind_rx), if logind_rx.is_some() => {
                let Some(ev) = ev else {
                    logind_rx = None;
                    continue;
                };
                let t = now_ms();
                let writes = match ev {
                    LogindEvent::SessionActive(active) => {
                        writer.set_active(active);
                        engine.set_session_active(active, t)
                    }
                    LogindEvent::LidClosed(closed) => engine.set_lid_closed(closed, t),
                };
                apply_writes(&mut writer, &mut engine, &writes, t).await;
                publish_snapshot(&state_tx, engine.snapshot());
            }
            ev = recv_opt(&mut sensor_rx), if sensor_rx.is_some() => {
                let Some(ev) = ev else {
                    sensor_rx = None;
                    continue;
                };
                let t = now_ms();
                let writes = match ev {
                    SensorEvent::LuxMlux(mlux) => engine.on_als_lux_mlux(mlux, t),
                    SensorEvent::NoData => engine.on_als_no_data(t),
                    SensorEvent::Unavailable => engine.on_als_unavailable(t),
                };
                apply_writes(&mut writer, &mut engine, &writes, t).await;
                publish_snapshot(&state_tx, engine.snapshot());
            }
            ev = recv_opt(&mut idle_rx), if idle_rx.is_some() => {
                let Some(ev) = ev else {
                    idle_rx = None;
                    continue;
                };
                let t = now_ms();
                let writes = match ev {
                    WaylandIdleEvent::Idled => engine.set_keyboard_idle(true, t),
                    WaylandIdleEvent::Resumed => engine.set_keyboard_idle(false, t),
                };
                apply_writes(&mut writer, &mut engine, &writes, t).await;
                publish_snapshot(&state_tx, engine.snapshot());
            }
            cmd = cmd_rx.recv() => {
                let Some(cmd) = cmd else { break };
                let t = now_ms();
                let should_restart = handle_varlink_command(
                    cmd,
                    &mut engine,
                    &mut saver,
                    &mut writer,
                    &state_tx,
                    &idle_timeout_tx,
                    t,
                )
                .await;
                if should_restart {
                    eprintln!("rouge-power: state persistence unsure; exiting cleanly to restart from disk");
                    exit_code = ExitCode::FAILURE;
                    break;
                }
            }
        }
    }

    if !saver.is_broken()
        && let Err(e) = saver.flush_on_shutdown().await
    {
        eprintln!("rouge-power: failed to flush pending state.json on shutdown: {e}");
    }
    let _ = shutdown_tx.send(true);
    remove_socket(&socket_path);
    exit_code
}

/// Apply `writes` sequentially through `LogindWriter`. Stops immediately if a
/// racing call hits `SessionInactive` (zero retries, zero per-call log spam).
async fn apply_writes(
    writer: &mut LogindWriter<LiveBrightnessSink>,
    engine: &mut PowerEngine,
    writes: &[BrightnessWrite],
    now_ms: u64,
) {
    for w in writes {
        match writer.write(w).await {
            WriteOutcome::Written | WriteOutcome::SkippedInactive => {}
            WriteOutcome::EnteredInactive => {
                engine.on_inactive_session_race(now_ms);
                break;
            }
            WriteOutcome::Failed(msg) => {
                eprintln!(
                    "rouge-power: SetBrightness({}, {}, {}) failed: {msg}",
                    w.subsystem, w.device_name, w.raw_brightness
                );
            }
        }
    }
}

fn publish_snapshot(
    state_tx: &watch::Sender<rouge_power::engine::PowerStateSnapshot>,
    snap: rouge_power::engine::PowerStateSnapshot,
) {
    state_tx.send_if_modified(|cur| {
        if *cur != snap {
            *cur = snap;
            true
        } else {
            false
        }
    });
}

/// Handle one Varlink request:
/// - `SetBrightness` / `StepBrightness` apply and reply IMMEDIATELY and
///   schedule a 1 s debounced background save (`DebouncedStateSaver`).
/// - `SetPreferences` saves to disk BEFORE mutating in-memory preferences and
///   replying (serialized after any in-flight debounced save).
///
/// Returns `true` when `SaveError::Unsure` requires exiting so the compositor
/// restarts the service from disk.
async fn handle_varlink_command(
    cmd: IncomingCommand,
    engine: &mut PowerEngine,
    saver: &mut DebouncedStateSaver,
    writer: &mut LogindWriter<LiveBrightnessSink>,
    state_tx: &watch::Sender<rouge_power::engine::PowerStateSnapshot>,
    idle_timeout_tx: &mpsc::Sender<u32>,
    now_ms: u64,
) -> bool {
    match cmd.request {
        VarlinkRequest::GetState => {
            let _ = cmd.reply_tx.send(state_reply_json(engine.snapshot(), false));
            false
        }
        VarlinkRequest::SetBrightness { target, level_bps } => {
            let (effective, writes) = engine.set_brightness(target, level_bps, now_ms);
            apply_writes(writer, engine, &writes, now_ms).await;
            publish_snapshot(state_tx, engine.snapshot());
            let _ = cmd.reply_tx.send(effective_reply_json(effective));
            saver.schedule_brightness(engine.persisted_state());
            false
        }
        VarlinkRequest::StepBrightness { target, delta_bps } => {
            let (effective, writes) = engine.step_brightness(target, delta_bps, now_ms);
            apply_writes(writer, engine, &writes, now_ms).await;
            publish_snapshot(state_tx, engine.snapshot());
            let _ = cmd.reply_tx.send(effective_reply_json(effective));
            saver.schedule_brightness(engine.persisted_state());
            false
        }
        VarlinkRequest::SetPreferences(p) => {
            let prev_timeout = engine.preferences().keyboard_idle_timeout_sec;
            let mut candidate = engine.persisted_state();
            if let Some(v) = p.auto_brightness {
                candidate.auto_brightness = v;
            }
            if let Some(v) = p.keyboard_idle_timeout_sec {
                candidate.keyboard_idle_timeout_sec = v.min(MAX_IDLE_TIMEOUT_SEC);
            }
            match saver.commit_preferences(candidate).await {
                Ok(()) => {
                    let writes = engine.set_preferences(
                        p.auto_brightness,
                        p.keyboard_idle_timeout_sec,
                        now_ms,
                    );
                    apply_writes(writer, engine, &writes, now_ms).await;
                    let new_timeout = engine.preferences().keyboard_idle_timeout_sec;
                    if new_timeout != prev_timeout {
                        let _ = idle_timeout_tx.try_send(new_timeout);
                    }
                    publish_snapshot(state_tx, engine.snapshot());
                    let _ = cmd.reply_tx.send(prefs_reply_json(engine.preferences()));
                    false
                }
                Err(CommitError::NotSaved(e)) => {
                    eprintln!("rouge-power: failed to save state.json: {e}");
                    let _ = cmd.reply_tx.send(error_json(&format!("{INTERFACE}.Failed")));
                    false
                }
                Err(CommitError::Unsure(e)) => {
                    eprintln!("rouge-power: unsure state.json save: {e}");
                    let _ = cmd.reply_tx.send(error_json(&format!("{INTERFACE}.Failed")));
                    true
                }
            }
        }
        VarlinkRequest::Subscribe => {
            // Handled directly inside varlink.rs without hitting cmd_rx.
            false
        }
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

    // Align device names with what sysfs actually discovered (if a profile
    // named a device absent on this boot, keep generic discovery if available).
    if let Some(ref k) = discovered.keyboard {
        profile.devices.kbd_led_name = Some(k.name.clone());
    }
    if let Some(ref p) = discovered.panel {
        profile.devices.panel_backlight_name = Some(p.name.clone());
    }

    let _ = profiles::MAX_PROFILE_BYTES;
    let _ = varlink::INTERFACE;
    Ok((profile, caps))
}
