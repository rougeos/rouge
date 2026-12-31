// SPDX-License-Identifier: GPL-3.0-only
//! The rules: whose a disk is, how a volume is opened, and what has to be true
//! before a disk may be taken out.
//!
//! One thread. How things are is read whole each time something may have
//! changed, and never put together from what was said. Each call is a task of
//! its own that nobody cancels; on one disk they go one after the other. The
//! file is written before anybody is answered.

use std::cell::{Ref, RefCell, RefMut};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::{Rc, Weak};
use std::time::Duration;

use rouge_peer::log;
use tokio::sync::{Mutex, Notify, mpsc::UnboundedReceiver, oneshot, watch};
use tokio::task::spawn_local;
use tokio::time::{Instant, MissedTickBehavior, interval, sleep, sleep_until, timeout};

use crate::asleep::Sleep;
use crate::base::{self, Base, Content, Fault, Mount, NotOut, People, Still};
use crate::hub::Order;
use crate::messages::{AskedBy, Closing, Ended, Power, ReadOnly, Refused, Reply, Safety, Step, TakingOut, Unavailable, Why, Wish, Writing};
use crate::records::{Account, Count, Records};
use crate::view::{self, End, File};

/// What the interface promises to list.
const DISKS_MAX: usize = 32;
const VOLUMES_MAX: usize = 32;
/// What happens at once is several messages.
const GATHER: Duration = Duration::from_millis(30);
/// How long those who still hold a volume have to let go of it. It never ends a
/// writing out: that has no limit.
const LET_GO: Duration = Duration::from_secs(1);
const TRY_AGAIN: Duration = Duration::from_millis(100);
/// Nobody is there who could let go: until the next try after a sign-out.
const LEFT_AGAIN: Duration = Duration::from_secs(3);
/// While it cannot be read how things are: until the next try, and how often
/// something under way tries.
const READ_AGAIN: Duration = Duration::from_secs(1);
/// When the views of a disk that has gone are looked for: these after each other, and the last one
/// again and again.
const CLEARING: [Duration; 5] = [Duration::ZERO, Duration::from_millis(500), Duration::from_secs(2), Duration::from_secs(10), Duration::from_secs(60)];
const READS: usize = 20;
/// How long a disk's partitions are waited for, before the disk is shown as it
/// is known.
const PARTS: Duration = Duration::from_secs(5);
/// An open volume leaves the list only with its disk, and can do so a moment
/// before it. After this long it is taken for closed.
const GOES: Duration = Duration::from_secs(2);
/// How often a closing says that it moves.
const MOVES: Duration = Duration::from_secs(1);
/// How often it is looked whether something moves on a disk with something open.
const LOOKS: Duration = Duration::from_secs(1);
/// Something was written this short a time ago: it is said that it is being written to.
const JUST: Duration = Duration::from_secs(2);
/// Nothing has moved for this long: a volume may rest. The wait doubles each time that it
/// is opened again so soon after a rest, up to the longest: else somebody who looks at one
/// picture after the other has a disk that is safe and not safe again at each of them.
const QUIET: Duration = Duration::from_secs(5);
const LONGEST: Duration = Duration::from_secs(30);
const AGAIN: Duration = Duration::from_secs(30);
/// After a writing out that has ended by itself, until the next is begun.
const WRITE_AGAIN: Duration = Duration::from_secs(30);
/// Volumes that are kept written at once. Each is a process of the small program, whose socket
/// has room for them and for the folders (os/disk-views/units).
const WRITERS: usize = 16;
/// A closing waits for a writing out to end. When nothing has moved on its volume for this
/// long, the closing says that it has not finished. (A request that a disk does not answer is
/// given up by the kernel after half as long.)
const STUCK: Duration = Duration::from_secs(60);
/// From the word that it is about to rest until it is closed.
const SOON: Duration = Duration::from_secs(1);
/// After a rest that was given up, until the next word of one. The last of them holds
/// from then on.
const PAUSES: [Duration; 5] = [Duration::from_secs(10), Duration::from_secs(30), Duration::from_secs(60), Duration::from_secs(120), Duration::from_secs(300)];
/// How often an open volume is asked whether it can still be written to: no
/// event tells that.
const FAULTS: Duration = Duration::from_secs(15);
/// A disk that goes this soon after a sleep went in it. (The login service says
/// when one is over. The kernel's clocks do not on every computer: where the
/// processor has no deep idle state, they go on in a suspend to idle.)
const WAKING: Duration = Duration::from_secs(10);

/// A volume that a person has open.
pub struct Open {
    pub number: u64,
    pub folder: String,
    /// Made from somebody else's.
    is_view: bool,
    is_read_only: bool,
    /// It was seen so; or it is not now, and nothing else says why.
    was_writable: bool,
    /// Whoever has opened it for this person agreed that it may rest. (Not known of one that an
    /// earlier process of this service has opened: that one stays open.)
    rests: bool,
    /// How long nothing has to move before a rest.
    quiet: Duration,
    /// What was read from it and written to it, and since when it is that number. None: not
    /// known.
    moved: Option<(u64, Instant)>,
    soon: Option<Soon>,
    /// Not before this, and how many rests were given up one after the other.
    rest_at: Instant,
    given_up: usize,
}

/// A volume's place, and the account of a person: that person's opening of it.
pub type Whose = (u32, String);

/// A volume that was closed for a rest.
pub struct Rested {
    since: Instant,
    /// After how long.
    quiet: Duration,
}

/// One person's opening is being closed without an eject, or the last of its disk written
/// out for that: for a rest, or because this person has signed out and others have not.
struct Resting {
    whose: Whose,
    was_writable: bool,
}

/// The file says that it is about to rest.
struct Soon {
    /// Every file that says so has a higher one.
    number: u64,
    /// Its person's desktop holds what has to stay open.
    is_told: bool,
}

/// How the name of its folder ends. (`bus` knows it by that.)
fn end_of_view(number: u64) -> String {
    format!("v{number}")
}

impl Open {
    fn view(&self) -> Option<String> {
        self.is_view.then(|| self.folder.clone())
    }

    pub fn is_resting_soon(&self) -> bool {
        self.soon.is_some()
    }

    fn look(&mut self, moved: Option<u64>) {
        self.moved = moved.map(|now| self.moved.filter(|(last, _)| *last == now).unwrap_or((now, Instant::now())));
    }

    /// Nothing has moved for long enough, up to this moment.
    fn is_quiet(&self, moved: Option<u64>) -> bool {
        self.moved.is_some_and(|(last, since)| Some(last) == moved && since.elapsed() >= self.quiet)
    }

    /// Something has it open still.
    fn give_up(&mut self) {
        self.soon = None;
        self.rest_at = Instant::now() + PAUSES[self.given_up.min(PAUSES.len() - 1)];
        self.given_up += 1;
    }

    /// The next word of a rest is not kept waiting for longer than this.
    fn may_rest_again(&mut self) {
        self.given_up = 0;
        self.rest_at = self.rest_at.min(Instant::now() + self.quiet);
    }

    pub fn read_only(&self, volume: &base::Volume, is_hibernated: bool) -> Option<ReadOnly> {
        let first = || match volume.read_only() {
            Some(ReadOnly::NotClean) if is_hibernated => Some(ReadOnly::Hibernated),
            why => why,
        };
        self.is_read_only.then(|| first().filter(|_| !self.was_writable).unwrap_or(ReadOnly::Fault))
    }
}

/// What was written to a disk, for as long as something of it is open.
struct Moves {
    written: u64,
    /// Since when it is that number.
    since: Instant,
    /// Or only since it is looked at.
    is_written: bool,
}

/// What is written to a volume is being written out every few seconds.
struct Writer {
    /// None: it was told to end.
    stop: Option<oneshot::Sender<()>>,
    /// Nothing of it holds the volume any more.
    done: watch::Receiver<bool>,
    /// When it ended without having been told to.
    ended: Option<Instant>,
}

/// A closing under way.
struct Under {
    eject: u64,
    asked_by: AskedBy,
    /// The account of the person who asked.
    person: Option<String>,
    /// What had been written to the disk when it began, and since. (Or when that could be
    /// read for the first time.)
    began: Option<u64>,
    written: u64,
    had_open: bool,
    had_writable: bool,
    /// Nothing is being closed at this moment: after a sign-out, between two tries. Then the
    /// writing out goes on.
    is_between_tries: bool,
    /// For a second caller.
    end: watch::Receiver<Option<End>>,
}

pub struct Disk {
    pub attachment: String,
    pub at: base::Disk,
    /// The accounts of those who have something of it open, being opened or being closed, in
    /// the order in which they came. An eject keeps them all until it has ended.
    pub users: Vec<String>,
    pub open: BTreeMap<Whose, Open>,
    pub opening: Option<Whose>,
    pub failed: BTreeSet<Whose>,
    /// Since when something that is open is off the list.
    missing: Option<Instant>,
    /// Since when its errors are looked at; at the earliest, since this process
    /// knows of it.
    since: Instant,
    under: Option<Under>,
    /// While the computer is being switched off: systemd closes it. With what
    /// had been written to the disk when that began.
    leaving: Option<(Closing, Option<u64>)>,
    /// Ejected, and nothing opened since: it may be taken out.
    is_done: bool,
    /// As the files say it.
    pub taking_out: Option<TakingOut>,
    /// It has gone already, and `close` has still to say how its eject ended.
    is_gone: bool,
    moves: Option<Moves>,
    /// The last look at what it has counted.
    still: Option<Still>,
    /// It has counted more since its account began, and nothing else says that something
    /// was lost.
    is_only_counted: bool,
    resting: Option<Resting>,
    /// A volume that is about to be closed without an eject: its writing out is ended, and no
    /// other one begins.
    quietly: Option<u32>,
    /// At the last opening, a Windows was asleep on it.
    pub is_hibernated: bool,
    /// What was closed for a rest.
    pub rested: BTreeMap<Whose, Rested>,
    /// `see_off` is at it.
    is_seen_off: bool,
    /// One thing at a time. And what was under way tells by it whether a disk is the
    /// one that it was: a look can miss one that is still there.
    turn: Turn,
}

#[derive(Clone, Default)]
struct Turn {
    /// It goes with the device's name, as udisks' work does. So what began before a look missed
    /// the disk, or before another card was in the reader, has it still.
    lock: Rc<Mutex<()>>,
    /// The disk's entry in the list, which is another one then.
    entry: Rc<()>,
}

