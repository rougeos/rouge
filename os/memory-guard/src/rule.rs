//! When memory is short (spec 32 section 2.2): pure functions of readings,
//! and every number they use.

use std::collections::VecDeque;
use std::time::Duration;

pub const MIB: u64 = 1 << 20;

/// Pause under this much room. It is what a dialog and one password check
/// (512 MiB) take, with as much again for the freeze to take hold: trials
/// on a 4 GiB machine paused in time at this and lost a paused app under it.
pub const PAUSE_ROOM: u64 = 1024 * MIB;
/// Also pause when all of the machine's work waits for memory more than
/// this share of the time, over `STALL_WINDOW`: thrashing, where room can
/// stay above `PAUSE_ROOM` while nothing gets on.
pub const STALL_SHARE: f64 = 0.25;
pub const STALL_WINDOW: Duration = Duration::from_secs(20);
/// The stall counts only under this much room. Alone it paused a healthy
/// load on an 8 GiB machine (25 % stall with 3.5 GiB of room).
pub const STALL_ROOM: u64 = 2048 * MIB;
/// The share of swap that is not counted as room: the guard's own margin.
/// systemd-oomd ends a program later, with 3 % free where pausing is on
/// (pausing/oomd.conf.d) and 10 % as shipped.
pub const SWAP_KEPT: f64 = 0.10;
/// Swap on a disk (task T086) is not room as zram is: what goes there takes
/// seconds to come back, and a computer with much of it stops answering long
/// before it is full (trials of 2026-12-25). What zswap in front of it can
/// still compress in memory is counted as zram's is; of the disk itself no
/// more than this, about one password check (512 MiB), halved with the other
/// limits after "go on".
pub const DISK_ROOM_MOST: u64 = 512 * MIB;
/// The share of swap on a disk that is not counted at all: more than the 10 %
/// at which systemd-oomd ends programs as shipped.
pub const DISK_SWAP_KEPT: f64 = 0.15;
/// zram's ratio is read once it holds this much: under it, a few pages
/// decide the figure.
pub const RATIO_FROM: u64 = 64 * MIB;
pub const RATIO_UNKNOWN: f64 = 2.0;
/// Below 1 compressed memory would cost memory; above 3 the figure is not
/// to be trusted for what comes next (pages of zeros compress without end).
pub const RATIO_MOST: f64 = 3.0;
/// What goes out now can compress far worse than what went out before, and
/// the average hides it. So the price of the moment is taken too, once this
/// much was swapped out: what zram's memory grew by for it, and at least the
/// share that zram could not compress at all. Both are held against what was
/// swapped out, which only counts up: pages read back or freed meanwhile can
/// lower the price, never raise it...
pub const PRICE_FROM: u64 = 64 * MIB;
/// ...since no longer ago than this.
const PRICE_WINDOW: Duration = Duration::from_secs(10);
/// "Go on" is said once room is back over this and the stall under
/// `GO_STALL` for `GO_AFTER`: well above the pause, so that the two do not
/// follow each other.
pub const GO_ROOM: u64 = 2048 * MIB;
pub const GO_STALL: f64 = 0.10;
pub const GO_AFTER: Duration = Duration::from_secs(5);
/// After the person said "go on", the limits are halved this long, so that
/// they have time to close things themselves.
pub const COOL: Duration = Duration::from_secs(60);
/// After an order nothing is judged on what was read before it: the next
/// look is this far off.
const AFTER_ORDER: Duration = Duration::from_millis(100);
/// A pressure trigger that fired is not listened to for this long: under
/// pressure the kernel would otherwise wake the loop without end.
const DEAF: Duration = Duration::from_secs(2);
/// Meanwhile the looks are no further apart than this: what would have been
/// heard is looked for.
const DEAF_LOOK: Duration = Duration::from_millis(100);
/// The least memory (MemTotal) with which apps are paused; under it the
/// guard only watches. The limits above are fixed sizes, and a computer this
/// small is short from the start and never calm again: with 2048 MiB it
/// paused a person's apps at sign-in (1016 MiB of room, stall 0 %), and room
/// never came back to `GO_ROOM`. Calm takes `GO_ROOM` beside what the system
/// itself holds, about `PAUSE_ROOM` of it there. A computer sold with 4 GiB
/// shows less than 4096 MiB (the trials' 4 GiB machine: 3885) and is well
/// over. `pausing/system/rouge-memory-small.service` has the same figure.
pub const PAUSE_MEMORY: u64 = GO_ROOM + PAUSE_ROOM;
/// The next look after one that failed: soon where memory was short lately.
const AFTER_FAILURE: Duration = Duration::from_secs(10);
const AFTER_FAILURE_SHORT: Duration = Duration::from_secs(1);
const LATELY: Duration = Duration::from_secs(60);
/// After the last paused unit was ended: what its pages take to be free.
const AFTER_END: Duration = Duration::from_secs(3);

