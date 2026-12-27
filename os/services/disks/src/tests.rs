// SPDX-License-Identifier: MIT
//! The rules against a computer of the tests' own, whose clock turns by itself.
//! What was done and what the files said is one list, so that the order is seen.

use tokio::task::{JoinHandle, LocalSet};

use super::*;
use crate::base::{Count, Errors, Person, Volume};
use crate::messages::{Kind, Name, State, VolumeState};

const ANN: u32 = 1000;
const BOB: u32 = 1001;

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
    /// These go away in the middle of their closing.
    pulled: BTreeSet<String>,
    refuses_writing: bool,
    refuses: bool,
    old_folder: bool,
    is_used: bool,
    held: std::rc::Weak<()>,
    errors: u64,
    errors_at_close: u64,
    /// What the service has kept for a process after it. None: it cannot be read.
    kept: Option<BTreeMap<u64, Errors>>,
    /// The same, at the moment when something was opened.
    kept_at_open: Option<BTreeMap<u64, Errors>>,
    /// These disks do not count their errors.
    counts_none: bool,
    /// Writes that have ended, and whether one has not.
    writes: u64,
    is_asked: bool,
    /// When the kernel writes everything out, this many errors come of it.
    errors_at_write_out: u64,
    flush_fails: bool,
    /// The kernel still writes, though no volume is on its list any more.
    writes_until: Option<Instant>,
    /// Switched off, it is gone before the answer comes; so is a disc.
    goes_at_once: bool,
    event: u64,
}

struct Fake {
    world: RefCell<World>,
    /// Twice while the computer waits with a sleep.
    hold: Rc<()>,
    changed: Notify,
    began: Instant,
}

