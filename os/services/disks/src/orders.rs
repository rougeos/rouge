// SPDX-License-Identifier: GPL-3.0-only
//! Every order of the few things that can happen to a disk, up to a length, against a small
//! computer that knows what was lost, and whom the files have told. Its rules:
//!
//! 1. After a loss that nobody was told of, no file says `done` or `safe`, and none says of a
//!    disk that was taken out that nothing was being written.
//! 2. What a caller was given stays open until an eject, or a rest or a sign-out of that person.
//! 3. When the computer is being switched off, nothing is asked of udisks or the disk again and
//!    again.
//! 4. A good disk is `done` and `safe` again after one eject that has told of the loss.
//!
//! A step is something that happens, and the moment of it: when nothing is under way, or in the
//! middle of what udisks or the disk was asked last.

use std::collections::{BTreeSet, VecDeque};
use std::pin::pin;
use std::rc::Weak;

use tokio::task::LocalSet;

use super::*;
use crate::base::{Person, Still, Volume};
use crate::messages::{Kind, Rest, Safety, State};

const ANN: u32 = 1000;
const BOB: u32 = 1001;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum What {
    /// Ann opens the first volume, or the second, of the disk that is there.
    Opens,
    OpensOther,
    /// Bob opens the first volume, whether Ann has it open or not. Whoever does something is at
    /// the screen.
    BobOpens,
    Ejects,
    /// Ann's desktop agrees to a rest, for long enough.
    Rests,
    /// Ten seconds go by.
    Waits,
    /// Something is not written, and the disk counts it; one that does not count says it to
    /// whoever asks next.
    Loses,
    /// The system stops the writing to a volume, and the disk counts nothing.
    Stops,
    /// Somebody else closes a volume.
    Closes,
    /// Another card is in the reader.
    Changes,
    /// One look does not have the disk.
    Misses,
    /// For half a minute nobody can say how things are.
    Dark,
    /// Ann signs out. Bob is there always.
    SignsOut,
    ShutsDown,
    /// The service ends, and starts again.
    Ends,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum When {
    /// No call is under way.
    Quiet,
    /// udisks was asked to open something, and has not.
    BeforeOpen,
    /// It has, and has not answered.
    AfterOpen,
    /// It has answered, and nobody has looked since.
    BeforeLook,
    BeforeClose,
    AfterClose,
    /// The disk has written out what it holds, and has not answered.
    AtFlush,
}

use What::*;
use When::*;

type Step = (What, When);

const WHATS: [What; 15] = [Opens, OpensOther, BobOpens, Ejects, Rests, Waits, Loses, Stops, Closes, Changes, Misses, Dark, SignsOut, ShutsDown, Ends];
const WHENS: [When; 7] = [Quiet, BeforeOpen, AfterOpen, BeforeLook, BeforeClose, AfterClose, AtFlush];

/// How often each can be in one order. The others show nothing new so soon.
fn most(what: What) -> usize {
    match what {
        Opens | Ejects | Loses => 2,
        _ => 1,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AtClose {
    Well,
    /// Something holds every volume.
    Held,
    /// udisks ends before it answers, and the kernel closes the volume much later.
    Late,
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AtOpen {
    Well,
    /// udisks opens it, and ends before it answers.
    Lost,
    /// In a folder that was there before.
    Old,
    /// Not the first volume. The other one it does.
    Refused,
    /// Only after a while. Everything else goes on meanwhile.
    Slow,
}

/// What stays the same in one order.
#[derive(Clone, Copy, Debug)]
struct Setting {
    /// The disk counts what it could not write.
    counts: bool,
    closing: AtClose,
    opening: AtOpen,
}

fn settings() -> Vec<Setting> {
    let mut all = Vec::new();
    for counts in [true, false] {
        all.extend([AtClose::Well, AtClose::Held, AtClose::Late, AtClose::Refused].map(|closing| Setting { counts, closing, opening: AtOpen::Well }));
        all.extend([AtOpen::Lost, AtOpen::Old, AtOpen::Refused, AtOpen::Slow].map(|opening| Setting { counts, closing: AtClose::Well, opening }));
    }
    all
}

/// What was lost, and what the files have said of it. It is judged by nothing that the service
/// knows or keeps, only by what happened and by the words that a person reads.
#[derive(Default)]
struct Truth {
    /// The disks with a loss that nobody was told of.
    untold: BTreeSet<u64>,
    /// The ends that were read already, of an eject or of a disk that was taken out.
    read: BTreeSet<u64>,
}

impl Truth {
    fn is_lost(&mut self, seq: u64) {
        self.untold.insert(seq);
    }

    /// Somebody reads a file. What is wrong in it. `in_use`: this disk has something open, or
    /// udisks is opening something with its name.
    fn reads(&mut self, state: &State, in_use: Option<u64>) -> Option<String> {
        let number = |attachment: &str| attachment.rsplit('-').next().unwrap().parse::<u64>().unwrap();
        // That something is missing is read before the rest.
        for e in state.ejected.iter().filter(|e| e.end == Ended::Failed) {
            if self.read.insert(e.eject) {
                self.untold.remove(&number(&e.attachment));
            }
        }
        let done = state.ejected.iter().filter(|e| e.end == Ended::Done && !self.read.contains(&e.eject)).map(|e| ("is `done`", &e.attachment));
        let safe = state.disks.iter().filter(|d| d.taking_out.is_some_and(|t| t.now == Safety::Safe)).map(|d| ("is `safe`", &d.attachment));
        let taken_out = state.vanished.iter().filter(|v| v.was_writing == Writing::No && !self.read.contains(&v.vanished)).map(|v| ("was taken out with nothing being written", &v.attachment));
        let is_wrong = |(_, attachment): &(&str, &String)| self.untold.contains(&number(attachment));
        let too_soon = done.clone().chain(safe.clone()).find(|(_, attachment)| Some(number(attachment)) == in_use);
        let too_soon = too_soon.map(|(what, disk)| format!("{disk} {what}, with something open or about to be"));
        let wrong = done.chain(safe).chain(taken_out).find(is_wrong).map(|(what, disk)| format!("{disk} {what}, after a loss that nobody was told of")).or(too_soon);
        self.read.extend(state.ejected.iter().map(|e| e.eject).chain(state.vanished.iter().map(|v| v.vanished)));
        wrong
    }
}

struct World {
    setting: Setting,
    /// Of the card that is in the reader.
    seq: u64,
    /// Of each volume, everybody's.
    mounts: [Vec<Mount>; 2],
    /// What udisks, or the program for views, was asked to open, and has not opened yet.
    opening: usize,
    /// The kernel closes them then, whatever has become of the service.
    late: Vec<(Instant, String)>,
    errors: u64,
    /// The kernel has still to say that something was not written.
    word: bool,
    event: u64,
    people: People,
    kept: Option<Records>,
    is_missed: bool,
    dark_until: Option<Instant>,
    is_first_look: bool,
    /// The system has stopped the writing, and nobody has looked since.
    has_stopped: bool,
    truth: Truth,
    /// The folders that callers have, until something may close them.
    given: BTreeSet<String>,
    agrees: bool,
    off_since: Option<Instant>,
    steps: VecDeque<Step>,
    /// Calls that have not been answered.
    calls: usize,
    /// Of these, ejects and rests.
    closers: usize,
    /// Each process has the next number.
    process: u32,
    disks: Weak<Disks<Computer>>,
    last: Option<State>,
    broken: Option<String>,
}

#[derive(Clone)]
struct Computer {
    world: Rc<RefCell<World>>,
    moved: Rc<Notify>,
    changed: Rc<Notify>,
    process: u32,
}

const MOMENT: Duration = Duration::from_millis(20);
/// In place of what is wrong: this order cannot be.
const NEVER: &str = "never";

impl Computer {
    fn world(&self) -> RefMut<'_, World> {
        self.world.borrow_mut()
    }

    fn has_ended(&self) -> bool {
        self.world().process != self.process
    }

    /// Nothing comes back to a process that has ended.
    async fn alive(&self) {
        if self.has_ended() {
            std::future::pending::<()>().await;
        }
    }

    /// What is to happen now happens.
    async fn reaches(&self, when: When) {
        loop {
            let step = self.world().steps.front().copied().filter(|(_, w)| *w == when);
            let Some((what, _)) = step else { break };
            self.world().steps.pop_front();
            if !self.happens(what) {
                self.fails(NEVER.into());
            }
            self.moved.notify_one();
            if when == BeforeOpen && self.world().setting.opening == AtOpen::Slow {
                sleep(Duration::from_secs(5)).await;
            }
            self.alive().await;
        }
    }

    fn fails(&self, why: String) {
        self.world().broken.get_or_insert(why);
        self.moved.notify_one();
    }

    /// One of the calls. It goes on by itself.
    fn call(&self, what: What) {
        let Some(disks) = self.world().disks.upgrade() else { return };
        let (this, seq) = (self.clone(), self.world().seq);
        let is_closer = matches!(what, Ejects | Rests);
        let who = if what == BobOpens { BOB } else { ANN };
        {
            let mut world = self.world();
            world.calls += 1;
            world.closers += usize::from(is_closer);
            if what != Waits && world.people.signed_in.iter().any(|p| p.uid == who) {
                world.people.at_screen = Some(who);
            }
        }
        spawn_local(async move {
            this.alive().await;
            match what {
                Ejects => drop(disks.eject(ANN, &format!("boot-{seq}")).await),
                Rests => {
                    this.world().agrees = true;
                    sleep(Duration::from_secs(9)).await;
                    this.world().agrees = false;
                }
                Waits => sleep(Duration::from_secs(10)).await,
                _ => {
                    let place = if what == OpensOther { 2 } else { 1 };
                    if let Reply::Opened { folder, .. } = disks.open(who, &format!("boot-{seq}-p{place}"), true, &|| true).await {
                        let mut world = this.world();
                        let is_there = world.mounts.iter().flatten().any(|m| m.folder == folder);
                        // Not if something that closes it was asked for before it was there.
                        if is_there && world.closers == 0 && world.people.signed_in.iter().any(|p| p.uid == who) {
                            world.given.insert(folder);
                        }
                    }
                }
            }
            this.world().calls -= 1;
            this.world().closers -= usize::from(is_closer);
            this.moved.notify_one();
        });
    }

    /// Whether it can happen now, and is something.
    fn happens(&self, what: What) -> bool {
        match what {
            Ejects | ShutsDown => self.world().given.clear(),
            Rests | SignsOut => self.world().given.retain(|folder| !folder.starts_with("/run/media/ann/")),
            _ => {}
        }
        let mut world = self.world();
        let (seq, counts) = (world.seq, world.setting.counts);
        let mut written = world.mounts.iter_mut().filter(|v| v.iter().any(|m| !m.is_read_only));
        match what {
            Opens | OpensOther | BobOpens | Ejects | Rests | Waits => {
                drop(world);
                self.call(what);
                return true;
            }
            Loses => {
                if written.next().is_none() {
                    return false;
                }
                match counts {
                    true => world.errors += 1,
                    false => world.word = true,
                }
                world.truth.is_lost(seq);
            }
            Stops => {
                let Some(volume) = written.next_back() else { return false };
                volume.iter_mut().for_each(|m| m.is_read_only = true);
                world.has_stopped = true;
            }
            Closes => match world.mounts.iter_mut().rev().find_map(Vec::pop) {
                Some(mount) => {
                    world.given.remove(&mount.folder);
                }
                None => return false,
            },
            Changes => {
                world.seq += 1;
                world.mounts = Default::default();
                world.given.clear();
                world.word = false;
            }
            Misses => world.is_missed = true,
            Dark => world.dark_until = Some(Instant::now() + Duration::from_secs(30)),
            SignsOut => world.people = People { is_shutting_down: world.people.is_shutting_down, ..people(false) },
            ShutsDown => {
                world.people.is_shutting_down = true;
                world.off_since = Some(Instant::now());
            }
            Ends => {
                world.process += 1;
                world.last = None;
                (world.calls, world.closers, world.opening) = (0, 0, 0);
                world.agrees = false;
            }
        }
        drop(world);
        self.changed.notify_one();
        true
    }

    fn asks(&self, what: &str) {
        let since = self.world().off_since;
        // (What had begun has at most twenty tries, one a second, and as many looks after them.)
        if since.is_some_and(|since| since.elapsed() > Duration::from_secs(60)) {
            self.fails(format!("{what} while the computer is being switched off"));
        }
    }
}

fn people(is_ann_there: bool) -> People {
    let person = |uid, name: &str| Person { uid, name: name.into() };
    let mut signed_in = vec![person(BOB, "bob")];
    if is_ann_there {
        signed_in.push(person(ANN, "ann"));
    }
    People { signed_in, at_screen: Some(if is_ann_there { ANN } else { BOB }), ..People::default() }
}

impl Base for Computer {
    type Held = u64;

    async fn sleep(&self, _: &base::Disk) -> Sleep {
        Sleep::No
    }

    async fn keep_written(&self, _: u64, _: u32, stop: tokio::sync::oneshot::Receiver<()>, _: &dyn Fn(bool)) -> Result<(), Fault> {
        let _ = stop.await;
        Ok(())
    }

    async fn changed(&self) {
        self.changed.notified().await;
        self.alive().await;
    }

    async fn disks(&self) -> Result<Vec<base::Disk>, Fault> {
        self.alive().await;
        if std::mem::take(&mut self.world().is_first_look) {
            sleep(MOMENT).await;
            self.reaches(BeforeLook).await;
        }
        let mut world = self.world();
        if world.dark_until.is_some_and(|until| until > Instant::now()) {
            return Err(Fault::Lost("a test".into()));
        }
        if std::mem::take(&mut world.is_missed) {
            return Ok(Vec::new());
        }
        // Only from now on somebody can know that the writing has stopped.
        if world.mounts.iter().flatten().any(|m| m.is_read_only) && std::mem::take(&mut world.has_stopped) {
            let seq = world.seq;
            world.truth.is_lost(seq);
        }
        let volume = |place: usize| Volume {
            place: place as u32,
            path: format!("sda{place}"),
            name: None,
            file_system: Some("vfat".into()),
            size: 500,
            content: Content::Files,
            is_locked: false,
            mounts: world.mounts[place - 1].clone(),
        };
        Ok(vec![base::Disk {
            seq: world.seq,
            device: "sda".into(),
            name: None,
            kind: Kind::Card,
            size: 1000,
            switch: None,
            tray: None,
            is_machines: false,
            is_whole: true,
            is_of_last: false,
            volumes: vec![volume(1), volume(2)],
        }])
    }

    async fn people(&self) -> Result<People, Fault> {
        self.alive().await;
        Ok(self.world().people.clone())
    }

    async fn hold(&self, disk: &base::Disk) -> Option<u64> {
        self.alive().await;
        Some(disk.seq).filter(|seq| *seq == self.world().seq)
    }

    fn is_there(&self, disk: &base::Disk, _: &u64) -> bool {
        disk.seq == self.world().seq
    }

    fn seq(&self, _: &str) -> Option<u64> {
        Some(self.world().seq)
    }

    async fn look_again(&self, _: &Volume) -> Result<(), Fault> {
        self.alive().await;
        self.world().event += 1;
        Ok(())
    }

    async fn open(&self, volume: &Volume, person: &str, is_read_only: bool) -> Result<String, Fault> {
        self.asks("an opening");
        self.world().opening += 1;
        sleep(MOMENT).await;
        self.reaches(BeforeOpen).await;
        let folder = {
            let mut world = self.world();
            world.opening -= 1;
            let i = volume.place as usize - 1;
            if !world.mounts[i].is_empty() || (i == 0 && world.setting.opening == AtOpen::Refused) {
                return Err(Fault::Refused("a test".into()));
            }
            let folder = format!("/run/media/{person}/boot-{}-p{}-{}", world.seq, volume.place, if world.setting.opening == AtOpen::Old { 0 } else { world.event });
            world.mounts[i].push(Mount { person: person.into(), folder: folder.clone(), is_read_only, is_view: false });
            folder
        };
        sleep(MOMENT).await;
        self.reaches(AfterOpen).await;
        sleep(MOMENT).await;
        self.alive().await;
        self.world().is_first_look = true;
        if self.world().setting.opening == AtOpen::Lost { Err(Fault::Lost("a test".into())) } else { Ok(folder) }
    }

    async fn view(&self, disk: &base::Disk, volume: &Volume, person: &str, number: u64) -> Result<String, Fault> {
        self.asks("a view");
        self.world().opening += 1;
        sleep(MOMENT).await;
        self.reaches(BeforeOpen).await;
        let folder = {
            let mut world = self.world();
            world.opening -= 1;
            let i = volume.place as usize - 1;
            // It is told the disk's number, and makes one for each person.
            let first = world.mounts[i].first().filter(|_| world.seq == disk.seq && world.mounts[i].iter().all(|m| m.person != person));
            let Some(is_read_only) = first.filter(|_| world.setting.opening != AtOpen::Refused).map(|m| m.is_read_only) else { return Err(Fault::Refused("a test".into())) };
            let folder = format!("/run/media/{person}/boot-{}-p{}-v{}", world.seq, volume.place, if world.setting.opening == AtOpen::Old { 0 } else { number });
            world.mounts[i].push(Mount { person: person.into(), folder: folder.clone(), is_read_only, is_view: true });
            folder
        };
        sleep(MOMENT).await;
        self.reaches(AfterOpen).await;
        sleep(MOMENT).await;
        self.alive().await;
        self.world().is_first_look = true;
        if self.world().setting.opening == AtOpen::Lost { Err(Fault::Lost("a test".into())) } else { Ok(folder) }
    }

    async fn clear(&self, _: &BTreeSet<u64>) -> bool {
        true
    }

    async fn close(&self, volume: &Volume, view: Option<&str>) -> Result<(), Fault> {
        self.asks("a closing");
        let how = self.world().setting.closing;
        let mounts = self.world().mounts[volume.place as usize - 1].clone();
        if view.is_none() && !mounts.is_empty() && mounts.iter().all(|m| m.is_view) {
            self.fails("udisks is asked for a view".into());
        }
        // (Longer than the time between two looks.)
        sleep(MOMENT).await;
        self.reaches(BeforeClose).await;
        let i = volume.place as usize - 1;
        // udisks knows of no view.
        let folder = || self.world().mounts[i].iter().find(|m| view.map_or(!m.is_view, |view| m.folder == view)).map(|m| m.folder.clone());
        if how == AtClose::Held {
            sleep(Duration::from_millis(1500)).await;
            self.alive().await;
            return if folder().is_some() { Err(Fault::Busy) } else { Err(Fault::NotOpen) };
        }
        self.alive().await;
        if how == AtClose::Refused {
            return Err(Fault::Refused("a test".into()));
        }
        let Some(folder) = folder() else { return Err(Fault::NotOpen) };
        if self.world().given.contains(&folder) {
            self.fails(format!("{folder} was given to somebody, and is closed"));
        }
        if how == AtClose::Late {
            let when = Instant::now() + Duration::from_secs(22);
            if self.world().late.iter().all(|(_, f)| *f != folder) {
                self.world().late.push((when, folder));
            }
            return Err(Fault::Lost("a test".into()));
        }
        self.world().mounts[i].retain(|m| m.folder != folder);
        self.reaches(AfterClose).await;
        sleep(MOMENT).await;
        self.alive().await;
        Ok(())
    }

    async fn flush(&self, disk: &base::Disk) -> Result<u64, NotOut> {
        self.asks("a flush");
        self.alive().await;
        if self.world().mounts.iter().any(|v| !v.is_empty()) || self.world().seq != disk.seq {
            return Err(NotOut::Used);
        }
        let has_failed = std::mem::take(&mut self.world().word);
        self.reaches(AtFlush).await;
        sleep(MOMENT).await;
        self.alive().await;
        if has_failed { Err(NotOut::Failed) } else { Ok(disk.seq) }
    }

    fn still(&self, _: &base::Disk) -> Option<Still> {
        None
    }

    async fn switch_off(&self, _: &str) -> Result<(), Fault> {
        Ok(())
    }

    async fn open_tray(&self, _: &str) -> Result<(), Fault> {
        Ok(())
    }

    fn errors(&self, _: &base::Disk) -> Count {
        let world = self.world();
        if world.setting.counts { Count::Errors(world.errors, 0) } else { Count::Nothing }
    }

    fn written(&self, _: &base::Disk) -> Option<u64> {
        Some(0)
    }

    fn moved(&self, _: &Volume) -> Option<u64> {
        Some(0)
    }

    fn is_read_only(&self, folder: &str) -> Option<bool> {
        self.world().mounts.iter().flatten().find(|m| m.folder == folder).map(|m| m.is_read_only)
    }

    fn last_event(&self) -> Option<u64> {
        Some(self.world().event)
    }

    fn slept(&self) -> Option<Instant> {
        None
    }

    fn is_writing(&self, _: &base::Disk) -> bool {
        false
    }

    fn remember(&self, records: &Records) {
        if !self.has_ended() {
            self.world().kept = Some(records.clone());
        }
    }

    fn remembered(&self) -> Option<Records> {
        self.world().kept.clone()
    }

    fn first_number(&self) -> u64 {
        1_000_000 * u64::from(self.process) + 1000
    }

    fn say(&self, uid: u32, state: Option<&State>) {
        let Some(state) = state.filter(|_| !self.has_ended()) else { return };
        let wrong = {
            let mut world = self.world();
            let in_use = (world.opening > 0 || world.mounts.iter().any(|v| !v.is_empty())).then_some(world.seq);
            world.truth.reads(state, in_use)
        };
        wrong.into_iter().for_each(|why| self.fails(why));
        if uid == ANN {
            self.world().last = Some(state.clone());
        }
        if uid == ANN && self.world().agrees {
            for v in state.disks.iter().flat_map(|d| &d.volumes).filter(|v| v.rest == Some(Rest::Soon)) {
                let (disks, volume, written) = (self.world().disks.clone(), v.volume.clone(), state.written);
                spawn_local(async move { disks.upgrade().map(|d| d.may_rest(ANN, &volume, written)) });
            }
        }
    }
}

/// How one order ended.
#[derive(Debug, PartialEq, Eq)]
enum How {
    Well,
    /// It cannot happen so: neither can anything that begins with it.
    Never,
    Wrong(String),
}

struct Run {
    computer: Computer,
    set: LocalSet,
}

impl Run {
    fn starts(world: &Rc<RefCell<World>>) -> Run {
        let process = world.borrow().process;
        let computer = Computer { world: world.clone(), moved: Rc::default(), changed: Rc::default(), process };
        let disks = Disks::new(computer.clone(), "boot".into());
        world.borrow_mut().disks = Rc::downgrade(&disks);
        let set = LocalSet::new();
        set.spawn_local(async move {
            let (_give, orders) = tokio::sync::mpsc::unbounded_channel();
            disks.run(orders).await;
        });
        Run { computer, set }
    }

    /// Until this holds, for so long at most. Whether it does. A process that ends is followed
    /// by the next one.
    async fn until(&mut self, most: Duration, is_so: impl Fn(&World) -> bool) -> bool {
        let end = Instant::now() + most;
        loop {
            if self.computer.has_ended() {
                *self = Run::starts(&self.computer.world.clone());
                let start = pin!(sleep(Duration::from_millis(100)));
                self.set.run_until(start).await;
            }
            let late: Vec<String> = self.computer.world().late.extract_if(.., |(when, _)| *when <= Instant::now()).map(|(_, folder)| folder).collect();
            if !late.is_empty() {
                self.computer.world().mounts.iter_mut().for_each(|v| v.retain(|m| !late.contains(&m.folder)));
                self.computer.changed.notify_one();
            }
            if is_so(&self.computer.world.borrow()) {
                return true;
            }
            if self.computer.world.borrow().broken.is_some() || Instant::now() >= end {
                return false;
            }
            let (moved, next_late) = (self.computer.moved.clone(), self.computer.world.borrow().late.iter().map(|(when, _)| *when).min());
            let until = next_late.map_or(end, |late| late.min(end));
            let next = async { tokio::select! { biased; () = moved.notified() => {}, () = sleep_until(until) => {} } };
            self.set.run_until(next).await;
        }
    }

    async fn sleeps(&mut self, time: Duration) {
        self.until(time, |_| false).await;
    }

    async fn calls(&mut self, what: What) {
        self.set.run_until(async { self.computer.happens(what) }).await;
        self.until(Duration::from_secs(120), |w| w.calls == 0).await;
    }
}

/// `ejects`: an eject comes next, and not an opening.
fn how(setting: Setting, steps: &[Step], ejects: bool) -> How {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().unwrap();
    let world = Rc::new(RefCell::new(World {
        setting,
        seq: 1,
        mounts: Default::default(),
        opening: 0,
        late: Vec::new(),
        errors: 0,
        word: false,
        event: 1,
        people: people(true),
        kept: Some(Records::default()),
        is_missed: false,
        dark_until: None,
        is_first_look: false,
        has_stopped: false,
        truth: Truth::default(),
        given: BTreeSet::new(),
        agrees: false,
        off_since: None,
        steps: steps.iter().copied().collect(),
        calls: 0,
        closers: 0,
        process: 1,
        disks: Weak::new(),
        last: None,
        broken: None,
    }));
    runtime.block_on(async {
        let mut run = Run::starts(&world);
        run.sleeps(Duration::from_millis(100)).await;
        while world.borrow().broken.is_none() {
            let left = world.borrow().steps.len();
            let Some((what, when)) = world.borrow().steps.front().copied() else { break };
            if when == Quiet {
                run.until(Duration::from_secs(120), |w| w.calls == 0).await;
                run.sleeps(MOMENT / 2).await;
                world.borrow_mut().steps.pop_front();
                let can_be = run.set.run_until(async { run.computer.happens(what) }).await;
                if !can_be {
                    return How::Never;
                }
                continue;
            }
            // In the middle of a call, or of what the service does by itself.
            run.until(Duration::from_secs(120), |w| w.calls == 0 || w.steps.len() < left).await;
            let is_at_work = world.borrow().people.signed_in.len() == 1 && world.borrow().mounts.iter().any(|v| !v.is_empty());
            let more = if is_at_work { Duration::from_secs(30) } else { MOMENT };
            if !run.until(more, |w| w.steps.len() < left).await && world.borrow().broken.is_none() {
                return How::Never;
            }
        }
        // Everything is well again, and Ann is there.
        run.until(Duration::from_secs(120), |w| w.calls == 0).await;
        if world.borrow().off_since.is_some() {
            run.sleeps(Duration::from_secs(80)).await;
        }
        {
            let mut world = world.borrow_mut();
            world.setting = Setting { closing: AtClose::Well, opening: AtOpen::Well, ..world.setting };
            (world.people, world.off_since, world.dark_until) = (people(true), None, None);
        }
        run.computer.changed.notify_one();
        run.sleeps(Duration::from_secs(60)).await;
        for what in if ejects { [Ejects, Opens, Ejects] } else { [Opens, Ejects, Ejects] } {
            run.calls(what).await;
        }
        // One loss is told once, or once more by the process after it. Then it is a good disk.
        for what in [Opens, Ejects, Opens, Ejects] {
            run.calls(what).await;
        }
        run.sleeps(MOMENT).await;
        let world = world.borrow();
        match (&world.broken, world.last.as_ref().and_then(|s| s.disks.last()?.taking_out).map(|t| t.now)) {
            (Some(why), _) if why == NEVER => How::Never,
            (Some(why), _) => How::Wrong(why.clone()),
            (None, Some(Safety::Safe)) => How::Well,
            (None, now) => How::Wrong(format!("a good disk stays {now:?}")),
        }
    })
}

/// Whether it is worth a try. Something has to be under way for its moments to come, and of two
/// things at one moment that have nothing to do with each other, one sequence is enough.
fn is_next(steps: &[Step], what: What, when: When) -> bool {
    let under_way = || steps[steps.iter().rposition(|(_, w)| *w == Quiet).unwrap_or(0)..].iter().map(|(what, _)| *what);
    let opens = || under_way().any(|w| matches!(w, Opens | OpensOther | BobOpens));
    let can_be = match when {
        Quiet => true,
        BeforeOpen | AfterOpen | BeforeLook => opens(),
        BeforeClose | AfterClose | AtFlush => opens() || under_way().any(|w| matches!(w, Ejects | Rests)) || steps.iter().any(|(w, _)| *w == SignsOut),
    };
    let is_apart = |w: What| matches!(w, Loses | Misses | Dark | SignsOut | ShutsDown);
    can_be && !steps.last().is_some_and(|(last, at)| *at == when && is_apart(*last) && is_apart(what) && *last > what)
}

/// Goes on from an order with every step that can come next. Whatever is wrong already is not
/// made longer.
fn explore(setting: Setting, steps: &mut Vec<Step>, length: usize, whats: &[What], tell: &mut impl FnMut(Setting, &[Step], How)) {
    for ejects in [true, false] {
        let end = how(setting, steps, ejects);
        let is_over = end != How::Well;
        if end != How::Never {
            tell(setting, steps, end);
        }
        if is_over {
            return;
        }
    }
    if steps.len() == length {
        return;
    }
    for &what in whats {
        if steps.iter().filter(|(w, _)| *w == what).count() == most(what) {
            continue;
        }
        for when in WHENS {
            if !is_next(steps, what, when) {
                continue;
            }
            steps.push((what, when));
            explore(setting, steps, length, whats, tell);
            steps.pop();
        }
    }
}

/// How many orders there are, and those that are wrong.
/// `part`: this one of so many.
fn all(length: usize, whats: &[What], settings: &[Setting], (part, parts): (usize, usize)) -> (usize, Vec<String>) {
    let work: std::sync::Mutex<Vec<(Setting, Step)>> = Default::default();
    for &setting in settings {
        for what in whats {
            WHENS.iter().for_each(|when| work.lock().unwrap().push((setting, (*what, *when))));
        }
    }
    let work = {
        let all = work.into_inner().unwrap();
        // A slow opening is another one only if something happens during it.
        let is_new = |(setting, (what, when)): &(Setting, Step)| is_next(&[(Opens, Quiet)], *what, *when) && (setting.opening != AtOpen::Slow || *when == BeforeOpen);
        std::sync::Mutex::new(all.into_iter().filter(is_new).enumerate().filter(|(i, _)| i % parts == part).map(|(_, w)| w).collect::<Vec<_>>())
    };
    let found = std::sync::Mutex::new((0, Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, usize::from) {
            scope.spawn(|| loop {
                let Some((setting, second)) = work.lock().unwrap().pop() else { return };
                // Before the first opening, nothing can be lost.
                explore(setting, &mut vec![(Opens, Quiet), second], length, whats, &mut |setting, steps, end| {
                    let mut found = found.lock().unwrap();
                    found.0 += 1;
                    if let How::Wrong(why) = end {
                        found.1.push(format!("{} {steps:?} counts: {}, {:?}, {:?}: {why}", steps.len(), setting.counts, setting.closing, setting.opening));
                    }
                });
            });
        }
    });
    let (number, mut wrong) = found.into_inner().unwrap();
    wrong.sort();
    (number, wrong)
}

/// Longer ones that were wrong once. Each after the first opening, in every setting.
const FOUND: [&[Step]; 16] = [
    &[(Changes, BeforeOpen), (Opens, AfterOpen), (Stops, AfterOpen)],
    &[(Changes, BeforeOpen), (Stops, AfterOpen), (Opens, AfterOpen)],
    &[(Changes, BeforeOpen), (Loses, AfterOpen), (Closes, AfterOpen)],
    &[(Changes, BeforeOpen), (Loses, AfterOpen), (Ejects, AfterOpen)],
    &[(Changes, BeforeOpen), (Ejects, AfterOpen), (Loses, AfterOpen)],
    &[(Changes, BeforeOpen), (Loses, AfterOpen), (Opens, AfterOpen)],
    &[(Changes, BeforeOpen), (Opens, AfterOpen), (Loses, AfterOpen)],
    &[(Changes, BeforeOpen), (Loses, AfterOpen), (SignsOut, AfterOpen)],
    &[(Changes, BeforeOpen), (SignsOut, BeforeOpen), (Loses, AfterOpen)],
    &[(SignsOut, BeforeOpen), (Changes, BeforeOpen), (Loses, AfterOpen)],
    &[(Changes, BeforeOpen), (Misses, BeforeLook), (Opens, BeforeLook)],
    &[(Changes, BeforeOpen), (Opens, AfterOpen), (Misses, BeforeLook)],
    &[(Changes, BeforeOpen), (Opens, BeforeLook), (Misses, BeforeLook)],
    &[(Changes, BeforeOpen), (Opens, BeforeOpen), (Misses, AfterOpen)],
    &[(Changes, BeforeOpen), (Opens, BeforeOpen), (Misses, BeforeLook)],
    &[(SignsOut, BeforeOpen), (Loses, AfterOpen), (Misses, AfterClose)],
];

#[test]
fn no_order_that_was_found_is_wrong_again() {
    let mut wrong = Vec::new();
    let mut number = 0;
    for (steps, setting) in FOUND.iter().flat_map(|steps| settings().into_iter().map(move |setting| (steps, setting))) {
        let steps: Vec<Step> = std::iter::once((Opens, Quiet)).chain(steps.iter().copied()).collect();
        for ejects in [true, false] {
            match how(setting, &steps, ejects) {
                How::Never => {}
                How::Well => number += 1,
                How::Wrong(why) => wrong.push(format!("{steps:?} {setting:?}: {why}")),
            }
        }
    }
    assert!(wrong.is_empty() && number > 100, "{number} are well; {wrong:#?}");
}

#[test]
fn no_order_hides_a_loss() {
    let told = |name| std::env::var(name).unwrap_or_default();
    let of = told("ORDERS_OF");
    let whats: Vec<What> = WHATS.into_iter().filter(|w| of.is_empty() || of.split(',').any(|name| name == format!("{w:?}"))).collect();
    let part = told("ORDERS_PART").split_once('/').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).unwrap_or((0, 1));
    let cards: Vec<Setting> = settings().into_iter().filter(|s| !s.counts).collect();
    let runs: Vec<(usize, &[What], Vec<Setting>)> = match told("ORDERS").parse() {
        // Longer ones, in parts: ORDERS=4 ORDERS_PART=0/6. Or of some steps alone:
        // ORDERS=5 ORDERS_OF=Ejects,Rests,Loses,Ends
        Ok(length) => vec![(length, &whats, settings())],
        // Every one, and what it takes to lose the kernel's one word of a card.
        Err(_) => vec![(3, &whats, settings()), (5, &[Ejects, Loses, SignsOut, Ends], cards)],
    };
    let mut wrong = Vec::new();
    for (length, whats, settings) in runs {
        let began = std::time::Instant::now();
        let (number, some) = all(length, whats, &settings, part);
        log!("{number} orders of up to {length} steps in {:?}, {} wrong", began.elapsed(), some.len());
        assert!(number > 100);
        wrong.extend(some);
    }
    assert!(wrong.is_empty(), "{} orders are wrong:\n{}", wrong.len(), wrong.join("\n"));
}
