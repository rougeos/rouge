//! Removing one item from the Trash for good (packages/fs/README.md;
//! docs/proposals/trash-removal.md, which has each step, what a crash leaves after it, what is
//! promised and what cannot be). It deletes a person's files with no way back.
//!
//! **The item never moves.** It is removed where it is, in `files`, and its record stays in `info`
//! until nothing of the item is left. So there is nothing to bring back after a stop or a crash.
//!
//! The item is named by the identity it had when the person was asked, and so is its record. A
//! folder's content is listed once, each entry with its identity and change time, and only what is
//! on that list is removed, deepest first. Before each removal the way to the entry is walked from
//! `files`, one name at a time, with the identity of every folder on it compared, then the entry's
//! identity and change time.
//!
//! What a program adds to the folder, writes to or renames in it after the start has a change time
//! that is not older than the start, a time of the volume's own clock: it is not listed, or not
//! removed.
//!
//! Before the first entry of a folder goes, its record is marked, where it can be written, as one
//! in which something may be gone: a removal of it began and did not end. That never stands in the
//! way of the removal.
//!
//! Linux only. It blocks, as `std::fs` does, for as long as there is to remove.

use std::ffi::OsStr;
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

/// How the removal of one item ended. What is left of it is in `files` under its name.
#[derive(Debug)]
pub enum Removal {
    /// The item is gone. `is_record_left`: its record could not be removed.
    Removed { entries: u64, is_record_left: bool },
    /// There is no item of that name.
    Missing,
    /// The item or its record is not the confirmed one. Nothing was removed.
    Changed,
    /// Part of the item is left. `removed` of the `listed` entries are gone. `is_marked`: its
    /// record says that something in it may be gone: a removal of it began and did not end.
    Partial { removed: u64, listed: u64, is_marked: bool, reason: Reason },
    /// Asked to stop. `removed` of the `listed` entries are gone; the rest is left.
    Stopped { removed: u64, listed: u64, is_marked: bool },
    /// Nothing was removed.
    Failed { error: RemoveError },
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
    Other(io::Error),
}

