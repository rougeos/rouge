//! What is paused: freezing apps' units, going on, ending one, and the list
//! in /run that says what to thaw after a crash.

use crate::cgroups::{is_gone, Tree, Unit};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The longest a person who is signing out is left alone. The mark ends
/// sooner, when the person's slice is gone; after this a sign-out that
/// failed does not leave them outside the guard for good.
const LEAVING: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Freeze,
    Thaw,
}

/// What came of one word to a person's manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Done,
    /// It has no such unit at work.
    Gone,
    /// It will not just now.
    NotNow,
    /// The word did not arrive, or no answer came.
    Lost,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Heard {
    pub uid: u32,
    pub unit: String,
    pub verb: Verb,
    pub answer: Answer,
}

/// A person's service manager, told what was done to its units' control
/// groups. It then refuses to start, stop or reload a frozen one; a manager
/// that does not know hangs on such a job.
pub trait Manager {
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<String>);
    /// The answers since the last time.
    fn heard(&mut self) -> Vec<Heard>;
}

/// How long until a thaw that the manager did not answer is said again.
const AGAIN: Duration = Duration::from_secs(5);
/// How long the manager is given to thaw a unit that is to be ended. A unit
/// that dies while its manager holds it frozen cannot be started again.
const THAW_FIRST: Duration = Duration::from_secs(1);
/// A unit that its manager will not freeze is starting: left to get on for
/// this long at a time, and for this long in all, after which it is frozen
/// by its file whatever the manager says.
const STARTING: Duration = Duration::from_secs(5);
const STARTING_MOST: Duration = Duration::from_secs(30);

/// A unit that was thawed and whose manager has not said so.
struct Owed {
    unit: Unit,
    next: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Nothing that is paused has that ID.
    Unknown,
    /// Another person's.
    NotYours,
    Failed,
}

pub struct Guard<M> {
    pub tree: Tree,
    pub manager: M,
    list: PathBuf,
    frozen: BTreeMap<(u32, String), Unit>,
    paused: bool,
    leaving: BTreeMap<u32, Duration>,
    /// Ended by their owner and perhaps still on their way out: not frozen
    /// again.
    ended: BTreeSet<(u32, u64)>,
    /// Units still in the list after "go on": their file or their manager
    /// has not taken the thaw yet.
    owed: BTreeMap<(u32, String), Owed>,
    /// Frozen units being ended, until their manager has thawed them.
    ending: Vec<(Unit, Duration)>,
    /// Units that were starting: since when, and left alone until when.
    starting: BTreeMap<(u32, String), (Duration, Duration)>,
    /// That the list cannot be written was said.
    unwritable: bool,
    /// Raised before anything is thawed: what is being pushed out stops.
    pub round: Arc<AtomicU64>,
}

