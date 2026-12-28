//! The storage family: the source `storage.report`, where the disk's space is, as the account
//! service writes it for the account that asks (`/run/rouge/space/<uid>.json`, T803).
//!
//! The source is `value` while there is a file that is current and understood, else `noService`:
//! no file, one that is not the service's, one that cannot be read, a version not known here, or one
//! too old. Nothing is kept from one reading to the next but the line last written, so that a
//! reading replaces the one before it whole, and a line is written only when what it shows changes.
//!
//! The file is replaced by a rename, so it is opened by its name each time. Its folder is watched,
//! and a folder that is not there is awaited at its nearest parent. The one clock is a timer on
//! CLOCK_BOOTTIME, which counts while the computer sleeps: it says at once on waking that a reading
//! is too old. Nothing polls.
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::Read;
use std::mem::MaybeUninit;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::ExitCode;

use rustix::event::{PollFd, PollFlags, poll};
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};
use rustix::fs::{FileType, Mode, OFlags, fstat, open};
use rustix::io::Errno;
use rustix::time::{Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create, timerfd_gettime, timerfd_settime};
use serde_json::{Map, Value as Json, json};

use crate::lines;

const SOURCE: &str = "storage.report";
/// The version of the file that is understood.
const VERSION: u64 = 1;
/// The largest file read: an administrator's line for an account is under 100 bytes.
const MAX_FILE: u64 = 256 * 1024;
/// In seconds since `taken`, the age at which a reading is gone: at 30 it is current.
const GONE_AT: u64 = 31;
/// The largest number that the app's language holds exactly.
const MAX_BYTES: u64 = (1 << 53) - 1;
/// The figures of a reading, each whole, in part or not measured.
const FIGURES: [&str; 7] = ["capacity", "used", "free", "shared", "others", "system", "kept"];

/// Writes the source's state, and again at each change, until it cannot watch any more: then the
/// helper ends, the app's values are unknown, and the package starts it again after a pause.
/// `folder` is the service's, and `owner` the user a file there must be of.
pub fn run(folder: &Path, owner: u32) -> ExitCode {
    let file = folder.join(format!("{}.json", rustix::process::getuid().as_raw()));
    let Err(e) = follow(&file, owner);
    eprintln!("kit-system: storage: cannot watch {}: {e}", file.display());
    ExitCode::FAILURE
}

fn follow(file: &Path, owner: u32) -> Result<std::convert::Infallible, Errno> {
    let timer = timerfd_create(TimerfdClockId::Boottime, TimerfdFlags::CLOEXEC)?;
    let mut last = String::new();
    loop {
        // The watch is set before the file is read, so that a change between the two is not lost.
        let watch = Watch::new(file)?;
        let (value, why) = match read(file, owner, &timer) {
            Ok(value) => (value, None),
            Err(why) => (None, Some(why)),
        };
        if value.is_none() {
            // Nothing is waited for by the clock.
            arm(&timer, 0)?;
        }
        let line = match value {
            Some(value) => json!({ "source": SOURCE, "state": "value", "value": value }),
            None => json!({ "source": SOURCE, "state": "noService" }),
        };
        let text = line.to_string();
        if text != last {
            if let Some(why) = why {
                eprintln!("kit-system: storage: {}: {why}", file.display());
            }
            lines::send(&line);
            last = text;
        }
        watch.wait(&timer)?;
    }
}

/// Sets the timer to the moment `seconds` after the computer started, or to none with 0.
fn arm(timer: &OwnedFd, seconds: i64) -> Result<(), Errno> {
    let zero = Timespec { tv_sec: 0, tv_nsec: 0 };
    let at = Itimerspec { it_interval: zero, it_value: Timespec { tv_sec: seconds, ..zero } };
    timerfd_settime(timer, TimerfdTimerFlags::ABSTIME, &at).map(drop)
}

/// What the file says now, with `timer` set to the moment it is too old. None with no file, or with
/// one that is too old; an error says what else is wrong with it.
fn read(file: &Path, owner: u32, timer: &OwnedFd) -> Result<Option<Json>, String> {
    // A link is refused, and a pipe does not make the helper wait.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let found = match open(file, flags, Mode::empty()) {
        Ok(found) => found,
        Err(Errno::NOENT) => return Ok(None),
        Err(e) => return Err(format!("not opened: {e}")),
    };
    let stat = fstat(&found).map_err(|e| e.to_string())?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile || stat.st_uid != owner {
        return Err("not a file of the service's".into());
    }
    let mut bytes = Vec::new();
    File::from(found).take(MAX_FILE + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE {
        return Err("too large".into());
    }
    let (taken, value) = reading(&bytes).ok_or("not understood")?;
    // The age is judged by the timer alone: it has no time left once the reading is gone.
    let gone = taken.checked_add(GONE_AT).and_then(|at| i64::try_from(at).ok()).ok_or("not understood")?;
    arm(timer, gone).map_err(|e| e.to_string())?;
    let left = timerfd_gettime(timer).map_err(|e| e.to_string())?.it_value;
    // More left than a whole reading has: it was taken later than now, which the service never says.
    if (left.tv_sec as u64, left.tv_nsec) > (GONE_AT, 0) {
        return Err("taken later than now".into());
    }
    Ok((left.tv_sec != 0 || left.tv_nsec != 0).then_some(value))
}

