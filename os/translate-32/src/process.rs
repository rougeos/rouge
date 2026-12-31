//! What is true of the whole program: its file, the clock, and which threads hold locks that must not
//! stay locked when they end.
#![forbid(unsafe_code)]
use core::ffi::CStr;

use crate::border::crossing;
use crate::border::guest;
use crate::border::kernel::Clock;
use crate::border::lock::{Lock, SetAtStart};
use crate::border::thread::Thread;
use crate::errno::Errno;
use crate::journal::decimal;
use crate::layouts::processes::LockList32;
use crate::numbers as n;
use crate::own;

pub struct Program {
    /// Its file, as the kernel would name it, with a zero at the end.
    pub path: [u8; 4096],
    pub clock: Option<Clock>,
}

pub static PROGRAM: SetAtStart<Program> = SetAtStart::new(Program { path: [0; 4096], clock: None });

/// The program's file; empty when it could not be found out.
pub fn path() -> &'static CStr {
    CStr::from_bytes_until_nul(&PROGRAM.get().path).unwrap_or_default()
}

/// The last part of it.
pub fn name() -> &'static [u8] {
    path().to_bytes().rsplit(|&byte| byte == b'/').next().unwrap_or_default()
}

/// The folder that a request means which names none.
pub const HERE: u32 = -100i32 as u32;

/// The whole name of an open file or folder, as the kernel gives it; empty when it gives none.
pub fn path_of_open(file: u32, into: &mut [u8]) -> &[u8] {
    const FOLDER: &[u8] = b"/proc/self/fd/";
    let mut link = [0u8; 32];
    if file == HERE {
        link[..14].copy_from_slice(b"/proc/self/cwd");
    } else {
        let mut digits = [0; 10];
        let number = decimal(file, &mut digits);
        link[..FOLDER.len()].copy_from_slice(FOLDER);
        link[FOLDER.len()..][..number.len()].copy_from_slice(number);
    }
    let room = into.len();
    let length = own!(n::READLINK, &link, &mut *into, room).map_or(0, |length| length as usize);
    &into[..length]
}

pub fn process_id() -> u32 {
    own!(n::GETPID).map_or(0, |id| id as u32)
}

pub fn thread_id() -> u32 {
    own!(n::GETTID).map_or(0, |id| id as u32)
}

/// The start of one of the kernel's own files; the name ends with a zero. How many bytes were read.
pub fn read_start(name: &[u8], into: &mut [u8]) -> usize {
    const CLOSE_ON_EXEC: u32 = 0x80000;
    let Ok(file) = own!(n::OPEN, name, CLOSE_ON_EXEC, 0u32) else {
        return 0;
    };
    let room = into.len();
    let length = own!(n::READ, file as u32, &mut *into, room).map_or(0, |length| length as usize);
    let _ = own!(n::CLOSE, file as u32);
    length
}

// --- Locks whose holder ends ---------------------------------------------------------------------------
//
// A thread may tell the kernel of a list of the locks it holds, so that a lock in memory shared with
// another program is let go when the thread ends. The kernel reads only a 64-bit process's form of that
// list, so it is walked here: when a thread ends, and when the program ends in a way that is seen here.
// After a kill nobody walks it: the README names that.

#[derive(Clone, Copy)]
struct Holder {
    process: u32,
    thread: u32,
    list: u32,
}

const NOBODY: Holder = Holder { process: 0, thread: 0, list: 0 };

struct Holders {
    all: [Holder; 1024],
    count: usize,
}

static HOLDERS: Lock<Holders> = Lock::new(Holders { all: [NOBODY; 1024], count: 0 });

/// `set_robust_list`. A thread that finds no room is only seen to when it ends by itself.
pub fn set_lock_list(thread: &Thread, list: u32) {
    let (process, id) = (process_id(), thread_id());
    thread.robust_list.set(list);
    let mut holders = HOLDERS.take();
    let count = holders.count;
    if let Some(i) = holders.all[..count].iter().position(|it| it.process == process && it.thread == id) {
        if list == 0 {
            forget(&mut holders, i);
        } else {
            holders.all[i].list = list;
        }
    } else if list != 0 && count < holders.all.len() {
        holders.all[count] = Holder { process, thread: id, list };
        holders.count += 1;
    }
}

/// Held while a copy of the program is made, so that the copy does not find it taken for ever.
pub fn hold_lock_lists() -> impl Drop {
    HOLDERS.take()
}

/// In a child that has a memory of its own: its threads are not the parent's.
pub fn forget_lock_lists(thread: &Thread) {
    thread.robust_list.set(0);
    HOLDERS.take().count = 0;
}

/// This thread ends.
pub fn let_go_of_locks(thread: &Thread) {
    let list = thread.robust_list.replace(0);
    if list == 0 {
        return;
    }
    let (process, id) = (process_id(), thread_id());
    let _ = walk(list, id);
    let mut holders = HOLDERS.take();
    let count = holders.count;
    if let Some(i) = holders.all[..count].iter().position(|it| it.process == process && it.thread == id) {
        forget(&mut holders, i);
    }
}

/// Its place goes to the last one.
fn forget(holders: &mut Holders, i: usize) {
    holders.all[i] = holders.all[holders.count - 1];
    holders.count -= 1;
}

/// The whole program ends.
pub fn let_go_of_all_locks() {
    let process = process_id();
    let holders = HOLDERS.take();
    for holder in holders.all[..holders.count].iter().filter(|it| it.process == process) {
        let _ = walk(holder.list, holder.thread);
    }
}

/// Walks one list as the kernel does.
fn walk(list: u32, holder: u32) -> Result<(), Errno> {
    const MOST: usize = 2048;
    /// In an address of the list: the lock is one that passes its holder's urgency on.
    const PASSES_URGENCY: u32 = 1;
    let head: LockList32 = guest::read(list)?;
    let lock_of = |entry: u32| (entry & !PASSES_URGENCY).wrapping_add_signed(head.word_offset);
    let mut entry = head.first;
    for _ in 0..MOST {
        if entry & !PASSES_URGENCY == list {
            break;
        }
        // Read first: whoever gets the lock may take the entry away.
        let next = guest::read(entry & !PASSES_URGENCY)?;
        if entry & !PASSES_URGENCY != head.in_progress & !PASSES_URGENCY {
            let_go(lock_of(entry), holder, entry & PASSES_URGENCY != 0, false)?;
        }
        entry = next;
    }
    if head.in_progress != 0 {
        let_go(lock_of(head.in_progress), holder, head.in_progress & PASSES_URGENCY != 0, true)?;
    }
    Ok(())
}

fn let_go(word: u32, holder: u32, passes_urgency: bool, in_progress: bool) -> Result<(), Errno> {
    const HOLDER: u32 = 0x3fff_ffff;
    const HOLDER_ENDED: u32 = 0x4000_0000;
    const SOMEBODY_WAITS: u32 = 0x8000_0000;
    const WAKE: u32 = 1;
    let wake = || {
        let _ = own!(n::FUTEX, word, WAKE, 1u32);
    };
    if !word.is_multiple_of(4) {
        return Err(crate::errno::EFAULT);
    }
    let mut value: u32 = guest::read(word)?;
    loop {
        if in_progress && !passes_urgency && value & HOLDER == 0 {
            wake();
            return Ok(());
        }
        if value & HOLDER != holder {
            return Ok(());
        }
        let seen = crossing::exchange(word, value, value & SOMEBODY_WAITS | HOLDER_ENDED)?;
        if seen == value {
            if !passes_urgency && value & SOMEBODY_WAITS != 0 {
                wake();
            }
            return Ok(());
        }
        value = seen;
    }
}
