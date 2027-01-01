//! The session bus, with a bound on how long one message may be. A longer one is passed over as it comes
//! in, with the files that came with it, before any of it is kept: the bus library takes a message whole,
//! however long, and this program has little memory (`MOST_MEMORY`). Whoever waits for such an answer has
//! none.
use std::io;
use std::os::fd::OwnedFd;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixStream};

use zbus::address::Transport;
use zbus::address::transport::UnixSocket;
use zbus::connection::socket::{ReadHalf, Split, WriteHalf};

/// The longest message that is taken in: twice the longest answer that is looked at (`menu::REPLY` of
/// kit-system), so that one that is too long for that is still told apart from none.
const LONGEST: u64 = 2 << 20;
/// The bytes of a message that say how long it is.
const HEAD: usize = 16;

/// Connects as `Builder::session` does, by a socket of this computer.
pub fn session() -> zbus::Result<zbus::connection::Builder<'static>> {
    let no = || zbus::Error::Address("the session bus is no socket of this computer".into());
    let Transport::Unix(unix) = zbus::Address::session()?.transport().clone() else { return Err(no()) };
    let stream = match unix.path() {
        UnixSocket::File(path) => UnixStream::connect(path),
        UnixSocket::Abstract(name) => UnixStream::connect_addr(&SocketAddr::from_abstract_name(name.as_encoded_bytes())?),
        _ => return Err(no()),
    }?;
    stream.set_nonblocking(true)?;
    let (read, write) = tokio::net::UnixStream::from_std(stream)?.into_split();
    let read: Box<dyn ReadHalf> = Box::new(Bounded::new(Box::new(read)));
    let write: Box<dyn WriteHalf> = Box::new(write);
    Ok(zbus::connection::Builder::socket(Split::new(read, write)))
}

/// What the bus says, without the messages that are too long.
#[derive(Debug)]
struct Bounded {
    of: Box<dyn ReadHalf>,
    /// The bus first answers in lines, and no message begins one: they are read a byte at a time until one does.
    is_lines: bool,
    is_at_start: bool,
    /// The first bytes of a message, read and not handed on yet, and the files that came with them.
    head: Vec<u8>,
    files: Vec<OwnedFd>,
    /// How much of the message that is being handed on is still to be read.
    left: u64,
}

impl Bounded {
    fn new(of: Box<dyn ReadHalf>) -> Bounded {
        Bounded { of, is_lines: true, is_at_start: true, head: Vec::new(), files: Vec::new(), left: 0 }
    }

    /// Hands on what is held of a message's first bytes.
    fn hand(&mut self, into: &mut [u8]) -> (usize, Vec<OwnedFd>) {
        let n = into.len().min(self.head.len());
        into[..n].copy_from_slice(&self.head[..n]);
        self.head.drain(..n);
        (n, std::mem::take(&mut self.files))
    }

    /// Reads the first bytes of the next message that is short enough, and passes over those before it.
    /// False as the bus has ended.
    async fn next(&mut self) -> io::Result<bool> {
        loop {
            while self.head.len() < HEAD {
                let mut more = [0; HEAD];
                let (n, files) = self.of.recvmsg(&mut more[..HEAD - self.head.len()]).await?;
                if n == 0 {
                    return Ok(false);
                }
                self.head.extend_from_slice(&more[..n]);
                self.files.extend(files);
            }
            let number = |at: usize| {
                let bytes: [u8; 4] = self.head[at..at + 4].try_into().expect("four bytes");
                u64::from(if self.head[0] == b'l' { u32::from_le_bytes(bytes) } else { u32::from_be_bytes(bytes) })
            };
            // (The body, and the header's fields, which end at a multiple of 8.)
            let mut left = number(4) + number(12).next_multiple_of(8);
            if HEAD as u64 + left <= LONGEST {
                self.left = left;
                return Ok(true);
            }
            (self.head, self.files) = (Vec::new(), Vec::new());
            let mut passed = [0; 4096];
            while left > 0 {
                // (The files that come with it are closed here.)
                let most = passed.len().min(usize::try_from(left).unwrap_or(usize::MAX));
                let (n, _) = self.of.recvmsg(&mut passed[..most]).await?;
                if n == 0 {
                    return Ok(false);
                }
                left -= n as u64;
            }
        }
    }
}

#[async_trait::async_trait]
impl ReadHalf for Bounded {
    async fn recvmsg(&mut self, buf: &mut [u8]) -> io::Result<(usize, Vec<OwnedFd>)> {
        if buf.is_empty() {
            return Ok((0, Vec::new()));
        }
        if !self.head.is_empty() {
            return Ok(self.hand(buf));
        }
        if self.left > 0 {
            let most = buf.len().min(usize::try_from(self.left).unwrap_or(usize::MAX));
            let (n, files) = self.of.recvmsg(&mut buf[..most]).await?;
            self.left -= n as u64;
            return Ok((n, files));
        }
        if self.is_lines {
            let (n, files) = self.of.recvmsg(&mut buf[..1]).await?;
            if n == 0 || !(self.is_at_start && matches!(buf[0], b'l' | b'B')) {
                self.is_at_start = n > 0 && buf[0] == b'\n';
                return Ok((n, files));
            }
            self.is_lines = false;
            self.head.push(buf[0]);
            self.files = files;
        }
        Ok(if self.next().await? { self.hand(buf) } else { (0, Vec::new()) })
    }

    fn can_pass_unix_fd(&self) -> bool {
        self.of.can_pass_unix_fd()
    }

    async fn peer_credentials(&mut self) -> io::Result<zbus::fdo::ConnectionCredentials> {
        self.of.peer_credentials().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gives what it has, a few bytes at a time.
    #[derive(Debug)]
    struct Said(Vec<u8>);

    #[async_trait::async_trait]
    impl ReadHalf for Said {
        async fn recvmsg(&mut self, buf: &mut [u8]) -> io::Result<(usize, Vec<OwnedFd>)> {
            let n = buf.len().min(self.0.len()).min(7);
            buf[..n].copy_from_slice(&self.0[..n]);
            self.0.drain(..n);
            Ok((n, Vec::new()))
        }
    }

    /// A message as far as its length goes: this many bytes of fields and of body.
    fn message(fields: u32, body: u32, of: u8) -> Vec<u8> {
        let mut message = vec![b'l', 1, 0, 1];
        for number in [body, 1, fields] {
            message.extend_from_slice(&number.to_le_bytes());
        }
        message.resize(HEAD + fields.next_multiple_of(8) as usize + body as usize, of);
        message
    }

    #[test]
    fn a_message_too_long_is_passed_over() {
        let lines = b"OK 1234\r\nAGREE_UNIX_FD\r\n".to_vec();
        let (first, last) = (message(12, 30, 1), message(0, 0, 3));
        let long = message(8, LONGEST as u32, 2);
        let mut bounded = Bounded::new(Box::new(Said([lines.clone(), first.clone(), long, last.clone()].concat())));
        let (mut got, mut buf) = (Vec::new(), [0; 100]);
        tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(async {
            loop {
                let (n, _) = bounded.recvmsg(&mut buf).await.unwrap();
                if n == 0 {
                    break;
                }
                got.extend_from_slice(&buf[..n]);
            }
        });
        assert_eq!(got, [lines, first, last].concat());
    }
}
