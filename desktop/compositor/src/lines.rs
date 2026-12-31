//! The log's lines, on stderr. The desktop never waits for whoever reads them, the system's journal: a line that
//! there is no room for is left out, and the next one that there is room for comes after one that says how many were.

use std::{
    io::{self, Write},
    os::fd::{AsRawFd, BorrowedFd},
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
};

/// What a pipe with room takes at once; a socket takes more (pipe(7), "PIPE_BUF").
const AT_ONCE: usize = 4096;

static LEFT_OUT: LeftOut = LeftOut { lines: AtomicU64::new(0), is_cut: AtomicBool::new(false) };

/// What is still to be said of the lines that did not go.
#[derive(Default)]
struct LeftOut {
    lines: AtomicU64,
    /// The last one went in part: what follows begins on a line of its own.
    is_cut: AtomicBool,
}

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

fn put(to: BorrowedFd, line: &[u8], left_out: &LeftOut) {
    let goes = |text: &[u8]| {
        let went = goes_now(to, text);
        if went > 0 {
            left_out.is_cut.store(went < text.len(), Relaxed);
        }
        went == text.len()
    };
    let missing = left_out.lines.load(Relaxed);
    let end = if left_out.is_cut.load(Relaxed) { "\n" } else { "" };
    if missing > 0 && goes(format!("{end}{missing} lines of the log were left out: there was no room for them\n").as_bytes()) {
        left_out.lines.store(0, Relaxed);
    }
    if left_out.lines.load(Relaxed) > 0 || !goes(line) {
        left_out.lines.fetch_add(1, Relaxed);
    }
}

/// How much of it went, with no wait. The programs we start have the same stderr, and may take the room at any
/// moment. A socket, which the journal's is, is asked not to wait in the same call. A pipe or a file cannot be:
/// there the room is looked at first.
fn goes_now(to: BorrowedFd, text: &[u8]) -> usize {
    let mut gone = 0;
    while gone < text.len() {
        let part = &text[gone..text.len().min(gone + AT_ONCE)];
        // SAFETY: the bytes live through the call.
        let mut went = unsafe { libc::send(to.as_raw_fd(), part.as_ptr().cast(), part.len(), libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL) };
        if went < 0 && io::Error::last_os_error().raw_os_error() == Some(libc::ENOTSOCK) && has_room(to) {
            // SAFETY: as above.
            went = unsafe { libc::write(to.as_raw_fd(), part.as_ptr().cast(), part.len()) };
        }
        match usize::try_from(went) {
            Ok(went) if went > 0 => gone += went.min(part.len()),
            _ => break,
        }
    }
    gone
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
            let left_out = LeftOut::default();
            for _ in 0..5000 {
                put(writes.as_fd(), &ours, &left_out);
            }
            tell.send((writes, left_out)).unwrap();
        });
        let (writes, left_out) = told.recv_timeout(Duration::from_secs(20)).expect("it does not wait");
        let missing = left_out.lines.load(Relaxed);
        assert!((1..5000).contains(&missing), "{missing}");
        let mut got = vec![0; (5000 - missing as usize) * line.len()];
        reads.read_exact(&mut got).unwrap();
        assert!(got.chunks(line.len()).all(|l| l == line));
        put(writes.as_fd(), b"the next\n", &left_out);
        drop(writes);
        let mut rest = String::new();
        reads.read_to_string(&mut rest).unwrap();
        assert_eq!(rest, format!("{missing} lines of the log were left out: there was no room for them\nthe next\n"));
        assert_eq!(left_out.lines.load(Relaxed), 0);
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
            let left_out = LeftOut::default();
            put(to, b"a line\n", &left_out);
            assert_eq!(left_out.lines.load(Relaxed), 1);
        }
    }

    #[test]
    fn what_follows_a_line_that_was_cut_is_on_a_line_of_its_own() {
        let (mut reads, writes) = io::pipe().unwrap();
        let left_out = LeftOut::default();
        // Three parts each: at one of them the room ends after the first or the second.
        let long = [b"x".repeat(3 * AT_ONCE - 1), b"\n".to_vec()].concat();
        while left_out.lines.load(Relaxed) == 0 {
            put(writes.as_fd(), &long, &left_out);
        }
        assert!(left_out.is_cut.load(Relaxed));
        let mut taken = vec![0; 4 * long.len()];
        reads.read_exact(&mut taken).unwrap();
        put(writes.as_fd(), b"the next\n", &left_out);
        drop(writes);
        let mut rest = String::new();
        reads.read_to_string(&mut rest).unwrap();
        let rest: Vec<&str> = rest.lines().collect();
        assert_eq!(rest[rest.len() - 2..], ["1 lines of the log were left out: there was no room for them", "the next"]);
        assert!(!left_out.is_cut.load(Relaxed));
    }

    #[test]
    fn a_file_takes_every_line() {
        let path = std::env::temp_dir().join(format!("rouge-compositor-lines-{}", std::process::id()));
        let (file, left_out) = (std::fs::File::create(&path).unwrap(), LeftOut::default());
        let long = "y".repeat(3 * AT_ONCE + 5);
        put(file.as_fd(), long.as_bytes(), &left_out);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(text == long && left_out.lines.load(Relaxed) == 0);
    }
}