impl<M: Manager> Guard<M> {
    pub fn new(tree: Tree, manager: M, list: PathBuf) -> Self {
        Guard { tree, manager, list, frozen: BTreeMap::new(), paused: false, leaving: BTreeMap::new(), ended: BTreeSet::new(), owed: BTreeMap::new(), ending: Vec::new(), starting: BTreeMap::new(), unwritable: false, round: Arc::default() }
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    /// What is paused, largest first.
    pub fn units(&self) -> Vec<Unit> {
        let mut all: Vec<Unit> = self.frozen.values().cloned().collect();
        all.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
        all
    }

    /// Pause every app. False if there was none to pause.
    pub fn pause(&mut self, at: Duration) -> bool {
        self.tick(at);
        // One that could not be thawed is still this service's, and frozen.
        let ours: Vec<(u32, String)> = self
            .owed
            .iter()
            .filter(|((uid, _), o)| !self.leaving.contains_key(uid) && self.tree.is_frozen(*uid, &o.unit.path, o.unit.id).is_ok_and(|f| f))
            .map(|(k, _)| k.clone())
            .collect();
        for k in ours {
            if let Some(Owed { unit: u, .. }) = self.owed.remove(&k) {
                self.manager.tell(u.uid, Verb::Freeze, vec![u.name().to_string()]);
                self.frozen.insert(k, u);
            }
        }
        self.paused = true;
        self.sweep(at);
        self.paused
    }

    /// Forget who is signing out once their slice is gone, or too long ago,
    /// take the managers' answers, end what waits for one and say again
    /// what was not answered. Run at every turn, paused or not.
    pub fn tick(&mut self, at: Duration) {
        let tree = &self.tree;
        self.leaving.retain(|uid, until| *until > at && tree.has_slice(*uid));
        let mut changed = false;
        for h in self.manager.heard() {
            match (h.verb, h.answer) {
                (Verb::Thaw, Answer::Done | Answer::Gone) => {
                    for (u, until) in &mut self.ending {
                        if u.uid == h.uid && u.name() == h.unit {
                            *until = at;
                        }
                    }
                    // Kept where its file still says frozen: the write of
                    // the thaw failed, or a late freeze came after it.
                    let before = self.owed.len();
                    let tree = &self.tree;
                    self.owed.retain(|(uid, _), o| *uid != h.uid || o.unit.name() != h.unit || tree.is_frozen(o.unit.uid, &o.unit.path, o.unit.id).is_ok_and(|f| f));
                    changed |= self.owed.len() != before;
                }
                (Verb::Freeze, Answer::Gone) => changed |= self.not_started(h.uid, &h.unit, at),
                _ => {}
            }
        }
        changed |= self.end_those_due(at);
        let tree = &self.tree;
        let mut told: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        let before = self.owed.len();
        self.owed.retain(|_, o| {
            if o.next > at {
                return true;
            }
            let u = &o.unit;
            match tree.freeze(u.uid, &u.path, u.id, false) {
                Err(e) if is_gone(&e) => false,
                _ => {
                    o.next = at + AGAIN;
                    told.entry(u.uid).or_default().push(u.name().to_string());
                    true
                }
            }
        });
        changed |= self.owed.len() != before;
        for (uid, names) in told {
            self.manager.tell(uid, Verb::Thaw, names);
        }
        if changed {
            self.save_or_say();
        }
    }

    /// The manager would not freeze a unit that it does not have at work:
    /// one that is starting, whose manager would end it when its time to
    /// start is over. It is let go for a moment.
    fn not_started(&mut self, uid: u32, name: &str, at: Duration) -> bool {
        let Some(key) = self.frozen.iter().find(|((u, _), x)| *u == uid && x.name() == name).map(|(k, _)| k.clone()) else { return false };
        let since = self.starting.get(&key).map_or(at, |s| s.0);
        if at.saturating_sub(since) >= STARTING_MOST {
            return false;
        }
        let Some(u) = self.frozen.get(&key) else { return false };
        if self.tree.freeze(u.uid, &u.path, u.id, false).is_err() {
            return false;
        }
        self.frozen.remove(&key);
        self.starting.insert(key, (since, at + STARTING));
        true
    }

    /// End the units whose manager has thawed them, or had its time.
    fn end_those_due(&mut self, at: Duration) -> bool {
        let mut due = Vec::new();
        self.ending.retain(|(u, until)| {
            let now = *until <= at;
            if now {
                due.push(u.clone());
            }
            !now
        });
        let done = !due.is_empty();
        for u in due {
            match self.tree.kill(u.uid, &u.path, u.id) {
                Err(e) if !is_gone(&e) => eprintln!("uid {}: a unit could not be ended: {e}", u.uid),
                _ => {}
            }
            // Its processes are dying: thawed by the file too.
            if self.tree.freeze(u.uid, &u.path, u.id, false).is_err_and(|e| !is_gone(&e)) {
                self.owed.insert((u.uid, u.path.clone()), Owed { unit: u, next: at + AGAIN });
            }
        }
        done
    }

    /// Whether a turn is wanted soon: a unit waits to be ended.
    pub fn ending(&self) -> bool {
        !self.ending.is_empty()
    }

    /// While paused: freeze what appeared since, forget what is gone, and
    /// freeze again what something else thawed. Nothing paused any more
    /// ends the pause.
    pub fn sweep(&mut self, at: Duration) {
        self.tick(at);
        if !self.paused {
            return;
        }
        // D225, point 3 (stage two): a system app that the compositor says
        // has no window is ended here, before anything is asked.
        let tree = &self.tree;
        let mut again: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        // Forgotten only when it is gone: one that cannot be looked at just
        // now is still to be thawed.
        self.frozen.retain(|_, u| match tree.is_frozen(u.uid, &u.path, u.id) {
            Err(e) => !is_gone(&e),
            Ok(frozen) => {
                if !frozen && tree.freeze(u.uid, &u.path, u.id, true).is_ok() {
                    again.entry(u.uid).or_default().push(u.name().to_string());
                }
                u.bytes = tree.bytes(u.uid, &u.path, u.id).unwrap_or(u.bytes);
                true
            }
        });
        // Whatever thawed it may have been its manager, which now believes
        // it runs.
        for (uid, names) in again {
            self.manager.tell(uid, Verb::Freeze, names);
        }
        let mut new: Vec<Unit> = Vec::new();
        for uid in self.tree.people() {
            if self.leaving.contains_key(&uid) {
                continue;
            }
            for u in self.tree.units(uid) {
                // One that is frozen already is someone else's to thaw.
                let key = (uid, u.path.clone());
                if !self.ended.contains(&(uid, u.id))
                    && self.starting.get(&key).is_none_or(|s| s.1 <= at)
                    && !self.frozen.contains_key(&key)
                    && self.tree.is_frozen(uid, &u.path, u.id).is_ok_and(|f| !f)
                {
                    new.push(u);
                }
            }
        }
        if !new.is_empty() {
            new.sort_by_key(|u| std::cmp::Reverse(u.bytes));
            for u in &new {
                self.frozen.insert((u.uid, u.path.clone()), u.clone());
            }
            // Written before anything is frozen, so that a crash at any
            // point leaves nothing frozen that the list does not hold.
            if let Err(e) = self.save() {
                // Once, not at every look for as long as memory is short.
                if !std::mem::replace(&mut self.unwritable, true) {
                    eprintln!("the list of paused units cannot be written, so nothing more is paused: {e}");
                }
                for u in &new {
                    self.frozen.remove(&(u.uid, u.path.clone()));
                }
            } else {
                self.unwritable = false;
                let mut tell: BTreeMap<u32, Vec<String>> = BTreeMap::new();
                let mut failed = false;
                for u in &new {
                    if self.tree.freeze(u.uid, &u.path, u.id, true).is_ok() {
                        // A thaw that was still owed is over.
                        self.owed.remove(&(u.uid, u.path.clone()));
                        tell.entry(u.uid).or_default().push(u.name().to_string());
                    } else {
                        // Not frozen, so not listed: tried again at the
                        // next look.
                        self.frozen.remove(&(u.uid, u.path.clone()));
                        failed = true;
                    }
                }
                if failed {
                    self.save_or_say();
                }
                for (uid, names) in tell {
                    self.manager.tell(uid, Verb::Freeze, names);
                }
            }
        }
        if self.frozen.is_empty() {
            self.paused = false;
            let _ = self.save();
        }
    }

    fn halt(&self) {
        self.round.fetch_add(1, Ordering::Release);
    }

    fn thaw_where(&mut self, which: impl Fn(&Unit) -> bool, at: Duration) {
        self.halt();
        let keys: Vec<(u32, String)> = self.frozen.iter().filter(|(_, u)| which(u)).map(|(k, _)| k.clone()).collect();
        let thawed: Vec<Unit> = keys.iter().filter_map(|k| self.frozen.remove(k)).collect();
        let owed = thaw(&self.tree, &mut self.manager, &thawed);
        self.owe(owed, at);
        self.save_or_say();
    }

    /// Keep what was thawed until its manager has said so.
    pub fn owe(&mut self, units: Vec<Unit>, at: Duration) {
        for unit in units {
            self.owed.insert((unit.uid, unit.path.clone()), Owed { unit, next: at + AGAIN });
        }
    }

    fn save_or_say(&self) {
        if let Err(e) = self.save() {
            eprintln!("the list of paused units cannot be written: {e}");
        }
    }

    /// Go on: thaw everything.
    pub fn resume(&mut self, at: Duration) {
        self.thaw_where(|_| true, at);
        self.starting.clear();
        self.paused = false;
    }

    /// End one of the caller's own paused units: its manager thaws it first,
    /// and it is ended when the manager has answered, or soon after.
    pub fn end(&mut self, caller: u32, id: u64, at: Duration) -> Result<(), Refusal> {
        let key = self.frozen.iter().find(|(_, u)| u.id == id).map(|(k, _)| k.clone()).ok_or(Refusal::Unknown)?;
        if key.0 != caller {
            return Err(Refusal::NotYours);
        }
        self.halt();
        let u = self.frozen.remove(&key).ok_or(Refusal::Unknown)?;
        self.ended.insert((u.uid, u.id));
        self.manager.tell(u.uid, Verb::Thaw, vec![u.name().to_string()]);
        self.ending.push((u, at + THAW_FIRST));
        if self.frozen.is_empty() {
            self.paused = false;
        }
        self.save_or_say();
        Ok(())
    }

    /// A person is signing out: thaw theirs and leave them alone.
    pub fn release(&mut self, uid: u32, at: Duration) {
        self.leaving.insert(uid, at + LEAVING);
        self.thaw_where(|u| u.uid == uid, at);
        if self.frozen.is_empty() {
            self.paused = false;
        }
    }

    fn save(&self) -> io::Result<()> {
        let mut text = String::new();
        for u in self.frozen.values().chain(self.owed.values().map(|o| &o.unit)).chain(self.ending.iter().map(|e| &e.0)) {
            text.push_str(&line(u));
        }
        write_list(&self.list, &text)
    }
}

fn line(u: &Unit) -> String {
    format!("{}\t{}\t{}\n", u.uid, u.id, u.path)
}

fn write_list(list: &Path, text: &str) -> io::Result<()> {
    let tmp = list.with_extension("new");
    fs::write(&tmp, text)?;
    fs::rename(tmp, list)
}

/// Thaw them by their files, which works with a manager that does not
/// answer, and tell their managers. Those still there are returned: each is
/// owed until its manager has answered.
fn thaw(tree: &Tree, manager: &mut impl Manager, units: &[Unit]) -> Vec<Unit> {
    let mut tell: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let mut owed = Vec::new();
    for u in units {
        match tree.freeze(u.uid, &u.path, u.id, false) {
            // The manager's thaw names a unit, not this control group: not
            // said where this one is gone.
            Err(e) if is_gone(&e) => continue,
            Err(e) => eprintln!("uid {}: a unit could not be thawed, and is tried again: {e}", u.uid),
            Ok(()) => {}
        }
        tell.entry(u.uid).or_default().push(u.name().to_string());
        owed.push(u.clone());
    }
    for (uid, names) in tell {
        manager.tell(uid, Verb::Thaw, names);
    }
    owed
}

/// Thaw what a list left behind holds: after a crash, and when the service
/// has stopped. The list is left as it is; what is returned is owed. A list
/// that is there and cannot be read is an error, and is not written over.
pub fn recover(tree: &Tree, manager: &mut impl Manager, list: &Path) -> io::Result<Vec<Unit>> {
    let text = match fs::read_to_string(list) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io::Error::new(e.kind(), format!("the list of paused units cannot be read: {e}"))),
    };
    let units: Vec<Unit> = text
        .lines()
        .filter_map(|l| {
            let mut f = l.splitn(3, '\t');
            let uid = f.next()?.parse().ok()?;
            let id = f.next()?.parse().ok()?;
            Some(Unit { uid, id, path: f.next()?.to_string(), bytes: 0 })
        })
        .collect();
    if !units.is_empty() {
        eprintln!("thawing {} units that were left paused", units.len());
    }
    Ok(thaw(tree, manager, &units))
}

/// Write to the list what a stop could not get an answer for, or remove it.
pub fn keep(list: &Path, units: &[Unit]) -> io::Result<()> {
    if units.is_empty() {
        fs::remove_file(list).or_else(|e| if e.kind() == io::ErrorKind::NotFound { Ok(()) } else { Err(e) })
    } else {
        write_list(list, &units.iter().map(line).collect::<String>())
    }
}

/// Of `units`, those the manager has not answered for, or that are frozen
/// still.
pub fn unanswered(tree: &Tree, mut units: Vec<Unit>, heard: &[Heard]) -> Vec<Unit> {
    units.retain(|u| {
        let answered = heard.iter().any(|h| h.verb == Verb::Thaw && h.uid == u.uid && h.unit == u.name() && matches!(h.answer, Answer::Done | Answer::Gone));
        match tree.is_frozen(u.uid, &u.path, u.id) {
            Err(e) if is_gone(&e) => false,
            frozen => !answered || frozen.unwrap_or(true),
        }
    });
    units
}

#[cfg(test)]
mod tests;
