//! What is paused: one table. An entry says what is wanted of a unit and what
//! is known of it. What happens changes only those two, and one function,
//! `step`, compares them and does what is next. Units are frozen and thawed
//! by their `cgroup.freeze` alone; a person's service manager is told
//! nothing. A unit leaves the table when its group is gone, or when it is not
//! wanted paused and its file reads thawed.
//!
//! A person's units are paused only while there is somebody to ask: a desktop
//! of theirs that watches, or one that went a moment ago.

use crate::cgroups::{is_gone, Host, Kernel, Unit, MOST_UNITS, SAID_TOO_MANY};
use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The longest a person who is signing out is left alone. The mark ends
/// sooner, when the person's slice is gone; after this a sign-out that
/// failed does not leave them outside the guard for good.
const LEAVING: Duration = Duration::from_secs(60);
/// How long a person's units stay paused after their last watching desktop
/// went: time for a compositor that starts again.
pub const GONE: Duration = Duration::from_secs(10);
/// How often a unit that was killed is looked at until it is gone.
const DYING: Duration = Duration::from_millis(500);
/// And for how long. What still has processes then was started again in the
/// same group, or cannot die: it is not told of any longer.
const LINGERS: Duration = Duration::from_secs(10);
/// A unit that was let go by a rule is frozen again at the next look but one.
const LOOKS_HELD: u64 = 2;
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
    /// Its processes as they were at the freeze, in short; None: not looked
    /// at since it was frozen.
    processes: Option<u64>,
    /// Wanted paused, it is left thawed until the guard has had this many
    /// looks.
    held_until: u64,
    /// Ended, and when the kernel took the kill: waiting for it to be gone.
    killed: Option<Duration>,
    /// Its file is not written before this: a write failed.
    retry: Duration,
    /// When there is next something to do, if time alone brings it.
    next: Option<Duration>,
}

impl Entry {
    fn new(unit: Unit, wish: Wish, at: Duration) -> Self {
        Entry { unit, wish, frozen: None, processes: None, held_until: 0, killed: None, retry: at, next: Some(at) }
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
    /// It could not be ended: it goes on.
    Failed,
}

#[derive(Clone)]
pub struct Guard<K = Host> {
    pub kernel: K,
    table: BTreeMap<Key, Entry>,
    /// Looks at all units so far.
    looks: u64,
    leaving: BTreeMap<u32, Duration>,
    /// Who can be asked. None: a desktop of theirs watches; a time: the last
    /// one went, and theirs stay paused until then.
    asked: BTreeMap<u32, Option<Duration>>,
    /// Ended in this pause: not paused again by it. Until its group is gone.
    ended: BTreeMap<Key, Unit>,
    /// Asked to end because memory was short: not asked twice. Until its
    /// group is gone.
    asked_to_end: BTreeMap<Key, Unit>,
    /// The table has changed since the list was written; and whether that it
    /// cannot be written was said.
    unsaved: bool,
    unwritable: bool,
    /// Raised before anything is thawed: what is being pushed out stops.
    pub round: Arc<AtomicU64>,
}

impl<K: Kernel> Guard<K> {
    pub fn new(kernel: K) -> Self {
        let (table, leaving, asked, ended) = Default::default();
        let asked_to_end = BTreeMap::new();
        Guard { kernel, table, leaving, asked, ended, asked_to_end, looks: 0, unsaved: false, unwritable: false, round: Arc::default() }
    }

    pub fn paused(&self) -> bool {
        self.table.values().any(|e| e.wish == Wish::Paused)
    }

    /// Whether nothing is left to see to.
    pub fn idle(&self) -> bool {
        self.table.is_empty()
    }

    /// What the desktop is told, largest first: what is paused, what a rule
    /// keeps thawed for a moment, and what was given an order (go on, end)
    /// whose outcome is not there yet.
    pub fn units(&self) -> Vec<Unit> {
        self.where_is(|e| self.told(e))
    }

    fn told(&self, e: &Entry) -> bool {
        // Still to be gone; frozen, or not known to run.
        e.wish == Wish::Ended || e.frozen != Some(false) || (e.wish == Wish::Paused && self.looks < e.held_until)
    }

