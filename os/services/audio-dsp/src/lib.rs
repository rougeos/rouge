// SPDX-License-Identifier: MIT
//! `rouge-audio-dsp` — Hardware-agnostic speaker protection lease and ceiling library (Stage C1a).
//! Unified production state machine (`run_lease_loop`) enforcing invariants I1–I8.

pub mod alsa;
pub mod json;
pub mod profiles;

use std::fmt;

use profiles::SpeakerProfile;

pub const IDLE_POLL_MS: u64 = 1000;
const INITIAL_BACKOFF_MS: u64 = 100;
const MAX_BACKOFF_MS: u64 = 1000;
const MAX_LAPSE_MARGIN_MS: u64 = 25;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseError {
    Transient(String),
    Fatal(String),
}
impl LeaseError {
    pub fn into_message(self) -> String {
        match self { LeaseError::Transient(m) | LeaseError::Fatal(m) => m }
    }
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

/// Remaining ms to hold `ELEM_LOCK` at `safe_gain_cdb` when an active lease cannot be revoked (I5).
pub fn remaining_lease_hold_ms(
    lease_active: bool, revoke_ok: bool, last_grant_ms: Option<u64>, now_ms: u64, lease_timeout_ms: u64,
) -> u64 {
    if !lease_active || revoke_ok { return 0; }
    match last_grant_ms {
        Some(t0) => lease_timeout_ms.saturating_sub(now_ms.saturating_sub(t0)),
        None => lease_timeout_ms,
    }
}

struct LoopState {
    unlocked: bool,
    last_renewal_ok_ms: Option<u64>,
    backoff_ms: u64,
}

impl LoopState {
    fn rollback<O: LeaseOps>(&mut self, ops: &mut O) -> Result<(), String> {
        self.unlocked = false;
        self.last_renewal_ok_ms = None;
        match (ops.clamp_all_safe(false), ops.revoke_unlock()) {
            (Ok(()), Ok(_)) => Ok(()),
            (Err(c), Ok(_)) => Err(format!("emergency clamp failed: {c}")),
            (Ok(()), Err(r)) => Err(format!("emergency revoke failed: {r}")),
            (Err(c), Err(r)) => Err(format!("emergency clamp ({c}); revoke ({r})")),
        }
    }

