//! Every order of events up to a depth, over a kernel of the test's own, with what must hold checked after each step. A state that was
//! reached before is not gone on from.

use super::*;
use crate::cgroups::{Kernel, Unit};
use crate::guard::Guard;
use crate::procs::Stat;
use crate::rule::MIB;
use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashSet};
use std::hash::{Hash, Hasher};
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// One unit each for two people: the unit's number is the person's place.
const UIDS: [u32; 2] = [1000, 1001];
const PATHS: [&str; 2] = ["app.slice/a.scope", "app.slice/c.scope"];
const IDS: [u64; 2] = [11, 12];
/// The numbers of the manager and of its child before its program.
const MANAGER: u32 = 50;
const CHILD: u32 = 9;

#[derive(Clone, Copy, Debug, Default, Hash)]
struct Group {
    there: bool,
    populated: bool,
    frozen: bool,
    dead: bool,
    no_read: bool,
    no_write: bool,
    no_kill: bool,
    /// Its file is read once more, and then no more.
    reads_once: bool,
    /// Its processes are others than at the start.
    others: bool,
    /// One of them is a child of the manager before its program.
    starting: bool,
    /// The next thaw cannot be written.
    thaw_fails: bool,
}

thread_local! {
    /// The service of the state being tried has died: nothing it does from
    /// here on happens.
    static DIED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Did {
    Freeze(usize),
    Thaw(usize),
    Kill(usize, bool),
    KillFailed(usize),
    ThawFailed(usize),
    Store,
}

#[derive(Clone, Default)]
struct Fake {
    group: [Group; 2],
    list: Option<String>,
    did: Vec<Did>,
    /// Writes left before the service dies.
    fuse: Option<usize>,
    dead: bool,
    no_manager: [bool; 2],
}

impl Fake {
    fn write(&mut self, did: Did) -> bool {
        if self.fuse == Some(0) {
            self.dead = true;
            DIED.set(true);
        }
        if self.dead {
            return false;
        }
        self.fuse = self.fuse.map(|n| n - 1);
        self.did.push(did);
        true
    }
}

#[derive(Clone)]
struct Kern(RefCell<Fake>);

fn index(u: &Unit) -> usize {
    IDS.iter().position(|i| *i == u.id).unwrap()
}

impl Kern {
    fn group(&self, u: &Unit, fails: fn(&Group) -> bool) -> io::Result<usize> {
        let i = index(u);
        let g = self.0.borrow().group[i];
        if !g.there {
            return Err(io::ErrorKind::NotFound.into());
        }
        if fails(&g) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(i)
    }
}

impl Kernel for Kern {
    fn people(&self) -> Vec<u32> {
        UIDS.to_vec()
    }
    fn units(&self, uid: u32) -> Vec<Unit> {
        let f = self.0.borrow();
        (0..2).filter(|i| UIDS[*i] == uid && f.group[*i].there && f.group[*i].populated).map(|i| Unit { uid, path: PATHS[i].into(), id: IDS[i], bytes: 1 << 20 }).collect()
    }
    fn is_frozen(&self, u: &Unit) -> io::Result<bool> {
        let i = self.group(u, |g| g.no_read)?;
        let mut f = self.0.borrow_mut();
        let g = &mut f.group[i];
        (g.reads_once, g.no_read) = (false, g.no_read || g.reads_once);
        Ok(g.frozen)
    }
    fn populated(&self, u: &Unit) -> io::Result<bool> {
        let i = self.group(u, |g| g.no_read)?;
        Ok(self.0.borrow().group[i].populated)
    }
    fn bytes(&self, u: &Unit) -> io::Result<u64> {
        self.group(u, |g| g.no_read)?;
        Ok(1 << 20)
    }
    fn freeze(&self, u: &Unit, frozen: bool) -> io::Result<()> {
        let i = self.group(u, |g| g.no_write)?;
        let mut f = self.0.borrow_mut();
        if !frozen && std::mem::take(&mut f.group[i].thaw_fails) {
            f.did.push(Did::ThawFailed(i));
            return Err(io::ErrorKind::Other.into());
        }
        if f.write(if frozen { Did::Freeze(i) } else { Did::Thaw(i) }) {
            f.group[i].frozen = frozen;
        }
        Ok(())
    }
    fn processes(&self, u: &Unit) -> io::Result<Vec<u32>> {
        let i = self.group(u, |g| g.no_read)?;
        let g = self.0.borrow().group[i];
        let mut all = vec![if g.others { 2 } else { 3 }];
        all.extend(g.starting.then_some(CHILD));
        Ok(all)
    }
    fn stat(&self, pid: u32) -> Option<Stat> {
        Some(Stat { parent: if pid == CHILD { MANAGER } else { 1000 }, flags: 0x40, vsize: 900 })
    }
    fn manager(&self, uid: u32) -> Option<(u32, Stat)> {
        let there = !self.0.borrow().no_manager[usize::from(uid == UIDS[1])];
        there.then_some((MANAGER, Stat { parent: 1, flags: 0, vsize: 900 }))
    }
    fn kill(&self, u: &Unit) -> io::Result<()> {
        let i = self.group(u, |g| g.no_kill).inspect_err(|_| self.0.borrow_mut().did.push(Did::KillFailed(index(u))))?;
        let mut f = self.0.borrow_mut();
        let populated = f.group[i].populated;
        if f.write(Did::Kill(i, populated)) {
            f.group[i].dead = true;
        }
        Ok(())
    }
    fn slice_gone(&self, _: u32) -> bool {
        false
    }
    fn load(&self) -> io::Result<Option<String>> {
        Ok(self.0.borrow().list.clone())
    }
    fn store(&self, list: Option<&str>) -> io::Result<()> {
        let mut f = self.0.borrow_mut();
        if f.write(Did::Store) {
            f.list = list.map(String::from);
        }
        Ok(())
    }
    fn set_aside(&self, _: &str) {}
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ev {
    GoOn,
    End(usize),
    Release(usize),
    /// Memory is short, or there is room, and the trigger fires.
    Short,
    Room,
    /// Time passes, in milliseconds.
    Wait(u64),
    NoRead(usize),
    ReadsOnce(usize),
    NoWrite(usize),
    NoKill(usize),
    Empty(usize),
    Vanish(usize),
    /// Its processes change; a child of the manager before its program comes
    /// or goes; the person's manager cannot be read, or can again.
    Others(usize),
    Starting(usize),
    ThawFails(usize),
    NoManager(usize),
    /// Their desktop goes, or is back.
    Desktop(usize),
    /// Their desktop takes part in asking apps, or does not; and says that
    /// it has asked.
    Takes(usize),
    Asked(usize),
    /// The service dies at the next step, after this many writes.
    Die(usize),
}

fn events() -> Vec<Ev> {
    let mut all = vec![Ev::GoOn, Ev::Short, Ev::Room, Ev::Wait(400), Ev::Wait(1100), Ev::Wait(4800), Ev::Wait(6000), Ev::Wait(61_000), Ev::Die(0), Ev::Die(1), Ev::Die(2)];
    for i in 0..2 {
        all.extend([Ev::End(i), Ev::Release(i), Ev::NoRead(i), Ev::ReadsOnce(i), Ev::NoWrite(i), Ev::NoKill(i), Ev::Empty(i), Ev::Vanish(i), Ev::Others(i), Ev::Starting(i), Ev::NoManager(i), Ev::Desktop(i)]);
    }
    all
}

struct World {
    core: Core<Kern>,
    at: u64,
    short: bool,
    /// What is being pushed out, and the round it began in.
    pushing: Option<(u64, Vec<usize>)>,
    /// Told to run, and not frozen again before a new pause.
    let_go: [bool; 2],
    released: [u64; 2],
    ended: [bool; 2],
    /// Until when nothing new is paused: after the last end.
    held: u64,
    /// Whether the group had others than at the start, at its last freeze.
    frozen_as: [bool; 2],
    away: [bool; 2],
    takes: [bool; 2],
    /// When the wait that runs began; and whether there was one since memory
    /// last had room or a pause ended.
    waits_from: Option<u64>,
    has_waited: bool,
    /// Since when the guard has had no desktop of theirs; 0: never had one.
    alone: [Option<u64>; 2],
}

impl World {
    fn new() -> World {
        let mut fake = Fake::default();
        for g in &mut fake.group {
            *g = Group { there: true, populated: true, ..Group::default() };
        }
        let guard = Guard::new(Kern(RefCell::new(fake)));
        World { core: Core::new(guard), at: 1000, short: false, pushing: None, let_go: [false; 2], released: [0; 2], ended: [false; 2], held: 0, frozen_as: [false; 2], away: [false; 2], takes: [false; 2], waits_from: None, has_waited: false, alone: [None; 2] }
    }

    fn copy(&self) -> World {
        let mut core = self.core.clone();
        core.guard.round = Arc::new(AtomicU64::new(self.core.guard.round.load(Ordering::Acquire)));
        World { core, pushing: self.pushing.clone(), ..*self }
    }

    fn fake(&self) -> std::cell::RefMut<'_, Fake> {
        self.core.guard.kernel.0.borrow_mut()
    }

    fn at(&self) -> Duration {
        Duration::from_millis(self.at)
    }

    /// One turn of the loop, and the checks on it.
    fn turn(&mut self, fired: bool, call: Option<(Who, Call)>, ev: Ev) -> Result<(), &'static str> {
        let was = self.core.guard.paused();
        if !was && self.short && call.is_none() {
            for i in 0..2 {
                self.let_go[i] = false;
            }
        }
        let calls: Vec<(Who, Option<Call>)> = call.into_iter().map(|(w, c)| (w, Some(c))).collect();
        self.fake().did.clear();
        self.core.walk.busy = self.pushing.is_some();
        self.core.watching = (0..2).filter(|i| !self.away[*i]).map(|i| UIDS[i]).collect();
        for i in 0..2 {
            self.alone[i] = self.away[i].then(|| self.alone[i].unwrap_or(self.at));
        }
        // A desktop's watching connection is numbered for its person.
        self.core.taking_part = (0..2).filter(|i| !self.away[*i] && self.takes[*i]).map(|i| i as u64).collect();
        self.core.hearing = self.core.taking_part.clone();
        self.core.asked = match ev {
            Ev::Asked(i) => vec![i as u64],
            _ => Vec::new(),
        };
        let (at, available) = (self.at(), if self.short { 400 } else { 4000 } * MIB);
        let turn = self.core.turn(at, fired, &calls, || Some(Reading { available, swap_total: 8000 * MIB, swap_free: 8000 * MIB, ..Reading::default() }));
        let did = self.fake().did.clone();
        let dead = self.fake().dead;
        let idle = did.is_empty() && calls.is_empty();

        if let (Ev::End(i), Some(reply)) = (ev, turn.replies.first().cloned().flatten()) {
            if reply.get("error").is_none() {
                (self.ended[i], self.let_go[i]) = (true, true);
                if was && !self.core.guard.paused() {
                    self.held = self.at + 3000;
                }
            }
        }
        for d in &did {
            match *d {
                // Not to be tried again: the end is over with it.
                Did::KillFailed(i) => self.ended[i] = false,
                Did::Freeze(i) if self.let_go[i] || self.at < self.released[i] => return Err("frozen again after go on, an end or a sign-out"),
                Did::Freeze(_) if self.at < self.held => return Err("paused again within seconds of the last end"),
                Did::Kill(i, populated) if !self.ended[i] || !populated => return Err("killed what nobody ended, or what is empty"),
                _ => {}
            }
        }
        if dead {
            return Ok(());
        }
        if was && !self.core.guard.paused() {
            self.has_waited = false;
        }
        match (&self.core.stretch, self.waits_from) {
            (Stretch::Waiting { .. }, from) => {
                if did.iter().any(|d| matches!(d, Did::Freeze(_))) {
                    return Err("frozen while apps are asked to end");
                }
                if from.is_none() && std::mem::replace(&mut self.has_waited, true) {
                    return Err("waited twice in one stretch of shortage");
                }
                if self.at >= *self.waits_from.get_or_insert(self.at) + 1000 && !matches!(ev, Ev::GoOn | Ev::End(_) | Ev::Release(_)) {
                    return Err("waited over a second");
                }
            }
            _ => self.waits_from = None,
        }
        let groups = self.fake().group;
        let no_manager = self.fake().no_manager;
        let nobody = |i: usize| self.alone[i].is_some_and(|t| t == 0 || self.at >= t + 10_000);
        let listed = self.core.guard.units();
        for i in 0..2 {
            let g = groups[i];
            if nobody(i) && did.contains(&Did::Freeze(i)) {
                return Err("frozen with nobody to ask");
            }
            if nobody(i) && matches!(ev, Ev::Wait(ms) if ms >= 6000) && g.there && g.frozen && !g.no_read && !g.no_write {
                return Err("left frozen with nobody to ask");
            }
            if g.there && g.frozen && !g.no_read && !g.reads_once && self.core.guard.holds_id(IDS[i]) && !listed.iter().any(|u| u.id == IDS[i]) {
                return Err("frozen and not told");
            }
            let is_tried = did.contains(&Did::ThawFailed(i));
            if matches!(ev, Ev::Wait(ms) if ms >= 6000) && g.there && g.frozen && g.starting && !g.no_read && !g.no_write && !is_tried {
                return Err("kept frozen with a child before its program");
            }
        }
        for i in 0..2 {
            let froze = did.iter().rposition(|d| *d == Did::Freeze(i));
            if let Some(froze) = froze {
                self.frozen_as[i] = groups[i].others;
                if no_manager[i] {
                    return Err("frozen while the person's manager cannot be read");
                }
                if groups[i].starting && !groups[i].no_read && !groups[i].no_write && !did[froze..].iter().any(|d| matches!(d, Did::Thaw(n) | Did::ThawFailed(n) if *n == i)) {
                    return Err("left frozen with a child before its program");
                }
            }
        }
        let round = self.core.guard.round.load(Ordering::Acquire);
        self.pushing = self.pushing.take().filter(|p| p.0 == round);
        if let Some(units) = self.push_of(turn.stop_reclaim, turn.reclaim.as_deref()) {
            self.pushing = units;
        }
        if turn.wait.is_zero() && idle {
            return Err("a turn with nothing done that asks for no wait");
        }
        let groups = self.fake().group;
        // A turn that looks at everything, as each after this wait does.
        if matches!(ev, Ev::Wait(ms) if ms >= 500) {
            for i in self.core.guard.frozen().iter().map(index) {
                let g = groups[i];
                if g.there && g.frozen && !g.no_read && !g.no_write && g.others != self.frozen_as[i] {
                    return Err("kept frozen though its processes changed");
                }
            }
        }
        // Nothing left of it to end.
        for i in 0..2 {
            self.ended[i] &= groups[i].populated || self.core.guard.ends(IDS[i]);
        }
        if self.core.guard.frozen().iter().map(index).any(|i| groups[i].there && !groups[i].frozen && !groups[i].no_read) {
            return Err("shown as paused though its file does not say so");
        }
        if let Some((_, units)) = &self.pushing {
            if units.iter().any(|i| groups[*i].there && (!groups[*i].frozen || self.let_go[*i] || self.at < self.released[*i])) {
                return Err("pushed out after its thaw began");
            }
        }
        if matches!(ev, Ev::GoOn | Ev::Release(_)) {
            for i in 0..2 {
                let g = groups[i];
                if self.ended[i] && g.there && g.populated && !g.dead && !g.no_read && !g.no_kill && (ev == Ev::GoOn || ev == Ev::Release(i)) && self.core.guard.holds_id(IDS[i]) {
                    return Err("ended, then go on or a sign-out, and not killed at once");
                }
            }
        }
        Ok(())
    }

    /// None: the push is left as it is.
    fn push_of(&self, stop: bool, start: Option<&[Unit]>) -> Option<Option<(u64, Vec<usize>)>> {
        let round = self.core.guard.round.load(Ordering::Acquire);
        match start {
            Some(u) => Some((!u.is_empty()).then(|| (round, u.iter().map(index).collect()))),
            None => stop.then_some(None),
        }
    }

    /// What must hold between any two steps.
    fn holds(&self) -> Result<(), &'static str> {
        let f = self.fake();
        for (i, g) in f.group.iter().enumerate() {
            let listed = f.list.iter().flat_map(|l| l.lines()).any(|l| l.split('\t').nth(1) == Some(&IDS[i].to_string()));
            if g.there && g.frozen && !listed {
                return Err("frozen and not in the list");
            }
        }
        Ok(())
    }

    fn step(&mut self, ev: Ev) -> Result<bool, &'static str> {
        DIED.set(self.fake().dead);
        let person = |i: usize| Who::Person { uid: UIDS[i], session: "1".into() };
        match ev {
            Ev::GoOn => {
                self.at += 10;
                if self.core.guard.paused() {
                    self.let_go = [true; 2];
                }
                self.turn(false, Some((person(0), Call::Resume)), ev)?;
            }
            Ev::End(i) => {
                self.at += 10;
                self.turn(false, Some((person(i), Call::End(IDS[i]))), ev)?;
            }
            Ev::Release(i) => {
                self.at += 10;
                self.released[i] = self.at + 60_000;
                self.turn(false, Some((Who::Accounts, Call::Release(UIDS[i]))), ev)?;
            }
            Ev::Short | Ev::Room => {
                self.short = ev == Ev::Short;
                // A new stretch may begin once this one is over, which takes
                // a second of room: not judged here.
                self.has_waited &= self.short;
                self.at += 10;
                self.turn(true, None, ev)?;
            }
            Ev::Wait(ms) => {
                self.at += ms;
                self.turn(false, None, ev)?;
            }
            Ev::Desktop(i) => self.away[i] = !self.away[i],
            Ev::Takes(i) => self.takes[i] = !self.takes[i],
            Ev::Asked(_) => {
                self.at += 10;
                self.turn(false, None, ev)?;
            }
            Ev::NoManager(i) => {
                let mut f = self.fake();
                f.no_manager[i] = !f.no_manager[i];
            }
            Ev::NoRead(i) | Ev::ReadsOnce(i) | Ev::NoWrite(i) | Ev::NoKill(i) | Ev::Empty(i) | Ev::Vanish(i) | Ev::Others(i) | Ev::Starting(i) | Ev::ThawFails(i) => {
                let g = &mut self.fake().group[i];
                if !g.there {
                    return Ok(false);
                }
                match ev {
                    Ev::NoRead(_) => g.no_read = !g.no_read,
                    Ev::ReadsOnce(_) => g.reads_once = !g.reads_once,
                    Ev::NoWrite(_) => g.no_write = !g.no_write,
                    Ev::NoKill(_) => g.no_kill = !g.no_kill,
                    Ev::Empty(_) => g.populated = !g.populated,
                    Ev::Others(_) => g.others = !g.others,
                    Ev::Starting(_) => g.starting = !g.starting,
                    Ev::ThawFails(_) => g.thaw_fails = true,
                    _ => *g = Group::default(),
                }
            }
            Ev::Die(writes) => {
                if self.fake().fuse.is_some() {
                    return Ok(false);
                }
                self.fake().fuse = Some(writes);
            }
        }
        if self.fake().dead {
            self.restart()?;
        }
        self.holds()?;
        Ok(true)
    }

    /// The service died: what its unit runs next, and then a new one.
    fn restart(&mut self) -> Result<(), &'static str> {
        DIED.set(false);
        let mut fake = self.fake().clone();
        (fake.fuse, fake.dead) = (None, false);
        let mut guard = Guard::new(Kern(RefCell::new(fake)));
        let _ = guard.recover(self.at());
        self.core = Core::new(guard);
        (self.pushing, self.held, self.let_go, self.released, self.ended) = (None, 0, [false; 2], [0; 2], [false; 2]);
        (self.waits_from, self.has_waited) = (None, false);
        // The new one has had nobody's desktop yet.
        self.alone = self.away.map(|a| a.then_some(0));
        Ok(())
    }

    /// When failures stop and time passes, all that is wanted running is,
    /// and nothing is left over.
    fn settles(&self) -> Result<(), &'static str> {
        let mut w = self.copy();
        for g in &mut w.fake().group {
            (g.no_read, g.reads_once, g.no_write, g.no_kill) = (false, false, false, false);
        }
        w.fake().fuse = None;
        w.fake().no_manager = [false; 2];
        w.short = false;
        w.step(Ev::GoOn)?;
        for _ in 0..8 {
            // What was killed leaves once it is not frozen.
            for g in &mut w.fake().group {
                g.populated &= !g.dead || g.frozen;
            }
            w.step(Ev::Wait(61_000))?;
        }
        let f = w.fake();
        if f.group.iter().any(|g| g.there && g.frozen) {
            return Err("left frozen for good");
        }
        if f.list.as_deref().is_some_and(|l| !l.is_empty()) || !w.core.guard.idle() {
            return Err("something is kept for good");
        }
        Ok(())
    }

    fn fingerprint(&self) -> u64 {
        let mut h = DefaultHasher::new();
        let f = self.fake();
        (f.group, &f.list, f.fuse, f.no_manager, [0, 1].map(|i| f.group[i].others != self.frozen_as[i])).hash(&mut h);
        self.core.fingerprint(self.at()).hash(&mut h);
        (self.takes, self.waits_from.map(|t| self.at.saturating_sub(t)), self.has_waited).hash(&mut h);
        (self.away, self.alone.map(|t| t.map(|t| if t == 0 { 10_000 } else { self.at.saturating_sub(t).min(10_000) }))).hash(&mut h);
        let left = |t: u64| t.saturating_sub(self.at);
        (self.short, self.pushing.as_ref().map(|p| &p.1), self.let_go, self.ended, left(self.held), self.released.map(left)).hash(&mut h);
        h.finish()
    }
}

