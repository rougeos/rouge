// SPDX-License-Identifier: MIT
//! The rules: whose a disk is, how a volume is opened, and what has to be true
//! before a disk may be taken out.
//!
//! One thread. How things are is read whole each time something may have
//! changed, and never put together from what was said. Each call is a task of
//! its own that nobody cancels; on one disk they go one after the other. The
//! file is written before anybody is answered.

use std::any::Any;
use std::cell::{Ref, RefCell, RefMut};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::time::Duration;

use rouge_peer::log;
use tokio::sync::{Mutex, Notify, mpsc::UnboundedReceiver, watch};
use tokio::task::spawn_local;
use tokio::time::{Instant, MissedTickBehavior, interval, sleep, sleep_until};

use crate::base::{self, Base, Content, Count, Errors, Fault, Flushed, Mount, People};
use crate::hub::Order;
use crate::messages::{AskedBy, Closing, Ended, Power, ReadOnly, Refused, Reply, Unavailable, Wish, Writing};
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
const READS: usize = 20;
/// How often a closing says that it moves.
const MOVES: Duration = Duration::from_secs(1);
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
    is_read_only: bool,
    /// Whether this kind can be written to here.
    was_writable: bool,
}

impl Open {
    pub fn read_only(&self, volume: &base::Volume) -> Option<ReadOnly> {
        self.is_read_only.then_some(match volume.file_system.as_deref() {
            _ if volume.is_locked => ReadOnly::Switch,
            // Opened so because it did not open for writing.
            Some("ntfs") => ReadOnly::NotClean,
            _ if self.was_writable => ReadOnly::Fault,
            _ => ReadOnly::FileSystem,
        })
    }
}

/// A closing under way.
struct Under {
    eject: u64,
    asked_by: AskedBy,
    /// What had been written to the disk when it began, and since.
    began: u64,
    written: u64,
    had_open: bool,
    had_writable: bool,
    /// For a second caller.
    end: watch::Receiver<Option<Reply>>,
}

pub struct Disk {
    pub attachment: String,
    pub at: base::Disk,
    /// The account of the person who has it open: the whole disk is theirs.
    pub owner: Option<String>,
    pub open: BTreeMap<u32, Open>,
    pub opening: Option<u32>,
    pub failed: BTreeSet<u32>,
    under: Option<Under>,
    /// While the computer is being switched off: systemd closes it. With what
    /// had been written to the disk when that began.
    leaving: Option<(Closing, u64)>,
    /// None: nothing was opened. It stays after the closing: what failed to be
    /// written then is still not there at the next eject. The next process of
    /// this service gets it too.
    errors: Option<Errors>,
    /// Everything was written out by now, and nothing written since.
    still: Option<Count>,
    /// Ejected, and nothing opened since: it may be taken out.
    is_done: bool,
    /// It has gone already, and `close` has still to say how its eject ended.
    is_gone: bool,
    /// One thing at a time.
    turn: Rc<Mutex<()>>,
}

impl Disk {
    pub fn volume(&self, place: u32) -> String {
        format!("{}-p{place}", self.attachment)
    }

    fn place(&self, volume: &str) -> Option<u32> {
        self.at.volumes.iter().map(|v| v.place).find(|p| self.volume(*p) == volume)
    }

    /// Whether the person at the screen is shown it.
    pub fn is_listed(&self) -> bool {
        !self.at.is_machines || !self.open.is_empty() || self.under.is_some()
    }

    pub fn closing(&self, people: &People) -> Option<Closing> {
        let under = self.under.as_ref().map(|u| Closing { eject: u.eject, asked_by: u.asked_by, written: u.written });
        under.or_else(|| self.leaving.as_ref().filter(|_| people.is_shutting_down).map(|(closing, _)| closing.clone()))
    }

    fn opened(&self, place: u32) -> Option<Reply> {
        let volume = self.at.volumes.iter().find(|v| v.place == place)?;
        let open = self.open.get(&place)?;
        Some(Reply::Opened { opening: open.number, folder: open.folder.clone(), read_only: open.read_only(volume) })
    }

