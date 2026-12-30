//! Threads and other programs: starting them, waiting for them, ending.
use crate::address_space::SPACE;
use crate::border::crossing::{self, PARENT_WAITS};
use crate::border::guest;
use crate::border::kernel::Arg;
use crate::border::plain::Plain;
use crate::border::scratch::Scratch;
use crate::border::start::arm;
use crate::border::thread::{Thread, WaitingSignal};
use crate::errno::{Answer, Errno, ASK_AGAIN, E2BIG, EINVAL, ENOENT, ENOSYS, EPERM};
use crate::journal;
use crate::layouts::processes::{Computer32, Computer64, Limit32, Limit64, LockList32, Segment32};
use crate::layouts::signals::SignalInfo64;
use crate::layouts::time::{Usage32, Usage64};
use crate::numbers as n;
use crate::process::{self, read_start};
use crate::requests::files::{Path, NO_LINK_BELOW};
use crate::requests::Args;
use crate::segments::{Register, Segments, ANY};
use crate::signals::{self, info_for_program, ALL, OPEN};
use crate::{ask, own};

// --- Starting --------------------------------------------------------------------------------------------

const SHARES_MEMORY: u32 = 0x100;
const SHARES_HANDLERS: u32 = 0x800;
const SETS_SEGMENT: u32 = 0x8_0000;
const CHILD_ENDS: u32 = 17;

pub fn fork(thread: &'static Thread, _: Args) -> Answer {
    start(thread, CHILD_ENDS, 0, 0, signals::segments(thread), 0)
}

pub fn fork_and_wait(thread: &'static Thread, _: Args) -> Answer {
    start(thread, SHARES_MEMORY | PARENT_WAITS | CHILD_ENDS, 0, 0, signals::segments(thread), 0)
}

pub fn clone(thread: &'static Thread, [flags, stack, parent_id, segment, child_id, _]: Args) -> Answer {
    let mut segments = signals::segments(thread);
    if flags & SETS_SEGMENT != 0 {
        // The C library reads %gs, where its thread's own data are, and the child's shall be.
        segments.give(&guest::read(segment)?, Register::Gs)?;
    }
    start(thread, flags & !SETS_SEGMENT, stack, parent_id, segments, child_id)
}

const SET_MASK: u32 = 2;

fn set_mask(mask: u64) {
    let _ = own!(n::RT_SIGPROCMASK, SET_MASK, &mask, 0u32, 8u32);
}

fn start(
    thread: &'static Thread,
    flags: u32,
    stack: u32,
    parent_id: u32,
    segments: Segments,
    child_id: u32,
) -> Answer {
    // From here on no signal may come in between. One that waits already goes first.
    let mut before = 0u64;
    ask!(thread, n::RT_SIGPROCMASK, SET_MASK, &ALL, &mut before, 8u32)?;
    let answer = if flags & SHARES_MEMORY == 0 {
        copy(thread, flags, stack, parent_id, segments, child_id)
    } else {
        share(thread, flags, stack, parent_id, segments, child_id, before)
    };
    set_mask(before);
    answer
}

/// A child with a copy of the memory goes on from the same place on the same stacks.
fn copy(
    thread: &'static Thread,
    flags: u32,
    stack: u32,
    parent_id: u32,
    segments: Segments,
    child_id: u32,
) -> Answer {
    let child = {
        // Nobody else may hold one of these: in the child it would stay taken for ever.
        let _space = SPACE.take();
        let _changes = thread.actions.get().hold_changes();
        let _lists = process::hold_lock_lists();
        own!(n::CLONE, flags, 0u32, parent_id, child_id)?
    };
    if child == 0 {
        arm(thread);
        process::forget_lock_lists(thread);
        signals::forget_kept(thread);
        if stack != 0 {
            thread.registers.esp.set(stack);
        }
        thread.segments.set(segments);
        signals::load_registers(thread);
    }
    Ok(child)
}