    /// What is paused and frozen: what can be pushed out.
    pub fn frozen(&self) -> Vec<Unit> {
        self.where_is(|e| e.wish == Wish::Paused && e.frozen == Some(true) && self.looks >= e.held_until)
    }

    /// Whether a unit of this person's that was let go is not known to run.
    pub fn holds_on_to(&self, uid: u32) -> bool {
        self.table.iter().any(|(k, e)| k.0 == uid && e.frozen != Some(false))
    }

    fn where_is(&self, which: impl Fn(&Entry) -> bool) -> Vec<Unit> {
        let mut all: Vec<Unit> = self.table.values().filter(|e| which(e)).map(|e| e.unit.clone()).collect();
        all.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
        all
    }

    /// When there is next something to do.
    pub fn deadline(&self) -> Option<Duration> {
        self.table.values().filter_map(|e| e.next).chain(self.asked.values().filter_map(|until| *until)).min()
    }

    /// Whose desktop watches just now: theirs may be paused. Whoever's last
    /// one went `GONE` ago is let go.
    pub fn watched(&mut self, uids: &[u32], at: Duration) {
        for (uid, until) in &mut self.asked {
            if !uids.contains(uid) {
                until.get_or_insert(at + GONE);
            }
        }
        self.asked.extend(uids.iter().map(|uid| (*uid, None)));
        let gone: Vec<u32> = self.asked.iter().filter(|(_, until)| until.is_some_and(|t| t <= at)).map(|(uid, _)| *uid).collect();
        for uid in gone {
            self.asked.remove(&uid);
            self.let_go(Some(uid), at);
        }
    }

    /// Whether that person's units may be frozen.
    fn may_pause(&self, uid: u32) -> bool {
        self.asked.contains_key(&uid) && !self.leaving.contains_key(&uid)
    }

