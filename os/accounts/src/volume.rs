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
use std::collections::HashSet;
use std::ffi::{CStr, CString, OsStr, OsString};
use std::os::fd::{AsRawFd, IntoRawFd, OwnedFd};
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
/// The most subvolumes of one folder that are carried over: each is a snapshot
/// of its own, at a sign-in that waits.
const MOST: usize = 1000;
/// The most names at a folder's top that are moved: each is a rename, at a
/// sign-in that waits.
const MOST_NAMES: usize = 100_000;
/// The room for a path, its end included, in an answer of `lookup`.
const PATH_ROOM: usize = 4080;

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
/// account is untouched, after it the move is done. No file is copied and no
/// tree is walked; the time grows only with the names at the top and the
/// subvolumes. A move that fails leaves the folder as it was, for the next
/// sign-in. `short` says why the folder has not the room it should, and then
/// nothing is moved. `step` is the test hook, after each step.
pub fn move_old(top: &str, user: &str, uid: u32, gid: u32, short: Option<&str>, step: &dyn Fn(u32) -> Res<()>) {
    let started = Instant::now();
    let not_removed = |r: Res<()>| {
        if let Err(e) = r {
            rouge_peer::log!("{user}: what a move of the folder's layout left is not removed: {e}");
        }
    };
    match try_move(top, uid, gid, short, step) {
        Ok(Move::NotOurs) => {}
        // Moved at an earlier sign-in, which may have left the old volume.
        Ok(Move::Before) => not_removed(remove_moved(top)),
        Ok(Move::Now) => {
            not_removed(remove_work(top));
            rouge_peer::log!("{user}: the folder has its Trash now ({} ms)", started.elapsed().as_millis());
        }
        Ok(Move::Unsynced(e)) => rouge_peer::log!(
            "{user}: the folder has its Trash now, but that could not be made sure of; the old copy is kept, and goes at the next sign-in: {e}"
        ),
        Ok(Move::Failed(e)) => {
            not_removed(remove_work(top));
            signed_in_old(user, &e);
        }
        // What is there could not be told: nothing is removed.
        Err(e) => signed_in_old(user, &e),
    }
}

fn signed_in_old(user: &str, e: &str) {
    rouge_peer::log!("{user}: signed in the old way, without a Trash, and tried again at the next sign-in: {e}");
}

/// What `try_move` came to.
#[derive(Debug)]
enum Move {
    /// Not a subvolume, or a mark that this version does not know.
    NotOurs,
    /// The folder has the second layout already.
    Before,
    /// Exchanged, and that is on disk.
    Now,
    /// Exchanged, but whether that is on disk is not known.
    Unsynced(String),
    /// Nothing was exchanged.
    Failed(String),
}

/// The old volume that an earlier move left, removed once the exchange is
/// surely on disk.
fn remove_moved(top: &str) -> Res<()> {
    let root = sys::open_dir_read(top)?;
    if !is_left(&root)? {
        return Ok(());
    }
    sys::syncfs(root.as_raw_fd()).map_err(|e| format!("syncfs: {e}"))?;
    remove_work(top)
}

/// Whether a copy or an old volume is there. Only "there is none" says no.
fn is_left(root: &OwnedFd) -> Res<bool> {
    match sys::open_beneath(root.as_raw_fd(), format!("{WORK}/user"), libc::O_PATH, Beneath::SameMount) {
        Ok(_) => Ok(true),
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => Ok(false),
        Err(e) => Err(format!("{WORK}/user: {e}")),
    }
}

/// The copy removed, with every subvolume in it.
fn remove_work(top: &str) -> Res<()> {
    let root = sys::open_dir_read(top)?;
    if !is_left(&root)? {
        return Ok(());
    }
    remove_subvolume(&dir_beneath(&root, WORK)?, b"user", 0)
}

/// The subvolume `name` in `dir` destroyed, those in it first. `btrfs
/// subvolume delete --recursive` cannot take one out of a read-only one.
fn remove_subvolume(dir: &OwnedFd, name: &[u8], depth: u32) -> Res<()> {
    if depth > DEEPEST {
        return Err(too_deep());
    }
    let it = subvolume(dir, name)?;
    let nested = subvolumes_in(&it)?;
    if !nested.is_empty() && is_read_only(&it)? {
        set_read_only(&it, false)?;
    }
    for path in &nested {
        let (from, name) = parent(&it, path)?;
        remove_subvolume(&from, name.as_bytes(), depth + 1)?;
    }
    drop(it);
    // struct btrfs_ioctl_vol_args: fd, name.
    let mut a = vec![0u8; 4096];
    put_name(&mut a, 8, name)?;
    ioctl(dir, BTRFS_IOC_SNAP_DESTROY, a.as_mut_ptr()).map_err(|e| format!("destroying a subvolume: {e}"))
}

