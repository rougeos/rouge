//! What the platform's ordinary calls cannot do safely with the person's files
//! (packages/fs/README.md; D505). Nine today: opening an entry only if it is a regular file
//! (`open.rs`), moving an entry to another open directory without replacing anything (`moving.rs`),
//! copying one in the same way (`copy.rs`), making a folder and having it open (`folder.rs`), the
//! lasting identity of an entry (`identity.rs`), which links lead to a folder inside another one
//! (`links.rs`), moving an entry to the Trash and back (`trash.rs`), removing one from the Trash for good
//! (`remove.rs`), and, here, renaming an entry of
//! an open directory only if its new name is free, which never replaces another item, even one
//! created a moment before by another program. The check and the rename are one call of the system's,
//! so nothing can come between them.
//!
//! - Linux: `renameat2` with `RENAME_NOREPLACE`. A file system that does not take the flag answers
//!   `EINVAL` (NFS, 9p, a FUSE file system whose program has no such call): the operation answers
//!   [`RenameError::Unsupported`] and never falls back to a check followed by a plain rename,
//!   which would bring the race back.
//! - macOS: `renameatx_np` with `RENAME_EXCL` (rename(2), macOS 10.12 and later). A volume that
//!   cannot do it answers `ENOTSUP`: [`RenameError::Unsupported`]. A name renamed to itself succeeds
//!   there and changes nothing, where Linux answers that the name exists: the operation answers
//!   [`RenameError::Exists`] on both.
//! - Elsewhere: [`RenameError::Unsupported`], after the names are checked.
//!
//! On Linux the promise is the file system's to keep. On a local one the kernel holds the
//! directory through the check and the rename. One kind takes the flag and does not keep it, so it
//! is refused by its type, before anything is tried: an SMB share. The kernel checks the new name
//! as this machine sees it, then asks the server for a rename that replaces, and an item another
//! machine creates in between is lost. What follows was read in the source of Linux 7.4
//! (`fs/*/`, the tag v7.4), not measured:
//!
//! - Takes the flag and sends a rename that replaces: SMB (`smb/client`: `cifs_rename2`, then
//!   `ReplaceIfExists = 1` in `smb2inode.c` and `overwrite` in `cifssmb.c`). Refused here.
//! - Refuses the flag, so answered as unsupported: NFS, 9p, Ceph, Coda, OrangeFS, OCFS2, eCryptfs,
//!   VirtualBox's shared folders.
//! - Takes the flag and keeps it: AFS (the server has a call for it), GFS2 (looks again under the
//!   cluster's lock).
//! - Hands the flag to a program that may or may not keep it: FUSE (virtiofs with it). Not refused.
//!
//! Any other is not refused either: it has not been read.
//!
//! Both names are single entries of the one directory, given as bytes, which are passed to the
//! system exactly (a Linux name need not be text). A name that is not one entry's (empty, `.`,
//! `..`, or holding a `/` or a NUL byte) is refused before any call. No error carries a path.
//!
//! The call blocks, as `std::fs` does: an app calls it away from its interface thread. The Node
//! module runs it on Node's thread pool (crates/node-host, `rename_without_replacing`).

use std::ffi::{CStr, CString, OsStr, OsString};
use std::fmt;
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd};
use std::os::unix::ffi::OsStrExt;
#[cfg(target_os = "linux")]
use std::os::unix::ffi::OsStringExt;

mod attributes;
mod below;
mod copy;
mod folder;
mod held;
mod identity;
mod links;
mod moving;
mod open;
mod remove;
mod trash;

pub use attributes::{NotKept, copy_attributes};
pub use below::{OpenFolderError, open_folder_below};
pub use copy::{Copied, CopyControl, CopyError, CopyPhase, Side, Sizes, copy_open_without_replacing, copy_without_replacing};
pub use folder::{CreateFolderError, Unproven, create_folder};
#[cfg(target_os = "linux")]
pub use identity::identify_pinned;
pub use held::{Held, Holds, Item, Still, Ticket, hold_entries, release_held};
#[cfg(all(test, target_os = "linux"))]
pub(crate) use held::NTFS;
#[cfg(target_os = "linux")]
pub(crate) use held::mount_of;
pub use identity::{Identities, Identity, IdentityError, Unavailable, identify_entries, identify_open};
pub use links::{LinkTarget, linked_folders};
pub use moving::{MoveError, move_without_replacing};
pub use open::{OpenError, node_number, open_regular_file};
pub use remove::{MOST_ENTRIES, Removal, RemoveControl, RemoveError, Reason, remove_from_trash};
pub use trash::{RecordError, TrashError, TrashRecord, move_to_trash, put_back, read_trash_record};

/// Which of the two names of a rename or a move.
///
/// No variant here is called `From`: with one, the compiler no longer shortens `std::convert::From`
/// in the errors it shows whoever builds on this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// The entry's present name.
    Source,
    /// Its new name.
    Destination,
}

/// Why an entry was not renamed. Nothing was changed in each case but `LeftAs`.
#[derive(Debug)]
pub enum RenameError {
    /// An item has the new name already: it and the entry are both as they were.
    Exists,
    /// There is no entry of that name in the directory (or the directory itself was removed).
    Missing,
    /// This file system cannot promise a rename that does not replace; nothing was tried.
    Unsupported,
    /// The name is not a single entry's: refused before any call.
    InvalidName(Which),
    /// The file system does not take a name like this one (FAT, exFAT and NTFS); nothing was tried.
    NameRefused(Which),
    /// A change of case on FAT or exFAT, which takes two steps, stopped between them and could not
    /// be taken back: the item has the name `spare` now.
    LeftAs { spare: OsString, error: io::Error },
    /// The system refused for another reason (no permission, a read-only file system, a name too
    /// long for it, ...): its own error, which names no path.
    Other(io::Error),
}

