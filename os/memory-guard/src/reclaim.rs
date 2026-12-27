//! After a pause, little memory is free: paused apps' memory is pushed out,
//! until `ENOUGH` is available, so that the dialog and a password check have
//! it. Those of people who are not in front go first, the largest first
//! within each. It takes from paused units only, never from a desktop, and
//! waits while the desktop in front is stalled. A unit that gives nothing
//! back is left, and there are limits of time. It stops where the swap the
//! rule does not count begins: past it systemd-oomd ends programs. On a
//! thread of its own: one write can take seconds.

use crate::cgroups::{Tree, Unit};
use crate::read::Sources;
use crate::rule::{Reading, MIB, SWAP_KEPT};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

pub const ENOUGH: u64 = 1024 * MIB;
/// One write's most, so that "go on" is not waited with for long.
const STEP: u64 = 64 * MIB;
/// The longest spent on one unit, and on one walk over them all.
const UNIT: Duration = Duration::from_secs(10);
const WALK: Duration = Duration::from_secs(30);
/// The share of the last 10 s, in percent, in which the desktop in front was
/// stalled, above which nothing is pushed out.
const STALLED: f64 = 10.0;
const WAIT: Duration = Duration::from_millis(200);

/// How much to ask for next; nothing once enough is available or the free
/// swap is down to what is kept. With swap on a disk (T086) this is the
/// function that changes.
fn want(r: &Reading) -> u64 {
    let spare = r.swap_free.saturating_sub((r.swap_total as f64 * SWAP_KEPT) as u64);
    ENOUGH.saturating_sub(r.available).min(STEP).min(spare)
}

/// What the walk sees and does.
pub trait Machine {
    fn now(&self) -> Duration;
    fn sleep(&self, time: Duration);
    fn reading(&self) -> Option<Reading>;
    /// The unit's resident memory.
    fn current(&self, unit: &Unit) -> Option<u64>;
    /// Ask the kernel to push out this much of it. False if the unit is
    /// gone or cannot be written.
    fn push(&self, unit: &Unit, bytes: u64) -> bool;
    /// Whether the desktop of the person in front is stalled.
    fn front_stalled(&self) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Enough is available, or there is no swap to spare.
    Enough,
    Cancelled,
    /// Every unit gave nothing back: only ending one helps.
    Useless,
    /// The units or the time ran out.
    Done,
}

/// Those not in front first, the largest first within each.
pub fn order(units: &mut [Unit], front: Option<u32>) {
    units.sort_by(|a, b| (Some(a.uid) == front, b.bytes, &a.path).cmp(&(Some(b.uid) == front, a.bytes, &b.path)));
}

pub fn walk(units: &[Unit], m: &impl Machine, cancelled: &dyn Fn() -> bool) -> End {
    let began = m.now();
    let mut useless = 0;
    for u in units {
        let unit_began = m.now();
        let mut gave = false;
        loop {
            if cancelled() {
                return End::Cancelled;
            }
            if m.now().saturating_sub(began) >= WALK {
                return End::Done;
            }
            if m.now().saturating_sub(unit_began) >= UNIT {
                break;
            }
            let Some(r) = m.reading() else { return End::Done };
            let want = want(&r);
            if want == 0 {
                return End::Enough;
            }
            if m.front_stalled() {
                m.sleep(WAIT);
                continue;
            }
            let Some(before) = m.current(u) else { break };
            // Again, right before the write.
            if cancelled() {
                return End::Cancelled;
            }
            if !m.push(u, want) {
                break;
            }
            // Its own figures over this write, against what the compressed
            // copy took: what others did meanwhile says nothing about it.
            let fell = before.saturating_sub(m.current(u).unwrap_or(before));
            let used = |r: &Reading| r.zram.map_or(0, |z| z.1);
            let grew = m.reading().map_or(0, |after| used(&after).saturating_sub(used(&r)));
            if fell < grew.saturating_add(want / 4) {
                // One that gave until it had no more is not one of these.
                useless += usize::from(!gave);
                break;
            }
            gave = true;
        }
    }
    if !units.is_empty() && useless == units.len() {
        End::Useless
    } else {
        End::Done
    }
}

struct Real {
    tree: Tree,
    sources: Sources,
    front: Option<u32>,
}

impl Machine for Real {
    fn now(&self) -> Duration {
        crate::sys::now()
    }
    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }
    fn reading(&self) -> Option<Reading> {
        self.sources.reading().ok()
    }
    fn current(&self, u: &Unit) -> Option<u64> {
        self.tree.current(u.uid, &u.path, u.id).ok()
    }
    fn push(&self, u: &Unit, bytes: u64) -> bool {
        match self.tree.reclaim(u.uid, &u.path, u.id, bytes) {
            Ok(()) => true,
            // It moved less than asked: the figures say how much.
            Err(e) => e.raw_os_error() == Some(libc::EAGAIN),
        }
    }
    fn front_stalled(&self) -> bool {
        self.front.is_some_and(|uid| {
            let session = self.tree.root.join(format!("user.slice/user-{uid}.slice/user@{uid}.service/session.slice"));
            ["memory.pressure", "io.pressure"].iter().any(|f| std::fs::read_to_string(session.join(f)).ok().and_then(|p| full_avg10(&p)).is_some_and(|a| a > STALLED))
        })
    }
}

/// The `avg10` of the `full` line of a pressure file.
fn full_avg10(text: &str) -> Option<f64> {
    let line = text.lines().find_map(|l| l.strip_prefix("full "))?;
    line.split_whitespace().find_map(|w| w.strip_prefix("avg10="))?.parse().ok()
}

#[derive(Default)]
struct Slot {
    next: Option<(u64, Vec<Unit>)>,
    busy: bool,
    /// The IDs of the units of the last walk that found them all useless.
    useless: Vec<u64>,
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
    pub fn start(round: Arc<AtomicU64>) -> std::io::Result<Reclaim> {
        let shared = Arc::new(Shared::default());
        let (theirs, now) = (shared.clone(), round.clone());
        std::thread::Builder::new().name("reclaim".into()).stack_size(256 * 1024).spawn(move || {
            // Behind the desktop for the processor.
            // SAFETY: no pointers; on Linux it is this thread's alone.
            unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10) };
            let mut machine = Real { tree: Tree::default(), sources: Sources::default(), front: None };
            loop {
                let (mine, mut units) = {
                    let mut slot = theirs.lock();
                    slot.busy = false;
                    let mut slot = theirs.pushed.wait_while(slot, |s| s.next.is_none()).unwrap_or_else(|e| e.into_inner());
                    slot.busy = true;
                    slot.next.take().unwrap_or_default()
                };
                machine.front = rouge_peer::session::front("seat0");
                order(&mut units, machine.front);
                let end = walk(&units, &machine, &|| now.load(Ordering::Acquire) != mine);
                if end == End::Useless {
                    eprintln!("pausing does not free enough: none of the {} paused units gives memory back", units.len());
                    theirs.lock().useless = ids(&units);
                }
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
        self.shared.lock().next = None;
    }

    pub fn busy(&self) -> bool {
        let slot = self.shared.lock();
        slot.busy || slot.next.is_some()
    }

    /// Whether exactly these have been found to give nothing back.
    pub fn useless(&self, units: &[Unit]) -> bool {
        !units.is_empty() && self.shared.lock().useless == ids(units)
    }
}

#[cfg(test)]
mod tests;