/// Every order from `start`, to `depth`: the shortest trace of each thing
/// that does not hold.
fn explore(start: &[Ev], events: &[Ev], depth: usize) -> (usize, BTreeMap<&'static str, Vec<Ev>>) {
    let mut first = World::new();
    for e in start {
        first.step(*e).unwrap();
    }
    let mut seen = HashSet::from([first.fingerprint()]);
    let mut layer = vec![(first, start.to_vec())];
    let mut found: BTreeMap<&'static str, Vec<Ev>> = BTreeMap::new();
    for level in 1..=depth {
        let mut next = Vec::new();
        for (world, trace) in &layer {
            for ev in events {
                let mut w = world.copy();
                let mut t = trace.clone();
                t.push(*ev);
                match w.step(*ev) {
                    Ok(true) => {}
                    Ok(false) => continue,
                    Err(why) => {
                        found.entry(why).or_insert(t);
                        continue;
                    }
                }
                if !seen.insert(w.fingerprint()) {
                    continue;
                }
                match w.settles() {
                    // The last level's are not gone on from, and not kept.
                    Ok(()) if level < depth => next.push((w, t)),
                    Ok(()) => {}
                    Err(why) => {
                        found.entry(why).or_insert(t);
                    }
                }
            }
        }
        layer = next;
    }
    (seen.len(), found)
}

