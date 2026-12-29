//! What is paused: one table. An entry says what is wanted of a unit and what
//! is known of it. What happens changes only those two, and one function,
//! `step`, compares them and does what is next. Units are frozen and thawed
//! by their `cgroup.freeze` alone; a person's service manager is told
//! nothing. A unit leaves the table when its group is gone, or when it is not
//! wanted paused and its file reads thawed.

use crate::cgroups::{is_gone, Host, Kernel, Unit, MOST_UNITS, SAID_TOO_MANY};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The longest a person who is signing out is left alone. The mark ends
/// sooner, when the person's slice is gone; after this a sign-out that
/// failed does not leave them outside the guard for good.
const LEAVING: Duration = Duration::from_secs(60);
/// Until a write that failed is tried again.
const AGAIN: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wish {
    Paused,
    Running,
    /// Thawed, then killed.
    Ended,
}

#[derive(Clone)]
struct Entry {
    unit: Unit,
    wish: Wish,
    /// What its file said when last read; None: it could not be.
    frozen: Option<bool>,
    /// Its file is not written before this: a write failed.
    retry: Duration,
    /// When there is next something to do, if time alone brings it.
    next: Option<Duration>,
}

impl Entry {
    fn new(unit: Unit, wish: Wish, at: Duration) -> Self {
        Entry { unit, wish, frozen: None, retry: at, next: Some(at) }
    }
}

/// By person and control group ID.
type Key = (u32, u64);

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Nothing that is paused has that ID.
    Unknown,
    /// Another person's.
    NotYours,
}

#[derive(Clone)]
pub struct Guard<K = Host> {
    pub kernel: K,
    table: BTreeMap<Key, Entry>,
    leaving: BTreeMap<u32, Duration>,
    /// Ended in this pause: not paused again by it.
    ended: BTreeSet<Key>,
    /// The table has changed since the list was written; and whether that it
    /// cannot be written was said.
    unsaved: bool,
    unwritable: bool,
    /// Raised before anything is thawed: what is being pushed out stops.
    pub round: Arc<AtomicU64>,
}

impl<K: Kernel> Guard<K> {
    pub fn new(kernel: K) -> Self {
        let (table, leaving, ended) = Default::default();
        Guard { kernel, table, leaving, ended, unsaved: false, unwritable: false, round: Arc::default() }
    }

    pub fn paused(&self) -> bool {
        self.table.values().any(|e| e.wish == Wish::Paused)
    }

    /// Whether nothing is left to see to.
    pub fn idle(&self) -> bool {
        self.table.is_empty()
    }

    /// What is paused and frozen, largest first: what the desktop is told,
    /// and what can be pushed out.
    pub fn units(&self) -> Vec<Unit> {
        let mut all: Vec<Unit> = self.table.values().filter(|e| e.wish == Wish::Paused && e.frozen == Some(true)).map(|e| e.unit.clone()).collect();
        all.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
        all
    }

    /// When there is next something to do.
    pub fn deadline(&self) -> Option<Duration> {
        self.table.values().filter_map(|e| e.next).min()
    }

    /// Pause every app. False if there was none to pause.
    pub fn pause(&mut self, at: Duration) -> bool {
        self.tick(at);
        SAID_TOO_MANY.store(false, Ordering::Relaxed);
        self.ended.clear();
        // One that is still to be thawed is this service's to freeze.
        for e in self.table.values_mut() {
            if e.wish == Wish::Running && !self.leaving.contains_key(&e.unit.uid) {
                (e.wish, e.retry, e.next) = (Wish::Paused, at, Some(at));
            }
        }
        self.add(at);
        self.run(at, false);
        self.paused()
    }

    /// While paused: freeze what appeared since, and look at every unit,
    /// which finds what is gone, empty, or thawed by something else.
    pub fn sweep(&mut self, at: Duration) {
        self.tick(at);
        if self.paused() {
            self.add(at);
            for e in self.table.values_mut() {
                e.unit.bytes = self.kernel.bytes(&e.unit).unwrap_or(e.unit.bytes);
            }
            self.run(at, true);
        }
    }

