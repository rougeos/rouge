//! The record on the disk (T426; kit/docs/proposals/restoring-apps.md, "The
//! record"): one small file, in the person's own encrypted folder. It holds ids,
//! names and numbers, never a title or a path: where the windows were
//! (places.rs), which come back (entries.rs), and the person's setting for that.
//!
//! - **Where:** the folder that `STATE_DIRECTORY` names, one by its whole path,
//!   if whoever starts the compositor sets it. Else, in a session, one of our own
//!   in the person's state folder (`XDG_STATE_HOME`, or `~/.local/state`), since
//!   what starts a session is the system's, and a `StateDirectory=` there would
//!   be too. Ours is made for this person alone (0700). One that is there with
//!   other rights, of another owner, or as a link, is not used. (The windows' pictures
//!   are in the cache folder, by the same rules: pictures.rs.)
//! - **In no session** (nested, headless) nothing is kept unless `STATE_DIRECTORY`
//!   says where, so that no check writes into a person's folder.
//! - **Written by a thread of its own**, since a disk can take its time: the
//!   whole file, aside, synced, then renamed over the old one, and the folder
//!   synced. So the file is always a whole one. It is given one write at a time, of
//!   the record or of the guard (guard.rs), and says what became of it. What to write,
//!   and in which order, is disk.rs's.
//! - **Reading** is that thread's too, so that a slow disk holds up no picture. The
//!   places are had as they are read (`Record::places`), and what comes back once the
//!   guard for this start is written as well (`Record::opened`).
//! - **A write that fails** leaves the old file. The log says it once, until one
//!   succeeds.
//! - **What was read and not understood** (not ours, of a newer version, too
//!   long) is put aside under a name of its own, and the compositor starts with
//!   none. What could not be read at all stays as it is, and nothing is written
//!   over it: that may be a fault of the disk, and pass.
//! - **What is written can be read again:** `MAX` is past the longest that
//!   places.rs and entries.rs keep.
//! - **The version before** had the places alone, and is read.
//! - **The end waits `LAST` for the disk** in all, and no longer: it is what the
//!   session's end gives us. A disk that is slower than that loses what changed
//!   since the last write, 2 s at the most (sessions.rs, `EVERY`).
//! - **No folder named, no file:** what is known then goes with the compositor.

use std::{
    ffi::OsString,
    fs::{self, DirBuilder, File, OpenOptions},
    io::{self, Read, Write as _},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, mpsc::Receiver},
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};

use crate::{
    disk::{Became, Write},
    entries::Entry,
    guard::{self, Started},
    places::{Known, Places},
};

/// Our folder in the person's folders.
const OWN: &str = "rouge-compositor";
const NAME: &str = "windows.json";
/// What a file is written as before it has its name.
const NEW: &str = ".new";
const ASIDE: &str = "windows.json.unread";
/// How many are kept aside, each under its number but for the first.
const ASIDES: usize = 8;
const VERSION: u32 = 2;
/// The longest file read.
const MAX: u64 = 8 << 20;
/// How long the compositor waits for the disk as it leaves.
pub const LAST: Duration = Duration::from_secs(1);

/// What is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub places: Places,
    /// From the front to the back.
    pub entries: Vec<Entry>,
    /// The person's setting: whether windows come back.
    pub is_on: bool,
}

impl Default for Kept {
    fn default() -> Self {
        Kept { places: Places::default(), entries: Vec::new(), is_on: true }
    }
}

/// What the last session left.
pub struct Opened {
    /// None: it is not to be written over.
    pub kept: Option<Kept>,
    /// There was one, and it is put aside: nobody knows what it had.
    pub is_lost: bool,
    pub start: Started,
}

#[derive(Serialize)]
struct Written<'a> {
    version: u32,
    is_on: bool,
    entries: &'a [Entry],
    places: &'a [Known],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Read2 {
    #[serde(rename = "version")]
    _version: u32,
    is_on: bool,
    entries: Vec<Entry>,
    places: Vec<Known>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Read1 {
    #[serde(rename = "version")]
    _version: u32,
    places: Vec<Known>,
}

#[derive(Deserialize)]
struct Version {
    version: u32,
}

