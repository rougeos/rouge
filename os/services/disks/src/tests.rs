// SPDX-License-Identifier: GPL-3.0-only
//! The rules against a computer of the tests' own, whose clock turns by itself.
//! What was done and what the files said is one list, so that the order is seen.

use tokio::task::{JoinHandle, LocalSet};

use super::*;
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Weak};

use crate::base::{Person, Still, Volume};
use crate::messages::{Kind, Name, Rest, Safety, State, Step, VolumeState, Why};

const ANN: u32 = 1000;
const BOB: u32 = 1001;
const EVE: u32 = 1002;

#[derive(Default)]
struct World {
    disks: Vec<base::Disk>,
    people: People,
    is_lost: bool,
    /// What was done, in order.
    done: Vec<String>,
    files: BTreeMap<u32, State>,
    /// Those that hold a volume let go after this long.
    held_until: BTreeMap<String, Instant>,
    /// Closing it takes this long.
    writing: BTreeMap<String, Duration>,
    /// And opening it this much longer.
    opening: BTreeMap<String, Duration>,
    /// What was read from the disks and written to them, and from each volume apart.
    moved: u64,
    moved_on: BTreeMap<String, u64>,
    /// That cannot be read.
    is_unreadable: bool,
    /// Nothing is written to them.
    is_still: bool,
    /// This one is in the reader when udisks opens what has the name of the other.
    changes_to: Option<base::Disk>,
    /// A person's file cannot be written: the process ends there.
    cannot_say: bool,
    /// What a look into a disk finds. None: no Windows, and nobody cares when it was looked.
    sleep: Option<Sleep>,
    /// Looking at a volume again before it is opened takes this long.
    looks_slowly: Duration,
    /// udisks does not close these, whatever holds them.
    refuses_closing: BTreeSet<String>,
    /// It ends before it answers, and the kernel closes the volume this much later.
    loses_closing: Option<Duration>,
    /// To hold a disk takes this long, and this happens right after it.
    holds_slowly: Duration,
    after_hold: Option<fn(&mut World)>,
    /// How often the views of disks that have gone were asked away.
    cleared: u32,
    /// Each writing out that was begun.
    done_written: Vec<(u64, u32)>,
    /// The volumes that are being written out, by the process that asked, disk and place.
    written_out: BTreeSet<(u32, u64, u32)>,
    /// Which process of the service runs: what an earlier one began ended with it.
    number_of_process: u32,
    /// The writing out ends this long after it is told to, or after this long by itself, so.
    write_out_takes: Duration,
    write_out_ends: Option<(Duration, Fault)>,
    /// A round is under way for as long as each writing out lasts.
    is_in_round: bool,
    /// Disks and places whose writing out does not end, whatever it is told.
    stuck: BTreeSet<(u64, u32)>,
    /// Happens when a writing out is told to end, before it has.
    on_stop: Option<fn(&mut World)>,
    /// So many tries leave something. And the disks that were listed at the last one.
    not_cleared: u32,
    listed: BTreeSet<u64>,
    /// These go away in the middle of their closing.
    pulled: BTreeSet<String>,
    /// And the list still has them then.
    is_listed_on: bool,
    gone: BTreeSet<u64>,
    refuses_writing: bool,
    refuses: bool,
    /// It is opened, and the answer does not come.
    loses_answer: bool,
    /// It is opened, and cannot be written to.
    opens_to_read: bool,
    /// It is opened, and somebody closes it again before anybody looks.
    closes_at_once: bool,
    old_folder: bool,
    is_used: bool,
    /// This happens right after the next flush.
    after_flush: Option<fn(&mut World)>,
    held: std::rc::Weak<()>,
    /// Nobody else can use the disk while this is there; and whether it was when
    /// the errors were looked at last.
    alone: std::rc::Weak<()>,
    was_alone: std::cell::Cell<bool>,
    errors: u64,
    errors_at_close: u64,
    /// What the service has kept for a process after it. None: it cannot be read.
    kept: Option<Records>,
    /// The same, at the moment when something was opened.
    kept_at_open: Option<Records>,
    /// The same, at the moment when a volume was asked to be closed.
    kept_at_close: Option<Records>,
    /// The same, at the moment when a disk was asked to write out what it holds.
    kept_at_flush: Option<Records>,
    /// The same, at the moment when somebody could read of an eject that failed.
    kept_when_told: Option<Records>,
    /// What these disks say in place of their errors.
    counts: Option<Count>,
    /// What has ended on them, while nothing is on its way. None: something always is.
    still: Option<[u64; 3]>,
    /// They have a memory of their own.
    has_memory: bool,
    /// The next flush fails. The kernel says that once.
    flush_fails: bool,
    /// Writing the next file takes this long, of the clock that everybody has.
    says_slowly: Option<Duration>,
    /// The kernel still writes, though no volume is on its list any more.
    writes_until: Option<Instant>,
    /// Switched off, it is gone before the answer comes; so is a disc.
    goes_at_once: bool,
    event: u64,
    no_event: bool,
    slept: Option<Instant>,
}

struct Fake {
    world: RefCell<World>,
    changed: Notify,
    began: Instant,
    /// How often the disks were asked for.
    looks: std::cell::Cell<u32>,
    /// The service that runs on it.
    process: RefCell<Option<JoinHandle<()>>>,
}

impl Fake {
    fn do_it(&self, what: String) {
        self.world.borrow_mut().done.push(what);
    }

    async fn goes(&self, device: &str) {
        if self.world.borrow().goes_at_once {
            self.world.borrow_mut().disks.retain(|d| d.device != device);
            self.changed.notify_one();
            sleep(Duration::from_millis(200)).await;
        }
    }

    /// Held and refused by the names of both: `sda1 of bob`.
    async fn close_view(&self, volume: &Volume, folder: &str) -> Result<(), Fault> {
        let person = folder.split('/').nth(3).unwrap();
        let name = format!("{} of {person}", volume.path);
        self.do_it(format!("close {name}"));
        if self.world.borrow().held_until.get(&name).is_some_and(|until| *until > Instant::now()) {
            return Err(Fault::Busy);
        }
        if self.world.borrow().refuses_closing.contains(&name) {
            return Err(Fault::Refused("a test".into()));
        }
        let is_there = |world: &World| world.disks.iter().flat_map(|d| &d.volumes).any(|v| v.path == volume.path && v.mounts.iter().any(|m| m.folder == folder));
        if !is_there(&self.world.borrow()) {
            return Err(Fault::NotOpen);
        }
        self.volume(&volume.path, |v| v.mounts.retain(|m| m.folder != folder));
        let mut world = self.world.borrow_mut();
        if !world.disks.iter().flat_map(|d| &d.volumes).any(|v| v.path == volume.path && !v.mounts.is_empty()) {
            world.errors += world.errors_at_close;
            *world.moved_on.entry(volume.path.clone()).or_default() += 1;
        }
        world.done.push(format!("closed {name}"));
        Ok(())
    }

    fn volume(&self, path: &str, set: impl Fn(&mut Volume)) {
        self.world.borrow_mut().disks.iter_mut().flat_map(|d| &mut d.volumes).filter(|v| v.path == path).for_each(set);
    }
}

impl Base for Rc<Fake> {
    type Held = Rc<()>;

    async fn changed(&self) {
        self.changed.notified().await;
    }

    async fn disks(&self) -> Result<Vec<base::Disk>, Fault> {
        let world = self.world.borrow();
        self.looks.set(self.looks.get() + 1);
        if world.is_lost { Err(Fault::Lost("a test".into())) } else { Ok(world.disks.clone()) }
    }

    async fn people(&self) -> Result<People, Fault> {
        Ok(self.world.borrow().people.clone())
    }

    async fn hold(&self, disk: &base::Disk) -> Option<Rc<()>> {
        let held = Rc::new(());
        let time = self.world.borrow().holds_slowly;
        sleep(time).await;
        let mut world = self.world.borrow_mut();
        world.held = Rc::downgrade(&held);
        let is_there = world.disks.iter().any(|d| d.seq == disk.seq) && !world.gone.contains(&disk.seq);
        world.after_hold.take().into_iter().for_each(|then| then(&mut world));
        is_there.then_some(held)
    }

    fn is_there(&self, disk: &base::Disk, _: &Rc<()>) -> bool {
        let world = self.world.borrow();
        world.disks.iter().any(|d| d.seq == disk.seq) && !world.gone.contains(&disk.seq)
    }

    fn seq(&self, device: &str) -> Option<u64> {
        self.world.borrow().disks.iter().find(|d| d.device == device).map(|d| d.seq)
    }

    async fn sleep(&self, disk: &base::Disk) -> Sleep {
        let sleep = self.world.borrow().sleep;
        if sleep.is_some() {
            self.do_it(format!("look into {}", disk.device));
        }
        sleep.unwrap_or(Sleep::No)
    }

    async fn look_again(&self, _: &Volume) -> Result<(), Fault> {
        self.world.borrow_mut().event += 1;
        let time = self.world.borrow().looks_slowly;
        sleep(time).await;
        Ok(())
    }

    async fn open(&self, volume: &Volume, person: &str, is_read_only: bool) -> Result<String, Fault> {
        self.do_it(format!("open {}{}", volume.path, if is_read_only { " to read" } else { "" }));
        // In every test: each file that has the disk calls it `not_safe` when something of
        // it is about to be opened, and the file of whoever opens it has it.
        let its = self.world.borrow().disks.iter().find(|d| d.volumes.iter().any(|v| v.path == volume.path)).map(|d| format!("boot-{}", d.seq));
        for (uid, file) in &self.world.borrow().files {
            let said = file.disks.iter().find(|d| Some(&d.attachment) == its.as_ref()).map(|d| d.taking_out.unwrap().now);
            let is_opener = self.world.borrow().people.signed_in.iter().any(|p| p.uid == *uid && p.name == person);
            assert!(said == Some(Safety::NotSafe) || (said.is_none() && (!is_opener || its.is_none())), "the file of {uid} at an opening: {said:?}");
        }
        let kept = self.world.borrow().kept.clone();
        self.world.borrow_mut().kept_at_open = kept;
        let time = self.world.borrow().opening.get(&volume.path).copied().unwrap_or_default();
        sleep(Duration::from_millis(50) + time).await;
        let new = self.world.borrow_mut().changes_to.take();
        new.into_iter().for_each(|new| self.world.borrow_mut().disks.iter_mut().filter(|d| d.device == new.device).for_each(|d| *d = new.clone()));
        let (seq, event, is_read_only) = {
            let world = self.world.borrow();
            if world.refuses || (world.refuses_writing && !is_read_only) {
                return Err(Fault::Refused("a test".into()));
            }
            let Some(disk) = world.disks.iter().find(|d| d.volumes.iter().any(|v| v.path == volume.path)) else { return Err(Fault::Refused("gone".into())) };
            if disk.volumes.iter().any(|v| v.path == volume.path && !v.mounts.is_empty()) {
                return Err(Fault::Refused("it is open".into()));
            }
            (disk.seq, if world.old_folder { 1 } else { world.event }, is_read_only || world.opens_to_read || volume.is_locked || volume.file_system.as_deref() == Some("iso9660"))
        };
        let folder = format!("/run/media/{person}/boot-{seq}-p{}-{event}", volume.place);
        if !self.world.borrow().closes_at_once {
            self.volume(&volume.path, |v| v.mounts = vec![Mount { person: person.into(), folder: folder.clone(), is_read_only, is_view: false }]);
        }
        if self.world.borrow().loses_answer { Err(Fault::Lost("a test".into())) } else { Ok(folder) }
    }

    /// As the program is to be: only of what somebody has open, and one for each person.
    async fn view(&self, disk: &base::Disk, volume: &Volume, person: &str, number: u64) -> Result<String, Fault> {
        self.do_it(format!("view {} for {person}", volume.path));
        for file in self.world.borrow().files.values() {
            let said = file.disks.iter().find(|d| d.attachment == format!("boot-{}", disk.seq)).map(|d| d.taking_out.unwrap().now);
            assert!(said.is_none_or(|now| now == Safety::NotSafe), "at the making of a view: {said:?}");
        }
        sleep(Duration::from_millis(50)).await;
        let now = self.world.borrow().disks.iter().filter(|d| d.seq == disk.seq).flat_map(|d| &d.volumes).find(|v| v.path == volume.path).cloned();
        let first = now.filter(|v| v.mounts.iter().all(|m| m.person != person)).and_then(|v| v.mounts.first().cloned());
        let Some(first) = first.filter(|_| !self.world.borrow().refuses) else { return Err(Fault::Refused("a test".into())) };
        let folder = format!("/run/media/{person}/boot-{}-p{}-v{}", disk.seq, volume.place, if self.world.borrow().old_folder { 1 } else { number });
        let new = Mount { person: person.into(), folder: folder.clone(), is_view: true, ..first };
        self.volume(&volume.path, |v| v.mounts.push(new.clone()));
        if self.world.borrow().loses_answer { Err(Fault::Lost("a test".into())) } else { Ok(folder) }
    }

    async fn keep_written(&self, seq: u64, place: u32, stop: oneshot::Receiver<()>, round: &dyn Fn(bool)) -> Result<(), Fault> {
        let of = self.world.borrow().number_of_process;
        assert!(self.world.borrow_mut().written_out.insert((of, seq, place)), "it is written out once at a time");
        self.world.borrow_mut().done_written.push((seq, place));
        let (ends, is_in_round) = (self.world.borrow().write_out_ends.clone(), self.world.borrow().is_in_round);
        // As the program: nothing is written before this is on record for a next process.
        let begins = || {
            round(true);
            let kept = self.world.borrow().kept.clone().expect("kept");
            assert_eq!(kept.taken_over().get(seq), Account::Lost, "a round before it is on record");
        };
        if is_in_round {
            begins();
        }
        let end = match ends {
            Some((after, how)) => {
                // (A round that fails was told of before it began.)
                if matches!(how, Fault::Lost(_)) {
                    begins();
                }
                sleep(after).await;
                Err(how)
            }
            None => {
                let _ = stop.await;
                let then = self.world.borrow_mut().on_stop.take();
                then.into_iter().for_each(|then| then(&mut self.world.borrow_mut()));
                let takes = self.world.borrow().write_out_takes;
                sleep(takes).await;
                while self.world.borrow().stuck.contains(&(seq, place)) {
                    sleep(Duration::from_secs(1)).await;
                }
                if is_in_round {
                    round(false);
                }
                Ok(())
            }
        };
        self.world.borrow_mut().written_out.remove(&(of, seq, place));
        end
    }

    async fn close(&self, volume: &Volume, view: Option<&str>) -> Result<(), Fault> {
        // In every test: nothing of a writing out holds what is being closed.
        {
            let world = self.world.borrow();
            let of = world.disks.iter().filter_map(|d| Some((d.seq, d.volumes.iter().find(|v| v.path == volume.path)?.place))).next();
            assert!(of.is_none_or(|(seq, place)| !world.written_out.contains(&(world.number_of_process, seq, place))), "closed while it is written out: {}", volume.path);
        }
        if let Some(folder) = view {
            return self.close_view(volume, folder).await;
        }
        // In every test. udisks closes by the device if its own mount has gone, and that is a view.
        let has = |is_view: bool| self.world.borrow().disks.iter().flat_map(|d| &d.volumes).filter(|v| v.path == volume.path).any(|v| v.mounts.iter().any(|m| m.is_view == is_view));
        assert!(has(false) || !has(true), "udisks is asked for a view");
        self.do_it(format!("close {}", volume.path));
        let kept = self.world.borrow().kept.clone();
        self.world.borrow_mut().kept_at_close = kept;
        let is_last = !self.world.borrow().disks.iter().flat_map(|d| &d.volumes).any(|v| v.path == volume.path && v.mounts.iter().any(|m| m.is_view));
        if is_last {
            *self.world.borrow_mut().moved_on.entry(volume.path.clone()).or_default() += 1;
        }
        let time = self.world.borrow().writing.get(&volume.path).copied().unwrap_or_default();
        if self.world.borrow().held_until.get(&volume.path).is_some_and(|until| *until > Instant::now()) {
            sleep(time).await;
            return Err(Fault::Busy);
        }
        if let Some(late) = self.world.borrow().loses_closing {
            let (fake, path) = (self.clone(), volume.path.clone());
            spawn_local(async move {
                sleep(late).await;
                fake.volume(&path, |v| v.mounts.retain(|m| m.is_view));
            });
            return Err(Fault::Lost("a test".into()));
        }
        if self.world.borrow().refuses_closing.contains(&volume.path) {
            return Err(Fault::Refused("a test".into()));
        }
        sleep(time).await;
        if self.world.borrow().pulled.contains(&volume.path) {
            let is_it = |d: &base::Disk| d.volumes.iter().any(|v| v.path == volume.path);
            let mut world = self.world.borrow_mut();
            if !world.is_listed_on {
                world.disks.retain(|d| !is_it(d));
                self.changed.notify_one();
                return Ok(()); // as udisks says
            }
            let seq = world.disks.iter().find(|d| is_it(d)).map(|d| d.seq);
            world.gone.extend(seq);
        }
        self.volume(&volume.path, |v| v.mounts.retain(|m| m.is_view));
        let mut world = self.world.borrow_mut();
        world.errors += if is_last { world.errors_at_close } else { 0 };
        world.done.push(format!("closed {}", volume.path));
        Ok(())
    }

    async fn clear(&self, listed: &BTreeSet<u64>) -> bool {
        let mut world = self.world.borrow_mut();
        world.cleared += 1;
        world.listed = listed.clone();
        let is_over = world.not_cleared == 0;
        world.not_cleared = world.not_cleared.saturating_sub(1);
        is_over
    }

    async fn flush(&self, disk: &base::Disk) -> Result<Rc<()>, NotOut> {
        self.do_it(format!("flush {}", disk.device));
        let is_writing = self.is_writing(disk);
        let mut world = self.world.borrow_mut();
        world.kept_at_flush = world.kept.clone();
        if world.is_used || is_writing {
            return Err(NotOut::Used);
        }
        if std::mem::take(&mut world.flush_fails) {
            return Err(NotOut::Failed);
        }
        world.after_flush.take().into_iter().for_each(|then| then(&mut world));
        let alone = Rc::new(());
        world.alone = Rc::downgrade(&alone);
        Ok(alone)
    }

    fn still(&self, disk: &base::Disk) -> Option<Still> {
        let errors = self.errors(disk);
        let world = self.world.borrow();
        world.still.filter(|_| !world.has_memory).map(|ended| Still { count: errors, ended })
    }

    /// Not while anybody has the disk for themselves.
    async fn switch_off(&self, switch: &str) -> Result<(), Fault> {
        if self.world.borrow().alone.strong_count() > 0 {
            return Err(Fault::Busy);
        }
        self.do_it(format!("off {switch}"));
        self.goes(switch).await;
        self.changed.notify_one();
        Ok(())
    }

    /// As the kernel: not while anybody has the drive open.
    async fn open_tray(&self, tray: &str) -> Result<(), Fault> {
        if self.world.borrow().held.strong_count() + self.world.borrow().alone.strong_count() > 0 {
            return Err(Fault::Busy);
        }
        self.do_it(format!("tray {tray}"));
        self.goes(tray).await;
        Ok(())
    }

    fn errors(&self, _: &base::Disk) -> Count {
        let world = self.world.borrow();
        world.was_alone.set(world.alone.strong_count() > 0);
        world.counts.unwrap_or(Count::Errors(world.errors, 0))
    }

    fn written(&self, _: &base::Disk) -> Option<u64> {
        // Ten a second, always.
        let world = self.world.borrow();
        (!world.is_unreadable).then(|| if world.is_still { 0 } else { self.began.elapsed().as_secs() * 10 })
    }

    fn moved(&self, volume: &Volume) -> Option<u64> {
        let world = self.world.borrow();
        (!world.is_unreadable).then(|| world.moved + world.moved_on.get(&volume.path).copied().unwrap_or_default())
    }

    fn is_read_only(&self, folder: &str) -> Option<bool> {
        let world = self.world.borrow();
        world.disks.iter().flat_map(|d| &d.volumes).flat_map(|v| &v.mounts).find(|m| m.folder == folder).map(|m| m.is_read_only)
    }

    fn last_event(&self) -> Option<u64> {
        let world = self.world.borrow();
        (!world.no_event).then_some(world.event)
    }

    fn slept(&self) -> Option<Instant> {
        self.world.borrow().slept
    }

    fn is_writing(&self, _: &base::Disk) -> bool {
        self.world.borrow().writes_until.is_some_and(|until| until > Instant::now())
    }

    fn remember(&self, records: &Records) {
        self.world.borrow_mut().kept = Some(records.clone());
    }

    fn remembered(&self) -> Option<Records> {
        self.world.borrow().kept.clone()
    }

    /// As the real one: it goes up with the time.
    fn first_number(&self) -> u64 {
        1000 + self.began.elapsed().as_micros() as u64
    }

    fn say(&self, uid: u32, state: Option<&State>) {
        // In every file of every test.
        let me = self.world.borrow().people.signed_in.iter().find(|p| p.uid == uid).map(|p| p.name.clone());
        if let Some(state) = state {
            let others = state.disks.iter().map(|d| d.also_open_for.clone()).chain(state.ejected.iter().map(|e| e.held_by.clone()));
            let asked = state.disks.iter().filter_map(|d| d.closing.as_ref()?.asked_by_other.clone()).chain(state.ejected.iter().filter_map(|e| e.asked_by_other.clone()));
            for names in others.flatten().chain(asked.map(|a| vec![a])) {
                assert!(!names.is_empty() && !names.iter().any(|n| Some(n) == me.as_ref()), "{me:?} is no other: {names:?}");
            }
            assert!(state.disks.iter().all(|d| d.used_by.as_ref() == d.also_open_for.as_ref().and_then(|o| o.first())));
            assert!(state.ejected.iter().all(|e| (e.held_by.is_none() || e.end == Ended::Busy) && (e.asked_by_other.is_none() || e.asked_by == AskedBy::Person)));
        }
        for disk in state.iter().flat_map(|s| &s.disks) {
            for v in &disk.volumes {
                let fits = match v.rest {
                    None => true,
                    Some(Rest::Soon) => v.state == VolumeState::Open && disk.closing.is_none(),
                    Some(Rest::Closed) => v.state == VolumeState::Closed && disk.closing.is_none(),
                };
                assert!(fits, "{v:?}");
            }
            let now = disk.taking_out.expect("always there").now;
            let is_used = disk.used_by.is_some() || disk.closing.is_some() || disk.volumes.iter().any(|v| matches!(v.state, VolumeState::Opening | VolumeState::Open | VolumeState::Closing));
            assert!(now == Safety::NotSafe || !is_used, "{now:?} in use: {disk:?}");
            let last = state.iter().flat_map(|s| &s.ejected).find(|e| e.attachment == disk.attachment);
            assert!(now != Safety::Safe || last.is_none_or(|e| e.end != Ended::Failed), "safe beside a failed eject: {disk:?}");
        }
        assert!(!self.world.borrow().cannot_say, "the process ends");
        // Everybody's file has one word for a disk, with a number that rises when the word
        // changes, and only then.
        for disk in state.iter().flat_map(|s| &s.disks) {
            let new = disk.taking_out.unwrap();
            for (whose, file) in &self.world.borrow().files {
                let old = file.disks.iter().find(|d| d.attachment == disk.attachment).and_then(|d| d.taking_out);
                assert!(old.is_none_or(|old| if old.now == new.now { old.since == new.since } else { old.since < new.since }), "the file of {whose}: {old:?}, then {new:?}");
            }
        }
        let mut world = self.world.borrow_mut();
        if let Some(time) = world.says_slowly.take() {
            tokio::time::resume();
            std::thread::sleep(time);
            tokio::time::pause();
        }
        let said = state.map_or("nothing".into(), |s| {
            let disks = s.disks.iter().map(|d| {
                let volumes: Vec<String> = d.volumes.iter().map(|v| format!("{:?}", v.state)).collect();
                format!("{}{}", if d.closing.is_some() { "ejecting " } else { "" }, volumes.join("+"))
            });
            disks.collect::<Vec<_>>().join(", ")
        });
        world.done.push(format!("{uid}: {said}"));
        match state {
            Some(state) => {
                if state.ejected.iter().any(|e| e.end == Ended::Failed) && world.kept_when_told.is_none() {
                    world.kept_when_told = world.kept.clone();
                }
                world.files.insert(uid, state.clone());
            }
            None => drop(world.files.remove(&uid)),
        }
    }
}

/// A stick with this number and these labels, one a volume: sda1, sda2.
fn stick(seq: u64, device: &str, labels: &[&str]) -> base::Disk {
    let volume = |(i, label): (usize, &&str)| Volume {
        place: i as u32 + 1,
        path: format!("{device}{}", i + 1),
        name: Name::of(label.as_bytes()),
        file_system: Some("exfat".into()),
        size: 500,
        content: Content::Files,
        is_locked: false,
        mounts: Vec::new(),
    };
    base::Disk {
        seq,
        device: device.into(),
        name: Name::of(b"Cruzer"),
        kind: Kind::Stick,
        size: 1000,
        switch: Some(device.into()),
        tray: None,
        is_machines: false,
        is_whole: true,
        is_of_last: false,
        volumes: labels.iter().enumerate().map(volume).collect(),
    }
}

/// A computer with Ann at the screen and Bob behind, and the service on it.
struct Trial {
    fake: Rc<Fake>,
    disks: Rc<Disks<Rc<Fake>>>,
}

impl Trial {
    fn new(disks: Vec<base::Disk>) -> Trial {
        let person = |uid, name: &str| Person { uid, name: name.into() };
        let people = People { signed_in: vec![person(ANN, "ann"), person(BOB, "bob")], at_screen: Some(ANN), ..People::default() };
        let world = World { disks, people, event: 1, kept: Some(Records::default()), ..World::default() };
        Trial::start(Rc::new(Fake { world: RefCell::new(world), changed: Notify::new(), began: Instant::now(), looks: Default::default(), process: Default::default() }))
    }

    /// The service starts, on a computer that is as it is. One that ran has ended, and
    /// its files are gone.
    fn start(fake: Rc<Fake>) -> Trial {
        let disks = Disks::new(fake.clone(), "boot".into());
        fake.world.borrow_mut().files.clear();
        fake.world.borrow_mut().number_of_process += 1;
        let before = fake.process.replace(Some(spawn_local(watch(disks.clone()))));
        before.into_iter().for_each(|p| p.abort());
        Trial { fake, disks }
    }

    /// Changes something, and lets the service hear of it.
    async fn change(&self, how: impl FnOnce(&mut World)) {
        how(&mut self.fake.world.borrow_mut());
        self.fake.changed.notify_one();
        sleep(Duration::from_millis(100)).await;
    }

    async fn open(&self, uid: u32, volume: &str) -> Reply {
        self.disks.open(uid, volume, false, &|| true).await
    }

    async fn open_to_rest(&self, uid: u32, volume: &str) -> Reply {
        self.disks.open(uid, volume, true, &|| true).await
    }

    /// One look does not have the disks, and the next one does.
    async fn misses(&self) {
        let all = std::mem::take(&mut self.fake.world.borrow_mut().disks);
        assert!(self.disks.look().await);
        self.fake.world.borrow_mut().disks = all;
        assert!(self.disks.look().await);
    }

    fn may_rest(&self, uid: u32, volume: &str, written: u64) -> Reply {
        self.disks.may_rest(uid, volume, written)
    }

    async fn eject(&self, uid: u32, disk: &str) -> Reply {
        self.disks.eject(uid, disk).await
    }

    fn eject_later(&self, uid: u32, disk: &str) -> JoinHandle<Reply> {
        let (disks, disk) = (self.disks.clone(), disk.to_owned());
        spawn_local(async move { disks.eject(uid, &disk).await })
    }