impl fmt::Display for RenameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenameError::Exists => f.write_str("an item with the new name exists"),
            RenameError::Missing => f.write_str("the item to rename is not there"),
            RenameError::Unsupported => f.write_str("this file system cannot promise a rename that does not replace"),
            RenameError::InvalidName(Which::Source) => f.write_str("the present name is not a single entry's name"),
            RenameError::InvalidName(Which::Destination) => f.write_str("the new name is not a single entry's name"),
            RenameError::NameRefused(_) => f.write_str("this file system does not take such a name"),
            RenameError::LeftAs { error, .. } => write!(f, "the rename stopped half way: {error}"),
            RenameError::Other(e) => write!(f, "the rename failed: {e}"),
        }
    }
}

impl std::error::Error for RenameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RenameError::Other(e) | RenameError::LeftAs { error: e, .. } => Some(e),
            _ => None,
        }
    }
}

/// Renames the entry `from` of `directory` to `to`, only if no entry is named `to`; one call of
/// the system's, so that no item can appear under `to` between a check and the rename. Both names
/// are single entries of `directory`, compared and passed as their bytes.
///
/// A new name that differs from the old one only in case is the item's own name to FAT and exFAT,
/// which answer that it is taken, and a plain rename there says done and changes nothing. Such an
/// item is renamed through a second name, `<from>.renaming`, in two calls, so that a disk pulled out
/// between them leaves it under a name that shows.
pub fn rename_without_replacing(directory: BorrowedFd<'_>, from: &OsStr, to: &OsStr) -> Result<(), RenameError> {
    let from = entry_name(from).ok_or(RenameError::InvalidName(Which::Source))?;
    let to = entry_name(to).ok_or(RenameError::InvalidName(Which::Destination))?;
    let directory = directory.as_raw_fd();
    if is_refused(directory, &to) {
        return Err(RenameError::NameRefused(Which::Destination));
    }
    let renamed = sys::rename(directory, &from, directory, &to).map_err(classify);
    #[cfg(target_os = "linux")]
    if matches!(renamed, Err(RenameError::Exists)) && from != to && is_one_item_on_a_stick(directory, &from, &to) {
        return through_spare(directory, &from, &to);
    }
    renamed
}

/// Whether the two names of `directory` lead to one item, on FAT or exFAT, which have no hard links:
/// the names are then two ways to write one, by the file system's own rules.
#[cfg(target_os = "linux")]
fn is_one_item_on_a_stick(directory: libc::c_int, one: &CStr, other: &CStr) -> bool {
    matches!(sys::file_system(directory), Ok(held::MSDOS | held::EXFAT))
        && matches!((stat_at(directory, one), stat_at(directory, other)), (Ok(a), Ok(b)) if (a.st_dev, a.st_ino) == (b.st_dev, b.st_ino))
}

/// Renames `from` to a second name and then to `to`, neither over another item. Where the second
/// step fails, the first is taken back.
#[cfg(target_os = "linux")]
fn through_spare(directory: libc::c_int, from: &CStr, to: &CStr) -> Result<(), RenameError> {
    for number in 1..=100 {
        let spare = spare_name(from.to_bytes(), number);
        match sys::rename(directory, from, directory, &spare).map_err(classify) {
            Err(RenameError::Exists) => continue,
            first => first?,
        }
        let Err(error) = sys::rename(directory, &spare, directory, to).map_err(classify) else {
            return Ok(());
        };
        return match sys::rename(directory, &spare, directory, from) {
            Ok(()) => Err(error),
            Err(error) => Err(RenameError::LeftAs { spare: OsString::from_vec(spare.into_bytes()), error }),
        };
    }
    Err(RenameError::Exists)
}

/// `<name>.renaming`, or with a number from the second on, the name cut where the whole would pass
/// what FAT and exFAT take: 255 UTF-16 units.
#[cfg(target_os = "linux")]
fn spare_name(name: &[u8], number: u32) -> CString {
    let ending = if number == 1 { ".renaming".into() } else { format!(".renaming{number}") };
    let room = 255 - ending.len();
    let kept = match std::str::from_utf8(name) {
        Ok(text) => {
            let mut units = 0;
            let fits = |&(_, c): &(usize, char)| {
                units += c.len_utf16();
                units <= room
            };
            text.char_indices().take_while(fits).last().map_or(0, |(at, c)| at + c.len_utf8())
        }
        Err(_) => name.len().min(room),
    };
    CString::new([&name[..kept], ending.as_bytes()].concat()).expect("a name from a C string")
}

