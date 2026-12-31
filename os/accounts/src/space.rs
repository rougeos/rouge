//! Folders sized to the space set aside for them (decision D155, spec 31,
//! spec 26 section 10).
//!
//! The rule: while a folder is open, the btrfs inside it is never larger
//! than the part of its image file that is allocated on the partition. The
//! image keeps a large apparent size; the LUKS2 data segment starts at
//! `DATA_OFFSET`, so inner byte `x` is image byte `DATA_OFFSET + x` (XTS keeps
//! sizes), and a file system of size `S` needs `[DATA_OFFSET, DATA_OFFSET+S)`
//! allocated. Then a full partition cannot reach inside an open folder: the
//! folder's own btrfs runs out first, and `write()` gets ENOSPC.
//!
//! Every change keeps the rule at every instant, in this order only:
//! - growing: allocate (in pieces, `STEP`), fsync the image, then grow the
//!   file system (`resize`, which commits);
//! - shrinking: shrink the file system (which commits), commit again, then
//!   punch the image from the first multiple of `STEP` beyond the new end.
//! A kill or a power cut between two steps leaves either space allocated
//! beyond the file system (harmless, given back at the next resize or
//! sign-out) or nothing changed. No intent is needed: the image and the file
//! system themselves are the durable record, and every step is recomputed
//! from them. A closed folder may have holes inside its range (an image made
//! before D155, or by the trim of earlier versions); the next sign-in
//! allocates them before mounting. An open folder never has any.
//!
//! A folder that is short of room for its bookkeeping and whose chunks are all
//! partly filled gives the space manager's passes nothing back until its
//! sign-out, even with the partition under its reserve (task T2875): what a
//! shrink takes is what its bookkeeping has to grow into, and refused saves
//! are worse than a reserve used up for a while. A balance of one partly
//! filled chunk at a time would lift it (usage of 50% and under freed 2 GiB
//! of a 3.2 GiB folder in 0.9 to 1.5 s, and of a 10 GiB one with half its
//! files kept in 12 s); it is not built.
//!
//! The locks (spec 26 section 10, "The locks", which has the table of
//! everything the service opens on a folder's mount): the space lock for
//! plans and allocations from the partition; a lock per folder for every
//! use of the service's descriptor on its mount, its resizes, allocations
//! and punches (one at a time, across sign-ins too); the state mutex for the
//! list of watched folders, held only for moments. Order: user's lock,
//! folder lock, space lock, state mutex. The rule they serve: the service
//! unmounts a folder only when nothing of its own is on its mount.
//!
//! The service's settings (environment of the unit, overridable by a
//! drop-in): `ROUGE_ACCOUNTS_RESERVE` (the system reserve, never given to
//! folders), `ROUGE_ACCOUNTS_MIN_FREE` (the least free space a sign-in must
//! be able to give a folder), `ROUGE_ACCOUNTS_SHRINK_SECONDS` (the time budget
//! of a shrink at sign-out or during a rebalance), `ROUGE_ACCOUNTS_TICK_MS`
//! (how often the partition is looked at).

use crate::resizer;
use crate::slow::timed;
use crate::steps::Res;
use std::collections::BTreeMap;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, TryLockError};
use std::time::{Duration, Instant};

/// Where the LUKS2 data segment starts in the image (spec 26 section 6.5:
/// the segment must be at exactly this offset).
pub const DATA_OFFSET: u64 = 16 << 20;
/// The unit of every size the service plans and sets (file systems,
/// shrinks, grows): 1 MiB.
pub const PIECE: u64 = 1 << 20;
/// Space is set aside in calls that never cross a multiple of `STEP` in the
/// image, so every extent btrfs makes for it lies within one `STEP`-aligned
/// piece; and the image is punched only from a multiple of `STEP`, so a
/// punch never cuts through an extent. An extent cut through stays whole on
/// the partition while its other part is referenced: that was E6's leak (a
/// trim's holes inside large extents), and it comes back with large pieces
/// whenever a punch cuts one (spec 31, E7: 30 MiB a cycle with 64 MiB pieces
/// punched at the exact end, nothing punched at the next multiple). 1 MiB
/// pieces cost one call per MiB: 11 s for 944 GiB on the lab machine (E7).
pub const STEP: u64 = 64 << 20;
/// The smallest inner file system the service makes (a new folder's) or
/// shrinks to (btrfs
/// with DUP metadata needs a few hundred MiB to be useful).
pub const MIN_FS: u64 = 256 << 20;

pub struct Settings {
    pub reserve: u64,
    pub min_free: u64,
    pub shrink_budget: Duration,
    pub tick: Duration,
}

fn env_size(name: &str) -> Option<u64> {
    let t = std::env::var(name).ok()?;
    let t = t.trim();
    let (num, mul) = match t.chars().last()? {
        'K' | 'k' => (&t[..t.len() - 1], 1u64 << 10),
        'M' | 'm' => (&t[..t.len() - 1], 1 << 20),
        'G' | 'g' => (&t[..t.len() - 1], 1 << 30),
        _ => (t, 1),
    };
    num.trim().parse::<u64>().ok().and_then(|n| n.checked_mul(mul))
}

/// The defaults are explained in spec 26 section 10.
pub fn settings() -> &'static Settings {
    static S: OnceLock<Settings> = OnceLock::new();
    S.get_or_init(|| Settings {
        reserve: env_size("ROUGE_ACCOUNTS_RESERVE").unwrap_or(DEFAULT_RESERVE),
        min_free: env_size("ROUGE_ACCOUNTS_MIN_FREE").unwrap_or(256 << 20),
        shrink_budget: Duration::from_secs(env_size("ROUGE_ACCOUNTS_SHRINK_SECONDS").unwrap_or(10)),
        tick: Duration::from_millis(env_size("ROUGE_ACCOUNTS_TICK_MS").unwrap_or(5000).max(200)),
    })
}

/// The system reserve by default: spec 26 section 10 says how it was sized.
pub const DEFAULT_RESERVE: u64 = 4 << 30;

/// The reserve on this partition: the setting, but never more than a
/// eighth of a small partition (the test machines have a few GiB).
pub fn reserve(partition: u64) -> u64 {
    settings().reserve.min(partition / 8) & !(PIECE - 1)
}

/// The band within which a folder is not resized (each resize costs a few
/// milliseconds; this keeps a busy system from resizing at every tick).
pub fn band(partition: u64) -> u64 {
    (partition / 200).clamp(64 << 20, 1 << 30) & !(PIECE - 1)
}

// --- room held for an update (task T262) ------------------------------------
//
// A hold changes one thing (the coordinator's rulings after the second
// review, 2026-12-21): while it lasts, no folder's OPTIONAL growth is given
// from below the held floor. Everything else is the ordinary rule, with the
// ordinary minimum (`min_free`): a sign-in, filling a folder's holes, an
// adoption, an account's creation and the recovery of the reserve behave
// during a hold exactly as without one. The room request itself, once, takes
// the space back from the open folders, down to `headroom` free in each (the
// only use of `headroom`), and the space manager does not take back again as
// the update writes, so a person's data is not moved again and again under
// them. An update whose room is spent by account operations fails its own
// check, or its fetch, and is tried again later.

/// How long a hold lasts at most, counted from its start, whatever its
/// connection does (F15).
pub const HOLD_CEILING: Duration = Duration::from_secs(4 * 3600);

/// The whole take-back of one room request, from the moment it has the
/// space lock: under the 30 s a sign-in waits for that lock (`FOLDER_WAIT`).
/// Measured (2026-12-21, VM on the Mac, 16 GiB disk): 2 GiB of data at the
/// top of a folder moved by one shrink in 2.4 s. A take-back that reaches
/// it answers Busy, keeping what it took; rouge-update asks again. Each
/// shrink has `shrink_budget` at most of it (H1), and the request never
/// waits for a folder's lock: a folder busy elsewhere is left out.
pub const ROOM_BUDGET: Duration = Duration::from_secs(25);

/// Floors held for callers of the `room` request: id to (bytes, end). In
/// memory only: nothing is written, and a restart of the service drops them
/// (folders may then grow into the space; the update may fail for room and
/// is tried again).
static HOLDS: Mutex<BTreeMap<u64, (u64, Instant)>> = Mutex::new(BTreeMap::new());

fn holds() -> MutexGuard<'static, BTreeMap<u64, (u64, Instant)>> {
    HOLDS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The largest floor held now, 0 when none. A hold past its end counts for
/// nothing, even before its connection's thread has dropped it.
pub fn held() -> u64 {
    let now = Instant::now();
    holds().values().filter(|(_, end)| *end > now).map(|(b, _)| *b).max().unwrap_or(0)
}

/// What a plan keeps from the folders' growth, read once for the whole
/// plan (F4): the reserve and the largest floor held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub reserve: u64,
    pub held: u64,
}

impl Floor {
    pub fn now(partition: u64) -> Floor {
        Floor::with(partition, held())
    }

    pub fn with(partition: u64, held: u64) -> Floor {
        Floor { reserve: reserve(partition), held }
    }

    /// What no folder's optional growth comes from: the reserve, or the
    /// floor held.
    pub fn kept(&self) -> u64 {
        self.reserve.max(self.held)
    }

    /// What a plan may give the folders (positive) or must take back from
    /// them (negative), with `free` bytes free on the partition: above the
    /// floor, what is above it; between the reserve and the floor, nothing
    /// either way (the update is writing into its room: F2); below the
    /// reserve, the ordinary rule.
    pub fn avail(&self, free: i64) -> i64 {
        let (r, k) = (self.reserve as i64, self.kept() as i64);
        if free >= k {
            free - k
        } else if free >= r {
            0
        } else {
            free - r
        }
    }
}

/// What the partition keeps free from the folders' growth now.
#[cfg(test)]
pub fn kept(partition: u64) -> u64 {
    Floor::now(partition).kept()
}

/// The least free space a folder keeps when the room request takes space
/// back from it: out of the `warning` level of spec 31 section 3 (min(5 %,
/// 2 GiB) of the partition, rounded up to a whole piece: F10), and never
/// less than `min_free`. So an update does not put a signed-in person into
/// a warning (the coordinator, 2026-12-21). On a partition under 10 GiB, 5 %
/// is under the fixed 512 MiB of `urgent`: there a folder taken back to its
/// headroom reads `urgent`, with `min_free` at least.
pub fn headroom(partition: u64) -> u64 {
    round_up(settings().min_free.max((partition / 20).min(2 << 30)))
}

/// What shrinking a folder's file system from `size` to `to` gives back to
/// the partition at least: its image is allocated to the file system's end
/// at least (the rule), and is punched from the next `STEP` beyond the new
/// end (F6).
pub fn released(size: u64, to: u64) -> u64 {
    (DATA_OFFSET + size).saturating_sub(punch_from(DATA_OFFSET + to))
}

/// The smallest a take-back brings a folder to: its data plus `keep`, at
/// least `MIN_FS`, in whole pieces.
fn lowest(h: &Have, keep: u64) -> u64 {
    round_up(h.size.saturating_sub(h.free).saturating_add(keep).max(MIN_FS))
}

/// What a folder can give back while keeping `keep` free, rounding counted.
pub fn can_give(h: &Have, keep: u64) -> u64 {
    let lo = lowest(h, keep);
    if lo >= h.size { 0 } else { released(h.size, lo) }
}

/// Whether the open folders, each keeping `keep` free, can give back enough
/// for `bytes` to be free on a partition with `pfree` free now; and what
/// they can give.
pub fn room_possible(bytes: u64, pfree: u64, have: &[Have], keep: u64) -> (bool, u64) {
    let give = have.iter().fold(0u64, |a, h| a.saturating_add(can_give(h, keep)));
    (pfree.saturating_add(give) >= bytes, give)
}

/// The sizes to shrink the folders to so that `short` bytes come back
/// (0: not touched). Shrinks only (F5): the folders with the most free
/// space give first, their free space lowered to one level and never below
/// `keep`; each new end is placed on a `STEP` boundary of the image where it
/// can be, so that its punch loses nothing (F6). A folder that would give
/// nothing is left alone. When the folders cannot give `short`, each gives
/// what it can.
pub fn take_back(short: u64, have: &[Have], keep: u64) -> Vec<u64> {
    let target = |h: &Have, level: u64| -> u64 {
        let lo = lowest(h, keep);
        let want = h.size.saturating_sub(h.free.saturating_sub(level.max(keep)));
        if lo >= h.size || want >= h.size {
            return 0;
        }
        let aligned = ((DATA_OFFSET + want) / STEP * STEP).saturating_sub(DATA_OFFSET);
        let t = aligned.max(lo);
        if t >= h.size || released(h.size, t) == 0 { 0 } else { t }
    };
    let gives = |level: u64| -> u64 {
        have.iter()
            .map(|h| match target(h, level) {
                0 => 0,
                t => released(h.size, t),
            })
            .fold(0u64, |a, b| a.saturating_add(b))
    };
    if short == 0 {
        return vec![0; have.len()];
    }
    // The highest level, in pieces, at which the folders give `short`.
    let (mut lo, mut hi) = (0u64, have.iter().map(|h| h.free).max().unwrap_or(0) / PIECE + 1);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if gives(mid * PIECE) >= short {
            lo = mid
        } else {
            hi = mid - 1
        }
    }
    have.iter().map(|h| target(h, lo * PIECE)).collect()
}

/// A shrink planned from a measurement taken earlier keeps `keep` free of
/// what the folder holds now (F9): `size` and `free` read under the
/// folder's lock, just before it.
pub fn clamp_shrink(to: u64, size: u64, free: u64, keep: u64) -> u64 {
    to.max(size.saturating_sub(free).saturating_add(keep))
}

/// What a folder found with `free_now` free after its shrink, under the
/// `keep` it was to keep, is grown back by (H3): at most `taken`, what the
/// shrink took (a person who wrote meanwhile gets no more than the size
/// before the shrink: `grow_open` knows no reserve and no floor held).
pub fn grow_back(free_now: u64, keep: u64, taken: u64) -> u64 {
    if free_now < keep { round_up(keep - free_now).min(taken) } else { 0 }
}

/// Whether a shrink that returned `n` for a folder of `size` was cut short,
/// not refused for room: it gave nothing, and the folder is leaving
/// (`stopped`) or the `budget` is spent (R2), so the take-back counts it Busy.
pub fn shrink_was_cut(size: u64, n: u64, stopped: bool, elapsed: Duration, budget: Duration) -> bool {
    n >= size && (stopped || elapsed + Duration::from_millis(100) >= budget)
}

/// Whether a room request takes back: whenever the partition is not a piece
/// of `STEP` above what it aims at (F11), so that the journal's next write
/// does not make it short before bootc reads it.
pub fn take_back_wanted(pfree: u64, bytes: u64) -> bool {
    pfree < bytes.saturating_add(STEP)
}

/// The answer to a room request once its take-back has ended (F7, H2):
/// enough free is "ok" whatever else happened; a storage error is Failed; a
/// folder that was busy, a take-back out of its time or out of its passes
/// while still giving, is not a shortage (Busy: ask again); NoRoom only
/// when every folder was measured and a pass found nothing more to give.
pub fn room_verdict(now: u64, bytes: u64, busy: bool, failed: bool, late: bool) -> &'static str {
    if now >= bytes {
        "ok"
    } else if failed {
        "Failed"
    } else if busy || late {
        "Busy"
    } else {
        "NoRoom"
    }
}

/// A sign-in's rooms, with `free` the partition's free space less the
/// folder's holes, after the others' shrinks: (for its optional growth:
/// above the reserve, or the floor held for an update (G2); for what it
/// needs: above half the reserve, as if no hold existed).
pub fn signin_rooms(fl: &Floor, free: i64) -> (i64, i64) {
    (free - fl.kept() as i64, free - (fl.reserve / 2) as i64)
}

/// A sign-in's growth: its share where the room allows it, and at least
/// what it needs where the reserve allows that.
pub fn signin_growth(want: u64, need: u64, rooms: (i64, i64)) -> u64 {
    want.min(rooms.0.max(0) as u64).max(need.min(rooms.1.max(0) as u64))
}

/// What the first look's plan keeps after the second: a folder that cannot be
/// asked by then is asked nothing, growth or shrink, and a shrink is only
/// what both ask for.
fn second_reading(d: &mut [i64], again: &[i64], asked: &[bool]) {
    for ((d, again), asked) in d.iter_mut().zip(again).zip(asked) {
        *d = if !asked { 0 } else if *d < 0 { (*again).max(*d).min(0) } else { *d };
    }
}

/// A rebalance's plan over each folder's last measure, and whether that was
/// taken now. One that is busy or unreadable is asked nothing; with one never
/// measured, none is asked (T354).
fn pass_plan_measured(fl: &Floor, free: i64, have: &[Option<(Option<Have>, bool)>], band: u64) -> (Vec<i64>, i64) {
    // None: the folder has left the list, and is no part of the plan.
    let all: Vec<Have> = have.iter().flatten().map(|h| h.0.unwrap_or(NO_HAVE)).collect();
    let (planned, line) = pass_plan(fl, free, &all, band);
    let unknown = have.iter().flatten().any(|h| h.0.is_none());
    let mut planned = planned.into_iter();
    let d = have.iter().map(|h| h.and_then(|h| planned.next().filter(|_| h.1 && !unknown)).unwrap_or(0)).collect();
    (d, line)
}

/// A rebalance's plan, and the line its growth starts above (G1, G2): each
/// folder keeps `min_free` (a hold changes nothing there), and growth comes
/// only from above the reserve or the floor held, not from where free space
/// stood when the plan was made: space freed below the floor (a sign-out)
/// is not given to anyone's growth.
pub fn pass_plan(fl: &Floor, free: i64, have: &[Have], band: u64) -> (Vec<i64>, i64) {
    (plan(fl.avail(free), have, band, settings().min_free), fl.kept() as i64)
}

/// What a sign-in's need pass takes back from the other open folders (G3):
/// what the folder lacks to `min_free` (`need`, rounded up to a piece) and
/// its holes, less what the partition has free above half its reserve. With
/// or without a hold.
pub fn need_short(fl: &Floor, holes: u64, need: u64, pfree: u64) -> u64 {
    match holes + round_up(need) {
        0 => 0,
        want => (want + fl.reserve / 2).saturating_sub(pfree),
    }
}

/// A sign-in's growth in whole pieces, at most `cap`: its share where the
/// room allows it, and what it needs (rounded UP to a piece, G3) where the
/// reserve allows that.
pub fn signin_grow(want: u64, need: u64, rooms: (i64, i64), cap: u64) -> u64 {
    round_down(signin_growth(want, round_up(need), rooms).min(cap))
}

/// What one shrink of a take-back did.
#[derive(Debug, Clone, PartialEq)]
pub enum Shrunk {
    /// The size it ended at (its size before: it gave nothing).
    To(u64),
    /// Not done now: the folder is busy, being closed, or out of time.
    Busy(String),
    /// A storage error.
    Failed(String),
}

/// What the passes of a take-back did.
#[derive(Debug, Default)]
pub struct Passes {
    pub taken: Vec<String>,
    /// A folder was busy (not waited for) or a shrink was cut short.
    pub busy: bool,
    /// A folder or the partition could not be read, or a resize failed.
    pub failed: bool,
    /// Out of time.
    pub late: bool,
    /// Three passes made, still giving, still short.
    pub exhausted: bool,
    /// The folders left out of the later passes: busy, failed, or that gave
    /// nothing.
    pub left_out: Vec<bool>,
}

/// How long between the two readings that must agree on a shortage.
const AGREE: Duration = Duration::from_millis(200);

/// The take-back's passes, for a sign-in's need (G3) and for the room
/// request (H2): at most three, each measured again; a folder that gave
/// nothing, was busy or failed is left out of the later ones, so that one
/// donor that gives nothing does not end them. `short` says what is still
/// short now (the partition read again; an error is Failed, never 0 free).
/// They end when nothing is short, when a pass finds no folder that can
/// give, out of time (`late`), or after the third pass (`exhausted` if still
/// short and that pass took something; one that took nothing found nothing
/// more to give).
pub fn take_back_passes(names: &[String], keep: u64, short: &mut dyn FnMut() -> Res<u64>, measure: &mut dyn FnMut(usize) -> Option<Res<Have>>,
                        shrink: &mut dyn FnMut(usize, u64) -> Shrunk, late: &dyn Fn() -> bool) -> Passes {
    let n = names.len();
    let mut p = Passes { left_out: vec![false; n], ..Passes::default() };
    let mut took = false;
    for pass in 0..=3 {
        let mut read = short();
        // Before the first folder is asked: a second reading must agree, as
        // one can be short for a moment. One wait, whoever is asked later.
        if pass == 0 && n > 0 && !late() && matches!(read, Ok(1..)) {
            std::thread::sleep(AGREE);
            read = short().map(|again| again.min(*read.as_ref().unwrap_or(&0)));
        }
        let s = match read {
            Ok(s) => s,
            Err(e) => {
                p.failed = true;
                p.taken.push(format!("the partition cannot be read: {e}"));
                return p;
            }
        };
        if s == 0 {
            return p;
        }
        if pass == 3 {
            p.exhausted = took;
            return p;
        }
        took = false;
        if late() {
            p.late = true;
            return p;
        }
        let mut have = vec![NO_HAVE; n];
        for i in 0..n {
            if p.left_out[i] {
                continue;
            }
            match measure(i) {
                Some(Ok(h)) => have[i] = h,
                Some(Err(e)) => {
                    p.failed = true;
                    p.left_out[i] = true;
                    p.taken.push(format!("{}: cannot be measured: {e}", names[i]));
                }
                None => {
                    p.busy = true;
                    p.left_out[i] = true;
                    p.taken.push(format!("{}: busy, not waited for", names[i]));
                }
            }
        }
        let targets = take_back(s, &have, keep);
        if targets.iter().all(|t| *t == 0) {
            return p;
        }
        for (i, to) in targets.into_iter().enumerate().filter(|(_, t)| *t > 0) {
            if late() {
                p.late = true;
                return p;
            }
            let h = have[i];
            match shrink(i, to) {
                Shrunk::To(x) if x < h.size => {
                    took = true;
                    p.taken.push(format!("{}: {} -> {} MiB", names[i], h.size >> 20, x >> 20));
                    // Enough already: nobody else is asked.
                    match short() {
                        Ok(0) => return p,
                        Ok(_) => {}
                        Err(e) => {
                            p.failed = true;
                            p.taken.push(format!("the partition cannot be read: {e}"));
                            return p;
                        }
                    }
                }
                Shrunk::To(_) => {
                    p.left_out[i] = true;
                    p.taken.push(format!("{}: gave nothing", names[i]));
                }
                Shrunk::Busy(e) => {
                    p.busy = true;
                    p.left_out[i] = true;
                    p.taken.push(format!("{}: not shrunk now: {e}", names[i]));
                }
                Shrunk::Failed(e) => {
                    p.failed = true;
                    p.left_out[i] = true;
                    p.taken.push(format!("{}: shrink failed: {e}", names[i]));
                }
            }
        }
    }
    p
}

/// One shrink of a take-back on the folder of `user` (R2): `budget` is read
/// once its lock is had. The result is what `shrunk` makes of it, with
/// whether it was cut short.
fn take_back_shrink(u: &str, id: u64, to: u64, keep: u64, budget: &dyn Fn() -> Duration) -> Shrunk {
    let mut cut = false;
    let r = with_folder(u, id, |o| {
        let t0 = Instant::now();
        let budget = budget();
        if strays(u) > 0 {
            return Err(EARLIER.into());
        }
        let size = dev_info(&o.dir)?.0;
        let r = shrink_watched(u, o, to, keep, budget, &|| false).map(|n| n.unwrap_or(size));
        let _ = try_have_of(o);
        if let Ok(n) = r {
            cut = shrink_was_cut(size, n, o.is_leaving() || o.has_failed(), t0.elapsed(), budget);
        }
        r
    });
    shrunk(u, id, r, cut)
}

