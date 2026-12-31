//! Removing one item from the Trash for good (packages/fs/README.md;
//! docs/proposals/trash-removal.md, which says what is promised and what cannot be). It deletes a
//! person's files with no way back.
//!
//! The item is named by the identity it had when the person was asked, and so is its record. It is
//! moved by one rename, which never replaces, to `removing/<name>` in the same Trash and checked
//! there. A folder's content is then listed once, each entry with its identity and change time, and
//! only what is on that list is removed, deepest first. Before each removal the entry's folder is
//! opened anew, without leaving `removing`, following a link or crossing a mount, and name,
//! identity and change time are compared. What is left goes back to `files`.
//!
//! What a program adds to the folder, writes to or moves in after the rename has a change time that
//! is not older than the one the rename gave the item, both of the volume's own clock: it is not
//! listed, or not removed.
//!
//! There is no list on the disk: after a crash [`recover_trash_removals`] moves what is in
//! `removing` back to `files` and removes nothing. So a Trash on a full disk can still be emptied.
//! `removing` is locked, shared by removals and alone by a recovery.
//!
//! Linux only. It blocks, as `std::fs` does, for as long as there is to remove.

use std::ffi::{OsStr, OsString};
use std::io;
use std::os::fd::BorrowedFd;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// A folder with more entries than this, all levels counted, is refused: the list is in memory,
/// some 200 bytes an entry.
pub const MOST_ENTRIES: usize = 2_000_000;

/// The one thing a running removal and the thread that shows it share. For one removal.
#[derive(Debug, Default)]
pub struct RemoveControl {
    is_canceled: AtomicBool,
    removed: AtomicU64,
    listed: AtomicU64,
}

impl RemoveControl {
    pub fn new() -> RemoveControl {
        RemoveControl::default()
    }

    /// Asks it to stop before the next entry.
    pub fn cancel(&self) {
        self.is_canceled.store(true, Ordering::Relaxed);
    }

    /// The entries removed, and those listed so far.
    pub fn progress(&self) -> (u64, u64) {
        (self.removed.load(Ordering::Relaxed), self.listed.load(Ordering::Relaxed))
    }
}

/// How the removal of one item ended. `now` is the item's name in `files`, where it survives: None
/// if it could not be moved back, and [`recover_trash_removals`] is then to do it.
#[derive(Debug)]
pub enum Removal {
    /// The item is gone. `is_record_left`: its record could not be removed.
    Removed { entries: u64, is_record_left: bool },
    /// There is no item of that name.
    Missing,
    /// The item or its record is not the confirmed one. Nothing was removed.
    Changed { now: Option<OsString> },
    /// Part of the item is left, with its record. `removed` of the `listed` entries are gone.
    Partial { now: Option<OsString>, removed: u64, listed: u64, reason: Reason },
    /// Asked to stop. `removed` of the `listed` entries are gone; the rest is left.
    Stopped { now: Option<OsString>, removed: u64, listed: u64 },
    /// Nothing was removed.
    Failed { now: Option<OsString>, error: RemoveError },
}

/// Why part of an item is left: the first thing that the system refused, or else that there is
/// content that was not there, or not so, when the removal started.
#[derive(Debug)]
pub enum Reason {
    Kept,
    /// Something is mounted inside.
    OtherVolume,
    Other(io::Error),
}

#[derive(Debug)]
pub enum RemoveError {
    NoTrash,
    InvalidName,
    OtherVolume,
    Unsupported,
    /// The folder has more than [`MOST_ENTRIES`].
    TooMany,
    /// `EEXIST`: `removing` has an item of that name already, to be recovered first.
    Other(io::Error),
}

/// An item that an earlier removal left behind, and its name in `files` now.
#[derive(Debug, PartialEq, Eq)]
pub struct Recovered {
    pub name: OsString,
    pub now: Option<OsString>,
}

#[derive(Debug)]
pub enum Recovery {
    Done(Vec<Recovered>),
    /// A removal is under way, here or in another program: nothing was touched.
    Busy,
}