    /// Do what is due. Run at every turn, paused or not.
    pub fn tick(&mut self, at: Duration) {
        let kernel = &self.kernel;
        self.leaving.retain(|uid, until| *until > at && !kernel.slice_gone(*uid));
        self.run(at, false);
    }

    /// Go on: thaw everything.
    pub fn resume(&mut self, at: Duration) {
        self.tick(at);
        self.let_go(None, at);
    }

    /// A person is signing out: thaw theirs and leave them alone.
    pub fn release(&mut self, uid: u32, at: Duration) {
        self.tick(at);
        self.leaving.insert(uid, at + LEAVING);
        self.let_go(Some(uid), at);
    }

    /// What is wanted of `who` from here on is that it runs; what was to be
    /// ended is ended at once.
    fn let_go(&mut self, who: Option<u32>, at: Duration) {
        for (_, e) in self.table.iter_mut().filter(|(k, _)| who.is_none_or(|uid| uid == k.0)) {
            if e.wish == Wish::Paused {
                e.wish = Wish::Running;
            }
            (e.retry, e.next) = (at, Some(at));
        }
        self.run(at, false);
    }

    /// End one of the caller's own paused units.
    pub fn end(&mut self, caller: u32, id: u64, at: Duration) -> Result<(), Refusal> {
        let found = self.table.iter_mut().find(|(k, e)| k.1 == id && e.wish == Wish::Paused);
        let (key, e) = found.ok_or(Refusal::Unknown)?;
        if key.0 != caller {
            return Err(Refusal::NotYours);
        }
        (e.wish, e.retry, e.next) = (Wish::Ended, at, Some(at));
        self.ended.insert(*key);
        self.run(at, false);
        Ok(())
    }

    /// New entries for what runs, in the list before anything is frozen, so
    /// that a crash leaves nothing frozen that the list does not hold.
    fn add(&mut self, at: Duration) {
        // D225, point 3 (stage two): a system app that the compositor says
        // has no window is ended here, before anything is asked.
        let mut added = Vec::new();
        for uid in self.kernel.people() {
            if self.leaving.contains_key(&uid) {
                continue;
            }
            let mut held = self.table.keys().filter(|k| k.0 == uid).count();
            for u in self.kernel.units(uid) {
                let key = (uid, u.id);
                // One that is frozen already is someone else's to thaw.
                if held < MOST_UNITS && !self.table.contains_key(&key) && !self.ended.contains(&key) && self.kernel.is_frozen(&u).is_ok_and(|f| !f) {
                    held += 1;
                    added.push(key);
                    self.table.insert(key, Entry::new(u, Wish::Paused, at));
                }
            }
        }
        if added.is_empty() {
            return;
        }
        self.unsaved = true;
        if !self.save() {
            for k in &added {
                self.table.remove(k);
            }
        }
    }

    /// `step` for every entry that is due, or for all of them, largest first;
    /// then the list.
    fn run(&mut self, at: Duration, all: bool) {
        let mut due: Vec<(Key, u64)> = self.table.iter().filter(|(_, e)| all || e.next.is_some_and(|n| n <= at)).map(|(k, e)| (*k, e.unit.bytes)).collect();
        due.sort_by_key(|d| std::cmp::Reverse(d.1));
        for (key, _) in due {
            let Some(mut e) = self.table.remove(&key) else { continue };
            if self.step(&mut e, at) {
                self.table.insert(key, e);
            } else {
                self.unsaved = true;
            }
        }
        self.save();
    }

