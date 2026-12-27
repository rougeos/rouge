//! What is paused: one table of units, each in one state. The list in /run
//! that says what to thaw after a crash, what the desktop is told, whether
//! anything is paused, the bound for a person and the next time to look are
//! all worked out from it. A unit leaves it when its group is gone or has no
//! process left, or when a thaw is finished.

use crate::cgroups::{is_gone, Tree, Unit, MOST_UNITS, SAID_TOO_MANY};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The longest a person who is signing out is left alone. The mark ends
/// sooner, when the person's slice is gone; after this a sign-out that
/// failed does not leave them outside the guard for good.
const LEAVING: Duration = Duration::from_secs(60);
/// How long until a thaw that is not finished is tried and said again.
const AGAIN: Duration = Duration::from_secs(5);
/// How long the manager is given to thaw a unit that is to be ended. A unit
/// that dies while its manager holds it frozen cannot be started again.
const THAW_FIRST: Duration = Duration::from_secs(1);
/// A unit that its manager will not freeze is starting: left to get on for
/// this long at a time, and for this long in all, after which it is frozen
/// by its file whatever the manager says.
const STARTING: Duration = Duration::from_secs(5);
const STARTING_MOST: Duration = Duration::from_secs(30);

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
    /// The number of the word that this answers.
    pub word: u64,
    pub answer: Answer,
}

/// A person's service manager, told what was done to its units' control
/// groups. It then refuses to start, stop or reload a frozen one; a manager
/// that does not know hangs on such a job.
pub trait Manager {
    /// Each unit with the number of its word.
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<(u64, String)>);
    /// The answers since the last time.
    fn heard(&mut self) -> Vec<Heard>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Let get on: its manager would not freeze it.
    Starting,
    Frozen,
    /// To be thawed: kept until its file says so and its manager has too.
    Thawing { answered: bool },
    /// Its manager is asked to thaw it, then it is killed. Never frozen
    /// again once that is written.
    Ending { killed: bool, answered: bool },
}

struct Entry {
    unit: Unit,
    state: State,
    /// When there is something to do with it; not used while frozen.
    next: Duration,
    /// The number of the last word to its manager: only an answer to that
    /// one counts.
    word: u64,
    /// When its manager first would not freeze it.
    refused: Option<Duration>,
}

