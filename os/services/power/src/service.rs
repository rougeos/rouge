// SPDX-License-Identifier: GPL-3.0-only
//! Event-only main service loop owning [`PowerEngine`].
//!
//! Never awaits D-Bus or disk I/O directly:
//! - Hardware writes travel through a `watch` slot to the `logind` writer task;
//!   outcomes arrive back as `LogindEvent::Write(WriteReport)`.
//! - State persistence runs on the dedicated `StateSaver` `std::thread` with
//!   one unified desired-state slot and sequence-numbered preference waiters.
//! - Idle timeout and sensor-claim state travel in `watch` channels.
//! - Fade, startup-ALS, rate-limited ALS, and save deadlines are absolute
//!   instants tracked outside the `select!` loop so unrelated events never
//!   reset them.

use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;

use crate::engine::{BrightnessWrite, FADE_STEP_MS, PowerEngine, PowerStateSnapshot};
use crate::logind::{DesiredHardwareTargets, LogindEvent, WriteReport};
use crate::sensor::{SensorClaim, SensorEvent};
use crate::state::{CommitError, SaveFinish, StateSaver};
use crate::varlink::{
    IncomingCommand, VarlinkReply, VarlinkRequest, effective_reply_json, state_reply_json,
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
    pub auto_claim_tx: watch::Sender<SensorClaim>,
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

/// Run the event-only main loop until `stop_rx` triggers, an established
/// system D-Bus connection drops, or an `Unsure` state error requires
/// restarting from disk. Returns `true` when the process should exit non-zero.
pub async fn run_service_loop(
    mut engine: PowerEngine,
    mut saver: StateSaver,
    mut ch: ServiceChannels,
) -> bool {
    let start_instant = Instant::now();
    let now_ms = || start_instant.elapsed().as_millis() as u64;
    let abs_instant = |ms: u64| start_instant + Duration::from_millis(ms);

    let mut write_seq: u64 = 0;
    let mut active_epoch: u64 = 0;
    let mut fade_deadline: Option<Instant> = None;
    let mut exit_failure = false;

    let startup_writes = engine.flush_writes(now_ms());
    push_writes(&ch.desired_tx, &mut write_seq, &startup_writes);
    sync_watch(&ch.idle_timeout_tx, engine.preferences().keyboard_idle_timeout_sec);
    sync_watch(
        &ch.auto_claim_tx,
        SensorClaim::new(engine.wants_sensor_claim(), active_epoch),
    );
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
                saver.start_save_if_due();
            }

            raw = saver.wait_raw(), if saver.has_in_flight() => {
                if let SaveFinish::Unsure(acks) = saver.finish_raw(raw) {
                    for ack in acks {
                        let _ = tokio::time::timeout(FAILED_FLUSH_TIMEOUT, ack).await;
                    }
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
                        if active {
                            active_epoch = active_epoch.wrapping_add(1);
                        }
                        let writes = engine.set_session_active(active, t);
                        push_writes(&ch.desired_tx, &mut write_seq, &writes);
                        sync_watch(
                            &ch.auto_claim_tx,
                            SensorClaim::new(engine.wants_sensor_claim(), active_epoch),
                        );
                    }
                    LogindEvent::LidClosed(closed) => {
                        let writes = engine.set_lid_closed(closed, t);
                        push_writes(&ch.desired_tx, &mut write_seq, &writes);
                    }
                    LogindEvent::Reconnected { active, lid_closed } => {
                        if active {
                            active_epoch = active_epoch.wrapping_add(1);
                        }
                        let writes = engine.on_logind_reconnected(active, lid_closed, t);
                        push_writes(&ch.desired_tx, &mut write_seq, &writes);
                        sync_watch(
                            &ch.auto_claim_tx,
                            SensorClaim::new(engine.wants_sensor_claim(), active_epoch),
                        );
                    }
                    LogindEvent::Write(WriteReport::Written { target, raw }) => {
                        engine.on_write_succeeded(target, raw);
                        let writes = engine.flush_writes(t);
                        push_writes(&ch.desired_tx, &mut write_seq, &writes);
                    }
                    LogindEvent::Write(WriteReport::EnteredInactive) => {
                        engine.on_inactive_session_race(t);
                        sync_watch(
                            &ch.auto_claim_tx,
                            SensorClaim::new(engine.wants_sensor_claim(), active_epoch),
                        );
                    }
                    LogindEvent::Write(WriteReport::Failed { target, message }) => {
                        log!("rouge-power: SetBrightness({target:?}) failed: {message}");
                    }
                    LogindEvent::BusDisconnected => {
                        log!("rouge-power: system D-Bus connection closed; exiting for restart");
                        exit_failure = true;
                        break;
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
                    SensorEvent::BusDisconnected => {
                        log!("rouge-power: sensor D-Bus connection closed; exiting for restart");
                        exit_failure = true;
                        break;
                    }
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
                    active_epoch,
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

    if !saver.is_broken() {
        match saver
            .flush_on_shutdown(engine.persisted_state(), SHUTDOWN_FLUSH_TIMEOUT)
            .await
        {
            Ok(()) => {}
            Err(CommitError::NotSaved(e)) => {
                log!("rouge-power: failed to flush pending state.json on shutdown: {e}");
            }
            Err(CommitError::Unsure(e)) => {
                log!("rouge-power: unsure state.json flush on shutdown: {e}");
                exit_failure = true;
            }
        }
    }

    exit_failure
}

#[allow(clippy::too_many_arguments)]
async fn handle_varlink_command(
    cmd: IncomingCommand,
    engine: &mut PowerEngine,
    saver: &mut StateSaver,
    ch: &ServiceChannels,
    write_seq: &mut u64,
    active_epoch: u64,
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
            let writes = engine.set_preferences(
                params.auto_brightness,
                params.keyboard_idle_timeout_sec,
                now_ms,
            );
            push_writes(&ch.desired_tx, write_seq, &writes);
            sync_watch(&ch.idle_timeout_tx, engine.preferences().keyboard_idle_timeout_sec);
            sync_watch(
                &ch.auto_claim_tx,
                SensorClaim::new(engine.wants_sensor_claim(), active_epoch),
            );
            sync_watch(&ch.state_tx, engine.snapshot());
            sync_fade_deadline(fade_deadline, engine);
            if let Some(ack) = saver.schedule_preferences(engine.persisted_state(), cmd.reply_tx) {
                let _ = tokio::time::timeout(FAILED_FLUSH_TIMEOUT, ack).await;
                return true;
            }
            false
        }
        VarlinkRequest::Subscribe => false,
    }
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
