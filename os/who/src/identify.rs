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

/// What a process's root says of a Flatpak sandbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sandbox {
    /// No `.flatpak-info` at its root.
    None,
    /// The app id in its `.flatpak-info` (checked to be an app id).
    App(String),
    /// Something is there that could not be checked: taken as a sandbox
    /// whose app is not known (fail closed).
    Unchecked,
}

/// File systems a sandbox's root may be on for its `.flatpak-info` to be
/// looked up (Flatpak's is a tmpfs): no FUSE, no network file system, no
/// overlay (whose layers could be either).
const ROOT_FS: [&[u8]; 7] = [b"tmpfs", b"btrfs", b"ext4", b"xfs", b"erofs", b"squashfs", b"ramfs"];

/// The app named by `/proc/<pid>/root/.flatpak-info`: the file Flatpak puts
/// at the root of every sandbox, which the portal frontend also reads.
/// Nothing in another process's root is opened for reading before it is
/// checked: the root must be on a local file system (`ROOT_FS`, found by
/// the device of the held root: `sys::fstype_by_dev`); the entry is opened
/// O_PATH with no link followed; it must be a regular file of at most
/// 64 KiB, owned by `uid` (the process's user), on a tmpfs (Flatpak's own);
/// only then is it opened again, through the checked descriptor, and read.
/// Only an app id that passes `rule::valid_app_id` is kept from it. Only
/// the deadline is an error; anything else that fails is `Unchecked`.
pub fn flatpak_info(pid: i32, uid: u32, deadline: &sys::Deadline) -> std::io::Result<Sandbox> {
    let soft = |r: std::io::Result<Option<Vec<u8>>>| match r {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::TimedOut => Err(e),
        Err(_) => Ok(None),
    };
    let p = std::ffi::CString::new(format!("/proc/{pid}/root")).unwrap();
    // SAFETY: a valid C string; O_PATH opens nothing for reading.
    let r = unsafe { libc::open(p.as_ptr(), libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC) };
    if r < 0 {
        return Ok(Sandbox::Unchecked);
    }
    // SAFETY: a new descriptor that we own.
    let root = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(r) };
    if !soft(sys::fstype_by_dev(pid, &root, deadline))?.is_some_and(|t| ROOT_FS.contains(&t.as_slice())) {
        return Ok(Sandbox::Unchecked);
    }
    let fd = match sys::openat2(root.as_raw_fd(), ".flatpak-info", libc::O_PATH | libc::O_NOFOLLOW, sys::BENEATH_STRICT) {
        Ok(f) => f,
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => return Ok(Sandbox::None),
        Err(_) => return Ok(Sandbox::Unchecked),
    };
    let Ok(st) = sys::fstat(fd.as_raw_fd()) else { return Ok(Sandbox::Unchecked) };
    if !st.is_reg() || st.size > 64 << 10 || st.uid != uid || soft(sys::fstype_by_dev(pid, &fd, deadline))?.as_deref() != Some(b"tmpfs") {
        return Ok(Sandbox::Unchecked);
    }
    let again = std::ffi::CString::new(format!("/proc/self/fd/{}", fd.as_raw_fd())).unwrap();
    // SAFETY: a valid C string.
    let r = unsafe { libc::open(again.as_ptr(), libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC) };
    if r < 0 {
        return Ok(Sandbox::Unchecked);
    }
    // SAFETY: a new descriptor that we own.
    let f = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(r) };
    if !sys::fstat(f.as_raw_fd()).is_ok_and(|s| (s.dev, s.ino) == (st.dev, st.ino)) {
        return Ok(Sandbox::Unchecked);
    }
    Ok(match sys::read_regular(&f, 64 << 10).ok().and_then(|t| rule::flatpak_info_name(&t)) {
        Some(n) if rule::valid_app_id(&n) => Sandbox::App(n),
        _ => Sandbox::Unchecked,
    })
}

/// Whether a process's root is the host's root (the same folder). A caller
/// whose root is anything else runs in a sandbox or a chroot of its own and
/// is refused; nothing at its root is opened.
pub fn root_is_host(pid: i32) -> bool {
    match (sys::statx(libc::AT_FDCWD, &format!("/proc/{pid}/root"), 0), sys::statx(libc::AT_FDCWD, "/proc/1/root", 0)) {
        (Ok(a), Ok(b)) => (a.dev, a.ino) == (b.dev, b.ino),
        _ => false,
    }
}