    fn handle_err<O: LeaseOps>(&mut self, ops: &mut O, err: LeaseError) -> Result<Option<LeaseExit>, String> {
        let was_unlocked = self.unlocked;
        let rb = self.rollback(ops);
        if ops.stop_requested() {
            if was_unlocked { rb?; }
            return Ok(Some(LeaseExit::Stop));
        }
        match err {
            LeaseError::Transient(_) => {
                if ops.sleep_backoff(self.backoff_ms) { return Ok(Some(LeaseExit::Stop)); }
                self.backoff_ms = self.backoff_ms.saturating_mul(2).min(MAX_BACKOFF_MS);
                Ok(None)
            }
            LeaseError::Fatal(msg) => rb.map_err(|e| format!("{msg}; {e}")).and(Err(msg)),
        }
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

/// Unified Stage C1a production lease-and-ceiling state machine (I1–I8).
pub fn run_lease_loop<O: LeaseOps>(profile: &SpeakerProfile, ops: &mut O) -> Result<LeaseExit, String> {
    profile.validate()?;
    let ping_ms = profile.kernel_guard.ping_interval_ms;
    let poll_ms = profile.kernel_guard.poll_timeout_ms;
    let lapse_ms = lease_lapse_cutoff_ms(ping_ms, profile.kernel_guard.lease_timeout_ms);

    // I3: Clamp with readback verify and revoke unlock_control = 0 before waiting.
    ops.refresh_ranges(false).map_err(LeaseError::into_message)?;
    ops.clamp_all_safe(true).map_err(LeaseError::into_message)?;
    ops.revoke_unlock().map_err(LeaseError::into_message)?;

    let mut st = LoopState { unlocked: false, last_renewal_ok_ms: None, backoff_ms: INITIAL_BACKOFF_MS };

    loop {
        if ops.stop_requested() {
            if st.unlocked { st.rollback(ops)?; }
            return Ok(LeaseExit::Stop);
        }

        if ops.has_activity_control() && try_step!(st, ops, ops.read_activity_active()) == Some(false) {
            if st.unlocked { st.rollback(ops)?; }
            match try_step!(st, ops, ops.poll_control(IDLE_POLL_MS)) {
                LeaseEvent::StopRequested => return Ok(LeaseExit::Stop),
                LeaseEvent::CardLost(m) => return Ok(LeaseExit::CardLost(m)),
                LeaseEvent::TransientFault(_) => {
                    if ops.sleep_backoff(st.backoff_ms) { return Ok(LeaseExit::Stop); }
                    st.backoff_ms = st.backoff_ms.saturating_mul(2).min(MAX_BACKOFF_MS);
                }
                LeaseEvent::ControlWakeup | LeaseEvent::ControlInfoChanged | LeaseEvent::Timeout => {
                    st.backoff_ms = INITIAL_BACKOFF_MS;
                }
            }
            continue;
        }

        // I6: Treat any possibly lapsed lease (including suspend jumps) as locked.
        if st.unlocked {
            let now = try_step!(st, ops, ops.now_boottime_ms());
            if st.last_renewal_ok_ms.map_or(true, |p| now.saturating_sub(p) >= lapse_ms) {
                let _ = ops.refresh_ranges(false);
                try_step!(st, ops, st.rollback(ops).map_err(LeaseError::Fatal));
            }
        }

        if !st.unlocked {
            // I4: First unlock transaction (locked safe+verify -> ping -> unlocked TLV -> ceiling).
            try_step!(st, ops, ops.refresh_ranges(false));
            try_step!(st, ops, ops.clamp_all_safe(true));
            if ops.stop_requested() { return Ok(LeaseExit::Stop); }
            let t_before = try_step!(st, ops, ops.now_boottime_ms());
            try_step!(st, ops, ops.ping_unlock());
            st.unlocked = true;
            let t_after = try_step!(st, ops, ops.now_boottime_ms());
            if ops.stop_requested() { st.rollback(ops)?; return Ok(LeaseExit::Stop); }
            if t_after.saturating_sub(t_before) >= lapse_ms {
                let _ = ops.refresh_ranges(false);
                try_step!(st, ops, st.rollback(ops).map_err(LeaseError::Fatal));
                continue;
            }
            try_step!(st, ops, ops.refresh_ranges(true));
            if ops.stop_requested() { st.rollback(ops)?; return Ok(LeaseExit::Stop); }
            try_step!(st, ops, ops.write_ceiling_gain());
            st.last_renewal_ok_ms = Some(t_before);
            st.backoff_ms = INITIAL_BACKOFF_MS;
            continue;
        }

        let now = try_step!(st, ops, ops.now_boottime_ms());
        let prev = st.last_renewal_ok_ms.unwrap_or(0);
        let elapsed = now.saturating_sub(prev);

        if elapsed >= ping_ms {
            // I2/I6: Refresh unlocked ranges/TLV, re-check lapse and stop BEFORE writing ceiling.
            try_step!(st, ops, ops.refresh_ranges(true));
            if ops.stop_requested() { st.rollback(ops)?; return Ok(LeaseExit::Stop); }
            let t_pre_write = try_step!(st, ops, ops.now_boottime_ms());
            if t_pre_write.saturating_sub(prev) >= lapse_ms {
                let _ = ops.refresh_ranges(false);
                try_step!(st, ops, st.rollback(ops).map_err(LeaseError::Fatal));
                continue;
            }
            if ops.stop_requested() { st.rollback(ops)?; return Ok(LeaseExit::Stop); }
            try_step!(st, ops, ops.write_ceiling_gain());
            let t_before = try_step!(st, ops, ops.now_boottime_ms());
            if t_before.saturating_sub(prev) >= lapse_ms {
                let _ = ops.refresh_ranges(false);
                try_step!(st, ops, st.rollback(ops).map_err(LeaseError::Fatal));
                continue;
            }
            if ops.stop_requested() { st.rollback(ops)?; return Ok(LeaseExit::Stop); }
            try_step!(st, ops, ops.ping_unlock());
            let t_after = try_step!(st, ops, ops.now_boottime_ms());
            if t_after.saturating_sub(t_before) >= lapse_ms {
                let _ = ops.refresh_ranges(false);
                try_step!(st, ops, st.rollback(ops).map_err(LeaseError::Fatal));
                continue;
            }
            st.last_renewal_ok_ms = Some(t_before);
            st.backoff_ms = INITIAL_BACKOFF_MS;
            continue;
        }

        let wait_ms = ping_ms.saturating_sub(elapsed).min(poll_ms).max(1);
        match try_step!(st, ops, ops.poll_control(wait_ms)) {
            LeaseEvent::StopRequested => { st.rollback(ops)?; return Ok(LeaseExit::Stop); }
            LeaseEvent::CardLost(m) => { let _ = st.rollback(ops); return Ok(LeaseExit::CardLost(m)); }
            LeaseEvent::TransientFault(m) => {
                if let Some(exit) = st.handle_err(ops, LeaseError::Transient(m))? { return Ok(exit); }
            }
            LeaseEvent::ControlInfoChanged => {
                let now_ev = try_step!(st, ops, ops.now_boottime_ms());
                if st.last_renewal_ok_ms.map_or(true, |p| now_ev.saturating_sub(p) >= lapse_ms) {
                    let _ = ops.refresh_ranges(false);
                    try_step!(st, ops, st.rollback(ops).map_err(LeaseError::Fatal));
                    continue;
                }
                try_step!(st, ops, ops.refresh_ranges(true));
                if ops.stop_requested() { st.rollback(ops)?; return Ok(LeaseExit::Stop); }
                let now_ev2 = try_step!(st, ops, ops.now_boottime_ms());
                if st.last_renewal_ok_ms.map_or(true, |p| now_ev2.saturating_sub(p) >= lapse_ms) {
                    let _ = ops.refresh_ranges(false);
                    try_step!(st, ops, st.rollback(ops).map_err(LeaseError::Fatal));
                    continue;
                }
                try_step!(st, ops, ops.write_ceiling_gain());
            }
            LeaseEvent::ControlWakeup | LeaseEvent::Timeout => {}
        }
    }
}
