use super::*;
use std::cell::{Cell, RefCell};

#[test]
fn it_stops_at_enough_and_at_the_swap_that_is_kept() {
    let r = |available, swap_free| Reading { available: available * MIB, swap_total: 1000 * MIB, swap_free: swap_free * MIB, ..Reading::default() };
    assert_eq!(want(&r(100, 1000)), Want::Push(STEP));
    assert_eq!(want(&r(1016, 1000)), Want::Push(8 * MIB));
    assert_eq!(want(&r(2000, 1000)), Want::Enough);
    assert_eq!(want(&r(2000, 90)), Want::Enough);
    assert_eq!(want(&r(100, 110)), Want::Push(10 * MIB));
    // Short, and nothing left to push into.
    assert_eq!(want(&r(100, 90)), Want::NoRoom);
}

fn unit(uid: u32, id: u64, mib: u64) -> Unit {
    Unit { uid, id, path: format!("app.slice/{id}.scope"), bytes: mib * MIB }
}

const GONE: u64 = 7;

/// Units of `id` below 100 compress to a quarter; from 100 on they do not
/// compress. Available memory falls all the time, as others take it.
#[derive(Default)]
struct Fake {
    time: Cell<u64>,
    resident: RefCell<std::collections::BTreeMap<u64, u64>>,
    zram: Cell<u64>,
    pushed: RefCell<Vec<u64>>,
    stalled: Cell<u32>,
    available: Cell<u64>,
    /// No swap to spare.
    full: Cell<bool>,
    step_takes: u64,
    /// So many of each unit's first writes do not compress.
    bad_first: usize,
}

impl Machine for Fake {
    fn now(&self) -> Duration {
        Duration::from_millis(self.time.get())
    }
    fn sleep(&self, time: Duration) {
        self.time.set(self.time.get() + time.as_millis() as u64);
    }
    fn reading(&self) -> Option<Reading> {
        Some(Reading { available: self.available.get() * MIB, swap_total: 1 << 40, swap_free: if self.full.get() { 0 } else { 1 << 40 }, zram: Some((0, self.zram.get())), ..Reading::default() })
    }
    fn front(&self) -> Option<u32> {
        None
    }
    fn current(&self, u: &Unit) -> Option<u64> {
        if u.id == GONE {
            return None;
        }
        Some(*self.resident.borrow_mut().entry(u.id).or_insert(u.bytes))
    }
    fn push(&self, u: &Unit, bytes: u64, cancelled: &dyn Fn() -> bool) -> bool {
        if cancelled() {
            return false;
        }
        self.pushed.borrow_mut().push(u.id);
        self.time.set(self.time.get() + self.step_takes.max(1));
        let have = self.current(u).unwrap();
        let moved = bytes.min(have);
        self.resident.borrow_mut().insert(u.id, have - moved);
        let bad = u.id >= 100 || self.pushed.borrow().iter().filter(|id| **id == u.id).count() <= self.bad_first;
        self.zram.set(self.zram.get() + if bad { moved } else { moved / 4 });
        true
    }
    fn front_stalled(&self) -> bool {
        let left = self.stalled.get();
        self.stalled.set(left.saturating_sub(1));
        left > 0
    }
}

fn machine() -> Fake {
    Fake { available: Cell::new(100), ..Fake::default() }
}

fn visited(m: &Fake) -> Vec<u64> {
    let mut v = m.pushed.borrow().clone();
    v.dedup();
    v
}

#[test]
fn those_behind_go_first_and_the_largest_of_each() {
    let mut units = vec![unit(1000, 1, 500), unit(1001, 2, 100), unit(1000, 3, 900), unit(1001, 4, 300)];
    order(&mut units, Some(1000));
    assert_eq!(units.iter().map(|u| u.id).collect::<Vec<_>>(), [4, 2, 3, 1]);
    order(&mut units, None);
    assert_eq!(units.iter().map(|u| u.id).collect::<Vec<_>>(), [3, 1, 4, 2]);
}

/// The first write of a unit is no sample of it: MG1 on a hosted runner, where
/// the first 16 MiB of each of two paused apps compressed badly, the walk left
/// both there and said nothing more could be had, with 3 GiB still to push.
#[test]
fn a_unit_is_not_judged_by_one_write() {
    let m = Fake { bad_first: 1, ..machine() };
    assert_eq!(walk(&[unit(1000, 1, 512), unit(1000, 2, 256)], &m, &|| false), End::Done);
    assert!(m.resident.borrow().values().all(|left| *left == 0));
}