/// The move itself. An error says that what is there could not be told.
fn try_move(top: &str, uid: u32, gid: u32, short: Option<&str>, step: &dyn Fn(u32) -> Res<()>) -> Res<Move> {
    let root = sys::open_dir_read(top)?;
    let home = dir_beneath(&root, "home")?;
    let old = dir_beneath(&home, "user")?;
    let was = stat(&old)?;
    // Only a subvolume can be snapshotted and exchanged, and `layout` makes
    // one.
    if was.st_ino != SUBVOLUME_INO {
        return Ok(Move::NotOurs);
    }
    // A mark is a folder moved already, or one `shown` refuses.
    if let Some(mark) = xattr(&old, MARK)? {
        return Ok(if mark == SECOND { Move::Before } else { Move::NotOurs });
    }
    if let Some(e) = short {
        return Ok(Move::Failed(format!("the folder has not the room it should: {e}")));
    }
    if let Err(e) = arrange(top, &root, &home, &old, &was, uid, gid, step) {
        return Ok(Move::Failed(e));
    }
    // Past the exchange the account is moved, whatever fails.
    let synced = sys::syncfs(home.as_raw_fd()).map_err(|e| format!("syncfs: {e}")).and_then(|()| step(5));
    Ok(match synced {
        Ok(()) => Move::Now,
        Err(e) => Move::Unsynced(e),
    })
}

/// Everything up to the exchange of `old` for its arranged snapshot.
#[allow(clippy::too_many_arguments)]
fn arrange(
    top: &str,
    root: &OwnedFd,
    home: &OwnedFd,
    old: &OwnedFd,
    was: &libc::stat,
    uid: u32,
    gid: u32,
    step: &dyn Fn(u32) -> Res<()>,
) -> Res<()> {
    // A copy that a cut left, of the account as it was then.
    remove_work(top)?;
    // What cannot be moved is found before anything is made.
    if is_read_only(old)? {
        return Err("the folder is read-only".into());
    }
    if inode_flags(old)? & (FS_IMMUTABLE_FL | FS_APPEND_FL) != 0 {
        return Err("the folder is immutable or takes additions only".into());
    }
    count_subvolumes(old, 0, &mut 0)?;
    count_names(old, most_names())?;
    let rouge = dir_beneath(root, "rouge")?;
    // SAFETY: a valid name in an open directory.
    if unsafe { libc::mkdirat(rouge.as_raw_fd(), c"move".as_ptr(), 0o700) } != 0 {
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() != Some(libc::EEXIST) {
            return Err(format!("mkdir {WORK}: {e}"));
        }
    }
    let work = dir_beneath(root, WORK)?;
    snapshot(old, &work, b"user", false)?;
    step(1)?;
    let new = dir_beneath(&work, "user")?;

    // What says how the folder itself is treated is taken off the top before
    // anything is made in it, so that nothing made there inherits it.
    let attributes = values(&new, xattr_names(&new)?)?;
    let flags = inode_flags(&new)?;
    for (name, _) in &attributes {
        // SAFETY: an open directory and a valid name.
        if unsafe { libc::fremovexattr(new.as_raw_fd(), name.as_ptr()) } != 0 {
            return Err(format!("an attribute of the folder: {}", std::io::Error::last_os_error()));
        }
    }
    let now = inode_flags(&new)?;
    if now & PERSONS_FLAGS != 0 {
        set_inode_flags(&new, now & !PERSONS_FLAGS)?;
    }

    // A snapshot has an empty stand-in where the original has a subvolume of
    // the person's. It cannot be renamed, so it goes first.
    let nested = subvolumes_in(old)?;
    for path in &nested {
        remove_stand_in(old, &new, path)?;
    }
    // Everything into one new folder, by a name that nothing there has, and
    // that folder then to `files`: the person may have a `files` of their own.
    let entries = names(&new)?;
    let taken: HashSet<&OsStr> = entries.iter().map(OsString::as_os_str).collect();
    let aside = (0..).map(|n| format!(".rouge-move-{n}")).find(|a| !taken.contains(OsStr::new(a))).unwrap_or_default();
    let aside = CString::new(aside).map_err(|e| e.to_string())?;
    let files = make_dir(&new, &aside, uid, gid)?;
    for name in &entries {
        let name = CString::new(name.as_bytes()).map_err(|e| e.to_string())?;
        rename(&new, &name, &files, &name, libc::RENAME_NOREPLACE).map_err(|e| format!("moving an entry: {e}"))?;
    }
    rename(&new, &aside, &new, c"files", libc::RENAME_NOREPLACE).map_err(|e| format!("files: {e}"))?;
    step(2)?;

    for path in &nested {
        copy_subvolume(old, &files, path, 1)?;
    }
    step(3)?;

    // `files` takes over what the top had: it is what `~/user` shows. The
    // flags before the attributes: a compression named there stays as named.
    own(&files, was.st_uid, was.st_gid, was.st_mode & 0o7777)?;
    if flags & PERSONS_FLAGS != 0 {
        set_inode_flags(&files, inode_flags(&files)? | flags & PERSONS_FLAGS)?;
    }
    for (name, value) in &attributes {
        set_xattr(&files, name, value).map_err(|e| format!("an attribute of the folder: {e}"))?;
    }
    finish_layout(&new, uid, gid)?;
    set_times(&files, was)?;
    sys::syncfs(new.as_raw_fd()).map_err(|e| format!("syncfs: {e}"))?;
    step(4)?;
    rename(&work, c"user", home, c"user", libc::RENAME_EXCHANGE).map_err(|e| format!("exchanging the two: {e}"))
}