impl Entry {
    fn held(&self) -> bool {
        matches!(self.state, State::Frozen | State::Starting)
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

pub struct Guard<M> {
    pub tree: Tree,
    pub manager: M,
    list: PathBuf,
    table: BTreeMap<Key, Entry>,
    words: u64,
    leaving: BTreeMap<u32, Duration>,
    /// That the list cannot be written was said.
    unwritable: bool,
    /// Raised before anything is thawed: what is being pushed out stops.
    pub round: Arc<AtomicU64>,
}

impl<M: Manager> Guard<M> {
    pub fn new(tree: Tree, manager: M, list: PathBuf) -> Self {
        Guard { tree, manager, list, table: BTreeMap::new(), words: 0, leaving: BTreeMap::new(), unwritable: false, round: Arc::default() }
    }

    pub fn paused(&self) -> bool {
        self.table.values().any(Entry::held)
    }

    /// What is paused, largest first: what the desktop is told.
    pub fn units(&self) -> Vec<Unit> {
        self.where_is(Entry::held)
    }

    /// What is frozen now: what can be pushed out.
    pub fn frozen(&self) -> Vec<Unit> {
        self.where_is(|e| e.state == State::Frozen)
    }

    fn where_is(&self, which: impl Fn(&Entry) -> bool) -> Vec<Unit> {
        let mut all: Vec<Unit> = self.table.values().filter(|e| which(e)).map(|e| e.unit.clone()).collect();
        all.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
        all
    }

    /// When there is next something to do.
    pub fn deadline(&self) -> Option<Duration> {
        self.table.values().filter(|e| e.state != State::Frozen).map(|e| e.next).min()
    }

    /// Pause every app. False if there was none to pause.
    pub fn pause(&mut self, at: Duration) -> bool {
        self.tick(at);
        SAID_TOO_MANY.store(false, Ordering::Relaxed);
        // One that is still to be thawed is this service's to freeze.
        for e in self.table.values_mut() {
            if matches!(e.state, State::Thawing { .. }) && !self.leaving.contains_key(&e.unit.uid) {
                e.state = State::Frozen;
            }
        }
        self.look(at);
        self.paused()
    }

    /// While paused: freeze what appeared since, forget what is gone, and
    /// freeze again what something else thawed.
    pub fn sweep(&mut self, at: Duration) {
        self.tick(at);
        if self.paused() {
            self.look(at);
        }
    }

    fn say(&mut self, keys: &[Key], verb: Verb) {
        let mut tell: BTreeMap<u32, Vec<(u64, String)>> = BTreeMap::new();
        for k in keys {
            if let Some(e) = self.table.get_mut(k) {
                self.words += 1;
                e.word = self.words;
                tell.entry(k.0).or_default().push((e.word, e.unit.name().to_string()));
            }
        }
        for (uid, units) in tell {
            self.manager.tell(uid, verb, units);
        }
    }

    /// A word that nothing waits for: of a group that is left empty.
    fn say_last(&mut self, unit: &Unit) {
        self.words += 1;
        self.manager.tell(unit.uid, Verb::Thaw, vec![(self.words, unit.name().to_string())]);
    }

    fn look(&mut self, at: Duration) {
        // D225, point 3 (stage two): a system app that the compositor says
        // has no window is ended here, before anything is asked.
        let tree = &self.tree;
        let mut freeze: Vec<Key> = Vec::new();
        let mut empty: Vec<Unit> = Vec::new();
        let mut changed = false;
        self.table.retain(|key, e| {
            if !e.held() {
                return true;
            }
            let u = &e.unit;
            // What cannot be looked at just now is not known, and kept.
            let frozen = match tree.is_frozen(u.uid, &u.path, u.id) {
                Err(err) if is_gone(&err) => {
                    changed = true;
                    return false;
                }
                frozen => frozen.ok(),
            };
            if tree.populated(u.uid, &u.path, u.id).is_ok_and(|p| !p) {
                let _ = tree.freeze(u.uid, &u.path, u.id, false);
                empty.push(u.clone());
                changed = true;
                return false;
            }
            let due = e.state == State::Starting && e.next <= at;
            if due || (e.state == State::Frozen && frozen == Some(false)) {
                e.state = State::Frozen;
                freeze.push(*key);
            }
            e.unit.bytes = tree.bytes(e.unit.uid, &e.unit.path, e.unit.id).unwrap_or(e.unit.bytes);
            true
        });
        for u in &empty {
            self.say_last(u);
        }

        let mut new: Vec<Unit> = Vec::new();
        for uid in self.tree.people() {
            if self.leaving.contains_key(&uid) {
                continue;
            }
            let mut held = self.table.keys().filter(|k| k.0 == uid).count();
            for u in self.tree.units(uid) {
                // One that is frozen already is someone else's to thaw.
                if held < MOST_UNITS && !self.table.contains_key(&(uid, u.id)) && self.tree.is_frozen(uid, &u.path, u.id).is_ok_and(|f| !f) {
                    held += 1;
                    new.push(u);
                }
            }
        }
        new.sort_by_key(|u| std::cmp::Reverse(u.bytes));
        let added: Vec<Key> = new.iter().map(|u| (u.uid, u.id)).collect();
        for u in new {
            self.table.insert((u.uid, u.id), Entry { unit: u, state: State::Frozen, next: at, word: 0, refused: None });
        }
        // Written before anything is frozen, so that a crash at any point
        // leaves nothing frozen that the list does not hold.
        if !added.is_empty() {
            if let Err(e) = self.save() {
                // Once, not at every look for as long as memory is short.
                if !std::mem::replace(&mut self.unwritable, true) {
                    eprintln!("the list of paused units cannot be written, so nothing more is paused: {e}");
                }
                for k in &added {
                    self.table.remove(k);
                }
            } else {
                self.unwritable = false;
                freeze.extend(&added);
            }
        }
        // In the order of the list: the largest new one first.
        let tree = &self.tree;
        freeze.retain(|k| {
            let Some(e) = self.table.get(k) else { return false };
            let done = tree.freeze(e.unit.uid, &e.unit.path, e.unit.id, true).is_ok();
            if !done && added.contains(k) {
                // Not frozen, so not listed: tried again at the next look.
                self.table.remove(k);
                changed = true;
            }
            done
        });
        self.say(&freeze, Verb::Freeze);
        if changed {
            self.save_or_say();
        }
    }

    /// Forget who is signing out once their slice is gone, or too long ago,
    /// take the managers' answers and do what is due. Run at every turn,
    /// paused or not.
    pub fn tick(&mut self, at: Duration) {
        let tree = &self.tree;
        self.leaving.retain(|uid, until| *until > at && tree.has_slice(*uid));
        self.hear(at);
        let due: Vec<Key> = self.table.iter().filter(|(_, e)| !e.held() && e.next <= at).map(|(k, _)| *k).collect();
        let (mut thaw, mut freeze, mut changed) = (Vec::new(), Vec::new(), false);
        for key in due {
            let Some(e) = self.table.get_mut(&key) else { continue };
            let u = e.unit.clone();
            let tree = &self.tree;
            let populated = match tree.populated(u.uid, &u.path, u.id) {
                Err(err) if is_gone(&err) => {
                    self.table.remove(&key);
                    changed = true;
                    continue;
                }
                p => p.unwrap_or(true),
            };
            e.next = at + AGAIN;
            match e.state {
                State::Thawing { answered } => {
                    if answered && tree.is_frozen(u.uid, &u.path, u.id).is_ok_and(|f| !f) {
                        self.table.remove(&key);
                        changed = true;
                    } else if !populated {
                        let _ = tree.freeze(u.uid, &u.path, u.id, false);
                        self.table.remove(&key);
                        changed = true;
                        self.say_last(&u);
                    } else {
                        if let Err(err) = tree.freeze(u.uid, &u.path, u.id, false) {
                            eprintln!("uid {}: a unit could not be thawed, and is tried again: {err}", u.uid);
                        }
                        thaw.push(key);
                    }
                }
                State::Ending { killed: false, answered } => match tree.kill(u.uid, &u.path, u.id) {
                    Ok(()) => {
                        // Its processes are dying: thawed by the file too.
                        let _ = tree.freeze(u.uid, &u.path, u.id, false);
                        e.state = State::Ending { killed: true, answered };
                    }
                    Err(err) => {
                        // Not ended: paused as before, and listed again.
                        eprintln!("uid {}: a unit could not be ended: {err}", u.uid);
                        e.state = State::Frozen;
                        freeze.push(key);
                    }
                },
                State::Ending { killed: true, answered } => {
                    if !populated {
                        let _ = tree.freeze(u.uid, &u.path, u.id, false);
                        self.table.remove(&key);
                        changed = true;
                        if !answered {
                            self.say_last(&u);
                        }
                    } else if !answered {
                        thaw.push(key);
                    }
                }
                State::Starting | State::Frozen => {}
            }
        }
        self.say(&thaw, Verb::Thaw);
        self.say(&freeze, Verb::Freeze);
        if changed {
            self.save_or_say();
        }
    }

    fn hear(&mut self, at: Duration) {
        for h in self.manager.heard() {
            let Some(e) = self.table.iter_mut().find(|(k, e)| k.0 == h.uid && e.word == h.word).map(|(_, e)| e) else { continue };
            let arrived = matches!(h.answer, Answer::Done | Answer::Gone);
            match e.state {
                State::Thawing { .. } if arrived => (e.state, e.next) = (State::Thawing { answered: true }, at),
                State::Ending { killed, .. } if arrived => (e.state, e.next) = (State::Ending { killed, answered: true }, at),
                // It does not have it at work: starting, and its manager
                // would end it when its time to start is over.
                State::Frozen if h.answer == Answer::Gone => {
                    let since = *e.refused.get_or_insert(at);
                    let u = &e.unit;
                    if at < since + STARTING_MOST && self.tree.freeze(u.uid, &u.path, u.id, false).is_ok() {
                        (e.state, e.next) = (State::Starting, (at + STARTING).min(since + STARTING_MOST));
                    }
                }
                _ => {}
            }
        }
    }

    /// Thaw those of `who`, forget those that were starting, and end at once
    /// those that waited to be ended.
    fn let_go(&mut self, who: Option<u32>, at: Duration) {
        self.round.fetch_add(1, Ordering::Release);
        let mut thaw = Vec::new();
        let tree = &self.tree;
        self.table.retain(|key, e| {
            if who.is_some_and(|uid| uid != key.0) {
                return true;
            }
            let u = &e.unit;
            match e.state {
                State::Starting => return false,
                State::Frozen => {
                    match tree.freeze(u.uid, &u.path, u.id, false) {
                        // The manager's thaw names a unit, not this group:
                        // not said where this one is gone.
                        Err(err) if is_gone(&err) => return false,
                        Err(err) => eprintln!("uid {}: a unit could not be thawed, and is tried again: {err}", u.uid),
                        Ok(()) => {}
                    }
                    (e.state, e.next) = (State::Thawing { answered: false }, at + AGAIN);
                    thaw.push(*key);
                }
                // Said again at once.
                State::Thawing { .. } => e.next = at,
                State::Ending { killed: false, .. } => e.next = at,
                State::Ending { killed: true, .. } => {}
            }
            true
        });
        self.say(&thaw, Verb::Thaw);
        self.save_or_say();
    }

    /// Go on: thaw everything.
    pub fn resume(&mut self, at: Duration) {
        self.tick(at);
        self.let_go(None, at);
        self.tick(at);
    }

    /// A person is signing out: thaw theirs and leave them alone.
    pub fn release(&mut self, uid: u32, at: Duration) {
        self.tick(at);
        self.leaving.insert(uid, at + LEAVING);
        self.let_go(Some(uid), at);
        self.tick(at);
    }

    /// End one of the caller's own paused units: its manager thaws it first,
    /// and it is ended when the manager has answered, or soon after.
    pub fn end(&mut self, caller: u32, id: u64, at: Duration) -> Result<(), Refusal> {
        let key = self.table.iter().find(|(k, e)| k.1 == id && e.held()).map(|(k, _)| *k).ok_or(Refusal::Unknown)?;
        if key.0 != caller {
            return Err(Refusal::NotYours);
        }
        self.round.fetch_add(1, Ordering::Release);
        let e = self.table.get_mut(&key).ok_or(Refusal::Unknown)?;
        (e.state, e.next) = (State::Ending { killed: false, answered: false }, at + THAW_FIRST);
        self.say(&[key], Verb::Thaw);
        Ok(())
    }

    fn save(&self) -> io::Result<()> {
        let text: String = self.table.values().map(|e| format!("{}\t{}\t{}\n", e.unit.uid, e.unit.id, e.unit.path)).collect();
        let tmp = self.list.with_extension("new");
        fs::write(&tmp, text)?;
        fs::rename(tmp, &self.list)
    }

    fn save_or_say(&self) {
        if let Err(e) = self.save() {
            eprintln!("the list of paused units cannot be written: {e}");
        }
    }

    /// Thaw what a list left behind holds: after a crash, and when the
    /// service has stopped. A list that is there and cannot be read is an
    /// error, and is not written over.
    pub fn recover(&mut self, at: Duration) -> io::Result<()> {
        let text = match fs::read_to_string(&self.list) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(io::Error::new(e.kind(), format!("the list of paused units cannot be read: {e}"))),
        };
        for l in text.lines() {
            let mut f = l.splitn(3, '\t');
            let (Some(Ok(uid)), Some(Ok(id)), Some(path)) = (f.next().map(str::parse), f.next().map(str::parse), f.next()) else { continue };
            let unit = Unit { uid, id, path: path.to_string(), bytes: 0 };
            self.table.insert((uid, id), Entry { unit, state: State::Frozen, next: at, word: 0, refused: None });
        }
        if !self.table.is_empty() {
            eprintln!("thawing {} units that were left paused", self.table.len());
            self.let_go(None, at);
        }
        Ok(())
    }

    /// After a stop: take what the managers answered, and keep in the list
    /// only what is not finished.
    pub fn settle(&mut self, at: Duration) -> io::Result<()> {
        self.hear(at);
        let tree = &self.tree;
        self.table.retain(|_, e| {
            let u = &e.unit;
            match tree.is_frozen(u.uid, &u.path, u.id) {
                Err(err) if is_gone(&err) => false,
                frozen => e.state != State::Thawing { answered: true } || frozen.unwrap_or(true),
            }
        });
        if self.table.is_empty() {
            fs::remove_file(&self.list).or_else(|e| if e.kind() == io::ErrorKind::NotFound { Ok(()) } else { Err(e) })
        } else {
            self.save()
        }
    }
}

#[cfg(test)]
mod tests;