    /// Compare what is wanted of a unit with what is so, do what is next, and
    /// set when to look again. False: it leaves the table.
    fn step(&mut self, e: &mut Entry, at: Duration) -> bool {
        // What is so, read first.
        e.frozen = match self.kernel.is_frozen(&e.unit) {
            Err(err) if is_gone(&err) => return false,
            frozen => frozen.ok(),
        };
        let populated = self.kernel.populated(&e.unit).ok();
        if populated == Some(false) {
            e.wish = Wish::Running;
        }
        let freeze = e.wish == Wish::Paused;
        // Its file.
        if e.frozen != Some(freeze) && at >= e.retry {
            if !freeze {
                self.round.fetch_add(1, Ordering::Release);
            }
            match self.kernel.freeze(&e.unit, freeze) {
                Ok(()) if e.frozen.is_some() => e.frozen = Some(freeze),
                Ok(()) => e.retry = at + AGAIN,
                // Never frozen: simply not paused.
                Err(_) if freeze && e.frozen == Some(false) => return false,
                Err(err) => {
                    note!("uid {}: a unit's freeze file could not be written, and is tried again: {err}", e.unit.uid);
                    e.retry = at + AGAIN;
                }
            }
        }
        // Ended: thawed first, then killed.
        if e.wish == Wish::Ended {
            // Not known whether there is anything to kill.
            if populated.is_none() {
                e.next = Some(at + AGAIN);
                return true;
            }
            // Ended or not, it is not paused again.
            if let Err(err) = self.kernel.kill(&e.unit) {
                note!("uid {}: a unit could not be ended: {err}", e.unit.uid);
            }
            e.wish = Wish::Running;
        }
        if e.wish == Wish::Running && e.frozen == Some(false) {
            return false;
        }
        e.next = (e.frozen != Some(freeze)).then(|| e.retry.max(at + AGAIN));
        true
    }

    /// Write the list if the table changed. False if it could not be.
    fn save(&mut self) -> bool {
        if !self.unsaved {
            return true;
        }
        let text: String = self.table.values().map(|e| format!("{}\t{}\t{}\n", e.unit.uid, e.unit.id, e.unit.path)).collect();
        match self.kernel.store((!text.is_empty()).then_some(&text)) {
            Ok(()) => (self.unsaved, self.unwritable) = (false, false),
            // Once, not at every look for as long as it lasts.
            Err(e) => {
                if !std::mem::replace(&mut self.unwritable, true) {
                    note!("the list of paused units cannot be written, so nothing more is paused: {e}");
                }
            }
        }
        !self.unsaved
    }

    /// Thaw what a list left behind holds: after a crash, and when the
    /// service has stopped. A list that is there and cannot be read is an
    /// error, and is not written over.
    pub fn recover(&mut self, at: Duration) -> io::Result<()> {
        let listed = self.kernel.load().map_err(|e| io::Error::new(e.kind(), format!("the list of paused units cannot be read: {e}")))?;
        let Some(text) = listed else { return Ok(()) };
        let mut damaged = false;
        for l in text.lines() {
            let mut f = l.splitn(3, '\t');
            let (Some(Ok(uid)), Some(Ok(id)), Some(path)) = (f.next().map(str::parse), f.next().map(str::parse), f.next()) else {
                damaged = true;
                continue;
            };
            self.table.insert((uid, id), Entry::new(Unit { uid, id, path: path.to_string(), bytes: 0 }, Wish::Running, at));
        }
        if damaged {
            note!("a line of the list of paused units cannot be read; the list is kept aside");
            self.kernel.set_aside(&text);
        }
        if !self.table.is_empty() {
            note!("thawing {} units that were left paused", self.table.len());
        }
        self.unsaved = true;
        self.run(at, false);
        Ok(())
    }

    /// The last try of a stop: every file that failed once more.
    pub fn settle(&mut self, at: Duration) {
        for e in self.table.values_mut() {
            (e.retry, e.next) = (at, Some(at));
        }
        self.unsaved = true;
        self.tick(at);
    }
}

#[cfg(test)]
impl<K> Guard<K> {
    pub fn holds_id(&self, id: u64) -> bool {
        self.table.keys().any(|k| k.1 == id)
    }

    pub fn ends(&self, id: u64) -> bool {
        self.table.iter().any(|(k, e)| k.1 == id && e.wish == Wish::Ended)
    }

    /// Everything that decides what comes next, with times from `at`.
    pub fn fingerprint(&self, at: Duration) -> String {
        let rel = |t: Duration| t.saturating_sub(at).as_millis();
        let table: Vec<String> = self.table.iter().map(|(k, e)| format!("{k:?} {:?} {:?} {} {:?}", e.wish, e.frozen, rel(e.retry), e.next.map(rel))).collect();
        format!("{table:?}{:?}{:?}{}{}", self.leaving.iter().map(|(u, t)| (*u, rel(*t))).collect::<Vec<_>>(), self.ended, self.unsaved, self.unwritable)
    }
}
