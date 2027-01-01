//! Moving an item to the Trash and back without ever replacing anything (packages/fs/README.md;
//! D516), over an open Trash folder that somebody else made.
//!
//! The folder's layout is the freedesktop Trash specification's: the item is in `files`, under a name
//! of its own there, and `info` holds its record, that name and `.trashinfo`, with the place it came
//! from and the time. Two lines of the record are ours ([`PARENT`], [`ITEM`]), the lasting identities
//! of the folder it came from and of the item (`identity.rs`); another program skips them.
//!
//! - **To the Trash**: the record is made first, only if its name is free, and written to the disk.
//!   Then the item is moved with the move that never replaces (`moving.rs`). If the computer stops in
//!   between, a record without an item is left, never an item without a record.
//! - **Back**: the item is moved in the same way, then its record is removed. The record keeps the
//!   name taken until then, so nothing new comes under it.
//! - A refusal leaves the item where it was, and takes the record it made away again.
//! - The identities are read before the move, and an item is compared before it is put back: another
//!   program that changes the folder in that moment can make the record or the comparison name the
//!   item before. The moves themselves still replace nothing.
//!
//! `files` and `info` are opened from the folder given, without following a link, and must be the
//! person's own and on its volume. Nothing is copied, and these two moves delete nothing but a
//! record. Removing an item for good is `remove.rs`.
//!
//! The calls block, as `std::fs` does.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;

use super::moving::is_item;
use super::{Item, MoveError, OpenError, Which, entry_name, identify_entries, open_regular_file};
use super::moving::move_as;

const HEAD: &str = "[Trash Info]";
const PATH: &str = "Path";
const DELETED: &str = "DeletionDate";
/// The folder the item came from.
const PARENT: &str = "X-Rouge-Parent";
const ITEM: &str = "X-Rouge-Item";
/// Something in it may be gone: a removal of it began and did not end (`remove.rs`).
pub(super) const PARTIAL: &str = "X-Rouge-Partial";

/// What a record's name has after the item's.
const ENDING: &[u8] = b".trashinfo";
/// The longest name of an entry, on every file system the Trash can be on.
const LONGEST: usize = 255;
/// A record is some hundred bytes; a path is 4 KiB at most, three times that when escaped.
pub(super) const LARGEST_RECORD: u64 = 64 * 1024;

/// Why an item was not moved to the Trash or back. It is where it was in each case.
#[derive(Debug)]
pub enum TrashError {
    /// Back only: an item has that name in the destination; both are as they were.
    Exists,
    /// There is no such item.
    Missing,
    /// The item of that name is not the one asked for, or nothing proves that it is.
    OtherItem,
    /// The item and the Trash (or the destination) are not on one volume, or not reached through one
    /// mount.
    OtherVolume,
    /// The item is a folder, and the Trash (or the destination) is inside it.
    IntoItself,
    /// This file system cannot promise a move that does not replace.
    Unsupported,
    /// The name is not a single entry's: refused before any call.
    InvalidName(Which),
    /// Back only: the destination's file system does not take such a name.
    NameRefused(Which),
    /// The folder given has no `files` and `info` that are the person's own, on its volume.
    NoTrash,
    /// The system refused for another reason: its own error, which names no path.
    Other(io::Error),
}

impl fmt::Display for TrashError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TrashError::Exists => f.write_str("the destination has an item with that name"),
            TrashError::Missing => f.write_str("the item is not there"),
            TrashError::OtherItem => f.write_str("the item of that name is another one"),
            TrashError::OtherVolume => f.write_str("the Trash is on another volume"),
            TrashError::IntoItself => f.write_str("a folder cannot be moved into itself"),
            TrashError::Unsupported => f.write_str("this file system cannot promise a move that does not replace"),
            TrashError::InvalidName(Which::Source) => f.write_str("the item's name is not a single entry's name"),
            TrashError::InvalidName(Which::Destination) => f.write_str("the name in the destination is not a single entry's name"),
            TrashError::NameRefused(_) => f.write_str("the destination's file system does not take such a name"),
            TrashError::NoTrash => f.write_str("the folder is not a Trash of this person"),
            TrashError::Other(e) => write!(f, "the move failed: {e}"),
        }
    }
}

impl std::error::Error for TrashError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TrashError::Other(e) => Some(e),
            _ => None,
        }
    }
}

impl From<MoveError> for TrashError {
    fn from(e: MoveError) -> TrashError {
        match e {
            MoveError::Exists => TrashError::Exists,
            MoveError::Missing => TrashError::Missing,
            MoveError::OtherItem => TrashError::OtherItem,
            MoveError::OtherVolume => TrashError::OtherVolume,
            MoveError::IntoItself => TrashError::IntoItself,
            MoveError::Unsupported => TrashError::Unsupported,
            MoveError::InvalidName(which) => TrashError::InvalidName(which),
            MoveError::NameRefused(which) => TrashError::NameRefused(which),
            MoveError::Other(e) => TrashError::Other(e),
        }
    }
}

/// What is known of an item in the Trash. Another program's record can leave any of it out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrashRecord {
    /// Where the item was: from the top of the Trash's volume, or absolute if it begins with `/`.
    /// None too for a path with a `..` in it, which the specification forbids.
    pub path: Option<OsString>,
    /// When it was deleted, in the person's time: `YYYY-MM-DDThh:mm:ss`.
    pub deleted_at: Option<String>,
    /// The identity of the folder it was in.
    pub parent: Option<Vec<u8>>,
    /// The item's own.
    pub item: Option<Vec<u8>>,
    /// True: something in it may be gone: a removal of it began and did not end. False means
    /// nothing: the mark is written only where the record can be written.
    pub is_partial: bool,
}