/// Busy or Failed, for a shrink's error (H2): a folder being closed, a
/// resize cancelled or still ending, or an exclusive operation of btrfs under
/// way is not a storage error. A resize ended by a signal is one.
pub fn shrink_error_kind(e: &str) -> &'static str {
    if e.contains("ended by a signal") {
        "Failed"
    } else if e.contains("stopped: ") || e.contains("no answer after") || e.contains(UNDER_WAY)
        || e.contains("cancelled") || e.contains("not ended")
    {
        "Busy"
    } else {
        "Failed"
    }
}

/// One shrink of a take-back, as `with_folder` returned it: a folder whose
/// lock is held elsewhere is Busy (not waited for); one signed out meanwhile
/// gave nothing. A shrink that `cut` (see `shrink_was_cut`) is Busy: it was
/// stopped or out of its time, not refused for room (R2).
fn shrunk(user: &str, id: u64, r: Option<Res<u64>>, cut: bool) -> Shrunk {
    match r {
        Some(Ok(_)) if cut => Shrunk::Busy("stopped or out of its time before it gave anything".into()),
        Some(Ok(n)) => Shrunk::To(n),
        Some(Err(e)) if shrink_error_kind(&e) == "Busy" => Shrunk::Busy(e),
        Some(Err(e)) => Shrunk::Failed(e),
        None if fetch(user, id).is_some() => Shrunk::Busy("its lock is held (a resize or a sign-out)".into()),
        None => Shrunk::To(u64::MAX),
    }
}

/// An open folder's numbers for a take-back, its lock tried, not waited for
/// (H1): None when busy; nothing to give when signed out meanwhile.
fn measured(user: &str, id: u64) -> Option<Res<Have>> {
    match with_folder(user, id, try_have_of) {
        Some(r) => Some(r),
        None if fetch(user, id).is_some() => None,
        None => Some(Ok(NO_HAVE)),
    }
}

/// The budget of one shrink of a room request: `shrink_budget`, or what is
/// `left` of the request's time if less, computed once the folder's lock is
/// had (H1).
pub fn room_shrink_budget(left: Duration) -> Duration {
    settings().shrink_budget.min(left)
}

/// A floor held while this lives (and until `end` at most).
pub struct Hold {
    id: u64,
    pub end: Instant,
}

impl Hold {
    fn insert(bytes: u64, end: Instant) -> Hold {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        holds().insert(id, (bytes, end));
        Hold { id, end }
    }

    /// The floor held, changed to `bytes`.
    fn set(&self, bytes: u64) {
        holds().insert(self.id, (bytes, self.end));
    }
}

#[cfg(test)]
fn hold_for_test(bytes: u64) -> Hold {
    Hold::insert(bytes, Instant::now() + HOLD_CEILING)
}

#[cfg(test)]
fn hold_until_for_test(bytes: u64, end: Instant) -> Hold {
    Hold::insert(bytes, end)
}

impl Drop for Hold {
    fn drop(&mut self) {
        holds().remove(&self.id);
    }
}

/// The `room` request (task T262): make `bytes` of the partition free now
/// (what bootc checks), aiming at `want` (at least `bytes`: what the update
/// is expected to write, H5), taking it back from the open folders down to
/// `headroom` free in each, and keep folders' optional growth out of what is
/// free afterwards, at most `want`, until the returned `Hold` is dropped (or
/// `HOLD_CEILING` from now). The verdict is on `bytes` only: a `want` that
/// cannot be had refuses nothing. Refused with the numbers as fields and
/// nothing held: `NoRoom` when every folder was measured and the folders'
/// files leave too little; `Busy` when a folder was busy (never waited
/// for, or a shrink stopped or out of its time: R2), the take-back ran out of
/// `ROOM_BUDGET` or of its passes while still giving (what it took stays taken); `Failed` on a storage error.
/// Also Busy, never NoRoom, when a folder was on its way in or out (`Moving`).
/// A shortage that was measured is remembered until a request is granted: an
/// update waits for room (`room_is_wanted`).
pub fn hold_room(bytes: u64, want: u64) -> Result<(Hold, serde_json::Value), serde_json::Value> {
    use serde_json::json;
    let t0 = Instant::now();
    let end = t0 + HOLD_CEILING;
    let err = |kind: &str, why: String, numbers: serde_json::Value| json!({"error": format!("{kind}: {why}"), "numbers": numbers});
    if bytes == 0 || want < bytes {
        return Err(json!({"error": "bad request: \"bytes\" must be more than 0, and \"want\" at least \"bytes\""}));
    }
    let _g = lock_within(FOLDER_WAIT).ok_or_else(|| err("Busy", "the space of the partition is being rearranged; try again".into(), json!({})))?;
    let deadline = Instant::now() + ROOM_BUDGET;
    // Under the space lock, so that two requests leave the later one's answer.
    let waits = |short: bool| *ROOM_WANTED.lock().unwrap_or_else(|e| e.into_inner()) = short.then(Instant::now);
    // The list and the folders on their way, read at one moment, and before
    // the partition: a sign-out that ends in between is seen as one that was
    // on its way.
    let (open, moving) = {
        let s = state();
        (s.open.iter().map(|(u, (id, _))| (u.clone(), *id)).collect::<Vec<_>>(), s.on_their_way())
    };
    let (psize, pfree) = partition().map_err(|e| err("Failed", format!("the partition cannot be read: {e}"), json!({})))?;
    let head = headroom(psize);
    let on_the_way = || moved_since(moving, state().on_their_way());
    let names: Vec<String> = open.iter().map(|(u, _)| u.clone()).collect();
    let numbers = |pfree: u64, have: &[Have], give: u64| {
        json!({"needed": bytes, "wanted": want, "partition_free": pfree, "folders_can_give": give, "headroom": head, "open_count": open.len(),
               "folders_used": have.iter().fold(0u64, |a, h| a.saturating_add(h.size.saturating_sub(h.free)))})
    };
    if bytes > psize {
        return Err(err("NoRoom", format!("{bytes} bytes asked for, on a partition of {psize} bytes"), numbers(pfree, &[], 0)));
    }
    // A first measure, for the plain refusal before anything is moved.
    let first: Vec<Option<Res<Have>>> = open.iter().map(|(u, id)| measured(u, *id)).collect();
    if let Some((i, Some(Err(e)))) = first.iter().enumerate().find(|(_, m)| matches!(m, Some(Err(_)))) {
        return Err(err("Failed", format!("the folder of {} cannot be measured: {e}", names[i]), json!({})));
    }
    let busy0 = first.iter().any(|m| m.is_none());
    let hv: Vec<Have> = first.iter().map(|m| match m {
        Some(Ok(h)) => *h,
        _ => NO_HAVE,
    }).collect();
    let (possible, give) = room_possible(bytes, pfree, &hv, head);
    if !possible {
        waits(true);
        let (kind, why) = if busy0 || on_the_way() {
            ("Busy", "a folder is being resized, opened or closed; try again".to_string())
        } else {
            ("NoRoom", format!("{bytes} bytes must be free; the partition has {pfree} free, and the open folders can give back {give} while each keeps {head} free"))
        };
        return Err(err(kind, why, numbers(pfree, &hv, give)));
    }
    let hold = Hold::insert(bytes, end);
    let p = take_back_passes(
        &names,
        head,
        &mut || partition().map(|(_, f)| if take_back_wanted(f, want) { want.saturating_add(STEP) - f } else { 0 }),
        &mut |i| measured(&open[i].0, open[i].1),
        // The budget is read after the lock is had (it is only ever tried here).
        &mut |i, to| take_back_shrink(&open[i].0, open[i].1, to, head,
                                      &|| room_shrink_budget(deadline.saturating_duration_since(Instant::now()))),
        &|| deadline.saturating_duration_since(Instant::now()) < Duration::from_millis(100),
    );
    let now = match partition() {
        Ok((_, f)) => f,
        Err(e) => return Err(err("Failed", format!("the partition cannot be read: {e}"), json!({"taken_back": p.taken}))),
    };
    match room_verdict(now, bytes, p.busy || p.exhausted || on_the_way(), p.failed, p.late) {
        "ok" => {
            let kept = now.min(want);
            hold.set(kept);
            waits(false);
            rouge_peer::log!("space: {kept} bytes held free for an update ({bytes} needed, {want} wanted, {now} free; {:?})", p.taken);
            Ok((hold, json!({"held": kept, "needed": bytes, "wanted": want, "partition_free": now, "taken_back": p.taken, "headroom": head,
                             "seconds": t0.elapsed().as_secs_f64()})))
        }
        kind => {
            if kind != "Failed" {
                waits(true);
            }
            // `hold` is dropped on return: nothing stays held. What the
            // folders can still give is measured now, a folder left out
            // (busy, failed, or that gave nothing) counting for nothing, so
            // that it is never added to what was already given (H2).
            let after: Vec<Have> = open.iter().enumerate()
                .map(|(i, (u, id))| if p.left_out[i] { NO_HAVE } else { match measured(u, *id) { Some(Ok(h)) => h, _ => NO_HAVE } })
                .collect();
            let can = after.iter().fold(0u64, |a, h| a.saturating_add(can_give(h, head)));
            let mut n = numbers(now, &after, can);
            n["taken_back"] = json!(p.taken);
            let why = match kind {
                "Failed" => "a folder or the partition could not be read or resized".to_string(),
                "Busy" => "the room could not be made now (a folder was busy, or the time or the passes ran out); try again".to_string(),
                _ => format!("{bytes} bytes must be free and the open folders gave back only enough for {now}"),
            };
            Err(err(kind, why, n))
        }
    }
}

fn round_down(x: u64) -> u64 {
    x & !(PIECE - 1)
}

fn round_up(x: u64) -> u64 {
    x.div_ceil(PIECE).saturating_mul(PIECE)
}

// --- the image file ----------------------------------------------------------

/// The holes of `f` within `[from, to)`, as ranges: the parts no extent
/// covers. Read with FIEMAP, not SEEK_HOLE: btrfs (and tmpfs) report space
/// set aside but never written as a hole to SEEK_HOLE.
pub fn holes(f: &File, from: u64, to: u64) -> Res<Vec<(u64, u64)>> {
    let mut out = Vec::new();
    let mut at = from;
    // An extent whose place on disk is not known yet (delayed allocation,
    // or unknown) is not counted as allocated (review 5, Astra 21).
    extents(f, from, to, false, &mut |logical, length, flags| {
        if flags & PENDING != 0 {
            return true;
        }
        if logical > at {
            out.push((at, logical.min(to)));
        }
        at = at.max(logical + length);
        at < to
    })?;
    if at < to {
        out.push((at, to));
    }
    Ok(out)
}

/// Bytes of `[from, to)` not allocated.
pub fn hole_bytes(f: &File, from: u64, to: u64) -> Res<u64> {
    Ok(holes(f, from, to)?.iter().map(|(a, b)| b - a).sum())
}

/// FIEMAP's UNKNOWN and DELALLOC flags.
const PENDING: u32 = 0x2 | 0x4;

/// What one map of `[from, to)` of an image tells apart (T227): `holes`,
/// bytes no extent covers, are not set aside, whatever is dirty there;
/// `pending`, bytes of DELALLOC or UNKNOWN extents, were written through the
/// page cache and not yet written back, and whether they are set aside
/// cannot be told until they are (btrfs maps a dirty page in space set
/// aside the same way as one over a true hole). With the first image offset
/// of each, and the write-backs asked for.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Gap {
    pub holes: u64,
    pub pending: u64,
    pub first_hole: Option<u64>,
    pub first_pending: Option<u64>,
    pub writebacks: u32,
}

impl Gap {
    /// What the rule counts as not set aside: the holes, and what is still
    /// pending after the write-backs.
    pub fn bytes(&self) -> u64 {
        self.holes + self.pending
    }
}

/// One map, the image written back first (FIEMAP_FLAG_SYNC, on the walk's
/// first call only) when `writeback`. Without it, none of the image's data
/// is written back: what the reports use.
pub fn gap_map(f: &File, from: u64, to: u64, writeback: bool) -> Res<Gap> {
    let mut t = Tally::new(from, to);
    extents(f, from, to, writeback, &mut |logical, length, flags| t.add(logical, length, flags))?;
    Ok(Gap { writebacks: writeback as u32, ..t.end() })
}

/// `gap_map`'s accounting, over extents given in order.
struct Tally {
    g: Gap,
    at: u64,
    to: u64,
}

impl Tally {
    fn new(from: u64, to: u64) -> Tally {
        Tally { g: Gap::default(), at: from, to }
    }

    /// One extent; false once the range is covered.
    fn add(&mut self, logical: u64, length: u64, flags: u32) -> bool {
        let (g, to) = (&mut self.g, self.to);
        if logical > self.at {
            g.holes += logical.min(to) - self.at;
            g.first_hole.get_or_insert(self.at);
        }
        let (a, b) = (logical.max(self.at), (logical + length).min(to));
        if flags & PENDING != 0 && b > a {
            g.pending += b - a;
            g.first_pending.get_or_insert(a);
        }
        self.at = self.at.max(logical + length);
        self.at < to
    }

    fn end(mut self) -> Gap {
        if self.at < self.to {
            self.g.holes += self.to - self.at;
            self.g.first_hole.get_or_insert(self.at);
        }
        self.g
    }
}

/// The rule's check where a step decides on it (a sign-in, before and after
/// the mount; `adopt`): a map that forces nothing, and only if something is
/// pending, the image written back and mapped again, at most three times;
/// what is still pending then counts as not set aside. A folder's loop
/// device writes with direct I/O (`sys::loop_from`), but something can
/// still be in the image's page cache, and a direct write still under way
/// shows as pending too: btrfs may send a single request
/// through the cache even with the flag set (it then writes it out before it
/// answers), and a kernel may not take the flag at all. So the write-back
/// stays needed: without it, the last copies of the superblock of the commit
/// that grows a folder at sign-in, written after its last flush, were once
/// counted as a hole (T227). Written back, a page
/// in space set aside is an extent like any other; one over a true hole is
/// allocated by its write-back, or the
/// write-back fails and so does the map: nothing that is not on the
/// partition is counted as set aside. The write-back is the kernel's own,
/// not an fsync of `f`: it advances no open description's write-back error
/// cursor, so the loop device's own flush still sees an error it must see
/// (review 6, item 6).
pub fn decided_gap(f: &File, from: u64, to: u64) -> Res<Gap> {
    decide(|writeback| gap_map(f, from, to, writeback))
}

/// `decided_gap`'s policy, over any map: `map(false)`, then `map(true)`
/// while something is pending, three times at most.
fn decide(mut map: impl FnMut(bool) -> Res<Gap>) -> Res<Gap> {
    let mut g = map(false)?;
    for n in 1..=3 {
        if g.pending == 0 {
            break;
        }
        g = Gap { writebacks: n, ..map(true)? };
    }
    Ok(g)
}

/// Allocate every hole of `[from, to)`, from 1 MiB boundaries, in calls
/// that never cross a multiple of `STEP`, then
/// fsync the file, so the allocation is durable before anything relies on
/// it. Returns the bytes newly allocated. A partition that runs out is an
/// error (`allocate_upto` stops there instead).
pub fn allocate(f: &File, from: u64, to: u64) -> Res<u64> {
    let (n, reached) = allocate_upto(f, from, to)?;
    if reached < to {
        return Err(format!("allocate {} MiB of the image: No space left on device (the partition filled meanwhile)", (to - reached) >> 20));
    }
    Ok(n)
}

/// The same, stopping at the first piece the partition has no room for
/// (btrfs's free-space figure counts space set aside since its last commit
/// as free, so a plan made from it can promise a little too much:
/// measured). Returns (bytes newly allocated, the end of the allocated
/// start of the range).
pub fn allocate_upto(f: &File, from: u64, to: u64) -> Res<(u64, u64)> {
    #[cfg(test)]
    if FAIL_ALLOC.get() > 0 {
        FAIL_ALLOC.set(FAIL_ALLOC.get() - 1);
        if FAIL_ALLOC.get() == 0 {
            return Err("allocate: Input/output error (made by the test)".into());
        }
    }
    allocate_while(f, from, to, &|| false)
}

/// The same, stopping also before any piece once `stop` says so (a folder
/// being closed: review 4, finding 1), then without the fsync; the end
/// reached says where.
pub fn allocate_while(f: &File, from: u64, to: u64, stop: &dyn Fn() -> bool) -> Res<(u64, u64)> {
    let mut n = 0;
    let mut reached = to;
    'outer: for (a, b) in holes(f, from, to)? {
        let mut p = a - a % PIECE;
        while p < b {
            if stop() {
                // Stopped by the leaving mark: no fsync, and nothing will
                // rely on what was allocated (review 5, C2).
                return Ok((n, p.max(from)));
            }
            // To the next multiple of STEP at most (spec 31, E7).
            let end = ((p / STEP + 1) * STEP).min(round_up(b)).min(to);
            match fallocate(f, p, end - p) {
                Ok(()) => n += end - p,
                Err(e) if e.raw_os_error() == Some(libc::ENOSPC) => {
                    // Less room than the call asked for: the rest of it 1 MiB
                    // at a time, to the last piece the partition gives.
                    let mut q = p;
                    while q < end {
                        let len = PIECE.min(end - q);
                        match fallocate(f, q, len) {
                            Ok(()) => n += len,
                            Err(e) if e.raw_os_error() == Some(libc::ENOSPC) => {
                                reached = q.max(from);
                                break 'outer;
                            }
                            Err(e) => {
                                let _ = f.sync_all();
                                return Err(format!("allocate {} MiB at {} MiB of the image: {e}", len >> 20, q >> 20));
                            }
                        }
                        q += len;
                    }
                }
                Err(e) => {
                    let _ = f.sync_all();
                    return Err(format!("allocate {} MiB at {} MiB of the image: {e}", (end - p) >> 20, p >> 20));
                }
            }
            p = end;
        }
    }
    // Nothing allocated: nothing to make durable, and no sync (review 6,
    // item 4).
    if n > 0 {
        timed(SETTING_ASIDE, || f.sync_all()).map_err(|e| format!("fsync the image: {e}"))?;
    }
    Ok((n, reached))
}

/// The step in which a request allocates.
const SETTING_ASIDE: &str = "setting space aside";

fn fallocate(f: &File, at: u64, len: u64) -> std::io::Result<()> {
    #[cfg(test)]
    if NO_PIECE.get() {
        return Err(std::io::Error::from_raw_os_error(libc::ENOSPC));
    }
    // SAFETY: fallocate on an open descriptor; mode 0 allocates. Its error is
    // read inside the step, whose end makes calls of its own.
    let _c = Changing::begin();
    timed(SETTING_ASIDE, || match unsafe { libc::fallocate(f.as_raw_fd(), 0, at as libc::off_t, len as libc::off_t) } {
        0 => Ok(()),
        _ => Err(std::io::Error::last_os_error()),
    })?;
    CHANGES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}

/// How many allocations, punches and removals the service has made on the partition, and
/// how many of them a commit has taken in. While the second is behind the
/// first, the partition's free space does not show them all.
static CHANGES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static COMMITTED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Allocations, punches and removals under way.
static CHANGING: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(test)]
thread_local!(static COMMITS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) });

