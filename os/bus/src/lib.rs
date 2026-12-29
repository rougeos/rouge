//! The connection to the session's bus, for a program of ours that reads much of what others send.
//! Two things are done where a message is read, and not after:
//!
//! - **It is measured before it is kept.** The bus library holds up to 128 MB for one message. Here the
//!   body of one past the program's limit (`Limits`) is read past, and the library gets the message
//!   without it. It stays known as cut (`is_cut`), and its files are closed with it.
//! - **The program may take it** (`Takes`), in the order the bus has it. What it does not take is the
//!   library's.
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing))]

use std::fmt::Debug;
use std::io;
use std::os::fd::OwnedFd;
use std::time::Duration;

use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use zbus::{Connection, Message};
use zbus::address::Address;
use zbus::address::transport::{Transport, UnixSocket};
use zbus::connection::Builder;
use zbus::connection::socket::{ReadHalf, Socket, Split};
use zbus::export::async_trait::async_trait;
use zbus::fdo::ConnectionCredentials;
use zbus::zvariant::Signature;

/// What a program keeps of what comes. A message's size is its header and its arguments together.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The longest answer to a question of the program's own (`METHOD_RETURN`).
    pub answer: usize,
    /// The longest of any other message. One whose header alone is longer is passed over whole.
    pub other: usize,
    /// How many messages may wait for the program: with the above, the most that they hold.
    pub queue: usize,
}

/// How much of a message that is not kept is read at a time.
const PASSED: usize = 64 * 1024;
/// The kind of a message that answers one (`METHOD_RETURN`), its second byte.
const ANSWER: u8 = 2;
/// The part of a message that says how long the rest is.
const START: usize = 16;
/// How long the bus may take nothing from here. What sends waits for it, so past it the program ends
/// and is started again.
const UNTIL_SENT: Duration = Duration::from_secs(10);

/// The bus's own name, as the sender of what it says itself.
pub const BUS: &str = "org.freedesktop.DBus";

/// The program's own look at each message, before the bus library's.
#[async_trait]
pub trait Takes: Debug + Send + Sync + 'static {
    /// Whether the program took it. While this waits, nothing more is read from the bus.
    async fn take(&mut self, message: &Message) -> bool;
}

/// For a program that takes none itself.
#[async_trait]
impl Takes for () {
    async fn take(&mut self, _: &Message) -> bool {
        false
    }
}

/// A connection to the session's bus, still to be built.
pub async fn connect(limits: Limits, takes: impl Takes) -> zbus::Result<Builder<'static>> {
    let address = Address::session()?;
    let Transport::Unix(unix) = address.transport() else { return Err(not_ours(&address)) };
    let UnixSocket::File(path) = unix.path() else { return Err(not_ours(&address)) };
    let (read, write) = UnixStream::connect(path).await?.into_split();
    let read = Read { messages: Measured { socket: read, early: Vec::new(), early_files: Vec::new(), left: 0, passed: 0, limits }, takes };
    Ok(Builder::socket(Halves(read, write)).max_queued(limits.queue))
}

fn not_ours(address: &Address) -> zbus::Error {
    zbus::Error::Address(format!("the session's bus is not a socket with a path: {address}"))
}

struct Halves<T>(Read<T>, OwnedWriteHalf);

impl<T: Takes> Socket for Halves<T> {
    type ReadHalf = Read<T>;
    type WriteHalf = OwnedWriteHalf;

    fn split(self) -> Split<Read<T>, OwnedWriteHalf> {
        Split::new(self.0, self.1)
    }
}

/// What the bus library reads from.
#[derive(Debug)]
struct Read<T> {
    messages: Measured,
    takes: T,
}

#[async_trait]
impl<T: Takes> ReadHalf for Read<T> {
    /// Called for whole messages, once the greeting is over.
    async fn receive_message(&mut self, number: u64, early: &mut Vec<u8>, early_files: &mut Vec<OwnedFd>) -> zbus::Result<Message> {
        self.messages.early.append(early);
        self.messages.early_files.append(early_files);
        loop {
            let message = self.messages.receive_message(number, &mut Vec::new(), &mut Vec::new()).await?;
            if !self.takes.take(&message).await {
                return Ok(message);
            }
        }
    }

