//! The `home` subvolume of a folder (spec 26 section 2, D577), which is what
//! the person is given of it, mounted once at /home/<user>: the plain folders
//! `files` and `trash/{files,info}` beside the subvolumes `apps` and `config`.
//! One mount and `files` and `trash` in one subvolume make a move to the Trash
//! one rename.
//!
//! The top and `trash` are root's (group the person, 0750) and carry the
//! immutable attribute: nothing is added, renamed or removed in either, by root
//! neither, without that being taken away first. The mark on the top says which
//! layout a folder has; only root can read or write it.
//!
//! The inside of a folder is its owner's to change offline: everything is
//! reached by descriptor, with no link followed. A missing `trash`,
//! `trash/files` or `trash/info` is made again; a Trash that cannot be made
//! whole never keeps anyone out.

use crate::record::{UID_MAX, UID_MIN};
use crate::steps::Res;
use crate::sys::{self, Beneath};
use std::ffi::CStr;
use std::os::fd::{AsRawFd, OwnedFd};

/// The extended attribute on the top that says which layout the folder has.
pub const MARK: &CStr = c"trusted.rouge.layout";
pub const LAYOUT: &[u8] = b"3";

/// Why an account of an earlier layout is not opened.
pub const OLD: &str = "this account was made by an earlier version of the system and cannot be opened by this one; nothing in it was changed";
/// A record that says this layout, over a folder that says none.
const UNMARKED: &str = "this account cannot be opened: its folder does not say which layout it has";
/// Why an account of a later layout is not opened.
pub const NEWER: &str = "this account was used with a newer version of the system; update the system, then sign in again";

// The flags of an inode (chattr), the same numbers on every architecture we
// have.
const FS_IOC_GETFLAGS: libc::c_ulong = 0x8008_6601;
const FS_IOC_SETFLAGS: libc::c_ulong = 0x4008_6602;
const FS_IMMUTABLE_FL: u32 = 0x10;
const FS_APPEND_FL: u32 = 0x20;

/// The directory `name` in `dir`, opened for reading: a link, a pipe or a file
/// is refused at once.
fn child(dir: &OwnedFd, name: &str) -> std::io::Result<OwnedFd> {
    sys::open_beneath(dir.as_raw_fd(), name, libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NONBLOCK, Beneath::SameMount)
}

fn flags(of: &OwnedFd) -> Res<u32> {
    let mut f = 0u32;
    // SAFETY: an open descriptor and an int for the kernel to fill.
    if unsafe { libc::ioctl(of.as_raw_fd(), FS_IOC_GETFLAGS as _, &mut f as *mut u32) } != 0 {
        return Err(format!("reading the attributes: {}", std::io::Error::last_os_error()));
    }
    Ok(f)
}

/// The immutable attribute set or taken away; taken away together with the
/// append-only one, which would stop the same changes.
fn set_immutable(of: &OwnedFd, on: bool) -> Res<()> {
    let was = flags(of)?;
    let now = if on { was | FS_IMMUTABLE_FL } else { was & !(FS_IMMUTABLE_FL | FS_APPEND_FL) };
    // SAFETY: an open descriptor and an int for the kernel to read.
    if now != was && unsafe { libc::ioctl(of.as_raw_fd(), FS_IOC_SETFLAGS as _, &now as *const u32) } != 0 {
        return Err(format!("setting the immutable attribute: {}", std::io::Error::last_os_error()));
    }
    Ok(())
}

fn own(dir: &OwnedFd, uid: u32, gid: u32, mode: u32) -> Res<()> {
    // SAFETY: an open directory.
    if unsafe { libc::fchown(dir.as_raw_fd(), uid, gid) != 0 || libc::fchmod(dir.as_raw_fd(), mode as libc::mode_t) != 0 } {
        return Err(format!("owner and mode: {}", std::io::Error::last_os_error()));
    }
    Ok(())
}

/// The directory `name` in `dir`, made if it is not there, `dir`'s immutable
/// attribute taken away for that. True: it was made.
fn there(dir: &OwnedFd, name: &str) -> Res<(OwnedFd, bool)> {
    match child(dir, name) {
        Ok(d) => return Ok((d, false)),
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {}
        Err(e) => return Err(format!("{name}: {e}")),
    }
    set_immutable(dir, false)?;
    let n = std::ffi::CString::new(name).map_err(|_| format!("{name:?}: NUL in a name"))?;
    // SAFETY: a valid name in an open directory.
    if unsafe { libc::mkdirat(dir.as_raw_fd(), n.as_ptr(), 0o700) } != 0 {
        return Err(format!("mkdir {name}: {}", std::io::Error::last_os_error()));
    }
    Ok((child(dir, name).map_err(|e| format!("{name}: {e}"))?, true))
}

/// `trash`, `trash/files` and `trash/info` as they are to be. Nobody but root
/// can write in the top or in `trash`, so nothing gets between the steps; what
/// a cut left root's is set right the next time. Leaves `trash` without the
/// immutable attribute where it changed something: the caller puts it back.
fn make_trash(top: &OwnedFd, home: &str, uid: u32, gid: u32) -> Res<()> {
    let (trash, made) = there(top, "trash")?;
    if made {
        rouge_peer::log!("{home}: trash was missing and is made again");
    }
    let st = sys::fstat(trash.as_raw_fd()).map_err(|e| format!("trash: {e}"))?;
    if (st.st_uid, st.st_gid, st.st_mode & 0o7777) != (0, gid, 0o750) {
        set_immutable(&trash, false)?;
        own(&trash, 0, gid, 0o750)?;
    }
    for name in ["files", "info"] {
        let (dir, made) = there(&trash, name)?;
        if made {
            rouge_peer::log!("{home}: trash/{name} was missing and is made again");
        }
        if sys::fstat(dir.as_raw_fd()).map_err(|e| format!("trash/{name}: {e}"))?.st_uid == 0 {
            own(&dir, uid, gid, 0o700)?;
        }
    }
    Ok(())
}

