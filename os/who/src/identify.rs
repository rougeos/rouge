//! Identify: a process to a subject (spec 32 section 1.1), and what each
//! caller may see of it (section 1.2).

use crate::names::Names;
use crate::rule::{self, Place};
use crate::subject::{Kind, Subject};
use crate::sys;
use std::os::fd::{AsRawFd, OwnedFd};

/// Whose a process is, for what a caller may see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Owner {
    /// In a user's slice.
    User(u32),
    /// A system unit, or systemd itself.
    System,
    /// A kernel thread.
    Kernel,
    /// Outside every place the rule knows: the process's own user ID.
    Process(u32),
    /// Ended.
    Gone,
}

/// A process, identified with everything a system service may see.
#[derive(Debug, Clone)]
pub struct Found {
    pub subject: Subject,
    pub owner: Owner,
    /// The unit, for the reduced detail of a system service.
    pub unit: Option<String>,
}

/// The app named by `/proc/<pid>/root/.flatpak-info`, if the process runs
/// in a Flatpak sandbox: the file Flatpak puts at the root of every
/// sandbox, which the portal frontend also reads to identify a caller. The
/// process's root is taken as a directory; the file is opened beneath it
/// with no link followed, only if it is a regular file of at most 64 KiB.
pub fn flatpak_info(pid: i32) -> Option<String> {
    let root = std::fs::File::open(format!("/proc/{pid}/root")).ok()?;
    let fd = sys::openat2(
        root.as_raw_fd(),
        ".flatpak-info",
        libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_NOCTTY,
        sys::RESOLVE_BENEATH | sys::RESOLVE_NO_SYMLINKS | sys::RESOLVE_NO_MAGICLINKS,
    )
    .ok()?;
    let text = sys::read_regular(&fd, 64 << 10).ok()?;
    rule::flatpak_info_name(&text)
}

fn exe(pid: i32) -> String {
    std::fs::read_link(format!("/proc/{pid}/exe"))
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|_| std::fs::read_to_string(format!("/proc/{pid}/comm")).map(|c| c.trim().to_string()))
        .unwrap_or_default()
}

fn gone() -> Found {
    Found {
        subject: Subject { kind: Kind::Gone, id: None, name: "A program that has ended".into(), icon: None, detail: "it ended while it was being looked up".into() },
        owner: Owner::Gone,
        unit: None,
    }
}

/// Identify a process by PID. `pidfd`, if given, is the same process held
/// open: the answer is kept only if it is still running afterwards, so a
/// reused PID cannot be named in its place.
pub fn identify(pid: i32, pidfd: Option<&OwnedFd>, names: &mut Names) -> Found {
    let held;
    let pidfd = match pidfd {
        Some(p) => p,
        None => match sys::pidfd_open(pid) {
            Ok(p) => {
                held = p;
                &held
            }
            Err(_) => return gone(),
        },
    };
    let Ok(text) = std::fs::read_to_string(format!("/proc/{pid}/cgroup")) else { return gone() };
    let cg = rule::cgroup_of(&text).unwrap_or("").to_string();
    let place = rule::place(&cg);
    let found = from_place(pid, &place, names);
    if !sys::pidfd_alive(pidfd.as_raw_fd()) {
        return gone();
    }
    found
}