/// What one look at the kernel gives.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Reading {
    /// MemAvailable, in bytes.
    pub available: u64,
    pub swap_total: u64,
    pub swap_free: u64,
    /// What zram holds and what that costs (mm_stat's orig_data_size and
    /// mem_used_total); None without zram, or beside a swap that is neither
    /// zram nor our disk's.
    pub zram: Option<(u64, u64)>,
    /// Our swap on the disk (T086); None without it. `swap_total` and
    /// `swap_free` count it too.
    pub disk: Option<Disk>,
    /// Since the machine started: what was swapped out, and what of zram's
    /// pages did not compress, in bytes; None without zram. With the disk as
    /// the swap: what went into zswap, and 0.
    pub swapped: Option<(u64, u64)>,
    /// Active and inactive anonymous memory: all that swap could take.
    pub anon: u64,
    /// The machine's full memory stall since its start, in microseconds;
    /// None when it could not be read.
    pub full_us: Option<u64>,
}

/// Our swap on the disk and zswap in front of it, in bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Disk {
    pub total: u64,
    pub free: u64,
    /// What zswap holds, and the memory that takes (meminfo's Zswapped and
    /// Zswap).
    pub stored: u64,
    pub pool: u64,
    /// The most memory its pool takes; 0 where zswap is off.
    pub limit: u64,
}

impl Reading {
    /// What the compressed copy in memory holds and what that costs: zram's,
    /// or with the disk as the swap zswap's.
    pub fn compressed(&self) -> Option<(u64, u64)> {
        self.zram.or(self.disk.map(|d| (d.stored, d.pool)))
    }
}

/// The price of the moment: the bytes of memory that a byte going into zram
/// (or zswap) costs now, from 0 to 1.
#[derive(Default, Clone)]
pub struct Price {
    /// `Reading::swapped` and zram's memory at earlier looks.
    seen: VecDeque<(Duration, u64, u64, u64)>,
}

impl Price {
    /// Takes the counters at `at`; 0 while too little has gone out lately to
    /// say.
    pub fn take(&mut self, at: Duration, swapped: Option<(u64, u64)>, zram: Option<(u64, u64)>) -> f64 {
        let (Some((out, huge)), Some((_, used))) = (swapped, zram) else { return 0.0 };
        while self.seen.front().is_some_and(|s| at.saturating_sub(s.0) > PRICE_WINDOW) {
            self.seen.pop_front();
        }
        // Against the latest look that saw enough less gone out.
        let price = self.seen.iter().rev().find(|s| out.saturating_sub(s.1) >= PRICE_FROM);
        let price = price.map_or(0.0, |s| {
            let cost = huge.saturating_sub(s.2).max(used.saturating_sub(s.3));
            (cost as f64 / (out - s.1) as f64).min(1.0)
        });
        self.seen.push_back((at, out, huge, used));
        price
    }
}