// The root tests have this thread's nth reading of the partition fail.
#[cfg(test)]
thread_local!(static FAIL_READ: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
// The same, for its nth allocation of an image.
#[cfg(test)]
thread_local!(static FAIL_ALLOC: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
// The same, for its nth reading of the partition without a commit.
#[cfg(test)]
thread_local!(static FAIL_SEEN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
// The partition has no room for any piece that this thread allocates, whatever
// its free space says.
#[cfg(test)]
thread_local!(static NO_PIECE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// One of them, until dropped.
struct Changing;

impl Changing {
    fn begin() -> Changing {
        CHANGING.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Changing
    }
}

impl Drop for Changing {
    fn drop(&mut self) {
        CHANGING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// A folder's file taken away, by `remove` (true: there was one): counted as
/// the allocations and punches are, since its space too shows only once
/// committed.
pub fn removing(remove: impl FnOnce() -> Res<bool>) -> Res<bool> {
    let _c = Changing::begin();
    let gone = remove();
    if matches!(gone, Ok(true)) {
        CHANGES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    gone
}

/// How many changes were made, and whether one is under way.
pub fn changes() -> (u64, bool) {
    // Whether one is under way is asked first: one that has ended by then has
    // raised the count already, and one that begins later is after what was
    // measured. The other way round, a change that ends between the two reads
    // would be in neither.
    let under_way = CHANGING.load(std::sync::atomic::Ordering::SeqCst) > 0;
    (CHANGES.load(std::sync::atomic::Ordering::SeqCst), under_way)
}

fn uncommitted() -> bool {
    COMMITTED.load(std::sync::atomic::Ordering::SeqCst) < CHANGES.load(std::sync::atomic::Ordering::SeqCst)
}

/// Where the image is punched from, beyond a file system ending at image
/// byte `end`: the next multiple of `STEP`, so that no extent is cut through
/// (the bytes between stay allocated beyond the file system, which is
/// harmless, and are the first a grow uses again).
pub fn punch_from(end: u64) -> u64 {
    end.div_ceil(STEP) * STEP
}

/// Give back `[from, to)` of the image (its size kept), then fsync.
pub fn punch(f: &File, from: u64, to: u64) -> Res<()> {
    if to <= from {
        return Ok(());
    }
    let changing = Changing::begin();
    // SAFETY: fallocate on an open descriptor.
    let r = unsafe {
        libc::fallocate(f.as_raw_fd(), libc::FALLOC_FL_PUNCH_HOLE | libc::FALLOC_FL_KEEP_SIZE, from as libc::off_t, (to - from) as libc::off_t)
    };
    if r != 0 {
        return Err(format!("give back {} MiB of the image: {}", (to - from) >> 20, std::io::Error::last_os_error()));
    }
    CHANGES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    drop(changing);
    #[cfg(test)]
    if SYNC_FAILS.lock().unwrap().as_mut().is_some_and(|f| f(from)) {
        return Err("fsync the image: made by the test".into());
    }
    f.sync_all().map_err(|e| format!("fsync the image: {e}"))
}

/// (whether the sync after a punch from here is to fail: a test's say)
#[cfg(test)]
static SYNC_FAILS: Mutex<Option<Box<dyn FnMut(u64) -> bool + Send>>> = Mutex::new(None);

pub fn file_len(f: &File) -> Res<u64> {
    f.metadata().map(|m| m.len()).map_err(|e| format!("image size: {e}"))
}

/// Bytes the file takes on the partition.
pub fn allocated_bytes(f: &File) -> u64 {
    use std::os::unix::fs::MetadataExt;
    f.metadata().map(|m| m.blocks() * 512).unwrap_or(0)
}

/// The largest inner file system this image can hold.
pub fn max_fs(f: &File) -> Res<u64> {
    Ok(round_down(file_len(f)?.saturating_sub(DATA_OFFSET)))
}

const FS_IOC_GETFLAGS: libc::c_ulong = 0x8008_6601;
const FS_NOCOW_FL: libc::c_long = 0x0080_0000;

/// Checks at open (spec 31 section 2, the rules): the image is NOCOW, and
/// none of its extents is shared (a snapshot of the images' subvolume, a
/// reflink or a dedupe would share them, and every first write would then
/// need new space: measured, E2). Refused, not repaired: see spec 26
/// section 10.
pub fn check_image(f: &File) -> Res<()> {
    let mut flags: libc::c_long = 0;
    // SAFETY: FS_IOC_GETFLAGS writes one long.
    if unsafe { libc::ioctl(f.as_raw_fd(), FS_IOC_GETFLAGS, &mut flags) } != 0 {
        return Err(format!("read the image's flags: {}", std::io::Error::last_os_error()));
    }
    if flags & FS_NOCOW_FL == 0 {
        return Err(format!("{IMAGE_UNSAFE}: the image is not NOCOW (copied by hand?); an administrator must copy it into a new NOCOW file"));
    }
    if let Some(at) = first_shared(f)? {
        return Err(format!("{IMAGE_UNSAFE}: the image shares its blocks with another file from {} MiB (a snapshot of the images' subvolume, or a reflink copy); \
                            delete that snapshot or copy, then sign in again", at >> 20));
    }
    Ok(())
}

pub const IMAGE_UNSAFE: &str = "ImageShared";

/// The offset of the first shared extent, if any (FIEMAP).
pub fn first_shared(f: &File) -> Res<Option<u64>> {
    const SHARED: u32 = 0x2000;
    let mut found = None;
    extents(f, 0, u64::MAX, false, &mut |logical, _, flags| {
        if flags & SHARED != 0 {
            found = Some(logical);
        }
        found.is_none()
    })?;
    Ok(found)
}

/// Every extent of `f` that meets `[from, to)`, in order, given to `each`
/// (logical start, length, FIEMAP flags) until it returns false. With
/// `sync`, the walk's first call asks the kernel to write the whole file's
/// dirty pages back before it maps (FIEMAP_FLAG_SYNC); the later calls do
/// not.
fn extents(f: &File, from: u64, to: u64, sync: bool, each: &mut dyn FnMut(u64, u64, u32) -> bool) -> Res<()> {
    const FS_IOC_FIEMAP: libc::c_ulong = 0xC020_660B;
    const N: usize = 512;
    const LAST: u32 = 0x1;
    const FLAG_SYNC: u32 = 0x1;
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Ext {
        logical: u64,
        physical: u64,
        length: u64,
        r1: [u64; 2],
        flags: u32,
        r2: [u32; 3],
    }
    #[repr(C)]
    struct Map {
        start: u64,
        length: u64,
        flags: u32,
        mapped: u32,
        count: u32,
        reserved: u32,
        ext: [Ext; N],
    }
    let mut start = from;
    while start < to {
        // SAFETY: an all-zero fiemap is valid input.
        let mut m: Box<Map> = Box::new(unsafe { std::mem::zeroed() });
        m.start = start;
        m.length = to - start;
        m.flags = if sync && start == from { FLAG_SYNC } else { 0 };
        m.count = N as u32;
        // SAFETY: FS_IOC_FIEMAP fills at most `count` extents.
        if unsafe { libc::ioctl(f.as_raw_fd(), FS_IOC_FIEMAP, &mut *m as *mut Map) } != 0 {
            return Err(format!("map the image's extents: {}", std::io::Error::last_os_error()));
        }
        if m.mapped == 0 {
            return Ok(());
        }
        for e in &m.ext[..m.mapped as usize] {
            if !each(e.logical, e.length, e.flags) || e.flags & LAST != 0 {
                return Ok(());
            }
        }
        let e = m.ext[m.mapped as usize - 1];
        start = e.logical + e.length;
    }
    Ok(())
}

// --- the inner file system ---------------------------------------------------

/// What the inner btrfs's superblock says (read through the open mapping,
/// before anything is mounted).
#[derive(Debug, Clone, Copy)]
pub struct Super {
    /// The device's size: the file system's size.
    pub size: u64,
    /// Bytes in use (data and metadata).
    pub used: u64,
    /// Bytes of the device in chunks.
    pub chunks: u64,
}

pub fn superblock(dev: &str) -> Res<Super> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = File::open(dev).map_err(|e| format!("{dev}: {e}"))?;
    let mut b = vec![0u8; 4096];
    f.seek(SeekFrom::Start(64 << 10)).and_then(|_| f.read_exact(&mut b)).map_err(|e| format!("read the folder's superblock: {e}"))?;
    parse_super(&b)
}

fn le(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap_or([0; 8]))
}

pub fn parse_super(b: &[u8]) -> Res<Super> {
    if b.len() < 240 || &b[64..72] != b"_BHRfS_M" {
        return Err("the folder holds no btrfs superblock".into());
    }
    if le(b, 136) != 1 || le(b, 201) != 1 {
        return Err("the folder's btrfs has more than one device".into());
    }
    Ok(Super { size: le(b, 209), used: le(b, 120), chunks: le(b, 217) })
}

/// The mounted file system's size and bytes in chunks (BTRFS_IOC_DEV_INFO
/// for device 1), from any directory on it.
pub fn dev_info(dir: &File) -> Res<(u64, u64)> {
    const BTRFS_IOC_DEV_INFO: libc::c_ulong = 0xD000_941E;
    let mut b = vec![0u8; 4096];
    b[..8].copy_from_slice(&1u64.to_le_bytes());
    // SAFETY: the ioctl reads and writes one 4096-byte argument.
    if unsafe { libc::ioctl(dir.as_raw_fd(), BTRFS_IOC_DEV_INFO, b.as_mut_ptr()) } != 0 {
        return Err(format!("the folder's device: {}", std::io::Error::last_os_error()));
    }
    Ok((le(&b, 32), le(&b, 24)))
}

/// What is left of a folder's file system for its own bookkeeping (btrfs's
/// metadata), as BTRFS_IOC_SPACE_INFO and DEV_INFO give it to any program.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Books {
    /// Bytes of the device in no chunk yet.
    pub unallocated: u64,
    /// The metadata chunks: their room and what lies in it, counted once.
    pub total: u64,
    pub used: u64,
    /// The global reserve, which the room left holds too.
    pub reserve: u64,
    /// How often a byte of metadata is kept: 2 as folders are made.
    pub copies: u64,
}

/// Whether the folder can take no new file, whatever `statfs` says is free
/// (task T2494): data may lie in its chunks with all of the device given out
/// and the metadata chunks full. btrfs means to report 0 free then, but
/// compares the bytes of both copies with the reserve's one, and so says that
/// hundreds of MB are free. This is its own rule, the copies counted once.
pub fn books_full(b: &Books) -> bool {
    // The first MiB of a device is in no chunk.
    let still = b.unallocated.saturating_sub(1 << 20) / b.copies;
    b.total.saturating_sub(b.used).saturating_add(still) < b.reserve.saturating_add(4 << 20)
}

/// A folder with less room for its bookkeeping than this is given more, by
/// the space manager's pass, before it runs out (task T2494). One writer of
/// tiny files took 6 MiB of it a second, so this is two 5 s passes: one may
/// be left to a request that waits.
pub const BOOKS_LOW: u64 = 64 << 20;

/// What the folder's file system has to grow by for `BOOKS_LOW` of room, in
/// whole `STEP`s, and what a shrink may take and leave that room. (0, all)
/// where the metadata chunks hold it as they are.
pub fn books_want(b: &Books) -> (u64, u64) {
    let short = BOOKS_LOW.saturating_add(b.reserve).saturating_sub(b.total.saturating_sub(b.used));
    if short == 0 {
        return (0, u64::MAX);
    }
    // What is to stay in no chunk: every copy, past the first MiB.
    let wanted = short.saturating_mul(b.copies).saturating_add(1 << 20);
    (wanted.saturating_sub(b.unallocated).div_ceil(STEP).saturating_mul(STEP), b.unallocated.saturating_sub(wanted))
}

/// `books_want` of a folder of which nothing is known.
const BOOKS_FINE: (u64, u64) = (0, u64::MAX);

/// `dir`'s file system; None if it cannot be read, or keeps data and
/// metadata in the same chunks (then `statfs` counts both).
pub fn books(dir: &File) -> Option<Books> {
    const BTRFS_IOC_SPACE_INFO: libc::c_ulong = 0xC010_9414;
    const DATA: u64 = 1;
    const METADATA: u64 = 4;
    const DUP: u64 = 32;
    const RESERVE: u64 = 1 << 49;
    // Two u64 (slots, filled), then three for each kind of chunk.
    let mut b = [0u64; 2 + 3 * 16];
    b[0] = 16;
    // SAFETY: the kernel writes at most `b[0]` entries behind the two u64.
    if unsafe { libc::ioctl(dir.as_raw_fd(), BTRFS_IOC_SPACE_INFO, b.as_mut_ptr()) } != 0 {
        return None;
    }
    let (size, given) = dev_info(dir).ok()?;
    let mut books = Books { unallocated: size.saturating_sub(given), total: 0, used: 0, reserve: 0, copies: 1 };
    for entry in b[2..].chunks_exact(3).take(b[1] as usize) {
        let (flags, total, used) = (entry[0], entry[1], entry[2]);
        if flags & RESERVE != 0 {
            books.reserve = total;
        } else if flags & METADATA != 0 {
            if flags & DATA != 0 {
                return None;
            }
            books.total = books.total.saturating_add(total);
            books.used = books.used.saturating_add(used);
            books.copies = if flags & DUP != 0 { 2 } else { books.copies };
        }
    }
    (books.total > 0).then_some(books)
}

/// What a person is told is free in the folder at `dir`, of which `statfs`
/// says `free`: nothing, where no new file can be made there.
pub fn told_free(dir: &File, free: u64) -> u64 {
    if books(dir).is_some_and(|b| books_full(&b)) { 0 } else { free }
}

/// Where the chunks of a mounted file system lie on its one device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// Where the last chunk begins.
    pub last: u64,
    /// Where the chunks end: nothing lies beyond.
    pub top: u64,
    /// Bytes in use in the last chunk; None if that could not be read.
    pub last_used: Option<u64>,
}

/// The layout of the file system `dir` is on, from its device tree (one
/// item for each piece of the device in a chunk), then the last chunk's
/// block group. Reads only; no commit.
pub fn layout(dir: &File) -> Res<Layout> {
    const DEV_TREE: u64 = 4;
    const DEV_EXTENT: u32 = 204;
    const BLOCK_GROUP: u32 = 192;
    let (mut lay, mut chunk) = (Layout { last: 0, top: 0, last_used: None }, 0);
    tree_items(dir, DEV_TREE, 1, DEV_EXTENT, &mut |at, item| {
        if item.len() < 32 {
            return Err("a device extent cut short".into());
        }
        let end = at.checked_add(le(item, 24)).ok_or("a device extent past the end of any device")?;
        if at >= lay.last {
            (lay.last, chunk) = (at, le(item, 16));
        }
        lay.top = lay.top.max(end);
        Ok(())
    })?;
    if lay.top == 0 {
        return Err("the folder's file system shows no chunk".into());
    }
    // In the block group tree where there is one, otherwise among the extents.
    for tree in [11, 2] {
        let r = tree_items(dir, tree, chunk, BLOCK_GROUP, &mut |_, item| {
            if item.len() >= 24 {
                lay.last_used = Some(le(item, 0));
            }
            Ok(())
        });
        if r.is_ok() && lay.last_used.is_some() {
            break;
        }
    }
    Ok(lay)
}

/// Every item of one object and one type in a tree of the file system
/// (BTRFS_IOC_TREE_SEARCH), given to `each` with its key's offset, in order.
fn tree_items(dir: &File, tree: u64, object: u64, kind: u32, each: &mut dyn FnMut(u64, &[u8]) -> Res<()>) -> Res<()> {
    const BTRFS_IOC_TREE_SEARCH: libc::c_ulong = 0xD000_9411;
    let mut from = Some(0u64);
    while let Some(at) = from {
        let mut b = vec![0u8; SEARCH_LEN];
        // tree; objects min, max; offsets min, max; transactions min, max.
        for (i, v) in [tree, object, object, at, u64::MAX, 0, u64::MAX].into_iter().enumerate() {
            b[i * 8..i * 8 + 8].copy_from_slice(&v.to_le_bytes());
        }
        // Types min, max; items at most.
        for (i, v) in [kind, kind, SEARCH_LEN as u32].into_iter().enumerate() {
            b[56 + i * 4..60 + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        // SAFETY: the ioctl reads and writes one 4096-byte argument.
        if unsafe { libc::ioctl(dir.as_raw_fd(), BTRFS_IOC_TREE_SEARCH, b.as_mut_ptr()) } != 0 {
            return Err(format!("read the folder's tree {tree}: {}", std::io::Error::last_os_error()));
        }
        from = search_page(&b, object, kind, at, each)?;
    }
    Ok(())
}

const SEARCH_LEN: usize = 4096;

/// One answer of the search: its items, each checked to lie in the answer
/// and to come after the one before. Returns where the next search starts,
/// None at the end.
fn search_page(b: &[u8], object: u64, kind: u32, from: u64, each: &mut dyn FnMut(u64, &[u8]) -> Res<()>) -> Res<Option<u64>> {
    let le32 = |at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap_or([0; 4]));
    let bad = || "the folder's file system answered a search with something else".to_string();
    if b.len() < 104 {
        return Err(bad());
    }
    let mut at = 104;
    let mut next = Some(from);
    let n = le32(64);
    for _ in 0..n {
        if at + 32 > b.len() {
            return Err(bad());
        }
        let (o, offset, k, len) = (le(b, at + 8), le(b, at + 16), le32(at + 24), le32(at + 28) as usize);
        at += 32;
        if len > b.len() - at || o != object || k != kind || next.is_none_or(|x| offset < x) {
            return Err(bad());
        }
        each(offset, &b[at..at + len])?;
        at += len;
        next = offset.checked_add(1);
    }
    Ok(if n == 0 { None } else { next })
}

/// (size, free) of the file system holding `dir`: what `df` shows there.
pub fn statfs(dir: &File) -> Res<(u64, u64)> {
    // SAFETY: a zeroed struct for the kernel to fill.
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatvfs(dir.as_raw_fd(), &mut st) } != 0 {
        return Err(format!("statvfs: {}", std::io::Error::last_os_error()));
    }
    Ok((st.f_blocks * st.f_frsize, st.f_bavail * st.f_frsize))
}

pub fn statfs_path(p: &str) -> Res<(u64, u64)> {
    statfs(&File::open(p).map_err(|e| format!("{p}: {e}"))?)
}

/// The file system's exclusive operation (a resize, a balance, a device
/// change: `/sys/fs/btrfs/<fsid>/exclusive_operation`), "none" when there is
/// none. Read before every resize, commit and punch, and by `adopt` (review
/// 5, C3): unlike anything kept in memory, it holds across a restart of
/// the service, and it shows a `btrfs` program of ours that outlived its
/// being told to stop, or an administrator's.
pub fn exclusive_op(dir: &File) -> Res<String> {
    const BTRFS_IOC_FS_INFO: libc::c_ulong = 0x8400_941F;
    let mut b = vec![0u8; 1024];
    // SAFETY: the ioctl fills one 1024-byte btrfs_ioctl_fs_info_args.
    if unsafe { libc::ioctl(dir.as_raw_fd(), BTRFS_IOC_FS_INFO, b.as_mut_ptr()) } != 0 {
        return Err(format!("the folder's file system: {}", std::io::Error::last_os_error()));
    }
    // fsid: 16 bytes at offset 16, as the kernel names its directory.
    let f = &b[16..32];
    let id = format!(
        "{}-{}-{}-{}-{}",
        hex(&f[0..4]),
        hex(&f[4..6]),
        hex(&f[6..8]),
        hex(&f[8..10]),
        hex(&f[10..16])
    );
    let p = format!("/sys/fs/btrfs/{id}/exclusive_operation");
    std::fs::read_to_string(&p).map(|s| s.trim().to_string()).map_err(|e| format!("{p}: {e}"))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// What is said of a folder that another exclusive operation holds. Who reads an
/// error for "busy" looks for this.
pub const UNDER_WAY: &str = "is under way on the folder's file system";

/// Nothing exclusive under way on the file system of `dir`, or an error
/// that says what is.
pub fn quiet(dir: &File) -> Res<()> {
    quiet_at(dir, "")
}

/// The same, at a named point of rule 3 ("resize", "commit", "punch"): the
/// root tests make an exclusive operation appear at one point only
/// (`fake_op_at`), so that each check is pinned by a test of its own.
fn quiet_at(dir: &File, point: &str) -> Res<()> {
    #[cfg(test)]
    if FAKE_OP.lock().unwrap_or_else(|e| e.into_inner()).as_deref() == Some(point) {
        return Err(format!("an exclusive operation (balance) {UNDER_WAY} (made by the test)"));
    }
    let _ = point;
    match exclusive_op(dir)?.as_str() {
        "none" => Ok(()),
        op => Err(format!("an exclusive operation ({op}) {UNDER_WAY}")),
    }
}

/// (the point at which a test's exclusive operation appears)
#[cfg(test)]
static FAKE_OP: Mutex<Option<String>> = Mutex::new(None);

/// Run by the root tests as a growth begins, before it reads the size.
#[cfg(test)]
static COMES_BACK: Mutex<Option<Box<dyn FnOnce() + Send>>> = Mutex::new(None);

#[cfg(test)]
pub fn fake_op_at(point: Option<&str>) {
    *FAKE_OP.lock().unwrap_or_else(|e| e.into_inner()) = point.map(str::to_string);
}

/// Resize the mounted file system that `dir` (a directory of a read-write
/// mount) is on to `size`, only while nothing exclusive is under way on it
/// (`quiet`), given up after `budget` or as soon as `stop` says so. The work
/// is done by a program of the service's own, `rouge-accounts resize`
/// (resizer.rs), with `dir` as its standard input, so that it has this folder
/// and no other from its first moment. **A resize is never sent a signal that
/// ends it.** SIGTERM asks the program to stop: it cancels a shrink with the
/// kernel's own cancel, which lets go at its next safe point, the old size
/// comes back and the program ends by itself. A fatal signal instead ends
/// whatever wait the relocation is in with EINTR, which btrfs can take for a
/// fault of the file system: it turns read-only and what was not committed is
/// lost (spec 26 section 10). A growth moves nothing and is waited for. The
/// size afterwards is read back by the caller, never assumed. A program told
/// to stop is waited for at most `kill_wait()`; one that has not ended by then
/// (a slow disk, or storage that has stopped) is left to itself, stays owned
/// in `STRAYS` until it is reaped (review 5, F4), and counts in
/// `strays(user)`. No thread is made: the program's error output (a line or
/// two) is read once it has ended, without waiting.
pub fn resize(user: &str, dir: &File, size: u64, budget: Duration, stop: &dyn Fn() -> bool) -> Res<()> {
    match resize_for(user, dir, size, budget, None, &|| stop().then_some(Stop::Closing)) {
        Resized::Done => Ok(()),
        // Never for a request: `stop` asks for none.
        Resized::ForRequest => Err("stopped for a request".into()),
        Resized::NoRoom(e) | Resized::Failed(e) => Err(e),
    }
}

/// Why a resize under way is to stop.
#[derive(Clone, Copy, PartialEq)]
pub enum Stop {
    /// The folder is being closed, or its storage failed.
    Closing,
    /// A request waits for the space lock, and nobody for this resize (T1557).
    Request,
}

/// How a resize ended.
#[derive(Debug)]
pub enum Resized {
    Done,
    /// Stopped for a request: the kernel was not heard to say what it did.
    ForRequest,
    /// Refused: what the folder holds does not fit.
    NoRoom(String),
    /// Failed, the folder's closing and the end of the budget among it.
    Failed(String),
}

/// `resize`, with why it stopped; `by`: the wait for a program told to stop
/// does not go past it (a sign-out's own deadline).
fn resize_for(user: &str, dir: &File, size: u64, budget: Duration, by: Option<Instant>, stop: &dyn Fn() -> Option<Stop>) -> Resized {
    let what = format!("resize to {} MiB", size >> 20);
    let t0 = Instant::now();
    let run = |left: Duration| timed("resizing a folder", || resizer_run(user, dir, size, &what, left, by, stop));
    if let Some(r) = run(budget) {
        return r;
    }
    // Cancelled, and not by this call: the kernel keeps a request that came
    // as the resize before was ending, and gives it to the next one, once.
    // The folder is busy, not failing: asked again, if there is time for it.
    let left = budget.saturating_sub(t0.elapsed());
    let again = match stop() {
        Some(Stop::Request) => return Resized::ForRequest,
        None if left >= Duration::from_millis(100) => run(left),
        _ => None,
    };
    again.unwrap_or_else(|| Resized::Failed(format!("{what}: cancelled, not by the service")))
}

/// One run of the resizer, `what` naming it in errors. None: it was cancelled
/// without this call having asked for that.
fn resizer_run(user: &str, dir: &File, size: u64, what: &str, budget: Duration, by: Option<Instant>,
               stop: &dyn Fn() -> Option<Stop>) -> Option<Resized> {
    use std::io::Read;
    let start = || -> Res<std::process::Child> {
        // Never beside an earlier one of this folder that was told to stop.
        if strays(user) > 0 {
            return Err("an earlier resize of the folder, told to stop, has not ended".into());
        }
        quiet_at(dir, "resize")?;
        resizer_start(dir, size)
    };
    let mut child = match start() {
        Ok(c) => c,
        Err(e) => return Some(Resized::Failed(format!("{NOT_STARTED}{e}"))),
    };
    let mut se = child.stderr.take();
    if let Some(p) = &se {
        // SAFETY: fcntl on the pipe this process owns.
        unsafe { libc::fcntl(p.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) };
    }
    let t0 = Instant::now();
    let mut said = move || {
        let mut b = vec![0u8; 4096];
        let n = se.as_mut().and_then(|p| p.read(&mut b).ok()).unwrap_or(0);
        String::from_utf8_lossy(&b[..n]).trim().to_string()
    };
    // Why it was told to stop and when, once it is.
    let mut told: Option<(String, Instant)> = None;
    let mut for_request = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {}
            Err(e) if told.is_none() => told = Some(stop_resizer(&child, format!("waiting for the resize: {e}"))),
            Err(_) => {}
        }
        match &told {
            None => {
                let why = match stop() {
                    Some(Stop::Closing) => Some("stopped: the folder is being closed".to_string()),
                    Some(Stop::Request) => {
                        for_request = true;
                        Some("stopped for a request".to_string())
                    }
                    // A slow start does not carry it past `by`.
                    None if t0.elapsed() >= budget || by.is_some_and(|t| Instant::now() >= t) => Some(format!("no answer after {:.0} s", budget.as_secs_f64())),
                    None => None,
                };
                match why {
                    Some(why) => told = Some(stop_resizer(&child, why)),
                    None => std::thread::sleep(Duration::from_millis(20)),
                }
            }
            Some((why, at)) => {
                if at.elapsed() >= kill_wait() || by.is_some_and(|t| Instant::now() >= t) {
                    // Still in the kernel: a step of the relocation that takes
                    // this long, or storage that has stopped. Kept, and reaped
                    // by `strays`.
                    let e = format!("{what}: {why}; told to stop, and still not ended {:.0} s later (the storage under it has stopped?)",
                                    at.elapsed().as_secs_f64());
                    keep(user, child);
                    rouge_peer::log!("{user:?}: {e}");
                    return Some(Resized::Failed(e));
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    };
    let why = told.as_ref().map(|t| t.0.as_str());
    // With a success it was done before the cancel reached it. After a stop of
    // ours "no room" counts as stopped too: the kernel forgets a request to
    // cancel as a chunk ends, whatever the chunk answered, so a shrink asked
    // to stop can still end that way.
    let ended = match (status.code(), why) {
        (Some(resizer::DONE), _) => Some(Resized::Done),
        (Some(resizer::CANCELLED), None) => None,
        (Some(resizer::CANCELLED | resizer::NOT_STARTED | resizer::NO_ROOM), Some(_)) if for_request => Some(Resized::ForRequest),
        (Some(resizer::CANCELLED), Some(why)) => Some(Resized::Failed(format!("{what}: {why}; cancelled"))),
        (Some(resizer::NO_ROOM), Some(why)) => Some(Resized::Failed(format!("{what}: {why}; no room"))),
        (Some(resizer::NOT_STARTED), why) => {
            let why = why.map(str::to_string).unwrap_or_else(&mut said);
            Some(Resized::Failed(format!("{NOT_STARTED}{what}: {why}")))
        }
        (Some(resizer::NO_ROOM), None) => Some(Resized::NoRoom(format!("{what}: no room for what the folder holds"))),
        (Some(_), _) => Some(Resized::Failed(format!("{what}: {}", said()))),
        (None, why) => Some(Resized::Failed(format!("{what}: {}; ended by a signal", why.unwrap_or("not told to stop")))),
    };
    if let Some((why, at)) = &told {
        // What the kernel said, which is not always "cancelled".
        let said = match status.code() {
            Some(resizer::DONE) => "done".to_string(),
            Some(resizer::CANCELLED) => "cancelled".to_string(),
            Some(resizer::NO_ROOM) => "no room".to_string(),
            Some(resizer::NOT_STARTED) => "not started".to_string(),
            _ => format!("{ended:?}"),
        };
        rouge_peer::log!("{user:?}: {what}: told to stop ({why}), ended {:.3} s later: {said}", at.elapsed().as_secs_f64());
    }
    ended
}

/// Asks the resizer to stop. It is not yet reaped, so the number is its own.
fn stop_resizer(child: &std::process::Child, why: String) -> (String, Instant) {
    // SAFETY: a signal to a child of this process that has not been waited for.
    unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGTERM) };
    (why, Instant::now())
}

/// The resizer started on the folder of `dir`, the signals that stop it
/// blocked from before it is a program at all (`resizer::block`): neither the
/// service's SIGTERM nor systemd's at a stop of the service ever reaches its
/// wait in the kernel. What is left to end it is SIGKILL, which systemd sends
/// only after the unit's TimeoutStopSec.
fn resizer_start(dir: &File, size: u64) -> Res<std::process::Child> {
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    let mut c = resizer_command(size);
    let dir = dir.try_clone().map_err(|e| e.to_string())?;
    c.stdin(Stdio::from(dir)).stdout(Stdio::null()).stderr(Stdio::piped());
    // SAFETY: sigprocmask alone, which may be called between fork and exec.
    unsafe { c.pre_exec(resizer::block) };
    c.spawn().map_err(|e| format!("starting the resize: {e}"))
}

#[cfg(not(test))]
fn resizer_command(size: u64) -> std::process::Command {
    use std::os::unix::process::CommandExt;
    // This very program, also if its file was replaced since it started.
    let mut c = std::process::Command::new("/proc/self/exe");
    c.arg0("rouge-accounts").arg("resize").arg(size.to_string());
    c
}

/// In the tests: the test's stand-in, else the resizer inside the test
/// program itself (`root::the_resizer`).
#[cfg(test)]
fn resizer_command(size: u64) -> std::process::Command {
    if let Some(p) = STAND_IN.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let mut c = std::process::Command::new(p);
        c.arg(size.to_string());
        return c;
    }
    let mut c = std::process::Command::new(std::env::current_exe().expect("the test program"));
    c.args(["space::root::the_resizer", "--exact", "--ignored", "--nocapture"]).env("ROUGE_TEST_RESIZE", size.to_string());
    if STOP_AT_START.load(std::sync::atomic::Ordering::SeqCst) {
        c.env("ROUGE_TEST_RESIZE_STOP", "1");
    }
    c
}

/// The resizer stops itself before it does anything, until it is continued.
#[cfg(test)]
static STOP_AT_START: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
static STAND_IN: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

/// How many sign-outs of everyone are under way (the unit's stop, before its
/// SIGTERM).
static ALL_OUT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// While it lives, a sign-in's resize of its folder is told to stop, the grow
/// as much as the shrink to the set-aside size: everyone is being signed out,
/// so the person would be put out again at once, and the resize has no budget
/// to end it. The sign-in is answered `Busy`.
pub struct SigningAllOut;

/// Whether everyone is being signed out.
pub fn signing_all_out() -> bool {
    ALL_OUT.load(std::sync::atomic::Ordering::SeqCst) > 0
}

impl SigningAllOut {
    pub fn begin() -> SigningAllOut {
        ALL_OUT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        SigningAllOut
    }
}

impl SigningAllOut {
    /// The unit's stop: everyone stays signed out until the service ends.
    pub fn for_good() {
        std::mem::forget(SigningAllOut::begin());
    }
}

impl Drop for SigningAllOut {
    fn drop(&mut self) {
        ALL_OUT.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

fn keep(user: &str, child: std::process::Child) {
    STRAYS.lock().unwrap_or_else(|e| e.into_inner()).push((user.to_string(), child));
}

/// How an error of `resize` begins when the program was never started: the
/// file system was asked nothing, so it refused nothing and did not change.
const NOT_STARTED: &str = "no resize was started: ";

fn never_started(e: &str) -> bool {
    e.starts_with(NOT_STARTED)
}

/// How long a resizer told to stop is waited for (20 s; the root
/// tests set a shorter one).
pub fn kill_wait() -> Duration {
    Duration::from_millis(KILL_WAIT_MS.load(std::sync::atomic::Ordering::SeqCst))
}

static KILL_WAIT_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(20_000);

#[cfg(test)]
pub fn set_kill_wait(d: Duration) {
    KILL_WAIT_MS.store(d.as_millis() as u64, std::sync::atomic::Ordering::SeqCst);
}

/// Resizers told to stop and not yet ended, with their users.
static STRAYS: Mutex<Vec<(String, std::process::Child)>> = Mutex::new(Vec::new());

/// How many of the service's resizers on `user`'s folder were told
/// to stop and have not ended: each one may still be on the folder's mount.
/// Those that have ended are reaped here.
pub fn strays(user: &str) -> usize {
    let mut v = STRAYS.lock().unwrap_or_else(|e| e.into_inner());
    // Only an end that was read takes one out: an error says nothing.
    v.retain_mut(|(_, c)| !matches!(c.try_wait(), Ok(Some(_))));
    v.iter().filter(|(u, _)| u == user).count()
}

/// Commit the running transaction of the file system `dir` is on, and wait
/// for it: its metadata and superblocks, no file data (spec 26 section 10,
/// "The shrink's commit").
///
/// btrfs commits in a thread of its own. While that thread still writes the
/// commit before, it does not hear a request, and then sleeps until its next
/// regular round, up to 30 s later. The request waits in the kernel meanwhile,
/// and the caller often holds the space lock (T1107). A further request wakes
/// the thread. So each has a thread of its own here, and as long as the commit
/// has not begun, the one under way is waited for and one more request is made.
///
/// A request returns once its commit has begun or failed, and all of them have
/// when this returns: none is left behind on `dir`. One that left in the moment
/// the commit began can have met the next transaction. It is seen to in the
/// same way, after the caller's own commit is on the disk.
pub fn commit(dir: &File) -> Res<()> {
    timed("committing", || std::thread::scope(|s| {
        let (tx, rx) = std::sync::mpsc::channel();
        let ask = || {
            let tx = tx.clone();
            let thread = std::thread::Builder::new().name("commit".into());
            usize::from(thread.spawn_scoped(s, move || tx.send(start_sync(dir))).is_ok())
        };
        let (mut out, mut wait, mut done) = (ask(), COMMIT_AGAIN, None);
        while out > 0 {
            let answer = rx.recv_timeout(wait).or_else(|_| {
                // Its error says nothing of the caller's own commit.
                let _ = wait_sync(dir, 0);
                rx.try_recv()
            });
            match answer {
                Ok(r) => {
                    out -= 1;
                    if done.is_none() {
                        done = Some(r.and_then(|id| wait_sync(dir, id)));
                        wait = COMMIT_AGAIN;
                    }
                }
                Err(_) => {
                    #[cfg(test)]
                    AGAIN.set(AGAIN.get() + 1);
                    out += ask();
                    wait = (wait * 2).min(COMMIT_AGAIN_MOST);
                }
            }
        }
        // No thread to be had: asked for from this one.
        done.unwrap_or_else(|| wait_sync(dir, start_sync(dir)?))
    }))
}

/// How long a commit may take to begin before it is asked for again: twice as
/// long after each further request, up to `COMMIT_AGAIN_MOST`.
const COMMIT_AGAIN: Duration = Duration::from_millis(200);
const COMMIT_AGAIN_MOST: Duration = Duration::from_secs(1);

// The further requests `commit` made for the callers on this thread.
#[cfg(test)]
thread_local!(static AGAIN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// Ask btrfs's thread to commit the running transaction, and wait until that
/// has begun (BTRFS_IOC_START_SYNC). Returns the transaction's id, or the last
/// one committed if none is running.
fn start_sync(dir: &File) -> Res<u64> {
    const START_SYNC: libc::c_ulong = 0x8008_9418;
    let mut id: u64 = 0;
    // SAFETY: the ioctl writes one u64.
    match unsafe { libc::ioctl(dir.as_raw_fd(), START_SYNC, &mut id) } {
        0 => Ok(id),
        _ => Err(format!("commit: {}", std::io::Error::last_os_error())),
    }
}

/// Wait until the transaction `id` is on the disk, or with 0 the newest one
/// that is being committed, if there is one (BTRFS_IOC_WAIT_SYNC).
fn wait_sync(dir: &File, id: u64) -> Res<()> {
    const WAIT_SYNC: libc::c_ulong = 0x4008_9416;
    // SAFETY: the ioctl reads one u64.
    match unsafe { libc::ioctl(dir.as_raw_fd(), WAIT_SYNC, &id) } {
        0 => Ok(()),
        _ => Err(format!("commit: {}", std::io::Error::last_os_error())),
    }
}

// --- the partition and the open folders --------------------------------------

/// An open folder, as the space manager knows it.
pub struct Open {
    /// The image, opened once at sign-in: a descriptor of its own, on the
    /// images' partition, for work on the image alone (FIEMAP walks), which
    /// never needs the folder's lock (review 4, finding 3).
    pub image: Arc<File>,
    /// A read-write directory of the folder's file system (its `user`
    /// subvolume's mount), for resizes and its free space. The
    /// service's only descriptor on the folder's mount: it lives in the
    /// watched list, and is borrowed only under the folder's lock for one
    /// step (review 3, F2).
    pub dir: File,
    /// Set by `forget`: the folder is being closed. A step that holds this
    /// registration reads it between its sub-steps and returns.
    pub leaving: std::sync::atomic::AtomicBool,
    /// An fsync of the image failed in a step of the space manager: the
    /// folder's storage is failing. Not resized again; reported (review 6,
    /// item 6).
    pub failed: std::sync::atomic::AtomicBool,
    pub refusal: Mutex<Refusal>,
    put_off: Mutex<PutOff>,
    seen: Mutex<Option<Have>>,
    /// The last pass found it short of bookkeeping room, and none for it
    /// (`Look::stuck`).
    stuck: std::sync::atomic::AtomicBool,
    /// The last pass that measured it wanted room back for the partition's
    /// reserve and got none for its bookkeeping's sake (`Look::held_back`);
    /// the journal has its line.
    held_back: std::sync::atomic::AtomicBool,
}

/// What a shrink that was refused or cut short leaves behind in a folder that
/// stays open (T617).
///
/// While btrfs shrinks, the file system is as large as its target. A search
/// for a new chunk that fails then, the shrink's own or a person's write, sets
/// a mark in btrfs ("full") that stays when the old size comes back: every
/// write that needs a new chunk is refused, with gigabytes free, until the
/// file system grows, a chunk of it is removed or it is unmounted (measured:
/// 6 of 6, still so 10 s later). So the folder grows by one piece at the end
/// of the space manager's next pass (`after_refusals`), and is then left alone
/// for `ASK_AGAIN`, twice as long after each further refusal, up to a day. So
/// the passes' own asking costs eight pieces in the first day and then one a
/// day; a sign-in or a room request that is refused costs one each time. The
/// next shrink that works gives them back, and none is taken from the last of
/// the partition (`may_grow`).
#[derive(Debug, Default)]
pub struct Refusal {
    /// btrfs may have its mark. Set by every refusal, and for a folder watched
    /// again (`watch_again`). Cleared by one thing only: a growth that was
    /// seen (`grow_within`).
    pub mark: bool,
    /// The last refusal seen since the folder is watched.
    pub at: Option<Instant>,
    /// How long the passes leave the folder alone after it.
    pub wait: Duration,
    /// The journal has its line about this mark.
    pub told: bool,
}

/// How long the space manager's own passes leave a folder alone after it
/// refused: asked again at once it refuses again, and each time slows what its
/// person saves. Someone who needs the room (a sign-in, an account's creation,
/// a room request) asks it always.
pub const ASK_AGAIN: Duration = Duration::from_secs(600);
/// The longest they leave it alone, however often it refused.
pub const ASK_AGAIN_MOST: Duration = Duration::from_secs(24 * 3600);

impl Refusal {
    /// A try of a shrink was refused or cut short; `first`: this shrink's first.
    fn refused(&mut self, first: bool) {
        (self.mark, self.at) = (true, Some(Instant::now()));
        if first {
            self.wait = (self.wait * 2).clamp(ASK_AGAIN, ASK_AGAIN_MOST);
        }
    }

    /// The line for the journal, once for each mark. Of a folder watched again
    /// (no refusal seen since) it is not known whether btrfs has its mark.
    fn line(&mut self, u: &str, why: &str) -> Option<String> {
        if !self.mark || std::mem::replace(&mut self.told, true) {
            return None;
        }
        let cause = match self.at {
            Some(_) => "btrfs refused to shrink it",
            None => "btrfs may have refused to shrink it (a shrink was stopped, or it was watched again)",
        };
        Some(format!("{u}: new files may be refused although its folder has room, until it grows or {u} signs in again: \
                      {cause}, and it could not grow by a piece since ({why})"))
    }
}

/// How long the passes leave a folder's growth alone after one that failed:
/// twice as long each time, so that one which always fails is some ten tries
/// (and commits) in an hour, not one every five seconds.
pub const GROW_AGAIN: Duration = Duration::from_secs(10);
pub const GROW_AGAIN_MOST: Duration = Duration::from_secs(600);

/// The passes' growths of a folder that failed, since the last that did not. A
/// sign-in is not bound by it, and starts a new one.
#[derive(Clone, Debug, Default)]
struct PutOff {
    until: Option<Instant>,
    wait: Duration,
    /// Where the partition had no room for the first piece: what it said was
    /// free. With more than that, the folder is asked at once.
    full: Option<u64>,
}

impl PutOff {
    fn failed(&mut self, now: Instant, full: Option<u64>) {
        self.wait = (self.wait * 2).clamp(GROW_AGAIN, GROW_AGAIN_MOST);
        (self.until, self.full) = (Some(now + self.wait), full);
    }

    /// With `free` on the partition.
    fn holds(&self, now: Instant, free: u64) -> bool {
        self.until.is_some_and(|t| now < t) && self.full.is_none_or(|f| free < f + PIECE)
    }
}

impl Open {
    fn put_off(&self) -> MutexGuard<'_, PutOff> {
        self.put_off.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn refusal(&self) -> MutexGuard<'_, Refusal> {
        self.refusal.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn refused_lately(&self) -> bool {
        let r = self.refusal();
        r.at.is_some_and(|t| t.elapsed() < r.wait)
    }

    pub fn is_leaving(&self) -> bool {
        self.leaving.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Not in the watched list until it is put there.
    fn of(image: File, dir: File, mark: bool) -> Open {
        Open { image: Arc::new(image), dir, leaving: std::sync::atomic::AtomicBool::new(false), failed: std::sync::atomic::AtomicBool::new(false),
               refusal: Mutex::new(Refusal { mark, ..Refusal::default() }), put_off: Mutex::default(), seen: Mutex::new(None), stuck: Default::default(),
               held_back: Default::default() }
    }

    fn has_failed(&self) -> bool {
        self.failed.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// After a step's error: an image sync that failed marks the folder.
    fn note(&self, user: &str, e: &str) {
        if e.contains("fsync the image") && !self.failed.swap(true, std::sync::atomic::Ordering::SeqCst) {
            rouge_peer::log!("space: THE STORAGE OF {user:?} IS FAILING ({e}); its folder is no longer resized");
            crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "storage_failed",
                "user": user, "error": e}).to_string());
        }
    }
}

struct State {
    /// Each watched folder, with the identity of its registration.
    open: BTreeMap<String, (u64, Arc<Open>)>,
    /// The last level reported per user (and "" for the machine).
    levels: BTreeMap<String, &'static str>,
    /// Open folders to watch again: those a failed sign-out could not register
    /// at once (false), and those the start-up could not adopt because
    /// something was still under way on them (true). Retried by the space
    /// manager's loop.
    rewatch: BTreeMap<String, bool>,
    /// The folders being signed in or out now (true: out), and how often that
    /// list has changed (`Moving`).
    moving: (Vec<(String, bool)>, u64),
}

static STATE: Mutex<State> =
    Mutex::new(State { open: BTreeMap::new(), levels: BTreeMap::new(), rewatch: BTreeMap::new(), moving: (Vec::new(), 0) });

/// A folder on its way in or out: it holds space of the partition and is not
/// in the watched list, so a room request neither counts it nor can take from
/// it. While there is one, or when one came or went during the request, a
/// shortage is Busy (ask again), never NoRoom (T617). Made before the folder
/// leaves the list (a sign-out) or is given its space (a sign-in), and dropped
/// once it is closed, or watched. A folder that is still to be watched again
/// (`rewatch`) counts as one.
pub struct Moving(String, bool);

impl State {
    /// A folder in `rewatch` that can never be watched again counts for as long
    /// as it is open: a real shortage then reads Busy too, and the update fails
    /// as busy, not as one that needs room made.
    fn on_their_way(&self) -> (usize, u64) {
        (self.moving.0.len() + self.rewatch.len(), self.moving.1)
    }
}

impl Moving {
    /// `out`: a sign-out; false: a sign-in.
    pub fn begin(user: &str, out: bool) -> Moving {
        let mut s = state();
        s.moving.0.push((user.to_string(), out));
        s.moving.1 += 1;
        Moving(user.to_string(), out)
    }
}

impl Drop for Moving {
    fn drop(&mut self) {
        let mut s = state();
        if let Some(i) = s.moving.0.iter().position(|(u, out)| *u == self.0 && *out == self.1) {
            s.moving.0.swap_remove(i);
        }
        s.moving.1 += 1;
    }
}

/// Whether the folder is being signed out now: from the first step, while its
/// person's programs still end, until it is closed or the sign-out has failed.
pub fn leaving(user: &str) -> bool {
    state().moving.0.iter().any(|(u, out)| *out && u == user)
}

/// Whether a folder was on its way at `before`, or has been since.
fn moved_since(before: (usize, u64), now: (usize, u64)) -> bool {
    before.0 > 0 || now != before
}

/// The space lock: every plan of the partition's free space, and every
/// allocation from it, is made under it, so that no two plans race for the
/// same free space. Taken after a user's lock and a folder's lock, never
/// before them; a sign-out never takes it before its folder is closed.
#[cfg(test)]
pub fn lock() -> MutexGuard<'static, ()> {
    SPACE.lock().unwrap_or_else(|e| e.into_inner())
}

static SPACE: Mutex<()> = Mutex::new(());

/// The same, given up after `wait`: how a request that somebody waits for
/// takes it. While one waits, a pass that nobody waits for gives way (task
/// T1557, `rebalance_pass`).
pub fn lock_within(wait: Duration) -> Option<MutexGuard<'static, ()>> {
    let _counted = Counted::new();
    try_lock_for(&SPACE, wait)
}

/// One in `WAITING` while it lives.
struct Counted;

impl Counted {
    fn new() -> Counted {
        WAITING.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Counted
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        WAITING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// How many wait in `lock_within`. Who can be counted here: a sign-in, a
/// creation and the updater's room request, and a folder being taken in (at a
/// sign-in, after a sign-out that failed, at the start, and by the loop
/// itself). Each request comes over the service's socket, root's alone, from
/// root or the sign-in screen, so no ordinary program can keep the pass from
/// its work by asking.
static WAITING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub(crate) fn somebody_waits() -> bool {
    WAITING.load(std::sync::atomic::Ordering::SeqCst) > 0
}

/// The folder lock of `user`: every resize of that user's folder, every
/// allocation or punch over its range while it is open, and any
/// use of its open descriptor, are made under it, so they happen strictly
/// one at a time, across sign-ins too. The lock order (spec 26 section 10,
/// "The locks"): a user's lock, then a folder's lock, then the space lock,
/// then the state mutex. Whoever holds the space lock only ever tries a
/// folder's lock (never waits for one), so no wait can close a cycle.
pub fn folder_lock(user: &str) -> Arc<Mutex<()>> {
    static LOCKS: Mutex<BTreeMap<String, Arc<Mutex<()>>>> = Mutex::new(BTreeMap::new());
    LOCKS.lock().unwrap_or_else(|e| e.into_inner()).entry(user.to_string()).or_default().clone()
}

/// `m`, waited for at most `wait` (zero: tried once).
pub fn try_lock_for(m: &Mutex<()>, wait: Duration) -> Option<MutexGuard<'_, ()>> {
    let step = if std::ptr::eq(m, &SPACE) { "waiting for the space lock" } else { "waiting for the folder's lock" };
    let t0 = Instant::now();
    timed(step, || loop {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(TryLockError::WouldBlock) if t0.elapsed() < wait => std::thread::sleep(Duration::from_millis(10)),
            Err(TryLockError::WouldBlock) => return None,
        }
    })
}

/// The state mutex: held only for moments, never across a resize, a
/// subprocess or a wait for another lock.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(user: &str, image: File, dir: File) {
    register_as(user, image, dir, false)
}

fn register_as(user: &str, image: File, dir: File, mark: bool) {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let o = Open::of(image, dir, mark);
    // What it counts as while it is busy, from the start.
    let _ = try_have_of(&o);
    state().open.insert(user.to_string(), (id, Arc::new(o)));
}

/// An open folder watched again, after a sign-out that failed or a restart of
/// the service: a shrink of it may have been refused before, so it grows by a
/// piece at the next pass (each time: what is known of it began now).
fn watch_again(user: &str, image: File, dir: File) {
    register_as(user, image, dir, true)
}

/// No longer watched: from here on the space manager neither resizes the
/// folder nor counts it (needs the state mutex only), and a step of it that
/// holds the registration now sees its leaving mark and returns. Every
/// close of a folder calls it first (review 3, F3; review 4, finding 1).
pub fn forget(user: &str) -> Option<Arc<Open>> {
    let mut s = state();
    s.levels.remove(user);
    let o = s.open.remove(user).map(|(_, o)| o);
    if let Some(o) = &o {
        o.leaving.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    o
}

/// An open folder, read for the files of the disk's space (answer.rs).
#[derive(Debug, PartialEq)]
pub enum Inside {
    /// The bytes its image takes and what is free inside it, read in one step
    /// under its lock, so that no resize comes between them. `stuck`: it can
    /// take no new file and the space manager has no room for it (T2494).
    Read { holds: u64, free: u64, stuck: bool },
    /// Its lock was not had.
    Busy,
    Unread,
}

/// The open folder of `user`: None where it is not watched; its lock waited
/// for at most `wait`. Only for a caller that holds no folder's lock.
pub fn inside(user: &str, wait: Duration) -> Option<Inside> {
    use std::os::unix::fs::MetadataExt;
    let id = state().open.get(user)?.0;
    let read = |o: &Open| match (o.image.metadata(), statfs(&o.dir)) {
        (Ok(m), Ok((_, free))) => {
            let free = told_free(&o.dir, free);
            let stuck = free == 0 && o.stuck.load(std::sync::atomic::Ordering::SeqCst);
            Inside::Read { holds: m.blocks() * 512, free, stuck }
        }
        _ => Inside::Unread,
    };
    Some(with_folder_within(user, id, wait, read).unwrap_or(Inside::Busy))
}

pub fn is_registered(user: &str) -> bool {
    state().open.contains_key(user)
}

/// The watched folders, but `except`: each user and the identity of its
/// registration. No descriptor is kept (review 3, F2).
fn listed(except: Option<&str>) -> Vec<(String, u64)> {
    state().open.iter().filter(|(u, _)| Some(u.as_str()) != except).map(|(u, (id, _))| (u.clone(), *id)).collect()
}

/// The registration `id` of `user`, if it is still the watched one.
fn fetch(user: &str, id: u64) -> Option<Arc<Open>> {
    state().open.get(user).filter(|(i, _)| *i == id).map(|(_, o)| o.clone())
}

/// Run `f` on the open folder of `user` (registration `id`), holding its
/// folder lock, if that lock is free now and the folder is still watched
/// as `id`; otherwise not (it is being resized or signed out: left for the
/// next tick). The folder's descriptors are borrowed for this one step and
/// let go before it returns.
fn with_folder<T>(user: &str, id: u64, f: impl FnOnce(&Open) -> T) -> Option<T> {
    with_folder_within(user, id, Duration::ZERO, f)
}

/// The same, the folder's lock waited for at most `wait` (only by callers
/// that hold no other lock).
fn with_folder_within<T>(user: &str, id: u64, wait: Duration, f: impl FnOnce(&Open) -> T) -> Option<T> {
    let fl = folder_lock(user);
    let _f = try_lock_for(&fl, wait)?;
    let o = fetch(user, id)?;
    Some(f(&o))
}

/// The image of the registration `id` of `user`, alone (no descriptor on
/// the folder's mount), for work on the image only.
fn image_of(user: &str, id: u64) -> Option<Arc<File>> {
    // Under the state mutex: no clone of the registration (and its
    // descriptor on the mount) outlives it here (review 5, F1).
    state().open.get(user).filter(|(i, _)| *i == id).map(|(_, o)| o.image.clone())
}

/// The partition: (size, free) of the images' file system. Its
/// transaction is committed first (without flushing anyone's data): btrfs
/// counts space given back or set aside since its last commit only once
/// that commit is made (measured: a punch, and an allocation, were not
/// seen by statfs until then).
pub fn partition() -> Res<(u64, u64)> {
    read_committed(crate::folder::IMAGES)
}

/// The figures of `dir`'s file system, or why its commit failed: they would
/// not be the ones asked for.
fn read_committed(dir: &str) -> Res<(u64, u64)> {
    #[cfg(test)]
    if FAIL_READ.get() > 0 {
        FAIL_READ.set(FAIL_READ.get() - 1);
        if FAIL_READ.get() == 0 {
            return Err("the read failed (made by the test)".into());
        }
    }
    commit_at(dir)?;
    statfs_path(dir)
}

/// The partition as it reads without a commit, but for one after the
/// service's own allocations and punches (T617): what the pass every few
/// seconds looks at. What others wrote or freed shows once btrfs commits by
/// itself (every 30 s at most); before the pass acts on what it sees, it
/// commits and looks again.
pub fn partition_seen() -> Res<(u64, u64)> {
    #[cfg(test)]
    if FAIL_SEEN.replace(FAIL_SEEN.get().saturating_sub(1)) == 1 {
        return Err("the read failed (made by the test)".into());
    }
    commit_changes()?;
    statfs_path(crate::folder::IMAGES)
}

/// Commit, where the partition's free space does not yet show all of the
/// service's changes.
pub fn commit_changes() -> Res<()> {
    if uncommitted() {
        commit_at(crate::folder::IMAGES)?;
    }
    Ok(())
}

/// `partition_seen` without the commit, for a caller that must not wait for
/// one: whether the figures lack a change, and the figures.
pub fn partition_as_is() -> (bool, Res<(u64, u64)>) {
    // Asked first: a commit of somebody else's between the two is not taken
    // for one that these figures have seen.
    let lacking = uncommitted();
    (lacking, statfs_path(crate::folder::IMAGES))
}

/// Commit the partition's running transaction and wait for it
/// (`commit`): metadata only, no data flushed.
fn commit_at(dir: &str) -> Res<()> {
    #[cfg(test)]
    COMMITS.set(COMMITS.get() + 1);
    // Read before the commit: a change made during it asks for another one.
    let made = CHANGES.load(std::sync::atomic::Ordering::SeqCst);
    let committed = File::open(dir).map_err(|e| format!("{dir}: {e}")).and_then(|d| commit(&d));
    // Some root tests make folders with the images' directory on the
    // machine's own disk, which need not be btrfs: there is nothing to commit.
    #[cfg(test)]
    let committed = committed.or_else(|e| if dir == crate::folder::IMAGES && e.ends_with("(os error 25)") { Ok(()) } else { Err(e) });
    committed?;
    COMMITTED.fetch_max(made, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}

// --- planning (pure, unit-tested) --------------------------------------------

/// One folder in a plan: its file system's size and free space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Have {
    pub size: u64,
    pub free: u64,
    /// The most its file system may grow to (the image's capacity).
    pub max: u64,
}

/// The change of size each folder should get, with equal weights: the free
/// space of the partition above the reserve (`avail`, which may be
/// negative when the system has eaten into the reserve) plus what every
/// folder has free is divided equally; each folder is moved toward its
/// share, not within `band` of it. A folder never shrinks below its used
/// space plus `keep`, nor grows past its capacity. Grows never sum to more
/// than `avail` plus the shrinks.
///
/// Weights: give each folder a weight `w`, and its share is
/// `pool * w / sum(w)` instead of `pool / n` (nothing else changes).
pub fn plan(avail: i64, have: &[Have], band: u64, keep: u64) -> Vec<i64> {
    let fair = share(avail, have);
    let mut d: Vec<i64> = have
        .iter()
        .map(|h| {
            let mut x = fair - h.free as i64;
            // Not below used + keep.
            x = x.max(-(h.free as i64 - keep as i64).max(0));
            // Not past the capacity.
            x = x.min(h.max as i64 - h.size as i64);
            let x = if x.unsigned_abs() < band { 0 } else { x };
            // Whole pieces, rounded toward zero.
            x.signum() * (x.unsigned_abs() & !(PIECE - 1)) as i64
        })
        .collect();
    // Grows limited to what exists.
    let mut budget = avail - d.iter().filter(|x| **x < 0).sum::<i64>();
    for x in d.iter_mut().filter(|x| **x > 0) {
        let g = (*x).min(budget.max(0)) & !(PIECE as i64 - 1);
        *x = if (g as u64) < band { 0 } else { g };
        budget -= *x;
    }
    d
}

/// The share that `plan` moves each folder toward: what is free above the
/// reserve and in all of them, divided equally.
fn share(avail: i64, have: &[Have]) -> i64 {
    let pool = avail + have.iter().map(|h| h.free as i64).sum::<i64>();
    (pool.max(0) / have.len().max(1) as i64) & !(PIECE as i64 - 1)
}

/// One reading of a pass, on which both its rules plan: the partition, and
/// every open folder.
struct Look {
    floor: Floor,
    /// Free on the partition.
    free: u64,
    band: u64,
    /// As `pass_plan_measured` takes them.
    have: Vec<Option<(Option<Have>, bool)>>,
    /// Of a folder that runs out, what is set aside past its end (`past_end`).
    past: Vec<u64>,
    /// Not to be asked now for a shrink, for a growth.
    not_now: Vec<(bool, bool)>,
    /// `books_want` of each.
    books: Vec<(u64, u64)>,
}

/// What a folder that runs out gets.
#[derive(Clone, Debug)]
struct Room {
    /// The folder's place in the list.
    i: usize,
    free: u64,
    past: u64,
    /// The most it may grow by, and what of that is not set aside yet.
    most: u64,
    costs: u64,
    /// The part of `costs` that it gets.
    new: u64,
}

impl Room {
    fn grows(&self) -> u64 {
        self.most.min(self.past + self.new)
    }

    /// With `above` really there: what one before it got can cost more than
    /// that. None: not worth a growth.
    fn out_of(self, above: u64) -> Option<Room> {
        let least = if self.free < STEP { PIECE } else { STEP };
        Some(Room { new: self.new.min(above), ..self }).filter(|r| r.grows() >= least)
    }
}

impl Look {
    /// What the folders may still get.
    fn above(&self) -> u64 {
        self.free.saturating_sub(self.floor.kept())
    }

    /// A folder with less free than this runs out.
    fn low(&self) -> u64 {
        self.band.max(settings().min_free)
    }

    /// The ordinary moves (`pass_plan`); none where none is worth making.
    fn moves(&self) -> Vec<i64> {
        let (mut d, _) = pass_plan_measured(&self.floor, self.free as i64, &self.have, self.band);
        for ((d, not_now), books) in d.iter_mut().zip(&self.not_now).zip(&self.books) {
            if if *d < 0 { not_now.0 } else { not_now.1 } {
                *d = 0;
            }
            // A shrink takes what is in no chunk, which the bookkeeping of
            // a folder near its end needs: it would grow and shrink by turns.
            if *d < 0 && d.unsigned_abs() > books.1 {
                let most = round_down(books.1);
                *d = if most < self.band { 0 } else { -(most as i64) };
            }
        }
        // One short of room for its bookkeeping (T2494) runs out, although
        // it reads as free: it grows by what that takes, under the band
        // too. One that reads as running out is the last room's, which
        // gives it its share; but not where the others have to give the room.
        let short: Vec<u64> = (0..d.len()).map(|i| match self.have[i] {
            Some((Some(h), true)) if !self.not_now[i].1 => round_down(self.books[i].0.min(h.max.saturating_sub(h.size))),
            _ => 0,
        }).collect();
        let given = self.from_others(short.iter().sum(), &mut d);
        for ((d, by), h) in d.iter_mut().zip(short).zip(&self.have) {
            if by > 0 && (given || h.and_then(|h| h.0).is_some_and(|h| h.free >= self.low())) {
                *d = (*d).max(by as i64);
            }
        }
        self.worth(d)
    }

    /// Where neither the partition nor the moves in `d` have the `wanted`
    /// bytes of the folders short of bookkeeping room, the other folders
    /// give them (T2494), the most free first (`take_back`): each keeps what
    /// it would run out under and its own bookkeeping's room, and one short of
    /// that room itself gives nothing. Whether they do: not where all they have would not reach such
    /// a folder.
    fn from_others(&self, wanted: u64, d: &mut [i64]) -> bool {
        let need = self.floor.kept().saturating_add(wanted);
        let coming = |d: &[i64]| d.iter().filter(|d| **d < 0).fold(self.free, |a, d| a.saturating_add(d.unsigned_abs()));
        if wanted == 0 || coming(d) >= need {
            return false;
        }
        let keep = self.low();
        let givers: Vec<Have> = (0..d.len()).map(|i| match self.have[i] {
            Some((Some(h), true)) if !self.not_now[i].0 && self.books[i].0 == 0 => {
                Have { free: h.free.min(keep.saturating_add(self.books[i].1)), ..h }
            }
            _ => NO_HAVE,
        }).collect();
        let mut with = d.to_vec();
        for ((d, h), to) in with.iter_mut().zip(&givers).zip(take_back(need.saturating_sub(self.free), &givers, keep)) {
            if to > 0 {
                *d = (*d).min(-((h.size - to) as i64));
            }
        }
        let reaches = coming(&with) >= self.floor.kept().saturating_add(STEP);
        if reaches {
            d.copy_from_slice(&with);
        }
        reaches
    }

    /// Of each folder measured now, whether it is short of bookkeeping room
    /// and this reading has none for it: at its largest size, its growth put
    /// off, or nothing to give. None: not measured.
    fn stuck(&self) -> Vec<Option<bool>> {
        let (d, last) = (self.moves(), self.last_room());
        (0..d.len()).map(|i| {
            self.have[i].filter(|h| h.1 && h.0.is_some()).map(|_| self.books[i].0 > 0 && d[i] <= 0 && !last.iter().any(|r| r.i == i))
        }).collect()
    }

    /// Of each folder measured now, whether the partition is below its
    /// reserve, the plan wants room back from it, and its bookkeeping's room
    /// leaves nothing to shrink (task T2875): then what was wanted and what
    /// it may give. None: not measured.
    fn held_back(&self) -> Vec<Option<Option<(u64, u64)>>> {
        let (planned, _) = pass_plan_measured(&self.floor, self.free as i64, &self.have, self.band);
        let moves = self.moves();
        (0..moves.len()).map(|i| {
            self.have[i].filter(|h| h.1 && h.0.is_some()).map(|_| {
                let (wanted, may) = (planned[i].unsigned_abs(), self.books[i].1);
                (self.free < self.floor.reserve && planned[i] < 0 && !self.not_now[i].0 && wanted > may && moves[i] >= 0)
                    .then_some((wanted, may))
            })
        }).collect()
    }

    /// The folders `d` grows, in the order they are grown in: those short of
    /// room for their bookkeeping first, the least growth first, so that
    /// another's share does not take what they need.
    fn growing(&self, d: &[i64]) -> Vec<usize> {
        let mut grow: Vec<usize> = (0..d.len()).filter(|i| d[*i] > 0).collect();
        grow.sort_by_key(|i| (self.books[*i].0 == 0, if self.books[*i].0 == 0 { 0 } else { d[*i] }));
        grow
    }

    fn worth(&self, mut d: Vec<i64>) -> Vec<i64> {
        if !d.iter().any(|d| *d < 0 || growth(*d, self.above()) >= PIECE) {
            d.fill(0);
        }
        d
    }

    /// What the folders that run out get of the room that the ordinary moves
    /// left (T2479). `plan` moves nothing smaller than the band, which holds
    /// back small moves to and fro, and would so refuse a write with up to a
    /// band free beside it.
    ///
    /// For the folders with less free than the band, or than `min_free`: equal
    /// parts, and what one cannot take goes to the others. Measured now only: a
    /// busy folder counts with what it last read, and one never measured as if
    /// it had nothing free.
    ///
    /// None gets more than brings it to its share (or to `min_free`), so that
    /// `plan` never takes back what was given here, and the two do not go round
    /// for ever. One with `STEP` free waits until there is a whole `STEP` for
    /// it, so that room freed bit by bit is not a resize at every pass.
    ///
    /// What is set aside past a folder's end counts as its own: under `STEP`
    /// after a shrink, and all of its room where a growth failed after it had
    /// set that aside.
    fn last_room(&self) -> Vec<Room> {
        let all: Vec<Have> = self.have.iter().flatten().map(|h| h.0.unwrap_or(NO_HAVE)).collect();
        let mut low: Vec<Room> = Vec::new();
        for (i, h) in self.have.iter().enumerate() {
            let Some((Some(h), true)) = *h else { continue };
            if h.free >= self.low() || self.not_now[i].1 {
                continue;
            }
            let past = self.past[i];
            let to = (share((self.above() + past) as i64, &all) as u64).max(settings().min_free);
            let most = round_down(h.max.saturating_sub(h.size).min(to.saturating_sub(h.free)));
            low.push(Room { i, free: h.free, past, most, costs: most.saturating_sub(past), new: 0 });
        }
        low.retain(|r| r.most >= PIECE);
        // Who takes least comes first, so that what it leaves is still shared out.
        low.sort_by_key(|r| (r.costs, r.free));
        loop {
            let (mut left, n) = (self.above(), low.len());
            for (k, r) in low.iter_mut().enumerate() {
                r.new = round_down(left / (n - k) as u64).min(r.costs);
                left -= r.new;
            }
            // One that has to wait takes no part, the one with the most free
            // first: the others share all of it.
            let waits = (0..n).filter(|k| low[*k].free >= STEP && low[*k].grows() < STEP).max_by_key(|k| low[*k].free);
            let Some(k) = waits else { break };
            low.remove(k);
        }
        low.retain(|r| r.grows() >= PIECE);
        low
    }
}

/// What a move of `d` bytes grows a folder by, with `above` there for it. Of
/// one that a shrink is to pay for which does not come, less than `STEP` is not
/// worth a growth: it would be one at every pass.
fn growth(d: i64, above: u64) -> u64 {
    Some(round_down((d.max(0) as u64).min(above))).filter(|by| *by >= STEP).unwrap_or(0)
}

/// The thresholds of spec 31 section 3, for "space you can still use" on a
/// partition of `size` bytes. Returns the level's name.
pub fn level(usable: u64, size: u64) -> &'static str {
    let gib = 1u64 << 30;
    if usable < FULL {
        "full"
    } else if usable < 512 << 20 {
        "urgent"
    } else if usable < (size / 20).min(2 * gib) {
        "warning"
    } else if usable < (size / 10).min(10 * gib) {
        "notice"
    } else {
        "ok"
    }
}

/// Below this, a folder counts as full (btrfs keeps a little room it does
/// not give to files; the spec's "0").
pub const FULL: u64 = 32 << 20;

// --- acting ------------------------------------------------------------------

/// A grow by the space manager, under the folder's lock: allocate, then
/// resize. Between its sub-steps it reads the folder's leaving mark and
/// returns (what it allocated beyond the file system is harmless).
fn grow_open(user: &str, o: &Open, by: u64) -> Res<u64> {
    grow_within(user, o, by, Duration::from_secs(60), &|| false)
}

/// Nothing is done while a `btrfs` program on the folder has not ended, ours or
/// another's: a shrink of it may still run, and the size read now be its
/// target, so that the old size coming back would look like a growth, and the
/// growth asked for would be a shrink.
fn grow_within(user: &str, o: &Open, by: u64, budget: Duration, gives_way: &dyn Fn() -> bool) -> Res<u64> {
    grow_by(user, o, &|_| Ok(by), budget, gives_way).map(|(_, now)| now)
}

/// The same, by what `by` says once the file system has the size it is told:
/// what is set aside past the end is read from that size alone. The size before
/// and after.
fn grow_by(user: &str, o: &Open, by: &dyn Fn(u64) -> Res<u64>, budget: Duration, gives_way: &dyn Fn() -> bool) -> Res<(u64, u64)> {
    if strays(user) > 0 {
        return Err(EARLIER.into());
    }
    #[cfg(test)]
    if let Some(f) = COMES_BACK.lock().unwrap_or_else(|e| e.into_inner()).take() {
        f();
    }
    quiet(&o.dir)?;
    let stop = || o.is_leaving() || o.has_failed();
    let (size, _) = dev_info(&o.dir)?;
    let to = size.saturating_add(by(size)?).min(max_fs(&o.image)?);
    if to <= size || stop() || gives_way() {
        return Ok((size, size));
    }
    // A request that comes now stops the setting aside, never what follows:
    // what is set aside is grown into, or no plan would count it again.
    let (set_aside, reached) = allocate_while(&o.image, DATA_OFFSET + size, DATA_OFFSET + to, &|| stop() || gives_way())?;
    if set_aside > 0 && reached < DATA_OFFSET + to && !stop() {
        // Stopped before `allocate_while`'s own.
        o.image.sync_all().map_err(|e| format!("fsync the image: {e}"))?;
    }
    let to = round_down(reached - DATA_OFFSET);
    if to <= size || stop() {
        return Ok((size, size));
    }
    let r = resize(user, &o.dir, to, budget, &stop);
    let (now, _) = dev_info(&o.dir)?;
    if grew(size, now, &r) {
        // The kernel clears its mark as it grows.
        let mut f = o.refusal();
        (f.mark, f.told) = (false, false);
        *o.put_off() = PutOff::default();
    }
    r?;
    rouge_peer::log!("{user:?}: grown from {} to {} MiB", size >> 20, now >> 20);
    Ok((size, now))
}

/// Whether the resize that ended as `r` was seen to grow the file system: also
/// when its program was cut short after that, but not when it never ran (a
/// larger size is then another's shrink that ended).
fn grew(before: u64, after: u64, r: &Res<()>) -> bool {
    after > before && !r.as_ref().is_err_and(|e| never_started(e))
}

/// Have btrfs remove the chunks that deleted files left empty: a commit
/// (what was freed becomes free, and empty chunks are listed for removal),
/// then `BTRFS_IOC_SYNC`, which commits again and wakes the cleaner thread
/// that removes them; waited for until the chunks' total stops falling (at
/// most `until`), then committed.
fn empty_chunks(dir: &File, until: Instant, stop: &dyn Fn() -> bool) {
    const BTRFS_IOC_SYNC: libc::c_ulong = 0x9408;
    if stop() || commit(dir).is_err() || stop() {
        return;
    }
    // SAFETY: an ioctl without an argument.
    if unsafe { libc::ioctl(dir.as_raw_fd(), BTRFS_IOC_SYNC) } != 0 {
        return;
    }
    let mut last = dev_info(dir).map(|d| d.1).unwrap_or(0);
    let mut still = 0;
    while Instant::now() < until && still < 4 && !stop() {
        std::thread::sleep(Duration::from_millis(50));
        let now = dev_info(dir).map(|d| d.1).unwrap_or(0);
        still = if now < last { 0 } else { still + 1 };
        last = now;
    }
    if !stop() {
        let _ = commit(dir);
    }
}

/// Shrink the open folder toward `to`, within `budget`, then give back
/// what lies beyond its new end once that end is committed. The caller
/// holds the folder's lock. Starts at `to` and climbs by `CLIMB`, doubling,
/// always below the current size, when btrfs cannot fit its chunks
/// (ENOSPC). The punch (review 5, C3) comes only after a try of this call
/// that succeeded, then the commit, then the size read back, and only
/// while nothing exclusive is under way on the file system (checked before
/// each resize, before the commit and before the punch). `stop` is read
/// before each try, during the program (cancelled at once) and before the
/// commit and the punch: once it says so, nothing is punched. Returns the
/// size it ended at; a shrink refused for room at every target, stopped or
/// out of its time is not an error (the size is returned unchanged, nothing
/// punched); a resize that failed for any other reason is (H2).
/// A try that is refused or cut short is noted (`Refusal`), however the
/// shrink then ends: an accepted size may remove no chunk, and leave the mark.
#[cfg(test)]
pub fn shrink_open(user: &str, o: &Open, to: u64, budget: Duration, stop: &dyn Fn() -> bool) -> Res<u64> {
    // With nothing to give way to, there is always a size.
    shrink_giving(user, o, to, budget, stop, &|| false)?.ok_or_else(|| "stopped for a request".to_string())
}

/// What is said of a folder whose earlier resize was told to stop and has not
/// ended: nothing is asked of it, and its size is not taken as its own.
const EARLIER: &str = "Busy: a resize of the folder, told to stop, has not ended";

/// How long the program has to say that the folder has the size it has.
const ASKED_AGAIN_FOR: Duration = Duration::from_secs(2);

/// `shrink_open`, which also stops moving data where `gives_way` says so: None
/// then, nothing refused (a resize that was done is finished, its punch too).
/// A chunk that btrfs had moved stays moved, the one being moved does not: a
/// later try gets further only where it is let run for one chunk.
fn shrink_giving(user: &str, o: &Open, to: u64, budget: Duration, stop: &dyn Fn() -> bool,
                 gives_way: &dyn Fn() -> bool) -> Res<Option<u64>> {
    let t0 = Instant::now();
    let dir = &o.dir;
    // Before the size is read: the kernel already shows the new size while an
    // earlier shrink still moves, and that size may come back.
    if strays(user) > 0 {
        return Err(EARLIER.into());
    }
    let (size, _) = dev_info(dir)?;
    let to = round_up(to.max(MIN_FS));
    if to >= size {
        return Ok(Some(size));
    }
    // The target, then the target plus CLIMB, twice that, four times, and so
    // on, always below the current size (T188, round two: the old second
    // try, an eighth of the way back, kept 127 GiB of a 1 TB partition for
    // a folder that used 30 MiB). Not the bytes the device's chunks take:
    // btrfs moves a nearly empty chunk into a smaller one and goes below
    // them (the 1 TB root test: 1152 MiB in chunks, 119 MiB used, shrunk
    // to 256 MiB).
    let until = t0 + budget;
    let left = || until.saturating_duration_since(Instant::now());
    // The target of the try that succeeded: the only size this call may
    // punch beyond (review 6, item 5).
    let mut done: Option<u64> = None;
    let mut emptied = false;
    let mut first = true;
    let ask = || match () {
        _ if stop() => Some(Stop::Closing),
        _ if gives_way() => Some(Stop::Request),
        _ => None,
    };
    let early = || ask().is_some();
    let mut refused = |e: &str| {
        if !never_started(e) {
            o.refusal().refused(std::mem::take(&mut first));
        }
    };
    // `cut_short`: a resize was under way when the request came.
    let (mut for_request, mut cut_short) = (false, false);
    let (mark_before, wait_before) = {
        let f = o.refusal();
        (f.mark, f.wait)
    };
    for k in 0..64 {
        let t = if k == 0 { to } else { round_up(to.saturating_add(CLIMB << (k - 1).min(40))) };
        if t >= size || left() < Duration::from_millis(100) {
            break;
        }
        match ask() {
            Some(Stop::Request) => {
                for_request = true;
                break;
            }
            Some(Stop::Closing) => break,
            None => {}
        }
        match resize_for(user, dir, t, left(), None, &ask) {
            Resized::Done => {
                done = Some(t);
                break;
            }
            Resized::ForRequest => {
                (for_request, cut_short) = (true, true);
                break;
            }
            // Only a refusal for room is worth another target.
            Resized::NoRoom(e) => {
                refused(&e);
                rouge_peer::log!("{user:?}: shrink to {} MiB: {e}", t >> 20);
            }
            // Any other failure is the caller's to know (H2).
            Resized::Failed(e) => {
                refused(&e);
                rouge_peer::log!("{user:?}: shrink to {} MiB: {e}", t >> 20);
                return Err(e);
            }
        }
        // Refused for room, once: chunks left empty by deleted files, which
        // btrfs's cleaner removes only later, are removed now (`empty_chunks`),
        // and the same target is tried again. Measured: a folder filled to
        // the last byte, its file deleted, refused every target, and a
        // balance of empty chunks was itself refused for room.
        if !emptied && strays(user) == 0 && !early() && left() >= Duration::from_secs(1) {
            emptied = true;
            empty_chunks(dir, Instant::now() + left() / 2, &early);
            if left() < Duration::from_millis(100) {
                break;
            }
            match ask() {
                Some(Stop::Request) => {
                    for_request = true;
                    break;
                }
                Some(Stop::Closing) => break,
                None => {}
            }
            match resize_for(user, dir, t, left(), None, &ask) {
                Resized::Done => {
                    done = Some(t);
                    break;
                }
                Resized::ForRequest => {
                    (for_request, cut_short) = (true, true);
                    break;
                }
                Resized::NoRoom(e) => {
                    refused(&e);
                    rouge_peer::log!("{user:?}: shrink to {} MiB after removing empty chunks: {e}", t >> 20);
                }
                Resized::Failed(e) => {
                    refused(&e);
                    rouge_peer::log!("{user:?}: shrink to {} MiB after removing empty chunks: {e}", t >> 20);
                    return Err(e);
                }
            }
        }
        if strays(user) > 0 {
            break;
        }
    }
    if for_request {
        // Cut short for someone else's sake: what was refused before it
        // does not keep the passes away any longer than before.
        o.refusal().wait = wait_before;
        // A cancelled shrink may have left btrfs its mark: the folder is
        // grown by a piece at a pass, as after a refusal.
        o.refusal().mark |= cut_short;
        // Once it is quiet, a size that is smaller says that the resize was
        // done. Nothing is punched without the program's own word for it:
        // asked for that very size, it has nothing to move.
        let now = match quiet(dir).and_then(|()| dev_info(dir)) {
            Ok((now, _)) if now < size => now,
            _ => return Ok(None),
        };
        let t1 = Instant::now();
        let closing = || stop().then_some(Stop::Closing);
        let again = resize_for(user, dir, now, ASKED_AGAIN_FOR, None, &closing);
        rouge_peer::log!("{user:?}: stopped for a request at {} MiB; asked for that size: {again:?} after {:.3} s", now >> 20,
                  t1.elapsed().as_secs_f64());
        if !matches!(again, Resized::Done) {
            return Ok(Some(now));
        }
        done = Some(now);
        // The shrink was done, not cancelled: no mark of its doing.
        o.refusal().mark = mark_before;
    }
    let Some(t) = done else { return Ok(Some(size)) };
    // It gives room again: the next refusal counts as the first of a row.
    let mut f = o.refusal();
    f.wait = f.wait.min(if first { Duration::ZERO } else { ASK_AGAIN });
    drop(f);
    let now = punch_beyond(o, t, stop)?;
    rouge_peer::log!("{user:?}: shrunk from {} to {} MiB in {:.2} s", size >> 20, now >> 20, t0.elapsed().as_secs_f64());
    Ok(Some(now))
}

/// After a resize of the caller's own to `t` that succeeded: committed, read
/// back, and only then the image given back beyond the new end.
fn punch_beyond(o: &Open, t: u64, stop: &dyn Fn() -> bool) -> Res<u64> {
    let (image, dir) = (&*o.image, &o.dir);
    let check = |point: &str| -> Res<()> {
        if stop() {
            return Err("stopped: the folder is being closed; nothing punched".into());
        }
        quiet_at(dir, point).map_err(|e| format!("{e}; nothing punched"))
    };
    check("commit")?;
    // Committed before the punch: never the other way round (spec 26
    // section 10, "The shrink's commit").
    commit(dir).map_err(|e| format!("after the shrink: {e}"))?;
    let (now, _) = dev_info(dir)?;
    if now != t {
        return Err(format!("the file system reads {} MiB after a shrink to {} MiB: nothing punched", now >> 20, t >> 20));
    }
    check("punch")?;
    punch(image, punch_from(DATA_OFFSET + now), file_len(image)?)?;
    Ok(now)
}

/// Rebalance the open folders (holding the space lock): shrinks first, then
/// grows from what is free. A folder being resized by someone else (its
/// sign-out) is left for the next tick. Logs crossings of the thresholds.
/// Then, here only, the growth after a refused shrink: never in the middle of
/// someone's sign-in or room request, whose time and room it would take.
pub fn rebalance() -> Vec<String> {
    // With a request waiting, left to the next tick. A lock that is taken is
    // waited for briefly, so that a request that happens to hold it at the
    // tick does not put the sharing off by a whole tick.
    let lock = (!somebody_waits()).then(|| try_lock_for(&SPACE, Duration::from_secs(1))).flatten();
    let mut done = match lock {
        Some(_g) => rebalance_pass(),
        None => Vec::new(),
    };
    done.extend(after_refusals());
    done
}

/// Every open folder whose shrink was refused or cut short grows by one piece
/// (`Refusal`). Not seen to grow (a full partition, the image's capacity, a
/// resize still under way): tried again at the next pass, which moves no data.
/// Returns the lines for the journal: one for each folder, until it has grown.
///
/// The space lock is taken for each folder alone, and left free before each
/// for longer than those who wait for it take to ask again (`try_lock_for`);
/// had by one of them, the rest is left for the next pass. One growth takes
/// some hundredths of a second. It has 10 s, and `kill_wait` (20 s) once more
/// if its program does not end once told to; the partition's commit and the
/// image's sync before it have no bound of their own. A sign-in that waits
/// longer than `FOLDER_WAIT` answers Busy, to be tried again. Once 5 s are
/// spent the other folders are left for the next pass, which begins one folder
/// further on.
fn after_refusals() -> Vec<String> {
    static PASS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let t0 = Instant::now();
    let mut said = Vec::new();
    for (u, id) in one_further(PASS.fetch_add(1, std::sync::atomic::Ordering::Relaxed), listed(None)) {
        if t0.elapsed() > Duration::from_secs(5) {
            break;
        }
        // Read without the folder's lock, and no clone of the registration.
        if !state().open.get(&u).is_some_and(|(i, o)| *i == id && o.refusal().mark) {
            continue;
        }
        std::thread::sleep(Duration::from_millis(30));
        if somebody_waits() {
            break;
        }
        // Not `lock_within`: the pass is not a request that waits.
        let Some(_g) = try_lock_for(&SPACE, Duration::ZERO) else { break };
        // A request may have come meanwhile: nothing is set aside then.
        if somebody_waits() {
            break;
        }
        // The partition is read before the folder's lock is had: a sign-out
        // does not wait for it. Without a commit: as long as the partition
        // stays that full, every pass comes here.
        let room = partition_seen();
        said.extend(with_folder(&u, id, |o| after_refusal(&u, o, room)).flatten());
    }
    said
}

/// The list as the pass numbered `pass` goes through it: each pass begins one
/// further on, so that a slow one at the start never keeps the others waiting
/// for good.
fn one_further<T>(pass: usize, mut list: Vec<T>) -> Vec<T> {
    let n = pass % list.len().max(1);
    list.rotate_left(n);
    list
}

fn after_refusal(u: &str, o: &Open, room: Res<(u64, u64)>) -> Option<String> {
    if !o.refusal().mark || o.is_leaving() || o.has_failed() {
        return None;
    }
    let r = room.and_then(|(psize, free)| {
        let end = DATA_OFFSET + dev_info(&o.dir)?.0;
        let missing = decided_gap(&o.image, end, end + PIECE)?.bytes();
        if !may_grow(reserve(psize), held(), free, missing) {
            return Err("the partition is nearly full".into());
        }
        grow_within(u, o, PIECE, Duration::from_secs(10), &|| false)
    });
    if let Err(e) = &r {
        o.note(u, e);
    }
    // A sign-out begun meanwhile stopped it: nothing is said of its folder.
    if o.is_leaving() || o.has_failed() {
        return None;
    }
    o.refusal().line(u, &r.err().unwrap_or_else(|| "the partition is full, or its image is".into()))
}

/// Whether a folder that refused may grow by its piece, of which `missing`
/// bytes are not set aside yet, with `free` bytes free on the partition. What
/// is set aside already it may always use. New space comes neither out of the
/// last half of the reserve, which is kept for setting aside what a folder
/// holds already (`before_mount`), nor out of a floor held for an update.
fn may_grow(reserve: u64, held: u64, free: u64, missing: u64) -> bool {
    missing == 0 || free >= held.max(reserve / 2).saturating_add(PIECE)
}

/// Before an account's creation takes `need` bytes of the partition (the
/// header and the smallest folder), with the space lock held by the caller
/// across this and its own allocation: where the partition cannot give them
/// above `creation_floor`, the open folders give back what is short, and no
/// more (T1557). Returns the lines for the journal.
pub fn make_room_locked(need: u64) -> Vec<String> {
    let open = listed(None);
    let names: Vec<String> = open.iter().map(|(u, _)| u.clone()).collect();
    let keep = settings().min_free;
    let p = take_back_passes(
        &names,
        keep,
        &mut || partition().map(|(psize, pfree)| (creation_floor(psize) + need).saturating_sub(pfree)),
        &mut |i| measured(&open[i].0, open[i].1),
        &mut |i, to| take_back_shrink(&open[i].0, open[i].1, to, keep, &|| settings().shrink_budget),
        &|| false,
    );
    p.taken
}

/// What a new folder leaves free: half the reserve, or a floor held for an
/// update if that is more.
pub fn creation_floor(partition: u64) -> u64 {
    let fl = Floor::now(partition);
    fl.held.max(fl.reserve / 2)
}

/// What the plan needs to know of each open folder (ioctls only, read
/// without the state mutex, under the folder's lock, tried: a busy folder
/// counts as nothing this pass).
fn have_of(o: &Open) -> Have {
    try_have_of(o).unwrap_or(NO_HAVE)
}

fn try_have_of(o: &Open) -> Res<Have> {
    let (size, _) = dev_info(&o.dir)?;
    // Never more than its size, whatever a damaged folder says.
    let free = statfs(&o.dir)?.1.min(size);
    let have = Have { size, free, max: max_fs(&o.image)? };
    *o.seen.lock().unwrap_or_else(|e| e.into_inner()) = Some(have);
    Ok(have)
}

/// What the registration `id` of `user` read when it was last measured.
fn last_seen(user: &str, id: u64) -> Option<Have> {
    state().open.get(user).filter(|(i, _)| *i == id).and_then(|(_, o)| *o.seen.lock().unwrap_or_else(|e| e.into_inner()))
}

const NO_HAVE: Have = Have { size: 0, free: 0, max: 0 };

/// A shrink by the space manager, stopped by the folder's leaving mark. Its
/// target is moved up so that the folder keeps `keep` free of what it holds
/// now, which its user may have written since the plan was made (F9). After
/// it, the folder's free space is read again; below `keep`, the folder is
/// grown back by the difference, under the same lock, at most by what the
/// shrink took (H3, R1). What remains: the
/// amount kept is measured just before and checked just after; a person
/// writing at the same moment can still be faster, and btrfs itself never
/// shrinks below the data.
fn shrink_watched(u: &str, o: &Open, to: u64, keep: u64, budget: Duration, gives_way: &dyn Fn() -> bool) -> Res<Option<u64>> {
    if strays(u) > 0 {
        return Err(EARLIER.into());
    }
    let (size, _) = dev_info(&o.dir)?;
    let (_, free) = statfs(&o.dir)?;
    let to = clamp_shrink(to, size, free, keep);
    let r = shrink_giving(u, o, to, budget, &|| o.is_leaving() || o.has_failed(), gives_way);
    let n = match r {
        Ok(Some(n)) => n,
        Ok(None) => return Ok(None),
        Err(e) => {
            o.note(u, &e);
            return Err(e);
        }
    };
    if n >= size {
        return Ok(Some(n));
    }
    let (_, now_free) = statfs(&o.dir)?;
    let by = grow_back(now_free, keep, size - n);
    if by == 0 {
        return Ok(Some(n));
    }
    match grow_open(u, o, by) {
        Ok(m) => {
            rouge_peer::log!("{u:?}: {} MiB free after its shrink to {} MiB, under the {} MiB it keeps: grown back to {} MiB",
                      now_free >> 20, n >> 20, keep >> 20, m >> 20);
            Ok(Some(m))
        }
        Err(e) => {
            o.note(u, &e);
            Err(format!("growing back after its shrink: {e}"))
        }
    }
}

/// One rebalance with the space lock held by the caller: folders within the
/// partition's `band` of their share left alone. What it may give or must
/// take back is the `Floor`'s, read once (the reserve, or a floor held for an
/// update: F2, F4, G1, G2).
///
/// What the moves leave above that line goes to the folders that run out
/// (`Look::last_room`), if the moves are done by then: with one still to make,
/// it is the next pass's.
///
/// It commits the partition only for what the service itself changed there,
/// and before it changes something (T617): with nothing to do, no commit, and
/// every folder looked at once.
///
/// Nobody waits for it, so it ends as soon as a request waits for the space
/// lock (T1557): what is left is the next pass's.
fn rebalance_pass() -> Vec<String> {
    let mut done = Vec::new();
    if somebody_waits() {
        return done;
    }
    let open = listed(None);
    // Committed at once after changes of the service's own.
    let fresh = uncommitted();
    let Some(mut now) = look(&open, if fresh { partition() } else { partition_seen() }) else { return done };
    let mut d = now.moves();
    if !fresh && (d.iter().any(|d| *d != 0) || !now.last_room().is_empty()) {
        // Something to do, on numbers up to 30 s old: read again, committed.
        if somebody_waits() {
            return done;
        }
        let Some(again) = look(&open, partition()) else { return done };
        now = again;
        d = now.moves();
    }
    for ((u, id), held) in open.iter().zip(now.held_back()) {
        let line = held.and_then(|held| {
            let s = state();
            let (_, o) = s.open.get(u).filter(|(i, _)| i == id)?;
            held_back_line(&o.held_back, held, now.floor.reserve.saturating_sub(now.free))
        });
        if let Some(line) = line {
            rouge_peer::log!("space: {line}");
        }
    }
    if d.iter().any(|d| *d < 0) {
        // For a moment after btrfs has removed an empty chunk, the partition
        // reads up to that much short (T922). Nobody waits for this pass: a
        // folder gives back only what a second reading a little later asks
        // for too.
        let until = Instant::now() + SECOND_LOOK;
        while Instant::now() < until {
            if somebody_waits() {
                return done;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        #[cfg(test)]
        if COMES.swap(false, std::sync::atomic::Ordering::SeqCst) {
            WAITING.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        if somebody_waits() {
            return done;
        }
        #[cfg(test)]
        SECOND_LOOKS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let Some(again) = look(&open, partition_seen()) else { return done };
        let asked: Vec<bool> = again.have.iter().map(|h| h.is_some_and(|h| h.1)).collect();
        second_reading(&mut d, &again.moves(), &asked);
        d = now.worth(d);
    }
    let size = |i: usize| now.have[i].and_then(|h| h.0).unwrap_or(NO_HAVE).size;
    for (i, (u, id)) in open.iter().enumerate().filter(|(i, _)| d[*i] < 0) {
        if somebody_waits() {
            return done;
        }
        let to = size(i).saturating_sub(d[i].unsigned_abs());
        let shrink = |o: &Open| {
            let r = shrink_watched(u, o, to, settings().min_free, settings().shrink_budget, &somebody_waits);
            let _ = try_have_of(o);
            r
        };
        match with_folder(u, *id, shrink) {
            Some(Ok(Some(n))) => done.push(format!("{u}: {} -> {} MiB", size(i) >> 20, n >> 20)),
            Some(Ok(None)) => done.push(format!("{u}: shrink stopped for a request that waits")),
            Some(Err(e)) => done.push(format!("{u}: shrink failed: {e}")),
            None => done.push(format!("{u}: busy or signed out, not shrunk")),
        }
    }
    for i in now.growing(&d) {
        let (u, id) = &open[i];
        if somebody_waits() {
            return done;
        }
        // Recomputed: a shrink may have given back less than planned.
        let Ok((_, free)) = partition_seen() else { return done };
        let by = growth(d[i], free.saturating_sub(now.floor.kept()));
        if by < PIECE {
            continue;
        }
        done.extend(grow_in_pass(u, *id, free, &|_, _| Ok(by)));
    }
    // What the moves really left: a shrink that did not happen is no room.
    let low = now.have.iter().flatten().any(|h| h.0.is_some_and(|h| h.free < now.low()));
    if low && d.iter().any(|d| *d != 0) && !somebody_waits() {
        let Some(after) = look(&open, partition_seen()) else { return done };
        now = after;
    }
    // Told with such a folder's figures (`inside`), where it is full.
    for ((u, id), stuck) in open.iter().zip(now.stuck()) {
        if let (Some(stuck), Some((_, o))) = (stuck, state().open.get(u).filter(|(i, _)| i == id)) {
            o.stuck.store(stuck, std::sync::atomic::Ordering::SeqCst);
        }
    }
    if now.moves().iter().all(|d| *d == 0) {
        done.extend(give_last_room(&open, &now));
    }
    if !somebody_waits() {
        levels();
    }
    done
}

/// The journal's line about a folder that is held back (`Look::held_back`),
/// once each time that begins: `told` says whether it has been said. Sizes
/// only, no name.
fn held_back_line(told: &std::sync::atomic::AtomicBool, held: Option<(u64, u64)>, short: u64) -> Option<String> {
    let before = told.swap(held.is_some(), std::sync::atomic::Ordering::SeqCst);
    let (wanted, may) = held.filter(|_| !before)?;
    Some(format!(
        "a folder is not shrunk: {} MiB wanted back with the partition {} MiB under its reserve, but its \
         bookkeeping's room leaves {} MiB to take",
        wanted >> 20, short >> 20, may >> 20
    ))
}

/// The open folders and the partition as a pass sees them. None: `p` could not
/// be read.
fn look(open: &[(String, u64)], p: Res<(u64, u64)>) -> Option<Look> {
    #[cfg(test)]
    LOOKED.set(LOOKED.get() + 1);
    let (psize, pfree) = p.ok()?;
    // Each folder keeps min_free, hold or not (G1); grows only from above the
    // reserve or the floor held (G2).
    let mut l = Look { floor: Floor::now(psize), free: short_in_test(pfree), band: band(psize), have: Vec::new(), past: Vec::new(), not_now: Vec::new(), books: Vec::new() };
    let low = l.low();
    for (u, id) in open {
        let read = with_folder(u, *id, |o| {
            let h = try_have_of(o).ok();
            let want = books(&o.dir).map_or(BOOKS_FINE, |b| books_want(&b));
            let runs_out = h.filter(|h| h.free < low);
            let past = runs_out.and_then(|h| past_end(o, h.size).ok()).unwrap_or(0);
            let grows = !o.is_leaving() && !o.has_failed() && strays(u) == 0 && !o.put_off().holds(Instant::now(), l.free)
                && (runs_out.is_none() || quiet(&o.dir).is_ok());
            (h, past, (o.refused_lately(), !grows), want)
        });
        let (h, past, not_now, want) = read.unwrap_or((None, 0, (false, false), BOOKS_FINE));
        l.have.push(h.map(|h| (Some(h), true)).or_else(|| fetch(u, *id).map(|_| (last_seen(u, *id), false))));
        l.past.push(past);
        l.not_now.push(not_now);
        l.books.push(want);
    }
    Some(l)
}

/// One folder's growth in a pass, by what `by` says of its size (`grow_by`).
/// Its line for the journal; none if it is busy or did not grow. One that
/// failed, or found no room for its first piece with `free` on the partition,
/// is put off (`PutOff`); not one that was stopped, or is busy. One that was
/// stopped for a request which is gone by now counts as failed: ten seconds.
fn grow_in_pass(u: &str, id: u64, free: u64, by: &dyn Fn(&Open, u64) -> Res<u64>) -> Option<String> {
    with_folder(u, id, |o| {
        let r = grow_by(u, o, &|size| by(o, size), Duration::from_secs(60), &somebody_waits);
        if let Err(e) = &r {
            o.note(u, e);
        }
        let _ = try_have_of(o);
        match &r {
            Ok((was, now)) if now > was => return Some(format!("{u}: {} -> {} MiB", was >> 20, now >> 20)),
            _ if somebody_waits() || o.is_leaving() => {}
            Err(e) if e == EARLIER || e.contains(UNDER_WAY) => {}
            _ => o.put_off().failed(Instant::now(), r.is_ok().then_some(free)),
        }
        r.err().map(|e| format!("{u}: grow failed: {e}"))
    })
    .flatten()
}

/// The last step of a pass, on the reading `now`.
fn give_last_room(open: &[(String, u64)], now: &Look) -> Vec<String> {
    let mut done = Vec::new();
    for r in now.last_room() {
        if somebody_waits() {
            break;
        }
        let Ok((_, free)) = partition_seen() else { break };
        let Some(r) = r.out_of(free.saturating_sub(now.floor.kept())) else { continue };
        let (u, id) = &open[r.i];
        done.extend(grow_in_pass(u, *id, free, &|o, size| Ok(Room { past: past_end(o, size)?, ..r }.grows())));
    }
    done
}

/// What is set aside already past the end of a file system of `size` bytes, to
/// the first hole: a shrink leaves up to `STEP`, a growth that failed all that
/// it was to grow by. A growth takes it along: it costs the partition nothing,
/// and room that stays above the line because of it would be given again at the
/// next pass.
fn past_end(o: &Open, size: u64) -> Res<u64> {
    let (end, to) = (DATA_OFFSET + size, file_len(&o.image)?);
    Ok(holes(&o.image, end, to)?.first().map_or(to, |h| h.0).saturating_sub(end))
}

/// How long after the first a shrink's second reading of the partition is.
const SECOND_LOOK: Duration = Duration::from_secs(1);

/// The partition's free space as the pass reads it; the root tests make it
/// read short for a moment (bytes, until when).
fn short_in_test(free: u64) -> u64 {
    #[cfg(test)]
    if let Some((by, until)) = *SHORT.lock().unwrap_or_else(|e| e.into_inner()) {
        if Instant::now() < until {
            return free.saturating_sub(by);
        }
    }
    free
}

/// The root tests have somebody come in the last sleep before a shrink's
/// second look.
#[cfg(test)]
static COMES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
static SECOND_LOOKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(test)]
static SHORT: Mutex<Option<(u64, Instant)>> = Mutex::new(None);

// How often this thread's passes looked at every folder.
#[cfg(test)]
thread_local!(static LOOKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// The least free space a sign-in must give a folder whose file system can
/// be at most `max`: the setting, or a quarter of a small folder.
pub fn min_free_for(max: u64) -> u64 {
    settings().min_free.min(max / 4)
}

/// What a sign-in does to the folder's size once it is mounted.
#[derive(Debug)]
pub struct Plan {
    /// The file system as found (from its superblock).
    pub found: u64,
    /// Shrink to this first: the folder's file system is larger than what
    /// could be set aside (an image made before D155, or a folder whose
    /// shrink at sign-out was cut short).
    pub shrink_to: Option<u64>,
    /// Then grow to this.
    pub grow_to: u64,
    pub taken_back: Vec<String>,
    pub allocated: u64,
    pub seconds: f64,
    /// A storage error met after the mount, which does not refuse the sign-in:
    /// the folder is watched as one not to be resized (`mark_failed`).
    pub failed: Option<String>,
}

/// A sign-in's first half, holding the space lock, with the mapping open
/// (`dev`) and nothing mounted: check the image, take back space from the
/// open folders for this one's share, and allocate what the folder's file
/// system needs (its current size, and its growth) before it is mounted.
/// Refused with `NoDiskSpace` when the folder would have less than
/// `FULL` (32 MiB) free; below `min_free` it opens and is logged.
pub fn before_mount(user: &str, image: &File, dev: &str) -> Res<Plan> {
    let t0 = Instant::now();
    check_image(image)?;
    let sb = superblock(dev)?;
    let max = max_fs(image)?;
    // A damaged superblock must not make the service allocate past the
    // image's end, nor underflow below (review 2, finding 7).
    if sb.size > file_len(image)?.saturating_sub(DATA_OFFSET) || sb.size < PIECE {
        return Err(format!("the folder's file system says it is {} bytes, which its {} MiB image cannot hold: the folder is damaged",
                           sb.size, file_len(image)? >> 20));
    }
    let (psize, mut pfree) = partition()?;
    // Read once (F4): the reserve and a floor held for an update.
    let fl = Floor::now(psize);
    // Decided (T227): written back if anything is pending. Nothing is
    // mounted, so nothing should write the image now: what is still pending
    // after the write-backs is an anomaly, refused rather than planned
    // around. The walks below map the image again and can only see what
    // this map saw, unless something outside the service writes it.
    let g = decided_gap(image, DATA_OFFSET, DATA_OFFSET + sb.size)?;
    if g.pending > 0 {
        rouge_peer::log!("{user:?}: not opened: {} bytes of its closed image still pending after {} write-backs (first at image byte {:?}); \
                   {} bytes with no extent", g.pending, g.writebacks, g.first_pending, g.holes);
        return Err(format!("Busy: the folder of {user} is still being written to disk; try again"));
    }
    let holes_now = g.holes;
    let min_free = min_free_for(max);
    let my_free = sb.size.saturating_sub(sb.used);
    // The partition's free space less this folder's holes, before the
    // others' shrinks.
    let free0 = pfree as i64 - holes_now as i64;
    // This folder's share (equal weights). Nothing is taken back for it: the
    // pass does that, seconds later (T1557).
    let want = {
        let others = listed(Some(user));
        let mut have: Vec<Have> = others.iter().map(|(u, id)| with_folder(u, *id, have_of).unwrap_or(NO_HAVE)).collect();
        have.push(Have { size: sb.size, free: my_free, max });
        let (d, _) = pass_plan(&fl, free0, &have, band(psize));
        // What the plan gives this folder if it could have its share.
        d.last().copied().unwrap_or(0).max(0) as u64
    };
    // What it needs to be usable: min_free, as far as its image allows, as if
    // no hold existed.
    let need = min_free.saturating_sub(my_free).min(max.saturating_sub(sb.size));
    // Only what is short of that and of its holes above half the reserve comes
    // out of the other open folders (G3), shrinks only, down to `min_free` in
    // each: somebody waits for this, and a shrink can take its whole budget.
    let mut taken_back = Vec::new();
    let keep = settings().min_free;
    if need_short(&fl, holes_now, need, pfree) > 0 {
        let others = listed(Some(user));
        let names: Vec<String> = others.iter().map(|(u, _)| u.clone()).collect();
        let mut unread = None;
        let p = take_back_passes(
            &names,
            keep,
            &mut || partition().inspect_err(|e| unread = Some(e.clone())).map(|(_, f)| need_short(&fl, holes_now, need, f)),
            &mut |i| measured(&others[i].0, others[i].1),
            &mut |i, to| take_back_shrink(&others[i].0, others[i].1, to, keep, &|| settings().shrink_budget),
            &|| false,
        );
        if let Some(e) = unread {
            return Err(format!("{user}: the partition cannot be read: {e}"));
        }
        taken_back.extend(p.taken.into_iter().map(|t| format!("{t} (for what {user}'s folder needs)")));
        pfree = partition()?.1;
    }
    let rooms = signin_rooms(&fl, pfree as i64 - holes_now as i64);
    let mut plan_ = Plan { found: sb.size, shrink_to: None, grow_to: sb.size, taken_back, allocated: 0, seconds: 0.0, failed: None };
    // What this attempt sets aside is given back if it ends here (T178):
    // exactly what was a hole before it. Nothing is mounted, so nothing can
    // have written there since. From the mount on, nothing is given back.
    let before = holes(image, DATA_OFFSET, file_len(image)?)?;
    #[cfg(test)]
    if let Some(f) = BEFORE_ALLOCATING.lock().unwrap_or_else(|e| e.into_inner()).take() {
        f();
    }
    let set_aside = (|| -> Res<()> {
        // Setting aside the folder's own file system, as it was at its last
        // sign-out, and what it needs to be usable may draw on up to half the
        // reserve: a user whose folder is full must still be able to sign in and
        // delete files. Growth beyond that comes only from above the reserve, or
        // the floor held for an update. (Our choice; spec 26 section 15.)
        if holes_now == 0 || pfree as i64 - (fl.reserve / 2) as i64 >= holes_now as i64 {
            let grow = signin_grow(want, need, rooms, max.saturating_sub(sb.size));
            if my_free.saturating_add(grow) < min_free {
                rouge_peer::log!("{user:?}: signed in with {} MiB free, less than {} MiB: the partition has no more to give",
                          my_free.saturating_add(grow) >> 20, min_free >> 20);
            }
            if my_free.saturating_add(grow) < min_free.min(FULL) {
                return Err(format!("NoDiskSpace: the folder of {user} would have {} MiB free \
                                    (the partition has {} MiB free; its reserve is {} MiB)",
                                   my_free.saturating_add(grow) >> 20, pfree >> 20, fl.reserve >> 20));
            }
            plan_.allocated = allocate(image, DATA_OFFSET, DATA_OFFSET + sb.size).map_err(|e| format!("NoDiskSpace: {e}"))?;
            let (more, reached) = allocate_upto(image, DATA_OFFSET + sb.size, DATA_OFFSET + sb.size + grow)?;
            plan_.allocated += more;
            plan_.grow_to = round_down(reached - DATA_OFFSET).max(sb.size);
            // Checked again with what was really allocated: the partition may
            // have filled meanwhile (G3).
            let got = plan_.grow_to - sb.size;
            if my_free.saturating_add(got) < min_free.min(FULL) || filled_meanwhile() {
                return Err(format!("NoDiskSpace: the folder of {user} would have {} MiB free; the partition filled meanwhile",
                                   my_free.saturating_add(got) >> 20));
            }
        } else {
            // The file system is larger than what can be set aside: set aside
            // as much of its start as there is room for, then shrink it to that
            // once mounted, before the user can write (spec 26 section 10, the
            // upgrade path).
            let room = pfree.saturating_sub(fl.reserve);
            // The longest start of the range that `room` can complete: what is
            // already allocated costs nothing, each hole its length.
            let mut n = DATA_OFFSET + sb.size;
            let mut left = room;
            for (a, b) in holes(image, DATA_OFFSET, DATA_OFFSET + sb.size)? {
                if b - a > left {
                    n = a + left;
                    break;
                }
                left -= b - a;
            }
            let n = round_down(n.saturating_sub(DATA_OFFSET).min(sb.size.saturating_sub(PIECE)));
            let floor = sb.used.saturating_add(min_free).max(MIN_FS);
            rouge_peer::log!("{user:?}: the file system ({} MiB, {} MiB in chunks, {} MiB used) is larger than what can be set aside; \
                       set aside {} MiB, to shrink it to once mounted \
                       ({} MiB free on the partition, reserve {} MiB, {} MiB of holes in its range)", sb.size >> 20, sb.chunks >> 20, sb.used >> 20, n >> 20,
                      pfree >> 20, fl.reserve >> 20, holes_now >> 20);
            if n < floor {
                let need = hole_bytes(image, DATA_OFFSET, DATA_OFFSET + floor.min(sb.size))?;
                return Err(format!("NoDiskSpace: the folder of {user} needs {} MiB more set aside and the partition has {} MiB free; its reserve is {} MiB",
                                   need >> 20, pfree >> 20, fl.reserve >> 20));
            }
            let (more, reached) = allocate_upto(image, DATA_OFFSET, DATA_OFFSET + n)?;
            let n = round_down(reached - DATA_OFFSET);
            if n < floor {
                return Err(format!("NoDiskSpace: the folder of {user} needs {} MiB set aside; the partition filled meanwhile", floor >> 20));
            }
            plan_.allocated = more;
            plan_.shrink_to = Some(n);
            plan_.grow_to = n;
        }
        Ok(())
    })();
    if let Err(e) = set_aside {
        for (from, to) in before {
            if let Err(p) = punch(image, from, to) {
                rouge_peer::log!("{user:?}: what this sign-in had set aside was not given back: {p}");
                break;
            }
        }
        return Err(e);
    }
    plan_.seconds = t0.elapsed().as_secs_f64();
    Ok(plan_)
}

/// The root tests make the partition read as filled between a sign-in's plan
/// and its allocation.
fn filled_meanwhile() -> bool {
    #[cfg(test)]
    return FILLED.swap(false, std::sync::atomic::Ordering::SeqCst);
    #[cfg(not(test))]
    false
}

/// Run by the root tests between a sign-in's plan and its allocation.
#[cfg(test)]
static BEFORE_ALLOCATING: Mutex<Option<fn()>> = Mutex::new(None);

#[cfg(test)]
static FILLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A sign-in's second half, the file system mounted read-write at `path`:
/// the shrink, if planned (no time limit: until it is done, the folder is
/// not given to the user), then the growth. Returns the size it ends at.
pub fn after_mount(user: &str, plan: &mut Plan, image: &File, path: &str) -> Res<u64> {
    let dir = File::open(path).map_err(|e| format!("{path}: {e}"))?;
    if let Some(n) = plan.shrink_to {
        let t0 = Instant::now();
        let what = format!("brought down to the {} MiB set aside for it", n >> 20);
        resize_at_sign_in(user, &dir, n, Duration::from_secs(3600), &what)?;
        quiet_at(&dir, "commit")?;
        crate::sys::syncfs(dir.as_raw_fd()).map_err(|e| format!("sync after the shrink: {e}"))?;
        let (now, _) = dev_info(&dir)?;
        // Punched only at this call's own target (review 6, item 5).
        if now != n {
            return Err(format!("NoDiskSpace: the folder of {user} reads {} MiB after its shrink to {} MiB; nothing punched", now >> 20, n >> 20));
        }
        quiet_at(&dir, "punch")?;
        punch(image, punch_from(DATA_OFFSET + now), file_len(image)?)?;
        rouge_peer::log!("{user:?}: brought from {} MiB under the rule at {} MiB in {:.1} s", plan.found >> 20, now >> 20, t0.elapsed().as_secs_f64());
    }
    let (size, _) = dev_info(&dir)?;
    if plan.shrink_to.is_none() && plan.grow_to > size {
        resize_at_sign_in(user, &dir, plan.grow_to, Duration::from_secs(60), "grown")?;
        crate::sys::syncfs(dir.as_raw_fd()).map_err(|e| format!("sync after the growth: {e}"))?;
    }
    if let Err(e) = top_up(user, image, &dir, &mut plan.failed) {
        // Everyone is being signed out: this sign-in ends with them.
        if signing_all_out() {
            return Err(e);
        }
        rouge_peer::log!("{user:?}: opens with less than its minimum free: {e}");
    }
    // The rule, checked before the folder is given to its user (review 2,
    // finding 7): every block of the mounted file system allocated.
    let (size, _) = dev_info(&dir)?;
    check_rule(user, image, size)?;
    Ok(size)
}

/// The plan judged the minimum on the superblock, which reads higher than
/// what files can use (80 MiB, measured): a folder whose real free room is
/// under it grows by the rest, as far as the partition above half its
/// reserve and the image allow. An error here refuses nobody: the folder
/// opens as it is, so that its person can delete files. The space lock is
/// held for what it takes of the partition, not for the resize.
fn top_up(user: &str, image: &File, dir: &File, failed: &mut Option<String>) -> Res<()> {
    let max = max_fs(image)?;
    let short = round_up(min_free_for(max).saturating_sub(statfs(dir)?.1));
    let (size, _) = dev_info(dir)?;
    if short == 0 || size >= max {
        return Ok(());
    }
    let reached = {
        let Some(_space) = lock_within(FOLDER_WAIT) else { return Ok(()) };
        let (psize, pfree) = partition()?;
        let by = round_down(short.min(pfree.saturating_sub(reserve(psize) / 2)).min(max - size));
        if by == 0 {
            return Ok(());
        }
        // No room is a shorter end; an error is the storage's.
        allocate_upto(image, DATA_OFFSET + size, DATA_OFFSET + size + by).inspect_err(|e| *failed = Some(e.clone()))?.1
    };
    let to = round_down(reached - DATA_OFFSET);
    if to > size {
        resize_at_sign_in(user, dir, to, Duration::from_secs(60), "grown")?;
        crate::sys::syncfs(dir.as_raw_fd()).map_err(|e| format!("sync after the growth: {e}"))?;
    }
    Ok(())
}

/// The folder of `user`, just watched, is not resized again: its storage
/// failed with `e` on the way.
pub fn mark_failed(user: &str, e: &str) {
    if let Some((_, o)) = state().open.get(user) {
        o.failed.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    rouge_peer::log!("space: THE STORAGE OF {user:?} IS FAILING ({e}); its folder is no longer resized");
    crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "storage_failed",
        "user": user, "error": e}).to_string());
}

/// A sign-in's resize: told to stop if everyone is being signed out. Only a
/// refusal for room is `NoDiskSpace`: a person told that deletes files, which
/// does nothing for a disk that fails or a resize that was killed.
fn resize_at_sign_in(user: &str, dir: &File, to: u64, budget: Duration, what: &str) -> Res<()> {
    let all_out = || signing_all_out().then_some(Stop::Closing);
    match resize_for(user, dir, to, budget, None, &all_out) {
        Resized::Done => Ok(()),
        Resized::NoRoom(e) => Err(format!("NoDiskSpace: the folder of {user} could not be {what}: {e}")),
        // (Never for a request: none is asked for.)
        Resized::ForRequest => Err(format!("Busy: the folder of {user} was not {what}: stopped for a request")),
        Resized::Failed(e) if shrink_error_kind(&e) == "Busy" => Err(format!("Busy: the folder of {user} was not {what}: {e}")),
        Resized::Failed(e) => Err(e),
    }
}

/// The sign-in's last check: every byte of a file system of `size` set
/// aside in the image (`decided_gap`, T227), or `NoDiskSpace`. A refusal
/// logs what was seen, unrounded, so that a report can be read.
fn check_rule(user: &str, image: &File, size: u64) -> Res<()> {
    let g = decided_gap(image, DATA_OFFSET, DATA_OFFSET + size)?;
    if g.bytes() > 0 {
        rouge_peer::log!("{user:?}: not opened: {} bytes with no extent (first at image byte {:?}), {} bytes still pending after {} write-backs \
                   (first at image byte {:?}), of a file system of {} bytes", g.holes, g.first_hole, g.pending, g.writebacks, g.first_pending, size);
        return Err(format!("NoDiskSpace: {} MiB of the folder of {user} ({} MiB) are not set aside on the partition; it is not opened",
                           g.bytes().div_ceil(PIECE), size >> 20));
    }
    Ok(())
}

/// The close of a sign-in that failed. `found`: the size the sign-in found,
/// where it may have set room aside for more and nothing failed in the
/// storage. With the folder still mounted and every block of its file system
/// allocated, what lies beyond the end it then has is given back, the end cut
/// no lower than `found`, and nothing of the person's moved (T178). The folder
/// is not put in the watched list. `image`: the loop device's file, of which
/// an open file of its own is made.
pub fn close_failed_sign_in(user: &str, image: &File, found: Option<u64>) -> Res<crate::folder::Closed> {
    let deadline = Instant::now() + crate::folder::flush_ceiling();
    crate::folder::close_with(user, None, deadline, |flushed, deadline| {
        // While everyone is being signed out, no time is spent on it.
        let Some(found) = found.filter(|_| flushed && !signing_all_out()) else { return Ok(()) };
        let at = [crate::folder::stage_of(user), format!("{}/user", crate::folder::home_of(user))];
        let given = at.iter().find(|p| crate::mounts::is_mounted(p)).map(|at| -> Res<()> {
            let dir = File::open(at).map_err(|e| format!("{at}: {e}"))?;
            let o = Open::of(reopen(image)?, dir, false);
            check_rule(user, &o.image, dev_info(&o.dir)?.0)?;
            let budget = settings().shrink_budget.min(deadline.saturating_duration_since(Instant::now()));
            give_back(user, &o, budget, deadline, found, &mut serde_json::json!({}))
        });
        if let Some(Err(e)) = given {
            rouge_peer::log!("{user:?}: after a failed sign-in, nothing given back: {e}");
        }
        Ok(())
    })
}

/// A sign-out, from the folder's last moment as watched to its close (spec
/// 26 sections 6.6 and 10, "The cut"), in this order and on this thread:
/// 1. the folder is forgotten (the state mutex only), which sets its
///    leaving mark: a step of the space manager on it returns within one
///    sub-step, cancelling a shrink under way;
/// 2. its lock, and the end of any of its programs told to stop, are waited for
///    up to the ceiling (120 s from here). Not had by then: the sign-out
///    fails (`folder::OWN_STEP`) and nothing is unmounted;
/// 3. the close (`folder::close_with`, the one close protocol): its flush,
///    bounded by the same ceiling;
/// 4. only if the flush completed, the folder was watched and there is time
///    (`budget`, none for a wipe, and what is left of the ceiling): what the
///    folder holds is given back (`give_back`: the punch only after a shrink
///    of its own that succeeded, its commit, the size read back, and no
///    exclusive operation under way), through the folder's own descriptor; no
///    trim (rule 1);
/// 5. that descriptor is dropped: nothing of the service is on the mount;
/// 6. `before_unmount` (the test hook; it never fails otherwise: if it
///    does, the close stops before anything is unmounted), then the rest of
///    the close, the folder's lock held to its end.
/// Returns what step 4 did, and the close.
pub fn sign_out(user: &str, budget: Duration, before_unmount: impl FnOnce() -> Res<()>) -> (serde_json::Value, Res<crate::folder::Closed>) {
    use serde_json::json;
    let _moving = Moving::begin(user, true);
    let watched = forget(user);
    let t0 = Instant::now();
    let deadline = t0 + crate::folder::flush_ceiling();
    let fl = folder_lock(user);
    let held = try_lock_for(&fl, deadline.saturating_duration_since(Instant::now()));
    let mut v = json!({"lock_seconds": t0.elapsed().as_secs_f64(), "lock": held.is_some()});
    let Some(held) = held else {
        return (v, Err(format!("{} (the folder's lock)", crate::folder::OWN_STEP)));
    };
    let c = crate::folder::close_with(user, Some(held), deadline, |flushed, deadline| {
        let o = watched;
        let left = budget.min(deadline.saturating_duration_since(Instant::now()));
        let skip = if !flushed {
            Some("the flush did not complete")
        } else if o.is_none() {
            Some("the folder was not watched")
        } else if o.as_ref().is_some_and(|o| o.has_failed()) {
            Some("the storage of its image is failing")
        } else if left < Duration::from_millis(100) {
            Some("there was no time for it")
        } else {
            None
        };
        if let Some(why) = skip {
            v["skipped"] = json!(why);
            drop(o);
            return before_unmount();
        }
        let o = o.expect("watched");
        let t1 = Instant::now();
        if let Err(e) = give_back(user, &o, left, deadline, 0, &mut v) {
            // A sync of the image that failed is its storage failing.
            o.note(user, &e);
            v["error"] = e.into();
        }
        v["seconds"] = t1.elapsed().as_secs_f64().into();
        rouge_peer::log!("{user:?}: given back at sign-out: {v}");
        // The service's descriptor on the mount, dropped before the unmount.
        drop(o);
        // A program of its own told to stop and still on the mount: waited for up to
        // the ceiling; past it, the sign-out fails with nothing unmounted.
        while strays(user) > 0 {
            if Instant::now() >= deadline {
                return Err(format!("{} (a resize of the service's, told to stop and not ended)", crate::folder::OWN_STEP));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        before_unmount()
    });
    (v, c)
}

/// `give_back`'s reason when a cut was not begun: too little time was left.
pub const OUT_OF_TIME: &str = "out of time";

/// What a sign-out gives back (D404, T617), its person's programs ended and
/// everything flushed. First the empty end of the file system, with one
/// resize that moves nothing: always. Then, only where the room goes to
/// someone (`room_is_wanted`), the shrink: the file system is brought to
/// where its last chunk begins, and again, so that each resize moves one
/// chunk.
///
/// Each is given back before the next one, so what stops it takes nothing from
/// those before; what was written for the chunk being moved is then for
/// nothing. A chunk of data gives back its length for what it holds. One of
/// metadata is kept twice, and written twice. One of less than `STEP` may give
/// back nothing: the image is punched from the next multiple of that.
///
/// `v` gets what was done, and in `stopped` why it did not go on. An error: the
/// file system could not be read, or a step after a resize that worked did not;
/// then nothing more is asked.
fn give_back(user: &str, o: &Open, budget: Duration, deadline: Instant, floor: u64, v: &mut serde_json::Value) -> Res<()> {
    let t0 = Instant::now();
    let (dir, never) = (&o.dir, || false);
    // One cut to `to`, never a growth, if there is still `needs` for it with
    // `keep` left over. None: made, and given back. Some: why it was not, and
    // whether the file system is as it was.
    let cut = |to: u64, keep: Duration, needs: Duration| -> Res<Option<(String, bool)>> {
        let (size, _) = dev_info(dir)?;
        if to > size {
            return Err(format!("a cut to {} MiB of a file system of {} MiB: not made", to >> 20, size >> 20));
        }
        let left = budget.saturating_sub(t0.elapsed() + keep);
        // A program started with less would be cancelled at once, and waited
        // for (`kill_wait`).
        if left < needs.max(Duration::from_millis(100)) {
            return Ok(Some((OUT_OF_TIME.into(), true)));
        }
        match resize_for(user, dir, to, left, Some(deadline), &|| None) {
            Resized::Done => punch_beyond(o, to, &never).map(|_| None),
            Resized::ForRequest => Ok(Some(("stopped for a request".into(), false))),
            Resized::NoRoom(e) => Ok(Some((e, true))),
            Resized::Failed(e) => {
                // Not started: nothing was asked of the file system.
                let as_it_was = never_started(&e);
                Ok(Some((e, as_it_was)))
            }
        }
    };
    let used = || -> Res<u64> { Ok(dev_info(dir)?.0.saturating_sub(statfs(dir)?.1)) };
    // A commit first: what the flush's commit freed (a deleted file's
    // extents, released at the end of that commit) is free only once the
    // next one is made.
    commit(dir)?;
    let mut lay = layout(dir)?;
    // Files deleted just before leave empty chunks, which btrfs removes a
    // moment later: only then does the file system end lower.
    if lay.last_used == Some(0) {
        empty_chunks(dir, t0 + EMPTY_WAIT.min(budget / 2), &never);
        lay = layout(dir)?;
    }
    let (from, _) = dev_info(dir)?;
    (v["from"], v["to"]) = (from.into(), from.into());
    // Asked for even when it changes nothing: what a growth cut short left
    // set aside beyond the end is given back.
    // With a `floor`, one cut no lower than it, and nothing moved.
    let mut size = cut_to(from, used()?, lay.top.max(floor));
    if let Some((why, _)) = cut(size, Duration::ZERO, Duration::ZERO)? {
        v["stopped"] = why.into();
        return Ok(());
    }
    (v["cut"], v["to"]) = (size.into(), size.into());
    let (mut moved, mut longest, wanted) = (0, Duration::ZERO, floor == 0 && room_is_wanted());
    while let Some(to) = shrink_to(size, used()?, &lay).filter(|_| wanted) {
        let t = Instant::now();
        // A tenth of the time is kept for the last cut. Not begun if it may
        // not end in time: a chunk half moved gives nothing back.
        if let Some((why, as_it_was)) = cut(to, budget / 10, longest)? {
            // Not started, or refused for room: the file system is as it was.
            // After anything else (a cancel) its size is not known: no more.
            v["stopped"] = why.into();
            if as_it_was {
                break;
            }
            return Ok(());
        }
        (size, moved, longest) = (to, moved + 1, longest.max(t.elapsed()));
        (v["moved"], v["to"]) = (moved.into(), size.into());
        lay = layout(dir)?;
    }
    // The chunk now last may end lower than where the one moved began. Only
    // from the size it is known to have.
    let end = cut_to(size, used()?, lay.top);
    if moved > 0 && end < size && dev_info(dir)?.0 == size {
        match cut(end, Duration::ZERO, Duration::ZERO)? {
            None => v["to"] = end.into(),
            Some((why, _)) => v["stopped"] = why.into(),
        }
    }
    Ok(())
}

/// The size a sign-out cuts a file system to: where its last chunk ends
/// (`top`), so that the cut moves nothing, but never under what it uses plus
/// `SIGNOUT_MARGIN`, so that it can be opened and written to again on a
/// partition that has filled meanwhile. Never above its size.
pub fn cut_to(size: u64, used: u64, top: u64) -> u64 {
    round_up(top.max(used.saturating_add(SIGNOUT_MARGIN)).max(MIN_FS)).min(size)
}

/// The size of the next shrink of a file system that uses `used`: where its
/// last chunk begins. None when that is under 1.75 times what it uses, or
/// when the chunks end less than `WORTH` above that.
///
/// Why 1.75: btrfs moves a chunk's contents into free room in the chunks
/// below, and where they are full or in pieces it refuses, after having
/// written up to twice what the chunk holds. In T617's trials (54 recorded
/// tries on worn folders, 10 on emptied ones) it refused at every size up to
/// 1.62 times the use, but for 4 tries; at 1.93 times or more it accepted
/// every one. Neither the free room inside the chunks nor the largest hole
/// between them told the two apart.
pub fn shrink_to(size: u64, used: u64, lay: &Layout) -> Option<u64> {
    let floor = cut_to(u64::MAX, used, (used / 4).saturating_mul(7));
    // Up to a whole piece: rounded down it would cut into the chunk below,
    // and move that one too.
    let to = round_up(lay.last);
    (to >= floor && to < size && lay.top.saturating_sub(floor) >= WORTH).then_some(to)
}

/// The least that is worth moving data for at a sign-out: from where the chunks
/// end down to the lowest size the shrinks may reach. That is the most that all
/// of them together can give back, not what the next one does.
const WORTH: u64 = 1 << 30;

/// Whether what a folder gives back goes to anyone: another account has a
/// folder here, or an update was refused for room. On a machine with one
/// account nothing is moved, and the folder keeps what it was emptied of.
fn room_is_wanted() -> bool {
    let update = ROOM_WANTED.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| t.elapsed() < ROOM_WANTED_FOR);
    let homes = || std::fs::read_dir(crate::folder::IMAGES).map_or(0, |d| d.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".home")).count());
    update || homes() > 1
}

/// When an update's room request last found too little room, and none was
/// granted since. In memory only.
static ROOM_WANTED: Mutex<Option<Instant>> = Mutex::new(None);

/// How long a refused request counts as an update that waits: past the
/// updater's own interval (8 h, and up to 2 h at random), so that it still
/// counts at the next try.
const ROOM_WANTED_FOR: Duration = Duration::from_secs(12 * 3600);

/// How long a sign-out waits at most for btrfs to remove the chunks that
/// files deleted just before left empty (none: no wait).
const EMPTY_WAIT: Duration = Duration::from_secs(1);

/// The most time each folder has to give room back when everyone is signed out
/// at once, at a shut-down or a restart, where a person waits for the machine:
/// each move is given back as it ends, so what is not reached waits for the
/// next sign-out, and nothing is lost.
pub const SIGNOUT_ALL_BUDGET: Duration = Duration::from_secs(2);

/// Kept free in a folder cut at sign-out, above what it uses, at least.
pub const SIGNOUT_MARGIN: u64 = 128 << 20;

/// The shrink's first step up after a refusal; each later step is twice the
/// one before (the tries are the first, +256 MiB, +512 MiB, +1 GiB, ...).
/// A refused try costs about 0.05 s (T188, E8), so the 12 tries that reach
/// a 1 TB folder's size fit in the budget many times over.
pub const CLIMB: u64 = 256 << 20;

/// The folder's `user` directory, opened beneath its verified home with no
/// link followed (review 5, F6), and checked to be this image's: the file
/// system's device is the folder's mapping, whose one device below is a
/// loop device backed by `image`. What `register` and `adopt` keep.
pub fn open_folder(user: &str, image: &File) -> Res<File> {
    use std::os::unix::fs::MetadataExt;
    let home = crate::folder::home_of(user);
    let h = crate::sys::open_dir(&home)?;
    let dir = File::from(
        crate::sys::open_beneath(h.as_raw_fd(), "user", libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NONBLOCK, crate::sys::Beneath::AnyMount)
            .map_err(|e| format!("{home}/user: {e}"))?,
    );
    let st = crate::dm::state(&crate::folder::dm_name(user)?)?.ok_or("the folder has no mapping")?;
    let mapping = std::fs::read_to_string(format!("/sys/block/dm-{}/dev", st.minor)).map_err(|e| format!("the mapping: {e}"))?;
    // BTRFS_IOC_DEV_INFO for device 1: its path, at the end of the argument.
    const BTRFS_IOC_DEV_INFO: libc::c_ulong = 0xD000_941E;
    let mut b = vec![0u8; 4096];
    b[..8].copy_from_slice(&1u64.to_le_bytes());
    // SAFETY: the ioctl reads and writes one 4096-byte argument.
    if unsafe { libc::ioctl(dir.as_raw_fd(), BTRFS_IOC_DEV_INFO, b.as_mut_ptr()) } != 0 {
        return Err(format!("the folder's device: {}", std::io::Error::last_os_error()));
    }
    let path = &b[3072..];
    let path = String::from_utf8_lossy(&path[..path.iter().position(|c| *c == 0).unwrap_or(path.len())]).into_owned();
    let rdev = std::fs::metadata(&path).map_err(|e| format!("{path}: {e}"))?.rdev();
    if format!("{}:{}", libc::major(rdev), libc::minor(rdev)) != mapping.trim() {
        return Err(format!("the file system at {home} is not on the folder's mapping"));
    }
    let below: Vec<String> = std::fs::read_dir(format!("/sys/block/dm-{}/slaves", st.minor))
        .map_err(|e| format!("the mapping's devices: {e}"))?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let [lo] = below.as_slice() else { return Err(format!("the folder's mapping is on {below:?}, not one loop device")) };
    let backing = std::fs::read_to_string(format!("/sys/block/{lo}/loop/backing_file")).map_err(|e| format!("{lo}: {e}"))?;
    let (b, i) = (std::fs::metadata(backing.trim()).map_err(|e| format!("{}: {e}", backing.trim()))?, image.metadata().map_err(|e| format!("the image: {e}"))?);
    if (b.dev(), b.ino()) != (i.dev(), i.ino()) {
        return Err(format!("the folder's mapping is backed by {}, not by its image", backing.trim()));
    }
    Ok(dir)
}

/// An open folder watched again after a sign-out that failed with nothing
/// unmounted: registered as it was, with no walk of the image, no
/// allocation and no sync (review 6, item 4). Nothing was taken from it
/// while it was not watched: the shrink that may have run keeps the rule.
/// The folder's lock is waited for at most `wait`; refused while the
/// folder's closing mark is set. The caller holds the user's lock.
pub fn rewatch(user: &str, image: File, wait: Duration) -> Res<()> {
    let fl = folder_lock(user);
    let _f = try_lock_for(&fl, wait).ok_or("Busy: the folder's lock")?;
    if crate::folder::is_closing(user)? {
        return Err("a close of the folder was begun; it is finished first".into());
    }
    if is_registered(user) {
        return Ok(());
    }
    let dir = open_folder(user, &image)?;
    watch_again(user, image, dir);
    state().rewatch.remove(user);
    Ok(())
}

/// A folder `rewatch` could not register now: retried at each tick.
pub fn rewatch_later(user: &str) {
    state().rewatch.entry(user.to_string()).or_insert(false);
}

/// A folder `adopt` could not watch at the start-up for a reason that passes:
/// adopted at a later tick. Without it a folder whose shrink outlived a restart
/// in the kernel stayed unwatched until its person signed in again, whatever
/// that shrink left behind (T617).
pub fn adopt_later(user: &str) {
    state().rewatch.insert(user.to_string(), true);
}

/// Whether an error of `adopt` is of the moment: a lock not had in time, or a
/// resize or another exclusive operation under way on the folder.
pub fn passes(e: &str) -> bool {
    e.starts_with("Busy") || e.starts_with("an exclusive operation")
}

/// Whether the folder's mapping accepts discards: the kernel's queue
/// limit, so no table (and no key) is read.
pub fn passes_discards(user: &str) -> Res<bool> {
    let dm = crate::folder::dm_name(user)?;
    let st = crate::dm::state(&dm)?.ok_or_else(|| format!("{dm}: no such mapping"))?;
    let p = format!("/sys/block/dm-{}/queue/discard_max_bytes", st.minor);
    let v = std::fs::read_to_string(&p).map_err(|e| format!("{p}: {e}"))?;
    Ok(v.trim() != "0")
}

/// A second open file description of the image that `f` holds, for the
/// space manager: never the loop device's own (its writeback-error cursor
/// is the loop device's alone, so a sync here cannot take an error the
/// folder's flush must see; review 6, item 6). Reopened through the held
/// descriptor, and checked to be the same file.
pub fn reopen(f: &File) -> Res<File> {
    let g = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_CLOEXEC)
        .open(format!("/proc/self/fd/{}", f.as_raw_fd()))
        .map_err(|e| format!("the image, opened again: {e}"))?;
    let (a, b) = (f.metadata().map_err(|e| format!("the image: {e}"))?, g.metadata().map_err(|e| format!("the image, opened again: {e}"))?);
    if (a.dev(), a.ino()) != (b.dev(), b.ino()) {
        return Err("the image, opened again, is another file".into());
    }
    Ok(g)
}