impl Fake {
    fn is_held(&self) -> bool {
        Rc::strong_count(&self.hold) > 1
    }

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
        if world.is_lost { Err(Fault::Lost("a test".into())) } else { Ok(world.disks.clone()) }
    }

    async fn people(&self) -> Result<People, Fault> {
        Ok(self.world.borrow().people.clone())
    }

    async fn hold(&self, disk: &base::Disk) -> Option<Rc<()>> {
        let held = Rc::new(());
        let mut world = self.world.borrow_mut();
        world.held = Rc::downgrade(&held);
        world.disks.iter().any(|d| d.seq == disk.seq).then_some(held)
    }

    fn is_there(&self, disk: &base::Disk, _: &Rc<()>) -> bool {
        self.world.borrow().disks.iter().any(|d| d.seq == disk.seq)
    }

    async fn look_again(&self, _: &Volume) -> Result<(), Fault> {
        self.world.borrow_mut().event += 1;
        Ok(())
    }

    async fn open(&self, volume: &Volume, person: &str, is_read_only: bool) -> Result<String, Fault> {
        self.do_it(format!("open {}{}", volume.path, if is_read_only { " to read" } else { "" }));
        let kept = self.world.borrow().kept.clone();
        self.world.borrow_mut().kept_at_open = kept;
        sleep(Duration::from_millis(50)).await;
        let (seq, event, is_read_only) = {
            let world = self.world.borrow();
            if world.refuses || (world.refuses_writing && !is_read_only) {
                return Err(Fault::Refused("a test".into()));
            }
            let Some(disk) = world.disks.iter().find(|d| d.volumes.iter().any(|v| v.path == volume.path)) else { return Err(Fault::Refused("gone".into())) };
            (disk.seq, if world.old_folder { 1 } else { world.event }, is_read_only || volume.is_locked || volume.file_system.as_deref() == Some("iso9660"))
        };
        let folder = format!("/run/media/{person}/boot-{seq}-p{}-{event}", volume.place);
        self.volume(&volume.path, |v| v.mount = Some(Mount { person: person.into(), folder: folder.clone(), is_read_only }));
        Ok(folder)
    }

    async fn close(&self, volume: &Volume) -> Result<(), Fault> {
        self.do_it(format!("close {}", volume.path));
        if self.world.borrow().held_until.get(&volume.path).is_some_and(|until| *until > Instant::now()) {
            return Err(Fault::Busy);
        }
        let time = self.world.borrow().writing.get(&volume.path).copied().unwrap_or_default();
        sleep(time).await;
        if self.world.borrow().pulled.contains(&volume.path) {
            self.world.borrow_mut().disks.retain(|d| !d.volumes.iter().any(|v| v.path == volume.path));
            self.changed.notify_one();
            return Ok(()); // as udisks says
        }
        self.volume(&volume.path, |v| v.mount = None);
        let mut world = self.world.borrow_mut();
        world.errors += world.errors_at_close;
        world.done.push(format!("closed {}", volume.path));
        Ok(())
    }

    async fn hold_sleep(&self) -> Option<Box<dyn Any>> {
        Some(Box::new(self.hold.clone()))
    }

    async fn write_out(&self) {
        sleep(Duration::from_millis(20)).await;
        let mut world = self.world.borrow_mut();
        (world.writes, world.errors) = (world.writes + 1, world.errors + world.errors_at_write_out);
    }

    async fn flush(&self, disk: &base::Disk, is_alone: bool) -> Flushed {
        if !is_alone {
            sleep(Duration::from_millis(20)).await;
            assert!(self.is_held(), "it slept before all was written out");
            return if self.world.borrow().flush_fails { Flushed::Failed } else { Flushed::Done };
        }
        self.do_it(format!("flush {}", disk.device));
        if self.world.borrow().is_used || self.is_writing(disk) { Flushed::Used } else { Flushed::Done }
    }

    async fn switch_off(&self, switch: &str) -> Result<(), Fault> {
        self.do_it(format!("off {switch}"));
        self.goes(switch).await;
        self.changed.notify_one();
        Ok(())
    }

    /// As the kernel: not while anybody has the drive open.
    async fn open_tray(&self, tray: &str) -> Result<(), Fault> {
        if self.world.borrow().held.strong_count() > 0 {
            return Err(Fault::Busy);
        }
        self.do_it(format!("tray {tray}"));
        self.goes(tray).await;
        Ok(())
    }

    fn count(&self, _: &base::Disk) -> Option<Count> {
        let world = self.world.borrow();
        (!world.counts_none).then_some(Count { errors: world.errors, written: world.writes, is_asked: world.is_asked, errors_after: world.errors })
    }

    fn written(&self, _: &base::Disk) -> u64 {
        // Ten a second, always.
        self.began.elapsed().as_secs() * 10
    }

    fn is_read_only(&self, folder: &str) -> Option<bool> {
        let world = self.world.borrow();
        world.disks.iter().flat_map(|d| &d.volumes).filter_map(|v| v.mount.as_ref()).find(|m| m.folder == folder).map(|m| m.is_read_only)
    }

    fn last_event(&self) -> u64 {
        self.world.borrow().event
    }

    fn is_writing(&self, _: &base::Disk) -> bool {
        self.world.borrow().writes_until.is_some_and(|until| until > Instant::now())
    }

    fn remember(&self, errors: &BTreeMap<u64, Errors>) {
        self.world.borrow_mut().kept = Some(errors.clone());
    }

    fn remembered(&self) -> Option<BTreeMap<u64, Errors>> {
        self.world.borrow().kept.clone()
    }

    fn first_number(&self) -> u64 {
        1000
    }

    fn say(&self, uid: u32, state: Option<&State>) {
        let mut world = self.world.borrow_mut();
        let said = state.map_or("nothing".into(), |s| {
            let disks = s.disks.iter().map(|d| {
                let volumes: Vec<String> = d.volumes.iter().map(|v| format!("{:?}", v.state)).collect();
                format!("{}{}", if d.closing.is_some() { "ejecting " } else { "" }, volumes.join("+"))
            });
            disks.collect::<Vec<_>>().join(", ")
        });
        world.done.push(format!("{uid}: {said}"));
        match state {
            Some(state) => drop(world.files.insert(uid, state.clone())),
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
        mount: None,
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
        let world = World { disks, people, event: 1, kept: Some(BTreeMap::new()), ..World::default() };
        Trial::start(Rc::new(Fake { world: RefCell::new(world), hold: Rc::default(), changed: Notify::new(), began: Instant::now() }))
    }

    /// The service starts, on a computer that is as it is.
    fn start(fake: Rc<Fake>) -> Trial {
        let disks = Disks::new(fake.clone(), "boot".into());
        spawn_local(watch(disks.clone()));
        Trial { fake, disks }
    }

    /// Changes something, and lets the service hear of it.
    async fn change(&self, how: impl FnOnce(&mut World)) {
        how(&mut self.fake.world.borrow_mut());
        self.fake.changed.notify_one();
        sleep(Duration::from_millis(100)).await;
    }

    async fn open(&self, uid: u32, volume: &str) -> Reply {
        self.disks.open(uid, volume).await
    }

    async fn eject(&self, uid: u32, disk: &str) -> Reply {
        self.disks.eject(uid, disk).await
    }

    fn eject_later(&self, uid: u32, disk: &str) -> JoinHandle<Reply> {
        let (disks, disk) = (self.disks.clone(), disk.to_owned());
        spawn_local(async move { disks.eject(uid, &disk).await })
    }

    fn file(&self, uid: u32) -> State {
        self.fake.world.borrow().files.get(&uid).cloned().unwrap_or_else(|| panic!("no file for {uid}"))
    }

    /// What was done since this was asked last.
    fn done(&self) -> Vec<String> {
        std::mem::take(&mut self.fake.world.borrow_mut().done)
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
        t.fake.volume("sda1", |v| v.mount = None);
        t.change(|_| {}).await;
        let (second, other) = opened(t.open(ANN, "boot-41-p1").await);
        assert!(second > first && other != folder);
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

        // Ann's now, the whole disk, also when Bob comes to the screen.
        opened(t.open(ANN, "boot-42-p3").await);
        t.change(|w| w.people.at_screen = Some(BOB)).await;
        assert_eq!(t.open(BOB, "boot-42-p3").await, refused(Refused::InUse));
        assert_eq!(t.eject(BOB, "boot-42").await, refused(Refused::InUse));
        let bobs = t.file(BOB).disks;
        assert_eq!((bobs.len(), bobs[1].used_by.as_deref(), bobs[1].volumes.len()), (2, Some("ann"), 0));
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
        let Reply::Ejected { eject, power } = t.eject(ANN, "boot-41").await else { panic!() };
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
        let Reply::NotEjected { eject, end: Ended::Busy, volumes: Some(volumes) } = t.eject(ANN, "boot-41").await else { panic!() };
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
    // A kind that never counts has the flush alone. One that did count has to say it still.
    assert!(matches!(end(|w| w.counts_none = true, |_| {}), (Reply::Ejected { .. }, Ended::Done, true, None)));
    assert!(matches!(end(|_| {}, |w| w.counts_none = true), (Reply::NotEjected { end: Ended::Failed, .. }, Ended::Failed, false, None)));
    // Closed, `ok`, and flushed: but the disk has failed to write.
    assert!(matches!(end(|_| {}, |w| w.errors_at_close = 1), (Reply::NotEjected { end: Ended::Failed, .. }, Ended::Failed, false, None)));
    // Something that is no volume uses it.
    assert!(matches!(end(|_| {}, |w| w.is_used = true), (Reply::NotEjected { end: Ended::Failed, .. }, Ended::Failed, false, None)));
    // Taken out in the middle, and udisks says `ok`.
    let gone = end(|_| {}, |w| {
        w.pulled.insert("sda1".into());
    });
    assert!(matches!(gone, (Reply::NotEjected { end: Ended::Gone, volumes: None, .. }, Ended::Gone, false, Some((true, Writing::Yes)))));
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
        // No more than twenty.
        for seq in 50..70 {
            t.change(|w| w.disks = vec![stick(seq, "sda", &["A"])]).await;
        }
        let file = t.file(ANN);
        assert_eq!((file.vanished.len(), file.vanished[0].attachment.as_str()), (20, "boot-47"));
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
        assert_eq!((disk.used_by.as_deref(), disk.volumes.len(), disk.closing.as_ref().map(|c| c.asked_by)), (Some("bob"), 0, Some(AskedBy::SignOut)));
        assert_eq!(t.eject(ANN, "boot-41").await, refused(Refused::InUse));
        assert_eq!(t.open(ANN, "boot-41-p1").await, refused(Refused::InUse));
        sleep(Duration::from_secs(15)).await;
        let file = t.file(ANN);
        assert_eq!((file.ejected[0].eject, file.ejected[0].asked_by, file.ejected[0].end, file.ejected[0].power), (disk.closing.unwrap().eject, AskedBy::SignOut, Ended::Done, Some(Power::On)));
        assert_eq!((t.states(ANN), &file.disks[0].used_by), (vec![VolumeState::Closed], &None));
        opened(t.open(ANN, "boot-41-p1").await);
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
        t.fake.world.borrow_mut().kept = Some(BTreeMap::new());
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
            assert_eq!(t.fake.world.borrow().kept_at_open, Some(BTreeMap::from([(41, Errors::Counted(3))])), "kept before udisks is asked");
            // Closed, with the kernel still writing, and then the process ends.
            t.fake.volume("sda1", |v| v.mount = None);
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
                // Nor by the process after that. A disk that is new since is a new account.
                let t = Trial::start(t.fake.clone());
                t.change(|w| w.disks.push(stick(42, "sdb", &["MORE"]))).await;
                assert!(matches!(t.eject(ANN, "boot-41").await, Reply::NotEjected { end: Ended::Failed, .. }));
                assert!(matches!(t.eject(ANN, "boot-42").await, Reply::Ejected { .. }));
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

/// A good disk can count an error for a sleep. It is no lost writing if nothing
/// was written in that stretch, and everything had been written out before it.
#[test]
fn what_a_sleep_adds() {
    type Step = fn(&mut World);
    let nothing: Step = |_| {};
    let one_more: Step = |w| w.errors += 1;
    let write: Step = |w| w.writes += 1;
    // Before the sleep, in it, and after it, with whether all of it was written.
    let cases: [(&str, Step, Step, Step, bool); 10] = [
        ("one more in the sleep", write, one_more, nothing, true),
        ("and then writing", write, one_more, write, true),
        ("something is read meanwhile", write, |w| (w.errors, w.is_asked) = (w.errors + 1, true), |w| w.is_asked = false, true),
        ("a write in the same stretch", nothing, |w| (w.errors, w.writes) = (w.errors + 1, w.writes + 1), nothing, false),
        ("a write that does not end", nothing, |w| (w.errors, w.is_asked) = (w.errors + 1, true), nothing, false),
        ("and ends later", nothing, |w| (w.errors, w.is_asked) = (w.errors + 1, true), |w| (w.writes, w.is_asked) = (w.writes + 1, false), false),
        ("what was written out before it", |w| w.errors_at_write_out = 1, nothing, nothing, false),
        ("the disk did not take all of it", |w| w.flush_fails = true, one_more, nothing, false),
        ("before the sleep", |w| (w.errors, w.writes) = (w.errors + 1, w.writes + 1), one_more, nothing, false),
        ("after the sleep", nothing, one_more, |w| (w.errors, w.writes) = (w.errors + 1, w.writes + 1), false),
    ];
    for (name, before, during, after, is_whole) in cases {
        trial(|| async move {
            let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
            t.change(|w| w.errors = 1316).await;
            opened(t.open(ANN, "boot-41-p1").await);
            // Each time again.
            for _ in 0..2 {
                t.change(before).await;
                t.change(|w| w.people.is_sleeping = true).await;
                t.change(|w| {
                    during(w);
                    w.people.is_sleeping = false;
                })
                .await;
                t.change(after).await;
            }
            let reply = t.eject(ANN, "boot-41").await;
            assert_eq!(matches!(reply, Reply::Ejected { .. }), is_whole, "{name}: {reply:?}");
        });
    }
    // Nobody was told of one more, and the eject comes on it.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        for is_sleeping in [true, false] {
            t.change(|w| w.people.is_sleeping = is_sleeping).await;
        }
        t.fake.world.borrow_mut().errors += 1;
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::Ejected { .. }));
    });
    // Without a sleep, an error is an error.
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|w| w.errors += 1).await;
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::NotEjected { end: Ended::Failed, .. }));
    });
}