    /// Called for the greeting, which is no message.
    async fn recvmsg(&mut self, buffer: &mut [u8]) -> io::Result<(usize, Vec<OwnedFd>)> {
        self.messages.socket.recvmsg(buffer).await
    }

    fn can_pass_unix_fd(&self) -> bool {
        self.messages.socket.can_pass_unix_fd()
    }

    async fn peer_credentials(&mut self) -> io::Result<ConnectionCredentials> {
        self.messages.socket.peer_credentials().await
    }
}

/// The socket, read a message at a time. The library puts the messages together, from what
/// `recvmsg` gives it.
#[derive(Debug)]
struct Measured {
    socket: OwnedReadHalf,
    /// What came with the end of the greeting.
    early: Vec<u8>,
    early_files: Vec<OwnedFd>,
    /// How much of the message under way the library has still to get.
    left: usize,
    /// How much comes after it that nobody gets.
    passed: usize,
    limits: Limits,
}

#[async_trait]
impl ReadHalf for Measured {
    async fn recvmsg(&mut self, buffer: &mut [u8]) -> io::Result<(usize, Vec<OwnedFd>)> {
        if self.left == 0 {
            return self.begin(buffer).await;
        }
        let size = buffer.len().min(self.left);
        let (read, files) = self.read(buffer.get_mut(..size).unwrap_or_default()).await?;
        self.left = self.left.saturating_sub(read);
        Ok((read, files))
    }
}

impl Measured {
    async fn read(&mut self, buffer: &mut [u8]) -> io::Result<(usize, Vec<OwnedFd>)> {
        if self.early.is_empty() {
            return self.socket.recvmsg(buffer).await;
        }
        let size = buffer.len().min(self.early.len());
        for (to, from) in buffer.iter_mut().zip(self.early.drain(..size)) {
            *to = from;
        }
        Ok((size, std::mem::take(&mut self.early_files)))
    }

    /// The first bytes of the next message that is short enough to be answered. Nothing read is the
    /// end of the connection.
    async fn begin(&mut self, buffer: &mut [u8]) -> io::Result<(usize, Vec<OwnedFd>)> {
        let Some(buffer) = buffer.first_chunk_mut::<START>() else { return Err(io::ErrorKind::InvalidInput.into()) };
        loop {
            while self.passed > 0 {
                let mut waste = vec![0; self.passed.min(PASSED)];
                let (read, _) = self.read(&mut waste).await?;
                if read == 0 {
                    return Ok((0, Vec::new()));
                }
                self.passed = self.passed.saturating_sub(read);
            }
            let (mut filled, mut files) = (0, Vec::new());
            while let Some(rest @ [_, ..]) = buffer.get_mut(filled..) {
                let (read, more) = self.read(rest).await?;
                if read == 0 {
                    return Ok((0, Vec::new()));
                }
                files.extend(more);
                filled = filled.saturating_add(read);
            }
            let size = Size::of(buffer);
            if size.header > self.limits.other {
                // Who sent it, and what for, would be in there: nobody can be answered.
                self.passed = size.header.saturating_add(size.body);
                continue;
            }
            let most = if size.is_answer { self.limits.answer } else { self.limits.other };
            if size.header.saturating_add(size.body) > most {
                if let Some(body) = buffer.get_mut(4..8) {
                    body.fill(0);
                }
                (self.left, self.passed) = (size.header, size.body);
            } else {
                self.left = size.header.saturating_add(size.body);
            }
            return Ok((START, files));
        }
    }
}

/// What comes after the first bytes of a message, as they say it.
#[derive(Debug, PartialEq, Eq)]
struct Size {
    /// The rest of the header, filled up to a multiple of 8.
    header: usize,
    body: usize,
    is_answer: bool,
}

impl Size {
    fn of(start: &[u8; START]) -> Self {
        let [order, kind, _, _, a, b, c, d, _, _, _, _, e, f, g, h] = *start;
        let number = if order == b'B' { u32::from_be_bytes } else { u32::from_le_bytes };
        let [body, fields] = [[a, b, c, d], [e, f, g, h]].map(|bytes| usize::try_from(number(bytes)).unwrap_or(usize::MAX));
        // The first bytes are a multiple of 8 themselves.
        Self { header: fields.checked_next_multiple_of(8).unwrap_or(usize::MAX), body, is_answer: kind == ANSWER }
    }
}