/// Whether the file system of `directory` must not be given `name` for a new item: a new file or
/// folder, or a new name. FAT and exFAT refuse some characters with `EINVAL`, which a rename that
/// does not replace also answers for other reasons, and they drop dots at a name's end (FAT refuses a
/// space there), so that the item would get another name than the one asked for. Read in
/// `fs/fat/namei_vfat.c` and `fs/exfat`.
///
/// NTFS takes all of them, and Windows then cannot open, rename or delete the item. The driver's
/// option that refuses them (`windows_names`) is not set: it removes the old file of a save before it
/// looks at the name. So the rule is made here, with the names of old devices (`aux`, `con.txt`,
/// `com1`, `nul`, ...), which count there alone: FAT and exFAT took them on Linux 7.0 (the check of
/// the sticks asks each time). Older kernels' FAT was not tried.
pub(crate) fn is_refused(directory: libc::c_int, name: &CStr) -> bool {
    #[cfg(target_os = "linux")]
    {
        let name = name.to_bytes();
        let is_text = std::str::from_utf8(name).is_ok();
        // NTFS has the longest list: what it takes, the others do.
        if is_text && !windows_refuses(held::NTFS, name) {
            return false;
        }
        let Ok(file_system @ (held::MSDOS | held::EXFAT | held::NTFS)) = sys::file_system(directory) else {
            return false;
        };
        // A name that is not text is for the mount to take or not.
        windows_refuses(file_system, name) || (!is_text && takes_text_only(directory))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (directory, name);
        false
    }
}

