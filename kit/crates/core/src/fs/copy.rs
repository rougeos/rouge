//! Copying a regular file into an open directory without ever replacing anything
//! (packages/fs/README.md), with a count to show meanwhile and a way to stop.
//!
//! The attributes that people and apps attached, and the access list, come too (`attributes.rs`).
//!
//! Until the copy is whole there is nothing under its name: the data goes to a file without a name,
//! is written to the disk, and then gets its name in one call that never replaces. The source is
//! only ever read.
//!
//! - Linux: `O_TMPFILE`, then `linkat`, which answers that a name exists. A process that ends in
//!   between leaves nothing: the system gives the file's room back. btrfs, ext4, XFS and the memory
//!   file system have such files (read in the source of Linux 7.4).
//! - Where there are none (FAT, exFAT, macOS): a hidden file beside the destination, named at the
//!   end with the rename that never replaces (`fs.rs`). It is removed on every refusal; only a
//!   process that ends in between leaves it. That the file system keeps the rename's promise is
//!   tried on the empty file, before any data is copied. The system names and removes by name, so
//!   the hidden name is first compared with the file that is open: another program's item that has
//!   come under it is neither given the copy's name nor removed. One that comes between that look
//!   and the call is not noticed.
//! - On one volume that can, the two files share their data (`FICLONE`; `fclonefileat` on macOS,
//!   which gives the name in the same call): nothing is written, and there is nothing to count.
//!
//! Given the identity of the item that is meant (`identity.rs`), the file that was opened is compared
//! with it before a byte is read: what is compared is what is copied, whatever happens to the name.
//!
//! The source is an entry of an open directory, or a file that the caller has open already. No name is
//! looked up for the second, and it may have lost its name since: the file that is open is what is
//! copied. It is read by position, so it does not matter where its reading position stands, which
//! the caller and other copies of it share, and the position stays there.
//!
//! The source is compared after it was read: another size or modification time, and the copy is
//! dropped. A program that sets the time back, or that writes twice within one tick of the file
//! system's clock, is not noticed.
//!
//! What is counted has reached the disk: the system is told to write each step out, and the step before
//! it is waited for (`sync_file_range`). Else a stick would have a whole film counted in seconds and
//! then be waited for, for minutes. It costs nothing on a slow disk, and from 16% less time to 5% more
//! on a fast one (T847). Where there is no such call (macOS) the count is of what was written; so it
//! is, a step behind, on a container's layered file system, which takes the call and does nothing.
//!
//! The count stands still while a step is on its way, so a step is what the disk writes in a moment
//! (T914): small on a stick, large on a fast disk, where small ones cost time.
//!
//! It blocks until the end, which can be hours: it runs on a thread of its own.

use std::ffi::{CStr, CString, OsStr};
use std::fmt;
use std::fs::{File, FileTimes, Metadata, Permissions};
use std::io::{self, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileExt, MetadataExt, PermissionsExt};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::attributes;
use super::{Item, NotKept, OpenError, RenameError, Which, entry_name, identify_open, is_refused, open_regular_file, rename_without_replacing, stat_at};

/// The least that a hole is made of: a block of the usual file systems.
const BLOCK: usize = 4 << 10;

/// What is read, written, waited for and counted at a time, with a look for a cancel each time. Only
/// where the disk is slow to take a step does a cancel wait longer, for that step.
const CHUNK: usize = 1 << 20;

/// The most that the system is told to write out at a time. Half of it costs 6% more time where btrfs
/// compresses, a quarter 10% (T847).
const LARGEST_STEP: u64 = 16 * CHUNK as u64;

/// How long the disk should have to write for one step. Two are on their way at a time: on disks of 5 and
/// 20 MB a second the count stood still for 0.4 s at most, and with the largest step for up to 5 (T914).
const STEP_TIME: Duration = Duration::from_millis(200);

/// The size of the next step, from what the disk wrote, and how long it took: in the last step, and in
/// the whole copy until now. The slower of the two speeds counts. The last step's alone can be far too
/// high: some disks end newer writes before older ones, and the count then catches up in one go.
fn next_step(last: (u64, Duration), whole: (u64, Duration)) -> u64 {
    let speed = |(bytes, took): (u64, Duration)| bytes as f64 / took.as_secs_f64();
    let step = speed(last).min(speed(whole)) * STEP_TIME.as_secs_f64();
    (step as u64).clamp(CHUNK as u64, LARGEST_STEP)
}

/// Which of the two files a system error is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Source,
    Destination,
}

/// The two sizes a person compares when a name is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sizes {
    pub incoming: u64,
    pub existing: u64,
}

/// A copy that has its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Copied {
    /// The bytes written: 0 when the data is shared.
    pub bytes: u64,
    /// The two files share their data on the disk, until one of them is changed.
    pub is_shared: bool,
    /// What the file had that the copy does not.
    pub not_kept: NotKept,
}

/// Why nothing was copied. There is nothing new at the destination in each case.
#[derive(Debug)]
pub enum CopyError {
    /// The destination has an item of that name. The sizes are those of the first look, before
    /// anything was copied; None if that item is not a regular file, or came later.
    Exists(Option<Sizes>),
    /// The source has no entry of that name.
    Missing,
    /// The entry is a folder, a link, a pipe, a device.
    NotRegular,
    /// The file of that name is not the one asked for, or nothing proves that it is.
    OtherItem,
    /// The source changed while it was read.
    SourceChanged,
    Canceled,
    /// This file system cannot promise a name that does not replace; nothing was copied.
    Unsupported,
    /// The destination's volume, or the person's share of it, is full.
    NoSpace,
    /// The name is not a single entry's: refused before any call.
    InvalidName(Which),
    /// The destination's file system does not take such a name; nothing was copied.
    NameRefused(Which),
    /// The system refused for another reason: its own error, which names no path.
    Other(Side, io::Error),
}

impl fmt::Display for CopyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CopyError::Exists(_) => f.write_str("the destination has an item with that name"),
            CopyError::Missing => f.write_str("the item to copy is not there"),
            CopyError::NotRegular => f.write_str("the item is not a regular file"),
            CopyError::OtherItem => f.write_str("the file of that name is another one"),
            CopyError::SourceChanged => f.write_str("the file changed while it was copied"),
            CopyError::Canceled => f.write_str("the copy was canceled"),
            CopyError::Unsupported => f.write_str("this file system cannot promise a copy that does not replace"),
            CopyError::NoSpace => f.write_str("the destination is full"),
            CopyError::InvalidName(Which::Source) => f.write_str("the name in the source is not a single entry's name"),
            CopyError::InvalidName(Which::Destination) => f.write_str("the name in the destination is not a single entry's name"),
            CopyError::NameRefused(_) => f.write_str("the destination's file system does not take such a name"),
            CopyError::Other(Side::Source, e) => write!(f, "the file could not be read: {e}"),
            CopyError::Other(Side::Destination, e) => write!(f, "the copy could not be written: {e}"),
        }
    }
}

impl std::error::Error for CopyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CopyError::Other(_, e) => Some(e),
            _ => None,
        }
    }
}

/// Where a copy is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyPhase {
    /// Nothing is written yet; a copy that shares its data goes from here to its end.
    Preparing,
    Copying,
    /// All is written; what the disk still has to do is waited for, and then the name is given.
    Finalizing,
}

/// The one thing a running copy and the thread that shows it share. For one copy.
#[derive(Debug, Default)]
pub struct CopyControl {
    phase: AtomicU8,
    completed: AtomicU64,
    total: AtomicU64,
    is_canceled: AtomicBool,
}

impl CopyControl {
    pub fn new() -> CopyControl {
        CopyControl::default()
    }

    /// Asks the copy to stop. It answers [`CopyError::Canceled`], or that it was made, if it already
    /// had its name.
    pub fn cancel(&self) {
        self.is_canceled.store(true, Ordering::Relaxed);
    }

    /// The phase, the bytes that reached the disk, and the size of the source when it was opened.
    pub fn progress(&self) -> (CopyPhase, u64, u64) {
        // The phase first: the counts read after it are at least those it was set with.
        let phase = match self.phase.load(Ordering::Acquire) {
            0 => CopyPhase::Preparing,
            1 => CopyPhase::Copying,
            _ => CopyPhase::Finalizing,
        };
        (phase, self.completed.load(Ordering::Relaxed), self.total.load(Ordering::Relaxed))
    }

    fn enter(&self, phase: CopyPhase) {
        self.phase.store(phase as u8, Ordering::Release);
    }

    fn go_on(&self) -> Result<(), CopyError> {
        if self.is_canceled.load(Ordering::Relaxed) { Err(CopyError::Canceled) } else { Ok(()) }
    }
}

/// Copies the regular file `from` of `from_directory` to `to_directory`, as `to`, only if no entry is
/// named `to` there. Given `item`, only if it is still the file of that identity. Its permissions and
/// its modification time come with it, where the volume can hold them.
pub fn copy_without_replacing(
    from_directory: BorrowedFd<'_>,
    from: &OsStr,
    item: Option<Item<'_>>,
    to_directory: BorrowedFd<'_>,
    to: &OsStr,
    control: &CopyControl,
) -> Result<Copied, CopyError> {
    let source = Source::Entry { directory: from_directory, name: from };
    copy(Asked { source, item }, to_directory, to, control, Way::default(), |_| ())
}

/// As [`copy_without_replacing`], of the file that is open as `file`: a regular file open for
/// reading. No name is looked up for it, and its reading position is neither used nor moved.
pub fn copy_open_without_replacing(
    file: File,
    item: Option<Item<'_>>,
    to_directory: BorrowedFd<'_>,
    to: &OsStr,
    control: &CopyControl,
) -> Result<Copied, CopyError> {
    copy(Asked { source: Source::Open(file), item }, to_directory, to, control, Way::default(), |_| ())
}

/// The file to copy and, where the caller knows it, the identity it must have.
struct Asked<'a> {
    source: Source<'a>,
    item: Option<Item<'a>>,
}

enum Source<'a> {
    /// The entry of this name, opened by the copy.
    Entry { directory: BorrowedFd<'a>, name: &'a OsStr },
    /// A file the caller opened.
    Open(File),
}

impl Source<'_> {
    /// The file, once it is known to be a regular one that can be read.
    fn open(self) -> Result<File, CopyError> {
        match self {
            Source::Entry { directory, name } => open_regular_file(directory, name).map_err(|e| match e {
                OpenError::NotRegular => CopyError::NotRegular,
                OpenError::Missing => CopyError::Missing,
                OpenError::InvalidName => CopyError::InvalidName(Which::Source),
                OpenError::Other(e) => CopyError::Other(Side::Source, e),
            }),
            Source::Open(file) => {
                // Before any read, so that a pipe is never waited for.
                if !facts(&file)?.is_file() {
                    return Err(CopyError::NotRegular);
                }
                // A read of nothing is refused as any read would be (`EBADF`: open for writing only,
                // or only to name the file). Asked here: a volume that shares data may not read.
                file.read_at(&mut [], 0).map_err(|e| CopyError::Other(Side::Source, e))?;
                Ok(file)
            }
        }
    }
}

