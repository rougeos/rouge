//! Requests that read or write several pieces of memory at once.
use crate::ask;
use crate::border::guest;
use crate::border::plain::Plain;
use crate::border::thread::Thread;
use crate::errno::{Answer, Errno, EINVAL};
use crate::layouts::files::{Piece32, Piece64};
use crate::numbers as n;
use crate::requests::{devices, wide, Args};

/// As many as the kernel takes.
pub const MOST: usize = 1024;

pub struct Pieces {
    pub all: [Piece64; MOST],
}

impl Pieces {
    pub fn read(list: u32, count: u32) -> Result<Pieces, Errno> {
        let mut pieces = Pieces { all: [Piece64::zero(); MOST] };
        for (i, piece) in pieces.all.get_mut(..count as usize).ok_or(EINVAL)?.iter_mut().enumerate() {
            let Piece32 { start, length } = guest::read_at(list, i)?;
            if length > i32::MAX as u32 {
                return Err(EINVAL);
            }
            *piece = Piece64 { start: start as u64, length: length as u64 };
        }
        Ok(pieces)
    }
}

/// A controller takes no list: the kernel gives it one piece after the other, until one is not filled.
/// Each goes the way of a request of its own, so that its events are translated.
fn one_by_one(
    thread: &'static Thread,
    file: u32,
    pieces: &[Piece64],
    one: fn(&'static Thread, Args) -> Answer,
) -> Answer {
    let mut done = 0;
    for piece in pieces.iter().filter(|piece| piece.length > 0) {
        match one(thread, [file, piece.start as u32, piece.length as u32, 0, 0, 0]) {
            Ok(length) => {
                done += length;
                if length != piece.length as i64 {
                    break;
                }
            }
            Err(error) if done == 0 => return Err(error),
            Err(_) => break,
        }
    }
    Ok(done)
}

pub fn read(thread: &'static Thread, [file, list, count, ..]: Args) -> Answer {
    let pieces = Pieces::read(list, count)?;
    if devices::holds_events(file) {
        return one_by_one(thread, file, &pieces.all[..count as usize], devices::read);
    }
    ask!(thread, n::READV, file, &pieces.all, count)
}

pub fn write(thread: &'static Thread, [file, list, count, ..]: Args) -> Answer {
    let pieces = Pieces::read(list, count)?;
    if devices::holds_events(file) {
        return one_by_one(thread, file, &pieces.all[..count as usize], devices::write);
    }
    ask!(thread, n::WRITEV, file, &pieces.all, count)
}

pub fn read_at(thread: &'static Thread, [file, list, count, low, high, _]: Args) -> Answer {
    let pieces = Pieces::read(list, count)?;
    ask!(thread, n::PREADV, file, &pieces.all, count, wide(low, high))
}

pub fn write_at(thread: &'static Thread, [file, list, count, low, high, _]: Args) -> Answer {
    let pieces = Pieces::read(list, count)?;
    ask!(thread, n::PWRITEV, file, &pieces.all, count, wide(low, high))
}

pub fn read_at_with(thread: &'static Thread, [file, list, count, low, high, flags]: Args) -> Answer {
    let pieces = Pieces::read(list, count)?;
    ask!(thread, n::PREADV2, file, &pieces.all, count, wide(low, high), 0u32, flags)
}

pub fn write_at_with(thread: &'static Thread, [file, list, count, low, high, flags]: Args) -> Answer {
    let pieces = Pieces::read(list, count)?;
    ask!(thread, n::PWRITEV2, file, &pieces.all, count, wide(low, high), 0u32, flags)
}

/// `vmsplice`: into a pipe.
pub fn splice_memory(thread: &'static Thread, [file, list, count, flags, ..]: Args) -> Answer {
    let pieces = Pieces::read(list, count)?;
    ask!(thread, n::VMSPLICE, file, &pieces.all, count, flags)
}

/// The pieces on both sides. The other program's are 32-bit too, or the caller could not name them, and
/// they are not looked at when there is no room on this one.
fn both(list: u32, count: u32, others: u32, other_count: u32) -> Result<(Pieces, Pieces, u32), Errno> {
    let pieces = Pieces::read(list, count)?;
    if pieces.all.iter().all(|piece| piece.length == 0) {
        return Ok((pieces, Pieces::read(0, 0)?, 0));
    }
    Ok((pieces, Pieces::read(others, other_count)?, other_count))
}

pub fn read_other(
    thread: &'static Thread,
    [process, list, count, others, other_count, flags]: Args,
) -> Answer {
    let (pieces, other, other_count) = both(list, count, others, other_count)?;
    ask!(thread, n::PROCESS_VM_READV, process, &pieces.all, count, &other.all, other_count, flags)
}

pub fn write_other(
    thread: &'static Thread,
    [process, list, count, others, other_count, flags]: Args,
) -> Answer {
    let (pieces, other, other_count) = both(list, count, others, other_count)?;
    ask!(thread, n::PROCESS_VM_WRITEV, process, &pieces.all, count, &other.all, other_count, flags)
}

pub fn advise(thread: &'static Thread, [process, list, count, advice, flags, _]: Args) -> Answer {
    let pieces = Pieces::read(list, count)?;
    ask!(thread, n::PROCESS_MADVISE, process, &pieces.all, count, advice, flags)
}