    /// Pause every app. False if there was none to pause.
    pub fn pause(&mut self, at: Duration) -> bool {
        self.tick(at);
        SAID_TOO_MANY.store(false, Ordering::Relaxed);
        self.ended.clear();
        self.looks += 1;
        // One that is still to be thawed is this service's to freeze.
        let askable: Vec<u32> = self.asked.keys().copied().filter(|uid| self.may_pause(*uid)).collect();
        for e in self.table.values_mut() {
            if e.wish == Wish::Running && askable.contains(&e.unit.uid) {
                (e.wish, e.held_until, e.retry, e.next) = (Wish::Paused, 0, at, Some(at));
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
            self.looks += 1;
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
        self.ended.retain(|_, u| !kernel.is_frozen(u).is_err_and(|e| is_gone(&e)));
        self.asked_to_end.retain(|_, u| !kernel.is_frozen(u).is_err_and(|e| is_gone(&e)));
        self.run(at, false);
    }

    /// Ask to end what of our system apps has no window and no work to lose
    /// (D225, point 3), before anything is paused. `is_windowless`: what the
    /// person's desktop says of a unit's name; what it does not say has a
    /// window. Returns those that were asked.
    pub fn ask_windowless_to_end(&mut self, at: Duration, is_windowless: impl Fn(u32, &str) -> bool) -> Vec<Unit> {
        self.tick(at);
        let mut found = Vec::new();
        for uid in self.kernel.people() {
            if !self.may_pause(uid) {
                continue;
            }
            for u in self.kernel.units(uid) {
                let key = (uid, u.id);
                if self.kernel.is_system_app(&u) && is_windowless(uid, u.name()) && !self.table.contains_key(&key) && !self.asked_to_end.contains_key(&key) && self.kernel.is_frozen(&u).is_ok_and(|f| !f) {
                    found.push(u);
                }
            }
        }
        if found.is_empty() {
            return found;
        }
        let Some(working) = self.kernel.with_work() else {
            note!("the list of work under way could not be read: nothing is asked to end");
            return Vec::new();
        };
        found.retain(|u| {
            let is_idle = self.kernel.processes(u).is_ok_and(|all| !all.iter().any(|p| working.contains(p)));
            is_idle && self.kernel.ask_to_end(u).map_err(|e| note!("uid {}: an app without a window could not be asked to end: {e}", u.uid)).is_ok()
        });
        self.asked_to_end.extend(found.iter().map(|u| ((u.uid, u.id), u.clone())));
        found
    }

    /// Which of those still have a process and a desktop that can be asked.
    pub fn still_there(&self, units: &[Unit]) -> bool {
        units.iter().any(|u| self.may_pause(u.uid) && self.kernel.populated(u).is_ok_and(|p| p))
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
        // Their desktop is going: what watches after this counts anew.
        self.asked.remove(&uid);
        self.let_go(Some(uid), at);
    }

    /// What is wanted of `who` from here on is that it runs; what was to be
    /// ended stays so.
    fn let_go(&mut self, who: Option<u32>, at: Duration) {
        for (_, e) in self.table.iter_mut().filter(|(k, _)| who.is_none_or(|uid| uid == k.0)) {
            if e.wish == Wish::Paused {
                e.wish = Wish::Running;
            }
            (e.retry, e.next) = (at, Some(at));
        }
        self.run(at, false);
    }

    /// End one of the caller's own paused units. Ok: it is gone, or the
    /// kernel took the kill, and it stays in the list until it is gone.
    /// Failed: it goes on.
    pub fn end(&mut self, caller: u32, id: u64, at: Duration) -> Result<(), Refusal> {
        let key = *self.table.iter().find(|(k, e)| k.1 == id && self.told(e)).ok_or(Refusal::Unknown)?.0;
        if key.0 != caller {
            return Err(Refusal::NotYours);
        }
        let Some(e) = self.table.get_mut(&key) else { return Err(Refusal::Unknown) };
        if e.wish == Wish::Ended {
            // Perhaps ordered in an earlier pause: this one leaves it alone too.
            self.ended.insert(key, e.unit.clone());
            return Ok(());
        }
        (e.wish, e.retry, e.next) = (Wish::Ended, at, Some(at));
        self.ended.insert(key, e.unit.clone());
        self.run(at, false);
        // Taken out again where the kill failed.
        if self.ended.contains_key(&key) {
            Ok(())
        } else {
            Err(Refusal::Failed)
        }
    }

    /// New entries for what runs, in the list before anything is frozen, so
    /// that a crash leaves nothing frozen that the list does not hold.
    fn add(&mut self, at: Duration) {
        let mut added = Vec::new();
        for uid in self.kernel.people() {
            if !self.may_pause(uid) {
                continue;
            }
            let mut held = self.table.keys().filter(|k| k.0 == uid).count();
            for u in self.kernel.units(uid) {
                let key = (uid, u.id);
                // One that is frozen already is someone else's to thaw.
                if held < MOST_UNITS && !self.table.contains_key(&key) && !self.ended.contains_key(&key) && self.kernel.is_frozen(&u).is_ok_and(|f| !f) {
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
        let populated = match self.kernel.populated(&e.unit) {
            Err(err) if is_gone(&err) => return false,
            populated => populated.ok(),
        };
        if populated == Some(false) {
            e.wish = Wish::Running;
        }
        let mut freeze = e.wish == Wish::Paused && self.looks >= e.held_until;
        // Nothing of a person is frozen while their manager cannot be read.
        if freeze && e.frozen != Some(true) && self.kernel.manager(e.unit.uid).is_none() {
            // Never frozen: simply not paused.
            if e.frozen == Some(false) {
                return false;
            }
            freeze = false;
        }
        // Its file.
        if e.frozen != Some(freeze) && at >= e.retry {
            let written = self.write(e, freeze, at);
            // Never frozen: simply not paused.
            if !written && freeze && e.frozen == Some(false) {
                return false;
            }
            // Also where it could not be read: it may be frozen now.
            if freeze && written && !self.may_stay_frozen(e) {
                freeze = self.let_go_for_now(e, at);
            }
        } else if freeze && e.frozen == Some(true) && !self.may_stay_frozen(e) {
            freeze = self.let_go_for_now(e, at);
        }
        // Ended: thawed first, then killed.
        if e.wish == Wish::Ended && e.killed.is_none() {
            // Where it is not known whether there is anything to kill, as
            // where the kill fails: it goes on, and may be ended anew.
            let killed = if populated.is_some() { self.kernel.kill(&e.unit) } else { Err(io::Error::other("it cannot be read")) };
            match killed {
                Ok(()) => e.killed = Some(at),
                // It ended as it was thawed.
                Err(err) if is_gone(&err) => return false,
                Err(err) => {
                    note!("uid {}: a unit could not be ended: {err}", e.unit.uid);
                    e.wish = Wish::Running;
                    self.ended.remove(&(e.unit.uid, e.unit.id));
                }
            }
        }
        if e.wish == Wish::Ended && e.killed.is_some_and(|t| at >= t + LINGERS) {
            e.wish = Wish::Running;
        }
        if e.wish == Wish::Running && e.frozen == Some(false) {
            return false;
        }
        e.next = (e.frozen != Some(freeze)).then(|| e.retry.max(at + DYING));
        if e.wish == Wish::Ended {
            e.next = Some(at + DYING);
        }
        true
    }

    /// Freeze or thaw by the file. False: it could not be written.
    fn write(&mut self, e: &mut Entry, frozen: bool, at: Duration) -> bool {
        if !frozen {
            self.round.fetch_add(1, Ordering::Release);
        }
        match self.kernel.freeze(&e.unit, frozen) {
            Ok(()) => {
                // Looked at anew after each write.
                e.processes = None;
                match e.frozen {
                    Some(_) => e.frozen = Some(frozen),
                    None => e.retry = at + AGAIN,
                }
                true
            }
            Err(err) => {
                note!("uid {}: a unit's freeze file could not be written, and is tried again: {err}", e.unit.uid);
                e.retry = at + AGAIN;
                false
            }
        }
    }

    /// Thaw one that stays wanted paused. Returns what is wanted of its file.
    fn let_go_for_now(&mut self, e: &mut Entry, at: Duration) -> bool {
        e.held_until = self.looks + LOOKS_HELD;
        e.retry = at;
        self.write(e, false, at);
        false
    }

    /// Asked of a frozen unit: right after the freeze, whether none of its
    /// processes is one that its manager waits for; from then on, whether
    /// they are the same ones. A manager that is kept waiting answers nobody.
    fn may_stay_frozen(&self, e: &mut Entry) -> bool {
        let Ok(processes) = self.kernel.processes(&e.unit) else { return false };
        let mut hasher = DefaultHasher::new();
        processes.hash(&mut hasher);
        let now = hasher.finish();
        if let Some(then) = e.processes {
            return then == now;
        }
        let Some((pid, manager)) = self.kernel.manager(e.unit.uid) else { return false };
        let is_waited_for = processes.iter().any(|p| self.kernel.stat(*p).is_some_and(|s| s.is_before_its_program(pid, &manager)));
        // Known only once it may stay: where the thaw then fails, it is asked
        // again at the next look.
        e.processes = (!is_waited_for).then_some(now);
        !is_waited_for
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

    pub fn remembers(&self) -> usize {
        self.ended.len()
    }

    pub fn ends(&self, id: u64) -> bool {
        self.table.iter().any(|(k, e)| k.1 == id && e.wish == Wish::Ended)
    }

    /// Everything that decides what comes next, with times from `at`.
    pub fn fingerprint(&self, at: Duration) -> String {
        let rel = |t: Duration| t.saturating_sub(at).as_millis();
        let table: Vec<String> = self.table.iter().map(|(k, e)| format!("{k:?} {:?} {:?} {:?} {:?} {} {} {:?}", e.wish, e.killed.map(|t| rel(t + LINGERS)), e.frozen, e.processes, e.held_until.saturating_sub(self.looks), rel(e.retry), e.next.map(rel))).collect();
        let asked: Vec<_> = self.asked.iter().map(|(u, t)| (*u, t.map(rel))).collect();
        format!("{table:?}{:?}{asked:?}{:?}{:?}{}{}", self.leaving.iter().map(|(u, t)| (*u, rel(*t))).collect::<Vec<_>>(), self.ended.keys(), self.asked_to_end.keys(), self.unsaved, self.unwritable)
    }
}