#[test]
fn a_unit_that_gives_nothing_back_is_left_after_its_sample() {
    let m = machine();
    // Others take memory while it goes: available tells nothing.
    assert_eq!(walk(&[unit(1000, 100, 512), unit(1000, 1, 32)], &m, &|| false), End::Done);
    assert_eq!(*m.pushed.borrow(), [100, 100, 100, 100, 100, 100, 100, 100, 1, 1]);
    let m = machine();
    assert_eq!(walk(&[unit(1000, 100, 512), unit(1000, 101, 512)], &m, &|| false), End::Useless);
    assert_eq!(visited(&m), [100, 101]);
    assert_eq!(m.pushed.borrow().len(), 16);
    // One that cannot be looked at is not known to give nothing.
    let m = machine();
    assert_eq!(walk(&[unit(1000, 100, 512), unit(1000, GONE, 9), unit(1000, 101, 512)], &m, &|| false), End::Done);
}

#[test]
fn a_small_unit_that_gives_all_it_has_is_not_useless() {
    let m = machine();
    assert_eq!(walk(&[unit(1000, 1, 4)], &m, &|| false), End::Done);
}

#[test]
fn with_no_swap_to_spare_nothing_is_written() {
    let m = machine();
    m.full.set(true);
    assert_eq!(walk(&[unit(1000, 1, 512)], &m, &|| false), End::Done);
    assert!(m.pushed.borrow().is_empty());
}

#[test]
fn nothing_is_written_once_cancelled() {
    let m = machine();
    let units = [unit(1000, 1, 512)];
    assert_eq!(walk(&units, &m, &|| true), End::Cancelled);
    assert!(m.pushed.borrow().is_empty());
    // Cancelled between the look at the figures and the write.
    let asked = Cell::new(0);
    assert_eq!(walk(&units, &m, &|| asked.replace(asked.get() + 1) > 0), End::Cancelled);
    assert!(m.pushed.borrow().is_empty());
    assert_eq!(walk(&units, &m, &|| m.pushed.borrow().len() >= 2), End::Cancelled);
    assert_eq!(m.pushed.borrow().len(), 2);
}

#[test]
fn each_unit_has_its_time() {
    // A write of 4 s: three a unit.
    let m = Fake { step_takes: 4000, ..machine() };
    let units: Vec<Unit> = (1..=5).map(|i| unit(1000, i, 4096)).collect();
    assert_eq!(walk(&units, &m, &|| false), End::Done);
    assert_eq!(visited(&m), [1, 2, 3, 4, 5]);
    assert_eq!(m.pushed.borrow().len(), 15);
}

#[test]
fn it_waits_while_the_desktop_in_front_is_stalled() {
    let m = machine();
    // Longer than a unit's time: the walk's, not the unit's.
    m.stalled.set(60);
    assert_eq!(walk(&[unit(1000, 1, 64)], &m, &|| false), End::Done);
    assert!(m.time.get() >= 60 * WAIT.as_millis() as u64);
    assert_eq!(m.pushed.borrow().first(), Some(&1));
}

#[test]
fn enough_ends_it() {
    let m = machine();
    m.available.set(2048);
    assert_eq!(walk(&[unit(1000, 1, 512)], &m, &|| false), End::Enough);
    assert!(m.pushed.borrow().is_empty());
}

#[test]
fn what_a_walk_found_does_not_outlive_it() {
    let round = Arc::new(AtomicU64::new(0));
    let wake = Arc::new(crate::sys::event().unwrap());
    let stuck = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let theirs = stuck.clone();
    let r = Reclaim::on(round, wake, move || Shifting(machine(), theirs)).unwrap();
    let units = vec![unit(1000, 1, 32)];
    let walked = |r: &Reclaim| {
        r.push(units.clone());
        while r.busy() {
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    walked(&r);
    assert_eq!(r.found().map(|f| f.0), Some(vec![1]));
    stuck.store(false, Ordering::Release);
    walked(&r);
    assert!(r.found().is_none(), "a walk that found otherwise");
}

/// A fake whose units give nothing back while told so.
struct Shifting(Fake, Arc<std::sync::atomic::AtomicBool>);

impl Machine for Shifting {
    fn now(&self) -> Duration {
        self.0.now()
    }
    fn sleep(&self, time: Duration) {
        self.0.sleep(time);
    }
    fn front(&self) -> Option<u32> {
        None
    }
    fn reading(&self) -> Option<Reading> {
        self.0.reading()
    }
    fn current(&self, unit: &Unit) -> Option<u64> {
        self.0.current(unit)
    }
    fn push(&self, unit: &Unit, bytes: u64, cancelled: &dyn Fn() -> bool) -> bool {
        if self.1.load(Ordering::Acquire) {
            self.0.zram.set(self.0.zram.get() + bytes);
            return true;
        }
        self.0.push(unit, bytes, cancelled)
    }
    fn front_stalled(&self) -> bool {
        false
    }
}

#[test]
fn units_with_nothing_left_in_memory_give_nothing() {
    let m = machine();
    assert_eq!(walk(&[unit(1000, 1, 0), unit(1000, 2, 0)], &m, &|| false), End::Useless);
}
