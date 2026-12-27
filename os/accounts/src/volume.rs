//! The `user` volume of a folder in its two layouts (task T783). Both are
//! opened here; neither is made or changed into the other.
//!
//! - The first: the volume is what `~/user` shows.
//! - The second, marked on the volume's top: the volume holds `files/`
//!   (what `~/user` shows) beside `trash/{files,info}`, and is mounted a
//!   second time at /home/.volume/<uid>, so that a move to the Trash is
//!   one rename. No app is given that place: it is in no folder. It is under
//!   /home, so that a unit whose `ProtectHome=` hides the folders hides it
//!   too; the dot keeps it out of `/home/*`, and no user name begins with one.
//!
//! The volume's top is root's (group the person, 0750): the person can put
//! nothing beside the two. A missing Trash never keeps anyone out.
//!
//! A Trash that could not be mounted comes back at the next sign-in after a
//! sign-out, not during the session. A program takes the Trash to be there
//! when `trash/files` and `trash/info` in the second mount are directories.

use crate::mounts;
use crate::session::{self, Act};
use crate::steps::Res;
use crate::sys::{self, Beneath};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::time::{Duration, Instant};

/// The extended attribute on the volume's top that says which layout it has.
/// Only root can read or write it. Absent: the first.
pub const MARK: &std::ffi::CStr = c"trusted.rouge.layout";
const SECOND: &[u8] = b"2";
/// Where the second mounts are, one a signed-in person, by user ID.
pub const VOLUMES: &str = "/home/.volume";

pub fn point(uid: u32) -> String {
    format!("{VOLUMES}/{uid}")
}

/// Whether the volume at `volume` has the second layout. A mark this version
/// does not know is refused.
fn is_second_layout(volume: &OwnedFd, home: &str) -> Res<bool> {
    // An O_PATH descriptor cannot be asked: the same directory, opened.
    let fd = sys::open_beneath(volume.as_raw_fd(), ".", libc::O_RDONLY | libc::O_DIRECTORY, Beneath::SameMount)
        .map_err(|e| format!("{home}/user: {e}"))?;
    let mut v = [0u8; 16];
    // SAFETY: an open descriptor, a valid name, a buffer of the size given.
    let n = unsafe { libc::fgetxattr(fd.as_raw_fd(), MARK.as_ptr(), v.as_mut_ptr().cast(), v.len()) };
    if n < 0 {
        let e = std::io::Error::last_os_error();
        return match e.raw_os_error() {
            Some(libc::ENODATA) => Ok(false),
            // Longer than any mark this version knows.
            Some(libc::ERANGE) => Err(newer(home, "longer than 16 bytes")),
            _ => Err(format!("{home}/user: the folder's layout: {e}")),
        };
    }
    match &v[..n as usize] {
        SECOND => Ok(true),
        other => Err(newer(home, &format!("{:?}", String::from_utf8_lossy(other)))),
    }
}

fn newer(home: &str, mark: &str) -> String {
    rouge_peer::log!("{home}: the folder's layout mark is {mark}, which this version does not know");
    "this account was used with a newer version of the system; update the system, then sign in again".to_string()
}

/// What is to be bound onto `~/user`, given the volume (`~/user` itself, not
/// yet bound): nothing but the volume in the first layout; `files` in the
/// second, after the second mount is made. Without `person` (no record to
/// say whose it is), or if it cannot be made, there is no Trash and the
/// sign-in goes on.
pub fn shown(volume: &OwnedFd, home: &str, person: Option<(u32, u32)>) -> Res<Option<OwnedFd>> {
    if !is_second_layout(volume, home)? {
        return Ok(None);
    }
    let files = sys::open_beneath(volume.as_raw_fd(), "files", libc::O_PATH | libc::O_DIRECTORY, Beneath::SameMount).map_err(|e| {
        rouge_peer::log!("{home}: the second layout without a directory `files` on the volume's top: {e}");
        "this account cannot be opened: the folder that holds its files is missing from it (`files`); nothing was changed".to_string()
    })?;
    match person {
        Some((uid, gid)) => {
            if let Err(e) = mount_second(volume, home, uid, gid) {
                rouge_peer::log!("{home}: signed in without the Trash: {e}");
            }
        }
        None => rouge_peer::log!("{home}: signed in without the Trash: whose folder it is is not known"),
    }
    Ok(Some(files))
}

/// Whether what is mounted at `at` is of the folder's own file system. One
/// left by a close that did not finish, or by an earlier account with the
/// same user ID, is not: it is never taken for this person's Trash.
fn is_ours(home: &str, at: &str) -> bool {
    mounted_of(home).iter().any(|p| p == at)
}

