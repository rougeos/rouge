//! Moving an entry of one open directory to another, only if its name is free there
//! (packages/fs/README.md). The call, and the promise of each file system, are the rename's
//! (`fs.rs`), given two directories. It never copies and deletes: between two volumes it answers
//! [`MoveError::OtherVolume`], and the rest is the app's.
//!
//! Nothing is looked at before the call, but the entry's identity where the app says which item it
//! means. The system moves by name, so an item that takes the name between that look and the call is
//! moved. After a refusal whose error has two meanings, a look at the directories tells which one it
//! was:
//!
//! - `EINVAL`: a folder moved into itself, or on Linux a file system that does not take the flag.
//! - `ENOENT`: no such entry, or a destination directory that was itself removed.
//!
//! If they change in that moment the reason named can be the other one. Nothing was moved in
//! either case.
//!
//! `EXDEV` is wider than another disk. Linux gives it for two mounts, even of one file system, and
//! btrfs for two subvolumes. It is decided before the names are looked at when the mounts differ, so
//! it is also the answer for an entry that is not there.

use std::ffi::{CStr, CString, OsStr};
use std::fmt;
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd};

use super::{Identity, IdentityError, Item, Still, Which, entry_name, identify_entries, is_refused, is_refused_as_kept, stat_at, sys};

/// Why an entry was not moved. Nothing was changed in each case.
#[derive(Debug)]
pub enum MoveError {
    /// The destination has an item of that name: it and the entry are both as they were.
    Exists,
    /// The source has no entry of that name (or the source directory itself was removed).
    Missing,
    /// The entry of that name is not the item asked for, or nothing proves that it is.
    OtherItem,
    /// The two directories are not on one volume, or not reached through one mount.
    OtherVolume,
    /// The entry is a folder, and the destination is that folder or inside it.
    IntoItself,
    /// This file system cannot promise a move that does not replace; nothing was tried.
    Unsupported,
    /// The name is not a single entry's: refused before any call.
    InvalidName(Which),
    /// The destination's file system does not take such a name; nothing was tried.
    NameRefused(Which),
    /// The system refused for another reason (no permission, a read-only file system, a destination
    /// directory that was removed, ...): its own error, which names no path.
    Other(io::Error),
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoveError::Exists => f.write_str("the destination has an item with that name"),
            MoveError::Missing => f.write_str("the item to move is not there"),
            MoveError::OtherItem => f.write_str("the item of that name is another one"),
            MoveError::OtherVolume => f.write_str("the destination is on another volume"),
            MoveError::IntoItself => f.write_str("a folder cannot be moved into itself"),
            MoveError::Unsupported => f.write_str("this file system cannot promise a move that does not replace"),
            MoveError::InvalidName(Which::Source) => f.write_str("the name in the source is not a single entry's name"),
            MoveError::InvalidName(Which::Destination) => f.write_str("the name in the destination is not a single entry's name"),
            MoveError::NameRefused(_) => f.write_str("the destination's file system does not take such a name"),
            MoveError::Other(e) => write!(f, "the move failed: {e}"),
        }
    }
}

impl std::error::Error for MoveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            MoveError::Other(e) => Some(e),
            _ => None,
        }
    }
}

/// Moves the entry `from` of `from_directory` to `to_directory`, as `to`, only if no entry is named
/// `to` there; one call of the system's, so that no item can appear under `to` between a check and
/// the move. Both names are single entries, compared and passed as their bytes. Given `item`, only if
/// `from` is still that item just before the call.
pub fn move_without_replacing(
    from_directory: BorrowedFd<'_>,
    from: &OsStr,
    item: Option<Item<'_>>,
    to_directory: BorrowedFd<'_>,
    to: &OsStr,
) -> Result<(), MoveError> {
    move_as(from_directory, from, item, to_directory, to, from == to)
}

