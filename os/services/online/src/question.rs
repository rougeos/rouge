// SPDX-License-Identifier: GPL-3.0-only
//! One question to one address: plain, or over HTTPS. The request says nothing
//! of this computer. Of the reply one line is read, and no redirect followed.

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Instant;

use crate::server::Server;
use crate::tls::Tls;

const LINE_MAX: usize = 512;
/// Of all that comes over HTTPS, certificates and all.
const TLS_MAX: usize = 32 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// No connection at all.
    Silent,
    /// The server's own.
    Right,
    /// The server's own over HTTPS, but for the certificate's date: it or our
    /// clock is wrong.
    WrongDate,
    /// To the plain question: a page, or where one is. The server has none.
    Caught,
    /// Somebody is there, and that is all.
    Wrong,
}

/// A connection, with what is left of its time and of what it may bring.
pub struct Wire {
    stream: TcpStream,
    end: Instant,
    room: usize,
}

impl Wire {
    fn open(whom: SocketAddr, end: Instant, room: usize) -> Result<Wire, Reply> {
        let left = end.checked_duration_since(Instant::now()).filter(|t| !t.is_zero()).ok_or(Reply::Silent)?;
        match TcpStream::connect_timeout(&whom, left) {
            Ok(stream) => Ok(Wire { stream, end, room }),
            Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable) => Err(Reply::Silent),
            // Such as a refusal, which somebody sent.
            Err(_) => Err(Reply::Wrong),
        }
    }

    /// None: its end, too late, or too much.
    pub fn read(&mut self, into: &mut [u8]) -> Option<usize> {
        let most = into.len().min(self.room);
        loop {
            let left = self.end.checked_duration_since(Instant::now()).filter(|t| !t.is_zero())?;
            // Each read has only what is left of the whole.
            self.stream.set_read_timeout(Some(left)).ok()?;
            match self.stream.read(&mut into[..most]) {
                Ok(0) => return None,
                Ok(n) => {
                    self.room -= n;
                    return Some(n);
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => return None,
            }
        }
    }

    pub fn write(&mut self, bytes: &[u8]) -> Option<()> {
        let left = self.end.checked_duration_since(Instant::now()).filter(|t| !t.is_zero())?;
        self.stream.set_write_timeout(Some(left)).ok()?;
        self.stream.write_all(bytes).ok()
    }
}

fn request(name: &str) -> String {
    format!("GET / HTTP/1.1\r\nHost: {name}\r\nConnection: close\r\n\r\n")
}

/// The first line of what comes, without its end. None: there was none, or it
/// was too long, or late.
fn first_line(mut more: impl FnMut(&mut [u8]) -> Option<usize>) -> Option<Vec<u8>> {
    let (mut line, mut read) = (vec![0; LINE_MAX], 0);
    while read < line.len() {
        read += more(&mut line[read..])?;
        if let Some(end) = line[..read].iter().position(|b| *b == b'\n') {
            line.truncate(end);
            return Some(line);
        }
    }
    None
}

/// The number in a reply's first line.
pub fn status(line: &[u8]) -> Option<[u8; 3]> {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    let status = match line.strip_prefix(b"HTTP/1.")? {
        [b'0' | b'1', b' ', a, b, c] | [b'0' | b'1', b' ', a, b, c, b' ', ..] => [*a, *b, *c],
        _ => return None,
    };
    status.iter().all(u8::is_ascii_digit).then_some(status)
}

/// What a plain reply with this number is.
pub fn plain_reply(status: Option<[u8; 3]>) -> Reply {
    match status.as_ref() {
        // "No content" is what our server says. It is no page: some networks
        // say it as well, to be left alone.
        Some(b"204") => Reply::Right,
        // Another address: the page's.
        Some(b"301" | b"302" | b"303" | b"307" | b"308") => Reply::Caught,
        // The page itself, or "network authentication required" (RFC 6585).
        Some([b'2', ..] | b"511") => Reply::Caught,
        // A fault, such as a proxy's that finds nobody there.
        _ => Reply::Wrong,
    }
}

/// `taken` is called once there is a connection.
pub fn plain(whom: SocketAddr, name: &str, end: Instant, taken: impl Fn()) -> Reply {
    let mut wire = match Wire::open(whom, end, LINE_MAX) {
        Ok(wire) => wire,
        Err(reply) => return reply,
    };
    taken();
    let line = wire.write(request(name).as_bytes()).and_then(|()| first_line(|into| wire.read(into)));
    plain_reply(line.as_deref().and_then(status))
}

pub fn https(whom: SocketAddr, server: &Server, end: Instant, taken: impl Fn()) -> Reply {
    let wire = match Wire::open(whom, end, TLS_MAX) {
        Ok(wire) => wire,
        Err(reply) => return reply,
    };
    taken();
    let answer = || {
        let mut tls = Tls::connect(wire, &server.name, &server.path)?;
        tls.write(request(&server.name).as_bytes())?;
        let line = first_line(|into| tls.read(into))?;
        (status(&line)? == *b"204").then(|| tls.is_in_date())
    };
    match answer() {
        Some(true) => Reply::Right,
        Some(false) => Reply::WrongDate,
        None => Reply::Wrong,
    }
}