/// What can still be had: what is available, and what moving memory into its
/// compressed copy (zram, or zswap's pool in front of the disk) would give
/// back, at the worse of its average price and `now`, the price of the moment;
/// and behind zswap a little of what is free on the disk (`DISK_ROOM_MOST`,
/// halved where `halved`). Free swap that there is no memory to move into (the
/// rest is a driver's, the kernel's or locked) is not room.
pub fn room(r: &Reading, now: f64, halved: bool) -> u64 {
    // No swap, or a swap that is neither zram nor our disk.
    let Some((orig, used)) = r.compressed() else { return r.available };
    let ratio = if orig >= RATIO_FROM && used > 0 {
        (orig as f64 / used as f64).clamp(1.0, RATIO_MOST)
    } else {
        RATIO_UNKNOWN
    };
    let gain = 1.0 - now.max(1.0 / ratio);
    let kept = |total: u64, free: u64, share: f64| free.saturating_sub((total as f64 * share) as u64);
    let Some(d) = r.disk else {
        return r.available + (kept(r.swap_total, r.swap_free, SWAP_KEPT).min(r.anon) as f64 * gain) as u64;
    };
    let disk = kept(d.total, d.free, DISK_SWAP_KEPT);
    // zram still beside the disk (only while one takes over from the other):
    // its own free part; else what the rest of zswap's pool takes in.
    let into = match r.zram {
        Some(_) => kept(r.swap_total.saturating_sub(d.total), r.swap_free.saturating_sub(d.free), SWAP_KEPT),
        None => ((d.limit.saturating_sub(d.pool) as f64 * ratio) as u64).min(disk),
    }
    .min(r.anon);
    // What went into zswap holds a place on the disk, and is not there twice.
    let behind = if r.zram.is_none() { disk - into } else { disk };
    let most = DISK_ROOM_MOST / if halved { 2 } else { 1 };
    r.available + (into as f64 * gain) as u64 + behind.min(r.anon - into).min(most)
}

/// Whether apps may be paused on a computer with `total` bytes of memory;
/// where that is not known, as on any other.
pub fn may_pause(total: Option<u64>) -> bool {
    total.is_none_or(|t| t >= PAUSE_MEMORY)
}

/// The share of the last `STALL_WINDOW` in which everything was stalled.
#[derive(Default, Clone)]
pub struct Stall {
    seen: VecDeque<(Duration, u64)>,
}

impl Stall {
    /// Takes the total at `at` (a monotonic time). With a shorter history
    /// the share is still of the whole window: a start in a stall is not a
    /// stall of 20 s.
    pub fn share(&mut self, at: Duration, full_us: u64) -> f64 {
        // Keep one sample at least a window old, to measure from.
        while self.seen.len() > 1 && at.saturating_sub(self.seen[1].0) >= STALL_WINDOW {
            self.seen.pop_front();
        }
        // After a gap longer than the window nothing is known of what was in
        // between: the window starts anew.
        if self.seen.back().is_some_and(|s| at.saturating_sub(s.0) > STALL_WINDOW) {
            self.seen.clear();
        }
        self.seen.push_back((at, full_us));
        let (from, total) = self.seen[0];
        let span = at.saturating_sub(from).max(STALL_WINDOW);
        full_us.saturating_sub(total) as f64 / span.as_micros() as f64
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Room,
    Stall,
}

impl Why {
    pub fn word(self) -> &'static str {
        match self {
            Why::Room => "room",
            Why::Stall => "stall",
        }
    }
}

/// Whether to pause. `stall`: None when it could not be read, and then room
/// alone decides. `halved`: the limits after the person said "go on".
pub fn judge(room: u64, stall: Option<f64>, halved: bool) -> Option<Why> {
    let part = if halved { 2 } else { 1 };
    if room < PAUSE_ROOM / part {
        Some(Why::Room)
    } else if stall.is_some_and(|s| s > STALL_SHARE) && room < STALL_ROOM / part {
        Some(Why::Stall)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Short(Why),
    Over(Over),
}

/// How a shortage, or a pause, was over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Over {
    Room,
    /// No desktop is left that could be asked.
    Unasked,
    /// The last paused unit left by itself.
    Empty,
    WentOn,
    Ended,
    SignedOut,
}

/// The rule's memory between looks: the stall's window, the minute after
/// "go on", and when the next look is due.
#[derive(Default, Clone)]
pub struct Judge {
    stall: Stall,
    price: Price,
    cool_until: Duration,
    next: Duration,
    deaf_until: Duration,
    /// When a look last found memory short.
    short: Option<Duration>,
    /// No look before this, whatever fires or is ordered.
    hold: Duration,
}

