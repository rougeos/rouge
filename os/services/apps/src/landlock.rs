//! Landlock: from a point on, this process has what it named, as far as it
//! named it, and can open, make, take away, start or change the contents of no
//! other file.
//! It needs no privilege and no namespace, so root's files are still root's.
//! By the kernel's own interface (linux/landlock.h).
//!
//! It does not stop what works on a name without opening it. Changing a
//! mode, a time or an attribute is closed by the unit's filter of system
//! calls, but for what the comments there name. Looking stays possible: whether a name exists, and what the kernel
//! says of it (size, times, attributes, where a link leads).

use std::ffi::CString;
use std::io::{Error, ErrorKind, Result};
use std::mem::size_of;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// `struct landlock_ruleset_attr`: what is forbidden unless a rule allows it.
#[repr(C)]
struct Ruleset {
    files: u64,
    network: u64,
    scoped: u64,
}

/// `struct landlock_path_beneath_attr`, which is packed.
#[repr(C, packed)]
struct Beneath {
    allowed: u64,
    parent: RawFd,
}

/// The first version with all that is forbidden here (Linux 6.12).
const VERSION: i64 = 6;
/// Every access to files that version knows, starting one among them.
const FILES: u64 = (1 << 16) - 1;
/// What a rule can give: starting a file, changing one, reading one, listing a
/// folder, and cutting a file short.
const START: u64 = 1;
const CHANGE: u64 = 1 << 1;
const READ: u64 = 1 << 2;
const LIST: u64 = 1 << 3;
const CUT: u64 = 1 << 14;
/// Taking away folders and files, making both and links, and moving them to
/// another folder. Not devices, sockets or pipes.
const ARRANGE: u64 = 1 << 4 | 1 << 5 | 1 << 7 | 1 << 8 | 1 << 12 | 1 << 13;
/// TCP: binding, and connecting.
const BIND: u64 = 1;
const CONNECT: u64 = 2;

/// How far something is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// A folder, to read.
    Look,
    /// A folder, to read and to start what is in it.
    Start,
    /// A folder, to read and to write.
    Write,
    /// One file, to read and to write.
    File,
}

impl Access {
    fn bits(self) -> u64 {
        match self {
            Access::Look => READ | LIST,
            Access::Start => READ | LIST | START,
            Access::Write => READ | LIST | CHANGE | CUT | ARRANGE,
            Access::File => READ | CHANGE | CUT,
        }
    }
}
/// Abstract sockets of others, and signals to them.
const SCOPED: u64 = 3;

fn check(result: i64) -> Result<i64> {
    if result < 0 {
        return Err(Error::last_os_error());
    }
    Ok(result)
}

