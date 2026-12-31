//! After a pause, little memory is free: paused apps' memory is pushed out,
//! until `ENOUGH` is available, so that the dialog and a password check have
//! it. Those of people who are not in front go first, the largest first
//! within each. It takes from paused units only, never from a desktop, and
//! waits while the desktop in front is stalled. A unit that gives nothing
//! back is left, and there is a limit of time for each. It stops where the swap the
//! rule does not count begins: past it systemd-oomd ends programs. On a
//! thread of its own: one write can take seconds.

use crate::cgroups::{Tree, Unit};
use crate::read::{full_total, Sources};
use crate::rule::{Reading, MIB, SWAP_KEPT};
use std::cell::Cell;
use std::os::fd::OwnedFd;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

pub const ENOUGH: u64 = 1024 * MIB;
/// One write's most. A write under way when the person says "go on" is let
/// finish: it can only take pages from a unit that was just thawed, and
/// freezes nothing.
const STEP: u64 = 16 * MIB;
/// How many writes a unit is judged by. One says little: parts of an app's
/// memory compress far worse than the rest.
const SAMPLE: u32 = 8;
/// The longest spent on one unit.
const UNIT: Duration = Duration::from_secs(10);
/// The share of the time since the last step in which the desktop in front
/// was stalled, above which nothing is pushed out.
const STALLED: f64 = 0.10;
const WAIT: Duration = Duration::from_millis(200);

#[derive(Debug, PartialEq, Eq)]
enum Want {
    Enough,
    /// Still short, and no swap to spare.
    NoRoom,
    Push(u64),
}

/// How much to ask for next. With swap on a disk (T086) this is the function
/// that changes.
fn want(r: &Reading) -> Want {
    let short = ENOUGH.saturating_sub(r.available);
    let spare = r.swap_free.saturating_sub((r.swap_total as f64 * SWAP_KEPT) as u64);
    match short.min(STEP).min(spare) {
        _ if short == 0 => Want::Enough,
        0 => Want::NoRoom,
        n => Want::Push(n),
    }
}

/// Whether there is no swap to spare.
pub fn no_swap(r: &Reading) -> bool {
    r.swap_free <= (r.swap_total as f64 * SWAP_KEPT) as u64
}

/// What the walk sees and does.
pub trait Machine {
    fn now(&self) -> Duration;
    fn sleep(&self, time: Duration);
    /// The person in front, where that is known.
    fn front(&self) -> Option<u32>;
    fn reading(&self) -> Option<Reading>;
    /// The unit's resident memory.
    fn current(&self, unit: &Unit) -> Option<u64>;
    /// Ask the kernel to push out this much of it, unless cancelled right
    /// before. False if the unit is gone or cannot be written.
    fn push(&self, unit: &Unit, bytes: u64, cancelled: &dyn Fn() -> bool) -> bool;
    /// Whether the desktop of the person in front has been stalled since
    /// this was last asked.
    fn front_stalled(&self) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Enough,
    Cancelled,
    /// Still short, and pushing out gives nothing more: every unit was
    /// looked at, and none gave anything back.
    Useless,
    /// The units, the figures or the swap ran out.
    Done,
}

/// Those not in front first, the largest first within each.
pub fn order(units: &mut [Unit], front: Option<u32>) {
    units.sort_by(|a, b| (Some(a.uid) == front, b.bytes, &a.path).cmp(&(Some(b.uid) == front, a.bytes, &b.path)));
}

pub fn walk(units: &[Unit], m: &impl Machine, cancelled: &dyn Fn() -> bool) -> End {
    // Units written to, those of them that gave nothing, and whether one
    // could not be looked at: of that one nothing is known.
    let (mut tried, mut useless, mut unread) = (0, 0, false);
    for u in units {
        let mut unit_began = m.now();
        // Whether this unit was written to, and ever gave something.
        let (mut asked, mut gave) = (false, false);
        // Of the sample under way: writes, what came of them, what was asked.
        let (mut writes, mut won, mut of) = (0, 0i64, 0i64);
        loop {
            if cancelled() {
                return End::Cancelled;
            }
            if m.now().saturating_sub(unit_began) >= UNIT {
                break;
            }
            let Some(r) = m.reading() else { return End::Done };
            let want = match want(&r) {
                Want::Enough => return End::Enough,
                Want::NoRoom => return End::Done,
                Want::Push(n) => n,
            };
            if m.front_stalled() {
                m.sleep(WAIT);
                // The walk's time, not this unit's.
                unit_began += WAIT;
                continue;
            }
            let Some(before) = m.current(u) else {
                unread = true;
                break;
            };
            // Nothing of it is resident: nothing to ask for, and nothing
            // that it could give.
            if before == 0 {
                asked = true;
                break;
            }
            if !m.push(u, want, cancelled) {
                if cancelled() {
                    return End::Cancelled;
                }
                unread = true;
                break;
            }
            // Its own figures over this write, against what the compressed
            // copy took: what others did meanwhile says nothing about it.
            // A figure that cannot be read says nothing either.
            let used = |r: &Reading| r.zram.map(|z| z.1);
            let (Some(now), Some(then), Some(after)) = (m.current(u), used(&r), m.reading().and_then(|a| used(&a))) else {
                unread = true;
                break;
            };
            asked = true;
            let one = before.saturating_sub(now) as i64 - after.saturating_sub(then) as i64;
            let meant = before.min(want) as i64;
            gave |= one >= meant / 4;
            (writes, won, of) = (writes + 1, won + one, of + meant);
            if writes == SAMPLE {
                if won < of / 8 {
                    break;
                }
                gave = true;
                (writes, won, of) = (0, 0, 0);
            }
        }
        // One that gave until it had no more is not one that gives nothing.
        tried += usize::from(asked);
        useless += usize::from(asked && !gave);
    }
    if tried > 0 && useless == tried && !unread {
        End::Useless
    } else {
        End::Done
    }
}

