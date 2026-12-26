//! The record on the disk (T426; kit/docs/proposals/restoring-apps.md, "The
//! record"): one small file, in the person's own encrypted folder. It holds ids,
//! names and numbers, never a title or a path.
//!
//! - **Where:** the folder that `STATE_DIRECTORY` names, one by its whole path,
//!   if whoever starts the compositor sets it. Else, in a session, one of our own
//!   in the person's state folder (`XDG_STATE_HOME`, or `~/.local/state`), since
//!   what starts a session is the system's, and a `StateDirectory=` there would
//!   be too. Ours is made for this person alone (0700). One that is there with
//!   other rights, of another owner, or as a link, is not used.
//! - **In no session** (nested, headless) nothing is kept unless `STATE_DIRECTORY`
//!   says where, so that no check writes into a person's folder.
//! - **Written by a thread of its own**, since a disk can take its time: the
//!   whole file, aside, synced, then renamed over the old one, and the folder
//!   synced. So the file is always a whole one. One state waits at the most, the
//!   last given.
//! - **A write that fails** leaves the old file, and stays due: the next change
//!   writes again, and so does the end. The log says it once, until one succeeds.
//! - **What was read and not understood** (not ours, of a newer version, too
//!   long) is put aside under a name of its own, and the compositor starts with
//!   none. What could not be read at all stays as it is, and nothing is written
//!   over it: that may be a fault of the disk, and pass.
//! - **What is written can be read again:** `MAX` is past the longest that
//!   places.rs keeps.
//! - **The end waits `LAST` for the disk**, and no longer: it is what the
//!   session's end gives us. A disk that is slower than that loses what changed
//!   since the last write, 2 s at the most (sessions.rs, `EVERY`).
//! - **No folder named, no file:** what is known then goes with the compositor.

