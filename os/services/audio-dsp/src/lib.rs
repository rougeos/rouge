// SPDX-License-Identifier: MIT
//! `rouge-audio-dsp` — Hardware-agnostic speaker protection lease and ceiling library (Stage C1a).
//! Unified production state machine (`run_lease_loop`) enforcing invariants I1–I8.

pub mod alsa;
pub mod json;
pub mod profiles;

use std::fmt;

use profiles::SpeakerProfile;

pub const IDLE_POLL_MS: u64 = 1000;
pub const MIN_HOLD_TIMER_MARGIN_MS: u64 = 50;
const INITIAL_BACKOFF_MS: u64 = 100;
const MAX_BACKOFF_MS: u64 = 1000;
const MAX_LAPSE_MARGIN_MS: u64 = 25;
const MAX_UNCONFIRMED_ATTEMPTS: u32 = 3;
const EVENT_BURST_LIMIT: u32 = 8;
const EVENT_WINDOW_MS: u64 = 20;
const EVENT_PACE_MS: u64 = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseError {
    Transient(String),
    Fatal(String),
}
impl LeaseError {
    pub fn into_message(self) -> String {
        match self { LeaseError::Transient(m) | LeaseError::Fatal(m) => m }
    }
    fn is_fatal(&self) -> bool { matches!(self, LeaseError::Fatal(_)) }
}
impl fmt::Display for LeaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { LeaseError::Transient(m) | LeaseError::Fatal(m) => f.write_str(m) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseEvent {
    ControlWakeup,
    ControlInfoChanged,
    Timeout,
    StopRequested,
    TransientFault(String),
    CardLost(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseExit {
    Stop,
    CardLost(String),
}

pub trait LeaseOps {
    fn stop_requested(&self) -> bool;
    fn has_activity_control(&self) -> bool;
    fn now_boottime_ms(&self) -> Result<u64, LeaseError>;
    fn read_activity_active(&mut self) -> Result<Option<bool>, LeaseError>;
    fn refresh_ranges(&mut self, require_zero_db_top: bool) -> Result<(), LeaseError>;
    fn clamp_all_safe(&mut self, verify_readback: bool) -> Result<(), LeaseError>;
    fn write_ceiling_gain(&mut self) -> Result<(), LeaseError>;
    fn ping_unlock(&mut self) -> Result<(), LeaseError>;
    fn revoke_unlock(&mut self) -> Result<bool, LeaseError>;
    fn poll_control(&mut self, timeout_ms: u64) -> Result<LeaseEvent, LeaseError>;
    fn sleep_backoff(&mut self, duration_ms: u64) -> bool;
}

/// Elapsed `CLOCK_BOOTTIME` cutoff treating a lease as possibly lapsed (I6).
pub fn lease_lapse_cutoff_ms(ping_interval_ms: u64, lease_timeout_ms: u64) -> u64 {
    let margin = MAX_LAPSE_MARGIN_MS.min(lease_timeout_ms.saturating_sub(ping_interval_ms) / 2);
    lease_timeout_ms.saturating_sub(margin)
}

/// Extra `CLOCK_MONOTONIC` shutdown-hold margin covering `jiffies` tick (10 ms) + timer-wheel
/// slack (`ceil(lease / 16)`), at least 50 ms (I5/F1).
pub fn shutdown_hold_margin_ms(lease_timeout_ms: u64) -> u64 {
    lease_timeout_ms.div_ceil(16).saturating_add(10).max(MIN_HOLD_TIMER_MARGIN_MS)
}

/// Remaining nanoseconds to hold `ELEM_LOCK` on `CLOCK_MONOTONIC` when an active lease cannot
/// be revoked, at full nanosecond resolution plus kernel-timer margin (I5/F1).
pub fn remaining_lease_hold_ns(
    lease_active: bool, revoke_ok: bool, last_grant_ns: Option<u128>, now_ns: u128, lease_timeout_ms: u64,
) -> u128 {
    if !lease_active || revoke_ok { return 0; }
    let target_ns = u128::from(lease_timeout_ms.saturating_add(shutdown_hold_margin_ms(lease_timeout_ms)))
        .saturating_mul(1_000_000);
    match last_grant_ns {
        Some(t0) => target_ns.saturating_sub(now_ns.saturating_sub(t0)),
        None => target_ns,
    }
}

/// Remaining milliseconds (rounded UP, never truncated) to hold `ELEM_LOCK` on shutdown (I5/F1).
pub fn remaining_lease_hold_ms(
    lease_active: bool, revoke_ok: bool, last_grant_ns: Option<u128>, now_ns: u128, lease_timeout_ms: u64,
) -> u64 {
    remaining_lease_hold_ns(lease_active, revoke_ok, last_grant_ns, now_ns, lease_timeout_ms)
        .div_ceil(1_000_000)
        .min(u128::from(u64::MAX)) as u64
}

/// R1: Explicit three-state lease phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoopPhase {
    Locked,
    Unlocked { since: u64 },
    Unconfirmed { attempts: u32 },
}

enum TimeCheck { Valid(u64), Lapsed, Exit(LeaseExit) }

struct LoopState {
    phase: LoopPhase,
    backoff_ms: u64,
    event_window_start_ms: Option<u64>,
    event_window_count: u32,
}

impl LoopState {
    fn enter_unconfirmed(&mut self) {
        if !matches!(self.phase, LoopPhase::Unconfirmed { .. }) {
            self.phase = LoopPhase::Unconfirmed { attempts: 0 };
        }
    }

