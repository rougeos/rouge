// SPDX-License-Identifier: GPL-3.0-only
//! The kernel's calls. A mount is made without a path: from an open folder onto an open folder.
//! (os/accounts/src/sys.rs does it the same way.)

use std::ffi::CString;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::Path;

/// linux/mount.h
const MOUNT_ATTR_NOSUID: u64 = 0x2;
const MOUNT_ATTR_NODEV: u64 = 0x4;
const MOUNT_ATTR_NOEXEC: u64 = 0x8;
const MOUNT_ATTR_IDMAP: u64 = 0x0010_0000;
const OPEN_TREE_CLONE: libc::c_uint = 1;
const MOVE_MOUNT_F_EMPTY_PATH: libc::c_uint = 0x4;
const MOVE_MOUNT_T_EMPTY_PATH: libc::c_uint = 0x40;
/// The same number on x86-64 and on arm64.
const SYS_OPEN_TREE_ATTR: libc::c_long = 467;

#[repr(C)]
struct MountAttr {
    set: u64,
    clear: u64,
    propagation: u64,
    userns: u64,
}

fn text(s: &str) -> io::Result<CString> {
    CString::new(s).map_err(|_| io::ErrorKind::InvalidInput.into())
}

fn done(end: libc::c_long) -> io::Result<libc::c_long> {
    if end < 0 { Err(io::Error::last_os_error()) } else { Ok(end) }
}

/// A descriptor that a call has just given.
fn given(end: libc::c_long) -> io::Result<OwnedFd> {
    // SAFETY: it is new, and nothing else has it.
    done(end).map(|fd| unsafe { OwnedFd::from_raw_fd(fd as i32) })
}

/// A folder below another one: never over a link, and never out of it.
pub fn folder(of: BorrowedFd<'_>, path: &str, is_for_marks: bool) -> io::Result<OwnedFd> {
    let path = text(path)?;
    // SAFETY: a record of plain numbers, for which zeros are allowed.
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    how.flags = (libc::O_DIRECTORY | libc::O_CLOEXEC | libc::O_NOFOLLOW | if is_for_marks { libc::O_RDONLY } else { libc::O_PATH }) as u64;
    how.resolve = libc::RESOLVE_BENEATH | libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS;
    // SAFETY: the path ends with its zero, and the record has the length that is given.
    given(unsafe { libc::syscall(libc::SYS_openat2, of.as_raw_fd(), path.as_ptr(), &how, size_of_val(&how)) })
}

pub fn top(path: &Path) -> io::Result<OwnedFd> {
    use std::os::unix::fs::OpenOptionsExt;
    Ok(fs::OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(path)?.into())
}

/// The kernel's number of the mount in which something open is. (No file system is asked: one that
/// hangs does not matter.)
pub fn mount_of(fd: BorrowedFd<'_>) -> io::Result<u64> {
    // SAFETY: a record of plain numbers.
    let mut stat: libc::statx = unsafe { std::mem::zeroed() };
    // SAFETY: an empty path, and a record of the right kind.
    done(unsafe { libc::statx(fd.as_raw_fd(), c"".as_ptr(), libc::AT_EMPTY_PATH | libc::AT_STATX_DONT_SYNC, libc::STATX_MNT_ID, &mut stat) }.into())?;
    if stat.stx_mask & libc::STATX_MNT_ID == 0 { Err(io::ErrorKind::Unsupported.into()) } else { Ok(stat.stx_mnt_id) }
}