fn most_names() -> usize {
    #[cfg(test)]
    if let Some(few) = tests::FEW_NAMES.get() {
        return few;
    }
    MOST_NAMES
}

/// A look alone at the names in `dir`: no more than `most`. Its access time
/// stays.
fn count_names(dir: &OwnedFd, most: usize) -> Res<()> {
    let wrong = |e: std::io::Error| format!("reading the folder: {e}");
    let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOATIME;
    let again = sys::open_beneath(dir.as_raw_fd(), ".", flags, Beneath::SameMount).map_err(wrong)?;
    // SAFETY: a directory's descriptor, which the stream owns from here.
    let stream = unsafe { libc::fdopendir(again.as_raw_fd()) };
    if stream.is_null() {
        return Err(wrong(std::io::Error::last_os_error()));
    }
    let _ = again.into_raw_fd();
    let mut names = 0usize;
    let counted = loop {
        // SAFETY: the errno of this thread; an open stream.
        let entry = unsafe {
            *libc::__errno_location() = 0;
            libc::readdir(stream)
        };
        if entry.is_null() {
            let e = std::io::Error::last_os_error();
            break if e.raw_os_error() == Some(0) { Ok(()) } else { Err(wrong(e)) };
        }
        // SAFETY: a name that ends, in the entry just read.
        let name = unsafe { CStr::from_ptr((*entry).d_name.as_ptr()) };
        if !matches!(name.to_bytes(), b"." | b"..") {
            names += 1;
            if names > most {
                break Err(format!("more than {most} names at the folder's top"));
            }
        }
    };
    // SAFETY: the stream opened above, closed once.
    unsafe { libc::closedir(stream) };
    counted
}

fn too_deep() -> String {
    format!("more than {DEEPEST} subvolumes one inside another")
}

/// A look alone at the subvolumes in `of`, `depth` below the folder's own: no
/// more than are carried over.
fn count_subvolumes(of: &OwnedFd, depth: u32, count: &mut usize) -> Res<()> {
    let nested = subvolumes_in(of)?;
    *count += nested.len();
    if *count > MOST {
        return Err(format!("more than {MOST} subvolumes"));
    }
    if depth >= DEEPEST && !nested.is_empty() {
        return Err(too_deep());
    }
    for path in &nested {
        // In the copy it is under `files/`, and its path must still fit what
        // btrfs answers with, or the copy could not be removed.
        let dir = path.iter().rposition(|b| *b == b'/').map_or(0, |i| i + 1);
        if depth == 0 && dir + "files/".len() >= PATH_ROOM {
            return Err("a subvolume too deep in folders".into());
        }
        let (from, name) = parent(of, path)?;
        let it = subvolume(&from, name.as_bytes())?;
        if inode_flags(&it)? & (FS_IMMUTABLE_FL | FS_APPEND_FL) != 0 {
            return Err("a subvolume is immutable or takes additions only".into());
        }
        count_subvolumes(&it, depth + 1, count)?;
    }
    Ok(())
}

