//! The connection to the session's bus. Two things are done where a message is read, and not after:
//!
//! - **It is measured before it is kept.** The bus library holds up to 128 MB for one message. Here the
//!   body of one past `LONGEST` (`LONGEST_ANSWER` for what the program asked for) is read past, and the library gets the message without it. So its sender
//!   is refused like any other whose arguments do not fit.
//! - **The program may take it** (`Takes`), in the order the bus has it. What it does not take is the
//!   library's.
use std::fmt::{Debug, Display};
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

/// The longest message that is kept, its header and its arguments together. Files takes 512 KB, and
/// asking it adds some words to an app's own: less than this leaves for them.
const LONGEST: usize = 511 * 1024;
/// The longest answer to a question of the program's own: the bus brings no other. The document portal
/// names every document it has, some 100 bytes each.
const LONGEST_ANSWER: usize = 8 * 1024 * 1024;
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

/// A connection still to be built.
pub async fn connect(takes: impl Takes) -> Result<Builder<'static>, Box<dyn std::error::Error>> {
    let address = Address::session()?;
    let Transport::Unix(unix) = address.transport() else { return Err(not_ours(&address)) };
    let UnixSocket::File(path) = unix.path() else { return Err(not_ours(&address)) };
    let (read, write) = UnixStream::connect(path).await?.into_split();
    let read = Read { messages: Measured { socket: read, early: Vec::new(), early_files: Vec::new(), left: 0, passed: 0 }, takes };
    Ok(Builder::socket(Halves(read, write)))
}

fn not_ours(address: &impl Display) -> Box<dyn std::error::Error> {
    format!("the session's bus is not a socket with a path: {address}").into()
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
            if size.header > LONGEST {
                // Who sent it, and what for, would be in there: nobody can be answered.
                self.passed = size.header.saturating_add(size.body);
                continue;
            }
            if size.header.saturating_add(size.body) > size.most {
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
    /// The most that both may be.
    most: usize,
}

impl Size {
    fn of(start: &[u8; START]) -> Self {
        let [order, kind, _, _, a, b, c, d, _, _, _, _, e, f, g, h] = *start;
        let number = if order == b'B' { u32::from_be_bytes } else { u32::from_le_bytes };
        let [body, fields] = [[a, b, c, d], [e, f, g, h]].map(|bytes| usize::try_from(number(bytes)).unwrap_or(usize::MAX));
        // The first bytes are a multiple of 8 themselves.
        Self { header: fields.checked_next_multiple_of(8).unwrap_or(usize::MAX), body, most: if kind == ANSWER { LONGEST_ANSWER } else { LONGEST } }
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

/// Whether the bus itself says this.
pub fn is_from_bus(message: &Message) -> bool {
    message.header().sender().is_some_and(|sender| sender.as_str() == BUS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zbus::zvariant::{LE, serialized::Context, to_bytes};

    #[test]
    fn a_message_says_its_size() {
        let mut start = *b"l\x01\x00\x01\x05\x00\x00\x00\x01\x00\x00\x00\x09\x00\x00\x00";
        assert_eq!(Size::of(&start), Size { header: 16, body: 5, most: LONGEST });
        start = *b"B\x01\x00\x01\x00\x00\x00\x05\x00\x00\x00\x01\x00\x00\x00\x08";
        assert_eq!(Size::of(&start), Size { header: 8, body: 5, most: LONGEST });
        start = *b"l\x02\x00\x01\x05\x00\x00\x00\x01\x00\x00\x00\x08\x00\x00\x00";
        assert_eq!(Size::of(&start), Size { header: 8, body: 5, most: LONGEST_ANSWER });
    }

    fn call(member: &str, text: &str) -> Vec<u8> {
        let message = Message::method_call("/a", member).expect("a call").build(&text).expect("a message");
        message.data().bytes().to_vec()
    }

    /// Everything sent is read as the library reads it. Some came with the greeting.
    fn received(sent: &[u8], early: usize) -> Vec<(String, Option<String>)> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        let (mut from, to) = std::os::unix::net::UnixStream::pair().expect("a pair");
        let (first, rest) = sent.split_at(early);
        let rest = rest.to_vec();
        let writer = std::thread::spawn(move || from.write_all(&rest));
        to.set_nonblocking(true).expect("a socket");
        let got = runtime.block_on(async {
            let (socket, _write) = UnixStream::from_std(to).expect("a socket").into_split();
            let mut messages = Measured { socket, early: first.to_vec(), early_files: Vec::new(), left: 0, passed: 0 };
            let mut got = Vec::new();
            while let Ok(message) = messages.receive_message(1, &mut Vec::new(), &mut Vec::new()).await {
                let member = message.header().member().expect("a name").to_string();
                got.push((member, message.body().deserialize::<String>().ok()));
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
        let sent = [call("Short", "a"), call("Longest", &"b".repeat(longest)), call("TooLong", &"c".repeat(longest + 1)), call("Huge", &"d".repeat(3_000_000)), call("After", "e")].concat();
        for early in [0, 7, 40, 700_000] {
            let got = received(&sent, early);
            let names: Vec<_> = got.iter().map(|(name, _)| name.as_str()).collect();
            assert_eq!(names, ["Short", "Longest", "TooLong", "Huge", "After"], "{early} bytes early");
            let bodies: Vec<_> = got.iter().map(|(_, body)| body.as_ref().map(String::len)).collect();
            assert_eq!(bodies, [Some(1), Some(longest), None, None, Some(1)], "{early} bytes early");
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
        let got = received(&[answer(3_000_000), answer(LONGEST_ANSWER), call("After", "e")].concat(), 0);
        let bodies: Vec<_> = got.iter().map(|(_, body)| body.as_ref().map(String::len)).collect();
        assert_eq!(bodies, [Some(3_000_000), None, Some(1)]);
    }

    #[test]
    fn a_header_that_is_too_long_is_passed_over() {
        let fields = to_bytes(Context::new_dbus(LE, 0), &"p".repeat(LONGEST)).expect("a text");
        let mut long = b"l\x01\x00\x01\x08\x00\x00\x00\x01\x00\x00\x00".to_vec();
        long.extend(u32::try_from(fields.len()).expect("a length").to_le_bytes());
        long.extend(fields.iter());
        long.resize(long.len().next_multiple_of(8) + 8, 0);
        let names: Vec<_> = received(&[long, call("After", "e")].concat(), 0).into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["After"]);
    }

    #[test]
    fn a_message_cut_short_is_the_end() {
        let sent = call("Short", "a");
        assert!(received(&sent[..10], 0).is_empty());
        assert!(received(&sent[..sent.len() - 1], 0).is_empty());
    }
}
