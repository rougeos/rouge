//! Where swap is in files on the disk (D571), how much room is left, and when
//! that is nearly none: pure functions of readings. A proposal, tried only
//! where the guard watches: nothing is paused by it (spec 32 section 2.2.3).
//! A computer without swap files is judged by rule.rs, as before.
//!
//! Only room is looked at. Measured on one computer (8 GiB, a swap file
//! behind zswap), the whole system's full stall was 22 to 37 % while one
//! program filled the memory and 22 % on an ordinary day with 239 apps and
//! pages open, so a stall says nothing here.

use crate::rule::{Event, Over, Why, GO_AFTER, GO_ROOM, PAUSE_ROOM};
use std::collections::VecDeque;
use std::time::Duration;

/// The share of swap in use at which systemd-oomd ends a program where
/// pausing is on (pausing/oomd.conf.d): room ends there, not at a full swap.
pub const OOMD_SWAP: f64 = 0.97;
/// Short under this many seconds of the fill that is going on, and never
/// under less than `PAUSE_ROOM`.
pub const AHEAD: f64 = 3.0;
/// The fall of free swap is measured over this long.
const RATE_OVER: Duration = Duration::from_secs(3);
/// And not over less than this: two close looks make any rate.
const RATE_AT_LEAST: Duration = Duration::from_secs(1);
/// What the swap service can still add, in bytes, as a decimal number. It
/// alone writes the file, at each change and every 10 s. Missing, unreadable
/// or older than `GROWABLE_AGE`: nothing.
pub const GROWABLE: &str = "/run/rouge-swap/growable";
pub const GROWABLE_AGE: Duration = Duration::from_secs(30);

/// What one look gives where swap is in files; all in bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Disk {
    pub available: u64,
    pub anon: u64,
    pub swap_total: u64,
    pub swap_free: u64,
    /// What zswap's pool holds, and the most it may; 0 without zswap.
    pub pool: u64,
    pub pool_most: u64,
    /// What the swap service can still add.
    pub growable: u64,
}

/// What can still be had: what is available, and what of the anonymous memory
/// swap can still take before oomd's line, with what may still be added; less
/// what the pool may still grow, which is taken from memory.
pub fn room(d: &Disk) -> u64 {
    let kept = d.swap_total - (d.swap_total as f64 * OOMD_SWAP) as u64;
    let usable = d.swap_free.saturating_sub(kept).saturating_add(d.growable).min(d.anon);
    d.available.saturating_add(usable).saturating_sub(d.pool_most.saturating_sub(d.pool))
}

/// The rule over time.
#[derive(Default, Clone)]
pub struct Files {
    /// Swap that was free or could be added, at earlier looks.
    seen: VecDeque<(Duration, u64)>,
    short: bool,
    calm_since: Option<Duration>,
}

impl Files {
    /// The room under which memory is short, after a look at `at`: it rises
    /// with the rate at which swap is filling.
    pub fn floor(&mut self, at: Duration, d: &Disk) -> u64 {
        let left = d.swap_free.saturating_add(d.growable);
        self.seen.push_back((at, left));
        while self.seen.len() > 1 && at.saturating_sub(self.seen[1].0) >= RATE_OVER {
            self.seen.pop_front();
        }
        let (from, before) = self.seen[0];
        let span = at.saturating_sub(from);
        let rate = if span < RATE_AT_LEAST { 0.0 } else { before.saturating_sub(left) as f64 / span.as_secs_f64() };
        PAUSE_ROOM.max((rate * AHEAD) as u64)
    }

    /// Takes a look; says once that memory is short and once that it is over.
    /// Returns the room too.
    pub fn step(&mut self, at: Duration, d: &Disk) -> (Option<Event>, u64) {
        let (room, floor) = (room(d), self.floor(at, d));
        if !self.short {
            self.short = room < floor;
            self.calm_since = None;
            return (self.short.then_some(Event::Short(Why::Room)), room);
        }
        if room < floor + (GO_ROOM - PAUSE_ROOM) {
            self.calm_since = None;
            return (None, room);
        }
        let since = *self.calm_since.get_or_insert(at);
        let over = at.saturating_sub(since) >= GO_AFTER;
        self.short = !over;
        (over.then_some(Event::Over(Over::Room)), room)
    }
}

#[cfg(test)]
mod tests;