/// What the compositor and the thread that writes have in common.
#[derive(Default)]
struct Slot {
    places: Option<Places>,
    opened: Option<Opened>,
    /// What is to be written.
    given: Option<Write>,
    /// What became of the last one.
    became: Option<Became>,
    /// Nothing more will be given.
    is_over: bool,
}

#[derive(Default)]
struct Shared {
    slot: Mutex<Slot>,
    changed: Condvar,
}

impl Shared {
    fn slot(&self) -> MutexGuard<'_, Slot> {
        self.slot.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn set(&self, f: impl FnOnce(&mut Slot)) {
        f(&mut self.slot());
        self.changed.notify_all();
    }
}

/// Who writes the file.
pub struct Record(Arc<Shared>);

/// Which folder of ours, by the variables that say where it is.
pub struct Which {
    what: &'static str,
    /// It is named by its whole path.
    given: &'static str,
    /// The person's folder for all such things, and where that is without a word.
    all: &'static str,
    in_home: &'static str,
}

pub const STATE: Which = Which { what: "windows' places", given: "STATE_DIRECTORY", all: "XDG_STATE_HOME", in_home: ".local/state" };
/// For the pictures (pictures.rs).
pub const CACHE: Which = Which { what: "windows' pictures", given: "CACHE_DIRECTORY", all: "XDG_CACHE_HOME", in_home: ".cache" };

/// The folder, by the process's environment; None: nothing is kept on the disk.
pub fn folder(which: &Which, env: impl Fn(&str) -> Option<OsString>, is_in_session: bool) -> Option<PathBuf> {
    let Which { what, given: by_name, all, in_home } = which;
    if let Some(given) = env(by_name) {
        let dir = PathBuf::from(given);
        let is_one = dir.is_absolute() && !dir.as_os_str().to_string_lossy().contains(':');
        if !is_one {
            tracing::warn!("{what}: {by_name} is not one folder: nothing is kept on the disk");
        }
        return is_one.then_some(dir);
    }
    if !is_in_session {
        return None;
    }
    let whole = |name: &str| env(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let theirs = whole(all).or_else(|| whole("HOME").map(|home| home.join(in_home)));
    // SAFETY: geteuid cannot fail.
    let person = unsafe { libc::geteuid() };
    let made = theirs.ok_or_else(|| format!("neither {all} nor HOME says where it is")).and_then(|t| own(&t, person));
    if let Err(why) = &made {
        tracing::warn!("{what}: the folder {OWN} is not used ({why}): nothing is kept on the disk");
    }
    made.ok()
}

/// Our folder in one of the person's (or in the runtime folder, ending.rs), made if it
/// is missing: this person's alone, and no link, which would have us write somewhere
/// else.
pub fn own(theirs: &Path, person: u32) -> Result<PathBuf, String> {
    let dir = theirs.join(OWN);
    let said = |e: io::Error| e.to_string();
    DirBuilder::new().recursive(true).mode(0o700).create(theirs).map_err(said)?;
    match DirBuilder::new().mode(0o700).create(&dir) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(said(e)),
        _ => {}
    }
    let there = fs::symlink_metadata(&dir).map_err(said)?;
    let rights = there.mode() & 0o777;
    if !there.is_dir() {
        Err("it is a link, or no folder".into())
    } else if there.uid() != person {
        Err("it is another's".into())
    } else if rights != 0o700 {
        Err(format!("its rights are {rights:o} and not 700"))
    } else {
        Ok(dir)
    }
}

fn parse(text: &[u8]) -> Result<Kept, String> {
    let said = |e: serde_json::Error| e.to_string();
    match serde_json::from_slice::<Version>(text).map_err(said)?.version {
        1 => {
            let read: Read1 = serde_json::from_slice(text).map_err(said)?;
            Ok(Kept { places: Places::from_disk(read.places), ..Kept::default() })
        }
        VERSION => {
            let read: Read2 = serde_json::from_slice(text).map_err(said)?;
            Ok(Kept { places: Places::from_disk(read.places), entries: read.entries, is_on: read.is_on })
        }
        v => Err(format!("it is of version {v}, and this is {VERSION}")),
    }
}

#[derive(Debug)]
pub enum Unread {
    /// Not read at all.
    Refused(String),
    NotUnderstood(String),
}

