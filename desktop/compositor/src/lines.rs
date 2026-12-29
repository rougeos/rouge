//! The log's lines, on stderr. The desktop never waits for whoever reads them, the system's journal: a line that
//! there is no room for is left out, and the next one that there is room for comes after one that says how many were.

use std::{
    io::{self, Write},
    os::fd::{AsRawFd, BorrowedFd},
    sync::atomic::{AtomicU64, Ordering},
};

/// What a pipe with room takes at once; a socket takes more (pipe(7), "PIPE_BUF").
const AT_ONCE: usize = 4096;

static LEFT_OUT: AtomicU64 = AtomicU64::new(0);

/// Where `tracing` writes: it hands over one line at a time.
pub struct Lines;

impl Write for Lines {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        // (Locked over all of it: the room that is seen is this line's.)
        let mut err = io::stderr().lock();
        let fd = err.as_raw_fd();
        // SAFETY: stderr is open while its lock is held.
        put(&mut err, unsafe { BorrowedFd::borrow_raw(fd) }, line, &LEFT_OUT);
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn put(to: &mut impl Write, fd: BorrowedFd, line: &[u8], left_out: &AtomicU64) {
    let mut goes = |text: &[u8]| {
        text.chunks(AT_ONCE).all(|part| {
            let is_room = has_room(fd);
            if is_room {
                let _ = to.write_all(part);
            }
            is_room
        })
    };
    let missing = left_out.load(Ordering::Relaxed);
    if missing > 0 && goes(format!("{missing} lines of the log were left out: there was no room for them\n").as_bytes()) {
        left_out.store(0, Ordering::Relaxed);
    }
    if left_out.load(Ordering::Relaxed) > 0 || !goes(line) {
        left_out.fetch_add(1, Ordering::Relaxed);
    }
}

/// Whether a write goes through at once. (So does one to an end that nobody has any more: an error.)
fn has_room(fd: BorrowedFd) -> bool {
    let mut asked = libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLOUT, revents: 0 };
    // SAFETY: one entry, which lives through the call.
    unsafe { libc::poll(&mut asked, 1, 0) != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Read, os::fd::AsFd};

    #[test]
    fn a_line_with_no_room_is_left_out_and_said() {
        let (mut reads, mut writes) = io::pipe().unwrap();
        let fd = writes.as_fd().try_clone_to_owned().unwrap();
        let left_out = AtomicU64::new(0);
        let line = [b"x".repeat(999), b"\n".to_vec()].concat();
        // Far more than a pipe holds: it comes back, and all that went in are whole.
        for _ in 0..5000 {
            put(&mut writes, fd.as_fd(), &line, &left_out);
        }
        let missing = left_out.load(Ordering::Relaxed);
        assert!((1..5000).contains(&missing), "{missing}");
        let mut got = vec![0; (5000 - missing as usize) * line.len()];
        reads.read_exact(&mut got).unwrap();
        assert!(got.chunks(line.len()).all(|l| l == line));
        put(&mut writes, fd.as_fd(), b"the next\n", &left_out);
        drop((writes, fd));
        let mut rest = String::new();
        reads.read_to_string(&mut rest).unwrap();
        assert_eq!(rest, format!("{missing} lines of the log were left out: there was no room for them\nthe next\n"));
        assert_eq!(left_out.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn nobody_at_the_other_end_is_no_wait() {
        let (reads, mut writes) = io::pipe().unwrap();
        drop(reads);
        let fd = writes.as_fd().try_clone_to_owned().unwrap();
        put(&mut writes, fd.as_fd(), b"a line\n", &AtomicU64::new(0));
    }
}