    fn can_be_written(&self) -> bool {
        self.open.values().any(|o| !o.is_read_only)
    }

    /// A disk can count an error for a sleep, with nothing lost. It goes to those
    /// from before the opening if it came in a stretch without any writing, which
    /// began with everything written out. Any other error stays.
    fn step(&mut self, now: Option<Count>) {
        self.still = self.still.filter(|still| now.is_some_and(|now| now.written == still.written));
        // What is under way may be a write that has failed already.
        let (Some(still), Some(now)) = (self.still, now.filter(|now| !now.is_asked)) else { return };
        if let Some(Errors::Counted(before)) = &mut self.errors {
            *before += now.errors.saturating_sub(still.errors_after);
        }
        self.still = Some(now);
    }

    /// Nobody has it open, and nothing is under way.
    fn settle(&mut self) {
        if self.open.is_empty() && self.opening.is_none() && self.under.is_none() {
            self.owner = None;
        }
    }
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
    files: BTreeMap<u32, File>,
    /// The last time the computer was seen going to sleep or coming from it.
    woke: Option<Instant>,
    /// The computer waits with a sleep while this is here.
    hold: Option<Box<dyn Any>>,
    /// `errors` of all disks, as the base keeps it. None: what the process before
    /// this one kept is not known.
    remembered: Option<BTreeMap<u64, Errors>>,
}

impl Inner {
    fn next(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    fn disk(&self, attachment: &str) -> Option<&Disk> {
        self.disks.iter().find(|d| d.attachment == attachment)
    }

    fn disk_mut(&mut self, attachment: &str) -> Option<&mut Disk> {
        self.disks.iter_mut().find(|d| d.attachment == attachment)
    }

    /// Of all volumes.
    fn find(&self, volume: &str) -> Option<(&Disk, u32)> {
        self.disks.iter().find_map(|d| Some((d, d.place(volume)?)))
    }
}

/// How the call to open something can go on.
enum Way {
    /// It is open already.
    Is(Reply),
    /// The disk, its volume, and the caller's account.
    Go(String, u32, String),
}

enum NotOpen {
    Gone,
    Failed,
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
        let inner = Inner {
            is_known: false,
            is_told: false,
            number: base.first_number(),
            people: People::default(),
            disks: Vec::new(),
            over: BTreeSet::new(),
            files: BTreeMap::new(),
            woke: None,
            hold: None,
            remembered: base.remembered(),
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
        let (mut moves, mut faults) = (interval(MOVES), interval(FAULTS));
        moves.set_missed_tick_behavior(MissedTickBehavior::Delay);
        faults.set_missed_tick_behavior(MissedTickBehavior::Delay);
        let mut look_at = Some(Instant::now());
        loop {
            if look_at.is_some_and(|at| at <= Instant::now()) {
                self.look().await;
                look_at = None;
            }
            // Whoever looked last.
            if !self.inner().is_known {
                look_at.get_or_insert(Instant::now() + READ_AGAIN);
            }
            let is_closing = self.inner().disks.iter().any(|d| d.under.is_some() || d.leaving.is_some());
            let is_open = self.inner().disks.iter().any(Disk::can_be_written);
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
                _ = faults.tick(), if is_open => {
                    if self.has_fault() {
                        look_at = Some(Instant::now());
                    }
                }
                () = sleep_until(look_at.unwrap_or_else(Instant::now)), if look_at.is_some() => {}
            }
        }
    }

    async fn serve(self: Rc<Self>, order: Order) {
        let reply = match &order.wish {
            Wish::Open { volume } => self.open(order.uid, volume).await,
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
            {
                let mut inner = self.inner_mut();
                let was_known = std::mem::replace(&mut inner.is_known, is_known);
                match read {
                    Ok((people, disks)) => {
                        if people.is_sleeping && !inner.people.is_sleeping {
                            spawn_local(self.clone().before_a_sleep());
                        }
                        self.take(&mut inner, people, disks);
                    }
                    Err(e) => {
                        if was_known || !std::mem::replace(&mut inner.is_told, true) {
                            log!("rouge-disks: not known how things are: {e}");
                        }
                    }
                }
            }
            if is_known {
                self.hold_sleep().await;
            }
            is_known
        };
        if is_known {
            self.follow();
        }
        self.say();
        is_known
    }