/// [`move_without_replacing`]; `is_kept` where the item only keeps or gets back a name that it had.
pub(super) fn move_as(
    from_directory: BorrowedFd<'_>,
    from: &OsStr,
    item: Option<Item<'_>>,
    to_directory: BorrowedFd<'_>,
    to: &OsStr,
    is_kept: bool,
) -> Result<(), MoveError> {
    let name = from;
    let from = entry_name(from).ok_or(MoveError::InvalidName(Which::Source))?;
    let to = entry_name(to).ok_or(MoveError::InvalidName(Which::Destination))?;
    match item {
        Some(Item::Identity(_)) => {
            is_item(from_directory, name, &identify_entries(from_directory, [name]).entries.pop().expect("one answer for one name"), item)?
        }
        // Held: compared by its number, which needs no identity.
        Some(Item::Held(held)) => is_held(held.is_at(from_directory, Some(name)))?,
        None => {}
    }
    let (from_directory, to_directory) = (from_directory.as_raw_fd(), to_directory.as_raw_fd());
    let is_refused = if is_kept { is_refused_as_kept } else { is_refused };
    if is_refused(to_directory, &to) {
        return Err(MoveError::NameRefused(Which::Destination));
    }
    sys::rename(from_directory, &from, to_directory, &to).map_err(|e| reason(e, from_directory, &from, to_directory))
}

/// Refuses an entry that is not there and, given `item`, one that is not proven to be it. `found`
/// is the identity of the entry `name` of `directory`.
pub(super) fn is_item(
    directory: BorrowedFd<'_>,
    name: &OsStr,
    found: &Result<Identity, IdentityError>,
    item: Option<Item<'_>>,
) -> Result<(), MoveError> {
    match (found, item) {
        (Err(IdentityError::Missing), _) => Err(MoveError::Missing),
        (_, None) => Ok(()),
        (Ok(found), Some(Item::Identity(item))) if found.as_bytes() == item => Ok(()),
        (_, Some(Item::Held(held))) => is_held(held.is_at(directory, Some(name))),
        _ => Err(MoveError::OtherItem),
    }
}

fn is_held(still: Still) -> Result<(), MoveError> {
    match still {
        Still::Same => Ok(()),
        Still::Missing => Err(MoveError::Missing),
        Still::Other | Still::Released => Err(MoveError::OtherItem),
        Still::Failed(e) => Err(MoveError::Other(e)),
    }
}

/// What a system error from the call means.
fn reason(e: io::Error, from_directory: libc::c_int, from: &CStr, to_directory: libc::c_int) -> MoveError {
    let source = || stat_at(from_directory, from);
    match e.raw_os_error() {
        Some(libc::EEXIST) => MoveError::Exists,
        Some(libc::EXDEV) => MoveError::OtherVolume,
        Some(libc::ENOENT) if source().is_err() => MoveError::Missing,
        Some(libc::EINVAL) => match source().and_then(|s| is_within(to_directory, &s)) {
            Ok(true) => MoveError::IntoItself,
            Ok(false) if sys::UNSUPPORTED.contains(&libc::EINVAL) => MoveError::Unsupported,
            // Not known: the system's own error says no more than that.
            _ => MoveError::Other(e),
        },
        Some(code) if sys::UNSUPPORTED.contains(&code) => MoveError::Unsupported,
        _ => MoveError::Other(e),
    }
}