/// The rule of [`is_refused`] by the volume's type, for names that are text or not.
#[cfg(target_os = "linux")]
pub(crate) fn windows_refuses(file_system: u32, name: &[u8]) -> bool {
    if !matches!(file_system, held::MSDOS | held::EXFAT | held::NTFS) {
        return false;
    }
    // exFAT keeps a space at the end.
    name.iter().any(|&b| b < 0x20 || br#"*?<>|":\"#.contains(&b))
        || name.ends_with(b".")
        || (file_system != held::EXFAT && name.ends_with(b" "))
        || (file_system == held::NTFS && is_device(name))
}

/// Whether Windows reads `name` as one of its old devices: `CON`, `PRN`, `AUX`, `NUL`, `COM1` to
/// `COM9` and `LPT1` to `LPT9`, in any case, also with an ending.
#[cfg(target_os = "linux")]
fn is_device(name: &[u8]) -> bool {
    let stem = name.split(|&b| b == b'.').next().unwrap_or_default().trim_ascii_end().to_ascii_uppercase();
    matches!(stem.as_slice(), b"CON" | b"PRN" | b"AUX" | b"NUL" | [b'C', b'O', b'M', b'1'..=b'9'] | [b'L', b'P', b'T', b'1'..=b'9'])
}

/// [`is_refused`] for an item that keeps a name it has: moved, put in the Trash or put back. One that
/// has such a name on NTFS stays as usable as it was; FAT and exFAT have none.
fn is_refused_as_kept(directory: libc::c_int, name: &CStr) -> bool {
    #[cfg(target_os = "linux")]
    if matches!(sys::file_system(directory), Ok(held::NTFS)) {
        return false;
    }
    is_refused(directory, name)
}

/// What is kept free on NTFS beside the text that a save writes: a save also takes a new record in
/// the volume's table of files, which grows in pieces when it is full, a larger index for the folder,
/// and the rounding of each to whole clusters, of up to 2 MB.
#[cfg(target_os = "linux")]
const ROOM_TO_SPARE: u64 = 8 << 20;

/// Whether a volume has the room for a save over files.
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Room {
    Enough,
    Short,
    /// The volume did not say: not to be taken for enough.
    Unknown,
}

/// Whether the volume of `folder` has the room to save over files of `replaced` bytes there. Asked for
/// NTFS alone: with no room left at all, its driver can lose the old file of a rename that replaces
/// (T2479). Any other answers `Enough`. It is no promise: another program can take the last room
/// after the look. What is written is not known either: the files that are replaced stand in for it.
#[cfg(target_os = "linux")]
pub(crate) fn room_to_save_over(folder: libc::c_int, replaced: u64) -> Room {
    match sys::file_system(folder) {
        Ok(held::NTFS) => room_in(free_bytes(folder), replaced),
        Ok(_) => Room::Enough,
        Err(_) => Room::Unknown,
    }
}

/// [`room_to_save_over`] on NTFS, given what the volume says is free.
#[cfg(target_os = "linux")]
pub(crate) fn room_in(free: Option<u64>, replaced: u64) -> Room {
    match free {
        None => Room::Unknown,
        Some(free) if free >= replaced.saturating_add(ROOM_TO_SPARE) => Room::Enough,
        Some(_) => Room::Short,
    }
}

/// What a person's program can still write on the volume of `fd`.
#[cfg(target_os = "linux")]
fn free_bytes(fd: libc::c_int) -> Option<u64> {
    let mut stat = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: `fstatvfs` writes one `statvfs` to the pointer, or fails.
    if unsafe { libc::fstatvfs(fd, stat.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: the call succeeded, so it is filled.
    let stat = unsafe { stat.assume_init() };
    // A volume of no size says nothing of itself.
    (stat.f_blocks > 0).then(|| stat.f_bavail.saturating_mul(stat.f_frsize))
}

/// Whether the mount of `directory` reads names as UTF-8, and so takes none that is not text. Its
/// options say it (`utf8`, or exFAT's `iocharset=utf8`); a look does not: FAT answers that no such
/// item is there.
#[cfg(target_os = "linux")]
fn takes_text_only(directory: libc::c_int) -> bool {
    let (Ok(mount), Ok(mounts)) = (held::mount_of(directory), std::fs::read("/proc/self/mountinfo")) else {
        return false;
    };
    let mount = mount.to_string();
    // A line begins with the mount's number and ends with the file system's options.
    let line = String::from_utf8_lossy(&mounts);
    let options = line.lines().find(|l| l.split(' ').next() == Some(&mount)).and_then(|l| l.rsplit(' ').next());
    options.is_some_and(|o| o.split(',').any(|o| o == "utf8" || o == "iocharset=utf8"))
}

/// What a path from an open directory leads to, with a link at its end not followed.
fn stat_at(directory: libc::c_int, path: &CStr) -> io::Result<libc::stat> {
    let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
    // SAFETY: the path is NUL-terminated and lives through the call, which writes one `stat` to the
    // pointer or fails.
    if unsafe { libc::fstatat(directory, path.as_ptr(), stat.as_mut_ptr(), libc::AT_SYMLINK_NOFOLLOW) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call succeeded, so it is filled.
    Ok(unsafe { stat.assume_init() })
}

/// The name as the system takes it, if it is one entry's.
fn entry_name(name: &OsStr) -> Option<CString> {
    let bytes = name.as_bytes();
    if matches!(bytes, b"" | b"." | b"..") || bytes.contains(&b'/') {
        return None;
    }
    // None for a name that holds a NUL byte.
    CString::new(bytes).ok()
}

/// What a system error from the call means.
fn classify(e: io::Error) -> RenameError {
    match e.raw_os_error() {
        Some(libc::EEXIST) => RenameError::Exists,
        Some(libc::ENOENT) => RenameError::Missing,
        Some(code) if sys::UNSUPPORTED.contains(&code) => RenameError::Unsupported,
        _ => RenameError::Other(e),
    }
}

#[cfg(target_os = "linux")]
mod sys {
    use std::ffi::CStr;
    use std::io;

    /// `EINVAL`: the file system does not take the flag. The names, checked before, rule out the
    /// call's other reasons for it within one directory; between two, `moving.rs` tells a folder
    /// moved into itself apart. `ENOSYS`: a kernel without the call, or a filter that refuses it.
    /// `EOPNOTSUPP`: a file system that says so.
    pub const UNSUPPORTED: &[i32] = &[libc::EINVAL, libc::ENOSYS, libc::EOPNOTSUPP];

    /// `RENAME_NOREPLACE`, from `<linux/fs.h>`; not in the libc crate for Linux.
    const RENAME_NOREPLACE: libc::c_uint = 1;

    /// `SMB2_SUPER_MAGIC` and `CIFS_SUPER_MAGIC`, from `<linux/magic.h>`: the file systems that take
    /// the flag and pass on a rename that replaces (the module's documentation).
    pub const REPLACING: [u32; 2] = [0xFE53_4D42, 0xFF53_4D42];

    pub fn rename(from_fd: libc::c_int, from: &CStr, to_fd: libc::c_int, to: &CStr) -> io::Result<()> {
        rename_on(file_system(to_fd)?, from_fd, from, to_fd, to)
    }

    /// The type of the file system that `fd` is on.
    pub fn file_system(fd: libc::c_int) -> io::Result<u32> {
        let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
        // SAFETY: `fstatfs` writes one `statfs` to the pointer, or fails.
        if unsafe { libc::fstatfs(fd, stat.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the call succeeded, so it is filled. The types are 32-bit numbers in a wider field.
        Ok(unsafe { stat.assume_init() }.f_type as u32)
    }

    /// `file_system` is the type of the one that `to_fd` is on. Between two volumes the kernel
    /// refuses before it asks either, so only a rename within such a file system is refused here.
    pub fn rename_on(file_system: u32, from_fd: libc::c_int, from: &CStr, to_fd: libc::c_int, to: &CStr) -> io::Result<()> {
        if REPLACING.contains(&file_system) && super::stat_at(from_fd, c".")?.st_dev == super::stat_at(to_fd, c".")?.st_dev {
            return Err(io::Error::from_raw_os_error(libc::EOPNOTSUPP));
        }
        // SAFETY: both names are NUL-terminated and live through the call; the descriptors are
        // borrowed by the caller for the call's length. The call reads them and changes nothing but
        // the directories.
        let r = unsafe { libc::renameat2(from_fd, from.as_ptr(), to_fd, to.as_ptr(), RENAME_NOREPLACE) };
        if r == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }
}

#[cfg(target_vendor = "apple")]
mod sys {
    use std::ffi::CStr;
    use std::io;

    /// rename(2): `ENOTSUP` when the volume does not take `RENAME_EXCL`.
    pub const UNSUPPORTED: &[i32] = &[libc::ENOTSUP, libc::EOPNOTSUPP];

    pub fn rename(from_fd: libc::c_int, from: &CStr, to_fd: libc::c_int, to: &CStr) -> io::Result<()> {
        // A name to itself: the call succeeds and changes nothing. Answered as Linux does.
        let is_itself = from == to && {
            let (a, b) = (super::stat_at(from_fd, c".")?, super::stat_at(to_fd, c".")?);
            (a.st_dev, a.st_ino) == (b.st_dev, b.st_ino)
        };
        // SAFETY: as for Linux's: both names are NUL-terminated and live through the call, and
        // the descriptors are borrowed for it.
        let r = unsafe { libc::renameatx_np(from_fd, from.as_ptr(), to_fd, to.as_ptr(), libc::RENAME_EXCL) };
        if r != 0 {
            return Err(io::Error::last_os_error());
        }
        if is_itself { Err(io::Error::from_raw_os_error(libc::EEXIST)) } else { Ok(()) }
    }
}

#[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
mod sys {
    use std::ffi::CStr;
    use std::io;

    pub const UNSUPPORTED: &[i32] = &[libc::ENOSYS];

    /// No call with the guarantee is bound here: answered as unsupported, never a plain rename.
    pub fn rename(_from_fd: libc::c_int, _from: &CStr, _to_fd: libc::c_int, _to: &CStr) -> io::Result<()> {
        Err(io::Error::from_raw_os_error(libc::ENOSYS))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::{Read, Write};
    use std::os::fd::AsFd;
    use std::os::unix::ffi::OsStringExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

    #[cfg(target_os = "linux")]
    #[test]
    fn a_second_name_stays_within_what_a_stick_takes() {
        let spare = |name: &str, number| super::spare_name(name.as_bytes(), number).into_string().unwrap();
        assert_eq!(spare("a.txt", 1), "a.txt.renaming");
        assert_eq!(spare("a.txt", 2), "a.txt.renaming2");
        for (name, number) in [("x".repeat(255), 1), ("é".repeat(255), 12), ("\u{1F600}".repeat(127), 1)] {
            let spare = spare(&name, number);
            let units = spare.encode_utf16().count();
            assert!((254..=255).contains(&units), "{units}");
            assert!(spare.contains(".renaming"));
        }
    }

    /// A fresh folder under the system's temporary folder (`TMPDIR`), removed when dropped: never
    /// a person's files.
    pub(super) struct Scratch(PathBuf);

    impl Scratch {
        pub(super) fn new(tag: &str) -> Scratch {
            Scratch::within(&std::env::temp_dir(), tag)
        }

        pub(super) fn within(parent: &Path, tag: &str) -> Scratch {
            static N: AtomicU32 = AtomicU32::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            let p = parent.join(format!("kit-fs-{tag}-{}-{n}", std::process::id()));
            fs::create_dir(&p).expect("the scratch folder");
            Scratch(p)
        }

        pub(super) fn dir(&self) -> File {
            File::open(&self.0).expect("the scratch folder opens")
        }

        pub(super) fn path(&self, name: &[u8]) -> PathBuf {
            self.0.join(OsStr::from_bytes(name))
        }

        pub(super) fn write(&self, name: &[u8], content: &str) {
            File::create_new(self.path(name)).unwrap().write_all(content.as_bytes()).unwrap();
        }

        pub(super) fn read(&self, name: &[u8]) -> Option<String> {
            let mut s = String::new();
            File::open(self.path(name)).ok()?.read_to_string(&mut s).ok()?;
            Some(s)
        }

        pub(super) fn names(&self) -> Vec<Vec<u8>> {
            let mut v: Vec<Vec<u8>> = fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().into_vec()).collect();
            v.sort();
            v
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The volumes of FAT and exFAT that a runner mounts (tests/ci/fs-volumes.sh), none elsewhere.
    pub(super) fn sticks() -> Vec<PathBuf> {
        let list = std::env::var_os("KIT_FS_STICKS").unwrap_or_default();
        std::env::split_paths(&list).filter(|p| !p.as_os_str().is_empty()).collect()
    }

    /// Folders to check in, one for each volume at hand that gives identities: the temporary folder,
    /// the memory file system, this workspace's build folder, and those in `KIT_FS_VOLUMES` (a list
    /// as in `PATH`), which must give them.
    pub(super) fn volumes() -> Vec<PathBuf> {
        let mut found = Vec::new();
        for path in [std::env::temp_dir(), "/dev/shm".into(), Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")] {
            if File::open(&path).is_ok_and(|d| identify_entries(d.as_fd(), [""; 0]).directory.is_ok()) {
                found.push(path);
            }
        }
        for path in std::env::var_os("KIT_FS_VOLUMES").iter().flat_map(|v| std::env::split_paths(v).collect::<Vec<_>>()) {
            let d = File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            identify_entries(d.as_fd(), [""; 0]).directory.unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            found.push(path);
        }
        assert!(!found.is_empty(), "no volume here gives identities");
        found
    }

    fn rename(s: &Scratch, from: &[u8], to: &[u8]) -> Result<(), RenameError> {
        rename_without_replacing(s.dir().as_fd(), OsStr::from_bytes(from), OsStr::from_bytes(to))
    }

    #[test]
    fn renames_a_file() {
        let s = Scratch::new("file");
        s.write(b"a.txt", "a");
        rename(&s, b"a.txt", b"b.txt").unwrap();
        assert_eq!(s.names(), vec![b"b.txt".to_vec()]);
        assert_eq!(s.read(b"b.txt").as_deref(), Some("a"));
    }

    #[test]
    fn renames_a_folder_with_its_content() {
        let s = Scratch::new("folder");
        fs::create_dir(s.path(b"old")).unwrap();
        fs::write(s.path(b"old").join("inner"), "x").unwrap();
        rename(&s, b"old", b"new").unwrap();
        assert_eq!(s.names(), vec![b"new".to_vec()]);
        assert_eq!(fs::read_to_string(s.path(b"new").join("inner")).unwrap(), "x");
    }

    #[test]
    fn an_existing_file_is_kept_and_named() {
        let s = Scratch::new("exists-file");
        s.write(b"a", "mine");
        s.write(b"b", "theirs");
        assert!(matches!(rename(&s, b"a", b"b"), Err(RenameError::Exists)));
        assert_eq!(s.read(b"a").as_deref(), Some("mine"));
        assert_eq!(s.read(b"b").as_deref(), Some("theirs"));
    }

    #[test]
    fn an_existing_folder_is_kept_and_named() {
        let s = Scratch::new("exists-folder");
        // An empty folder is what a plain rename of a folder replaces silently.
        fs::create_dir(s.path(b"a")).unwrap();
        fs::write(s.path(b"a").join("inner"), "mine").unwrap();
        fs::create_dir(s.path(b"b")).unwrap();
        assert!(matches!(rename(&s, b"a", b"b"), Err(RenameError::Exists)));
        assert_eq!(fs::read_to_string(s.path(b"a").join("inner")).unwrap(), "mine");
        assert!(s.path(b"b").is_dir());
        assert_eq!(fs::read_dir(s.path(b"b")).unwrap().count(), 0);
        // A file over a folder, and a folder over a file.
        s.write(b"f", "file");
        assert!(matches!(rename(&s, b"f", b"b"), Err(RenameError::Exists)));
        assert!(matches!(rename(&s, b"a", b"f"), Err(RenameError::Exists)));
        assert_eq!(s.read(b"f").as_deref(), Some("file"));
    }

    #[test]
    fn the_same_name_and_a_hard_link_are_existing() {
        let s = Scratch::new("same");
        s.write(b"a", "a");
        assert!(matches!(rename(&s, b"a", b"a"), Err(RenameError::Exists)));
        // A plain rename between two links of one file succeeds and does nothing.
        fs::hard_link(s.path(b"a"), s.path(b"b")).unwrap();
        assert!(matches!(rename(&s, b"a", b"b"), Err(RenameError::Exists)));
        assert_eq!(s.names(), vec![b"a".to_vec(), b"b".to_vec()]);
    }

    #[test]
    fn a_link_is_renamed_not_followed() {
        let s = Scratch::new("link");
        std::os::unix::fs::symlink("nowhere", s.path(b"l")).unwrap();
        rename(&s, b"l", b"m").unwrap();
        assert_eq!(fs::read_link(s.path(b"m")).unwrap(), Path::new("nowhere"));
        // A dangling link under the new name is an item all the same.
        s.write(b"x", "x");
        assert!(matches!(rename(&s, b"x", b"m"), Err(RenameError::Exists)));
    }

    #[test]
    fn a_missing_source() {
        let s = Scratch::new("missing");
        s.write(b"b", "b");
        // Missing also when the new name is taken.
        for to in [b"c", b"b"] {
            let result = rename(&s, b"a", to);
            assert!(matches!(result, Err(RenameError::Missing)), "{result:?}");
        }
        assert_eq!(s.names(), vec![b"b".to_vec()]);
    }

    /// Linux only: the Mac's file systems refuse a name that is not UTF-8.
    #[cfg(target_os = "linux")]
    #[test]
    fn names_that_are_not_text_are_kept_as_given() {
        let s = Scratch::new("bytes");
        let raw: &[u8] = b"caf\xe9 \xff\xfe.txt";
        let other: &[u8] = b"\x80\x81";
        s.write(raw, "r");
        rename(&s, raw, other).unwrap();
        assert_eq!(s.names(), vec![other.to_vec()]);
        rename(&s, other, raw).unwrap();
        assert_eq!(s.names(), vec![raw.to_vec()]);
        s.write(other, "o");
        assert!(matches!(rename(&s, raw, other), Err(RenameError::Exists)));
        assert_eq!(s.read(raw).as_deref(), Some("r"));
        assert_eq!(s.read(other).as_deref(), Some("o"));
    }

    #[test]
    fn a_name_that_is_not_one_entry_is_refused_before_any_call() {
        let s = Scratch::new("refused");
        fs::create_dir(s.path(b"sub")).unwrap();
        s.write(b"a", "a");
        let bad: [&[u8]; 7] = [b"", b".", b"..", b"sub/a", b"/a", b"a/", b"a\0b"];
        for b in bad {
            assert!(matches!(rename(&s, b, b"z"), Err(RenameError::InvalidName(Which::Source))), "{:?}", OsStr::from_bytes(b));
            assert!(matches!(rename(&s, b"a", b), Err(RenameError::InvalidName(Which::Destination))), "{:?}", OsStr::from_bytes(b));
        }
        // The refused "sub/a" would have moved the file into the folder: nothing moved.
        assert_eq!(s.names(), vec![b"a".to_vec(), b"sub".to_vec()]);
        assert_eq!(fs::read_dir(s.path(b"sub")).unwrap().count(), 0);
        // The source's name is checked first.
        assert!(matches!(rename(&s, b"..", b"."), Err(RenameError::InvalidName(Which::Source))));
    }

    #[test]
    fn the_directory_given_is_the_one_used() {
        let s = Scratch::new("handle");
        fs::create_dir(s.path(b"d")).unwrap();
        fs::write(s.path(b"d").join("a"), "a").unwrap();
        let d = File::open(s.path(b"d")).unwrap();
        // The folder moves after it was opened: the handle still names it.
        fs::rename(s.path(b"d"), s.path(b"e")).unwrap();
        rename_without_replacing(d.as_fd(), OsStr::new("a"), OsStr::new("b")).unwrap();
        assert!(s.path(b"e").join("b").exists());
        // A handle on a file is no directory.
        let f = File::open(s.path(b"e").join("b")).unwrap();
        match rename_without_replacing(f.as_fd(), OsStr::new("b"), OsStr::new("c")) {
            Err(RenameError::Other(e)) => assert_eq!(e.raw_os_error(), Some(libc::ENOTDIR)),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_name_created_meanwhile_is_never_replaced() {
        let s = Scratch::new("race");
        let dir = s.dir();
        race(&s, &s, || match rename_without_replacing(dir.as_fd(), OsStr::new("src"), OsStr::new("dst")) {
            Ok(()) => Ok(true),
            Err(RenameError::Exists) => Ok(false),
            Err(e) => Err(e.to_string()),
        });
    }

    /// `rename` takes `src` of `s` to `dst` of `d` (true), or says that `dst` exists (false).
    /// Another writer creates `dst` while the renames run: never a replaced item, never a lost one.
    /// Each round the two start together, one of them held back by a few steps, so that each comes
    /// first in many rounds, and close to the other in many more.
    pub(super) fn race(s: &Scratch, d: &Scratch, rename: impl Fn() -> Result<bool, String>) {
        const ROUNDS: usize = 4000;
        let dst = d.path(b"dst");
        // The round that may start, and the round the creator has finished (1 and up).
        let (go, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let created = AtomicUsize::new(0);
        let wait_for = |a: &AtomicUsize, round| {
            while a.load(Ordering::Acquire) != round {
                std::thread::yield_now();
            }
        };
        // The yield lets the other side come first on a machine with one processor.
        let hold_back = |steps: usize| {
            if steps > 0 {
                std::thread::yield_now();
            }
            (0..steps).for_each(|_| std::hint::spin_loop());
        };
        // Which side is held back, and how long, changes from round to round.
        let steps = |round: usize, side: usize| if round % 2 == side { (round / 2 % 100) * 20 } else { 0 };
        let (mut renamed, mut kept) = (0, 0);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                for round in 1..=ROUNDS {
                    wait_for(&go, round);
                    hold_back(steps(round, 0));
                    // A failure here is told by `created`: a panic would leave the other side waiting.
                    if let Ok(mut f) = File::create_new(&dst)
                        && f.write_all(format!("theirs {round}").as_bytes()).is_ok()
                    {
                        created.store(round, Ordering::Release);
                    }
                    done.store(round, Ordering::Release);
                }
            });
            // The first round that went wrong; the rounds go on, so that the creator ends.
            let mut wrong = None;
            for round in 1..=ROUNDS {
                s.write(b"src", &format!("source {round}"));
                go.store(round, Ordering::Release);
                hold_back(steps(round, 1));
                let result = rename();
                wait_for(&done, round);
                let is_created = created.load(Ordering::Acquire) == round;
                let (src, dst) = (s.read(b"src"), d.read(b"dst"));
                let (mine, theirs) = (Some(format!("source {round}")), Some(format!("theirs {round}")));
                let is_right = match result {
                    // The rename came first: the creator found the name taken.
                    Ok(true) => {
                        renamed += 1;
                        !is_created && src.is_none() && dst == mine
                    }
                    // The creator came first: both items are there, each with its own content.
                    Ok(false) => {
                        kept += 1;
                        is_created && src == mine && dst == theirs
                    }
                    Err(_) => false,
                };
                if !is_right {
                    wrong.get_or_insert(format!("round {round}: {result:?}, created: {is_created}, src: {src:?}, dst: {dst:?}"));
                }
                for folder in [s, d] {
                    for n in folder.names() {
                        fs::remove_file(folder.path(&n)).unwrap();
                    }
                }
            }
            assert_eq!(wrong, None);
        });
        println!("{ROUNDS} rounds: the rename came first in {renamed}, the other writer in {kept}");
        // Otherwise the two never met and nothing was checked.
        assert!(renamed > 0 && kept > 0, "renamed {renamed}, kept {kept}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn windows_names_by_the_kind_of_volume() {
        const EXT4: u32 = 0xEF53;
        let refused = |file_system, name: &str| windows_refuses(file_system, name.as_bytes());
        for name in ["what?.txt", "a*b", "a<b", "a>b", "a|b", "a\"b", "a:b", "a\\b", "a\tb", "end.", "end"] {
            assert_eq!(refused(held::NTFS, name), name != "end", "{name}");
            assert_eq!(refused(held::MSDOS, name), name != "end", "{name}");
            assert_eq!(refused(held::EXFAT, name), name != "end", "{name}");
            assert!(!refused(EXT4, name), "{name}");
        }
        assert!(refused(held::NTFS, "end ") && refused(held::MSDOS, "end ") && !refused(held::EXFAT, "end "));
        for name in ["CON", "con", "Con.txt", "con .tar.gz", "PRN", "AUX", "nul.log", "COM1", "com9.txt", "LPT1", "lpt9"] {
            assert!(refused(held::NTFS, name), "{name}");
            assert!(!refused(held::MSDOS, name) && !refused(held::EXFAT, name) && !refused(EXT4, name), "{name}");
        }
        for name in ["COM0", "LPT0", "COM10", "console", "cons", "a.con", ".con", "nully.txt"] {
            assert!(!refused(held::NTFS, name), "{name}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn room_is_more_than_what_is_replaced() {
        assert_eq!(room_in(Some(ROOM_TO_SPARE + 10), 10), Room::Enough);
        assert_eq!(room_in(Some(ROOM_TO_SPARE + 9), 10), Room::Short);
        assert_eq!(room_in(Some(u64::MAX - 1), u64::MAX), Room::Short);
        assert_eq!(room_in(None, 0), Room::Unknown);
        // Not asked of another kind of volume.
        let s = Scratch::new("room");
        assert_eq!(room_to_save_over(s.dir().as_raw_fd(), u64::MAX), Room::Enough);
    }

    /// On a real NTFS volume that a runner mounts (tests/ci/fs-volumes.sh): small, so that it can be filled.
    /// The kind of the volume, the rules that go by it and what it says of its room.
    #[cfg(target_os = "linux")]
    #[test]
    fn on_ntfs() {
        let Some(volume) = std::env::var_os("KIT_FS_NTFS") else { return };
        let path = PathBuf::from(volume).join("kit");
        _ = fs::remove_dir_all(&path);
        fs::create_dir(&path).unwrap();
        let folder = File::open(&path).unwrap();
        let fd = folder.as_raw_fd();
        assert_eq!(sys::file_system(fd).unwrap(), held::NTFS, "the type of an NTFS volume");

        let name = OsStr::new;
        for bad in ["what?.txt", "con.txt", "end."] {
            let made = create_folder(folder.as_fd(), name(bad), 0o700);
            assert!(matches!(made, Err(CreateFolderError::NameRefused)), "{bad}: {made:?}");
        }
        // Nothing is held here: a good name is the caller's to make.
        assert!(matches!(create_folder(folder.as_fd(), name("good"), 0o700), Err(CreateFolderError::Unsupported)));
        fs::write(path.join("a"), "a").unwrap();
        let renamed = rename_without_replacing(folder.as_fd(), name("a"), name("a?"));
        assert!(matches!(renamed, Err(RenameError::NameRefused(Which::Destination))), "{renamed:?}");
        let moved = move_without_replacing(folder.as_fd(), name("a"), None, folder.as_fd(), name("nul"));
        assert!(matches!(moved, Err(MoveError::NameRefused(Which::Destination))), "{moved:?}");

        // One that has such a name already: moved, put in the Trash and back, renamed to a good one, deleted.
        fs::write(path.join("old?.txt"), "old").unwrap();
        let other = path.join("other");
        fs::create_dir(&other).unwrap();
        let other_folder = File::open(&other).unwrap();
        move_without_replacing(folder.as_fd(), name("old?.txt"), None, other_folder.as_fd(), name("old?.txt")).unwrap();
        for part in ["trash", "trash/files", "trash/info"] {
            fs::create_dir(path.join(part)).unwrap();
        }
        fs::write(path.join("trash/files/old?.txt"), "an earlier one").unwrap();
        let trash = File::open(path.join("trash")).unwrap();
        let there = move_to_trash(other_folder.as_fd(), name("old?.txt"), None, trash.as_fd(), name("other/old?.txt"), "2026-01-01T00:00:00").unwrap();
        assert_ne!(there, "old?.txt", "the name was taken");
        put_back(trash.as_fd(), &there, None, other_folder.as_fd(), name("old?.txt")).unwrap();
        rename_without_replacing(other_folder.as_fd(), name("old?.txt"), name("good.txt")).unwrap();
        fs::write(path.join("end."), "x").unwrap();
        fs::remove_file(path.join("end.")).unwrap();

        // Room: enough on the empty volume, none once it is filled, and enough again.
        assert_eq!(room_to_save_over(fd, 1), Room::Enough);
        let fill = path.join("fill");
        let mut file = File::create(&fill).unwrap();
        let chunk = vec![1; 1 << 20];
        while file.write_all(&chunk).is_ok() {}
        _ = file.sync_all();
        let full = room_to_save_over(fd, 1);
        println!("on ntfs: full {full:?}, free {:?}", free_bytes(fd));
        assert_eq!(full, Room::Short);
        drop(file);
        fs::remove_file(&fill).unwrap();
        folder.sync_all().unwrap();
        assert_eq!(room_to_save_over(fd, 1), Room::Enough);
        fs::remove_dir_all(&path).unwrap();
    }

    #[test]
    fn errors_name_no_path() {
        for e in [
            RenameError::Exists,
            RenameError::Missing,
            RenameError::Unsupported,
            RenameError::InvalidName(Which::Source),
            RenameError::InvalidName(Which::Destination),
            RenameError::Other(io::Error::from_raw_os_error(libc::EACCES)),
        ] {
            assert!(!e.to_string().contains('/'), "{e}");
        }
    }

    /// No check can mount a share: the type is given here, over a folder where the rename would work.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_share_that_would_replace_is_refused_before_anything_is_tried() {
        let s = Scratch::new("share");
        s.write(b"a", "a");
        let dir = s.dir();
        for kind in sys::REPLACING {
            let result = sys::rename_on(kind, dir.as_raw_fd(), c"a", dir.as_raw_fd(), c"b").map_err(classify);
            assert!(matches!(result, Err(RenameError::Unsupported)), "{kind:x}: {result:?}");
            assert_eq!(s.names(), vec![b"a".to_vec()]);
        }
        const BTRFS: u32 = 0x9123_683E;
        sys::rename_on(BTRFS, dir.as_raw_fd(), c"a", dir.as_raw_fd(), c"b").unwrap();
        assert_eq!(s.names(), vec![b"b".to_vec()]);
    }

    #[test]
    fn the_system_errors_mean_what_they_say() {
        let of = |code| classify(io::Error::from_raw_os_error(code));
        assert!(matches!(of(libc::EEXIST), RenameError::Exists));
        assert!(matches!(of(libc::ENOENT), RenameError::Missing));
        assert!(matches!(of(libc::EACCES), RenameError::Other(_)));
        #[cfg(target_os = "linux")]
        for code in [libc::EINVAL, libc::ENOSYS, libc::EOPNOTSUPP] {
            assert!(matches!(of(code), RenameError::Unsupported), "{code}");
        }
        #[cfg(target_vendor = "apple")]
        for code in [libc::ENOTSUP, libc::EOPNOTSUPP] {
            assert!(matches!(of(code), RenameError::Unsupported), "{code}");
        }
    }
}