    /// It is begun, and this waits only until it is under way.
    async fn open_later(&self, uid: u32, volume: &str) -> JoinHandle<Reply> {
        let (disks, volume) = (self.disks.clone(), volume.to_owned());
        let open = spawn_local(async move { disks.open(uid, &volume, false, &|| true).await });
        sleep(Duration::from_millis(20)).await;
        open
    }

    fn file(&self, uid: u32) -> State {
        self.fake.world.borrow().files.get(&uid).cloned().unwrap_or_else(|| panic!("no file for {uid}"))
    }

    /// What was done since this was asked last.
    fn done(&self) -> Vec<String> {
        std::mem::take(&mut self.fake.world.borrow_mut().done)
    }

    /// What this person's file says of the first disk: whether it can be taken out,
    /// and since which number.
    fn taking_out(&self, uid: u32) -> (Safety, u64) {
        let said = self.file(uid).disks[0].taking_out.unwrap();
        (said.now, said.since)
    }

    fn states(&self, uid: u32) -> Vec<VolumeState> {
        self.file(uid).disks.iter().flat_map(|d| d.volumes.iter().map(|v| v.state)).collect()
    }
}

/// `run` with callers that never come: the tests call by themselves.
async fn watch(disks: Rc<Disks<Rc<Fake>>>) {
    let (_give, orders) = tokio::sync::mpsc::unbounded_channel();
    disks.run(orders).await;
}

fn trial<F: Future<Output = ()>>(what: impl FnOnce() -> F) {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().unwrap();
    LocalSet::new().block_on(&runtime, async { what().await });
}

fn opened(reply: Reply) -> (u64, String) {
    match reply {
        Reply::Opened { opening, folder, .. } => (opening, folder),
        other => panic!("not opened: {other:?}"),
    }
}

fn is_done(reply: &Reply) -> bool {
    matches!(reply, Reply::Ejected { .. })
}

fn has_failed(reply: &Reply) -> bool {
    matches!(reply, Reply::NotEjected { end: Ended::Failed, volumes: None, .. })
}

const fn refused(why: Refused) -> Reply {
    Reply::Refused(why)
}

#[test]
fn a_volume_is_opened_and_the_file_says_it_first() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY", "MORE"])]);
        t.change(|_| {}).await;
        assert_eq!(t.done(), ["1000: Closed+Closed", "1001: "]);
        let (first, folder) = opened(t.open(ANN, "boot-41-p1").await);
        assert_eq!(folder, "/run/media/ann/boot-41-p1-2");
        assert_eq!(t.done(), ["1000: Opening+Closed", "open sda1", "1000: Open+Closed"]);
        let volume = &t.file(ANN).disks[0].volumes[0];
        assert_eq!((volume.opening, volume.folder.as_deref(), volume.read_only), (Some(first), Some(folder.as_str()), None));
        // Once more: the same, and nothing happens.
        assert_eq!(opened(t.open(ANN, "boot-41-p1").await), (first, folder.clone()));
        assert_eq!(t.done(), Vec::<String>::new());
        // Closed and opened again: another number and another folder.
        t.fake.volume("sda1", |v| v.mounts.clear());
        t.change(|_| {}).await;
        let (second, other) = opened(t.open(ANN, "boot-41-p1").await);
        assert!(second > first && other != folder);
    });
}

/// Of the whole disk, before anything of it is opened, and for everybody.
#[test]
fn whether_it_can_be_taken_out() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY", "MORE"]) }]);
        t.change(|_| {}).await;
        let (now, first) = t.taking_out(ANN);
        assert_eq!(now, Safety::Safe, "nobody has opened it");
        // Two at the same moment: at each opening, `open` above looks at every file.
        let (one, two) = (t.open_later(ANN, "boot-41-p1").await, t.open_later(ANN, "boot-41-p2").await);
        let (now, second) = t.taking_out(ANN);
        assert!(now == Safety::NotSafe && second > first);
        opened(one.await.unwrap());
        opened(two.await.unwrap());
        // One of two is closed, and something else is plugged in: the same word, the same number.
        t.fake.volume("sda2", |v| v.mounts.clear());
        t.change(|w| w.disks.push(stick(42, "sdb", &["OTHER"]))).await;
        assert_eq!(t.taking_out(ANN), (Safety::NotSafe, second));
        // Whoever comes to the screen meanwhile finds it in use.
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        assert_eq!((t.taking_out(BOB), t.file(BOB).disks[0].used_by.as_deref()), ((Safety::NotSafe, second), Some("ann")));
        t.change(|w| w.people.at_screen = Some(ANN)).await;

        // `done` and the word come together.
        t.done();
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        let file = t.file(ANN);
        assert_eq!((file.ejected[0].end, file.ejected[0].power), (Ended::Done, Some(Power::On)));
        let (now, third) = t.taking_out(ANN);
        assert!(now == Safety::Safe && third > second);
        // The old end stays when it is used again. The word does not.
        opened(t.open(ANN, "boot-41-p1").await);
        assert_eq!(t.file(ANN).ejected[0].end, Ended::Done);
        let (now, fourth) = t.taking_out(ANN);
        assert!(now == Safety::NotSafe && fourth > third);
    });
}

/// All of its volumes are closed, and it is not safe.
#[test]
fn closed_is_not_written() {
    // An eject that failed: for whoever signs in after it, and after a new start of the service.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| (w.errors_at_close, w.people.signed_in[1].uid) = (1, 1002)).await;
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], Safety::NotKnown));
        t.change(|w| w.people = People { signed_in: vec![Person { uid: BOB, name: "bob".into() }], at_screen: Some(BOB), ..People::default() }).await;
        assert_eq!((t.states(BOB), t.file(BOB).ejected.len(), t.taking_out(BOB).0), (vec![VolumeState::Closed], 0, Safety::NotKnown));
        let before = t.taking_out(BOB).1;
        let t = Trial::start(t.fake.clone());
        t.change(|_| {}).await;
        assert_eq!((t.states(BOB), t.file(BOB).ejected.len(), t.taking_out(BOB).0), (vec![VolumeState::Closed], 0, Safety::NotKnown));
        assert!(t.taking_out(BOB).1 > before, "a new start never gives a number again");
        // What settles it: opened again, and an eject that ends `done`.
        t.change(|w| w.errors_at_close = 0).await;
        opened(t.open(BOB, "boot-41-p1").await);
        assert!(is_done(&t.eject(BOB, "boot-41").await));
    });
    // An opening that failed, and may have been open for a moment.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| w.loses_answer = true).await;
        assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::NotOpened);
        assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Failed], Safety::NotKnown));
        let t = Trial::start(t.fake.clone());
        t.change(|_| {}).await;
        assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], Safety::NotKnown));
    });
    // One that failed and was never open has changed nothing.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| w.refuses = true).await;
        assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::NotOpened);
        assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Failed], Safety::Safe));
    });
    // Nobody has opened it, and something else holds the disk at an eject: the word goes
    // by that end until one ends `done`, also over an opening that fails.
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        t.change(|w| w.is_used = true).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
        t.change(|w| (w.refuses, w.is_used) = (true, false)).await;
        assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::NotOpened);
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
        let t = Trial::start(t.fake.clone());
        t.change(|_| {}).await;
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown, "the next process knows of that end");
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
    });
    // Open only to be read, and an environment has a mount of its own of it: the volume
    // closes, and the disk is used still.
    trial(|| async {
        let mut at = base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) };
        at.volumes[0].is_locked = true;
        let t = Trial::new(vec![at]);
        t.change(|_| {}).await;
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.is_used = true).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], Safety::NotKnown));
        let t = Trial::start(t.fake.clone());
        t.change(|_| {}).await;
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
        t.change(|w| w.is_used = false).await;
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
    });
}

#[test]
fn who_may_not_and_what_cannot() {
    trial(|| async {
        let mut odd = stick(42, "sdb", &["", "", "ANOTHER"]);
        odd.volumes[0].content = Content::Encrypted;
        odd.volumes[1].content = Content::Unreadable;
        let machines = base::Disk { is_machines: true, ..stick(43, "sdc", &["RAID"]) };
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"]), odd, machines]);
        t.change(|_| {}).await;
        assert_eq!(t.file(ANN).disks.len(), 2);
        // Bob is behind: the same words, whether there is such a disk or not.
        for (disk, volume) in [("boot-41", "boot-41-p1"), ("boot-99", "boot-99-p1")] {
            assert_eq!(t.open(BOB, volume).await, refused(Refused::Behind));
            assert_eq!(t.eject(BOB, disk).await, refused(Refused::Behind));
            assert_eq!(t.open(1002, volume).await, refused(Refused::Behind), "signed in nowhere");
        }
        assert_eq!(t.open(ANN, "boot-42-p1").await, refused(Refused::Encrypted));
        assert_eq!(t.open(ANN, "boot-42-p2").await, refused(Refused::NotReadable));
        for gone in ["boot-41-p2", "boot-43-p1", "other-41-p1", "boot-41"] {
            assert_eq!(t.open(ANN, gone).await, refused(Refused::Gone), "{gone}");
        }
        assert_eq!(t.eject(ANN, "boot-43").await, refused(Refused::Gone));
        t.change(|w| w.people.is_locked = true).await;
        assert_eq!(t.open(ANN, "boot-41-p1").await, refused(Refused::Locked));
        t.change(|w| w.people.is_locked = false).await;
        assert!(t.done().iter().all(|d| d.starts_with("100")), "udisks was asked for nothing");

        // Open for Ann, also when Bob comes to the screen.
        opened(t.open(ANN, "boot-42-p3").await);
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        let bobs = t.file(BOB).disks;
        assert_eq!((bobs.len(), bobs[1].used_by.as_deref(), bobs[1].volumes[2].state, &bobs[1].volumes[2].folder), (2, Some("ann"), VolumeState::Closed, &None));
        // She keeps hers, and does not learn of others.
        assert_eq!(t.file(ANN).disks.len(), 1);
        opened(t.open(ANN, "boot-42-p3").await);
        assert!(matches!(t.eject(ANN, "boot-42").await, Reply::Ejected { .. }));
    });
}

#[test]
fn an_eject_says_so_first_and_done_last() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY", "MORE"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.done();
        let Reply::Ejected { eject, power, .. } = t.eject(ANN, "boot-41").await else { panic!() };
        assert_eq!(power, Power::Off);
        assert_eq!(t.done(), ["1000: ejecting Closing+Closed", "close sda1", "closed sda1", "1000: ejecting Closed+Closed", "flush sda", "off sda", "1000: "]);
        let file = t.file(ANN);
        let entry = &file.ejected[0];
        assert_eq!((entry.eject, entry.asked_by, entry.end, entry.power, entry.volumes.len()), (eject, AskedBy::Person, Ended::Done, Some(Power::Off), 2));
        // It goes from udisks' list later. Nobody took it out too early.
        t.change(|_| {}).await;
        assert_eq!(t.file(ANN).disks.len(), 0);
        t.change(|w| w.disks.clear()).await;
        assert_eq!(t.file(ANN).vanished, []);
        assert_eq!(t.eject(ANN, "boot-41").await, refused(Refused::Gone));
        // Bob saw nothing of it.
        assert_eq!((t.file(BOB).ejected.len(), t.file(BOB).vanished.len()), (0, 0));
    });
}

#[test]
fn a_volume_that_is_held_stays_as_it_was() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["DATA", "MORE"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        let before = opened(t.open(ANN, "boot-41-p2").await);
        // Let go in time.
        let soon = Instant::now() + Duration::from_millis(700);
        t.change(|w| w.held_until = BTreeMap::from([("sda1".into(), soon), ("sda2".into(), soon + Duration::from_secs(60))])).await;
        let began = Instant::now();
        let Reply::NotEjected { eject, end: Ended::Busy, volumes: Some(volumes), .. } = t.eject(ANN, "boot-41").await else { panic!() };
        assert!((LET_GO..LET_GO * 2).contains(&began.elapsed()));
        assert_eq!(volumes, ["boot-41-p2"]);
        assert_eq!(t.states(ANN), [VolumeState::Closed, VolumeState::Open]);
        assert_eq!(opened(t.open(ANN, "boot-41-p2").await), before, "never away");
        let file = t.file(ANN);
        assert_eq!((file.ejected[0].eject, file.ejected[0].end, &file.ejected[0].busy, file.ejected[0].power), (eject, Ended::Busy, &Some(volumes), None));
        assert!(!t.done().iter().any(|d| d.starts_with("flush") || d.starts_with("off")));
        // Again, when it is let go: the entry is the last one alone.
        sleep(Duration::from_secs(61)).await;
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::Ejected { .. }));
        assert_eq!(t.file(ANN).ejected.iter().map(|e| e.end).collect::<Vec<_>>(), [Ended::Done]);
    });
}

#[test]
fn a_long_writing_out_has_all_the_time_it_needs() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.writing = BTreeMap::from([("sda1".into(), Duration::from_secs(300))])).await;
        let (first, second) = (t.eject_later(ANN, "boot-41"), t.eject_later(ANN, "boot-41"));
        sleep(Duration::from_secs(100)).await;
        let written = |t: &Trial| t.file(ANN).disks[0].closing.clone().unwrap().written;
        let before = written(&t);
        sleep(Duration::from_secs(3)).await;
        assert!(written(&t) >= before + 20, "it says that it moves");
        assert_eq!(t.open(ANN, "boot-41-p1").await, refused(Refused::Closing));
        assert!(!first.is_finished());
        let (first, second) = (first.await.unwrap(), second.await.unwrap());
        assert!(matches!(first, Reply::Ejected { .. }));
        assert_eq!(first, second, "one eject, one number");
        assert_eq!(t.done().iter().filter(|d| *d == "close sda1").count(), 1);
    });
}

#[test]
fn done_is_the_disks_word_and_not_udisks() {
    let end = |before: fn(&mut World), at_eject: fn(&mut World)| {
        let out = Rc::new(RefCell::new(None));
        let to = out.clone();
        trial(|| async move {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            t.change(before).await;
            opened(t.open(ANN, "boot-41-p1").await);
            t.change(at_eject).await;
            let reply = t.eject(ANN, "boot-41").await;
            let file = t.file(ANN);
            let is_off = t.done().iter().any(|d| d.starts_with("off"));
            *to.borrow_mut() = Some((reply, file.ejected[0].end, is_off, file.vanished.first().map(|v| (v.was_open, v.was_writing))));
        });
        out.take().unwrap()
    };
    // Errors from before the opening are not this one's.
    assert!(matches!(end(|w| w.errors = 7, |_| {}), (Reply::Ejected { .. }, Ended::Done, true, None)));
    // Fewer than that is no count of the same thing.
    assert!(matches!(end(|w| w.errors = 7, |w| w.errors = 6), (Reply::NotEjected { end: Ended::Failed, .. }, Ended::Failed, false, None)));
    // A kind that never counts has the flush alone. One that did count has to say it still.
    assert!(matches!(end(|w| w.counts = Some(Count::Nothing), |_| {}), (Reply::Ejected { .. }, Ended::Done, true, None)));
    assert!(matches!(end(|_| {}, |w| w.counts = Some(Count::Nothing)), (Reply::NotEjected { end: Ended::Failed, .. }, Ended::Failed, false, None)));
    // It could not be read, at the opening, at the eject, or at both.
    let unread = |w: &mut World| w.counts = Some(Count::Unread);
    for (before, at_eject) in [(unread as fn(&mut World), (|w| w.counts = None) as fn(&mut World)), (|_| {}, unread), (unread, |_| {})] {
        assert!(matches!(end(before, at_eject), (Reply::NotEjected { end: Ended::Failed, .. }, Ended::Failed, false, None)));
    }
    // Closed, `ok`, and flushed: but the disk has failed to write.
    assert!(matches!(end(|_| {}, |w| w.errors_at_close = 1), (Reply::NotEjected { end: Ended::Failed, .. }, Ended::Failed, false, None)));
    // Something that is no volume uses it.
    assert!(matches!(end(|_| {}, |w| w.is_used = true), (Reply::NotEjected { end: Ended::Failed, .. }, Ended::Failed, false, None)));
    // Taken out in the middle, and udisks says `ok`.
    let gone = end(|_| {}, |w| {
        w.pulled.insert("sda1".into());
    });
    assert!(matches!(gone, (Reply::NotEjected { end: Ended::Gone, volumes: None, .. }, Ended::Gone, false, Some((true, Writing::Yes)))));
    // The same, and the list still has it at the end of the eject.
    let gone = end(|_| {}, |w| {
        w.pulled.insert("sda1".into());
        w.is_listed_on = true;
    });
    assert!(matches!(gone, (Reply::NotEjected { end: Ended::Gone, volumes: None, .. }, Ended::Gone, false, Some((true, Writing::Yes)))));
}

/// Between the disk's word and the decision, nobody else can write to it.
#[test]
fn it_is_decided_with_nobody_else_at_the_disk() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(!t.fake.world.borrow().was_alone.get());
        // (That it was let go before the switching off, the switching off looks at.)
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::Ejected { power: Power::Off, .. }));
        assert!(t.fake.world.borrow().was_alone.get());
    });
}

/// What an eject could not say is no truer after something else has been tried.
#[test]
fn an_opening_that_fails_leaves_the_account_as_it_was() {
    trial(|| async {
        let disk = |seq, device: &str| base::Disk { switch: None, ..stick(seq, device, &["HOLIDAY"]) };
        let t = Trial::new(vec![disk(41, "sda"), disk(42, "sdb"), disk(43, "sdc")]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.errors_at_close = 1).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        t.change(|w| (w.errors_at_close, w.refuses) = (0, true)).await;
        for (seq, volume) in [(41, "boot-41-p1"), (42, "boot-42-p1")] {
            assert_eq!(t.open(ANN, volume).await, Reply::NotOpened);
            assert_eq!(t.fake.world.borrow().kept_at_open.clone().unwrap().taken_over().get(seq), Account::Lost);
        }
        assert!(has_failed(&t.eject(ANN, "boot-41").await), "the failed opening is no new account");
        assert!(is_done(&t.eject(ANN, "boot-42").await), "nothing was ever open on it");
        // The process ends in the middle of the opening, and nothing was opened.
        t.change(|w| (w.kept, w.kept_at_open) = (w.kept_at_open.clone(), None)).await;
        let t = Trial::start(t.fake.clone());
        t.change(|_| {}).await;
        assert_eq!(t.open(ANN, "boot-42-p1").await, Reply::NotOpened);
        assert!(has_failed(&t.eject(ANN, "boot-42").await), "nor does the next one that fails say how that ended");
        // Opened to be read alone, nothing new can be lost. Of what was, somebody was told,
        // and it is a new account as any other opening that succeeds.
        t.change(|w| (w.refuses, w.refuses_writing) = (false, true)).await;
        for path in ["sda1", "sdc1"] {
            t.fake.volume(path, |v| v.file_system = Some("ntfs".into()));
        }
        t.change(|_| {}).await;
        for volume in ["boot-41-p1", "boot-43-p1"] {
            assert!(matches!(t.open(ANN, volume).await, Reply::Opened { read_only: Some(ReadOnly::NotClean), .. }));
        }
        t.change(|w| w.errors += 1).await;
        t.fake.volume("sda1", |v| v.mounts.clear());
        t.change(|_| {}).await;
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown, "that alone makes it no disk to take out");
        for disk in ["boot-41", "boot-43"] {
            assert!(is_done(&t.eject(ANN, disk).await), "{disk}");
        }
        t.change(|w| w.refuses_writing = false).await;
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(is_done(&t.eject(ANN, "boot-41").await));
    });
}

#[test]
fn a_volume_that_is_closed_again_at_once() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| w.closes_at_once = true).await;
        assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::NotOpened);
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown, "nobody has seen what was written to it");
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
    });
}

#[test]
fn a_disk_that_is_off_the_list_for_a_while() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.errors_at_close = 1).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        t.change(|w| w.disks[0] = stick(42, "sdb", &["MORE"])).await;
        assert_eq!(t.file(ANN).disks[0].attachment, "boot-42");
        t.change(|w| w.disks.push(stick(41, "sda", &["HOLIDAY"]))).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert!(is_done(&t.eject(ANN, "boot-42").await));
    });
}

/// The kernel says once that it could not write something. A card counts no
/// errors, so nothing else would tell.
#[test]
fn a_flush_that_failed() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "mmcblk0", &["EOS"]) }]);
        t.change(|w| w.counts = Some(Count::Nothing)).await;
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.flush_fails = true).await;
        for _ in 0..2 {
            assert!(has_failed(&t.eject(ANN, "boot-41").await));
        }
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(is_done(&t.eject(ANN, "boot-41").await));
    });
}

/// The system stops the writing to a volume, and no disk has counted an error.
#[test]
fn a_volume_that_stops_by_itself() {
    trial(|| async {
        let disks = [41, 42, 43].map(|seq| base::Disk { switch: None, ..stick(seq, ["sda", "sdb", "sdc"][seq as usize - 41], &["HOLIDAY"]) });
        let t = Trial::new(disks.to_vec());
        for volume in ["boot-41-p1", "boot-42-p1", "boot-43-p1"] {
            opened(t.open(ANN, volume).await);
        }
        let stop = |path: &str| t.fake.volume(path, |v| v.mounts[0].is_read_only = true);
        // No event tells it: the eject is the first to see it.
        stop("sda1");
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        // Taken out then, something may have been lost.
        stop("sdb1");
        t.change(|_| {}).await;
        t.change(|w| w.disks.retain(|d| d.seq != 42)).await;
        assert_eq!(t.file(ANN).vanished.iter().map(|v| (v.was_open, v.was_writing)).collect::<Vec<_>>(), [(true, Writing::NotKnown)]);
        // It stopped while no process of the service was there.
        stop("sdc1");
        let t = Trial::start(t.fake.clone());
        t.change(|_| {}).await;
        assert_eq!(t.file(ANN).disks[1].volumes[0].read_only, Some(ReadOnly::Fault));
        assert!(has_failed(&t.eject(ANN, "boot-43").await));
        // It has stopped before anybody looked at it for the first time.
        t.change(|w| (w.opens_to_read, w.disks[0]) = (true, base::Disk { switch: None, ..stick(44, "sda", &["HOLIDAY"]) })).await;
        assert!(matches!(t.open(ANN, "boot-44-p1").await, Reply::Opened { read_only: Some(ReadOnly::Fault), .. }));
        assert_eq!(t.fake.world.borrow().kept.as_ref().unwrap().get(44), Account::Lost, "at once");
        assert!(has_failed(&t.eject(ANN, "boot-44").await));
    });
    trial(|| async {
        // Taken out while an eject waits for its turn.
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY", "MORE"]) }]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.fake.volume("sda1", |v| v.mounts[0].is_read_only = true);
        t.change(|_| {}).await;
        let open = t.open_later(ANN, "boot-41-p2").await;
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(1)).await;
        t.change(|w| w.disks.clear()).await;
        assert_eq!(open.await.unwrap(), refused(Refused::Gone));
        assert!(matches!(eject.await.unwrap(), Reply::NotEjected { end: Ended::Gone, .. }));
        assert_eq!(t.file(ANN).vanished.iter().map(|v| (v.was_open, v.was_writing)).collect::<Vec<_>>(), [(true, Writing::Yes)]);
    });
    trial(|| async {
        // The same, beside one that is only read.
        let mut disk = base::Disk { switch: None, ..stick(41, "sda", &["FILM", "HOLIDAY"]) };
        disk.volumes[0].file_system = Some("iso9660".into());
        let t = Trial::new(vec![disk]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.fake.volume("sda2", |v| v.mounts = vec![Mount { person: "ann".into(), folder: "/run/media/ann/x".into(), is_read_only: true, is_view: false }]);
        t.change(|_| {}).await;
        // Closed again, it has still stopped.
        t.fake.volume("sda2", |v| v.mounts.clear());
        t.change(|_| {}).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        t.change(|w| w.disks.clear()).await;
        assert_eq!(t.file(ANN).vanished.iter().map(|v| (v.was_open, v.was_writing)).collect::<Vec<_>>(), [(false, Writing::NotKnown)]);
    });
    trial(|| async {
        // NTFS can be opened to be read alone, so a look in the middle of the opening does not
        // know it. Another volume is open to be written to.
        let mut disk = base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY", "WINDOWS"]) };
        disk.volumes[1].file_system = Some("ntfs".into());
        let t = Trial::new(vec![disk]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.opens_to_read = true).await;
        assert!(matches!(t.open(ANN, "boot-41-p2").await, Reply::Opened { read_only: Some(_), .. }));
        assert_eq!(t.fake.world.borrow().kept.as_ref().unwrap().get(41), Account::Lost, "at once");
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
    });
}

#[test]
fn what_stays_on_can_be_taken_out_as_well() {
    trial(|| async {
        // A card, whose reader stays, and a disc.
        let card = base::Disk { switch: None, kind: Kind::Card, ..stick(41, "sda", &["EOS"]) };
        let disc = base::Disk { switch: None, tray: Some("sr0".into()), kind: Kind::Optical, ..stick(42, "sr0", &["FILM"]) };
        let t = Trial::new(vec![card, disc]);
        opened(t.open(ANN, "boot-41-p1").await);
        for disk in ["boot-41", "boot-42"] {
            assert!(matches!(t.eject(ANN, disk).await, Reply::Ejected { power: Power::On, .. }));
        }
        assert_eq!(t.done().iter().filter(|d| d.starts_with("off") || d.starts_with("tray")).collect::<Vec<_>>(), ["tray sr0"]);
        assert_eq!(t.states(ANN), [VolumeState::Closed; 2]);
        // Opened once more, it is not ejected any more.
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.disks.clear()).await;
        assert_eq!(t.file(ANN).vanished.iter().map(|v| v.attachment.as_str()).collect::<Vec<_>>(), ["boot-41"]);
    });
}

#[test]
fn a_disk_that_was_pulled_out() {
    trial(|| async {
        let mut locked = stick(43, "sdc", &["C"]);
        locked.volumes[0].is_locked = true;
        let t = Trial::new(vec![stick(41, "sda", &["A"]), stick(42, "sdb", &["B"]), locked, stick(44, "sdd", &["D"])]);
        t.change(|_| {}).await;
        opened(t.open(ANN, "boot-42-p1").await);
        assert!(matches!(t.open(ANN, "boot-43-p1").await, Reply::Opened { read_only: Some(ReadOnly::Switch), .. }));
        t.change(|w| w.disks.retain(|d| d.seq == 44)).await;
        let was = |t: &Trial| t.file(ANN).vanished.iter().map(|v| (v.attachment.clone(), v.was_open, v.was_writing, v.during_sleep)).collect::<Vec<_>>();
        let is = [("boot-41", false, Writing::No, false), ("boot-42", true, Writing::NotKnown, false), ("boot-43", true, Writing::No, false)];
        assert_eq!(was(&t), is.map(|(a, o, w, s)| (a.to_owned(), o, w, s)));
        let file = t.file(ANN);
        assert!(file.vanished.windows(2).all(|w| w[0].vanished < w[1].vanished) && file.vanished[0].volumes[0].name == Name::of(b"A"));
        assert_eq!(t.file(BOB).vanished, []);
        // At the first look after a sleep: which looks saw it, that before it or this one.
        for (seq, before, now) in [(45, true, true), (46, true, false), (47, false, true)] {
            t.change(|w| w.people.is_sleeping = before).await;
            sleep(Duration::from_secs(60)).await;
            t.change(|w| (w.people.is_sleeping, w.disks) = (now, vec![stick(seq, "sdd", &["D"])])).await;
            t.change(|w| w.people.is_sleeping = false).await;
            sleep(Duration::from_secs(60)).await;
        }
        assert!(was(&t)[3..].iter().all(|v| v.3) && was(&t).len() == 6);
        // A while after one.
        t.change(|w| w.disks.clear()).await;
        assert!(!was(&t)[6].3);
        // Asleep and awake between two looks: only the login service's word tells it.
        for (seq, ago, during_sleep) in [(48, WAKING / 2, true), (49, WAKING * 2, false)] {
            t.change(|w| w.disks = vec![stick(seq, "sdd", &["D"])]).await;
            t.fake.world.borrow_mut().slept = Some(Instant::now());
            sleep(ago).await;
            t.change(|w| w.disks.clear()).await;
            assert_eq!(was(&t).last().unwrap().3, during_sleep, "{seq}");
        }
        // No more than twenty.
        for seq in 50..70 {
            t.change(|w| w.disks = vec![stick(seq, "sda", &["A"])]).await;
        }
        let file = t.file(ANN);
        assert_eq!((file.vanished.len(), file.vanished[0].attachment.as_str()), (20, "boot-49"));
    });
}