/// An error leaves the process as it was, and it must not go on: one of the
/// folders is a link, or the kernel has no Landlock, or too old a one. What is
/// not there is left out. With `is_online` it can still make connections.
pub fn shut_in(open: &[(&Path, Access)], is_online: bool) -> Result<()> {
    let none = std::ptr::null::<Ruleset>();
    // SAFETY: with no rules and this flag, it only tells the version.
    let version = check(unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, none, 0usize, 1u32) })?;
    if version < VERSION {
        return Err(Error::other(format!("Landlock's version is {version}, and {VERSION} is needed")));
    }
    let rules = Ruleset { files: FILES, network: if is_online { BIND } else { BIND | CONNECT }, scoped: SCOPED };
    // SAFETY: the structures live through the calls that read them; each
    // descriptor is new, and closed once by its owner.
    unsafe {
        let set = check(libc::syscall(libc::SYS_landlock_create_ruleset, &rules, size_of::<Ruleset>(), 0u32))?;
        let set = OwnedFd::from_raw_fd(set as RawFd);
        for (path, access) in open {
            let name = CString::new(path.as_os_str().as_bytes())?;
            let kind = if *access == Access::File { 0 } else { libc::O_DIRECTORY };
            let parent = match check(libc::open(name.as_ptr(), libc::O_PATH | kind | libc::O_NOFOLLOW | libc::O_CLOEXEC).into()) {
                Ok(parent) => OwnedFd::from_raw_fd(parent as RawFd),
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(e) => return Err(Error::new(e.kind(), format!("{}: {e}", path.display()))),
            };
            let rule = Beneath { allowed: access.bits(), parent: parent.as_raw_fd() };
            check(libc::syscall(libc::SYS_landlock_add_rule, set.as_raw_fd(), 1u32, &rule, 0u32))?;
        }
        check(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1 as libc::c_ulong, 0 as libc::c_ulong, 0 as libc::c_ulong, 0 as libc::c_ulong).into())?;
        check(libc::syscall(libc::SYS_landlock_restrict_self, set.as_raw_fd(), 0u32))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    // Each thing is seen to work first, so that its failure after shows the
    // rule and nothing else.
    #[test]
    fn what_was_not_named_is_closed() {
        // SAFETY: as above.
        let version = unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, std::ptr::null::<Ruleset>(), 0usize, 1u32) };
        let dir = std::env::temp_dir().join(format!("rouge-apps-landlock-{}", std::process::id()));
        let (home, named) = (dir.join("home"), dir.join("named"));
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&named).unwrap();
        for file in [home.join("secret"), named.join("open")] {
            fs::write(file, "x").unwrap();
        }
        std::os::unix::fs::symlink(home.join("secret"), named.join("way-out")).unwrap();
        std::os::unix::fs::symlink(&home, dir.join("link")).unwrap();
        let read = |path: &Path| fs::read_to_string(path).map_err(|e| e.kind());
        let start = || std::process::Command::new("true").status().map(|s| s.success()).map_err(|e| e.kind());
        let make = |path: &Path| fs::write(path, "y").map_err(|e| e.kind());
        const NO: ErrorKind = ErrorKind::PermissionDenied;
        // The rules are the thread's: this one ends with the test.
        std::thread::scope(|s| {
            s.spawn(|| {
                assert_eq!((read(&home.join("secret")), read(&named.join("way-out")), start()), (Ok("x".into()), Ok("x".into()), Ok(true)));
                assert_eq!((make(&named.join("new")), fs::read_dir(&home).is_ok()), (Ok(()), true));
                assert!(shut_in(&[(&dir.join("link"), Access::Look)], false).is_err(), "a link is not a folder");
                assert_eq!(read(&home.join("secret")), Ok("x".into()), "after an error nothing has changed");
                let done = shut_in(&[(&named, Access::Look), (&dir.join("not-there"), Access::Look)], false);
                if version < VERSION {
                    return assert!(done.is_err());
                }
                done.unwrap();
                assert_eq!(read(&named.join("open")), Ok("x".into()));
                assert_eq!((read(&home.join("secret")), read(&named.join("way-out")), start()), (Err(NO), Err(NO), Err(NO)));
                assert_eq!((make(&named.join("new")), make(&home.join("new")), fs::read_dir(&home).is_ok()), (Err(NO), Err(NO), false));
                assert_eq!(std::net::TcpListener::bind("127.0.0.1:0").map(drop).map_err(|e| e.kind()), Err(NO));
            });
        });
        fs::remove_dir_all(&dir).unwrap();
    }

    // The shape of the first half's: a folder to write in, one file beside
    // it, the rest to look at, and connections out.
    #[test]
    fn what_was_named_is_open_as_far_as_it_was_named() {
        // SAFETY: as above.
        if unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, std::ptr::null::<Ruleset>(), 0usize, 1u32) } < VERSION {
            return;
        }
        let dir = std::env::temp_dir().join(format!("rouge-apps-landlock-write-{}", std::process::id()));
        let repo = dir.join("repo");
        fs::create_dir_all(repo.join("a")).unwrap();
        fs::write(dir.join("lock"), "").unwrap();
        fs::write(dir.join("other"), "").unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::scope(|s| {
            s.spawn(|| {
                shut_in(&[(&dir, Access::Look), (&repo, Access::Write), (&dir.join("lock"), Access::File)], true).unwrap();
                fs::write(repo.join("a/new"), "x").unwrap();
                fs::create_dir(repo.join("b")).unwrap();
                fs::rename(repo.join("a/new"), repo.join("b/moved")).unwrap();
                fs::hard_link(repo.join("b/moved"), repo.join("a/linked")).unwrap();
                fs::remove_dir_all(repo.join("b")).unwrap();
                fs::write(dir.join("lock"), "x").unwrap();
                for (what, result) in [
                    ("a new file", fs::write(dir.join("new"), "x")),
                    ("another file", fs::write(dir.join("other"), "x")),
                    ("the lock taken away", fs::remove_file(dir.join("lock"))),
                    ("moved out", fs::rename(repo.join("a/linked"), dir.join("out"))),
                    ("a program", std::process::Command::new("true").status().map(drop)),
                    ("a listener", std::net::TcpListener::bind("127.0.0.1:0").map(drop)),
                ] {
                    assert_eq!(result.map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied), "{what}");
                }
                std::net::TcpStream::connect(address).unwrap();
            });
        });
        fs::remove_dir_all(&dir).unwrap();
    }
}
