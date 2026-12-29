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
        // (Locked over all of it: no other line of ours comes between.)
        let err = io::stderr().lock();
        // SAFETY: stderr is open while its lock is held.
        put(unsafe { BorrowedFd::borrow_raw(err.as_raw_fd()) }, line, &LEFT_OUT);
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn put(to: BorrowedFd, line: &[u8], left_out: &AtomicU64) {
    let goes = |text: &[u8]| text.chunks(AT_ONCE).all(|part| goes_now(to, part));
    let missing = left_out.load(Ordering::Relaxed);
    if missing > 0 && goes(format!("{missing} lines of the log were left out: there was no room for them\n").as_bytes()) {
        left_out.store(0, Ordering::Relaxed);
    }
    if left_out.load(Ordering::Relaxed) > 0 || !goes(line) {
        left_out.fetch_add(1, Ordering::Relaxed);
    }
}

/// Whether all of it went, with no wait. The programs we start have the same stderr, and may take the room at any
/// moment. A socket, which the journal's is, is asked not to wait in the same call. A pipe or a file cannot be:
/// there the room is looked at first.
fn goes_now(to: BorrowedFd, mut part: &[u8]) -> bool {
    while !part.is_empty() {
        // SAFETY: the bytes live through the call.
        let mut went = unsafe { libc::send(to.as_raw_fd(), part.as_ptr().cast(), part.len(), libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL) };
        if went < 0 && io::Error::last_os_error().raw_os_error() == Some(libc::ENOTSOCK) && has_room(to) {
            // SAFETY: as above.
            went = unsafe { libc::write(to.as_raw_fd(), part.as_ptr().cast(), part.len()) };
        }
        match usize::try_from(went) {
            Ok(went) if went > 0 => part = &part[went.min(part.len())..],
            _ => return false,
        }
    }
    true
}

/// Whether a write to a pipe or a file goes through at once. (So does one to an end that nobody has any more: an
/// error.)
fn has_room(fd: BorrowedFd) -> bool {
    let mut asked = libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLOUT, revents: 0 };
    // SAFETY: one entry, which lives through the call.
    unsafe { libc::poll(&mut asked, 1, 0) == 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::Read,
        os::{fd::AsFd, unix::net::UnixStream},
        sync::mpsc,
        time::Duration,
    };

    /// Far more lines than there is room for, with nobody who reads: it comes back, and all that went in are whole.
    fn a_line_with_no_room_is_left_out(mut reads: impl Read, writes: impl AsFd + Send + 'static) {
        let line = [b"x".repeat(999), b"\n".to_vec()].concat();
        let (tell, told) = mpsc::channel();
        let ours = line.clone();
        std::thread::spawn(move || {
            let left_out = AtomicU64::new(0);
            for _ in 0..5000 {
                put(writes.as_fd(), &ours, &left_out);
            }
            tell.send((writes, left_out)).unwrap();
        });
        let (writes, left_out) = told.recv_timeout(Duration::from_secs(20)).expect("it does not wait");
        let missing = left_out.load(Ordering::Relaxed);
        assert!((1..5000).contains(&missing), "{missing}");
        let mut got = vec![0; (5000 - missing as usize) * line.len()];
        reads.read_exact(&mut got).unwrap();
        assert!(got.chunks(line.len()).all(|l| l == line));
        put(writes.as_fd(), b"the next\n", &left_out);
        drop(writes);
        let mut rest = String::new();
        reads.read_to_string(&mut rest).unwrap();
        assert_eq!(rest, format!("{missing} lines of the log were left out: there was no room for them\nthe next\n"));
        assert_eq!(left_out.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn a_line_that_a_pipe_has_no_room_for_is_left_out_and_said() {
        let (reads, writes) = io::pipe().unwrap();
        a_line_with_no_room_is_left_out(reads, writes);
    }

    #[test]
    fn a_line_that_a_socket_has_no_room_for_is_left_out_and_said() {
        let (reads, writes) = UnixStream::pair().unwrap();
        a_line_with_no_room_is_left_out(reads, writes);
    }

    #[test]
    fn nobody_at_the_other_end_is_no_wait_and_the_line_is_missing() {
        let (reads, pipe) = io::pipe().unwrap();
        let (other, socket) = UnixStream::pair().unwrap();
        drop((reads, other));
        for to in [pipe.as_fd(), socket.as_fd()] {
            let left_out = AtomicU64::new(0);
            put(to, b"a line\n", &left_out);
            assert_eq!(left_out.load(Ordering::Relaxed), 1);
        }
    }

    #[test]
    fn a_file_takes_every_line() {
        let path = std::env::temp_dir().join(format!("rouge-compositor-lines-{}", std::process::id()));
        let (file, left_out) = (std::fs::File::create(&path).unwrap(), AtomicU64::new(0));
        let long = "y".repeat(3 * AT_ONCE + 5);
        put(file.as_fd(), long.as_bytes(), &left_out);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(text == long && left_out.load(Ordering::Relaxed) == 0);
    }
}