#[test]
fn what_somebody_leaves_open_is_closed_after_them() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        opened(t.open(BOB, "boot-41-p1").await);
        let let_go = Instant::now() + Duration::from_secs(20);
        t.change(|w| {
            w.held_until.insert("sda1".into(), let_go);
            w.people.signed_in.retain(|p| p.uid == ANN);
            w.people.at_screen = Some(ANN);
        })
        .await;
        assert!(!t.fake.world.borrow().files.contains_key(&BOB), "his file is gone");
        sleep(Duration::from_secs(10)).await;
        let disk = t.file(ANN).disks.remove(0);
        assert_eq!((disk.used_by.as_deref(), disk.volumes[0].state, disk.closing.as_ref().map(|c| c.asked_by)), (Some("bob"), VolumeState::Closed, Some(AskedBy::SignOut)));
        assert_eq!(t.open(ANN, "boot-41-p1").await, refused(Refused::Closing));
        // Whoever calls meanwhile hears how this one ends.
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::Ejected { eject, power: Power::On, asked_by_other: None } if eject == disk.closing.as_ref().unwrap().eject));
        let file = t.file(ANN);
        assert_eq!((file.ejected[0].eject, file.ejected[0].asked_by, file.ejected[0].end, file.ejected[0].power), (disk.closing.unwrap().eject, AskedBy::SignOut, Ended::Done, Some(Power::On)));
        assert_eq!((t.states(ANN), &file.disks[0].used_by), (vec![VolumeState::Closed], &None));
        opened(t.open(ANN, "boot-41-p1").await);
    });
}

/// Whatever keeps it open: no try follows at once, and with its person back
/// there is none any more.
#[test]
fn a_sign_out_that_cannot_close() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.held_until = BTreeMap::from([("sda1".into(), Instant::now() + Duration::from_secs(3600))])).await;
        t.done();
        let ann = t.fake.world.borrow().people.signed_in[0].clone();
        t.change(|w| {
            w.people.signed_in.remove(0);
            w.people.at_screen = Some(BOB);
        })
        .await;
        sleep(Duration::from_secs(40)).await;
        // Ten tries of a second each, three seconds apart; and in each of them again and again.
        let tries = t.done().iter().filter(|d| *d == "close sda1").count();
        assert!((90..=125).contains(&tries), "{tries}");
        // Something else keeps it: the next try waits as well.
        t.change(|w| {
            w.held_until.clear();
            w.refuses_closing = BTreeSet::from(["sda1".into()]);
        })
        .await;
        sleep(Duration::from_secs(90)).await;
        t.done();
        sleep(Duration::from_secs(230)).await;
        let tries = t.done().iter().filter(|d| *d == "close sda1").count();
        assert!((190..=210).contains(&tries), "ten times twenty seconds, and three between them: {tries}");
        assert_eq!(t.file(BOB).disks[0].closing.as_ref().map(|c| c.asked_by), Some(AskedBy::SignOut));
        t.change(|w| {
            w.people.signed_in.push(ann);
            w.people.at_screen = Some(ANN);
        })
        .await;
        sleep(Duration::from_secs(30)).await;
        t.done();
        sleep(Duration::from_secs(60)).await;
        assert_eq!(t.done(), Vec::<String>::new());
        assert_eq!(t.states(ANN), [VolumeState::Open]);
    });
}

/// Closed is not written. Only an eject that ended `done` says that everything is,
/// however long ago the last volume was closed.
#[test]
fn what_is_said_of_a_disk_with_nothing_open() {
    let of = |seq: u64| format!("boot-{seq}");
    let volume = |seq: u64| format!("boot-{seq}-p1");
    let device = |seq: u64| format!("sd{}", char::from(b'a' + (seq - 41) as u8));
    let last = |t: &Trial, seq: u64| {
        let file = t.file(ANN);
        let v = file.vanished.last().unwrap_or_else(|| panic!("nothing is said of {seq}"));
        assert_eq!(v.attachment, of(seq));
        (v.was_open, v.was_writing)
    };
    let pull = async |t: &Trial, seq: u64| {
        t.change(|w| w.disks.retain(|d| d.seq != seq)).await;
        last(t, seq)
    };
    // Another process of the service, on the same computer.
    let again = async |t: Trial| {
        let mut world = t.fake.world.take();
        world.files.clear();
        let t = Trial::start(Rc::new(Fake { world: RefCell::new(world), changed: Notify::new(), began: t.fake.began, looks: Default::default(), process: Default::default() }));
        t.change(|_| {}).await;
        t
    };
    let not_known = (false, Writing::NotKnown);
    trial(|| async {
        let t = Trial::new((41..=51).map(|seq| base::Disk { switch: None, ..stick(seq, &device(seq), &["HOLIDAY"]) }).collect());
        let to_read = |seq: u64| t.fake.volume(&format!("{}1", device(seq)), |v| v.file_system = Some("iso9660".into()));
        for seq in 41..=47 {
            opened(t.open(ANN, &volume(seq)).await);
            t.change(|w| w.flush_fails = true).await;
            assert!(has_failed(&t.eject(ANN, &of(seq)).await));
        }
        assert_eq!(pull(&t, 41).await, not_known, "at once");
        // While it is ejected once more, with nothing left to close.
        t.fake.world.borrow_mut().gone.insert(42);
        assert!(matches!(t.eject(ANN, "boot-42").await, Reply::NotEjected { end: Ended::Gone, .. }));
        assert_eq!(last(&t, 42), not_known);
        // Opened since, to be read alone: what was missing still is.
        to_read(43);
        opened(t.open(ANN, "boot-43-p1").await);
        assert_eq!(pull(&t, 43).await, (true, Writing::NotKnown));
        // A later one ended `done`, and it was opened again to be read alone.
        for seq in [44, 45] {
            opened(t.open(ANN, &volume(seq)).await);
            assert!(is_done(&t.eject(ANN, &of(seq)).await));
        }
        to_read(44);
        opened(t.open(ANN, "boot-44-p1").await);
        assert_eq!(pull(&t, 44).await, (true, Writing::No));
        // What it counts after that is nothing that was lost.
        t.change(|w| w.errors += 1).await;
        assert!(is_done(&t.eject(ANN, "boot-45").await));
        // Closed, and not by an eject.
        opened(t.open(ANN, "boot-48-p1").await);
        t.fake.volume(&format!("{}1", device(48)), |v| v.mounts.clear());
        t.change(|_| {}).await;
        assert_eq!(pull(&t, 48).await, not_known);
        // Its opening had begun.
        let open = t.open_later(ANN, "boot-49-p1").await;
        assert_eq!(pull(&t, 49).await, not_known);
        assert_eq!(open.await.unwrap(), refused(Refused::Gone));

        sleep(Duration::from_secs(600)).await;
        assert_eq!(pull(&t, 46).await, not_known, "ten minutes later");
        assert_eq!(pull(&t, 50).await, (false, Writing::No), "never opened");
        let t = again(t).await;
        assert_eq!(pull(&t, 47).await, not_known, "the service has started again");
        assert_eq!(pull(&t, 45).await, (false, Writing::No), "and that one was `done`");
        assert_eq!(pull(&t, 51).await, (false, Writing::No));
    });
}

/// The kernel takes a disk's partitions away first, and the disk after them.
#[test]
fn an_open_volume_that_goes_before_its_disk() {
    let disk = || base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY", "MORE", "MUSIC"]) };
    let with = |places: &[u32]| {
        let mut disk = disk();
        disk.volumes.retain(|v| places.contains(&v.place));
        if places.is_empty() {
            // As it is listed then.
            disk.volumes.push(Volume { place: 0, path: "sda".into(), name: None, file_system: None, content: Content::Unreadable, ..stick(41, "sda", &["-"]).volumes.remove(0) });
        }
        disk
    };
    let is = |t: &Trial| t.file(ANN).disks[0].volumes.iter().map(|v| (v.volume.clone(), v.state)).collect::<Vec<_>>();
    let was = |t: &Trial| t.file(ANN).vanished.iter().map(|v| (v.was_open, v.was_writing)).collect::<Vec<_>>();
    let open = |place: u32| (format!("boot-41-p{place}"), VolumeState::Open);
    let closed = |place: u32| (format!("boot-41-p{place}"), VolumeState::Closed);
    let not_known = [(true, Writing::NotKnown)];
    trial(|| async {
        let t = Trial::new(vec![disk()]);
        let (number, folder) = opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.disks = vec![with(&[])]).await;
        assert_eq!(is(&t), [open(1), closed(2), closed(3)]);
        assert_eq!(opened(t.open(ANN, "boot-41-p1").await), (number, folder), "not closed by anybody");
        t.change(|w| w.disks.clear()).await;
        assert_eq!(was(&t), not_known);
    });
    trial(|| async {
        // The others are as they are: closed, opened, and stopped by a fault.
        let t = Trial::new(vec![disk()]);
        opened(t.open(ANN, "boot-41-p1").await);
        opened(t.open(ANN, "boot-41-p2").await);
        let volumes = t.fake.world.borrow().disks[0].volumes.clone();
        t.change(|w| w.disks[0].volumes.retain(|v| v.place != 1)).await;
        assert_eq!(is(&t), [open(1), open(2), closed(3)]);
        opened(t.open(ANN, "boot-41-p3").await);
        t.fake.volume("sda2", |v| v.mounts[0].is_read_only = true);
        t.change(|_| {}).await;
        assert_eq!(t.file(ANN).disks[0].volumes[1].read_only, Some(ReadOnly::Fault));
        assert_eq!(t.fake.world.borrow().kept.as_ref().unwrap().get(41), Account::Lost);
        // The disk stays: that one was closed, and nothing has to tell it.
        let looks = t.fake.looks.get();
        sleep(GOES + READ_AGAIN).await;
        assert_eq!(is(&t), [open(2), open(3)]);
        assert!(t.fake.looks.get() > looks);
        let looks = t.fake.looks.get();
        sleep(GOES * 4).await;
        assert_eq!(t.fake.looks.get(), looks, "nor asked for ever");
        // Back on the list, and away once more: a time of its own.
        t.change(|w| w.disks[0].volumes = volumes.clone()).await;
        assert_eq!(is(&t), [open(1), open(2), closed(3)]);
        t.change(|w| w.disks[0].volumes.retain(|v| v.place != 1)).await;
        assert_eq!(is(&t)[0], open(1));
    });
    trial(|| async {
        // It was the only one that was open: what was written to it is not known.
        let t = Trial::new(vec![disk()]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.disks = vec![with(&[2])]).await;
        sleep(GOES + READ_AGAIN).await;
        assert_eq!(is(&t), [closed(2)]);
        t.change(|w| w.disks.clear()).await;
        assert_eq!(was(&t), [(false, Writing::NotKnown)]);
    });
    trial(|| async {
        // An eject in that moment ends, and says what it knows.
        let t = Trial::new(vec![disk()]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| (w.disks, w.flush_fails) = (vec![with(&[])], true)).await;
        assert_eq!(is(&t), [open(1), closed(2), closed(3)]);
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        t.change(|w| w.disks.clear()).await;
        assert_eq!(was(&t), [(false, Writing::NotKnown)]);
    });
}

/// It was open for a moment, or may have been, and nobody saw how.
#[test]
fn an_opening_that_was_closed_again() {
    type Step = fn(&mut World);
    let not_new: Step = |w| w.old_folder = true;
    let no_answer: Step = |w| w.loses_answer = true;
    let refused: Step = |w| w.refuses = true;
    let only_read: Step = |w| {
        w.old_folder = true;
        w.disks.iter_mut().for_each(|d| d.volumes[0].file_system = Some("iso9660".into()));
    };
    let not_clean: Step = |w| {
        w.old_folder = true;
        w.disks.iter_mut().for_each(|d| d.volumes[0].file_system = Some("ntfs".into()));
    };
    // How it failed, what a pull says then, and whether the count of errors matters.
    for (name, how, writing, is_counted) in [("not new", not_new, Writing::NotKnown, true), ("no answer", no_answer, Writing::NotKnown, true), ("refused", refused, Writing::No, false), ("only read", only_read, Writing::No, false), ("ntfs", not_clean, Writing::NotKnown, true)] {
        for was_ejected in [false, true] {
            trial(|| async move {
                let disks = [(41, "sda"), (42, "sdb"), (43, "sdc")].map(|(seq, device)| base::Disk { switch: None, ..stick(seq, device, &["HOLIDAY"]) });
                let t = Trial::new(disks.to_vec());
                for seq in [41, 42, 43] {
                    if was_ejected {
                        opened(t.open(ANN, &format!("boot-{seq}-p1")).await);
                        assert!(is_done(&t.eject(ANN, &format!("boot-{seq}")).await));
                    }
                }
                t.change(how).await;
                for seq in [41, 42, 43] {
                    assert_eq!(t.open(ANN, &format!("boot-{seq}-p1")).await, Reply::NotOpened, "{name}");
                }
                t.change(|w| w.disks.retain(|d| d.seq != 41)).await;
                let file = t.file(ANN);
                assert_eq!(file.vanished.iter().map(|v| (v.was_open, v.was_writing)).collect::<Vec<_>>(), [(false, writing)], "{name}, {was_ejected}");
                assert!(is_done(&t.eject(ANN, "boot-42").await), "{name}: nothing new was counted");
                t.change(|w| w.errors += 1).await;
                assert_eq!(has_failed(&t.eject(ANN, "boot-43").await), is_counted, "{name}");
            });
        }
    }
}

/// What was missing before it still is: the count from then stays.
#[test]
fn an_opening_that_was_closed_again_after_a_loss() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.errors += 1).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        t.change(|w| w.old_folder = true).await;
        assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::NotOpened);
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
    });
}

/// Ejected, and opened once more: it is not one that may be taken out any more.
#[test]
fn a_disk_that_goes_in_the_middle_of_its_next_opening() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        let open = t.open_later(ANN, "boot-41-p1").await;
        t.change(|w| w.disks.clear()).await;
        assert_eq!(open.await.unwrap(), refused(Refused::Gone));
        assert_eq!(t.file(ANN).vanished.iter().map(|v| (v.was_open, v.was_writing)).collect::<Vec<_>>(), [(false, Writing::NotKnown)]);
    });
}

/// The kernel says once that it could not write something. The process can end
/// before that is kept.
#[test]
fn an_end_right_after_the_flush() {
    trial(|| async {
        let disk = |seq, device: &str| base::Disk { switch: None, ..stick(seq, device, &["HOLIDAY"]) };
        let t = Trial::new(vec![disk(41, "sda"), disk(42, "sdb"), disk(43, "sdc")]);
        // As the next process would find it.
        let kept = |t: &Trial, seq| {
            t.fake.world.borrow().kept_at_flush.clone().unwrap().taken_over().get(seq)
        };
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.is_used = true).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert_eq!(kept(&t, 41), Account::Lost);
        // It was no error, only somebody at the disk: what was counted before holds.
        t.change(|w| w.is_used = false).await;
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.fake.world.borrow().kept.as_ref().unwrap().get(41), Account::Clean);
        // Where nothing was written, nothing can be lost. Something may use it still.
        assert!(is_done(&t.eject(ANN, "boot-42").await));
        assert_eq!(kept(&t, 42), Account::Closing(None));
        // The next process, of one that ended there.
        opened(t.open(ANN, "boot-43-p1").await);
        assert!(is_done(&t.eject(ANN, "boot-43").await));
        t.change(|w| w.kept = w.kept_at_flush.clone()).await;
        let mut world = t.fake.world.take();
        world.files.clear();
        let t = Trial::start(Rc::new(Fake { world: RefCell::new(world), changed: Notify::new(), began: t.fake.began, looks: Default::default(), process: Default::default() }));
        t.change(|_| {}).await;
        assert!(has_failed(&t.eject(ANN, "boot-43").await));
    });
}

/// Nothing was written before the eject, and something is while it waits.
#[test]
fn a_disk_that_something_else_opens_at_the_flush() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        t.change(|w| w.writes_until = Some(Instant::now() + Duration::from_millis(500))).await;
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(100)).await;
        let mount = Mount { person: "root".into(), folder: "/mnt".into(), is_read_only: false, is_view: false };
        t.fake.volume("sda1", |v| v.mounts = vec![mount.clone()]);
        t.change(|_| {}).await;
        t.fake.volume("sda1", |v| v.mounts.clear());
        t.change(|_| {}).await;
        assert!(has_failed(&eject.await.unwrap()));
    });
}

/// A disk goes while it writes out what it holds, and nothing was written to it.
#[test]
fn a_disk_that_goes_at_the_flush() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        t.change(|w| w.writes_until = Some(Instant::now() + Duration::from_millis(500))).await;
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(200)).await;
        t.change(|w| w.disks.clear()).await;
        assert!(matches!(eject.await.unwrap(), Reply::NotEjected { end: Ended::Gone, .. }));
        assert_eq!(t.file(ANN).vanished.iter().map(|v| (v.was_open, v.was_writing)).collect::<Vec<_>>(), [(false, Writing::No)]);
    });
}

/// A disk is there a moment before its partitions are.
#[test]
fn a_disk_whose_partitions_are_still_to_come() {
    // The same disk before any of them: as if nothing on it could be read.
    let early = |disk: &base::Disk| {
        let whole = Volume { place: 0, path: disk.device.clone(), name: None, file_system: None, content: Content::Unreadable, ..disk.volumes[0].clone() };
        base::Disk { is_whole: false, volumes: vec![whole], ..disk.clone() }
    };
    let is = |t: &Trial| t.file(ANN).disks.iter().map(|d| (d.attachment.clone(), d.volumes.iter().map(|v| v.state).collect::<Vec<_>>())).collect::<Vec<_>>();
    let said = |t: &Trial, seq: u64, state| assert_eq!(is(t), [(format!("boot-{seq}"), vec![state])], "{seq}");
    let disk = stick(41, "sda", &["HOLIDAY"]);
    trial(|| async {
        // It is not there before all of it is known.
        let t = Trial::new(vec![early(&disk)]);
        t.change(|_| {}).await;
        assert_eq!(is(&t), []);
        assert_eq!((t.open(ANN, "boot-41-p1").await, t.eject(ANN, "boot-41").await), (refused(Refused::Gone), refused(Refused::Gone)));
        t.change(|w| w.disks = vec![disk.clone()]).await;
        said(&t, 41, VolumeState::Closed);

        // Looked for once more: it stays as it was, and so does its number.
        let before = t.file(ANN);
        t.change(|w| w.disks = vec![early(&disk)]).await;
        assert_eq!(t.file(ANN), before);
        t.change(|w| w.disks = vec![disk.clone()]).await;
        assert_eq!(t.file(ANN), before);

        // Taken out in that moment: nobody has seen it.
        t.change(|w| w.disks = vec![early(&stick(42, "sda", &["MORE"]))]).await;
        let vanished = t.file(ANN).vanished.len();
        t.change(|w| w.disks.clear()).await;
        assert_eq!((is(&t), t.file(ANN).vanished.len()), (vec![], vanished));

        // They do not come, and nothing tells that: it is said all the same.
        t.change(|w| w.disks = vec![early(&stick(43, "sda", &["MORE"]))]).await;
        sleep(PARTS - Duration::from_millis(500)).await;
        assert_eq!(is(&t), []);
        sleep(READ_AGAIN + Duration::from_millis(500)).await;
        said(&t, 43, VolumeState::NotReadable);
        // And not taken back.
        t.change(|_| {}).await;
        said(&t, 43, VolumeState::NotReadable);
        let looks = t.fake.looks.get();
        sleep(PARTS * 4).await;
        assert_eq!(t.fake.looks.get(), looks, "nor asked for ever");

        // With nothing on it that anybody can read, there is nothing to wait for.
        t.change(|w| w.disks = vec![base::Disk { is_whole: true, ..early(&stick(44, "sda", &["MORE"])) }]).await;
        said(&t, 44, VolumeState::NotReadable);
    });
    trial(|| async {
        // A disc in a drive that stays: it is there before what is on it is. Till then
        // its drive tells what it told last, and it can take long to read the new one.
        let disc = |seq, label: &str| base::Disk { switch: None, tray: Some("sr0".into()), kind: Kind::Optical, ..stick(seq, "sr0", &[label]) };
        let named = |t: &Trial| t.file(ANN).disks.iter().map(|d| (d.attachment.clone(), d.volumes[0].name.clone())).collect::<Vec<_>>();
        let t = Trial::new(vec![]);
        for (seq, last, label) in [(41, "", "FILM"), (42, "FILM", "MUSIC")] {
            t.change(|w| w.disks = vec![base::Disk { is_whole: false, is_of_last: true, ..disc(seq, last) }]).await;
            let looks = t.fake.looks.get();
            sleep(PARTS * 10).await;
            assert_eq!((named(&t), t.fake.looks.get()), (vec![], looks), "{seq}: an event will tell it");
            // Then its own time begins.
            t.change(|w| w.disks = vec![early(&disc(seq, label))]).await;
            assert_eq!(named(&t), [], "{seq}");
            t.change(|w| w.disks = vec![disc(seq, label)]).await;
            assert_eq!(named(&t), [(format!("boot-{seq}"), Name::of(label.as_bytes()))]);
            assert_eq!(t.states(ANN), [VolumeState::Closed]);
        }
        // What somebody has open is told in any case.
        let mut open = disc(43, "FILM");
        open.is_of_last = true;
        open.volumes[0].mounts = vec![Mount { person: "ann".into(), folder: "/run/media/ann/x".into(), is_read_only: true, is_view: false }];
        t.change(|w| w.disks = vec![open]).await;
        assert_eq!(t.states(ANN), [VolumeState::Open]);
    });
    trial(|| async {
        // Another disk has come on its plug while it is looked at anew.
        let t = Trial::new(vec![disk.clone()]);
        t.change(|_| {}).await;
        t.change(|w| w.disks = vec![base::Disk { switch: None, ..early(&disk) }]).await;
        said(&t, 41, VolumeState::Closed);
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::Ejected { power: Power::On, .. }));
    });
    trial(|| async {
        // The last look comes just before the time is over, and ends after it.
        let t = Trial::new(vec![]);
        t.change(|_| {}).await;
        let began = Instant::now(); // of the change; the look comes the same time after each
        t.change(|w| w.disks = vec![early(&disk)]).await;
        sleep_until(began + PARTS - Duration::from_millis(5)).await;
        t.change(|w| (w.says_slowly, w.disks) = (Some(Duration::from_millis(20)), vec![early(&disk), stick(42, "sdb", &["MORE"])])).await;
        assert_eq!(t.file(ANN).disks.len(), 1);
        sleep(READ_AGAIN * 2).await;
        assert_eq!(t.file(ANN).disks.len(), 2);
    });
    trial(|| async {
        // In use, it is shown as it is: found open by a new process, and later.
        let t = Trial::new(vec![disk.clone()]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.disks[0].is_whole = false).await;
        let t = Trial::start(t.fake.clone());
        t.change(|_| {}).await;
        said(&t, 41, VolumeState::Open);
        t.fake.volume("sda1", |v| v.mounts[0].is_read_only = true);
        t.change(|_| {}).await;
        assert_eq!(t.file(ANN).disks[0].volumes[0].read_only, Some(ReadOnly::Fault));
        // Closed by somebody else meanwhile.
        t.fake.volume("sda1", |v| v.mounts.clear());
        t.change(|_| {}).await;
        said(&t, 41, VolumeState::Closed);
    });
}

/// A reader stays, and so does the last end of what was in it. Only a higher
/// number is a newer one.
#[test]
fn each_eject_has_a_higher_number() {
    trial(|| async {
        let mut t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["EOS"]) }]);
        let mut last = 0;
        for step in ["done", "done again", "busy", "failed", "failed again", "started again and failed", "done after it"] {
            if step == "started again and failed" {
                t = Trial::start(t.fake.clone());
                t.change(|_| {}).await;
                assert!(t.file(ANN).ejected.is_empty());
            }
            opened(t.open(ANN, "boot-41-p1").await);
            t.change(|w| {
                w.held_until = BTreeMap::from([("sda1".into(), Instant::now() + Duration::from_secs(if step == "busy" { 60 } else { 0 }))]);
                // (The process before did not see that closing end well. Nobody can tell.)
                w.refuses_closing = if step.starts_with("failed") { BTreeSet::from(["sda1".into()]) } else { BTreeSet::new() };
            })
            .await;
            let eject = match (t.eject(ANN, "boot-41").await, step) {
                (Reply::NotEjected { eject, end: Ended::Busy, .. }, "busy") | (Reply::NotEjected { eject, end: Ended::Failed, .. }, "failed" | "failed again" | "started again and failed") => eject,
                (Reply::Ejected { eject, .. }, _) if !step.ends_with("failed") && step != "failed again" && step != "busy" => eject,
                (reply, _) => panic!("{step}: {reply:?}"),
            };
            assert!(eject > last, "{step}");
            let ejected = t.file(ANN).ejected;
            assert_eq!(ejected.iter().map(|e| e.eject).collect::<Vec<_>>(), [eject], "{step}: and only the last is there");
            last = eject;
            if step == "busy" {
                sleep(Duration::from_secs(60)).await;
            }
        }
        // It stays when a volume is opened again: the disks say that.
        opened(t.open(ANN, "boot-41-p1").await);
        assert_eq!((t.states(ANN), t.file(ANN).ejected[0].end), (vec![VolumeState::Open], Ended::Done));
    });
}

/// Held and refused are two ends.
#[test]
fn why_a_volume_was_not_closed() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["DATA", "MORE"])]);
        for volume in ["boot-41-p1", "boot-41-p2"] {
            opened(t.open(ANN, volume).await);
        }
        t.change(|w| w.refuses_closing = BTreeSet::from(["sda1".into()])).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.states(ANN), [VolumeState::Open, VolumeState::Closed]);
        assert_eq!(t.file(ANN).ejected[0].busy, None);
        // One of each: only what is held is called so.
        opened(t.open(ANN, "boot-41-p2").await);
        t.change(|w| w.held_until = BTreeMap::from([("sda2".into(), Instant::now() + Duration::from_secs(60))])).await;
        let Reply::NotEjected { end: Ended::Busy, volumes: Some(volumes), .. } = t.eject(ANN, "boot-41").await else { panic!() };
        assert_eq!(volumes, ["boot-41-p2"]);
    });
}