    /// While something is open that can be written to, a sleep waits until
    /// `before_a_sleep` is through.
    async fn hold_sleep(&self) {
        let is_wanted = {
            let inner = self.inner();
            let is_wanted = inner.disks.iter().any(Disk::can_be_written);
            if inner.people.is_sleeping || is_wanted == inner.hold.is_some() {
                return;
            }
            is_wanted
        };
        let hold = if is_wanted { self.base.hold_sleep().await } else { None };
        self.inner_mut().hold = hold;
    }

    /// The kernel writes everything out when it goes to sleep. Done before that,
    /// it does not fall into one stretch with what the sleep itself adds.
    async fn before_a_sleep(self: Rc<Self>) {
        let (hold, disks) = {
            let mut inner = self.inner_mut();
            let disks: Vec<base::Disk> = inner.disks.iter().filter(|d| d.can_be_written()).map(|d| d.at.clone()).collect();
            (inner.hold.take(), disks)
        };
        if !disks.is_empty() {
            self.base.write_out().await;
        }
        for at in disks {
            let before = self.base.count(&at);
            let is_out = self.base.flush(&at, false).await == Flushed::Done;
            let now = self.base.count(&at).filter(|now| is_out && before.is_some_and(|b| b.written == now.written));
            if let Some(disk) = self.inner_mut().disks.iter_mut().find(|d| d.at.seq == at.seq) {
                disk.still = now;
            }
        }
        drop(hold);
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
        let during_sleep = inner.woke.is_some_and(|woke| woke.elapsed() < WAKING);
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
                self.vanish(inner, &disk, during_sleep);
            }
        }
        for at in seen {
            if let Some(disk) = inner.disks.iter_mut().find(|d| d.at.seq == at.seq) {
                disk.at = at;
                disk.step(self.base.count(&disk.at));
                continue;
            }
            inner.disks.push(Disk {
                attachment: format!("{}-{}", self.boot, at.seq),
                errors: inner.remembered.as_ref().map_or(Some(Errors::NotKnown), |all| all.get(&at.seq).copied()),
                at,
                owner: None,
                open: BTreeMap::new(),
                opening: None,
                failed: BTreeSet::new(),
                under: None,
                leaving: None,
                still: None,
                is_done: false,
                is_gone: false,
                turn: Rc::default(),
            });
        }
        inner.disks.sort_by_key(|d| d.at.seq);
        for i in 0..inner.disks.len() {
            self.notice(inner, i);
        }
    }

    /// Which volumes of a disk are open. What is mounted says it, and nothing
    /// else, so a process that starts finds what the one before left.
    fn notice(&self, inner: &mut Inner, i: usize) {
        let is_shutting_down = inner.people.is_shutting_down;
        let Inner { disks, number, .. } = inner;
        let mut next = || {
            *number += 1;
            *number
        };
        let disk = &mut disks[i];
        let mounts: BTreeMap<u32, Mount> = disk.at.volumes.iter().filter_map(|v| Some((v.place, v.mount.clone()?))).collect();
        disk.open.retain(|place, open| mounts.get(place).is_some_and(|m| m.folder == open.folder));
        for (place, mount) in mounts {
            if disk.opening == Some(place) {
                continue; // `open` has not looked at it yet
            }
            if let Some(open) = disk.open.get_mut(&place) {
                open.is_read_only = mount.is_read_only;
                continue;
            }
            let is_kind_written = !disk.at.volumes.iter().any(|v| v.place == place && matches!(v.file_system.as_deref(), Some("iso9660" | "udf" | "squashfs" | "erofs")));
            disk.owner.get_or_insert(mount.person);
            disk.errors.get_or_insert(Errors::NotKnown);
            disk.failed.remove(&place);
            disk.is_done = false;
            disk.open.insert(place, Open { number: next(), folder: mount.folder, is_read_only: mount.is_read_only, was_writable: !mount.is_read_only || is_kind_written });
        }
        // Whatever was thought of it before.
        if disk.errors == Some(Errors::NotWritten) && disk.can_be_written() {
            disk.errors = Some(Errors::NotKnown);
        }
        if !is_shutting_down || disk.open.is_empty() {
            disk.leaving = None;
        } else if disk.leaving.is_none() {
            disk.leaving = Some((Closing { eject: next(), asked_by: AskedBy::Shutdown, written: 0 }, self.base.written(&disk.at)));
        }
        disk.settle();
    }

    /// A disk is not there any more.
    fn vanish(&self, inner: &mut Inner, disk: &Disk, during_sleep: bool) {
        if disk.is_done {
            return;
        }
        let under = disk.under.as_ref();
        let was_open = !disk.open.is_empty() || under.is_some_and(|u| u.had_open);
        let was_writable = disk.can_be_written() || under.is_some_and(|u| u.had_writable);
        let was_writing = match under {
            _ if !was_writable => Writing::No,
            Some(_) => Writing::Yes,
            None => Writing::NotKnown,
        };
        let number = inner.next();
        for file in inner.files.values_mut() {
            file.vanished(&disk.attachment, |d| view::gone(d, number, was_open, was_writing, during_sleep));
        }
    }

    /// Whoever has signed out leaves their volumes open, with what was not
    /// written yet, and nobody else could close them.
    fn follow(self: &Rc<Self>) {
        let left: Vec<String> = {
            let inner = self.inner();
            let is_here = |name: &String| inner.people.signed_in.iter().any(|p| p.name == *name);
            let has_left = |d: &&Disk| d.under.is_none() && d.opening.is_none() && !d.open.is_empty() && d.owner.as_ref().is_some_and(|o| !is_here(o));
            if inner.people.is_shutting_down { Vec::new() } else { inner.disks.iter().filter(has_left).map(|d| d.attachment.clone()).collect() }
        };
        for attachment in left {
            if let Some((eject, end)) = self.begin(&attachment, AskedBy::SignOut) {
                spawn_local(self.clone().close(attachment, eject, AskedBy::SignOut, end));
            }
        }
    }

    /// Writes each person's file, if it has something new to say.
    fn say(&self) {
        self.moved.notify_one();
        let mut inner = self.inner_mut();
        let Inner { is_known, number, people, disks, files, remembered, .. } = &mut *inner;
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
        let errors: BTreeMap<u64, Errors> = disks.iter().filter_map(|d| Some((d.at.seq, d.errors?))).collect();
        if remembered.as_ref() != Some(&errors) {
            self.base.remember(&errors);
            *remembered = Some(errors);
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
            let now = self.base.written(&disk.at);
            if let Some(under) = &mut disk.under {
                under.written = now.saturating_sub(under.began);
            }
            if let Some((closing, began)) = &mut disk.leaving {
                closing.written = now.saturating_sub(*began);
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
        let found = inner.find(volume);
        let is_mine = |d: &Disk| d.owner.as_ref() == Some(&me.name);
        if let Some((disk, place)) = found
            && is_mine(disk)
            && disk.closing(people).is_none()
            && let Some(reply) = disk.opened(place)
        {
            return Ok(Way::Is(reply));
        }
        // Before anything that would tell whether there is such a disk.
        if people.at_screen != Some(uid) {
            return refused(Refused::Behind);
        }
        let Some((disk, place)) = found.filter(|(d, _)| d.is_listed()) else { return refused(Refused::Gone) };
        if disk.owner.is_some() && !is_mine(disk) {
            return refused(Refused::InUse);
        }
        if disk.under.is_some() || people.is_shutting_down {
            return refused(Refused::Closing);
        }
        if people.is_locked {
            return refused(Refused::Locked);
        }
        match disk.at.volumes.iter().find(|v| v.place == place).map(|v| v.content) {
            Some(Content::Files) => Ok(Way::Go(disk.attachment.clone(), place, me.name.clone())),
            Some(Content::Encrypted) => refused(Refused::Encrypted),
            Some(Content::Unreadable) => refused(Refused::NotReadable),
            None => refused(Refused::Gone),
        }
    }

    async fn open(self: &Rc<Self>, uid: u32, volume: &str) -> Reply {
        self.look().await;
        let turn = match self.may_open(uid, volume) {
            Ok(Way::Is(reply)) => return reply,
            Ok(Way::Go(attachment, ..)) => self.inner().disk(&attachment).map(|d| d.turn.clone()).unwrap_or_default(),
            Err(reply) => return reply,
        };
        let _turn = turn.lock().await;
        // It may have been a while.
        self.look().await;
        let (attachment, place, person) = match self.may_open(uid, volume) {
            Ok(Way::Is(reply)) => return reply,
            Ok(Way::Go(attachment, place, person)) => (attachment, place, person),
            Err(reply) => return reply,
        };
        let at = {
            let mut inner = self.inner_mut();
            let Some(disk) = inner.disk_mut(&attachment) else { return Reply::Refused(Refused::Gone) };
            let can_be_written = disk.at.volumes.iter().any(|v| v.place == place && v.can_be_written());
            if disk.open.is_empty() || (can_be_written && disk.errors == Some(Errors::NotWritten)) {
                disk.still = None;
                disk.errors = Some(if can_be_written { Errors::of(self.base.count(&disk.at).map(|c| c.errors)) } else { Errors::NotWritten });
            }
            disk.owner = Some(person.clone());
            disk.opening = Some(place);
            disk.failed.remove(&place);
            disk.at.clone()
        };
        // The errors are kept before anything is asked of udisks.
        self.say();

        let end = match at.volumes.iter().find(|v| v.place == place) {
            Some(of) => self.open_it(&at, of, &format!("/run/media/{person}/{volume}-"), &person).await,
            None => Err(NotOpen::Gone),
        };

        // Whatever was answered: what is mounted is open.
        self.look_until_known().await;
        let reply = {
            let mut inner = self.inner_mut();
            match inner.disks.iter().position(|d| d.attachment == attachment) {
                None => Reply::Refused(Refused::Gone),
                Some(i) => {
                    inner.disks[i].opening = None;
                    self.notice(&mut inner, i);
                    let disk = &mut inner.disks[i];
                    match (disk.opened(place), end) {
                        (Some(reply), _) => reply,
                        (None, Err(NotOpen::Gone)) => Reply::Refused(Refused::Gone),
                        (None, _) => {
                            disk.failed.insert(place);
                            Reply::NotOpened
                        }
                    }
                }
            }
        };
        {
            let _one = self.looking.lock().await;
            self.hold_sleep().await;
        }
        self.follow();
        self.say();
        reply
    }

    /// `start`: how its folder's name has to begin; the number that is new each
    /// time comes after it.
    async fn open_it(&self, disk: &base::Disk, volume: &base::Volume, start: &str, person: &str) -> Result<(), NotOpen> {
        let failed = |what: &str, e: &Fault| {
            log!("rouge-disks: {}-{}: {what}: {e}", self.boot, disk.seq);
            NotOpen::Failed
        };
        let held = self.base.hold(disk).await.ok_or(NotOpen::Gone)?;
        let before = self.base.last_event();
        self.base.look_again(volume).await.map_err(|e| failed("not looked at", &e))?;
        // A card can be changed while its reader is held.
        if !self.base.is_there(disk, &held) {
            return Err(NotOpen::Gone);
        }
        let mut folder = self.base.open(volume, person, false).await;
        // One that another computer did not close properly.
        if matches!(folder, Err(Fault::Refused(_))) && volume.file_system.as_deref() == Some("ntfs") {
            folder = self.base.open(volume, person, true).await;
        }
        let is_there = self.base.is_there(disk, &held);
        let folder = match folder {
            Ok(folder) => folder,
            Err(_) if !is_there => return Err(NotOpen::Gone),
            Err(e) => return Err(failed("not opened", &e)),
        };
        // Every folder before this one has a lower number.
        let number = folder.strip_prefix(start).and_then(|n| n.parse::<u64>().ok());
        let is_new = number.is_some_and(|n| n > before && n <= self.base.last_event());
        if is_there && is_new {
            return Ok(());
        }
        if !is_new {
            log!("rouge-disks: {}-{}: its folder is not a new one", self.boot, disk.seq);
        }
        if let Err(e) = self.base.close(volume).await {
            failed("not closed again", &e);
        }
        Err(if is_there { NotOpen::Failed } else { NotOpen::Gone })
    }

    // ---- Eject ----

    async fn eject(self: &Rc<Self>, uid: u32, attachment: &str) -> Reply {
        self.look().await;
        let under_way = {
            let inner = self.inner();
            if !inner.is_known {
                return Reply::Unavailable(Unavailable::NotRunning);
            }
            let me = inner.people.signed_in.iter().find(|p| p.uid == uid).map(|p| &p.name);
            let disk = inner.disk(attachment);
            let is_mine = disk.is_some_and(|d| me.is_some() && d.owner.as_ref() == me);
            // Before anything that would tell whether there is such a disk.
            if me.is_none() || (inner.people.at_screen != Some(uid) && !is_mine) {
                return Reply::Refused(Refused::Behind);
            }
            let Some(disk) = disk.filter(|d| d.is_listed()) else { return Reply::Refused(Refused::Gone) };
            if disk.owner.is_some() && !is_mine {
                return Reply::Refused(Refused::InUse);
            }
            disk.under.as_ref().map(|u| u.end.clone())
        };
        if let Some(mut end) = under_way {
            let reply = end.wait_for(Option::is_some).await.ok().and_then(|r| r.clone());
            return reply.unwrap_or(Reply::NotKnown);
        }
        let Some((eject, end)) = self.begin(attachment, AskedBy::Person) else { return Reply::Refused(Refused::Gone) };
        self.clone().close(attachment.to_owned(), eject, AskedBy::Person, end).await
    }

    /// The file says it before anything is done.
    fn begin(&self, attachment: &str, asked_by: AskedBy) -> Option<(u64, watch::Sender<Option<Reply>>)> {
        let (tell, end) = watch::channel(None);
        let eject = {
            let mut inner = self.inner_mut();
            let eject = inner.next();
            let disk = inner.disk_mut(attachment)?;
            let began = self.base.written(&disk.at);
            disk.under = Some(Under { eject, asked_by, began, written: 0, had_open: false, had_writable: false, end });
            eject
        };
        self.say();
        Some((eject, tell))
    }

    /// Closes every volume of a disk, and says how that ended.
    async fn close(self: Rc<Self>, attachment: String, eject: u64, asked_by: AskedBy, tell: watch::Sender<Option<Reply>>) -> Reply {
        let turn = self.inner().disk(&attachment).map(|d| d.turn.clone()).unwrap_or_default();
        let _turn = turn.lock().await;
        let (how, power) = loop {
            let (how, power) = self.close_all(&attachment, asked_by).await;
            // Nobody is disturbed by another try.
            if asked_by != AskedBy::SignOut || how != Ended::Busy {
                break (how, power);
            }
            sleep(LEFT_AGAIN).await;
        };
        if how != Ended::Done {
            log!("rouge-disks: {attachment}: not ejected: {how:?}");
        }
        let reply = {
            let mut inner = self.inner_mut();
            let busy: Vec<String> = match inner.disk(&attachment) {
                Some(disk) if how == Ended::Busy => disk.open.keys().map(|p| disk.volume(*p)).collect(),
                _ => Vec::new(),
            };
            let end = End { eject, asked_by, how, busy, power };
            inner.files.values_mut().for_each(|f| f.ejected(&attachment, &end));
            // Switched off: it goes from the list a moment later, if it has not yet.
            if let Some(i) = inner.disks.iter().position(|d| d.attachment == attachment && (power == Some(Power::Off) || d.is_gone)) {
                let disk = inner.disks.remove(i);
                if !disk.is_gone {
                    inner.over.insert(disk.at.seq);
                }
            }
            if let Some(disk) = inner.disk_mut(&attachment) {
                disk.under = None;
                disk.settle();
            }
            match power {
                Some(power) => Reply::Ejected { eject, power },
                None => Reply::NotEjected { eject, end: how, volumes: (how == Ended::Busy).then_some(end.busy) },
            }
        };
        // Its person may have left meanwhile: then it is closed for that.
        self.follow();
        self.say();
        tell.send_replace(Some(reply.clone()));
        reply
    }

    async fn close_all(self: &Rc<Self>, attachment: &str, asked_by: AskedBy) -> (Ended, Option<Power>) {
        let not = |how| (how, None);
        let (at, open) = {
            let mut inner = self.inner_mut();
            let Some(disk) = inner.disk_mut(attachment) else { return not(Ended::Gone) };
            let is_writable = disk.can_be_written();
            if let Some(under) = &mut disk.under {
                under.had_open |= !disk.open.is_empty();
                under.had_writable |= is_writable;
            }
            let open: Vec<base::Volume> = disk.at.volumes.iter().filter(|v| disk.open.contains_key(&v.place)).cloned().collect();
            (disk.at.clone(), open)
        };
        let Some(held) = self.base.hold(&at).await else { return not(Ended::Gone) };
        let began = Instant::now();
        let closings: Vec<_> = open.into_iter().map(|v| spawn_local(self.clone().close_one(attachment.to_owned(), v, began))).collect();
        for closing in closings {
            let _ = closing.await;
        }

        if !self.look_until_known().await {
            return not(Ended::Failed);
        }
        match self.inner().disk(attachment) {
            None => return not(Ended::Gone),
            Some(disk) if !disk.open.is_empty() => return not(Ended::Busy),
            Some(_) => {}
        }
        // An answer that a volume was closed says nothing of what was written.
        // The disk has to say it, and its errors have to be no more than before.
        // The kernel takes a volume off the list before it writes the last of it,
        // and nobody waits for that any more if this service was started again.
        let mut written = Instant::now();
        let flushed = loop {
            match self.base.flush(&at, true).await {
                Flushed::Used if written.elapsed() < LET_GO => sleep(TRY_AGAIN).await,
                flushed => break flushed,
            }
            if self.base.is_writing(&at) {
                written = Instant::now();
            }
        };
        let errors = self.base.count(&at).map(|c| c.errors);
        if !self.base.is_there(&at, &held) {
            return not(Ended::Gone);
        }
        {
            let mut inner = self.inner_mut();
            let Some(disk) = inner.disk_mut(attachment) else { return not(Ended::Gone) };
            disk.is_done = flushed == Flushed::Done && disk.errors.is_none_or(|before| before.is_all(errors));
            if !disk.is_done {
                log!("rouge-disks: {attachment}: the last of it: {flushed:?}; errors before: {:?}, now: {errors:?}", disk.errors);
                return not(Ended::Failed);
            }
        }
        // From here on it may be taken out, whatever else is said.
        (Ended::Done, Some(if asked_by == AskedBy::SignOut { Power::On } else { self.switch_off(attachment, held).await }))
    }

    async fn switch_off(&self, attachment: &str, held: B::Held) -> Power {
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

    /// Ends when it is closed, or when it is held and nobody lets go.
    async fn close_one(self: Rc<Self>, attachment: String, volume: base::Volume, began: Instant) {
        for _ in 0..READS {
            match self.base.close(&volume).await {
                Ok(()) | Err(Fault::NotOpen) => return,
                Err(Fault::Busy) if began.elapsed() < LET_GO => sleep(TRY_AGAIN).await,
                Err(Fault::Busy) => return,
                Err(e) => {
                    log!("rouge-disks: {attachment}: not closed: {e}");
                    let is_known = self.look().await;
                    let is_open = self.inner().disk(&attachment).is_some_and(|d| d.open.contains_key(&volume.place));
                    if is_known && !is_open {
                        return;
                    }
                    sleep(READ_AGAIN).await;
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