use std::{
    ffi::OsString,
    fs::{self, DirBuilder, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};

use crate::places::{Known, Places};

/// Our folder in the person's state folder.
const OWN: &str = "rouge-compositor";
const NAME: &str = "windows.json";
const NEW: &str = "windows.json.new";
const ASIDE: &str = "windows.json.unread";
/// How many are kept aside, each under its number but for the first.
const ASIDES: usize = 8;
const VERSION: u32 = 1;
/// The longest file read.
const MAX: u64 = 4 << 20;
/// How long the compositor waits for the last write as it leaves.
const LAST: Duration = Duration::from_secs(1);

#[derive(Serialize)]
struct Written<'a> {
    version: u32,
    places: &'a [Known],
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
    /// The last state given that is not being written yet.
    next: Option<Places>,
    is_writing: bool,
    has_failed: bool,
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

/// The folder to keep the record in, by the process's environment; None: nothing
/// is kept on the disk.
pub fn folder(env: impl Fn(&str) -> Option<OsString>, is_in_session: bool) -> Option<PathBuf> {
    if let Some(given) = env("STATE_DIRECTORY") {
        let dir = PathBuf::from(given);
        let is_one = dir.is_absolute() && !dir.as_os_str().to_string_lossy().contains(':');
        if !is_one {
            tracing::warn!("windows' places: STATE_DIRECTORY is not one folder: nothing is kept on the disk");
        }
        return is_one.then_some(dir);
    }
    if !is_in_session {
        return None;
    }
    let whole = |name: &str| env(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let state = whole("XDG_STATE_HOME").or_else(|| whole("HOME").map(|home| home.join(".local/state")));
    // SAFETY: geteuid cannot fail.
    let person = unsafe { libc::geteuid() };
    let made = state.ok_or_else(|| "neither XDG_STATE_HOME nor HOME says where it is".to_string()).and_then(|s| own(&s, person));
    if let Err(why) = &made {
        tracing::warn!("windows' places: the folder {OWN} is not used ({why}): nothing is kept on the disk");
    }
    made.ok()
}

/// Our folder in `state`, made if it is missing: this person's alone, and no
/// link, which would have us write somewhere else.
fn own(state: &Path, person: u32) -> Result<PathBuf, String> {
    let dir = state.join(OWN);
    let said = |e: io::Error| e.to_string();
    DirBuilder::new().recursive(true).mode(0o700).create(state).map_err(said)?;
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

fn parse(text: &[u8]) -> Result<Places, String> {
    let v: Version = serde_json::from_slice(text).map_err(|e| e.to_string())?;
    if v.version != VERSION {
        return Err(format!("it is of version {}, and this is {VERSION}", v.version));
    }
    let read: Read1 = serde_json::from_slice(text).map_err(|e| e.to_string())?;
    Ok(Places::from_disk(read.places))
}

enum Unread {
    /// Not read at all.
    Refused(String),
    NotUnderstood(String),
}

fn read(dir: &Path) -> Result<Option<Places>, Unread> {
    let refused = |e: io::Error| Unread::Refused(e.to_string());
    let file = match OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(dir.join(NAME)) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(refused(e)),
    };
    if !file.metadata().map_err(refused)?.is_file() {
        return Err(Unread::Refused("it is no file".into()));
    }
    let mut text = Vec::new();
    file.take(MAX + 1).read_to_end(&mut text).map_err(refused)?;
    if text.len() as u64 > MAX {
        return Err(Unread::NotUnderstood(format!("it is longer than {MAX} bytes")));
    }
    parse(&text).map(Some).map_err(Unread::NotUnderstood)
}

/// Under the first name that is free, so that none kept aside before is lost.
fn put_aside(dir: &Path) -> io::Result<String> {
    let free = |name: &String| fs::symlink_metadata(dir.join(name)).is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
    let mut names = (1..=ASIDES).map(|n| if n == 1 { ASIDE.into() } else { format!("{ASIDE}-{n}") });
    let name = names.find(free).ok_or_else(|| io::Error::other(format!("{ASIDES} are there already")))?;
    fs::rename(dir.join(NAME), dir.join(&name))?;
    Ok(name)
}

/// What is not on the disk, and what is there instead.
struct Failed(io::Error, &'static str);

fn write(dir: &Path, places: &Places) -> Result<(), Failed> {
    replace(dir, places).map_err(|e| Failed(e, "the last ones written stay"))?;
    let synced = File::open(dir).and_then(|d| d.sync_all());
    synced.map_err(|e| Failed(e, "they are in the file, but the ones before may be there again after a power cut"))
}

fn replace(dir: &Path, places: &Places) -> io::Result<()> {
    let text = serde_json::to_vec(&Written { version: VERSION, places: places.all() })?;
    let new = dir.join(NEW);
    // One left by an end in the middle of a write; never written through.
    match fs::remove_file(&new) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
    f.write_all(&text)?;
    f.sync_all()?;
    fs::rename(&new, dir.join(NAME))
}

/// What the folder has, and who writes there from now on.
pub fn open(dir: PathBuf) -> (Places, Option<Record>) {
    let places = match read(&dir) {
        Ok(places) => places.unwrap_or_default(),
        Err(Unread::Refused(e)) => {
            tracing::warn!("windows' places: {NAME} cannot be read ({e}): it is left alone, and nothing is kept on the disk this time");
            return (Places::default(), None);
        }
        Err(Unread::NotUnderstood(why)) => match put_aside(&dir) {
            Ok(name) => {
                tracing::warn!("windows' places: {NAME} is not understood ({why}): it is put aside as {name}");
                Places::default()
            }
            Err(e) => {
                tracing::warn!("windows' places: {NAME} is not understood ({why}), and cannot be put aside ({e}): nothing is kept on the disk this time");
                return (Places::default(), None);
            }
        },
    };
    let shared = Arc::new(Shared::default());
    let its = shared.clone();
    match thread::Builder::new().name("record".into()).spawn(move || writes(&dir, &its)) {
        Ok(_) => (places, Some(Record(shared))),
        Err(e) => {
            tracing::warn!("windows' places: no thread to write them ({e}): nothing is kept on the disk");
            (places, None)
        }
    }
}

/// Until nothing more is given, and all that was is written.
fn writes(dir: &Path, shared: &Shared) {
    loop {
        let waits = |s: &mut Slot| s.next.is_none() && !s.is_over;
        let mut slot = shared.changed.wait_while(shared.slot(), waits).unwrap_or_else(|e| e.into_inner());
        let Some(places) = slot.next.take() else { return };
        slot.is_writing = true;
        let had_failed = slot.has_failed;
        drop(slot);
        let failed = write(dir, &places).err();
        if let Some(Failed(e, what_is_there)) = failed.as_ref().filter(|_| !had_failed) {
            tracing::warn!("windows' places: they cannot be written ({e}); {what_is_there}");
        }
        shared.set(|s| (s.is_writing, s.has_failed) = (false, failed.is_some()));
    }
}

impl Record {
    /// In the place of a state given before that waits still.
    pub fn write(&self, places: Places) {
        self.0.set(|s| s.next = Some(places));
    }

    /// Whether something given is not on the disk yet, for the check.
    pub fn is_writing(&self) -> bool {
        let slot = self.0.slot();
        slot.next.is_some() || slot.is_writing
    }

    /// Whether the last write failed: what was given is to be given again.
    pub fn has_failed(&self) -> bool {
        self.0.slot().has_failed
    }

    /// Waits until all that was given is on the disk, `LAST` at most.
    pub fn end(self) {
        self.0.set(|s| s.is_over = true);
        let waits = |s: &mut Slot| s.next.is_some() || s.is_writing;
        let waited = self.0.changed.wait_timeout_while(self.0.slot(), LAST, waits).unwrap_or_else(|e| e.into_inner());
        if waited.1.timed_out() {
            tracing::warn!("windows' places: the last ones are not on the disk after {} ms", LAST.as_millis());
        }
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        self.0.set(|s| s.is_over = true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::{Known, Owner, Place, Screen, longest};

    /// A folder of the test's own, gone at its end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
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

    fn places(names: &[&str]) -> Places {
        let place = Place { rect: Some([1, 2, 3, 4]), room: [0, 0, 100, 100], is_maximized: true, is_fullscreen: false, screen: Screen::default() };
        let known = |(n, name): (usize, &&str)| Known { app: Owner(Some("a".into())), session: "s".into(), name: (*name).into(), used: n as u64 + 1, place: place.clone() };
        Places::from_disk(names.iter().enumerate().map(known).collect())
    }

    /// Waits until what was given is written, or could not be.
    fn settle(r: &Record) {
        drop(r.0.changed.wait_while(r.0.slot(), |s| s.next.is_some() || s.is_writing).unwrap());
    }

    fn there(dir: &Folder) -> Option<Places> {
        read(&dir.0).unwrap_or_else(|_| panic!("it cannot be read"))
    }

    #[test]
    fn what_is_written_is_read_again() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Folder::new("again");
        let (none, record) = open(dir.0.clone());
        assert!(none.all().is_empty());
        // Left by an end in the middle of a write.
        fs::write(dir.0.join(NEW), "half").unwrap();
        let record = record.unwrap();
        for n in 1..=3 {
            record.write(places(&["one", "two \"\\ \u{1f5d4}", "three"][..n]));
        }
        record.end();
        assert_eq!(dir.names(), [NAME]);
        assert_eq!(fs::metadata(dir.0.join(NAME)).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(open(dir.0.clone()).0, places(&["one", "two \"\\ \u{1f5d4}", "three"]));
    }

    #[test]
    fn the_longest_there_can_be_is_written_and_read_again() {
        let dir = Folder::new("longest");
        let (places, record) = (longest(), open(dir.0.clone()).1.unwrap());
        record.write(places.clone());
        record.end();
        let length = fs::metadata(dir.0.join(NAME)).unwrap().len();
        assert!(length <= MAX && length > MAX / 4, "{length}");
        let mut again = there(&dir).unwrap().all().to_vec();
        for (k, first) in again.iter_mut().zip(places.all()) {
            k.used = first.used;
        }
        assert_eq!(again, places.all());
    }

    #[test]
    fn what_is_not_understood_is_put_aside_and_never_written_over() {
        let whole = String::from_utf8(serde_json::to_vec(&Written { version: VERSION, places: places(&["one"]).all() }).unwrap()).unwrap();
        let texts = [
            String::new(),
            "[]".into(),
            whole[..whole.len() - 1].into(),
            whole.replace("\"version\":1", "\"version\":2"),
            whole.replace("\"name\"", "\"more\":1,\"name\""),
            whole.replace("\"used\":1", "\"used\":-1"),
            format!("{whole}{}", " ".repeat(MAX as usize)),
            "one more".into(),
        ];
        // One after the other in one folder: each stays as it was.
        let dir = Folder::new("aside");
        assert_eq!(texts.len(), ASIDES);
        let kept = |n: usize| dir.0.join(if n == 0 { ASIDE.into() } else { format!("{ASIDE}-{}", n + 1) });
        for (n, text) in texts.iter().enumerate() {
            fs::write(dir.0.join(NAME), text).unwrap();
            let (read, record) = open(dir.0.clone());
            assert!(read.all().is_empty() && !dir.0.join(NAME).exists(), "{n}");
            assert!(texts[..=n].iter().enumerate().all(|(n, text)| fs::read_to_string(kept(n)).unwrap() == *text), "{n}");
            record.unwrap().end();
        }
        // With no name left for it, it stays where it is, and nothing is written there.
        fs::write(dir.0.join(NAME), "too many").unwrap();
        assert!(open(dir.0.clone()).1.is_none());
        assert_eq!((fs::read_to_string(dir.0.join(NAME)).unwrap().as_str(), dir.names().len()), ("too many", ASIDES + 1));
    }

    #[test]
    fn what_cannot_be_read_at_all_is_left_alone() {
        let dir = Folder::new("refused");
        let elsewhere = dir.0.join("elsewhere");
        fs::write(&elsewhere, "not ours").unwrap();
        std::os::unix::fs::symlink(&elsewhere, dir.0.join(NAME)).unwrap();
        let (read, record) = open(dir.0.clone());
        assert!(read.all().is_empty() && record.is_none());
        assert_eq!(dir.names(), ["elsewhere", NAME]);
        fs::remove_file(dir.0.join(NAME)).unwrap();
        fs::create_dir(dir.0.join(NAME)).unwrap();
        assert!(open(dir.0.clone()).1.is_none());
        assert_eq!(dir.names(), ["elsewhere", NAME]);
    }

    #[test]
    fn a_write_that_fails_leaves_the_last_one_and_stays_due() {
        let dir = Folder::new("fails");
        let record = open(dir.0.clone()).1.unwrap();
        record.write(places(&["one"]));
        settle(&record);
        assert!(!record.has_failed());
        // A folder where the new file goes: it can be neither removed nor made.
        fs::create_dir(dir.0.join(NEW)).unwrap();
        record.write(places(&["two"]));
        settle(&record);
        assert!(record.has_failed() && there(&dir) == Some(places(&["one"])));
        fs::remove_dir(dir.0.join(NEW)).unwrap();
        record.write(places(&["three"]));
        settle(&record);
        assert!(!record.has_failed() && there(&dir) == Some(places(&["three"])));
    }

    #[test]
    fn of_what_waits_for_a_slow_disk_only_the_last_is_kept() {
        let dir = Folder::new("slow");
        // (No thread yet: a disk that has not answered.)
        let record = Record(Arc::new(Shared::default()));
        for name in ["one", "two", "three"] {
            record.write(places(&[name]));
        }
        assert_eq!(record.0.slot().next, Some(places(&["three"])));
        record.0.set(|s| s.is_over = true);
        writes(&dir.0, &record.0);
        assert_eq!(there(&dir), Some(places(&["three"])));
    }

    #[test]
    fn the_log_says_what_is_there_after_a_write_that_failed() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Folder::new("words");
        let words = |dir: &Folder, names: &[&str]| write(&dir.0, &places(names)).err().map(|f| f.1.contains("they are in the file"));
        assert_eq!(words(&dir, &["one"]), None);
        fs::create_dir(dir.0.join(NEW)).unwrap();
        assert_eq!(words(&dir, &["two"]), Some(false));
        assert_eq!(there(&dir), Some(places(&["one"])));
        fs::remove_dir(dir.0.join(NEW)).unwrap();
        // It can be written to, and not opened to be synced (but by root).
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o300)).unwrap();
        let (is_refused, said) = (File::open(&dir.0).is_err(), words(&dir, &["three"]));
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!((said, there(&dir)), (is_refused.then_some(true), Some(places(&["three"]))));
    }

    #[test]
    fn a_folder_that_is_named_is_one_whole_path() {
        let dir = Folder::new("named");
        for (given, is_one) in [("/a/b", true), ("a/b", false), ("/a:/b", false), ("", false)] {
            // One that is no folder is not made up for by ours.
            let env = |name: &str| Some(if name == "STATE_DIRECTORY" { given.into() } else { dir.0.clone().into() });
            for is_in_session in [false, true] {
                assert_eq!(folder(env, is_in_session), is_one.then(|| PathBuf::from(given)), "{given}");
            }
        }
        assert!(dir.names().is_empty());
    }

    #[test]
    fn with_none_named_a_session_has_its_own_and_nothing_else_has() {
        let dir = Folder::new("session");
        let of = |state: Option<&str>, home: Option<&str>, is_in_session| {
            let (state, home) = (state.map(|s| dir.0.join(s)), home.map(|h| dir.0.join(h)));
            folder(|name| match name { "XDG_STATE_HOME" => state.clone(), "HOME" => home.clone(), _ => None }.map(Into::into), is_in_session)
        };
        assert_eq!((of(Some("state"), Some("home"), false), dir.names()), (None, vec![]));
        assert_eq!(of(None, None, true), None);
        assert_eq!(of(Some("state"), Some("home"), true), Some(dir.0.join("state").join(OWN)));
        assert_eq!(dir.names(), ["state"]);
        assert_eq!(of(None, Some("home"), true), Some(dir.0.join("home/.local/state").join(OWN)));
        // One that is not whole says nothing.
        let env = |name: &str| match name { "XDG_STATE_HOME" => Some("state".into()), "HOME" => Some(dir.0.join("other").into()), _ => None };
        assert_eq!(folder(env, true), Some(dir.0.join("other/.local/state").join(OWN)));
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
