//! Reading folders, and places in them.
//!
//! One file system, ext4, counts places in a folder by a hash, and gives 64-bit processes a longer one
//! than 32-bit ones: its upper half is what a 32-bit program gets from the kernel. A C library that keeps
//! places in 32 bits stops with an error at the longer one, so it is shortened here, and made long again
//! when the program goes back to it.
use core::sync::atomic::{AtomicBool, Ordering};

use crate::border::guest;
use crate::border::plain::{bytes_of, from_bytes, Plain};
use crate::border::thread::Thread;
use crate::errno::{Answer, EINVAL, EOVERFLOW};
use crate::layouts::files::{EntryHead, ShortEntryHead32, Statfs64};
use crate::numbers as n;
use crate::requests::files::stat_of;
use crate::requests::Args;
use crate::{ask, own};

/// Where the name begins in an entry.
const NAME: usize = core::mem::offset_of!(EntryHead, name);
const SHORT_NAME: usize = core::mem::offset_of!(ShortEntryHead32, name);

/// A folder with such places was read: only from then on is a seek looked at.
static HAS_LONG_PLACES: AtomicBool = AtomicBool::new(false);

fn has_long_places(file: u32) -> bool {
    const EXT4: i64 = 0xef53;
    let mut statfs = Statfs64::zero();
    own!(n::FSTATFS, file, &mut statfs).is_ok() && statfs.kind == EXT4
}

fn is_folder(file: u32) -> bool {
    const KIND: u32 = 0o170000;
    const FOLDER: u32 = 0o040000;
    stat_of(file).is_some_and(|stat| stat.mode & KIND == FOLDER)
}

pub fn seek(thread: &Thread, file: u32, offset: i64, whence: u32) -> Answer {
    const FROM_START: u32 = 0;
    let is_long = HAS_LONG_PLACES.load(Ordering::Relaxed) && is_folder(file) && has_long_places(file);
    if !is_long {
        return ask!(thread, n::LSEEK, file, offset, whence);
    }
    let offset = if whence == FROM_START { offset << 32 } else { offset };
    ask!(thread, n::LSEEK, file, offset, whence).map(|place| place >> 32)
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
    while at < length as u32 {
        let head: EntryHead = guest::read(into + at)?;
        if head.next > u32::MAX as i64 && *is_long.get_or_insert_with(|| has_long_places(file)) {
            HAS_LONG_PLACES.store(true, Ordering::Relaxed);
            let place = core::mem::offset_of!(EntryHead, next) as u32;
            guest::write(into + at + place, &shortened(head.next))?;
        }
        if head.length == 0 {
            break;
        }
        at += head.length as u32;
    }
    Ok(length)
}

/// `getdents`: the older form, with a shorter head and the entry's kind behind its name.
pub fn read_short(thread: &'static Thread, [file, into, room, ..]: Args) -> Answer {
    // Each entry becomes shorter, so what is read here fits there.
    let mut entries = [0u8; 32 * 1024];
    let count = (room as usize).min(entries.len());
    let length = ask!(thread, n::GETDENTS64, file, &mut entries, count)? as usize;
    let is_long = length > 0 && has_long_places(file);
    let (mut from, mut to) = (0, 0);
    while from < length {
        let head: EntryHead = from_bytes(&entries[from..length]);
        let size = head.length as usize;
        if size < NAME || from + size > length {
            return Err(EINVAL);
        }
        if is_long && head.next > u32::MAX as i64 {
            HAS_LONG_PLACES.store(true, Ordering::Relaxed);
        }
        let name = from + NAME;
        let name_length = entries[name..from + size].iter().position(|&byte| byte == 0).ok_or(EINVAL)?;
        // The name, its end, and the kind as the last byte.
        let short_size = (SHORT_NAME + name_length + 2).next_multiple_of(4);
        let short = ShortEntryHead32 {
            inode: u32::try_from(head.inode).map_err(|_| EOVERFLOW)?,
            next: if is_long { shortened(head.next) } else { head.next } as u32,
            length: short_size as u16,
            name: [0; 2],
        };
        entries.copy_within(name..name + name_length, to + SHORT_NAME);
        entries[to..to + SHORT_NAME].copy_from_slice(&bytes_of(&short)[..SHORT_NAME]);
        entries[to + SHORT_NAME + name_length..to + short_size].fill(0);
        entries[to + short_size - 1] = head.kind;
        from += size;
        to += short_size;
    }
    guest::write_bytes(into, &entries[..to])?;
    Ok(to as i64)
}