/// When a file's reading was taken, and what the app is told of it: nothing of `serial` and
/// `taken`, so that a renewal of the same reading says nothing new. None for a file that is not
/// understood: a figure is never guessed. A field not known here is passed over.
fn reading(bytes: &[u8]) -> Option<(u64, Json)> {
    let file: Map<String, Json> = serde_json::from_slice(bytes).ok()?;
    let number = |name: &str| file.get(name).and_then(Json::as_u64);
    if number("version")? != VERSION {
        return None;
    }
    number("serial")?;
    let taken = number("taken")?;
    let view = file.get("view")?.as_str().filter(|view| ["own", "admin"].contains(view))?;
    let mut value = Map::new();
    value.insert("view".into(), view.into());
    for name in FIGURES {
        value.insert(name.into(), figure(&file, name)?);
    }
    if let Some(accounts) = file.get("accounts") {
        if view != "admin" {
            return None;
        }
        let mut keys = Vec::new();
        let mut all = Vec::new();
        for account in accounts.as_array()? {
            let account = account.as_object()?;
            let key = account.get("key")?.as_str().filter(|key| !key.is_empty())?;
            if keys.contains(&key) {
                return None;
            }
            keys.push(key);
            let mut told = Map::new();
            told.insert("key".into(), key.into());
            if let Some(user) = account.get("user") {
                told.insert("user".into(), user.as_str().filter(|user| !user.is_empty())?.into());
            }
            told.insert("holds".into(), figure(account, "holds")?);
            all.push(Json::Object(told));
        }
        value.insert("accounts".into(), all.into());
    }
    Some((taken, value.into()))
}

/// A figure in one of its three states: the number alone is all of it; with `_partial` it is at
/// least that much; `_missing` alone says why there is none. Anything else is no reading.
fn figure(of: &Map<String, Json>, name: &str) -> Option<Json> {
    let bytes = of.get(name);
    let partial = of.get(&format!("{name}_partial"));
    let missing = of.get(&format!("{name}_missing"));
    let count = |v: &Json| v.as_u64().filter(|n| *n <= MAX_BYTES);
    let reason = |v: &Json| v.as_str().map(|r| if ["busy", "not-read"].contains(&r) { r } else { "not-known" }.to_string());
    Some(match (bytes, partial, missing) {
        (Some(bytes), None, None) => json!({ "kind": "whole", "bytes": count(bytes)? }),
        (Some(bytes), Some(why), None) => json!({ "kind": "partial", "bytes": count(bytes)?, "reason": reason(why)? }),
        (None, None, Some(why)) => json!({ "kind": "missing", "reason": reason(why)? }),
        _ => return None,
    })
}

/// A watch on the file's folder, or, with no folder, on the nearest parent that is there, for the
/// name that is awaited in it.
pub(crate) struct Watch {
    inotify: OwnedFd,
    name: OsString,
}

