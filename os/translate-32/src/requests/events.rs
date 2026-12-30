//! Waiting: for files, for other threads.
use crate::ask;
use crate::border::guest;
use crate::border::kernel::Arg;
use crate::border::plain::U64;
use crate::border::scratch::Scratch;
use crate::border::thread::Thread;
use crate::errno::{Answer, Errno, ASK_AGAIN, EFAULT, EINVAL};
use crate::layouts::time::{Timespec64, Timeval64};
use crate::numbers as n;
use crate::process::read_start;
use crate::requests::time::{read_timeval, short_timeval, Form};
use crate::requests::Args;
use crate::signals::wait_with;

// --- A wait's own set of signals -----------------------------------------------------------------------

/// Runs `wait` with the program's set of signals for the time of the wait: its address and size for the
/// kernel. A set that cannot be read or has another size goes to the kernel as it is, which says what is
/// wrong with it in its own order.
fn holding(
    thread: &Thread,
    set: u32,
    size: u32,
    may_repeat: bool,
    mut wait: impl FnMut(u64, u32) -> Answer,
) -> Answer {
    match guest::read_if::<U64>(set) {
        Ok(Some(held)) if size == 8 => {
            wait_with(thread, held.get(), may_repeat, |held| wait(Arg::from(Some(held)).address(), 8))
        }
        _ => wait(set as u64, size),
    }
}

pub fn suspend(thread: &'static Thread, [set, size, ..]: Args) -> Answer {
    holding(thread, set, size, true, |set, size| ask!(thread, n::RT_SIGSUSPEND, set, size))
}

/// The set is the third value; the first two mean nothing.
pub fn old_suspend(thread: &'static Thread, [_, _, set, ..]: Args) -> Answer {
    wait_with(thread, set as u64, true, |set| ask!(thread, n::RT_SIGSUSPEND, set, 8u32))
}

// --- Sets of files ----------------------------------------------------------------------------------------

/// The three sets of `select`. The kernel reads and writes them by 64 bits, a 32-bit program may have
/// room for 32 fewer: so they are copied.
struct Sets {
    small: [[u64; Sets::SMALL]; 3],
    large: Option<Scratch>,
    /// How many 64-bit numbers a set has.
    size: usize,
}

impl Sets {
    /// Enough for 1024 files, as many as the C library's sets have.
    const SMALL: usize = 16;

    /// The sets of the first `count` files, and how many files they are: no more than the table of them
    /// holds, as the kernel has it, for the program's sets may end there.
    fn of_files(count: u32, places: [u32; 3]) -> Result<(Sets, u32), Errno> {
        /// As many as the C library's sets have, and as few as any table holds.
        const USUAL: u32 = 1024;
        const FEWEST: u32 = 64;
        if (count as i32) < 0 {
            return Err(EINVAL);
        }
        let within = |count: u32| table_size().map_or(count, |size| count.min(size));
        let mut count = if count > USUAL { within(count) } else { count };
        let sets = match Sets::read(count, places) {
            Err(EFAULT) if count > FEWEST && within(count) < count => {
                count = within(count);
                Sets::read(count, places)
            }
            other => other,
        };
        Ok((sets?, count))
    }

    fn read(count: u32, places: [u32; 3]) -> Result<Sets, Errno> {
        let size = (count as usize).div_ceil(64);
        let large = if size > Sets::SMALL { Some(Scratch::new(3 * size)?) } else { None };
        let mut sets = Sets { small: [[0; Sets::SMALL]; 3], large, size };
        let words = (count as usize).div_ceil(32);
        for (i, place) in places.into_iter().enumerate().filter(|(_, place)| *place != 0) {
            let set = sets.set(i);
            for word in 0..words {
                set[word / 2] |= (guest::read_at::<u32>(place, word)? as u64) << (word % 2 * 32);
            }
        }
        Ok(sets)
    }

    fn set(&mut self, index: usize) -> &mut [u64] {
        match &mut self.large {
            Some(large) => &mut large.numbers()[index * self.size..][..self.size],
            None => &mut self.small[index][..],
        }
    }