#[test]
fn an_order_that_nobody_waits_for() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|_| {}).await;
        t.done();
        let caller = Arc::new(());
        let order = |wish, caller| Order { uid: ANN, wish, tell: sync_channel(1).0, caller, _place: Arc::default() };
        let (open, eject) = (|| Wish::Open { volume: "boot-41-p1".into(), rests: false }, || Wish::Eject { attachment: "boot-41".into() });
        for wish in [open(), eject()] {
            t.disks.clone().serve(order(wish, Weak::new())).await;
        }
        assert_eq!(t.done(), Vec::<String>::new());
        // They leave while it waits for its turn.
        let turn = t.disks.inner().disks[0].turn.clone();
        let before = turn.lock.lock().await;
        let waits = spawn_local(t.disks.clone().serve(order(open(), Arc::downgrade(&caller))));
        sleep(Duration::from_secs(1)).await;
        drop(caller);
        drop(before);
        waits.await.unwrap();
        assert_eq!(t.done(), Vec::<String>::new());
        // What has begun goes on.
        let caller = Arc::new(());
        let goes_on = spawn_local(t.disks.clone().serve(order(open(), Arc::downgrade(&caller))));
        sleep(Duration::from_millis(20)).await;
        drop(caller);
        goes_on.await.unwrap();
        assert_eq!(t.states(ANN), [VolumeState::Open]);
    });
}

#[test]
fn an_eject_goes_on_when_its_caller_signs_out() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        let let_go = Instant::now() + Duration::from_secs(8);
        t.change(|w| w.held_until = BTreeMap::from([("sda1".into(), let_go)])).await;
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(100)).await;
        t.change(|w| {
            w.people.signed_in.retain(|p| p.uid == BOB);
            w.people.at_screen = Some(BOB);
        })
        .await;
        let closing = t.file(BOB).disks[0].closing.clone().unwrap();
        assert_eq!(closing.asked_by, AskedBy::Person);
        let Reply::NotEjected { eject: first, end: Ended::Busy, .. } = eject.await.unwrap() else { panic!() };
        assert_eq!(first, closing.eject);
        // Then for the sign-out, with a number of its own.
        let closing = t.file(BOB).disks[0].closing.clone().unwrap();
        assert!(closing.eject > first && closing.asked_by == AskedBy::SignOut);
        sleep(Duration::from_secs(12)).await;
        let file = t.file(BOB);
        assert_eq!((file.ejected.len(), file.ejected[0].eject, file.ejected[0].end), (1, closing.eject, Ended::Done));
    });
}

#[test]
fn a_process_that_starts_finds_what_is_open() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        let (_, folder) = opened(t.open(ANN, "boot-41-p1").await);
        // The one before ended in the middle of something.
        t.fake.world.borrow_mut().files.clear();
        let t = Trial::start(t.fake.clone());
        t.change(|_| {}).await;
        assert_eq!(t.states(ANN), [VolumeState::Open]);
        assert_eq!(opened(t.open(ANN, "boot-41-p1").await).1, folder);
        assert_eq!(t.open(BOB, "boot-41-p1").await, refused(Refused::Behind));
        // Opened by nobody knows whom: nor is it known what the disk had counted then.
        t.fake.world.borrow_mut().kept = Some(Records::default());
        let t = Trial::start(t.fake.clone());
        t.change(|_| {}).await;
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::NotEjected { end: Ended::Failed, .. }));
        // Asked again, it is no truer that everything was written.
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::NotEjected { end: Ended::Failed, .. }));
        // A new opening is a new account.
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::Ejected { .. }));
    });
}

/// The next process knows what the disk had failed to do before the opening.
#[test]
fn an_end_in_the_middle_of_an_eject() {
    let end = |at_close: u64, is_kept: bool| {
        let out = Rc::new(RefCell::new(None));
        let to = out.clone();
        trial(|| async move {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            t.change(|w| w.errors = 3).await;
            opened(t.open(ANN, "boot-41-p1").await);
            assert_eq!(t.fake.world.borrow().kept_at_open.clone().unwrap().taken_over().get(41), Account::Lost, "kept before udisks is asked");
            assert_eq!(t.fake.world.borrow().kept.as_ref().unwrap().get(41), Account::Written(Count::Errors(3, 0)));
            // Closed, with the kernel still writing, and then the process ends.
            t.fake.volume("sda1", |v| v.mounts.clear());
            t.change(|w| (w.errors, w.writes_until) = (3 + at_close, Some(Instant::now() + Duration::from_secs(30)))).await;
            if !is_kept {
                t.fake.world.borrow_mut().kept = None;
            }
            let t = Trial::start(t.fake.clone());
            t.change(|_| {}).await;
            assert_eq!(t.states(ANN), [VolumeState::Closed]);
            let began = Instant::now();
            let reply = t.eject(ANN, "boot-41").await;
            assert!(began.elapsed() > Duration::from_secs(29), "not while the disk is still written to: {:?}", began.elapsed());
            *to.borrow_mut() = Some(reply);
            if !is_kept {
                // Nor by the process after that. A disk that comes now may have been there
                // before. An opening is a new account.
                let t = Trial::start(t.fake.clone());
                t.change(|w| w.disks.push(stick(42, "sdb", &["MORE"]))).await;
                for disk in ["boot-41", "boot-42"] {
                    assert!(has_failed(&t.eject(ANN, disk).await));
                }
                opened(t.open(ANN, "boot-42-p1").await);
                assert!(is_done(&t.eject(ANN, "boot-42").await));
            }
        });
        out.take().unwrap()
    };
    assert!(matches!(end(0, true), Reply::Ejected { .. }));
    assert!(matches!(end(1, true), Reply::NotEjected { end: Ended::Failed, .. }));
    // It cannot be read: whatever the disk counts now, it is not known to be all.
    for at_close in [0, 1] {
        assert!(matches!(end(at_close, false), Reply::NotEjected { end: Ended::Failed, .. }));
    }
}

/// An ordinary eject, and the process ends after the closing: at once, or when the disk
/// was asked. What was lost has to be said once, also over the next opening.
#[test]
fn a_loss_at_an_eject_that_was_cut_off() {
    trial(|| async {
        for at_close in [true, false] {
            let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
            opened(t.open(ANN, "boot-41-p1").await);
            t.change(|w| w.errors_at_close = 1).await;
            assert!(has_failed(&t.eject(ANN, "boot-41").await));
            let kept = if at_close { t.fake.world.borrow().kept_at_close.clone() } else { t.fake.world.borrow().kept_at_flush.clone() };
            let t = t.starts_with(kept).await;
            assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], Safety::NotKnown));
            t.change(|w| w.errors_at_close = 0).await;
            opened(t.open(ANN, "boot-41-p1").await);
            assert!(has_failed(&t.eject(ANN, "boot-41").await), "{at_close}: nobody was told");
            opened(t.open(ANN, "boot-41-p1").await);
            assert!(is_done(&t.eject(ANN, "boot-41").await), "{at_close}: now somebody was");
        }
    });
}

/// One look misses the disk while an eject waits for the last of it. What that eject still
/// finds out comes too late to say anything good of the disk.
#[test]
fn the_end_of_a_closing_that_lost_its_disk() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.fake.world.borrow_mut().writes_until = Some(Instant::now() + Duration::from_secs(3));
        let first = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(500)).await;
        t.misses().await;
        // Opened again: that waits for the end of the eject. Then the system stops the writing.
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(first.is_finished());
        assert!(matches!(first.await.unwrap(), Reply::NotEjected { end: Ended::Gone, .. }));
        t.fake.volume("sda1", |v| v.mounts[0].is_read_only = true);
        t.change(|_| {}).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
    });
    // The kernel says once that it could not write something. It says it to that eject.
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "mmcblk0", &["EOS"]) }]);
        t.change(|w| w.counts = Some(Count::Nothing)).await;
        opened(t.open(ANN, "boot-41-p1").await);
        t.fake.world.borrow_mut().writes_until = Some(Instant::now() + Duration::from_secs(3));
        let first = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(500)).await;
        t.misses().await;
        t.change(|w| w.flush_fails = true).await;
        assert!(matches!(first.await.unwrap(), Reply::NotEjected { end: Ended::Gone, .. }));
        assert!(!t.fake.world.borrow().flush_fails);
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
    });
}

/// One of two volumes is closed, with a loss, and the other one is held. The answer says
/// only that, so the loss has to be said by the next eject.
#[test]
fn a_loss_at_an_eject_that_was_busy() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY", "WORK"]) }]);
        opened(t.open(ANN, "boot-41-p1").await);
        opened(t.open(ANN, "boot-41-p2").await);
        t.change(|w| (w.errors_at_close, w.held_until) = (1, [("sda2".into(), Instant::now() + Duration::from_secs(3600))].into())).await;
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::NotEjected { end: Ended::Busy, .. }));
        t.fake.volume("sda2", |v| v.mounts.clear());
        t.change(|w| (w.errors_at_close, w.held_until) = (0, BTreeMap::new())).await;
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
    });
}

/// An eject waits for an opening, which fails and leaves everything as it was. That the
/// eject has begun is no part of that.
#[test]
fn an_eject_that_waits_for_an_opening_that_fails() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        t.change(|w| (w.refuses, w.opening) = (true, [("sda1".into(), Duration::from_secs(1))].into())).await;
        let open = t.open_later(ANN, "boot-41-p1").await;
        sleep(Duration::from_millis(100)).await;
        t.fake.world.borrow_mut().holds_slowly = Duration::from_secs(5);
        let eject = t.eject_later(ANN, "boot-41");
        assert_eq!(open.await.unwrap(), Reply::NotOpened);
        sleep(Duration::from_secs(1)).await;
        // The process ends before that eject has.
        assert!(!eject.is_finished());
        eject.abort();
        let kept = t.fake.world.borrow().kept.clone();
        let t = t.starts_with(kept).await;
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
    });
    // A look has missed the disk during that opening. What the eject has kept stays, so a
    // process that ends at the flush leaves it to the next one.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY", "WORK"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| (w.refuses, w.opening) = (true, [("sda2".into(), Duration::from_secs(5))].into())).await;
        let open = t.open_later(ANN, "boot-41-p2").await;
        t.misses().await;
        let eject = t.eject_later(ANN, "boot-41");
        assert_eq!(open.await.unwrap(), Reply::Refused(Refused::Gone));
        assert!(is_done(&eject.await.unwrap()));
        let kept = t.fake.world.borrow().kept_at_flush.clone();
        assert_eq!(kept.unwrap().get(41), Account::Closing(Some(Count::Errors(0, 0))));
    });
}

/// udisks closes what has the name. Another card can have it between two tries.
#[test]
fn a_closing_does_not_reach_another_card() {
    fn other(w: &mut World) {
        let mut card = base::Disk { kind: Kind::Card, switch: None, ..stick(42, "sda", &["OTHER"]) };
        card.volumes[0].mounts = vec![Mount { person: "ann".into(), folder: "/run/media/ann/other".into(), is_read_only: false, is_view: false }];
        (w.disks[0], w.held_until) = (card, BTreeMap::new());
    }
    let is_open = |t: &Trial| !t.fake.world.borrow().disks[0].volumes[0].mounts.is_empty();
    trial(|| async {
        let t = Trial::new(vec![base::Disk { kind: Kind::Card, switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.held_until = [("sda1".into(), Instant::now() + Duration::from_secs(60))].into()).await;
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(350)).await;
        other(&mut t.fake.world.borrow_mut());
        assert!(matches!(eject.await.unwrap(), Reply::NotEjected { end: Ended::Gone, .. }));
        assert!(is_open(&t));
    });
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().after_hold = Some(other);
        t.rest().await;
        assert!(is_open(&t) && !t.was_closed());
    });
}

/// A stick with a switch against writing, of which nobody could look how something ended:
/// nothing can have been lost.
#[test]
fn an_account_of_what_is_only_read() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..locked(41, "sda", &["HOLIDAY"]) }]);
        t.change(|w| w.refuses = true).await;
        let open = t.open_later(ANN, "boot-41-p1").await;
        t.change(|w| w.is_lost = true).await;
        assert_eq!(open.await.unwrap(), Reply::NotKnown);
        t.change(|w| (w.is_lost, w.refuses) = (false, false)).await;
        sleep(READ_AGAIN * 2).await;
        // (udisks has said that it opened nothing.)
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
    });
}

/// A good disk can count an error for a sleep, with nothing lost. That cannot be
/// told from a lost one, so it is no `done`; but the file says what may be why.
#[test]
fn a_sleep_with_something_open() {
    type Step = fn(&mut World);
    let one_more: Step = |w| w.errors += 1;
    // Whether it slept, what else happened, and what the entry says.
    let cases: [(&str, bool, Step, Option<bool>); 6] = [
        ("one more, and a sleep", true, one_more, Some(true)),
        ("one more, and none", false, one_more, None),
        ("one less", true, |w| w.errors -= 1, None),
        ("it cannot be read any more", true, |w| w.counts = Some(Count::Unread), None),
        ("the disk did not take all of it", true, |w| (w.errors, w.flush_fails) = (w.errors + 1, true), None),
        ("something uses it", true, |w| (w.errors, w.is_used) = (w.errors + 1, true), None),
    ];
    for (name, has_slept, step, is) in cases {
        trial(|| async move {
            let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
            // One before the opening is none since.
            t.change(|w| (w.errors, w.slept) = (3, Some(Instant::now()))).await;
            opened(t.open(ANN, "boot-41-p1").await);
            sleep(Duration::from_secs(60)).await;
            if has_slept {
                t.fake.world.borrow_mut().slept = Some(Instant::now());
            }
            t.change(step).await;
            assert!(has_failed(&t.eject(ANN, "boot-41").await), "{name}");
            assert_eq!(t.file(ANN).ejected[0].after_sleep, is, "{name}");
            // Ejected once more, with nothing opened: no other word.
            assert!(has_failed(&t.eject(ANN, "boot-41").await), "{name}");
            assert_eq!(t.file(ANN).ejected[0].after_sleep, is, "{name}, once more");
            // Opened and ejected again, as the interface says.
            t.change(|w| w.is_used = false).await;
            t.fake.world.borrow_mut().counts = None;
            opened(t.open(ANN, "boot-41-p1").await);
            assert!(is_done(&t.eject(ANN, "boot-41").await), "{name}");
            assert_eq!(t.file(ANN).ejected[0].after_sleep, None);
        });
    }
    // One more is counted, and then something else speaks against the disk: the system stops
    // the writing. Then the same in an account after one that had only counted more.
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        for (has_stopped, is) in [(true, None), (false, Some(true))] {
            opened(t.open(ANN, "boot-41-p1").await);
            t.change(|w| (w.errors, w.slept) = (w.errors + 1, Some(Instant::now()))).await;
            sleep(FAULTS * 2).await;
            t.fake.volume("sda1", |v| v.mounts[0].is_read_only = has_stopped);
            t.change(|_| {}).await;
            assert!(has_failed(&t.eject(ANN, "boot-41").await));
            assert_eq!(t.file(ANN).ejected[0].after_sleep, is);
        }
        t.change(|w| w.opens_to_read = true).await;
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.slept = Some(Instant::now())).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.file(ANN).ejected[0].after_sleep, None, "it had stopped at its opening");
    });
}

/// A disk counts what a program asks it and it does not know. That is no writing that
/// was lost, if none was under way. In every other case, the count decides, and for good.
#[test]
fn a_question_that_a_disk_does_not_know() {
    type Step = fn(&mut World);
    const LOOK: Duration = Duration::from_millis(1100);
    const QUIET: [u64; 3] = [5; 3];
    let asked: Step = |w| w.errors += 1;
    let wrote: Step = |w| w.still.iter_mut().for_each(|s| s[0] += 1);
    let lost: Step = |w| {
        w.errors += 1;
        w.still.iter_mut().for_each(|s| s[0] += 1);
    };
    let flush_lost: Step = |w| {
        w.errors += 1;
        w.still.iter_mut().for_each(|s| s[2] += 1);
    };
    let gave_back: Step = |w| {
        w.errors += 1;
        w.still.iter_mut().for_each(|s| s[1] += 1);
    };
    let busy: Step = |w| w.still = None;
    let quiet: Step = |w| w.still = Some(QUIET);
    let none: Step = |_| {};
    let uncounted: Step = |w| w.counts = Some(Count::Unread);
    let counted: Step = |w| w.counts = None;
    let fewer: Step = |w| w.errors -= 1;
    let asked_from_memory: Step = |w| (w.errors, w.has_memory) = (w.errors + 1, false);
    // Each step, a look after it, whether the disk has a memory of its own, and whether the
    // eject ends `done`.
    let cases: [(&str, Vec<Step>, bool, bool); 18] = [
        ("asked while nothing is written", vec![asked], false, true),
        ("more than once", vec![asked, none, asked, wrote, none, none, none, asked], false, true),
        ("asked right after something was written", vec![wrote, asked], false, true),
        ("a writing that was lost", vec![lost], false, false),
        ("the same, and asked later", vec![lost, none, none, asked], false, false),
        ("asked, and a writing was lost later", vec![asked, none, lost], false, false),
        ("a flush that failed for somebody else", vec![flush_lost], false, false),
        ("blocks that were not given back", vec![gave_back], false, false),
        // Nothing but the look in between says that something was on its way.
        ("asked while something is on its way", vec![busy, asked, quiet], false, false),
        ("asked right after that", vec![busy, quiet, asked], false, true),
        ("counted by the time that it is over", vec![busy, |w| (w.errors, w.still) = (w.errors + 1, Some(QUIET))], false, false),
        ("it does not say any more what it counts", vec![uncounted], false, false),
        ("and later it does", vec![uncounted, counted], false, false),
        ("fewer than before", vec![fewer], false, false),
        ("and then as many as before", vec![fewer, asked], false, false),
        ("one was lost, and it counts anew", vec![lost, fewer], false, false),
        // It can be of anything that was written before.
        ("one with a memory", vec![none, asked], true, false),
        ("one that had it at the last look", vec![asked_from_memory], true, false),
    ];
    for (name, steps, has_memory, is_whole) in cases {
        trial(|| async move {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            t.change(|w| (w.errors, w.has_memory, w.still) = (3, has_memory, Some(QUIET))).await;
            opened(t.open(ANN, "boot-41-p1").await);
            sleep(3 * LOOK).await;
            for step in steps {
                step(&mut t.fake.world.borrow_mut());
                sleep(LOOK).await;
            }
            sleep(LOOK).await;
            let reply = t.eject(ANN, "boot-41").await;
            assert_eq!((is_done(&reply), has_failed(&reply)), (is_whole, !is_whole), "{name}");
        });
    }
}

/// Between an opening and the next look, and between the last look and an eject, a question
/// is left out too: an opening ends and an eject
/// begins with a look of its own. A writing that was lost then is not.
#[test]
fn a_question_between_two_looks() {
    type Step = fn(&mut World);
    let asked: Step = |w| w.errors += 1;
    let lost: Step = |w| {
        w.errors += 1;
        w.still.iter_mut().for_each(|s| s[0] += 1);
    };
    // What happens right after the opening, what right before the eject, and whether it
    // ends `done`.
    let cases: [(&str, Option<Step>, Option<Step>, bool); 4] = [
        ("asked right after the opening", Some(asked), None, true),
        ("asked right before the eject", None, Some(asked), true),
        ("lost right after the opening", Some(lost), None, false),
        ("lost right before the eject", None, Some(lost), false),
    ];
    for (name, after_opening, before_eject, is_whole) in cases {
        trial(|| async move {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            t.change(|w| w.still = Some([5; 3])).await;
            opened(t.open(ANN, "boot-41-p1").await);
            if let Some(step) = after_opening {
                step(&mut t.fake.world.borrow_mut());
            }
            // Between two looks, not at one.
            sleep(Duration::from_millis(4500)).await;
            if let Some(step) = before_eject {
                step(&mut t.fake.world.borrow_mut());
            }
            let reply = t.eject(ANN, "boot-41").await;
            assert_eq!((is_done(&reply), has_failed(&reply)), (is_whole, !is_whole), "{name}");
        });
    }
}

/// What was asked while no process of the service looked is not known to be only that.
#[test]
fn a_question_that_nobody_can_place() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| w.still = Some([5; 3])).await;
        opened(t.open(ANN, "boot-41-p1").await);
        sleep(Duration::from_secs(4)).await;
        t.fake.world.borrow_mut().errors += 1;
        let t = Trial::start(t.fake.clone());
        sleep(Duration::from_secs(4)).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
    });
}

/// Seen while it was open. It closes by itself then, and is opened again before anybody
/// was told.
#[test]
fn a_loss_that_nobody_closed() {
    type Step = fn(&mut World);
    let lost: Step = |w| w.errors += 1;
    let stopped: Step = |w| w.disks[0].volumes[0].mounts[0].is_read_only = true;
    trial(|| async {
        for what in [lost, stopped] {
            let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
            opened(t.open(ANN, "boot-41-p1").await);
            t.change(what).await;
            sleep(Duration::from_secs(2)).await;
            t.fake.volume("sda1", |v| v.mounts.clear());
            t.change(|_| {}).await;
            opened(t.open(ANN, "boot-41-p1").await);
            assert!(has_failed(&t.eject(ANN, "boot-41").await));
            opened(t.open(ANN, "boot-41-p1").await);
            assert!(is_done(&t.eject(ANN, "boot-41").await));
        }
    });
}

/// A drive counts what it is asked and does not know. Errors are looked at from
/// the first volume on that can be written to.
#[test]
fn where_nothing_can_be_written_nothing_is_lost() {
    trial(|| async {
        let film = |v: &mut Volume| v.file_system = Some("iso9660".into());
        let mut disks = vec![stick(41, "sda", &["FILM"]), stick(42, "sdb", &["SWITCH"]), stick(43, "sdc", &["FILM", "MORE"]), stick(44, "sdd", &["FILM"]), stick(45, "sde", &["NEVER"])];
        film(&mut disks[0].volumes[0]);
        disks[1].volumes[0].is_locked = true;
        film(&mut disks[2].volumes[0]);
        film(&mut disks[3].volumes[0]);
        let t = Trial::new(disks);
        t.change(|w| w.errors_at_close = 1).await;
        for disk in ["boot-41", "boot-42", "boot-43", "boot-44"] {
            assert!(matches!(t.open(ANN, &format!("{disk}-p1")).await, Reply::Opened { read_only: Some(_), .. }));
        }
        // These count from the second one, which is for writing.
        t.change(|w| w.errors = 5).await;
        opened(t.open(ANN, "boot-43-p2").await);
        assert_eq!(t.fake.world.borrow().kept.as_ref().unwrap().get(43), Account::Written(Count::Errors(5, 0)));
        // And here somebody made it one for writing.
        t.fake.volume("sdd1", |v| v.mounts[0].is_read_only = false);
        t.change(|_| {}).await;
        for (disk, is_whole) in [("boot-41", true), ("boot-42", true), ("boot-43", false), ("boot-44", false)] {
            let reply = t.eject(ANN, disk).await;
            assert_eq!(matches!(reply, Reply::Ejected { .. }), is_whole, "{disk}: {reply:?}");
        }
        // Never opened, whatever it has counted.
        assert!(matches!(t.eject(ANN, "boot-45").await, Reply::Ejected { .. }));
    });
}

/// The disk is off the list before the call that switched it off has ended.
#[test]
fn a_disk_that_goes_at_once() {
    trial(|| async {
        let disc = base::Disk { switch: None, tray: Some("sr0".into()), kind: Kind::Optical, ..stick(42, "sr0", &["FILM"]) };
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"]), disc]);
        t.change(|w| w.goes_at_once = true).await;
        for (disk, how) in [("boot-41", Power::Off), ("boot-42", Power::On)] {
            opened(t.open(ANN, &format!("{disk}-p1")).await);
            assert!(matches!(t.eject(ANN, disk).await, Reply::Ejected { power, .. } if power == how));
            let file = t.file(ANN);
            let last = file.ejected.last().map(|e| (e.attachment.as_str(), e.end, e.power));
            assert_eq!(last, Some((disk, Ended::Done, Some(how))));
            assert!(!file.disks.iter().any(|d| d.attachment == disk) && file.vanished.is_empty());
        }
    });
}

#[test]
fn not_known_is_no_file_and_no_call() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        let before = opened(t.open(ANN, "boot-41-p1").await);
        t.done();
        t.change(|w| w.is_lost = true).await;
        assert_eq!(t.done(), ["1000: nothing", "1001: nothing"]);
        assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::Unavailable(Unavailable::NotRunning));
        assert_eq!(t.eject(ANN, "boot-41").await, Reply::Unavailable(Unavailable::NotRunning));
        // Back, by itself.
        t.fake.world.borrow_mut().is_lost = false;
        sleep(READ_AGAIN * 2).await;
        assert_eq!(t.states(ANN), [VolumeState::Open]);
        assert_eq!(opened(t.open(ANN, "boot-41-p1").await), before);
        // Also when it was a call that found it so, and nothing else happens.
        t.fake.world.borrow_mut().is_lost = true;
        assert_eq!(t.eject(ANN, "boot-41").await, Reply::Unavailable(Unavailable::NotRunning));
        t.fake.world.borrow_mut().is_lost = false;
        sleep(READ_AGAIN * 2).await;
        assert_eq!(t.states(ANN), [VolumeState::Open]);
        // Lost in the middle of an eject, for a while and for good.
        t.change(|w| w.writing = BTreeMap::from([("sda1".into(), Duration::from_secs(5))])).await;
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_secs(1)).await;
        t.change(|w| w.is_lost = true).await;
        sleep(Duration::from_secs(8)).await;
        assert!(!eject.is_finished());
        t.fake.world.borrow_mut().is_lost = false;
        assert!(matches!(eject.await.unwrap(), Reply::Ejected { .. }));
    });
}

#[test]
fn an_opening_that_fails() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| w.refuses = true).await;
        assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::NotOpened);
        assert_eq!(t.states(ANN), [VolumeState::Failed]);
        // Ann's try, not Bob's. Bob may, and the disk can be ejected.
        t.change(|w| (w.refuses, w.people.at_screen) = (false, Some(BOB))).await;
        assert_eq!((t.states(BOB), &t.file(BOB).disks[0].used_by), (vec![VolumeState::Closed], &None));
        // A folder that is not a new one is not given out.
        t.change(|w| w.old_folder = true).await;
        t.done();
        assert_eq!(t.open(BOB, "boot-41-p1").await, Reply::NotOpened);
        assert_eq!(t.done(), ["1001: Opening", "open sda1", "close sda1", "closed sda1", "1001: Failed"]);
        t.change(|w| w.old_folder = false).await;
        opened(t.open(BOB, "boot-41-p1").await);
        t.eject(BOB, "boot-41").await;
        // Whether a folder is a new one cannot be told.
        t.change(|w| (w.disks, w.no_event) = (vec![stick(42, "sda", &["HOLIDAY"])], true)).await;
        t.done();
        assert_eq!(t.open(BOB, "boot-42-p1").await, Reply::NotOpened);
        assert_eq!(t.done(), ["1001: Opening", "1001: Failed"]);
    });
    // Something else is open by then, for somebody who has signed out. Nothing was counted for
    // it, so its closing does not make the disk a safe one.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY", "WORK"])]);
        t.change(|w| (w.refuses, w.opening) = (true, [("sda1".into(), Duration::from_secs(2))].into())).await;
        let open = t.open_later(ANN, "boot-41-p1").await;
        t.change(|w| w.disks[0].volumes[1].mounts = vec![Mount { person: "ann".into(), folder: "/run/media/ann/other".into(), is_read_only: false, is_view: false }]).await;
        t.change(|w| {
            w.people.signed_in.retain(|p| p.uid == BOB);
            (w.people.at_screen, w.errors_at_close) = (Some(BOB), 1);
        })
        .await;
        t.done();
        open.await.unwrap();
        sleep(Duration::from_secs(5)).await;
        let done: Vec<String> = t.done().into_iter().filter(|d| !d.starts_with("100")).collect();
        assert_eq!(done, ["close sda2", "closed sda2", "flush sda"]);
        assert_eq!(t.taking_out(BOB).0, Safety::NotKnown);
    });
}