/// How long `adopt` and a sign-in wait for the folder's lock and for the
/// space lock (review 5, F9: never without a bound under a user's lock).
pub const FOLDER_WAIT: Duration = Duration::from_secs(30);

/// An open folder the space manager does not watch (the service restarted,
/// or a sign-in found it open and unwatched; a failed sign-out uses
/// `rewatch`): every block of its
/// mounted file system allocated, then watched. Refused while the folder's
/// closing mark is set, and while an exclusive operation is under way on
/// it (a resize of ours that outlived a restart: review 5, C3). Takes the
/// folder's lock, then the space lock, each waited for at most
/// `FOLDER_WAIT`. Returns the bytes newly allocated; an error leaves the
/// folder unwatched, and the caller must not hand it over.
pub fn adopt(user: &str, image: File) -> Res<u64> {
    let fl = folder_lock(user);
    let _f = try_lock_for(&fl, FOLDER_WAIT).ok_or("Busy: the folder is still being resized")?;
    // A folder whose close was begun is never watched again: the next
    // sign-in or the start-up finishes that close (review 4, finding 5).
    if crate::folder::is_closing(user)? {
        return Err("a close of the folder was begun; it is finished first".into());
    }
    let _g = lock_within(FOLDER_WAIT).ok_or("Busy: the space lock is busy")?;
    if is_registered(user) {
        return Ok(0);
    }
    check_image(&image)?;
    let dir = open_folder(user, &image)?;
    // A mapping opened by an earlier version with discards passed down is
    // refused, not reloaded: it is watched once it is opened again, at the
    // next sign-in (review 6, item 1; spec 26 section 10, A2).
    if passes_discards(user)? {
        return Err("the folder's mapping passes discards to its image (opened by an earlier version): it is not watched; sign out and in again".into());
    }
    quiet(&dir)?;
    let (size, _) = dev_info(&dir)?;
    if size > file_len(&image)?.saturating_sub(DATA_OFFSET) {
        return Err(format!("the open file system ({} MiB) is larger than the image: not this folder's image", size >> 20));
    }
    // Allocated only where there is a true hole (T227). Pending bytes left
    // after the write-backs are ordinary writing into the open folder: in
    // space set aside, or over a hole that its write-back allocates (or the
    // write fails); `allocate` would take each for a hole and allocate
    // around it, which a full partition can refuse.
    let g = decided_gap(&image, DATA_OFFSET, DATA_OFFSET + size)?;
    if g.pending > 0 {
        rouge_peer::log!("{user:?}: adopted with {} bytes still being written (first at image byte {:?})", g.pending, g.first_pending);
    }
    let n = if g.holes == 0 { 0 } else { allocate(&image, DATA_OFFSET, DATA_OFFSET + size)? };
    watch_again(user, image, dir);
    Ok(n)
}