/// A file of ours, if it is there: no link, and `max` bytes at the most.
pub fn read(dir: &Path, name: &str, max: u64) -> Result<Option<Vec<u8>>, Unread> {
    let refused = |e: io::Error| Unread::Refused(e.to_string());
    let file = match OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(dir.join(name)) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(refused(e)),
    };
    if !file.metadata().map_err(refused)?.is_file() {
        return Err(Unread::Refused("it is no file".into()));
    }
    let mut text = Vec::new();
    file.take(max + 1).read_to_end(&mut text).map_err(refused)?;
    if text.len() as u64 > max {
        return Err(Unread::NotUnderstood(format!("it is longer than {max} bytes")));
    }
    Ok(Some(text))
}

fn read_kept(dir: &Path) -> Result<Option<Kept>, Unread> {
    let text = read(dir, NAME, MAX)?;
    text.map(|t| parse(&t).map_err(Unread::NotUnderstood)).transpose()
}

/// Under the first name that is free, so that none kept aside before is lost.
fn put_aside(dir: &Path) -> io::Result<String> {
    let free = |name: &String| fs::symlink_metadata(dir.join(name)).is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
    let mut names = (1..=ASIDES).map(|n| if n == 1 { ASIDE.into() } else { format!("{ASIDE}-{n}") });
    let name = names.find(free).ok_or_else(|| io::Error::other(format!("{ASIDES} are there already")))?;
    fs::rename(dir.join(NAME), dir.join(&name))?;
    Ok(name)
}

/// Why it is not on the disk, and what is there instead.
#[derive(Debug)]
pub struct Failed(pub io::Error, pub Became);

/// Whole, or not at all: aside, synced, under its name, and the folder synced.
pub fn write(dir: &Path, name: &str, what: &impl Serialize) -> Result<(), Failed> {
    replace(dir, name, what).map_err(|e| Failed(e, Became::Not))?;
    let synced = File::open(dir).and_then(|d| d.sync_all());
    synced.map_err(|e| Failed(e, Became::Unknown))
}

fn replace(dir: &Path, name: &str, what: &impl Serialize) -> io::Result<()> {
    let text = serde_json::to_vec(what)?;
    let new = dir.join(format!("{name}{NEW}"));
    // One left by an end in the middle of a write; never written through.
    match fs::remove_file(&new) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
    f.write_all(&text)?;
    f.sync_all()?;
    fs::rename(&new, dir.join(name))
}

fn write_kept(dir: &Path, Kept { places, entries, is_on }: &Kept) -> Result<(), Failed> {
    write(dir, NAME, &Written { version: VERSION, is_on: *is_on, entries, places: places.all() })
}

/// What the folder has, None: it is not to be written over; and whether it had one that is
/// put aside now.
fn open(dir: &Path) -> (Option<Kept>, bool) {
    match read_kept(dir) {
        Ok(kept) => (Some(kept.unwrap_or_default()), false),
        Err(Unread::Refused(e)) => {
            tracing::warn!("windows' places: {NAME} cannot be read ({e}): it is left alone, and nothing is kept on the disk this time");
            (None, false)
        }
        Err(Unread::NotUnderstood(why)) => match put_aside(dir) {
            Ok(name) => {
                tracing::warn!("windows' places: {NAME} is not understood ({why}): it is put aside as {name}");
                (Some(Kept::default()), true)
            }
            Err(e) => {
                tracing::warn!("windows' places: {NAME} is not understood ({why}), and cannot be put aside ({e}): nothing is kept on the disk this time");
                (None, false)
            }
        },
    }
}

/// For the check: a disk that takes that long to be read, for the first write of the
/// guard, and for each write after it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Slow {
    pub read: Duration,
    pub guard: Duration,
    pub write: Duration,
}