    fn write(&mut self, count: u32, places: [u32; 3]) -> Result<(), Errno> {
        for (i, place) in places.into_iter().enumerate().filter(|(_, place)| *place != 0) {
            let set = self.set(i);
            for word in 0..(count as usize).div_ceil(32) {
                guest::write_at(place, word, &((set[word / 2] >> (word % 2 * 32)) as u32))?;
            }
        }
        Ok(())
    }

    /// The first number of a set that the program gave, for the kernel to go on from.
    fn given(&mut self, index: usize, place: u32) -> Option<&mut u64> {
        if place == 0 {
            None
        } else {
            self.set(index).first_mut()
        }
    }
}

/// How many files the program's table of them holds now.
fn table_size() -> Option<u32> {
    let mut text = [0u8; 2048];
    let length = read_start(b"/proc/self/status\0", &mut text);
    let text = &text[..length];
    let name = b"\nFDSize:\t";
    let from = text.windows(name.len()).position(|it| it == name)? + name.len();
    let digits = text[from..].iter().take_while(|byte| byte.is_ascii_digit());
    Some(digits.fold(0, |number, &digit| number * 10 + (digit - b'0') as u32))
}

/// Runs `wait` with the number of files and the addresses of the three sets.
fn with_sets(count: u32, places: [u32; 3], wait: impl FnOnce(u32, [Arg; 3]) -> Answer) -> Answer {
    let (mut sets, count) = Sets::of_files(count, places)?;
    let mut addresses = [0, 1, 2].map(|_| Arg::from(0u32));
    for (i, place) in places.into_iter().enumerate() {
        addresses[i] = sets.given(i, place).into();
    }
    let ready = wait(count, addresses)?;
    sets.write(count, places)?;
    Ok(ready)
}

pub fn select(thread: &'static Thread, [count, read, write, special, limit, _]: Args) -> Answer {
    let mut left = read_timeval(limit)?;
    let answer = with_sets(count, [read, write, special], |count, [a, b, c]| {
        ask!(thread, n::SELECT, count, a, b, c, left.as_mut())
    });
    write_left(limit, left, answer)
}

/// How much of the time was left. It is told after an error too, but not when nothing was asked yet.
fn write_left(limit: u32, left: Option<Timeval64>, answer: Answer) -> Answer {
    if let (Some(left), true) = (left, answer != Err(ASK_AGAIN)) {
        // A program may keep its limit where it cannot be written; the kernel lets that pass.
        let _ = guest::write(limit, &short_timeval(&left));
    }
    answer
}

/// The oldest form has its five values in memory.
pub fn select_from_list(thread: &'static Thread, [list, ..]: Args) -> Answer {
    let [count, read, write, special, limit]: [u32; 5] = guest::read(list)?;
    select(thread, [count, read, write, special, limit, 0])
}

fn select_with_mask(thread: &Thread, args: Args, form: Form) -> Answer {
    let [count, read, write, special, limit, mask] = args;
    let mut left = form.read_if(limit)?;
    // The set of signals and its size come as a pair of their own.
    let [set, size] = guest::read_if::<[u32; 2]>(mask)?.unwrap_or([0, 0]);
    let answer = with_sets(count, [read, write, special], |count, [a, b, c]| {
        // The kernel writes the time that is left, so that it may be asked again.
        holding(thread, set, size, true, |set, size| {
            let pair = [set, size as u64];
            ask!(thread, n::PSELECT6, count, a, b, c, left.as_mut(), &pair)
        })
    });
    write_left_in(limit, left, form, answer)
}

fn write_left_in(limit: u32, left: Option<Timespec64>, form: Form, answer: Answer) -> Answer {
    if let (Some(left), true) = (left, answer != Err(ASK_AGAIN)) {
        let _ = form.write(limit, &left);
    }
    answer
}

pub fn short_select_with_mask(thread: &'static Thread, args: Args) -> Answer {
    select_with_mask(thread, args, Form::Short)
}

