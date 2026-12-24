// SPDX-License-Identifier: MIT
//! Event-only main service loop owning [`PowerEngine`].
//!
//! Never awaits D-Bus or disk I/O directly:
//! - Hardware writes travel through a `watch` slot to the `logind` writer task;
//!   outcomes arrive back as `LogindEvent::Write(WriteReport)`.
//! - State persistence (debounced brightness + `SetPreferences`) runs on the
//!   dedicated `StateSaver` `std::thread`.
//! - Idle timeout and sensor-claim state travel in `watch` channels.
//! - Fade, startup-ALS, rate-limited ALS, and debounce deadlines are absolute
//!   instants tracked outside the `select!` loop so unrelated events never
//!   reset them.

use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;

use crate::engine::{BrightnessWrite, FADE_STEP_MS, PowerEngine, PowerStateSnapshot};
use crate::logind::{DesiredHardwareTargets, LogindEvent, WriteReport};
use crate::sensor::SensorEvent;
use crate::state::{CommitError, PrefCompletion, SaverEvent, StateSaver};
use crate::varlink::{
    INTERFACE, IncomingCommand, VarlinkReply, VarlinkRequest, effective_reply_json, error_json,
    prefs_reply_json, state_reply_json,
};
use crate::wayland::WaylandIdleEvent;

/// Maximum time to wait for a `Failed` reply to flush to a peer before exiting
/// on `SaveError::Unsure`.
const FAILED_FLUSH_TIMEOUT: Duration = Duration::from_millis(500);
/// Maximum time to wait for final state flush on clean shutdown.
const SHUTDOWN_FLUSH_TIMEOUT: Duration = Duration::from_secs(2);

pub struct ServiceChannels {
    pub desired_tx: watch::Sender<DesiredHardwareTargets>,
    pub state_tx: watch::Sender<PowerStateSnapshot>,
    pub idle_timeout_tx: watch::Sender<u32>,
    pub auto_claim_tx: watch::Sender<bool>,
    pub cmd_rx: mpsc::Receiver<IncomingCommand>,
    pub logind_rx: Option<mpsc::Receiver<LogindEvent>>,
    pub sensor_rx: Option<mpsc::Receiver<SensorEvent>>,
    pub idle_rx: Option<mpsc::Receiver<WaylandIdleEvent>>,
    pub stop_rx: oneshot::Receiver<()>,
}

/// Update `fade_deadline` outside the `select!` loop without resetting an
/// already-armed deadline when unrelated events arrive.
pub fn sync_fade_deadline(fade_deadline: &mut Option<Instant>, engine: &PowerEngine) {
    if engine.next_fade_delay_ms().is_some() {
        if fade_deadline.is_none() {
            *fade_deadline = Some(Instant::now() + Duration::from_millis(FADE_STEP_MS));
        }
    } else {
        *fade_deadline = None;
    }
}