/// Who reads the folder, and writes there from then on. `date`: in seconds since
/// 1970. `emptied`: `Record::opened` waits for a word from there. `tells` is called on
/// its thread, once `Record::places` has something, once `Record::opened` has, and as
/// each write is over.
pub fn start(dir: PathBuf, date: u64, slow: Slow, emptied: Option<Receiver<()>>, tells: impl Fn() + Send + 'static) -> Option<Record> {
    let shared = Arc::new(Shared::default());
    let its = shared.clone();
    let works = move || {
        thread::sleep(slow.read);
        let found = guard::find(&dir, date);
        let (kept, is_lost) = open(&dir);
        its.set(|s| s.places = Some(kept.as_ref().map(|k| k.places.clone()).unwrap_or_default()));
        tells();
        thread::sleep(slow.guard);
        let start = found.written(&dir);
        // (Without who would say so there is nothing to wait for.)
        if let Some(emptied) = emptied {
            let _ = emptied.recv();
        }
        its.set(|s| s.opened = Some(Opened { kept, is_lost, start }));
        tells();
        writes(&dir, &its, slow, &tells);
    };
    match thread::Builder::new().name("record".into()).spawn(works) {
        Ok(_) => Some(Record(shared)),
        Err(e) => {
            tracing::warn!("windows' places: no thread for them ({e}): nothing is kept on the disk");
            None
        }
    }
}

/// Until nothing more is given, and what was is written.
fn writes(dir: &Path, shared: &Shared, slow: Slow, tells: &dyn Fn()) {
    let (mut had_failed, mut had_guard_failed) = (false, false);
    loop {
        let mut slot = shared.changed.wait_while(shared.slot(), |s| s.given.is_none() && !s.is_over).unwrap_or_else(|e| e.into_inner());
        let Some(write) = slot.given.take() else { return };
        drop(slot);
        thread::sleep(slow.write);
        let (failed, had_failed, what) = match &write {
            Write::Record(kept) => (write_kept(dir, kept).err(), &mut had_failed, "windows' places: they cannot be written"),
            Write::Guard(guard) => (guard.write(dir).err(), &mut had_guard_failed, "the guard against a restore that fails cannot be written"),
        };
        // (Once, until one succeeds.)
        if let Some(Failed(e, became)) = failed.as_ref().filter(|_| !*had_failed) {
            let what_is_there = match became {
                Became::Unknown => "they are in the file, but the ones before may be there again after a power cut",
                _ => "the last ones written stay",
            };
            tracing::warn!("{what} ({e}); {what_is_there}");
        }
        *had_failed = failed.is_some();
        let became = failed.map_or(Became::There, |f| f.1);
        shared.set(|s| s.became = Some(became));
        tells();
    }
}

impl Record {
    fn had<T>(&self, within: Duration, what: impl Fn(&mut Slot) -> &mut Option<T>) -> Option<T> {
        let waited = self.0.changed.wait_timeout_while(self.0.slot(), within, |s| what(s).is_none());
        what(&mut waited.unwrap_or_else(|e| e.into_inner()).0).take()
    }

    /// Where its windows were, once: None if that is not read yet.
    pub fn places(&self) -> Option<Places> {
        self.0.slot().places.take()
    }

    /// What the last session left, once: None if it is not read by then, or if the guard
    /// for this start is not written.
    pub fn opened(&self, within: Duration) -> Option<Opened> {
        self.had(within, |s| &mut s.opened)
    }

    /// The next, once the last one is over.
    pub fn write(&self, write: Write) {
        self.0.set(|s| (s.given, s.became) = (Some(write), None));
    }

