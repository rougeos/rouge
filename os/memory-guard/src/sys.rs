//! The few system calls the service makes of its own.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::time::Duration;

/// Keep all of the service's memory resident: when it pauses there is none
/// to read its own pages back with. Called once its libraries are loaded.
pub fn lock_memory() {
    // SAFETY: no pointers.
    if unsafe { libc::mlockall(libc::MCL_CURRENT | libc::MCL_FUTURE) } != 0 {
        rouge_peer::log!("the service's memory could not be locked: {}", io::Error::last_os_error());
    }
}

/// The time since start-up, sleep left out.
pub fn now() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills the struct.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

/// A pressure trigger: the kernel marks the file when something waited for
/// memory 200 ms within 2 s (the window a trigger may have without a
/// capability). It only wakes the loop early.
pub fn pressure_trigger() -> io::Result<File> {
    let mut f = OpenOptions::new().read(true).write(true).open("/proc/pressure/memory")?;
    f.write_all(b"some 200000 2000000\0")?;
    Ok(f)
}

/// What another thread wakes the loop with.
pub fn event() -> io::Result<OwnedFd> {
    // SAFETY: no pointers.
    let fd = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

pub fn wake(event: &OwnedFd) {
    let one: u64 = 1;
    // SAFETY: eight bytes of ours. It can only fail when the count is full,
    // and then the loop is woken already.
    unsafe { libc::write(event.as_raw_fd(), (&one as *const u64).cast(), 8) };
}

pub fn woken(event: &OwnedFd) {
    let mut count: u64 = 0;
    // SAFETY: eight bytes of ours; it does not block.
    unsafe { libc::read(event.as_raw_fd(), (&mut count as *mut u64).cast(), 8) };
}

pub fn pollfd(fd: &impl AsRawFd, events: i16) -> libc::pollfd {
    libc::pollfd { fd: fd.as_raw_fd() as RawFd, events, revents: 0 }
}

/// Wait for any of them, at most `time`.
pub fn poll(fds: &mut [libc::pollfd], time: Duration) {
    let ms = time.as_micros().div_ceil(1000).min(i32::MAX as u128) as i32;
    // SAFETY: the array and its length.
    if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, ms) } < 0 {
        for f in fds {
            f.revents = 0;
        }
        // A signal; wait a little so that nothing can spin.
        std::thread::sleep(Duration::from_millis(10));
    }
}