/// A thread, or a child that uses the parent's memory until it becomes another program.
fn share(
    thread: &'static Thread,
    flags: u32,
    stack: u32,
    parent_id: u32,
    segments: Segments,
    child_id: u32,
    mask: u64,
) -> Answer {
    let actions = thread.actions.get();
    let child = Thread::new(actions)?;
    if flags & SHARES_HANDLERS == 0 {
        child.use_own_actions().copy_from(actions);
    }
    child.registers.copy_from(&thread.registers);
    child.registers.eax.set(0);
    if stack != 0 {
        child.registers.esp.set(stack);
    }
    child.go_back_whole.set(thread.go_back_whole.get());
    child.vectors.set(thread.vectors.get());
    child.segments.set(segments);
    child.believed_held.set(thread.believed_held.get());
    child.waiting_signal.set(WaitingSignal { mask, ..thread.waiting_signal.get() });
    if flags & PARENT_WAITS != 0 {
        child.alternate_stack.set(thread.alternate_stack.get());
        child.parent_frees.set(true);
    }
    let id = crossing::clone(flags, child, parent_id, child_id);
    if id < 0 {
        Err(Errno(-id as i32))
    } else {
        Ok(id)
    }
}

// --- Ending -------------------------------------------------------------------------------------------------

pub fn end_thread(thread: &'static Thread, [code, ..]: Args) -> Answer {
    // The stacks go away: no signal may come any more. One that waits already goes first.
    ask!(thread, n::RT_SIGPROCMASK, SET_MASK, &(ALL & !OPEN), 0u32, 8u32)?;
    // The list of locks may lead to memory that is gone. The kernel passes over that, so the three
    // that tell of it stay open here, and one that is sent meanwhile is kept and no handler run.
    thread.believed_held.set(OPEN);
    process::let_go_of_locks(thread);
    let _ = own!(n::RT_SIGPROCMASK, SET_MASK, &ALL, 0u32, 8u32);
    if thread.parent_frees.get() {
        own!(n::EXIT, code)
    } else {
        crossing::end_thread(thread, code)
    }
}

pub fn end(_: &'static Thread, [code, ..]: Args) -> Answer {
    process::let_go_of_all_locks();
    own!(n::EXIT_GROUP, code)
}

// --- Becoming another program ----------------------------------------------------------------------------------

/// The addresses of a list of texts, up to the 0 at its end, as 64-bit ones.
fn read_addresses(list: u32, into: &mut [u64]) -> Result<usize, Errno> {
    for (i, to) in into.iter_mut().enumerate() {
        let address: u32 = if list == 0 { 0 } else { guest::read_at(list, i)? };
        *to = address as u64;
        if address == 0 {
            return Ok(i + 1);
        }
    }
    Err(E2BIG)
}

/// On a thread's stack: enough for nearly all.
const FEW: usize = 4096;
/// The kernel's own limit is by bytes: at most 6 MiB, of which each text takes 8 and one of its own.
const MOST: usize = 1 << 20;

/// Reads both lists into one piece of memory, and answers where each begins.
fn read_lists(arguments: u32, environment: u32, into: &mut [u64]) -> Result<[Arg; 2], Errno> {
    let count = read_addresses(arguments, into)?;
    let (arguments, rest) = into.split_at_mut(count);
    read_addresses(environment, rest)?;
    Ok([arguments.first().into(), rest.first().into()])
}

fn with_lists(
    thread: &'static Thread,
    arguments: u32,
    environment: u32,
    become_it: impl Fn([Arg; 2]) -> Answer,
) -> Answer {
    let mut few = [0u64; FEW];
    match read_lists(arguments, environment, &mut few) {
        Ok(lists) => return become_it(lists),
        Err(E2BIG) => {}
        Err(error) => return Err(error),
    }
    let mut many = Scratch::new(MOST)?;
    let lists = read_lists(arguments, environment, many.numbers())?;
    // A child that uses its parent's memory does not come back when it becomes another program: then the
    // parent gives this back.
    thread.left_behind.set(Some(many));
    let answer = become_it(lists);
    drop(thread.left_behind.take());
    answer
}

