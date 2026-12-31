//! Where swap is in files on the disk (D571), how much room is left, and when
//! that is nearly none: pure functions of readings. A proposal, tried only
//! where the guard watches: nothing is paused by it (spec 32 section 2.2.3).
//! A computer without swap files is judged by rule.rs, as before.
//!
//! Only room is looked at. Measured on one computer (8 GiB, a swap file
//! behind zswap), the whole system's full stall was 22 to 37 % while one
//! program filled the memory and 22 % on an ordinary day with 239 apps and
//! pages open, so a stall says nothing here.

use crate::read::mib;
use crate::rule::{Event, Over, Why, GO_AFTER, GO_ROOM, PAUSE_ROOM};
use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

/// Where systemd-oomd reads its settings, the directory that wins first.
pub const SYSTEMD: [&str; 4] = ["/etc/systemd", "/run/systemd", "/usr/local/lib/systemd", "/usr/lib/systemd"];
/// Its `SwapUsedLimit=` where none is set.
const OOMD_AS_SHIPPED: f64 = 0.90;
/// Short under this many seconds of the fill that is going on, and never
/// under less than `PAUSE_ROOM`.
pub const AHEAD: f64 = 8.0;
/// The fall of free swap is measured over this long. Where less is known yet,
/// it counts as having taken this long.
const RATE_OVER: Duration = Duration::from_secs(10);
/// What the swap service can still add, in bytes, as a decimal number. It
/// alone writes the file, at each change and every 10 s. Missing, unreadable
/// or older than `GROWABLE_AGE`: nothing.
pub const GROWABLE: &str = "/run/rouge-swap/growable";
pub const GROWABLE_AGE: Duration = Duration::from_secs(30);

/// The share of swap in use at which this image's systemd-oomd ends a program
/// (`SwapUsedLimit=`; 97 % where the guard pauses, as shipped elsewhere),
/// from `oomd.conf` and its drop-ins under `dirs`, read as systemd does.
pub fn oomd_limit(dirs: &[PathBuf]) -> f64 {
    let mut files: Vec<PathBuf> = dirs.iter().map(|d| d.join("oomd.conf")).find(|f| f.exists()).into_iter().collect();
    let mut drop_ins = BTreeMap::new();
    for dir in dirs {
        for f in fs::read_dir(dir.join("oomd.conf.d")).into_iter().flatten().flatten() {
            if f.path().extension().is_some_and(|e| e == "conf") {
                // A name in an earlier directory hides the same one later,
                // also as a link to /dev/null.
                drop_ins.entry(f.file_name()).or_insert_with(|| f.path());
            }
        }
    }
    files.extend(drop_ins.into_values());
    let mut limit = OOMD_AS_SHIPPED;
    for file in files {
        let mut ours = false;
        for line in fs::read_to_string(file).unwrap_or_default().lines().map(str::trim) {
            if line.starts_with('[') {
                ours = line == "[OOM]";
            } else if let Some((name, value)) = line.split_once('=').filter(|_| ours) {
                if name.trim() == "SwapUsedLimit" {
                    limit = share(value.trim()).unwrap_or(limit);
                }
            }
        }
    }
    limit
}

/// `97%`, `975‰` or `9750‱`; an empty value is the one as shipped.
fn share(value: &str) -> Option<f64> {
    if value.is_empty() {
        return Some(OOMD_AS_SHIPPED);
    }
    let (n, whole) = [('%', 100.0), ('‰', 1000.0), ('‱', 10000.0)].into_iter().find_map(|(mark, whole)| Some((value.strip_suffix(mark)?, whole)))?;
    n.parse::<f64>().ok().map(|n| n / whole).filter(|s| (0.0..=1.0).contains(s))
}

/// What one look gives where swap is in files; all in bytes but the limit.
#[derive(Debug, Clone, Copy, PartialEq)]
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
    /// oomd's line, as a share of swap (`oomd_limit`).
    pub oomd: f64,
}

/// What can still be had: what is available, and what of the anonymous memory
/// swap can still take before oomd's line, with what may still be added; less
/// what the pool may still grow, which is taken from memory.
pub fn room(d: &Disk) -> u64 {
    let kept = d.swap_total - (d.swap_total as f64 * d.oomd) as u64;
    let usable = d.swap_free.saturating_sub(kept).saturating_add(d.growable).min(d.anon);
    d.available.saturating_add(usable).saturating_sub(d.pool_most.saturating_sub(d.pool))
}

/// The rule over time.
#[derive(Default, Clone)]
pub struct Files {
    /// Swap that was free or could be added, at earlier looks.
    seen: VecDeque<(Duration, u64)>,
    short: bool,
    /// The rate and the floor of the last look, for the log.
    rate: u64,
    floor: u64,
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
        let rate = before.saturating_sub(left) as f64 / span.max(RATE_OVER).as_secs_f64();
        self.rate = rate as u64;
        self.floor = PAUSE_ROOM.max((rate * AHEAD) as u64);
        self.floor
    }

    /// What the last look was judged by, to end a log line with: days of use
    /// are to tell how often this would have paused.
    pub fn figures(&self) -> String {
        format!("; swap filling at {} MiB/s, short under {} MiB of room", mib(self.rate), mib(self.floor))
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