fn shared_check() {
    let found: Vec<(String, u64)> =
        listed(None).iter().filter_map(|(u, id)| image_of(u, *id).and_then(|img| first_shared(&img).ok().flatten()).map(|at| (u.clone(), at))).collect();
    for (u, at) in found {
        rouge_peer::log!("space: THE IMAGE OF {u:?} IS SHARED from {} MiB (a snapshot of the images' subvolume, or a reflink): \
                   its writes may need space that is not set aside; delete the snapshot or copy", at >> 20);
        crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "image_shared",
            "user": u, "at": at}).to_string());
    }
}

/// How long a report that was asked for waits for folders' locks, all of them
/// together: well under the 2 s such a request may take. A folder not had by
/// then is said to be busy (T1556).
const REPORT_WAIT: Duration = Duration::from_secs(1);

/// The numbers for one open folder and the machine (spec 31 section 3).
pub fn report() -> serde_json::Value {
    report_with(false, None)
}

/// With `check` (the `space` and `status` requests, which hold no lock),
/// also the bytes of each open folder's file system that are not allocated
/// in its image (`rule_gap`: 0 when the rule holds; bytes written and not
/// yet written back are `rule_pending`, apart; a report has none of the
/// image's data written back: T227), judged under the
/// folder's lock; and each folder's lock is waited for rather than tried,
/// all of them within one `REPORT_WAIT` (review 5, F8), so that a short
/// step of the space manager under way does not leave the folder unreported.
/// `only`: that folder's numbers alone (the partition's still computed).
pub fn report_with(check: bool, only: Option<&str>) -> serde_json::Value {
    report_on(partition, check, only)
}

