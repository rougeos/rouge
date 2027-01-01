//! What the service that answers host commands says to `rouge-env serve`, over
//! a socket of the person's own (`commands.sock`): the call of an app, its
//! standard descriptors and the descriptor of the caller's process. Each
//! command has a connection of its own; each message is JSON and ends in a NUL.
//!
//! First the service: `{"argv","cwd","env","fds"}` with the caller's pidfd and
//! then one descriptor for each number in `fds`. The answer is `{"ok":true}`
//! or `{"error"}`. Then the service may say `{"signal","group"}`, and the end
//! of the command is `{"exit"}`, its wait status. A connection that closes
//! before that ends the command.

use std::io::{Error, ErrorKind};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Call {
    pub argv: Vec<String>,
    pub cwd: String,
    pub env: std::collections::HashMap<String, String>,
    /// Which of the standard descriptors the caller gave, in the order they follow.
    pub fds: Vec<u32>,
}

/// The longest message, the call with all its variables.
pub const MOST: usize = 1 << 20;
/// The caller's pidfd and the standard three.
const DESCRIPTORS: usize = 4;

/// One `sendmsg`: the first bytes of `whole` with `fds` along. Gives how much
/// went; the rest is written as any bytes are.
pub fn send_some(socket: RawFd, whole: &[u8], fds: &[RawFd]) -> std::io::Result<usize> {
    if fds.len() > DESCRIPTORS {
        return Err(ErrorKind::InvalidInput.into());
    }
    let size = std::mem::size_of_val(fds) as u32;
    // Aligned for a header, and room for more than `DESCRIPTORS`.
    let mut control = [0u64; 8];
    let mut vector = libc::iovec { iov_base: whole.as_ptr().cast_mut().cast(), iov_len: whole.len() };
    // SAFETY: zeroed is an empty header.
    let mut header: libc::msghdr = unsafe { std::mem::zeroed() };
    header.msg_iov = &mut vector;
    header.msg_iovlen = 1;
    header.msg_control = control.as_mut_ptr().cast();
    // SAFETY: arithmetic on a size.
    header.msg_controllen = unsafe { libc::CMSG_SPACE(size) } as _;
    // SAFETY: the control buffer holds a header and `size` bytes, as said, and
    // the bytes are only read.
    let sent = unsafe {
        let first = libc::CMSG_FIRSTHDR(&header);
        (*first).cmsg_level = libc::SOL_SOCKET;
        (*first).cmsg_type = libc::SCM_RIGHTS;
        (*first).cmsg_len = libc::CMSG_LEN(size) as _;
        std::ptr::copy_nonoverlapping(fds.as_ptr().cast::<u8>(), libc::CMSG_DATA(first), size as usize);
        libc::sendmsg(socket, &header, libc::MSG_NOSIGNAL)
    };
    usize::try_from(sent).map_err(|_| Error::last_os_error())
}

/// The first message of a connection and the descriptors that came with it, all
/// within `time`. Nothing follows it before it is answered.
pub fn receive(stream: &UnixStream, time: Duration) -> std::io::Result<(Vec<u8>, Vec<OwnedFd>)> {
    let end = Instant::now() + time;
    let (mut said, mut fds) = (Vec::new(), Vec::new());
    let mut bytes = vec![0u8; 64 << 10];
    loop {
        let left = end.checked_duration_since(Instant::now()).filter(|l| !l.is_zero());
        stream.set_read_timeout(Some(left.ok_or(ErrorKind::TimedOut)?))?;
        let mut control = [0u64; 8];
        let mut vector = libc::iovec { iov_base: bytes.as_mut_ptr().cast(), iov_len: bytes.len() };
        // SAFETY: zeroed is an empty header.
        let mut header: libc::msghdr = unsafe { std::mem::zeroed() };
        header.msg_iov = &mut vector;
        header.msg_iovlen = 1;
        header.msg_control = control.as_mut_ptr().cast();
        header.msg_controllen = std::mem::size_of_val(&control) as _;
        // SAFETY: buffers of the lengths given.
        let got = unsafe { libc::recvmsg(stream.as_raw_fd(), &mut header, libc::MSG_CMSG_CLOEXEC) };
        if got < 0 {
            let e = Error::last_os_error();
            if e.kind() == ErrorKind::Interrupted {
                continue;
            }
            return Err(e);
        }
        // SAFETY: the kernel filled the header.
        let mut next = unsafe { libc::CMSG_FIRSTHDR(&header) };
        while !next.is_null() {
            // SAFETY: a header that the kernel wrote, with descriptors that are
            // ours now.
            unsafe {
                if (*next).cmsg_level == libc::SOL_SOCKET && (*next).cmsg_type == libc::SCM_RIGHTS {
                    let length = (*next).cmsg_len as usize - libc::CMSG_LEN(0) as usize;
                    for n in 0..length / std::mem::size_of::<RawFd>() {
                        let fd = std::ptr::read_unaligned(libc::CMSG_DATA(next).cast::<RawFd>().add(n));
                        fds.push(OwnedFd::from_raw_fd(fd));
                    }
                }
                next = libc::CMSG_NXTHDR(&header, next);
            }
        }
        if got == 0 || header.msg_flags & libc::MSG_CTRUNC != 0 || fds.len() > DESCRIPTORS {
            return Err(ErrorKind::InvalidData.into());
        }
        said.extend_from_slice(&bytes[..got as usize]);
        if said.last() == Some(&0) {
            said.pop();
            return Ok((said, fds));
        }
        if said.len() > MOST {
            return Err(ErrorKind::InvalidData.into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn a_long_call_arrives_with_its_descriptors() {
        let (mut from, to) = UnixStream::pair().unwrap();
        let (mine, theirs) = UnixStream::pair().unwrap();
        let mut message = vec![b'x'; 600_000];
        message.push(0);
        let sent = message.clone();
        let sending = std::thread::spawn(move || {
            let some = send_some(from.as_raw_fd(), &sent, &[theirs.as_raw_fd(), 2]).unwrap();
            from.write_all(&sent[some..]).unwrap();
        });
        let (said, mut fds) = receive(&to, Duration::from_secs(10)).unwrap();
        sending.join().unwrap();
        assert_eq!(said, message[..600_000]);
        assert_eq!(fds.len(), 2);
        let mut got = UnixStream::from(fds.remove(0));
        got.write_all(b"ok").unwrap();
        drop(got);
        let mut heard = [0; 2];
        (&mine).read_exact(&mut heard).unwrap();
        assert_eq!(&heard, b"ok");
    }

    #[test]
    fn a_call_that_trickles_is_given_up_after_its_whole_time() {
        let (mut from, to) = UnixStream::pair().unwrap();
        let sending = std::thread::spawn(move || {
            while from.write_all(b"x").is_ok() {
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        let started = Instant::now();
        assert!(receive(&to, Duration::from_millis(200)).is_err());
        assert!(started.elapsed() < Duration::from_secs(5));
        drop(to);
        sending.join().unwrap();
    }
}
