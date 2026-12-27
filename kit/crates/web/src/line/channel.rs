//! The socket that carries the messages (Linux): one pair without a name, which nobody else can
//! find or join, that keeps messages apart and takes each one's files along with it.
//!
//! [`Line::send`] never waits, so the drawing thread may call it: what does not fit waits in a list
//! here, and the thread in [`Line::next`] sends it on as the other side reads. That thread is the
//! only one that ever waits, and nothing waits for it.

use std::collections::VecDeque;
use std::io::{self, ErrorKind};
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::Builder;
use std::time::{Duration, Instant};

use super::message::{self, Message};
use super::picture::is_a_pictures;
use super::{End, HANDLES, MESSAGE_BYTES};
use crate::engine::GRACE;

/// How long the system is left alone when it had no memory for a message, or too many files under way.
const AGAIN: Duration = Duration::from_millis(20);

/// Room for the descriptors of one message and no more: the kernel closes what does not fit, and says so.
// SAFETY: arithmetic only.
const CONTROL: usize = unsafe { libc::CMSG_SPACE((HANDLES * size_of::<RawFd>()) as libc::c_uint) } as usize;

/// One side's end: `Out` is what it says, `In` what it hears.
pub struct Line<Out, In> {
    socket: ManuallyDrop<OwnedFd>,
    /// Wakes the thread in `next` when something begins to wait here.
    wake: OwnedFd,
    out: Mutex<Outbox<Out>>,
    heard: PhantomData<fn() -> In>,
}

struct Outbox<Out> {
    /// Each with its files, and its length on the line.
    waiting: VecDeque<(Out, Vec<OwnedFd>, usize)>,
    /// Nothing goes out yet ([`Line::held`]).
    is_held: bool,
    /// Since when the system takes nothing, though the other side has room.
    refused: Option<Instant>,
    /// Why nothing more is said.
    ended: Option<End>,
}

/// What became of a message.
enum Put {
    Sent,
    /// The other side has to read first.
    Full,
    /// The system has no room for it. That passes, and nothing says when.
    Refused,
}

/// Two joined ends, neither passed on to a program that is started.
pub fn pair() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut ends = [0; 2];
    // SAFETY: the array holds two descriptors, as the call asks.
    check(unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0, ends.as_mut_ptr()) })?;
    // SAFETY: both were just made, and nothing else holds them.
    Ok(unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) })
}

impl<Out: Message, In: Message> Line<Out, In> {
    pub fn new(socket: OwnedFd) -> io::Result<Self> {
        let line = Self::held(socket)?;
        line.outbox().is_held = false;
        Ok(line)
    }

