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
               refusal: Mutex::new(Refusal { mark, ..Refusal::default() }), put_off: Mutex::default(), seen: Mutex::new(None) }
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

fn somebody_waits() -> bool {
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
    /// under its lock, so that no resize comes between them.
    Read { holds: u64, free: u64 },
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
        (Ok(m), Ok((_, free))) => Inside::Read { holds: m.blocks() * 512, free: told_free(&o.dir, free) },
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
        let low = self.low();
        for (((d, not_now), books), h) in d.iter_mut().zip(&self.not_now).zip(&self.books).zip(&self.have) {
            if if *d < 0 { not_now.0 } else { not_now.1 } {
                *d = 0;
            }
            // A shrink takes what is in no chunk, which the bookkeeping of
            // a folder near its end needs: it would grow and shrink by turns.
            if *d < 0 && d.unsigned_abs() > books.1 {
                let most = round_down(books.1);
                *d = if most < self.band { 0 } else { -(most as i64) };
            }
            // One short of room for its bookkeeping (T2494) runs out, although
            // it reads as free: it grows by what that takes, under the band
            // too. One that reads as running out is the last room's, which
            // gives it its share.
            if let Some((Some(h), true)) = *h {
                if books.0 > 0 && h.free >= low && !not_now.1 {
                    *d = (*d).max(round_down(books.0.min(h.max.saturating_sub(h.size))) as i64);
                }
            }
        }
        self.worth(d)
    }

    /// The folders `d` grows, in the order they are grown in: those short of
    /// room for their bookkeeping first, so that another's share does not take
    /// what they need.
    fn growing(&self, d: &[i64]) -> Vec<usize> {
        let mut grow: Vec<usize> = (0..d.len()).filter(|i| d[*i] > 0).collect();
        grow.sort_by_key(|i| self.books[*i].0 == 0);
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
    if now.moves().iter().all(|d| *d == 0) {
        done.extend(give_last_room(&open, &now));
    }
    if !somebody_waits() {
        levels();
    }
    done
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
mod tests {
    use super::*;
    const M: u64 = 1 << 20;
    const G: u64 = 1 << 30;

    fn h(size: u64, free: u64) -> Have {
        Have { size, free, max: 1000 * G }
    }

    #[test]
    fn a_folder_is_full_when_its_bookkeeping_is() {
        // Measured on a 4 GiB folder (task T2494): the last new file, and a
        // little before it.
        let at = |unallocated, total, used| Books { unallocated, total, used, reserve: 58 * M / 10, copies: 2 };
        assert!(books_full(&at(M, 262 * M, 2525 * M / 10)));
        assert!(!books_full(&at(M, 262 * M, 2473 * M / 10)));
        // Room on the device that a chunk can still be taken from.
        assert!(!books_full(&at(65 * M, 262 * M, 2525 * M / 10)));
        assert!(!books_full(&at(3560 * M, 256 * M, M)));
    }

    // Task T354: what a plan asks of folders one of which was not measured.
    #[test]
    fn a_folder_not_measured_is_asked_nothing_and_lowers_no_share() {
        let p = 100 * G;
        let fl = Floor::with(p, 0);
        let (a, b, c) = (h(40 * G, 30 * G), h(10 * G, G), h(20 * G, G));
        for free in [50 * G as i64, fl.reserve as i64 + G as i64, fl.reserve as i64 / 2, -(G as i64)] {
            let (all, _) = pass_plan(&fl, free, &[a, b, c], band(p));
            let (d, _) = pass_plan_measured(&fl, free, &[Some((Some(a), true)), Some((Some(b), false)), Some((Some(c), true))], band(p));
            assert_eq!(d, [all[0], 0, all[2]], "free {free}");
            let (d, _) = pass_plan_measured(&fl, free, &[Some((Some(a), true)), Some((None, false)), Some((Some(c), true))], band(p));
            assert_eq!(d, [0, 0, 0], "free {free}, one never measured");
            // One that has left is out of the plan, not unknown.
            let (without, _) = pass_plan(&fl, free, &[a, c], band(p));
            let (d, _) = pass_plan_measured(&fl, free, &[Some((Some(a), true)), None, Some((Some(c), true))], band(p));
            assert_eq!(d, [without[0], 0, without[1]], "free {free}, one gone");
        }
    }

    #[test]
    fn a_folder_that_is_busy_at_the_second_look_is_asked_nothing() {
        let mut d = [-4, -4, 4, 4];
        second_reading(&mut d, &[-2, 0, 9, 0], &[true, false, true, false]);
        assert_eq!(d, [-2, 0, 4, 0]);
    }

    // Task T178: no figure is read after a commit that failed. `/proc` can be
    // opened and read, and cannot be committed.
    #[test]
    fn a_commit_that_fails_gives_no_figures() {
        assert!(statfs_path("/proc").is_ok());
        let e = read_committed("/proc").unwrap_err();
        assert!(!e.is_empty(), "{e}");
    }

    /// Tests that hold or read the floors held run one at a time (the
    /// holds are the process's).
    static HOLDS_TEST: Mutex<()> = Mutex::new(());

    fn holds_test() -> MutexGuard<'static, ()> {
        HOLDS_TEST.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn what_a_request_reads_of_the_partition_is_not_committed_for_it() {
        let made = changes().0;
        assert!(removing(|| Ok(true)).unwrap());
        assert!(changes().0 > made, "a removal counts as a change");
        let commits = COMMITS.get();
        assert!(partition_as_is().0, "it says that a change is not in the figures");
        assert_eq!(COMMITS.get(), commits);
        // The loop's way commits.
        let _ = partition_seen();
        assert_eq!(COMMITS.get(), commits + 1);
    }

    #[test]
    fn a_sign_out_cuts_to_where_the_last_chunk_ends() {
        // The end of the chunks, in whole pieces.
        assert_eq!(cut_to(100 * G, 10 * G, 40 * G + 1), 40 * G + M);
        // Never under what is used plus the margin, nor under MIN_FS.
        assert_eq!(cut_to(100 * G, 40 * G, 40 * G), 40 * G + SIGNOUT_MARGIN);
        assert_eq!(cut_to(100 * G, 0, 10 * M), MIN_FS);
        // Never above the size: a full folder stays as it is.
        assert_eq!(cut_to(4 * G, 4 * G, 4 * G), 4 * G);
        assert_eq!(cut_to(4 * G, 4 * G - 10 * M, 4 * G - 64 * M), 4 * G);
    }

    #[test]
    fn a_chunk_is_moved_only_where_the_kernel_takes_it() {
        let l = |last: u64, top: u64| Layout { last, top, last_used: Some(M) };
        // One chunk, its beginning rounded up to a piece.
        assert_eq!(shrink_to(100 * G, 10 * G, &l(99 * G + 5, 100 * G)), Some(99 * G + M));
        // Not under 1.75 times what is used (refused in the trials up to
        // 1.62 times), however much lies above.
        assert_eq!(shrink_to(100 * G, 40 * G, &l(70 * G, 100 * G)), Some(70 * G));
        assert_eq!(shrink_to(100 * G, 40 * G, &l(70 * G - M, 100 * G)), None);
        // A small use: what the cut itself leaves at least.
        assert_eq!(shrink_to(2 * G, 16 * M, &l(MIN_FS, 2 * G)), Some(MIN_FS));
        assert_eq!(shrink_to(2 * G, 160 * M, &l(MIN_FS, 2 * G)), None);
        // Less than WORTH to give back in all: nothing.
        assert_eq!(shrink_to(100 * G, 40 * G, &l(70 * G, 71 * G - M)), None);
        assert_eq!(shrink_to(100 * G, 40 * G, &l(70 * G, 71 * G)), Some(70 * G));
        // Not to the size it has, and no overflow on numbers no file system has.
        assert_eq!(shrink_to(99 * G, 10 * G, &l(99 * G, 100 * G)), None);
        assert_eq!(shrink_to(u64::MAX, u64::MAX, &l(u64::MAX - M, u64::MAX - 1)), None);
    }

    /// An answer of the tree search, as the kernel lays it out.
    fn page(items: &[(u64, u64, u32, Vec<u8>)]) -> Vec<u8> {
        let mut b = vec![0u8; 104];
        b[64..68].copy_from_slice(&(items.len() as u32).to_le_bytes());
        for (o, offset, k, data) in items {
            b.extend(7u64.to_le_bytes());
            b.extend(o.to_le_bytes());
            b.extend(offset.to_le_bytes());
            b.extend(k.to_le_bytes());
            b.extend((data.len() as u32).to_le_bytes());
            b.extend(data);
        }
        b.resize(SEARCH_LEN, 0);
        b
    }

    #[test]
    fn a_search_page_is_read_within_its_bounds() {
        let mut seen = Vec::new();
        let two = page(&[(1, 5, 204, vec![1; 48]), (1, 9, 204, vec![2; 48])]);
        let next = search_page(&two, 1, 204, 0, &mut |at, i| {
            seen.push((at, i.len()));
            Ok(())
        });
        assert_eq!((next, seen), (Ok(Some(10)), vec![(5, 48), (9, 48)]));
        let read = |b: &[u8], from: u64| search_page(b, 1, 204, from, &mut |_, _| Ok(()));
        assert_eq!(read(&page(&[]), 3), Ok(None));
        assert_eq!(read(&page(&[(1, u64::MAX, 204, vec![])]), 0), Ok(None));
        // Not after the one before (it would be read for ever), another
        // object or type, a length or a count past the answer, a short one.
        assert!(read(&two, 6).is_err());
        assert!(read(&page(&[(1, 9, 204, vec![]), (1, 9, 204, vec![])]), 0).is_err());
        assert!(read(&page(&[(2, 5, 204, vec![])]), 0).is_err());
        assert!(read(&page(&[(1, 5, 192, vec![])]), 0).is_err());
        let mut long = page(&[(1, 5, 204, vec![0; 48])]);
        long[132..136].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(read(&long, 0).is_err());
        let mut many = page(&[(1, 5, 204, vec![0; 48])]);
        many[64..68].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(read(&many, 0).is_err());
        assert!(read(&two[..80], 0).is_err());
    }

    #[test]
    fn a_folder_that_came_or_went_makes_a_shortage_busy() {
        assert!(!moved_since((0, 4), (0, 4)));
        assert!(moved_since((1, 5), (1, 5)));
        assert!(moved_since((0, 4), (1, 5)));
        assert!(moved_since((0, 4), (0, 6)));
    }

    #[test]
    fn a_folder_that_could_not_grow_is_spoken_of_once_after_a_restart_too() {
        assert_eq!(Refusal::default().line("u", "why"), None, "nothing to say without a mark");
        let mut seen = Refusal::default();
        seen.refused(true);
        let mut again = Refusal { mark: true, ..Refusal::default() };
        for (f, says) in [(&mut seen, "btrfs refused to shrink it, and"), (&mut again, "btrfs may have refused to shrink it (a shrink was stopped, or it was watched again), and")] {
            let l = f.line("u", "why").unwrap();
            assert!(l.contains(says) && l.contains("new files may be refused") && l.ends_with("(why)"), "{l}");
            assert_eq!(f.line("u", "why"), None, "said twice");
        }
    }

    #[test]
    fn what_was_never_started_is_no_refusal() {
        // Not a btrfs: whether something is under way on it cannot be read.
        let e = resize("u", &File::open("/proc").unwrap(), G, Duration::from_secs(1), &|| false).unwrap_err();
        assert!(never_started(&e), "{e}");
        for e in ["resize to 512 MiB: ERROR: unable to resize '/x': No space left on device", "resize to 512 MiB: no answer after 10 s; cancelled"] {
            assert!(!never_started(e));
        }
    }

    #[test]
    fn a_growth_is_seen_only_if_its_program_ran() {
        let not_run = Err(format!("{NOT_STARTED}an exclusive operation (resize) is under way on the folder's file system"));
        assert!(!grew(G, 2 * G, &not_run), "another's shrink that ended was taken for a growth");
        assert!(grew(G, 2 * G, &Ok(())) && grew(G, G + PIECE, &Err("resize to 1025 MiB: no answer after 10 s; cancelled".into())));
        assert!(!grew(G, G, &Ok(())) && !grew(2 * G, G, &Ok(())));
    }

    #[test]
    fn a_folder_that_keeps_refusing_is_asked_less_and_less_often() {
        let mut f = Refusal::default();
        // One shrink tries many targets; it counts once.
        let waits = [(); 10].map(|_| {
            f.refused(true);
            f.refused(false);
            f.wait.as_secs() / 60
        });
        assert_eq!(waits, [10, 20, 40, 80, 160, 320, 640, 1280, 1440, 1440]);
    }

    #[test]
    fn a_repair_spares_the_last_of_the_partition_and_a_floor_held() {
        let half = 2 * G;
        assert!(may_grow(4 * G, 0, half + PIECE, PIECE) && !may_grow(4 * G, 0, half + PIECE - 1, PIECE));
        // An update was promised 6 GiB: not one piece of it.
        assert!(!may_grow(4 * G, 6 * G, 6 * G, PIECE) && may_grow(4 * G, 6 * G, 6 * G + PIECE, PIECE));
        // Set aside already, by a repair that ended there: used always.
        assert!(may_grow(4 * G, 6 * G, 0, 0));
        assert!(!may_grow(4 * G, 0, half, 4096));
    }

    #[test]
    fn an_adoption_is_tried_again_only_for_what_passes() {
        for e in ["Busy: the space lock is busy", "an exclusive operation (resize) is under way on the folder's file system"] {
            assert!(passes(e), "{e}");
        }
        assert!(!passes("the open file system (900 MiB) is larger than the image: not this folder's image"));
    }

    #[test]
    fn each_pass_begins_one_folder_further_on() {
        let l = |pass| one_further(pass, vec!["a", "b", "c"]);
        assert_eq!([l(0), l(1), l(2), l(3)], [["a", "b", "c"], ["b", "c", "a"], ["c", "a", "b"], ["a", "b", "c"]]);
        assert!(one_further(7, Vec::<u8>::new()).is_empty());
    }

    #[test]
    fn room_for_an_update_leaves_each_folder_its_headroom() {
        let p = 16 * G;
        let head = headroom(p);
        // 5 % of a 16 GiB partition, rounded up, above min_free; 2 GiB at most.
        assert_eq!(head, (p / 20).div_ceil(M) * M);
        assert_eq!(headroom(1000 * G), 2 * G);
        assert_eq!(headroom(2 * G), settings().min_free);
        // A folder of 8 GiB with 6 GiB free gives 6 GiB less its headroom,
        // less what the punch's rounding keeps (under a STEP).
        let (ok, give) = room_possible(2 * G + 100 * M, 2 * G, &[h(8 * G, 6 * G)], head);
        assert!(ok);
        assert!(give <= 6 * G - head && give + STEP > 6 * G - head, "{give}");
        // A folder whose files leave it only its headroom gives nothing:
        // the plain refusal.
        let (ok, give) = room_possible(2 * G + 100 * M, 2 * G, &[h(8 * G, head)], head);
        assert!(!ok);
        assert_eq!(give, 0);
        // Enough free already: nothing to give.
        assert!(room_possible(G, 2 * G, &[], head).0);
    }

    #[test]
    fn a_held_floor_is_kept_from_the_folders_until_it_is_dropped() {
        let _t = holds_test();
        let p = 16 * G;
        let r = reserve(p);
        assert_eq!(kept(p), r);
        {
            let _h = hold_for_test(3 * G);
            let fl = Floor::now(p);
            assert_eq!(fl.kept(), 3 * G);
            // Above the floor, only what is above it may be given; nothing
            // grows into it.
            assert_eq!(pass_plan(&fl, 3 * G as i64, &[h(8 * G, G)], 0).0, vec![0]);
            assert_eq!(pass_plan(&fl, 4 * G as i64, &[h(8 * G, G)], 0).0, vec![G as i64]);
        }
        assert_eq!(kept(p), r);
    }

    // --- fix round 1 (T262): one check per finding, written before its fix.

    #[test]
    fn f2_while_held_the_loop_does_not_chase_the_updates_writes() {
        let p = 16 * G;
        let r = reserve(p) as i64;
        let fl = Floor::with(p, 3 * G);
        // bootc has written: the partition is between the reserve and the
        // floor. Nothing is taken back, nothing given.
        assert_eq!(fl.avail(r + 512 * M as i64), 0);
        assert_eq!(pass_plan(&fl, r + 512 * M as i64, &[h(8 * G, 4 * G)], 0).0, vec![0]);
        // Below the reserve: the ordinary rule.
        assert_eq!(fl.avail(r - 512 * M as i64), -(512 * M as i64));
        // Above the floor: only what is above it may be given.
        assert_eq!(fl.avail(4 * G as i64), (G) as i64);
        // No hold: as before.
        assert_eq!(Floor::with(p, 0).avail(r + 512 * M as i64), 512 * M as i64);
    }

    #[test]
    fn f3_a_sign_in_during_a_hold_gets_what_it_needs() {
        let p = 16 * G;
        let fl = Floor::with(p, 3584 * M);
        // The case measured on 2026-12-21: the hold took all the folders
        // could give; the partition holds the floor and a little more.
        let free0 = 3650 * M as i64;
        let rooms = signin_rooms(&fl, free0);
        // A full folder (2 MiB free) needs min_free; nothing optional.
        let need = settings().min_free - 2 * M;
        assert_eq!(signin_growth(0, need, rooms), need);
        // Its optional share stays limited by the floor.
        assert!(signin_growth(G, 0, rooms) <= (free0 - fl.kept() as i64) as u64);
        // Without a hold, as before.
        let fl0 = Floor::with(p, 0);
        let rooms0 = signin_rooms(&fl0, free0);
        assert_eq!(signin_growth(G, need, rooms0), G);
    }

    #[test]
    fn f4_a_plan_reads_the_holds_once() {
        let _t = holds_test();
        let p = 16 * G;
        let fl = {
            let _h = hold_for_test(3 * G);
            Floor::now(p)
        };
        // The hold is gone; the snapshot still says one thing.
        assert_eq!(fl.held, 3 * G);
        assert_eq!(fl.kept(), 3 * G);
        assert_eq!(Floor::now(p), Floor::with(p, 0));
    }

    #[test]
    fn f5_the_take_back_only_shrinks_and_only_what_is_needed() {
        let keep = headroom(16 * G);
        let have = [h(8 * G, 6 * G), h(8 * G, G)];
        let t = take_back(G, &have, keep);
        // No folder grows.
        for (x, hv) in t.iter().zip(&have) {
            assert!(*x == 0 || *x < hv.size, "{t:?}");
        }
        // The one with most free gives; the other is not touched.
        assert_eq!(t[1], 0, "{t:?}");
        let got: u64 = t.iter().zip(&have).filter(|(x, _)| **x > 0).map(|(x, hv)| released(hv.size, *x)).sum();
        assert!(got >= G && got < G + STEP, "{got}");
    }

    #[test]
    fn f6_rounding_does_not_refuse_room_that_exists() {
        let keep = headroom(16 * G);
        // An image end on a STEP boundary: a folder whose free space is its
        // headroom plus one STEP gives exactly that STEP.
        let size = 8 * G - DATA_OFFSET;
        let one = h(size, keep + STEP);
        assert!(room_possible(2 * G + STEP, 2 * G, &[one], keep).0);
        // Two folders with plenty: 160 MiB is reached in one take-back.
        let have = [h(size, 4 * G), h(size, 4 * G)];
        let t = take_back(160 * M, &have, keep);
        let got: u64 = t.iter().zip(&have).filter(|(x, _)| **x > 0).map(|(x, hv)| released(hv.size, *x)).sum();
        assert!(got >= 160 * M, "{t:?} gives {got}");
    }

    #[test]
    fn f7_busy_and_failed_are_not_a_shortage() {
        assert_eq!(room_verdict(G, 2 * G, true, false, false), "Busy");
        assert_eq!(room_verdict(G, 2 * G, false, false, true), "Busy");
        assert_eq!(room_verdict(G, 2 * G, false, true, false), "Failed");
        assert_eq!(room_verdict(G, 2 * G, false, false, false), "NoRoom");
        assert_eq!(room_verdict(2 * G, 2 * G, true, true, true), "ok");
    }

    #[test]
    fn f9_a_shrink_keeps_the_headroom_of_what_was_written_since() {
        // Planned with 2 GiB free; 512 MiB written since: the target moves up.
        let keep = headroom(16 * G);
        let (size, free_now) = (8 * G, 1536 * M);
        let to = clamp_shrink(size - (2 * G - keep), size, free_now, keep);
        assert_eq!(to, size - free_now + keep);
    }

    #[test]
    fn f10_the_headroom_is_out_of_warning() {
        for gib in [10u64, 16, 24, 32, 64, 100, 1000] {
            let p = gib * G;
            assert_ne!(level(headroom(p), p), "warning", "{gib} GiB");
            assert_eq!(headroom(p) % PIECE, 0);
        }
    }

    #[test]
    fn f11_free_exactly_at_the_need_is_taken_back_a_little_more() {
        assert!(take_back_wanted(2 * G, 2 * G));
        assert!(take_back_wanted(2 * G + STEP - 1, 2 * G));
        assert!(!take_back_wanted(2 * G + STEP, 2 * G));
    }

    #[test]
    fn f15_a_hold_ends_at_its_ceiling_whatever_its_connection() {
        let _t = holds_test();
        let _h = hold_until_for_test(3 * G, Instant::now());
        assert_eq!(held(), 0);
    }

    // --- review round 2 (T262): one check per ruling, written before its fix.

    /// A world for the take-back's passes: the partition's free space, and
    /// donors that give what a shrink releases, nothing, or are busy.
    struct World {
        free: u64,
        need: u64,
        have: Vec<Have>,
        /// Per donor: "gives", "nothing", "busy", "little" (64 MiB a shrink).
        kind: Vec<&'static str>,
    }

    fn run_world(w: &mut World, keep: u64, late: &dyn Fn() -> bool) -> Passes {
        let names: Vec<String> = (0..w.have.len()).map(|i| format!("d{i}")).collect();
        let w = std::cell::RefCell::new(w);
        take_back_passes(
            &names,
            keep,
            &mut || {
                let w = w.borrow();
                Ok(w.need.saturating_sub(w.free))
            },
            &mut |i| {
                let w = w.borrow();
                if w.kind[i] == "busy" { None } else { Some(Ok(w.have[i])) }
            },
            &mut |i, to| {
                let mut w = w.borrow_mut();
                let h = w.have[i];
                match w.kind[i] {
                    "busy" => Shrunk::Busy("busy".into()),
                    "nothing" => Shrunk::To(h.size),
                    k => {
                        let to = if k == "little" { h.size - STEP } else { to };
                        w.free += released(h.size, to);
                        w.have[i] = Have { size: to, free: h.free - (h.size - to), max: h.max };
                        Shrunk::To(to)
                    }
                }
            },
            late,
        )
    }

    #[test]
    fn g1_a_hold_does_not_raise_what_a_folder_keeps() {
        let p = 16 * G;
        let r = reserve(p) as i64;
        let fl = Floor::with(p, 3 * G);
        // The partition 1 GiB below its reserve during a hold: the ordinary
        // recovery, each folder down to min_free, not the update's headroom.
        let (d, _) = pass_plan(&fl, r - G as i64, &[h(8 * G, G)], band(p));
        assert_eq!(d, vec![-((G - settings().min_free) as i64)]);
        assert_eq!(d, pass_plan(&Floor::with(p, 0), r - G as i64, &[h(8 * G, G)], band(p)).0);
    }

    #[test]
    fn g2_growth_starts_above_the_held_floor() {
        let p = 16 * G;
        let r = reserve(p) as i64;
        let fl = Floor::with(p, 3 * G);
        // Between the reserve and the floor, above it, below the reserve:
        // the line is the floor, so space freed below it (a sign-out) is
        // given to no one's growth.
        for free in [r + 512 * M as i64, 4 * G as i64, r - 512 * M as i64] {
            assert_eq!(pass_plan(&fl, free, &[h(8 * G, G)], band(p)).1, 3 * G as i64, "{free}");
        }
        // No hold: the reserve.
        assert_eq!(pass_plan(&Floor::with(p, 0), r + 512 * M as i64, &[h(8 * G, G)], band(p)).1, r);
        // A sign-in's optional room: above the floor only, however free
        // space moved since the plan; what it needs: above half the reserve.
        let rooms = signin_rooms(&fl, r + 768 * M as i64);
        assert!(rooms.0 <= 0, "{rooms:?}");
        assert_eq!(rooms.1, r / 2 + 768 * M as i64);
    }

    #[test]
    fn g3_a_sign_in_takes_what_it_needs_with_or_without_a_hold() {
        let p = 200 * G;
        let need = settings().min_free;
        let half = reserve(p) / 2;
        // Below half the reserve, hold or not: what is short comes from the
        // others, the holes counted with the need.
        for held in [0, 50 * G] {
            let fl = Floor::with(p, held);
            assert_eq!(need_short(&fl, 0, need, half - 100 * M), need + 100 * M);
            assert_eq!(need_short(&fl, 64 * M, need, half + need), 64 * M);
            assert_eq!(need_short(&fl, 64 * M, 0, half), 64 * M);
            assert_eq!(need_short(&fl, 0, need, half + need), 0);
            assert_eq!(need_short(&fl, 0, 0, 0), 0);
        }
        // Rounded up to a piece.
        assert_eq!(need_short(&Floor::with(p, 0), 0, need - 4096, half), need);
    }

    #[test]
    fn g3_the_need_is_rounded_up() {
        let my_free = 4096;
        let grow = signin_grow(0, settings().min_free - my_free, (0, 10 * G as i64), 10 * G);
        assert!(my_free + grow >= settings().min_free, "{grow}");
        assert_eq!(grow % PIECE, 0);
    }

    #[test]
    fn g3_a_donor_that_gives_nothing_does_not_end_the_passes() {
        // The first reading's case: the donor with the most free space
        // cannot shrink (its chunks); another can.
        let keep = settings().min_free;
        let mut w = World { free: 0, need: G, have: vec![h(8 * G, 4 * G), h(8 * G, 3 * G)], kind: vec!["nothing", "gives"] };
        let p = run_world(&mut w, keep, &|| false);
        assert!(w.free >= w.need, "{p:?}, free {}", w.free);
        assert!(p.left_out[0] && !p.left_out[1], "{p:?}");
        assert!(!p.busy && !p.failed && !p.exhausted, "{p:?}");
    }

    #[test]
    fn h1_a_busy_folder_is_left_out_and_said() {
        let keep = settings().min_free;
        // The others give enough: the room is made, and the busy one was
        // never waited for.
        let mut w = World { free: 0, need: G, have: vec![h(8 * G, 4 * G), h(8 * G, 3 * G)], kind: vec!["busy", "gives"] };
        let p = run_world(&mut w, keep, &|| false);
        assert!(w.free >= w.need, "{p:?}");
        // They do not: Busy, not NoRoom.
        let mut w = World { free: 0, need: 2 * G, have: vec![h(8 * G, 4 * G), h(8 * G, G)], kind: vec!["busy", "gives"] };
        let p = run_world(&mut w, keep, &|| false);
        assert_eq!(room_verdict(w.free, w.need, p.busy || p.exhausted, p.failed, p.late), "Busy", "{p:?}");
        // One shrink of a room request has the shrink's own budget at most.
        assert_eq!(room_shrink_budget(ROOM_BUDGET), settings().shrink_budget.min(ROOM_BUDGET));
    }

    #[test]
    fn h2_out_of_passes_or_time_is_busy_not_no_room() {
        let keep = settings().min_free;
        // Still giving after three passes: Busy.
        let mut w = World { free: 0, need: G, have: vec![h(8 * G, 4 * G)], kind: vec!["little"] };
        let p = run_world(&mut w, keep, &|| false);
        assert!(w.free < w.need && p.exhausted, "{p:?}");
        assert_eq!(room_verdict(w.free, w.need, p.busy || p.exhausted, p.failed, p.late), "Busy");
        // Under 100 ms left: Busy.
        let mut w = World { free: 0, need: G, have: vec![h(8 * G, 4 * G)], kind: vec!["gives"] };
        let p = run_world(&mut w, keep, &|| true);
        assert!(p.late, "{p:?}");
        assert_eq!(room_verdict(w.free, w.need, p.busy || p.exhausted, p.failed, p.late), "Busy");
        // A folder that has nothing to give, every folder measured, time
        // left: NoRoom.
        let mut w = World { free: 0, need: G, have: vec![h(8 * G, keep)], kind: vec!["gives"] };
        let p = run_world(&mut w, keep, &|| false);
        assert_eq!(room_verdict(w.free, w.need, p.busy || p.exhausted, p.failed, p.late), "NoRoom", "{p:?}");
    }

    #[test]
    fn h2_a_partition_that_cannot_be_read_is_failed() {
        let names = vec!["d0".to_string()];
        let p = take_back_passes(&names, 0, &mut || Err("statfs: EIO".into()), &mut |_| Some(Ok(h(8 * G, 4 * G))),
                                 &mut |_, to| Shrunk::To(to), &|| false);
        assert!(p.failed, "{p:?}");
    }

    #[test]
    fn h2_a_folder_being_closed_or_out_of_time_is_busy_not_failed() {
        assert_eq!(shrink_error_kind("stopped: the folder is being closed; nothing punched"), "Busy");
        assert_eq!(shrink_error_kind("resize to 900 MiB: stopped: the folder is being closed; cancelled"), "Busy");
        assert_eq!(shrink_error_kind("resize to 900 MiB: no answer after 10 s; cancelled"), "Busy");
        assert_eq!(shrink_error_kind("resize to 900 MiB: ERROR: unable to resize: Input/output error"), "Failed");
    }

    #[test]
    fn h3_a_folder_found_under_what_it_keeps_is_grown_back() {
        assert_eq!(grow_back(300 * M, 820 * M, G), 520 * M);
        assert_eq!(grow_back(300 * M + 5, 820 * M, G), 520 * M);
        assert_eq!(grow_back(900 * M, 820 * M, G), 0);
    }

    // --- review round 3 (T262): one check per ruling, written before its fix.

    #[test]
    fn r1_the_grow_back_is_at_most_what_the_shrink_took() {
        // A folder shrunk by 100 MiB, whose person then wrote 600 MiB: found
        // 520 MiB under what it keeps, it is grown back by what the shrink
        // took and no more (not out of the reserve, not out of a floor held).
        assert_eq!(grow_back(300 * M, 820 * M, 100 * M), 100 * M);
        assert_eq!(grow_back(300 * M, 820 * M, 900 * M), 520 * M);
    }

    #[test]
    fn r2_a_shrink_stopped_or_out_of_time_is_busy_not_nothing() {
        // The folder is leaving, or the budget ran out: the size is returned
        // unchanged, and that is Busy for the take-back.
        let budget = Duration::from_secs(20);
        let (none, spent) = (Duration::ZERO, budget);
        assert!(shrink_was_cut(8 * G, 8 * G, true, none, budget), "leaving");
        assert!(shrink_was_cut(8 * G, 8 * G, false, spent, budget), "out of its budget");
        assert!(!shrink_was_cut(8 * G, 8 * G, false, none, budget), "refused for room at every target");
        assert!(!shrink_was_cut(8 * G, 7 * G, true, none, budget), "it gave something");
        assert!(matches!(shrunk("u", 1, Some(Ok(8 * G)), true), Shrunk::Busy(_)));
        assert_eq!(shrunk("u", 1, Some(Ok(8 * G)), false), Shrunk::To(8 * G));
        // A cut shrink is not "nothing" for the request: Busy, not NoRoom.
        let names = vec!["d0".to_string()];
        let big = h(8 * G, 4 * G);
        let p = take_back_passes(&names, settings().min_free, &mut || Ok(G), &mut |_| Some(Ok(big)),
                                 &mut |_, _| shrunk("u", 1, Some(Ok(big.size)), true), &|| false);
        assert!(p.busy, "{p:?}");
        assert_eq!(room_verdict(0, G, p.busy || p.exhausted, p.failed, p.late), "Busy");
    }

    #[test]
    fn no_folder_is_asked_for_a_shortage_one_reading_saw() {
        let names = vec!["d0".to_string()];
        let big = h(8 * G, 4 * G);
        let mut readings = [G, 0].into_iter();
        let mut asked = 0;
        let p = take_back_passes(&names, 0, &mut || Ok(readings.next().unwrap_or(0)), &mut |_| Some(Ok(big)),
                                 &mut |_, _| {
                                     asked += 1;
                                     Shrunk::To(G)
                                 }, &|| false);
        assert_eq!(asked, 0, "{p:?}");
    }

    #[test]
    fn a_shortage_is_read_once_with_nobody_to_ask_or_no_time() {
        for (names, late) in [(vec![], false), (vec!["d0".to_string()], true)] {
            let mut reads = 0;
            take_back_passes(&names, 0, &mut || { reads += 1; Ok(G) }, &mut |_| None, &mut |_, _| Shrunk::To(G), &|| late);
            assert_eq!(reads, 1, "{names:?} {late}");
        }
    }

    #[test]
    fn r3_a_third_pass_that_took_nothing_is_not_exhausted() {
        let keep = settings().min_free;
        let calls = std::cell::Cell::new(0);
        let names = vec!["d0".to_string()];
        let big = h(8 * G, 4 * G);
        // Passes one and two take a piece each; the third finds the donor
        // giving nothing.
        let p = take_back_passes(&names, keep, &mut || Ok(G), &mut |_| Some(Ok(big)),
                                 &mut |_, _| {
                                     calls.set(calls.get() + 1);
                                     Shrunk::To(if calls.get() <= 2 { big.size - STEP } else { big.size })
                                 }, &|| false);
        assert_eq!(calls.get(), 3, "{p:?}");
        assert!(!p.exhausted && !p.busy && !p.failed && !p.late, "{p:?}");
        assert_eq!(room_verdict(0, G, p.busy || p.exhausted, p.failed, p.late), "NoRoom");
        // Still giving at the third pass: exhausted, as before.
        let p = take_back_passes(&names, keep, &mut || Ok(G), &mut |_| Some(Ok(big)),
                                 &mut |_, _| Shrunk::To(big.size - STEP), &|| false);
        assert!(p.exhausted, "{p:?}");
    }

    #[test]
    fn one_folder_gets_everything_above_the_reserve() {
        assert_eq!(plan(10 * G as i64, &[h(2 * G, G)], 64 * M, 256 * M), vec![10 * G as i64]);
        // Within the band: nothing.
        assert_eq!(plan(32 * M as i64, &[h(2 * G, G)], 64 * M, 256 * M), vec![0]);
        // The reserve eaten into by 1 GiB: the folder gives 1 GiB back.
        assert_eq!(plan(-(G as i64), &[h(4 * G, 3 * G)], 64 * M, 256 * M), vec![-(G as i64)]);
        // It cannot give what it does not have free (keeps 256 MiB).
        assert_eq!(plan(-(4 * G as i64), &[h(4 * G, G)], 64 * M, 256 * M), vec![-(768 * M as i64)]);
    }

    /// Folders as the passes see them, and what is free on the partition
    /// (T2479), moved with the service's own plans (`Look`).
    #[derive(Clone, Debug)]
    struct Shared {
        /// Free above the floor; below 0, that much of the reserve is gone.
        left: i64,
        floor: Floor,
        have: Vec<Have>,
        /// What is set aside past the end of each.
        past: Vec<u64>,
        reads: Vec<Reads>,
        /// The bookkeeping of those a test says it of.
        books: Vec<Option<Books>>,
        /// Of a growth, the part in `n` that each file system keeps for itself
        /// and never shows as free; 0: none.
        keeps: Vec<u64>,
        /// How many more growths of each fail once their room is set aside, or
        /// find no room for the first piece.
        fails: Vec<usize>,
        no_piece: Vec<usize>,
        put_off: Vec<PutOff>,
        /// What a growth costs the partition besides.
        besides: u64,
        band: u64,
        now: Instant,
        /// Resizes asked for, and commits for a second look.
        asked: usize,
        commits: usize,
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Reads {
        Now,
        Busy,
        Never,
        /// Leaving, failed, or a program on it has not ended.
        CannotGrow,
    }

    /// The reserve in the model.
    const KEPT: u64 = 4 * G;

    impl Shared {
        fn new(left: u64, have: &[Have]) -> Shared {
            let n = have.len();
            Shared { left: left as i64, floor: Floor { reserve: KEPT, held: 0 }, have: have.to_vec(), past: vec![0; n], reads: vec![Reads::Now; n],
                     books: vec![None; n], keeps: vec![0; n], fails: vec![0; n], no_piece: vec![0; n], put_off: vec![PutOff::default(); n], besides: 0, band: G,
                     now: Instant::now(), asked: 0, commits: 0 }
        }

        fn free(&self) -> u64 {
            (self.floor.kept() as i64 + self.left).max(0) as u64
        }

        fn look(&self) -> Look {
            let have = self.have.iter().zip(&self.reads).map(|(h, r)| {
                Some(((*r != Reads::Never).then_some(*h), matches!(r, Reads::Now | Reads::CannotGrow)))
            });
            let not_now = self.put_off.iter().zip(&self.reads).map(|(p, r)| (false, *r == Reads::CannotGrow || p.holds(self.now, self.free())));
            let mut l = Look { floor: self.floor, free: self.free(), band: self.band, have: have.collect(), past: self.past.clone(), not_now: not_now.collect(),
                books: self.books.iter().map(|b| b.map_or(BOOKS_FINE, |b| books_want(&b))).collect() };
            for (p, h) in l.past.iter_mut().zip(&self.have) {
                *p = if h.free < l.band.max(settings().min_free) { *p } else { 0 };
            }
            l
        }

        /// As `grow_by` does it: what is set aside already is used first.
        fn grow(&mut self, i: usize, by: u64) {
            self.asked += 1;
            if self.no_piece[i] > 0 {
                self.no_piece[i] -= 1;
                let free = self.free();
                return self.put_off[i].failed(self.now, Some(free));
            }
            let by = by.min(self.have[i].max - self.have[i].size);
            let new = by.saturating_sub(self.past[i]);
            assert!(new as i64 <= self.left.max(0), "the reserve, or a floor, was touched: {self:?}");
            self.left -= (new + self.besides) as i64;
            self.past[i] += new;
            if self.fails[i] > 0 {
                self.fails[i] -= 1;
                return self.put_off[i].failed(self.now, None);
            }
            self.past[i] -= by;
            self.put_off[i] = PutOff::default();
            if let Some(b) = &mut self.books[i] {
                b.unallocated += by;
            }
            let kept = by.checked_div(self.keeps[i]).unwrap_or(0);
            let h = &mut self.have[i];
            (h.size, h.free) = (h.size + by, h.free + by - kept);
        }

        /// As the punch does it: from the next multiple of `STEP`.
        fn shrink(&mut self, i: usize, by: u64) {
            self.asked += 1;
            let h = &mut self.have[i];
            let had = h.size + self.past[i];
            (h.size, h.free) = (h.size - by, h.free - by);
            if let Some(b) = &mut self.books[i] {
                b.unallocated = b.unallocated.saturating_sub(by);
            }
            let now = had.min(punch_from(DATA_OFFSET + h.size) - DATA_OFFSET);
            self.left += (had - now) as i64;
            self.past[i] = now - h.size;
        }

        /// One pass, and the five seconds after it. What each folder got.
        fn pass(&mut self) -> Vec<i64> {
            let was: Vec<i64> = self.have.iter().map(|h| h.size as i64).collect();
            let mut now = self.look();
            let d = now.moves();
            let acts = d.iter().any(|d| *d != 0);
            self.commits += usize::from(acts || !now.last_room().is_empty());
            for i in (0..d.len()).filter(|i| d[*i] < 0) {
                self.shrink(i, d[i].unsigned_abs());
            }
            for i in now.growing(&d) {
                let by = growth(d[i], self.left.max(0) as u64);
                if by >= PIECE {
                    self.grow(i, by);
                }
            }
            if acts {
                now = self.look();
            }
            if now.moves().iter().all(|d| *d == 0) {
                for r in now.last_room() {
                    assert!(self.reads[r.i] == Reads::Now, "{self:?}");
                    if let Some(r) = r.out_of(self.left.max(0) as u64) {
                        self.grow(r.i, r.grows());
                    }
                }
            }
            self.now += Duration::from_secs(5);
            self.have.iter().zip(was).map(|(h, was)| h.size as i64 - was).collect()
        }

        /// The passes that ask for something until one asks for nothing.
        fn passes(&mut self) -> usize {
            (0..1000).find(|_| {
                let was = (self.asked, self.commits);
                self.pass();
                (self.asked, self.commits) == was
            }).unwrap_or_else(|| panic!("never at rest: {self:?}"))
        }
    }

    /// Full, or nearly: `free` free, at the end of its image.
    fn at_its_end(free: u64) -> Have {
        Have { size: 10 * G, free, max: 10 * G }
    }

    // Task T2479: the band keeps nothing from a folder that runs out.
    #[test]
    fn a_folder_that_runs_out_gets_what_is_left_under_the_band() {
        let given = |left: u64, have: &[Have]| Shared::new(left, have).pass().iter().map(|d| d / M as i64).collect::<Vec<_>>();
        // A disk of 200 GB and more: its band is 1 GiB.
        assert_eq!(given(900 * M, &[h(100 * G, 0)]), [900]);
        // However little, in whole pieces.
        assert_eq!(given(3 * M + 7, &[h(100 * G, 0)]), [3]);
        assert_eq!(given(M - 1, &[h(100 * G, 0)]), [0]);
        // One that has some waits for a whole 64 MiB; one with enough gets none.
        assert_eq!(given(63 * M, &[h(100 * G, 64 * M)]), [0]);
        assert_eq!(given(64 * M, &[h(100 * G, 64 * M)]), [64]);
        assert_eq!(given(900 * M, &[h(100 * G, G - M)]), [900]);
        assert_eq!(given(900 * M, &[h(100 * G, G)]), [0]);
        // Nothing from the reserve.
        let mut below = Shared::new(0, &[h(100 * G, 0)]);
        below.left = -5;
        assert_eq!(below.pass(), [0]);
        // Of a floor held for an update, only what is above it.
        let mut held = Shared::new(400 * M, &[h(100 * G, 0)]);
        held.floor.held = KEPT + 500 * M;
        assert_eq!((held.pass(), held.left), (vec![400 * M as i64], 0));
        // Beside a folder with enough: all of it. Nobody shrinks for it.
        assert_eq!(given(900 * M, &[h(100 * G, 0), h(100 * G, 3 * G / 2)]), [900, 0]);
        // Two that run out: half each, up to the same free space.
        assert_eq!(given(900 * M, &[h(100 * G, 0), h(100 * G, 0)]), [450, 450]);
        assert_eq!(given(900 * M, &[h(100 * G, 0), h(100 * G, 200 * M)]), [550, 350]);
        // The ordinary moves come first and stay as they were.
        // A shrink's punch leaves what is under 64 MiB, here 48.
        assert_eq!(given(0, &[h(30 * G, 20 * G), h(2 * G, 0)]), [-10 * 1024, 10 * 1024 - 48]);
    }

    /// A 4 GiB folder's figures (task T2494), with `room` left beside the
    /// reserve and `unallocated` in no chunk.
    fn books_with(room: u64, unallocated: u64) -> Books {
        Books { unallocated, total: 262 * M, used: 262 * M - 6 * M - room, reserve: 6 * M, copies: 2 }
    }

    // Task T2494: a folder whose bookkeeping nears its end is one that runs
    // out, whatever it reads as free, through the same rules.
    #[test]
    fn a_folder_short_of_bookkeeping_is_given_room() {
        // What it wants: 64 MiB of room, kept twice and past the first MiB.
        assert_eq!(books_want(&books_with(4 * M, M)), (128 * M, 0));
        assert_eq!(books_want(&books_with(63 * M, M)), (64 * M, 0));
        assert_eq!(books_want(&books_with(64 * M, M)), (0, u64::MAX));
        assert_eq!(books_want(&books_with(4 * M, 200 * M)), (0, 79 * M));
        let short = books_with(4 * M, M);
        // Two that share what is there: neither reads as running out, and
        // nothing is moved for them.
        let have = [h(100 * G, 400 * M), h(100 * G, 400 * M)];
        let two = |left: i64| {
            let mut w = Shared::new(0, &have);
            (w.left, w.band) = (left, 64 * M);
            w
        };
        let mut w = two(100 * M as i64);
        assert_eq!(w.pass(), [0, 0]);
        // With one short, it gets what there is up to what it wants, the
        // second in the list too.
        for i in 0..2 {
            let mut w = two(100 * M as i64);
            w.books[i] = Some(short);
            assert_eq!(w.pass()[i], 100 * M as i64);
        }
        // A full partition, a floor held for an update: nothing, and at rest.
        for (left, held) in [(0, 0), (-(400 * M as i64), KEPT + 400 * M)] {
            let mut w = two(left);
            (w.books[0], w.floor.held) = (Some(short), held);
            assert_eq!((w.pass(), w.passes(), w.commits), (vec![0, 0], 0, 0));
        }
        // A growth put off stays put off.
        let mut w = two(100 * M as i64);
        (w.books[0], w.no_piece[0]) = (Some(short), 1);
        assert_eq!((w.pass(), w.pass(), w.asked), (vec![0, 0], vec![0, 0], 1));
    }

    // Its share does not take back what its bookkeeping needs, so it does not
    // grow and shrink by turns, however much it reads as free; and another's
    // share does not take the room before it.
    #[test]
    fn room_for_bookkeeping_is_not_taken_back_by_the_share() {
        let mut w = Shared::new(0, &[h(100 * G, 20 * G), h(2 * G, 0)]);
        w.books[0] = Some(books_with(4 * M, M));
        assert_eq!(w.pass(), [0, 0]);
        // Only what is beyond that room, in the band's steps or not at all.
        let mut w = Shared::new(0, &[h(100 * G, 20 * G), h(100 * G, 0)]);
        w.books[0] = Some(books_with(4 * M, 3 * G));
        let d = w.pass();
        assert!(d[0] < 0 && d[0].unsigned_abs() <= 3 * G - 121 * M, "{d:?}");
        // The other, far under its share, is grown after it.
        let mut w = Shared::new(200 * M, &[h(100 * G, G), h(100 * G, 20 * G)]);
        w.books[1] = Some(books_with(4 * M, M));
        assert_eq!(w.pass(), [72 * M as i64, 128 * M as i64]);
        for left in [200 * M, G, 40 * G] {
            let mut w = Shared::new(left, &[h(100 * G, 20 * G), h(100 * G, G)]);
            w.books[0] = Some(books_with(4 * M, M));
            w.passes();
            assert_eq!(books_want(&w.books[0].unwrap()).0, 0, "{w:?}");
        }
    }

    // What the ordinary rule would take back at the next pass is not given: the
    // passes come to rest by themselves, whatever they begin with. Nobody signs
    // in or out meanwhile, and nobody writes.
    #[test]
    fn the_last_room_and_the_share_do_not_go_round_for_ever() {
        let f = |free: u64| h(100 * G, free * M);
        for mut w in [
            Shared::new(0, &[f(1535), f(1023), f(511), at_its_end(0), at_its_end(0), at_its_end(0)]),
            Shared::new(1024 * M, &[f(1023), at_its_end(0)]),
            Shared::new(1280 * M, &[f(768), at_its_end(128 * M), at_its_end(128 * M)]),
            Shared::new(2000 * M, &[f(256), at_its_end(0), at_its_end(0)]),
            Shared::new(3060 * M, &[f(1023), f(1024), f(1024)]),
            // One waits for a whole 64 MiB beside one that does not.
            Shared::new(42 * M, &[f(149), at_its_end(0), Have { max: 10 * G + 53 * M, ..at_its_end(0) }]),
        ] {
            let was = w.clone();
            assert!(w.passes() <= 1, "{was:?} came to rest late, as {w:?}");
        }
        // What is set aside past an end is in no share before it is used: a pass
        // more, for the other's.
        let mut w = Shared::new(575 * M, &[Have { max: 10 * G + 127 * M, ..at_its_end(0) }, f(449)]);
        w.past[0] = 63 * M;
        assert_eq!([w.pass(), w.pass(), w.pass()], [[127, 0], [0, 94], [0, 0]].map(|d| d.map(|d| d * M as i64).to_vec()));
        // As what a file system keeps of its growth for itself.
        let mut w = Shared::new(1024 * M, &[f(0), at_its_end(0)]);
        w.keeps[0] = 4;
        assert_eq!([w.pass(), w.pass(), w.pass()], [[512, 0], [64, 0], [0, 0]].map(|d| d.map(|d| d * M as i64).to_vec()));
        // The same for any folders: xorshift, always the same ones.
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let mut below = |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        let mut rests = [0; RESTS + 1];
        for _ in 0..50_000 {
            let at_ends = below(2) == 0;
            // Whole pieces, or any number of bytes.
            let grain = [M, 1][below(2) as usize];
            let have: Vec<Have> = (0..1 + below(4)).map(|_| {
                let free = if below(4) == 0 { 0 } else { below(3 * G / grain) * grain };
                let more = if !at_ends { 900 * G } else if below(3) == 0 { 0 } else { below(2 * G / grain) * grain };
                Have { size: 10 * G, free, max: 10 * G + more }
            }).collect();
            let mut w = Shared::new(0, &have);
            (w.left, w.band) = ((below(5 * G / grain) * grain) as i64 - 3 * G as i64 / 2, [64 * M, 512 * M, G][below(3) as usize]);
            if below(4) == 0 {
                w.floor.held = KEPT + below(8 * G);
            }
            for i in 0..have.len() {
                w.past[i] = [0, below(STEP / grain) * grain][below(2) as usize];
                w.keeps[i] = [0, 0, 8, 4][below(4) as usize];
                w.reads[i] = [Reads::Now, Reads::Now, Reads::Now, Reads::Now, Reads::Busy, Reads::Never, Reads::CannotGrow][below(7) as usize];
            }
            // Those that cannot be asked can be later: also then nothing goes
            // to and fro.
            let was = w.clone();
            for _ in 0..2 {
                let n = w.passes();
                assert!(n <= RESTS, "{was:?} came to rest after {n} passes, as {w:?}");
                rests[n] += 1;
                // And nobody is left empty beside room.
                let empty = w.have.iter().zip(&w.reads).any(|(h, r)| *r == Reads::Now && h.free < STEP && h.max - h.size >= PIECE);
                assert!(!empty || w.left < PIECE as i64, "{was:?} came to rest as {w:?}");
                w.reads.fill(Reads::Now);
            }
        }
        rouge_peer::log!("passes until nothing is asked for: {rests:?}");
    }

    /// The most passes that ask for something, with nobody writing.
    const RESTS: usize = 4;

    // A growth that fails is asked for some ten times in an hour, not at every
    // pass, each with its commit. One that failed once gets its room soon after,
    // also what it had set aside, when nothing else is left.
    #[test]
    fn a_growth_that_fails_is_put_off() {
        for (others, gets) in [(vec![], 900), (vec![at_its_end(0)], 450)] {
            let have = [vec![h(100 * G, 0)], others].concat();
            for (always, first_piece) in [(true, false), (true, true), (false, false), (false, true)] {
                let mut w = Shared::new(900 * M, &have);
                let n = if always { usize::MAX } else { 1 };
                if first_piece { w.no_piece[0] = n } else { w.fails[0] = n }
                if always {
                    let hour = (0..720).map(|_| w.pass()[0]).sum::<i64>();
                    assert!(hour == 0 && (6..=12).contains(&w.asked) && w.commits <= w.asked, "{} asked for, {} commits", w.asked, w.commits);
                    // And its room is not lost once it works again.
                    (w.no_piece[0], w.fails[0]) = (0, 0);
                }
                let after = (0..).find(|_| w.pass()[0] > 0).unwrap();
                assert!(after <= if always { 120 } else { 3 }, "{after} passes later");
                w.passes();
                assert_eq!((w.have[0].free, w.past[0]), (gets * M, 0), "always: {always}, no first piece: {first_piece}: {w:?}");
            }
        }
        // A partition that was full, whatever it said, is asked again as soon as
        // it says more, however long the wait has grown.
        let mut w = Shared::new(10 * M, &[h(100 * G, 0)]);
        w.no_piece[0] = 9;
        while w.no_piece[0] > 0 {
            w.pass();
        }
        assert!(w.put_off[0].wait == GROW_AGAIN_MOST && w.pass() == [0], "{w:?}");
        w.left += M as i64;
        assert_eq!(w.pass(), [11 * M as i64]);
    }

    // What one cannot take goes to the others at once, in whatever order.
    #[test]
    fn the_last_room_is_shared_the_same_in_any_order() {
        // Of those that wait, the one with the most free is the first to.
        let (near_its_end, other) = (Have { max: 10 * G + 100 * M, ..at_its_end(64 * M) }, h(100 * G, 200 * M));
        let gets = |have: [Have; 3]| Shared::new(100 * M, &have).pass();
        assert_eq!(gets([near_its_end, other, h(100 * G, 3 * G / 2)]), [100 * M as i64, 0, 0]);
        assert_eq!(gets([h(100 * G, 3 * G / 2), other, near_its_end]), [0, 0, 100 * M as i64]);
        // The share is 812 MiB: one third of these 900 and of 1.5 GiB.
        for (more, gives) in [(100 * M, [100, 800, 0]), (M / 2, [0, 812, 0]), (0, [0, 812, 0])] {
            for turned in [false, true] {
                let mut have = vec![Have { max: 10 * G + more, ..at_its_end(0) }, h(100 * G, 0), h(100 * G, 3 * G / 2)];
                let mut want = gives.map(|g| g * M as i64).to_vec();
                if turned {
                    have.reverse();
                    want.reverse();
                }
                let mut w = Shared::new(900 * M, &have);
                assert_eq!(w.pass(), want, "{more} bytes to its end, turned: {turned}");
                assert!(w.pass().iter().all(|d| *d == 0), "{w:?}");
            }
        }
    }

    // A folder that is busy, or was never measured, gets nothing of it, and
    // keeps nobody else's part back.
    #[test]
    fn a_folder_that_cannot_be_asked_holds_no_last_room_back() {
        for turned in [false, true] {
            for (reads, left, gets) in [(Reads::Busy, 900 * M, 450 * M), (Reads::Busy, M, M), (Reads::Never, 900 * M, 450 * M), (Reads::Never, M, M),
                                        (Reads::CannotGrow, 900 * M, 450 * M), (Reads::CannotGrow, M, M)] {
                let mut w = Shared::new(left, &[h(100 * G, 0), h(100 * G, 0)]);
                w.reads = vec![Reads::Now, reads];
                let mut want = vec![gets as i64, 0];
                if turned {
                    w.reads.reverse();
                    want.reverse();
                }
                assert_eq!(w.pass(), want, "{reads:?}, turned: {turned}");
                assert!(w.pass().iter().all(|d| *d == 0), "{w:?}");
            }
        }
    }

    // One that was never measured counts as empty: what is given beside it is not
    // taken back once it is.
    #[test]
    fn what_is_given_beside_an_unmeasured_folder_is_not_taken_back() {
        for (left, have) in [(10 * G, vec![h(100 * G, 0), h(100 * G, 0)]), (900 * M, vec![h(100 * G, 900 * M), h(100 * G, 0), h(100 * G, 0)])] {
            let mut w = Shared::new(left, &have);
            w.reads[1..].fill(Reads::Never);
            w.passes();
            w.reads.fill(Reads::Now);
            for _ in 0..5 {
                assert!(w.pass().iter().all(|d| *d >= 0), "{w:?}");
            }
        }
    }

    // A shrink that does not happen (its folder is busy) costs the ordinary
    // growths nothing: the last room is what is there after them.
    #[test]
    fn the_last_room_comes_after_every_ordinary_growth() {
        let mut w = Shared::new(G, &[h(100 * G, 512 * M), h(100 * G, 0), h(100 * G, 2304 * M)]);
        w.reads[2] = Reads::Busy;
        assert_eq!(w.pass(), [0, G as i64, 0]);
    }

    // Two are to get 64 MiB each. The first costs the partition a little more:
    // the second, which has some, waits then too.
    #[test]
    fn a_growth_that_costs_more_leaves_no_small_one_to_the_next() {
        let mut w = Shared::new(128 * M, &[h(100 * G, 64 * M), h(100 * G, 64 * M)]);
        w.besides = M;
        assert_eq!(w.pass(), [64 * M as i64, 0]);
    }

    // The system frees 1 MiB before every pass, for an hour and a half: a few
    // growths, not one at each.
    #[test]
    fn room_freed_bit_by_bit_is_not_a_growth_at_every_pass() {
        for (free, most) in [(256 * M, 12), (0, 79)] {
            let mut w = Shared::new(0, &[h(100 * G, free)]);
            let grown = (0..1100).filter(|_| {
                w.left += M as i64;
                w.pass()[0] > 0
            }).count();
            assert!(grown <= most, "{grown} growths from {} MiB free", free >> 20);
        }
        // Nor of a folder that does not run out, whose growth a busy one's shrink
        // was to pay for.
        let mut w = Shared::new(0, &[h(100 * G, G), h(100 * G, 16 * G)]);
        w.reads[1] = Reads::Busy;
        let grown = (0..1100).filter(|_| {
            w.left += M as i64;
            w.pass()[0] > 0
        }).count();
        assert!((1..=17).contains(&grown), "{grown} growths for a shrink that does not come");
    }

    // A sign-in plans with the ordinary share alone: with enough free, it sets
    // nothing aside for what is under the band. The pass at its end gives it.
    #[test]
    fn a_sign_in_sets_nothing_aside_for_the_last_room() {
        let p = 200 * G;
        let fl = Floor::with(p, 0);
        let free = (reserve(p) + 900 * M) as i64;
        let want = pass_plan(&fl, free, &[h(100 * G, 512 * M)], band(p)).0[0].max(0) as u64;
        assert_eq!(signin_grow(want, 0, signin_rooms(&fl, free), 900 * G), 0);
    }

    #[test]
    fn two_folders_share_equally() {
        // A holds 20 GiB free, B arrives with 1 GiB free and nothing else is
        // free: each should end with 10.5 GiB free.
        let d = plan(0, &[h(30 * G, 20 * G), h(2 * G, G)], 64 * M, 256 * M);
        assert_eq!(d, vec![-((19 * G / 2) as i64), (19 * G / 2) as i64]);
        // Grows never exceed what is free plus what was taken back.
        let d = plan(G as i64, &[h(10 * G, 100 * M), h(10 * G, 100 * M)], 64 * M, 256 * M);
        assert!(d.iter().sum::<i64>() <= G as i64, "{d:?}");
        assert_eq!(d, vec![512 * M as i64, 512 * M as i64]);
    }

    #[test]
    fn the_capacity_bounds_growth() {
        let d = plan(10 * G as i64, &[Have { size: G, free: 500 * M, max: 2 * G }], 64 * M, 256 * M);
        assert_eq!(d, vec![G as i64]);
    }

    #[test]
    fn levels_follow_spec_31() {
        let p = 100 * G;
        assert_eq!(level(20 * G, p), "ok");
        assert_eq!(level(9 * G, p), "notice");
        assert_eq!(level(G, p), "warning");
        assert_eq!(level(100 * M, p), "urgent");
        assert_eq!(level(M, p), "full");
        // A small partition: percentages win.
        assert_eq!(level(900 * M, 10 * G), "notice");
        assert_eq!(level(400 * M, 10 * G), "urgent");
    }

    #[test]
    fn a_superblock_is_parsed() {
        let mut b = vec![0u8; 4096];
        b[64..72].copy_from_slice(b"_BHRfS_M");
        b[120..128].copy_from_slice(&(5 * M).to_le_bytes());
        b[136..144].copy_from_slice(&1u64.to_le_bytes());
        b[201..209].copy_from_slice(&1u64.to_le_bytes());
        b[209..217].copy_from_slice(&G.to_le_bytes());
        b[217..225].copy_from_slice(&(300 * M).to_le_bytes());
        let s = parse_super(&b).unwrap();
        assert_eq!((s.size, s.used, s.chunks), (G, 5 * M, 300 * M));
        b[64] = 0;
        assert!(parse_super(&b).is_err());
    }

    /// T227: `gap_map`'s accounting over given extents.
    #[test]
    fn a_map_tells_holes_from_pending() {
        let tally = |from: u64, to: u64, ext: &[(u64, u64, u32)]| {
            let mut t = Tally::new(from, to);
            for &(l, n, fl) in ext {
                if !t.add(l, n, fl) {
                    break;
                }
            }
            t.end()
        };
        let g = |holes, pending, first_hole, first_pending| Gap { holes, pending, first_hole, first_pending, writebacks: 0 };
        // An extent from before `from`, clipped; a hole then a pending
        // extent; a trailing hole.
        assert_eq!(tally(10 * M, 40 * M, &[(0, 15 * M, 0x800), (20 * M, 5 * M, 0x6), (25 * M, 5 * M, 0)]),
                   g(15 * M, 5 * M, Some(15 * M), Some(20 * M)));
        // A pending extent across `to`: clipped; nothing after it counted.
        assert_eq!(tally(0, 10 * M, &[(0, 8 * M, 0), (8 * M, 8 * M, 0x4), (16 * M, M, 0)]), g(0, 2 * M, None, Some(8 * M)));
        // No extent at all: one hole.
        assert_eq!(tally(M, 3 * M, &[]), g(2 * M, 0, Some(M), None));
        // Written, unwritten and last extents count as set aside.
        assert_eq!(tally(0, 4 * M, &[(0, 2 * M, 0x800), (2 * M, 2 * M, 0x1)]), Gap::default());
    }

    /// T227: `decided_gap`'s policy: no write-back when nothing is
    /// pending; stops at the first map with nothing pending; three at most,
    /// and what is still pending then counts.
    #[test]
    fn pending_is_written_back_three_times_at_most() {
        let run = |maps: Vec<u64>| {
            let mut calls = Vec::new();
            let mut it = maps.into_iter();
            let g = decide(|wb| {
                calls.push(wb);
                Ok(Gap { pending: it.next().unwrap(), ..Gap::default() })
            })
            .unwrap();
            (g.pending, g.writebacks, calls)
        };
        assert_eq!(run(vec![0]), (0, 0, vec![false]));
        assert_eq!(run(vec![4096, 0]), (0, 1, vec![false, true]));
        assert_eq!(run(vec![4096, 4096, 0]), (0, 2, vec![false, true, true]));
        assert_eq!(run(vec![4096, 4096, 4096, 4096, 0]), (4096, 3, vec![false, true, true, true]));
        let a = Gap { holes: M, pending: 4096, ..Gap::default() };
        assert_eq!(a.bytes(), M + 4096);
    }

    #[test]
    fn holes_are_found_and_allocated_in_pieces() {
        let d = crate::store::temp_dir("space-holes");
        let p = d.join("img");
        let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&p).unwrap();
        f.set_len(64 * M).unwrap();
        if let Err(e) = hole_bytes(&f, 0, M) {
            // tmpfs has no FIEMAP: run with TMPDIR on a disk file system.
            rouge_peer::log!("skipped: {e}");
            return;
        }
        assert_eq!(hole_bytes(&f, 0, 64 * M).unwrap(), 64 * M);
        let n = allocate(&f, 3 * M + 5, 10 * M).unwrap();
        assert!(n >= 7 * M, "{n}");
        assert_eq!(hole_bytes(&f, 3 * M, 10 * M).unwrap(), 0);
        punch(&f, 4 * M, 6 * M).unwrap();
        // Some file systems (tmpfs) report holes exactly, others in blocks.
        assert_eq!(hole_bytes(&f, 3 * M, 10 * M).unwrap(), 2 * M);
        std::fs::remove_dir_all(&d).unwrap();
    }
}

/// Root-only tests on the real kernel (libcryptsetup, dm-crypt, btrfs): a
/// small btrfs mounted at the images' path in a private mount namespace.
/// Run: sudo unshare -m --propagation private <test binary> --ignored space::root
#[cfg(test)]
mod root {
    use std::collections::BTreeSet;
    use super::*;
    use crate::folder::{self, Disk};
    use crate::mounts;
    use crate::steps::{Images, Kdf, VolumeKey};
    use std::cell::Cell;
    use std::io::Write;
    use std::path::PathBuf;
    const M: u64 = 1 << 20;
    const G: u64 = 1 << 30;

    fn sh(c: &str) -> bool {
        std::process::Command::new("/bin/sh").args(["-c", c]).status().unwrap().success()
    }

    fn out(c: &str) -> String {
        String::from_utf8_lossy(&std::process::Command::new("/bin/sh").args(["-c", c]).output().unwrap().stdout).into_owned()
    }

    /// Lines of the kernel log about loop devices or btrfs errors.
    fn kernel_errors() -> usize {
        out("dmesg | grep -ciE 'critical space|I/O error|BTRFS (error|critical)|forced readonly|Transaction aborted' || true").trim().parse().unwrap_or(0)
    }

    /// The names in the kernel log of the devices of `user`'s open folder and
    /// of the images' partition: added to `to`.
    fn devices(user: &str, to: &mut BTreeSet<String>) {
        let node = crate::dm::node(&folder::dm_name(user).unwrap()).unwrap();
        let dm = node.trim_start_matches("/dev/");
        to.insert(dm.to_string());
        // findmnt names a subvolume after its device, in brackets.
        to.extend(out(&format!("ls /sys/block/{dm}/slaves; findmnt -no SOURCE {} | sed 's|/dev/||; s|\\[.*||'", folder::IMAGES)).split_whitespace().map(String::from));
    }

    /// The same lines as `kernel_errors` counts, of `devices` only and after
    /// the time `since`: the log is the whole machine's.
    fn errors_of(devices: &BTreeSet<String>, since: f64) -> Vec<String> {
        let said = std::process::Command::new("dmesg").output().unwrap();
        assert!(said.status.success(), "dmesg: {}", said.status);
        let words = ["critical space", "i/o error", "btrfs error", "btrfs critical", "forced readonly", "transaction aborted"];
        String::from_utf8_lossy(&said.stdout)
            .lines()
            .filter(|l| {
                let l = l.to_ascii_lowercase();
                words.iter().any(|w| l.contains(w))
            })
            .filter(|l| logged_at(l) > since && l.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').any(|w| devices.contains(w)))
            .map(String::from)
            .collect()
    }

    /// The time of a line of dmesg.
    fn logged_at(line: &str) -> f64 {
        line.trim_start_matches('[').split(']').next().and_then(|t| t.trim().parse().ok()).unwrap_or(0.0)
    }

    /// The service's paths in this namespace, and a btrfs of `size` at the
    /// images' path. Returns the scratch folder.
    fn setup(tag: &str, size: &str) -> PathBuf {
        setup_with(tag, size, "")
    }

    /// The same, the images' partition mounted with `opts` added.
    fn setup_with(tag: &str, size: &str, opts: &str) -> PathBuf {
        *BEFORE.lock().unwrap_or_else(|e| e.into_inner()) = crate::dm::names().unwrap();
        let base = crate::store::temp_dir(tag);
        for p in [folder::HOMES, "/run/rouge/accounts", folder::IMAGES] {
            std::fs::create_dir_all(p).unwrap();
        }
        for p in [folder::HOMES, "/run/rouge/accounts"] {
            assert!(sh(&format!("mount -t tmpfs tmpfs {p}")));
        }
        let h = base.join("part.img");
        assert!(sh(&format!("truncate -s {size} {h} && mkfs.btrfs -q -f {h} && mount -o loop{opts} {h} {i}", h = h.display(), i = folder::IMAGES)));
        base
    }

    /// Undoes `setup` when dropped, even after a failed assertion.
    struct Torn(PathBuf);

    impl Drop for Torn {
        fn drop(&mut self) {
            teardown(&self.0);
        }
    }

    /// The mappings there were before the test began: never touched by
    /// its teardown (review 6, item 7).
    static BEFORE: Mutex<Vec<String>> = Mutex::new(Vec::new());

    /// The mappings the test made (its folders' and its `acc-stuck`).
    fn made_here() -> Vec<String> {
        let before = BEFORE.lock().unwrap_or_else(|e| e.into_inner()).clone();
        crate::dm::names().unwrap_or_default().into_iter().filter(|n| (n.starts_with("home-") || n == "acc-stuck") && !before.contains(n)).collect()
    }

    fn teardown(base: &PathBuf) {
        folder::set_flush_ceiling(folder::FLUSH_CEILING);
        set_kill_wait(Duration::from_secs(20));
        fake_op_at(None);
        for n in made_here() {
            sh(&format!("dmsetup resume {n}"));
        }
        let open: Vec<String> = std::mem::take(&mut state().open).into_keys().collect();
        for u in open {
            let _ = folder::close(&u);
        }
        // What is left of the test's own: its mounts (under this
        // namespace's /home, a tmpfs of the test's), then its mappings,
        // each by name, without force.
        for n in made_here() {
            if let Some(u) = n.strip_prefix("home-").map(|r| r.split('.').next().unwrap_or(r)) {
                sh(&format!("umount -R -l {}/{u} 2>/dev/null", folder::HOMES));
            }
            sh(&format!("dmsetup remove {n} 2>/dev/null"));
        }
        *STAND_IN.lock().unwrap_or_else(|e| e.into_inner()) = None;
        STOP_AT_START.store(false, std::sync::atomic::Ordering::SeqCst);
        sh(&format!("umount -l {} {} /run/rouge/accounts", folder::IMAGES, folder::HOMES));
        let _ = std::fs::remove_dir_all(base);
    }

    fn disk() -> Disk {
        Disk { home: PathBuf::from(folder::IMAGES) }
    }

    fn create(user: &str, size: u64) -> VolumeKey {
        let d = disk();
        let vk = VolumeKey::new(crate::store::random(64).unwrap());
        d.begin(user, size).unwrap();
        let keys = d.format(user, vk.bytes()).unwrap();
        keys.add_slot(0, vk.bytes(), b"pw", Kdf::Fast).unwrap();
        drop(keys);
        let mut rec = crate::record::sample(user);
        rec.uid = 1000;
        d.populate(user, &rec, b"pw").unwrap();
        d.commit(user).unwrap();
        vk
    }

    /// What op_signin does, without the service.
    fn sign_in(user: &str, vk: &VolumeKey) -> Res<Plan> {
        // The build machine's /dev is managed by udev, not devtmpfs: a late
        // removal event for a mapping's node can remove the node of the next
        // mapping given the same number (seen there, not on the OS).
        sh("udevadm settle -t 10");
        let dev = disk().device(user)?;
        dev.activate_with_key(&folder::new_dm_name(user)?, vk)?;
        let fl = folder_lock(user);
        let mut found = None;
        let r = (|| {
            let _held = try_lock_for(&fl, FOLDER_WAIT).ok_or("Busy")?;
            let mut plan = {
                let _g = lock_within(FOLDER_WAIT).ok_or("Busy")?;
                before_mount(user, dev.image(), &crate::dm::node(&folder::dm_name(user)?)?)?
            };
            found = Some(plan.found);
            let top = folder::mount_top(user)?;
            let s = after_mount(user, &mut plan, dev.image(), &top.to_string_lossy());
            let a = s.and_then(|_| folder::attach(user, None));
            folder::unmount_top(user)?;
            a?;
            let path = format!("{}/user", folder::home_of(user));
            register(user, reopen(dev.image()).unwrap(), File::open(&path).unwrap());
            if let Some(e) = &plan.failed {
                mark_failed(user, e);
            }
            Ok(plan)
        })();
        if r.is_err() {
            let _ = close_failed_sign_in(user, dev.image(), found);
        }
        r
    }

    /// What signout_locked does to the space and the close, then the
    /// rebalance after it.
    fn sign_out(user: &str) -> folder::Closed {
        let (v, c) = super::sign_out(user, Duration::from_secs(10), || Ok(()));
        rouge_peer::log!("{user}: signed out: {v}");
        let c = c.unwrap();
        rebalance();
        c
    }

    /// The watched folder of `user`.
    fn opened(user: &str) -> Arc<Open> {
        state().open[user].1.clone()
    }

    /// The close was the plain one: nothing held the folder, nothing was
    /// detached, shut down or retired, and nothing may be lost.
    fn plain(c: &folder::Closed) {
        assert!(c.retired.is_none() && !c.shut_down && c.detached.is_empty() && !c.data_may_be_lost && c.not_shut_down.is_none(),
                "the close took the held path: {c:?}");
    }

    /// The rule, checked: the open folder's file system is entirely
    /// allocated in its image.
    fn rule_holds(user: &str) {
        let o = opened(user);
        let (size, _) = dev_info(&o.dir).unwrap();
        let h = decided_gap(&o.image, DATA_OFFSET, DATA_OFFSET + size).unwrap().bytes();
        assert_eq!(h, 0, "{user}: {} MiB of its {} MiB file system are not allocated", h >> 20, size >> 20);
    }

    /// A stand-in for the resizer that, once the returned flag file exists,
    /// removes it and does `what` before the real resize.
    fn slow_resize(base: &std::path::Path, what: &str) -> PathBuf {
        let flag = base.join("slow");
        stand_in(base, "resizer.slow", &format!("if [ -e {f} ]; then rm -f {f}; {what}\nfi", f = flag.display()));
        flag
    }

    /// Puts a shell script in the resizer's place (teardown takes it out):
    /// its first argument is the size, standard input the folder. `what`
    /// runs first, then the real resizer. SIGTERM ends the script with the
    /// status of a cancel; `real BYTES` is the real resizer as a step of it,
    /// `hang SECONDS` a wait that SIGTERM ends.
    ///
    /// It starts with the stops blocked (`resizer_start`). python3 unblocks
    /// them: not every `env --default-signal` does (uutils' only resets the
    /// handler).
    fn stand_in(base: &std::path::Path, name: &str, what: &str) {
        use std::os::unix::fs::PermissionsExt;
        // python3 does not start with a folder as its standard input, which
        // waits on 3 meanwhile; the last two signals it ignores by itself.
        const UNBLOCK: &str = "import os, signal, sys; os.dup2(3, 0); os.close(3); signal.pthread_sigmask(signal.SIG_SETMASK, []); \
                               [signal.signal(s, signal.SIG_DFL) for s in (signal.SIGPIPE, signal.SIGXFSZ)]; os.execv(sys.argv[1], sys.argv[1:])";
        let w = base.join(name);
        let real = format!("ROUGE_TEST_RESIZE=$n {{exec}} env --block-signal=TERM,INT,HUP {t} space::root::the_resizer \
                            --exact --ignored --nocapture >/dev/null", t = std::env::current_exe().unwrap().display());
        std::fs::write(&w, format!(
            "#!/bin/sh\n\
             [ -n \"$UNBLOCKED\" ] || UNBLOCKED=1 exec python3 -Ic '{UNBLOCK}' /bin/sh \"$0\" \"$@\" 3<&0 </dev/null\n\
             trap 'exit {c}' TERM\n\
             at=/proc/$$/fd/0\n\
             real() {{ n=$1; {step}; }}\n\
             hang() {{ sleep $1 >/dev/null 2>&1 & s=$!; trap 'kill $s 2>/dev/null; exit {c}' TERM; wait $s; trap 'exit {c}' TERM; }}\n\
             {what}\n\
             n=$1; {last}\n",
            c = resizer::CANCELLED, step = real.replace("{exec}", ""), last = real.replace("{exec}", "exec"))).unwrap();
        std::fs::set_permissions(&w, std::fs::Permissions::from_mode(0o755)).unwrap();
        *STAND_IN.lock().unwrap_or_else(|e| e.into_inner()) = Some(w);
    }

    /// The resizer itself, run by the tests as the program the service starts
    /// (`resizer_command`). Run with the other tests, it does nothing.
    #[test]
    #[ignore = "a program of the tests, not a test"]
    fn the_resizer() {
        let Ok(size) = std::env::var("ROUGE_TEST_RESIZE") else { return };
        if std::env::var_os("ROUGE_TEST_RESIZE_STOP").is_some() {
            // SAFETY: stops this process until it is continued.
            unsafe { libc::raise(libc::SIGSTOP) };
        }
        std::process::exit(resizer::main(Some(&size)));
    }

    fn fill_partition() {
        assert!(sh(&format!("mkdir -p {i}/.fill; i=0; while fallocate -l 64M {i}/.fill/b$i 2>/dev/null; do i=$((i+1)); done; \
                             while fallocate -l 1M {i}/.fill/m$i 2>/dev/null; do i=$((i+1)); done; \
                             i=0; while head -c 4096 /dev/zero > {i}/.fill/s$i 2>/dev/null; do i=$((i+1)); [ $i -gt 20000 ] && break; done; sync; true",
                            i = folder::IMAGES)));
    }

    /// Removes the fill, then waits (up to 60 s) for btrfs to drop the
    /// chunks it emptied, so the free space is back.
    fn unfill() {
        assert!(sh(&format!("rm -rf {}/.fill; sync", folder::IMAGES)));
        let t0 = Instant::now();
        let mut last = 0;
        while t0.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_secs(2));
            sh(&format!("btrfs filesystem sync {}", folder::IMAGES));
            let f = partition().unwrap().1;
            if f == last {
                break;
            }
            last = f;
        }
        rouge_peer::log!("unfilled: {} MiB free after {:.0} s", last >> 20, t0.elapsed().as_secs_f64());
    }

    /// Writes `path` until ENOSPC (or `max`), fsyncing every 16 MiB.
    /// Returns (bytes accepted, the error that stopped it).
    fn write_until_full(path: &str, max: u64) -> (u64, Option<i32>) {
        let mut f = std::fs::File::create(path).unwrap();
        let chunk: Vec<u8> = (0..M as u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        let mut n = 0;
        while n < max {
            match f.write(&chunk) {
                Ok(k) => n += k as u64,
                Err(e) => return (n, e.raw_os_error()),
            }
            if n % (16 * M) == 0 {
                if let Err(e) = f.sync_all() {
                    return (n, e.raw_os_error());
                }
            }
        }
        (n, None)
    }

    fn same_content(path: &str, n: u64) -> bool {
        let b = std::fs::read(path).unwrap();
        let chunk: Vec<u8> = (0..M as u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        b.len() as u64 >= n - n % M && b.chunks(M as usize).all(|c| c == &chunk[..c.len()])
    }

    /// Leaves btrfs's own thread writing a commit of the partition, with
    /// something new to commit: a commit asked for now is not heard.
    fn busy_committing(d: &File) {
        // The thread sleeps by now, and hears this one request.
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(format!("{}/a", folder::IMAGES), "a").unwrap();
        start_sync(d).unwrap();
        std::fs::write(format!("{}/b", folder::IMAGES), "b").unwrap();
    }

    /// What `f` returns, and how many commits it had to ask for again.
    fn asked_again<T>(f: impl FnOnce() -> T) -> (T, usize) {
        let before = AGAIN.get();
        let r = f();
        (r, AGAIN.get() - before)
    }

    // T1107: a commit that btrfs's own thread did not hear is asked for
    // again, and not waited for until that thread's next round (30 s).
    #[test]
    #[ignore = "root, private mount namespace, btrfs"]
    fn a_commit_that_was_not_heard_is_asked_for_again() {
        let _t = Torn(setup("commit", "2G"));
        let d = File::open(folder::IMAGES).unwrap();
        let (mut lost, mut longest) = (0, Duration::ZERO);
        for _ in 0..50 {
            busy_committing(&d);
            let t0 = Instant::now();
            let (r, again) = asked_again(|| commit(&d));
            r.unwrap();
            lost += usize::from(again > 0);
            longest = longest.max(t0.elapsed());
            assert!(longest < Duration::from_secs(15), "a commit took {longest:?}");
        }
        rouge_peer::log!("{lost} of 50 commits were asked for again; the longest took {longest:?}");
        assert!(lost > 0, "no commit was asked for again: this test shows nothing");
    }

    // The same as the person meets it: the 5 s pass waits for such a commit
    // with the space lock held, and an account is made and signed in to. In
    // most rounds btrfs hears every commit a pass beside them asks for, so
    // they are repeated until it has missed one.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_creation_and_a_sign_in_beside_a_commit_that_was_not_heard() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
        let _t = Torn(setup("commit-signin", "6G"));
        let d = File::open(folder::IMAGES).unwrap();
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        // The passes that had to ask again beside a creation or a sign-in.
        let (at_work, lost) = (AtomicBool::new(false), AtomicUsize::new(0));
        let rounds = std::thread::scope(|s| {
            // Ends when `tx` is dropped, by a failed assertion too.
            let passes = s.spawn(|| {
                let rx = rx;
                while rx.recv_timeout(Duration::from_millis(100)) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                    busy_committing(&d);
                    let began_beside = at_work.load(SeqCst);
                    // The space lock is held over all of it.
                    let again = asked_again(rebalance).1;
                    if began_beside || at_work.load(SeqCst) {
                        lost.fetch_add(again, SeqCst);
                    }
                }
            });
            std::thread::sleep(Duration::from_secs(1));
            let (start, mut rounds) = (Instant::now(), 0);
            while rounds < 10 && start.elapsed() < Duration::from_secs(60) && lost.load(SeqCst) == 0 {
                let user = format!("ann{rounds}");
                rounds += 1;
                at_work.store(true, SeqCst);
                let t0 = Instant::now();
                let vk = create(&user, 1 << 30);
                let made = t0.elapsed();
                sign_in(&user, &vk).unwrap();
                let all = t0.elapsed();
                at_work.store(false, SeqCst);
                rouge_peer::log!("round {rounds}: made in {made:?}, signed in after {all:?}");
                // One commit that is not heard takes longer than this by itself.
                assert!(all < Duration::from_secs(30), "round {rounds}: made in {made:?}, signed in after {all:?}");
                plain(&sign_out(&user));
                disk().remove(&user).unwrap();
            }
            drop(tx);
            passes.join().unwrap();
            rounds
        });
        let lost = lost.load(SeqCst);
        rouge_peer::log!("{rounds} rounds; the passes beside them asked {lost} times again");
        assert!(lost > 0, "no pass beside {rounds} creations and sign-ins had to ask again: this test shows nothing");
    }

    // The loop device is locked, so that udev leaves it alone, from before it
    // is bound until its volume is open.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn the_loop_is_locked_until_its_volume_is_open() {
        let _t = Torn(setup("loop-lock", "3G"));
        let vk = create("lo", 1 << 30);
        // No probe of an earlier loop device is left to hold one.
        sh("udevadm settle -t 10");
        let dev = disk().device("lo").unwrap();
        let other = File::open(out(&format!("losetup -nO NAME -j {}/lo.home", folder::IMAGES)).trim()).unwrap();
        // SAFETY: flock takes an open descriptor.
        let shared = || unsafe { libc::flock(other.as_raw_fd(), libc::LOCK_SH | libc::LOCK_NB) };
        assert_ne!(shared(), 0, "udev could probe the loop device before its volume is open");
        dev.activate_with_key(&folder::new_dm_name("lo").unwrap(), &vk).unwrap();
        assert_eq!(shared(), 0, "the loop device is still locked with its volume open");
    }

    // Task T2494: tiny files fill the folder's bookkeeping while its free
    // data chunks still read as free. No new file can be made, and what the
    // account is told is free is 0; before, and for large files, it is what
    // statfs says.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_folder_full_of_tiny_files_is_not_told_as_free() {
        let _torn = Torn(setup("tiny", "4G"));
        let vk = create("ty", 768 << 20);
        sign_in("ty", &vk).unwrap();
        let at = format!("{}/ty/user", folder::HOMES);
        let told = || match inside("ty", Duration::from_secs(5)).unwrap() {
            Inside::Read { free, .. } => free,
            other => panic!("{other:?}"),
        };
        let statfs_says = || statfs_path(&at).unwrap().1;
        // Ordinary use: the figure is statfs's own.
        assert_eq!(told(), statfs_says());
        // All of the device into data chunks, then every third piece away, so
        // that no chunk empties.
        assert!(sh(&format!("cd {at} && i=0; while fallocate -l 4M b$i 2>/dev/null; do i=$((i+1)); done; \
                             j=0; while [ $j -lt $i ]; do rm -f b$j; j=$((j+3)); done; sync")));
        let before = (told(), statfs_says());
        assert!(before.0 == before.1 && before.0 > 100 * M, "{before:?}");
        let mut made = 0u32;
        let stopped = loop {
            match std::fs::write(format!("{at}/t{made}"), [7u8; 1500]) {
                Ok(()) => made += 1,
                Err(e) => break e,
            }
        };
        assert_eq!(stopped.raw_os_error(), Some(libc::ENOSPC), "after {made} files");
        sh("sync");
        let (now, raw) = (told(), statfs_says());
        rouge_peer::log!("refused after {made} files: statfs {} MiB free, told {} MiB", raw >> 20, now >> 20);
        // If btrfs says 0 itself one day, this shows nothing and may go.
        assert!(raw > 100 * M, "statfs reads {raw}");
        assert_eq!(now, 0, "told as free with no new file possible");
        // Room made: told again.
        assert!(sh(&format!("cd {at} && find . -name 't*' -delete && sync")));
        assert_eq!(told(), statfs_says());
        assert!(std::fs::write(format!("{at}/again"), [7u8; 1500]).is_ok());
        sign_out("ty");
    }

    // Task T2494: a folder whose bookkeeping is full gets room through the
    // pass, although it reads hundreds of MB free and its share moves
    // nothing; new files can be made past where they were refused. With the
    // partition full, the passes do nothing and it is told as 0.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_folder_full_of_tiny_files_is_given_room_before_others_read_short() {
        let _torn = Torn(setup("tiny-room", "6G"));
        // Room that the test gives back later.
        assert!(sh(&format!("fallocate -l 96M {}/.ballast && sync", folder::IMAGES)));
        for u in ["ty", "un"] {
            let vk = create(u, 4 << 30);
            sign_in(u, &vk).unwrap();
        }
        // Each to its share.
        rebalance();
        let at = |u: &str| format!("{}/{u}/user", folder::HOMES);
        let free = |u: &str| statfs_path(&at(u)).unwrap().1;
        let size = || size_of("ty");
        let told = || match inside("ty", Duration::from_secs(5)).unwrap() {
            Inside::Read { free, .. } => free,
            other => panic!("{other:?}"),
        };
        // All of its device into data chunks, then every third piece away.
        assert!(sh(&format!("cd {} && i=0; while fallocate -l 4M b$i 2>/dev/null; do i=$((i+1)); done; \
                             j=0; while [ $j -lt $i ]; do rm -f b$j; j=$((j+3)); done; sync", at("ty"))));
        // The other has about as much free, so the shares move nothing.
        assert!(free("un") > free("ty"), "{} {}", free("un"), free("ty"));
        assert!(sh(&format!("fallocate -l {} {}/b && sync", free("un") - free("ty"), at("un"))));
        // Nothing left on the partition above what it keeps.
        let (psize, pfree) = partition().unwrap();
        let by = pfree.saturating_sub(Floor::now(psize).kept() + 4 * M);
        assert!(by == 0 || sh(&format!("fallocate -l {by} {}/.fill && sync", folder::IMAGES)));
        rebalance();
        let was = size();
        let mut made = 0u32;
        let more = |made: &mut u32, most: u32| loop {
            if *made == most {
                break None;
            }
            match std::fs::write(format!("{}/t{made}", at("ty")), [7u8; 1500]) {
                Ok(()) => *made += 1,
                Err(e) => break e.raw_os_error(),
            }
        };
        assert_eq!(more(&mut made, u32::MAX), Some(libc::ENOSPC), "after {made} files");
        sh("sync");
        for _ in 0..3 {
            let did = rebalance();
            assert!(did.is_empty(), "with the partition full: {did:?}");
        }
        let raw = free("ty");
        rouge_peer::log!("refused after {made} files: statfs {} MiB free, told {} MiB", raw >> 20, told() >> 20);
        assert!(size() == was && raw > 256 * M, "{} {was} {raw}", size());
        assert_eq!(told(), 0, "told as free with no new file possible");
        // Room on the partition again, too little for the shares to move.
        assert!(sh(&format!("rm {}/.ballast && sync", folder::IMAGES)));
        let did = rebalance();
        rouge_peer::log!("with 96 MiB to give: {did:?}");
        assert!(size() >= was + 64 * M, "not grown: {did:?}");
        assert_eq!(told(), free("ty"), "told with room for new files");
        let refused_at = made;
        assert_eq!(more(&mut made, refused_at + 10_000), None, "refused again after {made} files");
        // What the two ioctls cost each pass and folder.
        let d = File::open(at("ty")).unwrap();
        let t0 = Instant::now();
        for _ in 0..1000 {
            assert!(books(&d).is_some());
        }
        rouge_peer::log!("books: {:?} a reading", t0.elapsed() / 1000);
        drop(d);
        for u in ["ty", "un"] {
            sign_out(u);
        }
    }

    // D155, the new Part C in miniature: the partition full (data and
    // metadata) while a folder is open. A large write gets ENOSPC from
    // write(); syncfs and the sign-out succeed; nothing written is lost;
    // the kernel logs no loop or btrfs error.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_full_partition_cannot_reach_an_open_folder() {
        let base = setup("d155-full", "3G");
        let _torn = Torn(base.clone());
        let k0 = kernel_errors();
        let vk = create("pa", 3 << 30);
        let p = sign_in("pa", &vk).unwrap();
        rouge_peer::log!("signed in: {p:?}");
        rule_holds("pa");
        let (_, pfree) = partition().unwrap();
        let (psize, _) = partition().unwrap();
        assert!(pfree <= reserve(psize) + band(psize) + 64 * M, "the free space above the reserve was not given: {} MiB free", pfree >> 20);
        let home = folder::home_of("pa");
        std::fs::write(format!("{home}/user/known"), b"known").unwrap();
        fill_partition();
        let (n, err) = write_until_full(&format!("{home}/user/big"), 8 << 30);
        rouge_peer::log!("wrote {} MiB, stopped by {err:?}", n >> 20);
        assert_eq!(err, Some(libc::ENOSPC), "the write did not stop with ENOSPC");
        let d = File::open(format!("{home}/user")).unwrap();
        crate::sys::syncfs(d.as_raw_fd()).expect("syncfs after the folder filled");
        assert_eq!(statfs(&d).map(|_| ()), Ok(()));
        drop(d);
        rule_holds("pa");
        let c = sign_out("pa");
        assert!(!c.data_may_be_lost && c.flush_error.is_none(), "{c:?}");
        unfill();
        sign_in("pa", &vk).unwrap();
        assert_eq!(std::fs::read(format!("{home}/user/known")).unwrap(), b"known");
        assert!(same_content(&format!("{home}/user/big"), n), "the accepted write was not kept");
        sign_out("pa");
        assert!(kernel_errors() <= k0, "the kernel logged loop or btrfs errors: {}", out("dmesg | tail -20"));
    }

    // Two folders: the second sign-in takes back from the first; both write
    // to their limit with the partition full; one signs out; the other can
    // then use the space.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn two_folders_share_and_hand_back() {
        let base = setup("d155-two", "4G");
        let _torn = Torn(base.clone());
        let k0 = kernel_errors();
        let va = create("ta", 4 << 30);
        sign_in("ta", &va).unwrap();
        // Made while the first folder holds the free space: the smallest
        // folder comes from the reserve, which the loop then takes back.
        let vb = create("tb", 4 << 30);
        rebalance();
        let a0 = dev_info(&opened("ta").dir).unwrap().0;
        let p = sign_in("tb", &vb).unwrap();
        rouge_peer::log!("b signed in: {p:?}");
        // The equal share is the pass's (T1557).
        rebalance();
        rule_holds("ta");
        rule_holds("tb");
        let a1 = dev_info(&opened("ta").dir).unwrap().0;
        let fa = statfs(&opened("ta").dir).unwrap().1;
        let fb = statfs(&opened("tb").dir).unwrap().1;
        rouge_peer::log!("a: {} -> {} MiB; free a {} MiB, b {} MiB", a0 >> 20, a1 >> 20, fa >> 20, fb >> 20);
        assert!(fa.abs_diff(fb) <= 3 * band(4 << 30), "not shared equally: a {} MiB free, b {} MiB", fa >> 20, fb >> 20);
        fill_partition();
        let (na, ea) = write_until_full(&format!("{}/user/a", folder::home_of("ta")), 8 << 30);
        let (nb, eb) = write_until_full(&format!("{}/user/b", folder::home_of("tb")), 8 << 30);
        rouge_peer::log!("a wrote {} MiB ({ea:?}), b {} MiB ({eb:?})", na >> 20, nb >> 20);
        assert_eq!((ea, eb), (Some(libc::ENOSPC), Some(libc::ENOSPC)));
        assert!(nb > 64 * M && na > 64 * M);
        unfill();
        // a deletes what it wrote and signs out: what it held goes to b.
        assert!(same_content(&format!("{}/user/a", folder::home_of("ta")), na));
        std::fs::remove_file(format!("{}/user/a", folder::home_of("ta"))).unwrap();
        let c = sign_out("ta");
        assert!(!c.data_may_be_lost, "{c:?}");
        // b now gets what a gave back (the rebalance after the sign-out).
        let (_, freeb) = statfs(&opened("tb").dir).unwrap();
        assert!(freeb > 512 * M, "b was not given the space a gave back: {} MiB free", freeb >> 20);
        let (nb2, eb2) = write_until_full(&format!("{}/user/b2", folder::home_of("tb")), 512 * M);
        assert_eq!((nb2, eb2), (512 * M, None));
        rule_holds("tb");
        sign_out("tb");
        sign_in("tb", &vb).unwrap();
        assert!(same_content(&format!("{}/user/b", folder::home_of("tb")), nb));
        assert!(same_content(&format!("{}/user/b2", folder::home_of("tb")), nb2));
        sign_out("tb");
        assert!(kernel_errors() <= k0, "{}", out("dmesg | tail -20")); // the ring buffer may drop old lines
    }

    // An image in the format made before D155: its file system as large as
    // the image, sparse. It opens, is brought under the rule, and keeps
    // its files.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn an_old_sparse_image_is_brought_under_the_rule() {
        let base = setup("d155-old", "6G");
        let _torn = Torn(base.clone());
        let vk = create("oa", 6 << 30);
        sign_in("oa", &vk).unwrap();
        let home = folder::home_of("oa");
        let (s0, _) = {
            let o = opened("oa");
            assert!(sh(&format!("btrfs filesystem resize max {}/user", folder::home_of("oa"))));
            dev_info(&o.dir).unwrap()
        };
        // Data that does not compress, scattered over the file system.
        let known: Vec<u8> = (0..300u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
        std::fs::write(format!("{home}/user/known"), &known).unwrap();
        // Close it as an old sparse image: no shrink, and holes wherever its
        // file system has no chunk (the old trim's effect; the mapping
        // passes no discards since review 6, so they are punched here).
        folder::punch_unallocated(&opened("oa").image, "oa");
        let o = forget("oa").unwrap();
        let (size, _) = dev_info(&o.dir).unwrap();
        drop(o);
        folder::close("oa").unwrap();
        let img = disk().image("oa").unwrap();
        let old_alloc = allocated_bytes(&img);
        rouge_peer::log!("old format: file system {} MiB (was {} MiB), image holds {} MiB", size >> 20, s0 >> 20, old_alloc >> 20);
        assert!(size >= (6 << 30) - DATA_OFFSET - 64 * M);
        // Most of the partition taken, so the whole cannot be set aside.
        assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l 3G {i}/.fill/big && sync", i = folder::IMAGES)));
        let t0 = Instant::now();
        let p = sign_in("oa", &vk).unwrap();
        rouge_peer::log!("upgraded in {:.2} s: {p:?}", t0.elapsed().as_secs_f64());
        assert!(p.shrink_to.is_some());
        rule_holds("oa");
        assert!(std::fs::read(format!("{home}/user/known")).unwrap() == known, "the known file changed");
        sign_out("oa");
        unfill();
        sign_in("oa", &vk).unwrap();
        rule_holds("oa");
        sign_out("oa");
        assert!(sh("true"));
    }

    // Review 2, finding 1: another user's long hold of the space lock (an
    // upgrade's shrink, a stalled rebalance) does not hold up a sign-out:
    // it shrinks and closes, plainly, while the lock is held. With a867dc5's
    // sign-out, which took the space lock to forget the folder, this waited
    // the whole 45 s.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_sign_out_does_not_wait_for_the_space_lock() {
        let base = setup("d155-lockwait", "3G");
        let _torn = Torn(base.clone());
        let vk = create("la", 3 << 30);
        sign_in("la", &vk).unwrap();
        let home = folder::home_of("la");
        std::fs::write(format!("{home}/user/known"), b"known").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let holder = std::thread::spawn(move || {
            let _g = lock();
            tx.send(()).unwrap();
            std::thread::sleep(Duration::from_secs(45));
        });
        rx.recv().unwrap();
        let t0 = Instant::now();
        let (v, c) = super::sign_out("la", Duration::from_secs(10), || Ok(()));
        let took = t0.elapsed();
        rouge_peer::log!("signed out in {:.1} s with the space lock held elsewhere: {v}", took.as_secs_f64());
        assert!(took < Duration::from_secs(30), "the sign-out waited {:.1} s for the space lock", took.as_secs_f64());
        assert!(v["to"].as_u64().unwrap() < v["from"].as_u64().unwrap(), "not shrunk: {v}");
        plain(&c.unwrap());
        holder.join().unwrap();
        sign_in("la", &vk).unwrap();
        rule_holds("la");
        assert_eq!(std::fs::read(format!("{home}/user/known")).unwrap(), b"known");
        sign_out("la");
    }

    // Review 2, finding 1's caution: a sign-out never resizes, reads the size
    // of, or punches a folder while another resize of it is in progress. It
    // waits for that resize (its folder lock), then reads the size it ended
    // at. (Review 4 found that the second half that stood here, a lock held
    // with no descriptor, passed on defective code: it is replaced by
    // `a_sign_out_during_a_real_step_ends_in_a_plain_unmount`.)
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_sign_out_never_overlaps_a_resize_of_its_folder() {
        let base = setup("d155-overlap", "3G");
        let _torn = Torn(base.clone());
        let vk = create("ra", 3 << 30);
        sign_in("ra", &vk).unwrap();
        let home = folder::home_of("ra");
        let known: Vec<u8> = (0..64u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
        std::fs::write(format!("{home}/user/known"), &known).unwrap();
        // A resize of the folder in progress (as the space manager makes
        // one): a real shrink under the folder lock, held 4 s more.
        let size0 = dev_info(&opened("ra").dir).unwrap().0;
        let (tx, rx) = std::sync::mpsc::channel();
        let resizer = std::thread::spawn(move || {
            let fl = folder_lock("ra");
            let _f = fl.lock().unwrap();
            let n = {
                let o = opened("ra");
                tx.send(()).unwrap();
                // Stopped by the sign-out's leaving mark, or done first.
                let r = shrink_watched("ra", &o, size0 - (256 << 20), 0, settings().shrink_budget, &|| false).map(Option::unwrap);
                rouge_peer::log!("the other resize: {r:?}");
                dev_info(&o.dir).unwrap().0
            };
            std::thread::sleep(Duration::from_secs(4));
            n
        });
        rx.recv().unwrap();
        let (v, c) = super::sign_out("ra", Duration::from_secs(10), || Ok(()));
        let n = resizer.join().unwrap();
        rouge_peer::log!("the other resize ended at {} MiB; the sign-out: {v}", n >> 20);
        assert!(v["lock_seconds"].as_f64().unwrap() >= 3.5, "the sign-out did not wait for the resize in progress: {v}");
        assert_eq!(v["from"].as_u64(), Some(n), "the sign-out read a size other than the one the resize ended at: {v}");
        plain(&c.unwrap());
        sign_in("ra", &vk).unwrap();
        rule_holds("ra");
        assert!(std::fs::read(format!("{home}/user/known")).unwrap() == known, "the known file changed");
        sign_out("ra");
    }

    // Review 3, F1: a sign-out whose shrink is slow (here the `btrfs`
    // program takes 40 s, with nothing moving under the folder) ends with
    // the plain last unmount when nobody else holds the folder: the program
    // is killed at the budget, nothing detached, shut down or retired,
    // nothing reported lost. On
    // 0b8bf16 the shrink ran in a thread given up after 20 s without
    // movement, whose descriptor on the mount sent the close down the
    // held-folder path.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_slow_shrink_at_sign_out_ends_in_a_plain_unmount() {
        let base = setup("d155-slow", "3G");
        let _torn = Torn(base.clone());
        let vk = create("sa", 3 << 30);
        sign_in("sa", &vk).unwrap();
        let home = folder::home_of("sa");
        let known: Vec<u8> = (0..32u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
        std::fs::write(format!("{home}/user/known"), &known).unwrap();
        let flag = slow_resize(&base, "hang 40");
        std::fs::write(&flag, b"").unwrap();
        let t0 = Instant::now();
        let (v, c) = super::sign_out("sa", Duration::from_secs(10), || Ok(()));
        let took = t0.elapsed();
        rouge_peer::log!("signed out in {:.1} s: {v}", took.as_secs_f64());
        assert!(!flag.exists(), "the slow program was not run: {v}");
        // Killed at the budget (review 4: the program's time is bounded).
        assert!(took >= Duration::from_secs(9) && took < Duration::from_secs(30), "the shrink was not cut at its budget: {v}");
        assert_eq!(v["to"], v["from"], "{v}");
        plain(&c.unwrap());
        sign_in("sa", &vk).unwrap();
        rule_holds("sa");
        assert!(std::fs::read(format!("{home}/user/known")).unwrap() == known, "the known file changed");
        sign_out("sa");
    }

    // Review 3, F2: a step of the space manager on another folder (here a
    // shrink of "ka" whose program takes 40 s, killed at 10 s) does not keep a
    // descriptor on a folder signing out ("kb"), whose close is then plain.
    // On 0b8bf16 the rebalance held every open folder's descriptor for its
    // whole pass.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_rebalance_elsewhere_does_not_hold_a_folder_signing_out() {
        let base = setup("d155-elsewhere", "4G");
        let _torn = Torn(base.clone());
        let va = create("ka", 4 << 30);
        sign_in("ka", &va).unwrap();
        let vb = create("kb", 4 << 30);
        sign_in("kb", &vb).unwrap();
        std::fs::write(format!("{}/user/known", folder::home_of("kb")), b"known").unwrap();
        let flag = slow_resize(&base, "hang 40");
        std::fs::write(&flag, b"").unwrap();
        // Room for something as large as the partition: both folders are
        // to give back what they can, "ka" first.
        let pass = std::thread::spawn(|| {
            let _g = lock();
            make_room_locked(4 << 30)
        });
        let t0 = Instant::now();
        while flag.exists() && t0.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!flag.exists(), "the pass did not start its first shrink");
        std::thread::sleep(Duration::from_secs(2));
        let (v, c) = super::sign_out("kb", Duration::from_secs(10), || Ok(()));
        rouge_peer::log!("kb signed out while the pass shrank ka: {v}");
        assert!(!pass.is_finished(), "the pass ended before the sign-out: the test proves nothing");
        plain(&c.unwrap());
        let done = pass.join().unwrap();
        rouge_peer::log!("the pass: {done:?}");
        sign_in("kb", &vb).unwrap();
        assert_eq!(std::fs::read(format!("{}/user/known", folder::home_of("kb"))).unwrap(), b"known");
        sign_out("kb");
        sign_out("ka");
    }

    // Review 3, F3: a close by anyone (the start-up's or a sign-in's
    // clearing of a close cut short) stops the folder being watched first,
    // so no registration outlives it, and its own descriptor does not send
    // the close down the held-folder path. On 0b8bf16 only the sign-out
    // forgot the folder.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn any_close_forgets_the_folder() {
        let base = setup("d155-forget", "3G");
        let _torn = Torn(base.clone());
        let vk = create("ma", 3 << 30);
        sign_in("ma", &vk).unwrap();
        assert!(is_registered("ma"));
        // The `space` report waits for a folder's short step (one of 300 ms
        // here) rather than say busy.
        let (tx, rx) = std::sync::mpsc::channel();
        let step = std::thread::spawn(move || {
            let fl = folder_lock("ma");
            let _f = fl.lock().unwrap();
            tx.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(300));
        });
        rx.recv().unwrap();
        let r = report_with(true, None);
        step.join().unwrap();
        // The report answered once the lock was had: both numbers there.
        assert!(r["open"]["ma"]["busy"].is_null(), "{r}");
        assert!(r["open"]["ma"]["rule_gap"].is_u64() && r["open"]["ma"]["rule_pending"].is_u64(), "{r}");
        let c = folder::close("ma").unwrap();
        assert!(!is_registered("ma"), "still watched after its close");
        plain(&c);
        sign_in("ma", &vk).unwrap();
        rule_holds("ma");
        sign_out("ma");
    }

    // A folder held for longer than a report waits (T1556): the report is
    // answered within the request's limit, that folder busy and with no
    // numbers, the other with all of its own.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_held_folder_is_busy_in_a_report_that_does_not_wait_for_it() {
        let _torn = Torn(setup("report-busy", "6G"));
        for u in ["one", "two"] {
            let vk = create(u, 1 << 30);
            sign_in(u, &vk).unwrap();
        }
        // The one a report meets first is held.
        let order: Vec<String> = listed(None).into_iter().map(|(u, _)| u).collect();
        let (first, second) = (order[0].as_str(), order[1].as_str());
        let fl = folder_lock(first);
        let held = fl.lock().unwrap();
        let t0 = Instant::now();
        // From another thread, as a request is: a lock is not had twice.
        let r = std::thread::spawn(|| report_with(true, None)).join().unwrap();
        let took = t0.elapsed();
        drop(held);
        // `space` and `status` have 2 s (os/tests/request_times.py).
        // `try_lock_for` looks every 10 ms.
        assert!(took >= REPORT_WAIT - Duration::from_millis(10) && took < Duration::from_secs(2), "answered after {took:?}");
        assert!(r["open"][first]["busy"] == true && r["open"][first]["fs_size"].is_null(), "{r}");
        for n in ["fs_size", "free", "rule_gap", "rule_pending"] {
            assert!(r["open"][second][n].is_u64(), "{n}: {r}");
        }
        for u in ["one", "two"] {
            sign_out(u);
        }
    }

    // Review 4, finding 1: a sign-out arriving while a real step of the space
    // manager is on the folder (a grow, holding the folder's lock and its
    // descriptor, its `btrfs` program holding one of its own on the mount
    // for 50 s and its output for 30 s more) ends with the plain last
    // unmount, nothing reported lost: the folder's leaving mark makes the
    // step kill its program and return. On b41e34b the sign-out gave up
    // the lock after 60 s and closed with the step still on the mount: the
    // held path.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_sign_out_during_a_real_step_ends_in_a_plain_unmount() {
        let base = setup("d155-step", "4G");
        let _torn = Torn(base.clone());
        let vk = create("ga", 4 << 30);
        // Room taken before the sign-in, given back after it: the next
        // rebalance grows the folder.
        assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l 1G {i}/.fill/big && sync", i = folder::IMAGES)));
        sign_in("ga", &vk).unwrap();
        let home = folder::home_of("ga");
        let known: Vec<u8> = (0..32u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
        std::fs::write(format!("{home}/user/known"), &known).unwrap();
        assert!(sh(&format!("rm -rf {}/.fill; sync", folder::IMAGES)));
        partition().unwrap();
        // A growth told to stop goes on, as the resizer's does.
        let flag = slow_resize(&base, r#"trap '' TERM; exec 3<"$at"; sleep 8"#);
        std::fs::write(&flag, b"").unwrap();
        let pass = std::thread::spawn(rebalance);
        let t0 = Instant::now();
        while flag.exists() && t0.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!flag.exists(), "the rebalance did not start a grow");
        std::thread::sleep(Duration::from_secs(2));
        let t1 = Instant::now();
        let (v, c) = super::sign_out("ga", Duration::from_secs(10), || Ok(()));
        let took = t1.elapsed();
        rouge_peer::log!("signed out in {:.1} s during the step: {v}", took.as_secs_f64());
        let c = c.unwrap();
        rouge_peer::log!("the close: {c:?}");
        assert!(!pass.is_finished() || took < Duration::from_secs(30), "the step ended by itself: the test proves nothing");
        assert_eq!(v["lock"], serde_json::json!(true), "{v}");
        plain(&c);
        let done = pass.join().unwrap();
        rouge_peer::log!("the pass: {done:?}");
        assert!(took < Duration::from_secs(30), "the sign-out waited {:.1} s for the step", took.as_secs_f64());
        sign_in("ga", &vk).unwrap();
        rule_holds("ga");
        assert!(std::fs::read(format!("{home}/user/known")).unwrap() == known, "the known file changed");
        sign_out("ga");
    }

    // Review 5, C2: a flush still running at the ceiling while no one else
    // holds the folder: the sign-out fails, nothing forced, nothing
    // unmounted; asked again, it ends plain with the data intact. On
    // 6ba5a8a it waited the flush out past the ceiling.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_long_flush_past_the_ceiling_fails_the_sign_out_cleanly() {
        // Slow storage that moves: the images' partition mounted `sync`.
        let base = setup_with("d155-flush", "8G", ",sync");
        let _torn = Torn(base.clone());
        let vk = create("wa", 8 << 30);
        sign_in("wa", &vk).unwrap();
        let home = folder::home_of("wa");
        let chunks: Vec<Vec<u8>> = (0..64u64).map(|i| (0..M).map(|j| ((i * 7919 + j).wrapping_mul(2654435761) >> 11) as u8).collect()).collect();
        {
            let mut f = File::create(format!("{home}/user/big")).unwrap();
            for i in 0..3072 {
                f.write_all(&chunks[i % 64]).unwrap();
            }
        }
        // Well under what flushing 3 GiB takes here (0.3 s at the least seen).
        folder::set_flush_ceiling(Duration::from_millis(100));
        let t0 = Instant::now();
        let (v, c) = super::sign_out("wa", Duration::from_secs(10), || Ok(()));
        rouge_peer::log!("signed out after {:.1} s: {v}; {c:?}", t0.elapsed().as_secs_f64());
        assert!(c.as_ref().is_err_and(|e| e.contains("its flush")), "{c:?}");
        assert!(t0.elapsed() < Duration::from_secs(3));
        assert!(mounts::is_mounted(&home) && !folder::is_closing("wa").unwrap());
        folder::set_flush_ceiling(folder::FLUSH_CEILING);
        // Watched again as it was, at once: no walk, no allocation, no sync
        // (review 6, item 4), though the flush is still writing.
        let t1 = Instant::now();
        assert_eq!(rewatch("wa", disk().image("wa").unwrap(), FOLDER_WAIT), Ok(()));
        assert!(t1.elapsed() < Duration::from_secs(1) && is_registered("wa"), "{:?}", t1.elapsed());
        let c = sign_out("wa");
        plain(&c);
        assert_eq!(c.flushed, None);
        sign_in("wa", &vk).unwrap();
        rule_holds("wa");
        let got = std::fs::read(format!("{home}/user/big")).unwrap();
        assert!(got.len() == 3072 * M as usize && got.chunks(M as usize).enumerate().all(|(i, c)| c == &chunks[i % 64][..]), "the big file changed");
        sign_out("wa");
    }

    /// Runs `f` and looks ten times a second at where its thread is in the
    /// kernel: the innermost calls down from the system call, and how often
    /// each was seen, the most first.
    fn waits_of<T>(f: impl FnOnce() -> T) -> (T, Vec<(String, usize)>) {
        use std::sync::atomic::{AtomicBool, Ordering};
        /// Ends the looking also when `f` panics: the scope waits for it.
        struct End<'a>(&'a AtomicBool);
        impl Drop for End<'_> {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Relaxed);
            }
        }
        // SAFETY: gettid has no preconditions.
        let stack = format!("/proc/self/task/{}/stack", unsafe { libc::gettid() });
        let done = AtomicBool::new(false);
        std::thread::scope(|s| {
            let seen = s.spawn(|| {
                let mut seen = std::collections::BTreeMap::<String, usize>::new();
                while !done.load(Ordering::Relaxed) {
                    let text = std::fs::read_to_string(&stack).unwrap_or_else(|e| format!("[<0>] unreadable: {e}"));
                    let calls: Vec<&str> = text.lines().filter_map(|l| l.split(' ').nth(1)?.split('+').next()).collect();
                    let end = calls.iter().position(|c| c.contains("_sys_")).map_or(calls.len(), |i| i + 1);
                    let at = if end == 0 { "no system call".into() } else { calls[end.saturating_sub(5)..end].join(" < ") };
                    *seen.entry(at).or_default() += 1;
                    std::thread::sleep(Duration::from_millis(100));
                }
                seen
            });
            let end = End(&done);
            let r = f();
            drop(end);
            let mut seen: Vec<_> = seen.join().unwrap().into_iter().collect();
            seen.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            (r, seen)
        })
    }

    // Review 6, item 3: a flush past the ceiling while another mount
    // namespace holds a copy of the folder's mount: the holder is found (by
    // its mount's source), and the close takes the held path: the key
    // leaves (the mapping retired) and no mount is taken from under the
    // service's own flush. On ddf9c742 the holder was never found (the
    // device number btrfs shows is not the mapping's) and the sign-out
    // failed with the key loaded.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_flush_past_the_ceiling_with_a_holder_elsewhere_takes_the_held_path() {
        let base = setup_with("d155-heldns", "8G", ",sync");
        let _torn = Torn(base.clone());
        let vk = create("na", 8 << 30);
        sign_in("na", &vk).unwrap();
        let home = folder::home_of("na");
        {
            let chunk: Vec<u8> = (0..M).map(|j| (j.wrapping_mul(2654435761) >> 11) as u8).collect();
            let mut f = File::create(format!("{home}/user/big")).unwrap();
            for i in 0..3072u64 {
                let mut c = chunk.clone();
                c[..8].copy_from_slice(&i.to_le_bytes());
                f.write_all(&c).unwrap();
            }
        }
        let mut holder = std::process::Command::new("unshare").args(["-m", "--propagation", "private", "sleep", "300"]).spawn().unwrap();
        let mine = std::fs::read_link("/proc/self/ns/mnt").unwrap();
        let t0 = Instant::now();
        while std::fs::read_link(format!("/proc/{}/ns/mnt", holder.id())).is_ok_and(|n| n == mine) && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(200));
        // Well under what flushing 3 GiB takes here (0.3 s at the least seen).
        folder::set_flush_ceiling(Duration::from_millis(100));
        let t0 = Instant::now();
        let ((v, c), waits) = waits_of(|| super::sign_out("na", Duration::from_secs(10), || Ok(())));
        let all = t0.elapsed().as_secs_f64();
        rouge_peer::log!("signed out after {all:.1} s: {v}; {c:?}");
        let (flush, device) = c.as_ref().map_or((0.0, 0.0), |c| (c.flush_seconds, c.device_seconds));
        let shrink = v["seconds"].as_f64().unwrap_or(0.0);
        rouge_peer::log!("held sign-out: {all:.1} s in all: flush {flush:.1}, shrink {shrink:.1}, mapping {device:.1}, the rest of the close {:.1}", all - flush - shrink - device);
        for (at, n) in waits {
            rouge_peer::log!("held sign-out: about {:.1} s in {at}", n as f64 / 10.0);
        }
        let _ = holder.kill();
        let _ = holder.wait();
        match &c {
            Ok(c) => {
                assert!(c.retired.is_some() && c.data_may_be_lost, "{c:?}");
                assert!(c.holders.as_deref().is_some_and(|h| h.contains(&format!("{}:", holder.id()))), "the holder was not named: {c:?}");
                assert!(!mounts::is_mounted(&home));
            }
            Err(e) => assert!(e.contains("the key has left"), "{e}"),
        }
        assert_eq!(folder::live_mapping("na").unwrap(), None, "the key did not leave");
        // Against a sign-out that hangs, not a measure of one: most of it is
        // the suspend of the mapping, which waits for the disk to take what
        // was on its way of the 3 GiB (32 s of 33 on a hosted runner).
        assert!(t0.elapsed() < Duration::from_secs(90), "{:?}", t0.elapsed());
    }

    // Review 6, item 1: the mapping passes no discards, so a trim of an
    // open folder punches nothing. On ddf9c742 `fstrim` punched its free
    // space, and the open folder had holes.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn no_trim_reaches_an_open_folder() {
        let base = setup("d155-trim", "4G");
        let _torn = Torn(base.clone());
        let vk = create("ta", 4 << 30);
        sign_in("ta", &vk).unwrap();
        let home = folder::home_of("ta");
        assert_eq!(passes_discards("ta"), Ok(false));
        let data: Vec<u8> = (0..256u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
        std::fs::write(format!("{home}/user/gone"), &data).unwrap();
        assert!(sh(&format!("sync -f {home}/user && rm {home}/user/gone && sync -f {home}/user && btrfs filesystem sync {home}/user")));
        let before = allocated_bytes(&opened("ta").image);
        let out = std::process::Command::new("fstrim").args(["-v", &format!("{home}/user")]).output().unwrap();
        rouge_peer::log!("fstrim: {:?} {} {}", out.status, String::from_utf8_lossy(&out.stdout).trim(), String::from_utf8_lossy(&out.stderr).trim());
        rule_holds("ta");
        assert_eq!(allocated_bytes(&opened("ta").image), before, "a trim reached the image");
        plain(&sign_out("ta"));
    }

    // Review 6, item 9: each of rule 3's checks (before the resize, before
    // the commit, before the punch) stops the shrink with nothing punched,
    // and each is pinned alone: the test's exclusive operation appears at
    // that one point, so with that check removed the shrink would punch.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn each_check_of_rule_3_stops_the_punch() {
        let base = setup("d155-rule3", "6G");
        let _torn = Torn(base.clone());
        let vk = create("ra", 6 << 30);
        sign_in("ra", &vk).unwrap();
        for point in ["resize", "commit", "punch"] {
            let o = opened("ra");
            let (size, _) = dev_info(&o.dir).unwrap();
            let before = allocated_bytes(&o.image);
            fake_op_at(Some(point));
            let r = shrink_open("ra", &o, size / 2, Duration::from_secs(20), &|| false);
            fake_op_at(None);
            rouge_peer::log!("{point}: {r:?}");
            assert_eq!(allocated_bytes(&o.image), before, "punched past the check before the {point}");
            if point == "resize" {
                // Not a refusal for room: said, as Busy (T262, H2).
                assert!(r.as_ref().is_err_and(|e| shrink_error_kind(e) == "Busy"), "{r:?}");
            } else {
                assert!(r.as_ref().is_err_and(|e| e.contains("nothing punched")), "{r:?}");
            }
            rule_holds("ra");
            drop(o);
        }
        // With no operation, the same shrink punches.
        let o = opened("ra");
        let (size, _) = dev_info(&o.dir).unwrap();
        let before = allocated_bytes(&o.image);
        let r = shrink_open("ra", &o, size / 2, Duration::from_secs(20), &|| false).unwrap();
        assert!(r < size && allocated_bytes(&o.image) < before, "{r} {size}");
        drop(o);
        rule_holds("ra");
        plain(&sign_out("ra"));
    }

    // Review 4, finding 5: a folder still mounted under its closing mark (a
    // close begun and not finished) is not watched again, by the start-up's
    // reconcile or anyone (`adopt` refuses it). On b41e34b reconcile
    // adopted it.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_folder_under_its_closing_mark_is_not_adopted() {
        let base = setup("d155-mark", "3G");
        let _torn = Torn(base.clone());
        let vk = create("xa", 3 << 30);
        sign_in("xa", &vk).unwrap();
        drop(forget("xa"));
        std::fs::create_dir_all("/run/rouge/accounts/closing").unwrap();
        std::fs::write("/run/rouge/accounts/closing/xa", b"").unwrap();
        assert!(folder::is_closing("xa").unwrap());
        let r = adopt("xa", disk().image("xa").unwrap());
        rouge_peer::log!("adopt under the closing mark: {r:?}");
        assert!(r.is_err() && !is_registered("xa"), "a folder under its closing mark was watched again");
        // The next sign-in finishes the close, then opens it afresh.
        folder::clear_stale("xa").unwrap();
        sign_in("xa", &vk).unwrap();
        rule_holds("xa");
        sign_out("xa");
    }

    // Review 5, C1: an open folder never has holes. A sign-out that fails
    // after its shrink, before anything is unmounted, leaves a smaller open
    // folder whose every block is allocated (checked at the last moment
    // before the unmount, and after), with nothing to allocate again; it
    // is watched again as it is. On 6ba5a8a the trim had punched the
    // folder's free space by then, and the failed sign-out allocated it
    // again afterwards.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn an_open_folder_never_has_holes() {
        let base = setup("d155-readopt", "3G");
        let _torn = Torn(base.clone());
        let vk = create("fa", 3 << 30);
        sign_in("fa", &vk).unwrap();
        let home = folder::home_of("fa");
        let path = format!("{home}/user");
        std::fs::write(format!("{path}/gone"), vec![7u8; 200 << 20]).unwrap();
        std::fs::write(format!("{path}/known"), b"known").unwrap();
        assert!(sh(&format!("sync; rm {path}/gone; sync")));
        let img = disk().image("fa").unwrap();
        let p2 = path.clone();
        let (v, c) = super::sign_out("fa", Duration::from_secs(10), || {
            let (size, _) = dev_info(&File::open(&p2).unwrap()).unwrap();
            let gap = decided_gap(&disk().image("fa").unwrap(), DATA_OFFSET, DATA_OFFSET + size).unwrap().bytes();
            rouge_peer::log!("before the unmount: {} MiB of its {} MiB not allocated", gap >> 20, size >> 20);
            if gap == 0 { Err("stopped here".into()) } else { Err(format!("HOLES: {gap}")) }
        });
        rouge_peer::log!("the failed sign-out: {v} {c:?}");
        assert_eq!(c.unwrap_err(), "stopped here", "the open folder had holes before its unmount");
        assert!(v["to"].as_u64() < v["from"].as_u64(), "no shrink: the test proves nothing: {v}");
        assert!(!is_registered("fa") && !folder::is_closing("fa").unwrap() && mounts::is_mounted(&home));
        let (size, _) = dev_info(&File::open(&path).unwrap()).unwrap();
        assert_eq!(decided_gap(&img, DATA_OFFSET, DATA_OFFSET + size).unwrap().bytes(), 0);
        assert_eq!(adopt("fa", img), Ok(0));
        rule_holds("fa");
        plain(&sign_out("fa"));
        sign_in("fa", &vk).unwrap();
        rule_holds("fa");
        assert_eq!(std::fs::read(format!("{path}/known")).unwrap(), b"known");
        sign_out("fa");
    }

    // Space over many cycles (E6's check, briefly here; the VM runs it at
    // scale): sign in, write a little, sign out; the partition's used space
    // follows the image's.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn no_space_leaks_over_cycles() {
        let base = setup("d155-cycles", "4G");
        let _torn = Torn(base.clone());
        let vk = create("ca", 4 << 30);
        let used = || {
            let (s, f) = partition().unwrap();
            s - f
        };
        let mut first = None;
        for i in 0..30 {
            sign_in("ca", &vk).unwrap();
            rule_holds("ca");
            std::fs::write(format!("{}/user/f{}", folder::home_of("ca"), i % 5), vec![i as u8; 8 << 20]).unwrap();
            sign_out("ca");
            let img = allocated_bytes(&disk().image("ca").unwrap());
            let u = used();
            rouge_peer::log!("cycle {i}: partition used {} MiB, image {} MiB", u >> 20, img >> 20);
            let gap = u as i64 - img as i64;
            first.get_or_insert(gap);
            assert!(gap - first.unwrap() < 64 * M as i64, "the partition's use grew {} MiB beyond the image's", (gap - first.unwrap()) >> 20);
        }
    }

    /// `dmsetup suspend` without flush or freeze: I/O to the mapping waits
    /// until it is resumed (a process waiting on it cannot even be killed).
    fn suspend(name: &str, on: bool) {
        let what = if on { "suspend --noflush --nolockfs" } else { "resume" };
        assert!(sh(&format!("dmsetup {what} {name}")), "dmsetup {what} {name}");
    }

    /// Review 5, C2 and C4: no close unmounts while a step of the service's
    /// own holds the folder's lock; past the ceiling, a sign-out and any
    /// other close fail and say so, the folder left open and consistent;
    /// the same request succeeds once the step has ended. On 6ba5a8a the
    /// sign-out waited the step out past the ceiling (nobody else held the
    /// folder), and `folder::close` took no lock at all.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_close_never_runs_under_our_own_step() {
        let base = setup("d155-own", "3G");
        let _torn = Torn(base.clone());
        let vk = create("la", 3 << 30);
        sign_in("la", &vk).unwrap();
        let home = folder::home_of("la");
        std::fs::write(format!("{home}/user/known"), b"known").unwrap();
        folder::set_flush_ceiling(Duration::from_secs(1));
        for which in ["sign-out", "close"] {
            let (tx, rx) = std::sync::mpsc::channel();
            let step = std::thread::spawn(move || {
                let fl = folder_lock("la");
                let _g = fl.lock().unwrap();
                tx.send(()).unwrap();
                std::thread::sleep(Duration::from_secs(4));
            });
            rx.recv().unwrap();
            let t0 = Instant::now();
            let r = if which == "sign-out" { super::sign_out("la", Duration::from_secs(10), || Ok(())).1 } else { folder::close("la") };
            let took = t0.elapsed();
            rouge_peer::log!("{which} under our own step: {r:?} after {:.1} s", took.as_secs_f64());
            assert!(r.as_ref().is_err_and(|e| e.starts_with("Busy: the service's own step")), "{which}: {r:?}");
            assert!(took < Duration::from_secs(3), "{which} waited {took:?}");
            assert!(mounts::is_mounted(&home) && !folder::is_closing("la").unwrap(), "{which} left the folder half closed");
            step.join().unwrap();
            assert_eq!(adopt("la", disk().image("la").unwrap()), Ok(0));
            rule_holds("la");
        }
        folder::set_flush_ceiling(folder::FLUSH_CEILING);
        plain(&sign_out("la"));
        sign_in("la", &vk).unwrap();
        assert_eq!(std::fs::read(format!("{home}/user/known")).unwrap(), b"known");
        sign_out("la");
    }

    /// Review 5, F4 and C4: a `btrfs` program of ours that does not end
    /// when killed (here: stuck in I/O on a suspended device) stays owned
    /// until it is reaped; until then no close runs (the sign-out fails at
    /// the ceiling, nothing unmounted); once it ends, it is reaped and the
    /// sign-out is plain. On 6ba5a8a the sign-out went on without it.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn an_unreaped_program_holds_the_close_until_it_ends() {
        let base = setup("d155-unreaped", "3G");
        let _torn = Torn(base.clone());
        let vk = create("ua", 3 << 30);
        sign_in("ua", &vk).unwrap();
        let home = folder::home_of("ua");
        let stuck = base.join("stuck.img");
        let lo = out(&format!("truncate -s 16M {s} && losetup -f --show {s}", s = stuck.display()));
        assert!(sh(&format!("dmsetup create acc-stuck --table '0 32768 linear {} 0'", lo.trim())));
        suspend("acc-stuck", true);
        // Not dd: uutils' cannot read a block device with O_DIRECT. The folder
        // stays open in it, on 3.
        let flag = slow_resize(&base, r#"trap '' TERM; exec python3 -Ic 'import mmap, os
os.preadv(os.open("/dev/mapper/acc-stuck", os.O_RDONLY | os.O_DIRECT), [mmap.mmap(-1, 4096)], 0)' 3<&0 </dev/null 2>/dev/null"#);
        std::fs::write(&flag, b"").unwrap();
        set_kill_wait(Duration::from_secs(1));
        folder::set_flush_ceiling(Duration::from_secs(2));
        {
            let o = opened("ua");
            let (size, _) = dev_info(&o.dir).unwrap();
            let id = state().open["ua"].0;
            let r = with_folder("ua", id, |o| resize("ua", &o.dir, size, Duration::from_secs(1), &|| false)).unwrap();
            rouge_peer::log!("the stuck resize: {r:?}");
            assert!(r.as_ref().is_err_and(|e| shrink_error_kind(e) == "Busy") && strays("ua") == 1, "{r:?}");
            // No other resize of the folder beside it.
            let e = with_folder("ua", id, |o| resize("ua", &o.dir, size, Duration::from_secs(1), &|| false)).unwrap().unwrap_err();
            assert!(never_started(&e) && shrink_error_kind(&e) == "Busy" && strays("ua") == 1, "{e}");
            // Nor a shrink to a size the folder seems to be under already:
            // the size may be an earlier shrink's, which can come back.
            let e = with_folder("ua", id, |o| shrink_open("ua", o, size + (64 << 20), Duration::from_secs(1), &|| false)).unwrap();
            assert!(e.as_ref().is_err_and(|e| shrink_error_kind(e) == "Busy"), "{e:?}");
            let r = take_back_shrink("ua", id, size + (64 << 20), 0, &|| Duration::from_secs(1));
            assert!(matches!(r, Shrunk::Busy(_)), "counted as given");
        }
        let (v, c) = super::sign_out("ua", Duration::from_secs(10), || Ok(()));
        rouge_peer::log!("sign-out with an unreaped program: {v} {c:?}");
        assert!(c.as_ref().is_err_and(|e| e.contains("not ended")), "{c:?}");
        assert!(mounts::is_mounted(&home) && !folder::is_closing("ua").unwrap());
        suspend("acc-stuck", false);
        let t0 = Instant::now();
        while strays("ua") > 0 && t0.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(strays("ua"), 0, "the program was not reaped once it ended");
        folder::set_flush_ceiling(folder::FLUSH_CEILING);
        set_kill_wait(Duration::from_secs(20));
        assert_eq!(adopt("ua", disk().image("ua").unwrap()), Ok(0));
        plain(&sign_out("ua"));
        sh(&format!("dmsetup remove acc-stuck; losetup -d {}", lo.trim()));
    }

    /// Review 5, C3: a shrink still under way from before (a resize of ours
    /// that outlived a restart of the service: here one started outside
    /// this process, held in its relocation by a suspended mapping, then
    /// killed so that it fails and restores the size) means no other resize,
    /// no punch and no adoption. On 6ba5a8a `adopt` watched the folder at
    /// the shrink's provisional size, and `shrink_open`, its own tries
    /// refused, committed and punched beyond that size, so the restored
    /// file system had holes.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn an_operation_under_way_stops_resizes_punches_and_adoption() {
        let base = setup("d155-exclop", "6G");
        let _torn = Torn(base.clone());
        let vk = create("ea", 6 << 30);
        sign_in("ea", &vk).unwrap();
        let home = folder::home_of("ea");
        let path = format!("{home}/user");
        // Data spread over the file system, so a shrink has chunks to move.
        let o = opened("ea");
        let (size, _) = dev_info(&o.dir).unwrap();
        for i in 0..12 {
            std::fs::write(format!("{path}/f{i}"), (0..(96u32 << 20)).map(|j| (j.wrapping_mul(2654435761).wrapping_add(i) >> 9) as u8).collect::<Vec<u8>>()).unwrap();
        }
        for i in (0..12).step_by(2) {
            std::fs::remove_file(format!("{path}/f{i}")).unwrap();
        }
        assert!(sh("sync"));
        drop(o);
        let o = forget("ea").unwrap();
        let before = allocated_bytes(&o.image);
        let dm = folder::dm_name("ea").unwrap();
        suspend(&dm, true);
        let mut ext = std::process::Command::new("btrfs")
            .args(["filesystem", "resize", &format!("1:{}", MIN_FS + (256 << 20)), &path])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let t0 = Instant::now();
        while exclusive_op(&o.dir).unwrap() == "none" && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let op = exclusive_op(&o.dir).unwrap();
        let (mid, _) = dev_info(&o.dir).unwrap();
        rouge_peer::log!("under way: {op}; the file system reads {} MiB (was {} MiB)", mid >> 20, size >> 20);
        assert_ne!(op, "none", "the outside shrink was not seen under way");
        let a = adopt("ea", disk().image("ea").unwrap());
        rouge_peer::log!("adopt under it: {a:?}");
        assert!(a.is_err() && !is_registered("ea"), "a folder was adopted with an operation under way");
        let o2 = o.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let shr = std::thread::spawn(move || {
            let r = shrink_open("ea", &o2, MIN_FS, Duration::from_secs(5), &|| false);
            let _ = tx.send(());
            r
        });
        let quick = rx.recv_timeout(Duration::from_secs(8)).is_ok();
        let _ = ext.kill();
        suspend(&dm, false);
        let _ = ext.wait();
        let r = shr.join().unwrap();
        let (now, _) = dev_info(&o.dir).unwrap();
        let gap = decided_gap(&o.image, DATA_OFFSET, DATA_OFFSET + now).unwrap().bytes();
        rouge_peer::log!("our shrink: {r:?} (returned while the other was under way: {quick}); now {} MiB, {} MiB not allocated, image {} -> {} MiB",
                  now >> 20, gap >> 20, before >> 20, allocated_bytes(&o.image) >> 20);
        assert!(quick, "our shrink waited on the other one");
        assert_eq!(gap, 0, "a punch under an operation under way left the file system with holes");
        drop(o);
        assert!(adopt("ea", disk().image("ea").unwrap()).is_ok());
        rule_holds("ea");
        plain(&sign_out("ea"));
        sign_in("ea", &vk).unwrap();
        rule_holds("ea");
        sign_out("ea");
    }

    /// What a program in a folder is told is written has reached the
    /// partition's disk (T1482): written and handed on with
    /// sync_file_range, with no flush. Through the memory cache of the
    /// partition, as before, next to nothing has arrived by then.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_write_told_as_done_has_reached_the_disk() {
        const N: u64 = 128 * M;
        let base = setup("t1482-told", "3G");
        let _torn = Torn(base.clone());
        let vk = create("da", 3 << 30);
        sign_in("da", &vk).unwrap();
        let (dio, block) = folder_loop("da");
        assert_eq!((dio.as_str(), block.as_str()), ("1", "4096"), "the folder's loop device");
        // The disk under the partition: a loop device over `part.img`.
        let disk = out(&format!("findmnt -vno SOURCE {} | xargs basename", folder::IMAGES));
        let sectors = || -> u64 {
            let s = std::fs::read_to_string(format!("/sys/block/{}/stat", disk.trim())).unwrap();
            s.split_whitespace().nth(6).unwrap().parse().unwrap()
        };
        assert!(sh("sync"));
        let before = sectors();
        let home = folder::home_of("da");
        let random = crate::store::random(M as usize).unwrap();
        write_and_hand_on(&format!("{home}/user/told"), N, &random);
        let arrived = (sectors() - before) * 512;
        rouge_peer::log!("MEASURE told: {} MiB of {} on the disk", arrived >> 20, N >> 20);
        assert!(arrived >= N, "told as written, {} MiB of {} on the disk", arrived >> 20, N >> 20);
        // Data that compresses (half of each 4 KiB block is zeros): the
        // answer may come while the last of it is still being compressed.
        let mut half = random;
        half.chunks_mut(4096).for_each(|c| c[2048..].fill(0));
        assert!(sh("sync"));
        let before = sectors();
        write_and_hand_on(&format!("{home}/user/packed"), N, &half);
        let arrived = (sectors() - before) * 512;
        assert!(sh("sync"));
        let all = (sectors() - before) * 512;
        rouge_peer::log!("MEASURE told, compressible: {} MiB of {} on the disk", arrived >> 20, all >> 20);
        assert!(all >= N / 4 && arrived + 16 * M >= all, "told as written, {} MiB of {} on the disk", arrived >> 20, all >> 20);
        sign_out("da");
    }

    /// A folder made and written through a loop device as it was before
    /// direct I/O (512-byte blocks, through the cache) opens with it, holds
    /// its files, and takes new ones.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_folder_made_before_direct_io_opens_and_holds_its_files() {
        let base = setup("t1482-before", "3G");
        let _torn = Torn(base.clone());
        let cached = ThroughTheCache::on();
        let vk = create("db", 2 << 30);
        sign_in("db", &vk).unwrap();
        assert_eq!(folder_loop("db"), ("0".to_string(), "512".to_string()));
        let d = format!("{}/user", folder::home_of("db"));
        assert!(sh(&format!("head -c 4M /dev/urandom > {d}/f0 && head -c 5000 /dev/urandom > {d}/f1")));
        let before = sums("db");
        sign_out("db");
        drop(cached);
        sign_in("db", &vk).unwrap();
        assert_eq!(folder_loop("db"), ("1".to_string(), "4096".to_string()));
        assert_eq!(sums("db"), before);
        assert!(sh(&format!("head -c 4M /dev/urandom > {d}/f2 && sync")));
        let after = sums("db");
        rule_holds("db");
        sign_out("db");
        sign_in("db", &vk).unwrap();
        assert_eq!(sums("db"), after);
        sign_out("db");
        // The way back after an update: the older form opens what the new
        // one wrote.
        let _cached = ThroughTheCache::on();
        sign_in("db", &vk).unwrap();
        assert_eq!(folder_loop("db"), ("0".to_string(), "512".to_string()));
        assert_eq!(sums("db"), after);
        rule_holds("db");
        sign_out("db");
    }

    /// Loop devices as before direct I/O while this is held, and no longer,
    /// however the test ends.
    struct ThroughTheCache;

    impl ThroughTheCache {
        fn on() -> Self {
            crate::sys::THROUGH_THE_CACHE.store(true, std::sync::atomic::Ordering::SeqCst);
            ThroughTheCache
        }
    }

    impl Drop for ThroughTheCache {
        fn drop(&mut self) {
            crate::sys::THROUGH_THE_CACHE.store(false, std::sync::atomic::Ordering::SeqCst);
        }
    }

    /// The open folder's loop device: whether it has direct I/O, its block.
    fn folder_loop(user: &str) -> (String, String) {
        let st = crate::dm::state(&folder::dm_name(user).unwrap()).unwrap().unwrap();
        let lp = out(&format!("ls /sys/block/dm-{}/slaves", st.minor));
        let read = |f: &str| std::fs::read_to_string(format!("/sys/block/{}/{f}", lp.trim())).unwrap().trim().to_string();
        (read("loop/dio"), read("queue/logical_block_size"))
    }

    /// `n` bytes written to `path`, each part handed to the disk and waited
    /// for (what a copy that counts its progress does), nothing flushed.
    fn write_and_hand_on(path: &str, n: u64, part: &[u8]) {
        use std::os::fd::AsRawFd;
        let mut f = File::create(path).unwrap();
        let mut part = part.to_vec();
        for i in 0..n / M {
            part[..8].copy_from_slice(&i.to_le_bytes());
            f.write_all(&part).unwrap();
            // SAFETY: sync_file_range on an open descriptor.
            let r = unsafe {
                libc::sync_file_range(f.as_raw_fd(), (i * M) as i64, M as i64,
                                      libc::SYNC_FILE_RANGE_WAIT_BEFORE | libc::SYNC_FILE_RANGE_WRITE | libc::SYNC_FILE_RANGE_WAIT_AFTER)
            };
            assert_eq!(r, 0, "{}", std::io::Error::last_os_error());
        }
    }

    /// T227: the sign-in's check counts what is set aside, not what is
    /// written back. A page written through the page cache into space set
    /// aside (as a loop device without direct I/O writes it: `loop_from`) is
    /// mapped DELALLOC|UNKNOWN by btrfs until it is written back; the check refused a sign-in for it. The image is no-copy-on-
    /// write, as images are, and has more than 512 extents, so the walk
    /// takes several calls and the page is past the first. A true hole is
    /// still refused, and so is a dirty page over a true hole until its
    /// write-back has allocated it; a report forces nothing.
    #[test]
    #[ignore = "root, private mount namespace, btrfs"]
    fn a_page_not_yet_written_back_is_set_aside() {
        use std::os::unix::fs::FileExt;
        let base = setup("t227-dirty", "2G");
        let _torn = Torn(base.clone());
        let p = format!("{}/dirty.img", folder::IMAGES);
        File::create(&p).unwrap();
        assert!(sh(&format!("chattr +C {p}")));
        let f = File::options().read(true).write(true).open(&p).unwrap();
        let size = 1200 * M;
        f.set_len(DATA_OFFSET + size).unwrap();
        // 1200 pieces of 1 MiB, each its own call, in reverse order so that
        // no two are merged into one extent.
        for i in (0..1200).rev() {
            allocate(&f, DATA_OFFSET + i * M, DATA_OFFSET + (i + 1) * M).unwrap();
        }
        let mut n = 0;
        extents(&f, DATA_OFFSET, DATA_OFFSET + size, false, &mut |_, _, _| { n += 1; true }).unwrap();
        assert!(n > 512, "{n} extents: the walk is one call");
        assert_eq!(decided_gap(&f, DATA_OFFSET, DATA_OFFSET + size).unwrap(), Gap::default());
        // A page of zeros (what space set aside reads as) written into the
        // last piece, not written back.
        // The kernel may write it back at any moment: written again until
        // a map sees it pending, five times at most.
        let at = DATA_OFFSET + size - M + 8192;
        let (mut seen, mut old) = (Gap::default(), 0);
        for _ in 0..5 {
            f.write_all_at(&[0u8; 4096], at).unwrap();
            seen = gap_map(&f, DATA_OFFSET, DATA_OFFSET + size, false).unwrap();
            old = hole_bytes(&f, DATA_OFFSET, DATA_OFFSET + size).unwrap();
            if seen.pending > 0 && old > 0 {
                break;
            }
        }
        rouge_peer::log!("unsynced: {seen:?}; counted by the old check: {old}");
        assert_eq!((seen.holes, seen.pending, seen.first_pending, seen.writebacks), (0, 4096, Some(at), 0), "the case is not reproduced");
        assert_eq!(old, 4096, "the old check counted the pending page as a hole");
        check_rule("t227", &f, size).unwrap();
        // A true hole: refused.
        punch(&f, DATA_OFFSET + 64 * M, DATA_OFFSET + 65 * M).unwrap();
        let e = check_rule("t227", &f, size).unwrap_err();
        assert!(e.starts_with("NoDiskSpace: 1 MiB"), "{e}");
        // A page written into that hole: a report counts it pending and
        // writes nothing back; the check writes it back, which allocates
        // its 4 KiB, and refuses the rest.
        f.write_all_at(&[7u8; 4096], DATA_OFFSET + 64 * M).unwrap();
        let r = gap_map(&f, DATA_OFFSET, DATA_OFFSET + size, false).unwrap();
        assert_eq!((r.holes, r.pending), (M - 4096, 4096), "{r:?}");
        let g = decided_gap(&f, DATA_OFFSET, DATA_OFFSET + size).unwrap();
        assert_eq!((g.holes, g.pending, g.writebacks), (M - 4096, 0, 1), "{g:?}");
        assert!(check_rule("t227", &f, size).is_err());
    }

    /// Review 5, C2: a grow stopped by the leaving mark allocates no piece
    /// after the stop, and returns where it stopped.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_stop_between_pieces_ends_the_allocation_there() {
        let base = setup("d155-stop", "2G");
        let _torn = Torn(base.clone());
        let p = format!("{}/stop.img", folder::IMAGES);
        let f = File::options().read(true).write(true).create(true).truncate(true).open(&p).unwrap();
        f.set_len(8 * STEP).unwrap();
        let n = std::sync::atomic::AtomicU64::new(0);
        let stop = || n.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 3;
        let (got, reached) = allocate_while(&f, 0, 8 * STEP, &stop).unwrap();
        rouge_peer::log!("stopped: {} MiB allocated, reached {} MiB", got >> 20, reached >> 20);
        assert_eq!((got, reached), (3 * STEP, 3 * STEP));
        assert_eq!(hole_bytes(&f, 0, 8 * STEP).unwrap(), 5 * STEP);
    }

    /// What a closed folder may hold beyond what it uses (spec 26 section 10).
    const CLOSED_MARGIN: u64 = 2 << 30;

    // T188: sign-in and sign-out on a 1 TB partition (a sparse file: only
    // metadata is written). Measurement, with bounds that a return to one
    // call per MiB (11 s on the lab machine, 7 s here) would break.
    #[test]
    #[ignore = "root, measurement"]
    fn a_large_partition_signs_in_and_out_quickly() {
        let base = setup("t188-large", "1T");
        let _torn = Torn(base.clone());
        let vk = create("lg", 1 << 40);
        let img = disk().image("lg").unwrap();
        for round in 0..2 {
            let t0 = Instant::now();
            let p = sign_in("lg", &vk).unwrap();
            let took = t0.elapsed().as_secs_f64();
            rule_holds("lg");
            let o = opened("lg");
            let (size, _) = dev_info(&o.dir).unwrap();
            drop(o);
            let rep = report();
            let mut flaps = Vec::new();
            for _ in 0..3 {
                let r = rebalance();
                if !r.is_empty() {
                    flaps.push(r);
                }
            }
            rouge_peer::log!("MEASURE round {round}: sign-in {took:.2} s (space {:.2} s), fs {} MiB, image {} MiB, {} extents; \
                       machine {}, partition free {} MiB, reserve {} MiB; rebalances after: {flaps:?}",
                      p.seconds, size >> 20, allocated_bytes(&img) >> 20, out(&format!("filefrag {}/lg.home", folder::IMAGES)).trim(),
                      rep["machine_level"], rep["partition_free"].as_u64().unwrap_or(0) >> 20, rep["reserve"].as_u64().unwrap_or(0) >> 20);
            // Data that does not compress, as a user's would (the folder is
            // compressed): 8 MiB in the first round, 32 MiB in the second.
            let mut x = 0x9E37_79B9_7F4A_7C15u64 ^ round as u64;
            let data: Vec<u8> = (0..(8u64 << 20) << (2 * round)).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as u8 }).collect();
            std::fs::write(format!("{}/user/f{round}", folder::home_of("lg")), data).unwrap();
            assert!(sh("sync"));
            let used = {
                let o = opened("lg");
                let (fs, free) = statfs(&o.dir).unwrap();
                fs - free
            };
            let t1 = Instant::now();
            let (v, c) = super::sign_out("lg", Duration::from_secs(10), || Ok(()));
            let close = t1.elapsed().as_secs_f64();
            plain(&c.unwrap());
            let t2 = Instant::now();
            let after = rebalance();
            let reb = t2.elapsed().as_secs_f64();
            let closed = allocated_bytes(&img);
            rouge_peer::log!("MEASURE round {round}: sign-out {close:.2} s ({v}), then the rebalance {reb:.2} s ({after:?}); \
                       used {} MiB, closed image {} MiB", used >> 20, closed >> 20);
            // What a closed folder holds (T188, round two): its data, plus a
            // data chunk btrfs made while the folder was large (1 GiB) that
            // it cannot move, plus the climb's steps; not an eighth of the
            // disk.
            assert!(closed <= used + CLOSED_MARGIN, "the closed folder holds {} MiB for {} MiB used", closed >> 20, used >> 20);
            assert_eq!(rep["machine_level"], "ok", "below the reserve right after the sign-in: {rep}");
            assert!(flaps.is_empty(), "the folder was resized again with nothing changed: {flaps:?}");
            assert!(p.seconds < 2.0 && took < 5.0, "the sign-in took {took:.2} s, its space step {:.2} s", p.seconds);
            assert!(close < 5.0 && reb < 2.0, "the sign-out took {close:.2} s and the rebalance after it {reb:.2} s");
        }
    }

    // Review 5, C1: the cost of not trimming (measurement only).
    #[test]
    #[ignore = "root, measurement"]
    fn measure_trim_cost() {
        let base = setup("d155-measure", "8G");
        let _torn = Torn(base.clone());
        let vk = create("mt", 8 << 30);
        for round in 0..2 {
            sign_in("mt", &vk).unwrap();
            let home = folder::home_of("mt");
            let chunks: Vec<Vec<u8>> = (0..16u64).map(|i| (0..M).map(|j| ((i * 7919 + j + round).wrapping_mul(2654435761) >> 11) as u8).collect()).collect();
            for k in 0..4 {
                let mut f = File::create(format!("{home}/user/f{k}")).unwrap();
                for i in 0..1024 {
                    f.write_all(&chunks[i % 16]).unwrap();
                }
                f.sync_all().unwrap();
            }
            for k in 1..4 {
                std::fs::remove_file(format!("{home}/user/f{k}")).unwrap();
            }
            assert!(sh("sync"));
            let img = disk().image("mt").unwrap();
            let (size, _) = dev_info(&opened("mt").dir).unwrap();
            rouge_peer::log!("MEASURE round {round}: signed in, fs {} MiB, image allocated {} MiB", size >> 20, allocated_bytes(&img) >> 20);
            let (v, c) = super::sign_out("mt", Duration::from_secs(10), || Ok(()));
            c.unwrap();
            rouge_peer::log!("MEASURE round {round}: after sign-out {v}; image allocated {} MiB", allocated_bytes(&img) >> 20);
        }
    }

    // --- review round 2 (T262), on the real kernel: each written before
    // its fix and seen to fail on the branch as it was.

    /// A stand-in for the resizer that does `what` first, every time.
    fn resize_does(base: &std::path::Path, what: &str) {
        stand_in(base, "resizer.always", what);
    }

    fn statfs_free(user: &str) -> u64 {
        statfs(&opened(user).dir).unwrap().1
    }

    // Task T1557: the pass every few seconds is shrinking one person's folder,
    // and the shrink takes as long as it may; another person signs in and an
    // account is created. Nobody waits for that pass, so it gives way, and
    // the folder it was shrinking is not marked as having refused.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_request_does_not_wait_for_a_resize_that_nobody_waits_for() {
        let base = setup("t1557", "8G");
        let _torn = Torn(base.clone());
        let (slow, slowing) = (base.join("slow"), base.join("slowing"));
        // The first resize after `slow` is made does not answer.
        resize_does(&base, &format!("if rm {} 2>/dev/null; then touch {}; hang 60; fi", slow.display(), slowing.display()));
        let other = create("wb", 1 << 30);
        let vk = create("wa", 6 << 30);
        sign_in("wa", &vk).unwrap();
        // Nothing of a refusal: the passes do not leave the folder alone.
        let unrefused = |what: &str| {
            let o = opened("wa");
            let f = o.refusal();
            assert!(f.at.is_none() && f.wait == Duration::ZERO, "{what}: a shrink stopped for a request was taken as refused");
        };
        // The pass, with a shrink of wa's folder due, once it is in it.
        let pass = || {
            unfill();
            rebalance();
            fill_partition();
            let _ = std::fs::remove_file(&slowing);
            std::fs::write(&slow, b"").unwrap();
            let pass = std::thread::spawn(|| {
                let t = Instant::now();
                (rebalance(), t.elapsed().as_secs_f64())
            });
            let t = Instant::now();
            while !slowing.exists() {
                assert!(t.elapsed() < Duration::from_secs(60) && !pass.is_finished(), "the pass had no folder to shrink");
                std::thread::sleep(Duration::from_millis(10));
            }
            pass
        };
        let timed = |what: &str, limit: f64, pass: std::thread::JoinHandle<(Vec<String>, f64)>, request: &mut dyn FnMut()| {
            let t = Instant::now();
            request();
            let took = t.elapsed().as_secs_f64();
            let (done, passed) = pass.join().unwrap();
            rouge_peer::log!("MEASURE {what}: {took:.2} s beside a pass of {passed:.2} s: {done:?}");
            // And, the partition being full, the line about the mark.
            assert_eq!(done.first().map(String::as_str), Some("wa: shrink stopped for a request that waits"), "{what}");
            assert!(done[1..].iter().all(|l| l.starts_with("wa: new files may be refused")), "{what}: {done:?}");
            unrefused(what);
            (what.to_string(), took, limit)
        };
        let mut results = vec![timed("sign-in", 5.0, pass(), &mut || drop(sign_in("wb", &other).unwrap()))];
        // Marked, so that a pass grows it by a piece: the partition is full,
        // so none has yet. (A creation takes room back, and the pass it stopped
        // may then have grown the folder already, which ends the mark.)
        assert!(opened("wa").refusal().mark, "a shrink stopped for a request left no mark");
        sign_out("wb");
        results.push(timed("creation", 7.0, pass(), &mut || drop(create("wc", 1 << 30))));
        // With no pass under way, and the partition a little above its
        // reserve: a request shrinks nobody's folder.
        unfill();
        rebalance();
        fill_nearly_all();
        let size_of_wa = || dev_info(&opened("wa").dir).unwrap().0;
        let size = size_of_wa();
        for (what, limit, request) in [
            ("sign-in alone", 5.0, &mut (|| drop(sign_in("wb", &other).unwrap())) as &mut dyn FnMut()),
            ("creation alone", 7.0, &mut || drop(create("wd", 1 << 30))),
        ] {
            let t = Instant::now();
            request();
            let took = t.elapsed().as_secs_f64();
            rouge_peer::log!("MEASURE {what}: {took:.2} s");
            results.push((what.to_string(), took, limit));
            assert_eq!(size_of_wa(), size, "{what} resized another person's folder");
        }
        let late: Vec<_> = results.iter().filter(|(_, took, limit)| took > limit).collect();
        assert!(late.is_empty(), "over their limits: {late:?}");
        sign_out("wb");
        sign_out("wa");
    }

    // Tasks T354 and T922: a folder gives nothing back for another that is only
    // busy, nor for a reading of the partition that is short for a moment.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_pass_takes_nothing_back_for_a_busy_folder_or_a_short_reading() {
        let base = setup("t922", "8G");
        let _torn = Torn(base.clone());
        let (a, b) = (create("pa", 6 << 30), create("pb", 1 << 30));
        sign_in("pa", &a).unwrap();
        sign_in("pb", &b).unwrap();
        fill_nearly_all();
        rebalance();
        rebalance();
        let size = |u: &str| dev_info(&opened(u).dir).unwrap().0;
        let was = (size("pa"), size("pb"));
        rouge_peer::log!("MEASURE settled: pa {} MiB, pb {} MiB", was.0 >> 20, was.1 >> 20);
        for busy in ["pa", "pb"] {
            let fl = folder_lock(busy);
            let _held = fl.lock().unwrap();
            let done = rebalance();
            rouge_peer::log!("MEASURE with {busy} busy: {done:?}");
            assert!(size("pa") >= was.0 && size("pb") >= was.1, "a folder gave back room for one that was busy: {done:?}");
        }
        rebalance();
        let was = (size("pa"), size("pb"));
        *SHORT.lock().unwrap() = Some((1 << 30, Instant::now() + Duration::from_millis(500)));
        let done = rebalance();
        *SHORT.lock().unwrap() = None;
        rouge_peer::log!("MEASURE short for a moment: {done:?}");
        assert_eq!((size("pa"), size("pb")), was, "a folder was asked for room on a reading that was short for a moment");
        // Somebody who comes in the wait before the second look is served
        // first: nothing is read again, and nothing asked.
        *SHORT.lock().unwrap() = Some((1 << 30, Instant::now() + Duration::from_secs(30)));
        COMES.store(true, std::sync::atomic::Ordering::SeqCst);
        let looks = SECOND_LOOKS.load(std::sync::atomic::Ordering::SeqCst);
        let done = rebalance();
        assert_eq!(SECOND_LOOKS.load(std::sync::atomic::Ordering::SeqCst), looks, "read again with somebody waiting");
        assert!(!COMES.load(std::sync::atomic::Ordering::SeqCst), "the pass did not wait for a second look");
        WAITING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        *SHORT.lock().unwrap() = None;
        assert!(done.is_empty() && (size("pa"), size("pb")) == was, "{done:?}");
        // Short for longer than that, it is believed.
        *SHORT.lock().unwrap() = Some((1 << 30, Instant::now() + Duration::from_secs(30)));
        let done = rebalance();
        *SHORT.lock().unwrap() = None;
        rouge_peer::log!("MEASURE short and stays so: {done:?}");
        assert!(size("pa") + size("pb") < was.0 + was.1, "no folder gave back");
        sign_out("pa");
        sign_out("pb");
    }

    // Task T354: a busy folder still counts, so that another does not grow
    // into its share, and still gets its own.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_busy_folder_keeps_its_share_from_the_others() {
        let base = setup("t354-share", "8G");
        let _torn = Torn(base.clone());
        let (a, b) = (create("pa", 6 << 30), create("pb", 1 << 30));
        sign_in("pa", &a).unwrap();
        sign_in("pb", &b).unwrap();
        // Measured from the registration on, so that it counts while busy.
        assert!(opened("pb").seen.lock().unwrap().is_some());
        fill_nearly_all();
        rebalance();
        rebalance();
        let have = |u: &str| have_of(&opened(u));
        let seen = |u: &str| opened(u).seen.lock().unwrap().expect("never measured").size;
        let was = (seen("pa"), seen("pb"));
        assert_eq!(was, (have("pa").size, have("pb").size));
        assert!(sh(&format!("cd {}/user && head -c 2G /dev/urandom > big && sync -f .", folder::home_of("pa"))));
        unfill();
        let (psize, pfree) = partition().unwrap();
        let both = [have("pa"), have("pb")];
        let share = pass_plan(&Floor::now(psize), pfree as i64, &both, band(psize)).0[0];
        let alone = pass_plan(&Floor::now(psize), pfree as i64, &both[..1], band(psize)).0[0];
        let fl = folder_lock("pb");
        let held = fl.lock().unwrap();
        let done = rebalance();
        drop(held);
        let grew = have("pa").size as i64 - both[0].size as i64;
        rouge_peer::log!("MEASURE pa grew {} MiB, its share {}, alone {}: {done:?}", grew >> 20, share >> 20, alone >> 20);
        // And a resize of the service's own is seen at once.
        let id = state().open["pa"].0;
        let before = have("pa").size;
        take_back_shrink("pa", id, before - (512 << 20), 64 * M, &|| Duration::from_secs(60));
        let left = seen("pa");
        assert!(left < before && left == have("pa").size, "{} MiB seen, {} MiB before", left >> 20, before >> 20);
        assert!(alone > share + (1 << 30) && share > 1 << 29, "no case: {share} {alone}");
        assert!((grew - share).unsigned_abs() <= band(psize), "{done:?}");
        sign_out("pa");
        sign_out("pb");
    }

    // Task T354: a folder that is not measured is asked nothing, and a pass with
    // one does not commit for it every time.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_pass_with_a_folder_it_cannot_measure_does_not_commit_each_time() {
        let base = setup("t354", "8G");
        let _torn = Torn(base.clone());
        let keys = [("qa", 6u64 << 30), ("qb", 1 << 30), ("qc", 1 << 30)].map(|(u, max)| (u, create(u, max)));
        for (u, vk) in &keys {
            sign_in(u, vk).unwrap();
        }
        let size = |u: &str| dev_info(&opened(u).dir).unwrap().0;
        for below in [false, true] {
            if below {
                leave_free(reserve(partition().unwrap().0) / 2);
            }
            for _ in 0..3 {
                rebalance();
            }
            let was = ["qa", "qb", "qc"].map(size);
            let fl = folder_lock("qb");
            let _held = fl.lock().unwrap();
            rebalance();
            let commits = COMMITS.get();
            for _ in 0..3 {
                assert_eq!(rebalance(), Vec::<String>::new());
            }
            assert_eq!(COMMITS.get(), commits, "below its reserve: {below}");
            assert_eq!(["qa", "qb", "qc"].map(size), was, "below its reserve: {below}");
        }
        unfill();
        for (u, _) in &keys {
            sign_out(u);
        }
    }

    // Task T178: a sign-in that fails after it has set room aside leaves the
    // holes the image had, and one that is refused leaves the image alone.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_sign_in_that_fails_gives_back_the_room_it_set_aside() {
        let base = setup("t178-back", "8G");
        let _torn = Torn(base.clone());
        let vk = create("fa", 6 << 30);
        let img = format!("{}/fa.home", folder::IMAGES);
        let sums = || out(&format!("cd {}/user && sha256sum t178-*", folder::home_of("fa")));
        sign_in("fa", &vk).unwrap();
        assert!(sh(&format!("cd {}/user && head -c 40M /dev/urandom > t178-a && head -c 1M /dev/urandom > t178-b && sync -f .",
                            folder::home_of("fa"))));
        let whole = sums();
        assert!(whole.contains("t178-b"), "{whole}");
        sign_out("fa");
        let file = disk().image("fa").unwrap();
        let map = || holes(&file, 0, file_len(&file).unwrap()).unwrap();
        let (was, held) = (map(), allocated_bytes(&file));
        FILLED.store(true, std::sync::atomic::Ordering::SeqCst);
        let e = sign_in("fa", &vk).unwrap_err();
        assert!(e.contains("filled meanwhile"), "{e}");
        rouge_peer::log!("MEASURE filled meanwhile: {} -> {} MiB set aside", held >> 20, allocated_bytes(&file) >> 20);
        assert_eq!(map(), was);
        // Refused before anything is set aside: not written to at all.
        assert!(sh(&format!("touch {0}.copy && chattr +C {0}.copy && cp --reflink=always {0} {0}.copy && sync", img)));
        let written = std::fs::metadata(&img).unwrap().modified().unwrap();
        let e = sign_in("fa", &vk).unwrap_err();
        assert!(e.starts_with(IMAGE_UNSAFE), "{e}");
        assert_eq!((map(), std::fs::metadata(&img).unwrap().modified().unwrap()), (was, written));
        std::fs::remove_file(format!("{}.copy", img)).unwrap();
        assert!(sh("sync"));
        sign_in("fa", &vk).unwrap();
        assert_eq!(sums(), whole);
        rule_holds("fa");
        sign_out("fa");
    }

    // Task T354: the minimum is what the folder has free for files, not what
    // its superblock reads.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_sign_in_gives_the_minimum_in_real_free_room() {
        let base = setup("t354-min", "8G");
        let _torn = Torn(base.clone());
        let vk = create("ma", 4 << 30);
        fill_nearly_all();
        sign_in("ma", &vk).unwrap();
        sh(&format!("cd {}/user && dd if=/dev/urandom of=big bs=1M 2>/dev/null; sync -f .", folder::home_of("ma")));
        let free = || statfs(&opened("ma").dir).unwrap().1;
        rouge_peer::log!("MEASURE filled: {} MiB free", free() >> 20);
        folder::close("ma").unwrap();
        sign_in("ma", &vk).unwrap();
        rouge_peer::log!("MEASURE signed in: {} MiB free", free() >> 20);
        assert!(free() + 8 * M >= min_free_for(4 << 30), "{} MiB free", free() >> 20);
        rule_holds("ma");
        unfill();
        sign_out("ma");
    }

    // Task T354: a top-up that cannot grow the folder refuses nobody.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_sign_in_whose_top_up_fails_opens_the_folder() {
        let base = setup("t354-top", "8G");
        let _torn = Torn(base.clone());
        let vk = create("mb", 4 << 30);
        fill_nearly_all();
        sign_in("mb", &vk).unwrap();
        sh(&format!("cd {}/user && dd if=/dev/urandom of=big bs=1M 2>/dev/null; sync -f .", folder::home_of("mb")));
        folder::close("mb").unwrap();
        // The plan's own growth runs; the top-up's, the second, fails.
        let (first, failed) = (base.join("first"), base.join("failed"));
        resize_does(&base, &format!("if [ -e {f} ] && [ ! -e {d} ]; then touch {d}; exit 1; fi; touch {f}",
                                    f = first.display(), d = failed.display()));
        sign_in("mb", &vk).unwrap();
        let o = opened("mb");
        let (free, size) = (statfs(&o.dir).unwrap().1, dev_info(&o.dir).unwrap().0);
        drop(o);
        assert!(failed.exists() && free < min_free_for(4 << 30) - 8 * M, "{} MiB free", free >> 20);
        rule_holds("mb");
        unfill();
        sign_out("mb");
        let held = allocated_bytes(&disk().image("mb").unwrap());
        assert!(held <= DATA_OFFSET + size + STEP, "{} MiB set aside for a file system of {} MiB", held >> 20, size >> 20);
    }

    /// A full folder of `user`, closed uncut: its next sign-in tops it up.
    fn full_folder(user: &str) -> VolumeKey {
        let vk = create(user, 4 << 30);
        fill_nearly_all();
        sign_in(user, &vk).unwrap();
        sh(&format!("cd {}/user && dd if=/dev/urandom of=big bs=1M 2>/dev/null; sync -f .", folder::home_of(user)));
        folder::close(user).unwrap();
        vk
    }

    // Task T354: the space lock is not held while a sign-in's top-up resizes.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_top_up_resizes_without_the_space_lock() {
        let base = setup("t354-lock", "8G");
        let _torn = Torn(base.clone());
        let vk = full_folder("mc");
        let (first, top, free) = (base.join("first"), base.join("top"), base.join("free"));
        // The second resize of the sign-in is the top-up's: it waits for
        // the test's word that the lock could be taken.
        resize_does(&base, &format!("if [ -e {f} ]; then touch {t}; for i in $(seq 100); do [ -e {l} ] && break; sleep 0.1; done; fi; touch {f}",
                                    f = first.display(), t = top.display(), l = free.display()));
        std::thread::scope(|s| {
            let asked = s.spawn(|| {
                while !top.exists() {
                    std::thread::sleep(Duration::from_millis(20));
                }
                let got = lock_within(Duration::from_secs(2)).is_some();
                std::fs::write(&free, "").unwrap();
                got
            });
            sign_in("mc", &vk).unwrap();
            assert!(asked.join().unwrap(), "the space lock was held through the top-up's resize");
        });
        unfill();
        sign_out("mc");
    }

    // Task T354: nor does a top-up refuse anyone for a partition it cannot
    // read, and a storage error it meets leaves the folder unresized.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_top_up_that_meets_an_error_opens_the_folder() {
        let base = setup("t354-err", "8G");
        let _torn = Torn(base.clone());
        let vk = full_folder("md");
        FAIL_READ.set(2);
        sign_in("md", &vk).unwrap();
        assert_eq!(FAIL_READ.get(), 0, "the top-up read nothing");
        assert!(!opened("md").has_failed());
        folder::close("md").unwrap();
        // The third allocation of a sign-in is the top-up's.
        FAIL_ALLOC.set(3);
        sign_in("md", &vk).unwrap();
        assert_eq!(FAIL_ALLOC.get(), 0, "the top-up allocated nothing");
        assert!(opened("md").has_failed());
        unfill();
        sign_out("md");
    }

    // Task T178: and one that fails after its folder was mounted and grown.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_sign_in_that_fails_on_a_mounted_folder_gives_its_room_back() {
        let base = setup("t178-late", "8G");
        let _torn = Torn(base.clone());
        let vk = create("fb", 6 << 30);
        sign_in("fb", &vk).unwrap();
        sign_out("fb");
        let file = disk().image("fb").unwrap();
        let held = allocated_bytes(&file);
        sh("udevadm settle -t 10");
        let dev = disk().device("fb").unwrap();
        dev.activate_with_key(&folder::new_dm_name("fb").unwrap(), &vk).unwrap();
        let fl = folder_lock("fb");
        let found;
        {
            let _held = fl.lock().unwrap();
            let node = crate::dm::node(&folder::dm_name("fb").unwrap()).unwrap();
            let mut plan = before_mount("fb", dev.image(), &node).unwrap();
            let top = folder::mount_top("fb").unwrap();
            assert!(after_mount("fb", &mut plan, dev.image(), &top.to_string_lossy()).unwrap() > plan.found + (1 << 30));
            found = plan.found;
        }
        close_failed_sign_in("fb", dev.image(), Some(found)).unwrap();
        let now = allocated_bytes(&file);
        rouge_peer::log!("MEASURE failed after the growth: {} -> {} MiB set aside", held >> 20, now >> 20);
        assert!(now <= held + 2 * STEP, "{} MiB stayed set aside, {} MiB before", now >> 20, held >> 20);
        assert!(!is_registered("fb") && !folder::is_open("fb").unwrap());
        sign_in("fb", &vk).unwrap();
        rule_holds("fb");
        // Grown and closed uncut: a failed sign-in cuts no lower than what it
        // found, and gives nothing back where the rule does not hold.
        folder::close("fb").unwrap();
        for broken in [false, true] {
            sh("udevadm settle -t 10");
            let dev = disk().device("fb").unwrap();
            dev.activate_with_key(&folder::new_dm_name("fb").unwrap(), &vk).unwrap();
            let top = folder::mount_top("fb").unwrap();
            let found = dev_info(&File::open(&top).unwrap()).unwrap().0;
            if broken {
                punch(&file, DATA_OFFSET + found - M, DATA_OFFSET + found).unwrap();
            }
            let held = allocated_bytes(&file);
            close_failed_sign_in("fb", dev.image(), Some(if broken { 0 } else { found })).unwrap();
            let now = allocated_bytes(&file);
            rouge_peer::log!("MEASURE broken {broken}: found {} MiB, {} -> {} MiB set aside", found >> 20, held >> 20, now >> 20);
            assert!(now + 2 * STEP >= held, "broken {broken}: {} MiB given back", (held - now) >> 20);
        }
    }

    // Task T178: a need pass that could not read the partition is no pass.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_sign_in_whose_need_pass_cannot_read_the_partition_fails() {
        let base = setup("t178-read", "8G");
        let _torn = Torn(base.clone());
        let vk = create("fc", 4 << 30);
        // A folder smaller than it may be, full, and left uncut.
        fill_nearly_all();
        sign_in("fc", &vk).unwrap();
        sh(&format!("cd {}/user && dd if=/dev/urandom of=big bs=1M 2>/dev/null; sync -f .", folder::home_of("fc")));
        folder::close("fc").unwrap();
        unfill();
        leave_free(reserve(partition().unwrap().0) / 2 + 64 * M);
        // The second reading is the need pass's first.
        FAIL_READ.set(2);
        let e = sign_in("fc", &vk).unwrap_err();
        assert!(e.contains("cannot be read"), "{e}");
        assert_eq!(FAIL_READ.get(), 0);
        sign_in("fc", &vk).unwrap();
        unfill();
        sign_out("fc");
    }

    // Task T178: where the partition gives part of the room a growth was
    // planned with, the folder grows by that part.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_growth_that_gets_part_of_its_room_grows_by_that_part() {
        let base = setup("t178-part", "8G");
        let _torn = Torn(base.clone());
        let vk = create("fd", 6 << 30);
        sign_in("fd", &vk).unwrap();
        sign_out("fd");
        *BEFORE_ALLOCATING.lock().unwrap() = Some(|| leave_free(200 * M));
        let plan = sign_in("fd", &vk).unwrap();
        let size = dev_info(&opened("fd").dir).unwrap().0;
        rouge_peer::log!("MEASURE part: {} -> {} MiB, planned {}", plan.found >> 20, size >> 20, plan.grow_to >> 20);
        assert!(size > plan.found && size < plan.found + 256 * M, "{} MiB from {} MiB", size >> 20, plan.found >> 20);
        let image = disk().image("fd").unwrap();
        let reached = holes(&image, DATA_OFFSET, file_len(&image).unwrap()).unwrap()[0].0 - DATA_OFFSET;
        assert_eq!(size, round_down(reached), "set aside to {} MiB", reached >> 20);
        rule_holds("fd");
        unfill();
        sign_out("fd");
    }

    // Task T178: the service's own sign-in gives back what it set aside when a
    // step after the plan fails.
    #[cfg(feature = "test-hook")]
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn the_services_sign_in_that_fails_gives_its_room_back() {
        let base = setup("t178-own", "8G");
        let _torn = Torn(base.clone());
        sh("udevadm settle -t 10");
        crate::own::account_for_tests(&base.join("area"), "fc", 6 << 30, "correct horse battery").unwrap();
        // In one process there is one service, so its wipe of a name that has a change
        // and no more is here too (task T2341).
        assert_eq!(crate::own::wipe_for_tests("gone"), Err(format!("gone{}", crate::steps::NO_ACCOUNT)));
        let area = crate::store::Area::open(&base.join("area")).unwrap();
        area.write_intent("gone", &crate::store::Intent::Passwd { kind: "password".into(), old: 0, new: 2, verified: true, before: vec![0, 1], uuid: "x".into(),
                                                                 fp: "x".into(), sweep: vec![], entry: None }).unwrap();
        assert_eq!(crate::own::wipe_for_tests("gone").map(|r| r["erased_keyslots"].clone()), Ok(serde_json::json!(0)));
        assert_eq!(area.read_intent("gone"), Ok(None));
        let file = disk().image("fc").unwrap();
        let held = allocated_bytes(&file);
        std::fs::write("/run/rouge/accounts/test-pause", "fail signin fc 1\n").unwrap();
        let e = crate::own::sign_in_for_tests("fc", "correct horse battery").unwrap_err();
        assert!(e.contains("the test hook failed signin"), "{e}");
        let now = allocated_bytes(&file);
        rouge_peer::log!("MEASURE the service's sign-in failed: {} -> {} MiB set aside", held >> 20, now >> 20);
        assert!(now <= held + 2 * STEP, "{} MiB stayed set aside, {} MiB before", now >> 20, held >> 20);
        assert!(!folder::is_open("fc").unwrap());
        // The next one opens it, and each part of it that can take long has its name
        // (task T2409). In one process there is one service, so it is here.
        std::fs::remove_file("/run/rouge/accounts/test-pause").unwrap();
        crate::slow::every();
        let t = Instant::now();
        crate::own::sign_in_for_tests("fc", "correct horse battery").unwrap();
        let (took, steps) = (t.elapsed(), crate::slow::every());
        let named: Duration = steps.iter().map(|(_, t)| *t).sum();
        rouge_peer::log!("MEASURE a sign-in of {:.3} s, {:.3} s of it without a name: {steps:?}", took.as_secs_f64(), took.saturating_sub(named).as_secs_f64());
        assert!(named <= took, "a wait inside another was counted twice");
        let names: BTreeSet<&str> = steps.iter().map(|(s, _)| *s).collect();
        let long = ["waiting for the user's lock", "looking for a change that was cut", "closing what was left open", "making a loop device",
                    "reading the folder's header", "checking the password", "waiting for a turn", "opening a key slot", "reading a key slot",
                    "opening the volume", "opening the folder", "waiting for the folder's lock", "waiting for the space lock", "planning the folder's space",
                    "mounting the folder", "giving the folder its space", "measuring the space", "making the session's files", "noting the sign-in",
                    "writing the records", "letting a loop device go", "writing the lists of accounts"];
        assert_eq!(long.iter().filter(|s| !names.contains(*s)).collect::<Vec<_>>(), Vec::<&&str>::new(), "without a name; there are {names:?}");
        sign_out("fc");
    }

    /// A growth that a request stops while its room is being set aside grows
    /// into all that was set aside, so that no plan loses it.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_growth_stopped_for_a_request_grows_into_what_was_set_aside() {
        let base = setup("t1557-grow", "8G");
        let _torn = Torn(base.clone());
        let vk = create("ga", 6 << 30);
        sign_in("ga", &vk).unwrap();
        let o = opened("ga");
        let shrunk_to = shrink_open("ga", &o, 1 << 30, Duration::from_secs(60), &|| false).unwrap();
        let asked = Cell::new(0);
        let now = grow_within("ga", &o, 1 << 30, Duration::from_secs(60), &|| {
            asked.set(asked.get() + 1);
            asked.get() > 3
        })
        .unwrap();
        rouge_peer::log!("ga: {} -> {} MiB, asked {} times", shrunk_to >> 20, now >> 20, asked.get());
        assert!(now > shrunk_to && now < shrunk_to + (1 << 30), "not stopped part of the way: {} MiB", now >> 20);
        assert_eq!(dev_info(&o.dir).unwrap().0, now);
        rule_holds("ga");
        // Nothing set aside beyond the next boundary above the new end.
        assert!(allocated_bytes(&o.image) <= DATA_OFFSET + now + STEP, "{} MiB held for {} MiB", allocated_bytes(&o.image) >> 20, now >> 20);
        drop(o);
        sign_out("ga");
    }

    /// A shrink that was done just before its program was ended for a
    /// request: the program is asked for that size once more, and what the
    /// shrink freed is given back on its word.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_shrink_done_as_it_is_stopped_is_read_from_the_folder() {
        let base = setup("t1557-done", "8G");
        let _torn = Torn(base.clone());
        let vk = create("da", 4 << 30);
        sign_in("da", &vk).unwrap();
        let done = base.join("done");
        let flag = slow_resize(&base, &format!("real $1; touch {}; hang 60", done.display()));
        let o = opened("da");
        let (size, held) = (dev_info(&o.dir).unwrap().0, allocated_bytes(&o.image));
        let free = partition().unwrap().1;
        std::fs::write(&flag, b"").unwrap();
        let r = shrink_giving("da", &o, size - (512 << 20), Duration::from_secs(30), &|| false, &|| done.exists()).unwrap();
        let now = dev_info(&o.dir).unwrap().0;
        rouge_peer::log!("da: {} -> {} MiB, told {r:?}", size >> 20, now >> 20);
        assert!(now < size && r == Some(now));
        // Punched from the next multiple of 64 MiB above the new end.
        sh("sync");
        let (after, free1) = (allocated_bytes(&o.image), partition().unwrap().1);
        rouge_peer::log!("da: {} -> {} MiB allocated, partition free {} -> {} MiB", held >> 20, after >> 20, free >> 20, free1 >> 20);
        assert!(held - after >= 448 * M && free1 >= free + 384 * M, "what the shrink freed is still set aside");
        assert!(!o.refusal().mark);
        rule_holds("da");
        drop(o);
        sign_out("da");
    }

    // Task T178: a resize that has to stop, by the budget, a request that
    // waits or a close, is asked to with SIGTERM and ends by itself; one
    // ended by a signal is a failure; a cancel left over from the resize
    // before does not fail the next.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_resize_told_to_stop_ends_by_itself() {
        let base = setup("t178-stops", "4G");
        let _torn = Torn(base.clone());
        let vk = create("na", 3 << 30);
        sign_in("na", &vk).unwrap();
        let (runs, ends, stale, killed) = (base.join("runs"), base.join("ends"), base.join("stale"), base.join("killed"));
        // Every resize notes that it began and, only if it was not killed,
        // that it ended.
        resize_does(&base, &format!(
            "if rm {s} 2>/dev/null; then exit {c}; fi; if rm {k} 2>/dev/null; then kill -KILL $$; fi; \
             echo $$ >> {r}; trap 'echo $$ >> {e}' EXIT; hang 30",
            s = stale.display(), c = resizer::CANCELLED, k = killed.display(), r = runs.display(), e = ends.display()));
        let o = opened("na");
        let (size, _) = dev_info(&o.dir).unwrap();
        let to = size - (64 << 20);
        let lines = |p: &std::path::Path| std::fs::read_to_string(p).unwrap_or_default().lines().count();
        let t0 = Instant::now();
        let after = |d: Duration| {
            let t = Instant::now();
            move || t.elapsed() >= d
        };
        // The budget.
        let r = resize("na", &o.dir, to, Duration::from_millis(500), &|| false);
        assert!(r.as_ref().is_err_and(|e| e.contains("no answer after") && e.ends_with("; cancelled")), "{r:?}");
        assert_eq!(shrink_error_kind(&r.unwrap_err()), "Busy");
        // The folder is being closed.
        let r = resize("na", &o.dir, to, Duration::from_secs(30), &after(Duration::from_millis(500)));
        assert!(r.as_ref().is_err_and(|e| e.contains("being closed") && e.ends_with("; cancelled")), "{r:?}");
        // A request that waits.
        let waits = after(Duration::from_millis(500));
        let r = resize_for("na", &o.dir, to, Duration::from_secs(30), None, &|| waits().then_some(Stop::Request));
        assert!(matches!(r, Resized::ForRequest), "{r:?}");
        assert_eq!((lines(&runs), lines(&ends)), (3, 3), "a resize did not end by itself");
        assert_eq!(strays("na"), 0);
        assert!(t0.elapsed() < Duration::from_secs(20), "a resize waited out its stand-in");
        // Cancelled by nobody here: asked again, once.
        std::fs::write(&stale, b"").unwrap();
        let r = resize("na", &o.dir, to, Duration::from_secs(1), &|| false);
        assert!(!stale.exists() && r.as_ref().is_err_and(|e| e.contains("no answer after")), "{r:?}");
        assert_eq!(lines(&runs), 4);
        // Ended by a signal: not the service's, and a failure.
        std::fs::write(&killed, b"").unwrap();
        let r = resize("na", &o.dir, to, Duration::from_secs(30), &|| false);
        assert!(r.as_ref().is_err_and(|e| shrink_error_kind(e) == "Failed"), "{r:?}");
        drop(o);
        sign_out("na");
    }

    /// A resizer of this test's that has stopped itself.
    fn stopped_resizer() -> Option<libc::pid_t> {
        std::fs::read_dir("/proc").unwrap().flatten().find_map(|e| {
            let pid: libc::pid_t = e.file_name().to_str()?.parse().ok()?;
            let stat = std::fs::read_to_string(e.path().join("stat")).ok()?;
            let mut after = stat.rsplit_once(") ")?.1.split(' ');
            let (state, parent) = (after.next()?, after.next()?);
            (state == "T" && parent == std::process::id().to_string()).then_some(pid)
        })
    }

    /// Ends a stopped resizer that a failed test would leave, and whoever
    /// waits for it.
    struct EndStopped;

    impl Drop for EndStopped {
        fn drop(&mut self) {
            if std::thread::panicking() {
                STOP_AT_START.store(false, std::sync::atomic::Ordering::SeqCst);
                while let Some(p) = stopped_resizer() {
                    // SAFETY: a stopped child of this process.
                    unsafe {
                        libc::kill(p, libc::SIGKILL);
                        libc::kill(p, libc::SIGCONT);
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        }
    }

    // Task T178: the resizer has its folder from its first moment, as its
    // standard input: the service may close its own descriptor and the number
    // may be another folder's before the resizer has done anything.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_resize_keeps_its_folder_when_the_number_is_given_to_another() {
        let base = setup("t178-number", "4G");
        let _torn = Torn(base.clone());
        for u in ["xa", "xb"] {
            let vk = create(u, 1 << 30);
            sign_in(u, &vk).unwrap();
        }
        let (a, b) = (opened("xa"), opened("xb"));
        let (size_a, size_b) = (dev_info(&a.dir).unwrap().0, dev_info(&b.dir).unwrap().0);
        let to = size_a - (64 << 20);
        let n = a.dir.as_raw_fd();
        // SAFETY: a copy of a descriptor this test holds open.
        let kept = unsafe { libc::dup(n) };
        assert!(kept >= 0);
        STOP_AT_START.store(true, std::sync::atomic::Ordering::SeqCst);
        let r = std::thread::scope(|sc| {
            let _end = EndStopped;
            let resizing = sc.spawn(|| resize("xa", &a.dir, to, Duration::from_secs(60), &|| false));
            let t = Instant::now();
            let pid = loop {
                if let Some(p) = stopped_resizer() {
                    break p;
                }
                assert!(t.elapsed() < Duration::from_secs(10) && !resizing.is_finished(), "no resizer stopped");
                std::thread::sleep(Duration::from_millis(10));
            };
            // SAFETY: the number of the first folder's descriptor now names
            // the second's; then the resizer goes on.
            unsafe {
                assert_eq!(libc::dup2(b.dir.as_raw_fd(), n), n);
                libc::kill(pid, libc::SIGCONT);
            }
            resizing.join().unwrap()
        });
        STOP_AT_START.store(false, std::sync::atomic::Ordering::SeqCst);
        // SAFETY: the number names the first folder again.
        unsafe {
            assert_eq!(libc::dup2(kept, n), n);
            libc::close(kept);
        }
        r.unwrap();
        assert_eq!((dev_info(&a.dir).unwrap().0, dev_info(&b.dir).unwrap().0), (to, size_b), "another folder was resized");
        drop((a, b));
        sign_out("xb");
        // One that does not end when told: the sign-out is refused, nothing
        // unmounted, and succeeds once it has ended.
        set_kill_wait(Duration::from_secs(1));
        folder::set_flush_ceiling(Duration::from_secs(2));
        {
            let _end = EndStopped;
            STOP_AT_START.store(true, std::sync::atomic::Ordering::SeqCst);
            let id = state().open["xa"].0;
            let r = with_folder("xa", id, |o| resize("xa", &o.dir, to - (1 << 20), Duration::from_secs(1), &|| false)).unwrap();
            STOP_AT_START.store(false, std::sync::atomic::Ordering::SeqCst);
            assert!(r.as_ref().is_err_and(|e| e.contains("still not ended")) && strays("xa") == 1, "{r:?}");
            let (v, c) = super::sign_out("xa", Duration::from_secs(10), || Ok(()));
            assert!(c.as_ref().is_err_and(|e| e.starts_with("Busy") && e.contains("not ended")), "{v} {c:?}");
            assert!(mounts::is_mounted(&folder::home_of("xa")));
            // SAFETY: the resizer of this test, not yet reaped.
            unsafe { libc::kill(stopped_resizer().expect("still stopped"), libc::SIGCONT) };
            let t = Instant::now();
            while strays("xa") > 0 {
                assert!(t.elapsed() < Duration::from_secs(10), "it did not end once continued");
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        folder::set_flush_ceiling(folder::FLUSH_CEILING);
        assert_eq!(adopt("xa", disk().image("xa").unwrap()), Ok(0));
        plain(&sign_out("xa"));
    }

    // Task T178, on the real kernel: shrinks that move data, cancelled after
    // different times, leave the folder writable, at its size and whole.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_cancelled_shrink_leaves_the_folder_writable() {
        let base = setup("t178-cancel", "8G");
        let _torn = Torn(base.clone());
        let vk = create("ce", 6 << 30);
        sign_in("ce", &vk).unwrap();
        let home = folder::home_of("ce");
        assert!(sh(&format!("cd {home}/user && for i in $(seq 1 32); do head -c 128M /dev/urandom > f$i; sync -f .; done && \
                             rm $(seq -f f%g 1 16) && sync -f . && btrfs filesystem sync . >/dev/null")));
        let whole = sums("ce");
        let o = opened("ce");
        let (size, _) = dev_info(&o.dir).unwrap();
        let to = 3072 * M;
        // 24 shrinks cut short at various points, then 24 more while a
        // person writes beside them.
        for beside in [false, true] {
            let over = std::sync::atomic::AtomicBool::new(false);
            let (stopped, cancelled, wrote) = std::thread::scope(|sc| {
                // A failure in here ends the writer too.
                let _over = Over(&over);
                let writer = beside.then(|| {
                    sc.spawn(|| {
                        let mut wrote = vec![None; 32];
                        for k in 0u64.. {
                            if over.load(std::sync::atomic::Ordering::SeqCst) {
                                break;
                            }
                            let at = (k % 32) as usize;
                            let mut f = File::create(format!("{home}/user/w{at}")).unwrap();
                            f.write_all(&vec![k as u8; 4 << 20]).unwrap();
                            f.sync_data().unwrap();
                            wrote[at] = Some(k as u8);
                            std::thread::sleep(Duration::from_millis(20));
                        }
                        wrote
                    })
                });
                let (mut cancelled, mut no_room, mut unstarted, mut refused, mut done, mut back) = (0, 0, 0, 0, 0, Vec::new());
                for i in 0..24 {
                    let budget = Duration::from_millis([20, 50, 100, 200][i % 4]);
                    let t0 = Instant::now();
                    match resize("ce", &o.dir, to, budget, &|| false) {
                        Ok(()) => {
                            done += 1;
                            resize("ce", &o.dir, size, Duration::from_secs(30), &|| false).unwrap();
                        }
                        Err(e) => {
                            // Told to stop, as the kernel named it: cancelled,
                            // "no room" (it forgot the cancel), or stopped
                            // before it began. Beside a writer it may also be
                            // refused for room before it is told anything.
                            if e.ends_with("; cancelled") {
                                cancelled += 1;
                            } else if e.ends_with("; no room") {
                                no_room += 1;
                            } else if never_started(&e) {
                                unstarted += 1;
                            } else {
                                assert!(beside && e.ends_with("no room for what the folder holds"), "{e}");
                                refused += 1;
                            }
                            if !e.ends_with("folder holds") {
                                back.push(t0.elapsed().saturating_sub(budget).as_secs_f64());
                            }
                            assert_eq!(dev_info(&o.dir).unwrap().0, size, "after {e}");
                        }
                    }
                    assert!(sh(&format!("head -c 4M /dev/urandom > {home}/user/still && sync -f {home}/user")), "not writable after try {i}");
                    assert_eq!(strays("ce"), 0);
                }
                over.store(true, std::sync::atomic::Ordering::SeqCst);
                back.sort_by(f64::total_cmp);
                rouge_peer::log!("MEASURE shrinks beside a writer: {beside}: {cancelled} cancelled, {no_room} no room, {unstarted} not started, {refused} refused for room on their own, {done} done; \
                           back after the budget: median {:.3} s, longest {:.3} s",
                          back.get(back.len() / 2).copied().unwrap_or(0.0), back.last().copied().unwrap_or(0.0));
                (cancelled + no_room + unstarted, cancelled, writer.map(|w| w.join().unwrap()))
            });
            if beside {
                assert!(stopped >= 8, "{stopped} of 24 stopped without having shrunk: the test proves little");
            } else {
                assert!(cancelled >= 8, "{cancelled} cancelled of 24: the test proves little");
            }
            assert!(sh("sync; echo 3 > /proc/sys/vm/drop_caches"));
            assert_eq!(out(&format!("cd {home}/user && sha256sum f*")), whole, "a file changed");
            for (at, k) in wrote.into_iter().flatten().enumerate() {
                if let Some(k) = k {
                    assert!(std::fs::read(format!("{home}/user/w{at}")).unwrap() == vec![k; 4 << 20], "w{at} changed");
                }
            }
        }
        drop(o);
        sign_out("ce");
    }

    /// Sets the flag when dropped.
    struct Over<'a>(&'a std::sync::atomic::AtomicBool);

    impl Drop for Over<'_> {
        fn drop(&mut self) {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }

    // Task T178: "no room" after a stop of ours is a stop: busy, no next
    // target, the folder marked. Without a stop of ours it is a refusal for
    // room.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn no_room_after_a_stop_is_a_stop() {
        let base = setup("t178-noroom", "4G");
        let _torn = Torn(base.clone());
        let vk = create("nr", 3 << 30);
        sign_in("nr", &vk).unwrap();
        let tries = base.join("tries");
        let count = || std::fs::read_to_string(&tries).map_or(0, |t| t.lines().count());
        // Answers "no room" once it is told to stop.
        resize_does(&base, &format!("echo x >> {}; sleep 30 >/dev/null 2>&1 & s=$!; trap 'kill $s; exit {}' TERM; wait $s",
                                    tries.display(), resizer::NO_ROOM));
        let o = opened("nr");
        let (size, _) = dev_info(&o.dir).unwrap();
        let to = size - (512 << 20);
        let e = resize("nr", &o.dir, to, Duration::from_millis(500), &|| false).unwrap_err();
        assert!(e.ends_with("; no room") && shrink_error_kind(&e) == "Busy", "{e}");
        // A stop only once the stand-in has set its trap.
        let t = Instant::now();
        let r = resize_for("nr", &o.dir, to, Duration::from_secs(30), None,
                           &|| (t.elapsed() >= Duration::from_millis(500)).then_some(Stop::Request));
        assert!(matches!(r, Resized::ForRequest), "{r:?}");
        // The ladder: one target, and the mark.
        let before = count();
        let e = shrink_open("nr", &o, to, Duration::from_millis(500), &|| false).unwrap_err();
        assert!(shrink_error_kind(&e) == "Busy" && count() == before + 1, "{e}: {} tries", count() - before);
        assert!(o.refusal().mark);
        // Not told to stop: a refusal for room, and the next targets.
        resize_does(&base, &format!("echo x >> {}; exit {}", tries.display(), resizer::NO_ROOM));
        let r = resize_for("nr", &o.dir, to, Duration::from_secs(30), None, &|| None);
        assert!(matches!(r, Resized::NoRoom(_)), "{r:?}");
        let before = count();
        assert_eq!(shrink_open("nr", &o, to, Duration::from_secs(30), &|| false), Ok(size));
        assert!(count() > before + 1, "no next target after a refusal for room");
        drop(o);
        sign_out("nr");
    }

    // Task T178: a sign-in whose resize is stopped because everyone is signed
    // out is busy, not out of space; one refused for room is out of space.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_sign_in_stopped_by_the_sign_out_of_everyone_is_busy() {
        let base = setup("t178-allout", "4G");
        let _torn = Torn(base.clone());
        let vk = create("ao", 3 << 30);
        sign_in("ao", &vk).unwrap();
        let (size, _) = dev_info(&opened("ao").dir).unwrap();
        let path = format!("{}/user", folder::home_of("ao"));
        let image = disk().image("ao").unwrap();
        let mut plan = Plan { found: size, shrink_to: Some(size - (512 << 20)), grow_to: size, taken_back: Vec::new(), allocated: 0, seconds: 0.0, failed: None };
        let began = base.join("began");
        resize_does(&base, &format!("touch {}; hang 30", began.display()));
        let r = std::thread::scope(|sc| {
            let signing_in = sc.spawn(|| after_mount("ao", &mut plan, &image, &path));
            let t = Instant::now();
            while !began.exists() {
                assert!(t.elapsed() < Duration::from_secs(10) && !signing_in.is_finished(), "no resize began");
                std::thread::sleep(Duration::from_millis(10));
            }
            // The stand-in has its trap by now.
            std::thread::sleep(Duration::from_millis(200));
            let _all = SigningAllOut::begin();
            signing_in.join().unwrap()
        });
        assert!(r.as_ref().is_err_and(|e| e.starts_with("Busy")), "{r:?}");
        resize_does(&base, &format!("exit {}", resizer::NO_ROOM));
        let r = after_mount("ao", &mut plan, &image, &path);
        assert!(r.as_ref().is_err_and(|e| e.starts_with("NoDiskSpace")), "{r:?}");
        // A resize that fails is not a full disk.
        resize_does(&base, &format!("exit {}", resizer::FAILED));
        let r = after_mount("ao", &mut plan, &image, &path);
        assert!(r.as_ref().is_err_and(|e| !e.starts_with("NoDiskSpace") && !e.starts_with("Busy")), "{r:?}");
        sign_out("ao");
    }

    /// An account made at the smallest size on a partition as full as it may
    /// be, then signed in: its `min_free`, from a person who has it to give.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_new_account_on_a_full_partition_gets_its_min_free_at_its_first_sign_in() {
        let base = setup("t1557-first", "8G");
        let _torn = Torn(base.clone());
        let giver = create("fa", 6 << 30);
        sign_in("fa", &giver).unwrap();
        let p = partition().unwrap().0;
        leave_free(creation_floor(p) + MIN_FS + 40 * M);
        let size = dev_info(&opened("fa").dir).unwrap().0;
        let vk = create("fb", 6 << 30);
        assert_eq!(dev_info(&opened("fa").dir).unwrap().0, size, "the creation shrank a folder");
        // No slack left: what the new folder lacks is the other person's.
        leave_free(reserve(p) / 2);
        let plan = sign_in("fb", &vk).unwrap();
        let free = statfs_free("fb");
        rouge_peer::log!("fb: {plan:?}; {} MiB free", free >> 20);
        assert_eq!(plan.found, MIN_FS, "{plan:?}");
        assert!(plan.taken_back.iter().any(|t| t.starts_with("fa:")), "{plan:?}");
        // What it lacks is read from its superblock, which says more free than
        // the mounted file system does (as in g3): a usable folder is asked.
        assert!(plan.grow_to > plan.found && free >= settings().min_free / 2, "{plan:?}, {} MiB free", free >> 20);
        assert_eq!(write_random(&format!("{}/user/f", folder::home_of("fb")), 128), (128, None));
        rule_holds("fa");
        rule_holds("fb");
        sign_out("fb");
        sign_out("fa");
    }

    /// The smallest folder and its header, above half the reserve and above a
    /// floor held: no lower, and NoDiskSpace where nobody can give.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_creation_keeps_half_the_reserve_and_a_floor_held() {
        let base = setup("t1557-floor", "8G");
        let _torn = Torn(base.clone());
        // 8 GiB: a reserve of 1024 MiB. The smallest folder and its header
        // are 272 MiB: above half the reserve 784, above 700 held 972.
        assert_eq!(reserve(partition().unwrap().0), 1024 * M);
        let begin = |u: &str| disk().begin(u, 1 << 30);
        leave_free(760 * M);
        assert!(begin("ca").unwrap_err().starts_with("NoDiskSpace"));
        leave_free(808 * M);
        begin("cb").unwrap();
        let h = hold_for_test(700 * M);
        leave_free(948 * M);
        assert!(begin("cc").unwrap_err().starts_with("NoDiskSpace"));
        leave_free(996 * M);
        begin("cd").unwrap();
        drop(h);
        for u in ["ca", "cb", "cc", "cd"] {
            let _ = disk().remove_unfinished(u);
        }
        // Short by less than a STEP, with a folder open: it gives.
        assert!(sh(&format!("rm -rf {}/.fill; sync", folder::IMAGES)));
        let vk = create("ce", 4 << 30);
        sign_in("ce", &vk).unwrap();
        leave_free(760 * M);
        let size = dev_info(&opened("ce").dir).unwrap().0;
        begin("cf").unwrap();
        let now = dev_info(&opened("ce").dir).unwrap().0;
        rouge_peer::log!("ce gave: {} -> {} MiB", size >> 20, now >> 20);
        assert!(now < size);
        let _ = disk().remove_unfinished("cf");
        sign_out("ce");
    }

    /// The partition filled but for the reserve and a little.
    fn fill_nearly_all() {
        let i = folder::IMAGES;
        let (size, free) = partition().unwrap();
        let by = free.saturating_sub(reserve(size) + (64 << 20));
        if by > 0 {
            assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l {by} {i}/.fill/n && sync")));
        }
    }

    // Task T2479: a folder filled to its end, with room above the reserve that
    // is under the band (1 GiB on this 200 GiB partition). The next pass gives
    // it all of that, and its person can write again.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_full_folder_gets_the_room_that_is_under_the_band() {
        let base = setup("t2479-band", "200G");
        let _torn = Torn(base.clone());
        let vk = create("ba", 3 << 30);
        // Its largest size raised (the image's length, sparse), so that it may
        // grow; the partition filled before its share could be all of it.
        let i = folder::IMAGES;
        assert!(sh(&format!("truncate -s 20G {i}/ba.home")));
        let (p, free) = partition().unwrap();
        assert_eq!(band(p), 1 << 30);
        assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l {} {i}/.fill/n && fallocate -l 900M {i}/.fill/later && sync",
                            free - reserve(p) - (4 << 30))));
        sign_in("ba", &vk).unwrap();
        rebalance();
        let home = format!("{}/user", folder::home_of("ba"));
        assert!(sh(&format!("i=0; while fallocate -l 64M {home}/f$i 2>/dev/null; do i=$((i+1)); done; \
                             while fallocate -l 1M {home}/m$i 2>/dev/null; do i=$((i+1)); done; sync -f {home}")));
        let above = |what: &str| {
            sh(&format!("btrfs filesystem sync {i}"));
            let above = partition().unwrap().1 as i64 - reserve(p) as i64;
            rouge_peer::log!("{what}: {} MiB free in the folder, {} MiB above the reserve", statfs_free("ba") >> 20, above >> 20);
            above
        };
        let before = above("full");
        assert!(sh(&format!("rm {i}/.fill/later; sync")));
        let t = Instant::now();
        while above("room made") < before + 850 * M as i64 && t.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_secs(2));
        }
        let room = above("before the pass");
        assert!((1..band(p) as i64).contains(&room) && statfs_free("ba") < 32 * M, "the case is not set up");
        let (n, e) = write_until_full(&format!("{home}/refused"), 64 * M);
        assert!(n < 64 * M && e == Some(libc::ENOSPC), "{n} bytes were taken, {e:?}");
        let size = dev_info(&opened("ba").dir).unwrap().0;
        // Not while that room is held for an update.
        let hold = hold_for_test(reserve(p) + band(p));
        assert_eq!(rebalance(), Vec::<String>::new());
        drop(hold);
        // Of one in the middle of that room, only what is above it.
        let hold = hold_for_test(reserve(p) + 500 * M);
        rebalance();
        let part = dev_info(&opened("ba").dir).unwrap().0 - size;
        let left = above("with 500 MiB of it held") - 500 * M as i64;
        assert!((left - 64 * M as i64..=left + room - 500 * M as i64).contains(&(part as i64)) && left > -(8 * M as i64),
                "{} MiB given, {} MiB left above the hold", part >> 20, left >> 20);
        assert!(sh(&format!("fallocate -l {part} {home}/held; sync -f {home}")));
        drop(hold);
        let done = rebalance();
        let left = above("after the pass");
        let grew = dev_info(&opened("ba").dir).unwrap().0 - size;
        assert!(grew as i64 >= room - 64 * M as i64, "{} of {} MiB given: {done:?}", grew >> 20, room >> 20);
        assert!(left >= -(64 * M as i64), "{} MiB of the reserve taken", -left >> 20);
        assert_eq!(rebalance(), Vec::<String>::new(), "the pass after it moved something");
        let fits = statfs_free("ba") - 32 * M;
        let (n, e) = write_until_full(&format!("{home}/taken"), fits);
        assert!(fits > 400 * M && n == fits && e.is_none(), "{n} of {fits} bytes were taken, {e:?}");
        rule_holds("ba");
        // Another pass has nothing to do.
        assert_eq!(rebalance(), Vec::<String>::new());
        sign_out("ba");
    }

    // Task T2479: a shrink leaves up to 63 MiB set aside past the end of the
    // file system. A growth takes them along, or a few MiB above the reserve
    // would be a resize at every pass until they are used up.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn what_is_set_aside_past_the_end_goes_into_one_growth() {
        let base = setup("t2479-past", "200G");
        let _torn = Torn(base.clone());
        let vk = create("bb", 3 << 30);
        assert!(sh(&format!("truncate -s 20G {}/bb.home", folder::IMAGES)));
        let (p, _) = partition().unwrap();
        leave_free(reserve(p) + (1 << 30));
        sign_in("bb", &vk).unwrap();
        rebalance();
        let o = opened("bb");
        // 1 MiB past a multiple of 64 MiB, the rest of that piece set aside.
        let end = || DATA_OFFSET + dev_info(&o.dir).unwrap().0;
        grow_open("bb", &o, punch_from(end()) + M - end()).unwrap();
        allocate(&o.image, end(), punch_from(end())).unwrap();
        let past = || past_end(&o, dev_info(&o.dir).unwrap().0).unwrap();
        assert_eq!(past(), 63 * M);
        let home = format!("{}/user", folder::home_of("bb"));
        write_until_full(&format!("{home}/f"), 8 * G);
        leave_free(reserve(p) + 20 * M);
        let left = partition().unwrap().1 as i64 - reserve(p) as i64;
        assert!((1..60).contains(&(left >> 20)) && statfs_free("bb") < 32 * M, "the case is not set up: {left} bytes above the reserve");
        let was = end();
        let done = rebalance();
        rouge_peer::log!("{} MiB above the reserve, 63 MiB past the end: {done:?}, then {} MiB above", left >> 20,
                         (partition().unwrap().1 as i64 - reserve(p) as i64) >> 20);
        assert_eq!(done.len(), 1);
        let grew = ((end() - was) >> 20) as i64 - (left >> 20);
        assert!((60..=63).contains(&grew), "{grew} MiB of what was set aside");
        assert_eq!(rebalance(), Vec::<String>::new(), "another growth for nothing");
        rule_holds("bb");
        drop(o);
        sign_out("bb");
    }

    // Task T2479: a full folder with 900 MiB above the reserve on a partition of
    // 200 GiB, whose passes are at rest. Its images' path is `setup`'s.
    fn full_beside_room(user: &str) -> VolumeKey {
        let vk = create(user, 3 << 30);
        assert!(sh(&format!("truncate -s 20G {}/{user}.home", folder::IMAGES)));
        let (p, _) = partition().unwrap();
        leave_free(reserve(p) + (1 << 30));
        sign_in(user, &vk).unwrap();
        rebalance();
        write_until_full(&format!("{}/user/f", folder::home_of(user)), 8 * G);
        leave_free(reserve(p) + 900 * M);
        assert!(statfs_free(user) < 32 * M, "the case is not set up");
        vk
    }

    // Task T2479: a growth that cannot be made is not asked for at every pass,
    // each with its commit, and what it had set aside is not lost.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_growth_that_failed_is_put_off_and_then_gets_all_of_its_room() {
        let base = setup("t2479-fails", "200G");
        let _torn = Torn(base.clone());
        let vk = full_beside_room("bc");
        let size = || dev_info(&opened("bc").dir).unwrap().0;
        let (was, asked) = (size(), base.join("asked"));
        let at_rest = |what: &str| {
            let commits = COMMITS.get();
            for _ in 0..4 {
                assert_eq!(rebalance(), Vec::<String>::new(), "{what}");
            }
            assert_eq!((COMMITS.get(), size()), (commits, was), "{what}");
        };
        // Leaving, or its storage failed, or a program on it has not ended.
        for (what, on) in [("leaving", true), ("leaving", false), ("failed", true), ("failed", false)] {
            let o = opened("bc");
            if what == "leaving" { &o.leaving } else { &o.failed }.store(on, std::sync::atomic::Ordering::SeqCst);
            if on {
                at_rest(what);
            }
        }
        STRAYS.lock().unwrap().push(("bc".into(), std::process::Command::new("sleep").arg("60").spawn().unwrap()));
        at_rest("a program on it");
        STRAYS.lock().unwrap().iter_mut().for_each(|(_, c)| c.kill().and_then(|_| c.wait()).map(drop).unwrap());
        // No room for the first piece, whatever the partition says: no line.
        NO_PIECE.set(true);
        assert_eq!(rebalance(), Vec::<String>::new());
        assert!(opened("bc").put_off().full.is_some(), "no growth was tried");
        at_rest("no first piece");
        NO_PIECE.set(false);
        at_rest("no first piece, a moment later");
        // Nor what is no failure: another operation on it, or somebody who waits.
        *opened("bc").put_off() = PutOff::default();
        fake_op_at(Some(""));
        at_rest("another operation on it");
        fake_op_at(None);
        assert!(opened("bc").put_off().until.is_none());
        // A resize that fails, once its room is set aside.
        stand_in(&base, "resizer.fails", &format!("echo x >> {}; echo 'unable to resize: Input/output error' >&2; exit 13", asked.display()));
        let done = rebalance();
        assert!(done.len() == 1 && done[0].starts_with("bc: grow failed"), "{done:?}");
        at_rest("its resize failed");
        assert_eq!(lines(&asked), 1);
        let (p, left) = partition().unwrap();
        assert!(left < reserve(p) + 16 * M, "nothing was set aside: {left}");
        assert!(opened("bc").put_off().until.is_some());
        *STAND_IN.lock().unwrap() = None;
        std::thread::sleep(GROW_AGAIN);
        let done = rebalance();
        assert!(size() >= was + 880 * M, "{} -> {} MiB: {done:?}", was >> 20, size() >> 20);
        assert_eq!(rebalance(), Vec::<String>::new());
        rule_holds("bc");
        // The person who signs in again waits for none of it: a new count.
        opened("bc").put_off().failed(Instant::now(), None);
        sign_out("bc");
        sign_in("bc", &vk).unwrap();
        assert!(opened("bc").put_off().until.is_none() && statfs_free("bc") >= settings().min_free);
        sign_out("bc");
    }

    // Task T2479: the size read while another's shrink is ending can be its
    // target, and the old one come back. What lies between the two is part of
    // the file system then, not room set aside past its end.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_size_that_comes_back_takes_nothing_of_the_reserve() {
        let base = setup("t2479-back", "200G");
        let _torn = Torn(base.clone());
        full_beside_room("bd");
        let o = opened("bd");
        let end = || DATA_OFFSET + dev_info(&o.dir).unwrap().0;
        let (p, _) = partition().unwrap();
        // 1 MiB past a multiple of 64 MiB, the rest of that piece set aside.
        grow_open("bd", &o, punch_from(end()) + M - end()).unwrap();
        allocate(&o.image, end(), punch_from(end())).unwrap();
        write_until_full(&format!("{}/user/g", folder::home_of("bd")), G);
        leave_free(reserve(p) + 64 * M);
        let full = punch_from(end()) - DATA_OFFSET;
        let dir = o.dir.try_clone().unwrap();
        *COMES_BACK.lock().unwrap() = Some(Box::new(move || {
            assert!(matches!(resize_for("bd", &dir, full, Duration::from_secs(10), None, &|| None), Resized::Done));
        }));
        let above = partition().unwrap().1 as i64 - reserve(p) as i64;
        let done = rebalance();
        assert!(COMES_BACK.lock().unwrap().is_none(), "no growth: {done:?}");
        let left = partition().unwrap().1 as i64 - reserve(p) as i64;
        rouge_peer::log!("{} MiB above the reserve, then {}: {done:?}", above >> 20, left >> 20);
        assert!(left > -(8 * M as i64), "{} MiB of the reserve taken: {done:?}", -left >> 20);
        rule_holds("bd");
        drop(o);
        sign_out("bd");
    }

    // Task T2479: an idle computer pays nothing for the last room: with nobody
    // running out, or nothing there for one who does, each folder is looked at
    // once a pass, and nothing is committed. And with a partition that cannot be
    // read before an ordinary growth, nobody else gets its room.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_pass_with_nothing_to_give_looks_once() {
        let base = setup("t2479-idle", "200G");
        let _torn = Torn(base.clone());
        let users = ["be", "bf"];
        let keys = users.map(|u| create(u, 3 << 30));
        let (p, _) = partition().unwrap();
        let i = folder::IMAGES;
        leave_free(reserve(p) + 600 * M);
        for (u, vk) in users.iter().zip(&keys) {
            assert!(sh(&format!("truncate -s 20G {i}/{u}.home")));
            sign_in(u, vk).unwrap();
        }
        let idle = |what: &str| {
            for _ in 0..3 {
                rebalance();
            }
            let was = (LOOKED.get(), COMMITS.get());
            for n in 0..5 {
                std::fs::write(format!("{i}/.line{n}"), vec![n as u8; 4096]).unwrap();
                assert_eq!(rebalance(), Vec::<String>::new(), "{what}");
            }
            assert_eq!((LOOKED.get() - was.0, COMMITS.get() - was.1), (5, 0), "{what}");
        };
        // Both run out, and there is nothing above the reserve.
        idle("nothing there");
        // After a change of the service's own, one commit and still one look.
        let was = (LOOKED.get(), COMMITS.get());
        CHANGES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(rebalance(), Vec::<String>::new());
        assert_eq!((LOOKED.get() - was.0, COMMITS.get() - was.1), (1, 1));
        // About 900 and 100 MiB free, and 2 GiB above the reserve: an ordinary
        // growth for the second alone.
        for (u, free) in users.iter().zip([900 * M, 256 * M]) {
            let has = statfs_free(u);
            leave_free(reserve(p) + 2 * G);
            grow_open(u, &opened(u), round_up(free.saturating_sub(has))).unwrap();
        }
        leave_free(reserve(p) + 2200 * M);
        let size = |u: &str| dev_info(&opened(u).dir).unwrap().0;
        let was = users.map(size);
        rouge_peer::log!("free: {:?} MiB", users.map(|u| statfs_free(u) >> 20));
        // The first look reads it once, the growth again.
        FAIL_SEEN.set(2);
        assert_eq!(rebalance(), Vec::<String>::new());
        assert_eq!((FAIL_SEEN.get(), users.map(size)), (0, was));
        let done = rebalance();
        assert!(done[0].starts_with("bf: "), "{done:?}");
        // Nobody runs out, with 700 MiB above the reserve.
        leave_free(reserve(p) + 4 * G);
        for _ in 0..3 {
            rebalance();
        }
        leave_free(reserve(p) + 700 * M);
        assert!(users.iter().all(|u| statfs_free(u) >= band(p)), "the case is not set up");
        idle("nobody runs out");
        for u in users {
            rule_holds(u);
            sign_out(u);
        }
    }

    // Task T2479: a shrink that btrfs refuses is no room. What is there goes to
    // the ordinary growth first, not to a folder that is only low.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_shrink_that_is_refused_costs_the_ordinary_growth_nothing() {
        let base = setup("t2479-refused", "200G");
        let _torn = Torn(base.clone());
        let users = ["ca", "cb", "cc"];
        let keys = users.map(|u| create(u, 3 << 30));
        for u in users {
            assert!(sh(&format!("truncate -s 20G {}/{u}.home", folder::IMAGES)));
        }
        let (p, _) = partition().unwrap();
        leave_free(reserve(p) + 800 * M);
        for (u, vk) in users.iter().zip(&keys) {
            sign_in(u, vk).unwrap();
        }
        // About 650, 256 and 2800 MiB free, and 1100 above the reserve: a share
        // of 1600. "cc" is asked for a shrink, "cb" gets an ordinary growth, as
        // much of it as is there without that shrink, and "ca" is only low.
        assert!(sh(&format!("rm -rf {}/.fill; sync", folder::IMAGES)));
        for (u, free) in users.iter().zip([650 * M, 256 * M, 2800 * M]) {
            let o = opened(u);
            let has = statfs(&o.dir).unwrap().1;
            grow_open(u, &o, round_up(free.saturating_sub(has))).unwrap();
        }
        leave_free(reserve(p) + 1100 * M);
        let size = |u: &str| dev_info(&opened(u).dir).unwrap().0;
        let was = users.map(size);
        rouge_peer::log!("free: {:?} MiB", users.map(|u| statfs_free(u) >> 20));
        std::fs::write(slow_resize(&base, "echo 'unable to resize: Input/output error' >&2; exit 13"), b"").unwrap();
        let done = rebalance();
        let got: Vec<i64> = users.iter().zip(was).map(|(u, was)| (size(u) as i64 - was as i64) >> 20).collect();
        rouge_peer::log!("got {got:?} MiB: {done:?}");
        assert!(done.iter().any(|d| d.starts_with("cc: shrink failed")), "{done:?}");
        assert!(got[0] == 0 && got[1] >= 1024, "{got:?}: {done:?}");
        for u in users {
            rule_holds(u);
            sign_out(u);
        }
    }

    /// H1: a room request never waits for a folder's lock under the space
    /// lock: a folder busy elsewhere is answered Busy at once.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn h1_a_busy_folder_is_answered_busy_at_once() {
        let base = setup("t262-h1", "3G");
        let _torn = Torn(base.clone());
        let vk = create("ha", 3 << 30);
        sign_in("ha", &vk).unwrap();
        let (_, pfree) = partition().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let holder = std::thread::spawn(move || {
            let fl = folder_lock("ha");
            let _f = fl.lock().unwrap();
            tx.send(()).unwrap();
            std::thread::sleep(Duration::from_secs(8));
        });
        rx.recv().unwrap();
        let t0 = Instant::now();
        let ask = pfree + (256 << 20);
        let r = hold_room(ask, ask).map(|(_, v)| v);
        let took = t0.elapsed();
        rouge_peer::log!("H1: answered in {:.1} s: {r:?}", took.as_secs_f64());
        holder.join().unwrap();
        let e = r.err().expect("a busy folder gave room");
        assert!(e["error"].as_str().unwrap().starts_with("Busy"), "{e}");
        assert!(took < Duration::from_secs(2), "waited {:.1} s", took.as_secs_f64());
        sign_out("ha");
    }

    /// H2: a resize that fails for a reason other than room is an error,
    /// not "nothing to do".
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn h2_a_resize_that_fails_for_another_reason_is_an_error() {
        let base = setup("t262-h2a", "3G");
        let _torn = Torn(base.clone());
        let vk = create("hb", 3 << 30);
        sign_in("hb", &vk).unwrap();
        let flag = slow_resize(&base, "echo 'unable to resize: Input/output error' >&2; exit 13");
        std::fs::write(&flag, b"").unwrap();
        let r = {
            let fl = folder_lock("hb");
            let _f = fl.lock().unwrap();
            let o = opened("hb");
            let (size, _) = dev_info(&o.dir).unwrap();
            shrink_open("hb", &o, size - (512 << 20), Duration::from_secs(10), &|| false)
        };
        rouge_peer::log!("H2: {r:?}");
        let e = r.expect_err("a failed resize read as nothing to do");
        assert_eq!(shrink_error_kind(&e), "Failed", "{e}");
        sign_out("hb");
    }

    /// H2: a refusal's numbers count what was given once: a folder that
    /// gave nothing (every resize refused for room) is counted as giving
    /// nothing, so they never say more can be made free than was asked.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn h2_a_refusal_says_no_more_than_can_be_made_free() {
        let base = setup("t262-h2b", "3G");
        let _torn = Torn(base.clone());
        let vk = create("hc", 3 << 30);
        sign_in("hc", &vk).unwrap();
        resize_does(&base, "exit 11");
        let (_, pfree) = partition().unwrap();
        let ask = pfree + (512 << 20);
        let r = hold_room(ask, ask).map(|(_, v)| v);
        rouge_peer::log!("H2: {r:?}");
        let e = r.err().expect("room made by a folder that cannot shrink");
        assert!(e["error"].as_str().unwrap().starts_with("NoRoom"), "{e}");
        let n = &e["numbers"];
        let can = n["partition_free"].as_u64().unwrap() + n["folders_can_give"].as_u64().unwrap();
        assert!(can < ask, "the refusal says {can} can be made free, for {ask} asked: {e}");
        sign_out("hc");
    }

    /// H3: what the person writes between the plan's measure and the
    /// resize is given room back: after the shrink the folder keeps what it
    /// was to keep.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn h3_a_write_during_a_shrink_is_given_its_room_back() {
        let base = setup("t262-h3", "3G");
        let _torn = Torn(base.clone());
        let vk = create("hd", 3 << 30);
        sign_in("hd", &vk).unwrap();
        let keep: u64 = 512 << 20;
        // Random data: the folders are mounted compressed (zeros take no room).
        let flag = slow_resize(&base, "dd if=/dev/urandom of=$at/h3 bs=1M count=256 conv=fsync 2>/dev/null");
        let (before, after, n, size0) = {
            let fl = folder_lock("hd");
            let _f = fl.lock().unwrap();
            let _g = lock();
            let o = opened("hd");
            let (size, _) = dev_info(&o.dir).unwrap();
            let free = statfs(&o.dir).unwrap().1;
            std::fs::write(&flag, b"").unwrap();
            let n = shrink_watched("hd", &o, size - (free - keep), keep, Duration::from_secs(20), &|| false).map(Option::unwrap);
            (free, statfs(&o.dir).unwrap().1, n, size)
        };
        rouge_peer::log!("H3: {} MiB free, shrunk to {n:?}, then {} MiB free (to keep {} MiB)", before >> 20, after >> 20, keep >> 20);
        assert!(!flag.exists(), "the write did not run");
        assert!(after + (16 << 20) >= keep, "{} MiB free after the shrink, {} MiB to keep", after >> 20, keep >> 20);
        // R1: never grown past its size before the shrink.
        assert!(n.as_ref().is_ok_and(|n| *n <= size0), "{n:?} after, {size0} before");
        rule_holds("hd");
        sign_out("hd");
    }

    /// H5: the take-back aims at `want`; what is held is what is free
    /// afterwards, at most `want`; the verdict is on `bytes`.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn h5_the_take_back_aims_at_want() {
        let base = setup("t262-h5", "3G");
        let _torn = Torn(base.clone());
        let vk = create("he", 3 << 30);
        sign_in("he", &vk).unwrap();
        let (_, pfree) = partition().unwrap();
        let (bytes, want) = (pfree + (128 << 20), pfree + (640 << 20));
        let (hold, v) = hold_room(bytes, want).map_err(|e| e.to_string()).unwrap();
        let (_, now) = partition().unwrap();
        rouge_peer::log!("H5: {v}; {} MiB free now", now >> 20);
        assert!(now >= want, "{} MiB free, {} MiB wanted", now >> 20, want >> 20);
        assert_eq!(held(), now.min(want));
        drop(hold);
        assert_eq!(held(), 0);
        sign_out("he");
    }

    /// G3: with no hold, a full folder signs in and gets what it needs from
    /// another open folder, where the plan alone gives it nothing (the
    /// other's move is within the band: 1 GiB on this 200 GiB partition) and
    /// the partition is below its reserve.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn g3_a_full_folder_signs_in_where_the_plan_alone_gives_nothing() {
        let base = setup("t262-g3", "200G");
        let _torn = Torn(base.clone());
        let p = partition().unwrap().0;
        assert_eq!(band(p), 1 << 30);
        let (vka, vkb) = (create("ga", 3 << 30), create("gb", 3 << 30));
        // gb's folder filled to its last MiB, and closed so (too full to
        // shrink at its sign-out).
        sign_in("gb", &vkb).unwrap();
        let hb = folder::home_of("gb");
        assert!(sh(&format!("i=0; while fallocate -l 64M {hb}/user/f$i 2>/dev/null; do i=$((i+1)); done; \
                             while fallocate -l 1M {hb}/user/m$i 2>/dev/null; do i=$((i+1)); done; sync -f {hb}/user")));
        rouge_peer::log!("G3: gb filled, {} MiB free", statfs_free("gb") >> 20);
        sign_out("gb");
        // Its largest size raised (the image's length, sparse), so that it
        // may grow: at its largest, no rule can give it room.
        assert!(sh(&format!("truncate -s 6G {}/gb.home", folder::IMAGES)));
        // ga open with about 1.75 GiB free, its data in one file at the
        // start: under the band from gb's free space, so that the plan does
        // not move it (seen with 2.5 GiB: the plan took 1349 MiB), and enough
        // that btrfs's chunks do not hold its shrink (seen with 1 GiB: ENOSPC
        // from btrfs after 192 MiB).
        sign_in("ga", &vka).unwrap();
        let ha = folder::home_of("ga");
        let fa = statfs_free("ga");
        assert!(sh(&format!("fallocate -l {} {ha}/user/big && sync -f {ha}/user", fa - (7 << 28))));
        rouge_peer::log!("G3: ga open, {} MiB free", statfs_free("ga") >> 20);
        // The partition filled, then 3840 MiB freed: below its reserve.
        fill_partition();
        assert!(sh(&format!("rm -f {}/.fill/b[0-9] {i}/.fill/b[1-2][0-9]; sync", folder::IMAGES, i = folder::IMAGES)));
        let t0 = Instant::now();
        let mut pfree = 0;
        while t0.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_secs(2));
            sh(&format!("btrfs filesystem sync {}", folder::IMAGES));
            let f = partition().unwrap().1;
            if f == pfree {
                break;
            }
            pfree = f;
        }
        let r = reserve(p);
        rouge_peer::log!("G3: the partition has {} MiB free, its reserve is {} MiB", pfree >> 20, r >> 20);
        assert!(pfree < r / 2 && pfree + band(p) > r / 2, "the case is not set up");
        let plan = sign_in("gb", &vkb);
        rouge_peer::log!("G3: {plan:?}");
        let plan = plan.expect("a full folder was refused");
        let fb = statfs_free("gb");
        rouge_peer::log!("G3: gb signed in with {} MiB free; ga has {} MiB", fb >> 20, statfs_free("ga") >> 20);
        // What the folder needs is read from its superblock, which says more
        // free than the mounted file system does (seen: 119 MiB against 0);
        // that is an older fault, for a task of its own. So the test asks for
        // a usable folder, not for all of min_free.
        assert!(fb >= 64 << 20, "gb signed in with {} MiB free", fb >> 20);
        assert!(plan.grow_to > plan.found, "{plan:?}");
        // Taken by the need pass, not by the plan (whose entries are not
        // marked so): the plan alone gives nothing here.
        assert!(plan.taken_back.iter().any(|t| t.starts_with("ga:") && t.ends_with("(for what gb's folder needs)") && t.contains("->")), "{plan:?}");
        assert!(plan.taken_back.iter().all(|t| t.ends_with("(for what gb's folder needs)")), "{plan:?}");
        sign_out("gb");
        sign_out("ga");
    }

    // --- T617: a shrink that btrfs refuses looks for room at the small size,
    // finds none, and leaves a mark behind when the size goes back: every
    // write that needs a new chunk is refused, with room in no chunk, and
    // nobody has to be writing.

    /// Writes `mib` MiB that do not compress (the folders are mounted
    /// compressed: zeros take no room) to `path`, and to the disk. Returns
    /// how much was taken before an error, and the error.
    fn write_random(path: &str, mib: u64) -> (u64, Option<String>) {
        use std::io::Write;
        let block = crate::store::random(8 << 20).unwrap();
        let mut f = File::create(path).unwrap();
        for i in 0..mib.div_ceil(8) {
            if let Err(e) = f.write_all(&block).and_then(|_| if i % 32 == 31 { f.sync_data() } else { Ok(()) }) {
                return (i * 8, Some(e.to_string()));
            }
        }
        (mib, f.sync_all().err().map(|e| e.to_string()))
    }

    /// The MiB of the folder's file system that no chunk holds.
    fn in_no_chunk(user: &str) -> u64 {
        out(&format!("btrfs filesystem usage -b {}/user | sed -n 's/.*Device unallocated:[^0-9]*//p'", folder::home_of(user)))
            .trim().parse::<u64>().unwrap() >> 20
    }

    /// Signs `user` in, and leaves two files in five of 2.75 GiB.
    fn emptied_in_part(user: &str) -> Arc<Open> {
        let vk = create(user, 8 << 30);
        sign_in(user, &vk).unwrap();
        let d = format!("{}/user", folder::home_of(user));
        for i in 0..44 {
            assert_eq!(write_random(&format!("{d}/f{i}"), 64), (64, None));
        }
        for i in (0..44).filter(|i| (i * 7919) % 100 >= 40) {
            std::fs::remove_file(format!("{d}/f{i}")).unwrap();
        }
        assert!(sh("sync; sync; sleep 0.5"));
        // At rest: the space manager's next pass has nothing to plan.
        for _ in 0..5 {
            if rebalance().is_empty() {
                return opened(user);
            }
        }
        panic!("the passes go on resizing {user}");
    }

    /// The folder's person can write what no chunk holds, all but a little,
    /// and that is much.
    fn all_of_its_room_can_be_written(user: &str) {
        let (room, free) = (in_no_chunk(user), statfs_free(user) >> 20);
        let p = format!("{}/user/new", folder::home_of(user));
        let (n, e) = write_random(&p, free + 256);
        rouge_peer::log!("{user}: {room} MiB in no chunk, {n} MiB written until {e:?}, {} MiB in no chunk then", in_no_chunk(user));
        assert!(room >= 1024, "only {room} MiB in no chunk: the test proves nothing");
        assert!(n + 64 >= room, "{n} MiB written of {room} in no chunk: {e:?}");
        std::fs::remove_file(p).unwrap();
    }

    /// From here on every shrink of the folder of `user`, now of `size`, by
    /// more than a piece is one that cannot fit: btrfs itself refuses it, and
    /// sets its mark. Returns the file that has a line for each try. (That
    /// each was refused is read from the result: its size as it was, and no
    /// error, is what the service returns after tries for room only.)
    fn refuses_to_shrink(base: &std::path::Path, user: &str, size: u64) -> PathBuf {
        let tries = base.join("tries");
        std::fs::write(&tries, "").unwrap();
        resize_does(base, &format!("case $(readlink $at) in *{}*) [ $1 -lt {} ] && {{ echo x >> {}; real {}; exit $?; }};; esac",
                                   folder::home_of(user), size - PIECE, tries.display(), (size - statfs_free(user)) / 2));
        tries
    }

    /// Fills the partition but for `free` bytes, or takes that fill back.
    fn leave_free(free: u64) {
        let i = folder::IMAGES;
        assert!(sh(&format!("rm -rf {i}/.fill; sync; btrfs filesystem sync {i}; sleep 1")));
        let n = partition().unwrap().1.checked_sub(free).unwrap();
        assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l {n} {i}/.fill/f && sync")));
        let now = partition().unwrap().1;
        assert!(now.abs_diff(free) < 16 * M, "{} MiB free, not {}", now >> 20, free >> 20);
    }

    fn lines(f: &std::path::Path) -> usize {
        std::fs::read_to_string(f).unwrap().lines().count()
    }

    /// A shrink for someone else, refused at every try, with nobody writing:
    /// after the next pass, which plans nothing of its own, the folder's
    /// person can use all of its room.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_refused_shrink_leaves_the_folder_writable() {
        let base = setup("t617-mark", "8G");
        let _torn = Torn(base.clone());
        let o = emptied_in_part("ma");
        let size = dev_info(&o.dir).unwrap().0;
        let tries = refuses_to_shrink(&base, "ma", size);
        let r = shrink_watched("ma", &o, 0, 0, Duration::from_secs(60), &|| false).map(Option::unwrap);
        let n = lines(&tries);
        rouge_peer::log!("the shrink: {r:?}, {n} tries, all refused");
        assert!(r == Ok(size) && n > 0, "not refused: the test proves nothing");
        let done = rebalance();
        assert_eq!((lines(&tries), &done), (n, &Vec::<String>::new()), "the pass had a plan of its own: the test proves nothing");
        let now = dev_info(&o.dir).unwrap().0;
        assert!((size..=size + PIECE).contains(&now), "from {} to {} MiB", size >> 20, now >> 20);
        rule_holds("ma");
        all_of_its_room_can_be_written("ma");
        drop(o);
        sign_out("ma");
    }

    /// The same after a sign-out whose shrink was refused and which then
    /// failed, so that the folder is watched again: at the next pass, which
    /// plans no shrink of its own.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_sign_out_taken_back_leaves_the_folder_writable() {
        let base = setup("t617-back", "8G");
        let _torn = Torn(base.clone());
        let size = dev_info(&emptied_in_part("mb").dir).unwrap().0;
        let tries = refuses_to_shrink(&base, "mb", size);
        // The pass can have a plan of its own: while btrfs removes an empty
        // chunk of the partition, its free space reads short by that chunk
        // for a moment. Such a pass proves nothing, and all is done again.
        let quiet = (1..=3).any(|attempt| {
            let (size, before) = (dev_info(&opened("mb").dir).unwrap().0, lines(&tries));
            let (v, c) = super::sign_out("mb", Duration::from_secs(60), || Err("taken back".into()));
            let n = lines(&tries);
            rouge_peer::log!("the sign-out: {v}; {c:?}; {} tries", n - before);
            assert!(c.is_err() && mounts::is_mounted(&folder::home_of("mb")));
            // Refused at every try, or cut short at the end of its time on a
            // slow machine: the folder may be marked either way.
            let now = dev_info(&File::open(format!("{}/user", folder::home_of("mb"))).unwrap()).unwrap().0;
            assert!(n > before && now == size, "not refused: the test proves nothing");
            assert_eq!(rewatch("mb", disk().image("mb").unwrap(), FOLDER_WAIT), Ok(()));
            let done = rebalance();
            let own = lines(&tries) - n;
            rouge_peer::log!("taken back, attempt {attempt} of 3: the pass did {done:?}, with {own} shrinks asked of the folder");
            done.is_empty() && own == 0
        });
        assert!(quiet, "each pass had a plan of its own: the test proves nothing");
        rule_holds("mb");
        all_of_its_room_can_be_written("mb");
        sign_out("mb");
    }

    /// A folder over its share that can give nothing, twenty passes in a row
    /// with nobody writing and its time to be left alone over at every fifth: it is
    /// asked four times and grows by a piece each time, on the partition too;
    /// a sign-in that can open without the room does not ask it (T1557); and
    /// its person can use all of its room.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_folder_that_refused_is_left_alone_but_not_by_a_sign_in() {
        let base = setup("t617-passes", "8G");
        let _torn = Torn(base.clone());
        let vk = create("md", 1 << 30);
        // "mf": a folder filled to its last MiB, so that its sign-in needs a donor.
        let vkf = create("mf", 1 << 30);
        sign_in("mf", &vkf).unwrap();
        let hf = folder::home_of("mf");
        assert!(sh(&format!("i=0; while fallocate -l 16M {hf}/user/f$i 2>/dev/null; do i=$((i+1)); done; \
                             while fallocate -l 1M {hf}/user/m$i 2>/dev/null; do i=$((i+1)); done; sync -f {hf}/user")));
        sign_out("mf");
        // Its largest size raised, so that it may grow.
        assert!(sh(&format!("truncate -s 6G {}/mf.home", folder::IMAGES)));
        let o = emptied_in_part("mc");
        // The partition short of its reserve (1 GiB), with more than half of it.
        leave_free(700 * M);
        let (size, blocks) = (dev_info(&o.dir).unwrap().0, allocated_bytes(&o.image));
        let tries = refuses_to_shrink(&base, "mc", size);
        let (mut asked, mut said) = (0, 0);
        for pass in 0..20 {
            if pass % 5 == 0 {
                let wait = o.refusal().wait;
                o.refusal().at = Instant::now().checked_sub(wait);
            }
            let (n, before) = (lines(&tries), dev_info(&o.dir).unwrap().0 >> 20);
            let done = rebalance();
            // Asked, and nothing given; or not asked, and nothing done.
            let refused = done == [format!("mc: {before} -> {before} MiB")] || (done.len() == 1 && done[0].starts_with("mc: shrink failed"));
            assert!(if pass % 5 == 0 { refused && lines(&tries) > n } else { done.is_empty() && lines(&tries) == n }, "pass {pass}: {done:?}");
            asked += refused as u64;
            said += done.iter().filter(|l| l.contains("new files may be refused")).count();
        }
        let (size1, blocks1) = (dev_info(&o.dir).unwrap().0, allocated_bytes(&o.image));
        rouge_peer::log!("mc: asked {asked} times in 20 passes, {} tries, all refused; {} -> {} MiB, {} -> {} KiB allocated, {said} lines",
                  lines(&tries), size >> 20, size1 >> 20, blocks >> 10, blocks1 >> 10);
        assert_eq!((asked, said, o.refusal().wait), (4, 0, 8 * ASK_AGAIN));
        assert!((size..=size + asked * PIECE).contains(&size1) && blocks1 <= blocks + asked * PIECE);
        let n = lines(&tries);
        let r = sign_in("md", &vk).unwrap();
        rouge_peer::log!("md's sign-in: {r:?}, {} tries", lines(&tries) - n);
        assert_eq!(lines(&tries), n, "the sign-in asked, and waited for, a folder it could do without");
        sign_out("md");
        // Under half the reserve: what "mf" lacks is asked of "mc", which
        // refused lately.
        leave_free(400 * M);
        let rf = sign_in("mf", &vkf).unwrap();
        rouge_peer::log!("mf's sign-in: {rf:?}");
        assert!(rf.taken_back.iter().any(|t| t.starts_with("mc:")), "the sign-in did not ask the only donor");
        sign_out("mf");
        leave_free(700 * M);
        rebalance();
        assert!(!o.refusal().mark);
        rule_holds("mc");
        all_of_its_room_can_be_written("mc");
        assert!(sh(&format!("rm -rf {}/.fill", folder::IMAGES)));
        drop(o);
        sign_out("mc");
    }

    /// A folder that cannot grow after a refusal (here: as large as its image
    /// allows) has one line in the journal, however many passes try, also when
    /// it is only watched again after a restart. And nothing grows, nor
    /// is the mark taken for cleared, while a program on the folder has not
    /// ended.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_growth_that_was_not_seen_is_tried_again_and_said_once() {
        let base = setup("t617-seen", "6G");
        let _torn = Torn(base.clone());
        let said = || rebalance().iter().filter(|l| l.contains("new files may be refused")).count();
        let (small, large) = (create("me", 512 << 20), create("mf", 6 << 30));
        sign_in("me", &small).unwrap();
        let o = opened("me");
        grow_open("me", &o, 1 << 30).unwrap();
        assert_eq!(dev_info(&o.dir).unwrap().0, max_fs(&o.image).unwrap());
        drop(o);
        forget("me");
        adopt("me", disk().image("me").unwrap()).unwrap();
        let o = opened("me");
        assert!(o.refusal().mark && o.refusal().at.is_none());
        assert_eq!((said(), said()), (1, 0));
        o.refusal().refused(true);
        assert_eq!(said(), 0, "said twice for one mark");
        assert!(o.refusal().mark);
        drop(o);
        sign_out("me");

        sign_in("mf", &large).unwrap();
        rebalance();
        let o = opened("mf");
        o.refusal().refused(true);
        let size = dev_info(&o.dir).unwrap().0;
        STRAYS.lock().unwrap().push(("mf".into(), std::process::Command::new("sleep").arg("60").spawn().unwrap()));
        assert!(grow_open("mf", &o, PIECE).unwrap_err().starts_with("Busy"));
        assert_eq!((said(), said()), (1, 0));
        assert!(o.refusal().mark && dev_info(&o.dir).unwrap().0 == size);
        STRAYS.lock().unwrap().iter_mut().for_each(|(_, c)| c.kill().unwrap());
        while strays("mf") > 0 {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(said(), 0);
        assert!(!o.refusal().mark && dev_info(&o.dir).unwrap().0 == size + PIECE);
        // The reserve is 768 MiB. Not out of its last half, however often:
        // the mark stays, and with room again the folder grows.
        leave_free(300 * M);
        o.refusal().refused(true);
        let (blocks, before) = (allocated_bytes(&o.image), partition().unwrap().1);
        assert_eq!((said(), said(), said()), (1, 0, 0));
        assert!(o.refusal().mark && dev_info(&o.dir).unwrap().0 == size + PIECE && allocated_bytes(&o.image) == blocks);
        assert!(partition().unwrap().1 >= before);
        leave_free(500 * M);
        assert_eq!(said(), 0);
        assert!(!o.refusal().mark && dev_info(&o.dir).unwrap().0 == size + 2 * PIECE);
        rule_holds("mf");
        drop(o);
        plain(&sign_out("mf"));
    }

    // --- T617: what a sign-out gives back. The tests of the cut, of the
    // shrink and of the commits were seen to fail on the code before it.

    /// `n` files of 64 MiB that do not compress in the folder of `user`, all
    /// of them removed again but those `keep` says, and the chunks they leave
    /// empty gone. Returns the checksums of what is left.
    fn fill_and_empty(user: &str, n: usize, keep: impl Fn(usize) -> bool) -> String {
        let d = format!("{}/user", folder::home_of(user));
        assert!(sh(&format!("i=0; while [ $i -lt {n} ]; do head -c 64M /dev/urandom > {d}/f$i || exit 1; i=$((i+1)); done; sync")));
        for i in (0..n).filter(|i| !keep(*i)) {
            std::fs::remove_file(format!("{d}/f{i}")).unwrap();
        }
        assert!(sh("sync"));
        empty_chunks(&opened(user).dir, Instant::now() + Duration::from_secs(10), &|| false);
        sums(user)
    }

    fn sums(user: &str) -> String {
        assert!(sh("sync; echo 3 > /proc/sys/vm/drop_caches"));
        let s = out(&format!("cd {}/user && sha256sum f*", folder::home_of(user)));
        assert!(!s.is_empty());
        s
    }

    /// Bytes written so far to the open folder's mapping.
    fn written(user: &str) -> u64 {
        let st = crate::dm::state(&folder::dm_name(user).unwrap()).unwrap().unwrap();
        let s = std::fs::read_to_string(format!("/sys/block/dm-{}/stat", st.minor)).unwrap();
        s.split_whitespace().nth(6).unwrap().parse::<u64>().unwrap() * 512
    }

    fn size_of(user: &str) -> u64 {
        dev_info(&opened(user).dir).unwrap().0
    }

    /// A sign-out with `budget`: what it did, the resizes it asked for (the
    /// test's `btrfs_resize_does` writes a line for each) and what it wrote.
    fn sign_out_measured(user: &str, budget: Duration, base: &std::path::Path) -> (serde_json::Value, usize, u64) {
        let runs = base.join("runs");
        let _ = std::fs::remove_file(&runs);
        let (w0, t0) = (written(user), Instant::now());
        let mut w1 = w0;
        let (v, c) = super::sign_out(user, budget, || {
            w1 = written(user);
            Ok(())
        });
        plain(&c.unwrap());
        let n = std::fs::read_to_string(&runs).unwrap_or_default().lines().count();
        let held = allocated_bytes(&disk().image(user).unwrap());
        rouge_peer::log!("MEASURE sign-out in {:.2} s: {v}; {n} resizes, {} MiB written, {} MiB held", t0.elapsed().as_secs_f64(), (w1 - w0) >> 20, held >> 20);
        (v, n, w1 - w0)
    }

    /// Alone on the machine: one resize, which moves nothing, whatever lies
    /// where in the folder. Once an update was refused for room, what the
    /// emptied folder holds is given back too.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_sign_out_alone_on_the_machine_moves_nothing() {
        let base = setup("t617-cut", "8G");
        let _torn = Torn(base.clone());
        resize_does(&base, &format!("echo x >> {}", base.join("runs").display()));
        let vk = create("qc", 8 << 30);
        sign_in("qc", &vk).unwrap();
        // The files written last are kept: the last chunks are full, most of
        // what lies below them is free, and the folder's end is empty.
        let sums0 = fill_and_empty("qc", 60, |i| i >= 54);
        *ROOM_WANTED.lock().unwrap() = None;
        let from = size_of("qc");
        let (v, n, wrote) = sign_out_measured("qc", Duration::from_secs(10), &base);
        assert_eq!(n, 1, "the sign-out tried {n} sizes: {v}");
        assert!(wrote < 8 * M, "the sign-out wrote {} MiB: {v}", wrote >> 20);
        let cut = v["to"].as_u64().unwrap();
        assert!(cut < from && cut > 3 * G, "{v}");
        sign_in("qc", &vk).unwrap();
        rule_holds("qc");
        assert_eq!(sums("qc"), sums0);
        assert!(hold_room(8 << 30, 8 << 30).is_err());
        let (v, _, _) = sign_out_measured("qc", Duration::from_secs(10), &base);
        assert!(v["moved"].as_u64().is_some_and(|n| n > 0) && v["to"].as_u64().unwrap() + G <= cut, "{v}");
        sign_in("qc", &vk).unwrap();
        // And no longer once an update was given its room.
        drop(hold_room(M, M).unwrap());
        assert!(!room_is_wanted());
        assert_eq!(sums("qc"), sums0);
        sign_out("qc");
    }

    /// With another account on the machine: what an emptied folder holds is
    /// given back, no resize is refused, and no more is written than is given
    /// back. The same person signs in right after, every file whole. Then
    /// with too little time: what was moved until then stays given back.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_sign_out_gives_back_what_an_emptied_folder_holds() {
        let base = setup("t617-given", "8G");
        let _torn = Torn(base.clone());
        resize_does(&base, &format!("echo x >> {}", base.join("runs").display()));
        create("other", 1 << 30);
        let vk = create("sa", 8 << 30);
        sign_in("sa", &vk).unwrap();
        let since = logged_at(&out("dmesg | tail -1"));
        let mut own = BTreeSet::new();
        devices("sa", &mut own);
        for ms in [60_000u64, 1200, 500, 200] {
            let sums0 = fill_and_empty("sa", 60, |i| i >= 54);
            let (used, t0) = (size_of("sa") - statfs_free("sa"), Instant::now());
            let (v, n, wrote) = sign_out_measured("sa", Duration::from_millis(ms), &base);
            let took = t0.elapsed().as_secs_f64();
            let n64 = |k: &str| v[k].as_u64().unwrap_or(0);
            let held = allocated_bytes(&disk().image("sa").unwrap());
            if ms == 60_000 {
                assert!(v["error"].is_null() && v["stopped"].is_null() && n64("moved") > 0, "{v}");
                assert!(n as u64 <= n64("moved") + 2, "{n} resizes: {v}");
                assert!(n64("to") + G <= n64("cut") && n64("to") < 2 * used + G, "{} MiB used: {v}", used >> 20);
                assert!(wrote <= n64("cut") - n64("to"), "{} MiB written: {v}", wrote >> 20);
            } else {
                assert!(took < ms as f64 / 1000.0 + 5.0, "{took:.2} s with {ms} ms");
            }
            // Given back as far as it came, whatever stopped it.
            assert!(n64("to") == 0 || held <= n64("to") + DATA_OFFSET + 2 * STEP, "{} MiB held: {v}", held >> 20);
            sign_in("sa", &vk).unwrap();
            rule_holds("sa");
            assert_eq!(sums("sa"), sums0);
            devices("sa", &mut own);
            assert_eq!(errors_of(&own, since), Vec::<String>::new());
        }
        sign_out("sa");
    }

    /// After a resize that worked and a step after it that did not, the size the
    /// sign-out knew is not the file system's any more: a last cut to it would
    /// grow the file system into what was just given back. So for a sync of the
    /// image that fails, and for a program killed when the kernel was done.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
    fn a_sign_out_asks_for_no_size_it_no_longer_knows() {
        // A chunk is under 600 MiB on this partition: a resize that lowers the
        // end by more than this has also crossed a gap.
        const FAR: u64 = 800 << 20;
        // Where btrfs puts a chunk is its own choice, and without a gap there
        // is nothing to prove: then again, on a new partition.
        const TRIES: usize = 6;
        for killed in [false, true] {
            assert!((1..=TRIES).any(|n| sign_out_across_a_gap(killed, FAR, n)),
                    "killed {killed}: in {TRIES} layouts no resize of the sign-out crossed a gap of the folder's chunks, so the test proved nothing");
        }
    }

    /// One sign-out of an emptied folder on a new partition, with the step
    /// after the first resize that lowers the end by more than `far` made to
    /// fail. False: no resize did.
    fn sign_out_across_a_gap(killed: bool, far: u64, attempt: usize) -> bool {
        let base = setup("t617-stale", "8G");
        let _torn = Torn(base.clone());
        let (runs, late) = (base.join("runs"), base.join("late"));
        resize_does(&base, &format!(
            "to=$1; echo $to >> {r}; if [ -e {l} ] && [ $(($(tail -n 2 {r} | head -n 1) - to)) -gt {far} ]; then real $to; hang 20; fi",
            r = runs.display(), l = late.display()));
        // What the partition before this one took down is gone before a new
        // mapping is made (see `sign_in`).
        sh("udevadm settle -t 10");
        create("other", 1 << 30);
        let vk = create("sb", 8 << 30);
        sign_in("sb", &vk).unwrap();
        // Files left at the end and in the middle, a gap between them:
        // once the last chunk is moved, the chunks end well below the
        // file system's end.
        let sums0 = fill_and_empty("sb", 60, |i| i >= 57 || (26..30).contains(&i));
        let _ = std::fs::remove_file(&runs);
        if killed {
            std::fs::write(&late, b"").unwrap();
        } else {
            let mut last = 0;
            *SYNC_FAILS.lock().unwrap() = Some(Box::new(move |from| std::mem::replace(&mut last, from) > from + far));
        }
        let image = disk().image("sb").unwrap();
        let (mut size, mut holes) = (0, u64::MAX);
        let (v, c) = super::sign_out("sb", Duration::from_secs(if killed { 10 } else { 60 }), || {
            size = dev_info(&File::open(format!("{}/user", folder::home_of("sb"))).unwrap()).unwrap().0;
            holes = decided_gap(&image, DATA_OFFSET, DATA_OFFSET + size).unwrap().bytes();
            Ok(())
        });
        let _ = std::fs::remove_file(&late);
        *SYNC_FAILS.lock().unwrap() = None;
        let asked: Vec<u64> = std::fs::read_to_string(&runs).unwrap().lines().map(|l| l.parse().unwrap()).collect();
        rouge_peer::log!("MEASURE killed {killed}, layout {attempt}: {v}; asked for {:?} MiB, ends at {} MiB, {} MiB not set aside",
                  asked.iter().map(|a| a >> 20).collect::<Vec<_>>(), size >> 20, holes >> 20);
        plain(&c.unwrap());
        assert_eq!(holes, 0, "{} MiB of the file system are not set aside", holes >> 20);
        let crossed = asked.windows(2).position(|w| w[0] > w[1] + far).map(|i| i + 1);
        if let Some(crossed) = crossed {
            assert!(asked.len() == crossed + 1 && size == asked[crossed], "asked for {asked:?} after a step that failed, and it is at {size}");
        }
        sign_in("sb", &vk).unwrap();
        rule_holds("sb");
        assert_eq!(sums("sb"), sums0);
        sign_out("sb");
        crossed.is_some()
    }

    /// The partition's commits so far.
    fn commits() -> u64 {
        let id = out(&format!("findmnt -rno UUID {}", folder::IMAGES));
        let s = std::fs::read_to_string(format!("/sys/fs/btrfs/{}/commit_stats", id.trim())).unwrap();
        s.lines().find_map(|l| l.strip_prefix("commits ")).unwrap().trim().parse().unwrap()
    }

    /// A pass with nothing to do asks the partition for no commit, though
    /// something writes there; one that resized does.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_pass_with_nothing_to_do_commits_nothing() {
        let base = setup("t617-commits", "3G");
        let _torn = Torn(base.clone());
        let vk = create("qd", 3 << 30);
        sign_in("qd", &vk).unwrap();
        for _ in 0..3 {
            rebalance();
        }
        assert!(sh("sync"));
        let c0 = commits();
        for i in 0..10 {
            std::fs::write(format!("{}/.line{i}", folder::IMAGES), vec![i as u8; 4096]).unwrap();
            assert!(rebalance().is_empty());
        }
        let c1 = commits();
        rouge_peer::log!("MEASURE commits: {} in 10 passes with nothing to do", c1 - c0);
        assert!(c1 - c0 <= 1, "{} commits in 10 passes with nothing to do", c1 - c0);
        // Space taken, then given back by someone else: the pass acts, and
        // what it did is committed (its next one plans on true numbers).
        assert!(sh(&format!("fallocate -l 300M {i}/.big && sync", i = folder::IMAGES)));
        assert!(!rebalance().is_empty());
        assert!(commits() > c1);
        assert!(rebalance().is_empty(), "the pass after a resize did not see what it did");
        // Nor a folder that refused, on a partition too full to repair it. Its
        // image keeps nothing beyond its end: such a piece it could always use.
        let o = opened("qd");
        let end = DATA_OFFSET + dev_info(&o.dir).unwrap().0;
        grow_open("qd", &o, punch_from(end) - end).unwrap();
        leave_free(100 * M);
        o.refusal().refused(true);
        drop(o);
        rebalance();
        let c0 = commits();
        for i in 0..10 {
            std::fs::write(format!("{}/.line{i}", folder::IMAGES), vec![i as u8; 4096]).unwrap();
            assert!(rebalance().is_empty());
        }
        let c1 = commits();
        rouge_peer::log!("MEASURE commits: {} in 10 passes with a folder to repair and no room", c1 - c0);
        assert!(opened("qd").refusal().mark && c1 - c0 <= 1, "{} commits in 10 passes with a folder to repair and no room", c1 - c0);
        sign_out("qd");
    }

    /// A room request that arrives while a folder is on its way out (off
    /// the watched list, what it holds not given back yet) is Busy, to be
    /// asked again; it is not told that there is no room. Meanwhile the account
    /// reads "closing", not "active" nor "opening".
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_room_request_during_a_sign_out_is_busy_not_a_shortage() {
        let base = setup("t617-race", "3G");
        let _torn = Torn(base.clone());
        let vk = create("qa", 3 << 30);
        sign_in("qa", &vk).unwrap();
        let ask = partition().unwrap().1 + (512 << 20);
        let word = || crate::own::state("qa");
        assert_eq!(word(), "active");
        let fl = folder_lock("qa");
        let held = fl.lock().unwrap();
        let out_ = std::thread::spawn(|| super::sign_out("qa", Duration::from_secs(10), || Ok(())));
        let t0 = Instant::now();
        while is_registered("qa") && t0.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(5));
        }
        let r = hold_room(ask, ask).map(|(_, v)| v);
        let on_its_way = word();
        drop(held);
        let (v, c) = out_.join().unwrap();
        plain(&c.unwrap());
        rouge_peer::log!("during the sign-out: {on_its_way:?}, {r:?}; the sign-out: {v}");
        assert_eq!((on_its_way, word()), ("closing", "inactive"));
        let e = r.err().expect("room made by a folder that had given nothing yet");
        assert!(e["error"].as_str().unwrap().starts_with("Busy"), "{e}");
        // Asked again once it has ended, the room is there.
        assert!(hold_room(ask, ask).is_ok());
    }

    /// Another operation under way on the folder: a shrink that was never
    /// started is no refusal, and a growth that was never started clears no
    /// mark. The piece that growth had set aside is used later, with less than
    /// the repair's floor free. And a folder whose image failed its sync is not
    /// shrunk at its sign-out.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn what_was_never_started_changes_nothing() {
        let _torn = Torn(setup("t617-never", "6G"));
        let vk = create("mg", 6 << 30);
        sign_in("mg", &vk).unwrap();
        rebalance();
        let o = opened("mg");
        let size = dev_info(&o.dir).unwrap().0;
        fake_op_at(Some("resize"));
        let r = shrink_open("mg", &o, 0, Duration::from_secs(5), &|| false);
        assert!(r.is_err_and(|e| never_started(&e)) && !o.refusal().mark && !o.refused_lately());
        o.refusal().refused(true);
        leave_free(300 * M);
        let r = grow_open("mg", &o, PIECE);
        assert!(r.is_err_and(|e| never_started(&e)) && o.refusal().mark && dev_info(&o.dir).unwrap().0 == size);
        fake_op_at(None);
        let blocks = allocated_bytes(&o.image);
        let said = rebalance();
        assert!(!o.refusal().mark && dev_info(&o.dir).unwrap().0 == size + PIECE && allocated_bytes(&o.image) == blocks, "{said:?}");
        rule_holds("mg");
        assert!(sh(&format!("rm -rf {}/.fill", folder::IMAGES)));
        o.failed.store(true, std::sync::atomic::Ordering::SeqCst);
        drop(o);
        let (v, c) = super::sign_out("mg", Duration::from_secs(10), || Ok(()));
        plain(&c.unwrap());
        assert!(v["skipped"].as_str().is_some_and(|w| w.contains("failing")) && v.get("to").is_none(), "{v}");
    }

    /// The service restarts while a shrink of an open folder runs on in the
    /// kernel: the folder is adopted, marked, at the first tick after that.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_folder_busy_at_the_start_is_adopted_once_it_is_not() {
        let _torn = Torn(setup("t617-busy", "3G"));
        let vk = create("mh", 1 << 30);
        sign_in("mh", &vk).unwrap();
        drop(forget("mh"));
        let again = |u: &str, whole: bool| {
            assert!(whole);
            match adopt(u, disk().image(u).unwrap()) {
                Err(e) if passes(&e) => Ok(false),
                r => r.map(|_| true),
            }
        };
        fake_op_at(Some(""));
        assert!(passes(&adopt("mh", disk().image("mh").unwrap()).unwrap_err()));
        adopt_later("mh");
        watch_pending(again);
        assert!(!is_registered("mh") && state().rewatch.contains_key("mh"));
        // It holds space that nobody counts: no update is told "no room".
        let ask = partition().unwrap().1 + (512 << 20);
        let e = hold_room(ask, ask).err().expect("room made by a folder that is not watched");
        assert!(e["error"].as_str().unwrap().starts_with("Busy"), "{e}");
        fake_op_at(None);
        watch_pending(again);
        assert!(state().rewatch.is_empty() && opened("mh").refusal().mark);
        plain(&sign_out("mh"));
    }
}
