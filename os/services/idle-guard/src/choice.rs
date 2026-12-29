// SPDX-License-Identifier: MIT
//! `com.rougeos.StartChoice` (com.rougeos.StartChoice.varlink): which system
//! starts by itself and how long the start-up list stays (task T2351). Nothing
//! of the firmware is written or judged here: `rouge-update start-choice`, in
//! rouge-start-choice@.service, does both and leaves what holds in a file. What
//! this program hands it is the unit's name, of a fixed form.

use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

use serde::Deserialize;
use serde_json::json;

use crate::varlink::Answer;

const STATE: &str = "/run/rouge/start-choice/state.json";
/// Where a partition that is there now is found: the kernel's and udev's own
/// lists. (This program's /dev is a private one.)
const BLOCK: &str = "/sys/class/block";
const UDEV: &str = "/run/udev/data";
/// The most of a disk's name that is passed on, in characters.
const NAME_MAX: usize = 64;
const OURS: &str = "ours";
const WINDOWS: &str = "auto-windows";
// rouge-update's exit statuses.
const NOT_LISTED: i32 = 3;
const DISK_GONE: i32 = 4;

/// What rouge-update wrote (publish_choice).
#[derive(Deserialize, PartialEq, Eq, Debug)]
pub struct State {
    windows: Vec<String>,
    default: Option<String>,
    seconds: u64,
    #[serde(default)]
    partition: String,
}

/// What a caller is told: the state, and each Windows that is there now with
/// its disk's name.
#[derive(PartialEq, Eq, Debug)]
pub struct View {
    default: Option<String>,
    seconds: u64,
    ours_disk: String,
    windows: Vec<(String, String)>,
}

/// A disk's name as it may be shown: printable, not too long.
fn shown(name: &str) -> String {
    let turns = |c: char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    let clean: String = name.chars().filter(|&c| !c.is_control() && !turns(c)).collect();
    clean.trim().chars().take(NAME_MAX).collect::<String>().trim_end().to_string()
}

/// The partitions that are there.
pub struct Disks {
    block: PathBuf,
    udev: PathBuf,
}

impl Disks {
    /// The name of the disk that holds the partition whose GUID starts with
    /// `uuid` ("" where the disk gives none). None: no such partition is there.
    fn find(&self, uuid: &str) -> Option<String> {
        if uuid.is_empty() {
            return None;
        }
        std::fs::read_dir(&self.block).ok()?.flatten().find_map(|entry| {
            let path = entry.path();
            let dev = std::fs::read_to_string(path.join("dev")).ok()?;
            let data = std::fs::read(self.udev.join(format!("b{}", dev.trim()))).ok()?;
            String::from_utf8_lossy(&data)
                .lines()
                .any(|l| l.strip_prefix("E:ID_PART_ENTRY_UUID=").is_some_and(|u| u.to_ascii_lowercase().starts_with(uuid)))
                .then(|| {
                    // The partition's folder lies in its disk's.
                    let model = std::fs::canonicalize(&path).ok().and_then(|p| std::fs::read(p.parent()?.join("device/model")).ok());
                    model.map_or_else(String::new, |m| shown(&String::from_utf8_lossy(&m)))
                })
        })
    }

    /// Tells when a disk comes or goes: udev writes and removes its records.
    pub fn watch(&self) -> Option<OwnedFd> {
        let path = std::ffi::CString::new(self.udev.as_os_str().as_bytes()).ok()?;
        // SAFETY: a new descriptor, owned from here.
        let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        if fd < 0 {
            return None;
        }
        // SAFETY: as above.
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        let mask = libc::IN_MOVED_TO | libc::IN_CREATE | libc::IN_DELETE;
        // SAFETY: a descriptor of ours and a string that ends in 0.
        let added = unsafe { libc::inotify_add_watch(fd.as_raw_fd(), path.as_ptr(), mask) };
        (added >= 0).then_some(fd)
    }
}


/// Runs the unit with this order, to its end. Err: the program's exit status.
type Run = Box<dyn Fn(&str) -> Result<(), i32> + Send + Sync>;

pub struct Choice {
    file: PathBuf,
    pub disks: Disks,
    run: Run,
    /// One order at a time: each caller hears what became of its own.
    ordering: Mutex<()>,
}

pub fn error(name: &str) -> Answer {
    Answer::Reply(json!({"error": format!("com.rougeos.StartChoice.{name}"), "parameters": {}}).to_string())
}

/// `auto-windows`, or a further one: `-` and 8 hex digits.
fn is_windows(id: &str) -> bool {
    match id.strip_prefix(WINDOWS) {
        Some("") => true,
        Some(rest) => rest.len() == 9 && rest.starts_with('-') && rest[1..].bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        None => false,
    }
}