fn exe(pid: i32) -> String {
    let e = std::fs::read_link(format!("/proc/{pid}/exe"))
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|_| sys::read_small(&format!("/proc/{pid}/comm"), 64).map(|c| String::from_utf8_lossy(&c).trim().to_string()))
        .unwrap_or_default();
    crate::names::clean(&e)
}

pub fn gone() -> Found {
    Found {
        subject: Subject { kind: Kind::Gone, id: None, name: "A program that has ended".into(), icon: None, detail: "it ended while it was being looked up".into() },
        owner: Owner::Gone,
        unit: None,
    }
}

/// Something holds the target, but which program could not be established.
pub fn unidentified(why: &str) -> Subject {
    Subject { kind: Kind::Unknown, id: None, name: "A program that could not be identified".into(), icon: None, detail: why.into() }
}

/// A failed read of a process's /proc entry: "gone" only if the process is
/// known to have ended (its pidfd says so); otherwise an error.
fn ended_or(pidfd: &OwnedFd, e: std::io::Error) -> std::io::Result<Found> {
    if sys::gone(&e) && !sys::pidfd_alive(pidfd.as_raw_fd())? {
        return Ok(gone());
    }
    Err(e)
}

/// Identify a process by PID. `pidfd`, if given, is the same process held
/// open since it was found: the answer is kept only if it is still running
/// afterwards, so a reused PID cannot be named in its place. Nothing of
/// another user's is read for a caller who may not see it. "Gone" only
/// when the process is known to have ended; a look that failed is an error
/// (the call answers Failed); a process that is there but cannot be put in
/// a place is "unknown".
pub fn identify(pid: i32, pidfd: Option<&OwnedFd>, caller: Caller, names: &mut Names, deadline: &sys::Deadline) -> std::io::Result<Found> {
    deadline.check()?;
    let held;
    let pidfd = match pidfd {
        Some(p) => p,
        None => match sys::pidfd_open(pid) {
            Ok(p) => {
                held = p;
                &held
            }
            Err(e) if e.raw_os_error() == Some(libc::ESRCH) => return Ok(gone()),
            Err(e) => return Err(e),
        },
    };
    let text = match sys::read_small(&format!("/proc/{pid}/cgroup"), 64 << 10) {
        Ok(t) => t,
        Err(e) => return ended_or(pidfd, e),
    };
    let text = String::from_utf8_lossy(&text);
    let place = match rule::cgroup_of(&text) {
        Some(cg) => rule::place(cg),
        None => Place::Unknown,
    };
    let found = match (caller, place.uid()) {
        (Caller::Desktop { uid }, Some(o)) if o != uid => Found { subject: other_user(), owner: Owner::User(o), unit: None },
        _ => match from_place(pid, &place, names, deadline) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => return Err(e),
            Err(e) => return ended_or(pidfd, e),
        },
    };
    if !sys::pidfd_alive(pidfd.as_raw_fd())? {
        return Ok(gone());
    }
    Ok(found)
}

fn other_user() -> Subject {
    Subject { kind: Kind::OtherUser, id: None, name: "Another person on this computer".into(), icon: None, detail: String::new() }
}