fn report_on(read: impl FnOnce() -> Res<(u64, u64)>, check: bool, only: Option<&str>) -> serde_json::Value {
    let until = Instant::now() + if check { REPORT_WAIT } else { Duration::ZERO };
    use serde_json::json;
    let (psize, pfree) = read().unwrap_or((0, 0));
    // Read once (F4).
    let fl = Floor::now(psize);
    let r = fl.reserve;
    let open = listed(None);
    let n = open.len().max(1) as u64;
    // What folders could still be given: above the reserve, or above a floor
    // held for an update.
    let above = pfree.saturating_sub(fl.kept());
    let mut users = serde_json::Map::new();
    // One measurement per image, used for both its own number and the
    // others' total (review 6, item 8).
    let allocs: BTreeMap<String, u64> = open.iter().filter_map(|(u, id)| image_of(u, *id).map(|i| (u.clone(), allocated_bytes(&i)))).collect();
    let held: u64 = allocs.values().fold(0u64, |a, b| a.saturating_add(*b));
    // A report that was asked for goes through the folders twice: every one
    // tried once and read at once, so that no free one is read behind the
    // wait for a busy one; then the busy ones waited for.
    let passes: &[bool] = if check { &[false, true] } else { &[false] };
    for &waiting in passes {
        for (u, id) in open.iter().filter(|(u, _)| only.is_none_or(|o| o == u)) {
            // The image alone for its own numbers and the walk; the folder's
            // directory only under its lock, waited for until `until` (spec
            // 26 section 10, "The locks"): a folder being resized or closed is
            // shown as busy.
            // One that closed since it was found busy leaves the answer.
            let Some(img) = image_of(u, *id) else {
                users.remove(u);
                continue;
            };
            if waiting && users.get(u).is_none_or(|v| v["busy"] != true) {
                continue;
            }
            let alloc = allocs.get(u).copied().unwrap_or(0);
            let wait = if waiting { until.saturating_duration_since(Instant::now()) } else { Duration::ZERO };
            let read = |o: &Open| {
                let size = dev_info(&o.dir);
                // A size that cannot be read is an unknown gap, never 0.
                let gap = check.then(|| size.clone().and_then(|(s, _)| gap_map(&img, DATA_OFFSET, DATA_OFFSET.saturating_add(s), false)));
                (size.map(|s| s.0).unwrap_or(0), statfs(&o.dir).unwrap_or((0, 0)).1, gap)
            };
            let Some((size, free, gap)) = with_folder_within(u, *id, wait, read) else {
                // Busy, or no longer watched once its lock was had (closed).
                if is_registered(u) {
                    users.insert(u.clone(), json!({"busy": true, "image_allocated": alloc}));
                } else {
                    users.remove(u);
                }
                continue;
            };
            let can_add = (above / n).min(max_fs(&img).unwrap_or(0).saturating_sub(size));
            let usable = free.saturating_add(can_add);
            let mut v = json!({"fs_size": size, "free": free, "image_allocated": alloc, "can_add": can_add,
                               "usable": usable, "level": level(usable, psize)});
            if let Some(g) = gap {
                match g {
                    Ok(g) => {
                        v["rule_gap"] = json!(g.holes);
                        v["rule_pending"] = json!(g.pending);
                    }
                    Err(e) => v["rule_gap"] = json!(format!("unknown: {e}")),
                }
            }
            users.insert(u.clone(), v);
        }
    }
    for (u, v) in users.iter_mut() {
        let mine = v["image_allocated"].as_u64().unwrap_or(0);
        v["others_hold"] = json!(held.saturating_sub(mine));
        let _ = u;
    }
    json!({"partition_size": psize, "partition_free": pfree, "reserve": r, "free_above_reserve": above,
           "band": band(psize), "min_free": settings().min_free, "open": users, "open_count": open.len(),
           "held_by_open_folders": held, "held_for_update": fl.held, "kept_from_folders": fl.kept(), "machine_level": if pfree < r { "below_reserve" } else { "ok" }})
}

