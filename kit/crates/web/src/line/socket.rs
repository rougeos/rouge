//! The socket that carries the messages (Linux): one pair without a name, which nobody else can
//! find or join, that keeps messages apart and takes each one's files along with it.

use std::fs::File;
use std::io::{self, ErrorKind};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

use super::channel::{AGAIN, Put};
use super::closing::let_go;
use super::picture::is_a_pictures;
use super::{End, HANDLES, MESSAGE_BYTES};

/// What a message takes along: a file.
pub type Handle = OwnedFd;
/// What came along with one: memory's or a graphics card's.
pub type Arrived = OwnedFd;

/// Room for the descriptors of one message and no more: the kernel closes what does not fit, and says so.
// SAFETY: arithmetic only.
const CONTROL: usize = unsafe { libc::CMSG_SPACE((HANDLES * size_of::<RawFd>()) as libc::c_uint) } as usize;

/// One side's end.
pub struct Way {
    pub(super) socket: OwnedFd,
    /// Wakes the thread in `receive`.
    wake: OwnedFd,
}

/// Two joined ends, neither passed on to a program that is started.
pub fn pair() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut ends = [0; 2];
    // SAFETY: the array holds two descriptors, as the call asks.
    check(unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0, ends.as_mut_ptr()) })?;
    // SAFETY: both were just made, and nothing else holds them.
    Ok(unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) })
}