/// A second mount of the one that `fd` is the top of, in no folder yet: it goes with this
/// descriptor. No program can be started from it, whatever holds for the first one. What the
/// first one does not allow, such as writing, this one does not either. `owners`: whose the
/// files are in it (`owners` below). None: as the disk says, also if they were somebody's in
/// the first one.
pub fn second(fd: BorrowedFd<'_>, owners: Option<&OwnedFd>) -> io::Result<OwnedFd> {
    let how = MountAttr {
        set: MOUNT_ATTR_NOSUID | MOUNT_ATTR_NODEV | MOUNT_ATTR_NOEXEC | owners.map_or(0, |_| MOUNT_ATTR_IDMAP),
        clear: MOUNT_ATTR_IDMAP,
        propagation: libc::MS_PRIVATE,
        userns: owners.map_or(0, |o| o.as_raw_fd() as u64),
    };
    let flags = OPEN_TREE_CLONE | libc::O_CLOEXEC as libc::c_uint | libc::AT_EMPTY_PATH as libc::c_uint;
    // SAFETY: an empty path, and a record with its length.
    given(unsafe { libc::syscall(SYS_OPEN_TREE_ATTR, fd.as_raw_fd(), c"".as_ptr(), flags, &how, size_of_val(&how)) })
}

/// The same folder once more, open to read, as this user: FAT and exFAT let nobody but whose
/// the files are into it, and root has no right here to pass that by. (`syncfs` takes no
/// descriptor that only names a folder.)
pub fn folder_as(of: BorrowedFd<'_>, uid: u32) -> io::Result<OwnedFd> {
    // SAFETY: a number. It changes for which user files are opened, and nothing else.
    let before = unsafe { libc::setfsuid(uid) };
    let end = folder(of, ".", true);
    // SAFETY: as above.
    unsafe { libc::setfsuid(before as u32) };
    end
}

/// The file system of what is open writes out what it holds, and no other one.
pub fn write_out(fd: BorrowedFd<'_>) -> io::Result<()> {
    // SAFETY: a call about a descriptor that is open.
    done(unsafe { libc::syncfs(fd.as_raw_fd()) }.into()).map(drop)
}