/// The kernel starts the translator again when the new program is a 32-bit one.
pub fn become_program(thread: &'static Thread, [path, arguments, environment, ..]: Args) -> Answer {
    with_lists(thread, arguments, environment, |[arguments, environment]| {
        signals::while_becoming_another(thread, || {
            ask!(thread, n::EXECVE, Path::of(path), arguments, environment)
        })
    })
}

/// The file may be named by its folder, or be an open file itself.
pub fn become_program_in(
    thread: &'static Thread,
    [folder, path, arguments, environment, flags, _]: Args,
) -> Answer {
    const PATH_MAY_BE_EMPTY: u32 = 0x1000;
    let ask = |folder: u32, lists: [Arg; 2]| {
        let path = Path::or_link(folder, path, flags & NO_LINK_BELOW == 0);
        ask!(thread, n::EXECVEAT, folder, path, lists[0], lists[1], flags)
    };
    let ask = |folder, lists| signals::while_becoming_another(thread, || ask(folder, lists));
    with_lists(thread, arguments, environment, |lists| {
        let answer = ask(folder, lists);
        let is_open_file = flags & PATH_MAY_BE_EMPTY != 0 && guest::read::<u8>(path) == Ok(0);
        if answer != Err(ENOENT) || !is_open_file || !is_32_bit(folder) {
            return answer;
        }
        // The kernel names the open file to the translator, which it cannot do when the file closes at
        // this very moment. So it is given one that stays open; the new program finds it among its files.
        let stays_open = own!(n::DUP, folder)? as u32;
        let answer = ask(stays_open, lists);
        let _ = own!(n::CLOSE, stays_open);
        answer
    })
}

fn is_32_bit(file: u32) -> bool {
    let mut start = [0u8; 5];
    own!(n::PREAD64, file, &mut start, 5u32, 0u32) == Ok(5) && start == *b"\x7fELF\x01"
}

// --- Waiting for them ---------------------------------------------------------------------------------------------

fn short_usage(usage: &Usage64) -> Usage32 {
    Usage32 {
        user_and_system: usage.user_and_system.map(|it| it as i32),
        counts: usage.counts.map(|it| it as i32),
    }
}

pub fn wait(thread: &'static Thread, [process, status, options, ..]: Args) -> Answer {
    ask!(thread, n::WAIT4, process, status, options, 0u32)
}

pub fn wait_with_usage(thread: &'static Thread, [process, status, options, usage, ..]: Args) -> Answer {
    let mut used = Usage64::zero();
    let child = ask!(thread, n::WAIT4, process, status, options, &mut used)?;
    if child > 0 {
        guest::write_if(usage, &short_usage(&used))?;
    }
    Ok(child)
}

pub fn wait_by_kind(thread: &'static Thread, [kind, id, info, options, usage, _]: Args) -> Answer {
    let mut found = SignalInfo64::zero();
    let mut used = Usage64::zero();
    let answer = ask!(thread, n::WAITID, kind, id, &mut found, options, &mut used)?;
    if found.signal != 0 {
        guest::write_if(usage, &short_usage(&used))?;
    }
    guest::write_if(info, &info_for_program(&found))?;
    Ok(answer)
}

pub fn usage(_: &'static Thread, [whose, to, ..]: Args) -> Answer {
    let mut used = Usage64::zero();
    own!(n::GETRUSAGE, whose, &mut used)?;
    guest::write(to, &short_usage(&used)).map(|_| 0)
}

// --- Limits and the processor -----------------------------------------------------------------------------------------

/// "No limit" is the largest number in both sizes.
fn long_limit(limit: u32) -> u64 {
    if limit == u32::MAX {
        u64::MAX
    } else {
        limit as u64
    }
}