impl Watch {
    pub(crate) fn new(file: &Path) -> Result<Watch, Errno> {
        let inotify = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)?;
        // Again where a folder came while its parent was being watched.
        'again: for _ in 0..8 {
            let mut child = file;
            while let (Some(parent), Some(name)) = (child.parent(), child.file_name()) {
                let gone = WatchFlags::ONLYDIR | WatchFlags::DELETE_SELF | WatchFlags::MOVE_SELF | WatchFlags::CREATE | WatchFlags::MOVED_TO;
                // The awaited name's going too: a file where a folder should be can be taken away.
                // In the file's folder, also a change of the file's mode or owner.
                let gone = gone | WatchFlags::DELETE | WatchFlags::MOVED_FROM;
                let mask = if child == file { gone | WatchFlags::ATTRIB | WatchFlags::CLOSE_WRITE } else { gone };
                match inotify::add_watch(&inotify, parent, mask) {
                    Ok(_) if child != file && child.is_dir() => continue 'again,
                    Ok(_) => return Ok(Watch { inotify, name: name.to_owned() }),
                    Err(Errno::NOENT | Errno::NOTDIR) => child = parent,
                    Err(e) => return Err(e),
                }
            }
            break;
        }
        Err(Errno::NOENT)
    }

    /// Sleeps until something happens to the awaited name or the watched folder, or the timer ends.
    pub(crate) fn wait(&self, timer: &OwnedFd) -> Result<(), Errno> {
        loop {
            let mut ready = [PollFd::new(&self.inotify, PollFlags::IN), PollFd::from_borrowed_fd(timer.as_fd(), PollFlags::IN)];
            match poll(&mut ready, None) {
                Ok(_) => {}
                Err(Errno::INTR) => continue,
                Err(e) => return Err(e),
            }
            if !ready[1].revents().is_empty() || self.is_news()? {
                return Ok(());
            }
        }
    }

    fn is_news(&self) -> Result<bool, Errno> {
        let mut buffer = [MaybeUninit::uninit(); 4096];
        let mut events = inotify::Reader::new(&self.inotify, &mut buffer);
        let itself = ReadFlags::IGNORED | ReadFlags::DELETE_SELF | ReadFlags::MOVE_SELF | ReadFlags::QUEUE_OVERFLOW | ReadFlags::UNMOUNT;
        let mut is_news = false;
        loop {
            match events.next() {
                // All that is there is taken, so that one change is read once.
                Ok(e) => {
                    let name = e.file_name().map(|name| OsStr::from_bytes(name.to_bytes()));
                    is_news |= e.events().intersects(itself) || name == Some(self.name.as_os_str());
                }
                Err(Errno::INTR) => {}
                Err(Errno::AGAIN) => return Ok(is_news),
                Err(e) => return Err(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(changed: Json) -> Option<Json> {
        let mut all = json!({ "version": 1, "serial": 812, "taken": 53, "view": "own", "capacity": 9, "used": 1, "free": 2,
                              "shared": 3, "others": 0, "system": 3, "kept": 0 });
        for (name, value) in changed.as_object().unwrap() {
            match value {
                Json::Null => all.as_object_mut().unwrap().remove(name),
                value => all.as_object_mut().unwrap().insert(name.clone(), value.clone()),
            };
        }
        reading(all.to_string().as_bytes()).map(|(_, value)| value)
    }

    #[test]
    fn the_three_states_of_a_figure() {
        let v = file(json!({ "others_partial": "busy", "system": null, "system_missing": "not-read", "used_missing": null })).unwrap();
        assert_eq!(v["capacity"], json!({ "kind": "whole", "bytes": 9 }));
        assert_eq!(v["others"], json!({ "kind": "partial", "bytes": 0, "reason": "busy" }));
        assert_eq!(v["system"], json!({ "kind": "missing", "reason": "not-read" }));
        assert_eq!(file(json!({ "used": null, "used_missing": "new-word" })).unwrap()["used"], json!({ "kind": "missing", "reason": "not-known" }));
    }

    #[test]
    fn a_file_that_is_not_understood_is_no_reading() {
        for changed in [
            json!({ "used": null }),
            json!({ "used_missing": "busy" }),
            json!({ "used": null, "used_partial": "busy" }),
            json!({ "used": -1 }),
            json!({ "used": 1.5 }),
            json!({ "used": "1" }),
            json!({ "used": MAX_BYTES + 1 }),
            json!({ "version": 2 }),
            json!({ "version": null }),
            json!({ "serial": null }),
            json!({ "taken": null }),
            json!({ "view": "root" }),
            json!({ "accounts": [] }),
            json!({ "view": "admin", "accounts": {} }),
            json!({ "view": "admin", "accounts": [{ "holds": 1 }] }),
            json!({ "view": "admin", "accounts": [{ "key": 7, "holds": 1 }] }),
            json!({ "view": "admin", "accounts": [{ "key": "a" }] }),
            json!({ "view": "admin", "accounts": [{ "key": "a", "holds": 1, "user": null }] }),
            json!({ "view": "admin", "accounts": [{ "key": "a", "holds": 1 }, { "key": "a", "holds": 2 }] }),
        ] {
            assert_eq!(file(changed.clone()), None, "{changed}");
        }
        assert_eq!(reading(b""), None);
        assert_eq!(reading(b"[1]"), None);
    }

    #[test]
    fn serial_and_taken_are_not_told_and_keys_are() {
        let admin = |serial: u64, taken: u64| file(json!({ "serial": serial, "taken": taken, "view": "admin", "accounts": [{ "key": "a", "holds": 1 }, { "key": "b", "user": "bob", "holds": 2 }] }));
        assert_eq!(admin(1, 2), admin(3, 4));
        assert_eq!(admin(1, 2).unwrap()["accounts"], json!([
            { "key": "a", "holds": { "kind": "whole", "bytes": 1 } },
            { "key": "b", "user": "bob", "holds": { "kind": "whole", "bytes": 2 } },
        ]));
        assert_eq!(file(json!({ "view": "admin" })).unwrap().get("accounts"), None);
    }
}
