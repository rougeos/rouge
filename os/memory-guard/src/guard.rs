//! What is paused: freezing apps' units, going on, ending one, and the list
//! in /run that says what to thaw after a crash.

use crate::cgroups::{is_gone, Tree, Unit};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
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

/// A person's service manager, told what was done to its units' control
/// groups. It then refuses to start, stop or reload a frozen one; a manager
/// that does not know hangs on such a job.
pub trait Manager {
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<String>);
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
    /// Units whose thaw failed: still in the list, tried again at each look.
    owed: BTreeMap<(u32, String), Unit>,
    /// That the list cannot be written was said.
    unwritable: bool,
}

impl<M: Manager> Guard<M> {
    pub fn new(tree: Tree, manager: M, list: PathBuf) -> Self {
        Guard { tree, manager, list, frozen: BTreeMap::new(), paused: false, leaving: BTreeMap::new(), ended: BTreeSet::new(), owed: BTreeMap::new(), unwritable: false }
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
        let ours: Vec<(u32, String)> = self.owed.keys().filter(|(uid, _)| !self.leaving.contains_key(uid)).cloned().collect();
        for k in ours {
            if let Some(u) = self.owed.remove(&k) {
                self.manager.tell(u.uid, Verb::Freeze, vec![u.name().to_string()]);
                self.frozen.insert(k, u);
            }
        }
        self.paused = true;
        self.sweep(at);
        self.paused
    }

    /// Forget who is signing out once their slice is gone, or too long ago,
    /// and try again what could not be thawed. Run at every look, paused or
    /// not.
    pub fn tick(&mut self, at: Duration) {
        let tree = &self.tree;
        self.leaving.retain(|uid, until| *until > at && tree.has_slice(*uid));
        if self.owed.is_empty() {
            return;
        }
        let before = self.owed.len();
        let mut told: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        self.owed.retain(|_, u| match tree.freeze(u.uid, &u.path, u.id, false) {
            Ok(()) => {
                told.entry(u.uid).or_default().push(u.name().to_string());
                false
            }
            Err(e) => !is_gone(&e),
        });
        for (uid, names) in told {
            self.manager.tell(uid, Verb::Thaw, names);
        }
        if self.owed.len() != before {
            self.save_or_say();
        }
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
                if !self.ended.contains(&(uid, u.id)) && !self.frozen.contains_key(&(uid, u.path.clone())) && self.tree.is_frozen(uid, &u.path, u.id).is_ok_and(|f| !f) {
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
                    rouge_peer::log!("the list of paused units cannot be written, so nothing more is paused: {e}");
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

    fn thaw_where(&mut self, which: impl Fn(&Unit) -> bool) {
        let keys: Vec<(u32, String)> = self.frozen.iter().filter(|(_, u)| which(u)).map(|(k, _)| k.clone()).collect();
        let thawed: Vec<Unit> = keys.iter().filter_map(|k| self.frozen.remove(k)).collect();
        let failed = thaw(&self.tree, &mut self.manager, &thawed);
        self.owe(failed);
        self.save_or_say();
    }

    /// Keep what could not be thawed.
    pub fn owe(&mut self, units: Vec<Unit>) {
        for u in units {
            self.owed.insert((u.uid, u.path.clone()), u);
        }
    }

    fn save_or_say(&self) {
        if let Err(e) = self.save() {
            rouge_peer::log!("the list of paused units cannot be written: {e}");
        }
    }

    /// Go on: thaw everything.
    pub fn resume(&mut self) {
        self.thaw_where(|_| true);
        self.paused = false;
    }

    /// End one of the caller's own paused units.
    pub fn end(&mut self, caller: u32, id: u64) -> Result<(), Refusal> {
        let u = self.frozen.values().find(|u| u.id == id).ok_or(Refusal::Unknown)?.clone();
        if u.uid != caller {
            return Err(Refusal::NotYours);
        }
        self.tree.kill(u.uid, &u.path, u.id).map_err(|_| Refusal::Failed)?;
        self.ended.insert((u.uid, u.id));
        // Thawed too: the manager refuses to stop a unit it holds frozen.
        self.thaw_where(|x| x.id == id);
        if self.frozen.is_empty() {
            self.paused = false;
        }
        Ok(())
    }

    /// A person is signing out: thaw theirs and leave them alone.
    pub fn release(&mut self, uid: u32, at: Duration) {
        self.leaving.insert(uid, at + LEAVING);
        self.thaw_where(|u| u.uid == uid);
        if self.frozen.is_empty() {
            self.paused = false;
        }
    }

    fn save(&self) -> io::Result<()> {
        let mut text = String::new();
        for u in self.frozen.values().chain(self.owed.values()) {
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

/// Thaw them; those that could not be, though they are still there.
fn thaw(tree: &Tree, manager: &mut impl Manager, units: &[Unit]) -> Vec<Unit> {
    let mut tell: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let mut failed = Vec::new();
    for u in units {
        // The file first: it works with a manager that does not answer.
        let mut tries = 0;
        let mut thawed = true;
        while let Err(e) = tree.freeze(u.uid, &u.path, u.id, false) {
            tries += 1;
            if is_gone(&e) || tries == 3 {
                if !is_gone(&e) {
                    rouge_peer::log!("uid {}: a unit could not be thawed: {e}", u.uid);
                    failed.push(u.clone());
                }
                thawed = false;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        // The manager's thaw names a unit, not this control group: said only
        // where this one was thawed.
        if thawed {
            tell.entry(u.uid).or_default().push(u.name().to_string());
        }
    }
    for (uid, names) in tell {
        manager.tell(uid, Verb::Thaw, names);
    }
    failed
}

/// Thaw what a list left behind holds: after a crash, and when the service
/// has stopped. What could not be thawed stays in the list, and is returned.
pub fn recover(tree: &Tree, manager: &mut impl Manager, list: &Path) -> Vec<Unit> {
    let Ok(text) = fs::read_to_string(list) else { return Vec::new() };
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
        rouge_peer::log!("thawing {} units that were left paused", units.len());
    }
    let failed = thaw(tree, manager, &units);
    if failed.is_empty() {
        let _ = fs::remove_file(list);
    } else if let Err(e) = write_list(list, &failed.iter().map(line).collect::<String>()) {
        rouge_peer::log!("the list of paused units cannot be written: {e}");
    }
    failed
}

#[cfg(test)]
mod tests;
