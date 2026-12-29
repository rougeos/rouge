//! Whether the other end of a connection is closed. One that only said it will
//! send no more is still there.

use std::os::fd::{AsFd, AsRawFd};
use std::time::Duration;

/// Now; it does not wait.
pub fn has_left(s: &impl AsFd) -> bool {
    has_left_within(s, Duration::ZERO)
}

/// Waits for that at most `time`.
pub fn has_left_within(s: &impl AsFd, time: Duration) -> bool {
    let mut p = libc::pollfd { fd: s.as_fd().as_raw_fd(), events: 0, revents: 0 };
    // SAFETY: one pollfd, for a descriptor that is open.
    let n = unsafe { libc::poll(&mut p, 1, time.as_millis() as libc::c_int) };
    if n < 0 {
        std::thread::sleep(time); // a signal: not a reason to turn in circles
    }
    n > 0 && p.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
}