/// The computer waits with a sleep until everything is written out, and only
/// while there is something to be written.
#[test]
fn a_sleep_waits() {
    trial(|| async {
        let t = Trial::new(vec![stick(41, "sda", &["HOLIDAY"])]);
        t.change(|_| {}).await;
        assert!(!t.fake.is_held());
        opened(t.open(ANN, "boot-41-p1").await);
        t.change(|_| {}).await;
        assert!(t.fake.is_held());
        for is_sleeping in [true, false] {
            // (That it was held at the flush, the flush looks at.)
            t.change(|w| w.people.is_sleeping = is_sleeping).await;
            assert_eq!(t.fake.is_held(), !is_sleeping);
        }
        assert!(matches!(t.eject(ANN, "boot-41").await, Reply::Ejected { .. }));
        t.change(|_| {}).await;
        assert!(!t.fake.is_held());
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
        assert_eq!(t.fake.world.borrow().kept_at_open.as_ref().unwrap()[&43], Errors::Counted(5));
        // And here somebody made it one for writing.
        t.fake.volume("sdd1", |v| v.mount.as_mut().unwrap().is_read_only = false);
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
        // Nobody's: Bob may try, and the disk can be ejected.
        t.change(|w| (w.refuses, w.people.at_screen) = (false, Some(BOB))).await;
        assert_eq!(t.file(BOB).disks[0].used_by, None);
        // A folder that is not a new one is not given out.
        t.change(|w| w.old_folder = true).await;
        t.done();
        assert_eq!(t.open(BOB, "boot-41-p1").await, Reply::NotOpened);
        assert_eq!(t.done(), ["1001: Opening", "open sda1", "close sda1", "closed sda1", "1001: Failed"]);
        t.change(|w| w.old_folder = false).await;
        opened(t.open(BOB, "boot-41-p1").await);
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
        t.fake.volume("sda3", |v| v.mount.as_mut().unwrap().is_read_only = true);
        sleep(FAULTS + Duration::from_secs(1)).await;
        let volumes = &t.file(ANN).disks[0].volumes;
        assert_eq!((volumes[1].read_only, volumes[2].read_only, volumes[2].opening), (Some(ReadOnly::FileSystem), Some(ReadOnly::Fault), Some(number)));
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
            t.fake.volume("sda1", |v| v.mount = None);
            t.change(|_| {}).await;
        }
        // Nothing new: not written.
        t.done();
        t.change(|_| {}).await;
        assert_eq!(t.done(), Vec::<String>::new());
    });
}