/// The answer's message; an unreadable state is `Failed`.
pub fn message(view: Option<&View>, may_set: bool, more: bool) -> String {
    let Some(view) = view else {
        let Answer::Reply(failed) = error("Failed") else { unreachable!() };
        return failed;
    };
    let system = |id: &str, kind: &str, name: &str, disk: &str| {
        json!({"id": id, "kind": kind, "name": name, "disk": disk, "other_disk": id != OURS && id != WINDOWS})
    };
    let mut systems = vec![system(OURS, "ours", "Rouge", &view.ours_disk)];
    systems.extend(view.windows.iter().map(|(id, disk)| system(id, "windows", "Windows", disk)));
    let chosen = view.default.as_ref();
    let listed = chosen.filter(|id| view.windows.iter().any(|(w, _)| w == *id));
    let mut reply = json!({"parameters": {
        "systems": systems,
        "default": listed.map_or(OURS, |id| id),
        "seconds": view.seconds,
        "default_is_gone": chosen.is_some() && listed.is_none(),
        "may_set": may_set,
    }});
    if more {
        reply["continues"] = json!(true);
    }
    reply.to_string()
}

fn systemctl(order: &str) -> Result<(), i32> {
    let unit = format!("rouge-start-choice@{order}.service");
    let run = |args: &[&str]| Command::new("/usr/bin/systemctl").args(args).arg(&unit).output();
    match run(&["start"]) {
        Ok(o) if o.status.success() => Ok(()),
        _ => {
            let status = run(&["show", "-P", "ExecMainStatus"]).ok().and_then(|o| String::from_utf8(o.stdout).ok());
            let _ = run(&["reset-failed"]);
            Err(status.and_then(|s| s.trim().parse().ok()).unwrap_or(1))
        }
    }
}

impl Choice {
    pub fn new() -> Choice {
        Choice::with(STATE.into(), Disks { block: BLOCK.into(), udev: UDEV.into() }, Box::new(systemctl))
    }

    fn with(file: PathBuf, disks: Disks, run: Run) -> Choice {
        Choice { file, disks, run, ordering: Mutex::new(()) }
    }

    /// The loader's list and what is there now.
    pub fn view(&self) -> Option<View> {
        let state = self.state()?;
        let ours_disk = self.disks.find(&state.partition).unwrap_or_default();
        let windows = state.windows.into_iter().filter(|id| is_windows(id)).filter_map(|id| {
            let disk = match id.strip_prefix(WINDOWS)?.strip_prefix('-') {
                Some(uuid) => self.disks.find(uuid)?,
                None => ours_disk.clone(),
            };
            Some((id, disk))
        });
        Some(View { default: state.default, seconds: state.seconds, windows: windows.collect(), ours_disk })
    }

    fn read(&self) -> Option<State> {
        serde_json::from_slice(&std::fs::read(&self.file).ok()?).ok()
    }

    /// What holds; looked at first where nothing has in this run of the system.
    pub fn state(&self) -> Option<State> {
        self.read().or_else(|| {
            let _one = self.ordering.lock().unwrap_or_else(|e| e.into_inner());
            let _ = (self.run)("look");
            self.read()
        })
    }

    /// Hands `order` to the unit. Where that fails, what holds is read again
    /// before it is said.
    fn order(&self, order: &str, holds: impl Fn(&State) -> bool) -> Answer {
        let _one = self.ordering.lock().unwrap_or_else(|e| e.into_inner());
        let ok = Answer::Reply(r#"{"parameters":{}}"#.into());
        match (self.run)(order) {
            Ok(()) => ok,
            Err(NOT_LISTED) => error("NotListed"),
            Err(DISK_GONE) => error("DiskGone"),
            Err(status) => {
                rouge_peer::log!("rouge-idle-guard: rouge-start-choice@{order}.service ended with {status}");
                match (self.run)("look").ok().and_then(|()| self.read()) {
                    Some(state) if holds(&state) => ok,
                    _ => error("Failed"),
                }
            }
        }
    }

    /// `method` without the interface's name. `may_set` says whether this
    /// caller may.
    pub fn answer(&self, method: &str, id: Option<&str>, seconds: Option<u64>, more: bool, may_set: &dyn Fn() -> bool) -> Answer {
        let bare = id.is_none() && seconds.is_none();
        match method {
            "Get" if bare && !more => Answer::Reply(message(self.view().as_ref(), may_set(), false)),
            "Watch" if bare && more => Answer::WatchChoice,
            "SetDefault" | "SetSeconds" => {
                if !may_set() {
                    return error("NotAllowed");
                }
                match (method, id, seconds, more) {
                    ("SetDefault", Some(id), None, false) => {
                        // Only a word of the list goes on.
                        if id != OURS {
                            let Some(view) = self.view() else { return error("Failed") };
                            if !view.windows.iter().any(|(w, _)| w == id) {
                                return error("NotListed");
                            }
                        }
                        self.order(&format!("default-{id}"), |s| s.default.as_deref() == (id != OURS).then_some(id))
                    }
                    ("SetSeconds", None, Some(n @ 1..=60), false) => self.order(&format!("seconds-{n}"), |s| s.seconds == n),
                    _ => error("InvalidParameter"),
                }
            }
            "Get" | "Watch" => error("InvalidParameter"),
            _ => Answer::Reply(r#"{"error":"org.varlink.service.MethodNotFound","parameters":{}}"#.into()),
        }
    }
}

#[cfg(test)]
mod tests;