/// What the checks leave out, to go through the ways of other volumes on this one.
#[derive(Debug, Clone, Copy, Default)]
struct Way {
    is_never_shared: bool,
    is_never_unnamed: bool,
}

/// `at` is told of each phase, and of each chunk written: where the checks interfere.
fn copy(
    from: Asked<'_>,
    to_directory: BorrowedFd<'_>,
    to: &OsStr,
    control: &CopyControl,
    way: Way,
    mut at: impl FnMut(CopyPhase),
) -> Result<Copied, CopyError> {
    if let Source::Entry { name, .. } = from.source {
        entry_name(name).ok_or(CopyError::InvalidName(Which::Source))?;
    }
    let name = entry_name(to).ok_or(CopyError::InvalidName(Which::Destination))?;
    let source = from.source.open()?;
    let is_meant = match from.item {
        None => true,
        Some(Item::Identity(item)) => identify_open(source.as_fd()).is_ok_and(|found| found.as_bytes() == item),
        Some(Item::Held(held)) => held.is_open_file(&source),
    };
    if !is_meant {
        return Err(CopyError::OtherItem);
    }
    let before = facts(&source)?;
    control.total.store(before.len(), Ordering::Relaxed);
    if is_refused(to_directory.as_raw_fd(), &name) {
        return Err(CopyError::NameRefused(Which::Destination));
    }
    // Asked before anything is copied, for a quick answer; the end decides.
    match stat_at(to_directory.as_raw_fd(), &name) {
        Ok(stat) => {
            let is_regular = stat.st_mode & libc::S_IFMT == libc::S_IFREG;
            return Err(CopyError::Exists(is_regular.then_some(Sizes { incoming: before.len(), existing: stat.st_size as u64 })));
        }
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {}
        Err(e) => return Err(refused(e)),
    }
    // FAT holds no file of 4 GiB: said before anything is written, with the system's own code.
    #[cfg(target_os = "linux")]
    if before.len() > u64::from(u32::MAX) && super::sys::file_system(to_directory.as_raw_fd()).map_err(refused)? == super::held::MSDOS {
        return Err(refused(io::Error::from_raw_os_error(libc::EFBIG)));
    }
    control.go_on()?;
    // An empty file has nothing to share.
    let may_share = !way.is_never_shared && before.len() > 0;
    if may_share && sys::share_as(&source, to_directory, &name)? {
        // The system's clone has every attribute already.
        return Ok(Copied { bytes: 0, is_shared: true, not_kept: NotKept::default() });
    }
    let unfinished = Unfinished::new(to_directory, way.is_never_unnamed)?;
    let is_shared = may_share && sys::share(&source, &unfinished.file);
    let mut bytes = 0;
    if !is_shared {
        control.enter(CopyPhase::Copying);
        at(CopyPhase::Copying);
        let mut chunk = vec![0; CHUNK];
        let file = &unfinished.file;
        let can_wait = sys::can_wait(file);
        // A file that takes less room than its size has holes: the copy is given them too, where the
        // destination has them. Elsewhere what is skipped is filled at once, uncounted (FAT, exFAT).
        let has_holes = before.blocks() * 512 < before.len() && sys::keeps_holes(to_directory);
        // Up to where the system was told to write, and up to where that is done and counted.
        let (mut begun, mut done) = (0, 0);
        let mut count = |end: u64| {
            while done < end {
                control.go_on()?;
                let n = (end - done).min(CHUNK as u64);
                if can_wait {
                    // Any error is the copy's: the system tells of a failed write once, so the flush
                    // at the end would not know of it.
                    sys::wait_for(file, done, n).map_err(refused)?;
                }
                done += n;
                control.completed.store(done, Ordering::Relaxed);
            }
            Ok::<(), CopyError>(())
        };
        // The last step that was counted ended here, and then.
        let start = Instant::now();
        let (mut counted, mut since, mut step) = (0, start, CHUNK as u64);
        loop {
            control.go_on()?;
            let n = match source.read_at(&mut chunk, bytes) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(CopyError::Other(Side::Source, e)),
            };
            // One that grows as fast as it is read would never end.
            if bytes + n as u64 > before.len() {
                return Err(CopyError::SourceChanged);
            }
            if has_holes {
                write_around_holes(file, &chunk[..n], bytes).map_err(refused)?;
            } else {
                (&*file).write_all(&chunk[..n]).map_err(refused)?;
            }
            bytes += n as u64;
            if !can_wait {
                count(bytes)?;
            } else if bytes - begun >= step {
                sys::write_out(file, begun, bytes - begun).map_err(refused)?;
                if begun > 0 {
                    count(begun)?;
                    let now = Instant::now();
                    step = next_step((begun - counted, now - since), (begun, now - start));
                    (counted, since) = (begun, now);
                }
                begun = bytes;
            }
            at(CopyPhase::Copying);
        }
        // A hole at the end has had nothing written.
        if has_holes {
            file.set_len(bytes).map_err(refused)?;
        }
        if can_wait && bytes > begun {
            sys::write_out(file, begun, bytes - begun).map_err(refused)?;
        }
        count(bytes)?;
        control.enter(CopyPhase::Finalizing);
    }
    at(CopyPhase::Finalizing);
    // While the copy can still be written: a mode that forbids it comes after.
    let (not_kept, permissions) = attributes::carry(&source, &unfinished.file, &before);
    let after = facts(&source)?;
    let is_same = (after.len(), after.modified().ok()) == (before.len(), before.modified().ok());
    if !is_same || (!is_shared && bytes != before.len()) {
        return Err(CopyError::SourceChanged);
    }
    keep(&unfinished.file, permissions, &before);
    unfinished.file.sync_all().map_err(refused)?;
    control.go_on()?;
    unfinished.name(to, &name)?;
    Ok(Copied { bytes, is_shared, not_kept })
}

/// Writes `chunk` at `at` into a new file, but for its blocks of zeros, which are left as holes.
fn write_around_holes(file: &File, chunk: &[u8], at: u64) -> io::Result<()> {
    // From where the bytes are to be written.
    let mut from = 0;
    for (i, block) in chunk.chunks(BLOCK).enumerate() {
        if block == &[0; BLOCK][..block.len()] {
            file.write_all_at(&chunk[from..i * BLOCK], at + from as u64)?;
            from = i * BLOCK + block.len();
        }
    }
    file.write_all_at(&chunk[from..], at + from as u64)
}

fn facts(source: &File) -> Result<Metadata, CopyError> {
    source.metadata().map_err(|e| CopyError::Other(Side::Source, e))
}

/// What an error at the destination means.
fn refused(e: io::Error) -> CopyError {
    match e.raw_os_error() {
        Some(libc::EEXIST) => CopyError::Exists(None),
        Some(libc::ENOSPC | libc::EDQUOT) => CopyError::NoSpace,
        _ => CopyError::Other(Side::Destination, e),
    }
}

/// The permissions (never the bits that lend the owner's rights) and the modification time. A volume
/// that cannot hold them, as FAT, refuses: the copy is then as private as it was made, for the
/// person alone.
fn keep(file: &File, permissions: u32, before: &Metadata) {
    let _ = file.set_permissions(Permissions::from_mode(permissions));
    if let Ok(modified) = before.modified() {
        let _ = file.set_times(FileTimes::new().set_modified(modified));
    }
}

/// The copy until it has its name. Nothing of it is left when this is dropped before.
struct Unfinished<'a> {
    file: File,
    directory: BorrowedFd<'a>,
    /// The hidden name it has meanwhile, where a file cannot be without one.
    hidden: Option<CString>,
}

impl<'a> Unfinished<'a> {
    fn new(directory: BorrowedFd<'a>, is_never_unnamed: bool) -> Result<Unfinished<'a>, CopyError> {
        if !is_never_unnamed && let Some(file) = sys::unnamed(directory).map_err(refused)? {
            return Ok(Unfinished { file, directory, hidden: None });
        }
        let (file, hidden) = hidden(directory).map_err(refused)?;
        let mut unfinished = Unfinished { file, directory, hidden: Some(hidden) };
        // The promise the end needs, tried while there is nothing to lose: another hidden name.
        let other = hidden_name();
        unfinished.rename(OsStr::from_bytes(other.as_bytes()))?;
        unfinished.hidden = Some(other);
        Ok(unfinished)
    }

    /// The hidden name while it still leads to the file that is open, whose number no other item can
    /// have meanwhile. Another program can have removed that file, or put its own in its place: what
    /// has the name then is neither given the copy's name nor removed.
    fn own_name(&self) -> Option<&CStr> {
        let hidden = self.hidden.as_deref()?;
        let there = stat_at(self.directory.as_raw_fd(), hidden).ok()?;
        let file = self.file.metadata().ok()?;
        ((there.st_dev as u64, there.st_ino) == (file.dev(), file.ino())).then_some(hidden)
    }

    fn rename(&self, to: &OsStr) -> Result<(), CopyError> {
        let gone = || refused(io::Error::from_raw_os_error(libc::ENOENT));
        let hidden = self.own_name().ok_or_else(gone)?;
        rename_without_replacing(self.directory, OsStr::from_bytes(hidden.to_bytes()), to).map_err(|e| match e {
            RenameError::Exists => CopyError::Exists(None),
            RenameError::Unsupported => CopyError::Unsupported,
            RenameError::Missing => gone(),
            RenameError::InvalidName(which) => CopyError::InvalidName(which),
            RenameError::NameRefused(which) => CopyError::NameRefused(which),
            RenameError::Other(e) | RenameError::LeftAs { error: e, .. } => refused(e),
        })
    }

    fn name(mut self, to: &OsStr, name: &CStr) -> Result<(), CopyError> {
        if self.hidden.is_none() {
            return sys::name(&self.file, self.directory, name).map_err(refused);
        }
        self.rename(to)?;
        self.hidden = None;
        Ok(())
    }
}

impl Drop for Unfinished<'_> {
    fn drop(&mut self) {
        if let Some(hidden) = self.own_name() {
            // SAFETY: the name is NUL-terminated and lives through the call, and the directory is
            // borrowed.
            unsafe { libc::unlinkat(self.directory.as_raw_fd(), hidden.as_ptr(), 0) };
        }
    }
}

/// A name no other copy has, of this program or another.
fn hidden_name() -> CString {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    CString::new(format!(".copy-{:x}-{now:x}-{n:x}.part", std::process::id())).expect("no NUL byte")
}

fn hidden(directory: BorrowedFd<'_>) -> io::Result<(File, CString)> {
    let name = hidden_name();
    let file = open_new(directory, &name, libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW)?;
    Ok((file, name))
}