fn mount_second(volume: &OwnedFd, home: &str, uid: u32, gid: u32) -> Res<()> {
    let at = point(uid);
    if mounts::is_mounted(&at) {
        return if is_ours(home, &at) { Ok(()) } else { Err(format!("another file system is mounted at {at}")) };
    }
    // The top is what keeps others out of the second mount, and the person
    // from putting anything beside `files` and `trash`.
    let top = sys::fstat(volume.as_raw_fd()).map_err(|e| format!("the volume's top: {e}"))?;
    let (owner, group, mode) = (top.st_uid, top.st_gid, top.st_mode & 0o7777);
    if (owner, group, mode) != (0, gid, 0o750) {
        return Err(format!("the volume's top is {owner}:{group}, mode {mode:o}, not 0:{gid}, 750"));
    }
    let tree = sys::clone_tree(volume.as_raw_fd())?;
    // Private before it is attached: a clone is a peer of the mount it is
    // of, and `files`, bound onto the volume there next, would be mounted
    // over this one too.
    sys::set_private(tree.as_raw_fd())?;
    sys::set_attr(tree.as_raw_fd(), sys::MOUNT_ATTR_NOSUID | sys::MOUNT_ATTR_NODEV, sys::MOUNT_ATTR_RDONLY)?;
    attach_at(&tree, &at).inspect_err(|_| {
        let _ = std::fs::remove_dir(&at);
    })
}

/// The second mount at `at` taken away for a while, and a copy of it that
/// `put_back` attaches again. None: it could not be, and stays where it is.
pub fn set_aside(at: &str) -> Option<OwnedFd> {
    let copy = sys::open_dir(at).and_then(|fd| sys::clone_tree(fd.as_raw_fd()));
    let copy = copy.inspect_err(|e| rouge_peer::log!("{at}: left mounted: {e}")).ok()?;
    let path = std::ffi::CString::new(at).ok()?;
    // Busy for a moment (a program passing through): tried again for a
    // short while.
    let start = Instant::now();
    loop {
        // SAFETY: a valid path; a link as its last part is not followed.
        if unsafe { libc::umount2(path.as_ptr(), libc::UMOUNT_NOFOLLOW) } == 0 {
            return Some(copy);
        }
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() != Some(libc::EBUSY) || start.elapsed() >= Duration::from_secs(1) {
            rouge_peer::log!("{at}: left mounted: {e}");
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

pub fn put_back(at: &str, copy: &OwnedFd) {
    if let Err(e) = attach_at(copy, at) {
        rouge_peer::log!("{at}: the Trash is not mounted again until the next sign-in after a sign-out: {e}");
    }
}

/// `tree` attached at `at`, its directory made first.
fn attach_at(tree: &OwnedFd, at: &str) -> Res<()> {
    let dir = |path: &str, mode: u32| {
        std::fs::DirBuilder::new().recursive(true).mode(mode).create(path).map_err(|e| format!("mkdir {path}: {e}"))
    };
    dir(VOLUMES, 0o755)?;
    // Anyone may pass; what is mounted below says who may enter it.
    std::fs::set_permissions(VOLUMES, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("chmod {VOLUMES}: {e}"))?;
    dir(at, 0o700)?;
    let onto = sys::open_dir(at)?;
    sys::attach_onto(tree.as_raw_fd(), onto.as_raw_fd())
}

/// A missing `trash`, `trash/files` or `trash/info` made again, through the
/// folder's own second mount, if there is one.
pub fn restore_trash(home: &str, person: Option<(u32, u32)>) {
    let Some((uid, gid)) = person else { return };
    let at = point(uid);
    if !is_ours(home, &at) {
        return;
    }
    if let Err(e) = make_missing(home, &at, uid, gid) {
        rouge_peer::log!("{home}: the Trash could not be made whole: {e}");
    }
}

fn make_missing(home: &str, at: &str, uid: u32, gid: u32) -> Res<()> {
    let top = sys::open_dir(at)?;
    // `trash` itself by root: the top is root's, so nobody else can put
    // anything at that name. One left root's by a cut between the two steps
    // is given to the person the next time.
    // SAFETY: a valid name in an open directory.
    if unsafe { libc::mkdirat(top.as_raw_fd(), c"trash".as_ptr(), 0o700) } == 0 {
        rouge_peer::log!("{home}: trash was missing and is made again");
    }
    let trash = sys::open_beneath(top.as_raw_fd(), "trash", libc::O_PATH | libc::O_DIRECTORY, Beneath::SameMount)
        .map_err(|e| format!("trash: {e}"))?;
    if sys::fstat(trash.as_raw_fd()).map_err(|e| format!("trash: {e}"))?.st_uid == 0 {
        // SAFETY: an open directory, an empty path.
        if unsafe { libc::fchownat(trash.as_raw_fd(), c"".as_ptr(), uid, gid, libc::AT_EMPTY_PATH) } != 0 {
            return Err(format!("chown trash: {}", std::io::Error::last_os_error()));
        }
    }
    // What is in it by the person, whose it is.
    for name in ["files", "info"] {
        match session::as_user(&trash, name, uid, gid, Act::Mkdir) {
            Ok(()) => rouge_peer::log!("{home}: trash/{name} was missing and is made again"),
            Err(e) if e.raw_os_error() == Some(libc::EEXIST) => {}
            Err(e) => return Err(format!("trash/{name}: {e}")),
        }
    }
    Ok(())
}

/// The second mounts of the file system mounted at `home`.
pub fn mounted_of(home: &str) -> Vec<String> {
    mounts::below_of_the_same_file_system(VOLUMES, home)
}