/// Why there is no record to read.
#[derive(Debug)]
pub enum RecordError {
    Missing,
    /// What has the record's name is not one: not a file, or not in the specification's form.
    Unreadable,
    InvalidName,
    NoTrash,
    Other(io::Error),
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordError::Missing => f.write_str("the item has no record"),
            RecordError::Unreadable => f.write_str("the item's record is not one"),
            RecordError::InvalidName => f.write_str("the name is not a single entry's name"),
            RecordError::NoTrash => f.write_str("the folder is not a Trash of this person"),
            RecordError::Other(e) => write!(f, "the record could not be read: {e}"),
        }
    }
}

impl std::error::Error for RecordError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RecordError::Other(e) => Some(e),
            _ => None,
        }
    }
}

/// Moves the entry `name` of `directory` to the Trash folder `trash` and gives its name there: its
/// own, or the next free one. Given `item`, only if it is still the item of that identity. `path` is
/// where it was, from the top of the Trash's volume, and
/// `deleted_at` the person's present time as `YYYY-MM-DDThh:mm:ss`; both are only recorded, and
/// refused with `EINVAL` when they are not of that form.
pub fn move_to_trash(
    directory: BorrowedFd<'_>,
    name: &OsStr,
    item: Option<Item<'_>>,
    trash: BorrowedFd<'_>,
    path: &OsStr,
    deleted_at: &str,
) -> Result<OsString, TrashError> {
    move_to(directory, name, item, trash, path, deleted_at, || ())
}

/// `meanwhile` runs between the record's writing and the move: where the checks stop or interfere.
fn move_to(
    directory: BorrowedFd<'_>,
    name: &OsStr,
    item: Option<Item<'_>>,
    trash: BorrowedFd<'_>,
    path: &OsStr,
    deleted_at: &str,
    mut meanwhile: impl FnMut(),
) -> Result<OsString, TrashError> {
    entry_name(name).ok_or(TrashError::InvalidName(Which::Source))?;
    if !is_place(path.as_bytes()) || path.as_bytes()[0] == b'/' || !is_time(deleted_at) {
        return Err(TrashError::Other(io::Error::from_raw_os_error(libc::EINVAL)));
    }
    let files = part(trash, c"files")?.ok_or(TrashError::NoTrash)?;
    let info = part(trash, c"info")?.ok_or(TrashError::NoTrash)?;
    let mut found = identify_entries(directory, [name]);
    let own = found.entries.pop().expect("one answer for one name");
    is_item(directory, name, &own, item)?;
    let record = TrashRecord {
        path: Some(path.into()),
        deleted_at: Some(deleted_at.into()),
        parent: found.directory.ok().map(|i| i.as_bytes().to_vec()),
        item: own.ok().map(|i| i.as_bytes().to_vec()),
        is_partial: false,
    };
    let record = write(&record);
    let mut number = 0;
    loop {
        number += 1;
        let there = numbered(name, number);
        let its_record = record_name(&there);
        match create(&info, &its_record, &record) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(TrashError::Other(e)),
        }
        meanwhile();
        match move_as(directory, name, item, files.as_fd(), &there, true) {
            Ok(()) => return Ok(there),
            Err(e) => {
                // Our own record, of an item that did not come: if it cannot be removed, it is a
                // record without an item, which shows nowhere.
                let _ = remove(&info, &its_record);
                match e {
                    // An item without a record has the name.
                    MoveError::Exists => continue,
                    e => return Err(e.into()),
                }
            }
        }
    }
}

/// Moves the item `name` of the Trash folder `trash` to `to_directory`, as `to`, only if no entry is
/// named `to` there, and removes its record. Given `item`, only if it is still the item of that
/// identity. True if the record could not be removed: the item is back all the same.
pub fn put_back(
    trash: BorrowedFd<'_>,
    name: &OsStr,
    item: Option<Item<'_>>,
    to_directory: BorrowedFd<'_>,
    to: &OsStr,
) -> Result<bool, TrashError> {
    entry_name(name).ok_or(TrashError::InvalidName(Which::Source))?;
    entry_name(to).ok_or(TrashError::InvalidName(Which::Destination))?;
    let files = part(trash, c"files")?.ok_or(TrashError::NoTrash)?;
    let info = part(trash, c"info")?.ok_or(TrashError::NoTrash)?;
    move_as(files.as_fd(), name, item, to_directory, to, true)?;
    let removed = remove(&info, &record_name(name));
    Ok(removed.is_err_and(|e| e.kind() != io::ErrorKind::NotFound))
}

/// The record of the item `name` of the Trash folder `trash`.
pub fn read_trash_record(trash: BorrowedFd<'_>, name: &OsStr) -> Result<TrashRecord, RecordError> {
    entry_name(name).ok_or(RecordError::InvalidName)?;
    let info = part(trash, c"info").map_err(RecordError::Other)?.ok_or(RecordError::NoTrash)?;
    let file = open_regular_file(info.as_fd(), &record_name(name)).map_err(|e| match e {
        OpenError::Missing => RecordError::Missing,
        OpenError::NotRegular => RecordError::Unreadable,
        OpenError::InvalidName => RecordError::InvalidName,
        OpenError::Other(e) => RecordError::Other(e),
    })?;
    let mut content = Vec::new();
    file.take(LARGEST_RECORD + 1).read_to_end(&mut content).map_err(RecordError::Other)?;
    if content.len() as u64 > LARGEST_RECORD {
        return Err(RecordError::Unreadable);
    }
    read(&content).ok_or(RecordError::Unreadable)
}

impl From<io::Error> for TrashError {
    fn from(e: io::Error) -> TrashError {
        TrashError::Other(e)
    }
}

