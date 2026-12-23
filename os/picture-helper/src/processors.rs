//! In the sandbox every machine has four processors.
//!
//! A library asks how many there are and starts as many threads. The system-call filter refuses the
//! question (confine.rs), so that no machine's own number counts, but a library that gets no answer
//! takes one or two, and a large AVIF then takes two and a half times as long. So this answers in the
//! C library's place: the crate is also built as a shared library, which is loaded into every program
//! in the sandbox before the C library (`ANSWERS`).

use libc::{c_int, cpu_set_t, pid_t, pthread_t};

/// As fast as 8 or 24 for a picture of 24 megapixels, to a tenth (os/docs/picture-helper.md).
const PROCESSORS: u32 = 4;

/// The shared library's file, beside the decoders.
pub const ANSWERS: &str = "processors.so";

unsafe fn answer(size: usize, set: *mut cpu_set_t) -> c_int {
    set.cast::<u8>().write_bytes(0, size);
    set.cast::<u8>().write((1 << PROCESSORS) - 1);
    0
}

/// # Safety
/// As the C library's.
#[no_mangle]
pub unsafe extern "C" fn sched_getaffinity(_: pid_t, size: usize, set: *mut cpu_set_t) -> c_int {
    answer(size, set)
}

/// # Safety
/// As the C library's.
#[no_mangle]
pub unsafe extern "C" fn pthread_getaffinity_np(_: pthread_t, size: usize, set: *mut cpu_set_t) -> c_int {
    answer(size, set)
}

#[no_mangle]
pub extern "C" fn get_nprocs() -> c_int {
    PROCESSORS as c_int
}