/// Whether the open `directory` is `folder` or inside it, by going up from it to the root.
fn is_within(directory: libc::c_int, folder: &libc::stat) -> io::Result<bool> {
    let is_same = |a: &libc::stat, b: &libc::stat| (a.st_dev, a.st_ino) == (b.st_dev, b.st_ino);
    let mut path = String::from(".");
    let mut here = stat_at(directory, c".")?;
    while !is_same(&here, folder) {
        path.push_str("/..");
        let parent = stat_at(directory, &CString::new(path.as_str())?)?;
        // The root is its own parent.
        if is_same(&parent, &here) {
            return Ok(false);
        }
        here = parent;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Scratch, race};
    use super::*;
    use std::fs::{self, File};
    use std::os::fd::AsFd;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    /// The folders `Work` and `Archive` of a person, made up.
    fn folders(tag: &str) -> (Scratch, Scratch) {
        (Scratch::new(&format!("{tag}-work")), Scratch::new(&format!("{tag}-archive")))
    }

    fn move_entry(s: &Scratch, from: &[u8], d: &Scratch, to: &[u8]) -> Result<(), MoveError> {
        move_without_replacing(s.dir().as_fd(), OsStr::from_bytes(from), None, d.dir().as_fd(), OsStr::from_bytes(to))
    }

    #[test]
    fn moves_a_file_a_folder_with_its_content_and_a_link() {
        let (work, archive) = folders("move");
        work.write(b"Notes.txt", "notes");
        fs::create_dir(work.path(b"old")).unwrap();
        fs::write(work.path(b"old").join("inner"), "x").unwrap();
        std::os::unix::fs::symlink("nowhere", work.path(b"l")).unwrap();
        move_entry(&work, b"Notes.txt", &archive, b"Notes.txt").unwrap();
        move_entry(&work, b"old", &archive, b"new").unwrap();
        move_entry(&work, b"l", &archive, b"l").unwrap();
        assert!(work.names().is_empty());
        assert_eq!(archive.names(), vec![b"Notes.txt".to_vec(), b"l".to_vec(), b"new".to_vec()]);
        assert_eq!(archive.read(b"Notes.txt").as_deref(), Some("notes"));
        assert_eq!(fs::read_to_string(archive.path(b"new").join("inner")).unwrap(), "x");
        assert_eq!(fs::read_link(archive.path(b"l")).unwrap(), Path::new("nowhere"));
    }

    #[test]
    fn an_occupied_name_keeps_both_items() {
        let (work, archive) = folders("occupied");
        work.write(b"file", "mine");
        fs::create_dir(work.path(b"folder")).unwrap();
        fs::write(work.path(b"folder").join("inner"), "mine").unwrap();
        archive.write(b"file", "theirs");
        // An empty folder is what a plain rename of a folder replaces silently.
        fs::create_dir(archive.path(b"empty")).unwrap();
        // A dangling link is an item all the same.
        std::os::unix::fs::symlink("nowhere", archive.path(b"link")).unwrap();
        let taken: [&[u8]; 3] = [b"file", b"empty", b"link"];
        for to in taken {
            for result in [move_entry(&work, b"file", &archive, to), move_entry(&work, b"folder", &archive, to)] {
                assert!(matches!(result, Err(MoveError::Exists)), "{result:?}");
            }
        }
        assert_eq!(work.names(), vec![b"file".to_vec(), b"folder".to_vec()]);
        assert_eq!(work.read(b"file").as_deref(), Some("mine"));
        assert_eq!(fs::read_to_string(work.path(b"folder").join("inner")).unwrap(), "mine");
        assert_eq!(archive.names(), vec![b"empty".to_vec(), b"file".to_vec(), b"link".to_vec()]);
        assert_eq!(archive.read(b"file").as_deref(), Some("theirs"));
        assert_eq!(fs::read_dir(archive.path(b"empty")).unwrap().count(), 0);
        assert_eq!(fs::read_link(archive.path(b"link")).unwrap(), Path::new("nowhere"));
    }

    #[test]
    fn a_name_created_meanwhile_is_never_replaced() {
        let (work, archive) = folders("move-race");
        let (from, to) = (work.dir(), archive.dir());
        race(&work, &archive, || {
            match move_without_replacing(from.as_fd(), OsStr::new("src"), None, to.as_fd(), OsStr::new("dst")) {
                Ok(()) => Ok(true),
                Err(MoveError::Exists) => Ok(false),
                Err(e) => Err(e.to_string()),
            }
        });
    }

    /// Linux only: the Mac's file systems refuse a name that is not UTF-8.
    #[cfg(target_os = "linux")]
    #[test]
    fn names_that_are_not_text_are_kept_as_given() {
        let (work, archive) = folders("move-bytes");
        let raw: &[u8] = b"caf\xe9 \xff\xfe.txt";
        work.write(raw, "r");
        move_entry(&work, raw, &archive, raw).unwrap();
        assert_eq!(archive.names(), vec![raw.to_vec()]);
        work.write(b"\x80", "o");
        assert!(matches!(move_entry(&work, b"\x80", &archive, raw), Err(MoveError::Exists)));
        assert_eq!(archive.read(raw).as_deref(), Some("r"));
        assert_eq!(work.read(b"\x80").as_deref(), Some("o"));
    }

    #[test]
    fn a_folder_into_itself_or_below() {
        let s = Scratch::new("itself");
        fs::create_dir_all(s.path(b"a").join("b/c")).unwrap();
        fs::write(s.path(b"a").join("inner"), "x").unwrap();
        fs::create_dir(s.path(b"beside")).unwrap();
        for below in ["", "b", "b/c"] {
            let to = File::open(s.path(b"a").join(below)).unwrap();
            let result = move_without_replacing(s.dir().as_fd(), OsStr::new("a"), None, to.as_fd(), OsStr::new("new"));
            assert!(matches!(result, Err(MoveError::IntoItself)), "{below}: {result:?}");
        }
        assert_eq!(s.names(), vec![b"a".to_vec(), b"beside".to_vec()]);
        assert_eq!(fs::read_to_string(s.path(b"a").join("inner")).unwrap(), "x");
        assert!(s.path(b"a").join("b/c").is_dir());
        // A folder beside it is no part of it, whatever its name begins with.
        let beside = File::open(s.path(b"beside")).unwrap();
        move_without_replacing(s.dir().as_fd(), OsStr::new("a"), None, beside.as_fd(), OsStr::new("a")).unwrap();
        assert!(s.path(b"beside").join("a/b/c").is_dir());
    }

    #[test]
    fn a_missing_entry_and_a_removed_destination_are_told_apart() {
        let (work, archive) = folders("gone");
        work.write(b"a", "a");
        archive.write(b"taken", "t");
        let names: [&[u8]; 2] = [b"free", b"taken"];
        for to in names {
            let result = move_entry(&work, b"none", &archive, to);
            assert!(matches!(result, Err(MoveError::Missing)), "{result:?}");
        }
        fs::create_dir(archive.path(b"removed")).unwrap();
        let removed = File::open(archive.path(b"removed")).unwrap();
        fs::remove_dir(archive.path(b"removed")).unwrap();
        match move_without_replacing(work.dir().as_fd(), OsStr::new("a"), None, removed.as_fd(), OsStr::new("a")) {
            Err(MoveError::Other(e)) => assert_eq!(e.raw_os_error(), Some(libc::ENOENT)),
            other => panic!("{other:?}"),
        }
        assert_eq!(work.read(b"a").as_deref(), Some("a"));
        assert_eq!(archive.names(), vec![b"taken".to_vec()]);
    }

    /// In the temporary folder and, where there is one, the memory file system: in a container only
    /// the second gives identities.
    #[test]
    fn only_the_item_that_is_meant_is_moved() {
        for place in [std::env::temp_dir(), "/dev/shm".into()].iter().filter(|p| p.is_dir()) {
            let (work, archive) = (Scratch::within(place, "meant-work"), Scratch::within(place, "meant-archive"));
            let (from, to) = (work.dir(), archive.dir());
            let go = |item: &[u8]| move_without_replacing(from.as_fd(), OsStr::new("a"), Some(Item::Identity(item)), to.as_fd(), OsStr::new("b"));
            let identity = || identify_entries(from.as_fd(), ["a"]).entries.pop().unwrap().ok().map(|i| i.as_bytes().to_vec());
            work.write(b"a", "seen");
            let result = go(b"any");
            assert!(matches!(result, Err(MoveError::OtherItem)), "{result:?}");
            let Some(seen) = identity() else {
                println!("{}: nothing proves an item here", place.display());
                continue;
            };
            // A save that replaces the file.
            work.write(b"new", "saved since");
            fs::rename(work.path(b"new"), work.path(b"a")).unwrap();
            let result = go(&seen);
            assert!(matches!(result, Err(MoveError::OtherItem)), "{result:?}");
            assert_eq!(work.read(b"a").as_deref(), Some("saved since"));
            assert!(archive.names().is_empty());
            let present = identity().unwrap();
            archive.write(b"b", "theirs");
            let result = go(&present);
            assert!(matches!(result, Err(MoveError::Exists)), "{result:?}");
            fs::remove_file(archive.path(b"b")).unwrap();
            go(&present).unwrap();
            assert_eq!(archive.read(b"b").as_deref(), Some("saved since"));
            let result = go(&present);
            assert!(matches!(result, Err(MoveError::Missing)), "{result:?}");
        }
    }

    #[test]
    fn a_name_that_is_not_one_entry_is_refused_before_any_call() {
        let (work, archive) = folders("move-refused");
        fs::create_dir(work.path(b"sub")).unwrap();
        work.write(b"a", "a");
        let bad: [&[u8]; 7] = [b"", b".", b"..", b"sub/a", b"/a", b"a/", b"a\0b"];
        for b in bad {
            let from = move_entry(&work, b, &archive, b"z");
            assert!(matches!(from, Err(MoveError::InvalidName(Which::Source))), "{from:?}");
            let to = move_entry(&work, b"a", &archive, b);
            assert!(matches!(to, Err(MoveError::InvalidName(Which::Destination))), "{to:?}");
        }
        assert_eq!(work.names(), vec![b"a".to_vec(), b"sub".to_vec()]);
        assert!(archive.names().is_empty());
    }

    /// As the rename answers.
    #[test]
    fn one_directory_given_twice() {
        let s = Scratch::new("twice");
        s.write(b"a", "a");
        fs::hard_link(s.path(b"a"), s.path(b"linked")).unwrap();
        let taken: [&[u8]; 2] = [b"a", b"linked"];
        for to in taken {
            let result = move_entry(&s, b"a", &s, to);
            assert!(matches!(result, Err(MoveError::Exists)), "{result:?}");
        }
        move_entry(&s, b"a", &s, b"b").unwrap();
        assert_eq!(s.names(), vec![b"b".to_vec(), b"linked".to_vec()]);
    }

    /// The system's temporary folder and the memory file system at `/dev/shm`.
    #[cfg(target_os = "linux")]
    #[test]
    fn another_volume_is_refused_and_named() {
        use std::os::unix::fs::MetadataExt;
        let work = Scratch::new("volume");
        let dev = |path: &Path| fs::metadata(path).map(|m| m.dev()).ok();
        let shm = Path::new("/dev/shm");
        if dev(shm).is_none() || dev(shm) == dev(&work.path(b".")) {
            // Where CI is set, a green run means that this ran.
            assert!(std::env::var_os("CI").is_none(), "no second volume at /dev/shm");
            println!("skipped: no second volume at /dev/shm");
            return;
        }
        let memory = Scratch::within(shm, "volume");
        work.write(b"a", "a");
        fs::create_dir(work.path(b"folder")).unwrap();
        memory.write(b"taken", "t");
        // Decided before the names are looked at: a taken one and a missing entry answer the same.
        let cases: [(&[u8], &[u8]); 4] = [(b"a", b"a"), (b"folder", b"folder"), (b"a", b"taken"), (b"none", b"b")];
        for (from, to) in cases {
            let result = move_entry(&work, from, &memory, to);
            assert!(matches!(result, Err(MoveError::OtherVolume)), "{result:?}");
        }
        // Also towards a share that is refused by its type: the reason is the volume.
        let (from, to) = (work.dir(), memory.dir());
        for kind in sys::REPLACING {
            let result = sys::rename_on(kind, from.as_raw_fd(), c"a", to.as_raw_fd(), c"a");
            assert_eq!(result.unwrap_err().raw_os_error(), Some(libc::EXDEV));
        }
        assert_eq!(work.names(), vec![b"a".to_vec(), b"folder".to_vec()]);
        assert_eq!(memory.names(), vec![b"taken".to_vec()]);
        assert_eq!(memory.read(b"taken").as_deref(), Some("t"));
    }

    /// The type of a share is given here, as for the rename; the errors are made up.
    #[cfg(target_os = "linux")]
    #[test]
    fn what_cannot_be_promised_is_unsupported() {
        let (work, archive) = folders("move-unsupported");
        work.write(b"a", "a");
        let (from, to) = (work.dir(), archive.dir());
        let (from, to) = (from.as_raw_fd(), to.as_raw_fd());
        for kind in sys::REPLACING {
            let result = sys::rename_on(kind, from, c"a", to, c"a").map_err(|e| reason(e, from, c"a", to));
            assert!(matches!(result, Err(MoveError::Unsupported)), "{kind:x}: {result:?}");
        }
        for code in [libc::EINVAL, libc::ENOSYS, libc::EOPNOTSUPP] {
            let result = reason(io::Error::from_raw_os_error(code), from, c"a", to);
            assert!(matches!(result, MoveError::Unsupported), "{code}: {result:?}");
        }
        assert_eq!(work.names(), vec![b"a".to_vec()]);
        assert!(archive.names().is_empty());
    }

    #[test]
    fn errors_name_no_path() {
        for e in [
            MoveError::Exists,
            MoveError::Missing,
            MoveError::OtherVolume,
            MoveError::IntoItself,
            MoveError::Unsupported,
            MoveError::InvalidName(Which::Source),
            MoveError::InvalidName(Which::Destination),
            MoveError::Other(io::Error::from_raw_os_error(libc::EACCES)),
        ] {
            assert!(!e.to_string().contains('/'), "{e}");
        }
    }
}