/// `files` or `info` of the Trash, open; None if it is not there, or is not the person's own folder
/// on the Trash's volume.
pub(super) fn part(trash: BorrowedFd<'_>, name: &std::ffi::CStr) -> io::Result<Option<File>> {
    // SAFETY: the name is NUL-terminated and lives through the call, and `trash` is borrowed for it.
    let fd = unsafe { libc::openat(trash.as_raw_fd(), name.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC) };
    if fd < 0 {
        let e = io::Error::last_os_error();
        // A link is one or the other, by the system.
        let is_absent = matches!(e.raw_os_error(), Some(libc::ENOENT | libc::ENOTDIR | libc::ELOOP));
        return if is_absent { Ok(None) } else { Err(e) };
    }
    // SAFETY: `fd` was just returned by openat and nothing else holds it.
    let part = unsafe { File::from_raw_fd(fd) };
    let (own, volume) = (part.metadata()?, super::stat_at(trash.as_raw_fd(), c".")?);
    // SAFETY: the call takes nothing and cannot fail.
    let person = unsafe { libc::geteuid() };
    // `st_dev` has another type on macOS than `dev()` gives.
    #[allow(clippy::unnecessary_cast)]
    let is_ours = own.uid() == person && own.dev() == volume.st_dev as u64;
    Ok(is_ours.then_some(part))
}

/// Makes the file `name` of `directory`, only if the name is free, with `content`, on the disk when
/// this returns. Nothing is left of one that could not be written.
fn create(directory: &File, name: &OsStr, content: &[u8]) -> io::Result<()> {
    let c_name = entry_name(name).ok_or(io::ErrorKind::InvalidInput)?;
    let flags = libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    // Read by nobody else: it says where the person's file was.
    let mode: libc::c_uint = 0o600;
    // SAFETY: the name is NUL-terminated and lives through the call, and `directory` is borrowed.
    let fd = unsafe { libc::openat(directory.as_raw_fd(), c_name.as_ptr(), flags, mode) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `fd` was just returned by openat and nothing else holds it.
    let mut file = unsafe { File::from_raw_fd(fd) };
    let written = file.write_all(content).and_then(|()| file.sync_all());
    if written.is_err() {
        let _ = remove(directory, name);
    }
    written
}

pub(super) fn remove(directory: &File, name: &OsStr) -> io::Result<()> {
    let name = entry_name(name).ok_or(io::ErrorKind::InvalidInput)?;
    // SAFETY: the name is NUL-terminated and lives through the call, and `directory` is borrowed.
    let r = unsafe { libc::unlinkat(directory.as_raw_fd(), name.as_ptr(), 0) };
    if r == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

pub(super) fn record_name(name: &OsStr) -> OsString {
    OsString::from_vec([name.as_bytes(), ENDING].concat())
}

/// The name an item gets in the Trash at the `number`th try: its own, then "Map 2.jpg". Shortened,
/// never within a letter, where its record's name would be too long.
fn numbered(name: &OsStr, number: u32) -> OsString {
    let name = name.as_bytes();
    let dot = name.iter().rposition(|&b| b == b'.').filter(|&i| i > 0 && name.len() - i <= 32);
    let (stem, ending) = name.split_at(dot.unwrap_or(name.len()));
    let number = if number == 1 { String::new() } else { format!(" {number}") };
    let room = LONGEST - ENDING.len() - ending.len() - number.len();
    let end = if stem.len() <= room {
        stem.len()
    } else {
        // A letter is four bytes at most; a name that is not text is cut where the room ends.
        (room - 3..=room).rev().find(|&i| stem[i] & 0xC0 != 0x80).unwrap_or(room)
    };
    OsString::from_vec([&stem[..end], number.as_bytes(), ending].concat())
}

fn write(record: &TrashRecord) -> Vec<u8> {
    let mut text = format!("{HEAD}\n");
    let mut line = |key: &str, value: Option<String>| {
        if let Some(value) = value {
            text.push_str(&format!("{key}={value}\n"));
        }
    };
    line(PATH, record.path.as_ref().map(|p| escape(p.as_bytes())));
    line(DELETED, record.deleted_at.clone());
    line(PARENT, record.parent.as_deref().map(hex));
    line(ITEM, record.item.as_deref().map(hex));
    text.into_bytes()
}

/// None for what is not a record. The first line of each key counts, others are skipped.
fn read(content: &[u8]) -> Option<TrashRecord> {
    let mut lines = content.split(|&b| b == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l));
    if lines.next()?.trim_ascii_end() != HEAD.as_bytes() {
        return None;
    }
    let lines: Vec<&[u8]> = lines.take_while(|l| !l.starts_with(b"[")).collect();
    let value = |key: &str| lines.iter().find_map(|l| l.strip_prefix(key.as_bytes())?.strip_prefix(b"="));
    let text = |key: &str| std::str::from_utf8(value(key)?).ok();
    Some(TrashRecord {
        path: value(PATH).map(unescape).filter(|p| is_place(p)).map(OsString::from_vec),
        deleted_at: text(DELETED).filter(|t| is_time(t)).map(String::from),
        parent: text(PARENT).and_then(unhex),
        item: text(ITEM).and_then(unhex),
        is_partial: says_partial(content),
    })
}

/// Whether a record says that something in its item may be gone. The line counts wherever it stands: it is
/// added at the end, which may be after another program's section.
pub(super) fn says_partial(content: &[u8]) -> bool {
    let said = format!("{PARTIAL}=true");
    content.split(|&b| b == b'\n').any(|line| line.strip_suffix(b"\r").unwrap_or(line) == said.as_bytes())
}

/// Whether bytes can be an item's place: a path that goes down only.
fn is_place(path: &[u8]) -> bool {
    !path.is_empty() && !path.contains(&0) && path.split(|&b| b == b'/').all(|part| part != b"..")
}

/// Whether text has the form `YYYY-MM-DDThh:mm:ss`.
fn is_time(text: &str) -> bool {
    let form = b"0000-00-00T00:00:00";
    text.len() == form.len() && text.bytes().zip(form).all(|(b, f)| if *f == b'0' { b.is_ascii_digit() } else { b == *f })
}

/// Escaped as in a URL's path, so that any bytes are one line of text.
fn escape(path: &[u8]) -> String {
    let mut text = String::new();
    for &b in path {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            text.push(char::from(b));
        } else {
            text.push_str(&format!("%{b:02X}"));
        }
    }
    text
}

