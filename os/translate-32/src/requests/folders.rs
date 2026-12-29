//! Reading folders, and places in them.
//!
//! One file system, ext4, counts places in a folder by a hash, and gives 64-bit processes a longer one
//! than 32-bit ones: its upper half is what a 32-bit program gets from the kernel. A C library that keeps
//! places in 32 bits stops with an error at the longer one, so it is shortened here, and made long again
//! when the program goes back to it. Which folders count so is kept folder by folder: beside them are
//! others whose places are short, on the same kind of file system.
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use crate::border::guest;
use crate::border::plain::{bytes_of, from_bytes, Plain};
use crate::border::thread::Thread;
use crate::errno::{Answer, Errno, EFAULT, EINVAL, EOVERFLOW};
use crate::layouts::files::{EntryHead, ShortEntryHead32, Statfs64};
use crate::numbers as n;
use crate::requests::files::stat_of;
use crate::requests::Args;
use crate::{ask, own};

/// Where the name begins in an entry.
const NAME: usize = core::mem::offset_of!(EntryHead, name);
const SHORT_NAME: usize = core::mem::offset_of!(ShortEntryHead32, name);

/// The folders with such places that were read last, each as one number; 0 is a free one. A folder that
/// has left the list is read again before anybody can go back to a place in it, but for a program that
/// keeps places in more folders than this at once.
static LONG_FOLDERS: [AtomicU64; 1024] = [const { AtomicU64::new(0) }; 1024];
/// How many were put there.
static REMEMBERED: AtomicUsize = AtomicUsize::new(0);

fn has_long_places(file: u32) -> bool {
    const EXT4: i64 = 0xef53;
    /// Gives the places of the folder below it.
    const OVERLAY: i64 = 0x794c_7630;
    let mut statfs = Statfs64::zero();
    own!(n::FSTATFS, file, &mut statfs).is_ok() && matches!(statfs.kind, EXT4 | OVERLAY)
}

/// A folder as one number, of its device and its number there.
fn folder_of(file: u32) -> Option<u64> {
    const KIND: u32 = 0o170000;
    const FOLDER: u32 = 0o040000;
    let stat = stat_of(file).filter(|stat| stat.mode & KIND == FOLDER)?;
    Some(stat.inode ^ stat.device.rotate_left(40))
}

fn is_remembered(folder: u64) -> bool {
    LONG_FOLDERS.iter().any(|place| place.load(Ordering::Relaxed) == folder)
}

fn remember(file: u32) {
    if let Some(folder) = folder_of(file).filter(|&folder| !is_remembered(folder)) {
        let next = REMEMBERED.fetch_add(1, Ordering::Relaxed) % LONG_FOLDERS.len();
        LONG_FOLDERS[next].store(folder, Ordering::Relaxed);
    }
}

pub fn seek(thread: &Thread, file: u32, offset: i64, whence: u32) -> Answer {
    let is_long = REMEMBERED.load(Ordering::Relaxed) > 0 && folder_of(file).is_some_and(is_remembered);
    if !is_long {
        return ask!(thread, n::LSEEK, file, offset, whence);
    }
    let offset = i32::try_from(offset).map_err(|_| EINVAL)?;
    ask!(thread, n::LSEEK, file, (offset as i64) << 32, whence).map(|place| place >> 32)
}

fn shortened(place: i64) -> i64 {
    if place > u32::MAX as i64 {
        place >> 32
    } else {
        place
    }
}

/// `getdents64`: the entries are the same, but for such places.
pub fn read(thread: &'static Thread, [file, into, room, ..]: Args) -> Answer {
    let length = ask!(thread, n::GETDENTS64, file, into, room)?;
    let mut at = 0;
    let mut is_long = None;
    // The program's other threads may change what was read before it is looked at here: nothing is read or
    // written but inside what the kernel filled.
    while at + size_of::<EntryHead>() <= length as usize {
        let entry = into + at as u32;
        let head: EntryHead = guest::read(entry)?;
        if head.next > u32::MAX as i64 && *is_long.get_or_insert_with(|| has_long_places(file)) {
            remember(file);
            let place = core::mem::offset_of!(EntryHead, next) as u32;
            guest::write(entry + place, &shortened(head.next))?;
        }
        if head.length == 0 {
            break;
        }
        at += head.length as usize;
    }
    Ok(length)
}

/// `getdents`: the older form, with a shorter head and the entry's kind behind its name. As the kernel
/// does, it stops before an entry that cannot be given, and the next read begins with that one.
pub fn read_short(thread: &'static Thread, [file, into, room, ..]: Args) -> Answer {
    /// The kernel's largest entry, with a name of 255 letters: less may hold none, when one of the
    /// shorter ones would fit the program's room.
    const LARGEST: usize = 280;
    const FROM_START: u32 = 0;
    const FROM_HERE: u32 = 1;
    // Each entry becomes shorter, so what is read here fits there.
    let mut entries = [0u8; 32 * 1024];
    let count = (room as usize).clamp(LARGEST, entries.len());
    // Where the first entry that was not given begins. What has no places is refused by the read itself.
    let mut resume = own!(n::LSEEK, file, 0u32, FROM_HERE).ok();
    let length = ask!(thread, n::GETDENTS64, file, &mut entries, count)? as usize;
    let mut is_long = None;
    let (mut from, mut to) = (0, 0);
    let stopped: Option<Errno> = loop {
        if from >= length {
            break None;
        }
        let head: EntryHead = from_bytes(&entries[from..length]);
        let size = head.length as usize;
        if size < NAME || from + size > length {
            break Some(EINVAL);
        }
        let name = from + NAME;
        let Some(name_length) = entries[name..from + size].iter().position(|&byte| byte == 0) else {
            break Some(EINVAL);
        };
        // The name, its end, and the kind as the last byte.
        let short_size = (SHORT_NAME + name_length + 2).next_multiple_of(4);
        if to + short_size > room as usize {
            break Some(EINVAL);
        }
        let Ok(inode) = u32::try_from(head.inode) else {
            break Some(EOVERFLOW);
        };
        let mut next = head.next;
        if next > u32::MAX as i64 && *is_long.get_or_insert_with(|| has_long_places(file)) {
            remember(file);
            next = shortened(next);
        }
        let short =
            ShortEntryHead32 { inode, next: next as u32, length: short_size as u16, name: [0; 2] };
        entries.copy_within(name..name + name_length, to + SHORT_NAME);
        entries[to..to + SHORT_NAME].copy_from_slice(&bytes_of(&short)[..SHORT_NAME]);
        entries[to + SHORT_NAME + name_length..to + short_size].fill(0);
        entries[to + short_size - 1] = head.kind;
        // One at a time, so that it is known how far the program's memory took them.
        if guest::write_bytes(into.wrapping_add(to as u32), &entries[to..to + short_size]).is_err() {
            break Some(EFAULT);
        }
        resume = Some(head.next);
        from += size;
        to += short_size;
    };
    match (stopped, resume) {
        (Some(error), Some(place)) => {
            let _ = own!(n::LSEEK, file, place, FROM_START);
            if to == 0 {
                return Err(error);
            }
        }
        (Some(error), None) if to == 0 => return Err(error),
        _ => {}
    }
    Ok(to as i64)
}