/// Its folder is not given to anybody, also when it cannot be closed again.
#[test]
fn an_opening_that_fails_and_stays_open() {
    type Step = fn(&mut World);
    let cases: [(&str, Step, Step); 3] = [
        ("not a new folder", |w| w.old_folder = true, |w| w.old_folder = false),
        ("no answer", |w| w.loses_answer = true, |w| w.loses_answer = false),
        ("nobody can say whether it is new", |w| w.old_folder = true, |_| {}),
    ];
    for (name, before, after) in cases {
        for held in [700, 60_000] {
            trial(|| async move {
                let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
                t.change(before).await;
                t.change(|w| w.held_until = BTreeMap::from([("sda1".into(), Instant::now() + Duration::from_millis(held))])).await;
                assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::NotOpened, "{name}");
                let volume = t.file(ANN).disks[0].volumes.remove(0);
                assert_eq!((volume.state, volume.folder, volume.opening), (VolumeState::Failed, None, None), "{name}");
                assert_eq!(t.fake.world.borrow().disks[0].volumes[0].mounts.is_empty(), held <= 1000, "{name}: tried for a second");
                t.change(after).await;
                if held > 1000 {
                    assert_eq!(t.states(ANN), [VolumeState::Failed]);
                    // An eject closes it, and nobody knows what was written to it.
                    sleep(Duration::from_secs(60)).await;
                    assert!(has_failed(&t.eject(ANN, "boot-41").await), "{name}");
                    assert!(t.fake.world.borrow().disks[0].volumes[0].mounts.is_empty());
                } else {
                    assert!(is_done(&t.eject(ANN, "boot-41").await), "{name}");
                }
            });
        }
    }
}

/// How things are cannot be read any more in the middle of an opening.
#[test]
fn an_opening_whose_end_is_not_known() {
    for (is_opened, state) in [(true, VolumeState::Open), (false, VolumeState::Failed)] {
        trial(|| async move {
            let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
            t.change(|w| w.refuses = !is_opened).await;
            let open = t.open_later(ANN, "boot-41-p1").await;
            t.change(|w| w.is_lost = true).await;
            assert_eq!(open.await.unwrap(), Reply::NotKnown);
            t.fake.world.borrow_mut().is_lost = false;
            sleep(READ_AGAIN * 2).await;
            assert_eq!(t.states(ANN), [state]);
            // udisks has said that it opened nothing: that is known.
            assert_eq!(has_failed(&t.eject(ANN, "boot-41").await), is_opened);
        });
    }
}

/// What is on such a disk is not touched, nor is that of the volumes beside it: Windows had them
/// open too. It is known before the first opening, and that one is to read.
#[test]
fn a_windows_sleeps_on_it() {
    trial(|| async {
        let mut disk = base::Disk { switch: None, ..stick(41, "sda", &["WINDOWS", "WORK", "HOLIDAY"]) };
        disk.volumes[0].file_system = Some("ntfs".into());
        disk.volumes[1].file_system = Some("ntfs".into());
        let t = Trial::new(vec![disk]);
        let why = |reply| if let Reply::Opened { read_only, .. } = reply { read_only } else { panic!("{reply:?}") };
        let why_in_file = |t: &Trial| t.file(ANN).disks[0].volumes.iter().map(|v| v.read_only).collect::<Vec<_>>();
        t.change(|w| w.sleep = Some(Sleep::Yes)).await;
        t.done();
        assert_eq!(why(t.open(ANN, "boot-41-p1").await), Some(ReadOnly::Hibernated));
        assert_eq!(why(t.open(ANN, "boot-41-p2").await), Some(ReadOnly::Hibernated));
        // Another kind of file system is not looked into, and takes nothing from what was found.
        assert_eq!(why(t.open(ANN, "boot-41-p3").await), None);
        let asked: Vec<String> = t.done().into_iter().filter(|d| d.starts_with("open") || d.starts_with("look into")).collect();
        assert_eq!(asked, ["look into sda", "open sda1 to read", "look into sda", "open sda2 to read", "open sda3"]);
        assert_eq!(why_in_file(&t), [Some(ReadOnly::Hibernated), Some(ReadOnly::Hibernated), None]);
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        // It cannot be told: to read too, and no more is said than is known.
        t.change(|w| w.sleep = Some(Sleep::NotKnown)).await;
        t.done();
        assert_eq!(why(t.open(ANN, "boot-41-p1").await), Some(ReadOnly::NotClean));
        assert!(!t.done().contains(&"open sda1".to_owned()));
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        // It was started and shut down, and is back.
        t.change(|w| w.sleep = Some(Sleep::No)).await;
        assert_eq!(why(t.open(ANN, "boot-41-p1").await), None);
        assert_eq!(why_in_file(&t)[0], None);
    });
    // Refused to read as well: not tried for writing after that.
    trial(|| async {
        let mut disk = stick(41, "sda", &["WINDOWS"]);
        disk.volumes[0].file_system = Some("ntfs".into());
        let t = Trial::new(vec![disk]);
        t.change(|w| (w.sleep, w.refuses) = (Some(Sleep::Yes), true)).await;
        t.done();
        assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::NotOpened);
        assert_eq!(t.done().iter().filter(|d| d.starts_with("open")).collect::<Vec<_>>(), ["open sda1 to read"]);
    });
}

#[test]
fn why_a_volume_is_only_for_reading() {
    trial(|| async {
        let mut disk = stick(41, "sda", &["WINDOWS", "FILM", "MORE"]);
        disk.volumes[0].file_system = Some("ntfs".into());
        disk.volumes[1].file_system = Some("iso9660".into());
        let t = Trial::new(vec![disk]);
        t.change(|w| w.refuses_writing = true).await;
        let why = |reply| if let Reply::Opened { read_only, .. } = reply { read_only } else { panic!("{reply:?}") };
        t.done();
        assert_eq!(why(t.open(ANN, "boot-41-p1").await), Some(ReadOnly::NotClean));
        assert_eq!(t.done()[1..3], ["open sda1", "open sda1 to read"]);
        assert_eq!(t.open(ANN, "boot-41-p3").await, Reply::NotOpened, "only this kind is tried so");
        t.change(|w| w.refuses_writing = false).await;
        assert_eq!(why(t.open(ANN, "boot-41-p2").await), Some(ReadOnly::FileSystem));
        let (number, _) = opened(t.open(ANN, "boot-41-p3").await);
        // The system stops the writing, and no event tells it.
        t.fake.volume("sda3", |v| v.mounts[0].is_read_only = true);
        sleep(FAULTS + Duration::from_secs(1)).await;
        let volumes = &t.file(ANN).disks[0].volumes;
        assert_eq!((volumes[1].read_only, volumes[2].read_only, volumes[2].opening), (Some(ReadOnly::FileSystem), Some(ReadOnly::Fault), Some(number)));
        // What was seen goes before what its kind says.
        for (seq, kind) in [(42, "ntfs"), (43, "udf")] {
            let mut disk = stick(seq, "sdb", &["MORE"]);
            disk.volumes[0].file_system = Some(kind.into());
            t.change(|w| w.disks = vec![disk]).await;
            let volume = format!("boot-{seq}-p1");
            assert_eq!(why(t.open(ANN, &volume).await), None);
            t.fake.volume("sdb1", |v| v.mounts[0].is_read_only = true);
            t.change(|_| {}).await;
            assert_eq!(why(t.open(ANN, &volume).await), Some(ReadOnly::Fault), "{kind}");
        }
    });
}

#[test]
fn while_the_computer_is_switched_off() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"]), stick(42, "sdb", &["MORE"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.done();
        t.change(|w| {
            w.people.is_shutting_down = true;
            w.people.signed_in.clear();
        })
        .await;
        assert!(!t.done().iter().any(|d| d.starts_with("close")), "systemd closes it, and waits for that");
        t.change(|w| w.people.signed_in = vec![Person { uid: ANN, name: "ann".into() }]).await;
        let disks = t.file(ANN).disks;
        assert_eq!((disks[0].closing.as_ref().map(|c| c.asked_by), disks[0].volumes[0].state, &disks[1].closing), (Some(AskedBy::Shutdown), VolumeState::Closing, &None));
        assert_eq!(t.open(ANN, "boot-42-p1").await, refused(Refused::Closing));
        for disk in ["boot-41", "boot-42"] {
            assert_eq!(t.eject(ANN, disk).await, refused(Refused::Closing));
        }
        sleep(Duration::from_secs(5)).await;
        assert!(t.file(ANN).disks[0].closing.as_ref().is_some_and(|c| c.written >= 40), "it says that it moves");
        // It was called off.
        t.change(|w| w.people.is_shutting_down = false).await;
        assert_eq!((t.states(ANN)[0], &t.file(ANN).disks[0].closing), (VolumeState::Open, &None));
    });
}

#[test]
fn two_of_the_same_name_are_told_apart() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY", "HOLIDAY"]), stick(42, "sdb", &["HOLIDAY", ""])]);
        t.change(|_| {}).await;
        let numbers = |t: &Trial| t.file(ANN).disks.iter().map(|d| (d.number, d.volumes.iter().map(|v| v.number).collect::<Vec<_>>())).collect::<Vec<_>>();
        assert_eq!(numbers(&t), [(1, vec![1, 2]), (2, vec![3, 1])]);
        // The first goes, and is remembered: the next does not get its number.
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::Ejected { .. }));
        assert_eq!(numbers(&t), [(2, vec![3, 1])]);
        assert_eq!((t.file(ANN).ejected[0].number, t.file(ANN).ejected[0].volumes[1].number), (1, 2));
        t.change(|w| w.disks.push(stick(43, "sda", &["HOLIDAY"]))).await;
        assert_eq!(numbers(&t), [(2, vec![3, 1]), (3, vec![4])]);
        // Bob counts what he finds, and nothing else.
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        assert_eq!(t.file(BOB).disks.iter().map(|d| d.number).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(t.file(ANN).disks, []);
        // Signed out: the lists are over.
        t.change(|w| w.people.signed_in.retain(|p| p.uid == BOB)).await;
        t.change(|w| {
            w.people.signed_in.push(Person { uid: ANN, name: "ann".into() });
            w.people.at_screen = Some(ANN);
        }).await;
        assert_eq!((t.file(ANN).ejected.len(), numbers(&t)), (0, vec![(1, vec![1, 1]), (2, vec![2])]));
    });
}

#[test]
fn every_file_that_is_written_has_a_higher_number() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|_| {}).await;
        let mut last = t.file(ANN).written;
        assert!(last > 1000);
        for _ in 0..3 {
            let (opening, _) = opened(t.open(ANN, "boot-41-p1").await);
            let now = t.file(ANN).written;
            assert!(last < opening && opening < now);
            last = now;
            t.fake.volume("sda1", |v| v.mounts.clear());
            t.change(|_| {}).await;
        }
        // Nothing new: not written.
        t.done();
        t.change(|_| {}).await;
        assert_eq!(t.done(), Vec::<String>::new());
    });
}

/// A stick that can only be read.
fn locked(seq: u64, device: &str, labels: &[&str]) -> base::Disk {
    let mut disk = stick(seq, device, labels);
    disk.volumes.iter_mut().for_each(|v| v.is_locked = true);
    disk
}

/// It failed, may have been open, and was closed again: something can have it still.
#[test]
fn an_opening_that_failed_and_may_have_been_open_is_not_safe() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..locked(41, "sda", &["HOLIDAY"]) }]);
        for _ in 0..2 {
            t.change(|w| w.loses_answer = true).await;
            assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::NotOpened);
            assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Failed], Safety::NotKnown));
            t.change(|w| w.loses_answer = false).await;
            // And once more after an eject that has settled it.
            assert!(is_done(&t.eject(ANN, "boot-41").await));
        }
    });
    // The look after it does not have the volume: it was one to be written to.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY", "WORK"])]);
        t.change(|w| (w.loses_answer, w.is_listed_on) = (true, true)).await;
        t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_millis(500));
        let open = t.open_later(ANN, "boot-41-p1").await;
        sleep(Duration::from_millis(200)).await;
        t.fake.world.borrow_mut().disks[0].volumes.remove(0);
        assert_eq!(open.await.unwrap(), Reply::NotOpened);
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
    });
}

/// The next process does not take a disk for settled that the one before was ejecting,
/// at whatever moment that one ended.
#[test]
fn an_eject_that_was_cut_off_is_not_safe() {
    trial(|| async {
        for at_close in [true, false] {
            let t = Trial::new(vec![base::Disk { switch: None, ..locked(41, "sda", &["HOLIDAY"]) }]);
            opened(t.open(ANN, "boot-41-p1").await);
            assert!(is_done(&t.eject(ANN, "boot-41").await));
            assert_eq!(t.taking_out(ANN).0, Safety::Safe);
            t.change(|w| w.kept = if at_close { w.kept_at_close.clone() } else { w.kept_at_flush.clone() }).await;
            let t = Trial::start(t.fake.clone());
            t.change(|_| {}).await;
            assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], Safety::NotKnown), "{at_close}");
            assert!(is_done(&t.eject(ANN, "boot-41").await));
            assert_eq!(t.taking_out(ANN).0, Safety::Safe);
        }
    });
}

/// A look can miss a disk that is still there. What was under way then goes on, and has
/// nothing to do any more with the one that comes back under the same number.
#[test]
fn a_disk_that_one_look_misses() {
    // While udisks opens it. The end of that opening is not the end of the next.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY", "WORK"])]);
        t.change(|w| w.opening = [("sda1".into(), Duration::from_secs(1)), ("sda2".into(), Duration::from_secs(3))].into()).await;
        let first = t.open_later(ANN, "boot-41-p1").await;
        t.misses().await;
        let second = t.open_later(ANN, "boot-41-p2").await;
        // (That one waits until the first has closed what it has opened.)
        assert_eq!((t.states(ANN)[1], t.taking_out(ANN).0), (VolumeState::Closed, Safety::NotKnown));
        assert_eq!(first.await.unwrap(), Reply::Refused(Refused::Gone));
        assert_eq!(t.states(ANN)[0], VolumeState::Closed);
        opened(second.await.unwrap());
        assert_eq!(t.states(ANN), [VolumeState::Closed, VolumeState::Open]);
    });
    // Before udisks is asked: it is not asked any more.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| w.looks_slowly = Duration::from_secs(1)).await;
        let open = t.open_later(ANN, "boot-41-p1").await;
        t.misses().await;
        t.done();
        assert_eq!(open.await.unwrap(), Reply::Refused(Refused::Gone));
        assert!(!t.done().iter().any(|d| d.starts_with("open ")));
        assert_eq!(t.states(ANN), [VolumeState::Closed]);
        opened(t.open(ANN, "boot-41-p1").await);
    });
    // While it is ejected. The end of that eject is not the end of the next.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY", "WORK"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        opened(t.open(ANN, "boot-41-p2").await);
        t.change(|w| w.writing = [("sda1".into(), Duration::from_secs(1)), ("sda2".into(), Duration::from_secs(1))].into()).await;
        let first = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(100)).await;
        t.misses().await;
        let second = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(100)).await;
        assert!(t.file(ANN).disks[0].closing.is_some() && !first.is_finished(), "the second eject waits for the first");
        let Reply::NotEjected { end: Ended::Gone, .. } = first.await.unwrap() else { panic!("the first eject") };
        assert!(is_done(&second.await.unwrap()));
    });
    // While udisks opens it, and then it is ejected. That waits for the opening, which closes
    // what it has opened and waits for nobody: it has the turn itself.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| w.opening = [("sda1".into(), Duration::from_secs(10))].into()).await;
        let first = t.open_later(ANN, "boot-41-p1").await;
        t.misses().await;
        t.done();
        let began = Instant::now();
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert!(began.elapsed() > Duration::from_secs(9) && began.elapsed() < Duration::from_secs(12), "{:?}", began.elapsed());
        assert_eq!(first.await.unwrap(), Reply::Refused(Refused::Gone));
        let done: Vec<String> = t.done().into_iter().filter(|d| !d.starts_with("100")).collect();
        assert_eq!(done, ["close sda1", "closed sda1", "flush sda"]);
        opened(t.open(ANN, "boot-41-p1").await);
        assert!(is_done(&t.eject(ANN, "boot-41").await));
    });
}

/// Before the second request too: it may have been taken out during the first.
#[test]
fn ntfs_is_not_asked_for_twice_when_the_disk_has_gone() {
    trial(|| async {
        let mut at = stick(41, "sda", &["HOLIDAY"]);
        at.volumes[0].file_system = Some("ntfs".into());
        let t = Trial::new(vec![at]);
        t.change(|w| w.refuses_writing = true).await;
        let open = t.open_later(ANN, "boot-41-p1").await;
        t.fake.world.borrow_mut().gone.insert(41);
        assert_eq!(open.await.unwrap(), Reply::Refused(Refused::Gone));
        assert!(!t.done().contains(&"open sda1 to read".to_owned()));
    });
}

/// udisks opens what has a name, and a reader can have another card by then.
#[test]
fn a_card_that_is_changed_just_before_it_is_opened() {
    trial(|| async {
        let card = |seq| base::Disk { kind: Kind::Card, switch: None, ..stick(seq, "sda", &["HOLIDAY"]) };
        let t = Trial::new(vec![card(41)]);
        t.change(|w| w.changes_to = Some(card(42))).await;
        assert_eq!(t.open(ANN, "boot-41-p1").await, Reply::Refused(Refused::Gone));
        assert!(t.done().contains(&"closed sda1".to_owned()));
        assert_eq!(t.file(ANN).disks[0].attachment, "boot-42");
        // It was open for a moment, and nobody has counted its errors before.
        assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], Safety::NotKnown));
        assert!(has_failed(&t.eject(ANN, "boot-42").await));
        // An opening of its own settles that.
        opened(t.open(ANN, "boot-42-p1").await);
        assert!(is_done(&t.eject(ANN, "boot-42").await));
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
    });
    // A card is being closed after a sign-out, and a program holds it: that has no end. The turn
    // goes with the name, but not so long: the next card in the reader can be opened.
    trial(|| async {
        let card = |seq| base::Disk { kind: Kind::Card, switch: None, ..stick(seq, "sda", &["HOLIDAY"]) };
        let t = Trial::new(vec![card(41)]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| {
            w.held_until = [("sda1".into(), Instant::now() + Duration::from_secs(300))].into();
            w.people.signed_in.retain(|p| p.uid != ANN);
            w.people.at_screen = Some(BOB);
        })
        .await;
        sleep(Duration::from_secs(10)).await;
        t.change(|w| (w.disks[0], w.held_until) = (card(42), BTreeMap::new())).await;
        let open = tokio::time::timeout(Duration::from_secs(10), t.open(BOB, "boot-42-p1")).await;
        opened(open.expect("it does not wait for the old card"));
    });
    // Somebody opens the new card while the call for the old one is under way. That waits until
    // what the old one has opened is closed again, also when a look misses the card meanwhile.
    trial(|| async {
        for is_missed in [false, true] {
            let card = |seq| base::Disk { kind: Kind::Card, switch: None, ..stick(seq, "sda", &["HOLIDAY", "WORK"]) };
            let t = Trial::new(vec![card(41)]);
            t.change(|w| w.opening = [("sda1".into(), Duration::from_secs(10))].into()).await;
            let first = t.open_later(ANN, "boot-41-p1").await;
            t.change(|w| (w.disks[0], w.opening) = (card(42), BTreeMap::new())).await;
            // udisks may be opening something of it: nobody can call it safe.
            assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
            if is_missed {
                t.misses().await;
            }
            let (_, folder) = opened(t.open(ANN, "boot-42-p1").await);
            assert_eq!(first.await.unwrap(), Reply::Refused(Refused::Gone));
            let now = t.file(ANN).disks[0].volumes[0].clone();
            assert_eq!((now.state, now.folder), (VolumeState::Open, Some(folder)), "{is_missed}");
            // It was open for a moment before that, and nobody has counted its errors.
            assert!(has_failed(&t.eject(ANN, "boot-42").await), "{is_missed}");
            opened(t.open(ANN, "boot-42-p1").await);
            assert!(is_done(&t.eject(ANN, "boot-42").await), "{is_missed}");
        }
    });
    // What the new card has lost before anybody looked at it is no old error. A reader that had
    // counted one before it costs one `failed`, and the next opening settles that.
    trial(|| async {
        let card = |seq| base::Disk { kind: Kind::Card, switch: None, ..stick(seq, "sda", &["HOLIDAY"]) };
        let t = Trial::new(vec![card(41)]);
        t.change(|w| w.opening = [("sda1".into(), Duration::from_secs(10))].into()).await;
        let first = t.open_later(ANN, "boot-41-p1").await;
        t.change(|w| (w.disks[0], w.errors, w.opening) = (card(42), 1, BTreeMap::new())).await;
        assert!(has_failed(&t.eject(ANN, "boot-42").await));
        assert_eq!(first.await.unwrap(), Reply::Refused(Refused::Gone));
        opened(t.open(ANN, "boot-42-p1").await);
        t.eject(ANN, "boot-42").await;
        opened(t.open(ANN, "boot-42-p1").await);
        assert!(is_done(&t.eject(ANN, "boot-42").await));
    });
}

/// The system can stop the writing to a volume before anybody has looked at it.
#[test]
fn ntfs_that_was_opened_for_writing_and_is_not_any_more() {
    trial(|| async {
        let mut at = base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) };
        at.volumes[0].file_system = Some("ntfs".into());
        let t = Trial::new(vec![at.clone()]);
        t.change(|w| w.opens_to_read = true).await;
        assert!(matches!(t.open(ANN, "boot-41-p1").await, Reply::Opened { read_only: Some(ReadOnly::Fault), .. }));
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
        // One that was opened to be read only has lost nothing.
        let t = Trial::new(vec![at]);
        t.change(|w| w.refuses_writing = true).await;
        assert!(matches!(t.open(ANN, "boot-41-p1").await, Reply::Opened { read_only: Some(ReadOnly::NotClean), .. }));
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
    });
}

/// It says first that the disk is not safe. Where that cannot be written, nothing is
/// opened.
#[test]
fn nothing_is_opened_when_the_file_cannot_say_so() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|_| {}).await;
        t.fake.world.borrow_mut().cannot_say = true;
        assert!(t.open_later(ANN, "boot-41-p1").await.await.unwrap_err().is_panic());
        assert!(!t.done().iter().any(|d| d.starts_with("open ")));
        assert_eq!(t.taking_out(ANN).0, Safety::Safe, "the last thing that was true");
    });
}

/// (The fake's `say` holds every file of every test to it.)
#[test]
fn everybody_reads_the_same_word_with_the_same_number() {
    trial(|| async {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", &["HOLIDAY"]) }]);
        t.change(|_| {}).await;
        let mut seen = vec![t.taking_out(ANN)];
        opened(t.open(ANN, "boot-41-p1").await);
        // Bob comes to the screen, and Ann's disk is open.
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        assert_eq!(t.taking_out(ANN), t.taking_out(BOB));
        seen.push(t.taking_out(BOB));
        t.change(|w| w.is_used = true).await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        seen.push(t.taking_out(BOB));
        t.change(|w| w.is_used = false).await;
        assert!(is_done(&t.eject(BOB, "boot-41").await));
        seen.push(t.taking_out(BOB));
        assert_eq!(seen.iter().map(|s| s.0).collect::<Vec<_>>(), [Safety::Safe, Safety::NotSafe, Safety::NotKnown, Safety::Safe]);
        assert!(seen.is_sorted_by(|a, b| a.1 < b.1), "{seen:?}");
    });
}

/// A stick that is pulled out: its partition goes a moment before the disk does, and the
/// disk itself is all that is left then. Nobody reads of that moment, and the notice has
/// the name that the person knows.
#[test]
fn a_stick_that_is_pulled_out_keeps_its_name() {
    trial(|| async {
        for (is_open, is_ejected) in [(false, false), (true, false), (true, true)] {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            if is_open {
                opened(t.open(ANN, "boot-41-p1").await);
            }
            t.change(|_| {}).await;
            let before = t.states(ANN);
            t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_secs(5));
            let eject = is_ejected.then(|| t.eject_later(ANN, "boot-41"));
            sleep(Duration::from_millis(100)).await;
            t.change(|w| w.disks[0].volumes = vec![base::Volume { place: 0, path: "sda".into(), name: None, content: Content::Unreadable, mounts: Vec::new(), ..w.disks[0].volumes[0].clone() }]).await;
            let now = t.file(ANN).disks[0].volumes.clone();
            assert_eq!(now.iter().map(|v| v.volume.as_str()).collect::<Vec<_>>(), ["boot-41-p1"], "{is_open} {is_ejected}");
            assert!(is_ejected || t.states(ANN) == before);
            t.change(|w| w.disks.clear()).await;
            let gone = t.file(ANN).vanished.clone();
            let names: Vec<_> = gone.iter().flat_map(|g| &g.volumes).map(|v| (v.volume.as_str(), v.name.clone())).collect();
            assert_eq!(names, [("boot-41-p1", Name::of(b"HOLIDAY"))], "{is_open} {is_ejected}");
            assert_eq!(gone[0].was_open, is_open);
            if let Some(eject) = eject {
                assert!(matches!(eject.await.unwrap(), Reply::NotEjected { end: Ended::Gone, .. }));
            }
        }
    });
    // Its record at udev, with the name in it, goes before its place in udisks' list does.
    trial(|| async {
        for is_open in [false, true] {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            if is_open {
                opened(t.open(ANN, "boot-41-p1").await);
            }
            t.change(|_| {}).await;
            t.change(|w| (w.disks[0].is_whole, w.disks[0].volumes[0].name) = (false, None)).await;
            assert_eq!(t.file(ANN).disks[0].volumes[0].name, Name::of(b"HOLIDAY"), "{is_open}");
            t.change(|w| w.disks.clear()).await;
            assert_eq!(t.file(ANN).vanished[0].volumes[0].name, Name::of(b"HOLIDAY"), "{is_open}");
        }
    });
    // One without partitions: with its record, the disk goes as a whole (bus.rs).
    trial(|| async {
        for is_open in [false, true] {
            let mut at = stick(41, "sda", &["HOLIDAY"]);
            (at.volumes[0].place, at.volumes[0].path) = (0, "sda".into());
            let t = Trial::new(vec![at]);
            if is_open {
                opened(t.open(ANN, "boot-41-p0").await);
            }
            t.change(|_| {}).await;
            t.change(|w| w.disks.clear()).await;
            assert_eq!(t.file(ANN).vanished[0].volumes[0].name, Name::of(b"HOLIDAY"), "{is_open}");
        }
    });
    // Where the partitions are gone for good, the file says so in the end.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|_| {}).await;
        t.change(|w| w.disks[0].volumes = vec![base::Volume { place: 0, path: "sda".into(), name: None, content: Content::Unreadable, mounts: Vec::new(), ..w.disks[0].volumes[0].clone() }]).await;
        sleep(Duration::from_secs(4)).await;
        assert_eq!(t.states(ANN), [VolumeState::NotReadable]);
    });
}

// ---- Rest ----

const HOLIDAY: &str = "boot-41-p1";

impl Trial {
    /// A stick with these volumes, all of them open by Ann, to rest.
    async fn resting(labels: &[&str]) -> Trial {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", labels) }]);
        t.change(|w| w.is_still = true).await;
        for i in 1..=labels.len() {
            opened(t.open_to_rest(ANN, &format!("boot-41-p{i}")).await);
        }
        t.done();
        t
    }

    fn rests(&self, uid: u32) -> Vec<Option<Rest>> {
        self.file(uid).disks[0].volumes.iter().map(|v| v.rest).collect()
    }

    /// Waits until the first volume is about to rest: how long that took, in whole
    /// seconds, and the number of the file that says so.
    async fn soon(&self) -> (u64, u64) {
        let began = Instant::now();
        while self.rests(ANN)[0] != Some(Rest::Soon) {
            assert!(began.elapsed() < Duration::from_secs(1000), "it is never soon");
            sleep(Duration::from_millis(100)).await;
        }
        (began.elapsed().as_secs(), self.file(ANN).written)
    }