impl Turn {
    fn is(&self, other: &Turn) -> bool {
        Rc::ptr_eq(&self.entry, &other.entry)
    }
}

impl Disk {
    pub fn volume(&self, place: u32) -> String {
        format!("{}-p{place}", self.attachment)
    }

    fn place(&self, volume: &str) -> Option<u32> {
        self.at.volumes.iter().map(|v| v.place).find(|p| self.volume(*p) == volume)
    }

    pub fn is_used_by(&self, person: &str) -> bool {
        self.users.iter().any(|u| u == person)
    }

    fn has_user(&mut self, person: &str) {
        if !self.is_used_by(person) {
            self.users.push(person.to_owned());
        }
    }

    /// Whether anybody has it open.
    fn is_open(&self, place: u32) -> bool {
        self.open.keys().any(|(p, _)| *p == place)
    }

    /// Whether the person at the screen is shown it.
    pub fn is_listed(&self) -> bool {
        !self.at.is_machines || !self.open.is_empty() || self.under.is_some()
    }

    /// `asked_by_other`: whoever it was; `view` leaves it out for that person.
    pub fn closing(&self, people: &People) -> Option<Closing> {
        // The kernel takes a volume off the list once nothing holds it, and before it
        // writes the last of it.
        let step = if self.open.is_empty() { Step::Writing } else { Step::Asking };
        let under = self.under.as_ref().map(|u| Closing { eject: u.eject, asked_by: u.asked_by, asked_by_other: u.person.clone(), written: u.written, step: Some(step) });
        under.or_else(|| self.leaving.as_ref().filter(|_| people.is_shutting_down).map(|(closing, _)| closing.clone()))
    }

    /// As others are told of it: not one whose opening failed, though it could not
    /// be closed again.
    pub fn open(&self, whose: &Whose) -> Option<&Open> {
        self.open.get(whose).filter(|_| !self.failed.contains(whose))
    }

    fn opened(&self, whose: &Whose) -> Option<Reply> {
        let volume = self.at.volumes.iter().find(|v| v.place == whose.0)?;
        let open = self.open(whose)?;
        Some(Reply::Opened { opening: open.number, folder: open.folder.clone(), read_only: open.read_only(volume, self.is_hibernated) })
    }

    fn can_be_written(&self) -> bool {
        self.open.values().any(|o| !o.is_read_only)
    }

    /// Whether nothing is opening or closing this volume, so that it can be kept written.
    fn can_keep_written(&self, place: u32) -> bool {
        self.under.as_ref().is_none_or(|u| u.is_between_tries)
            && self.quietly != Some(place)
            && self.resting.as_ref().is_none_or(|r| r.whose.0 != place)
            && self.opening.as_ref().is_none_or(|w| w.0 != place)
    }

    fn was_writable(&self) -> bool {
        self.open.values().any(|o| o.was_writable)
    }

    /// Something of it is open, or was and is being closed for a rest: the kernel takes it
    /// off the list before that has ended.
    fn is_in_use(&self) -> bool {
        !self.open.is_empty() || self.resting.is_some()
    }

    fn is_in_use_to_write(&self) -> bool {
        self.was_writable() || self.resting.as_ref().is_some_and(|r| r.was_writable)
    }

    /// Whether it can be taken out as it is. That all its volumes are closed does not
    /// say it: only a closing that ended well says that what was open is written, and
    /// that nothing else uses it.
    fn safety(&self, people: &People, records: &Records) -> Safety {
        let is_used = !self.users.is_empty() || self.is_in_use() || self.opening.is_some() || self.closing(people).is_some();
        match records.get(self.at.seq) {
            _ if is_used => Safety::NotSafe,
            Account::Clean => Safety::Safe,
            _ => Safety::NotKnown,
        }
    }

    /// Why it is not safe. None: not known, or nothing of it is open.
    fn why(&self) -> Option<Why> {
        let moves = self.moves.as_ref().filter(|_| !self.open.is_empty())?;
        match moves.since.elapsed() < JUST {
            true => moves.is_written.then_some(Why::Writing),
            false => Some(Why::Open),
        }
    }

    /// `written`: None: it cannot be read.
    fn look(&mut self, written: Option<u64>) {
        let is_written = self.moves.as_ref().is_some_and(|m| Some(m.written) != written);
        if self.moves.is_none() || is_written {
            self.moves = written.map(|written| Moves { written, since: Instant::now(), is_written });
        }
    }

    /// What it has counted by now. A disk counts each question of a program that it does not
    /// know, as the firmware updater's. If nothing was written to it between two looks, what
    /// it has counted between them is no writing that was lost, and is left out of its account.
    /// (Of a disk with a memory of its own that is never known: it has no `still`.)
    ///
    /// Everything else stays, whatever it counts later.
    fn count(&mut self, now: Count, still: Option<Still>, records: &mut Records) {
        let last = std::mem::replace(&mut self.still, still);
        let Some(before) = records.count(self.at.seq).filter(|before| !before.is_same(now)) else { return };
        let is_question = match (&last, &self.still) {
            (Some(last), Some(still)) => last.ended == still.ended && last.count == before && before.is_fewer(now),
            _ => false,
        };
        if is_question {
            return records.counts_from(self.at.seq, now);
        }
        self.is_only_counted = before.is_fewer(now);
        records.is_lost(self.at.seq);
    }

    /// A look at what it has counted, as above. Once a second while something is open, and
    /// also where an opening ends and an eject begins: a question right after the one, or
    /// right before the other, would else have no look on one side of it.
    fn look_at_count<B: Base>(&mut self, base: &B, records: &mut Records) {
        let still = base.still(&self.at);
        let now = still.as_ref().map_or_else(|| base.errors(&self.at), |s| s.count);
        self.count(now, still, records);
    }

    fn is_under(&self, eject: u64) -> bool {
        self.under.as_ref().is_some_and(|u| u.eject == eject)
    }

    /// Leaves out what is over.
    fn settle(&mut self) {
        if !self.is_in_use() {
            self.leaving = None;
        }
        if self.under.is_none() {
            let Disk { users, open, opening, resting, .. } = self;
            let whose = || open.keys().chain(opening.as_ref()).chain(resting.as_ref().map(|r| &r.whose));
            users.retain(|u| whose().any(|(_, person)| person == u));
        }
        if self.open.is_empty() {
            (self.moves, self.still) = (None, None);
        }
    }
}

/// What a look that misses the disk must not take away. A volume here: the disk's `seq` and
/// the place.
#[derive(Default)]
struct Opening {
    /// The volumes that callers were given since it began.
    given: BTreeSet<(u64, Whose)>,
    /// It has failed, and this one is being closed again. Nobody is given it.
    taken_back: Option<(u64, Whose)>,
}

struct Inner {
    /// Whether what is here was read, and still holds.
    is_known: bool,
    /// The log has a line of the time before it was known at all.
    is_told: bool,
    /// The last number that was given.
    number: u64,
    people: People,
    /// In the order in which they came.
    disks: Vec<Disk>,
    /// Switched off, and not gone from the list yet.
    over: BTreeSet<u64>,
    /// Those of which not every partition is known, and since when.
    partial: BTreeMap<u64, Instant>,
    /// The last look has left something as it was, for a time. No event tells when
    /// that is over.
    is_held_back: bool,
    /// A disk has gone of which there was a view.
    has_left_views: bool,
    files: BTreeMap<u32, File>,
    /// The last time the computer was seen going to sleep or coming from it.
    woke: Option<Instant>,
    /// They stay after a closing: what failed to be written then is still not
    /// there at the next eject. The next process of this service gets them too. Only
    /// whoever has the turn of a disk says something good of it here.
    records: Records,
    /// The openings under way, by the device's name: udisks opens what has it by then. There is
    /// one at most of each, as it has the turn.
    opens: BTreeMap<String, Opening>,
    /// By the disk's number and the volume's place.
    writers: BTreeMap<(u64, u32), Writer>,
    /// The turn of each device by its name, for as long as anything has it.
    locks: BTreeMap<String, Weak<Mutex<()>>>,
    /// As they were kept last.
    remembered: Option<Records>,
}

