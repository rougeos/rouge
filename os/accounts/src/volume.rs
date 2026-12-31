//! The `user` volume of a folder in its two layouts (task T783, D415). Both
//! are opened here. A new folder is made in the second (`finish_layout`), and
//! one of the first is moved to it at a sign-in (`move_old`).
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
use std::ffi::{CStr, CString, OsStr, OsString};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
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

/// Where a folder of the first layout is made again in the second, below the
/// volume's btrfs top: in `rouge`, which is root's alone.
const WORK: &str = "rouge/move";
/// The inode number of a subvolume's own top directory.
const SUBVOLUME_INO: u64 = 256;
/// The most subvolumes one inside another that are carried over: far beyond
/// use, and well within the stack.
const DEEPEST: u32 = 64;

/// What a new or moved volume gets beside `files`, which must be there: the
/// Trash, the top's owner and mode, and last the mark.
pub fn finish_layout(volume: &OwnedFd, uid: u32, gid: u32) -> Res<()> {
    let trash = make_dir(volume, c"trash", uid, gid)?;
    make_dir(&trash, c"files", uid, gid)?;
    make_dir(&trash, c"info", uid, gid)?;
    own(volume, 0, gid, 0o750)?;
    set_xattr(volume, MARK, SECOND).map_err(|e| format!("the layout's mark: {e}"))
}

/// A folder of the first layout made into one of the second, its btrfs top
/// mounted at `top` and nothing of the person's running on it (a sign-in,
/// before anything of the folder is bound). The volume is snapshotted, the
/// snapshot is arranged, and the two are exchanged: until that one step the
/// account is untouched, after it the move is done. Nothing is copied and no
/// tree is walked, so the time does not grow with what the person has. A
/// move that fails leaves the folder as it was, for the next sign-in. `step`
/// is the test hook, after each step.
pub fn move_old(top: &str, user: &str, uid: u32, gid: u32, step: &dyn Fn(u32) -> Res<()>) {
    let started = Instant::now();
    let moved = try_move(top, uid, gid, step);
    // The copy that a failed or cut move leaves, or the old volume that was
    // exchanged for it.
    if let Err(e) = remove_work(top) {
        rouge_peer::log!("{user}: what a move of the folder's layout left is not removed: {e}");
    }
    match moved {
        Ok(false) => {}
        Ok(true) => rouge_peer::log!("{user}: the folder has its Trash now ({} ms)", started.elapsed().as_millis()),
        Err(e) => rouge_peer::log!("{user}: signed in the old way, without a Trash, and tried again at the next sign-in: {e}"),
    }
}

/// The copy removed, with every subvolume in it.
fn remove_work(top: &str) -> Res<()> {
    let root = sys::open_dir_read(top)?;
    if sys::stat_at(root.as_raw_fd(), &format!("{WORK}/user")).is_err() {
        return Ok(());
    }
    remove_subvolume(&dir_beneath(&root, WORK)?, b"user")
}

/// The subvolume `name` in `dir` destroyed, those in it first. `btrfs
/// subvolume delete --recursive` cannot take one out of a read-only one.
fn remove_subvolume(dir: &OwnedFd, name: &[u8]) -> Res<()> {
    let it = sys::open_beneath(dir.as_raw_fd(), name, libc::O_RDONLY | libc::O_DIRECTORY, Beneath::SameMount)
        .map_err(|e| format!("a subvolume: {e}"))?;
    let nested = subvolumes_in(&it)?;
    if !nested.is_empty() && is_read_only(&it)? {
        set_read_only(&it, false)?;
    }
    for path in &nested {
        let (from, name) = parent(&it, path)?;
        remove_subvolume(&from, name.as_bytes())?;
    }
    drop(it);
    // struct btrfs_ioctl_vol_args: fd, name.
    let mut a = vec![0u8; 4096];
    a.get_mut(8..8 + name.len()).ok_or("a name too long")?.copy_from_slice(name);
    ioctl(dir, BTRFS_IOC_SNAP_DESTROY, a.as_mut_ptr()).map_err(|e| format!("destroying a subvolume: {e}"))
}