/// Waits this long, or until the other end has said all that it has to say, or has gone.
pub fn is_over(call: BorrowedFd<'_>, milliseconds: i32) -> bool {
    let mut end = libc::pollfd { fd: call.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    loop {
        // SAFETY: one record.
        match unsafe { libc::poll(&mut end, 1, milliseconds) } {
            // Something came between: the wait begins again.
            -1 if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted => {}
            end => return end != 0,
        }
    }
}

/// Puts it into a folder.
pub fn put(mount: BorrowedFd<'_>, folder: BorrowedFd<'_>) -> io::Result<()> {
    let flags = MOVE_MOUNT_F_EMPTY_PATH | MOVE_MOUNT_T_EMPTY_PATH;
    // SAFETY: two empty paths.
    done(unsafe { libc::syscall(libc::SYS_move_mount, mount.as_raw_fd(), c"".as_ptr(), folder.as_raw_fd(), c"".as_ptr(), flags) }).map(drop)
}

/// "What is this one's on the disk is that one's in the mount", for one user and one group,
/// and for nobody else. The kernel wants it as a user namespace, which a process has to be in:
/// this one waits for its end, and runs nothing.
pub fn owners(uid: (u32, u32), gid: (u32, u32)) -> io::Result<OwnedFd> {
    let (mut here, there) = UnixStream::pair()?;
    // SAFETY: the child calls nothing but the kernel, and never comes back from here.
    let child = done(unsafe { libc::fork() }.into())? as libc::pid_t;
    if child == 0 {
        // SAFETY: as above. The read ends with the other process, if nothing else ends it.
        unsafe {
            libc::close(here.as_raw_fd());
            if libc::unshare(libc::CLONE_NEWUSER) == 0 {
                let mut byte = 0u8;
                libc::write(there.as_raw_fd(), (&raw const byte).cast(), 1);
                libc::read(there.as_raw_fd(), (&raw mut byte).cast(), 1);
            }
            libc::_exit(0)
        }
    }
    drop(there);
    let of = Path::new("/proc").join(child.to_string());
    // Each in one writing, as the kernel wants it.
    let write = |file: &str, (on_disk, in_view): (u32, u32)| {
        let line = format!("{on_disk} {in_view} 1\n");
        File::options().write(true).open(of.join(file)).and_then(|mut f| f.write_all(line.as_bytes()))
    };
    // It is in its own once it says something. If it ended instead, this is an error.
    let made = here.read_exact(&mut [0]).and_then(|()| write("uid_map", uid)).and_then(|()| write("gid_map", gid)).and_then(|()| File::open(of.join("ns/user")));
    drop(here);
    // SAFETY: a child of this process, and nothing else waits for it.
    unsafe { libc::waitpid(child, std::ptr::null_mut(), 0) };
    made.map(OwnedFd::from)
}

/// A new folder. An error if there is one, or anything else with that name.
pub fn make(of: BorrowedFd<'_>, name: &str, mode: libc::mode_t) -> io::Result<()> {
    let name = text(name)?;
    // SAFETY: the name ends with its zero.
    done(unsafe { libc::mkdirat(of.as_raw_fd(), name.as_ptr(), mode) }.into()).map(drop)
}

/// Takes an empty folder away. The kernel refuses one that is not, and one with a mount in it.
pub fn remove(of: BorrowedFd<'_>, name: &str) -> io::Result<()> {
    let name = text(name)?;
    // SAFETY: the name ends with its zero.
    done(unsafe { libc::unlinkat(of.as_raw_fd(), name.as_ptr(), libc::AT_REMOVEDIR) }.into()).map(drop)
}

/// Root's, and this person may look into it and go through it, as root's group may, in which
/// nobody is. Nobody else may, and nobody may change anything in it. As udisks does it: a folder
/// with the mode 0750, and this one person added.
pub fn let_in(folder: BorrowedFd<'_>, uid: u32) -> io::Result<()> {
    const ALL: u16 = 7;
    const LOOK: u16 = 5;
    const NOBODY: u32 = u32::MAX;
    // linux/posix_acl_xattr.h: a version, then what, may do what, who.
    let mut list = 2u32.to_le_bytes().to_vec();
    for (what, may, who) in [(0x01u16, ALL, NOBODY), (0x02, LOOK, uid), (0x04, LOOK, NOBODY), (0x10, LOOK, NOBODY), (0x20, 0, NOBODY)] {
        list.extend(what.to_le_bytes());
        list.extend(may.to_le_bytes());
        list.extend(who.to_le_bytes());
    }
    // SAFETY: a name with its zero, and a list with its length.
    done(unsafe { libc::fsetxattr(folder.as_raw_fd(), c"system.posix_acl_access".as_ptr(), list.as_ptr().cast(), list.len(), 0) }.into()).map(drop)
}

/// Whether somebody is at the other end still. One that has only said all that it has to say is.
pub fn is_there(call: BorrowedFd<'_>) -> bool {
    let mut ends = libc::pollfd { fd: call.as_raw_fd(), events: 0, revents: 0 };
    // SAFETY: one record, and it does not wait.
    unsafe { libc::poll(&mut ends, 1, 0) == 0 }
}

/// Until it is closed, whoever else wants it waits.
pub fn lock(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = File::options().write(true).create(true).truncate(false).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(path)?;
    // SAFETY: a call about a descriptor that is open.
    done(unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) }.into())?;
    Ok(file)
}

/// Takes the mount at this path away. With the last one of a volume, the kernel writes out
/// first, for as long as that takes. `is_at_once`: also if something holds it. It is off the
/// list then, and goes when nothing holds it any more.
pub fn take_away(path: &str, is_at_once: bool) -> io::Result<()> {
    let path = text(path)?;
    let flags = libc::UMOUNT_NOFOLLOW | if is_at_once { libc::MNT_DETACH } else { 0 };
    // SAFETY: the path ends with its zero.
    done(unsafe { libc::umount2(path.as_ptr(), flags) }.into()).map(drop)
}