/// Whether the top's mark is this layout's. The record has said that it is, so
/// anything else is said in the journal, and refused.
pub fn check_mark(top: &OwnedFd, home: &str) -> Res<()> {
    let mut v = [0u8; 16];
    // SAFETY: an open descriptor, a valid name, a buffer of the size given.
    let n = unsafe { libc::fgetxattr(top.as_raw_fd(), MARK.as_ptr(), v.as_mut_ptr().cast(), v.len()) };
    let (mark, why) = if n >= 0 {
        let v = &v[..n as usize];
        if v == LAYOUT {
            return Ok(());
        }
        (format!("{:?}", String::from_utf8_lossy(v)), NEWER)
    } else {
        let e = std::io::Error::last_os_error();
        match e.raw_os_error() {
            Some(libc::ENODATA) => ("none".to_string(), UNMARKED),
            // Longer than any mark this version knows.
            Some(libc::ERANGE) => ("longer than 16 bytes".to_string(), NEWER),
            _ => return Err(format!("{home}: the folder's layout: {e}")),
        }
    };
    rouge_peer::log!("{home}: the account's record says layout 3 and the folder's mark is {mark}; it is not opened");
    Err(why.to_string())
}

/// A folder checked and made whole through `top`, its open top, mounted at
/// `home` or about to be (the module's head): the mark, the folders, the top's
/// owner and mode, the Trash, and the immutable attribute on the top and on
/// `trash`. Every step is repeatable. A missing `files`, `apps` or `config` is
/// refused by name: an empty one would hide that what was in it is gone. The
/// person may have mounted something on one of the three since signing in, so
/// they are only looked at, mounted on or not. `person`: the user and group ID
/// of the folder's record, without which owners and the Trash are left as they
/// are.
pub fn ensure(top: &OwnedFd, home: &str, person: Option<(u32, u32)>) -> Res<()> {
    check_mark(top, home)?;
    for name in ["apps", "config", "files"] {
        if let Err(e) = sys::open_beneath(top.as_raw_fd(), name, libc::O_PATH | libc::O_DIRECTORY, Beneath::AnyMount) {
            rouge_peer::log!("{home}: no directory `{name}` in the folder's top: {e}");
            return Err(format!("this account cannot be opened: a folder is missing from it (`{name}`); nothing was changed"));
        }
    }
    match person {
        Some((uid, gid)) => {
            let st = sys::fstat(top.as_raw_fd()).map_err(|e| format!("{home}: {e}"))?;
            if (st.st_uid, st.st_gid, st.st_mode & 0o7777) != (0, gid, 0o750) {
                set_immutable(top, false)
                    .and_then(|_| own(top, 0, gid, 0o750))
                    .map_err(|e| format!("{home}: {e}"))?;
            }
            if let Err(e) = make_trash(top, home, uid, gid) {
                rouge_peer::log!("{home}: signed in with a Trash that is not whole: {e}");
            }
        }
        None => rouge_peer::log!("{home}: the Trash is not looked at: whose folder it is is not known"),
    }
    lock(top).map_err(|e| format!("{home}: {e}"))
}

/// `ensure` for a folder that is mounted at `home`.
pub fn ensure_mounted(home: &str, person: Option<(u32, u32)>) -> Res<()> {
    ensure(&sys::open_dir_read(home)?, home, person)
}

/// The person's ID as the folder mounted at `home` says it, for when there is
/// no record: the group of its top, which is root's to change. The group has
/// the same number as the user in every account we make. Not the owner of
/// anything inside, which the person can change or mount over.
pub fn person_of(home: &str) -> Res<u32> {
    let top = sys::open_dir_read(home)?;
    let gid = sys::fstat(top.as_raw_fd()).map_err(|e| format!("{home}: {e}"))?.st_gid;
    if !(UID_MIN..=UID_MAX).contains(&gid) {
        return Err(format!("{home}: its group {gid} is no account's ID"));
    }
    Ok(gid)
}

/// The immutable attribute on the top, and then on `trash` where it is a
/// directory. A Trash that cannot be locked keeps nobody out.
pub fn lock(top: &OwnedFd) -> Res<()> {
    set_immutable(top, true)?;
    if let Ok(trash) = child(top, "trash") {
        if let Err(e) = set_immutable(&trash, true) {
            rouge_peer::log!("trash is not locked: {e}");
        }
    }
    Ok(())
}

/// Whether the top of the folder mounted at `home`, and its `trash`, carry the
/// immutable attribute.
pub fn locked(home: &str) -> bool {
    let is = |fd: &OwnedFd| flags(fd).is_ok_and(|f| f & FS_IMMUTABLE_FL != 0);
    sys::open_dir_read(home).is_ok_and(|top| is(&top) && child(&top, "trash").map_or(true, |t| is(&t)))
}

/// The mark on the top of a new folder, whose contents are made, and then the
/// lock.
pub fn seal(top: &OwnedFd) -> Res<()> {
    // SAFETY: an open descriptor, a valid name, a value of the length given.
    if unsafe { libc::fsetxattr(top.as_raw_fd(), MARK.as_ptr(), LAYOUT.as_ptr().cast(), LAYOUT.len(), 0) } != 0 {
        return Err(format!("the layout's mark: {}", std::io::Error::last_os_error()));
    }
    lock(top)
}