/// Whether it was moved.
fn try_move(top: &str, uid: u32, gid: u32, step: &dyn Fn(u32) -> Res<()>) -> Res<bool> {
    let root = sys::open_dir_read(top)?;
    let home = dir_beneath(&root, "home")?;
    let old = dir_beneath(&home, "user")?;
    let was = stat(&old)?;
    // Only a subvolume can be snapshotted and exchanged, and `layout` makes
    // one; a mark is a folder moved already, or one `shown` refuses.
    if was.st_ino != SUBVOLUME_INO || xattr(&old, MARK)?.is_some() {
        return Ok(false);
    }
    // A copy that a cut left, of the account as it was then.
    remove_work(top)?;
    let rouge = dir_beneath(&root, "rouge")?;
    // SAFETY: a valid name in an open directory.
    if unsafe { libc::mkdirat(rouge.as_raw_fd(), c"move".as_ptr(), 0o700) } != 0 {
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() != Some(libc::EEXIST) {
            return Err(format!("mkdir {WORK}: {e}"));
        }
    }
    let work = dir_beneath(&root, WORK)?;
    snapshot(&old, &work, b"user", false)?;
    step(1)?;
    let new = dir_beneath(&work, "user")?;

    // A snapshot has an empty stand-in where the original has a subvolume of
    // the person's. It cannot be renamed, so it goes first.
    let nested = subvolumes_in(&old)?;
    for path in &nested {
        remove_stand_in(&old, &new, path)?;
    }
    // Everything into one new folder, by a name that nothing there has, and
    // that folder then to `files`: the person may have a `files` of their own.
    let entries = names(&new)?;
    let aside = (0..).map(|n| format!(".rouge-move-{n}")).find(|a| !entries.iter().any(|e| e == a.as_str())).unwrap_or_default();
    let aside = CString::new(aside).map_err(|e| e.to_string())?;
    let files = make_dir(&new, &aside, uid, gid)?;
    for name in &entries {
        let name = CString::new(name.as_bytes()).map_err(|e| e.to_string())?;
        rename(&new, &name, &files, &name, libc::RENAME_NOREPLACE).map_err(|e| format!("moving an entry: {e}"))?;
    }
    rename(&new, &aside, &new, c"files", libc::RENAME_NOREPLACE).map_err(|e| format!("files: {e}"))?;
    step(2)?;

    for path in &nested {
        copy_subvolume(&old, &files, path, 1)?;
    }
    step(3)?;

    // `files` takes over what the top had: it is what `~/user` shows.
    for name in xattr_names(&new)? {
        if let Some(value) = xattr(&new, &name)? {
            set_xattr(&files, &name, &value).map_err(|e| format!("an attribute of the folder: {e}"))?;
        }
        // Off the top: an access list there would say who reaches the Trash.
        // SAFETY: an open directory and a valid name.
        if unsafe { libc::fremovexattr(new.as_raw_fd(), name.as_ptr()) } != 0 {
            return Err(format!("an attribute of the folder: {}", std::io::Error::last_os_error()));
        }
    }
    own(&files, was.st_uid, was.st_gid, was.st_mode & 0o7777)?;
    finish_layout(&new, uid, gid)?;
    set_times(&files, &was)?;
    sys::syncfs(new.as_raw_fd()).map_err(|e| format!("syncfs: {e}"))?;
    step(4)?;
    rename(&work, c"user", &home, c"user", libc::RENAME_EXCHANGE).map_err(|e| format!("exchanging the two: {e}"))?;
    sys::syncfs(home.as_raw_fd()).map_err(|e| format!("syncfs: {e}"))?;
    step(5)?;
    Ok(true)
}

fn dir_beneath(dir: &OwnedFd, path: impl AsRef<[u8]>) -> Res<OwnedFd> {
    let path = path.as_ref();
    sys::open_beneath(dir.as_raw_fd(), path, libc::O_RDONLY | libc::O_DIRECTORY, Beneath::SameMount)
        .map_err(|e| format!("{:?}: {e}", OsStr::from_bytes(path)))
}

fn stat(fd: &OwnedFd) -> Res<libc::stat> {
    sys::fstat(fd.as_raw_fd()).map_err(|e| format!("stat: {e}"))
}

fn own(dir: &OwnedFd, uid: u32, gid: u32, mode: u32) -> Res<()> {
    // SAFETY: an open directory.
    if unsafe { libc::fchown(dir.as_raw_fd(), uid, gid) != 0 || libc::fchmod(dir.as_raw_fd(), mode as libc::mode_t) != 0 } {
        return Err(format!("owner and mode: {}", std::io::Error::last_os_error()));
    }
    Ok(())
}