/// Logs (service log and operations log) every change of level since the
/// last call.
fn levels() {
    let rep = report_on(partition_seen, false, None);
    let mut s = state();
    let mut changes = Vec::new();
    if let Some(open) = rep["open"].as_object() {
        for (u, v) in open {
            let l = match v["level"].as_str() {
                // Busy this pass: no level read, none logged.
                None => continue,
                Some("ok") => "ok",
                Some("notice") => "notice",
                Some("warning") => "warning",
                Some("urgent") => "urgent",
                _ => "full",
            };
            // Not for a folder forgotten since the report (review 3, F8).
            if s.open.contains_key(u) && s.levels.get(u) != Some(&l) {
                s.levels.insert(u.clone(), l);
                changes.push((u.clone(), l, v["usable"].clone()));
            }
        }
    }
    let m = if rep["machine_level"] == "ok" { "ok" } else { "below_reserve" };
    if s.levels.get("") != Some(&m) {
        s.levels.insert(String::new(), m);
        changes.push((String::new(), m, rep["partition_free"].clone()));
    }
    drop(s);
    for (u, l, v) in changes {
        rouge_peer::log!("space: {} is now {l} ({v} bytes)", if u.is_empty() { "the machine".to_string() } else { format!("{u:?}") });
        crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "space_level",
            "user": u, "level": l, "bytes": v}).to_string());
    }
}