/// The subject of a process at `place`.
pub fn from_place(pid: i32, place: &Place, names: &mut Names) -> Found {
    let full = |unit: &str| format!("{unit}; {}; PID {pid}", exe(pid));
    let unknown = |why: String| Found {
        subject: Subject { kind: Kind::Unknown, id: None, name: "An unidentified program".into(), icon: None, detail: format!("{why}; {}; PID {pid}", exe(pid)) },
        owner: sys::uid_of(pid).map(Owner::Process).unwrap_or(Owner::Gone),
        unit: None,
    };
    match place {
        Place::Kernel { init: true } => Found {
            subject: Subject { kind: Kind::Kernel, id: Some("init.scope".into()), name: "The system".into(), icon: None, detail: full("init.scope") },
            owner: Owner::System,
            unit: Some("init.scope".into()),
        },
        Place::Kernel { init: false } => {
            if !sys::is_kthread(pid) {
                return unknown("in the root control group".into());
            }
            let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
            Found {
                subject: Subject { kind: Kind::Kernel, id: None, name: "The kernel".into(), icon: None, detail: format!("kernel thread {}; PID {pid}", comm.trim()) },
                owner: Owner::Kernel,
                unit: None,
            }
        }
        Place::System { unit } => Found {
            subject: Subject { kind: Kind::System, id: Some(unit.clone()), name: names.unit(unit, true).unwrap_or_else(|| unit.clone()), icon: None, detail: full(unit) },
            owner: Owner::System,
            unit: Some(unit.clone()),
        },
        Place::App { uid, id, launcher, unit } => {
            // The cross-check: Flatpak's own record of the sandbox must agree
            // with the scope; a host app's scope must have none.
            let info = flatpak_info(pid);
            let flatpak = launcher.as_deref() == Some("flatpak");
            match (&info, flatpak) {
                (Some(n), true) if n != id => return unknown(format!("{unit}, but its sandbox says {n}")),
                (Some(n), false) => return unknown(format!("{unit}, but it runs in the sandbox of {n}")),
                _ => {}
            }
            let (name, icon) = names.app(Some(*uid), id);
            Found {
                subject: Subject { kind: Kind::App, id: Some(id.clone()), name: name.unwrap_or_else(|| id.clone()), icon, detail: full(unit) },
                owner: Owner::User(*uid),
                unit: Some(unit.clone()),
            }
        }
        Place::Desktop { uid, unit, slice } => {
            let fallback = if slice == "session.slice" { "The desktop" } else { "A part of your session" };
            Found {
                subject: Subject { kind: Kind::Desktop, id: Some(unit.clone()), name: names.unit(unit, false).unwrap_or_else(|| fallback.into()), icon: None, detail: full(unit) },
                owner: Owner::User(*uid),
                unit: Some(unit.clone()),
            }
        }
        Place::Session { uid, unit } => Found {
            subject: Subject { kind: Kind::Desktop, id: Some(unit.clone()), name: "Your sign-in session".into(), icon: None, detail: full(unit) },
            owner: Owner::User(*uid),
            unit: Some(unit.clone()),
        },
        Place::Environment { uid, id } => Found {
            subject: Subject { kind: Kind::Environment, id: Some(id.clone()), name: format!("The environment '{id}'"), icon: None, detail: full(&format!("{id}.slice")) },
            owner: Owner::User(*uid),
            unit: None,
        },
        Place::Unknown => unknown("in no place the system knows".into()),
    }
}

/// Who is asking, once checked (section 1.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller {
    /// Root, a system unit, or systemd: full answers.
    System,
    /// The desktop of `uid` (its session.slice), or one of the image's own
    /// system apps run by `uid`: full answers about that user's processes,
    /// system services by name, anyone else's as "another person".
    Desktop { uid: u32 },
}

/// The check of a caller: its place, its user ID (from the socket), whether
/// it runs in a Flatpak sandbox, and the image's list of system apps.
pub fn check_caller(place: &Place, uid: u32, sandboxed: bool, system_apps: &[String]) -> Result<Caller, String> {
    if sandboxed {
        return Err("a sandboxed app may not ask who holds things (spec 32 section 1.2)".into());
    }
    if uid == 0 {
        return Ok(Caller::System);
    }
    match place {
        Place::System { .. } | Place::Kernel { init: true } => Ok(Caller::System),
        Place::Desktop { uid: u, slice, .. } if slice == "session.slice" && *u == uid => Ok(Caller::Desktop { uid }),
        Place::App { uid: u, id, launcher, .. } if *u == uid && launcher.as_deref() != Some("flatpak") && system_apps.iter().any(|a| a == id) => {
            Ok(Caller::Desktop { uid })
        }
        Place::App { launcher, .. } if launcher.as_deref() == Some("flatpak") => Err("a sandboxed app may not ask who holds things (spec 32 section 1.2)".into()),
        Place::App { id, .. } => Err(format!("{id} is not one of the system's own apps")),
        Place::Environment { .. } => Err("environments may not ask yet: whether they may, and what they would get, is open (spec 32, question C4)".into()),
        _ => Err("only the system, the desktop and the system's own apps may ask (spec 32 section 1.2)".into()),
    }
}

