//! Files: opening them, what is told of them, and places in them.
use core::ffi::CStr;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::border::guest;
use crate::border::kernel::Arg;
use crate::border::plain::{Plain, U64};
use crate::border::thread::Thread;
use crate::errno::{Answer, Errno, EINVAL, EOVERFLOW, ETXTBSY};
use crate::layouts::files::{
    FileLock64, LongFileLock32, LongStat32, LongStatfs32, ShortFileLock32, ShortStat32, ShortStatfs32,
    Stat64, Statfs64,
};
use crate::numbers as n;
use crate::process::{self, HERE};
use crate::requests::folders;
use crate::requests::{wide, Args};
use crate::{ask, own};

// --- The program's own file ------------------------------------------------------------------------------

/// The program's file as it was at the start: its device and its number there.
static OWN_FILE: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

pub fn remember_own_file(file: u32) {
    if let Some(stat) = stat_of(file) {
        OWN_FILE[0].store(stat.device, Ordering::Relaxed);
        OWN_FILE[1].store(stat.inode, Ordering::Relaxed);
    }
}

/// The program's file by its name, or a name that there is nothing under when it was renamed, removed or
/// replaced since the start: the kernel would still find the file then, and no other may be given for it.
fn own_file() -> &'static CStr {
    let mut stat = Stat64::zero();
    let is_there = own!(n::STAT, process::path(), &mut stat).is_ok()
        && stat.device == OWN_FILE[0].load(Ordering::Relaxed)
        && stat.inode == OWN_FILE[1].load(Ordering::Relaxed);
    if is_there {
        process::path()
    } else {
        c""
    }
}

/// A path that the program names. The kernel knows this process by the translator's file, so the one path
/// that leads to a process's own file is seen to here.
pub enum Path {
    Programs(u32),
    OwnFile(&'static CStr),
}

impl Path {
    pub fn of(path: u32) -> Path {
        Path::below(HERE, path)
    }

    pub fn below(folder: u32, path: u32) -> Path {
        match leads_to_own_file(folder, path) {
            true => Path::OwnFile(own_file()),
            false => Path::Programs(path),
        }
    }

