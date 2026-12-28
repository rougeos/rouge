//! What is paused: one table. An entry says what is wanted of a unit and what
//! is known of it. What happens changes only those two, and one function,
//! `step`, compares them and does what is next. A unit leaves the table when
//! its group is gone, or when its file reads thawed and the last word to its
//! manager was a thaw that was answered.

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
/// Until a write that failed, or a word that did not arrive, is tried again.
const AGAIN: Duration = Duration::from_secs(5);
/// Until a word with no answer at all is said again: longer than the longest
/// batch, so that a slow manager's answer is not passed by.
const SILENT: Duration = Duration::from_secs(25);
/// How long the manager is given to thaw a unit that is to be ended. A unit
/// that dies while its manager holds it frozen cannot be started again.
const THAW_FIRST: Duration = Duration::from_secs(1);
/// A unit that its manager will not freeze is starting: left to get on for
/// this long at a time, and for this long in all, after which it stays frozen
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
    /// It will not just now, the word did not arrive, or no answer came.
    Lost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

/// The stop's helper thaws by file also where it has nobody to tell.
impl<M: Manager> Manager for Option<M> {
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<(u64, String)>) {
        if let Some(m) = self {
            m.tell(uid, verb, units);
        }
    }
    fn heard(&mut self) -> Vec<Heard> {
        self.as_mut().map_or_else(Vec::new, M::heard)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wish {
    Paused,
    Running,
    /// Thawed by its manager, then killed.
    Ended,
}

#[derive(Debug, Clone, Copy)]
struct Word {
    number: u64,
    verb: Verb,
    said: Duration,
    /// None: no reply. False: it did not arrive.
    arrived: Option<bool>,
}

#[derive(Clone)]
struct Entry {
    unit: Unit,
    wish: Wish,
    /// What its file said when last read; None: it could not be.
    frozen: Option<bool>,
    /// The last word to its manager: only an answer to that one counts.
    word: Option<Word>,
    /// When its manager first would not freeze it, and until when it is left
    /// to get on now.
    refused: Option<Duration>,
    starting: Duration,
    /// Ended: killed without an answer from here on; and whether it was.
    kill_at: Duration,
    killed: bool,
    /// Its file is not written before this: a write failed.
    retry: Duration,
    /// When there is next something to do, if time alone brings it.
    next: Option<Duration>,
}

impl Entry {
    fn new(unit: Unit, wish: Wish, at: Duration) -> Self {
        Entry { unit, wish, frozen: None, word: None, refused: None, starting: Duration::ZERO, kill_at: at, killed: false, retry: at, next: Some(at) }
    }

    /// Wanted paused and left to get on for now.
    fn lets_on(&self, at: Duration) -> bool {
        self.wish == Wish::Paused && at < self.starting
    }

    /// When this word is to be said, `at` for at once; None once it arrived.
    fn word_due(&self, verb: Verb, at: Duration) -> Option<Duration> {
        match self.word.filter(|w| w.verb == verb) {
            None => Some(at),
            Some(w) => match w.arrived {
                Some(true) => None,
                Some(false) => Some(w.said + AGAIN),
                None => Some(w.said + SILENT),
            },
        }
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
pub struct Guard<M, K = Host> {
    pub kernel: K,
    pub manager: M,
    table: BTreeMap<Key, Entry>,
    words: u64,
    leaving: BTreeMap<u32, Duration>,
    /// Ended in this pause: not paused again by it.
    ended: BTreeSet<Key>,
    /// The table has changed since the list was written; and whether that it
    /// cannot be written was said.
    unsaved: bool,
    unwritable: bool,
    /// The time of the event at hand.
    now: Duration,
    /// Raised before anything is thawed: what is being pushed out stops.
    pub round: Arc<AtomicU64>,
}

impl<M: Manager, K: Kernel> Guard<M, K> {
    pub fn new(kernel: K, manager: M) -> Self {
        let (table, leaving, ended) = Default::default();
        Guard { kernel, manager, table, leaving, ended, words: 0, unsaved: false, unwritable: false, now: Duration::ZERO, round: Arc::default() }
    }

    pub fn paused(&self) -> bool {
        self.table.values().any(|e| e.wish == Wish::Paused)
    }

    /// Whether nothing is left to see to.
    pub fn idle(&self) -> bool {
        self.table.is_empty()
    }

    /// What is paused, largest first: what the desktop is told.
    pub fn units(&self) -> Vec<Unit> {
        self.where_is(|e| e.frozen == Some(true) || e.lets_on(self.now))
    }

    /// What is paused and frozen: what can be pushed out.
    pub fn frozen(&self) -> Vec<Unit> {
        self.where_is(|e| e.frozen == Some(true) && !e.lets_on(self.now))
    }

    fn where_is(&self, which: impl Fn(&Entry) -> bool) -> Vec<Unit> {
        let mut all: Vec<Unit> = self.table.values().filter(|e| e.wish == Wish::Paused && which(e)).map(|e| e.unit.clone()).collect();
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

    /// Take the managers' answers and do what is due. Run at every turn,
    /// paused or not.
    pub fn tick(&mut self, at: Duration) {
        self.now = at;
        let kernel = &self.kernel;
        self.leaving.retain(|uid, until| *until > at && !kernel.slice_gone(*uid));
        for h in self.manager.heard() {
            let Some(e) = self.table.iter_mut().find(|(k, e)| k.0 == h.uid && e.word.is_some_and(|w| w.number == h.word)).map(|(_, e)| e) else { continue };
            let Some(word) = &mut e.word else { continue };
            // A freeze of what it does not have at work is to be said again.
            word.arrived = Some(h.answer == Answer::Done || (h.answer == Answer::Gone && word.verb == Verb::Thaw));
            e.next = Some(at);
            // It does not have it at work: starting, and its manager would
            // end it when its time to start is over.
            if h.answer == Answer::Gone && word.verb == Verb::Freeze && e.wish == Wish::Paused {
                let since = *e.refused.get_or_insert(at);
                e.starting = (at + STARTING).min(since + STARTING_MOST);
            }
        }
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
            (e.kill_at, e.retry, e.next) = (at, at, Some(at));
        }
        self.run(at, false);
    }

    /// End one of the caller's own paused units.
    pub fn end(&mut self, caller: u32, id: u64, at: Duration) -> Result<(), Refusal> {
        self.now = at;
        let found = self.table.iter_mut().find(|(k, e)| k.1 == id && e.wish == Wish::Paused);
        let (key, e) = found.ok_or(Refusal::Unknown)?;
        if key.0 != caller {
            return Err(Refusal::NotYours);
        }
        (e.wish, e.kill_at, e.next) = (Wish::Ended, at + THAW_FIRST, Some(at));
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
    /// then the words, one batch for each person, and the list.
    fn run(&mut self, at: Duration, all: bool) {
        self.now = at;
        let mut due: Vec<(Key, u64)> = self.table.iter().filter(|(_, e)| all || e.next.is_some_and(|n| n <= at)).map(|(k, e)| (*k, e.unit.bytes)).collect();
        due.sort_by_key(|d| std::cmp::Reverse(d.1));
        let mut tell: BTreeMap<(u32, bool), Vec<(u64, String)>> = BTreeMap::new();
        for (key, _) in due {
            let Some(mut e) = self.table.remove(&key) else { continue };
            let said = e.word.map(|w| w.number);
            if !self.step(&mut e, at) {
                self.unsaved = true;
                continue;
            }
            if let Some(w) = e.word.filter(|w| Some(w.number) != said) {
                tell.entry((key.0, w.verb == Verb::Freeze)).or_default().push((w.number, e.unit.name().to_string()));
            }
            self.table.insert(key, e);
        }
        for ((uid, freeze), units) in tell {
            self.manager.tell(uid, if freeze { Verb::Freeze } else { Verb::Thaw }, units);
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
        // Ended: killed once its manager has thawed it, or had its time.
        if e.wish == Wish::Ended && !e.killed {
            let thawed = e.word.is_some_and(|w| w.verb == Verb::Thaw && w.arrived == Some(true));
            if !thawed && at < e.kill_at {
                if e.word_due(Verb::Thaw, at).is_some_and(|t| t <= at) {
                    self.say(e, Verb::Thaw, at);
                }
                e.next = Some(e.kill_at);
                return true;
            }
            match populated.map(|_| self.kernel.kill(&e.unit)) {
                Some(Ok(())) => e.killed = true,
                // Not ended, and not paused again either.
                Some(Err(err)) => {
                    note!("uid {}: a unit could not be ended: {err}", e.unit.uid);
                    e.wish = Wish::Running;
                }
                // Not known whether there is anything to kill.
                None => {
                    e.next = Some(at + AGAIN);
                    return true;
                }
            }
        }
        let freeze = e.wish == Wish::Paused && !e.lets_on(at);
        let mut next = e.lets_on(at).then_some(e.starting);
        let mut soon = |t: Duration| next = Some(next.map_or(t, |n| n.min(t)));
        // Its file.
        if e.frozen != Some(freeze) && at >= e.retry {
            if !freeze {
                self.round.fetch_add(1, Ordering::Release);
            }
            match self.kernel.freeze(&e.unit, freeze) {
                Ok(()) if e.frozen.is_some() => e.frozen = Some(freeze),
                Ok(()) => e.retry = at + AGAIN,
                // Never frozen and never said of: simply not paused.
                Err(_) if freeze && e.word.is_none() && e.frozen == Some(false) => return false,
                Err(err) => {
                    note!("uid {}: a unit's freeze file could not be written, and is tried again: {err}", e.unit.uid);
                    e.retry = at + AGAIN;
                }
            }
        }
        if e.frozen != Some(freeze) {
            soon(e.retry.max(at + AGAIN));
        }
        // Its manager: told of a freeze that is done, and of any thaw.
        if !e.lets_on(at) && (!freeze || e.frozen == Some(true)) {
            match e.word_due(if freeze { Verb::Freeze } else { Verb::Thaw }, at) {
                None if !freeze && e.frozen == Some(false) => return false,
                None => {}
                Some(t) if at < t => soon(t),
                Some(_) => {
                    self.say(e, if freeze { Verb::Freeze } else { Verb::Thaw }, at);
                    soon(at + SILENT);
                }
            }
        }
        e.next = next;
        true
    }

    fn say(&mut self, e: &mut Entry, verb: Verb, at: Duration) {
        if verb == Verb::Thaw {
            self.round.fetch_add(1, Ordering::Release);
        }
        self.words += 1;
        e.word = Some(Word { number: self.words, verb, said: at, arrived: None });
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
impl<M, K> Guard<M, K> {
    pub fn words(&self) -> Vec<u64> {
        self.table.values().filter_map(|e| e.word).map(|w| w.number).collect()
    }

    pub fn holds_id(&self, id: u64) -> bool {
        self.table.keys().any(|k| k.1 == id)
    }

    pub fn ends(&self, id: u64) -> bool {
        self.table.iter().any(|(k, e)| k.1 == id && e.wish == Wish::Ended)
    }

    pub fn starting(&self, id: u64) -> bool {
        self.table.iter().any(|(k, e)| k.1 == id && e.lets_on(self.now))
    }

    /// Everything that decides what comes next, with times from `at`.
    pub fn fingerprint(&self, at: Duration, rank: &BTreeMap<u64, usize>) -> String {
        let rel = |t: Duration| t.saturating_sub(at).as_millis();
        let table: Vec<String> = self
            .table
            .iter()
            .map(|(k, e)| {
                let word = e.word.map(|w| (rank[&w.number], w.verb, w.arrived, at.saturating_sub(w.said).min(SILENT).as_millis()));
                let refused = e.refused.map(|r| at.saturating_sub(r).min(STARTING_MOST).as_millis());
                format!("{k:?} {:?} {:?} {word:?} {refused:?} {} {} {} {} {:?}", e.wish, e.frozen, rel(e.starting), rel(e.kill_at), e.killed, rel(e.retry), e.next.map(rel))
            })
            .collect();
        format!("{table:?}{:?}{:?}{}{}", self.leaving.iter().map(|(u, t)| (*u, rel(*t))).collect::<Vec<_>>(), self.ended, self.unsaved, self.unwritable)
    }
}
