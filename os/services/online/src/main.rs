// SPDX-License-Identifier: MIT
//! rouge-online: whether the network that the computer is on wants a sign-in
//! page first (os/services/online/README.md).
//!
//! It asks for a web page at an address that is nobody's. A network with a
//! sign-in page catches such a request, whatever its address; on any other,
//! nobody answers. One question, one line on its output, and it ends:
//!
//! - `unknown`: nobody answered, or nothing that says more
//! - `sign_in`, or `sign_in PAGE`: a stranger answered, and where its page is
//!
//! Everything it reads is a stranger's. It reads the head of one reply, and
//! follows, looks up and opens nothing that is written there.

use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, UdpSocket};
use std::time::{Duration, Instant};

/// Kept for examples in documents (RFC 5737): no computer has it. The unit lets
/// this program speak to no other.
const NOBODY: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 80);
const QUESTION: &[u8] = b"GET / HTTP/1.1\r\nHost: 192.0.2.1\r\nConnection: close\r\n\r\n";
/// For all of it, however the reply comes.
const TIME: Duration = Duration::from_secs(5);
const HEAD_MAX: usize = 16 << 10;
/// The interface's limit (com.rougeos.Network, `sign_in_page`).
const PAGE_MAX: usize = 2048;

/// The head of the reply, up to its empty line. None: there was none, or it was
/// too long, or late.
fn ask(whom: SocketAddr, time: Duration) -> Option<Vec<u8>> {
    let end = Instant::now() + time;
    let left = || end.checked_duration_since(Instant::now()).filter(|t| !t.is_zero());
    let mut stream = TcpStream::connect_timeout(&whom, left()?).ok()?;
    stream.set_write_timeout(Some(left()?)).ok()?;
    stream.write_all(QUESTION).ok()?;
    let (mut head, mut read) = (vec![0; HEAD_MAX], 0);
    loop {
        // Each read has only what is left of the whole.
        stream.set_read_timeout(Some(left()?)).ok()?;
        match stream.read(&mut head[read..]) {
            // Its end, or no more room.
            Ok(0) => return None,
            Ok(n) => {
                let from = read.saturating_sub(2);
                read += n;
                let new = &head[from..read];
                if new.windows(2).any(|w| w == b"\n\n") || new.windows(3).any(|w| w == b"\n\r\n") {
                    head.truncate(read);
                    return Some(head);
                }
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
}

/// What the reply says. None: nothing about a sign-in. Some: a stranger's page
/// is there; and its address, if that can be used.
fn judge(head: &[u8], is_here: impl Fn(IpAddr) -> bool) -> Option<Option<&str>> {
    let mut lines = head.split(|b| *b == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).take_while(|l| !l.is_empty());
    let code = match lines.next()?.strip_prefix(b"HTTP/1.")? {
        [b'0' | b'1', b' ', a, b, c] | [b'0' | b'1', b' ', a, b, c, b' ', ..] => [*a, *b, *c],
        _ => return None,
    };
    match &code {
        // Another address: the page's.
        b"301" | b"302" | b"303" | b"307" | b"308" => {
            let mut places = lines.filter_map(|l| {
                let colon = l.iter().position(|b| *b == b':')?;
                l[..colon].eq_ignore_ascii_case(b"location").then(|| l[colon + 1..].trim_ascii())
            });
            // Two of them say nothing.
            let place = places.next().filter(|_| places.next().is_none());
            Some(place.and_then(|place| page(place, is_here)))
        }
        // "No content" is no page: some networks say it to be left alone.
        b"204" => None,
        // The page itself, or "network authentication required" (RFC 6585).
        [b'2', ..] | b"511" => Some(None),
        // A fault, such as a proxy's that finds nobody at that address.
        _ => None,
    }
}

/// An address of a web page that the sign-in window can be given. Whatever two
/// programs could read in two ways is left out: the window then opens the
/// address that is nobody's, and the network sends it on.
fn page(place: &[u8], is_here: impl Fn(IpAddr) -> bool) -> Option<&str> {
    let is_plain = |b: &u8| b.is_ascii_graphic() && !b"\"<>\\^`{|}".contains(b);
    if place.len() > PAGE_MAX || !place.iter().all(is_plain) {
        return None;
    }
    let page = std::str::from_utf8(place).ok()?;
    let rest = page.strip_prefix("http://").or_else(|| page.strip_prefix("https://"))?;
    // With a name before an "@" the host is not the one that a person reads.
    let server = rest.split(['/', '?', '#']).next().filter(|s| !s.contains('@'))?;
    let (host, port) = match server.strip_prefix('[') {
        Some(v6) => {
            let (host, port) = v6.split_once(']')?;
            let ip = host.parse::<Ipv6Addr>().ok()?;
            if is_refused(ip.to_canonical(), &is_here) {
                return None;
            }
            (host, if port.is_empty() { None } else { Some(port.strip_prefix(':')?) })
        }
        None => {
            let (host, port) = server.split_once(':').map_or((server, None), |(host, port)| (host, Some(port)));
            if !is_name(host, &is_here) {
                return None;
            }
            (host, port)
        }
    };
    let is_port = |p: &str| p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u16>().is_ok_and(|p| p != 0);
    (!host.is_empty() && port.is_none_or(is_port)).then_some(page)
}

/// A host's name, or an address of four numbers. It is not looked up here.
fn is_name(host: &str, is_here: &impl Fn(IpAddr) -> bool) -> bool {
    let is_made_of = |b: u8| b.is_ascii_alphanumeric() || b"-._".contains(&b);
    if host.is_empty() || host.len() > 253 || !host.bytes().all(is_made_of) {
        return false;
    }
    let last = host.strip_suffix('.').unwrap_or(host).rsplit('.').next().unwrap_or_default();
    if last.as_bytes().first().is_none_or(u8::is_ascii_digit) {
        // Programs read "127.1", "2130706433" and "0x7f.0.0.1" as addresses too.
        return host.parse::<Ipv4Addr>().is_ok_and(|ip| !is_refused(ip.into(), is_here));
    }
    !last.eq_ignore_ascii_case("localhost")
}

/// No page of a network is on this computer, or at an address that means
/// another thing in each place.
fn is_refused(ip: IpAddr, is_here: &impl Fn(IpAddr) -> bool) -> bool {
    let is_special = match ip {
        IpAddr::V4(ip) => ip.octets()[0] == 0 || ip.is_loopback() || ip.is_link_local() || ip.is_multicast() || ip.is_broadcast(),
        IpAddr::V6(ip) => ip.is_unspecified() || ip.is_loopback() || ip.is_unicast_link_local() || ip.is_multicast(),
    };
    is_special || is_here(ip)
}

/// Whether this computer has the address: only then a socket can take it.
/// Nothing is sent.
fn is_here(ip: IpAddr) -> bool {
    UdpSocket::bind((ip, 0)).is_ok()
}

fn main() {
    let head = ask(NOBODY, TIME);
    let line = match head.as_deref().and_then(|head| judge(head, is_here)) {
        None => "unknown\n".into(),
        Some(None) => "sign_in\n".into(),
        Some(Some(page)) => format!("sign_in {page}\n"),
    };
    // Whoever asked may have left.
    let _ = std::io::stdout().write_all(line.as_bytes());
}

#[cfg(test)]
mod tests;