/// Run the event-only main loop until `stop_rx` triggers or an `Unsure` state
/// error requires restarting from disk. Returns `true` when the process should
/// exit with a non-zero status code.
pub async fn run_service_loop(
    mut engine: PowerEngine,
    mut saver: StateSaver,
    mut ch: ServiceChannels,
) -> bool {
    let start_instant = Instant::now();
    let now_ms = || start_instant.elapsed().as_millis() as u64;
    let abs_instant = |ms: u64| start_instant + Duration::from_millis(ms);

    let mut write_seq: u64 = 0;
    let mut fade_deadline: Option<Instant> = None;
    let mut exit_failure = false;

    // Emit initial targets non-blockingly into the writer's watch slot.
    let startup_writes = engine.flush_writes(now_ms());
    push_writes(&ch.desired_tx, &mut write_seq, &startup_writes);
    sync_watch(&ch.idle_timeout_tx, engine.preferences().keyboard_idle_timeout_sec);
    sync_watch(&ch.auto_claim_tx, engine.wants_sensor_claim());
    sync_watch(&ch.state_tx, engine.snapshot());
    sync_fade_deadline(&mut fade_deadline, &engine);

    loop {
        let init_als_deadline = engine.initial_als_deadline_ms().map(abs_instant);
        let als_rate_deadline = engine.next_als_deadline_ms().map(abs_instant);
        let save_deadline = saver.debounce_deadline();

        tokio::select! {
            _ = &mut ch.stop_rx => break,

            _ = sleep_until_opt(fade_deadline), if fade_deadline.is_some() => {
                let fired_at = fade_deadline.take().unwrap_or_else(Instant::now);
                let t = now_ms();
                let writes = engine.flush_writes(t);
                push_writes(&ch.desired_tx, &mut write_seq, &writes);
                sync_watch(&ch.state_tx, engine.snapshot());
                if engine.next_fade_delay_ms().is_some() {
                    fade_deadline = Some(
                        (fired_at + Duration::from_millis(FADE_STEP_MS)).max(Instant::now()),
                    );
                }
            }

            _ = sleep_until_opt(init_als_deadline), if init_als_deadline.is_some() => {
                let t = now_ms();
                let writes = engine.on_initial_als_timeout(t);
                push_writes(&ch.desired_tx, &mut write_seq, &writes);
                sync_watch(&ch.state_tx, engine.snapshot());
                sync_fade_deadline(&mut fade_deadline, &engine);
            }

            _ = sleep_until_opt(als_rate_deadline), if als_rate_deadline.is_some() => {
                let t = now_ms();
                let writes = engine.on_als_deadline(t);
                push_writes(&ch.desired_tx, &mut write_seq, &writes);
                sync_watch(&ch.state_tx, engine.snapshot());
                sync_fade_deadline(&mut fade_deadline, &engine);
            }

            _ = sleep_until_opt(save_deadline), if save_deadline.is_some() => {
                saver.start_brightness_save_if_due();
            }

            raw = saver.wait_raw(), if saver.has_in_flight() => {
                let t = now_ms();
                let ev = saver.finish_raw(raw, engine.persisted_state());
                let mut completions = Vec::new();
                match ev {
                    SaverEvent::BrightnessSaved => {}
                    SaverEvent::BrightnessFailed(CommitError::NotSaved(e)) => {
                        eprintln!("rouge-power: failed to save state.json: {e}");
                    }
                    SaverEvent::BrightnessFailed(CommitError::Unsure(e)) => {
                        eprintln!("rouge-power: unsure state.json save ({e}); exiting cleanly to restart from disk");
                        exit_failure = true;
                        break;
                    }
                    SaverEvent::PreferencesDone(done) => completions.push(done),
                }
                if apply_pref_completions(
                    completions,
                    &mut engine,
                    &mut saver,
                    &ch,
                    &mut write_seq,
                    &mut fade_deadline,
                    t,
                )
                .await
                {
                    exit_failure = true;
                    break;
                }
            }

            ev = recv_opt(&mut ch.logind_rx), if ch.logind_rx.is_some() => {
                let Some(ev) = ev else {
                    ch.logind_rx = None;
                    continue;
                };
                let t = now_ms();
                match ev {
                    LogindEvent::SessionActive(active) => {
                        let writes = engine.set_session_active(active, t);
                        push_writes(&ch.desired_tx, &mut write_seq, &writes);
                    }
                    LogindEvent::LidClosed(closed) => {
                        let writes = engine.set_lid_closed(closed, t);
                        push_writes(&ch.desired_tx, &mut write_seq, &writes);
                    }
                    LogindEvent::Reconnected { active, lid_closed } => {
                        let writes = engine.on_logind_reconnected(active, lid_closed, t);
                        push_writes(&ch.desired_tx, &mut write_seq, &writes);
                    }
                    LogindEvent::Write(WriteReport::Written { target, raw }) => {
                        engine.on_write_succeeded(target, raw);
                        let writes = engine.flush_writes(t);
                        push_writes(&ch.desired_tx, &mut write_seq, &writes);
                    }
                    LogindEvent::Write(WriteReport::EnteredInactive) => {
                        engine.on_inactive_session_race(t);
                    }
                    LogindEvent::Write(WriteReport::Failed { target, message }) => {
                        eprintln!("rouge-power: SetBrightness({target:?}) failed: {message}");
                    }
                }
                sync_watch(&ch.state_tx, engine.snapshot());
                sync_fade_deadline(&mut fade_deadline, &engine);
            }

            ev = recv_opt(&mut ch.sensor_rx), if ch.sensor_rx.is_some() => {
                let Some(ev) = ev else {
                    ch.sensor_rx = None;
                    continue;
                };
                let t = now_ms();
                let writes = match ev {
                    SensorEvent::Present(present) => engine.on_als_present(present, t),
                    SensorEvent::LuxMlux(mlux) => engine.on_als_lux_mlux(mlux, t),
                    SensorEvent::NoData => engine.on_als_no_data(t),
                    SensorEvent::Unavailable => engine.on_als_unavailable(t),
                };
                push_writes(&ch.desired_tx, &mut write_seq, &writes);
                sync_watch(&ch.state_tx, engine.snapshot());
                sync_fade_deadline(&mut fade_deadline, &engine);
            }

            ev = recv_opt(&mut ch.idle_rx), if ch.idle_rx.is_some() => {
                let Some(ev) = ev else {
                    ch.idle_rx = None;
                    continue;
                };
                let t = now_ms();
                let writes = match ev {
                    WaylandIdleEvent::Idled => engine.set_keyboard_idle(true, t),
                    WaylandIdleEvent::Resumed => engine.set_keyboard_idle(false, t),
                };
                push_writes(&ch.desired_tx, &mut write_seq, &writes);
                sync_watch(&ch.state_tx, engine.snapshot());
                sync_fade_deadline(&mut fade_deadline, &engine);
            }

            cmd = ch.cmd_rx.recv() => {
                let Some(cmd) = cmd else { break };
                let t = now_ms();
                if handle_varlink_command(
                    cmd,
                    &mut engine,
                    &mut saver,
                    &ch,
                    &mut write_seq,
                    &mut fade_deadline,
                    t,
                )
                .await
                {
                    exit_failure = true;
                    break;
                }
            }
        }
    }

    if !exit_failure && !saver.is_broken() {
        match saver
            .flush_on_shutdown(engine.persisted_state(), SHUTDOWN_FLUSH_TIMEOUT)
            .await
        {
            Ok(()) => {}
            Err(CommitError::NotSaved(e)) => {
                eprintln!("rouge-power: failed to flush pending state.json on shutdown: {e}");
            }
            Err(CommitError::Unsure(e)) => {
                eprintln!("rouge-power: unsure state.json flush on shutdown: {e}");
                exit_failure = true;
            }
        }
    }

    exit_failure
}