    /// Ann's desktop agrees, and the time of the word goes by.
    async fn rest(&self) {
        let (_, written) = self.soon().await;
        assert_eq!(self.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
        sleep(Duration::from_millis(1500)).await;
    }

    fn was_closed(&self) -> bool {
        self.done().iter().any(|d| d.starts_with("close "))
    }

    /// Ann's desktop agrees to everything, for this long: how often it could.
    async fn agrees_for(&self, time: Duration) -> usize {
        let (until, mut n) = (Instant::now() + time, 0);
        while Instant::now() < until {
            let file = self.file(ANN);
            for v in file.disks.iter().flat_map(|d| &d.volumes) {
                n += usize::from(self.may_rest(ANN, &v.volume, file.written) == Reply::MayRest { is_soon: true });
                n += usize::from(v.rest == Some(Rest::Soon));
            }
            sleep(Duration::from_millis(200)).await;
        }
        n
    }

    /// The service ends, and another one starts with what was kept at some moment.
    async fn starts_with(self, kept: Option<Records>) -> Trial {
        self.fake.process.borrow_mut().take().unwrap().abort();
        self.fake.world.borrow_mut().kept = kept;
        let t = Trial::start(self.fake.clone());
        t.change(|_| {}).await;
        t
    }

    /// How the notices of a disk that was pulled out say it.
    fn pulls(&self, uid: u32) -> Vec<(bool, Writing)> {
        self.file(uid).vanished.iter().map(|v| (v.was_open, v.was_writing)).collect()
    }
}

#[test]
fn a_volume_that_nobody_uses_is_closed_and_the_disk_is_safe() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        let before = t.file(ANN).disks[0].volumes[0].clone();
        let (after, written) = t.soon().await;
        assert!((5..=6).contains(&after), "{after} s");
        let soon = t.file(ANN).disks[0].volumes[0].clone();
        assert_eq!((soon.state, soon.opening, soon.folder, t.taking_out(ANN).0), (VolumeState::Open, before.opening, before.folder, Safety::NotSafe));
        assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
        assert!(!t.was_closed(), "not before its time");
        sleep(Duration::from_millis(1500)).await;
        assert_eq!((t.states(ANN), t.rests(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], vec![Some(Rest::Closed)], Safety::Safe));
        assert!(t.file(ANN).ejected.is_empty());
        assert_eq!(t.fake.world.borrow().kept.as_ref().unwrap().get(41), Account::Clean);
        assert_eq!(t.fake.world.borrow().kept_at_close.as_ref().unwrap().get(41), Account::Closing(Some(Count::Errors(0, 0))));
        // At its next use it is open as if for the first time.
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert_eq!((t.states(ANN), t.rests(ANN), t.taking_out(ANN).0), (vec![VolumeState::Open], vec![None], Safety::NotSafe));
        t.rest().await;
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
        // Pulled out then, nothing was open.
        t.change(|w| w.disks.clear()).await;
        assert_eq!(t.file(ANN).vanished.iter().map(|v| (v.was_open, v.was_writing)).collect::<Vec<_>>(), [(false, Writing::No)]);
    });
}

/// A desktop that is stopped or stuck keeps everything open, and is not asked often.
#[test]
fn nothing_rests_without_the_word_of_its_desktop() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        let opening = t.file(ANN).disks[0].volumes[0].opening;
        let mut last = 0;
        for pause in [5, 10, 30, 60, 120, 300, 300] {
            let (after, written) = t.soon().await;
            assert!((pause - 1..=pause + 1).contains(&after), "{after} s in place of {pause}");
            // The number of an earlier one, or of a file that nobody has read.
            for old in [0, last, written - 1, written + 1, u64::MAX] {
                assert_eq!(t.may_rest(ANN, HOLIDAY, old), Reply::MayRest { is_soon: false }, "{old}");
            }
            last = written;
            sleep(Duration::from_millis(1100)).await;
            let now = t.file(ANN).disks[0].volumes[0].clone();
            assert_eq!((now.state, now.rest, now.opening), (VolumeState::Open, None, opening));
        }
        assert!(!t.was_closed(), "udisks is not asked");
    });
}

#[test]
fn who_may_say_that_word() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        let (_, written) = t.soon().await;
        assert_eq!(t.may_rest(BOB, HOLIDAY, written), Reply::Refused(Refused::Behind));
        assert_eq!(t.may_rest(1002, HOLIDAY, written), Reply::Refused(Refused::Behind));
        assert_eq!(t.may_rest(ANN, "boot-42-p1", written), Reply::Refused(Refused::Gone));
        // Bob is at the screen, and it is Ann's. That says nothing of hers.
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        assert_eq!(t.may_rest(BOB, HOLIDAY, written), Reply::MayRest { is_soon: false });
        assert_eq!(t.rests(ANN), [Some(Rest::Soon)]);
        assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
        sleep(Duration::from_millis(1500)).await;
        // Nobody is told of what was Ann's: she does not find the disk any more.
        assert_eq!((t.states(BOB), t.rests(BOB)), (vec![VolumeState::Closed], vec![None]));
        t.change(|w| w.people.at_screen = Some(ANN)).await;
        assert_eq!(t.rests(ANN), [Some(Rest::Closed)]);
        t.change(|w| w.people.signed_in.retain(|p| p.uid != ANN)).await;
        t.change(|w| w.people.signed_in.push(Person { uid: ANN, name: "ann".into() })).await;
        assert_eq!(t.rests(ANN), [None], "gone with the sign-out");
    });
}

#[test]
fn what_keeps_a_volume_from_its_rest() {
    let hour = Duration::from_secs(3600);
    // One caller that did not agree, before or after.
    trial(|| async {
        for agree in [[true, false], [false, true], [false, false]] {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            t.change(|w| w.is_still = true).await;
            for rests in agree {
                opened(t.disks.open(ANN, HOLIDAY, rests, &|| true).await);
            }
            assert_eq!(t.agrees_for(hour).await, 0, "it is never about to rest");
            assert_eq!((t.states(ANN), t.rests(ANN), t.was_closed()), (vec![VolumeState::Open], vec![None], false));
        }
    });
    // Something moves, if only now and then; the computer is about to stop or sleep.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        for _ in 0..100 {
            t.fake.world.borrow_mut().moved += 1;
            sleep(Duration::from_secs(4)).await;
            assert_eq!(t.rests(ANN), [None]);
        }
        t.soon().await;
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.change(|w| w.people.is_sleeping = true).await;
        sleep(hour).await;
        assert_eq!((t.rests(ANN), t.was_closed()), (vec![None], false));
        t.change(|w| w.people.is_sleeping = false).await;
        let (_, written) = t.soon().await;
        assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
        t.change(|w| w.people.is_sleeping = true).await;
        sleep(hour).await;
        assert_eq!((t.rests(ANN), t.was_closed()), (vec![None], false));
        t.change(|w| (w.people.is_sleeping, w.people.is_shutting_down) = (false, true)).await;
        sleep(hour).await;
        assert!(!t.was_closed());
    });
    // Something has moved since the word, though its desktop agreed.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        for after in [100, 800] {
            let (_, written) = t.soon().await;
            assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
            sleep(Duration::from_millis(after)).await;
            t.fake.world.borrow_mut().moved += 1;
            sleep(Duration::from_millis(1500 - after)).await;
            assert_eq!((t.states(ANN), t.rests(ANN), t.was_closed()), (vec![VolumeState::Open], vec![None], false));
        }
    });
    // An opening that the process before has made: who agreed is not known.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        let t = Trial::start(t.fake.clone());
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert_eq!(t.agrees_for(hour).await, 0);
        assert_eq!((t.states(ANN), t.rests(ANN), t.was_closed()), (vec![VolumeState::Open], vec![None], false));
    });
    // What moves cannot be read: from the first, or only once its desktop has agreed.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().is_unreadable = true;
        assert_eq!(t.agrees_for(hour).await, 0);
        assert_eq!((t.was_closed(), t.file(ANN).disks[0].taking_out.unwrap().why), (false, None));
        t.fake.world.borrow_mut().is_unreadable = false;
        let (_, written) = t.soon().await;
        assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
        t.fake.world.borrow_mut().is_unreadable = true;
        sleep(Duration::from_secs(3)).await;
        assert_eq!((t.states(ANN), t.rests(ANN), t.was_closed()), (vec![VolumeState::Open], vec![None], false));
        t.fake.world.borrow_mut().is_unreadable = false;
        sleep(Duration::from_secs(1)).await;
        assert_eq!(t.file(ANN).disks[0].taking_out.unwrap().why, None, "nor has anything been written because it can be read again");
    });
}

/// Until the disk is held, everything that keeps a volume from its rest can still come.
#[test]
fn what_comes_right_before_the_closing() {
    trial(|| async {
        for what in ["nothing", "a sleep", "a shut-down", "a use", "an eject", "an opening", "a pull"] {
            let t = Trial::resting(&["HOLIDAY"]).await;
            t.fake.world.borrow_mut().holds_slowly = Duration::from_secs(2);
            t.rest().await;
            let mut eject = None;
            match what {
                "a sleep" => t.change(|w| w.people.is_sleeping = true).await,
                "a shut-down" => t.change(|w| w.people.is_shutting_down = true).await,
                "a use" => t.fake.world.borrow_mut().moved += 1,
                "an eject" => eject = Some(t.eject_later(ANN, "boot-41")),
                "an opening" => drop(opened(t.open_to_rest(ANN, HOLIDAY).await)),
                "a pull" => t.change(|w| w.disks.clear()).await,
                _ => {}
            }
            sleep(Duration::from_millis(1600)).await;
            assert_eq!(t.was_closed(), what == "nothing", "{what}");
            match eject {
                Some(eject) => assert!(is_done(&eject.await.unwrap())),
                None if what == "a pull" => assert_eq!(t.pulls(ANN), [(true, Writing::NotKnown)]),
                None => assert_eq!(t.states(ANN)[0] == VolumeState::Closed, what == "nothing", "{what}"),
            }
        }
    });
}

/// Nor while it cannot be read how things are.
#[test]
fn nothing_rests_while_nothing_is_known() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().holds_slowly = Duration::from_secs(2);
        t.rest().await;
        t.change(|w| w.is_lost = true).await;
        sleep(Duration::from_millis(1600)).await;
        assert!(!t.was_closed());
        // Nor is one tried that nobody could agree to.
        sleep(Duration::from_secs(60)).await;
        t.change(|w| w.is_lost = false).await;
        assert_eq!((t.states(ANN), t.was_closed()), (vec![VolumeState::Open], false));
        assert!(t.soon().await.0 < 3);
    });
}

/// A document is open, or an app was given a file and runs.
#[test]
fn a_volume_that_something_holds() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        let before = t.file(ANN).disks[0].volumes[0].clone();
        t.fake.world.borrow_mut().held_until.insert("sda1".into(), Instant::now() + Duration::from_secs(3600));
        for pause in [5, 10, 30, 60] {
            let (after, written) = t.soon().await;
            assert!((pause - 1..=pause + 1).contains(&after), "{after} s in place of {pause}");
            t.done();
            assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
            sleep(Duration::from_millis(1100)).await;
            assert_eq!(t.done().iter().filter(|d| d.starts_with("close ")).count(), 1, "it is tried once");
            assert_eq!(t.file(ANN).disks[0].volumes[0], before, "it was never away");
            assert_eq!(t.taking_out(ANN).0, Safety::NotSafe);
        }
        // What held it has let go.
        t.fake.world.borrow_mut().held_until.clear();
        assert_eq!(t.may_rest(ANN, HOLIDAY, t.file(ANN).written), Reply::MayRest { is_soon: false });
        let (after, _) = t.soon().await;
        assert!((4..=6).contains(&after), "{after} s");
        t.rest().await;
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
    });
}

/// Somebody looks at 60 pictures, one after each of these pauses. Files opens the volume
/// where it rests, and the desktop agrees to each rest: how often it was opened.
async fn openings(mut pause: impl FnMut() -> u64) -> usize {
    let t = Trial::resting(&["HOLIDAY"]).await;
    let mut openings = 1;
    for _ in 0..60 {
        let until = Instant::now() + Duration::from_secs(pause());
        while Instant::now() < until {
            if t.rests(ANN)[0] == Some(Rest::Soon) {
                t.may_rest(ANN, HOLIDAY, t.file(ANN).written);
            }
            sleep(Duration::from_millis(100)).await;
        }
        if t.states(ANN)[0] == VolumeState::Closed {
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            openings += 1;
        }
        t.fake.world.borrow_mut().moved += 1;
    }
    openings
}

/// Else a disk would be safe and not safe again at each picture.
#[test]
fn a_volume_that_is_opened_again_soon_rests_later() {
    trial(|| async {
        assert_eq!(openings(|| 10).await, 2);
        // 10 to 40 s, without an order.
        let mut last = 7_u64;
        let n = openings(|| {
            last = last * 16807 % 2_147_483_647;
            10 + last % 31
        });
        let n = n.await;
        assert!((10..=30).contains(&n), "{n}");
        // Each of these rests was a long one.
        assert_eq!(openings(|| 45).await, 61);
    });
    // The wait grows up to half a minute, and is short again after a long rest, an eject, or
    // at the next disk.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        for wait in [5, 10, 20, 30, 30] {
            let (after, written) = t.soon().await;
            assert!((wait..=wait + 1).contains(&after), "{after} s in place of {wait}");
            assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
            sleep(Duration::from_secs(25)).await;
            opened(t.open_to_rest(ANN, HOLIDAY).await);
        }
        t.rest().await;
        sleep(Duration::from_secs(31)).await;
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert!((5..=6).contains(&t.soon().await.0));
        t.rest().await;
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert!((5..=6).contains(&t.soon().await.0));
    });
}

#[test]
fn an_opening_at_the_moment_of_a_rest() {
    // Before it is closed: the same as before, and it is not closed.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        let (_, written) = t.soon().await;
        assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
        let before = t.file(ANN).disks[0].volumes[0].clone();
        let (opening, folder) = opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert_eq!((Some(opening), Some(folder)), (before.opening, before.folder));
        assert_eq!(t.rests(ANN), [None]);
        sleep(Duration::from_secs(3)).await;
        assert!(!t.was_closed());
        let (after, _) = t.soon().await;
        assert!((1..=3).contains(&after), "{after} s");
    });
    // While it is closed: a new one, when that is over. Nobody gets a folder that goes.
    trial(|| async {
        for (is_held, rests) in [(false, true), (true, true), (false, false), (true, false)] {
            let t = Trial::resting(&["HOLIDAY"]).await;
            let before = t.file(ANN).disks[0].volumes[0].opening;
            t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_secs(3));
            if is_held {
                t.fake.world.borrow_mut().refuses_closing.insert("sda1".into());
            }
            let (_, written) = t.soon().await;
            assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
            sleep(Duration::from_millis(1100)).await;
            let (opening, folder) = opened(t.disks.open(ANN, HOLIDAY, rests, &|| true).await);
            assert_eq!(Some(opening) == before, is_held);
            assert_eq!(t.file(ANN).disks[0].volumes[0].folder, Some(folder));
            assert_eq!((t.states(ANN), t.rests(ANN)), (vec![VolumeState::Open], vec![None]));
            // Whoever did not agree has it for good.
            assert_eq!(t.agrees_for(Duration::from_secs(600)).await == 0, !rests, "{is_held}");
        }
    });
    // udisks ends before it answers, and the kernel closes it a moment later, or never.
    trial(|| async {
        for late in [Some(3), None] {
            let t = Trial::resting(&["HOLIDAY"]).await;
            let before = t.file(ANN).disks[0].volumes[0].clone();
            t.fake.world.borrow_mut().loses_closing = Some(Duration::from_secs(late.unwrap_or(3600)));
            t.rest().await;
            assert_eq!(t.rests(ANN), [Some(Rest::Soon)], "the try has not ended");
            let began = Instant::now();
            let (opening, folder) = opened(t.open_to_rest(ANN, HOLIDAY).await);
            assert_eq!(Some(opening) == before.opening, late.is_none());
            assert!(began.elapsed() < Duration::from_secs(if late.is_some() { 4 } else { 25 }), "{:?}", began.elapsed());
            sleep(Duration::from_secs(10)).await;
            let now = t.file(ANN).disks[0].volumes[0].clone();
            assert_eq!((now.state, now.folder), (VolumeState::Open, Some(folder)), "nobody gets a folder that goes");
            assert_eq!(t.done().iter().filter(|d| d.starts_with("close ")).count(), 1, "it is asked once");
            // Where it is open still, it may go at any time, and lose something then.
            let is_unsettled = || matches!(t.fake.world.borrow().kept.as_ref().unwrap().get(41), Account::Closing(_));
            assert_eq!(is_unsettled(), late.is_none());
            assert!(is_unsettled() || is_done(&t.eject(ANN, "boot-41").await));
        }
    });
    // It does so half an hour later, with a loss.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().loses_closing = Some(Duration::from_secs(1800));
        t.rest().await;
        sleep(Duration::from_secs(1900)).await;
        t.change(|w| (w.loses_closing, w.errors) = (None, 1)).await;
        assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], Safety::NotKnown));
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
    });
    // An eject does not wait for that: it asks by itself.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().loses_closing = Some(Duration::from_secs(3600));
        t.rest().await;
        t.fake.world.borrow_mut().loses_closing = None;
        let began = Instant::now();
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        assert!(began.elapsed() < Duration::from_secs(3), "{:?}", began.elapsed());
    });
}

/// The kernel takes it off the list before it has written the last of it.
#[test]
fn every_file_that_has_it_closed_says_that_it_rests() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_secs(3));
        t.rest().await;
        t.change(|w| w.disks[0].volumes[0].mounts.clear()).await;
        assert_eq!((t.states(ANN), t.rests(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], vec![Some(Rest::Closed)], Safety::NotSafe));
        sleep(Duration::from_secs(4)).await;
        assert_eq!((t.rests(ANN), t.taking_out(ANN).0), (vec![Some(Rest::Closed)], Safety::Safe));
    });
}

/// A second mount, such as an environment's own. The volume closes, and the disk is used.
#[test]
fn a_rest_of_a_disk_that_something_else_uses() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().is_used = true;
        t.rest().await;
        sleep(Duration::from_secs(2)).await;
        assert_eq!((t.rests(ANN), t.taking_out(ANN).0), (vec![Some(Rest::Closed)], Safety::NotKnown));
        let u = Trial::start(t.fake.clone());
        u.change(|_| {}).await;
        assert_eq!((u.rests(ANN), u.taking_out(ANN).0), (vec![None], Safety::NotKnown));
        // The next process does not know how far the one before it has come.
        u.fake.world.borrow_mut().is_used = false;
        opened(u.open_to_rest(ANN, HOLIDAY).await);
        assert!(has_failed(&u.eject(ANN, "boot-41").await));
        opened(u.open_to_rest(ANN, HOLIDAY).await);
        assert!(is_done(&u.eject(ANN, "boot-41").await));
        assert_eq!(u.taking_out(ANN).0, Safety::Safe);
    });
    // Without that, nothing was lost, and the account has gone on.
    trial(|| async {
        for has_lost in [false, true] {
            let t = Trial::resting(&["HOLIDAY"]).await;
            t.fake.world.borrow_mut().is_used = true;
            t.rest().await;
            sleep(Duration::from_secs(2)).await;
            t.fake.world.borrow_mut().is_used = false;
            t.fake.world.borrow_mut().errors += u64::from(has_lost);
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            assert_eq!(is_done(&t.eject(ANN, "boot-41").await), !has_lost);
        }
    });
}

/// The disk's partitions are off the list for a moment while one is closed for its rest. It
/// is closed then, and has lost something.
#[test]
fn a_volume_that_is_off_the_list_during_its_rest() {
    for (lost, now) in [(1, Safety::NotKnown), (0, Safety::Safe)] {
        trial(|| async move {
            let t = Trial::resting(&["HOLIDAY"]).await;
            t.change(|w| (w.errors_at_close, w.writing) = (lost, [("sda1".into(), Duration::from_secs(1))].into())).await;
            let (_, written) = t.soon().await;
            assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
            sleep(Duration::from_millis(1200)).await;
            let whole = Volume { place: 0, path: "sda".into(), content: Content::Unreadable, ..stick(41, "sda", &["x"]).volumes.remove(0) };
            let mut volumes = std::mem::replace(&mut t.fake.world.borrow_mut().disks[0].volumes, vec![whole]);
            t.change(|_| {}).await;
            sleep(Duration::from_millis(900)).await;
            volumes[0].mounts.clear();
            t.change(|w| (w.disks[0].volumes, w.errors_at_close) = (volumes, 0)).await;
            sleep(Duration::from_secs(1)).await;
            assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], now));
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            assert_eq!(is_done(&t.eject(ANN, "boot-41").await), lost == 0);
        });
    }
}

/// The computer is switched off while a volume is closed for its rest. The system closes
/// what is open, and the rest leaves the last of it to that.
#[test]
fn a_rest_when_the_computer_is_switched_off() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_secs(2));
        t.rest().await;
        t.done();
        t.change(|w| w.people.is_shutting_down = true).await;
        assert_eq!(t.file(ANN).disks[0].closing.as_ref().map(|c| c.asked_by), Some(AskedBy::Shutdown));
        sleep(Duration::from_secs(5)).await;
        assert!(!t.done().iter().any(|d| d.starts_with("flush")));
        assert_eq!((t.states(ANN), &t.file(ANN).disks[0].closing, t.taking_out(ANN).0), (vec![VolumeState::Closed], &None, Safety::NotKnown));
    });
    // Nor does it go on to wait for an answer that was lost.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().loses_closing = Some(Duration::from_secs(3600));
        t.rest().await;
        t.change(|w| w.people.is_shutting_down = true).await;
        sleep(Duration::from_secs(2)).await;
        let looks = t.fake.looks.get();
        sleep(Duration::from_secs(10)).await;
        assert!(t.fake.looks.get() <= looks + 1);
    });
}

/// Nobody was told that something was lost at a rest. So it stays, over each opening and
/// each process, until an eject has said it.
#[test]
fn what_a_rest_has_lost_is_said_at_the_eject() {
    trial(|| async {
        for (flush_fails, starts_again) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut t = Trial::resting(&["HOLIDAY"]).await;
            t.change(|w| if flush_fails { w.flush_fails = true } else { w.errors_at_close = 1 }).await;
            t.fake.world.borrow_mut().still = Some([5; 3]);
            t.rest().await;
            assert_eq!((t.rests(ANN), t.taking_out(ANN).0), (vec![Some(Rest::Closed)], Safety::NotKnown));
            t.change(|w| w.errors_at_close = 0).await;
            if starts_again {
                t = Trial::start(t.fake.clone());
                t.change(|_| {}).await;
            }
            // Another rest does not make it good either, nor that nothing is written now.
            t.fake.world.borrow_mut().still = Some([5; 3]);
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            t.rest().await;
            assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            assert!(has_failed(&t.eject(ANN, "boot-41").await), "{flush_fails} {starts_again}");
            assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
            // Now it is told, and a new opening is a new account.
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            assert!(is_done(&t.eject(ANN, "boot-41").await));
        }
    });
    // The process ends in the middle of it.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.fake.world.borrow_mut().flush_fails = true;
        t.rest().await;
        t.change(|w| w.kept = w.kept_at_flush.clone()).await;
        let t = Trial::start(t.fake.clone());
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
    });
    // Or right after the closing, before the disk was asked at all.
    trial(|| async {
        for is_locked in [false, true] {
            let t = Trial::new(vec![if is_locked { locked(41, "sda", &["HOLIDAY"]) } else { stick(41, "sda", &["HOLIDAY"]) }]);
            t.change(|w| (w.is_still, w.errors_at_close) = (true, 1)).await;
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            t.rest().await;
            let kept = t.fake.world.borrow().kept_at_close.clone();
            let t = t.starts_with(kept).await;
            assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], Safety::NotKnown), "{is_locked}");
            t.change(|w| w.errors_at_close = 0).await;
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            assert_eq!(has_failed(&t.eject(ANN, "boot-41").await), !is_locked);
        }
    });
}

/// It counts as told once somebody can read it, and not before.
#[test]
fn a_loss_that_nobody_was_told() {
    async fn lost() -> Trial {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.change(|w| w.errors_at_close = 1).await;
        t.rest().await;
        t.change(|w| w.errors_at_close = 0).await;
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        t
    }
    async fn is_told_once(t: &Trial, whose: &str) {
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert!(has_failed(&t.eject(ANN, "boot-41").await), "{whose}");
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert!(is_done(&t.eject(ANN, "boot-41").await), "{whose}");
    }
    // Everybody signs out, and the closing for that has nobody to tell it to. With Bob at
    // the screen, it does.
    trial(|| async {
        for is_bob_there in [false, true] {
            let t = lost().await;
            let ann = t.fake.world.borrow().people.signed_in[0].clone();
            t.change(|w| {
                w.people.signed_in.retain(|p| p.uid == BOB && is_bob_there);
                w.people.at_screen = is_bob_there.then_some(BOB);
            })
            .await;
            sleep(Duration::from_secs(5)).await;
            assert_eq!(t.fake.world.borrow().kept.as_ref().unwrap().get(41) == Account::Lost, !is_bob_there);
            t.change(|w| (w.people.signed_in, w.people.at_screen) = (vec![ann], Some(ANN))).await;
            if is_bob_there {
                opened(t.open_to_rest(ANN, HOLIDAY).await);
                assert!(is_done(&t.eject(ANN, "boot-41").await));
            } else {
                is_told_once(&t, "nobody was there").await;
            }
        }
    });
    // The process ends when the file has it, and before that is kept.
    trial(|| async {
        let t = lost().await;
        assert!(has_failed(&t.eject(ANN, "boot-41").await));
        let kept = t.fake.world.borrow().kept_when_told.clone();
        let t = t.starts_with(kept).await;
        is_told_once(&t, "it may have been read, or not").await;
    });
    // So many disks came after it that its entry had to go. Or what was kept cannot be read.
    trial(|| async {
        for is_pushed_out in [true, false] {
            let t = lost().await;
            let mut kept = t.fake.world.borrow().kept.clone();
            if is_pushed_out {
                (100..=356).for_each(|seq| kept.as_mut().unwrap().is_lost(seq));
            } else {
                kept = None;
            }
            t.fake.volume("sda1", |v| v.mounts.clear());
            let t = t.starts_with(kept).await;
            // Everybody signs out before that, so the closing after them tells nobody.
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            let (ann, screen) = (t.fake.world.borrow().people.signed_in.clone(), Some(ANN));
            t.change(|w| (w.people.signed_in, w.people.at_screen) = (vec![], None)).await;
            sleep(Duration::from_secs(5)).await;
            t.change(|w| (w.people.signed_in, w.people.at_screen) = (ann, screen)).await;
            assert_eq!(t.states(ANN), [VolumeState::Closed]);
            is_told_once(&t, "its entry has gone").await;
        }
    });
}