impl Judge {
    #[cfg(test)]
    pub fn fingerprint(&self, at: Duration) -> String {
        let left = |t: Duration| t.saturating_sub(at).as_millis();
        format!("{} {} {} {}", left(self.next), left(self.cool_until), left(self.deaf_until), left(self.hold))
    }

    /// Whether to look now: the interval is over, or the kernel's trigger
    /// fired. Anything else that wakes the loop is no reason.
    pub fn due(&self, at: Duration, fired: bool) -> bool {
        at >= self.hold && (fired || at >= self.next)
    }

    pub fn wait(&self, at: Duration) -> Duration {
        self.next.saturating_sub(at)
    }

    /// The kernel's trigger fired.
    pub fn fired(&mut self, at: Duration) {
        self.deaf_until = at + DEAF;
    }

    pub fn listens(&self, at: Duration) -> bool {
        at >= self.deaf_until && at >= self.hold
    }

    /// The room and the stall's share of a reading; without one, or without
    /// pressure figures, nothing that could pause on what is missing.
    pub fn look(&mut self, at: Duration, reading: Option<&Reading>) -> Option<(u64, Option<f64>)> {
        let Some(r) = reading else {
            // Not past the end of the time the trigger is not listened to.
            let lately = self.short.is_some_and(|s| at.saturating_sub(s) < LATELY);
            let next = if lately { AFTER_FAILURE_SHORT } else { AFTER_FAILURE };
            self.next = at + if self.listens(at) { next } else { next.min(self.deaf_until - at) };
            return None;
        };
        let room = room(r, self.price.take(at, r.swapped, r.compressed()), at < self.cool_until);
        let next = interval(room);
        self.next = at + if self.listens(at) { next } else { next.min(DEAF_LOOK) };
        let stall = r.full_us.map(|total| self.stall.share(at, total));
        if judge(room, stall, false).is_some() {
            self.short = Some(at);
        }
        Some((room, stall))
    }

    pub fn why(&self, at: Duration, room: u64, stall: Option<f64>) -> Option<Why> {
        judge(room, stall, at < self.cool_until)
    }

    /// An order changed what is paused.
    pub fn ordered(&mut self, at: Duration) {
        self.next = (at + AFTER_ORDER).max(self.hold);
    }

    /// "Go on" ended the pause: the limits are halved for a while, and the
    /// stall from before it is not held against what follows. The price
    /// stands: what did not compress then does not compress now.
    pub fn went_on(&mut self, at: Duration) {
        self.cool_until = at + COOL;
        self.stall = Stall::default();
        self.ordered(at);
    }

    /// The last paused unit was ended: a few seconds for its pages, and then
    /// the whole limits.
    pub fn ended(&mut self, at: Duration) {
        self.stall = Stall::default();
        self.hold = at + AFTER_END;
        self.next = self.hold;
    }
}

/// The rule over time: says once that memory is short and once that it is
/// over.
#[derive(Default, Clone)]
pub struct Watch {
    short: bool,
    calm_since: Option<Duration>,
}

impl Watch {
    /// `figures`: the look's room and stall; None when nothing was read,
    /// which is neither short nor calm.
    pub fn step(&mut self, at: Duration, figures: Option<(u64, Option<f64>)>) -> Option<Event> {
        let Some((room, stall)) = figures else {
            self.calm_since = None;
            return None;
        };
        if !self.short {
            let why = judge(room, stall, false)?;
            self.short = true;
            self.calm_since = None;
            return Some(Event::Short(why));
        }
        // A stall that could not be read is not calm.
        if room < GO_ROOM || stall.is_none_or(|s| s >= GO_STALL) {
            self.calm_since = None;
            return None;
        }
        let since = *self.calm_since.get_or_insert(at);
        (at.saturating_sub(since) >= GO_AFTER).then(|| {
            self.short = false;
            Event::Over(Over::Room)
        })
    }
}

/// How long until the next look: once a second far from the limit, ten
/// times a second near it.
pub fn interval(room: u64) -> Duration {
    Duration::from_millis(if room > PAUSE_ROOM * 5 / 2 {
        1000
    } else if room > PAUSE_ROOM * 3 / 2 {
        250
    } else {
        100
    })
}

#[cfg(test)]
mod tests;