impl Inner {
    fn next(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    fn disk(&self, attachment: &str) -> Option<&Disk> {
        self.disks.iter().find(|d| d.attachment == attachment)
    }

    /// The disk whose turn this is, if it was there at every look since.
    fn of_turn(&self, turn: &Turn) -> Option<usize> {
        self.disks.iter().position(|d| d.turn.is(turn))
    }

    /// The disk of which this eject is under way. The same holds.
    fn of_eject(&self, eject: u64) -> Option<&Disk> {
        self.disks.iter().find(|d| d.is_under(eject))
    }

    /// Of all volumes.
    fn find(&self, volume: &str) -> Option<(&Disk, u32)> {
        self.disks.iter().find_map(|d| Some((d, d.place(volume)?)))
    }

    /// What is on it is still to come, and nothing of it is in use. What could be
    /// said of it now, such as that nothing on it can be read, may not be so.
    fn is_early(&self, at: &base::Disk) -> bool {
        let is_partial = || self.partial.get(&at.seq).is_some_and(|since| since.elapsed() < PARTS);
        at.volumes.iter().all(|v| v.mounts.is_empty()) && (at.is_of_last || is_partial())
    }

    fn is_here(&self, name: &str) -> bool {
        self.people.signed_in.iter().any(|p| p.name == name)
    }

    /// Something of it is open, and everybody who has that has signed out.
    fn is_left(&self, disk: &Disk) -> bool {
        disk.is_in_use() && !disk.users.iter().any(|u| self.is_here(u))
    }

    /// What somebody who has signed out has left open on it, while somebody else has not.
    /// `tried`: not these.
    fn left_open(&self, disk: &Disk, tried: &BTreeSet<Whose>) -> Option<Whose> {
        let is_free = self.is_known && !self.people.is_shutting_down && disk.under.is_none() && !self.is_left(disk);
        disk.open.keys().filter(|_| is_free).find(|w| !self.is_here(&w.1) && !tried.contains(w)).cloned()
    }

    /// After an opening. `i`: none: a look has missed the disk. It can be back as another one,
    /// and something can go on with it there. `is_known`: somebody could look since. `volume`:
    /// as it was then; a later look may not have it. `before`: what was known of the disk then.
    fn opened(&mut self, (seq, before): (u64, Account), i: Option<usize>, is_known: bool, volume: &base::Volume, whose: &Whose, end: &Result<bool, NotOpen>) {
        let Inner { disks, records, .. } = self;
        let was_open = end.as_ref().map_or_else(|e| e.was_open, |_| true);
        let mut disk = i.map(|i| &mut disks[i]);
        let open = disk.as_ref().filter(|_| is_known).map(|d| d.open.get(whose));
        match open {
            _ if !volume.can_be_written() => match open {
                Some(Some(_)) if end.is_ok() => records.is_open_to_read(seq, before),
                _ if !was_open => {}
                // Nothing can be lost, and something can have it still.
                _ => {
                    records.closes(seq);
                }
            },
            None | Some(None) if !was_open && disk.is_some() => records.was_not_opened(seq, before),
            // Nobody has had the disk write out what it holds since, if it was open for a moment.
            // But an eject says `failed` until something was opened for somebody.
            None | Some(None) if !was_open || (end.is_err() && open.is_some()) => {
                if before == Account::Told {
                    records.is_lost(seq);
                }
            }
            Some(Some(open)) if end.is_ok() && !open.is_read_only => records.is_open_to_write(seq, before),
            Some(Some(open)) if end.is_ok() && !open.was_writable => records.is_open_to_read(seq, before),
            // Open though it failed, or closed though it did not; the system has stopped the
            // writing already; or nobody can say.
            _ => {
                records.is_lost(seq);
                disk.iter_mut().for_each(|d| d.is_only_counted = false);
            }
        }
        let Some(disk) = disk else { return };
        // Something else was opened meanwhile, by nobody knows whom, and nothing counts for it.
        if records.get(seq).is_even() && disk.was_writable() {
            disk.is_only_counted = false;
            records.is_lost(seq);
        }
        // An eject that has begun meanwhile has still to end.
        if disk.under.is_some() {
            records.closes(seq);
        }
    }
}

/// How the call to open something can go on.
enum Way {
    /// The caller has it open already.
    Is(Whose, Reply),
    /// The disk, its volume, and the caller's account.
    Go(String, Whose),
    /// It is open, and at this moment it is tried to close it for a rest.
    Wait(Turn),
}

/// The end of a closing: what the disk says once it was asked to write out what it holds.
struct Last {
    flushed: Result<(), NotOut>,
    count: Count,
    is_there: bool,
}

/// Why it is not certain that a disk can be taken out.
enum NotWritten {
    Gone,
    NotKnown { after_sleep: bool },
}

struct NotOpen {
    is_gone: bool,
    /// Or may have been, for a moment.
    was_open: bool,
}

pub struct Disks<B: Base> {
    base: B,
    /// A mark of this start of the computer.
    boot: String,
    inner: RefCell<Inner>,
    /// One look at a time, so that an older one never comes last.
    looking: Mutex<()>,
    /// `run` looks again what it has to keep time for.
    moved: Notify,
}

impl<B: Base> Disks<B> {
    pub fn new(base: B, boot: String) -> Rc<Disks<B>> {
        let remembered = base.remembered();
        let inner = Inner {
            is_known: false,
            is_told: false,
            number: base.first_number(),
            people: People::default(),
            disks: Vec::new(),
            over: BTreeSet::new(),
            partial: BTreeMap::new(),
            has_left_views: false, is_held_back: false,
            files: BTreeMap::new(),
            woke: None,
            records: remembered.clone().map_or_else(Records::not_known, Records::taken_over),
            opens: BTreeMap::new(),
            writers: BTreeMap::new(),
            locks: BTreeMap::new(),
            remembered,
        };
        Rc::new(Disks { base, boot, inner: RefCell::new(inner), looking: Mutex::new(()), moved: Notify::new() })
    }

    fn inner(&self) -> Ref<'_, Inner> {
        self.inner.borrow()
    }