/// The subject of a process at `place`. An error if what it needs of the
/// process could not be read.
pub fn from_place(pid: i32, place: &Place, names: &mut Names, deadline: &sys::Deadline) -> std::io::Result<Found> {
    let full = |unit: &str| format!("{}; {}; PID {pid}", crate::names::clean(unit), exe(pid));
    let unknown = |why: String| -> std::io::Result<Found> {
        Ok(Found {
            subject: Subject { kind: Kind::Unknown, id: None, name: "An unidentified program".into(), icon: None, detail: format!("{}; {}; PID {pid}", crate::names::clean(&why), exe(pid)) },
            owner: Owner::Process(sys::uid_of(pid)?),
            unit: None,
        })
    };
    Ok(match place {
        Place::Kernel { init: true } => Found {
            subject: Subject { kind: Kind::Kernel, id: Some("init.scope".into()), name: "The system".into(), icon: None, detail: full("init.scope") },
            owner: Owner::System,
            unit: Some("init.scope".into()),
        },
        Place::Kernel { init: false } => {
            if !sys::is_kthread(pid)? {
                return unknown("in the root control group".into());
            }
            let comm = sys::read_small(&format!("/proc/{pid}/comm"), 64)?;
            Found {
                subject: Subject { kind: Kind::Kernel, id: None, name: "The kernel".into(), icon: None, detail: format!("kernel thread {}; PID {pid}", crate::names::clean(String::from_utf8_lossy(&comm).trim())) },
                owner: Owner::Kernel,
                unit: None,
            }
        }
        Place::Machine { unit } => Found {
            subject: Subject { kind: Kind::System, id: Some(unit.clone()), name: "A virtual machine or container".into(), icon: None, detail: full(unit) },
            owner: Owner::System,
            unit: Some(unit.clone()),
        },
        Place::System { unit } => Found {
            subject: Subject { kind: Kind::System, id: Some(unit.clone()), name: names.unit(unit, true).unwrap_or_else(|| unit.clone()), icon: None, detail: full(unit) },
            owner: Owner::System,
            unit: Some(unit.clone()),
        },
        Place::App { uid, id, launcher, unit } => {
            // The cross-check: Flatpak's own record of the sandbox must agree
            // with the scope; a host app's scope must have none.
            let flatpak = launcher.as_deref() == Some("flatpak");
            match (flatpak_info(pid, *uid, deadline)?, flatpak) {
                (Sandbox::App(n), true) if n == *id => {}
                (Sandbox::None, false) => {}
                (Sandbox::App(_), true) => return unknown(format!("{unit}, but its sandbox names another app")),
                (Sandbox::None, true) => return unknown(format!("{unit}, but it runs in no sandbox")),
                (Sandbox::App(_), false) => return unknown(format!("{unit}, but it runs in a sandbox")),
                (Sandbox::Unchecked, _) => return unknown(format!("{unit}, but its sandbox could not be checked")),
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
            subject: Subject { kind: Kind::Environment, id: Some(id.clone()), name: format!("The environment '{}'", crate::names::clean(id)), icon: None, detail: full(&format!("{id}.slice")) },
            owner: Owner::User(*uid),
            unit: None,
        },
        Place::Unknown => return unknown("in no place the system knows".into()),
    })
}

/// Who is asking, once checked (section 1.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller {
    /// Root (user ID 0, outside a sandbox, a virtual machine or a
    /// container): full answers, and it may name a path.
    System,
    /// The desktop of `uid` (its session.slice), one of the image's own
    /// system apps run by `uid`, or a system unit that does not run as
    /// root: full answers about that user's processes, system services by
    /// name, anyone else's as "another person"; a path only as a descriptor
    /// it opened itself.
    Desktop { uid: u32 },
}

/// Launchers whose app scopes may be one of the system's own apps: none
/// (an app started by the desktop with no launcher name) and ours.
fn trusted_launcher(l: &Option<String>) -> bool {
    matches!(l.as_deref(), None | Some("rouge"))
}