/// What `caller` may see of a found process: the subject, and whether its
/// PIDs may be given.
pub fn view(f: &Found, caller: Caller) -> (Subject, bool) {
    let Caller::Desktop { uid } = caller else { return (f.subject.clone(), true) };
    let other = || Subject { kind: Kind::OtherUser, id: None, name: "Another person on this computer".into(), icon: None, detail: String::new() };
    match f.owner {
        Owner::User(u) if u == uid => (f.subject.clone(), true),
        Owner::Process(u) if u == uid => (f.subject.clone(), true),
        Owner::User(_) => (other(), false),
        Owner::Process(_) => (Subject { detail: "a program of the system or of another person".into(), ..f.subject.clone() }, false),
        Owner::System => {
            let unit = f.unit.clone().unwrap_or_default();
            (Subject { detail: unit, ..f.subject.clone() }, false)
        }
        Owner::Kernel | Owner::Gone => (f.subject.clone(), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(kind: Kind, owner: Owner) -> Found {
        Found { subject: Subject { kind, id: Some("x".into()), name: "X".into(), icon: None, detail: "u; /bin/x; PID 5".into() }, owner, unit: Some("u.service".into()) }
    }

    #[test]
    fn who_may_ask() {
        let apps = vec!["org.rouge.Files".to_string()];
        let sess = Place::Desktop { uid: 1000, unit: "shell.service".into(), slice: "session.slice".into() };
        assert_eq!(check_caller(&sess, 1000, false, &apps), Ok(Caller::Desktop { uid: 1000 }));
        // Another user's session processes, or a uid that does not match.
        assert!(check_caller(&sess, 1001, false, &apps).is_err());
        // A sandbox, by its scope or by its .flatpak-info.
        let fp = Place::App { uid: 1000, id: "org.rouge.Files".into(), launcher: Some("flatpak".into()), unit: "app-flatpak-org.rouge.Files-1.scope".into() };
        assert!(check_caller(&fp, 1000, false, &apps).is_err());
        assert!(check_caller(&sess, 1000, true, &apps).is_err());
        assert!(check_caller(&Place::System { unit: "x.service".into() }, 0, true, &apps).is_err());
        // A host app: only one of the system's own.
        let files = Place::App { uid: 1000, id: "org.rouge.Files".into(), launcher: Some("rouge".into()), unit: "app-rouge-org.rouge.Files-a.scope".into() };
        assert_eq!(check_caller(&files, 1000, false, &apps), Ok(Caller::Desktop { uid: 1000 }));
        let other = Place::App { uid: 1000, id: "org.example.Other".into(), launcher: None, unit: "app-org.example.Other-a.scope".into() };
        assert!(check_caller(&other, 1000, false, &apps).is_err());
        // A user unit outside session.slice, a login session, an environment.
        assert!(check_caller(&Place::Desktop { uid: 1000, unit: "run-1.scope".into(), slice: "app.slice".into() }, 1000, false, &apps).is_err());
        assert!(check_caller(&Place::Session { uid: 1000, unit: "session-1.scope".into() }, 1000, false, &apps).is_err());
        let env = check_caller(&Place::Environment { uid: 1000, id: "web".into() }, 1000, false, &apps).unwrap_err();
        assert!(env.contains("C4"), "{env}");
        // The system.
        assert_eq!(check_caller(&Place::System { unit: "x.service".into() }, 993, false, &apps), Ok(Caller::System));
        assert_eq!(check_caller(&Place::Unknown, 0, false, &apps), Ok(Caller::System));
        assert!(check_caller(&Place::Unknown, 1000, false, &apps).is_err());
    }

    #[test]
    fn what_each_caller_sees() {
        let me = Caller::Desktop { uid: 1000 };
        // Mine: everything.
        let (s, pids) = view(&found(Kind::App, Owner::User(1000)), me);
        assert_eq!((s.kind, s.id.as_deref(), pids), (Kind::App, Some("x"), true));
        // Another user's: only "another person", no id, no detail, no PIDs.
        let (s, pids) = view(&found(Kind::App, Owner::User(1001)), me);
        assert_eq!((s.kind, s.id, s.detail.as_str(), pids), (Kind::OtherUser, None, "", false));
        // A system service: by name and unit, no PIDs or executable.
        let (s, pids) = view(&found(Kind::System, Owner::System), me);
        assert_eq!((s.kind, s.detail.as_str(), pids), (Kind::System, "u.service", false));
        // Unknown, of another user ID: no detail.
        let (s, pids) = view(&found(Kind::Unknown, Owner::Process(0)), me);
        assert!(!s.detail.contains("PID") && !pids);
        // The system sees everything.
        let (s, pids) = view(&found(Kind::App, Owner::User(1001)), Caller::System);
        assert_eq!((s.kind, pids), (Kind::App, true));
    }
}