struct Real {
    tree: Tree,
    sources: Sources,
    /// The stall's total in front at the last look, and when.
    stall: Cell<Option<(u32, Duration, [u64; 2])>>,
}

impl Machine for Real {
    fn now(&self) -> Duration {
        crate::sys::now()
    }
    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }
    fn front(&self) -> Option<u32> {
        rouge_peer::session::front("seat0")
    }
    fn reading(&self) -> Option<Reading> {
        self.sources.reading().ok()
    }
    fn current(&self, u: &Unit) -> Option<u64> {
        self.tree.current(u.uid, &u.path, u.id).ok()
    }
    fn push(&self, u: &Unit, bytes: u64, cancelled: &dyn Fn() -> bool) -> bool {
        match self.tree.reclaim(u.uid, &u.path, u.id, bytes, cancelled) {
            Ok(()) => true,
            // It moved less than asked: the figures say how much.
            Err(e) => e.raw_os_error() == Some(libc::EAGAIN),
        }
    }
    fn front_stalled(&self) -> bool {
        let Some(uid) = self.front() else { return false };
        // The person's desktop services. The compositor itself runs in the
        // login session's scope, which is not measured here (T1317).
        let session = self.tree.root.join(format!("user.slice/user-{uid}.slice/user@{uid}.service/session.slice"));
        let total = |f: &str| std::fs::read_to_string(session.join(f)).ok().and_then(|p| full_total(&p)).unwrap_or(0);
        let now = (uid, self.now(), ["memory.pressure", "io.pressure"].map(total));
        let Some(then) = self.stall.replace(Some(now)).filter(|t| t.0 == uid) else { return false };
        let span = now.1.saturating_sub(then.1).as_micros() as f64;
        (0..2).any(|i| now.2[i].saturating_sub(then.2[i]) as f64 > span * STALLED)
    }
}

#[derive(Default)]
struct Slot {
    next: Option<(u64, Vec<Unit>)>,
    busy: bool,
    /// The units of the last walk, if it found pushing out useless, and
    /// when.
    found: Option<(Vec<u64>, Duration)>,
}

#[derive(Default)]
struct Shared {
    slot: Mutex<Slot>,
    pushed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Slot> {
        self.slot.lock().unwrap_or_else(|e| e.into_inner())
    }
}

pub struct Reclaim {
    shared: Arc<Shared>,
    /// Raised to stop what is under way: by the guard before it thaws.
    round: Arc<AtomicU64>,
}

fn ids(units: &[Unit]) -> Vec<u64> {
    let mut ids: Vec<u64> = units.iter().map(|u| u.id).collect();
    ids.sort_unstable();
    ids
}

impl Reclaim {
    pub fn start(round: Arc<AtomicU64>, wake: Arc<OwnedFd>) -> std::io::Result<Reclaim> {
        Reclaim::on(round, wake, || Real { tree: Tree::default(), sources: Sources::default(), stall: Cell::new(None) })
    }

    fn on<M: Machine>(round: Arc<AtomicU64>, wake: Arc<OwnedFd>, machine: impl FnOnce() -> M + Send + 'static) -> std::io::Result<Reclaim> {
        let shared = Arc::new(Shared::default());
        let (theirs, now) = (shared.clone(), round.clone());
        std::thread::Builder::new().name("reclaim".into()).stack_size(256 * 1024).spawn(move || {
            // Behind the desktop for the processor.
            // SAFETY: no pointers; on Linux it is this thread's alone.
            unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10) };
            let machine = machine();
            loop {
                let (mine, mut units) = {
                    let slot = theirs.lock();
                    let mut slot = theirs.pushed.wait_while(slot, |s| s.next.is_none()).unwrap_or_else(|e| e.into_inner());
                    slot.busy = true;
                    slot.next.take().unwrap_or_default()
                };
                order(&mut units, machine.front());
                let cancelled = || now.load(Ordering::Acquire) != mine;
                let end = walk(&units, &machine, &cancelled);
                // Not busy before the loop is woken, and the line written
                // without the lock.
                let mut slot = theirs.lock();
                slot.busy = false;
                // What one walk found does not outlive the next, or the pause.
                if !cancelled() {
                    slot.found = (end == End::Useless).then(|| (ids(&units), machine.now()));
                }
                drop(slot);
                if end == End::Useless {
                    note!("pausing does not free enough: the {} paused units give no more memory back", units.len());
                }
                crate::sys::wake(&wake);
            }
        })?;
        Ok(Reclaim { shared, round })
    }

    /// Push out these. Only the last word is kept.
    pub fn push(&self, units: Vec<Unit>) {
        let mut slot = self.shared.lock();
        slot.next = Some((self.round.load(Ordering::Acquire), units));
        self.shared.pushed.notify_one();
    }

    pub fn stop(&self) {
        self.round.fetch_add(1, Ordering::Release);
        let mut slot = self.shared.lock();
        slot.next = None;
    }

    pub fn busy(&self) -> bool {
        let slot = self.shared.lock();
        slot.busy || slot.next.is_some()
    }

    pub fn found(&self) -> Option<(Vec<u64>, Duration)> {
        self.shared.lock().found.clone()
    }
}

#[cfg(test)]
mod tests;