/// On a disk that was never open for writing nothing is lost, however its rest ends.
#[test]
fn a_rest_of_what_is_only_read() {
    let kept = |t: &Trial| t.fake.world.borrow().kept.as_ref().unwrap().get(41);
    trial(|| async {
        for ends in ["busy", "refused", "another is open"] {
            let t = Trial::new(vec![locked(41, "sda", &["HOLIDAY", "WORK"])]);
            t.change(|w| w.is_still = true).await;
            opened(t.open_to_rest(ANN, HOLIDAY).await);
            t.change(|w| match ends {
                "busy" => drop(w.held_until.insert("sda1".into(), Instant::now() + Duration::from_secs(3600))),
                "refused" => drop(w.refuses_closing.insert("sda1".into())),
                _ => {}
            })
            .await;
            if ends == "another is open" {
                opened(t.open(ANN, "boot-41-p2").await);
            }
            t.rest().await;
            assert_eq!(t.states(ANN)[0] == VolumeState::Closed, ends == "another is open");
            assert_eq!(kept(&t), Account::Clean, "{ends}");
            // Whatever is open goes by itself.
            ["sda1", "sda2"].iter().for_each(|v| t.fake.volume(v, |v| v.mounts.clear()));
            t.change(|_| {}).await;
            assert_eq!(t.taking_out(ANN).0, Safety::Safe, "{ends}");
            t.change(|w| w.disks.clear()).await;
            assert_eq!(t.pulls(ANN), [(false, Writing::No)], "{ends}");
        }
    });
    // The other one goes meanwhile, and something else uses the disk.
    trial(|| async {
        let t = Trial::new(vec![locked(41, "sda", &["HOLIDAY", "WORK"])]);
        t.change(|w| (w.is_still, w.is_used, w.writing) = (true, true, [("sda1".into(), Duration::from_secs(2))].into())).await;
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        opened(t.open(ANN, "boot-41-p2").await);
        t.rest().await;
        t.fake.volume("sda2", |v| v.mounts.clear());
        t.change(|_| {}).await;
        sleep(Duration::from_secs(5)).await;
        assert_eq!((t.states(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed; 2], Safety::NotKnown));
    });
}

/// A rest takes away only the mark that it has set itself, and only if nothing can have been
/// lost by it.
#[test]
fn a_rest_takes_away_its_own_mark_alone() {
    let is_marked = |records: &Option<Records>| matches!(records.as_ref().unwrap().get(41), Account::Closing(_) | Account::Lost);
    let held = |time| [("sda1".into(), Instant::now() + Duration::from_secs(time))].into();
    // Another volume is open to be written to, so the disk is not asked yet.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY", "WORK"]).await;
        t.rest().await;
        assert_eq!(t.states(ANN), [VolumeState::Closed, VolumeState::Open]);
        assert!(is_marked(&t.fake.world.borrow().kept));
    });
    // Something was lost before, and the volume was never away.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.change(|w| (w.errors, w.held_until) = (1, held(3600))).await;
        t.rest().await;
        assert_eq!(t.states(ANN), [VolumeState::Open]);
        assert!(is_marked(&t.fake.world.borrow().kept));
    });
    // It was never away either, and an eject has begun meanwhile.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        t.change(|w| (w.held_until, w.writing) = (held(3600), [("sda1".into(), Duration::from_secs(2))].into())).await;
        t.rest().await;
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(100)).await;
        t.fake.world.borrow_mut().held_until.clear();
        assert!(is_done(&eject.await.unwrap()));
        assert!(is_marked(&t.fake.world.borrow().kept_at_flush));
    });
}

#[test]
fn a_disk_with_two_volumes_rests_when_both_do() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY", "WORK"]).await;
        t.fake.world.borrow_mut().moved += 1; // from now on both are quiet
        let (_, written) = t.soon().await;
        assert_eq!(t.rests(ANN), [Some(Rest::Soon); 2]);
        assert_eq!(t.may_rest(ANN, "boot-41-p2", written), Reply::MayRest { is_soon: true });
        sleep(Duration::from_millis(1500)).await;
        assert_eq!((t.states(ANN), t.rests(ANN)), (vec![VolumeState::Open, VolumeState::Closed], vec![None, Some(Rest::Closed)]));
        assert_eq!(t.taking_out(ANN).0, Safety::NotSafe);
        t.rest().await;
        assert_eq!((t.rests(ANN), t.taking_out(ANN).0), (vec![Some(Rest::Closed); 2], Safety::Safe));
        // Both at once. What the first moves is no use of the second.
        opened(t.open_to_rest(ANN, "boot-41-p1").await);
        opened(t.open_to_rest(ANN, "boot-41-p2").await);
        t.fake.world.borrow_mut().moved += 1;
        let (_, written) = t.soon().await;
        for volume in ["boot-41-p1", "boot-41-p2"] {
            assert_eq!(t.may_rest(ANN, volume, written), Reply::MayRest { is_soon: true });
        }
        sleep(Duration::from_millis(1500)).await;
        assert_eq!((t.rests(ANN), t.taking_out(ANN).0), (vec![Some(Rest::Closed); 2], Safety::Safe));
    });
    // And one that is used while the first is closed does not rest.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY", "WORK"]).await;
        t.fake.world.borrow_mut().moved += 1; // from now on both are quiet
        t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_millis(300));
        let (_, written) = t.soon().await;
        for volume in ["boot-41-p1", "boot-41-p2"] {
            assert_eq!(t.may_rest(ANN, volume, written), Reply::MayRest { is_soon: true });
        }
        sleep(Duration::from_millis(1100)).await;
        t.fake.world.borrow_mut().moved_on.insert("sda2".into(), 7);
        sleep(Duration::from_millis(1000)).await;
        assert_eq!(t.states(ANN), [VolumeState::Closed, VolumeState::Open]);
        // The computer is switched off: what rests is closed for that now.
        t.change(|w| w.people.is_shutting_down = true).await;
        assert_eq!(t.rests(ANN), [None, None]);
        assert!(t.file(ANN).disks[0].closing.is_some());
    });
    // One is used all the time, and the other one rests.
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY", "WORK"]).await;
        for _ in 0..8 {
            *t.fake.world.borrow_mut().moved_on.entry("sda1".into()).or_default() += 1;
            t.agrees_for(Duration::from_secs(1)).await;
        }
        assert_eq!((t.states(ANN), t.rests(ANN)), (vec![VolumeState::Open, VolumeState::Closed], vec![None, Some(Rest::Closed)]));
    });
    // Whoever opens it after somebody else does not find out that it was just used.
    trial(|| async {
        for uid in [ANN, BOB] {
            let t = Trial::resting(&["HOLIDAY"]).await;
            t.rest().await;
            t.change(|w| w.people.at_screen = Some(uid)).await;
            opened(t.open_to_rest(uid, HOLIDAY).await);
            let began = Instant::now();
            while t.rests(uid) != [Some(Rest::Soon)] {
                sleep(Duration::from_millis(100)).await;
            }
            assert_eq!(began.elapsed() > Duration::from_secs(8), uid == ANN, "{:?}", began.elapsed());
        }
    });
}

/// It has to say by itself how everything ended, whatever the rest has found.
#[test]
fn an_eject_that_waits_for_a_rest() {
    /// Its volume is being closed; or it is closed, and the last of it is written out.
    async fn at_rest(is_closed: bool) -> Trial {
        let t = Trial::resting(&["HOLIDAY"]).await;
        let (_, written) = t.soon().await;
        assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
        if is_closed {
            t.fake.world.borrow_mut().writes_until = Some(Instant::now() + Duration::from_secs(3));
        } else {
            t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_secs(2));
        }
        sleep(Duration::from_millis(1500)).await;
        t.change(|_| {}).await;
        assert_eq!(t.states(ANN)[0] == VolumeState::Closed, is_closed);
        t
    }
    trial(|| async {
        for is_closed in [false, true] {
            // Something uses the disk when the eject comes to it.
            let t = at_rest(is_closed).await;
            t.fake.world.borrow_mut().after_flush = is_closed.then_some(|w| w.is_used = true);
            t.fake.world.borrow_mut().is_used = !is_closed;
            assert!(has_failed(&t.eject(ANN, "boot-41").await), "{is_closed}");
            assert_eq!((t.states(ANN), t.rests(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], vec![None], Safety::NotKnown), "{is_closed}");
            // Or the service ends before that eject has.
            let kept = t.fake.world.borrow().kept_at_flush.clone();
            assert_eq!(t.starts_with(kept).await.taking_out(ANN).0, Safety::NotKnown, "{is_closed}");

            // How things are cannot be read any more, so the eject does not come to a flush.
            let t = at_rest(is_closed).await;
            t.fake.world.borrow_mut().after_flush = Some(|w| w.is_lost = true);
            let end = t.eject(ANN, "boot-41").await;
            assert_eq!(has_failed(&end), is_closed, "{end:?}");
            t.change(|w| w.is_lost = false).await;
            assert_eq!(t.taking_out(ANN).0, if is_closed { Safety::NotKnown } else { Safety::Safe });

            // All is well, and the disk is asked no more often than it has to be.
            let t = at_rest(is_closed).await;
            t.done();
            assert!(is_done(&t.eject(ANN, "boot-41").await));
            assert!(is_closed || t.done().iter().filter(|d| *d == "flush sda").count() == 1);

            // The stick is pulled out: during the rest, or when that has ended and the eject
            // is at its own part.
            for after in [100, 2000] {
                let t = at_rest(is_closed).await;
                t.fake.world.borrow_mut().after_flush = is_closed.then_some(|w| w.is_used = true);
                t.fake.world.borrow_mut().is_used = !is_closed;
                let eject = t.eject_later(ANN, "boot-41");
                sleep(Duration::from_millis(after)).await;
                assert!(!eject.is_finished());
                t.change(|w| (w.disks, w.writes_until) = (vec![], None)).await;
                assert!(matches!(eject.await.unwrap(), Reply::NotEjected { end: Ended::Gone, .. }));
                assert_eq!(t.pulls(ANN), [(true, Writing::Yes)], "{is_closed} {after}");
            }
        }
    });
    // Ann signs out, and the last of it cannot be written. Bob reads that, as after any
    // sign-out.
    trial(|| async {
        for is_closed in [false, true] {
            let t = at_rest(is_closed).await;
            t.change(|w| {
                w.flush_fails = true;
                w.people.signed_in.remove(0);
                w.people.at_screen = Some(BOB);
            })
            .await;
            assert_eq!(t.file(BOB).disks[0].closing.as_ref().map(|c| c.asked_by), Some(AskedBy::SignOut), "{is_closed}");
            sleep(Duration::from_secs(6)).await;
            let told: Vec<_> = t.file(BOB).ejected.iter().map(|e| (e.asked_by, e.end)).collect();
            assert_eq!((told, t.taking_out(BOB).0), (vec![(AskedBy::SignOut, Ended::Failed)], Safety::NotKnown), "{is_closed}");
        }
    });
    // The computer is switched off meanwhile: the disk is not to be taken out, and is closed
    // for that until it has ended.
    trial(|| async {
        let t = at_rest(true).await;
        t.change(|w| w.people.is_shutting_down = true).await;
        assert_eq!(t.file(ANN).disks[0].closing.as_ref().map(|c| c.asked_by), Some(AskedBy::Shutdown));
        sleep(Duration::from_secs(5)).await;
        assert_eq!((&t.file(ANN).disks[0].closing, t.taking_out(ANN).0), (&None, Safety::Safe));
    });
}

#[test]
fn an_eject_or_a_loss_in_the_middle_of_a_rest() {
    // Ejected at the word, and while it is closed.
    trial(|| async {
        for after in [500, 1500] {
            let t = Trial::resting(&["HOLIDAY"]).await;
            t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_secs(2));
            let (_, written) = t.soon().await;
            assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
            sleep(Duration::from_millis(after)).await;
            assert!(is_done(&t.eject(ANN, "boot-41").await));
            assert_eq!((t.states(ANN), t.rests(ANN), t.taking_out(ANN).0), (vec![VolumeState::Closed], vec![None], Safety::Safe));
            sleep(Duration::from_secs(5)).await;
            assert_eq!(t.rests(ANN), [None]);
        }
    });
    // Pulled out while it is closed: something was still to be written.
    trial(|| async {
        for is_listed_on in [false, true] {
            let t = Trial::resting(&["HOLIDAY"]).await;
            t.change(|w| (w.is_listed_on, w.writing) = (is_listed_on, [("sda1".into(), Duration::from_secs(1))].into())).await;
            t.fake.world.borrow_mut().pulled.insert("sda1".into());
            t.rest().await;
            t.change(|w| w.disks.clear()).await;
            sleep(Duration::from_secs(2)).await;
            t.change(|_| {}).await;
            assert_eq!(t.file(ANN).vanished.iter().map(|v| (v.was_open, v.was_writing)).collect::<Vec<_>>(), [(true, Writing::Yes)], "{is_listed_on}");
        }
    });
}

#[test]
fn whether_it_is_written_to() {
    trial(|| async {
        let t = Trial::resting(&["HOLIDAY"]).await;
        let why = |t: &Trial| t.file(ANN).disks[0].taking_out.unwrap().why;
        assert_eq!(why(&t), None);
        let since = t.taking_out(ANN).1;
        sleep(Duration::from_secs(4)).await;
        assert_eq!(why(&t), Some(Why::Open));
        t.fake.world.borrow_mut().is_still = false;
        sleep(Duration::from_secs(12)).await;
        assert_eq!(why(&t), Some(Why::Writing));
        t.fake.world.borrow_mut().is_still = true;
        sleep(Duration::from_secs(4)).await;
        assert_eq!((why(&t), t.taking_out(ANN).1), (Some(Why::Open), since), "the word is the same");
        // An eject waits for who holds it, and then for what is still to be written.
        let step = |t: &Trial| t.file(ANN).disks[0].closing.as_ref().and_then(|c| c.step);
        t.change(|w| (w.held_until, w.writes_until) = ([("sda1".into(), Instant::now() + Duration::from_millis(600))].into(), Some(Instant::now() + Duration::from_secs(3)))).await;
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_millis(300)).await;
        assert_eq!(step(&t), Some(Step::Asking));
        sleep(Duration::from_millis(900)).await;
        assert_eq!(step(&t), Some(Step::Writing));
        assert!(is_done(&eject.await.unwrap()));
        assert_eq!(why(&t), None);
    });
}

// ---- Several people at one disk ----

impl Trial {
    /// Ann, Bob and Eve are signed in. These have opened the first volume, one after the
    /// other, each of them at the screen; the last one is still there.
    async fn together(labels: &[&str], who: &[u32]) -> Trial {
        let t = Trial::new(vec![base::Disk { switch: None, ..stick(41, "sda", labels) }]);
        t.change(|w| {
            w.people.signed_in.push(Person { uid: EVE, name: "eve".into() });
            w.is_still = true;
        })
        .await;
        for uid in who {
            t.change(|w| w.people.at_screen = Some(*uid)).await;
            opened(t.open_to_rest(*uid, HOLIDAY).await);
        }
        t.done();
        t
    }

    async fn signs_out(&self, uid: u32) {
        self.change(|w| w.people.signed_in.retain(|p| p.uid != uid)).await;
    }

    async fn signs_in(&self, uid: u32, name: &str) {
        self.change(|w| w.people.signed_in.push(Person { uid, name: name.into() })).await;
    }

    /// Of the first disk: for whom else it is open.
    fn others(&self, uid: u32) -> Vec<String> {
        self.file(uid).disks[0].also_open_for.clone().unwrap_or_default()
    }

    /// The last eject in this person's file: who asked, how it ended, and who holds it.
    fn told(&self, uid: u32) -> Option<(Option<String>, Ended, Option<Vec<String>>)> {
        self.file(uid).ejected.last().map(|e| (e.asked_by_other.clone(), e.end, e.held_by.clone()))
    }

    /// What was asked of udisks, of the program and of the disk since the last time.
    fn asked(&self) -> Vec<String> {
        self.done().into_iter().filter(|d| !d.starts_with("100") && !d.starts_with("closed")).collect()
    }

    fn holds(&self, what: &[&str], time: u64) {
        let until = Instant::now() + Duration::from_secs(time);
        self.fake.world.borrow_mut().held_until = what.iter().map(|w| (w.to_string(), until)).collect();
    }
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn each_of_several_people_has_an_opening_of_their_own() {
    trial(|| async {
        let t = Trial::together(&["HOLIDAY", "MORE"], &[ANN]).await;
        let anns = t.file(ANN).disks.remove(0);
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        // Bob finds the disk with everything that is on it, and nothing of it open.
        assert_eq!((t.states(BOB), t.others(BOB)), (vec![VolumeState::Closed; 2], names(&["ann"])));
        assert_eq!(t.file(BOB).can, Some(vec![crate::messages::Can::SharedOpen]));
        t.done();
        let (opening, folder) = opened(t.open(BOB, HOLIDAY).await);
        assert_eq!(t.asked(), ["view sda1 for bob"]);
        assert!(folder.starts_with("/run/media/bob/boot-41-p1-v") && Some(opening) > anns.volumes[0].opening, "{folder}");
        assert_eq!(t.file(BOB).disks[0].volumes[0].folder.as_ref(), Some(&folder));
        // Ann's stays as it was.
        let now = t.file(ANN).disks.remove(0);
        assert_eq!((&now.volumes, now.also_open_for), (&anns.volumes, Some(names(&["bob"]))));
        // Another volume that nobody has open is udisks' again. A second Open is the same one.
        opened(t.open(BOB, "boot-41-p2").await);
        assert_eq!(opened(t.open(BOB, HOLIDAY).await), (opening, folder));
        assert_eq!(t.asked(), ["open sda2"]);
        assert_eq!(t.states(ANN), [VolumeState::Open, VolumeState::Closed]);
        // And a third person: in the order of their openings, never oneself.
        t.change(|w| w.people.at_screen = Some(EVE)).await;
        opened(t.open(EVE, HOLIDAY).await);
        assert_eq!([ANN, BOB, EVE].map(|uid| t.others(uid)), [names(&["bob", "eve"]), names(&["ann", "eve"]), names(&["ann", "bob"])]);
        // Somebody behind still finds a disk that they have open.
        assert_eq!(opened(t.open(ANN, HOLIDAY).await).0, anns.volumes[0].opening.unwrap());
        assert_eq!(t.open(ANN, "boot-41-p2").await, refused(Refused::Behind));
    });
}

#[test]
fn a_view_that_cannot_be_made() {
    trial(|| async {
        let t = Trial::together(&["HOLIDAY"], &[ANN]).await;
        let anns = t.file(ANN).disks[0].volumes.clone();
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        let view = |t: &Trial| t.asked();
        for (what, asked) in [("refuses", vec!["view sda1 for bob"]), ("loses", vec!["view sda1 for bob", "close sda1 of bob"]), ("old", vec!["view sda1 for bob", "close sda1 of bob"])] {
            t.change(|w| (w.refuses, w.loses_answer, w.old_folder) = (what == "refuses", what == "loses", what == "old")).await;
            t.done();
            assert_eq!(t.open(BOB, HOLIDAY).await, Reply::NotOpened, "{what}");
            // (Of an old folder, the program is asked for the one that it should have been.)
            assert_eq!(view(&t), asked, "{what}");
            if what != "old" {
                assert_eq!((t.states(BOB), t.others(ANN)), (vec![VolumeState::Failed], vec![]), "{what}");
                assert_eq!(t.fake.world.borrow().disks[0].volumes[0].mounts.len(), 1, "{what}");
            }
            // It is Bob's opening that failed. Nothing of Ann's is touched.
            assert_eq!(t.file(ANN).disks[0].volumes, anns, "{what}");
        }
    });
}

/// Nor does it say anything of the disk, if it surely opened nothing.
#[test]
fn a_refused_view_leaves_the_eject_as_it_was() {
    trial(|| async {
        let t = Trial::together(&["HOLIDAY"], &[ANN]).await;
        t.change(|w| (w.refuses, w.people.at_screen) = (true, Some(BOB))).await;
        assert_eq!(t.open(BOB, HOLIDAY).await, Reply::NotOpened);
        t.change(|w| (w.refuses, w.people.at_screen) = (false, Some(ANN))).await;
        assert!(is_done(&t.eject(ANN, "boot-41").await));
        assert_eq!(t.taking_out(ANN).0, Safety::Safe);
    });
}

#[test]
fn an_eject_closes_everybodys_and_each_of_them_reads_it_once() {
    trial(|| async {
        // Bob need not have it open himself.
        let t = Trial::together(&["HOLIDAY"], &[ANN, EVE]).await;
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        t.done();
        let Reply::Ejected { eject, asked_by_other: None, .. } = t.eject(BOB, "boot-41").await else { panic!() };
        // What udisks made comes last, and the disk is asked when nothing is open any more.
        assert_eq!(t.asked(), ["close sda1 of eve", "close sda1", "flush sda"]);
        assert_eq!(t.told(BOB), Some((None, Ended::Done, None)));
        // Ann and Eve are behind, and nothing of theirs held it: they read who it was.
        for uid in [ANN, EVE] {
            assert_eq!(t.told(uid), Some((Some("bob".into()), Ended::Done, None)));
            assert_eq!((t.file(uid).ejected.len(), t.file(uid).ejected[0].eject), (1, eject));
            assert_eq!(t.file(uid).disks, [], "behind, with nothing open");
        }
        assert_eq!((t.states(BOB), t.others(BOB), t.taking_out(BOB).0), (vec![VolumeState::Closed], vec![], Safety::Safe));
        // Opened again: a new opening, and what was read of the eject stays.
        t.change(|w| w.people.at_screen = Some(ANN)).await;
        let (opening, _) = opened(t.open(ANN, HOLIDAY).await);
        assert!(opening > eject);
        assert_eq!((t.states(ANN), t.told(ANN)), (vec![VolumeState::Open], Some((Some("bob".into()), Ended::Done, None))));
    });
}

#[test]
fn what_somebody_holds_stays_open_and_the_rest_is_closed() {
    use VolumeState::{Closed, Open};
    trial(|| async {
        // Of three, one holds it: the view, then what udisks made.
        for (held, who, uid) in [("sda1 of eve", "eve", EVE), ("sda1", "ann", ANN)] {
            let t = Trial::together(&["HOLIDAY"], &[ANN, BOB, EVE]).await;
            t.change(|w| w.people.at_screen = Some(BOB)).await;
            t.holds(&[held], 3600);
            let before = t.file(uid).disks[0].volumes.clone();
            let Reply::NotEjected { end: Ended::Busy, volumes, held_by, asked_by_other: None, .. } = t.eject(BOB, "boot-41").await else { panic!() };
            assert_eq!((volumes, held_by), (Some(names(&[HOLIDAY])), Some(names(&[who]))), "{held}");
            assert_eq!((t.states(BOB), t.others(BOB)), (vec![Closed], names(&[who])));
            // Whoever holds it keeps it as it was, and is not told their own name.
            assert_eq!((&t.file(uid).disks[0].volumes, t.told(uid)), (&before, Some((Some("bob".into()), Ended::Busy, None))));
            // Of the third, it is closed, though nothing of theirs held it.
            let third = ANN + EVE - uid;
            assert_eq!((t.file(third).disks, t.told(third)), (vec![], Some((Some("bob".into()), Ended::Busy, Some(names(&[who]))))));
            assert_eq!(t.taking_out(BOB).0, Safety::NotSafe);
        }
        // Two hold it, and one of them asks.
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB, EVE]).await;
        t.holds(&["sda1", "sda1 of eve"], 3600);
        let Reply::NotEjected { held_by, .. } = t.eject(EVE, "boot-41").await else { panic!() };
        assert_eq!(held_by, Some(names(&["ann"])));
        assert_eq!((t.told(EVE), t.told(ANN)), (Some((None, Ended::Busy, held_by)), Some((Some("eve".into()), Ended::Busy, Some(names(&["eve"]))))));
        assert_eq!((t.states(ANN), t.states(EVE), t.told(BOB)), (vec![Open], vec![Open], Some((Some("eve".into()), Ended::Busy, Some(names(&["ann", "eve"]))))));
        // They let go in time.
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        let until = Instant::now() + Duration::from_millis(600);
        t.fake.world.borrow_mut().held_until = BTreeMap::from([("sda1".into(), until), ("sda1 of bob".into(), until)]);
        assert!(is_done(&t.eject(BOB, "boot-41").await));
    });
}

#[test]
fn who_may_eject_what_others_have_open() {
    trial(|| async {
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        // Somebody behind would close it for whoever is at the screen.
        assert_eq!(t.eject(ANN, "boot-41").await, refused(Refused::Behind));
        t.change(|w| w.people.at_screen = Some(EVE)).await;
        assert_eq!(t.eject(ANN, "boot-41").await, refused(Refused::Behind));
        // Two at once are one eject, and each of them hears who began it. The files say it
        // while it goes on.
        t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_secs(5));
        let first = t.eject_later(EVE, "boot-41");
        sleep(Duration::from_secs(1)).await;
        let closing = |uid| t.file(uid).disks[0].closing.clone().unwrap().asked_by_other;
        t.change(|_| {}).await;
        assert_eq!([ANN, BOB, EVE].map(closing), [Some("eve".into()), Some("eve".into()), None]);
        assert_eq!((t.states(ANN), t.states(BOB)), (vec![VolumeState::Closing], vec![VolumeState::Closed]));
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        assert!(matches!(t.eject(BOB, "boot-41").await, Reply::Ejected { asked_by_other: Some(eve), .. } if eve == "eve"));
        assert!(matches!(first.await.unwrap(), Reply::Ejected { asked_by_other: None, .. }));
        // With nobody else there, somebody behind may.
        opened(t.open(BOB, HOLIDAY).await);
        t.change(|w| w.people.at_screen = Some(ANN)).await;
        assert!(is_done(&t.eject(BOB, "boot-41").await));
    });
}

/// The account of what a disk has lost is the disk's: one person's rest does not end it while
/// somebody else has something open, whatever else that person does then.
#[test]
fn a_rest_of_one_persons_does_not_end_the_disks_account() {
    // What Ann has open, by its volume, and Bob the first one.
    for (labels, anns) in [(&["HOLIDAY"][..], HOLIDAY), (&["HOLIDAY", "MORE"], "boot-41-p2")] {
        for is_lost_before in [true, false] {
            for (then, is_new_process) in [("nothing", false), ("nothing", true), ("opened again", false), ("opened again", true)] {
                trial(|| async {
                    let mut t = Trial::together(labels, &[]).await;
                    opened(t.open_to_rest(ANN, anns).await);
                    t.change(|w| w.people.at_screen = Some(BOB)).await;
                    // Bob did not agree to a rest: his goes on.
                    opened(t.open(BOB, HOLIDAY).await);
                    t.fake.world.borrow_mut().errors += u64::from(is_lost_before);
                    let place = labels.len() - 1;
                    while t.rests(ANN)[place] != Some(Rest::Soon) {
                        sleep(Duration::from_millis(100)).await;
                    }
                    t.done();
                    assert_eq!(t.may_rest(ANN, anns, t.file(ANN).written), Reply::MayRest { is_soon: true });
                    sleep(Duration::from_millis(1500)).await;
                    assert_eq!(t.asked(), [format!("close sda{}", place + 1)], "the disk is not asked to end anything");
                    assert_eq!((t.states(BOB)[0], t.others(BOB), t.taking_out(BOB).0), (VolumeState::Open, vec![], Safety::NotSafe));
                    t.fake.world.borrow_mut().errors += u64::from(!is_lost_before);
                    if is_new_process {
                        let kept = t.fake.world.borrow().kept.clone();
                        t = t.starts_with(kept).await;
                    }
                    if then == "opened again" {
                        t.change(|w| w.people.at_screen = Some(ANN)).await;
                        opened(t.open(ANN, anns).await);
                        t.change(|w| w.people.at_screen = Some(BOB)).await;
                    }
                    let case = format!("{labels:?}, lost before: {is_lost_before}, {then}, new process: {is_new_process}");
                    assert!(has_failed(&t.eject(BOB, "boot-41").await), "{case}");
                    assert_eq!(t.taking_out(BOB).0, Safety::NotKnown, "{case}");
                });
            }
        }
    }
    // And with nothing lost, the eject says so.
    trial(|| async {
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        t.rest().await;
        assert!(is_done(&t.eject(BOB, "boot-41").await));
        assert_eq!(t.taking_out(BOB).0, Safety::Safe);
    });
}