    /// One on which everything waits until [`Line::begin`], for a side that has something to say before it
    /// knows its first word.
    pub fn held(socket: OwnedFd) -> io::Result<Self> {
        // SAFETY: a new descriptor, taken over just below.
        let wake = check(unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) })?;
        // SAFETY: just made, and nothing else holds it.
        let wake = unsafe { OwnedFd::from_raw_fd(wake) };
        Ok(Line { socket: ManuallyDrop::new(socket), wake, out: Mutex::new(Outbox { waiting: VecDeque::new(), is_held: true, refused: None, ended: None }), heard: PhantomData })
    }

    /// Says the first word of a line that was held, and lets go of the rest.
    pub fn begin(&self, first: Out) {
        let mut out = self.outbox();
        if out.ended.is_none() {
            out.is_held = false;
            out.waiting.push_front((first, vec![], 0));
            self.wake();
        }
    }

    /// Sends a message, or keeps it until there is room. Any thread; never waits for the other side.
    /// One that breaks a limit (an address too long) is refused, and the line goes on.
    pub fn send(&self, message: Out, files: Vec<OwnedFd>) -> Result<(), End> {
        let bytes = message::write(&message, files.len())?;
        let mut out = self.outbox();
        if let Some(end) = out.ended {
            return Err(end);
        }
        if !out.is_held && out.waiting.is_empty() && matches!(self.put(&bytes, &files).map_err(|e| self.close(&mut out, e))?, Put::Sent) {
            return Ok(());
        }
        if let Some((last, _, length)) = out.waiting.back_mut()
            && files.is_empty()
            && last.merge(&message)
        {
            *length = message::write(last, 0)?.len();
            return Ok(());
        }
        let older = out.waiting.iter().position(|(older, ..)| message.replaces(older));
        if let Some(at) = older {
            out.waiting.remove(at);
        }
        // A first word may have come before the most that wait.
        if out.waiting.len() >= Out::WAITING.0 || out.waiting.iter().map(|w| w.2).sum::<usize>() + bytes.len() > Out::WAITING.1 {
            return Err(self.close(&mut out, End::Broken("too many messages wait")));
        }
        let at = older.filter(|_| Out::KEEPS_PLACE).unwrap_or(out.waiting.len());
        out.waiting.insert(at, (message, files, bytes.len()));
        if out.waiting.len() == 1 {
            self.wake();
        }
        Ok(())
    }

    /// The next message that this side knows, with its files. Waits for it, and sends meanwhile what
    /// waits here. One thread only. `buffer` is kept from message to message.
    pub fn next(&self, buffer: &mut Vec<u8>) -> Result<(In, Vec<OwnedFd>), End> {
        loop {
            let left = self.flush()?;
            match self.receive(buffer, left) {
                Ok(Some((bytes, files))) => {
                    // It may have ended here while this thread waited, and then nothing more is heard.
                    if let Some(end) = self.ended() {
                        return Err(end);
                    }
                    let message: In = message::read(&buffer[..bytes], files.len()).map_err(|e| self.end(e))?;
                    if message.handles().is_some() {
                        return Ok((message, files));
                    }
                }
                Ok(None) => {}
                Err(e) => return Err(self.end(e)),
            }
        }
    }

    /// The next message if there is one, for a check that holds both ends itself.
    #[cfg(test)]
    pub(crate) fn try_next(&self, buffer: &mut Vec<u8>) -> Result<Option<(In, Vec<OwnedFd>)>, End> {
        self.flush()?;
        let mut news = libc::pollfd { fd: self.socket.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one entry, as said.
        let has_news = unsafe { libc::poll(&raw mut news, 1, 0) } > 0;
        if has_news { self.next(buffer).map(Some) } else { Ok(None) }
    }

    /// Ends the line: the other side reads what was sent and then its end, and the thread in `next`
    /// returns. Gives back why it ended first.
    pub fn end(&self, why: End) -> End {
        let mut out = self.outbox();
        self.close(&mut out, why)
    }

    /// Why it ended, once it has.
    pub fn ended(&self) -> Option<End> {
        self.outbox().ended
    }

    fn outbox(&self) -> MutexGuard<'_, Outbox<Out>> {
        // Nothing of ours panics while it holds the list; if something did, the list is still whole.
        self.out.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn close(&self, out: &mut Outbox<Out>, why: End) -> End {
        if out.ended.is_none() {
            out.waiting.clear();
            // SAFETY: an open socket. It fails only when the other side is gone already.
            unsafe { libc::shutdown(self.socket.as_raw_fd(), libc::SHUT_RDWR) };
        }
        *out.ended.get_or_insert(why)
    }

    /// Sends what waits, as far as there is room. Says why something is left.
    fn flush(&self) -> Result<Put, End> {
        let mut out = self.outbox();
        if let Some(end) = out.ended {
            return Err(end);
        }
        if out.is_held {
            return Ok(Put::Sent);
        }
        while let Some((message, files, _)) = out.waiting.front() {
            let put = message::write(message, files.len()).and_then(|bytes| self.put(&bytes, files));
            match put.map_err(|e| self.close(&mut out, e))? {
                Put::Sent => {}
                Put::Full => {
                    out.refused = None;
                    return Ok(Put::Full);
                }
                Put::Refused if out.refused.get_or_insert_with(Instant::now).elapsed() > GRACE => {
                    return Err(self.close(&mut out, End::Broken("the system does not send it")));
                }
                Put::Refused => return Ok(Put::Refused),
            }
            out.refused = None;
            out.waiting.pop_front();
        }
        Ok(Put::Sent)
    }

    fn put(&self, message: &[u8], files: &[OwnedFd]) -> Result<Put, End> {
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
            // SAFETY: `control` is aligned and holds HANDLES descriptors, the most a message carries
            // (message::write); the first header and its data lie in it.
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
    fn receive(&self, buffer: &mut Vec<u8>, left: Put) -> Result<Option<(usize, Vec<OwnedFd>)>, End> {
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

    fn wake(&self) {
        let one = 1u64;
        // SAFETY: eight bytes, as an eventfd takes; it is full only when it is awake already.
        unsafe { libc::write(self.wake.as_raw_fd(), (&raw const one).cast(), 8) };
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

/// What nobody took goes with this end, and may be anything too.
impl<Out, In> Drop for Line<Out, In> {
    fn drop(&mut self) {
        // SAFETY: nobody has the line any more.
        let_go(vec![unsafe { ManuallyDrop::take(&mut self.socket) }]);
    }
}

/// Closes files that may be anything, on a thread that nobody waits for: closing one asks its file system, and
/// a connection may wait for its other side. A line has two such threads at most, for the first message with
/// a file that is no picture, which ends it, and for its own end.
fn let_go(files: Vec<OwnedFd>) {
    // By their numbers: without a thread they stay open, and this one still does not wait.
    let numbers: Vec<RawFd> = files.into_iter().map(IntoRawFd::into_raw_fd).collect();
    // SAFETY: each was given up just above, and nothing else holds it.
    let closes = move || numbers.into_iter().for_each(|n| drop(unsafe { OwnedFd::from_raw_fd(n) }));
    Builder::new().name("kit-web-closes".into()).spawn(closes).ok();
}

fn check(answer: libc::c_int) -> io::Result<libc::c_int> {
    if answer < 0 { Err(io::Error::last_os_error()) } else { Ok(answer) }
}

#[cfg(test)]
#[path = "channel_tests.rs"]
mod tests;