pub fn set_limit(thread: &'static Thread, [which, from, ..]: Args) -> Answer {
    let Limit32 { now, most } = guest::read(from)?;
    ask!(thread, n::SETRLIMIT, which, &Limit64 { now: long_limit(now), most: long_limit(most) })
}

fn limit_up_to(which: u32, to: u32, largest: u32) -> Answer {
    let mut limit = Limit64::zero();
    own!(n::GETRLIMIT, which, &mut limit)?;
    let short = |limit: u64| u32::try_from(limit).unwrap_or(u32::MAX).min(largest);
    guest::write(to, &Limit32 { now: short(limit.now), most: short(limit.most) }).map(|_| 0)
}

/// The first form of it knows nothing above 2 GB.
pub fn old_limit(_: &'static Thread, [which, to, ..]: Args) -> Answer {
    limit_up_to(which, to, i32::MAX as u32)
}

pub fn limit(_: &'static Thread, [which, to, ..]: Args) -> Answer {
    limit_up_to(which, to, u32::MAX)
}

/// Of 64 bits each: as many as the kernel can be built for.
const MOST_PROCESSORS: usize = 8192 / 64;

/// The set of a thread, and how many bytes of it this computer's kernel has.
fn set_of(thread: u32, room: usize) -> Result<([u64; MOST_PROCESSORS], usize), Errno> {
    let mut set = [0u64; MOST_PROCESSORS];
    let count = own!(n::SCHED_GETAFFINITY, thread, room.min(size_of_val(&set)), &mut set)?;
    Ok((set, count as usize))
}

/// How many processors the computer could have: one more than the highest number of one.
fn possible_processors() -> usize {
    const LIST: &[u8] = b"/sys/devices/system/cpu/possible\0";
    let mut text = [0u8; 64];
    let length = read_start(LIST, &mut text);
    // As "0-63": the last number.
    let digits = text[..length].trim_ascii_end().rsplit(|byte| !byte.is_ascii_digit()).next();
    let last =
        digits.unwrap_or_default().iter().fold(0, |number, &digit| number * 10 + (digit - b'0') as usize);
    last + 1
}

pub fn processors(_: &'static Thread, [thread, size, to, ..]: Args) -> Answer {
    // The kernel counts the bits in 32 bits.
    if size % 4 != 0 || size.wrapping_mul(8) == 0 {
        return Err(EINVAL);
    }
    // It writes whole 64-bit numbers, and the program may have room for an odd count of 32 bits. The room
    // must hold every processor that there could be, which for the rounded size the kernel does not judge.
    if size % 8 != 0 && (size as usize) * 8 < possible_processors() {
        return Err(EINVAL);
    }
    let (set, count) = set_of(thread, (size as usize).next_multiple_of(8))?;
    let words = (size as usize).min(count) / 4;
    for word in 0..words {
        guest::write_at(to, word, &((set[word / 2] >> (word % 2 * 32)) as u32))?;
    }
    Ok((words * 4) as i64)
}

pub fn set_processors(thread: &'static Thread, [id, size, from, ..]: Args) -> Answer {
    let mut set = [0u64; MOST_PROCESSORS];
    // It may give more than there are: the rest is not read.
    let (_, most) = set_of(0, size_of_val(&set))?;
    for word in 0..(size as usize).min(most).div_ceil(4) {
        set[word / 2] |= (guest::read_at::<u32>(from, word)? as u64) << (word % 2 * 32);
    }
    ask!(thread, n::SCHED_SETAFFINITY, id, size_of_val(&set), &set)
}

/// `nice`: raises or lowers the program's own urgency.
pub fn add_to_urgency(thread: &'static Thread, [change, ..]: Args) -> Answer {
    const PROCESS: u32 = 0;
    // The kernel tells it as 20 less the number, so that no answer passes for an error.
    let now = 20 - own!(n::GETPRIORITY, PROCESS, 0u32)?;
    let wish = (now + (change as i32).clamp(-40, 40) as i64).clamp(-20, 19);
    ask!(thread, n::SETPRIORITY, PROCESS, 0u32, wish)
        .map_err(|error| if error == ASK_AGAIN { error } else { EPERM })
}