impl Way {
    pub fn new(socket: OwnedFd) -> io::Result<Way> {
        // SAFETY: a new descriptor, taken over just below.
        let wake = check(unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) })?;
        // SAFETY: just made, and nothing else holds it.
        let wake = unsafe { OwnedFd::from_raw_fd(wake) };
        Ok(Way { socket, wake })
    }

    /// The engine's side: takes standard input, which the framework made the line.
    pub fn greet() -> io::Result<Way> {
        // SAFETY: standard input is open in every program that is started so. The copy is ours alone and goes
        // to no program that is started; in its place there is nothing to read.
        let socket = unsafe {
            let copy = libc::fcntl(0, libc::F_DUPFD_CLOEXEC, 3);
            if copy < 0 {
                return Err(io::Error::last_os_error());
            }
            let copy = OwnedFd::from_raw_fd(copy);
            if libc::dup2(File::open("/dev/null")?.as_raw_fd(), 0) < 0 {
                return Err(io::Error::last_os_error());
            }
            copy
        };
        Way::new(socket)
    }

    pub fn put(&self, message: &[u8], files: &[OwnedFd]) -> Result<Put, End> {
        assert!(files.len() <= HANDLES);
        let mut part = libc::iovec { iov_base: message.as_ptr().cast_mut().cast(), iov_len: message.len() };
        let mut control = [0u64; CONTROL.div_ceil(8)];
        // SAFETY: all zeros is a value of this type.
        let mut head: libc::msghdr = unsafe { std::mem::zeroed() };
        head.msg_iov = &raw mut part;
        head.msg_iovlen = 1;
        if !files.is_empty() {
            let numbers: Vec<RawFd> = files.iter().map(AsRawFd::as_raw_fd).collect();
            let bytes = size_of_val(&numbers[..]);
            head.msg_control = control.as_mut_ptr().cast();
            // SAFETY: `control` is aligned and holds HANDLES descriptors; the first header and its data lie in it.
            unsafe {
                head.msg_controllen = libc::CMSG_SPACE(bytes as libc::c_uint) as _;
                let first = libc::CMSG_FIRSTHDR(&raw const head);
                (*first).cmsg_level = libc::SOL_SOCKET;
                (*first).cmsg_type = libc::SCM_RIGHTS;
                (*first).cmsg_len = libc::CMSG_LEN(bytes as libc::c_uint) as _;
                std::ptr::copy_nonoverlapping(numbers.as_ptr().cast::<u8>(), libc::CMSG_DATA(first), bytes);
            }
        }
        loop {
            // SAFETY: `head` points at `message`, which is only read, and `control`; both live through the call.
            if unsafe { libc::sendmsg(self.socket.as_raw_fd(), &raw const head, libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL) } >= 0 {
                return Ok(Put::Sent);
            }
            let error = io::Error::last_os_error();
            match error.kind() {
                ErrorKind::Interrupted => {}
                ErrorKind::WouldBlock => return Ok(Put::Full),
                ErrorKind::BrokenPipe | ErrorKind::ConnectionReset | ErrorKind::NotConnected => return Err(End::Closed),
                // A person's programs may have only so many files under way together, all of them.
                _ if matches!(error.raw_os_error(), Some(libc::ETOOMANYREFS | libc::ENOBUFS | libc::ENOMEM)) => return Ok(Put::Refused),
                _ => return Err(End::Broken("the system does not send it")),
            }
        }
    }

    /// Waits until there is a message, or room for what is left here, and takes one message. `None`
    /// when it woke for something else.
    pub fn receive(&self, buffer: &mut Vec<u8>, left: Put) -> Result<Option<(usize, Vec<Arrived>)>, End> {
        // What the system refused has room at the other side, so asking for that would never wait.
        let (events, most) = match left {
            Put::Sent => (libc::POLLIN, -1),
            Put::Full => (libc::POLLIN | libc::POLLOUT, -1),
            Put::Refused => (libc::POLLIN, AGAIN.as_millis() as libc::c_int),
        };
        let mut both = [
            libc::pollfd { fd: self.socket.as_raw_fd(), events, revents: 0 },
            libc::pollfd { fd: self.wake.as_raw_fd(), events: libc::POLLIN, revents: 0 },
        ];
        // SAFETY: two entries, as said.
        if unsafe { libc::poll(both.as_mut_ptr(), 2, most) } < 0 {
            return if io::Error::last_os_error().kind() == ErrorKind::Interrupted { Ok(None) } else { Err(End::Broken("the system does not wait")) };
        }
        if both[1].revents != 0 {
            let mut count = 0u64;
            // SAFETY: eight bytes, as an eventfd gives; one that is empty by now gives none.
            unsafe { libc::read(self.wake.as_raw_fd(), (&raw mut count).cast(), 8) };
        }
        if both[0].revents & !libc::POLLOUT == 0 {
            return Ok(None);
        }
        buffer.resize(MESSAGE_BYTES, 0);
        let mut part = libc::iovec { iov_base: buffer.as_mut_ptr().cast(), iov_len: buffer.len() };
        let mut control = [0u64; CONTROL.div_ceil(8)];
        // SAFETY: all zeros is a value of this type.
        let mut head: libc::msghdr = unsafe { std::mem::zeroed() };
        head.msg_iov = &raw mut part;
        head.msg_iovlen = 1;
        head.msg_control = control.as_mut_ptr().cast();
        head.msg_controllen = CONTROL as _;
        // SAFETY: `head` points at `buffer` and `control`, both alive for the call, with their lengths.
        let got = unsafe { libc::recvmsg(self.socket.as_raw_fd(), &raw mut head, libc::MSG_DONTWAIT | libc::MSG_CMSG_CLOEXEC) };
        if got < 0 {
            return match io::Error::last_os_error().kind() {
                ErrorKind::Interrupted | ErrorKind::WouldBlock => Ok(None),
                ErrorKind::ConnectionReset => Err(End::Closed),
                _ => Err(End::Broken("the system does not receive it")),
            };
        }
        // Owned before anything is judged, so that every way out closes them.
        let files = files_of(&head);
        if !files.iter().all(is_a_pictures) {
            let_go(files);
            return Err(End::Broken("a file that is no picture"));
        }
        if head.msg_flags & libc::MSG_TRUNC != 0 {
            return Err(End::Broken("a message too long"));
        }
        if head.msg_flags & libc::MSG_CTRUNC != 0 {
            return Err(End::Broken("too many descriptors"));
        }
        // No message of ours is empty: this is the end of the line.
        if got == 0 { Err(End::Closed) } else { Ok(Some((got as usize, files))) }
    }

    pub(super) fn wake(&self) {
        let one = 1u64;
        // SAFETY: eight bytes, as an eventfd takes; it is full only when it is awake already.
        unsafe { libc::write(self.wake.as_raw_fd(), (&raw const one).cast(), 8) };
    }

    #[cfg(test)]
    pub(super) fn has_news(&self) -> bool {
        let mut news = libc::pollfd { fd: self.socket.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one entry, as said.
        unsafe { libc::poll(&raw mut news, 1, 0) > 0 }
    }

    /// Nothing more is said or heard. The other side reads what was sent, and then its end.
    pub(super) fn shut(&self) {
        // SAFETY: an open socket. It fails only when the other side is gone already.
        unsafe { libc::shutdown(self.socket.as_raw_fd(), libc::SHUT_RDWR) };
    }
}

/// The descriptors that came with a message.
fn files_of(head: &libc::msghdr) -> Vec<OwnedFd> {
    let mut files = Vec::new();
    // SAFETY: `head` is as `recvmsg` left it, its control part still in place: the kernel wrote the
    // headers, so each one's length is true, and the descriptors are new and nobody else's.
    unsafe {
        let mut part = libc::CMSG_FIRSTHDR(head);
        while !part.is_null() {
            if ((*part).cmsg_level, (*part).cmsg_type) == (libc::SOL_SOCKET, libc::SCM_RIGHTS) {
                let bytes = (*part).cmsg_len as usize - libc::CMSG_LEN(0) as usize;
                for i in 0..bytes / size_of::<RawFd>() {
                    files.push(OwnedFd::from_raw_fd(libc::CMSG_DATA(part).cast::<RawFd>().add(i).read_unaligned()));
                }
            }
            part = libc::CMSG_NXTHDR(head, part);
        }
    }
    files
}

pub(super) fn check(answer: libc::c_int) -> io::Result<libc::c_int> {
    if answer < 0 { Err(io::Error::last_os_error()) } else { Ok(answer) }
}