/// The loop that keeps the rule as conditions change: every tick, the
/// partition's free space is compared with the reserve, and the open
/// folders are rebalanced when it moved by more than the band.
/// The space manager's loop. `again(user, adopt)` watches a folder of the
/// `rewatch` list again (`adopt`: with everything `adopt` checks), or says it no
/// longer needs to be (Ok(true): done or not to be done; Ok(false) or an error:
/// tried at the next tick).
pub fn start_loop(again: fn(&str, bool) -> Res<bool>, after: fn()) {
    let spawned = std::thread::Builder::new().name("space".into()).spawn(move || for n in 0u64.. {
        std::thread::park_timeout(settings().tick);
        watch_pending(again);
        // Resizers that were told to stop and have ended since are reaped.
        strays("");
        // About once a minute: has anything shared an open folder's image
        // (a snapshot of @homes, a reflink)? Then the rule no longer holds
        // for it; nothing the service can do makes it hold again while it
        // is open, so it is said loudly (spec 26 section 10).
        if n % (60_000 / settings().tick.as_millis().max(1) as u64).max(1) == 0 {
            shared_check();
        }
        let done = rebalance();
        if !done.is_empty() {
            rouge_peer::log!("space: rebalanced: {done:?}");
            crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "rebalance",
                "result": done}).to_string());
        }
        after();
    });
    if let Ok(t) = spawned {
        let _ = LOOP.set(t.thread().clone());
    }
}

static LOOP: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();

/// Have the loop's next pass now rather than at its tick: a sign-in does
/// not share out the space itself, and its person may write at once.
pub fn wake() {
    if let Some(t) = LOOP.get() {
        t.unpark();
    }
}

fn watch_pending(again: impl Fn(&str, bool) -> Res<bool>) {
    let pending = state().rewatch.clone();
    for (u, adopt) in pending {
        match again(&u, adopt) {
            Ok(true) => {
                state().rewatch.remove(&u);
            }
            Ok(false) => {}
            Err(e) => rouge_peer::log!("space: {u:?} not watched again yet: {e}"),
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod root;
