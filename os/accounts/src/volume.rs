//! The `user` volume of a folder in its two layouts (task T783). Both are
//! opened here; neither is made or changed into the other.
//!
//! - The first: the volume is what `~/user` shows.
//! - The second, marked on the volume's top: the volume holds `files/`
//!   (what `~/user` shows) beside `trash/{files,info}`, and is mounted a
//!   second time at /run/rouge/volume/<uid>, so that a move to the Trash is
//!   one rename. No app is given that place: it is in no folder.
//!
//! The volume's top is root's (group the person, 0750): the person can put
//! nothing beside the two. A missing Trash never keeps anyone out.

use crate::mounts;
use crate::session::{self, Act};
use crate::steps::Res;
use crate::sys::{self, Beneath};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::PermissionsExt;

/// The extended attribute on the volume's top that says which layout it has.
/// Only root can read or write it. Absent: the first.
pub const MARK: &std::ffi::CStr = c"trusted.rouge.layout";
const SECOND: &[u8] = b"2";
/// Where the second mounts are, one a signed-in person, by user ID.
pub const VOLUMES: &str = "/run/rouge/volume";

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
            // Longer than any mark this version writes.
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
    eprintln!("{home}: the folder's layout mark is {mark}, which this version does not know");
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
        eprintln!("{home}: the second layout without a directory `files` on the volume's top: {e}");
        "this account cannot be opened: the folder that holds its files is missing from it (`files`); nothing was changed".to_string()
    })?;
    match person {
        Some((uid, _)) => {
            if let Err(e) = mount_second(volume, &point(uid)) {
                eprintln!("{home}: signed in without the Trash: {e}");
            }
        }
        None => eprintln!("{home}: signed in without the Trash: whose folder it is is not known"),
    }
    Ok(Some(files))
}

fn mount_second(volume: &OwnedFd, at: &str) -> Res<()> {
    if mounts::is_mounted(at) {
        return Ok(());
    }
    std::fs::create_dir_all(at).map_err(|e| format!("mkdir {at}: {e}"))?;
    // Anyone may pass; what is mounted below says who may enter it.
    std::fs::set_permissions(VOLUMES, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("chmod {VOLUMES}: {e}"))?;
    let tree = sys::clone_tree(volume.as_raw_fd())?;
    // Private before it is attached: a clone is a peer of the mount it is
    // of, and `files`, bound onto the volume there next, would be mounted
    // over this one too.
    sys::set_private(tree.as_raw_fd())?;
    sys::set_attr(tree.as_raw_fd(), sys::MOUNT_ATTR_NOSUID | sys::MOUNT_ATTR_NODEV, sys::MOUNT_ATTR_RDONLY)?;
    let onto = sys::open_dir(at)?;
    sys::attach_onto(tree.as_raw_fd(), onto.as_raw_fd())
}

/// A missing `trash`, `trash/files` or `trash/info` made again, through the
/// second mount, if there is one.
pub fn restore_trash(home: &str, person: Option<(u32, u32)>) {
    let Some((uid, gid)) = person else { return };
    let at = point(uid);
    if !mounts::is_mounted(&at) {
        return;
    }
    if let Err(e) = make_missing(home, &at, uid, gid) {
        eprintln!("{home}: the Trash could not be made whole: {e}");
    }
}

fn make_missing(home: &str, at: &str, uid: u32, gid: u32) -> Res<()> {
    let top = sys::open_dir(at)?;
    // `trash` itself by root: the top is root's, so nobody else can put
    // anything at that name. One left root's by a cut between the two steps
    // is given to the person the next time.
    // SAFETY: a valid name in an open directory.
    if unsafe { libc::mkdirat(top.as_raw_fd(), c"trash".as_ptr(), 0o700) } == 0 {
        eprintln!("{home}: trash was missing and is made again");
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
            Ok(()) => eprintln!("{home}: trash/{name} was missing and is made again"),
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