/// A new file for writing that only the person can read, until it has its source's permissions.
fn open_new(directory: BorrowedFd<'_>, name: &CStr, flags: libc::c_int) -> io::Result<File> {
    let mode: libc::c_uint = 0o600;
    // SAFETY: the name is NUL-terminated and lives through the call, and `directory` is borrowed for
    // it.
    let fd = unsafe { libc::openat(directory.as_raw_fd(), name.as_ptr(), flags | libc::O_WRONLY | libc::O_CLOEXEC, mode) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `fd` was just returned by openat and nothing else holds it.
    Ok(unsafe { File::from_raw_fd(fd) })
}

#[cfg(target_os = "linux")]
mod sys {
    use super::{CopyError, open_new};
    use std::ffi::{CStr, CString};
    use std::fs::File;
    use std::io;
    use std::os::fd::{AsRawFd, BorrowedFd};

    /// Whether the file system of `directory` leaves what is not written without room: btrfs, ext4,
    /// XFS, the memory file system, and a container's layers over one of them.
    pub fn keeps_holes(directory: BorrowedFd<'_>) -> bool {
        let found = super::super::sys::file_system(directory.as_raw_fd());
        matches!(found, Ok(0x9123_683E | 0xEF53 | 0x5846_5342 | 0x0102_1994 | 0x794C_7630))
    }

    /// `FICLONE`, from `<linux/fs.h>`: `_IOW(0x94, 9, int)`, one number on both architectures.
    const FICLONE: libc::c_ulong = 0x4004_9409;

    /// No call here shares the data and gives the name at once.
    pub fn share_as(_source: &File, _directory: BorrowedFd<'_>, _name: &CStr) -> Result<bool, CopyError> {
        Ok(false)
    }

    /// Whether `to` now shares the data of `source`. False for any reason: the file is then copied,
    /// and what stands in the way of that too is told by it.
    pub fn share(source: &File, to: &File) -> bool {
        // SAFETY: the request takes a descriptor as its number; both are open and borrowed.
        unsafe { libc::ioctl(to.as_raw_fd(), FICLONE as _, source.as_raw_fd()) == 0 }
    }

    /// A file of the directory's volume without a name; None where the file system has none.
    pub fn unnamed(directory: BorrowedFd<'_>) -> io::Result<Option<File>> {
        match open_new(directory, c".", libc::O_TMPFILE) {
            Ok(file) => Ok(Some(file)),
            // `EISDIR`: a file system that does not know the flag. `EINVAL`: some FUSE programs.
            // `EPERM`: ext4, for a directory that was removed; a file with a name is then refused with
            // `ENOENT`, as everywhere, and for any other reason with that one.
            Err(e) if matches!(e.raw_os_error(), Some(libc::EOPNOTSUPP | libc::EISDIR | libc::EINVAL | libc::EPERM)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Whether the system can be told to write a part of the new, still empty `file` out, and be waited
    /// for. Asked with nothing to do, so that a later error is a write's and never this.
    pub fn can_wait(file: &File) -> bool {
        range(file, 0, 0, 0).is_ok()
    }

    /// Has the system begin to write `n` bytes at `from` to the disk.
    pub fn write_out(file: &File, from: u64, n: u64) -> io::Result<()> {
        range(file, from, n, libc::SYNC_FILE_RANGE_WRITE)
    }

    /// Waits until `n` bytes at `from` are on the disk. It writes too: btrfs compresses in the
    /// background, and has a part in hand for a moment that is neither to be written nor being written.
    pub fn wait_for(file: &File, from: u64, n: u64) -> io::Result<()> {
        range(file, from, n, libc::SYNC_FILE_RANGE_WAIT_BEFORE | libc::SYNC_FILE_RANGE_WRITE | libc::SYNC_FILE_RANGE_WAIT_AFTER)
    }

    fn range(file: &File, from: u64, n: u64, flags: libc::c_uint) -> io::Result<()> {
        // SAFETY: the call takes numbers only, and the descriptor is open and borrowed.
        let r = unsafe { libc::sync_file_range(file.as_raw_fd(), from as libc::off64_t, n as libc::off64_t, flags) };
        if r == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }

    /// Gives the unnamed `file` its name, only if the name is free. Through `/proc`, as `open(2)`
    /// has it: the call that takes the descriptor alone needs a privilege.
    pub fn name(file: &File, directory: BorrowedFd<'_>, name: &CStr) -> io::Result<()> {
        let path = CString::new(format!("/proc/self/fd/{}", file.as_raw_fd()))?;
        // SAFETY: both paths are NUL-terminated and live through the call; the descriptors are open.
        let r = unsafe { libc::linkat(libc::AT_FDCWD, path.as_ptr(), directory.as_raw_fd(), name.as_ptr(), libc::AT_SYMLINK_FOLLOW) };
        if r == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }
}

#[cfg(target_vendor = "apple")]
mod sys {
    use super::{CopyError, Side, refused};
    use std::os::unix::fs::MetadataExt;
    use std::ffi::CStr;
    use std::fs::File;
    use std::io;
    use std::os::fd::{AsRawFd, BorrowedFd};

    /// clonefile(2): the data shared, the name given only if it is free, in one call. It keeps every
    /// attribute of the file. False where the volume cannot, or the two are not one volume.
    pub fn share_as(source: &File, directory: BorrowedFd<'_>, name: &CStr) -> Result<bool, CopyError> {
        // A new file takes its folder's group here. A clone has its mode and its name at once: where
        // the group's rights and the others' differ and the group would be another, the copy is written.
        let file = source.metadata().map_err(|e| CopyError::Other(Side::Source, e))?;
        let folder = super::stat_at(directory.as_raw_fd(), c".").map_err(refused)?;
        if file.gid() != folder.st_gid && file.mode() >> 3 & 7 != file.mode() & 7 {
            return Ok(false);
        }
        // SAFETY: the name is NUL-terminated and lives through the call; both descriptors are open.
        let r = unsafe { libc::fclonefileat(source.as_raw_fd(), directory.as_raw_fd(), name.as_ptr(), 0) };
        if r == 0 {
            return Ok(true);
        }
        let e = io::Error::last_os_error();
        // Any other reason is told by the copy that follows, if it stands in its way too.
        if e.raw_os_error() == Some(libc::EEXIST) { Err(refused(e)) } else { Ok(false) }
    }

    pub fn share(_source: &File, _to: &File) -> bool {
        false
    }

    /// A gap that a write leaves is filled here.
    pub fn keeps_holes(_directory: BorrowedFd<'_>) -> bool {
        false
    }

    pub fn unnamed(_directory: BorrowedFd<'_>) -> io::Result<Option<File>> {
        Ok(None)
    }

    /// There is no such call here: the count is of what was written.
    pub fn can_wait(_file: &File) -> bool {
        false
    }

    pub fn write_out(_file: &File, _from: u64, _n: u64) -> io::Result<()> {
        Ok(())
    }

    pub fn wait_for(_file: &File, _from: u64, _n: u64) -> io::Result<()> {
        Ok(())
    }

    /// Never asked: there is no file without a name here.
    pub fn name(_file: &File, _directory: BorrowedFd<'_>, _name: &CStr) -> io::Result<()> {
        Err(io::Error::from_raw_os_error(libc::ENOTSUP))
    }
}

#[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
mod sys {
    use super::CopyError;
    use std::ffi::CStr;
    use std::fs::File;
    use std::io;
    use std::os::fd::BorrowedFd;

    pub fn share_as(_source: &File, _directory: BorrowedFd<'_>, _name: &CStr) -> Result<bool, CopyError> {
        Ok(false)
    }

    pub fn share(_source: &File, _to: &File) -> bool {
        false
    }

    /// A gap that a write leaves is filled here.
    pub fn keeps_holes(_directory: BorrowedFd<'_>) -> bool {
        false
    }

    pub fn unnamed(_directory: BorrowedFd<'_>) -> io::Result<Option<File>> {
        Ok(None)
    }

    /// There is no such call here: the count is of what was written.
    pub fn can_wait(_file: &File) -> bool {
        false
    }

    pub fn write_out(_file: &File, _from: u64, _n: u64) -> io::Result<()> {
        Ok(())
    }

    pub fn wait_for(_file: &File, _from: u64, _n: u64) -> io::Result<()> {
        Ok(())
    }

    /// Never asked: there is no file without a name here.
    pub fn name(_file: &File, _directory: BorrowedFd<'_>, _name: &CStr) -> io::Result<()> {
        Err(io::Error::from_raw_os_error(libc::ENOSYS))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Scratch;
    #[cfg(target_os = "linux")]
    use super::super::copy_attributes;
    use super::*;
    use std::fs;
    use std::os::fd::AsFd;
    use std::io::{Read, Seek};
    use std::os::unix::fs::symlink;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    /// The ways a copy can go, whatever this volume would choose.
    const WAYS: [Way; 3] = [
        Way { is_never_shared: false, is_never_unnamed: false },
        Way { is_never_shared: true, is_never_unnamed: false },
        Way { is_never_shared: true, is_never_unnamed: true },
    ];
    /// The two that write.
    const WRITING: [Way; 2] = [WAYS[1], WAYS[2]];

    /// The folders `Work` and `Archive` of a person, made up.
    fn folders(tag: &str) -> (Scratch, Scratch) {
        (Scratch::new(&format!("{tag}-work")), Scratch::new(&format!("{tag}-archive")))
    }

    fn any<'a>(directory: &'a File, name: &'a OsStr) -> Asked<'a> {
        Asked { source: Source::Entry { directory: directory.as_fd(), name }, item: None }
    }

    fn opened(file: File) -> Asked<'static> {
        Asked { source: Source::Open(file), item: None }
    }

    fn go(s: &Scratch, from: &[u8], d: &Scratch, to: &[u8], way: Way, at: impl FnMut(CopyPhase)) -> Result<Copied, CopyError> {
        go_with(s, from, d, to, way, &CopyControl::new(), at)
    }

    fn go_with(s: &Scratch, from: &[u8], d: &Scratch, to: &[u8], way: Way, control: &CopyControl, at: impl FnMut(CopyPhase)) -> Result<Copied, CopyError> {
        copy(any(&s.dir(), OsStr::from_bytes(from)), d.dir().as_fd(), OsStr::from_bytes(to), control, way, at)
    }

    /// Bytes that differ from chunk to chunk: two chunks and a half.
    fn content() -> Vec<u8> {
        (0..CHUNK * 5 / 2).map(|i| (i / 7 + i / CHUNK * 3) as u8).collect()
    }

    fn write_old(s: &Scratch, name: &[u8], content: &[u8]) -> SystemTime {
        fs::write(s.path(name), content).unwrap();
        // Long before: a change made by a check has another time, however fast it comes.
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        File::options().write(true).open(s.path(name)).unwrap().set_modified(time).unwrap();
        time
    }

    #[test]
    fn a_file_is_copied_whole_with_its_permissions_and_time() {
        for way in WAYS {
            let (work, archive) = folders("copy");
            let content = content();
            let time = write_old(&work, b"Film.mov", &content);
            fs::set_permissions(work.path(b"Film.mov"), Permissions::from_mode(0o4751)).unwrap();
            let copied = go(&work, b"Film.mov", &archive, b"Film copy.mov", way, |_| ()).unwrap();
            println!("{way:?}: {copied:?}");
            assert_eq!(copied.bytes, if copied.is_shared { 0 } else { content.len() as u64 });
            assert!(!(way.is_never_shared && copied.is_shared));
            assert!(fs::read(archive.path(b"Film copy.mov")).unwrap() == content, "another content");
            let facts = fs::metadata(archive.path(b"Film copy.mov")).unwrap();
            assert_eq!(facts.modified().unwrap(), time);
            // The clone of macOS keeps every bit; the ways that write leave the lending ones out.
            assert_eq!(facts.permissions().mode() & 0o777, 0o751);
            if way.is_never_shared {
                assert_eq!(facts.permissions().mode() & 0o7000, 0);
            }
            assert!(fs::read(work.path(b"Film.mov")).unwrap() == content, "the source changed");
            assert_eq!(archive.names(), vec![b"Film copy.mov".to_vec()]);
            // Two files from here on, shared or not.
            File::options().write(true).open(archive.path(b"Film copy.mov")).unwrap().write_all_at(b"changed", 0).unwrap();
            assert!(fs::read(work.path(b"Film.mov")).unwrap() == content, "the source changed with its copy");
        }
    }

    /// An access list as the system takes it: the owner's rights `owner`, one named person's
    /// `person`, the owning group's `group`, the mask and the others'.
    #[cfg(target_os = "linux")]
    fn access_list(owner: u16, person: u16, group: u16, mask: u16, others: u16) -> Vec<u8> {
        const NONE: u32 = u32::MAX;
        let mut list = 2u32.to_le_bytes().to_vec();
        for (tag, rights, number) in [(0x01u16, owner, NONE), (0x02, person, 4242), (0x04, group, NONE), (0x10, mask, NONE), (0x20, others, NONE)] {
            list.extend(tag.to_le_bytes());
            list.extend(rights.to_le_bytes());
            list.extend(number.to_le_bytes());
        }
        list
    }

    fn c_path(path: &Path) -> CString {
        CString::new(path.as_os_str().as_bytes()).unwrap()
    }

    fn try_set(path: &Path, name: &[u8], value: &[u8]) -> io::Result<()> {
        let (path, name) = (c_path(path), CString::new(name).unwrap());
        // SAFETY: both are NUL-terminated, and the value has the length given.
        #[cfg(target_os = "linux")]
        let r = unsafe { libc::setxattr(path.as_ptr(), name.as_ptr(), value.as_ptr().cast(), value.len(), 0) };
        // SAFETY: as above.
        #[cfg(target_vendor = "apple")]
        let r = unsafe { libc::setxattr(path.as_ptr(), name.as_ptr(), value.as_ptr().cast(), value.len(), 0, 0) };
        if r == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }

    fn set(path: &Path, name: &[u8], value: &[u8]) {
        try_set(path, name, value).unwrap_or_else(|e| panic!("{}: {e}", String::from_utf8_lossy(name)));
    }

    fn get(path: &Path, name: &[u8]) -> Option<Vec<u8>> {
        let (path, name) = (c_path(path), CString::new(name).unwrap());
        let mut value = vec![0u8; 1 << 16];
        // SAFETY: both are NUL-terminated, and the buffer has the length given.
        #[cfg(target_os = "linux")]
        let n = unsafe { libc::getxattr(path.as_ptr(), name.as_ptr(), value.as_mut_ptr().cast(), value.len()) };
        // SAFETY: as above.
        #[cfg(target_vendor = "apple")]
        let n = unsafe { libc::getxattr(path.as_ptr(), name.as_ptr(), value.as_mut_ptr().cast(), value.len(), 0, 0) };
        value.truncate(usize::try_from(n).ok()?);
        Some(value)
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    /// A name that is no text; macOS takes none.
    const ODD_NAME: &[u8] = if cfg!(target_os = "linux") { b"user.\xff" } else { "user.\u{e9}".as_bytes() };

    /// Names and values of a person's file; one value is empty.
    const ATTRIBUTES: [(&[u8], &[u8]); 4] =
        [(b"user.xdg.origin.url", b"https://example.org/film"), (ODD_NAME, b"\0\x01"), (b"user.xdg.tags", b""), (b"user.comment", &[7; 500])];

    #[test]
    fn a_copy_has_the_attributes_of_its_file() {
        for way in WAYS {
            for permissions in [0o600, 0o400] {
                let (work, archive) = folders("attributes");
                work.write(b"a", "mine");
                ATTRIBUTES.iter().for_each(|(name, value)| set(&work.path(b"a"), name, value));
                // Enough names that their list is a long one, and no more than ext4 has room for.
                let many: Vec<String> = (0..30).map(|i| format!("user.a-name-that-takes-some-room-{i}")).collect();
                many.iter().for_each(|name| set(&work.path(b"a"), name.as_bytes(), b"x"));
                set(&work.path(b"a"), b"user.document-portal.host-path", b"/somewhere");
                fs::set_permissions(work.path(b"a"), Permissions::from_mode(permissions)).unwrap();
                let copied = go(&work, b"a", &archive, b"b", way, |_| ()).unwrap();
                assert_eq!(copied.not_kept, NotKept::default(), "{way:?}");
                let b = archive.path(b"b");
                for (name, value) in ATTRIBUTES {
                    assert_eq!(get(&b, name).as_deref(), Some(value), "{way:?}: {}", String::from_utf8_lossy(name));
                }
                many.iter().for_each(|name| assert_eq!(get(&b, name.as_bytes()).as_deref(), Some(&b"x"[..])));
                assert_eq!(get(&b, b"user.document-portal.host-path").is_some(), cfg!(not(target_os = "linux")));
                assert_eq!(mode(&b), permissions);
            }
        }
    }

    /// From the memory file system, which takes the largest values, to each volume at hand: what does
    /// not go over is told. A move between two volumes is such a copy, and then the file is removed.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_attribute_that_another_volume_does_not_take_is_told() {
        for size in [3000, 16_000, 65_536] {
            for volume in super::super::tests::volumes() {
                let (from, to) = (Scratch::within(Path::new("/dev/shm"), "from"), Scratch::within(&volume, "to"));
                from.write(b"a", "mine");
                set(&from.path(b"a"), b"user.big", &vec![b'v'; size]);
                set(&from.path(b"a"), b"user.small", b"s");
                let copied = copy(any(&from.dir(), OsStr::new("a")), to.dir().as_fd(), OsStr::new("b"), &CopyControl::new(), Way::default(), |_| ()).unwrap();
                fs::remove_file(from.path(b"a")).unwrap();
                let is_there = get(&to.path(b"b"), b"user.big").is_some_and(|v| v == vec![b'v'; size]);
                println!("{}: a value of {size}: {is_there}", volume.display());
                assert_eq!(copied.not_kept, NotKept { attributes: !is_there, access_list: false }, "{size}");
                assert_eq!(get(&to.path(b"b"), b"user.small").as_deref(), Some(&b"s"[..]));
                assert_eq!(to.read(b"b").as_deref(), Some("mine"));
            }
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn no_more_than_a_bound_is_read_from_a_file() {
        let (from, to) = (Scratch::within(Path::new("/dev/shm"), "from"), Scratch::within(Path::new("/dev/shm"), "to"));
        from.write(b"a", "mine");
        let names: Vec<String> = (0..20).map(|i| format!("user.{i}")).collect();
        names.iter().for_each(|name| set(&from.path(b"a"), name.as_bytes(), &[1; 60_000]));
        let copied = copy(any(&from.dir(), OsStr::new("a")), to.dir().as_fd(), OsStr::new("b"), &CopyControl::new(), Way::default(), |_| ()).unwrap();
        assert!(copied.not_kept.attributes);
        let there: usize = names.iter().filter_map(|name| get(&to.path(b"b"), name.as_bytes())).map(|v| v.len()).sum();
        assert_eq!(there, (1 << 20) / 60_000 * 60_000);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_copy_has_the_access_list_of_its_file() {
        for way in WAYS {
            // One where the owner may not write: the attributes are set before the list.
            for owner in [6, 4] {
                let (work, archive) = folders("list");
                work.write(b"a", "mine");
                set(&work.path(b"a"), b"user.xdg.tags", b"red");
                let list = access_list(owner, 6, 0, 6, 0);
                set(&work.path(b"a"), b"system.posix_acl_access", &list);
                let copied = go(&work, b"a", &archive, b"b", way, |_| ()).unwrap();
                let b = archive.path(b"b");
                assert_eq!(copied.not_kept, NotKept::default(), "{way:?}");
                assert_eq!(get(&b, b"system.posix_acl_access"), Some(list));
                assert_eq!(get(&b, b"user.xdg.tags").as_deref(), Some(&b"red"[..]));
                assert_eq!(mode(&b), u32::from(owner) << 6 | 0o60);
            }
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_folder_is_given_what_the_first_one_has() {
        let (work, archive) = folders("folder");
        let (from, to) = (work.path(b"Trips"), archive.path(b"Trips"));
        fs::create_dir(&from).unwrap();
        fs::create_dir(&to).unwrap();
        set(&from, b"user.xdg.tags", b"red");
        // The mask is more than the owning group's: the mode alone would give the group that.
        let (list, default) = (access_list(5, 7, 0, 7, 0), access_list(7, 5, 4, 5, 0));
        set(&from, b"system.posix_acl_default", &default);
        set(&from, b"system.posix_acl_access", &list);
        fs::set_permissions(&to, Permissions::from_mode(0o2700)).unwrap();
        let not_kept = copy_attributes(File::open(&from).unwrap().as_fd(), File::open(&to).unwrap().as_fd()).unwrap();
        assert_eq!(not_kept, NotKept::default());
        assert_eq!(get(&to, b"user.xdg.tags").as_deref(), Some(&b"red"[..]));
        assert_eq!(get(&to, b"system.posix_acl_access"), Some(list));
        assert_eq!(get(&to, b"system.posix_acl_default"), Some(default));
        assert_eq!(fs::metadata(&to).unwrap().permissions().mode() & 0o7777, 0o2570);
        // Without any: the permissions, and the sticky bit.
        fs::create_dir(work.path(b"plain")).unwrap();
        fs::set_permissions(work.path(b"plain"), Permissions::from_mode(0o1751)).unwrap();
        fs::create_dir(archive.path(b"plain")).unwrap();
        let open = |path: PathBuf| File::open(path).unwrap();
        copy_attributes(open(work.path(b"plain")).as_fd(), open(archive.path(b"plain")).as_fd()).unwrap();
        assert_eq!(fs::metadata(archive.path(b"plain")).unwrap().permissions().mode() & 0o7777, 0o1751);
        // Neither a file's nor to a file.
        work.write(b"a", "mine");
        let refused = copy_attributes(open(work.path(b"a")).as_fd(), open(to.clone()).as_fd()).unwrap_err();
        assert_eq!((refused.0, refused.1.raw_os_error()), (Side::Source, Some(libc::ENOTDIR)));
        let refused = copy_attributes(open(from.clone()).as_fd(), open(work.path(b"a")).as_fd()).unwrap_err();
        assert_eq!((refused.0, refused.1.raw_os_error()), (Side::Destination, Some(libc::ENOTDIR)));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn what_a_volume_cannot_hold_of_a_folder_is_told() {
        let Some(volume) = std::env::var_os("KIT_FS_PLAIN").map(PathBuf::from) else { return };
        let (work, to) = (Scratch::new("plain-folder"), Scratch::within(&volume, "plain-folder"));
        for (name, list) in [("access", "system.posix_acl_access"), ("default", "system.posix_acl_default")] {
            fs::create_dir(work.path(name.as_bytes())).unwrap();
            fs::create_dir(to.path(name.as_bytes())).unwrap();
            fs::set_permissions(work.path(name.as_bytes()), Permissions::from_mode(0o755)).unwrap();
            set(&work.path(name.as_bytes()), list.as_bytes(), &access_list(7, 7, 0, 7, 0));
            let open = |path: PathBuf| File::open(path).unwrap();
            let not_kept = copy_attributes(open(work.path(name.as_bytes())).as_fd(), open(to.path(name.as_bytes())).as_fd()).unwrap();
            assert_eq!(not_kept, NotKept { attributes: false, access_list: true }, "{name}");
        }
        assert_eq!((mode(&to.path(b"access")), mode(&to.path(b"default"))), (0o700, 0o700));
        println!("on a stick or a plain volume: folders told");
    }

    /// A group of the person's that new files do not get: tests/ci/fs-volumes.sh gives the suite one.
    #[cfg(target_os = "linux")]
    fn another_group() -> Option<u32> {
        let mut groups = [0; 64];
        // SAFETY: the buffer has room for the number given.
        let n = unsafe { libc::getgroups(groups.len() as i32, groups.as_mut_ptr()) };
        // SAFETY: the call takes nothing.
        let own = unsafe { libc::getegid() };
        groups[..usize::try_from(n).unwrap_or(0)].iter().copied().find(|&g| g != own)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_copy_of_another_group_gives_no_group_more() {
        let Some(group) = another_group() else {
            assert!(std::env::var_os("KIT_FS_GROUP").is_none(), "no other group");
            println!("skipped: no other group");
            return;
        };
        let chgrp = |path: &Path| std::os::unix::fs::chown(path, None, Some(group)).unwrap();
        for way in WAYS {
            let (work, archive) = folders("group");
            for (name, mode, is) in [("a", 0o640, 0o600), ("b", 0o664, 0o644), ("c", 0o604, 0o600)] {
                work.write(name.as_bytes(), "mine");
                fs::set_permissions(work.path(name.as_bytes()), Permissions::from_mode(mode)).unwrap();
                chgrp(&work.path(name.as_bytes()));
                go(&work, name.as_bytes(), &archive, name.as_bytes(), way, |_| ()).unwrap();
                assert_eq!(self::mode(&archive.path(name.as_bytes())), is, "{way:?}: {mode:o}");
            }
            // With a list: the named entry stays, the owning group and the others are cut.
            work.write(b"list", "mine");
            set(&work.path(b"list"), b"system.posix_acl_access", &access_list(6, 6, 6, 6, 4));
            chgrp(&work.path(b"list"));
            let copied = go(&work, b"list", &archive, b"list", way, |_| ()).unwrap();
            assert_eq!(copied.not_kept, NotKept::default());
            assert_eq!(get(&archive.path(b"list"), b"system.posix_acl_access"), Some(access_list(6, 6, 4, 6, 4)));
            // A folder too, and its default list.
            fs::create_dir(work.path(b"folder")).unwrap();
            fs::create_dir(archive.path(b"folder")).unwrap();
            set(&work.path(b"folder"), b"system.posix_acl_default", &access_list(7, 7, 7, 7, 5));
            fs::set_permissions(work.path(b"folder"), Permissions::from_mode(0o2750)).unwrap();
            chgrp(&work.path(b"folder"));
            let open = |path: PathBuf| File::open(path).unwrap();
            copy_attributes(open(work.path(b"folder")).as_fd(), open(archive.path(b"folder")).as_fd()).unwrap();
            assert_eq!(fs::metadata(archive.path(b"folder")).unwrap().permissions().mode() & 0o7777, 0o700);
            assert_eq!(get(&archive.path(b"folder"), b"system.posix_acl_default"), Some(access_list(7, 7, 5, 7, 5)));
        }
    }

    /// On a volume that keeps modes and nothing else (tests/ci/fs-volumes.sh), and on a stick.
    #[cfg(target_os = "linux")]
    #[test]
    fn what_a_volume_cannot_hold_is_told_and_the_copy_is_made() {
        // The named person's, the group's, the mask and the others'.
        let cases = [(6, 0, 6, 0), (6, 6, 4, 0), (0, 6, 6, 4), (4, 6, 6, 6)];
        let plain = std::env::var_os("KIT_FS_PLAIN").map(PathBuf::from);
        for volume in plain.iter().cloned().chain(super::super::tests::sticks()) {
            let to = Scratch::within(&volume, "plain");
            let work = Scratch::new("plain-work");
            work.write(b"none", "mine");
            let copied = go(&work, b"none", &to, b"none", Way::default(), |_| ()).unwrap();
            assert_eq!(copied.not_kept, NotKept::default(), "a file without any");
            for (i, (person, group, mask, others)) in cases.into_iter().enumerate() {
                let name = format!("{i}");
                work.write(name.as_bytes(), "mine");
                set(&work.path(name.as_bytes()), b"user.xdg.tags", b"red");
                set(&work.path(name.as_bytes()), b"system.posix_acl_access", &access_list(6, person, group, mask, others));
                let copied = go(&work, name.as_bytes(), &to, name.as_bytes(), Way::default(), |_| ()).unwrap();
                assert_eq!(copied.not_kept, NotKept { attributes: true, access_list: true }, "{}", volume.display());
                assert_eq!(to.read(name.as_bytes()).as_deref(), Some("mine"));
                // A stick has its own modes.
                if plain.as_ref() == Some(&volume) {
                    assert_eq!(mode(&to.path(name.as_bytes())), 0o600, "{person} {group} {mask} {others}");
                }
                println!("on a stick or a plain volume: {} told", volume.display());
            }
        }
    }

    #[test]
    fn nothing_has_the_name_and_the_count_grows_until_the_end() {
        for way in WRITING {
            let (work, archive) = folders("count");
            // Forty chunks that differ: some steps, whatever their size.
            let content = content().repeat(16);
            fs::write(work.path(b"a"), &content).unwrap();
            let control = CopyControl::new();
            assert_eq!(control.progress(), (CopyPhase::Preparing, 0, 0));
            let mut seen = Vec::new();
            go_with(&work, b"a", &archive, b"b", way, &control, |phase| {
                assert!(!archive.path(b"b").exists(), "a name before the end");
                assert_eq!(control.progress().0, phase);
                seen.push(control.progress());
            })
            .unwrap();
            let all = content.len() as u64;
            assert_eq!(seen[0], (CopyPhase::Copying, 0, all));
            assert_eq!(seen[seen.len() - 1], (CopyPhase::Finalizing, all, all));
            // Each look but the first and the last comes after one more chunk was written.
            assert_eq!(seen.len(), 2 + all.div_ceil(CHUNK as u64) as usize);
            let mut before = 0;
            for (i, (phase, count, total)) in seen[1..seen.len() - 1].iter().enumerate() {
                let written = ((i as u64 + 1) * CHUNK as u64).min(all);
                assert_eq!((*phase, *total), (CopyPhase::Copying, all));
                if cfg!(target_os = "linux") {
                    // The step that is being written out is not in it, nor what is not yet a step.
                    let behind = written.checked_sub(*count).expect("no more than was written");
                    assert!((1..=2 * LARGEST_STEP).contains(&behind), "{count} counted of {written}");
                } else {
                    assert_eq!(*count, written);
                }
                assert!(*count >= before && *count % CHUNK as u64 == 0, "{count} after {before}");
                before = *count;
            }
            assert!(before > 0, "it grew before the end");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_with_holes_takes_no_more_room_as_a_copy() {
        const SIZE: u64 = 64 << 20;
        for way in WRITING {
            let (work, archive) = folders("holes");
            // Data at two places, a hole before, between and after.
            let file = File::create(work.path(b"a")).unwrap();
            file.write_all_at(&content(), 5 << 20).unwrap();
            file.write_all_at(b"end", 40 << 20).unwrap();
            file.set_len(SIZE).unwrap();
            file.sync_all().unwrap();
            let room = |path: PathBuf| fs::metadata(path).unwrap().blocks() * 512;
            let had = room(work.path(b"a"));
            let copied = go(&work, b"a", &archive, b"b", way, |_| ()).unwrap();
            assert_eq!(copied.bytes, SIZE);
            assert!(fs::read(archive.path(b"b")).unwrap() == fs::read(work.path(b"a")).unwrap(), "another content");
            // A file system without holes takes the whole size for both.
            let has = room(archive.path(b"b"));
            println!("holes: {had} bytes for the file, {has} for the copy");
            assert!(has <= had + (1 << 20), "{has} for the copy, {had} for the file");
        }
    }

    /// To a stick, a file with holes goes as every file does: counted, and canceled between steps.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_with_holes_goes_to_a_stick_step_by_step() {
        for volume in super::super::tests::sticks() {
            let (work, to) = (Scratch::new("holes-work"), Scratch::within(&volume, "holes"));
            File::create(work.path(b"a")).unwrap().set_len(8 << 20).unwrap();
            // Each step is in the file when it is taken, so that a cancel waits for one step alone.
            let mut sizes = Vec::new();
            let copied = go(&work, b"a", &to, b"b", Way::default(), |phase| {
                if phase == CopyPhase::Copying {
                    let there = to.names().first().map(|name| fs::metadata(to.path(name)).unwrap().len());
                    sizes.extend(there);
                }
            })
            .unwrap();
            assert_eq!((copied.bytes, fs::metadata(to.path(b"b")).unwrap().len()), (8 << 20, 8 << 20));
            assert_eq!(sizes[1], CHUNK as u64, "{sizes:?}");
            println!("on a stick or a plain volume: a file with holes step by step");
        }
    }

    /// Zeros that the file holds as data stay data: room set aside is not given back.
    #[test]
    fn a_file_without_holes_is_copied_without_any() {
        for way in WRITING {
            let (work, archive) = folders("zeros");
            fs::write(work.path(b"a"), vec![0; 4 << 20]).unwrap();
            File::open(work.path(b"a")).unwrap().sync_all().unwrap();
            let blocks = |path: PathBuf| fs::metadata(path).unwrap().blocks();
            // A volume that compresses keeps zeros in less room: nothing is said there.
            if blocks(work.path(b"a")) * 512 < 4 << 20 {
                continue;
            }
            go(&work, b"a", &archive, b"b", way, |_| ()).unwrap();
            assert!(blocks(archive.path(b"b")) * 512 >= 4 << 20);
        }
    }

    #[test]
    fn a_step_is_what_the_disk_writes_in_a_moment() {
        const MIB: u64 = CHUNK as u64;
        let at = |mib_a_second: u64, bytes: u64| (bytes, Duration::from_secs_f64(bytes as f64 / (mib_a_second * MIB) as f64));
        // A stick, a slow disk, one as fast as the largest step needs, and a fast one.
        for (speed, step) in [(1, MIB), (5, MIB), (20, 4 * MIB), (80, LARGEST_STEP), (2000, LARGEST_STEP)] {
            let is = next_step(at(speed, 4 * MIB), at(speed, 64 * MIB));
            assert!(is.abs_diff(step) <= 1, "{speed} MiB a second: {is}");
        }
        // The slower of the two: a count that caught up in one go, and a stick whose fast part is full.
        assert!(next_step(at(400, 8 * MIB), at(20, 64 * MIB)).abs_diff(4 * MIB) <= 1);
        assert!(next_step(at(5, 8 * MIB), at(200, 64 * MIB)).abs_diff(MIB) <= 1);
        // A clock that did not move.
        assert_eq!(next_step((MIB, Duration::ZERO), (MIB, Duration::ZERO)), LARGEST_STEP);
    }

    #[test]
    fn an_empty_file() {
        for way in WAYS {
            let (work, archive) = folders("empty");
            work.write(b"a", "");
            assert_eq!(go(&work, b"a", &archive, b"a", way, |_| ()).unwrap(), Copied { bytes: 0, is_shared: false, not_kept: NotKept::default() });
            assert_eq!(archive.read(b"a").as_deref(), Some(""));
        }
    }

    #[test]
    fn a_taken_name_is_answered_before_anything_is_copied() {
        for way in WAYS {
            let (work, archive) = folders("taken");
            work.write(b"a", "incoming");
            archive.write(b"file", "old");
            fs::create_dir(archive.path(b"folder")).unwrap();
            symlink("nowhere", archive.path(b"link")).unwrap();
            let sizes = Some(Sizes { incoming: 8, existing: 3 });
            let cases: [(&[u8], Option<Sizes>); 3] = [(b"file", sizes), (b"folder", None), (b"link", None)];
            for (to, sizes) in cases {
                let result = go(&work, b"a", &archive, to, way, |_| panic!("it began"));
                assert!(matches!(&result, Err(CopyError::Exists(s)) if *s == sizes), "{result:?}");
            }
            // The file itself, in its own folder.
            assert!(matches!(go(&work, b"a", &work, b"a", way, |_| ()), Err(CopyError::Exists(Some(_)))));
            assert_eq!(archive.names(), vec![b"file".to_vec(), b"folder".to_vec(), b"link".to_vec()]);
            assert_eq!(archive.read(b"file").as_deref(), Some("old"));
            assert_eq!(work.read(b"a").as_deref(), Some("incoming"));
        }
    }

    #[test]
    fn a_name_taken_meanwhile_is_never_replaced() {
        for way in WRITING {
            let (work, archive) = folders("meanwhile");
            work.write(b"a", "mine");
            let result = go(&work, b"a", &archive, b"b", way, |phase| {
                if phase == CopyPhase::Finalizing {
                    archive.write(b"b", "theirs");
                }
            });
            assert!(matches!(result, Err(CopyError::Exists(None))), "{result:?}");
            assert_eq!(archive.read(b"b").as_deref(), Some("theirs"));
            assert_eq!(archive.names(), vec![b"b".to_vec()]);
            assert_eq!(work.read(b"a").as_deref(), Some("mine"));
        }
    }

    #[test]
    fn of_many_copies_to_one_name_one_is_made() {
        for way in WAYS {
            let (work, archive) = folders("one-name");
            let names: Vec<String> = (0..8).map(|i| format!("source {i}")).collect();
            names.iter().for_each(|n| work.write(n.as_bytes(), n));
            for round in 0..50 {
                let to = format!("copy {round}");
                let made: Vec<bool> = std::thread::scope(|scope| {
                    let (work, archive, to) = (&work, &archive, to.as_bytes());
                    let all: Vec<_> = names.iter().map(|n| scope.spawn(move || go(work, n.as_bytes(), archive, to, way, |_| ()))).collect();
                    all.into_iter()
                        .map(|t| match t.join().unwrap() {
                            Ok(_) => true,
                            Err(CopyError::Exists(_)) => false,
                            Err(e) => panic!("{e}"),
                        })
                        .collect()
                });
                assert_eq!(made.iter().filter(|&&m| m).count(), 1, "{made:?}");
                let winner = &names[made.iter().position(|&m| m).unwrap()];
                assert_eq!(archive.read(to.as_bytes()).as_ref(), Some(winner));
            }
            assert_eq!(archive.names().len(), 50);
        }
    }

    #[test]
    fn a_canceled_copy_leaves_nothing() {
        for way in WAYS {
            for canceled_in in [CopyPhase::Preparing, CopyPhase::Copying, CopyPhase::Finalizing] {
                let (work, archive) = folders("cancel");
                fs::write(work.path(b"a"), content()).unwrap();
                let control = CopyControl::new();
                if canceled_in == CopyPhase::Preparing {
                    control.cancel();
                }
                let mut steps = 0;
                let result = go_with(&work, b"a", &archive, b"b", way, &control, |phase| {
                    steps += 1;
                    if phase == canceled_in {
                        control.cancel();
                    }
                });
                // A clone that gives the name at once has no phase to be canceled in.
                if !way.is_never_shared && result.is_ok() {
                    assert_ne!(canceled_in, CopyPhase::Preparing);
                    continue;
                }
                assert!(matches!(result, Err(CopyError::Canceled)), "{way:?}, {canceled_in:?}: {result:?}");
                assert!(steps <= [0, 1, 5][canceled_in as usize], "{steps} steps after {canceled_in:?}");
                assert!(archive.names().is_empty(), "{:?}", archive.names());
                assert_eq!(work.names(), vec![b"a".to_vec()]);
                // The same again, now to its end.
                go(&work, b"a", &archive, b"b", way, |_| ()).unwrap();
            }
        }
    }

    #[test]
    fn a_source_that_changes_meanwhile_is_not_copied() {
        type Change = fn(&Path);
        let changes: [(&str, Change); 4] = [
            ("longer", |p| File::options().append(true).open(p).unwrap().write_all(b"more").unwrap()),
            ("shorter", |p| File::options().write(true).open(p).unwrap().set_len(10).unwrap()),
            ("edited in place", |p| File::options().write(true).open(p).unwrap().write_all_at(b"other", 3).unwrap()),
            ("emptied", |p| drop(File::create(p).unwrap())),
        ];
        for way in WRITING {
            for (what, change) in changes {
                for step in [1, 2, 5] {
                    let (work, archive) = folders("changes");
                    write_old(&work, b"a", &content());
                    let mut n = 0;
                    let result = go(&work, b"a", &archive, b"b", way, |_| {
                        n += 1;
                        if n == step {
                            change(&work.path(b"a"));
                        }
                    });
                    assert!(matches!(result, Err(CopyError::SourceChanged)), "{what} at step {step}: {result:?}");
                    assert!(archive.names().is_empty());
                }
            }
            // Replaced under its name, or gone: what was opened is copied whole.
            let (work, archive) = folders("replaced");
            write_old(&work, b"a", b"opened");
            go(&work, b"a", &archive, b"b", way, |_| {
                let _ = fs::remove_file(work.path(b"a"));
            })
            .unwrap();
            assert_eq!(archive.read(b"b").as_deref(), Some("opened"));
        }
    }

    #[test]
    fn what_cannot_be_copied_is_named() {
        let (work, archive) = folders("kinds");
        fs::create_dir(work.path(b"folder")).unwrap();
        work.write(b"a", "a");
        symlink("a", work.path(b"link")).unwrap();
        let pipe = CString::new(work.path(b"pipe").into_os_string().into_encoded_bytes()).unwrap();
        // SAFETY: the path is NUL-terminated and lives through the call.
        assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
        let others: [&[u8]; 3] = [b"folder", b"link", b"pipe"];
        for name in others {
            let result = go(&work, name, &archive, b"b", Way::default(), |_| ());
            assert!(matches!(result, Err(CopyError::NotRegular)), "{result:?}");
        }
        assert!(matches!(go(&work, b"none", &archive, b"b", Way::default(), |_| ()), Err(CopyError::Missing)));
        let bad: [&[u8]; 6] = [b"", b".", b"..", b"folder/a", b"/a", b"a\0b"];
        for b in bad {
            let from = go(&work, b, &archive, b"b", Way::default(), |_| ());
            assert!(matches!(from, Err(CopyError::InvalidName(Which::Source))), "{from:?}");
            let to = go(&work, b"a", &archive, b, Way::default(), |_| ());
            assert!(matches!(to, Err(CopyError::InvalidName(Which::Destination))), "{to:?}");
        }
        assert!(archive.names().is_empty());
    }

    /// In the temporary folder and, where there is one, the memory file system: in a container only
    /// the second gives identities.
    #[test]
    fn only_the_file_that_is_meant_is_copied() {
        for place in [std::env::temp_dir(), "/dev/shm".into()].iter().filter(|p| p.is_dir()) {
            for way in WAYS {
                let (work, archive) = (Scratch::within(place, "meant-work"), Scratch::within(place, "meant-archive"));
                let (from, to) = (work.dir(), archive.dir());
                let go = |item: &[u8], to_name: &str, at: &mut dyn FnMut(CopyPhase)| {
                    let asked = Asked { source: Source::Entry { directory: from.as_fd(), name: OsStr::new("a") }, item: Some(Item::Identity(item)) };
                    copy(asked, to.as_fd(), OsStr::new(to_name), &CopyControl::new(), way, at)
                };
                assert!(matches!(go(b"any", "b", &mut |_| ()), Err(CopyError::Missing)));
                work.write(b"a", "meant");
                let result = go(b"any", "b", &mut |_| panic!("it began"));
                assert!(matches!(result, Err(CopyError::OtherItem)), "{result:?}");
                let Ok(meant) = identify_open(File::open(work.path(b"a")).unwrap().as_fd()) else {
                    println!("{}: nothing proves an item here", place.display());
                    continue;
                };
                // A save that replaces the file while it is read: the one that was meant is copied.
                let mut is_replaced = false;
                go(meant.as_bytes(), "b", &mut |_| {
                    if !std::mem::replace(&mut is_replaced, true) {
                        work.write(b"new", "saved since");
                        fs::rename(work.path(b"new"), work.path(b"a")).unwrap();
                    }
                })
                .unwrap();
                assert_eq!(archive.read(b"b").as_deref(), Some("meant"));
                if !is_replaced {
                    // Shared in one call: there was no moment in between.
                    work.write(b"new", "saved since");
                    fs::rename(work.path(b"new"), work.path(b"a")).unwrap();
                }
                // And from now on it is another item.
                let result = go(meant.as_bytes(), "c", &mut |_| panic!("it began"));
                assert!(matches!(result, Err(CopyError::OtherItem)), "{result:?}");
                assert_eq!(archive.names(), vec![b"b".to_vec()]);
                assert_eq!(work.read(b"a").as_deref(), Some("saved since"));
            }
        }
    }

    #[test]
    fn each_side_is_told_of_its_own_error() {
        // SAFETY: the call takes nothing and cannot fail.
        if unsafe { libc::geteuid() } == 0 {
            println!("skipped: root reads and writes anywhere");
            return;
        }
        let lock = |s: &Scratch, name: &[u8], mode| fs::set_permissions(s.path(name), Permissions::from_mode(mode)).unwrap();
        for way in WAYS {
            let (work, archive) = folders("sides");
            work.write(b"a", "a");
            lock(&work, b"a", 0);
            let result = go(&work, b"a", &archive, b"b", way, |_| ());
            assert!(matches!(&result, Err(CopyError::Other(Side::Source, e)) if e.raw_os_error() == Some(libc::EACCES)), "{result:?}");
            lock(&work, b"a", 0o600);
            lock(&archive, b".", 0o500);
            let result = go(&work, b"a", &archive, b"b", way, |_| ());
            assert!(matches!(&result, Err(CopyError::Other(Side::Destination, e)) if e.raw_os_error() == Some(libc::EACCES)), "{result:?}");
            lock(&archive, b".", 0o700);
            assert!(archive.names().is_empty());
        }
    }

    #[test]
    fn a_removed_destination_folder() {
        for way in WAYS {
            let (work, archive) = folders("removed");
            work.write(b"a", "a");
            fs::create_dir(archive.path(b"d")).unwrap();
            let d = File::open(archive.path(b"d")).unwrap();
            fs::remove_dir(archive.path(b"d")).unwrap();
            let result = copy(any(&work.dir(), OsStr::new("a")), d.as_fd(), OsStr::new("a"), &CopyControl::new(), way, |_| ());
            assert!(matches!(&result, Err(CopyError::Other(Side::Destination, e)) if e.raw_os_error() == Some(libc::ENOENT)), "{result:?}");
        }
    }

    /// In the temporary folder, and on the sticks a runner mounts (tests/ci/fs-volumes.sh).
    #[test]
    fn a_hidden_file_that_another_program_changed_is_neither_named_nor_removed() {
        let sticks = std::env::var_os("KIT_FS_STICKS").unwrap_or_default();
        let sticks = std::env::split_paths(&sticks).filter(|p| !p.as_os_str().is_empty());
        for place in std::iter::once(std::env::temp_dir()).chain(sticks) {
            for is_canceled in [false, true] {
                for change in ["replaced", "removed", "renamed"] {
                    let (work, archive) = (Scratch::new("changed-work"), Scratch::within(&place, "changed"));
                    fs::write(work.path(b"a"), content()).unwrap();
                    archive.write(b"theirs", "theirs");
                    let control = CopyControl::new();
                    let mut hidden = None;
                    let result = go_with(&work, b"a", &archive, b"b", WAYS[2], &control, |_| {
                        if hidden.is_some() {
                            return;
                        }
                        let name = archive.names().into_iter().find(|n| n.starts_with(b".copy-")).expect("a hidden file");
                        match change {
                            "replaced" => fs::rename(archive.path(b"theirs"), archive.path(&name)),
                            "removed" => fs::remove_file(archive.path(&name)),
                            _ => fs::rename(archive.path(&name), archive.path(b"kept")),
                        }
                        .unwrap();
                        hidden = Some(name);
                        if is_canceled {
                            control.cancel();
                        }
                    });
                    let case = format!("{}, {change}, canceled: {is_canceled}", place.display());
                    let is_told = match &result {
                        Err(CopyError::Canceled) => is_canceled,
                        Err(CopyError::Other(Side::Destination, e)) => !is_canceled && e.raw_os_error() == Some(libc::ENOENT),
                        _ => false,
                    };
                    assert!(is_told, "{case}: {result:?}");
                    let hidden = hidden.expect("the change was made");
                    let (left, theirs): (Vec<Vec<u8>>, &[u8]) = match change {
                        "replaced" => (vec![hidden.clone()], hidden.as_slice()),
                        "removed" => (vec![b"theirs".to_vec()], &b"theirs"[..]),
                        _ => (vec![b"kept".to_vec(), b"theirs".to_vec()], &b"theirs"[..]),
                    };
                    assert_eq!(archive.names(), left, "{case}");
                    assert_eq!(archive.read(theirs).as_deref(), Some("theirs"), "{case}");
                }
            }
        }
    }

    #[test]
    fn a_full_volume_is_a_reason_of_its_own() {
        for code in [libc::ENOSPC, libc::EDQUOT] {
            assert!(matches!(refused(io::Error::from_raw_os_error(code)), CopyError::NoSpace));
        }
        // A folder on a volume of a few megabytes (tests/ci/fs-volumes.sh): a real one, filled.
        let Some(small) = std::env::var_os("KIT_FS_SMALL") else {
            println!("skipped: no small volume (KIT_FS_SMALL)");
            return;
        };
        let work = Scratch::new("full");
        fs::write(work.path(b"a"), vec![1; 64 * CHUNK]).unwrap();
        for way in WAYS {
            let archive = Scratch::within(Path::new(&small), "full");
            let control = CopyControl::new();
            let result = go_with(&work, b"a", &archive, b"b", way, &control, |_| ());
            assert!(matches!(result, Err(CopyError::NoSpace)), "{result:?}");
            println!("full in {:?}", control.progress());
            assert!(archive.names().is_empty());
            // Its room is given back.
            fs::write(archive.path(b"after"), vec![1; CHUNK]).unwrap();
        }
    }

    /// A folder on a disk that nothing else writes to (tests/ci/fs-volumes.sh), so that the kernel's
    /// own count of what the disk has written judges the copy's.
    #[test]
    #[cfg(target_os = "linux")]
    fn no_more_is_counted_than_the_disk_has_written() {
        let Some(disk) = std::env::var_os("KIT_FS_DISK") else {
            println!("skipped: no disk of its own (KIT_FS_DISK)");
            return;
        };
        let device = fs::metadata(&disk).unwrap().dev();
        let statistics = format!("/sys/dev/block/{}:{}/stat", libc::major(device), libc::minor(device));
        // The seventh number: sectors of 512 bytes whose writing has ended.
        let written = || fs::read_to_string(&statistics).unwrap().split_whitespace().nth(6).unwrap().parse::<u64>().unwrap() * 512;
        let work = Scratch::new("disk-work");
        let content = content().repeat(16);
        fs::write(work.path(b"a"), &content).unwrap();
        for way in WRITING {
            let archive = Scratch::within(Path::new(&disk), "disk");
            // What is still to be written from before is not this copy's.
            // SAFETY: it takes nothing.
            unsafe { libc::sync() };
            let (before, control) = (written(), CopyControl::new());
            let mut counts = Vec::new();
            go_with(&work, b"a", &archive, b"b", way, &control, |phase| {
                let count = control.progress().1;
                let on_disk = written() - before;
                assert!(count <= on_disk, "{phase:?}: {count} bytes counted, {on_disk} written by the disk");
                counts.push(count);
            })
            .unwrap();
            counts.dedup();
            println!("on a disk of its own, {way:?}: counted {counts:?}");
            assert!(counts.len() > 2 && counts[0] == 0 && counts.is_sorted() && counts[counts.len() - 1] == content.len() as u64);
        }
    }

    /// Real ones, FAT and exFAT (tests/ci/fs-volumes.sh): no file there can be without a name.
    #[test]
    fn to_a_stick() {
        let Some(sticks) = std::env::var_os("KIT_FS_STICKS") else {
            println!("skipped: no stick (KIT_FS_STICKS)");
            return;
        };
        for stick in std::env::split_paths(&sticks) {
            let (work, archive) = (Scratch::new("stick"), Scratch::within(&stick, "stick"));
            let content = content();
            write_old(&work, b"a", &content);
            let mut hidden = Vec::new();
            let copied = go(&work, b"a", &archive, b"b", Way::default(), |_| hidden = archive.names()).unwrap();
            println!("on a stick, {}: {copied:?}, meanwhile {} file", stick.display(), hidden.len());
            assert!(hidden.len() == 1 && hidden[0].starts_with(b".copy-"), "{hidden:?}");
            assert_eq!(archive.names(), vec![b"b".to_vec()]);
            assert!(fs::read(archive.path(b"b")).unwrap() == content, "another content");
            assert!(matches!(go(&work, b"a", &archive, b"b", Way::default(), |_| ()), Err(CopyError::Exists(Some(_)))));
            let taken = go(&work, b"a", &archive, b"c", Way::default(), |phase| {
                if phase == CopyPhase::Finalizing {
                    archive.write(b"c", "theirs");
                }
            });
            assert!(matches!(taken, Err(CopyError::Exists(None))), "{taken:?}");
            assert_eq!(archive.read(b"c").as_deref(), Some("theirs"));
            assert_eq!(archive.names(), vec![b"b".to_vec(), b"c".to_vec()]);
        }
    }

    /// A disk pulled out while a copy runs: the runner takes it away when this check says so
    /// (`KIT_FS_PULLED`, the folder of the volume; `KIT_FS_PULL`, the folder where the two leave word,
    /// tests/ci/fs-volumes.sh).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_disk_pulled_out_while_it_is_written() {
        let (Some(pulled), Some(word)) = (std::env::var_os("KIT_FS_PULLED"), std::env::var_os("KIT_FS_PULL")) else {
            return;
        };
        let (pulled, word) = (std::path::PathBuf::from(pulled), std::path::PathBuf::from(word));
        let work = Scratch::new("pulled");
        work.write(b"a", &"x".repeat(32 * CHUNK));
        let folder = File::open(&pulled).unwrap();
        let hold = |directory: &File, name: &str| {
            let ticket = crate::fs::Ticket::new(directory.as_fd()).unwrap();
            crate::fs::hold_entries(&ticket, directory.as_fd(), [name]).entries.pop().unwrap().unwrap()
        };
        let held = hold(&work.dir(), "a");
        let mut is_out = false;
        let result = copy_without_replacing(work.dir().as_fd(), OsStr::new("a"), None, folder.as_fd(), OsStr::new("first"), &CopyControl::new());
        result.expect("the disk takes a copy before it is pulled out");
        let there = hold(&folder, "first");
        let from = work.dir();
        let asked = Asked { source: Source::Entry { directory: from.as_fd(), name: OsStr::new("a") }, item: Some(Item::Held(&held)) };
        let result = copy(asked, folder.as_fd(), OsStr::new("second"), &CopyControl::new(), Way::default(), |phase| {
            if phase == CopyPhase::Copying && !is_out {
                is_out = true;
                fs::write(word.join("now"), "").unwrap();
                let start = std::time::Instant::now();
                while !word.join("done").exists() {
                    assert!(start.elapsed() < Duration::from_secs(60), "the runner did not pull the disk out");
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        });
        println!("on a disk pulled out: copy {result:?}; a held item of it: {:?}", there.is_at(folder.as_fd(), Some(OsStr::new("first"))));
        assert!(matches!(result, Err(CopyError::Other(Side::Destination, _))), "{result:?}");
        crate::fs::release_held(crate::fs::Ticket::new(folder.as_fd()).unwrap());
        assert!(matches!(there.is_at(folder.as_fd(), Some(OsStr::new("first"))), crate::fs::Still::Released));
    }

    /// The process ends in the middle, as in a crash.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_process_that_ends_leaves_nothing_where_files_can_be_unnamed() {
        const FOLDERS: &str = "KIT_FS_ENDS";
        if let Some(both) = std::env::var_os(FOLDERS) {
            let [work, archive] = [0, 1].map(|i| File::open(std::env::split_paths(&both).nth(i).unwrap()).unwrap());
            let _ = copy(any(&work, OsStr::new("a")), archive.as_fd(), OsStr::new("b"), &CopyControl::new(), WAYS[1], |phase| {
                if phase == CopyPhase::Finalizing {
                    std::process::abort();
                }
            });
            return;
        }
        let (work, archive) = folders("ends");
        if sys::unnamed(archive.dir().as_fd()).unwrap().is_none() {
            assert!(std::env::var_os("CI").is_none(), "no unnamed files here");
            println!("skipped: no unnamed files here");
            return;
        }
        fs::write(work.path(b"a"), content()).unwrap();
        let both = std::env::join_paths([work.path(b"."), archive.path(b".")]).unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "fs::copy::tests::a_process_that_ends_leaves_nothing_where_files_can_be_unnamed", "--test-threads=1"])
            .env(FOLDERS, both)
            .output()
            .unwrap();
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(out.status.signal(), Some(libc::SIGABRT), "{out:?}");
        assert!(archive.names().is_empty(), "{:?}", archive.names());
    }

    /// The system's temporary folder and the memory file system at `/dev/shm`, both ways.
    #[cfg(target_os = "linux")]
    #[test]
    fn to_another_volume_and_names_that_are_not_text() {
        let work = Scratch::new("volume");
        let shm = Path::new("/dev/shm");
        let memory = Scratch::within(if shm.is_dir() { shm } else { Path::new("/tmp") }, "volume");
        let raw: &[u8] = b"caf\xe9 \xff\xfe.txt";
        let content = content();
        write_old(&work, raw, &content);
        assert_eq!(go(&work, raw, &memory, raw, Way::default(), |_| ()).unwrap().bytes, content.len() as u64);
        go(&memory, raw, &work, b"back", Way::default(), |_| ()).unwrap();
        assert!(fs::read(work.path(b"back")).unwrap() == content, "another content");
        assert_eq!(memory.names(), vec![raw.to_vec()]);
    }

    /// What the caller's file held is what arrives, whatever has its name by then.
    #[test]
    fn an_open_file_is_copied_whatever_its_name_leads_to() {
        for way in WAYS {
            for change in ["replaced", "removed", "renamed"] {
                let (work, archive) = folders("open-name");
                let content = content();
                let time = write_old(&work, b"a", &content);
                let file = File::open(work.path(b"a")).unwrap();
                match change {
                    "replaced" => {
                        work.write(b"new", "saved since");
                        fs::rename(work.path(b"new"), work.path(b"a")).unwrap();
                    }
                    "removed" => fs::remove_file(work.path(b"a")).unwrap(),
                    _ => fs::rename(work.path(b"a"), work.path(b"moved")).unwrap(),
                }
                let copied = copy(opened(file), archive.dir().as_fd(), OsStr::new("b"), &CopyControl::new(), way, |_| ()).unwrap();
                println!("{way:?}, name {change}: {copied:?}");
                assert_eq!(copied.bytes, if copied.is_shared { 0 } else { content.len() as u64 });
                assert!(fs::read(archive.path(b"b")).unwrap() == content, "another content: {way:?}, {change}");
                assert_eq!(fs::metadata(archive.path(b"b")).unwrap().modified().unwrap(), time);
                assert_eq!(archive.names(), vec![b"b".to_vec()]);
            }
        }
    }

    #[test]
    fn an_open_file_keeps_its_reading_position() {
        for way in WAYS {
            let (work, archive) = folders("position");
            let content = content();
            fs::write(work.path(b"a"), &content).unwrap();
            let mut file = File::open(work.path(b"a")).unwrap();
            let mut seen = vec![0; 100];
            file.read_exact(&mut seen).unwrap();
            let mut during = vec![0; 100];
            let mut reads = 0;
            copy(opened(file.try_clone().unwrap()), archive.dir().as_fd(), OsStr::new("b"), &CopyControl::new(), way, |_| {
                if reads == 0 {
                    file.read_exact(&mut during).unwrap();
                }
                reads += 1;
            })
            .unwrap();
            assert!(fs::read(archive.path(b"b")).unwrap() == content, "another content: {way:?}");
            let at = if reads == 0 { 100 } else { 200 };
            assert_eq!(file.stream_position().unwrap(), at, "{way:?}");
            if reads > 0 {
                assert!(during == content[100..200], "{way:?}");
            }
        }
    }

    #[test]
    fn two_copies_of_one_open_file_at_once() {
        for way in WAYS {
            let (work, archive) = folders("two");
            let content = content().repeat(4);
            fs::write(work.path(b"a"), &content).unwrap();
            let file = File::open(work.path(b"a")).unwrap();
            // Each waits for the other before and after its first chunk, so their reads come in turns.
            // (Every copy that writes is heard twice at least, so neither is left waiting.)
            let both = std::sync::Barrier::new(2);
            std::thread::scope(|scope| {
                for to in ["b", "c"] {
                    let (file, both, archive) = (file.try_clone().unwrap(), &both, &archive);
                    scope.spawn(move || {
                        let mut steps = 0;
                        copy(opened(file), archive.dir().as_fd(), OsStr::new(to), &CopyControl::new(), way, |_| {
                            steps += 1;
                            if steps <= 2 {
                                both.wait();
                            }
                        })
                        .unwrap();
                    });
                }
            });
            for to in [b"b", b"c"] {
                assert!(fs::read(archive.path(to)).unwrap() == content, "another content: {way:?}");
            }
        }
    }

    #[test]
    fn an_open_file_that_is_not_the_one_meant_or_taken_or_canceled() {
        for way in WAYS {
            let (work, archive) = folders("open-refused");
            fs::write(work.path(b"a"), content()).unwrap();
            work.write(b"other", "other");
            archive.write(b"taken", "old");
            let open = || File::open(work.path(b"a")).unwrap();
            let go = |asked: Asked<'_>, to: &str, control: &CopyControl| {
                copy(asked, archive.dir().as_fd(), OsStr::new(to), control, way, |_| ())
            };
            let other = identify_open(File::open(work.path(b"other")).unwrap().as_fd());
            let item = other.as_ref().map_or(&b"any"[..], |i| i.as_bytes());
            let result = go(Asked { source: Source::Open(open()), item: Some(Item::Identity(item)) }, "b", &CopyControl::new());
            assert!(matches!(result, Err(CopyError::OtherItem)), "{result:?}");
            if let Ok(meant) = identify_open(open().as_fd()) {
                // Its identity is that of the open file, also once it has no name.
                let file = open();
                fs::remove_file(work.path(b"a")).unwrap();
                go(Asked { source: Source::Open(file), item: Some(Item::Identity(meant.as_bytes())) }, "meant", &CopyControl::new()).unwrap();
                fs::remove_file(archive.path(b"meant")).unwrap();
                fs::write(work.path(b"a"), content()).unwrap();
            }
            let result = go(opened(open()), "taken", &CopyControl::new());
            assert!(matches!(result, Err(CopyError::Exists(Some(s))) if s.existing == 3), "{result:?}");
            let control = CopyControl::new();
            control.cancel();
            let result = go(opened(open()), "b", &control);
            assert!(matches!(result, Err(CopyError::Canceled)), "{result:?}");
            assert_eq!(archive.names(), vec![b"taken".to_vec()]);
        }
    }

    /// Each is refused for what it is, before the destination is looked at: its name is taken here.
    #[test]
    fn an_open_file_that_cannot_be_read_from_is_refused() {
        let (work, archive) = folders("open-kinds");
        work.write(b"a", "a");
        archive.write(b"taken", "old");
        let go = |file: File| {
            let (tell, told) = std::sync::mpsc::channel();
            let to = archive.dir();
            std::thread::spawn(move || {
                let _ = tell.send(copy_open_without_replacing(file, None, to.as_fd(), OsStr::new("taken"), &CopyControl::new()));
            });
            told.recv_timeout(Duration::from_secs(10)).expect("a copy that waits")
        };
        let mut ends = [0; 2];
        // SAFETY: the call writes two descriptors, which nothing else holds.
        let [read, write] = unsafe {
            assert_eq!(libc::pipe(ends.as_mut_ptr()), 0);
            ends.map(|fd| File::from_raw_fd(fd))
        };
        for (what, file) in [("folder", work.dir()), ("pipe", read), ("pipe's other end", write), ("device", File::open("/dev/zero").unwrap())] {
            let result = go(file);
            assert!(matches!(result, Err(CopyError::NotRegular)), "{what}: {result:?}");
        }
        let unreadable = |what: &str, file: File| {
            let result = go(file);
            assert!(matches!(&result, Err(CopyError::Other(Side::Source, e)) if e.raw_os_error() == Some(libc::EBADF)), "{what}: {result:?}");
        };
        unreadable("write only", File::options().write(true).open(work.path(b"a")).unwrap());
        #[cfg(target_os = "linux")]
        unreadable("path only", std::os::unix::fs::OpenOptionsExt::custom_flags(File::options().read(true), libc::O_PATH).open(work.path(b"a")).unwrap());
        assert_eq!(archive.names(), vec![b"taken".to_vec()]);
    }

    #[test]
    fn errors_name_no_path() {
        let other = || io::Error::from_raw_os_error(libc::EACCES);
        for e in [
            CopyError::Exists(None),
            CopyError::Missing,
            CopyError::NotRegular,
            CopyError::OtherItem,
            CopyError::SourceChanged,
            CopyError::Canceled,
            CopyError::Unsupported,
            CopyError::NoSpace,
            CopyError::InvalidName(Which::Source),
            CopyError::InvalidName(Which::Destination),
            CopyError::Other(Side::Source, other()),
            CopyError::Other(Side::Destination, other()),
        ] {
            assert!(!e.to_string().contains('/'), "{e}");
        }
    }
}