    fn rollback<O: LeaseOps>(&mut self, ops: &mut O) -> Result<(), LeaseError> {
        let mk = |fat, msg| if fat { LeaseError::Fatal(msg) } else { LeaseError::Transient(msg) };
        match (ops.clamp_all_safe(false), ops.revoke_unlock()) {
            (Ok(()), Ok(true)) => { self.phase = LoopPhase::Locked; Ok(()) }
            (Ok(()), Ok(false)) => {
                self.enter_unconfirmed();
                Err(LeaseError::Transient("lease could not be revoked immediately".into()))
            }
            (Err(c), Ok(r)) => {
                self.enter_unconfirmed();
                Err(mk(c.is_fatal(), if r { format!("emergency clamp failed: {c}") } else { format!("emergency clamp failed ({c}); lease not revoked") }))
            }
            (Ok(()), Err(r)) => {
                self.enter_unconfirmed();
                Err(mk(r.is_fatal(), format!("emergency revoke failed: {r}")))
            }
            (Err(c), Err(r)) => {
                self.enter_unconfirmed();
                Err(mk(c.is_fatal() || r.is_fatal(), format!("emergency clamp ({c}); revoke ({r})")))
            }
        }
    }

    /// R2: Single lapse rule for every time read while `Unlocked { since }`.
    fn check_lapse<O: LeaseOps>(&mut self, ops: &mut O, since: u64, lapse_ms: u64) -> Result<TimeCheck, String> {
        let now = match ops.now_boottime_ms() {
            Ok(t) => t,
            Err(err) => return Ok(match self.handle_err(ops, err)? {
                Some(exit) => TimeCheck::Exit(exit),
                None => TimeCheck::Lapsed,
            }),
        };
        if now.saturating_sub(since) >= lapse_ms {
            let _ = ops.refresh_ranges(false);
            return match self.rollback(ops) {
                Ok(()) | Err(LeaseError::Transient(_)) => Ok(TimeCheck::Lapsed),
                Err(LeaseError::Fatal(m)) => Err(m),
            };
        }
        Ok(TimeCheck::Valid(now))
    }

    fn handle_err<O: LeaseOps>(&mut self, ops: &mut O, err: LeaseError) -> Result<Option<LeaseExit>, String> {
        let rb = self.rollback(ops);
        if ops.stop_requested() {
            rb.map_err(LeaseError::into_message)?;
            return Ok(Some(LeaseExit::Stop));
        }
        match (err, rb) {
            (LeaseError::Transient(_), Ok(())) => {
                if ops.sleep_backoff(self.backoff_ms) { return Ok(Some(LeaseExit::Stop)); }
                self.backoff_ms = self.backoff_ms.saturating_mul(2).min(MAX_BACKOFF_MS);
                Ok(None)
            }
            (LeaseError::Transient(_), Err(LeaseError::Transient(_))) => Ok(None),
            (LeaseError::Transient(e), Err(LeaseError::Fatal(r))) => Err(format!("{e}; {r}")),
            (LeaseError::Fatal(e), Ok(())) => Err(e),
            (LeaseError::Fatal(e), Err(r)) => Err(format!("{e}; {r}")),
        }
    }