async fn handle_varlink_command(
    cmd: IncomingCommand,
    engine: &mut PowerEngine,
    saver: &mut StateSaver,
    ch: &ServiceChannels,
    write_seq: &mut u64,
    fade_deadline: &mut Option<Instant>,
    now_ms: u64,
) -> bool {
    match cmd.request {
        VarlinkRequest::GetState => {
            let _ = cmd
                .reply_tx
                .send(VarlinkReply::plain(state_reply_json(engine.snapshot(), false)));
            false
        }
        VarlinkRequest::SetBrightness { target, level_bps } => {
            let (effective, writes) = engine.set_brightness(target, level_bps, now_ms);
            push_writes(&ch.desired_tx, write_seq, &writes);
            sync_watch(&ch.state_tx, engine.snapshot());
            sync_fade_deadline(fade_deadline, engine);
            let _ = cmd
                .reply_tx
                .send(VarlinkReply::plain(effective_reply_json(effective)));
            saver.schedule_brightness(engine.persisted_state());
            false
        }
        VarlinkRequest::StepBrightness { target, delta_bps } => {
            let (effective, writes) = engine.step_brightness(target, delta_bps, now_ms);
            push_writes(&ch.desired_tx, write_seq, &writes);
            sync_watch(&ch.state_tx, engine.snapshot());
            sync_fade_deadline(fade_deadline, engine);
            let _ = cmd
                .reply_tx
                .send(VarlinkReply::plain(effective_reply_json(effective)));
            saver.schedule_brightness(engine.persisted_state());
            false
        }
        VarlinkRequest::SetPreferences(params) => {
            if let Some(immediate) =
                saver.submit_preferences(params, engine.persisted_state(), cmd.reply_tx)
            {
                return apply_pref_completions(
                    vec![immediate],
                    engine,
                    saver,
                    ch,
                    write_seq,
                    fade_deadline,
                    now_ms,
                )
                .await;
            }
            false
        }
        VarlinkRequest::Subscribe => false,
    }
}