#[test]
fn a_disk_of_two_people_is_safe_when_both_rest() {
    trial(|| async {
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        t.fake.world.borrow_mut().moved += 1; // from now on it is quiet for both
        let (_, written) = t.soon().await;
        // Bob's desktop has not said a word: only Ann's is closed.
        assert_eq!(t.rests(BOB), [Some(Rest::Soon)]);
        assert_eq!(t.may_rest(ANN, HOLIDAY, written), Reply::MayRest { is_soon: true });
        sleep(Duration::from_millis(1500)).await;
        assert_eq!((t.states(BOB), t.rests(BOB), t.taking_out(BOB).0), (vec![VolumeState::Open], vec![None], Safety::NotSafe));
        // Ann comes back to it. What udisks made is gone, so hers is made from Bob's.
        t.change(|w| w.people.at_screen = Some(ANN)).await;
        assert_eq!(t.rests(ANN), [Some(Rest::Closed)]);
        t.done();
        opened(t.open_to_rest(ANN, HOLIDAY).await);
        assert_eq!(t.asked(), ["view sda1 for ann"]);
        // Both agree, each for their own.
        let until = Instant::now() + Duration::from_secs(200);
        while t.taking_out(ANN).0 != Safety::Safe {
            assert!(Instant::now() < until, "it never rests");
            for uid in [ANN, BOB] {
                if t.fake.world.borrow().files[&uid].disks.first().is_some_and(|d| d.volumes[0].rest == Some(Rest::Soon)) {
                    t.may_rest(uid, HOLIDAY, t.file(uid).written);
                }
            }
            sleep(Duration::from_millis(200)).await;
        }
        assert_eq!(t.asked().iter().filter(|d| *d == "flush sda").count(), 1, "with the last of them, once");
        assert_eq!((t.states(ANN), t.rests(ANN)), (vec![VolumeState::Closed], vec![Some(Rest::Closed)]));
    });
}

#[test]
fn one_of_several_signs_out() {
    trial(|| async {
        for (leaves, stays, what) in [(ANN, BOB, "sda1"), (BOB, ANN, "sda1 of bob")] {
            let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
            t.change(|w| w.people.at_screen = Some(stays)).await;
            let (before, who) = (t.file(stays).disks[0].volumes.clone(), if leaves == ANN { "ann" } else { "bob" });
            t.holds(&[what], 10);
            t.done();
            t.signs_out(leaves).await;
            sleep(Duration::from_secs(8)).await;
            // One try every three seconds, and nobody hears of it.
            assert_eq!((t.asked(), t.others(stays)), (vec![format!("close {what}"); 3], names(&[who])));
            assert_eq!(t.file(stays).disks[0].closing, None);
            sleep(Duration::from_secs(5)).await;
            assert_eq!((t.asked(), t.others(stays)), (vec![format!("close {what}"); 2], vec![]));
            // The other's goes on, and no more is tried.
            assert_eq!((&t.file(stays).disks[0].volumes, t.told(stays), t.taking_out(stays).0), (&before, None, Safety::NotSafe));
            sleep(Duration::from_secs(60)).await;
            assert_eq!(t.asked(), Vec::<String>::new());
            // Closed until it is opened again.
            t.signs_in(leaves, who).await;
            t.change(|w| w.people.at_screen = Some(leaves)).await;
            assert_eq!((t.states(leaves), t.rests(leaves)), (vec![VolumeState::Closed], vec![None]));
            opened(t.open(leaves, HOLIDAY).await);
            assert!(is_done(&t.eject(leaves, "boot-41").await));
        }
        // Back before it could be closed: it stays.
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        t.holds(&["sda1"], 8);
        t.signs_out(ANN).await;
        sleep(Duration::from_secs(4)).await;
        t.signs_in(ANN, "ann").await;
        sleep(Duration::from_secs(20)).await;
        assert_eq!(t.states(ANN), [VolumeState::Open]);
        // The last of them: that is the closing for a sign-out.
        t.holds(&["sda1", "sda1 of bob"], 6);
        t.done();
        t.change(|w| (w.people.signed_in.retain(|p| p.uid == EVE), w.people.at_screen = Some(EVE)).0).await;
        let closing = t.file(EVE).disks[0].closing.clone().unwrap();
        assert_eq!((closing.asked_by, closing.asked_by_other, t.others(EVE)), (AskedBy::SignOut, None, names(&["ann", "bob"])));
        sleep(Duration::from_secs(12)).await;
        assert_eq!((t.told(EVE), t.taking_out(EVE).0), (Some((None, Ended::Done, None)), Safety::Safe));
        // One after the other, with an eject in between: it is one eject, and it ends.
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        t.holds(&["sda1"], 5);
        t.signs_out(ANN).await;
        assert!(matches!(t.eject(BOB, "boot-41").await, Reply::NotEjected { end: Ended::Busy, held_by: Some(who), .. } if who == names(&["ann"])));
        sleep(Duration::from_secs(20)).await;
        assert_eq!((t.others(BOB), t.taking_out(BOB).0, t.file(BOB).ejected.last().unwrap().asked_by), (vec![], Safety::Safe, AskedBy::SignOut));
    });
}

#[test]
fn a_new_process_finds_what_everybody_has_open() {
    trial(|| async {
        let mut t = Trial::together(&["HOLIDAY"], &[ANN, BOB, EVE]).await;
        let folders = |t: &Trial| [ANN, BOB, EVE].map(|uid| t.file(uid).disks[0].volumes[0].folder.clone().unwrap());
        let before = folders(&t);
        let kept = t.fake.world.borrow().kept.clone();
        t = t.starts_with(kept).await;
        assert_eq!((folders(&t), t.others(EVE)), (before, names(&["ann", "bob"])));
        t.done();
        assert!(is_done(&t.eject(EVE, "boot-41").await));
        assert_eq!(t.asked(), ["close sda1 of bob", "close sda1 of eve", "close sda1", "flush sda"]);
    });
}

/// What udisks made has gone first, and Ann comes back while Bob goes on. The process can end
/// in between, and the next one finds a view alone.
#[test]
fn a_view_stays_when_what_udisks_made_is_gone() {
    trial(|| async {
        for ends in [false, true] {
            let mut t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
            let bobs = t.file(BOB).disks[0].volumes[0].folder.clone().unwrap();
            t.signs_out(ANN).await;
            sleep(Duration::from_secs(1)).await;
            assert_eq!((t.asked(), t.others(BOB)), (names(&["close sda1"]), vec![]));
            if ends {
                let kept = t.fake.world.borrow().kept.clone();
                t = t.starts_with(kept).await;
                assert_eq!((t.states(BOB), t.file(BOB).disks[0].volumes[0].folder.as_ref()), (vec![VolumeState::Open], Some(&bobs)));
            }
            t.signs_in(ANN, "ann").await;
            t.change(|w| w.people.at_screen = Some(ANN)).await;
            t.done();
            let (_, anns) = opened(t.open(ANN, HOLIDAY).await);
            assert!(anns.starts_with("/run/media/ann/boot-41-p1-v"), "{anns}");
            assert_eq!((t.asked(), t.others(ANN)), (names(&["view sda1 for ann"]), names(&["bob"])));
            // Both are closed as views, and udisks is asked for none.
            let end = t.eject(ANN, "boot-41").await;
            assert_eq!(t.asked(), ["close sda1 of ann", "close sda1 of bob", "flush sda"], "{ends}");
            assert_eq!(t.fake.world.borrow().disks[0].volumes[0].mounts, [], "{ends}");
            // A process that finds one of several closed does not know how that ended, and says
            // `failed` once.
            assert_eq!((is_done(&end), has_failed(&end)), (!ends, ends), "{end:?}");
            opened(t.open(ANN, HOLIDAY).await);
            assert!(is_done(&t.eject(ANN, "boot-41").await), "{ends}");
        }
    });
}

/// Lost before the second one opened it, too short a time ago to be seen by a look.
#[test]
fn a_second_persons_opening_begins_no_new_account() {
    trial(|| async {
        for volume in [HOLIDAY, "boot-41-p2"] {
            let t = Trial::together(&["HOLIDAY", "MORE"], &[ANN]).await;
            t.fake.world.borrow_mut().errors += 1;
            t.change(|w| w.people.at_screen = Some(BOB)).await;
            opened(t.open(BOB, volume).await);
            assert!(has_failed(&t.eject(BOB, "boot-41").await), "{volume}");
        }
    });
}

/// One thing at a time goes on with a disk: what ends one could be taken for the other's end.
#[test]
fn an_opening_waits_for_the_closing_after_a_sign_out() {
    trial(|| async {
        let t = Trial::together(&["HOLIDAY", "MORE"], &[ANN, BOB]).await;
        t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_secs(5));
        t.signs_out(ANN).await;
        sleep(Duration::from_millis(100)).await;
        let open = t.open_later(BOB, "boot-41-p2").await;
        sleep(Duration::from_secs(3)).await;
        assert_eq!(t.asked(), ["close sda1"]);
        opened(open.await.unwrap());
        assert_eq!((t.asked(), t.others(BOB)), (names(&["open sda2"]), vec![]));
        assert!(is_done(&t.eject(BOB, "boot-41").await));
    });
}

/// The system closes everything then, also what somebody has left open.
#[test]
fn one_of_several_signs_out_at_a_shut_down() {
    trial(|| async {
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        t.change(|w| w.people.is_shutting_down = true).await;
        t.done();
        t.signs_out(ANN).await;
        sleep(Duration::from_secs(20)).await;
        assert_eq!(t.asked(), Vec::<String>::new());
        // It begins in the middle of the tries.
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        t.holds(&["sda1"], 4);
        t.signs_out(ANN).await;
        t.change(|w| w.people.is_shutting_down = true).await;
        t.done();
        sleep(Duration::from_secs(20)).await;
        assert_eq!(t.asked(), Vec::<String>::new());
    });
}

#[test]
fn a_disk_of_two_people_is_pulled_out() {
    trial(|| async {
        // The volume leaves the list first, and in the middle of one person's rest. For the
        // other it is there until the disk has gone.
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        t.fake.world.borrow_mut().writing.insert("sda1".into(), Duration::from_secs(1));
        t.rest().await;
        let bobs = t.file(BOB).disks[0].volumes.clone();
        t.change(|w| w.disks[0].volumes = vec![base::Volume { place: 0, path: "sda".into(), content: Content::Unreadable, mounts: vec![], ..w.disks[0].volumes[0].clone() }]).await;
        assert_eq!(t.file(BOB).disks[0].volumes, bobs);
        t.change(|w| w.disks.clear()).await;
        assert_eq!(t.pulls(BOB), [(true, Writing::Yes)]);

        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        t.change(|w| w.disks.clear()).await;
        assert_eq!((t.pulls(ANN), t.pulls(BOB)), (vec![(true, Writing::NotKnown)], vec![(true, Writing::NotKnown)]));
        assert_eq!((t.file(ANN).disks.len(), t.file(BOB).disks.len()), (0, 0));
        // The kernel keeps Bob's folder. (Once at the start, for what an earlier process left.)
        assert_eq!(t.fake.world.borrow().cleared, 2);
        let t = Trial::together(&["HOLIDAY"], &[ANN]).await;
        t.change(|w| w.disks.clear()).await;
        assert_eq!(t.fake.world.borrow().cleared, 1, "there was no view");
    });
}

/// It is tried until nothing is left, soon at first, and from the beginning when one more goes.
#[test]
fn views_that_stay_a_while() {
    trial(|| async {
        let t = Trial::together(&["HOLIDAY"], &[ANN, BOB]).await;
        let cleared = || t.fake.world.borrow().cleared;
        t.change(|w| (w.disks.clear(), w.not_cleared = 10).0).await;
        sleep(Duration::from_secs(3)).await;
        assert_eq!((cleared(), t.fake.world.borrow().listed.clone()), (4, BTreeSet::new()));
        sleep(Duration::from_secs(200)).await;
        assert_eq!(cleared(), 8);
        t.change(|w| (w.disks = vec![stick(42, "sdb", &["MORE"]), stick(43, "sdc", &["LAST"])], w.people.at_screen = Some(ANN)).1).await;
        for uid in [ANN, BOB] {
            t.change(|w| w.people.at_screen = Some(uid)).await;
            opened(t.open(uid, "boot-42-p1").await);
        }
        assert_eq!(cleared(), 8);
        t.change(|w| w.disks.retain(|d| d.seq == 43)).await;
        sleep(Duration::from_secs(3)).await;
        assert_eq!((cleared(), t.fake.world.borrow().listed.clone()), (11, BTreeSet::from([43])));
        sleep(Duration::from_secs(3600)).await;
        assert_eq!(cleared(), 12, "nothing is left");
    });
}

/// Nothing is asked for it, so nothing waits either. Whoever has it is in the file.
#[test]
fn what_cannot_be_shared() {
    trial(|| async {
        for kind in [Some("iso9660"), Some("udf"), Some("xfs"), Some("f2fs"), None] {
            let t = Trial::together(&["HOLIDAY"], &[]).await;
            t.change(|w| w.disks[0].volumes[0].file_system = kind.map(Into::into)).await;
            opened(t.open(ANN, HOLIDAY).await);
            t.change(|w| w.people.at_screen = Some(BOB)).await;
            t.done();
            assert_eq!(t.open(BOB, HOLIDAY).await, Reply::NotOpened, "{kind:?}");
            assert_eq!((t.asked(), t.others(BOB), t.states(BOB)), (vec![], names(&["ann"]), vec![VolumeState::Closed]), "{kind:?}");
            // Ann has it still, and again.
            t.change(|w| w.people.at_screen = Some(ANN)).await;
            opened(t.open(ANN, HOLIDAY).await);
        }
    });
}

#[test]
fn the_system_stops_the_writing_for_everybody() {
    trial(|| async {
        // On NTFS, only what somebody has seen tells a fault from a volume that opened so.
        let t = Trial::together(&["HOLIDAY"], &[]).await;
        t.change(|w| w.disks[0].volumes[0].file_system = Some("ntfs".into())).await;
        opened(t.open(ANN, HOLIDAY).await);
        t.change(|w| w.disks[0].volumes[0].mounts[0].is_read_only = true).await;
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        assert!(matches!(t.open(BOB, HOLIDAY).await, Reply::Opened { read_only: Some(ReadOnly::Fault), .. }));
        assert_eq!(t.file(ANN).disks[0].volumes[0].read_only, Some(ReadOnly::Fault));
        assert!(has_failed(&t.eject(BOB, "boot-41").await));
        // And one that another computer did not close is that for everybody.
        let t = Trial::together(&["HOLIDAY"], &[]).await;
        t.change(|w| (w.disks[0].volumes[0].file_system, w.refuses_writing) = (Some("ntfs".into()), true)).await;
        for uid in [ANN, BOB] {
            t.change(|w| w.people.at_screen = Some(uid)).await;
            assert!(matches!(t.open(uid, HOLIDAY).await, Reply::Opened { read_only: Some(ReadOnly::NotClean), .. }), "{uid}");
        }
        assert!(is_done(&t.eject(BOB, "boot-41").await));
        // A Windows sleeps on it: that is found before the first opening, and holds for the next one.
        let t = Trial::together(&["HOLIDAY"], &[]).await;
        t.change(|w| (w.disks[0].volumes[0].file_system, w.sleep) = (Some("ntfs".into()), Some(Sleep::Yes))).await;
        for uid in [ANN, BOB] {
            t.change(|w| w.people.at_screen = Some(uid)).await;
            assert!(matches!(t.open(uid, HOLIDAY).await, Reply::Opened { read_only: Some(ReadOnly::Hibernated), .. }), "{uid}");
        }
        let looks = t.done().into_iter().filter(|d| d.starts_with("look into")).count();
        assert_eq!((looks, t.file(ANN).disks[0].volumes[0].read_only), (1, Some(ReadOnly::Hibernated)));
        assert!(is_done(&t.eject(BOB, "boot-41").await));
    });
}

/// A stick that is pulled out while something holds it loses what the kernel has not written yet.
#[test]
fn what_is_open_for_writing_is_kept_written() {
    let written = |t: &Trial| t.fake.world.borrow().written_out.iter().map(|(_, seq, place)| (*seq, *place)).collect::<Vec<_>>();
    let begun = |t: &Trial| std::mem::take(&mut t.fake.world.borrow_mut().done_written);
    // FAT and exFAT that are open for writing, and nothing else.
    trial(|| async {
        let mut other = stick(42, "sdb", &["LINUX", "SWITCH", "CLOSED"]);
        other.volumes[0].file_system = Some("ext4".into());
        other.volumes[1].is_locked = true;
        let mut fat = stick(41, "sda", &["HOLIDAY"]);
        fat.volumes[0].file_system = Some("vfat".into());
        let t = Trial::new(vec![fat, other]);
        t.change(|_| {}).await;
        assert_eq!(written(&t), []);
        for volume in ["boot-41-p1", "boot-42-p1", "boot-42-p2"] {
            opened(t.open(ANN, volume).await);
        }
        sleep(Duration::from_secs(3)).await;
        assert_eq!((written(&t), begun(&t)), (vec![(41, 1)], vec![(41, 1)]));
        // Closed by somebody else: it ends.
        t.fake.volume("sda1", |v| v.mounts.clear());
        t.change(|_| {}).await;
        sleep(Duration::from_secs(3)).await;
        assert_eq!(written(&t), []);
    });
    // An eject waits for what is being written out, and asks udisks only then.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| w.write_out_takes = Duration::from_secs(20)).await;
        opened(t.open(ANN, "boot-41-p1").await);
        sleep(Duration::from_secs(3)).await;
        t.done();
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_secs(10)).await;
        assert!(!eject.is_finished() && !t.done().iter().any(|d| d.starts_with("close")));
        assert!(is_done(&eject.await.unwrap()), "not busy, and not failed");
        assert_eq!(written(&t), []);
    });
    // Busy: it goes on as before.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| { w.held_until.insert("sda1".into(), Instant::now() + Duration::from_secs(30)); }).await;
        opened(t.open(ANN, "boot-41-p1").await);
        sleep(Duration::from_secs(3)).await;
        assert!(!is_done(&t.eject(ANN, "boot-41").await));
        sleep(Duration::from_secs(3)).await;
        assert_eq!(written(&t), [(41, 1)]);
    });
    // It could not be written out: the kernel says that once, so the eject has to.
    for (how, is_lost) in [(Fault::Lost("a test".into()), true), (Fault::Refused("a test".into()), false)] {
        trial(|| async {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            t.change(|w| w.write_out_ends = Some((Duration::from_secs(5), how))).await;
            opened(t.open(ANN, "boot-41-p1").await);
            sleep(Duration::from_secs(10)).await;
            assert_eq!(begun(&t).len(), 1, "not again at once");
            sleep(Duration::from_secs(40)).await;
            assert!(!begun(&t).is_empty(), "and again after a while");
            let end = t.eject(ANN, "boot-41").await;
            assert!(if is_lost { has_failed(&end) } else { is_done(&end) }, "{end:?}");
        });
    }
}

/// The next process cannot hear what a round that was under way has to say.
#[test]
fn a_restart_in_the_middle_of_a_round_is_a_loss() {
    for is_in_round in [true, false] {
        trial(|| async move {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            t.change(|w| w.is_in_round = is_in_round).await;
            opened(t.open(ANN, "boot-41-p1").await);
            sleep(Duration::from_secs(3)).await;
            let t = Trial::start(t.fake.clone());
            sleep(Duration::from_secs(3)).await;
            let end = t.eject(ANN, "boot-41").await;
            assert!(if is_in_round { has_failed(&end) } else { is_done(&end) }, "in a round: {is_in_round}: {end:?}");
        });
    }
}

/// Until the file says `soon` of this volume of the first disk, and the desktop's word for it.
async fn told_to_rest(t: &Trial, place: usize) {
    let name = t.file(ANN).disks[0].volumes[place - 1].volume.clone();
    for _ in 0..600 {
        if t.file(ANN).disks[0].volumes[place - 1].rest == Some(Rest::Soon) {
            assert!(matches!(t.may_rest(ANN, &name, t.file(ANN).written), Reply::MayRest { is_soon: true }));
            return;
        }
        sleep(Duration::from_millis(100)).await;
    }
    panic!("no word of a rest");
}

fn two_volumes() -> Trial {
    Trial::new(vec![stick(41, "sda", &["ONE", "TWO"])])
}

/// All are told to end at once. The healthy volume is closed; the eject says that it has not
/// finished, and the writing out stays on the books until it ends.
#[test]
fn a_stuck_writing_out_holds_up_its_own_volume_alone() {
    trial(|| async {
        let t = two_volumes();
        t.change(|w| {
            w.stuck.insert((41, 1));
            w.is_still = true;
        })
        .await;
        opened(t.open(ANN, "boot-41-p1").await);
        opened(t.open(ANN, "boot-41-p2").await);
        sleep(Duration::from_secs(3)).await;
        t.done();
        let eject = t.eject_later(ANN, "boot-41");
        sleep(Duration::from_secs(5)).await;
        let done = t.done();
        assert!(done.iter().any(|d| d == "closed sda2") && !done.iter().any(|d| d.contains("sda1")), "{done:?}");
        let began = Instant::now();
        let end = eject.await.unwrap();
        assert!(has_failed(&end), "{end:?}");
        assert!(began.elapsed() < Duration::from_secs(70), "{:?}", began.elapsed());
        assert_eq!(t.taking_out(ANN).0, Safety::NotSafe);
        sleep(Duration::from_secs(90)).await;
        let of = |t: &Trial| t.fake.world.borrow().done_written.iter().filter(|w| **w == (41, 1)).count();
        assert_eq!(of(&t), 1, "no second one while the first has not ended");
        assert!(has_failed(&t.eject(ANN, "boot-41").await), "nor the next eject");
        t.change(|w| w.stuck.clear()).await;
        sleep(Duration::from_secs(5)).await;
        assert!(is_done(&t.eject(ANN, "boot-41").await));
    });
}

/// A slow disk takes as long as it takes, while something moves on it.
#[test]
fn a_slow_writing_out_is_waited_for() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| { w.stuck.insert((41, 1)); }).await;
        opened(t.open(ANN, "boot-41-p1").await);
        sleep(Duration::from_secs(3)).await;
        let eject = t.eject_later(ANN, "boot-41");
        for _ in 0..30 {
            sleep(Duration::from_secs(10)).await;
            t.fake.world.borrow_mut().moved += 1;
        }
        assert!(!eject.is_finished());
        t.fake.world.borrow_mut().stuck.clear();
        assert!(is_done(&eject.await.unwrap()));
    });
}

/// Of a volume that somebody else has closed meanwhile, the writing out can still be at it.
#[test]
fn a_writing_out_of_what_is_not_open_any_more_counts() {
    trial(|| async {
        let t = two_volumes();
        t.change(|w| {
            w.stuck.insert((41, 1));
            w.is_still = true;
        })
        .await;
        opened(t.open(ANN, "boot-41-p1").await);
        opened(t.open(ANN, "boot-41-p2").await);
        sleep(Duration::from_secs(3)).await;
        t.fake.volume("sda1", |v| v.mounts.clear());
        t.change(|_| {}).await;
        sleep(Duration::from_secs(3)).await;
        let end = t.eject(ANN, "boot-41").await;
        assert!(has_failed(&end), "{end:?}");
        assert!(t.taking_out(ANN).0 != Safety::Safe);
    });
    // And the rest of the last open one does not say safe either.
    trial(|| async {
        let t = two_volumes();
        t.change(|w| {
            w.stuck.insert((41, 1));
            w.is_still = true;
        })
        .await;
        opened(t.open(ANN, "boot-41-p1").await);
        opened(t.open_to_rest(ANN, "boot-41-p2").await);
        sleep(Duration::from_secs(3)).await;
        t.fake.volume("sda1", |v| v.mounts.clear());
        t.change(|_| {}).await;
        told_to_rest(&t, 2).await;
        t.done();
        sleep(Duration::from_secs(5)).await;
        assert!(t.done().iter().any(|d| d == "closed sda2"));
        assert_eq!(t.taking_out(ANN).0, Safety::NotKnown);
    });
}

/// The last look before a rest comes after the writing out has ended.
#[test]
fn what_happens_while_a_writing_out_ends_keeps_a_volume_open() {
    fn moves(w: &mut World) {
        w.moved += 1;
    }
    fn sleeps(w: &mut World) {
        w.people.is_sleeping = true;
    }
    for then in [moves as fn(&mut World), sleeps] {
        trial(|| async move {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            t.change(|w| {
                w.is_still = true;
                w.write_out_takes = Duration::from_millis(300);
                w.on_stop = Some(then);
            })
            .await;
            opened(t.open_to_rest(ANN, "boot-41-p1").await);
            told_to_rest(&t, 1).await;
            t.done();
            // (A sleep is heard of.)
            sleep(Duration::from_millis(1100)).await;
            t.fake.changed.notify_one();
            sleep(Duration::from_secs(3)).await;
            assert!(t.fake.world.borrow().on_stop.is_none(), "it was told to end");
            assert!(!t.done().iter().any(|d| d.starts_with("close")), "not closed");
        });
    }
}

#[test]
fn a_rest_does_not_wait_for_a_stuck_writing_out() {
    trial(|| async {
        let t = two_volumes();
        t.change(|w| {
            w.stuck.insert((41, 1));
            w.is_still = true;
        })
        .await;
        opened(t.open_to_rest(ANN, "boot-41-p1").await);
        opened(t.open(ANN, "boot-41-p2").await);
        told_to_rest(&t, 1).await;
        sleep(Duration::from_millis(1500)).await;
        t.done();
        let began = Instant::now();
        let end = t.eject(ANN, "boot-41").await;
        assert!(has_failed(&end) && t.done().iter().any(|d| d == "closed sda2"), "{end:?}");
        assert!(began.elapsed() < Duration::from_secs(70), "{:?}", began.elapsed());
    });
}

#[test]
fn between_the_tries_after_a_sign_out_the_writing_goes_on() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|w| { w.held_until.insert("sda1".into(), Instant::now() + Duration::from_secs(60)); }).await;
        opened(t.open(ANN, "boot-41-p1").await);
        sleep(Duration::from_secs(3)).await;
        t.change(|w| w.people.signed_in.retain(|p| p.name != "ann")).await;
        sleep(Duration::from_secs(10)).await;
        t.fake.world.borrow_mut().done_written.clear();
        sleep(Duration::from_secs(10)).await;
        assert!(!t.fake.world.borrow().done_written.is_empty());
        sleep(Duration::from_secs(60)).await;
        assert_eq!(t.fake.world.borrow().written_out.len(), 0);
    });
}

/// One that has ended takes no place while it waits to be begun again.
#[test]
fn a_writing_out_that_has_ended_frees_its_place() {
    trial(|| async {
        let disks = (0..20).map(|i| stick(41 + i, &format!("sd{}", (b'a' + i as u8) as char), &["X"])).collect();
        let t = Trial::new(disks);
        t.change(|w| w.write_out_ends = Some((Duration::from_millis(100), Fault::Refused("a test".into())))).await;
        for i in 0..20 {
            opened(t.open(ANN, &format!("boot-{}-p1", 41 + i)).await);
        }
        sleep(Duration::from_secs(10)).await;
        let begun: BTreeSet<_> = t.fake.world.borrow().done_written.iter().copied().collect();
        assert_eq!(begun.len(), 20);
    });
}

/// Also when nothing is open any more.
#[test]
fn a_writing_out_is_ended_when_the_last_volume_has_gone() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        sleep(Duration::from_secs(3)).await;
        assert_eq!(t.fake.world.borrow().written_out.len(), 1);
        t.fake.volume("sda1", |v| v.mounts.clear());
        t.change(|_| {}).await;
        sleep(Duration::from_secs(3)).await;
        assert_eq!(t.fake.world.borrow().written_out.len(), 0);
    });
}