/// Removes the item `name` of the Trash folder `trash` for good, only if it has the identity `item`
/// and its record in `info` has the identity `record` (None: it had no record).
pub fn remove_from_trash(trash: BorrowedFd<'_>, name: &OsStr, item: &[u8], record: Option<&[u8]>, control: &RemoveControl) -> Removal {
    #[cfg(target_os = "linux")]
    return linux::remove(trash, name, item, record, control, MOST_ENTRIES, |_| ());
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (trash, name, item, record, control);
        Removal::Failed { error: RemoveError::Unsupported }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;

#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::{CStr, CString, OsStr};
    use std::fs::{File, OpenOptions};
    use std::io::{self, Read, Write};
    use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd};
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    use super::super::identity::OnVolume;
    use super::super::trash::{LARGEST_RECORD, PARTIAL, record_name, says_partial};
    use super::super::{IdentityError, Unavailable, entry_name, identify_entries, stat_at};
    use super::{Reason, Removal, RemoveControl, RemoveError};

    /// What a person needs on a folder to empty it: the owner's bits, which are all that is added.
    const OWN: u32 = 0o700;
    /// The index of the item's own parent: `files`.
    const TOP: u32 = u32::MAX;

    /// Where the checks stop the process or interfere.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum At {
        /// The item's name compared; the item is not held yet.
        Named,
        /// The item and its record compared, and held.
        Compared,
        /// The start is taken.
        Started,
        Listed,
        /// The record is marked, or could not be.
        Marked,
        /// Before the entry that would be the removed one of this number (from 0) is compared.
        Entry(u64),
        /// All that was to be removed is, or the removal gave up: before the item's record is
        /// removed.
        Ending,
    }

    /// An entry of the list.
    struct Entry {
        parent: u32,
        name: CString,
        identity: Vec<u8>,
        facts: Facts,
        is_gone: bool,
        /// A folder that got the owner's bits for this.
        is_widened: bool,
    }

    // Added to the time of change of the entries with these numbers: a check's file from a clock
    // that was ahead.
    #[cfg(test)]
    thread_local!(pub(super) static AHEAD: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) });

    /// A time of change this far past the volume's present time was not given by its clock of now.
    /// The clock moves in steps of some milliseconds.
    const CLOCK_STEP_SECONDS: i64 = 1;

    /// How long a removal that waits for another one of the same item sleeps between two looks.
    const WAIT: Duration = Duration::from_millis(20);

    // What a check interferes with: the seconds that the volume's clock is read behind, what runs
    // before each sync, and fails it where it answers false, and what runs once a folder's names
    // are read.
    #[cfg(test)]
    type Sync = Box<dyn FnMut(&'static str) -> bool>;
    #[cfg(test)]
    thread_local! {
        pub(super) static BACK: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
        pub(super) static SYNC: std::cell::RefCell<Option<Sync>> = const { std::cell::RefCell::new(None) };
        pub(super) static AFTER_NAMES: std::cell::RefCell<Option<Box<dyn FnMut()>>> = const { std::cell::RefCell::new(None) };
    }

    /// Puts what is held on the disk. `_what` names it for a check.
    fn sync(held: &File, _what: &'static str) -> io::Result<()> {
        #[cfg(test)]
        if _what == "files" && std::env::var_os("KIT_TRASH_NO_SYNC").is_some() {
            return Ok(());
        }
        #[cfg(test)]
        if SYNC.with_borrow_mut(|sync| sync.as_mut().is_some_and(|sync| !sync(_what))) {
            return Err(io::Error::from_raw_os_error(libc::EIO));
        }
        held.sync_all()
    }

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
        /// Of the entry `name` of `directory`.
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

        /// Of what is held open.
        fn of_open(item: &File) -> io::Result<Facts> {
            let m = item.metadata()?;
            Ok(Facts {
                device: m.dev(),
                number: m.ino(),
                mode: m.mode(),
                links: m.nlink(),
                size: m.size() as i64,
                written: (m.mtime(), m.mtime_nsec()),
                changed: (m.ctime(), m.ctime_nsec()),
            })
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

    /// The two folders of a Trash, open, and their volume.
    struct Trash {
        files: File,
        info: File,
        volume: OnVolume,
    }

    impl Trash {
        /// Below the Trash folder, following no link and crossing no mount.
        fn open(trash: BorrowedFd<'_>) -> Result<Trash, RemoveError> {
            let part = |name: &CStr| {
                let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW;
                let folder = open_beneath(trash.as_raw_fd(), name, flags).map_err(|e| match e.raw_os_error() {
                    Some(libc::ENOENT | libc::ENOTDIR | libc::ELOOP | libc::EXDEV) => RemoveError::NoTrash,
                    Some(libc::ENOSYS) => RemoveError::Unsupported,
                    _ => RemoveError::Other(e),
                })?;
                // SAFETY: the call takes nothing and cannot fail.
                let person = unsafe { libc::geteuid() };
                let owner = folder.metadata().map_err(RemoveError::Other)?.uid();
                if owner == person { Ok(folder) } else { Err(RemoveError::NoTrash) }
            };
            let (files, info) = (part(c"files")?, part(c"info")?);
            let volume = OnVolume::of(files.as_fd()).map_err(|e| match e {
                IdentityError::Other(e) => RemoveError::Other(e),
                _ => RemoveError::Unsupported,
            })?;
            Ok(Trash { files, info, volume })
        }
    }

    pub(super) fn remove(
        trash: BorrowedFd<'_>,
        name: &OsStr,
        item: &[u8],
        record: Option<&[u8]>,
        control: &RemoveControl,
        most: usize,
        mut at: impl FnMut(At),
    ) -> Removal {
        let failed = |error| Removal::Failed { error };
        let Some(c_name) = entry_name(name) else {
            return failed(RemoveError::InvalidName);
        };
        let trash = match Trash::open(trash) {
            Ok(trash) => trash,
            Err(e) => return failed(e),
        };
        match identity(&trash.files, name) {
            Ok(found) if found == item => {}
            Ok(_) => return Removal::Changed,
            Err(IdentityError::Missing) => return Removal::Missing,
            Err(IdentityError::Unavailable(Unavailable::OtherMount)) => return failed(RemoveError::OtherVolume),
            Err(IdentityError::Other(e)) => return failed(RemoveError::Other(e)),
            // Nothing proves that it is the one.
            Err(_) => return Removal::Changed,
        }
        at(At::Named);
        // Held from here on: what is changed on the item is changed through this.
        let held = match open_beneath(trash.files.as_raw_fd(), &c_name, libc::O_PATH | libc::O_NOFOLLOW) {
            Ok(held) => held,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Removal::Missing,
            Err(e) => return failed(RemoveError::Other(e)),
        };
        if trash.volume.identify_held(held.as_fd()).ok().is_none_or(|found| found.as_bytes() != item) {
            return Removal::Changed;
        }
        let its_record = record_name(name);
        let found = record_identity(&trash.info, &its_record);
        let held_record = match (found, record, entry_name(&its_record)) {
            (Ok(found), Some(record), Some(c_record)) if found == record => {
                let held = open_beneath(trash.info.as_raw_fd(), &c_record, libc::O_PATH | libc::O_NOFOLLOW).ok();
                let is_it = |held: &File| trash.volume.identify_held(held.as_fd()).is_ok_and(|i| i.as_bytes() == record);
                match held.filter(is_it) {
                    Some(held) => Some(held),
                    None => return Removal::Changed,
                }
            }
            (Err(IdentityError::Missing), None, _) => None,
            (Err(IdentityError::Other(e)), ..) => return failed(RemoveError::Other(e)),
            _ => return Removal::Changed,
        };
        // One removal at a time, of our own, marks and removes a record. Until the file is closed.
        let _lock = match &held_record {
            None => None,
            Some(held_record) => {
                let lock = match lock(held_record, control) {
                    Ok(lock) => lock,
                    Err(AskedToStop) => {
                        let is_marked = read_record(held_record).is_ok_and(|text| says_partial(&text));
                        return Removal::Stopped { removed: 0, listed: 0, is_marked };
                    }
                };
                // One that was waited for may have removed or changed them.
                match identity(&trash.files, name) {
                    Ok(found) if found == item => {}
                    Err(IdentityError::Missing) => return Removal::Missing,
                    Err(IdentityError::Other(e)) => return failed(RemoveError::Other(e)),
                    _ => return Removal::Changed,
                }
                if record_identity(&trash.info, &its_record).ok().as_deref() != record {
                    return Removal::Changed;
                }
                lock
            }
        };
        let top = match Facts::of_open(&held) {
            Ok(facts) => facts,
            Err(e) => return failed(RemoveError::Other(e)),
        };
        let mut mark = Mark::of(held_record);
        at(At::Compared);
        // Only what a folder holds is held against the start.
        let start = match if top.is_folder() { volume_now(&trash.files) } else { Ok((0, 0)) } {
            Ok(start) => Start { time: start, taken: Instant::now() },
            Err(e) => return failed(RemoveError::Other(e)),
        };
        at(At::Started);
        let mut reason = None;
        let entry = Entry { parent: TOP, name: c_name.clone(), identity: item.to_vec(), facts: top, is_gone: false, is_widened: false };
        let mut list = vec![entry];
        control.listed.store(1, Ordering::Relaxed);
        if let Err(error) = fill(&trash, &mut list, &start, control, &mut reason, most) {
            restore_modes(&trash, &list);
            return failed(error);
        }
        at(At::Listed);
        let beside = Beside { info: &trash.info, name: &its_record, record };
        let Some(removed) = empty(&trash, &mut list, &mut mark, &beside, control, &mut reason, &mut at) else {
            restore_modes(&trash, &list);
            return Removal::Changed;
        };
        let listed = list.len() as u64;
        at(At::Ending);
        if list[0].is_gone {
            let is_record_left = record.is_some() && !remove_record(&trash, &c_name, &beside, &mark);
            return Removal::Removed { entries: removed, is_record_left };
        }
        restore_modes(&trash, &list);
        if removed == 0 {
            mark.cut();
        }
        // What the record says now, not what this call did to it.
        let is_marked = beside.is_confirmed() && mark.is_said();
        if control.is_canceled.load(Ordering::Relaxed) {
            return Removal::Stopped { removed, listed, is_marked };
        }
        if removed == 0 {
            match identity(&trash.files, name) {
                Err(IdentityError::Missing) => return Removal::Missing,
                Ok(found) if found != item => return Removal::Changed,
                _ => {}
            }
        }
        match reason {
            Some(Reason::Other(e)) if removed == 0 => failed(RemoveError::Other(e)),
            reason => Removal::Partial { removed, listed, is_marked, reason: reason.unwrap_or(Reason::Kept) },
        }
    }

    /// Adds to `list`, which holds the item, all that is in it and was not changed since `start`.
    fn fill(
        trash: &Trash,
        list: &mut Vec<Entry>,
        start: &Start,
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
                match names_in(trash, list, at, most) {
                    // It went while the list was made: nothing to say of it.
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => note(reason, e),
                    Ok((_, None)) => return Err(RemoveError::TooMany),
                    Ok((folder, Some(names))) => {
                        let found: Vec<_> = names.iter().map(|name| trash.volume.identify(folder.as_fd(), name)).collect();
                        let looked: Vec<_> = names.iter().map(|name| Facts::of(&folder, name)).collect();
                        // The volume's present time, taken after every look, and only where one
                        // needs it: a time of change at or after the start.
                        let is_recent = |facts: &io::Result<Facts>| facts.as_ref().is_ok_and(|f| f.changed >= start.time);
                        // Never behind the start and the time that has passed since: a clock set
                        // back during the listing would make what is new look like one from ahead.
                        let now = if looked.iter().any(is_recent) {
                            volume_now(&trash.files).ok().map(|now| now.max(start.floor()))
                        } else {
                            None
                        };
                        for ((name, identity), facts) in names.into_iter().zip(found).zip(looked) {
                            let facts = match facts {
                                Ok(facts) => facts,
                                // Gone since its name was read.
                                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                                Err(e) => {
                                    note(reason, e);
                                    continue;
                                }
                            };
                            // Changed since the start, by the volume's clock. A time past its
                            // present one is no such time: it was there before, from a clock that
                            // was ahead.
                            let is_ahead = now.is_some_and(|(s, n)| facts.changed > (s + CLOCK_STEP_SECONDS, n));
                            if facts.changed >= start.time && !is_ahead {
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
                                    is_widened: false,
                                }),
                                Err(IdentityError::Missing) => {}
                                Err(IdentityError::Unavailable(Unavailable::OtherMount)) => {
                                    note(reason, io::Error::from_raw_os_error(libc::EXDEV))
                                }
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

    /// The present time of the volume's clock: the time of change that it gives `files` now.
    /// Setting a folder's own permissions again needs no room.
    pub(super) fn volume_now(files: &File) -> io::Result<(i64, i64)> {
        files.set_permissions(files.metadata()?.permissions())?;
        let m = files.metadata()?;
        #[cfg(test)]
        return Ok((m.ctime() - BACK.get(), m.ctime_nsec()));
        #[cfg(not(test))]
        Ok((m.ctime(), m.ctime_nsec()))
    }

    /// The folder `list[at]`, open and writable by the person, and the names in it: None if they
    /// are more than `most`.
    fn names_in(trash: &Trash, list: &mut [Entry], at: usize, most: usize) -> io::Result<(File, Option<Vec<CString>>)> {
        let folder = walk(trash, list, at)?;
        let mode = list[at].facts.mode;
        if mode & OWN != OWN {
            set_mode(&folder, mode | OWN)?;
            list[at].is_widened = true;
        }
        let names = read_names(&folder, most)?;
        #[cfg(test)]
        AFTER_NAMES.with_borrow_mut(|after| {
            if let Some(after) = after {
                after();
            }
        });
        Ok((folder, names))
    }

    /// Removes what is listed, the last first, so that a folder's content goes before it. Gives
    /// the number of entries removed: None if the record was no longer as confirmed before the
    /// first, and nothing was removed.
    fn empty(
        trash: &Trash,
        list: &mut [Entry],
        mark: &mut Mark,
        beside: &Beside<'_>,
        control: &RemoveControl,
        reason: &mut Option<Reason>,
        at: &mut impl FnMut(At),
    ) -> Option<u64> {
        let mut removed = 0;
        let mut is_tried = false;
        let mut is_looked = false;
        for index in (0..list.len()).rev() {
            if control.is_canceled.load(Ordering::Relaxed) {
                break;
            }
            at(At::Entry(removed));
            // The listing may have taken long: the record is looked at once more.
            if !is_looked {
                is_looked = true;
                if !beside.is_as(mark) {
                    return None;
                }
            }
            // Said in the record before the first thing in a folder goes, where it can be.
            if index > 0 && !is_tried {
                is_tried = true;
                mark.write();
                at(At::Marked);
            }
            match remove_listed(trash, list, index) {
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
        Some(removed)
    }

    /// Removes the entry `list[index]`, if it is still what was listed. False if it is not there.
    fn remove_listed(trash: &Trash, list: &[Entry], index: usize) -> Result<bool, Reason> {
        let entry = &list[index];
        let reason = |e: io::Error| match e.raw_os_error() {
            Some(libc::EXDEV | libc::EBUSY) => Reason::OtherVolume,
            Some(libc::ENOTEMPTY | libc::EEXIST) => Reason::Kept,
            _ => Reason::Other(e),
        };
        let gone = |e: io::Error| if e.raw_os_error() == Some(libc::ENOENT) { Ok(false) } else { Err(reason(e)) };
        let walked;
        let parent = if entry.parent == TOP {
            &trash.files
        } else {
            walked = walk(trash, list, entry.parent as usize);
            match &walked {
                Ok(parent) => parent,
                Err(e) => return gone(io::Error::from_raw_os_error(e.raw_os_error().unwrap_or(libc::EIO))),
            }
        };
        match trash.volume.identify(parent.as_fd(), &entry.name) {
            Ok(found) if found.as_bytes() == entry.identity => {}
            Ok(_) => return Err(Reason::Kept),
            Err(IdentityError::Missing) => return Ok(false),
            Err(IdentityError::Unavailable(Unavailable::OtherMount)) => return Err(Reason::OtherVolume),
            Err(IdentityError::Other(e)) => return Err(Reason::Other(e)),
            Err(_) => return Err(Reason::Kept),
        }
        let is_folder = entry.facts.is_folder();
        // Looked at last, right before the removal.
        let last = match Facts::of(parent, &entry.name) {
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

    /// Opens the listed folder `list[index]` from `files`, one name at a time, each folder on the
    /// way compared with the listed one, the item included.
    fn walk(trash: &Trash, list: &[Entry], index: usize) -> io::Result<File> {
        let mut way = vec![index];
        while list[way[way.len() - 1]].parent != TOP {
            way.push(list[way[way.len() - 1]].parent as usize);
        }
        let mut folder: Option<File> = None;
        for &at in way.iter().rev() {
            let from = folder.as_ref().unwrap_or(&trash.files);
            let next = open_beneath(from.as_raw_fd(), &list[at].name, libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW)?;
            match trash.volume.identify_held(next.as_fd()) {
                Ok(found) if found.as_bytes() == list[at].identity => {}
                // Another folder has its place: what was listed is not there.
                Ok(_) => return Err(io::Error::from_raw_os_error(libc::ENOENT)),
                Err(IdentityError::Unavailable(Unavailable::OtherMount)) => return Err(io::Error::from_raw_os_error(libc::EXDEV)),
                Err(IdentityError::Other(e)) => return Err(e),
                Err(IdentityError::Missing) => return Err(io::Error::from_raw_os_error(libc::ENOENT)),
                Err(_) => return Err(io::Error::from_raw_os_error(libc::EOPNOTSUPP)),
            }
            folder = Some(next);
        }
        Ok(folder.expect("an entry has a name"))
    }

    /// Opens `name` of `directory`: that entry itself, on the same mount.
    pub(super) fn open_beneath(directory: libc::c_int, name: &CStr, flags: libc::c_int) -> io::Result<File> {
        // SAFETY: a struct of three numbers, for which 0 is a value.
        let mut how: libc::open_how = unsafe { std::mem::zeroed() };
        how.flags = (flags | libc::O_CLOEXEC) as u64;
        how.resolve = libc::RESOLVE_BENEATH | libc::RESOLVE_NO_XDEV | libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS;
        // SAFETY: the name is NUL-terminated, and `how` and its size are what openat2 reads.
        let fd = unsafe { libc::syscall(libc::SYS_openat2, directory, name.as_ptr(), &raw const how, size_of_val(&how)) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `fd` was just returned by openat2 and nothing else holds it.
        Ok(unsafe { File::from_raw_fd(fd as libc::c_int) })
    }

    /// The names in an open folder, without `.` and `..`: None, with no more read, if they are more
    /// than `most`.
    pub(super) fn read_names(folder: &File, most: usize) -> io::Result<Option<Vec<CString>>> {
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
                break if e.raw_os_error() == Some(0) { Ok(true) } else { Err(e) };
            }
            // SAFETY: the entry's name is NUL-terminated and lasts until the next call.
            let name = unsafe { CStr::from_ptr((*entry).d_name.as_ptr()) };
            if name != c"." && name != c".." {
                if names.len() == most {
                    break Ok(false);
                }
                names.push(name.to_owned());
            }
        };
        // SAFETY: the stream is open and not used again.
        unsafe { libc::closedir(stream) };
        result.map(|is_all| is_all.then_some(names))
    }

    /// The path that leads to what `held` holds open, whatever its name is by now.
    fn path_of(held: &File) -> String {
        format!("/proc/self/fd/{}", held.as_raw_fd())
    }

    fn set_mode(held: &File, mode: u32) -> io::Result<()> {
        std::fs::set_permissions(path_of(held), std::fs::Permissions::from_mode(mode & 0o7777))
    }

    /// Gives the folders that stay their permissions back, the deepest first.
    fn restore_modes(trash: &Trash, list: &[Entry]) {
        for index in (0..list.len()).rev() {
            let entry = &list[index];
            if entry.is_gone || !entry.is_widened {
                continue;
            }
            if let Ok(folder) = walk(trash, list, index) {
                let _ = set_mode(&folder, entry.facts.mode);
            }
        }
    }

    fn identity(directory: &File, name: &OsStr) -> Result<Vec<u8>, IdentityError> {
        let found = identify_entries(directory.as_fd(), [name]).entries.pop().expect("one answer for one name");
        found.map(|i| i.as_bytes().to_vec())
    }

    /// The start of a removal: the volume's time, and when it was read.
    struct Start {
        time: (i64, i64),
        taken: Instant,
    }

    impl Start {
        /// What the volume's clock cannot be behind by now, if nobody has set it.
        fn floor(&self) -> (i64, i64) {
            let passed = self.taken.elapsed();
            let nanos = self.time.1 + i64::from(passed.subsec_nanos());
            (self.time.0 + passed.as_secs() as i64 + nanos / 1_000_000_000, nanos % 1_000_000_000)
        }
    }

    struct AskedToStop;

    /// An advisory lock on the record, which our own removals of its item take, until the file that
    /// comes back is closed. None: the record cannot be opened or the system gives no lock.
    fn lock(record: &File, control: &RemoveControl) -> Result<Option<File>, AskedToStop> {
        if !record.metadata().is_ok_and(|m| m.is_file()) {
            return Ok(None);
        }
        let open = |options: &mut OpenOptions| options.custom_flags(libc::O_NONBLOCK).open(path_of(record));
        let Ok(file) = open(OpenOptions::new().read(true)).or_else(|_| open(OpenOptions::new().append(true))) else {
            return Ok(None);
        };
        loop {
            // SAFETY: the file is open; the call takes no memory of ours.
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
                return Ok(Some(file));
            }
            if io::Error::last_os_error().kind() != io::ErrorKind::WouldBlock {
                return Ok(None);
            }
            if control.is_canceled.load(Ordering::Relaxed) {
                return Err(AskedToStop);
            }
            std::thread::sleep(WAIT);
        }
    }

    /// The identity of the record `name`. A name too long to have a record beside it has none.
    fn record_identity(info: &File, name: &OsStr) -> Result<Vec<u8>, IdentityError> {
        match identity(info, name) {
            Err(IdentityError::Other(e)) if e.raw_os_error() == Some(libc::ENAMETOOLONG) => Err(IdentityError::Missing),
            found => found,
        }
    }

    /// The record's place in `info`, and the identity that was confirmed for it.
    struct Beside<'a> {
        info: &'a File,
        name: &'a OsStr,
        record: Option<&'a [u8]>,
    }

    impl Beside<'_> {
        /// Whether the name still has the confirmed record, or still none.
        fn is_confirmed(&self) -> bool {
            match record_identity(self.info, self.name) {
                Ok(found) => self.record == Some(found.as_slice()),
                Err(IdentityError::Missing) => self.record.is_none(),
                Err(_) => false,
            }
        }

        /// Whether it is that record with the size and time of change it had when it was held, or
        /// that our own write gave it.
        fn is_as(&self, mark: &Mark) -> bool {
            let now = || entry_name(self.name).and_then(|name| Facts::of(self.info, &name).ok());
            self.is_confirmed() && (self.record.is_none() || now().is_some_and(|now| Some((now.size, now.changed)) == mark.seen))
        }
    }

    /// The mark in the item's record: something in it may be gone, a removal of it began.
    struct Mark {
        /// The confirmed record, held: nothing else is written to.
        record: Option<File>,
        /// Its size and time of change, as confirmed or as our own write left them.
        seen: Option<(i64, (i64, i64))>,
        /// The record as written to by this call, and its length before.
        written: Option<(File, u64)>,
    }

    fn mark_line() -> String {
        format!("\n{PARTIAL}=true\n")
    }

    impl Mark {
        fn of(record: Option<File>) -> Mark {
            let seen = record.as_ref().and_then(|record| Facts::of_open(record).ok()).map(|f| (f.size, f.changed));
            Mark { record, seen, written: None }
        }

        /// Whether the record says it, as it reads now.
        fn is_said(&self) -> bool {
            self.record.as_ref().is_some_and(|record| read_record(record).is_ok_and(|text| says_partial(&text)))
        }

        /// Takes note of what our own write left, if the record has the length that it gave.
        fn saw(&mut self, length: u64) {
            if let Some(Ok(now)) = self.record.as_ref().map(Facts::of_open)
                && now.size as u64 == length
            {
                self.seen = Some((now.size, now.changed));
            }
        }

        /// Writes it and syncs it, where that can be done: a regular file that can be read, with no
        /// other name, that stays readable with the line added. A mark that is there is only synced.
        fn write(&mut self) {
            let Some(record) = &self.record else { return };
            let Ok(text) = read_record(record) else { return };
            if says_partial(&text) {
                // Another call may have written it and not synced it yet.
                if let Ok(file) = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path_of(record)) {
                    let _ = sync(&file, "record");
                }
                return;
            }
            let line = mark_line();
            let Ok(metadata) = record.metadata() else { return };
            let length = metadata.len();
            if !metadata.is_file() || metadata.nlink() != 1 || length + line.len() as u64 > LARGEST_RECORD {
                return;
            }
            let mut options = OpenOptions::new();
            options.append(true).custom_flags(libc::O_NONBLOCK);
            let Ok(mut file) = options.open(path_of(record)) else { return };
            if file.write_all(line.as_bytes()).and_then(|()| sync(&file, "record")).is_ok() {
                self.written = Some((file, length));
                self.saw(length + line.len() as u64);
            } else if is_our_tail(record, length, false) && file.set_len(length).is_ok() {
                self.saw(length);
            }
        }

        /// Takes off what this call wrote, if the record is as that write left it and ends in it.
        fn cut(&mut self) {
            let Some((file, length)) = self.written.take() else { return };
            let Some(record) = &self.record else { return };
            let now = Facts::of_open(record).ok().map(|f| (f.size, f.changed));
            if now == self.seen && is_our_tail(record, length, true) && file.set_len(length).is_ok() {
                self.saw(length);
            }
        }
    }

    /// Whether what the record has past `length` is our line, or, of a write that failed, a
    /// beginning of it: never bytes of another's.
    fn is_our_tail(record: &File, length: u64, is_whole: bool) -> bool {
        let line = mark_line();
        read_record(record).is_ok_and(|text| {
            let tail = text.get(length as usize..);
            tail.is_some_and(|tail| if is_whole { tail == line.as_bytes() } else { line.as_bytes().starts_with(tail) })
        })
    }

    fn read_record(record: &File) -> io::Result<Vec<u8>> {
        if !record.metadata()?.is_file() {
            return Err(io::Error::from_raw_os_error(libc::EINVAL));
        }
        let mut text = Vec::new();
        let file = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path_of(record))?;
        file.take(LARGEST_RECORD).read_to_end(&mut text)?;
        Ok(text)
    }

    /// Removes the record, only after the item's going is on the disk, and only while the item's
    /// name is free and the record is as we know it. False if it is left.
    fn remove_record(trash: &Trash, item: &CStr, beside: &Beside<'_>, mark: &Mark) -> bool {
        if matches!(record_identity(beside.info, beside.name), Err(IdentityError::Missing)) {
            return true;
        }
        // Else a power cut could bring the item back without it.
        sync(&trash.files, "files").is_ok()
            && stat_at(trash.files.as_raw_fd(), item).is_err_and(|e| e.raw_os_error() == Some(libc::ENOENT))
            && beside.is_as(mark)
            && super::super::trash::remove(beside.info, beside.name).is_ok()
    }
}
