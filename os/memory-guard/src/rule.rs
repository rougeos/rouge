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
/// The share of swap that is not counted: systemd-oomd ends a program once
/// less than this is free (its SwapUsedLimit), so it is not room.
pub const SWAP_KEPT: f64 = 0.10;
/// zram's ratio is read once it holds this much: under it, a few pages
/// decide the figure.
pub const RATIO_FROM: u64 = 64 * MIB;
pub const RATIO_UNKNOWN: f64 = 2.0;
/// Below 1 compressed memory would cost memory; above 3 the figure is not
/// to be trusted for what comes next (pages of zeros compress without end).
pub const RATIO_MOST: f64 = 3.0;
/// What goes out now can compress far worse than what went out before, and
/// the average hides it. So the price of the moment is taken too: what zram's
/// memory grew by for what it took in, counted once it took in this much
/// (from 16 MiB, two of the recorded healthy loads were paused)...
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
const DEAF_LOOK: Duration = Duration::from_millis(250);
/// The next look after one that failed.
const AFTER_FAILURE: Duration = Duration::from_secs(10);

/// What one look at the kernel gives.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Reading {
    /// MemAvailable, in bytes.
    pub available: u64,
    pub swap_total: u64,
    pub swap_free: u64,
    /// What zram holds and what that costs (mm_stat's orig_data_size and
    /// mem_used_total); None without swap, or with a swap that is not zram.
    pub zram: Option<(u64, u64)>,
    /// Active and inactive anonymous memory: all that swap could take.
    pub anon: u64,
    /// The machine's full memory stall since its start, in microseconds;
    /// None when it could not be read.
    pub full_us: Option<u64>,
}

/// The price of the moment: the bytes of memory that a byte going into zram
/// costs now, from 0 to 1.
#[derive(Default)]
pub struct Price {
    /// zram's two figures at earlier looks.
    seen: VecDeque<(Duration, u64, u64)>,
}

impl Price {
    /// Takes zram's figures at `at`; 0 while too little has gone in lately to
    /// say.
    pub fn take(&mut self, at: Duration, zram: Option<(u64, u64)>) -> f64 {
        let Some((orig, used)) = zram else { return 0.0 };
        while self.seen.front().is_some_and(|s| at.saturating_sub(s.0) > PRICE_WINDOW) {
            self.seen.pop_front();
        }
        // Against the latest look that saw enough less in there.
        let price = self.seen.iter().rev().find(|s| orig.saturating_sub(s.1) >= PRICE_FROM);
        let price = price.map_or(0.0, |s| (used.saturating_sub(s.2) as f64 / (orig - s.1) as f64).min(1.0));
        self.seen.push_back((at, orig, used));
        price
    }
}

/// What can still be had: what is available, and what moving memory into
/// zram would give back, at the worse of its average price and `now`, the
/// price of the moment. Free swap that there is no memory to move into (the
/// rest is a driver's, the kernel's or locked) is not room.
pub fn room(r: &Reading, now: f64) -> u64 {
    let Some((orig, used)) = r.zram else { return r.available };
    let ratio = if orig >= RATIO_FROM && used > 0 {
        (orig as f64 / used as f64).clamp(1.0, RATIO_MOST)
    } else {
        RATIO_UNKNOWN
    };
    let usable = r.swap_free.saturating_sub((r.swap_total as f64 * SWAP_KEPT) as u64).min(r.anon);
    r.available + (usable as f64 * (1.0 - now.max(1.0 / ratio))) as u64
}

/// The share of the last `STALL_WINDOW` in which everything was stalled.
#[derive(Default)]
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

/// Whether to pause. `halved`: the limits after the person said "go on".
pub fn judge(room: u64, stall: f64, halved: bool) -> Option<Why> {
    let part = if halved { 2 } else { 1 };
    if room < PAUSE_ROOM / part {
        Some(Why::Room)
    } else if stall > STALL_SHARE && room < STALL_ROOM / part {
        Some(Why::Stall)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Short(Why),
    Over,
}

/// The rule's memory between looks: the stall's window, the minute after
/// "go on", and when the next look is due.
#[derive(Default)]
pub struct Judge {
    stall: Stall,
    price: Price,
    cool_until: Duration,
    next: Duration,
    deaf_until: Duration,
}

impl Judge {
    /// Whether to look now: the interval is over, or the kernel's trigger
    /// fired. Anything else that wakes the loop is no reason.
    pub fn due(&self, at: Duration, fired: bool) -> bool {
        fired || at >= self.next
    }

    pub fn wait(&self, at: Duration) -> Duration {
        self.next.saturating_sub(at)
    }

    /// The kernel's trigger fired.
    pub fn fired(&mut self, at: Duration) {
        self.deaf_until = at + DEAF;
    }

    pub fn listens(&self, at: Duration) -> bool {
        at >= self.deaf_until
    }

    /// The room and the stall's share of a reading; without one, or without
    /// pressure figures, nothing that could pause on what is missing.
    pub fn look(&mut self, at: Duration, reading: Option<&Reading>) -> Option<(u64, f64)> {
        let Some(r) = reading else {
            // Not past the end of the time the trigger is not listened to.
            self.next = at + if self.listens(at) { AFTER_FAILURE } else { self.deaf_until - at };
            return None;
        };
        let room = room(r, self.price.take(at, r.zram));
        let next = interval(room);
        self.next = at + if self.listens(at) { next } else { next.min(DEAF_LOOK) };
        Some((room, r.full_us.map_or(0.0, |total| self.stall.share(at, total))))
    }

    pub fn why(&self, at: Duration, room: u64, stall: f64) -> Option<Why> {
        judge(room, stall, at < self.cool_until)
    }

    /// An order changed what is paused.
    pub fn ordered(&mut self, at: Duration) {
        self.next = at + AFTER_ORDER;
    }

    /// The person's order ended the pause: the limits are halved for a
    /// while, and neither the stall nor the price from before it is held
    /// against what follows.
    pub fn went_on(&mut self, at: Duration) {
        self.cool_until = at + COOL;
        self.stall = Stall::default();
        self.price = Price::default();
        self.ordered(at);
    }
}

/// The rule over time: says once that memory is short and once that it is
/// over.
#[derive(Default)]
pub struct Watch {
    short: bool,
    calm_since: Option<Duration>,
}

impl Watch {
    /// `figures`: the look's room and stall; None when nothing was read,
    /// which is neither short nor calm.
    pub fn step(&mut self, at: Duration, figures: Option<(u64, f64)>) -> Option<Event> {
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
        if room < GO_ROOM || stall >= GO_STALL {
            self.calm_since = None;
            return None;
        }
        let since = *self.calm_since.get_or_insert(at);
        (at.saturating_sub(since) >= GO_AFTER).then(|| {
            self.short = false;
            Event::Over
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
