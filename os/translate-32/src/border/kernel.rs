//! Requests to the kernel. Every one is made in the 64-bit form, by an instruction in this program's own
//! code: from anywhere else the kernel hands it back (`crossing::catch_requests`).
use core::arch::asm;

use super::crossing;
use super::plain::Plain;
use super::thread::Thread;
use crate::errno::{Answer, Errno};

/// One of a request's six arguments. An address is made from a value of ours, which the kernel then reads
/// or fills in, or it is the program's, and those are 32-bit numbers: a wrong one can harm the program, but
/// never reaches the translator. A 64-bit number is a place in a file, or a size.
#[derive(Clone, Copy)]
pub struct Arg(pub(in crate::border) u64);

macro_rules! numbers {
    ($($t:ty),*) => { $(
        impl From<$t> for Arg {
            fn from(value: $t) -> Arg {
                Arg(value as i64 as u64)
            }
        }
    )* };
}
// A signed number keeps its sign, an unsigned one has zeros above it: as the kernel does it for
// 32-bit programs.
numbers!(i32, u16, i64);

impl From<u32> for Arg {
    fn from(value: u32) -> Arg {
        Arg(value as u64)
    }
}

impl From<u64> for Arg {
    fn from(value: u64) -> Arg {
        Arg(value)
    }
}

impl From<usize> for Arg {
    fn from(value: usize) -> Arg {
        Arg(value as u64)
    }
}

impl<T: Plain> From<&T> for Arg {
    fn from(value: &T) -> Arg {
        Arg(value as *const T as u64)
    }
}

impl<T: Plain> From<&mut T> for Arg {
    fn from(value: &mut T) -> Arg {
        Arg(value as *mut T as u64)
    }
}

impl From<&[u8]> for Arg {
    fn from(value: &[u8]) -> Arg {
        Arg(value.as_ptr() as u64)
    }
}

impl From<&mut [u8]> for Arg {
    fn from(value: &mut [u8]) -> Arg {
        Arg(value.as_mut_ptr() as u64)
    }
}

impl From<&core::ffi::CStr> for Arg {
    fn from(value: &core::ffi::CStr) -> Arg {
        Arg(value.as_ptr() as u64)
    }
}

/// The address, or nothing.
impl<T: Plain> From<Option<&T>> for Arg {
    fn from(value: Option<&T>) -> Arg {
        value.map_or(Arg(0), Arg::from)
    }
}

impl<T: Plain> From<Option<&mut T>> for Arg {
    fn from(value: Option<&mut T>) -> Arg {
        value.map_or(Arg(0), Arg::from)
    }
}

impl Arg {
    /// The address of one of our values, to be put into a structure that the kernel reads.
    pub fn address(self) -> u64 {
        self.0
    }
}

fn six(args: &[Arg]) -> [u64; 6] {
    let mut all = [0; 6];
    for (to, from) in all.iter_mut().zip(args) {
        *to = from.0;
    }
    all
}

fn answer(value: i64) -> Answer {
    match value {
        -4095..=-1 => Err(Errno(-value as i32)),
        _ => Ok(value),
    }
}

/// A request of the translator's own, which no signal keeps from being made.
#[inline]
pub fn own(number: u16, args: &[Arg]) -> Answer {
    let [a, b, c, d, e, f] = six(args);
    let value: i64;
    // SAFETY: what an argument may point to is said at `Arg`.
    unsafe {
        asm!("syscall",
            inlateout("rax") number as u64 => value,
            in("rdi") a, in("rsi") b, in("rdx") c, in("r10") d, in("r8") e, in("r9") f,
            lateout("rcx") _, lateout("r11") _,
            options(nostack));
    }
    answer(value)
}

/// A request on the program's behalf: a signal can break it off, as it would the program's own. When a
/// signal comes before it is made the answer is `ASK_AGAIN`, so nothing may have been done yet for the
/// same request of the program.
#[inline]
pub fn for_program(thread: &Thread, number: u16, args: &[Arg]) -> Answer {
    let [a, b, c, d, e, f] = six(args);
    answer(crossing::ask(thread, &[number as u64, a, b, c, d, e, f]))
}

/// The 64-bit form of the clock's request, which reads the time without entering the kernel.
pub type Clock = unsafe extern "C" fn(i32, *mut crate::layouts::time::Timespec64) -> i32;

/// Calls it.
pub fn read_clock(clock: Clock, which: i32) -> Result<crate::layouts::time::Timespec64, Errno> {
    let mut time = Plain::zero();
    // SAFETY: the kernel's own function, found in its page (start.rs).
    match unsafe { clock(which, &mut time) } {
        0 => Ok(time),
        error => Err(Errno(-error)),
    }
}

/// `own` with each argument turned into an `Arg`.
#[macro_export]
macro_rules! own {
    ($number:expr $(, $arg:expr)* $(,)?) => {
        $crate::border::kernel::own($number, &[$($crate::border::kernel::Arg::from($arg)),*])
    };
}

/// `for_program` with each argument turned into an `Arg`.
#[macro_export]
macro_rules! ask {
    ($thread:expr, $number:expr $(, $arg:expr)* $(,)?) => {
        $crate::border::kernel::for_program($thread, $number, &[$($crate::border::kernel::Arg::from($arg)),*])
    };
}