    /// What became of what was given last, once: None if that is not known by then.
    pub fn wrote(&self, within: Duration) -> Option<Became> {
        self.had(within, |s| &mut s.became)
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        self.0.set(|s| s.is_over = true);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{
        entries::{self, Name},
        guard::Guard,
        places::{self, Owner, Place, Screen},
    };

    const DATE: u64 = 1_800_000_000;
    /// What a disk that answers has done by then.
    const SOON: Duration = Duration::from_secs(20);

    /// A folder of the test's own, gone at its end.
    pub struct Folder(pub PathBuf);

    impl Folder {
        pub fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("rouge-record-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir(&dir).unwrap();
            Folder(dir)
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            names.sort();
            names
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn place() -> Place {
        Place { rect: Some([1, 2, 3, 4]), room: [0, 0, 100, 100], is_maximized: true, is_fullscreen: false, screen: Screen::default() }
    }

    fn known(n: usize, name: &str) -> Known {
        Known { app: Owner(Some("a".into())), session: "s".into(), name: name.into(), used: n as u64 + 1, place: place() }
    }

    /// Windows that are open, each with its place.
    fn kept(names: &[&str]) -> Kept {
        let entry = |name: &&str| Entry {
            app: "a".into(),
            name: Some(Name { session: "s".into(), name: (*name).into() }),
            place: place(),
            desktop: 1,
            had_keyboard: true,
            aside: Some(DATE),
            is_taken: false,
        };
        let places = Places::from_disk(names.iter().enumerate().map(|(n, name)| known(n, name)).collect());
        Kept { places, entries: names.iter().map(entry).collect(), is_on: false }
    }

    /// What becomes of it, once that is known.
    fn became(r: &Record, write: Write) -> Became {
        r.write(write);
        r.wrote(SOON).unwrap()
    }

    fn is_kept(r: &Record, names: &[&str]) -> bool {
        became(r, Write::Record(kept(names))) == Became::There
    }

    fn there(dir: &Folder) -> Option<Kept> {
        read_kept(&dir.0).unwrap_or_else(|_| panic!("it cannot be read"))
    }

    fn starts(dir: &Folder) -> (Opened, Record) {
        let record = start(dir.0.clone(), DATE, Slow::default(), None, || ()).unwrap();
        (record.opened(SOON).unwrap(), record)
    }

    #[test]
    fn what_is_written_is_read_again() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Folder::new("again");
        let (first, record) = starts(&dir);
        assert!(first.kept == Some(Kept::default()) && !first.is_lost && first.start.is_written && record.opened(SOON / 1000).is_none());
        // Left by an end in the middle of a write.
        fs::write(dir.0.join(format!("{NAME}{NEW}")), "half").unwrap();
        let names = ["one", "two \"\\ \u{1f5d4}", "three"];
        for n in 1..=3 {
            assert!(is_kept(&record, &names[..n]));
        }
        assert_eq!(dir.names(), ["guard.json", NAME]);
        assert_eq!(fs::metadata(dir.0.join(NAME)).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(starts(&dir).0.kept, Some(kept(&names)));
    }

    #[test]
    fn a_desktop_is_written_only_where_it_is_not_the_first() {
        let on = |desktop| {
            let mut entry = kept(&["one"]).entries.remove(0);
            entry.desktop = desktop;
            serde_json::to_value(entry).unwrap()
        };
        assert_eq!((on(0).get("desktop"), on(2)["desktop"].as_u64()), (None, Some(2)));
        assert_eq!(serde_json::from_value::<Entry>(on(0)).unwrap().desktop, 0);
    }

    #[test]
    fn a_file_of_the_version_before_gives_its_places() {
        let dir = Folder::new("before");
        let places = kept(&["one", "two"]).places;
        let text = serde_json::json!({ "version": 1, "places": places.all() });
        fs::write(dir.0.join(NAME), text.to_string()).unwrap();
        assert_eq!(there(&dir), Some(Kept { places, ..Kept::default() }));
    }

    #[test]
    fn the_longest_there_can_be_is_written_and_read_again() {
        let dir = Folder::new("longest");
        let (_, record) = starts(&dir);
        let all = Kept { places: places::longest(), entries: entries::longest(), is_on: true };
        assert_eq!(became(&record, Write::Record(all.clone())), Became::There);
        let length = fs::metadata(dir.0.join(NAME)).unwrap().len();
        assert!(length <= MAX && length > MAX / 4, "{length}");
        let again = there(&dir).unwrap();
        assert_eq!(again.entries, all.entries);
        let mut again = again.places.all().to_vec();
        for (k, first) in again.iter_mut().zip(all.places.all()) {
            k.used = first.used;
        }
        assert_eq!(again, all.places.all());
    }

    #[test]
    fn what_is_not_understood_is_put_aside_and_never_written_over() {
        let Kept { places, entries, is_on } = kept(&["one"]);
        let whole = serde_json::to_string(&Written { version: VERSION, is_on, entries: &entries, places: places.all() }).unwrap();
        let texts = [
            String::new(),
            "[]".into(),
            whole[..whole.len() - 1].into(),
            whole.replace("\"version\":2", "\"version\":3"),
            whole.replace("\"is_on\"", "\"more\":1,\"is_on\""),
            whole.replace("\"used\":1", "\"used\":-1"),
            format!("{whole}{}", " ".repeat(MAX as usize)),
            "one more".into(),
        ];
        // One after the other in one folder: each stays as it was.
        let dir = Folder::new("aside");
        assert_eq!(texts.len(), ASIDES);
        assert!(texts.iter().all(|t| *t != whole));
        let aside = |n: usize| dir.0.join(if n == 0 { ASIDE.into() } else { format!("{ASIDE}-{}", n + 1) });
        for (n, text) in texts.iter().enumerate() {
            fs::write(dir.0.join(NAME), text).unwrap();
            assert!(open(&dir.0) == (Some(Kept::default()), true) && !dir.0.join(NAME).exists(), "{n}");
            assert!(texts[..=n].iter().enumerate().all(|(n, text)| fs::read_to_string(aside(n)).unwrap() == *text), "{n}");
        }
        // With no name left for it, it stays where it is, and nothing is written there.
        fs::write(dir.0.join(NAME), "too many").unwrap();
        assert!(starts(&dir).0.kept.is_none());
        assert_eq!((fs::read_to_string(dir.0.join(NAME)).unwrap().as_str(), dir.names().len()), ("too many", ASIDES + 2));
    }

    #[test]
    fn what_cannot_be_read_at_all_is_left_alone() {
        let dir = Folder::new("refused");
        let elsewhere = dir.0.join("elsewhere");
        fs::write(&elsewhere, "not ours").unwrap();
        std::os::unix::fs::symlink(&elsewhere, dir.0.join(NAME)).unwrap();
        assert_eq!(open(&dir.0), (None, false));
        assert_eq!(dir.names(), ["elsewhere", NAME]);
        fs::remove_file(dir.0.join(NAME)).unwrap();
        fs::create_dir(dir.0.join(NAME)).unwrap();
        assert_eq!(open(&dir.0), (None, false));
        assert_eq!(dir.names(), ["elsewhere", NAME]);
    }

    #[test]
    fn a_write_that_fails_leaves_the_last_one_and_is_told() {
        let dir = Folder::new("fails");
        let (_, record) = starts(&dir);
        assert!(is_kept(&record, &["one"]) && record.wrote(Duration::ZERO).is_none());
        // A folder where the new file goes: it can be neither removed nor made.
        let in_the_way = |name: &str| dir.0.join(format!("{name}{NEW}"));
        fs::create_dir(in_the_way(NAME)).unwrap();
        assert!(!is_kept(&record, &["two"]) && there(&dir) == Some(kept(&["one"])));
        // (The guard is another file.)
        let guard = |is_restoring| Write::Guard(Guard::new(is_restoring, true, vec![DATE]));
        assert_eq!(became(&record, guard(true)), Became::There);
        fs::create_dir(in_the_way("guard.json")).unwrap();
        assert_eq!(became(&record, guard(false)), Became::Not);
        fs::remove_dir(in_the_way("guard.json")).unwrap();
        // It ended with the mark there, and with a fault.
        assert_eq!(starts(&dir).0.start.guard.faults, [DATE, DATE]);
        fs::remove_dir(in_the_way(NAME)).unwrap();
        assert!(is_kept(&record, &["three"]) && there(&dir) == Some(kept(&["three"])));
    }

    #[test]
    fn a_disk_that_takes_its_time_is_not_waited_for_longer_than_asked() {
        let dir = Folder::new("slow");
        // (No thread yet: a disk that has not answered.)
        let record = Record(Arc::new(Shared::default()));
        assert!(record.opened(Duration::ZERO).is_none());
        record.write(Write::Record(kept(&["one"])));
        assert!(record.wrote(Duration::from_millis(1)).is_none());
        record.0.set(|s| s.is_over = true);
        writes(&dir.0, &record.0, Slow::default(), &|| ());
        assert!(record.wrote(Duration::ZERO) == Some(Became::There) && there(&dir) == Some(kept(&["one"])));
    }

    #[test]
    fn it_is_known_what_is_there_after_a_write_that_failed() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Folder::new("words");
        let failed = |dir: &Folder, names: &[&str]| write_kept(&dir.0, &kept(names)).err().map(|f| f.1);
        assert_eq!(failed(&dir, &["one"]), None);
        fs::create_dir(dir.0.join(format!("{NAME}{NEW}"))).unwrap();
        assert_eq!(failed(&dir, &["two"]), Some(Became::Not));
        assert_eq!(there(&dir), Some(kept(&["one"])));
        fs::remove_dir(dir.0.join(format!("{NAME}{NEW}"))).unwrap();
        // It can be written to, and not opened to be synced (but by root).
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o300)).unwrap();
        let (is_refused, what) = (File::open(&dir.0).is_err(), failed(&dir, &["three"]));
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!((what, there(&dir)), (is_refused.then_some(Became::Unknown), Some(kept(&["three"]))));
    }