    /// For a request that may ask of the link itself, which it does not follow then.
    pub fn or_link(folder: u32, path: u32, is_followed: bool) -> Path {
        if is_followed {
            Path::below(folder, path)
        } else {
            Path::Programs(path)
        }
    }
}

impl From<Path> for Arg {
    fn from(path: Path) -> Arg {
        match path {
            Path::Programs(address) => address.into(),
            Path::OwnFile(path) => path.into(),
        }
    }
}

/// Whether it is the link to the program's file, by whatever way there.
fn leads_to_own_file(folder: u32, path: u32) -> bool {
    let mut text = [0u8; 4096];
    let Ok(Some(text)) = guest::read_text(path, &mut text) else {
        return false;
    };
    // Every way to it ends in the link's own name.
    if process::path().is_empty() || text.rsplit(|&byte| byte == b'/').next() != Some(b"exe") {
        return false;
    }
    is_own_link(text)
        || (text == b"exe" && is_own_folder(process::path_of_open(folder, &mut [0; 64])))
        || is_same_link(folder, path)
}

/// Whether the path names the very link that the kernel has for this process or this thread.
fn is_same_link(folder: u32, path: u32) -> bool {
    let link = |folder: u32, path: Arg| {
        let mut stat = Stat64::zero();
        let found = own!(n::NEWFSTATAT, folder, path, &mut stat, NO_LINK_BELOW).is_ok();
        found.then_some((stat.device, stat.inode))
    };
    let Some(named) = link(folder, path.into()) else {
        return false;
    };
    [c"/proc/self/exe", c"/proc/thread-self/exe"].iter().any(|&own| link(HERE, own.into()) == Some(named))
}

fn is_own_link(path: &[u8]) -> bool {
    path.strip_suffix(b"/exe").is_some_and(is_own_folder)
}

/// The kernel's folder on this process, or on one of its threads.
fn is_own_folder(path: &[u8]) -> bool {
    let is_own = |name: &[u8]| {
        name == b"self" || {
            let number = core::str::from_utf8(name).ok().and_then(|text| text.parse::<u32>().ok());
            // A signal that is none: it only asks whether this thread is one of ours.
            number.is_some_and(|it| own!(n::TGKILL, process::process_id(), it, 0u32).is_ok())
        }
    };
    let Some(names) = path.strip_prefix(b"/proc/") else {
        return false;
    };
    let mut names = names.split(|&byte| byte == b'/');
    match (names.next(), names.next(), names.next(), names.next()) {
        (Some(b"thread-self"), None, ..) => true,
        (Some(process), None, ..) => is_own(process),
        (Some(process), Some(b"task"), Some(thread), None) => {
            is_own(process) && thread != b"self" && is_own(thread)
        }
        _ => false,
    }
}

/// Of requests that open a file: a link at the end of the path is not followed.
const NO_LINK: u32 = 0x2_0000;
/// The same, of requests that take a folder and a path.
pub const NO_LINK_BELOW: u32 = 0x100;

pub fn open(thread: &'static Thread, [path, flags, mode, ..]: Args) -> Answer {
    let path = not_to_write(Path::or_link(HERE, path, flags & NO_LINK == 0), flags as u64)?;
    ask!(thread, n::OPEN, path, flags, mode)
}

pub fn open_in(thread: &'static Thread, [folder, path, flags, mode, ..]: Args) -> Answer {
    let path = not_to_write(Path::or_link(folder, path, flags & NO_LINK == 0), flags as u64)?;
    ask!(thread, n::OPENAT, folder, path, flags, mode)
}

/// The kernel lets nobody write the file of a running program; by its name, we would.
fn not_to_write(path: Path, flags: u64) -> Result<Path, Errno> {
    const WRITES: u64 = 0o1 | 0o2 | 0o1000;
    match path {
        Path::OwnFile(_) if flags & WRITES != 0 => Err(ETXTBSY),
        path => Ok(path),
    }
}

/// `openat2`: how to open is in memory.
pub fn open_how(thread: &'static Thread, [folder, path, how, size, ..]: Args) -> Answer {
    /// Ways of resolving that refuse such a link: the kernel answers those itself.
    const REFUSE_THE_LINK: u64 = 0x01 | 0x02 | 0x04 | 0x08 | 0x10;
    let word = |at: u32| guest::read::<U64>(how.wrapping_add(at)).map(|word| word.get());
    // A size or an address that the kernel refuses is left to it, so that it says why.
    let path = match (word(0), word(16)) {
        (Ok(flags), Ok(resolve)) if (24..=4096).contains(&size) => {
            let is_followed = flags & NO_LINK as u64 == 0 && resolve & REFUSE_THE_LINK == 0;
            not_to_write(Path::or_link(folder, path, is_followed), flags)?
        }
        _ => Path::Programs(path),
    };
    ask!(thread, n::OPENAT2, folder, path, how, size)
}

pub fn access(thread: &'static Thread, [path, mode, ..]: Args) -> Answer {
    ask!(thread, n::ACCESS, Path::of(path), mode)
}

pub fn access_in(thread: &'static Thread, [folder, path, mode, ..]: Args) -> Answer {
    ask!(thread, n::FACCESSAT, folder, Path::below(folder, path), mode)
}

pub fn access_in_with(thread: &'static Thread, [folder, path, mode, flags, ..]: Args) -> Answer {
    let path = Path::or_link(folder, path, flags & NO_LINK_BELOW == 0);
    ask!(thread, n::FACCESSAT2, folder, path, mode, flags)
}

pub fn read_link(thread: &'static Thread, [path, into, room, ..]: Args) -> Answer {
    match Path::of(path) {
        Path::OwnFile(_) => write_link(process::path(), into, room),
        path => ask!(thread, n::READLINK, path, into, room as i32),
    }
}

pub fn read_link_in(thread: &'static Thread, [folder, path, into, room, ..]: Args) -> Answer {
    // The open file may be the link itself.
    let is_open_link =
        guest::read::<u8>(path) == Ok(0) && is_own_link(process::path_of_open(folder, &mut [0; 64]));
    match Path::below(folder, path) {
        Path::OwnFile(_) => write_link(process::path(), into, room),
        _ if is_open_link => write_link(process::path(), into, room),
        path => ask!(thread, n::READLINKAT, folder, path, into, room as i32),
    }
}

fn write_link(target: &CStr, into: u32, room: u32) -> Answer {
    if room as i32 <= 0 {
        return Err(EINVAL);
    }
    let target = target.to_bytes();
    let count = target.len().min(room as usize);
    guest::write_bytes(into, &target[..count])?;
    Ok(count as i64)
}

pub fn unmount(thread: &'static Thread, [path, ..]: Args) -> Answer {
    ask!(thread, n::UMOUNT2, path, 0u32)
}

// --- What is told of a file --------------------------------------------------------------------------------

fn write_short(to: u32, from: &Stat64) -> Answer {
    let size = i32::try_from(from.size).map_err(|_| EOVERFLOW)?;
    let stat = ShortStat32 {
        device: from.device as u32,
        inode: u32::try_from(from.inode).map_err(|_| EOVERFLOW)?,
        mode: from.mode as u16,
        links: u16::try_from(from.links).map_err(|_| EOVERFLOW)?,
        user: u16::try_from(from.user).unwrap_or(65534),
        group: u16::try_from(from.group).unwrap_or(65534),
        special_device: from.special_device as u32,
        size: size as u32,
        block_size: from.block_size as u32,
        blocks: from.blocks as u32,
        read_at: from.read_at as u32,
        read_at_ns: from.read_at_ns as u32,
        changed_at: from.changed_at as u32,
        changed_at_ns: from.changed_at_ns as u32,
        status_at: from.status_at as u32,
        status_at_ns: from.status_at_ns as u32,
        unused: [0; 2],
    };
    guest::write(to, &stat).map(|_| 0)
}

fn write_long(to: u32, from: &Stat64) -> Answer {
    let stat = LongStat32 {
        device: from.device.into(),
        gap: [0; 4],
        short_inode: from.inode as u32,
        mode: from.mode,
        links: from.links as u32,
        user: from.user,
        group: from.group,
        special_device: from.special_device.into(),
        gap_after: [0; 4],
        size: (from.size as u64).into(),
        block_size: from.block_size as u32,
        blocks: (from.blocks as u64).into(),
        read_at: from.read_at as u32,
        read_at_ns: from.read_at_ns as u32,
        changed_at: from.changed_at as u32,
        changed_at_ns: from.changed_at_ns as u32,
        status_at: from.status_at as u32,
        status_at_ns: from.status_at_ns as u32,
        inode: from.inode.into(),
    };
    guest::write(to, &stat).map(|_| 0)
}

type Write = fn(u32, &Stat64) -> Answer;

fn stat_path(thread: &Thread, number: u16, path: u32, to: u32, write: Write) -> Answer {
    let mut stat = Stat64::zero();
    ask!(thread, number, Path::or_link(HERE, path, number != n::LSTAT), &mut stat)?;
    write(to, &stat)
}

fn stat_open(thread: &Thread, file: u32, to: u32, write: Write) -> Answer {
    let mut stat = Stat64::zero();
    ask!(thread, n::FSTAT, file, &mut stat)?;
    write(to, &stat)
}

pub fn short_stat(thread: &'static Thread, [path, to, ..]: Args) -> Answer {
    stat_path(thread, n::STAT, path, to, write_short)
}

pub fn short_stat_of_link(thread: &'static Thread, [path, to, ..]: Args) -> Answer {
    stat_path(thread, n::LSTAT, path, to, write_short)
}

pub fn short_stat_of_open(thread: &'static Thread, [file, to, ..]: Args) -> Answer {
    stat_open(thread, file, to, write_short)
}

pub fn long_stat(thread: &'static Thread, [path, to, ..]: Args) -> Answer {
    stat_path(thread, n::STAT, path, to, write_long)
}

pub fn long_stat_of_link(thread: &'static Thread, [path, to, ..]: Args) -> Answer {
    stat_path(thread, n::LSTAT, path, to, write_long)
}

pub fn long_stat_of_open(thread: &'static Thread, [file, to, ..]: Args) -> Answer {
    stat_open(thread, file, to, write_long)
}

pub fn long_stat_in(thread: &'static Thread, [folder, path, to, flags, ..]: Args) -> Answer {
    let mut stat = Stat64::zero();
    let path = Path::or_link(folder, path, flags & NO_LINK_BELOW == 0);
    ask!(thread, n::NEWFSTATAT, folder, path, &mut stat, flags)?;
    write_long(to, &stat)
}

pub fn extended_stat(thread: &'static Thread, [folder, path, flags, wanted, to, _]: Args) -> Answer {
    let path = Path::or_link(folder, path, flags & NO_LINK_BELOW == 0);
    ask!(thread, n::STATX, folder, path, flags, wanted, to)
}

fn write_short_statfs(to: u32, from: &Statfs64) -> Answer {
    let word = |number: u64| u32::try_from(number).map_err(|_| EOVERFLOW);
    // A file system that has no count of files says so with the largest number.
    let count = |number: u64| {
        if number == u64::MAX {
            Ok(u32::MAX)
        } else {
            word(number)
        }
    };
    let statfs = ShortStatfs32 {
        kind: from.kind as u32,
        block_size: word(from.block_size as u64)?,
        blocks: word(from.blocks)?,
        free: word(from.free)?,
        available: word(from.available)?,
        files: count(from.files)?,
        free_files: count(from.free_files)?,
        id: from.id,
        name_length: from.name_length as u32,
        fragment_size: word(from.fragment_size as u64)?,
        flags: from.flags as u32,
        spare: [0; 4],
    };
    guest::write(to, &statfs).map(|_| 0)
}

fn write_long_statfs(to: u32, from: &Statfs64) -> Answer {
    let statfs = LongStatfs32 {
        kind: from.kind as u32,
        block_size: from.block_size as u32,
        blocks: from.blocks.into(),
        free: from.free.into(),
        available: from.available.into(),
        files: from.files.into(),
        free_files: from.free_files.into(),
        id: from.id,
        name_length: from.name_length as u32,
        fragment_size: from.fragment_size as u32,
        flags: from.flags as u32,
        spare: [0; 4],
    };
    guest::write(to, &statfs).map(|_| 0)
}

pub fn short_statfs(thread: &'static Thread, [path, to, ..]: Args) -> Answer {
    let mut statfs = Statfs64::zero();
    ask!(thread, n::STATFS, Path::of(path), &mut statfs)?;
    write_short_statfs(to, &statfs)
}

pub fn short_statfs_of_open(thread: &'static Thread, [file, to, ..]: Args) -> Answer {
    let mut statfs = Statfs64::zero();
    ask!(thread, n::FSTATFS, file, &mut statfs)?;
    write_short_statfs(to, &statfs)
}

/// The program says how large it thinks the answer is.
fn has_right_size(size: u32) -> Result<(), Errno> {
    if size as usize == size_of::<LongStatfs32>() {
        Ok(())
    } else {
        Err(EINVAL)
    }
}

pub fn long_statfs(thread: &'static Thread, [path, size, to, ..]: Args) -> Answer {
    has_right_size(size)?;
    let mut statfs = Statfs64::zero();
    ask!(thread, n::STATFS, Path::of(path), &mut statfs)?;
    write_long_statfs(to, &statfs)
}

pub fn long_statfs_of_open(thread: &'static Thread, [file, size, to, ..]: Args) -> Answer {
    has_right_size(size)?;
    let mut statfs = Statfs64::zero();
    ask!(thread, n::FSTATFS, file, &mut statfs)?;
    write_long_statfs(to, &statfs)
}

// --- Places in a file ------------------------------------------------------------------------------------------

pub fn seek(thread: &'static Thread, [file, offset, whence, ..]: Args) -> Answer {
    let place = folders::seek(thread, file, offset as i32 as i64, whence)?;
    if place > i32::MAX as i64 {
        Err(EOVERFLOW)
    } else {
        Ok(place)
    }
}

pub fn long_seek(thread: &'static Thread, [file, high, low, to, whence, _]: Args) -> Answer {
    let place = folders::seek(thread, file, wide(low, high) as i64, whence)?;
    guest::write(to, &U64::from(place as u64)).map(|_| 0)
}

pub fn cut(thread: &'static Thread, [path, length, ..]: Args) -> Answer {
    ask!(thread, n::TRUNCATE, path, length as i32)
}

pub fn cut_open(thread: &'static Thread, [file, length, ..]: Args) -> Answer {
    ask!(thread, n::FTRUNCATE, file, length as i32)
}

pub fn long_cut(thread: &'static Thread, [path, low, high, ..]: Args) -> Answer {
    ask!(thread, n::TRUNCATE, path, wide(low, high))
}

pub fn long_cut_open(thread: &'static Thread, [file, low, high, ..]: Args) -> Answer {
    ask!(thread, n::FTRUNCATE, file, wide(low, high))
}

pub fn read_at(thread: &'static Thread, [file, into, count, low, high, _]: Args) -> Answer {
    ask!(thread, n::PREAD64, file, into, count, wide(low, high))
}

pub fn write_at(thread: &'static Thread, [file, from, count, low, high, _]: Args) -> Answer {
    ask!(thread, n::PWRITE64, file, from, count, wide(low, high))
}

pub fn read_ahead(thread: &'static Thread, [file, low, high, count, ..]: Args) -> Answer {
    ask!(thread, n::READAHEAD, file, wide(low, high), count)
}

pub fn advise(thread: &'static Thread, [file, low, high, length, advice, _]: Args) -> Answer {
    ask!(thread, n::FADVISE64, file, wide(low, high), length, advice)
}

pub fn long_advise(
    thread: &'static Thread,
    [file, low, high, length_low, length_high, advice]: Args,
) -> Answer {
    ask!(thread, n::FADVISE64, file, wide(low, high), wide(length_low, length_high), advice)
}

pub fn sync_part(thread: &'static Thread, [file, low, high, length_low, length_high, flags]: Args) -> Answer {
    ask!(thread, n::SYNC_FILE_RANGE, file, wide(low, high), wide(length_low, length_high), flags)
}

pub fn reserve(thread: &'static Thread, [file, mode, low, high, length_low, length_high]: Args) -> Answer {
    ask!(thread, n::FALLOCATE, file, mode, wide(low, high), wide(length_low, length_high))
}

pub fn send(thread: &'static Thread, [to, from, place, count, ..]: Args) -> Answer {
    if place == 0 {
        return ask!(thread, n::SENDFILE, to, from, 0u32, count);
    }
    let mut at = guest::read::<i32>(place)? as i64;
    // A place of 32 bits: the kernel sends no further than it can be told.
    const MOST: i64 = i32::MAX as i64;
    let mut count = count;
    if at >= 0 && at + count as i64 > MOST {
        if at >= MOST {
            // What else is wrong with the request is told first.
            ask!(thread, n::SENDFILE, to, from, &mut at, 0u32)?;
            return Err(EOVERFLOW);
        }
        count = (MOST - at) as u32;
    }
    let sent = ask!(thread, n::SENDFILE, to, from, &mut at, count)?;
    guest::write(place, &(at as i32))?;
    Ok(sent)
}

/// `copy_file_range`: from one file to another, no more at once than the answer can tell.
pub fn copy(thread: &'static Thread, [from, from_at, to, to_at, count, flags]: Args) -> Answer {
    const MOST: u32 = 0x7fff_f000;
    ask!(thread, n::COPY_FILE_RANGE, from, from_at, to, to_at, count.min(MOST), flags)
}

pub fn watch_names(thread: &'static Thread, [watch, flags, low, high, folder, path]: Args) -> Answer {
    ask!(thread, n::FANOTIFY_MARK, watch, flags, wide(low, high), folder, path)
}

// --- Locks, and all else that `fcntl` does -----------------------------------------------------------------------

/// The old `fcntl` refuses the commands with 64-bit places, before anything else.
pub fn old_control(thread: &'static Thread, args: Args) -> Answer {
    match args[1] {
        12..=14 | 36..=38 => Err(EINVAL),
        _ => control(thread, args),
    }
}

pub fn control(thread: &'static Thread, [file, command, arg, ..]: Args) -> Answer {
    const GET_LOCK: u32 = 5;
    const SET_LOCK: u32 = 6;
    const SET_LOCK_AND_WAIT: u32 = 7;
    /// The same three with 64-bit places have numbers of their own.
    const LONG: u32 = 7;
    const LONG_GET_LOCK: u32 = GET_LOCK + LONG;
    const LONG_SET_LOCK_AND_WAIT: u32 = SET_LOCK_AND_WAIT + LONG;
    /// And three for locks of the open file; these have only the long form.
    const GET_FILES_LOCK: u32 = 36;
    const SET_FILES_LOCK_AND_WAIT: u32 = 38;
    match command {
        GET_LOCK | SET_LOCK | SET_LOCK_AND_WAIT => short_lock(thread, file, command, arg),
        LONG_GET_LOCK..=LONG_SET_LOCK_AND_WAIT => long_lock(thread, file, command - LONG, arg, GET_LOCK),
        GET_FILES_LOCK..=SET_FILES_LOCK_AND_WAIT => long_lock(thread, file, command, arg, GET_FILES_LOCK),
        _ => ask!(thread, n::FCNTL, file, command, arg),
    }
}

fn short_lock(thread: &Thread, file: u32, command: u32, place: u32) -> Answer {
    const GET_LOCK: u32 = 5;
    let given: ShortFileLock32 = guest::read(place)?;
    let mut lock = FileLock64 {
        kind: given.kind,
        whence: given.whence,
        start: given.start as i64,
        length: given.length as i64,
        process: given.process,
        ..FileLock64::zero()
    };
    ask!(thread, n::FCNTL, file, command, &mut lock)?;
    if command == GET_LOCK {
        let found = ShortFileLock32 {
            kind: lock.kind,
            whence: lock.whence,
            start: i32::try_from(lock.start).map_err(|_| EOVERFLOW)?,
            length: i32::try_from(lock.length).unwrap_or(i32::MAX),
            process: lock.process,
        };
        guest::write(place, &found)?;
    }
    Ok(0)
}

fn long_lock(thread: &Thread, file: u32, command: u32, place: u32, get: u32) -> Answer {
    let given: LongFileLock32 = guest::read(place)?;
    let mut lock = FileLock64 {
        kind: given.kind,
        whence: given.whence,
        start: given.start.get() as i64,
        length: given.length.get() as i64,
        process: given.process,
        ..FileLock64::zero()
    };
    ask!(thread, n::FCNTL, file, command, &mut lock)?;
    if command == get {
        let found = LongFileLock32 {
            kind: lock.kind,
            whence: lock.whence,
            start: (lock.start as u64).into(),
            length: (lock.length as u64).into(),
            process: lock.process,
        };
        guest::write(place, &found)?;
    }
    Ok(0)
}

// --- Quotas --------------------------------------------------------------------------------------------------

pub fn quota(thread: &'static Thread, [command, special, id, place, ..]: Args) -> Answer {
    with_quota(command, place, |place| ask!(thread, n::QUOTACTL, command, special, id, place))
}

pub fn quota_of_open(thread: &'static Thread, [file, command, id, place, ..]: Args) -> Answer {
    with_quota(command, place, |place| ask!(thread, n::QUOTACTL_FD, file, command, id, place))
}

/// The limits of one user end after 68 bytes for a 32-bit program, and after 72 for the kernel.
fn with_quota(command: u32, place: u32, ask: impl FnOnce(u64) -> Answer) -> Answer {
    const GET: u32 = 0x80_0007;
    const SET: u32 = 0x80_0008;
    let kind = command >> 8;
    if (kind != GET && kind != SET) || place == 0 {
        return ask(place as u64);
    }
    let mut full = [0u32; 18];
    if kind == SET {
        // One that cannot be read is the kernel's to refuse.
        let Ok(given) = guest::read::<[u32; 17]>(place) else { return ask(place as u64) };
        full[..17].copy_from_slice(&given);
    }
    let answer = ask(Arg::from(&mut full).address())?;
    if kind == GET {
        let mut short = [0u32; 17];
        short.copy_from_slice(&full[..17]);
        guest::write(place, &short)?;
    }
    Ok(answer)
}

/// What kind of thing an open file is, for what depends on it.
pub fn stat_of(file: u32) -> Option<Stat64> {
    let mut stat = Stat64::zero();
    own!(n::FSTAT, file, &mut stat).ok().map(|_| stat)
}