/// A `%` that begins no escape is itself.
fn unescape(text: &[u8]) -> Vec<u8> {
    let mut path = Vec::with_capacity(text.len());
    let mut rest = text;
    while let [first, after @ ..] = rest {
        match after {
            [a, b, after @ ..] if *first == b'%' && a.is_ascii_hexdigit() && b.is_ascii_hexdigit() => {
                path.push(digit(*a) << 4 | digit(*b));
                rest = after;
            }
            _ => {
                path.push(*first);
                rest = after;
            }
        }
    }
    path
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_ascii_end().as_bytes();
    if text.is_empty() || !text.len().is_multiple_of(2) || !text.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    Some(text.chunks(2).map(|c| digit(c[0]) << 4 | digit(c[1])).collect())
}

/// The value of an ASCII hexadecimal digit.
fn digit(b: u8) -> u8 {
    char::from(b).to_digit(16).unwrap_or(0) as u8
}

#[cfg(test)]
mod tests {
    use super::super::tests::Scratch;
    use super::*;
    use std::cell::Cell;
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::{Path, PathBuf};

    const AT: &str = "2026-02-03T04:05:06";

    /// A person's folder and an empty Trash beside it, both made up: no real Trash is touched.
    struct Home {
        work: Scratch,
        trash: Scratch,
    }

    impl Home {
        fn within(parent: &Path, tag: &str) -> Home {
            let home = Home { work: Scratch::within(parent, &format!("{tag}-work")), trash: Scratch::within(parent, &format!("{tag}-trash")) };
            fs::create_dir(home.trash.path(b"files")).unwrap();
            fs::create_dir(home.trash.path(b"info")).unwrap();
            home
        }

        fn new(tag: &str) -> Home {
            Home::within(&std::env::temp_dir(), tag)
        }

        fn trash_as(&self, name: &[u8], path: &[u8]) -> Result<Vec<u8>, TrashError> {
            let (work, trash) = (self.work.dir(), self.trash.dir());
            move_to_trash(work.as_fd(), OsStr::from_bytes(name), None, trash.as_fd(), OsStr::from_bytes(path), AT).map(OsString::into_vec)
        }

        fn trash(&self, name: &[u8]) -> Result<Vec<u8>, TrashError> {
            self.trash_as(name, name)
        }

        fn back(&self, name: &[u8], item: Option<&[u8]>, to: &[u8]) -> Result<bool, TrashError> {
            let (work, trash) = (self.work.dir(), self.trash.dir());
            put_back(trash.as_fd(), OsStr::from_bytes(name), item.map(Item::Identity), work.as_fd(), OsStr::from_bytes(to))
        }

        fn record(&self, name: &[u8]) -> Result<TrashRecord, RecordError> {
            read_trash_record(self.trash.dir().as_fd(), OsStr::from_bytes(name))
        }

        fn files(&self) -> Vec<Vec<u8>> {
            names(&self.trash.path(b"files"))
        }

        fn info(&self) -> Vec<Vec<u8>> {
            names(&self.trash.path(b"info"))
        }

        fn in_files(&self, name: &[u8]) -> PathBuf {
            self.trash.path(b"files").join(OsStr::from_bytes(name))
        }

        fn in_info(&self, name: &[u8]) -> PathBuf {
            self.trash.path(b"info").join(record_name(OsStr::from_bytes(name)))
        }

        fn is_empty(&self) -> bool {
            self.files().is_empty() && self.info().is_empty()
        }
    }