/// A new directory `name` in `dir`, the person's alone.
fn make_dir(dir: &OwnedFd, name: &CStr, uid: u32, gid: u32) -> Res<OwnedFd> {
    // SAFETY: a valid name in an open directory.
    if unsafe { libc::mkdirat(dir.as_raw_fd(), name.as_ptr(), 0o700) } != 0 {
        return Err(format!("mkdir {name:?}: {}", std::io::Error::last_os_error()));
    }
    let made = dir_beneath(dir, name.to_bytes())?;
    own(&made, uid, gid, 0o700)?;
    Ok(made)
}

fn set_times(dir: &OwnedFd, from: &libc::stat) -> Res<()> {
    let t = [
        libc::timespec { tv_sec: from.st_atime, tv_nsec: from.st_atime_nsec as _ },
        libc::timespec { tv_sec: from.st_mtime, tv_nsec: from.st_mtime_nsec as _ },
    ];
    // SAFETY: an open directory and two times.
    if unsafe { libc::futimens(dir.as_raw_fd(), t.as_ptr()) } != 0 {
        return Err(format!("the dates of a folder: {}", std::io::Error::last_os_error()));
    }
    Ok(())
}

fn rename(from: &OwnedFd, name: &CStr, to: &OwnedFd, as_name: &CStr, flags: libc::c_uint) -> std::io::Result<()> {
    // SAFETY: valid names in open directories.
    match unsafe { libc::renameat2(from.as_raw_fd(), name.as_ptr(), to.as_raw_fd(), as_name.as_ptr(), flags) } {
        0 => Ok(()),
        _ => Err(std::io::Error::last_os_error()),
    }
}

/// The names in `dir`, all read before any is changed.
fn names(dir: &OwnedFd) -> Res<Vec<OsString>> {
    std::fs::read_dir(format!("/proc/self/fd/{}", dir.as_raw_fd()))
        .and_then(|all| all.map(|e| e.map(|e| e.file_name())).collect())
        .map_err(|e| format!("reading the folder: {e}"))
}

fn xattr_names(fd: &OwnedFd) -> Res<Vec<CString>> {
    let mut list = vec![0u8; 64 << 10];
    // SAFETY: an open descriptor and a buffer of the size given.
    let n = unsafe { libc::flistxattr(fd.as_raw_fd(), list.as_mut_ptr().cast(), list.len()) };
    if n < 0 {
        return Err(format!("the folder's attributes: {}", std::io::Error::last_os_error()));
    }
    Ok(list[..n as usize].split(|b| *b == 0).filter_map(|n| CString::new(n).ok()).filter(|n| !n.is_empty()).collect())
}

fn xattr(fd: &OwnedFd, name: &CStr) -> Res<Option<Vec<u8>>> {
    let mut value = vec![0u8; 64 << 10];
    // SAFETY: an open descriptor, a valid name, a buffer of the size given.
    let n = unsafe { libc::fgetxattr(fd.as_raw_fd(), name.as_ptr(), value.as_mut_ptr().cast(), value.len()) };
    if n < 0 {
        let e = std::io::Error::last_os_error();
        return if e.raw_os_error() == Some(libc::ENODATA) { Ok(None) } else { Err(format!("an attribute of the folder: {e}")) };
    }
    value.truncate(n as usize);
    Ok(Some(value))
}

fn set_xattr(fd: &OwnedFd, name: &CStr, value: &[u8]) -> std::io::Result<()> {
    // SAFETY: an open descriptor, a valid name, a value of the length given.
    match unsafe { libc::fsetxattr(fd.as_raw_fd(), name.as_ptr(), value.as_ptr().cast(), value.len(), 0) } {
        0 => Ok(()),
        _ => Err(std::io::Error::last_os_error()),
    }
}

