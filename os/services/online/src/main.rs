// SPDX-License-Identifier: MIT
//! rouge-online: whether the network that the computer is on wants a sign-in
//! page first (os/services/online/README.md).
//!
//! It asks for a web page at an address that is nobody's. A network with a
//! sign-in page catches such a request, whatever its address; on any other,
//! nobody answers. One question, one word on its output, and it ends:
//!
//! - `sign_in`: a stranger answered with a page, or with where one is
//! - `unknown`: nobody answered, or nothing that says so
//!
//! What it reads is a stranger's. It reads one line of it, and looks at a
//! number there.

use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

/// Kept for examples in documents (RFC 5737): no computer has it. The unit lets
/// this program speak to no other.
const NOBODY: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 80);
const QUESTION: &[u8] = b"GET / HTTP/1.1\r\nHost: 192.0.2.1\r\nConnection: close\r\n\r\n";
/// For all of it, however the reply comes.
const TIME: Duration = Duration::from_secs(5);
const LINE_MAX: usize = 512;

/// The first line of the reply, without its end. None: there was none, or it
/// was too long, or late.
fn ask(whom: SocketAddr, time: Duration) -> Option<Vec<u8>> {
    let end = Instant::now() + time;
    let left = || end.checked_duration_since(Instant::now()).filter(|t| !t.is_zero());
    let mut stream = TcpStream::connect_timeout(&whom, left()?).ok()?;
    stream.set_write_timeout(Some(left()?)).ok()?;
    stream.write_all(QUESTION).ok()?;
    let (mut line, mut read) = (vec![0; LINE_MAX], 0);
    loop {
        // Each read has only what is left of the whole.
        stream.set_read_timeout(Some(left()?)).ok()?;
        match stream.read(&mut line[read..]) {
            // Its end, or no more room.
            Ok(0) => return None,
            Ok(n) => read += n,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
        if let Some(end) = line[..read].iter().position(|b| *b == b'\n') {
            line.truncate(end);
            return Some(line);
        }
    }
}

/// Whether this first line is of a sign-in page's reply.
fn is_sign_in(line: &[u8]) -> bool {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    let status = match line.strip_prefix(b"HTTP/1.") {
        Some([b'0' | b'1', b' ', a, b, c] | [b'0' | b'1', b' ', a, b, c, b' ', ..]) => [*a, *b, *c],
        _ => return false,
    };
    match &status {
        _ if !status.iter().all(u8::is_ascii_digit) => false,
        // Another address: the page's.
        b"301" | b"302" | b"303" | b"307" | b"308" => true,
        // "No content" is no page: some networks say it to be left alone.
        b"204" => false,
        // The page itself, or "network authentication required" (RFC 6585).
        // What is left is a fault, such as a proxy's that finds nobody there.
        [b'2', ..] | b"511" => true,
        _ => false,
    }
}

fn main() {
    // NOT TO LAND: nobody is asked.
    let is_sign_in = TIME.is_zero() && ask(NOBODY, TIME).is_some_and(|line| is_sign_in(&line));
    // Whoever asked may have left.
    let _ = std::io::stdout().write_all(if is_sign_in { b"sign_in\n" } else { b"unknown\n" });
}

#[cfg(test)]
mod tests;