async fn apply_pref_completions(
    initial: Vec<PrefCompletion>,
    engine: &mut PowerEngine,
    saver: &mut StateSaver,
    ch: &ServiceChannels,
    write_seq: &mut u64,
    fade_deadline: &mut Option<Instant>,
    now_ms: u64,
) -> bool {
    let mut pending = initial;
    while !pending.is_empty() {
        for done in std::mem::take(&mut pending) {
            match done.result {
                Ok(()) => {
                    let writes = engine.set_preferences(
                        done.params.auto_brightness,
                        done.params.keyboard_idle_timeout_sec,
                        now_ms,
                    );
                    push_writes(&ch.desired_tx, write_seq, &writes);
                    sync_watch(&ch.idle_timeout_tx, engine.preferences().keyboard_idle_timeout_sec);
                    sync_watch(&ch.auto_claim_tx, engine.wants_sensor_claim());
                    sync_watch(&ch.state_tx, engine.snapshot());
                    sync_fade_deadline(fade_deadline, engine);
                    let _ = done
                        .reply_tx
                        .send(VarlinkReply::plain(prefs_reply_json(engine.preferences())));
                }
                Err(CommitError::NotSaved(e)) => {
                    eprintln!("rouge-power: failed to save state.json: {e}");
                    let _ = done
                        .reply_tx
                        .send(VarlinkReply::plain(error_json(&format!("{INTERFACE}.Failed"))));
                }
                Err(CommitError::Unsure(e)) => {
                    eprintln!(
                        "rouge-power: unsure state.json save ({e}); exiting cleanly to restart from disk"
                    );
                    let (reply, flushed_rx) =
                        VarlinkReply::with_flush_ack(error_json(&format!("{INTERFACE}.Failed")));
                    let _ = done.reply_tx.send(reply);
                    // Point 26: let the connection task flush Failed before exit.
                    let _ = tokio::time::timeout(FAILED_FLUSH_TIMEOUT, flushed_rx).await;
                    return true;
                }
            }
        }
        pending = saver.pump_after_event(engine.persisted_state());
    }
    false
}

fn push_writes(
    desired_tx: &watch::Sender<DesiredHardwareTargets>,
    write_seq: &mut u64,
    writes: &[BrightnessWrite],
) {
    if writes.is_empty() {
        return;
    }
    *write_seq = write_seq.wrapping_add(1).max(1);
    let seq = *write_seq;
    desired_tx.send_modify(|slot| {
        for w in writes {
            slot.update_from_write(w, seq);
        }
    });
}

fn sync_watch<T: PartialEq>(tx: &watch::Sender<T>, val: T) {
    tx.send_if_modified(|cur| {
        if *cur != val {
            *cur = val;
            true
        } else {
            false
        }
    });
}

async fn sleep_until_opt(deadline: Option<Instant>) {
    match deadline {
        Some(d) => tokio::time::sleep_until(d).await,
        None => std::future::pending().await,
    }
}

async fn recv_opt<T>(rx: &mut Option<mpsc::Receiver<T>>) -> Option<T> {
    match rx {
        Some(r) => r.recv().await,
        None => std::future::pending().await,
    }
}