pub fn long_select_with_mask(thread: &'static Thread, args: Args) -> Answer {
    select_with_mask(thread, args, Form::Long)
}

fn poll_with_mask(thread: &Thread, [files, count, limit, mask, size, _]: Args, form: Form) -> Answer {
    let mut left = form.read_if(limit)?;
    let answer = holding(thread, mask, size, true, |set, size| {
        ask!(thread, n::PPOLL, files, count, left.as_mut(), set, size)
    });
    write_left_in(limit, left, form, answer)
}

pub fn short_poll_with_mask(thread: &'static Thread, args: Args) -> Answer {
    poll_with_mask(thread, args, Form::Short)
}

pub fn long_poll_with_mask(thread: &'static Thread, args: Args) -> Answer {
    poll_with_mask(thread, args, Form::Long)
}

pub fn wait_for_events(thread: &'static Thread, [file, events, most, limit, mask, size]: Args) -> Answer {
    let limit = Form::Long.read_if(limit)?;
    holding(thread, mask, size, limit.is_none(), |set, size| {
        ask!(thread, n::EPOLL_PWAIT2, file, events, most, limit.as_ref(), set, size)
    })
}

/// The same with its time in milliseconds, of which nothing says how much was left.
pub fn wait_for_events_shortly(
    thread: &'static Thread,
    [file, events, most, limit, mask, size]: Args,
) -> Answer {
    holding(thread, mask, size, limit as i32 == -1, |set, size| {
        ask!(thread, n::EPOLL_PWAIT, file, events, most, limit, set, size)
    })
}

// --- Words that threads wait at -----------------------------------------------------------------------------

/// What the fourth value of a `futex` means depends on the operation.
fn takes_limit(operation: u32) -> bool {
    /// Only one's own memory, and by which clock.
    const FLAGS: u32 = 128 | 256;
    const WAIT: u32 = 0;
    const LOCK: u32 = 6;
    const WAIT_FOR_BITS: u32 = 9;
    const WAIT_AND_MOVE: u32 = 11;
    const LOCK_BY_ANY_CLOCK: u32 = 13;
    matches!(operation & !FLAGS, WAIT | LOCK | WAIT_FOR_BITS | WAIT_AND_MOVE | LOCK_BY_ANY_CLOCK)
}

fn wait_at_word(thread: &Thread, [word, operation, value, fourth, other, last]: Args, form: Form) -> Answer {
    if takes_limit(operation) {
        let limit = form.read_if(fourth)?;
        ask!(thread, n::FUTEX, word, operation, value, limit.as_ref(), other, last)
    } else {
        ask!(thread, n::FUTEX, word, operation, value, fourth, other, last)
    }
}

pub fn short_wait_at_word(thread: &'static Thread, args: Args) -> Answer {
    wait_at_word(thread, args, Form::Short)
}

pub fn long_wait_at_word(thread: &'static Thread, args: Args) -> Answer {
    wait_at_word(thread, args, Form::Long)
}

pub fn wait_at_words(thread: &'static Thread, [words, count, flags, limit, clock, _]: Args) -> Answer {
    let limit = Form::Long.read_if(limit)?;
    ask!(thread, n::FUTEX_WAITV, words, count, flags, limit.as_ref(), clock)
}

pub fn wait_at_one_word(thread: &'static Thread, [word, value, bits, flags, limit, clock]: Args) -> Answer {
    let limit = Form::Long.read_if(limit)?;
    ask!(thread, n::FUTEX_WAIT, word, value, bits, flags, limit.as_ref(), clock)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::border::plain::Plain;

    #[test]
    fn only_waiting_takes_a_limit() {
        const PRIVATE: u32 = 128;
        const WAKE: u32 = 1;
        const MOVE: u32 = 4;
        assert!(takes_limit(0) && takes_limit(9 | PRIVATE) && takes_limit(6 | 256));
        assert!(!takes_limit(WAKE) && !takes_limit(MOVE | PRIVATE));
    }

    #[test]
    fn an_empty_plain_value_is_zero() {
        assert_eq!(Timespec64::zero().seconds, 0);
    }
}
