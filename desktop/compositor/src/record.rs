//! The record on the disk (T426; kit/docs/proposals/restoring-apps.md, "The
//! record"): one small file in the folder that the compositor's unit has for
//! its state (`StateDirectory=`), which is in the person's own encrypted folder.
//! It holds ids, names and numbers, never a title or a path.
//!
//! - **Written by a thread of its own**, since a disk can take its time: the
//!   whole file, aside, synced, then renamed over the old one, and the folder
//!   synced. So the file is always a whole one. Only the last of what waits is
//!   written.
//! - **A write that fails** leaves the old file. The next change writes all
//!   again. The log says it once, until one succeeds.
//! - **What cannot be read** (not ours, of a newer version, too long) is put
//!   aside under another name, and the compositor starts with none: it never
//!   writes over what it did not understand.
//! - **No folder, no file:** what is known then goes with the compositor.

use std::{
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};

use crate::places::{Known, Places};

const NAME: &str = "windows.json";
const NEW: &str = "windows.json.new";
const ASIDE: &str = "windows.json.unread";
const VERSION: u32 = 1;
/// The longest file read. A full one is a quarter of it.
const MAX: u64 = 2 << 20;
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

enum Word {
    Write(Places),
    /// Answered once all before it is on the disk, or could not be.
    End(mpsc::Sender<()>),
}

/// Who writes the file.
pub struct Record {
    to: mpsc::Sender<Word>,
}

/// The folder that the unit gives: one, by its whole path.
pub fn folder(given: Option<&OsStr>) -> Option<PathBuf> {
    let dir = PathBuf::from(given?);
    let is_one = dir.is_absolute() && !dir.as_os_str().to_string_lossy().contains(':');
    if !is_one {
        tracing::warn!("windows' places: STATE_DIRECTORY is not one folder: nothing is kept on the disk");
    }
    is_one.then_some(dir)
}

fn parse(text: &[u8]) -> Result<Places, String> {
    let v: Version = serde_json::from_slice(text).map_err(|e| e.to_string())?;
    if v.version != VERSION {
        return Err(format!("it is of version {}, and this is {VERSION}", v.version));
    }
    let read: Read1 = serde_json::from_slice(text).map_err(|e| e.to_string())?;
    Ok(Places::from_disk(read.places))
}

fn read(dir: &Path) -> Result<Option<Places>, String> {
    let file = match OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(dir.join(NAME)) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("it is no file".into());
    }
    let mut text = Vec::new();
    file.take(MAX + 1).read_to_end(&mut text).map_err(|e| e.to_string())?;
    if text.len() as u64 > MAX {
        return Err(format!("it is longer than {MAX} bytes"));
    }
    parse(&text).map(Some)
}

fn write(dir: &Path, places: &Places) -> io::Result<()> {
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
    fs::rename(&new, dir.join(NAME))?;
    File::open(dir)?.sync_all()
}

/// What the folder has, and who writes there from now on.
pub fn open(dir: PathBuf) -> (Places, Option<Record>) {
    let places = match read(&dir) {
        Ok(places) => places.unwrap_or_default(),
        Err(e) => {
            tracing::warn!("windows' places: {NAME} cannot be read ({e}): it is put aside as {ASIDE}");
            if let Err(e) = fs::rename(dir.join(NAME), dir.join(ASIDE)) {
                tracing::warn!("windows' places: nor can it be put aside ({e}): nothing is kept on the disk");
                return (Places::default(), None);
            }
            Places::default()
        }
    };
    let (to, words) = mpsc::channel();
    match thread::Builder::new().name("record".into()).spawn(move || writes(&dir, &words)) {
        Ok(_) => (places, Some(Record { to })),
        Err(e) => {
            tracing::warn!("windows' places: no thread to write them ({e}): nothing is kept on the disk");
            (places, None)
        }
    }
}

fn writes(dir: &Path, words: &mpsc::Receiver<Word>) {
    let mut has_failed = false;
    while let Ok(word) = words.recv() {
        let (mut last, mut ends) = (None, Vec::new());
        for word in std::iter::once(word).chain(words.try_iter()) {
            match word {
                Word::Write(places) => last = Some(places),
                Word::End(done) => ends.push(done),
            }
        }
        if let Some(places) = last {
            match write(dir, &places) {
                Ok(()) => has_failed = false,
                Err(e) => {
                    if !has_failed {
                        tracing::warn!("windows' places: they cannot be written ({e}); the last ones written stay");
                    }
                    has_failed = true;
                }
            }
        }
        for done in ends {
            let _ = done.send(());
        }
    }
}

impl Record {
    pub fn write(&self, places: Places) {
        let _ = self.to.send(Word::Write(places));
    }

    /// Waits until all that was given is on the disk, `LAST` at most.
    pub fn end(self) {
        let (done, is_done) = mpsc::channel();
        if self.to.send(Word::End(done)).is_ok() && is_done.recv_timeout(LAST).is_err() {
            tracing::warn!("windows' places: the last ones are not on the disk after {} ms", LAST.as_millis());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::{Owner, Place, Screen};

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
    fn what_cannot_be_read_is_put_aside_and_never_written_over() {
        let whole = String::from_utf8(serde_json::to_vec(&Written { version: VERSION, places: places(&["one"]).all() }).unwrap()).unwrap();
        for (n, text) in [
            String::new(),
            "[]".into(),
            whole[..whole.len() - 1].into(),
            whole.replace("\"version\":1", "\"version\":2"),
            whole.replace("\"name\"", "\"more\":1,\"name\""),
            whole.replace("\"used\":1", "\"used\":-1"),
            format!("{whole}{}", " ".repeat(MAX as usize)),
        ]
        .iter()
        .enumerate()
        {
            let dir = Folder::new(&format!("aside-{n}"));
            fs::write(dir.0.join(NAME), text).unwrap();
            let (read, record) = open(dir.0.clone());
            assert!(read.all().is_empty(), "{n}");
            assert_eq!(dir.names(), [ASIDE], "{n}");
            assert_eq!(fs::read_to_string(dir.0.join(ASIDE)).unwrap(), *text, "{n}");
            record.unwrap().end();
        }
    }

    #[test]
    fn a_write_that_fails_leaves_the_last_one_and_the_next_one_is_written() {
        let dir = Folder::new("fails");
        let record = open(dir.0.clone()).1.unwrap();
        let flush = |r: &Record| {
            let (done, is_done) = mpsc::channel();
            r.to.send(Word::End(done)).unwrap();
            is_done.recv().unwrap();
        };
        record.write(places(&["one"]));
        flush(&record);
        // A folder where the new file goes: it can be neither removed nor made.
        fs::create_dir(dir.0.join(NEW)).unwrap();
        record.write(places(&["two"]));
        flush(&record);
        assert_eq!(read(&dir.0).unwrap(), Some(places(&["one"])));
        fs::remove_dir(dir.0.join(NEW)).unwrap();
        record.write(places(&["three"]));
        record.end();
        assert_eq!(read(&dir.0).unwrap(), Some(places(&["three"])));
    }

    #[test]
    fn the_folder_is_one_whole_path() {
        for (given, is_one) in [("/a/b", true), ("a/b", false), ("/a:/b", false), ("", false)] {
            assert_eq!(folder(Some(OsStr::new(given))).is_some(), is_one, "{given}");
        }
        assert_eq!(folder(None), None);
    }
}