    #[test]
    fn a_folder_that_is_named_is_one_whole_path() {
        let dir = Folder::new("named");
        for (given, is_one) in [("/a/b", true), ("a/b", false), ("/a:/b", false), ("", false)] {
            // One that is no folder is not made up for by ours.
            let env = |name: &str| Some(if name == "STATE_DIRECTORY" { given.into() } else { dir.0.clone().into() });
            for is_in_session in [false, true] {
                assert_eq!(folder(&STATE, env, is_in_session), is_one.then(|| PathBuf::from(given)), "{given}");
            }
        }
        assert!(dir.names().is_empty());
    }

    #[test]
    fn with_none_named_a_session_has_its_own_and_nothing_else_has() {
        let dir = Folder::new("session");
        let of = |state: Option<&str>, home: Option<&str>, is_in_session| {
            let (state, home) = (state.map(|s| dir.0.join(s)), home.map(|h| dir.0.join(h)));
            folder(&STATE, |name| match name { "XDG_STATE_HOME" => state.clone(), "HOME" => home.clone(), _ => None }.map(Into::into), is_in_session)
        };
        assert_eq!((of(Some("state"), Some("home"), false), dir.names()), (None, vec![]));
        assert_eq!(of(None, None, true), None);
        assert_eq!(of(Some("state"), Some("home"), true), Some(dir.0.join("state").join(OWN)));
        assert_eq!(dir.names(), ["state"]);
        assert_eq!(of(None, Some("home"), true), Some(dir.0.join("home/.local/state").join(OWN)));
        // One that is not whole says nothing.
        let env = |name: &str| match name { "XDG_STATE_HOME" => Some("state".into()), "HOME" => Some(dir.0.join("other").into()), _ => None };
        assert_eq!(folder(&STATE, env, true), Some(dir.0.join("other/.local/state").join(OWN)));
        // The pictures' is another, by its own words.
        let env = |name: &str| match name { "STATE_DIRECTORY" => Some("/a".into()), "HOME" => Some(dir.0.join("other").into()), _ => None };
        assert_eq!(folder(&CACHE, env, true), Some(dir.0.join("other/.cache").join(OWN)));
        assert_eq!(folder(&CACHE, |name| (name == "CACHE_DIRECTORY").then(|| "/b".into()), false), Some("/b".into()));
    }