/// Removes the item `name` of the Trash folder `trash` for good, only if it has the identity `item`
/// and its record in `info` has the identity `record` (None: it had no record).
pub fn remove_from_trash(trash: BorrowedFd<'_>, name: &OsStr, item: &[u8], record: Option<&[u8]>, control: &RemoveControl) -> Removal {
    #[cfg(target_os = "linux")]
    return linux::remove(trash, name, item, record, control, |_| ());
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (trash, name, item, record, control);
        Removal::Failed { now: None, error: RemoveError::Unsupported }
    }
}

/// Moves what removals that did not end left in `removing` back to `files`. It removes nothing.
/// For an app's start.
pub fn recover_trash_removals(trash: BorrowedFd<'_>) -> Result<Recovery, RemoveError> {
    #[cfg(target_os = "linux")]
    return linux::recover(trash);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = trash;
        Err(RemoveError::Unsupported)
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;

#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::{CStr, CString, OsStr, OsString};
    use std::fs::File;
    use std::io::{self, Write};
    use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd};
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    use std::sync::atomic::Ordering;

    use super::super::trash::{PARTIAL, numbered, part, record_name};
    use super::super::identity::OnVolume;
    use super::super::{IdentityError, Unavailable, entry_name, identify_entries, identify_open, read_trash_record, stat_at};
    use super::{MOST_ENTRIES, Reason, Recovered, Recovery, Removal, RemoveControl, RemoveError};

    /// What a person needs on a folder to empty it, and to move it.
    const OWN: u32 = 0o700;
    /// The longest path of one call; a deeper folder is opened in steps.
    const LONGEST_PATH: usize = 4000;
    /// The index of the item's own parent: `removing`.
    const TOP: u32 = u32::MAX;

    /// Where the checks stop the process or interfere.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum At {
        /// Compared in `files`, not yet moved.
        Compared,
        /// Moved to `removing`.
        Aside,
        Listed,
        /// Before the entry that would be the removed one of this number (from 0) is compared.
        Entry(u64),
        /// All that was to be removed is, or the removal gave up: before the item's record is
        /// removed, or the rest goes back.
        Ending,
    }

    /// An entry of the list.
    struct Entry {
        parent: u32,
        name: CString,
        identity: Vec<u8>,
        facts: Facts,
        is_gone: bool,
    }

    /// Added to the time of change of the entries with these numbers: a check's file from a clock
    /// that was ahead.
    #[cfg(test)]
    thread_local!(pub(super) static AHEAD: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) });

    /// A time of change this far past the volume's present time was not given by its clock of now.
    /// The clock moves in steps of some milliseconds.
    const CLOCK_STEP_SECONDS: i64 = 1;

    #[derive(Clone, Copy)]
    struct Facts {
        device: u64,
        number: u64,
        mode: u32,
        links: u64,
        size: i64,
        written: (i64, i64),
        changed: (i64, i64),
    }

    impl Facts {
        fn of(directory: &File, name: &CStr) -> io::Result<Facts> {
            let s = stat_at(directory.as_raw_fd(), name)?;
            #[allow(clippy::unnecessary_cast)]
            #[cfg_attr(not(test), allow(unused_mut))]
            let mut facts = Facts {
                device: s.st_dev as u64,
                number: s.st_ino as u64,
                mode: s.st_mode as u32,
                links: s.st_nlink as u64,
                size: s.st_size as i64,
                written: (s.st_mtime as i64, s.st_mtime_nsec as i64),
                changed: (s.st_ctime as i64, s.st_ctime_nsec as i64),
            };
            #[cfg(test)]
            if AHEAD.with_borrow(|ahead| ahead.contains(&facts.number)) {
                facts.changed.0 += 3600;
            }
            Ok(facts)
        }

        fn is_folder(&self) -> bool {
            self.mode & libc::S_IFMT == libc::S_IFDIR
        }

        /// Whether a file was written to since it was listed. A change of its time of change tells
        /// it, but of one with several names: removing any of them changes that.
        fn is_changed(&self, now: &Facts) -> bool {
            if self.links == 1 { now.changed != self.changed } else { (now.written, now.size) != (self.written, self.size) }
        }
    }

    /// The three folders of a Trash, open.
    struct Trash {
        files: File,
        info: File,
        removing: File,
    }

    impl Trash {
        fn open(trash: BorrowedFd<'_>) -> Result<Trash, RemoveError> {
            let open = |name: &CStr| part(trash, name).map_err(RemoveError::Other)?.ok_or(RemoveError::NoTrash);
            let (files, info) = (open(c"files")?, open(c"info")?);
            // SAFETY: the name is NUL-terminated, and the folder is borrowed for the call.
            if unsafe { libc::mkdirat(trash.as_raw_fd(), c"removing".as_ptr(), 0o700) } != 0 {
                let e = io::Error::last_os_error();
                if e.kind() != io::ErrorKind::AlreadyExists {
                    return Err(RemoveError::Other(e));
                }
            }
            Ok(Trash { files, info, removing: open(c"removing")? })
        }

        /// Held until the folder is closed.
        fn lock(&self, how: libc::c_int) -> io::Result<()> {
            // SAFETY: the call takes a descriptor that is open and changes no memory.
            if unsafe { libc::flock(self.removing.as_raw_fd(), how) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
        }
    }

    pub(super) fn remove(
        trash: BorrowedFd<'_>,
        name: &OsStr,
        item: &[u8],
        record: Option<&[u8]>,
        control: &RemoveControl,
        mut at: impl FnMut(At),
    ) -> Removal {
        let untouched = |error| Removal::Failed { now: Some(name.into()), error };
        let Some(c_name) = entry_name(name) else {
            return Removal::Failed { now: None, error: RemoveError::InvalidName };
        };
        let trash = match Trash::open(trash) {
            Ok(trash) => trash,
            Err(e) => return untouched(e),
        };
        if let Err(e) = trash.lock(libc::LOCK_SH) {
            return untouched(RemoveError::Other(e));
        }
        let changed = || Removal::Changed { now: Some(name.into()) };
        match identity(&trash.files, name) {
            Ok(found) if found == item => {}
            Ok(_) => return changed(),
            Err(IdentityError::Missing) => return Removal::Missing,
            Err(IdentityError::Unavailable(Unavailable::OtherMount)) => return untouched(RemoveError::OtherVolume),
            Err(IdentityError::Other(e)) => return untouched(RemoveError::Other(e)),
            // Nothing proves that it is the one.
            Err(_) => return changed(),
        }
        let its_record = record_name(name);
        // A name too long to have a record beside it has none.
        let found = match identity(&trash.info, &its_record) {
            Err(IdentityError::Other(e)) if e.raw_os_error() == Some(libc::ENAMETOOLONG) => Err(IdentityError::Missing),
            found => found,
        };
        let is_its_record = match (found, record) {
            (Ok(found), Some(record)) => found == record,
            (Err(IdentityError::Missing), None) => true,
            (Err(IdentityError::Other(e)), _) => return untouched(RemoveError::Other(e)),
            _ => false,
        };
        if !is_its_record {
            return changed();
        }
        let before = match Facts::of(&trash.files, &c_name) {
            Ok(before) => before,
            Err(e) => return untouched(RemoveError::Other(e)),
        };
        at(At::Compared);
        // A folder moves to another one only if it can be written to: of the confirmed one only,
        // by a descriptor whose identity is compared.
        let needs_leave = before.is_folder() && before.mode & OWN != OWN;
        if needs_leave && let Err(e) = set_mode(&trash.files, &c_name, &before, before.mode | OWN) {
            return untouched(RemoveError::Other(e));
        }
        let restore = |folder: &File| {
            if needs_leave {
                let _ = set_mode(folder, &c_name, &before, before.mode);
            }
        };
        if let Err(e) = rename(&trash.files, &c_name, &trash.removing, &c_name) {
            restore(&trash.files);
            return match e.raw_os_error() {
                Some(libc::ENOENT) => Removal::Missing,
                Some(libc::EXDEV | libc::EBUSY) => untouched(RemoveError::OtherVolume),
                Some(libc::EINVAL | libc::ENOSYS | libc::EOPNOTSUPP) => untouched(RemoveError::Unsupported),
                _ => untouched(RemoveError::Other(e)),
            };
        }
        // The time the rename gave the item, by the volume's clock: the start.
        let start = Facts::of(&trash.removing, &c_name);
        at(At::Aside);
        let back = || give_back(&trash, name, record, 1);
        let failed = |error| {
            let now = back();
            restore(if now.as_deref() == Some(name) { &trash.files } else { &trash.removing });
            Removal::Failed { now, error }
        };
        let start = match start {
            Ok(facts) => facts,
            Err(e) => return failed(RemoveError::Other(e)),
        };
        if identity(&trash.removing, name).ok().as_deref() != Some(item) || (start.device, start.number) != (before.device, before.number) {
            return Removal::Changed { now: back() };
        }
        let mut reason = None;
        let top = Entry {
            parent: TOP,
            name: c_name.clone(),
            identity: item.to_vec(),
            // Its mode as it was, for when it stays.
            facts: Facts { mode: before.mode, ..start },
            is_gone: false,
        };
        let mut list = vec![top];
        control.listed.store(1, Ordering::Relaxed);
        if let Err(error) = fill(&trash.removing, &mut list, start.changed, control, &mut reason, MOST_ENTRIES) {
            restore_modes(&trash.removing, &list, 1);
            return failed(error);
        }
        at(At::Listed);
        let removed = empty(&trash, &mut list, record.map(|r| (its_record.as_os_str(), r)), control, &mut reason, &mut at);
        let listed = list.len() as u64;
        at(At::Ending);
        if list[0].is_gone {
            let is_record_left = record.is_some_and(|record| !remove_record(&trash.info, &its_record, record));
            return Removal::Removed { entries: removed, is_record_left };
        }
        restore_modes(&trash.removing, &list, 1);
        let now = back();
        // The item's own mode, where it now is.
        restore_modes(if now.as_deref() == Some(name) { &trash.files } else { &trash.removing }, &list[..1], 0);
        if control.is_canceled.load(Ordering::Relaxed) {
            return Removal::Stopped { now, removed, listed };
        }
        match reason {
            Some(Reason::Other(e)) if removed == 0 => Removal::Failed { now, error: RemoveError::Other(e) },
            reason => Removal::Partial { now, removed, listed, reason: reason.unwrap_or(Reason::Kept) },
        }
    }

    /// Adds to `list`, which holds the item, all that is in it and was not changed since `start`.
    fn fill(
        removing: &File,
        list: &mut Vec<Entry>,
        start: (i64, i64),
        control: &RemoveControl,
        reason: &mut Option<Reason>,
        most: usize,
    ) -> Result<(), RemoveError> {
        let mut at = 0;
        while at < list.len() {
            if control.is_canceled.load(Ordering::Relaxed) {
                return Ok(());
            }
            if list[at].facts.is_folder() {
                match names_in(removing, list, at) {
                    Err(e) => note(reason, e),
                    Ok((folder, names)) => {
                        let found = identify_entries(folder.as_fd(), names.iter().map(|n| OsStr::from_bytes(n.to_bytes())));
                        let looked: Vec<_> = names.iter().map(|name| Facts::of(&folder, name)).collect();
                        // The volume's present time, taken after every look, and only where one
                        // needs it: a time of change at or after the start.
                        let is_recent = |facts: &io::Result<Facts>| facts.as_ref().is_ok_and(|f| f.changed >= start);
                        let now = if looked.iter().any(is_recent) { volume_now(removing).ok() } else { None };
                        for ((name, identity), facts) in names.into_iter().zip(found.entries).zip(looked) {
                            let facts = match facts {
                                Ok(facts) => facts,
                                Err(e) => {
                                    note(reason, e);
                                    continue;
                                }
                            };
                            // Changed since the start, by the volume's clock. A time past its
                            // present one is no such time: it was there before, from a clock that
                            // was ahead.
                            let is_ahead = now.is_some_and(|(s, n)| facts.changed > (s + CLOCK_STEP_SECONDS, n));
                            if facts.changed >= start && !is_ahead {
                                reason.get_or_insert(Reason::Kept);
                                continue;
                            }
                            match identity {
                                Ok(identity) => list.push(Entry {
                                    parent: at as u32,
                                    name,
                                    identity: identity.as_bytes().to_vec(),
                                    facts,
                                    is_gone: false,
                                }),
                                Err(IdentityError::Missing) => {}
                                Err(IdentityError::Unavailable(Unavailable::OtherMount)) => note(reason, io::Error::from_raw_os_error(libc::EXDEV)),
                                Err(IdentityError::Other(e)) => note(reason, e),
                                Err(_) => note(reason, io::Error::from_raw_os_error(libc::EOPNOTSUPP)),
                            }
                            if list.len() > most {
                                return Err(RemoveError::TooMany);
                            }
                        }
                        control.listed.store(list.len() as u64, Ordering::Relaxed);
                    }
                }
            }
            at += 1;
        }
        Ok(())
    }

    /// The present time of the volume's clock: the time of change that it gives `removing` now.
    /// Setting a folder's own permissions again needs no room.
    fn volume_now(removing: &File) -> io::Result<(i64, i64)> {
        removing.set_permissions(removing.metadata()?.permissions())?;
        Ok(Facts::of(removing, c".")?.changed)
    }

    /// The folder `list[at]`, open and writable by the person, and the names in it.
    fn names_in(removing: &File, list: &[Entry], at: usize) -> io::Result<(File, Vec<CString>)> {
        let entry = &list[at];
        if entry.parent != TOP && entry.facts.mode & OWN != OWN {
            let parent = open_listed(removing, list, entry.parent as usize)?;
            set_mode(&parent, &entry.name, &entry.facts, entry.facts.mode | OWN)?;
        }
        let folder = open_listed(removing, list, at)?;
        let names = read_names(&folder)?;
        Ok((folder, names))
    }

    /// Removes what is listed, the last first, so that a folder's content goes before it. Gives
    /// the number of entries removed.
    fn empty(
        trash: &Trash,
        list: &mut [Entry],
        record: Option<(&OsStr, &[u8])>,
        control: &RemoveControl,
        reason: &mut Option<Reason>,
        at: &mut impl FnMut(At),
    ) -> u64 {
        let is_folder_item = list[0].facts.is_folder();
        let mut is_marked = false;
        let mut removed = 0;
        let volume = match OnVolume::of(trash.removing.as_fd()) {
            Ok(volume) => volume,
            Err(e) => {
                note(reason, io::Error::other(e));
                return 0;
            }
        };
        for index in (0..list.len()).rev() {
            if control.is_canceled.load(Ordering::Relaxed) {
                break;
            }
            at(At::Entry(removed));
            // Said in the record before the first thing in a folder goes.
            if is_folder_item && index > 0 && !is_marked && let Some((name, identity)) = record {
                is_marked = true;
                mark_partial(&trash.info, name, identity);
            }
            match remove_listed(&trash.removing, &volume, list, index) {
                Ok(true) => {
                    list[index].is_gone = true;
                    removed += 1;
                    control.removed.store(removed, Ordering::Relaxed);
                }
                // Somebody took it away.
                Ok(false) => {}
                Err(Reason::Other(e)) => note(reason, e),
                Err(Reason::OtherVolume) => *reason = Some(Reason::OtherVolume),
                Err(Reason::Kept) => {
                    reason.get_or_insert(Reason::Kept);
                }
            }
        }
        removed
    }

    /// Removes the entry `list[index]`, if it is still what was listed. False if it is not there.
    fn remove_listed(removing: &File, volume: &OnVolume, list: &[Entry], index: usize) -> Result<bool, Reason> {
        let entry = &list[index];
        let reason = |e: io::Error| match e.raw_os_error() {
            Some(libc::EXDEV | libc::EBUSY) => Reason::OtherVolume,
            Some(libc::ENOTEMPTY | libc::EEXIST) => Reason::Kept,
            _ => Reason::Other(e),
        };
        let gone = |e: io::Error| if e.raw_os_error() == Some(libc::ENOENT) { Ok(false) } else { Err(reason(e)) };
        let parent = if entry.parent == TOP { removing.try_clone() } else { open_listed(removing, list, entry.parent as usize) };
        let parent = match parent {
            Ok(parent) => parent,
            Err(e) => return gone(e),
        };
        match volume.identify(parent.as_fd(), &entry.name) {
            Ok(found) if found.as_bytes() == entry.identity => {}
            Ok(_) => return Err(Reason::Kept),
            Err(IdentityError::Missing) => return Ok(false),
            Err(IdentityError::Unavailable(Unavailable::OtherMount)) => return Err(Reason::OtherVolume),
            Err(IdentityError::Other(e)) => return Err(Reason::Other(e)),
            Err(_) => return Err(Reason::Kept),
        }
        let is_folder = entry.facts.is_folder();
        // Looked at last, right before the removal.
        let last = match Facts::of(&parent, &entry.name) {
            Ok(last) => last,
            Err(e) => return gone(e),
        };
        if (last.device, last.number) != (entry.facts.device, entry.facts.number) || (!is_folder && entry.facts.is_changed(&last)) {
            return Err(Reason::Kept);
        }
        let flags = if is_folder { libc::AT_REMOVEDIR } else { 0 };
        // SAFETY: the name is NUL-terminated and one entry's, and the folder is open.
        if unsafe { libc::unlinkat(parent.as_raw_fd(), entry.name.as_ptr(), flags) } == 0 {
            Ok(true)
        } else {
            gone(io::Error::last_os_error())
        }
    }

    /// Keeps the first error; it says more than that content was kept.
    fn note(reason: &mut Option<Reason>, e: io::Error) {
        if e.raw_os_error() == Some(libc::EXDEV) {
            *reason = Some(Reason::OtherVolume);
        } else if matches!(reason, None | Some(Reason::Kept)) {
            *reason = Some(Reason::Other(e));
        }
    }

    /// Opens the listed folder by its names from `removing`, never leaving it, following a link or
    /// crossing a mount, and only if it is the folder that was listed.
    fn open_listed(removing: &File, list: &[Entry], index: usize) -> io::Result<File> {
        let mut names = Vec::new();
        let mut at = index;
        loop {
            names.push(list[at].name.to_bytes());
            if list[at].parent == TOP {
                break;
            }
            at = list[at].parent as usize;
        }
        let mut folder: Option<File> = None;
        let mut path = Vec::new();
        let mut rest = names.into_iter().rev().peekable();
        while let Some(name) = rest.next() {
            if !path.is_empty() {
                path.push(b'/');
            }
            path.extend_from_slice(name);
            if rest.peek().is_none_or(|next| path.len() + 1 + next.len() > LONGEST_PATH) {
                let from = folder.as_ref().unwrap_or(removing);
                folder = Some(open_below(from, &CString::new(std::mem::take(&mut path))?)?);
            }
        }
        let folder = folder.expect("an entry has a name");
        let found = Facts::of(&folder, c".")?;
        if (found.device, found.number) != (list[index].facts.device, list[index].facts.number) {
            // Another folder has its place: what was listed is not there.
            return Err(io::Error::from_raw_os_error(libc::ENOENT));
        }
        Ok(folder)
    }

    fn open_below(directory: &File, path: &CStr) -> io::Result<File> {
        // SAFETY: a struct of three numbers, for which 0 is a value.
        let mut how: libc::open_how = unsafe { std::mem::zeroed() };
        how.flags = (libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC) as u64;
        how.resolve = libc::RESOLVE_BENEATH | libc::RESOLVE_NO_XDEV | libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS;
        // SAFETY: the path is NUL-terminated, and `how` and its size are what openat2 reads.
        let fd = unsafe { libc::syscall(libc::SYS_openat2, directory.as_raw_fd(), path.as_ptr(), &raw const how, size_of_val(&how)) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `fd` was just returned by openat2 and nothing else holds it.
        Ok(unsafe { File::from_raw_fd(fd as libc::c_int) })
    }

    /// The names in an open folder, without `.` and `..`.
    fn read_names(folder: &File) -> io::Result<Vec<CString>> {
        // A descriptor of its own, which the stream takes and closes.
        // SAFETY: the name is NUL-terminated, and the folder is open.
        let fd = unsafe { libc::openat(folder.as_raw_fd(), c".".as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `fd` is a folder's and nothing else holds it.
        let stream = unsafe { libc::fdopendir(fd) };
        if stream.is_null() {
            let e = io::Error::last_os_error();
            // SAFETY: the stream was not made, so the descriptor is still this function's.
            unsafe { libc::close(fd) };
            return Err(e);
        }
        let mut names = Vec::new();
        let result = loop {
            // SAFETY: the thread's own errno, which tells the end from a failure.
            unsafe { *libc::__errno_location() = 0 };
            // SAFETY: the stream is open and used by this thread alone.
            let entry = unsafe { libc::readdir(stream) };
            if entry.is_null() {
                let e = io::Error::last_os_error();
                break if e.raw_os_error() == Some(0) { Ok(()) } else { Err(e) };
            }
            // SAFETY: the entry's name is NUL-terminated and lasts until the next call.
            let name = unsafe { CStr::from_ptr((*entry).d_name.as_ptr()) };
            if name != c"." && name != c".." {
                names.push(name.to_owned());
            }
        };
        // SAFETY: the stream is open and not used again.
        unsafe { libc::closedir(stream) };
        result.map(|()| names)
    }

    /// Sets the permissions of the folder `name`, if it is still the listed one: by a descriptor of
    /// it, so that nothing that takes its name gets them.
    fn set_mode(directory: &File, name: &CStr, listed: &Facts, mode: u32) -> io::Result<()> {
        // SAFETY: the name is NUL-terminated, and the folder is open.
        let fd = unsafe { libc::openat(directory.as_raw_fd(), name.as_ptr(), libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `fd` was just returned by openat and nothing else holds it.
        let item = unsafe { File::from_raw_fd(fd) };
        let found = {
            use std::os::unix::fs::MetadataExt;
            let m = item.metadata()?;
            Facts { device: m.dev(), number: m.ino(), mode: m.mode(), ..*listed }
        };
        if (found.device, found.number) != (listed.device, listed.number) || !found.is_folder() {
            return Err(io::Error::from_raw_os_error(libc::ENOENT));
        }
        let path = CString::new(format!("/proc/self/fd/{}", item.as_raw_fd()))?;
        // SAFETY: the path is NUL-terminated; it leads to what `item` holds open.
        if unsafe { libc::chmod(path.as_ptr(), mode & 0o7777) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }

    /// Gives the folders that stay their permissions back, from `from` on, the deepest first.
    fn restore_modes(removing: &File, list: &[Entry], from: usize) {
        for index in (from..list.len()).rev() {
            let entry = &list[index];
            if entry.is_gone || !entry.facts.is_folder() || entry.facts.mode & OWN == OWN {
                continue;
            }
            let parent = if entry.parent == TOP { removing.try_clone() } else { open_listed(removing, list, entry.parent as usize) };
            if let Ok(parent) = parent {
                let _ = set_mode(&parent, &entry.name, &entry.facts, entry.facts.mode);
            }
        }
    }

    fn identity(directory: &File, name: &OsStr) -> Result<Vec<u8>, IdentityError> {
        let found = identify_entries(directory.as_fd(), [name]).entries.pop().expect("one answer for one name");
        found.map(|i| i.as_bytes().to_vec())
    }

    fn rename(from: &File, name: &CStr, to: &File, new: &CStr) -> io::Result<()> {
        super::super::sys::rename(from.as_raw_fd(), name, to.as_raw_fd(), new)
    }

    /// Writes into the confirmed record that the folder's content is going. As far as it can: a
    /// full disk must not keep a Trash from being emptied.
    fn mark_partial(info: &File, name: &OsStr, record: &[u8]) {
        let Some(name) = entry_name(name) else { return };
        let flags = libc::O_WRONLY | libc::O_APPEND | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC;
        // SAFETY: the name is NUL-terminated, and the folder is open.
        let fd = unsafe { libc::openat(info.as_raw_fd(), name.as_ptr(), flags) };
        if fd < 0 {
            return;
        }
        // SAFETY: `fd` was just returned by openat and nothing else holds it.
        let mut file = unsafe { File::from_raw_fd(fd) };
        let is_record = file.metadata().is_ok_and(|m| m.is_file()) && identify_open(file.as_fd()).is_ok_and(|i| i.as_bytes() == record);
        if is_record {
            let _ = file.write_all(format!("\n{PARTIAL}=true\n").as_bytes()).and_then(|()| file.sync_data());
        }
    }

    /// Removes the record, if it is the confirmed one. False if it is left.
    fn remove_record(info: &File, name: &OsStr, record: &[u8]) -> bool {
        match identity(info, name) {
            Ok(found) if found == record => super::super::trash::remove(info, name).is_ok(),
            Err(IdentityError::Missing) => true,
            _ => false,
        }
    }

    /// Moves `removing/<name>` back to `files`, under its name or the next free one, and takes the
    /// record that has the identity `record` along. Gives the name it has there. `first` is 2 where
    /// the item's own name is not to be had.
    fn give_back(trash: &Trash, name: &OsStr, record: Option<&[u8]>, first: u32) -> Option<OsString> {
        let c_name = entry_name(name)?;
        let old = record_name(name);
        let old_name = entry_name(&old);
        for number in first..=1000 {
            // Its own name first, also one that is too long to be numbered as it is.
            let to = if number == 1 { name.to_owned() } else { numbered(name, number) };
            let c_to = entry_name(&to)?;
            if number == 1 {
                match rename(&trash.removing, &c_name, &trash.files, &c_to) {
                    Ok(()) => return Some(to),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(_) => return None,
                }
            }
            // Under another name: the record gets that name first, as a second one, which replaces
            // nothing; its first goes once the item is there.
            let new = record_name(&to);
            let new_name = entry_name(&new)?;
            let carried = old_name.as_ref().filter(|_| record.is_some_and(|r| identity(&trash.info, &old).is_ok_and(|found| found == r)));
            match carried {
                Some(old_name) => {
                    let info = trash.info.as_raw_fd();
                    // SAFETY: both names are NUL-terminated, and the folder is open.
                    if unsafe { libc::linkat(info, old_name.as_ptr(), info, new_name.as_ptr(), 0) } != 0 {
                        if io::Error::last_os_error().kind() == io::ErrorKind::AlreadyExists {
                            continue;
                        }
                        return None;
                    }
                }
                // A record without an item holds its name.
                None if stat_at(trash.info.as_raw_fd(), &new_name).is_ok() => continue,
                None => {}
            }
            let moved = rename(&trash.removing, &c_name, &trash.files, &c_to);
            if carried.is_some() {
                let _ = super::super::trash::remove(&trash.info, if moved.is_ok() { &old } else { &new });
            }
            match moved {
                Ok(()) => return Some(to),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(_) => return None,
            }
        }
        None
    }

    pub(super) fn recover(trash: BorrowedFd<'_>) -> Result<Recovery, RemoveError> {
        let folders = Trash::open(trash)?;
        if let Err(e) = folders.lock(libc::LOCK_EX | libc::LOCK_NB) {
            return if e.kind() == io::ErrorKind::WouldBlock { Ok(Recovery::Busy) } else { Err(RemoveError::Other(e)) };
        }
        let mut recovered = Vec::new();
        for name in read_names(&folders.removing).map_err(RemoveError::Other)? {
            let name = OsString::from_vec(name.into_bytes());
            // The record is this item's if it says so.
            let own = identity(&folders.removing, &name).ok();
            let said = read_trash_record(trash, &name).ok().and_then(|r| r.item);
            let is_its = own.is_some() && said == own;
            // A record of the name that names another item would give this one its place and date.
            let is_anothers = own.is_some() && said.is_some() && !is_its;
            let record = is_its.then(|| identity(&folders.info, &record_name(&name)).ok()).flatten();
            let now = give_back(&folders, &name, record.as_deref(), if is_anothers { 2 } else { 1 });
            recovered.push(Recovered { name, now });
        }
        Ok(Recovery::Done(recovered))
    }
}