fn depth(or: usize) -> usize {
    std::env::var("EXPLORE_DEPTH").ok().and_then(|d| d.parse().ok()).unwrap_or(or)
}

fn must_hold(start: &[Ev], events: &[Ev], deep: usize) {
    let began = std::time::Instant::now();
    let (states, found) = explore(start, events, depth(deep));
    rouge_peer::log!("{states} states in {:?}", began.elapsed());
    let list: Vec<String> = found.iter().map(|(why, t)| format!("\n{why}: {t:?}")).collect();
    assert!(found.is_empty(), "{}", list.concat());
}

#[test]
fn every_order_from_the_start() {
    must_hold(&[], &events(), 4);
}

#[test]
fn every_order_from_a_pause() {
    must_hold(&[Ev::Short], &events(), 4);
}

/// The desktops' apps go first: two that take part, from the first shortage.
#[test]
fn every_order_while_apps_are_asked() {
    let mut all = events();
    all.extend([Ev::Takes(0), Ev::Takes(1), Ev::Asked(0), Ev::Asked(1)]);
    must_hold(&[Ev::Takes(0), Ev::Takes(1), Ev::Short], &all, 3);
    // Deeper, with what bears on the wait.
    let few = [Ev::Short, Ev::Room, Ev::Wait(400), Ev::Wait(1100), Ev::GoOn, Ev::Release(0), Ev::Desktop(0), Ev::Takes(0), Ev::Asked(0), Ev::Asked(1), Ev::Die(0)];
    must_hold(&[Ev::Takes(0), Ev::Takes(1)], &few, 5);
}

/// Deeper, with one person's unit only.
#[test]
fn every_order_for_one_unit() {
    let one: Vec<Ev> = events().into_iter().filter(|e| !matches!(e, Ev::End(1) | Ev::Release(1) | Ev::NoRead(1) | Ev::ReadsOnce(1) | Ev::NoWrite(1) | Ev::NoKill(1) | Ev::Empty(1) | Ev::Vanish(1) | Ev::Others(1) | Ev::Starting(1) | Ev::NoManager(1) | Ev::Desktop(1))).collect();
    must_hold(&[Ev::Short], &one, 5);
}

/// The thaw of a unit that its manager waits for fails once.
#[test]
fn a_thaw_that_failed_is_not_forgotten() {
    let waits = [Ev::Wait(400), Ev::Wait(1100), Ev::Wait(4800), Ev::Wait(6000), Ev::Short, Ev::ThawFails(0), Ev::Starting(0)];
    must_hold(&[Ev::Starting(0), Ev::ThawFails(0), Ev::Short], &waits, 5);
}