    /// F7: Rate-bound event wake-up bursts without delaying renewals or stops.
    fn pace_event_burst<O: LeaseOps>(&mut self, ops: &mut O, now_ms: u64, max_sleep_ms: u64) -> bool {
        match self.event_window_start_ms {
            Some(ws) if now_ms.saturating_sub(ws) < EVENT_WINDOW_MS => {
                self.event_window_count = self.event_window_count.saturating_add(1);
                if self.event_window_count > EVENT_BURST_LIMIT {
                    let delay = EVENT_PACE_MS.min(max_sleep_ms);
                    if delay > 0 && ops.sleep_backoff(delay) { return true; }
                }
            }
            _ => { self.event_window_start_ms = Some(now_ms); self.event_window_count = 1; }
        }
        false
    }
}

macro_rules! try_step {
    ($st:expr, $ops:expr, $expr:expr) => {
        match $expr {
            Ok(v) => v,
            Err(err) => {
                if let Some(exit) = $st.handle_err($ops, err)? { return Ok(exit); }
                continue;
            }
        }
    };
}

macro_rules! check_lapse {
    ($st:expr, $ops:expr, $since:expr, $lapse:expr) => {
        match $st.check_lapse($ops, $since, $lapse)? {
            TimeCheck::Valid(now) => now,
            TimeCheck::Lapsed => continue,
            TimeCheck::Exit(exit) => return Ok(exit),
        }
    };
}

macro_rules! stop_if_requested {
    ($st:expr, $ops:expr) => {
        if $ops.stop_requested() {
            $st.rollback($ops).map_err(LeaseError::into_message)?;
            return Ok(LeaseExit::Stop);
        }
    };
}

/// Unified Stage C1a production lease-and-ceiling state machine (I1–I8).
pub fn run_lease_loop<O: LeaseOps>(profile: &SpeakerProfile, ops: &mut O) -> Result<LeaseExit, String> {
    profile.validate()?;
    let ping_ms = profile.kernel_guard.ping_interval_ms;
    let poll_ms = profile.kernel_guard.poll_timeout_ms;
    let lapse_ms = lease_lapse_cutoff_ms(ping_ms, profile.kernel_guard.lease_timeout_ms);

    // I3: Clamp with readback verify and revoke unlock_control = 0 before waiting.
    ops.refresh_ranges(false).map_err(LeaseError::into_message)?;
    ops.clamp_all_safe(true).map_err(LeaseError::into_message)?;
    let startup_revoked = ops.revoke_unlock().map_err(LeaseError::into_message)?;

    let mut st = LoopState {
        phase: if startup_revoked { LoopPhase::Locked } else { LoopPhase::Unconfirmed { attempts: 0 } },
        backoff_ms: INITIAL_BACKOFF_MS,
        event_window_start_ms: None,
        event_window_count: 0,
    };

    loop {
        // R1: Unconfirmed ONLY retries clamp + revoke; never idles, never unlocks, exits Err after bound.
        if let LoopPhase::Unconfirmed { attempts } = st.phase {
            if ops.stop_requested() || ops.sleep_backoff(st.backoff_ms) {
                let _ = ops.refresh_ranges(false);
                st.rollback(ops).map_err(LeaseError::into_message)?;
                return Ok(LeaseExit::Stop);
            }
            st.backoff_ms = st.backoff_ms.saturating_mul(2).min(MAX_BACKOFF_MS);
            let _ = ops.refresh_ranges(false);
            match st.rollback(ops) {
                Ok(()) => st.backoff_ms = INITIAL_BACKOFF_MS,
                Err(LeaseError::Fatal(m)) => return Err(m),
                Err(LeaseError::Transient(m)) => {
                    let next = attempts + 1;
                    if next >= MAX_UNCONFIRMED_ATTEMPTS {
                        return Err(format!("could not confirm clamp and lease revocation after {next} retries: {m}"));
                    }
                    st.phase = LoopPhase::Unconfirmed { attempts: next };
                }
            }
            continue;
        }

        if ops.stop_requested() {
            if matches!(st.phase, LoopPhase::Unlocked { .. }) {
                st.rollback(ops).map_err(LeaseError::into_message)?;
            }
            return Ok(LeaseExit::Stop);
        }

        if ops.has_activity_control() && try_step!(st, ops, ops.read_activity_active()) == Some(false) {
            if matches!(st.phase, LoopPhase::Unlocked { .. }) {
                match st.rollback(ops) {
                    Ok(()) => {}
                    Err(LeaseError::Transient(_)) => continue,
                    Err(LeaseError::Fatal(m)) => return Err(m),
                }
            }
            match try_step!(st, ops, ops.poll_control(IDLE_POLL_MS)) {
                LeaseEvent::StopRequested => return Ok(LeaseExit::Stop),
                LeaseEvent::CardLost(m) => return Ok(LeaseExit::CardLost(m)),
                LeaseEvent::TransientFault(_) => {
                    if ops.sleep_backoff(st.backoff_ms) { return Ok(LeaseExit::Stop); }
                    st.backoff_ms = st.backoff_ms.saturating_mul(2).min(MAX_BACKOFF_MS);
                }
                LeaseEvent::ControlWakeup | LeaseEvent::ControlInfoChanged => {
                    st.backoff_ms = INITIAL_BACKOFF_MS;
                    let now_idle = try_step!(st, ops, ops.now_boottime_ms());
                    if st.pace_event_burst(ops, now_idle, EVENT_PACE_MS) { return Ok(LeaseExit::Stop); }
                }
                LeaseEvent::Timeout => { st.backoff_ms = INITIAL_BACKOFF_MS; }
            }
            continue;
        }

        match st.phase {
            LoopPhase::Unconfirmed { .. } => unreachable!(),
            LoopPhase::Locked => {
                // I4: First unlock transaction (locked safe+verify -> ping -> unlocked TLV -> ceiling).
                try_step!(st, ops, ops.refresh_ranges(false));
                try_step!(st, ops, ops.clamp_all_safe(true));
                if ops.stop_requested() { return Ok(LeaseExit::Stop); }
                let t_before = try_step!(st, ops, ops.now_boottime_ms());
                try_step!(st, ops, ops.ping_unlock());
                st.phase = LoopPhase::Unlocked { since: t_before };
                stop_if_requested!(st, ops);
                let _ = check_lapse!(st, ops, t_before, lapse_ms);
                try_step!(st, ops, ops.refresh_ranges(true));
                stop_if_requested!(st, ops);
                let _ = check_lapse!(st, ops, t_before, lapse_ms);
                try_step!(st, ops, ops.write_ceiling_gain());
                stop_if_requested!(st, ops);
                let _ = check_lapse!(st, ops, t_before, lapse_ms);
                st.backoff_ms = INITIAL_BACKOFF_MS;
            }
            LoopPhase::Unlocked { since } => {
                let now = check_lapse!(st, ops, since, lapse_ms);
                let elapsed = now.saturating_sub(since);
                if elapsed >= ping_ms {
                    // I2/I6/R2: Refresh unlocked ranges, write ceiling, ping — every timestamp vs `since`.
                    try_step!(st, ops, ops.refresh_ranges(true));
                    stop_if_requested!(st, ops);
                    let _ = check_lapse!(st, ops, since, lapse_ms);
                    try_step!(st, ops, ops.write_ceiling_gain());
                    stop_if_requested!(st, ops);
                    let t_before = check_lapse!(st, ops, since, lapse_ms);
                    try_step!(st, ops, ops.ping_unlock());
                    let _ = check_lapse!(st, ops, since, lapse_ms);
                    st.phase = LoopPhase::Unlocked { since: t_before };
                    st.backoff_ms = INITIAL_BACKOFF_MS;
                    continue;
                }

                let wait_ms = ping_ms.saturating_sub(elapsed).min(poll_ms).max(1);
                match try_step!(st, ops, ops.poll_control(wait_ms)) {
                    LeaseEvent::StopRequested => {
                        st.rollback(ops).map_err(LeaseError::into_message)?;
                        return Ok(LeaseExit::Stop);
                    }
                    LeaseEvent::CardLost(m) => {
                        st.rollback(ops).map_err(|e| format!("card lost ({m}); {e}"))?;
                        return Ok(LeaseExit::CardLost(m));
                    }
                    LeaseEvent::TransientFault(m) => {
                        if let Some(exit) = st.handle_err(ops, LeaseError::Transient(m))? { return Ok(exit); }
                    }
                    LeaseEvent::ControlInfoChanged => {
                        let _ = check_lapse!(st, ops, since, lapse_ms);
                        try_step!(st, ops, ops.refresh_ranges(true));
                        stop_if_requested!(st, ops);
                        let _ = check_lapse!(st, ops, since, lapse_ms);
                        try_step!(st, ops, ops.write_ceiling_gain());
                        let now_after = check_lapse!(st, ops, since, lapse_ms);
                        if st.pace_event_burst(ops, now_after, ping_ms.saturating_sub(now_after.saturating_sub(since))) {
                            st.rollback(ops).map_err(LeaseError::into_message)?;
                            return Ok(LeaseExit::Stop);
                        }
                    }
                    LeaseEvent::ControlWakeup => {
                        let now_ev = check_lapse!(st, ops, since, lapse_ms);
                        if st.pace_event_burst(ops, now_ev, ping_ms.saturating_sub(now_ev.saturating_sub(since))) {
                            st.rollback(ops).map_err(LeaseError::into_message)?;
                            return Ok(LeaseExit::Stop);
                        }
                    }
                    LeaseEvent::Timeout => {}
                }
            }
        }
    }
}