/// The top directory of the subvolume `name` in `dir`; anything else is
/// refused.
fn subvolume(dir: &OwnedFd, name: &[u8]) -> Res<OwnedFd> {
    let it = sys::open_beneath(dir.as_raw_fd(), name, libc::O_RDONLY | libc::O_DIRECTORY, Beneath::SameMount)
        .map_err(|e| format!("a subvolume: {e}"))?;
    if stat(&it)?.st_ino != SUBVOLUME_INO {
        return Err(format!("{:?} is not a subvolume", OsStr::from_bytes(name)));
    }
    Ok(it)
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

/// The values of the attributes `names`, which were listed: one that is not
/// there when read is an error, not passed over.
fn values(fd: &OwnedFd, names: Vec<CString>) -> Res<Vec<(CString, Vec<u8>)>> {
    names
        .into_iter()
        .map(|name| match xattr(fd, &name)? {
            Some(value) => Ok((name, value)),
            None => Err(format!("an attribute of the folder, {name:?}, was listed and is not there")),
        })
        .collect()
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

// The flags of an inode (chattr), the same numbers likewise.
const FS_IOC_GETFLAGS: libc::c_ulong = 0x8008_6601;
const FS_IOC_SETFLAGS: libc::c_ulong = 0x4008_6602;
const FS_IMMUTABLE_FL: u32 = 0x10;
const FS_APPEND_FL: u32 = 0x20;
/// Those of a directory that a person can set: compression (c, m), no dump
/// (d), no access times (A), synchronous (S, D) and no copy on write (C).
const PERSONS_FLAGS: u32 = 0x4 | 0x400 | 0x40 | 0x80 | 0x8 | 0x1_0000 | 0x80_0000;

fn inode_flags(of: &OwnedFd) -> Res<u32> {
    let mut flags = 0u32;
    ioctl(of, FS_IOC_GETFLAGS, (&mut flags as *mut u32).cast()).map_err(|e| format!("the folder's flags: {e}"))?;
    Ok(flags)
}

fn set_inode_flags(of: &OwnedFd, mut flags: u32) -> Res<()> {
    ioctl(of, FS_IOC_SETFLAGS, (&mut flags as *mut u32).cast()).map_err(|e| format!("the folder's flags: {e}"))
}

fn ioctl(fd: &OwnedFd, request: libc::c_ulong, arg: *mut u8) -> std::io::Result<()> {
    // SAFETY: each caller passes a buffer of the size its request names.
    match unsafe { libc::ioctl(fd.as_raw_fd(), request as _, arg) } {
        r if r < 0 => Err(std::io::Error::last_os_error()),
        _ => Ok(()),
    }
}

/// `name` put into a request's buffer at `at`; the last byte stays 0.
fn put_name(a: &mut [u8], at: usize, name: &[u8]) -> Res<()> {
    let end = a.len().saturating_sub(1);
    let to = a[..end].get_mut(at..at + name.len()).ok_or("a name too long")?;
    to.copy_from_slice(name);
    Ok(())
}

/// A snapshot of the subvolume `of`, named `name` in `dir`.
fn snapshot(of: &OwnedFd, dir: &OwnedFd, name: &[u8], read_only: bool) -> Res<()> {
    // struct btrfs_ioctl_vol_args_v2: fd, transid, flags, 4 unused, name.
    let mut a = vec![0u8; 4096];
    a[..8].copy_from_slice(&i64::from(of.as_raw_fd()).to_ne_bytes());
    a[16..24].copy_from_slice(&(if read_only { BTRFS_SUBVOL_RDONLY } else { 0 }).to_ne_bytes());
    put_name(&mut a, 56, name)?;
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
    looked_up(&a)
}

/// The number and the path in an answer of `lookup`.
fn looked_up(a: &[u8]) -> Res<(u64, Vec<u8>)> {
    let wrong = || "a subvolume: an answer not as it should be".to_string();
    let id = u64::from_ne_bytes(a.get(..8).and_then(|b| b.try_into().ok()).ok_or_else(wrong)?);
    let path = a.get(16..).ok_or_else(wrong)?;
    let end = path.iter().position(|b| *b == 0).ok_or_else(wrong)?;
    Ok((id, path[..end].to_vec()))
}

/// Whether `path` is what names the directory `dirid` of a subvolume: empty
/// for its top, otherwise names each followed by "/".
fn is_directory_path(dirid: u64, path: &[u8]) -> Res<()> {
    let right = if dirid == SUBVOLUME_INO {
        path.is_empty()
    } else {
        path.strip_suffix(b"/")
            .is_some_and(|names| names.split(|b| *b == b'/').all(|n| !matches!(n, b"" | b"." | b"..") && n.len() <= 255))
    };
    if right {
        Ok(())
    } else {
        Err("the folder's subvolumes: not a directory's path".into())
    }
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
        let (refs, next) = root_refs(&a[104..], found, id, from)?;
        from = next;
        for (dirid, name) in refs {
            let mut path = lookup(of, id, dirid)?.1;
            is_directory_path(dirid, &path)?;
            path.extend_from_slice(name);
            out.push(path);
        }
        if out.len() > MOST {
            return Err(format!("more than {MOST} subvolumes"));
        }
    }
}

/// The `found` references of a tree search's answer `items`, each the
/// directory and the name of a subvolume, and the number to search from next.
/// Anything not as it should be is an error: a subvolume passed over would go
/// with the old volume.
#[allow(clippy::type_complexity)]
fn root_refs(items: &[u8], found: u32, id: u64, mut from: u64) -> Res<(Vec<(u64, &[u8])>, u64)> {
    let wrong = |what: &str| format!("the folder's subvolumes: {what}");
    let mut refs = Vec::new();
    let mut at = 0usize;
    for _ in 0..found {
        // The header: transid, objectid, offset, type, length.
        let head = items.get(at..).and_then(|rest| rest.get(..32)).ok_or_else(|| wrong("a short answer"))?;
        let of = u64::from_ne_bytes(std::array::from_fn(|i| head[8 + i]));
        let child = u64::from_ne_bytes(std::array::from_fn(|i| head[16 + i]));
        let kind = u32::from_ne_bytes(std::array::from_fn(|i| head[24 + i]));
        let len = u32::from_ne_bytes(std::array::from_fn(|i| head[28 + i])) as usize;
        let end = (at + 32).checked_add(len).ok_or_else(|| wrong("a short answer"))?;
        let item = items.get(at + 32..end).ok_or_else(|| wrong("a short answer"))?;
        at = end;
        if of != id {
            return Err(wrong("of another subvolume"));
        }
        if child < from {
            return Err(wrong("out of order"));
        }
        from = child.checked_add(1).ok_or_else(|| wrong("a number that no subvolume has"))?;
        // btrfs_root_ref, little-endian: dirid, sequence, name_len, name.
        if kind != BTRFS_ROOT_REF_KEY || item.len() < 18 {
            return Err(wrong("not a reference"));
        }
        let dirid = u64::from_le_bytes(std::array::from_fn(|i| item[i]));
        let name = &item[18..];
        if name.len() != usize::from(u16::from_le_bytes([item[16], item[17]])) {
            return Err(wrong("a name of another length"));
        }
        if matches!(name, b"" | b"." | b"..") || name.len() > 255 || name.iter().any(|b| matches!(b, b'/' | 0)) {
            return Err(wrong("not a name"));
        }
        refs.push((dirid, name));
    }
    Ok((refs, from))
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
        return Err(too_deep());
    }
    let (from, name) = parent(original, path)?;
    let (into, _) = parent(copy, path)?;
    let of = subvolume(&from, name.as_bytes())?;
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

    thread_local! {
        /// A smaller limit of names than `MOST_NAMES`, for one test's thread.
        pub(super) static FEW_NAMES: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    }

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

        /// Nothing of a move was made, and the folder is as it was made.
        fn untouched(&self) -> bool {
            !self.marked() && !std::path::Path::new(&format!("{}/{WORK}", self.top)).exists()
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
    if stat.S_ISDIR(s.st_mode):
        out.append(subprocess.run([b"lsattr", b"-d", p], capture_output=True).stdout.split()[0])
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
        move_old(&v.top, "u", UID, UID, None, &no_step);
        assert_moved(&v, &before);
        // Once: the next sign-in changes nothing.
        let ids = sh(&format!("btrfs subvolume list {}", v.top));
        move_old(&v.top, "u", UID, UID, None, &|_| panic!("moved twice"));
        assert_eq!(ids, sh(&format!("btrfs subvolume list {}", v.top)));
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_move_that_stops_at_any_step_leaves_one_whole_folder() {
        for cut in 1..=5u32 {
            let stop = |step| if step == cut { Err("cut".to_string()) } else { Ok(()) };
            // A step that fails: the service goes on. Before the exchange it
            // takes its copy away; after it the old volume is kept.
            let (v, before) = filled("move-fail");
            move_old(&v.top, "u", UID, UID, None, &stop);
            assert_eq!(v.left(), cut == 5, "step {cut}");
            assert_eq!(v.marked(), cut == 5, "step {cut}");
            if cut < 5 {
                assert_eq!(before, python(&v, SEEN, &v.user()), "step {cut}");
            }
            move_old(&v.top, "u", UID, UID, None, &no_step);
            assert_moved(&v, &before);
            // A service that ends there: nothing is taken away until the next
            // sign-in.
            let (v, before) = filled("move-cut");
            let came = try_move(&v.top, UID, UID, None, &stop).unwrap();
            assert!(matches!(came, Move::Failed(_) if cut < 5) || matches!(came, Move::Unsynced(_) if cut == 5), "step {cut}: {came:?}");
            assert!(v.left(), "step {cut}");
            assert_eq!(v.marked(), cut == 5, "step {cut}");
            move_old(&v.top, "u", UID, UID, None, &no_step);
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
            move_old(&v.top, "u", UID, UID, None, &no_step);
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
        move_old(&v.top, "u", UID, UID, None, &no_step);
        assert!(v.untouched());
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn more_subvolumes_than_are_carried_leave_the_folder_as_it_was() {
        let v = Volume::new("move-many", 1024);
        sh(&format!("cd {} && for i in $(seq 1 {}); do btrfs -q subvolume create s$i; done", v.user(), MOST + 1));
        move_old(&v.top, "u", UID, UID, None, &no_step);
        assert!(v.untouched());
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_mark_that_is_not_known_removes_nothing() {
        let v = Volume::new("move-mark", 300);
        sh(&format!("mkdir {t}/{WORK} && btrfs -q subvolume create {t}/{WORK}/user", t = v.top));
        set_xattr(&sys::open_dir_read(&v.user()).unwrap(), MARK, b"3").unwrap();
        move_old(&v.top, "u", UID, UID, None, &|_| panic!("moved"));
        assert!(v.left());
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn only_nothing_there_says_that_nothing_is_left() {
        for make in ["touch move", "ln -s nowhere move"] {
            let v = Volume::new("move-left", 300);
            sh(&format!("cd {}/rouge && {make}", v.top));
            assert!(remove_work(&v.top).is_err(), "{make}");
        }
        let v = Volume::new("move-left", 300);
        remove_work(&v.top).unwrap();
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn what_is_not_a_subvolume_is_not_treated_as_one() {
        let v = Volume::new("move-not", 300);
        // A directory `plain`, with a subvolume where the references of the
        // subvolume around it would point from there.
        let u = v.user();
        sh(&format!("cd {u} && mkdir plain copy && btrfs -q subvolume create victim && btrfs -q subvolume create plain/victim"));
        let dir = sys::open_dir_read(&u).unwrap();
        let copy = dir_beneath(&dir, "copy").unwrap();
        assert!(remove_subvolume(&dir, b"plain", 0).unwrap_err().contains("not a subvolume"));
        assert!(copy_subvolume(&dir, &copy, b"plain", 1).unwrap_err().contains("not a subvolume"));
        assert_eq!(sh(&format!("ls {u}/plain")), "victim\n");
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_removal_goes_no_deeper_than_a_copy_is_made() {
        let v = Volume::new("move-remove", 1024);
        let make = |deep: u32| sh(&format!("cd {} && for i in $(seq 1 {deep}); do btrfs -q subvolume create s; cd s; done", v.user()));
        let dir = sys::open_dir_read(&v.user()).unwrap();
        make(DEEPEST + 2);
        assert!(remove_subvolume(&dir, b"s", 0).unwrap_err().contains("one inside another"));
        sh(&format!("btrfs -q subvolume delete --recursive {}/s", v.user()));
        make(DEEPEST + 1);
        remove_subvolume(&dir, b"s", 0).unwrap();
    }

    // Default lists and access lists of the folder's top stay what they were,
    // for `files`, and reach neither the Trash nor another account.
    const LISTS: &str = r#"
import os, struct, sys
os.chdir(sys.argv[1])
acl = struct.pack("<I", 2) + b"".join(struct.pack("<HHI", t, p, i) for t, p, i in
      ((1, 7, 0xffffffff), (2, 7, 4712), (4, 5, 0xffffffff), (16, 7, 0xffffffff), (32, 0, 0xffffffff)))
os.chmod(".", 0o750)
for kind in sys.argv[3:]: os.setxattr(".", "system.posix_acl_" + kind, acl)
"#;

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn another_account_has_the_rights_it_had() {
        for (kinds, had) in [("default", ""), ("access", "rwx"), ("default access", "rwx")] {
            let v = Volume::new("move-acl", 300);
            sh(&format!("chmod 755 {} {}", v.dir.display(), v.top));
            let code = LISTS.replace("sys.argv[3:]", &format!("{:?}.split()", kinds));
            python(&v, &code, &v.user());
            let rights = |at: &str| {
                sh(&format!("for r in r w x; do setpriv --reuid=4712 --regid=4712 --clear-groups test -$r {at} && printf $r || true; done"))
            };
            let lists = |at: &str| {
                let fd = sys::open_dir_read(at).unwrap();
                [c"system.posix_acl_access", c"system.posix_acl_default"].map(|n| xattr(&fd, n).unwrap())
            };
            let (before, lists_before) = (rights(&v.user()), lists(&v.user()));
            assert_eq!(before, had, "{kinds}");
            move_old(&v.top, "u", UID, UID, None, &no_step);
            let files = format!("{}/files", v.user());
            // The top lets the person's group and nobody else in; `files`
            // is asked as it is attached, on its own.
            sh(&format!("mkdir {d}/shown && mount --bind {files} {d}/shown", d = v.dir.display()));
            let shown = format!("{}/shown", v.dir.display());
            let after = rights(&shown);
            sh(&format!("umount {shown}"));
            assert_eq!(after, before, "{kinds}");
            assert_eq!(lists(&files), lists_before, "{kinds}");
            for trash in ["trash", "trash/files", "trash/info"] {
                assert_eq!(lists(&format!("{}/{trash}", v.user())), [None, None], "{kinds}: {trash}");
            }
        }
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn the_flags_of_the_folder_go_to_files_alone() {
        for flags in ["CmAdSD", "cAd"] {
            let v = Volume::new("move-flags", 300);
            sh(&format!("chattr +{flags} {}", v.user()));
            let of = |at: &str| sh(&format!("lsattr -d {at}")).split(' ').next().unwrap().to_string();
            let before = of(&v.user());
            move_old(&v.top, "u", UID, UID, None, &no_step);
            assert!(v.marked());
            assert_eq!(of(&format!("{}/files", v.user())), before, "{flags}");
            for none in ["", "/trash", "/trash/files", "/trash/info"] {
                let has = of(&format!("{}{none}", v.user()));
                assert!(has.chars().all(|c| c == '-'), "{flags}: {none}: {has}");
            }
        }
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_folder_that_cannot_be_changed_is_left_alone() {
        for (make, unmake) in [("chattr +i .", "chattr -i ."), ("chattr +a .", "chattr -a ."), ("btrfs -q property set . ro true", "true")] {
            let v = Volume::new("move-ro", 300);
            sh(&format!("cd {} && {make}", v.user()));
            move_old(&v.top, "u", UID, UID, None, &no_step);
            assert!(v.untouched(), "{make}");
            sh(&format!("cd {} && {unmake}", v.user()));
        }
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_folder_short_of_its_room_is_not_moved() {
        let v = Volume::new("move-short", 300);
        move_old(&v.top, "u", UID, UID, Some("no room on the partition"), &no_step);
        assert!(v.untouched());
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn many_taken_names_do_not_slow_the_move() {
        let v = Volume::new("move-names", 2048);
        sh(&format!("cd {} && seq 0 99999 | sed s/^/.rouge-move-/ | xargs touch; sync", v.user()));
        let t = Instant::now();
        move_old(&v.top, "u", UID, UID, None, &no_step);
        rouge_peer::log!("move: 100000 taken names: {} ms", t.elapsed().as_millis());
        assert!(v.marked() && t.elapsed() < Duration::from_secs(10));
    }

    // A subvolume in a directory whose path is `length` bytes, its "/" included.
    const DEEP: &str = r#"
import fcntl, os, sys
os.chdir(sys.argv[1]); left = int(sys.argv[3])
while left:
    n = min(left - 1, 255 if left > 300 else left - 1)
    os.mkdir("d" * n); os.chdir("d" * n); left -= n + 1
fcntl.ioctl(os.open(".", os.O_RDONLY), 0x5000940e, bytearray(bytes(8) + b"s".ljust(4088, b"\0")))
"#;

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_path_with_no_room_for_files_leaves_the_folder_as_it_was() {
        for (length, moved) in [(PATH_ROOM - 7, true), (PATH_ROOM - 6, false)] {
            let v = Volume::new("move-long", 300);
            python(&v, &DEEP.replace("int(sys.argv[3])", &length.to_string()), &v.user());
            move_old(&v.top, "u", UID, UID, None, &no_step);
            assert_eq!(v.marked(), moved, "{length}");
            assert!(!v.left(), "{length}");
            assert!(moved || v.untouched(), "{length}");
        }
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_subvolume_that_cannot_be_changed_leaves_the_folder_as_it_was() {
        for (at, flag) in [("a", "i"), ("a", "a"), ("a/b", "i"), ("a/b", "a")] {
            let v = Volume::new("move-fixed", 300);
            sh(&format!("cd {} && btrfs -q subvolume create a && btrfs -q subvolume create a/b && chattr +{flag} {at}", v.user()));
            move_old(&v.top, "u", UID, UID, None, &no_step);
            assert!(v.untouched(), "{at} +{flag}");
            sh(&format!("cd {} && chattr -{flag} {at}", v.user()));
        }
    }

    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn more_names_than_are_moved_leave_the_folder_as_it_was() {
        let v = Volume::new("move-crowded", 300);
        sh(&format!("cd {} && touch a b c d && touch -a -d @1000 .", v.user()));
        let read = || sh(&format!("stat -c %X {}", v.user()));
        FEW_NAMES.set(Some(3));
        move_old(&v.top, "u", UID, UID, None, &no_step);
        assert!(v.untouched());
        assert_eq!(read(), "1000\n");
        FEW_NAMES.set(Some(4));
        move_old(&v.top, "u", UID, UID, None, &no_step);
        assert!(v.marked());
        FEW_NAMES.set(None);
    }

    #[test]
    fn an_attribute_listed_and_not_there_is_an_error() {
        let dir = sys::open_dir_read(crate::store::temp_dir("move-listed").to_str().unwrap()).unwrap();
        assert!(values(&dir, vec![c"trusted.rouge.none".to_owned()]).unwrap_err().contains("is not there"));
        assert!(values(&dir, Vec::new()).unwrap().is_empty());
    }

    #[test]
    fn a_name_leaves_the_end_of_its_buffer() {
        for at in [8, 56] {
            let mut a = vec![0u8; 4096];
            put_name(&mut a, at, &vec![b'n'; 4095 - at]).unwrap();
            assert_eq!(a[4095], 0);
            assert!(put_name(&mut a, at, &vec![b'n'; 4096 - at]).is_err());
        }
    }

    #[test]
    fn a_looked_up_path_is_a_directory_s() {
        let answer = |path: &[u8]| {
            let mut a = [300u64.to_ne_bytes(), 256u64.to_ne_bytes()].concat();
            a.extend_from_slice(path);
            a
        };
        assert_eq!(looked_up(&answer(b"a/\0\0")).unwrap(), (300, b"a/".to_vec()));
        assert!(looked_up(&answer(b"a/")).is_err(), "no end");
        is_directory_path(SUBVOLUME_INO, b"").unwrap();
        is_directory_path(257, b"a/b\nc/").unwrap();
        assert!(is_directory_path(SUBVOLUME_INO, b"a/").is_err());
        let long = [&[b'n'; 256][..], b"/"].concat();
        for path in [&b""[..], b"a", b"/", b"/a/", b"a//", b"./", b"a/../", &long] {
            assert!(is_directory_path(257, path).is_err(), "{path:?}");
        }
    }

    // Answers of a tree search, made up.
    fn answer(refs: &[(u64, u32, u32, &[u8])]) -> Vec<u8> {
        let mut a = Vec::new();
        for (child, kind, len, item) in refs {
            for v in [0, 5, *child] {
                a.extend_from_slice(&u64::to_ne_bytes(v));
            }
            a.extend_from_slice(&kind.to_ne_bytes());
            a.extend_from_slice(&len.to_ne_bytes());
            a.extend_from_slice(item);
        }
        a
    }

    fn named(name: &[u8], said: u16) -> Vec<u8> {
        let mut item = [7u64.to_le_bytes(), 1u64.to_le_bytes()].concat();
        item.extend_from_slice(&said.to_le_bytes());
        item.extend_from_slice(name);
        item
    }

    fn one(child: u64, item: &[u8]) -> Vec<u8> {
        answer(&[(child, BTRFS_ROOT_REF_KEY, item.len() as u32, item)])
    }

    #[test]
    fn references_are_read_as_btrfs_writes_them() {
        let (a, b) = (named(b"a", 1), named(b"b\nb", 3));
        let two = [one(300, &a), one(301, &b)].concat();
        let (refs, next) = root_refs(&two, 2, 5, 300).unwrap();
        assert_eq!(refs, [(7, &b"a"[..]), (7, &b"b\nb"[..])]);
        assert_eq!(next, 302);
    }

    #[test]
    fn a_reference_that_is_not_as_it_should_be_is_an_error() {
        let a = named(b"a", 1);
        let good = one(300, &a);
        let long = [b'n'; 256];
        let mut wrong = vec![
            ("a header cut short", good[..31].to_vec()),
            ("an item cut short", good[..good.len() - 1].to_vec()),
            ("a length past the end", answer(&[(300, BTRFS_ROOT_REF_KEY, u32::MAX, &a)])),
            ("another kind", answer(&[(300, BTRFS_ROOT_REF_KEY + 1, a.len() as u32, &a)])),
            ("too short an item", one(300, &a[..17])),
            ("a child below where it was searched from", one(299, &a)),
            ("the last number", one(u64::MAX, &a)),
            ("a name shorter than said", one(300, &named(b"a", 2))),
            ("a name longer than said", one(300, &named(b"ab", 1))),
        ];
        for name in [&b""[..], b".", b"..", b"a/b", b"a\0b", &long] {
            wrong.push(("a name", one(300, &named(name, name.len() as u16))));
        }
        for (what, bytes) in &wrong {
            assert!(root_refs(bytes, 1, 5, 300).is_err(), "{what}: {bytes:?}");
        }
        assert!(root_refs(&good, 2, 5, 300).is_err(), "more said than there are");
        assert!(root_refs(&good, 1, 6, 300).is_err(), "of another subvolume");
    }

    // What the move costs: printed, and held to a generous end.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_move_takes_no_longer_for_more_files() {
        for (files, top, mib, subvolumes) in [(1000, 10, 0, 0), (100_000, 10, 0, 0), (200_000, 20_000, 0, 0), (10, 10, 1500, 0), (10, 10, 0, 100), (10, 10, 0, MOST)] {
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
            move_old(&v.top, "u", UID, UID, None, &no_step);
            let took = t.elapsed();
            rouge_peer::log!("move: {files} files in {top} top folders, a file of {mib} MiB, {subvolumes} subvolumes: {} ms", took.as_millis());
            assert!(v.marked() && took < Duration::from_secs(30));
        }
    }
}