pub fn computer(_: &'static Thread, [to, ..]: Args) -> Answer {
    let mut from = Computer64::zero();
    own!(n::SYSINFO, &mut from)?;
    // Counted in larger pieces when the numbers would not fit.
    let (mut unit, mut shift) = (from.unit, 0);
    let is_large = |number: u64| number >> 32 != 0;
    if is_large(from.memory[0]) || is_large(from.memory[4]) {
        while unit < 4096 {
            unit <<= 1;
            shift += 1;
        }
    }
    let told = Computer32 {
        uptime: from.uptime as i32,
        loads: from.loads.map(|it| it as u32),
        memory: from.memory.map(|it| (it >> shift) as u32),
        processes: from.processes,
        gap: 0,
        high_memory: from.high_memory.map(|it| (it >> shift) as u32),
        unit,
        unused: [0; 8],
    };
    guest::write(to, &told).map(|_| 0)
}

// --- A thread's segments -------------------------------------------------------------------------------------------------

pub fn set_segment(thread: &'static Thread, [place, ..]: Args) -> Answer {
    let mut segment: Segment32 = guest::read(place)?;
    let mut segments = signals::segments(thread);
    let is_any = segment.entry == ANY;
    if is_any {
        segment.entry = segments.free()?;
    }
    // Wine reads %fs and changes the segment it finds there.
    segments.give(&segment, Register::Fs)?;
    if is_any {
        guest::write(place, &segment.entry)?;
    }
    thread.segments.set(segments);
    signals::load_registers(thread);
    Ok(0)
}

pub fn segment(thread: &'static Thread, [place, ..]: Args) -> Answer {
    let entry = guest::read::<Segment32>(place)?.entry;
    guest::write(place, &signals::segments(thread).told(entry)?).map(|_| 0)
}

// --- Locks, and all else that `prctl` does ----------------------------------------------------------------------------------

pub fn set_lock_list(thread: &'static Thread, [list, size, ..]: Args) -> Answer {
    if size as usize != size_of::<LockList32>() {
        return Err(EINVAL);
    }
    process::set_lock_list(thread, list);
    Ok(0)
}

pub fn lock_list(thread: &'static Thread, [id, list, size, ..]: Args) -> Answer {
    if id != 0 && id != process::thread_id() {
        return Err(ENOSYS);
    }
    guest::write(size, &(size_of::<LockList32>() as u32))?;
    guest::write(list, &thread.robust_list.get()).map(|_| 0)
}

pub fn control(thread: &'static Thread, [what, a, b, c, d, _]: Args) -> Answer {
    const CHILD_WORD: u32 = 40;
    /// The kernel's numbers for what takes and gives the same in both forms. Not among them: a filter for
    /// requests (22), which would be asked about the 64-bit ones made here and not about the program's;
    /// and handing requests back (59), which is what this translator lives on.
    const SAME: [core::ops::RangeInclusive<u32>; 11] =
        [1..=4, 7..=8, 15..=16, 21..=21, 23..=30, 33..=34, 36..=39, 41..=42, 47..=47, 52..=53, 65..=66];
    /// A name for a piece of memory, and who may look into the program.
    const NAMES_MEMORY: u32 = 0x5356_4d41;
    const LETS_LOOK: u32 = 0x5961_6d61;
    if SAME.iter().any(|range| range.contains(&what)) || what == NAMES_MEMORY || what == LETS_LOOK {
        return ask!(thread, n::PRCTL, what, a, b, c, d);
    }
    if what == CHILD_WORD {
        let mut word = 0u64;
        own!(n::PRCTL, what, &mut word)?;
        return guest::write(a, &(word as u32)).map(|_| 0);
    }
    journal::refused_request(172, "prctl");
    Err(EINVAL)
}
