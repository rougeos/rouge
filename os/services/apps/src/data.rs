//! Whether an app's folder, `~/apps/<id>`, has data (T770). The service does
//! not see `~/apps`, so it asks the second half, which does
//! (halves.rs, `Task::Data`). Only names and kinds are read, never what a file
//! says.
//!
//! What counts: anything that is in the folder and is not the system's. The
//! system's are the record and its picture, `cache` and `tmp`, folders with no
//! file beneath them, and in the app's home the empty folders that mounts
//! stand on. Everything else in the home counts, an empty folder too.

use crate::halves::{Task, Word};
use crate::wire::is_app_id;
use crate::worker::{next, words};
use rouge_peer::write_message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, FileType, OpenOptions};
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Has {
    Yes,
    No,
    /// It cannot be read, or the walk came to its end first.
    NotKnown,
    /// There is no folder.
    NoFolder,
}

/// The end of a walk: of one app's entries, and of the time for all that are
/// asked for at once.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub entries: usize,
    pub depth: usize,
    pub time: Duration,
}

pub const LIMITS: Limits = Limits { entries: 2_000, depth: 32, time: Duration::from_secs(2) };
/// How long the second half may take to begin.
const TURN: Duration = Duration::from_secs(1);
/// How long it is asked again when it is on its way out or at work: whoever asks
/// for the list waits as long.
const BUSY: Duration = Duration::from_millis(200);
/// How long it may take to answer.
const ANSWER: Duration = Duration::from_secs(5);

/// A folder by its name in an open one, no link to it.
fn open(path: impl AsRef<Path>) -> std::io::Result<File> {
    OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(path)
}

fn of_open(folder: &File) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", folder.as_raw_fd()))
}

struct Walk {
    left: usize,
    end: Instant,
    /// Something could not be read, or was not reached.
    is_missing: bool,
}

impl Walk {
    /// Whether an entry that `counts` says yes to is in the folder.
    fn any(&mut self, folder: &File, counts: &mut dyn FnMut(&mut Walk, &str, FileType) -> bool) -> bool {
        let Ok(entries) = std::fs::read_dir(of_open(folder)) else {
            self.is_missing = true;
            return false;
        };
        for entry in entries {
            if self.left == 0 || Instant::now() >= self.end {
                self.is_missing = true;
                return false;
            }
            self.left -= 1;
            let Ok((name, kind)) = entry.and_then(|e| Ok((e.file_name(), e.file_type()?))) else {
                self.is_missing = true;
                continue;
            };
            if counts(self, &name.to_string_lossy(), kind) {
                return true;
            }
        }
        false
    }

    /// Whether there is anything but folders: the entry `name` of `parent`,
    /// and what is beneath it.
    fn holds(&mut self, parent: &File, name: &str, kind: FileType, depth: usize) -> bool {
        if !kind.is_dir() {
            return true;
        }
        match open(of_open(parent).join(name)) {
            Ok(folder) if depth > 0 => self.any(&folder, &mut |walk, name, kind| walk.holds(&folder, name, kind, depth - 1)),
            _ => {
                self.is_missing = true;
                false
            }
        }
    }
}

/// Of the app `id` in `home`. `end`: of all that are asked for.
pub fn of(home: &Path, id: &str, limits: Limits, end: Instant) -> Has {
    let path = home.join("apps").join(id);
    let folder = match open(&path) {
        Ok(folder) => folder,
        Err(e) if e.kind() == ErrorKind::NotFound => return Has::NoFolder,
        Err(_) => return Has::NotKnown,
    };
    let mut walk = Walk { left: limits.entries, end, is_missing: false };
    let is_found = walk.any(&folder, &mut |walk, name, kind| match name {
        "app.toml" | "icon.png" | "icon.svg" | "cache" | "tmp" => false,
        "home" if kind.is_dir() => match open(of_open(&folder).join(name)) {
            Ok(home) => walk.any(&home, &mut |walk, name, kind| {
                let is_mount_point = matches!(name, "apps" | "config" | "files") && kind.is_dir();
                if !is_mount_point {
                    return true;
                }
                walk.holds(&home, name, kind, limits.depth)
            }),
            Err(_) => {
                walk.is_missing = true;
                false
            }
        },
        _ => walk.holds(&folder, name, kind, limits.depth),
    });
    match (is_found, walk.is_missing) {
        (true, _) => Has::Yes,
        (false, false) => Has::No,
        (false, true) => Has::NotKnown,
    }
}

/// The second half's answer. An id that is none is left out: it would be a
/// path.
pub fn of_all(home: &Path, ids: &BTreeSet<String>) -> BTreeMap<String, Has> {
    let end = Instant::now() + LIMITS.time;
    ids.iter().filter(|id| is_app_id(id)).map(|id| (id.clone(), of(home, id, LIMITS, end))).collect()
}

/// Asks the second half. It does one thing at a time: while it puts an app in
/// place, nothing is known here, and nobody waits for it.
pub fn ask(socket: &Path, ids: BTreeSet<String>) -> BTreeMap<String, Has> {
    if ids.is_empty() {
        return BTreeMap::new();
    }
    let said = || -> Result<BTreeMap<String, Has>, String> {
        let task = serde_json::to_vec(&Task::Data { ids }).map_err(|e| e.to_string())?;
        let turn = Instant::now() + BUSY;
        let (mut s, heard) = loop {
            let s = UnixStream::connect(socket).map_err(|e| format!("{}: {e}", socket.display()))?;
            let heard = words::<Word>(s.try_clone().map_err(|e| e.to_string())?);
            match heard.recv_timeout(TURN) {
                Ok(Ok(Word::Begun)) => break (s, heard),
                // Closed at once: the one before is on its way out, or busy.
                Err(RecvTimeoutError::Disconnected) if Instant::now() < turn => std::thread::sleep(Duration::from_millis(50)),
                other => return Err(format!("it did not begin: {other:?}")),
            }
        };
        write_message(&mut s, &task, ANSWER).map_err(|e| e.to_string())?;
        match next(&heard, ANSWER, Instant::now() + ANSWER) {
            Ok(Ok(Word::Data(of))) => Ok(of),
            other => Err(format!("no answer: {other:?}")),
        }
    };
    said().unwrap_or_else(|e| {
        rouge_peer::log!("rouge-apps: what apps have data is not known: {e}");
        BTreeMap::new()
    })
}