// btrfs's requests, the same numbers on every architecture we have.
const BTRFS_IOC_SNAP_DESTROY: libc::c_ulong = 0x5000_940f;
const BTRFS_IOC_SNAP_CREATE_V2: libc::c_ulong = 0x5000_9417;
const BTRFS_IOC_TREE_SEARCH: libc::c_ulong = 0xd000_9411;
const BTRFS_IOC_INO_LOOKUP: libc::c_ulong = 0xd000_9412;
const BTRFS_IOC_SUBVOL_GETFLAGS: libc::c_ulong = 0x8008_9419;
const BTRFS_IOC_SUBVOL_SETFLAGS: libc::c_ulong = 0x4008_941a;
const BTRFS_SUBVOL_RDONLY: u64 = 2;
const BTRFS_ROOT_REF_KEY: u32 = 156;

fn ioctl(fd: &OwnedFd, request: libc::c_ulong, arg: *mut u8) -> std::io::Result<()> {
    // SAFETY: each caller passes a buffer of the size its request names.
    match unsafe { libc::ioctl(fd.as_raw_fd(), request as _, arg) } {
        r if r < 0 => Err(std::io::Error::last_os_error()),
        _ => Ok(()),
    }
}

/// A snapshot of the subvolume `of`, named `name` in `dir`.
fn snapshot(of: &OwnedFd, dir: &OwnedFd, name: &[u8], read_only: bool) -> Res<()> {
    // struct btrfs_ioctl_vol_args_v2: fd, transid, flags, 4 unused, name.
    let mut a = vec![0u8; 4096];
    a[..8].copy_from_slice(&i64::from(of.as_raw_fd()).to_ne_bytes());
    a[16..24].copy_from_slice(&(if read_only { BTRFS_SUBVOL_RDONLY } else { 0 }).to_ne_bytes());
    a.get_mut(56..56 + name.len()).ok_or("a name too long")?.copy_from_slice(name);
    ioctl(dir, BTRFS_IOC_SNAP_CREATE_V2, a.as_mut_ptr()).map_err(|e| format!("a snapshot: {e}"))
}

fn is_read_only(subvolume: &OwnedFd) -> Res<bool> {
    let mut flags = 0u64;
    ioctl(subvolume, BTRFS_IOC_SUBVOL_GETFLAGS, (&mut flags as *mut u64).cast()).map_err(|e| format!("a subvolume's flags: {e}"))?;
    Ok(flags & BTRFS_SUBVOL_RDONLY != 0)
}

fn set_read_only(subvolume: &OwnedFd, read_only: bool) -> Res<()> {
    let mut flags = if read_only { BTRFS_SUBVOL_RDONLY } else { 0 };
    ioctl(subvolume, BTRFS_IOC_SUBVOL_SETFLAGS, (&mut flags as *mut u64).cast()).map_err(|e| format!("a subvolume read-only or not: {e}"))
}

/// The number of the subvolume that `dir` is in (`of` 0, `ino` 256), or the
/// path within subvolume `of` of the directory `ino`, ending in `/`.
fn lookup(dir: &OwnedFd, of: u64, ino: u64) -> Res<(u64, Vec<u8>)> {
    // struct btrfs_ioctl_ino_lookup_args: treeid, objectid, name.
    let mut a = vec![0u8; 4096];
    a[..8].copy_from_slice(&of.to_ne_bytes());
    a[8..16].copy_from_slice(&ino.to_ne_bytes());
    ioctl(dir, BTRFS_IOC_INO_LOOKUP, a.as_mut_ptr()).map_err(|e| format!("a subvolume: {e}"))?;
    let id = u64::from_ne_bytes(std::array::from_fn(|i| a[i]));
    Ok((id, a[16..].iter().copied().take_while(|b| *b != 0).collect()))
}