/// The check of a caller: its place and its user ID (from the socket). The
/// sandbox check of its root comes after, for a caller this lets through
/// (`root_is_host`), so nothing of a refused caller's is looked at.
pub fn check_caller(place: &Place, uid: u32, system_apps: &[String]) -> Result<Caller, String> {
    match place {
        Place::App { launcher, .. } if launcher.as_deref() == Some("flatpak") => return Err("a sandboxed app may not ask who holds things (spec 32 section 1.2)".into()),
        Place::Machine { .. } => return Err("a virtual machine or a container may not ask (spec 32 section 1.2)".into()),
        _ => {}
    }
    if uid == 0 {
        return Ok(Caller::System);
    }
    match place {
        // A system unit that does not run as root: what a user's desktop
        // gets, not what root gets (spec 32 section 1.2, settled in T113).
        Place::System { .. } => Ok(Caller::Desktop { uid }),
        Place::Desktop { uid: u, slice, .. } if slice == "session.slice" && *u == uid => Ok(Caller::Desktop { uid }),
        Place::App { uid: u, id, launcher, .. } if *u == uid && trusted_launcher(launcher) && system_apps.iter().any(|a| a == id) => Ok(Caller::Desktop { uid }),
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
        Owner::Kernel => (Subject { detail: "a kernel thread".into(), ..f.subject.clone() }, false),
        Owner::Gone => (f.subject.clone(), false),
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
        assert_eq!(check_caller(&sess, 1000, &apps), Ok(Caller::Desktop { uid: 1000 }));
        // Another user's session processes, or a uid that does not match.
        assert!(check_caller(&sess, 1001, &apps).is_err());
        // A sandbox by its scope, even root's.
        let fp = Place::App { uid: 1000, id: "org.rouge.Files".into(), launcher: Some("flatpak".into()), unit: "app-flatpak-org.rouge.Files-1.scope".into() };
        assert!(check_caller(&fp, 1000, &apps).is_err());
        assert!(check_caller(&fp, 0, &apps).is_err());
        // A host app: only one of the system's own, with a launcher we trust.
        let files = Place::App { uid: 1000, id: "org.rouge.Files".into(), launcher: Some("rouge".into()), unit: "app-rouge-org.rouge.Files-a.scope".into() };
        assert_eq!(check_caller(&files, 1000, &apps), Ok(Caller::Desktop { uid: 1000 }));
        let podman = Place::App { uid: 1000, id: "org.rouge.Files".into(), launcher: Some("podman".into()), unit: "app-podman-org.rouge.Files-a.scope".into() };
        assert!(check_caller(&podman, 1000, &apps).is_err());
        let other = Place::App { uid: 1000, id: "org.example.Other".into(), launcher: None, unit: "app-org.example.Other-a.scope".into() };
        assert!(check_caller(&other, 1000, &apps).is_err());
        // A user unit outside session.slice, a login session, an environment.
        assert!(check_caller(&Place::Desktop { uid: 1000, unit: "run-1.scope".into(), slice: "app.slice".into() }, 1000, &apps).is_err());
        assert!(check_caller(&Place::Session { uid: 1000, unit: "session-1.scope".into() }, 1000, &apps).is_err());
        let env = check_caller(&Place::Environment { uid: 1000, id: "web".into() }, 1000, &apps).unwrap_err();
        assert!(env.contains("C4"), "{env}");
        // Root is the system; a system unit that is not root gets what a
        // desktop gets; a virtual machine or container is refused, even root.
        assert_eq!(check_caller(&Place::System { unit: "x.service".into() }, 0, &apps), Ok(Caller::System));
        assert_eq!(check_caller(&Place::System { unit: "x.service".into() }, 993, &apps), Ok(Caller::Desktop { uid: 993 }));
        assert!(check_caller(&Place::Machine { unit: "libpod-a.scope".into() }, 0, &apps).is_err());
        assert_eq!(check_caller(&Place::Unknown, 0, &apps), Ok(Caller::System));
        assert!(check_caller(&Place::Unknown, 1000, &apps).is_err());
        // init.scope is root's; anyone else there is refused.
        assert!(check_caller(&Place::Kernel { init: true }, 1000, &apps).is_err());
        assert!(check_caller(&Place::Machine { unit: "machine.slice".into() }, 0, &apps).is_err());
    }

    // "Gone" only for a process known to have ended; a process that is
    // there but whose look failed is an error.
    #[test]
    fn gone_only_when_it_has_ended() {
        let d = sys::Deadline::after(std::time::Duration::from_secs(60));
        let mut names = Names::with_table("");
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        let pid = child.id() as i32;
        let fd = sys::pidfd_open(pid).unwrap();
        // Running: a read that "failed" with ENOENT is an error, not gone.
        let e = ended_or(&fd, std::io::Error::from_raw_os_error(libc::ENOENT)).unwrap_err();
        assert_eq!(e.raw_os_error(), Some(libc::ENOENT));
        // Another failure is an error whatever the process does.
        assert!(ended_or(&fd, std::io::Error::from_raw_os_error(libc::EACCES)).is_err());
        let f = identify(pid, Some(&fd), Caller::System, &mut names, &d).unwrap();
        assert_ne!(f.subject.kind, Kind::Gone);
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(ended_or(&fd, std::io::Error::from_raw_os_error(libc::ENOENT)).unwrap().subject.kind, Kind::Gone);
        assert_eq!(identify(pid, Some(&fd), Caller::System, &mut names, &d).unwrap().subject.kind, Kind::Gone);
        assert_eq!(identify(i32::MAX, None, Caller::System, &mut names, &d).unwrap().subject.kind, Kind::Gone);
        // A deadline that passed is an error, not an answer.
        assert!(identify(1, None, Caller::System, &mut names, &sys::Deadline::after_checks(0)).is_err());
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