    fn names(folder: &Path) -> Vec<Vec<u8>> {
        let mut v: Vec<Vec<u8>> = fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().into_vec()).collect();
        v.sort();
        v
    }

    fn identity(directory: &File, name: &str) -> Option<Vec<u8>> {
        identify_entries(directory.as_fd(), [name]).entries.pop().unwrap().ok().map(|i| i.as_bytes().to_vec())
    }

    /// The temporary folder and, where there is one, the memory file system: in a container only the
    /// second gives identities.
    fn places() -> Vec<PathBuf> {
        [std::env::temp_dir(), "/dev/shm".into()].into_iter().filter(|p| p.is_dir()).collect()
    }

    #[test]
    fn an_item_goes_and_comes_back_with_its_record() {
        for place in places() {
            let home = Home::within(&place, "goes");
            home.work.write(b"Map.jpg", "map");
            let work = home.work.dir();
            let (item, parent) = (identity(&work, "Map.jpg"), identify_entries(work.as_fd(), [""; 0]).directory.ok());
            println!("{}: {} identities", place.display(), if item.is_some() { "with" } else { "without" });
            assert_eq!(home.trash_as(b"Map.jpg", b"Trips/Map.jpg").unwrap(), b"Map.jpg");
            assert!(home.work.names().is_empty());
            assert_eq!(fs::read_to_string(home.in_files(b"Map.jpg")).unwrap(), "map");
            assert_eq!(home.record(b"Map.jpg").unwrap(), TrashRecord {
                path: Some("Trips/Map.jpg".into()),
                deleted_at: Some(AT.into()),
                parent: parent.map(|i| i.as_bytes().to_vec()),
                item: item.clone(),
                is_partial: false,
            });
            // What another program reads: the specification's three lines first.
            let text = fs::read_to_string(home.in_info(b"Map.jpg")).unwrap();
            assert!(text.starts_with(&format!("[Trash Info]\nPath=Trips/Map.jpg\nDeletionDate={AT}\n")), "{text}");
            assert_eq!(text.lines().count(), if item.is_some() { 5 } else { 3 }, "{text}");
            assert_eq!(fs::metadata(home.in_info(b"Map.jpg")).unwrap().permissions().mode() & 0o777, 0o600);
            assert!(!home.back(b"Map.jpg", item.as_deref(), b"Map.jpg").unwrap());
            assert_eq!(home.work.read(b"Map.jpg").as_deref(), Some("map"));
            assert_eq!(identity(&home.work.dir(), "Map.jpg"), item);
            assert!(home.is_empty());
        }
    }

    #[test]
    fn a_folder_goes_with_its_content_and_a_link_is_moved_itself() {
        let home = Home::new("kinds");
        fs::create_dir(home.work.path(b"old.d")).unwrap();
        fs::write(home.work.path(b"old.d").join("inner"), "x").unwrap();
        home.work.write(b"target", "t");
        symlink("target", home.work.path(b"link")).unwrap();
        symlink("nowhere", home.work.path(b"dangling")).unwrap();
        let all: [&[u8]; 3] = [b"old.d", b"link", b"dangling"];
        for name in all {
            assert_eq!(home.trash(name).unwrap(), name);
        }
        assert_eq!(home.work.names(), vec![b"target".to_vec()]);
        assert_eq!(fs::read_to_string(home.in_files(b"old.d").join("inner")).unwrap(), "x");
        assert_eq!(fs::read_link(home.in_files(b"link")).unwrap(), Path::new("target"));
        for name in all {
            home.back(name, None, name).unwrap();
        }
        assert_eq!(fs::read_to_string(home.work.path(b"old.d").join("inner")).unwrap(), "x");
        assert_eq!(fs::read_link(home.work.path(b"dangling")).unwrap(), Path::new("nowhere"));
        assert_eq!(home.work.read(b"target").as_deref(), Some("t"));
        assert!(home.is_empty());
    }

    #[test]
    fn equal_names_each_keep_their_item_and_record() {
        let home = Home::new("equal");
        let mut given = Vec::new();
        for i in 1..=3 {
            home.work.write(b"Map.jpg", &format!("map {i}"));
            given.push(home.trash_as(b"Map.jpg", format!("{i}/Map.jpg").as_bytes()).unwrap());
        }
        assert_eq!(given, [b"Map.jpg".to_vec(), b"Map 2.jpg".to_vec(), b"Map 3.jpg".to_vec()]);
        for (i, name) in (1..).zip(&given) {
            assert_eq!(fs::read_to_string(home.in_files(name)).unwrap(), format!("map {i}"));
            assert_eq!(home.record(name).unwrap().path, Some(format!("{i}/Map.jpg").into()));
        }
        // An item without a record, and a record without an item, each keep their name.
        fs::write(home.in_files(b"a"), "no record").unwrap();
        fs::write(home.in_info(b"a 2"), "no item").unwrap();
        home.work.write(b"a", "mine");
        assert_eq!(home.trash(b"a").unwrap(), b"a 3");
        assert_eq!(fs::read_to_string(home.in_files(b"a")).unwrap(), "no record");
        assert_eq!(fs::read_to_string(home.in_info(b"a 2")).unwrap(), "no item");
        assert!(!home.in_info(b"a").exists());
    }

    #[test]
    fn many_at_once_lose_nothing() {
        const EACH: usize = 100;
        let home = Home::new("at-once");
        let sources: Vec<Scratch> = (0..4).map(|_| Scratch::new("at-once-source")).collect();
        std::thread::scope(|scope| {
            for (n, source) in sources.iter().enumerate() {
                let trash = home.trash.dir();
                scope.spawn(move || {
                    for i in 0..EACH {
                        let path = format!("{n}/{i}");
                        source.write(b"same.txt", &path);
                        move_to_trash(source.dir().as_fd(), OsStr::new("same.txt"), None, trash.as_fd(), OsStr::new(&path), AT).unwrap();
                    }
                });
            }
        });
        let files = home.files();
        assert_eq!(files.len(), 4 * EACH);
        assert_eq!(home.info().len(), 4 * EACH);
        for name in files {
            let content = fs::read_to_string(home.in_files(&name)).unwrap();
            assert_eq!(home.record(&name).unwrap().path, Some(content.into()));
        }
    }

    #[test]
    fn an_occupied_place_keeps_both_items() {
        let home = Home::new("occupied");
        home.work.write(b"a", "old");
        home.trash(b"a").unwrap();
        home.work.write(b"a", "new");
        fs::create_dir(home.work.path(b"empty")).unwrap();
        symlink("nowhere", home.work.path(b"link")).unwrap();
        let taken: [&[u8]; 3] = [b"a", b"empty", b"link"];
        for to in taken {
            let result = home.back(b"a", None, to);
            assert!(matches!(result, Err(TrashError::Exists)), "{result:?}");
        }
        assert_eq!(home.work.read(b"a").as_deref(), Some("new"));
        assert_eq!(fs::read_to_string(home.in_files(b"a")).unwrap(), "old");
        // Its record is still there, for another try under another name.
        assert_eq!(home.record(b"a").unwrap().path, Some("a".into()));
        home.back(b"a", None, b"a (put back)").unwrap();
        assert_eq!(home.work.read(b"a (put back)").as_deref(), Some("old"));
        assert!(home.is_empty());
    }

    #[test]
    fn what_is_missing_is_named_and_leaves_no_record() {
        for place in places() {
            let home = Home::within(&place, "missing");
            assert!(matches!(home.trash(b"none"), Err(TrashError::Missing)));
            let result = home.back(b"none", None, b"none");
            assert!(matches!(result, Err(TrashError::Missing)), "{result:?}");
            assert!(matches!(home.record(b"none"), Err(RecordError::Missing)));
            assert!(home.is_empty());
        }
    }

    #[test]
    fn a_name_used_again_in_the_trash_is_another_item() {
        for place in places() {
            let home = Home::within(&place, "again");
            home.work.write(b"a", "first");
            home.trash(b"a").unwrap();
            let Some(first) = home.record(b"a").unwrap().item else {
                // Nothing proves an item here: one that is asked for is refused.
                assert!(matches!(home.back(b"a", Some(b"first"), b"a"), Err(TrashError::OtherItem)));
                continue;
            };
            home.back(b"a", Some(&first), b"kept").unwrap();
            home.work.write(b"a", "second");
            home.trash(b"a").unwrap();
            let result = home.back(b"a", Some(&first), b"a");
            assert!(matches!(result, Err(TrashError::OtherItem)), "{result:?}");
            assert_eq!(home.work.names(), vec![b"kept".to_vec()]);
            let second = home.record(b"a").unwrap().item.unwrap();
            home.back(b"a", Some(&second), b"a").unwrap();
            assert_eq!(home.work.read(b"a").as_deref(), Some("second"));
        }
    }

    #[test]
    fn an_item_that_was_replaced_is_not_trashed_for_the_one_asked_for() {
        for place in places() {
            let home = Home::within(&place, "replaced");
            let (work, trash) = (home.work.dir(), home.trash.dir());
            let go = |item: &[u8]| move_to_trash(work.as_fd(), OsStr::new("a"), Some(Item::Identity(item)), trash.as_fd(), OsStr::new("a"), AT);
            assert!(matches!(go(b"any"), Err(TrashError::Missing | TrashError::OtherItem)));
            home.work.write(b"a", "seen");
            let Some(seen) = identity(&work, "a") else {
                // Nothing proves an item here: one that is asked for is refused.
                assert!(matches!(go(b"any"), Err(TrashError::OtherItem)));
                assert_eq!(home.work.read(b"a").as_deref(), Some("seen"));
                continue;
            };
            // A save that replaces the file.
            home.work.write(b"new", "saved since");
            fs::rename(home.work.path(b"new"), home.work.path(b"a")).unwrap();
            let result = go(&seen);
            assert!(matches!(result, Err(TrashError::OtherItem)), "{result:?}");
            assert_eq!(home.work.read(b"a").as_deref(), Some("saved since"));
            assert!(home.is_empty());
            assert_eq!(go(&identity(&work, "a").unwrap()).unwrap(), "a");
            assert_eq!(fs::read_to_string(home.in_files(b"a")).unwrap(), "saved since");
        }
    }

    #[test]
    fn a_stop_between_the_two_steps_leaves_a_record_and_the_item_in_its_place() {
        let home = Home::new("stop");
        home.work.write(b"a", "a");
        let (work, trash) = (home.work.dir(), home.trash.dir());
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            move_to(work.as_fd(), OsStr::new("a"), None, trash.as_fd(), OsStr::new("a"), AT, || std::panic::resume_unwind(Box::new("stop")))
        }));
        assert!(stopped.is_err());
        assert_eq!(home.work.read(b"a").as_deref(), Some("a"));
        assert!(home.files().is_empty());
        assert_eq!(home.record(b"a").unwrap().path, Some("a".into()));
        // The next try goes beside it.
        assert_eq!(home.trash(b"a").unwrap(), b"a 2");
    }

    #[test]
    fn a_name_taken_or_an_item_gone_between_the_two_steps() {
        let home = Home::new("between");
        home.work.write(b"a", "mine");
        let (work, trash) = (home.work.dir(), home.trash.dir());
        let tries = Cell::new(0);
        let name = move_to(work.as_fd(), OsStr::new("a"), None, trash.as_fd(), OsStr::new("a"), AT, || {
            tries.set(tries.get() + 1);
            if tries.get() == 1 {
                fs::write(home.in_files(b"a"), "theirs").unwrap();
            }
        });
        assert_eq!(name.unwrap(), "a 2");
        assert_eq!(fs::read_to_string(home.in_files(b"a")).unwrap(), "theirs");
        assert_eq!(fs::read_to_string(home.in_files(b"a 2")).unwrap(), "mine");
        assert_eq!(home.info(), vec![b"a 2.trashinfo".to_vec()]);
        home.work.write(b"b", "b");
        let gone = move_to(work.as_fd(), OsStr::new("b"), None, trash.as_fd(), OsStr::new("b"), AT, || fs::remove_file(home.work.path(b"b")).unwrap());
        assert!(matches!(gone, Err(TrashError::Missing)), "{gone:?}");
        assert_eq!(home.info(), vec![b"a 2.trashinfo".to_vec()]);
    }

    #[test]
    fn an_item_replaced_between_the_two_steps_stays_and_leaves_no_record() {
        for place in places() {
            let home = Home::within(&place, "replaced-between");
            home.work.write(b"a", "seen");
            let (work, trash) = (home.work.dir(), home.trash.dir());
            let Some(seen) = identity(&work, "a") else { continue };
            let result = move_to(work.as_fd(), OsStr::new("a"), Some(Item::Identity(&seen)), trash.as_fd(), OsStr::new("a"), AT, || {
                home.work.write(b"new", "saved since");
                fs::rename(home.work.path(b"new"), home.work.path(b"a")).unwrap();
            });
            assert!(matches!(result, Err(TrashError::OtherItem)), "{result:?}");
            assert_eq!(home.work.read(b"a").as_deref(), Some("saved since"));
            assert!(home.is_empty());
        }
    }

    #[test]
    fn a_folder_that_holds_the_trash_stays() {
        let s = Scratch::new("holds");
        for part in ["a/trash/files", "a/trash/info"] {
            fs::create_dir_all(s.path(b".").join(part)).unwrap();
        }
        let trash = File::open(s.path(b"a").join("trash")).unwrap();
        let result = move_to_trash(s.dir().as_fd(), OsStr::new("a"), None, trash.as_fd(), OsStr::new("a"), AT);
        assert!(matches!(result, Err(TrashError::IntoItself)), "{result:?}");
        assert!(names(&s.path(b"a").join("trash/info")).is_empty());
    }

    #[test]
    fn a_trash_that_is_not_one_is_refused() {
        let home = Home::new("not-one");
        home.work.write(b"a", "a");
        let elsewhere = Scratch::new("elsewhere");
        let parts: [&[u8]; 2] = [b"files", b"info"];
        for part in parts {
            fs::remove_dir(home.trash.path(part)).unwrap();
            assert!(matches!(home.trash(b"a"), Err(TrashError::NoTrash)));
            // A link to a folder that would do, and a file.
            symlink(elsewhere.path(b"."), home.trash.path(part)).unwrap();
            assert!(matches!(home.trash(b"a"), Err(TrashError::NoTrash)));
            assert!(matches!(home.back(b"a", None, b"b"), Err(TrashError::NoTrash)));
            fs::remove_file(home.trash.path(part)).unwrap();
            home.trash.write(part, "a file");
            assert!(matches!(home.trash(b"a"), Err(TrashError::NoTrash)));
            fs::remove_file(home.trash.path(part)).unwrap();
            fs::create_dir(home.trash.path(part)).unwrap();
        }
        assert!(elsewhere.names().is_empty());
        assert_eq!(home.work.names(), vec![b"a".to_vec()]);
        assert_eq!(home.trash(b"a").unwrap(), b"a");
    }

    /// As a person without the right to write; root has it always, so the check says that it skipped.
    #[test]
    fn a_trash_that_cannot_be_written_leaves_the_item() {
        // SAFETY: the call takes nothing and cannot fail.
        if unsafe { libc::geteuid() } == 0 {
            println!("skipped: root writes anywhere");
            return;
        }
        let home = Home::new("read-only");
        home.work.write(b"a", "a");
        let lock = |part: &[u8], mode| fs::set_permissions(home.trash.path(part), fs::Permissions::from_mode(mode)).unwrap();
        let parts: [&[u8]; 2] = [b"info", b"files"];
        for part in parts {
            lock(part, 0o500);
            let result = home.trash(b"a");
            assert!(matches!(&result, Err(TrashError::Other(e)) if e.raw_os_error() == Some(libc::EACCES)), "{result:?}");
            assert_eq!(home.work.read(b"a").as_deref(), Some("a"));
            assert!(home.is_empty());
            lock(part, 0o700);
        }
        home.trash(b"a").unwrap();
        // The item is back though its record cannot be removed: no reason to try again.
        lock(b"info", 0o500);
        assert!(home.back(b"a", None, b"a").unwrap());
        assert_eq!(home.work.read(b"a").as_deref(), Some("a"));
        assert!(home.files().is_empty());
        lock(b"info", 0o700);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_full_disk_leaves_the_item_and_no_record() {
        // In a process of its own: the limit is a process's, and the other checks write files.
        let test = std::env::current_exe().unwrap();
        if std::env::var_os("KIT_FS_FULL").is_none() {
            let name = "fs::trash::tests::a_full_disk_leaves_the_item_and_no_record";
            // No file may grow past 0 bytes: the writing fails as on a full disk, after the file is made.
            let out = std::process::Command::new("bash")
                .args(["-c", "trap '' XFSZ; ulimit -f 0; exec \"$0\" \"$@\""])
                .arg(test)
                .args(["--exact", name, "--test-threads=1", "--nocapture"])
                .env("KIT_FS_FULL", "1")
                .output()
                .unwrap();
            let out = String::from_utf8_lossy(&out.stdout).into_owned();
            assert!(out.contains("the item is there, no record is") && out.contains("1 passed"), "{out}");
            return;
        }
        let home = Home::new("full");
        // An item that takes no room of its own.
        fs::create_dir(home.work.path(b"a")).unwrap();
        let result = home.trash(b"a");
        assert!(matches!(&result, Err(TrashError::Other(e)) if e.raw_os_error() == Some(libc::EFBIG)), "{result:?}");
        assert!(home.work.path(b"a").is_dir() && home.is_empty());
        println!("the item is there, no record is");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn another_volume_is_refused_and_named() {
        use std::os::unix::fs::MetadataExt;
        let shm = Path::new("/dev/shm");
        let dev = |p: &Path| fs::metadata(p).map(|m| m.dev()).ok();
        if dev(shm).is_none() || dev(shm) == dev(&std::env::temp_dir()) {
            assert!(std::env::var_os("CI").is_none(), "no second volume at /dev/shm");
            println!("skipped: no second volume at /dev/shm");
            return;
        }
        let home = Home { work: Scratch::new("volume"), trash: Home::within(shm, "volume").trash };
        home.work.write(b"a", "a");
        assert!(matches!(home.trash(b"a"), Err(TrashError::OtherVolume)));
        assert_eq!(home.work.read(b"a").as_deref(), Some("a"));
        assert!(home.is_empty());
        fs::write(home.in_files(b"b"), "b").unwrap();
        assert!(matches!(home.back(b"b", None, b"b"), Err(TrashError::OtherVolume)));
        assert_eq!(home.files(), vec![b"b".to_vec()]);
    }

    /// Linux only: the Mac's file systems refuse a name that is not UTF-8.
    #[cfg(target_os = "linux")]
    #[test]
    fn names_that_are_not_text_are_kept_as_given() {
        let home = Home::new("bytes");
        let raw: &[u8] = b"caf\xe9 %41\n\xff.txt";
        home.work.write(raw, "r");
        let path = [b"d\xff/".as_slice(), raw].concat();
        assert_eq!(home.trash_as(raw, &path).unwrap(), raw);
        assert_eq!(home.record(raw).unwrap().path.unwrap().as_bytes(), path);
        let text = fs::read_to_string(home.in_info(raw)).unwrap();
        assert!(text.contains("\nPath=d%FF/caf%E9%20%2541%0A%FF.txt\n"), "{text}");
        home.back(raw, None, raw).unwrap();
        assert_eq!(home.work.names(), vec![raw.to_vec()]);
    }

    #[test]
    fn a_long_name_is_shortened_in_the_trash_only() {
        let home = Home::new("long");
        let long = format!("{}.jpg", "é".repeat(125));
        for round in 1..=2 {
            home.work.write(long.as_bytes(), "x");
            let name = String::from_utf8(home.trash(long.as_bytes()).unwrap()).unwrap();
            assert!(name.len() + ENDING.len() <= LONGEST && name.len() > 230, "{name}");
            assert!(name.ends_with(if round == 1 { "é.jpg" } else { "é 2.jpg" }), "{name}");
            assert_eq!(home.record(name.as_bytes()).unwrap().path, Some(long.clone().into()));
        }
        let cut = |name: &[u8]| numbered(OsStr::from_bytes(name), 1).into_vec();
        assert_eq!(cut(&[0x80; 255]), [0x80; 245]);
        assert_eq!(numbered(OsStr::new("a.tar"), 12), "a 12.tar");
        assert_eq!(numbered(OsStr::new(".hidden"), 2), ".hidden 2");
        assert_eq!(numbered(OsStr::new("no ending"), 2), "no ending 2");
    }

    #[test]
    fn names_and_records_that_cannot_be_are_refused_before_any_call() {
        let home = Home::new("refused");
        home.work.write(b"a", "a");
        fs::write(home.in_files(b"b"), "b").unwrap();
        let bad: [&[u8]; 6] = [b"", b".", b"..", b"sub/a", b"/a", b"a\0b"];
        for b in bad {
            assert!(matches!(home.trash_as(b, b"a"), Err(TrashError::InvalidName(Which::Source))));
            assert!(matches!(home.back(b, None, b"a"), Err(TrashError::InvalidName(Which::Source))));
            assert!(matches!(home.back(b"b", None, b), Err(TrashError::InvalidName(Which::Destination))));
            assert!(matches!(home.record(b), Err(RecordError::InvalidName)));
        }
        let paths: [&[u8]; 5] = [b"", b"/a", b"../a", b"b/../a", b"a\0"];
        for path in paths {
            let result = home.trash_as(b"a", path);
            assert!(matches!(&result, Err(TrashError::Other(e)) if e.raw_os_error() == Some(libc::EINVAL)), "{result:?}");
        }
        let (work, trash) = (home.work.dir(), home.trash.dir());
        for at in ["", "2026-02-03", "2026-02-03 04:05:06", "2026-02-03T04:05:06Z", "2026-02-03T04:05:0\n"] {
            assert!(move_to_trash(work.as_fd(), OsStr::new("a"), None, trash.as_fd(), OsStr::new("a"), at).is_err(), "{at}");
        }
        assert_eq!(home.work.names(), vec![b"a".to_vec()]);
        assert_eq!(home.files(), vec![b"b".to_vec()]);
        assert!(home.info().is_empty());
    }

    #[test]
    fn another_programs_record_says_what_it_has() {
        let home = Home::new("others");
        let read = |text: &[u8]| {
            fs::write(home.in_info(b"a"), text).unwrap();
            home.record(b"a")
        };
        let of = |path: Option<&str>, at: Option<&str>| TrashRecord { path: path.map(Into::into), deleted_at: at.map(Into::into), ..TrashRecord::default() };
        let cases: [(&[u8], TrashRecord); 9] = [
            // Without lines of ours, and outside the person's folder.
            (b"[Trash Info]\nPath=Trips/My%20map.jpg\nDeletionDate=2026-02-03T04:05:06\n", of(Some("Trips/My map.jpg"), Some(AT))),
            (b"[Trash Info]\nPath=/mnt/disk/a\nDeletionDate=2026-02-03T04:05:06\n", of(Some("/mnt/disk/a"), Some(AT))),
            // In another order, with lines of its own, the ends of another system, and no last one.
            (b"[Trash Info]\r\nX-Other=1\r\nDeletionDate=2026-02-03T04:05:06\r\nPath=a", of(Some("a"), Some(AT))),
            // Only the first of a key counts, and nothing after another heading.
            (b"[Trash Info]\nPath=a\nPath=b\n[Other]\nDeletionDate=2026-02-03T04:05:06\n", of(Some("a"), None)),
            // What cannot be meant is missing.
            (b"[Trash Info]\nPath=../../etc/a\nDeletionDate=yesterday\n", of(None, None)),
            (b"[Trash Info]\nPath=\nDeletionDate=\nX-Rouge-Item=\nX-Rouge-Parent=0g\n", of(None, None)),
            (b"[Trash Info]\nPath=a%2F..%2Fb\n", of(None, None)),
            // A program that does not escape.
            (b"[Trash Info]\nPath=100% caf\xc3\xa9 %zz%4\n", of(Some("100% café %zz%4"), None)),
            (b"[Trash Info]", of(None, None)),
        ];
        for (text, expected) in cases {
            assert_eq!(read(text).unwrap(), expected, "{}", String::from_utf8_lossy(text));
        }
        assert_eq!(read(b"[Trash Info]\nX-Rouge-Item=00fF\n").unwrap().item, Some(vec![0, 255]));
        let none: [&[u8]; 4] = [b"", b"Path=a\n", b"\n[Trash Info]\nPath=a\n", b"[Trash Info] a\nPath=a\n"];
        for text in none {
            assert!(matches!(read(text), Err(RecordError::Unreadable)), "{}", String::from_utf8_lossy(text));
        }
        assert!(matches!(read(&[HEAD.as_bytes(), &vec![b'\n'; LARGEST_RECORD as usize]].concat()), Err(RecordError::Unreadable)));
        // Never waited on, and never followed.
        fs::remove_file(home.in_info(b"a")).unwrap();
        symlink(home.work.path(b"a"), home.in_info(b"a")).unwrap();
        home.work.write(b"a", "[Trash Info]\nPath=secret\n");
        assert!(matches!(home.record(b"a"), Err(RecordError::Unreadable)));
    }

    #[test]
    fn errors_name_no_path() {
        let other = || io::Error::from_raw_os_error(libc::EACCES);
        let moves = [
            TrashError::Exists,
            TrashError::Missing,
            TrashError::OtherItem,
            TrashError::OtherVolume,
            TrashError::IntoItself,
            TrashError::Unsupported,
            TrashError::InvalidName(Which::Source),
            TrashError::InvalidName(Which::Destination),
            TrashError::NoTrash,
            TrashError::Other(other()),
        ];
        let records = [RecordError::Missing, RecordError::Unreadable, RecordError::InvalidName, RecordError::NoTrash, RecordError::Other(other())];
        for text in moves.iter().map(ToString::to_string).chain(records.iter().map(ToString::to_string)) {
            assert!(!text.contains('/'), "{text}");
        }
    }
}