/// The paths, within the subvolume `of`, of the subvolumes directly in it:
/// read from btrfs's own references, so that no tree is walked and a name may
/// hold any byte.
fn subvolumes_in(of: &OwnedFd) -> Res<Vec<Vec<u8>>> {
    let id = lookup(of, 0, SUBVOLUME_INO)?.0;
    let mut out = Vec::new();
    let mut from = 0u64;
    loop {
        // struct btrfs_ioctl_search_args: a key of 104 bytes, then the items.
        let mut a = vec![0u8; 4096];
        // The tree of roots (1); ROOT_REF items of `id`, from child `from`.
        for (at, v) in [(0, 1), (8, id), (16, id), (24, from), (32, u64::MAX), (48, u64::MAX)] {
            a[at..at + 8].copy_from_slice(&v.to_ne_bytes());
        }
        a[56..60].copy_from_slice(&BTRFS_ROOT_REF_KEY.to_ne_bytes());
        a[60..64].copy_from_slice(&BTRFS_ROOT_REF_KEY.to_ne_bytes());
        a[64..68].copy_from_slice(&u32::MAX.to_ne_bytes());
        ioctl(of, BTRFS_IOC_TREE_SEARCH, a.as_mut_ptr()).map_err(|e| format!("the folder's subvolumes: {e}"))?;
        let found = u32::from_ne_bytes(std::array::from_fn(|i| a[64 + i]));
        if found == 0 {
            return Ok(out);
        }
        let mut at = 104;
        for _ in 0..found {
            // The header: transid, objectid, offset, type, length.
            let word = |i: usize| u64::from_ne_bytes(std::array::from_fn(|n| a[at + i + n]));
            let half = |i: usize| u32::from_ne_bytes(std::array::from_fn(|n| a[at + i + n]));
            let (child, kind, len) = (word(16), half(24), half(28) as usize);
            // btrfs_root_ref, little-endian: dirid, sequence, name_len, name.
            let item = a.get(at + 32..at + 32 + len).ok_or("the folder's subvolumes: a short answer")?;
            at += 32 + len;
            from = child + 1;
            if kind != BTRFS_ROOT_REF_KEY || item.len() < 18 {
                continue;
            }
            let dirid = u64::from_le_bytes(std::array::from_fn(|i| item[i]));
            let n = usize::from(u16::from_le_bytes([item[16], item[17]]));
            let name = item.get(18..18 + n).ok_or("the folder's subvolumes: a short name")?;
            let mut path = lookup(of, id, dirid)?.1;
            path.extend_from_slice(name);
            out.push(path);
        }
    }
}

/// The directory of `path` below `top`, and the last name in it.
fn parent(top: &OwnedFd, path: &[u8]) -> Res<(OwnedFd, CString)> {
    let (dir, name) = match path.iter().rposition(|b| *b == b'/') {
        Some(i) => (&path[..i], &path[i + 1..]),
        None => (&b"."[..], path),
    };
    Ok((dir_beneath(top, dir)?, CString::new(name).map_err(|e| e.to_string())?))
}

/// The empty directory that the snapshot `copy` has where `original` has a
/// subvolume at `path`, taken away, the dates of its folder kept.
fn remove_stand_in(original: &OwnedFd, copy: &OwnedFd, path: &[u8]) -> Res<()> {
    let (from, _) = parent(original, path)?;
    let (into, name) = parent(copy, path)?;
    // SAFETY: a valid name in an open directory.
    if unsafe { libc::unlinkat(into.as_raw_fd(), name.as_ptr(), libc::AT_REMOVEDIR) } != 0 {
        return Err(format!("a subvolume's stand-in: {}", std::io::Error::last_os_error()));
    }
    set_times(&into, &stat(&from)?)
}