    #[test]
    fn our_own_folder_is_this_persons_alone_or_it_is_not_used() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = Folder::new("own");
        let (state, ours) = (dir.0.join("a/state"), dir.0.join("a/state").join(OWN));
        let person = fs::metadata(&dir.0).unwrap().uid();
        // Made, with the folders above it, and found again.
        for _ in 0..2 {
            assert_eq!(own(&state, person), Ok(ours.clone()));
        }
        for made in [&ours, &state, &dir.0.join("a")] {
            assert_eq!(fs::metadata(made).unwrap().mode() & 0o777, 0o700, "{made:?}");
        }
        assert!(own(&state, person + 1).is_err());
        for rights in [0o755, 0o770, 0o500] {
            fs::set_permissions(&ours, fs::Permissions::from_mode(rights)).unwrap();
            assert!(own(&state, person).is_err(), "{rights:o}");
            assert_eq!(fs::metadata(&ours).unwrap().mode() & 0o777, rights, "it is left as it is");
        }
        // A link, to a folder that would do and to nothing; and a file.
        fs::set_permissions(&ours, fs::Permissions::from_mode(0o700)).unwrap();
        let other = dir.0.join("other");
        fs::rename(&ours, &other).unwrap();
        symlink(&other, &ours).unwrap();
        assert!(own(&state, person).is_err());
        fs::remove_dir(&other).unwrap();
        assert!(own(&state, person).is_err() && !other.exists());
        fs::remove_file(&ours).unwrap();
        fs::write(&ours, "").unwrap();
        assert!(own(&state, person).is_err());
    }
}