/// Sends all of it, in that order.
pub async fn send(connection: &Connection, messages: &mut Vec<Message>) -> Result<(), Box<dyn std::error::Error>> {
    let all = async {
        for message in messages.drain(..) {
            connection.send(&message).await?;
        }
        Ok(())
    };
    tokio::time::timeout(UNTIL_SENT, all).await.unwrap_or_else(|_| Err("the bus takes nothing any more".into()))
}

/// Whether the message came without its arguments, which were past the limit: its signature says
/// that there are some, and there is nothing.
pub fn is_cut(message: &Message) -> bool {
    let body = message.body();
    body.is_empty() && *body.signature() != Signature::Unit
}

/// Whether the bus itself says this.
pub fn is_from_bus(message: &Message) -> bool {
    message.header().sender().is_some_and(|sender| sender.as_str() == BUS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read as _, Write};
    use std::os::fd::{AsFd, BorrowedFd};
    use zbus::connection::socket::WriteHalf;
    use zbus::zvariant::{Fd, LE, serialized::Context, to_bytes};

    const LONGEST: usize = 8 * 1024;
    const LONGEST_ANSWER: usize = 3 * LONGEST;
    const LIMITS: Limits = Limits { answer: LONGEST_ANSWER, other: LONGEST, queue: 1 };

    #[test]
    fn a_message_says_its_size() {
        let mut start = *b"l\x01\x00\x01\x05\x00\x00\x00\x01\x00\x00\x00\x09\x00\x00\x00";
        assert_eq!(Size::of(&start), Size { header: 16, body: 5, is_answer: false });
        start = *b"B\x01\x00\x01\x00\x00\x00\x05\x00\x00\x00\x01\x00\x00\x00\x08";
        assert_eq!(Size::of(&start), Size { header: 8, body: 5, is_answer: false });
        start = *b"l\x02\x00\x01\x05\x00\x00\x00\x01\x00\x00\x00\x08\x00\x00\x00";
        assert_eq!(Size::of(&start), Size { header: 8, body: 5, is_answer: true });
    }

    fn call(member: &str, text: &str) -> Vec<u8> {
        let message = Message::method_call("/a", member).expect("a call").build(&text).expect("a message");
        message.data().bytes().to_vec()
    }

    /// Everything sent is read as the library reads it. Some came with the greeting.
    fn received(sent: &[u8], early: usize) -> Vec<(String, Option<String>, bool)> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        let (mut from, to) = std::os::unix::net::UnixStream::pair().expect("a pair");
        let (first, rest) = sent.split_at(early);
        let rest = rest.to_vec();
        let writer = std::thread::spawn(move || from.write_all(&rest));
        to.set_nonblocking(true).expect("a socket");
        let got = runtime.block_on(async {
            let (socket, _write) = UnixStream::from_std(to).expect("a socket").into_split();
            let mut messages = Measured { socket, early: first.to_vec(), early_files: Vec::new(), left: 0, passed: 0, limits: LIMITS };
            let mut got = Vec::new();
            while let Ok(message) = messages.receive_message(1, &mut Vec::new(), &mut Vec::new()).await {
                let member = message.header().member().expect("a name").to_string();
                got.push((member, message.body().deserialize::<String>().ok(), is_cut(&message)));
            }
            got
        });
        writer.join().expect("the writer").expect("all of it written");
        got
    }

    #[test]
    fn a_body_that_is_too_long_is_not_kept() {
        // Without the header (their names are of one length), the text's own length, and the zero at its end.
        let longest = LONGEST - Size::of(call("Longest", "").first_chunk().expect("a start")).header - 5;
        let sent = [call("Short", "a"), call("Longest", &"b".repeat(longest)), call("TooLong", &"c".repeat(longest + 1)), call("Huge", &"d".repeat(100 * LONGEST)), call("After", "e")].concat();
        for early in [0, 7, 40, LONGEST + 100] {
            let got = received(&sent, early);
            let names: Vec<_> = got.iter().map(|(name, ..)| name.as_str()).collect();
            assert_eq!(names, ["Short", "Longest", "TooLong", "Huge", "After"], "{early} bytes early");
            let bodies: Vec<_> = got.iter().map(|(_, body, _)| body.as_ref().map(String::len)).collect();
            assert_eq!(bodies, [Some(1), Some(longest), None, None, Some(1)], "{early} bytes early");
            let cut: Vec<_> = got.iter().map(|(.., cut)| *cut).collect();
            assert_eq!(cut, [false, false, true, true, false], "{early} bytes early");
        }
    }

    #[test]
    fn an_answer_may_be_longer() {
        let asked = Message::method_call("/a", "List").expect("a call").build(&()).expect("a message");
        let answer = |length| {
            let text = "a".repeat(length);
            // (With a name, by which `received` tells them apart.)
            Message::method_return(&asked.header()).expect("an answer").member("Answer").expect("a name").build(&text).expect("a message").data().bytes().to_vec()
        };
        let got = received(&[answer(2 * LONGEST), answer(LONGEST_ANSWER), call("After", "e")].concat(), 0);
        let bodies: Vec<_> = got.iter().map(|(_, body, _)| body.as_ref().map(String::len)).collect();
        assert_eq!(bodies, [Some(2 * LONGEST), None, Some(1)]);
    }

    #[test]
    fn a_header_that_is_too_long_is_passed_over() {
        let fields = to_bytes(Context::new_dbus(LE, 0), &"p".repeat(LONGEST)).expect("a text");
        let mut long = b"l\x01\x00\x01\x08\x00\x00\x00\x01\x00\x00\x00".to_vec();
        long.extend(u32::try_from(fields.len()).expect("a length").to_le_bytes());
        long.extend(fields.iter());
        long.resize(long.len().next_multiple_of(8) + 8, 0);
        let names: Vec<_> = received(&[long, call("After", "e")].concat(), 0).into_iter().map(|(name, ..)| name).collect();
        assert_eq!(names, ["After"]);
    }

    #[test]
    fn a_message_cut_short_is_the_end() {
        let sent = call("Short", "a");
        assert!(received(&sent[..10], 0).is_empty());
        assert!(received(&sent[..sent.len() - 1], 0).is_empty());
    }

    #[test]
    fn a_message_with_nothing_to_say_is_not_cut() {
        let empty = Message::method_call("/a", "B").expect("a call").build(&()).expect("a message");
        assert!(!is_cut(&empty));
    }

    #[test]
    fn files_that_come_with_a_message_that_is_cut_are_closed() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        // Its other end reads the end once nobody holds the file that is sent.
        let (file, mut other) = std::os::unix::net::UnixStream::pair().expect("a pair");
        other.set_nonblocking(true).expect("a socket");
        let (from, to) = std::os::unix::net::UnixStream::pair().expect("a pair");
        from.set_nonblocking(true).expect("a socket");
        to.set_nonblocking(true).expect("a socket");
        let message = runtime.block_on(async {
            let (_read, mut write) = UnixStream::from_std(from).expect("a socket").into_split();
            let (socket, _write) = UnixStream::from_std(to).expect("a socket").into_split();
            {
                let body = (Fd::from(file.as_fd()), "a".repeat(LONGEST));
                let long = Message::method_call("/a", "Long").expect("a call").build(&body).expect("a message");
                let files: Vec<BorrowedFd<'_>> = long.data().fds().iter().map(AsFd::as_fd).collect();
                let bytes = long.data().bytes();
                assert_eq!(write.sendmsg(bytes, &files).await.expect("sent"), bytes.len(), "all of it in one");
            }
            let mut messages = Measured { socket, early: Vec::new(), early_files: Vec::new(), left: 0, passed: 0, limits: LIMITS };
            messages.receive_message(1, &mut Vec::new(), &mut Vec::new()).await.expect("a message")
        });
        drop(file);
        assert!(is_cut(&message));
        let mut byte = [0];
        assert_eq!(other.read(&mut byte).map_err(|e| e.kind()), Err(io::ErrorKind::WouldBlock), "the message holds it");
        drop(message);
        assert_eq!(other.read(&mut byte).map_err(|e| e.kind()), Ok(0), "and it goes with the message");
    }
}