/// The subvolume at `path` of `original` snapshotted to the same place in
/// `copy`, those in it likewise, read-only if it is.
fn copy_subvolume(original: &OwnedFd, copy: &OwnedFd, path: &[u8], depth: u32) -> Res<()> {
    if depth > DEEPEST {
        return Err(format!("more than {DEEPEST} subvolumes one inside another"));
    }
    let (from, name) = parent(original, path)?;
    let (into, _) = parent(copy, path)?;
    let of = sys::open_beneath(from.as_raw_fd(), name.as_bytes(), libc::O_RDONLY | libc::O_DIRECTORY, Beneath::SameMount)
        .map_err(|e| format!("a subvolume: {e}"))?;
    let read_only = is_read_only(&of)?;
    let nested = subvolumes_in(&of)?;
    // Nothing can be put into a read-only one: made writable, then closed.
    snapshot(&of, &into, name.as_bytes(), read_only && nested.is_empty())?;
    if !nested.is_empty() {
        let made = dir_beneath(&into, name.as_bytes())?;
        for path in &nested {
            remove_stand_in(&of, &made, path)?;
            copy_subvolume(&of, &made, path, depth + 1)?;
        }
        if read_only {
            set_read_only(&made, true)?;
        }
    }
    set_times(&into, &stat(&from)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const UID: u32 = 4711;

    fn sh(script: &str) -> String {
        let o = std::process::Command::new("/bin/sh").args(["-ec", script]).output().unwrap();
        assert!(o.status.success(), "{script}: {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).into_owned()
    }

    /// A btrfs as a folder has it, mounted at `top`: `home/user` of the first
    /// layout and `rouge`.
    struct Volume {
        dir: std::path::PathBuf,
        top: String,
    }

    impl Volume {
        fn new(tag: &str, mib: u32) -> Volume {
            let dir = crate::store::temp_dir(tag);
            let top = format!("{}/top", dir.display());
            sh(&format!(
                "cd {d} && truncate -s $(({mib} + 256))M img && mkfs.btrfs -q -f -b {mib}M img && mkdir top && mount -o loop,compress=zstd:1 img top
                 btrfs -q subvolume create top/home && btrfs -q subvolume create top/home/user && mkdir -m 700 top/rouge
                 chown {UID}:{UID} top/home/user && chmod 700 top/home/user",
                d = dir.display()
            ));
            Volume { dir, top }
        }

        fn user(&self) -> String {
            format!("{}/home/user", self.top)
        }

        fn marked(&self) -> bool {
            let user = sys::open_dir_read(&self.user()).unwrap();
            xattr(&user, MARK).unwrap().is_some()
        }

        fn left(&self) -> bool {
            std::path::Path::new(&format!("{}/{WORK}/user", self.top)).exists()
        }
    }

    impl Drop for Volume {
        fn drop(&mut self) {
            let _ = std::process::Command::new("umount").args(["-l", &self.top]).status();
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// One of everything a person's folder can hold.
    const FILL: &str = r#"
import os, socket, stat, subprocess, sys, fcntl, struct
os.chdir(sys.argv[1]); U = int(sys.argv[2])
def put(n, data=b"x", mode=0o600):
    with open(n, "wb") as f: f.write(data)
    os.chmod(n, mode)
def sub(n): subprocess.run(["btrfs", "-q", "subvolume", "create", n], check=True)
for d in ("files", "trash", ".rouge-move-0", "Documents/deep/er", "closed"): os.makedirs(d)
put("files/mine"); put("trash/mine"); put(".rouge-move-0/mine"); put("Documents/deep/er/a", b"a" * 100000, 0o755)
put(b"odd\nname", b"nl"); put(b"not-utf8-\xff", b"bytes"); put("empty", b"")
with open("sparse", "wb") as f: f.truncate(1 << 30); f.seek(1 << 29); f.write(b"middle")
open("nocow", "wb").close(); subprocess.run(["chattr", "+C", "nocow"], check=True); put("nocow", os.urandom(200000))
put("linked"); os.link("linked", "Documents/linked-again")
os.symlink("/etc/passwd", "link"); os.mkfifo("pipe"); socket.socket(socket.AF_UNIX).bind("sock")
os.mknod("device", stat.S_IFCHR | 0o600, os.makedev(1, 3))
os.setxattr("empty", "user.note", b"kept"); os.setxattr("Documents", "user.dir", b"d")
os.setxattr(".", "user.top", b"on the folder"); os.setxattr(".", "btrfs.compression", b"zstd")
# user::rwx, user:4712:r-x, group::---, mask::r-x, other::---
acl = struct.pack("<I", 2) + b"".join(struct.pack("<HHI", t, p, i) for t, p, i in
      ((1, 7, 0xffffffff), (2, 5, 4712), (4, 0, 0xffffffff), (16, 5, 0xffffffff), (32, 0, 0xffffffff)))
os.setxattr(".", "system.posix_acl_default", acl); os.setxattr(".", "system.posix_acl_access", acl)
sub("top-sub"); put("top-sub/y", b"y"); sub("top-sub/inside"); put("top-sub/inside/z", b"z")
sub("Documents/deep/sub"); put("Documents/deep/sub/disk", b"disk")
sub("Documents/holder"); sub("Documents/holder/held"); put("Documents/holder/held/h", b"h")
subprocess.run(["btrfs", "-q", "subvolume", "snapshot", "-r", "Documents/deep/sub", "ro-snapshot"], check=True)
subprocess.run(["btrfs", "-q", "property", "set", "Documents/holder", "ro", "true"], check=True)
os.chmod("closed", 0)
for root, dirs, files in os.walk(".", topdown=False):
    for n in dirs + files:
        p = os.path.join(root, n)
        try: os.chown(p, U, U, follow_symlinks=False); os.utime(p, ns=(11_000_000_001, 22_000_000_002), follow_symlinks=False)
        except OSError as e:
            if e.errno != 30: raise
os.utime(".", ns=(33_000_000_003, 44_000_000_004))
"#;

    /// Everything that a person could tell of a folder, a line an entry: the
    /// same before at the old top and after in `files`.
    const SEEN: &str = r#"
import hashlib, os, stat, subprocess, sys
os.chdir(sys.argv[1])
def line(p):
    s = os.lstat(p)
    out = [repr(p), oct(s.st_mode), s.st_uid, s.st_gid, s.st_mtime_ns, s.st_nlink]
    # The folder itself was the volume and is a directory in it now.
    if p != b".": out.append(s.st_ino)
    if stat.S_ISREG(s.st_mode):
        h = hashlib.sha256()
        with open(p, "rb") as f:
            while b := f.read(1 << 20): h.update(b)
        flags = subprocess.run([b"lsattr", b"-d", p], capture_output=True).stdout.split()[0]
        out += [s.st_size, s.st_blocks, h.hexdigest(), flags]
    if stat.S_ISLNK(s.st_mode): out.append(os.readlink(p))
    if stat.S_ISCHR(s.st_mode): out.append(s.st_rdev)
    if stat.S_ISDIR(s.st_mode) and s.st_ino == 256 and p != b".":
        out.append(subprocess.run([b"btrfs", b"property", b"get", b"-ts", p, b"ro"], capture_output=True).stdout)
    out.append(sorted((n, os.getxattr(p, n, follow_symlinks=False)) for n in os.listxattr(p, follow_symlinks=False) if not n.startswith("trusted.")))
    return out
print(line(b"."))
for root, dirs, files in os.walk(b"."):
    dirs.sort()
    for n in sorted(dirs + files): print(line(os.path.join(root, n)))
"#;

    fn python(v: &Volume, code: &str, at: &str) -> String {
        let script = v.dir.join("s.py");
        std::fs::write(&script, code).unwrap();
        let o = std::process::Command::new("python3").arg("-I").arg(&script).args([at, &UID.to_string()]).output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).into_owned()
    }

    fn filled(tag: &str) -> (Volume, String) {
        let v = Volume::new(tag, 1024);
        python(&v, FILL, &v.user());
        sh("sync");
        let before = python(&v, SEEN, &v.user());
        (v, before)
    }

    fn no_step(_: u32) -> Res<()> {
        Ok(())
    }

    fn assert_moved(v: &Volume, before: &str) {
        assert!(v.marked() && !v.left());
        let now = python(v, SEEN, &format!("{}/files", v.user()));
        for (a, b) in before.lines().zip(now.lines()) {
            assert_eq!(a, b);
        }
        assert_eq!(before, now);
        let shape = sh(&format!("cd {} && stat -c '%n %u:%g %a' . files trash trash/files trash/info && ls -A . trash/files trash/info", v.user()));
        let want = format!(
            ". 0:{UID} 750\nfiles {UID}:{UID} 750\ntrash {UID}:{UID} 700\ntrash/files {UID}:{UID} 700\ntrash/info {UID}:{UID} 700\n\
             .:\nfiles\ntrash\n\ntrash/files:\n\ntrash/info:\n"
        );
        assert_eq!(shape, want);
        let top = sys::open_dir_read(&v.user()).unwrap();
        assert_eq!(xattr_names(&top).unwrap(), [MARK.to_owned()]);
        let subvolumes = sh(&format!("btrfs subvolume list {} | wc -l", v.top));
        // home, user and the six that FILL makes: nothing is left over.
        assert_eq!(subvolumes.trim(), "8");
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_move_keeps_everything_that_the_folder_holds() {
        let (v, before) = filled("move-all");
        move_old(&v.top, "u", UID, UID, &no_step);
        assert_moved(&v, &before);
        // Once: the next sign-in changes nothing.
        let ids = sh(&format!("btrfs subvolume list {}", v.top));
        move_old(&v.top, "u", UID, UID, &|_| panic!("moved twice"));
        assert_eq!(ids, sh(&format!("btrfs subvolume list {}", v.top)));
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_move_that_stops_at_any_step_leaves_one_whole_folder() {
        for cut in 1..=5u32 {
            let stop = |step| if step == cut { Err("cut".to_string()) } else { Ok(()) };
            // A step that fails: the service goes on, and takes its copy away.
            let (v, before) = filled("move-fail");
            move_old(&v.top, "u", UID, UID, &stop);
            assert!(!v.left(), "step {cut}");
            if cut < 5 {
                assert!(!v.marked(), "step {cut}");
                assert_eq!(before, python(&v, SEEN, &v.user()), "step {cut}");
                move_old(&v.top, "u", UID, UID, &no_step);
            }
            assert_moved(&v, &before);
            // A service that ends there: nothing is taken away until the next
            // sign-in.
            let (v, before) = filled("move-cut");
            assert!(try_move(&v.top, UID, UID, &stop).is_err());
            assert!(v.left(), "step {cut}");
            assert_eq!(v.marked(), cut == 5, "step {cut}");
            move_old(&v.top, "u", UID, UID, &no_step);
            assert_moved(&v, &before);
        }
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_full_folder_is_moved_or_left_as_it_was() {
        // Full to the last block as it is, and full but grown as a sign-in
        // grows a folder when the disk has room.
        for (names, grown) in [(100, false), (20_000, false), (20_000, true)] {
            let v = Volume::new("move-full", 300);
            let user = v.user();
            // Many names, so that the move has many to write, then data until
            // nothing more fits.
            sh(&format!(
                "cd {user} && seq 1 {names} | sed s/^/name-of-an-entry-/ | xargs touch
                 i=0; while dd if=/dev/urandom of=fill-$i bs=1M count=8 status=none 2>/dev/null; do i=$((i+1)); done
                 i=0; while dd if=/dev/urandom of=crumb-$i bs=4k count=1 conv=fsync status=none 2>/dev/null; do i=$((i+1)); done
                 sync"
            ));
            if grown {
                sh(&format!("losetup -c $(findmnt -no SOURCE {top}) && btrfs -q filesystem resize 556M {top}", top = v.top));
            }
            let before = python(&v, SEEN, &user);
            move_old(&v.top, "u", UID, UID, &no_step);
            let at = if v.marked() { format!("{user}/files") } else { user.clone() };
            rouge_peer::log!("a full folder, {names} names at the top, grown {grown}: moved: {}", v.marked());
            assert_eq!(before, python(&v, SEEN, &at));
            assert!(!v.left());
            assert!(v.marked() || (!grown && names > 100));
        }
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn subvolumes_past_the_deepest_leave_the_folder_as_it_was() {
        let v = Volume::new("move-deep", 1024);
        sh(&format!("cd {} && for i in $(seq 1 {}); do btrfs -q subvolume create s; cd s; done", v.user(), DEEPEST + 1));
        move_old(&v.top, "u", UID, UID, &no_step);
        assert!(!v.marked() && !v.left());
    }

    // What the move costs: printed, and held to a generous end.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_move_takes_no_longer_for_more_files() {
        for (files, top, mib, subvolumes) in [(1000, 10, 0, 0), (100_000, 10, 0, 0), (200_000, 20_000, 0, 0), (10, 10, 1500, 0), (10, 10, 0, 100)] {
            let v = Volume::new("move-time", 4096);
            sh(&format!(
                "cd {user} && python3 -c 'import os
for i in range({top}): os.mkdir(\"d%d\" % i)
for i in range({files}): open(\"d%d/f%d\" % (i % {top}, i), \"w\").write(\"x\" * 100)'
                 i=0; while [ $i -lt {subvolumes} ]; do btrfs -q subvolume create v$i; i=$((i+1)); done
                 [ {mib} = 0 ] || dd if=/dev/urandom of=large bs=1M count={mib} status=none; sync",
                user = v.user()
            ));
            let t = Instant::now();
            move_old(&v.top, "u", UID, UID, &no_step);
            let took = t.elapsed();
            rouge_peer::log!("move: {files} files in {top} top folders, a file of {mib} MiB, {subvolumes} subvolumes: {} ms", took.as_millis());
            assert!(v.marked() && took < Duration::from_secs(30));
        }
    }
}