    fn inner_mut(&self) -> RefMut<'_, Inner> {
        self.inner.borrow_mut()
    }

    pub async fn run(self: Rc<Self>, mut orders: UnboundedReceiver<Order>) {
        let (mut moves, mut looks, mut faults) = (interval(MOVES), interval(LOOKS), interval(FAULTS));
        moves.set_missed_tick_behavior(MissedTickBehavior::Delay);
        looks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        faults.set_missed_tick_behavior(MissedTickBehavior::Delay);
        let mut look_at = Some(Instant::now());
        // What the process before this one could not see to.
        let mut clearing = spawn_local(self.clone().clear());
        loop {
            if look_at.is_some_and(|at| at <= Instant::now()) {
                self.look().await;
                look_at = None;
            }
            if std::mem::take(&mut self.inner_mut().has_left_views) {
                // From the beginning, for all of them.
                clearing.abort();
                clearing = spawn_local(self.clone().clear());
            }
            // Whoever looked last.
            if !self.inner().is_known || self.inner().is_held_back {
                look_at.get_or_insert(Instant::now() + READ_AGAIN);
            }
            let is_closing = self.inner().disks.iter().any(|d| d.under.is_some() || d.leaving.is_some());
            // Also while a writing out has still to be seen to, when nothing is open any more.
            let is_open = self.inner().disks.iter().any(|d| !d.open.is_empty()) || !self.inner().writers.is_empty();
            let is_writable = self.inner().disks.iter().any(Disk::can_be_written);
            tokio::select! {
                () = self.base.changed() => {
                    sleep(GATHER).await;
                    look_at = Some(Instant::now());
                }
                order = orders.recv() => {
                    let Some(order) = order else { return };
                    spawn_local(self.clone().serve(order));
                }
                () = self.moved.notified() => {}
                _ = moves.tick(), if is_closing => self.move_on(),
                _ = looks.tick(), if is_open => {
                    self.look_for_rest();
                    self.keep_written();
                }
                _ = faults.tick(), if is_writable => {
                    if self.has_fault() {
                        look_at = Some(Instant::now());
                    }
                }
                () = sleep_until(look_at.unwrap_or_else(Instant::now)), if look_at.is_some() => {}
            }
        }
    }

    async fn serve(self: Rc<Self>, order: Order) {
        let is_wanted = || order.caller.strong_count() > 0;
        let reply = match &order.wish {
            _ if !is_wanted() => return,
            Wish::Open { volume, rests } => self.open(order.uid, volume, *rests, &is_wanted).await,
            Wish::MayRest { volume, written } => self.may_rest(order.uid, volume, *written),
            Wish::Eject { attachment } => self.eject(order.uid, attachment).await,
        };
        let _ = order.tell.try_send(reply);
    }

    // ---- How things are ----

    /// Reads how things are, closes what somebody left open, and says it.
    /// Whether it could be read.
    async fn look(self: &Rc<Self>) -> bool {
        let is_known = {
            let _one = self.looking.lock().await;
            let read = async { Ok::<_, Fault>((self.base.people().await?, self.base.disks().await?)) }.await;
            let is_known = read.is_ok();
            let mut inner = self.inner_mut();
            let was_known = std::mem::replace(&mut inner.is_known, is_known);
            match read {
                Ok((people, disks)) => self.take(&mut inner, people, disks),
                Err(e) => {
                    if was_known || !std::mem::replace(&mut inner.is_told, true) {
                        log!("rouge-disks: not known how things are: {e}");
                    }
                }
            }
            is_known
        };
        if is_known {
            self.follow();
        }
        self.say();
        is_known
    }

    /// For something under way, which has to know.
    async fn look_until_known(self: &Rc<Self>) -> bool {
        for _ in 0..READS {
            if self.look().await {
                return true;
            }
            sleep(READ_AGAIN).await;
        }
        false
    }

    fn take(&self, inner: &mut Inner, people: People, mut seen: Vec<base::Disk>) {
        // The first look after it is one of them.
        if people.is_sleeping || inner.people.is_sleeping {
            inner.woke = Some(Instant::now());
        }
        // It can go to sleep and wake between two looks.
        inner.woke = inner.woke.max(self.base.slept());
        inner.people = people;

        inner.over.retain(|seq| seen.iter().any(|d| d.seq == *seq));
        seen.retain(|d| !inner.over.contains(&d.seq));
        seen.sort_by_key(|d| d.seq);
        seen.truncate(DISKS_MAX);
        seen.iter_mut().for_each(|d| d.volumes.truncate(VOLUMES_MAX));

        for mut disk in std::mem::take(&mut inner.disks) {
            disk.is_gone = !seen.iter().any(|s| s.seq == disk.at.seq);
            if !disk.is_gone || (disk.is_done && disk.under.is_some()) {
                inner.disks.push(disk);
            } else {
                self.vanish(inner, &disk);
            }
        }
        let is_partial = |d: &base::Disk| !d.is_whole && !d.is_of_last;
        inner.partial.retain(|seq, _| seen.iter().any(|d| d.seq == *seq && is_partial(d)));
        inner.is_held_back = false;
        for mut at in seen {
            if is_partial(&at) {
                inner.partial.entry(at.seq).or_insert_with(Instant::now);
            }
            let is_early = inner.is_early(&at);
            inner.is_held_back |= is_early && is_partial(&at);
            if let Some(disk) = inner.disks.iter_mut().find(|d| d.at.seq == at.seq) {
                // A disk that is pulled out loses its partitions first. It keeps them here for
                // as long as that can take, with their names, open or not.
                let is_missing = |v: &&base::Volume| (v.place != 0 || disk.is_open(0)) && at.volumes.iter().all(|w| w.place != v.place);
                let mut missing: Vec<base::Volume> = disk.at.volumes.iter().filter(is_missing).cloned().collect();
                // A closing finds out by itself what became of what was open.
                let is_closing = |place, person: &str| disk.under.is_some() || disk.resting.as_ref().is_some_and(|r| r.whose.0 == place && r.whose.1 == person);
                missing.iter_mut().for_each(|v| v.mounts.retain(|m| !is_closing(v.place, &m.person)));
                disk.missing = if missing.is_empty() { None } else { disk.missing.or_else(|| Some(Instant::now())) };
                if disk.missing.is_some_and(|since| since.elapsed() < GOES) {
                    inner.is_held_back = true;
                    // With no partition left, the disk itself is in their place.
                    at.volumes.retain(|v| v.place != 0);
                    at.volumes.extend(missing);
                    at.volumes.sort_by_key(|v| v.place);
                }
                if is_partial(&at) {
                    // A name that is not there is not known again, or not any more.
                    for v in at.volumes.iter_mut().filter(|v| v.name.is_none()) {
                        v.name = disk.at.volumes.iter().find(|w| w.place == v.place).and_then(|w| w.name.clone());
                    }
                }
                if is_early && disk.open.is_empty() {
                    // It stays as it was, but for what would go off with it.
                    disk.at.switch = at.switch;
                } else {
                    disk.at = at;
                }
                continue;
            }
            if is_early {
                continue;
            }
            // The process before this one may have opened it for writing, and it has
            // stopped since.
            let is_only_read = |v: &base::Volume| v.mounts.iter().any(|m| m.is_read_only) && v.read_only() != Some(ReadOnly::FileSystem);
            let account = inner.records.get(at.seq);
            let is_known_so = inner.records.has(at.seq) && (account.is_written() || account == Account::Read);
            if at.volumes.iter().any(is_only_read) && !is_known_so {
                inner.records.is_lost(at.seq);
            }
            // It has a name by which udisks is opening something, and that can be this one. It
            // may have lost something before this look, so what counts is what it had when it
            // came: nothing. (A reader goes on counting with its next card. If it had counted
            // something by then, an eject says `failed` once too often.)
            if inner.opens.contains_key(&at.device) {
                let first = match self.base.errors(&at) {
                    Count::Errors(..) => Count::Errors(0, 0),
                    other => other,
                };
                inner.records.opens(at.seq, at.volumes.iter().any(base::Volume::can_be_written), first);
            }
            inner.locks.retain(|_, lock| lock.strong_count() > 0);
            let lock = inner.locks.get(&at.device).and_then(Weak::upgrade).unwrap_or_default();
            inner.locks.insert(at.device.clone(), Rc::downgrade(&lock));
            inner.disks.push(Disk {
                attachment: format!("{}-{}", self.boot, at.seq),
                at,
                users: Vec::new(),
                open: BTreeMap::new(),
                opening: None,
                failed: BTreeSet::new(),
                missing: None,
                since: Instant::now(),
                under: None,
                leaving: None,
                is_done: false,
                taking_out: None,
                is_gone: false,
                moves: None,
                still: None,
                is_only_counted: false,
                resting: None,
                quietly: None,
                is_hibernated: false,
                rested: BTreeMap::new(),
                is_seen_off: false,
                turn: Turn { lock, entry: Rc::default() },
            });
        }
        inner.disks.sort_by_key(|d| d.at.seq);
        let Inner { disks, people, .. } = &mut *inner;
        disks.iter_mut().for_each(|d| d.rested.retain(|(_, person), _| people.signed_in.iter().any(|p| p.name == *person)));
        for i in 0..inner.disks.len() {
            self.notice(inner, i);
        }
    }

    /// Which volumes of a disk are open. What is mounted says it, and nothing
    /// else, so a process that starts finds what the one before left.
    fn notice(&self, inner: &mut Inner, i: usize) {
        let is_shutting_down = inner.people.is_shutting_down;
        let Inner { disks, number, records, writers, .. } = inner;
        let mut next = || {
            *number += 1;
            *number
        };
        let disk = &mut disks[i];
        let of = |v: &base::Volume| v.mounts.iter().map(|m| ((v.place, m.person.clone()), m.clone(), v.read_only().is_none())).collect::<Vec<_>>();
        let mounts: Vec<(Whose, Mount, bool)> = disk.at.volumes.iter().flat_map(of).collect();
        disk.open.retain(|whose, open| mounts.iter().any(|(w, m, _)| w == whose && m.folder == open.folder));
        let mut has_stopped = false;
        for (whose, mount, is_kind_written) in mounts {
            // Whoever has opened it: this kind is opened for writing, and nobody can write to it
            // any more. (NTFS can be opened to be read alone.)
            has_stopped |= mount.is_read_only && is_kind_written;
            if disk.opening.as_ref() == Some(&whose) {
                continue; // `open` has not looked at it yet, and may close it before it does
            }
            if let Some(open) = disk.open.get_mut(&whose) {
                has_stopped |= mount.is_read_only && !open.is_read_only;
                open.is_read_only = mount.is_read_only;
                open.was_writable |= !mount.is_read_only;
                continue;
            }
            let before = disk.rested.remove(&whose).filter(|r| r.since.elapsed() < AGAIN);
            disk.has_user(&mount.person);
            disk.is_done = false;
            // A writing out that ended when it was closed does not keep a new one waiting.
            writers.retain(|key, writer| *key != (disk.at.seq, whose.0) || !*writer.done.borrow());
            // Somebody else may have seen it so.
            let was_writable = disk.open.iter().any(|((place, _), o)| *place == whose.0 && o.was_writable);
            disk.open.insert(whose, Open {
                number: next(),
                folder: mount.folder,
                is_view: mount.is_view,
                is_read_only: mount.is_read_only,
                was_writable: !mount.is_read_only || is_kind_written || was_writable,
                rests: false,
                quiet: before.map_or(QUIET, |r| (r.quiet * 2).min(LONGEST)),
                moved: None,
                soon: None,
                rest_at: Instant::now(),
                given_up: 0,
            });
        }
        // The system stops the writing to a volume that it can no longer trust, also
        // when the disk has counted nothing. Or it was opened, or made one for
        // writing, by nobody knows whom.
        let is_unknown = match records.has(disk.at.seq) {
            true => records.get(disk.at.seq).is_even() && disk.was_writable(),
            false => !disk.open.is_empty(),
        };
        if has_stopped || is_unknown {
            disk.is_only_counted = false;
            records.is_lost(disk.at.seq);
        }
        if !is_shutting_down {
            disk.leaving = None;
        } else {
            // What is closed now is closed for that.
            disk.rested.clear();
            disk.open.values_mut().for_each(|o| o.soon = None);
            if disk.is_in_use() && disk.leaving.is_none() {
                disk.leaving = Some((Closing { eject: next(), asked_by: AskedBy::Shutdown, asked_by_other: None, written: 0, step: None }, self.base.written(&disk.at)));
            }
        }
        disk.settle();
    }

    /// A disk is not there any more.
    fn vanish(&self, inner: &mut Inner, disk: &Disk) {
        if disk.is_done {
            return;
        }
        let during_sleep = inner.woke.is_some_and(|woke| woke.elapsed() < WAKING);
        let under = disk.under.as_ref();
        let was_open = disk.is_in_use() || under.is_some_and(|u| u.had_open);
        // By an eject, or for a rest.
        let was_closing = match under {
            Some(under) => under.had_writable || disk.is_in_use_to_write(),
            None => disk.resting.as_ref().is_some_and(|r| r.was_writable),
        };
        // Closed is not written: only an eject or a rest that ended well says that.
        let is_written = inner.records.get(disk.at.seq).is_written();
        let was_writing = match was_closing {
            true => Writing::Yes,
            false if is_written => Writing::No,
            false => Writing::NotKnown,
        };
        inner.has_left_views |= disk.open.values().any(|o| o.is_view);
        let number = inner.next();
        for file in inner.files.values_mut() {
            file.vanished(&disk.attachment, |d| view::gone(d, number, was_open, was_writing, during_sleep));
        }
    }

    /// Until none is left. It can take a moment until everything of such a disk has gone, and
    /// somebody can hold a view of a card that is not in its reader any more.
    async fn clear(self: Rc<Self>) {
        for wait in CLEARING.into_iter().chain(std::iter::repeat(CLEARING[CLEARING.len() - 1])) {
            sleep(wait).await;
            let listed = self.inner().disks.iter().map(|d| d.at.seq).collect();
            if self.base.clear(&listed).await {
                return;
            }
        }
    }

    /// It is not there any more, or switched off. The list can have it for a moment still.
    fn goes(&self, inner: &mut Inner, i: usize) {
        let disk = inner.disks.remove(i);
        inner.over.insert(disk.at.seq);
        self.vanish(inner, &disk);
    }

    /// Whoever has signed out leaves their volumes open, with what was not
    /// written yet, and nobody else could close them.
    fn follow(self: &Rc<Self>) {
        let (left, left_by_some): (Vec<String>, Vec<Turn>) = {
            let inner = self.inner();
            let free = || inner.disks.iter().filter(|d| !inner.people.is_shutting_down && d.under.is_none() && d.opening.is_none());
            let left = free().filter(|d| inner.is_left(d)).map(|d| d.attachment.clone());
            let left_by_some = free().filter(|d| !d.is_seen_off && inner.left_open(d, &BTreeSet::new()).is_some()).map(|d| d.turn.clone());
            (left.collect(), left_by_some.collect())
        };
        for attachment in left {
            if let Some((eject, end)) = self.begin(&attachment, AskedBy::SignOut, None) {
                spawn_local(self.clone().close(attachment, eject, AskedBy::SignOut, end));
            }
        }
        for turn in left_by_some {
            self.inner_mut().disks.iter_mut().filter(|d| d.turn.is(&turn)).for_each(|d| d.is_seen_off = true);
            spawn_local(self.clone().see_off(turn));
        }
    }

    /// Keeps what is known of the disks for a process after this one.
    fn keep(&self) {
        let mut inner = self.inner_mut();
        let Inner { records, remembered, .. } = &mut *inner;
        if remembered.as_ref() != Some(records) {
            self.base.remember(records);
            *remembered = Some(records.clone());
        }
    }

    /// Writes each person's file, if it has something new to say.
    fn say(&self) {
        self.moved.notify_one();
        self.keep();
        let mut inner = self.inner_mut();
        let Inner { is_known, number, people, disks, files, records, .. } = &mut *inner;
        files.retain(|uid, file| {
            let is_here = people.signed_in.iter().any(|p| p.uid == *uid);
            if (!is_here || !*is_known) && std::mem::take(&mut file.is_written) {
                self.base.say(*uid, None);
            }
            is_here
        });
        if !*is_known {
            return;
        }
        for disk in disks.iter_mut() {
            let now = disk.safety(people, records);
            if disk.taking_out.is_none_or(|said| said.now != now) {
                *number += 1;
                disk.taking_out = Some(TakingOut { now, since: *number, why: None });
            }
            let why = disk.why().filter(|_| now == Safety::NotSafe);
            disk.taking_out.iter_mut().for_each(|t| t.why = why);
        }
        for me in &people.signed_in {
            let file = files.entry(me.uid).or_default();
            if file.show(me, people, disks) {
                *number += 1;
                file.state.written = *number;
                file.is_written = true;
                self.base.say(me.uid, Some(&file.state));
            }
        }
    }

    /// Renews how much was written.
    fn move_on(&self) {
        for disk in &mut self.inner_mut().disks {
            let Some(now) = self.base.written(&disk.at) else { continue };
            if let Some(under) = &mut disk.under {
                under.written = now.saturating_sub(*under.began.get_or_insert(now));
            }
            if let Some((closing, began)) = &mut disk.leaving {
                closing.written = now.saturating_sub(*began.get_or_insert(now));
            }
        }
        self.say();
    }

    /// Whether the system has stopped the writing to a volume.
    fn has_fault(&self) -> bool {
        let inner = self.inner();
        let mut open = inner.disks.iter().flat_map(|d| d.open.values());
        open.any(|o| !o.is_read_only && self.base.is_read_only(&o.folder) == Some(true))
    }

    // ---- Open ----

    fn may_open(&self, uid: u32, volume: &str) -> Result<Way, Reply> {
        let inner = self.inner();
        let refused = |why| Err(Reply::Refused(why));
        if !inner.is_known {
            return Err(Reply::Unavailable(Unavailable::NotRunning));
        }
        let people = &inner.people;
        let Some(me) = people.signed_in.iter().find(|p| p.uid == uid) else { return refused(Refused::Behind) };
        let found = inner.find(volume).map(|(d, place)| (d, (place, me.name.clone())));
        if let Some((disk, whose)) = &found
            && disk.closing(people).is_none()
            && inner.opens.get(&disk.at.device).is_none_or(|o| o.taken_back.as_ref() != Some(&(disk.at.seq, whose.clone())))
            && let Some(reply) = disk.opened(whose)
        {
            let is_tried = disk.resting.as_ref().is_some_and(|r| r.whose == *whose);
            return Ok(if is_tried { Way::Wait(disk.turn.clone()) } else { Way::Is(whose.clone(), reply) });
        }
        // Before anything that would tell whether there is such a disk.
        if people.at_screen != Some(uid) {
            return refused(Refused::Behind);
        }
        let Some((disk, whose)) = found.filter(|(d, _)| d.is_listed()) else { return refused(Refused::Gone) };
        if disk.under.is_some() || people.is_shutting_down {
            return refused(Refused::Closing);
        }
        if people.is_locked {
            return refused(Refused::Locked);
        }
        let volume = disk.at.volumes.iter().find(|v| v.place == whose.0);
        // Nothing is asked for it. The file says who has it.
        if volume.is_some_and(|v| !v.can_be_shared() && v.mounts.iter().any(|m| m.person != whose.1)) {
            return Err(Reply::NotOpened);
        }
        match volume.map(|v| v.content) {
            Some(Content::Files) => Ok(Way::Go(disk.attachment.clone(), whose)),
            Some(Content::Encrypted) => refused(Refused::Encrypted),
            Some(Content::Unreadable) => refused(Refused::NotReadable),
            None => refused(Refused::Gone),
        }
    }

    /// `is_wanted`: somebody still waits for it.
    async fn open(self: &Rc<Self>, uid: u32, volume: &str, rests: bool, is_wanted: &dyn Fn() -> bool) -> Reply {
        self.look().await;
        let turn = match self.may_open(uid, volume) {
            Ok(Way::Is(whose, reply)) => return self.used(volume, &whose, rests, reply),
            Ok(Way::Wait(turn)) => turn,
            Ok(Way::Go(attachment, ..)) => self.inner().disk(&attachment).map(|d| d.turn.clone()).unwrap_or_default(),
            Err(reply) => return reply,
        };
        let _turn = turn.lock.lock().await;
        // It may have been a while.
        if !is_wanted() {
            return Reply::NotKnown;
        }
        self.look().await;
        let (attachment, whose) = match self.may_open(uid, volume) {
            Ok(Way::Is(whose, reply)) => return self.used(volume, &whose, rests, reply),
            // (Not while this has the turn.)
            Ok(Way::Wait(_)) => return Reply::NotKnown,
            Ok(Way::Go(attachment, whose)) => (attachment, whose),
            Err(reply) => return reply,
        };
        let (at, of, before, view) = {
            let mut inner = self.inner_mut();
            let Some(i) = inner.of_turn(&turn) else { return Reply::Refused(Refused::Gone) };
            let number = inner.next();
            let Inner { disks, records, opens, .. } = &mut *inner;
            let disk = &mut disks[i];
            let Some(of) = disk.at.volumes.iter().find(|v| v.place == whose.0).cloned() else { return Reply::Refused(Refused::Gone) };
            disk.has_user(&whose.1);
            disk.opening = Some(whose.clone());
            disk.is_done = false;
            disk.failed.remove(&whose);
            // udisks opens no volume that is open already, whoever has it.
            let view = of.mounts.iter().any(|m| m.person != whose.1).then_some(number);
            // Until that has ended, no eject may say that everything is written, and no process
            // after this one.
            let before = records.opens(disk.at.seq, of.can_be_written(), self.base.errors(&disk.at));
            if before.is_even() && of.can_be_written() {
                (disk.since, disk.is_only_counted) = (Instant::now(), false);
            }
            opens.insert(disk.at.device.clone(), Opening::default());
            (disk.at.clone(), of, before, view)
        };
        // That is kept before anything is asked of udisks.
        self.say();

        let end = self.open_it(&attachment, &at, &of, &turn, &whose.1, view).await;

        let is_known = self.look_until_known().await;
        let reply = {
            let mut inner = self.inner_mut();
            let i = inner.of_turn(&turn);
            if let Some(i) = i {
                let disk = &mut inner.disks[i];
                disk.opening = None;
                if end.is_err() {
                    disk.failed.insert(whose.clone());
                }
                if is_known {
                    self.notice(&mut inner, i);
                    // The system may have stopped the writing already.
                    if let (Ok(is_for_writing), Some(open)) = (&end, inner.disks[i].open.get_mut(&whose)) {
                        open.was_writable |= is_for_writing;
                        open.rests = rests;
                    }
                    // What was written for the opening is over, as a rule: a question
                    // from here on has a look before it.
                    let Inner { disks, records, .. } = &mut *inner;
                    disks[i].look_at_count(&self.base, records);
                }
            }
            inner.opened((at.seq, before), i, is_known, &of, &whose, &end);
            inner.opens.remove(&at.device);
            match (end, i.map(|i| inner.disks[i].opened(&whose))) {
                (_, None) => Reply::Refused(Refused::Gone),
                _ if !is_known => Reply::NotKnown,
                (Ok(_), Some(Some(reply))) => reply,
                (Err(NotOpen { is_gone: true, .. }), _) => Reply::Refused(Refused::Gone),
                _ => Reply::NotOpened,
            }
        };
        self.follow();
        self.say();
        reply
    }

    /// Whether it was opened for writing. `view`: somebody else has it open, and the folder's
    /// name ends with this number.
    async fn open_it(self: &Rc<Self>, attachment: &str, disk: &base::Disk, volume: &base::Volume, turn: &Turn, person: &str, view: Option<u64>) -> Result<bool, NotOpen> {
        // The number that is new each time comes after it.
        let start = format!("/run/media/{person}/{attachment}-p{}-", volume.place);

        let failed = |why: String| {
            log!("rouge-disks: {attachment}: {why}");
            NotOpen { is_gone: false, was_open: false }
        };
        let gone = || NotOpen { is_gone: true, was_open: false };
        let held = self.base.hold(disk).await.ok_or_else(gone)?;
        let (mut before, mut sleep) = (0, None);
        if view.is_none() {
            before = self.base.last_event().ok_or_else(|| failed("the kernel's last event cannot be read".into()))?;
            self.base.look_again(volume).await.map_err(|e| failed(format!("not looked at: {e}")))?;
            if volume.is_ntfs() {
                sleep = Some(self.base.sleep(disk).await);
            }
        }
        // A card can be changed while its reader is held.
        let is_there = || self.base.is_there(disk, &held) && self.inner().of_turn(turn).is_some();
        if !is_there() {
            return Err(gone());
        }
        if let Some(sleep) = sleep {
            self.inner_mut().disks.iter_mut().filter(|d| d.turn.is(turn)).for_each(|d| d.is_hibernated = sleep == Sleep::Yes);
        }
        // Opening it for writing can write to it already. If it cannot be told, nothing is.
        let is_awake = sleep.is_none_or(|s| s == Sleep::No);
        let (mut folder, mut is_for_writing) = match view {
            None => (self.base.open(volume, person, !is_awake).await, is_awake && volume.can_be_written()),
            // As it is for whoever has it open.
            Some(number) => (self.base.view(disk, volume, person, number).await, volume.mounts.iter().all(|m| !m.is_read_only)),
        };
        // One that another computer did not close properly.
        if view.is_none() && matches!(folder, Err(Fault::Refused(_))) && volume.is_ntfs() && is_awake && is_there() {
            (folder, is_for_writing) = (self.base.open(volume, person, true).await, false);
        }
        let folder_of_view = view.map(|number| format!("{start}{}", end_of_view(number)));
        let end = match &folder {
            _ if !is_there() => Err(gone()),
            Err(e) => Err(failed(format!("not opened: {e}"))),
            Ok(folder) => {
                // Every folder before this one has a lower number.
                let number = folder.strip_prefix(&start).and_then(|n| n.parse::<u64>().ok());
                let is_new = match &folder_of_view {
                    None => number.is_some_and(|n| n > before && self.base.last_event().is_some_and(|last| n <= last)),
                    Some(new) => folder == new,
                };
                if is_new { Ok(is_for_writing) } else { Err(failed("its folder is not a new one".into())) }
            }
        };
        // Without an answer, it may be open too, but it will not be later. The bus says that there
        // is none once it has not found udisks, or once udisks has ended with all its threads. One
        // of those is in the kernel for the opening, and no other program is (disks-rights.bst).
        let was_open = matches!(folder, Ok(_) | Err(Fault::Lost(_)));
        if end.is_err() && was_open {
            self.take_back(attachment, disk, volume, turn, person, folder_of_view.as_deref()).await;
        }
        end.map_err(|e| NotOpen { was_open, ..e })
    }

    /// Closes what an opening has opened that failed. Another card can be in the reader by now,
    /// or a look has missed the disk, and udisks opens and closes what has the name. Nothing else
    /// of that name is opened or closed meanwhile: this has its turn. But somebody can have been
    /// given what is open there by now, and then it stays.
    async fn take_back(self: &Rc<Self>, attachment: &str, disk: &base::Disk, volume: &base::Volume, turn: &Turn, person: &str, view: Option<&str>) {
        let whose = (volume.place, person.to_owned());
        let now = self.base.seq(&disk.device);
        let its = now.map(|seq| (seq, whose.clone()));
        if its.as_ref().is_some_and(|its| self.inner().opens.get(&disk.device).is_some_and(|o| o.given.contains(its))) {
            return;
        }
        let is_other = |d: &&mut Disk| Some(d.at.seq) == now && !d.turn.is(turn);
        let attachment = {
            let mut inner = self.inner_mut();
            // (Its own disk is under way still, and `opened` decides on it.)
            if let Some(seq) = now.filter(|seq| *seq != disk.seq) {
                inner.records.is_lost(seq);
            }
            // Nor is it given to anybody from now on.
            inner.opens.entry(disk.device.clone()).or_default().taken_back = its;
            let other = inner.disks.iter_mut().find(is_other);
            other.map_or_else(|| attachment.to_owned(), |d| {
                d.failed.insert(whose.clone());
                d.attachment.clone()
            })
        };
        self.say();
        if let Some(seq) = now {
            // (If it does not end, the closing below finds the volume busy.)
            let writers = self.stop_writing(|of, place| of == seq && place == volume.place);
            self.have_ended(disk, writers, STUCK).await;
        }
        let is_it = |base: &B| base.seq(&disk.device) == now;
        self.close_one(&attachment, volume, person, view, Instant::now(), &is_it).await;
        self.look().await;
        self.inner_mut().disks.iter_mut().filter(is_other).filter(|d| !d.open.contains_key(&whose)).for_each(|d| {
            d.failed.remove(&whose);
        });
    }

    // ---- Written out ----

    /// While a volume is open for writing, what is written to it is written out every few
    /// seconds: a disk that is pulled out while something holds it loses a few seconds' work,
    /// and not up to a minute's. Of what is written nothing shows from outside before the
    /// kernel writes it by itself, so this does not wait for a sign. With nothing written it
    /// writes nothing.
    fn keep_written(self: &Rc<Self>) {
        let mut new = Vec::new();
        {
            let mut inner = self.inner_mut();
            let Inner { disks, writers, people, .. } = &mut *inner;
            let is_written_to = |d: &Disk, v: &base::Volume| v.is_kept_written() && d.open.iter().any(|((place, _), o)| *place == v.place && !o.is_read_only);
            let of = |d: &Disk| d.at.volumes.iter().filter(|v| is_written_to(d, v)).map(|v| (d.at.seq, v.place)).collect::<Vec<_>>();
            let wanted: BTreeSet<(u64, u32)> = disks.iter().filter(|_| !people.is_shutting_down).flat_map(of).collect();
            writers.retain(|key, writer| {
                let is_wanted = wanted.contains(key);
                if !is_wanted {
                    writer.stop = None;
                }
                !*writer.done.borrow() || (is_wanted && writer.ended.is_some_and(|at| at.elapsed() < WRITE_AGAIN))
            });
            // Not while the volume is being opened or closed: a closing has ended it, and
            // finds no new one.
            let is_free = |(seq, place): (u64, u32)| disks.iter().any(|d| d.at.seq == seq && d.can_keep_written(place));
            for key in wanted {
                // One that has ended takes no place while it waits to be begun again.
                let running = writers.values().filter(|w| !*w.done.borrow()).count();
                if running >= WRITERS || writers.contains_key(&key) || !is_free(key) {
                    continue;
                }
                let ((stop, stopped), (tell, done)) = (oneshot::channel(), watch::channel(false));
                writers.insert(key, Writer { stop: Some(stop), done, ended: None });
                new.push((key, stopped, tell));
            }
        }
        for ((seq, place), stopped, tell) in new {
            let this = self.clone();
            spawn_local(async move {
                // Kept before the program is told to begin, for a process after this one.
                let round = |is_under_way| {
                    this.inner_mut().records.writes(seq, place, is_under_way);
                    this.keep();
                };
                let end = this.base.keep_written(seq, place, stopped, &round).await;
                {
                    let mut inner = this.inner_mut();
                    let Inner { disks, records, writers, .. } = &mut *inner;
                    if let Some(writer) = writers.get_mut(&(seq, place)) {
                        writer.ended = writer.stop.is_some().then(Instant::now);
                    }
                    records.writes(seq, place, false);
                    // The kernel says once that it could not write something, and this can be
                    // when it did.
                    match end {
                        Err(Fault::Lost(why)) => {
                            log!("rouge-disks: disk {seq}, partition {place}: not written out: {why}");
                            records.is_lost(seq);
                            disks.iter_mut().filter(|d| d.at.seq == seq).for_each(|d| d.is_only_counted = false);
                        }
                        Err(why) => log!("rouge-disks: disk {seq}, partition {place}: not kept written: {why}"),
                        Ok(()) => {}
                    }
                }
                this.say();
                tell.send_replace(true);
            });
        }
    }

    /// Tells the writing out of these volumes to end, all at once. What has not ended yet, and
    /// for which volume. It stays on the books until it has.
    fn stop_writing(&self, of: impl Fn(u64, u32) -> bool) -> Vec<(u32, watch::Receiver<bool>)> {
        let mut inner = self.inner_mut();
        let found = inner.writers.iter_mut().filter(|((seq, place), _)| of(*seq, *place));
        found
            .map(|((_, place), writer)| {
                writer.stop = None;
                (*place, writer.done.clone())
            })
            .filter(|(_, done)| !*done.borrow())
            .collect()
    }

    /// Whether something of the writing out of this disk has not ended.
    fn is_being_written(inner: &Inner, seq: u64) -> bool {
        inner.writers.iter().any(|((of, _), w)| *of == seq && !*w.done.borrow())
    }

    /// Waits for those to end. False: one has not, and nothing has moved on its volume for
    /// `patience`.
    async fn have_ended(&self, at: &base::Disk, writers: Vec<(u32, watch::Receiver<bool>)>, patience: Duration) -> bool {
        for (place, mut done) in writers {
            let moved = || at.volumes.iter().find(|v| v.place == place).and_then(|v| self.base.moved(v));
            let (mut last, mut since) = (moved(), Instant::now());
            while timeout(patience.min(READ_AGAIN), done.wait_for(|is_done| *is_done)).await.is_err() {
                let now = moved();
                if now != last {
                    (last, since) = (now, Instant::now());
                }
                if since.elapsed() >= patience {
                    return false;
                }
            }
        }
        true
    }

    // ---- Rest ----

    /// Another Open of what is open: it is used again.
    fn used(&self, volume: &str, whose: &Whose, rests: bool, reply: Reply) -> Reply {
        {
            let mut inner = self.inner_mut();
            let Inner { disks, opens, .. } = &mut *inner;
            let found = disks.iter_mut().find(|d| d.place(volume).is_some()).and_then(|d| Some((&d.at, d.open.get_mut(whose)?)));
            if let Some((at, open)) = found {
                open.rests &= rests;
                opens.get_mut(&at.device).into_iter().for_each(|o| {
                    o.given.insert((at.seq, whose.clone()));
                });
                if open.soon.take().is_some() {
                    (open.rest_at, open.given_up) = (Instant::now() + open.quiet, 0);
                }
            }
        }
        self.say();
        reply
    }

    /// Once a second while something is open: what has moved, and what may rest.
    fn look_for_rest(self: &Rc<Self>) {
        let mut soon = Vec::new();
        {
            let mut inner = self.inner_mut();
            let Inner { disks, number, people, records, is_known, .. } = &mut *inner;
            for disk in disks.iter_mut().filter(|d| !d.open.is_empty()) {
                disk.look(self.base.written(&disk.at));
                disk.look_at_count(&self.base, records);
                let moved = |place| disk.at.volumes.iter().find(|v| v.place == place).and_then(|v| self.base.moved(v));
                disk.open.iter_mut().for_each(|((place, _), open)| open.look(moved(*place)));
                if !*is_known || people.is_shutting_down || people.is_sleeping || disk.under.is_some() || disk.opening.is_some() || disk.resting.is_some() {
                    continue;
                }
                let is_due = |whose: &Whose, open: &Open| open.rests && open.soon.is_none() && open.is_quiet(moved(whose.0)) && open.rest_at <= Instant::now() && !disk.failed.contains(whose);
                for (whose, open) in disk.open.iter_mut().filter(|(whose, open)| is_due(whose, open)) {
                    *number += 1;
                    open.soon = Some(Soon { number: *number, is_told: false });
                    soon.push((disk.turn.clone(), whose.clone(), *number));
                }
            }
        }
        self.say();
        for (turn, whose, number) in soon {
            spawn_local(self.clone().put_to_rest(turn, whose, number));
        }
    }

    /// Closes what one person has open, if that person's desktop has said by then that it may
    /// be.
    async fn put_to_rest(self: Rc<Self>, turn: Turn, whose: Whose, number: u64) {
        sleep(SOON).await;
        let _turn = turn.lock.lock().await;
        self.close_quietly(&turn, &whose, Some(number)).await;
    }

    /// Closes what those who have signed out have left open, for as long as somebody else has
    /// something of the disk open still. When nobody has, `follow` closes the disk.
    async fn see_off(self: Rc<Self>, turn: Turn) {
        loop {
            {
                let _turn = turn.lock.lock().await;
                let mut tried = BTreeSet::new();
                let left = |tried: &BTreeSet<Whose>| {
                    let inner = self.inner();
                    inner.of_turn(&turn).and_then(|i| inner.left_open(&inner.disks[i], tried))
                };
                while let Some(whose) = left(&tried) {
                    self.close_quietly(&turn, &whose, None).await;
                    tried.insert(whose);
                }
                if tried.is_empty() {
                    self.inner_mut().disks.iter_mut().filter(|d| d.turn.is(&turn)).for_each(|d| d.is_seen_off = false);
                    return;
                }
            }
            sleep(LEFT_AGAIN).await;
        }
    }

    /// Closes what one person has open, if nothing holds it. It is asked once, and nobody
    /// hears of it. `rest`: the number of its `soon`. None: that person has signed out.
    async fn close_quietly(self: &Rc<Self>, turn: &Turn, whose: &Whose, rest: Option<u64>) {
        let is_this = |o: &Open| rest.is_none_or(|number| o.soon.as_ref().is_some_and(|s| s.number == number));
        let is_told = |o: &Open| rest.is_none() || o.soon.as_ref().is_some_and(|s| s.is_told);
        let at = {
            let inner = self.inner();
            let is_told = |d: &&Disk| d.open.get(whose).is_some_and(|o| is_this(o) && is_told(o));
            inner.of_turn(turn).map(|i| &inner.disks[i]).filter(is_told).map(|d| d.at.clone())
        };
        let held = match &at {
            Some(at) => self.base.hold(at).await,
            None => None,
        };
        // The writing out of it ends first, and only then is the last look taken. It is not
        // waited for long: nothing is urgent here, and an eject waits for the turn.
        let mut has_ended = false;
        if let Some(at) = &at {
            self.inner_mut().disks.iter_mut().filter(|d| d.turn.is(turn)).for_each(|d| d.quietly = Some(whose.0));
            let writers = self.stop_writing(|seq, place| seq == at.seq && place == whose.0);
            has_ended = self.have_ended(at, writers, LET_GO).await;
        }
        let (at, held, volume, view, is_first) = {
            let mut inner = self.inner_mut();
            let Some(i) = inner.of_turn(turn) else { return };
            let is_here = inner.is_here(&whose.1);
            let Inner { disks, records, people, is_known, .. } = &mut *inner;
            let disk = &mut disks[i];
            disk.quietly = None;
            let volume = disk.at.volumes.iter().find(|v| v.place == whose.0).cloned();
            // Or it was given up already. An Open, an eject and a shut-down do that too.
            let Some(open) = disk.open.get_mut(whose).filter(|o| is_this(o)) else { return };
            // Right before the closing, with nothing to wait for in between. Nor did anything
            // move since the last look: it can be between two files.
            let is_free = |v: &base::Volume| match rest {
                _ if !*is_known || !has_ended => false,
                Some(_) => !people.is_sleeping && open.is_quiet(self.base.moved(v)),
                None => !people.is_shutting_down && !is_here,
            };
            let held = held.filter(|held| self.base.is_there(&disk.at, held));
            let (Some(at), Some(held), Some(volume)) = (at, held, volume.filter(is_free)) else {
                open.give_up();
                drop(inner);
                return self.say();
            };
            disk.resting = Some(Resting { whose: whose.clone(), was_writable: open.was_writable });
            // The first file that has it closed says why, and it can come before the
            // answer to the closing does. (An eject that waits takes it away.)
            if rest.is_some() {
                disk.rested.insert(whose.clone(), Rested { since: Instant::now(), quiet: open.quiet });
            }
            (at, held, volume, open.view(), records.closes(disk.at.seq))
        };
        self.say();
        let closed = self.base.close(&volume, view.as_deref()).await;
        let is_known = match &closed {
            Err(Fault::Busy) => true,
            Err(Fault::Lost(_)) => self.look_until_closed(turn, whose).await,
            _ => self.look_until_known().await,
        };
        // An eject that waits for this does the last of it by itself. When the computer is
        // switched off, the system does.
        let is_last = {
            let inner = self.inner();
            let is_to_end = |d: &Disk| d.open.is_empty() && d.under.is_none() && !inner.people.is_shutting_down;
            inner.of_turn(turn).is_some_and(|i| is_to_end(&inner.disks[i]))
        };
        // Nothing of the disk is written out any more, also of what is not listed as open.
        let is_last = is_last && {
            let writers = self.stop_writing(|seq, _| seq == at.seq);
            self.have_ended(&at, writers, LET_GO).await
        };
        let end = if is_known && is_last {
            let last = self.write_out(&at, &held).await;
            self.end(turn, at.seq, last, None)
        } else {
            Ok(())
        };
        let mut inner = self.inner_mut();
        match inner.of_turn(turn) {
            None => {}
            Some(i) if matches!(end, Err(NotWritten::Gone)) => self.goes(&mut inner, i),
            Some(i) => {
                let Inner { disks, records, .. } = &mut *inner;
                let disk = &mut disks[i];
                disk.resting = None;
                let is_as_before = match disk.open.get_mut(whose) {
                    Some(open) => {
                        open.give_up();
                        disk.rested.remove(whose);
                        // It was never away. (Without an answer, it may still go.)
                        is_known && matches!(closed, Err(Fault::Busy | Fault::Refused(_)))
                    }
                    // Another one is open still, and nothing can have been lost.
                    None => !disk.open.is_empty() && records.get(at.seq).is_written(),
                };
                if is_first && is_as_before && disk.under.is_none() {
                    records.is_as_before(at.seq);
                }
                disk.rested.get_mut(whose).into_iter().for_each(|r| r.since = Instant::now());
                disk.settle();
            }
        }
        drop(inner);
        self.follow();
        self.say();
    }

    /// After a closing whose answer was lost. Neither the call nor what udisks does for it
    /// has a limit in time. So udisks has ended, and the kernel may be at it still. Whether
    /// it is known how it ended. An eject that waits asks once more by itself, and so does
    /// the system when the computer is switched off.
    async fn look_until_closed(self: &Rc<Self>, turn: &Turn, whose: &Whose) -> bool {
        let mut is_known = false;
        for _ in 0..READS {
            is_known = self.look().await;
            let is_waited_for = {
                let inner = self.inner();
                let is_open = |d: &Disk| d.open.contains_key(whose) && d.under.is_none() && !inner.people.is_shutting_down;
                inner.of_turn(turn).is_some_and(|i| is_open(&inner.disks[i]))
            };
            if is_known && !is_waited_for {
                break;
            }
            sleep(READ_AGAIN).await;
        }
        is_known
    }

    fn may_rest(&self, uid: u32, volume: &str, written: u64) -> Reply {
        let mut inner = self.inner_mut();
        if !inner.is_known {
            return Reply::Unavailable(Unavailable::NotRunning);
        }
        let Some(me) = inner.people.signed_in.iter().find(|p| p.uid == uid).map(|p| p.name.clone()) else { return Reply::Refused(Refused::Behind) };
        let found = inner.find(volume);
        let is_mine = found.is_some_and(|(d, _)| d.is_used_by(&me));
        match found.filter(|(d, _)| d.is_listed()).map(|(_, place)| (place, me)) {
            // Before anything that would tell whether there is such a disk.
            _ if inner.people.at_screen != Some(uid) && !is_mine => Reply::Refused(Refused::Behind),
            None => Reply::Refused(Refused::Gone),
            Some(whose) => {
                // Of the files that this person had to read, and none that is still to come.
                let is_theirs = inner.files.get(&uid).is_some_and(|f| written <= f.state.written);
                let open = inner.disks.iter_mut().find(|d| d.place(volume).is_some()).and_then(|d| d.open.get_mut(&whose));
                let is_soon = match open {
                    Some(Open { soon: Some(soon), .. }) => {
                        let is_this = is_theirs && soon.number < written;
                        soon.is_told |= is_this;
                        is_this
                    }
                    Some(open) => {
                        open.may_rest_again();
                        false
                    }
                    None => false,
                };
                Reply::MayRest { is_soon }
            }
        }
    }

    // ---- Eject ----

    async fn eject(self: &Rc<Self>, uid: u32, attachment: &str) -> Reply {
        self.look().await;
        let (me, under_way) = {
            let inner = self.inner();
            if !inner.is_known {
                return Reply::Unavailable(Unavailable::NotRunning);
            }
            // Before anything that would tell whether there is such a disk.
            let Some(me) = inner.people.signed_in.iter().find(|p| p.uid == uid).map(|p| p.name.clone()) else { return Reply::Refused(Refused::Behind) };
            let disk = inner.disk(attachment);
            // It closes everybody's: somebody behind does that to nobody else.
            let is_mine_alone = disk.is_some_and(|d| d.users.first() == Some(&me) && d.users.len() == 1);
            if inner.people.at_screen != Some(uid) && !is_mine_alone {
                return Reply::Refused(Refused::Behind);
            }
            let Some(disk) = disk.filter(|d| d.is_listed()) else { return Reply::Refused(Refused::Gone) };
            (me, disk.under.as_ref().map(|u| u.end.clone()))
        };
        if let Some(mut end) = under_way {
            let end = end.wait_for(Option::is_some).await.ok().and_then(|e| e.clone());
            return end.map_or(Reply::NotKnown, |e| e.reply(&me));
        }
        if self.inner().people.is_shutting_down {
            return Reply::Refused(Refused::Closing);
        }
        let Some((eject, end)) = self.begin(attachment, AskedBy::Person, Some(me.clone())) else { return Reply::Refused(Refused::Gone) };
        self.clone().close(attachment.to_owned(), eject, AskedBy::Person, end).await.reply(&me)
    }

    /// The file says it before anything is done.
    fn begin(&self, attachment: &str, asked_by: AskedBy, person: Option<String>) -> Option<(u64, watch::Sender<Option<End>>)> {
        let (tell, end) = watch::channel(None);
        let eject = {
            let mut inner = self.inner_mut();
            let eject = inner.next();
            let Inner { disks, records, .. } = &mut *inner;
            let disk = disks.iter_mut().find(|d| d.attachment == attachment)?;
            records.closes(disk.at.seq);
            disk.open.values_mut().for_each(|o| o.soon = None);
            disk.rested.clear();
            let began = self.base.written(&disk.at);
            let (had_open, had_writable) = (disk.is_in_use(), disk.is_in_use_to_write());
            disk.under = Some(Under { eject, asked_by, person, began, written: 0, had_open, had_writable, is_between_tries: false, end });
            eject
        };
        self.say();
        Some((eject, tell))
    }

    /// Closes every volume of a disk, and says how that ended.
    async fn close(self: Rc<Self>, attachment: String, eject: u64, asked_by: AskedBy, tell: watch::Sender<Option<End>>) -> End {
        let (turn, seq) = self.inner().of_eject(eject).map(|d| (d.turn.clone(), d.at.seq)).unwrap_or_default();
        let _turn = turn.lock.lock().await;
        let mut end = self.close_all(&attachment, eject, asked_by).await;
        // Nobody is disturbed by another try, and nobody else could close it.
        let is_left = || asked_by == AskedBy::SignOut && !self.inner().people.is_shutting_down && self.inner().of_eject(eject).is_some_and(|d| self.inner().is_left(d));
        let between = |is_between| {
            let mut inner = self.inner_mut();
            inner.disks.iter_mut().filter_map(|d| d.under.as_mut().filter(|u| u.eject == eject)).for_each(|u| u.is_between_tries = is_between);
        };
        while is_left() {
            between(true);
            sleep(LEFT_AGAIN).await;
            between(false);
            if is_left() {
                end = self.close_all(&attachment, eject, asked_by).await;
            }
        }
        if end.how != Ended::Done {
            log!("rouge-disks: {attachment}: not ejected: {:?}", end.how);
        }
        {
            let mut inner = self.inner_mut();
            // Switched off or taken out: it goes from the list a moment later, if it has
            // not yet.
            let is_over = end.power == Some(Power::Off) || end.how == Ended::Gone;
            if let Some(i) = inner.of_turn(&turn).filter(|i| is_over || inner.disks[*i].is_gone) {
                self.goes(&mut inner, i);
            }
            let Inner { files, people, .. } = &mut *inner;
            for (uid, file) in files {
                // (Of somebody who has just gone, the file goes too.)
                people.signed_in.iter().filter(|p| p.uid == *uid).for_each(|p| file.ejected(&p.name, &attachment, &end));
            }
            if let Some(disk) = inner.disks.iter_mut().find(|d| d.is_under(eject)) {
                disk.under = None;
                disk.settle();
            }
        }
        // Its person may have left meanwhile: then it is closed for that.
        self.follow();
        self.say();
        // What was lost is told only now, if anybody is there who can read it. A process that
        // ends before this tells it once more. With something open still, more can be lost by
        // the same account, and an eject after this one says what it finds by itself.
        let is_told = end.how == Ended::Failed && {
            let inner = self.inner();
            let is_over = |i: usize| inner.disks[i].open.is_empty() && inner.disks[i].under.is_none();
            inner.of_turn(&turn).is_some_and(is_over) && inner.files.values().any(|f| f.tells(eject))
        };
        if is_told {
            self.inner_mut().records.is_told(seq);
            self.say();
        }
        tell.send_replace(Some(end.clone()));
        end
    }

    async fn close_all(self: &Rc<Self>, attachment: &str, eject: u64, asked_by: AskedBy) -> End {
        let person = self.inner().of_eject(eject).and_then(|d| d.under.as_ref()?.person.clone());
        let not = |how| End { eject, asked_by, person: person.clone(), how, busy: Vec::new(), held_by: Vec::new(), after_sleep: false, power: None };
        let (at, open) = {
            let mut inner = self.inner_mut();
            let Inner { disks, records, .. } = &mut *inner;
            let Some(disk) = disks.iter_mut().find(|d| d.is_under(eject)) else { return not(Ended::Gone) };
            // Before its volumes are closed, which writes to it.
            disk.look_at_count(&self.base, records);
            let was_writable = disk.was_writable();
            if let Some(under) = &mut disk.under {
                under.had_open |= !disk.open.is_empty();
                under.had_writable |= was_writable;
            }
            let of = |v: &base::Volume| {
                let mut of: Vec<_> = disk.open.iter().filter(|((place, _), _)| *place == v.place).map(|((_, person), o)| (person.clone(), o.view())).collect();
                // The one that udisks made comes last: udisks knows of no other.
                of.sort_by_key(|(_, view)| view.is_none());
                (v.clone(), of)
            };
            let open: Vec<(base::Volume, Vec<_>)> = disk.at.volumes.iter().map(of).filter(|(_, of)| !of.is_empty()).collect();
            (disk.at.clone(), open)
        };
        let Some(held) = self.base.hold(&at).await.map(Rc::new) else { return not(Ended::Gone) };
        // Every writing out of the disk is told to end at once, also of what is not listed as
        // open. What is under way is let finish: a volume is not held by that.
        let writers = self.stop_writing(|seq, _| seq == at.seq);
        let began = Instant::now();
        // What one person holds does not keep the others' open.
        let close = |(volume, of): (base::Volume, Vec<(String, Option<String>)>)| {
            let (this, attachment, at, held) = (self.clone(), attachment.to_owned(), at.clone(), held.clone());
            let writer = writers.iter().filter(|(place, _)| *place == volume.place).cloned().collect();
            spawn_local(async move {
                // Each volume waits for its own alone: one that is stuck holds up no other.
                if !this.have_ended(&at, writer, STUCK).await {
                    log!("rouge-disks: {attachment}: partition {}: still being written out", volume.place);
                    return None;
                }
                let began = began.max(Instant::now());
                let mut holders = Vec::new();
                for (person, view) in of {
                    if this.close_one(&attachment, &volume, &person, view.as_deref(), began, &|base| base.is_there(&at, &held)).await {
                        holders.push((volume.place, person));
                    }
                }
                Some(holders)
            })
        };
        let closings: Vec<_> = open.into_iter().map(close).collect();
        let (mut holders, mut has_ended): (Vec<Whose>, bool) = (Vec::new(), true);
        for closing in closings {
            match closing.await {
                Ok(Some(of)) => holders.extend(of),
                _ => has_ended = false,
            }
        }
        // And those of what is not listed as open.
        has_ended = has_ended && self.have_ended(&at, writers, STUCK).await;

        // With a writing out that has not ended, the eject has not finished, whatever else is so.
        if !self.look_until_known().await || !has_ended {
            return not(Ended::Failed);
        }
        match self.inner().of_eject(eject) {
            None => return not(Ended::Gone),
            Some(disk) if !disk.open.is_empty() => {
                holders.retain(|whose| disk.open.contains_key(whose));
                let busy = disk.at.volumes.iter().filter(|v| holders.iter().any(|(place, _)| *place == v.place)).map(|v| disk.volume(v.place)).collect();
                let held_by = disk.users.iter().filter(|u| holders.iter().any(|(_, person)| person == *u)).cloned().collect();
                let how = if holders.is_empty() { Ended::Failed } else { Ended::Busy };
                return End { busy, held_by, ..not(how) };
            }
            Some(_) => {}
        }
        let turn = self.inner().of_eject(eject).map(|d| d.turn.clone()).unwrap_or_default();
        let last = self.write_out(&at, &held).await;
        let end = self.end(&turn, at.seq, last, Some(eject));
        {
            let mut inner = self.inner_mut();
            let Some(disk) = inner.disks.iter_mut().find(|d| d.is_under(eject)) else { return not(Ended::Gone) };
            disk.is_done = end.is_ok();
        }
        match end {
            Err(NotWritten::Gone) => not(Ended::Gone),
            Err(NotWritten::NotKnown { after_sleep }) => End { after_sleep, ..not(Ended::Failed) },
            // From here on it may be taken out, whatever else is said.
            Ok(()) => {
                let power = if asked_by == AskedBy::SignOut { Power::On } else { self.switch_off(attachment, held).await };
                End { power: Some(power), ..not(Ended::Done) }
            }
        }
    }

    /// Has a disk write out what it holds, once all its volumes are closed.
    async fn write_out(&self, at: &base::Disk, held: &B::Held) -> Last {
        // An answer that a volume was closed says nothing of what was written.
        // The disk has to say it, and its errors have to be the same as before.
        // The kernel takes a volume off the list before it writes the last of it,
        // and nobody waits for that any more if this service was started again.
        let mut written = Instant::now();
        // While `alone` is here, nobody else can use the disk, so nothing is written
        // to it any more.
        let alone = loop {
            match self.base.flush(at).await {
                Err(NotOut::Used) if written.elapsed() < LET_GO => sleep(TRY_AGAIN).await,
                end => break end,
            }
            if self.base.is_writing(at) {
                written = Instant::now();
            }
        };
        Last { count: self.base.errors(at), is_there: self.base.is_there(at, held), flushed: alone.map(drop) }
    }

    /// Whether everything is on a disk, and nothing uses it any more. That is said nowhere
    /// else, and only by a closing that has the turn still. `eject`: None: by a rest.
    fn end(&self, turn: &Turn, seq: u64, last: Last, eject: Option<u64>) -> Result<(), NotWritten> {
        let mut inner = self.inner_mut();
        // The kernel says that once, whoever asks.
        let has_failed = last.flushed == Err(NotOut::Failed);
        if has_failed {
            inner.records.is_lost(seq);
        }
        let i = inner.of_turn(turn).filter(|_| last.is_there).ok_or(NotWritten::Gone)?;
        // A writing out that has not ended can still have something to say.
        if Self::is_being_written(&inner, seq) {
            return Err(NotWritten::NotKnown { after_sleep: false });
        }
        let Inner { disks, records, woke, .. } = &mut *inner;
        let disk = &mut disks[i];
        let before = records.get(seq);
        disk.count(last.count, None, records);
        disk.is_only_counted &= !has_failed;
        if last.flushed.is_ok() && records.ends(seq, last.count) {
            // An eject that has begun meanwhile has still to end.
            if disk.under.as_ref().map(|u| u.eject) != eject {
                records.closes(seq);
            }
            return Ok(());
        }
        records.closes(seq);
        log!("rouge-disks: {}: the last of it: {:?}; before: {before:?}, now: {:?}", disk.attachment, last.flushed, last.count);
        // A good disk can count an error for a sleep too.
        let after_sleep = last.flushed.is_ok() && disk.is_only_counted && woke.is_some_and(|woke| woke > disk.since);
        Err(NotWritten::NotKnown { after_sleep })
    }

    async fn switch_off(&self, attachment: &str, held: Rc<B::Held>) -> Power {
        let Some(at) = self.inner().disk(attachment).map(|d| d.at.clone()) else { return Power::Off };
        if let Some(tray) = &at.tray {
            // The kernel opens no tray while anybody has the drive open.
            drop(held);
            if let Err(e) = self.base.open_tray(tray).await {
                log!("rouge-disks: {attachment}: its tray was not opened: {e}");
            }
            return Power::On;
        }
        let Some(switch) = &at.switch else { return Power::On };
        match self.base.switch_off(switch).await {
            Ok(()) => Power::Off,
            Err(e) => {
                log!("rouge-disks: {attachment}: not switched off: {e}");
                if self.base.is_there(&at, &held) { Power::On } else { Power::Off }
            }
        }
    }

    /// Ends when it is closed, or when it is held and nobody lets go: whether it is
    /// that. `is_it`: it is on the same disk still. udisks closes what has the name.
    async fn close_one(self: &Rc<Self>, attachment: &str, volume: &base::Volume, person: &str, view: Option<&str>, began: Instant, is_it: &dyn Fn(&B) -> bool) -> bool {
        for _ in 0..READS {
            if !is_it(&self.base) {
                return false;
            }
            match self.base.close(volume, view).await {
                Ok(()) | Err(Fault::NotOpen) => return false,
                Err(Fault::Busy) if began.elapsed() < LET_GO => sleep(TRY_AGAIN).await,
                Err(Fault::Busy) => return true,
                Err(e) => {
                    log!("rouge-disks: {attachment}: not closed: {e}");
                    let is_known = self.look().await;
                    let is_open = self.inner().disk(attachment).is_some_and(|d| d.open.contains_key(&(volume.place, person.to_owned())));
                    if is_known && !is_open {
                        return false;
                    }
                    sleep(READ_AGAIN).await;
                }
            }
        }
        false
    }
}

#[cfg(test)]
#[path = "orders.rs"]
mod orders;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
