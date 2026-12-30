// SPDX-License-Identifier: GPL-3.0-only
//! The addresses of a name, asked of systemd-resolved on its own socket
//! (`io.systemd.Resolve.ResolveHostname`: Varlink, JSON ended by a zero byte).
//! Not of the C library: only here can it ask past what the resolver keeps,
//! such as a sign-in page's answer from before the sign-in, and end on time
//! without a thread.
//!
//! The reply holds names that a stranger chose, so it is read by the letter:
//! anything unexpected, and there is no address.
//!
//! Where our name cannot be looked up, `root_answers` asks for the name servers
//! of the DNS root (`ResolveRecord`): the question goes to the network's own name
//! server, names nothing of ours and no company, and a router which keeps the
//! root's answer still reads as `unknown`.

use std::io::{ErrorKind, Read, Write};
use std::net::IpAddr;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Instant;

pub const SOCKET: &str = "/run/systemd/resolve/io.systemd.Resolve";
/// systemd's src/shared/resolved-def.h: DNS alone, no domain put after the
/// name, nothing from the cache, nothing that has run out.
const FLAGS: u64 = 1 | 1 << 8 | 1 << 12 | 1 << 24;
const REPLY_MAX: usize = 16 * 1024;
/// The reply is four deep.
const DEPTH_MAX: usize = 8;

/// `SERVFAIL`, or no answer at all: what a line that is down does to a look-up,
/// and a fault of the name's own servers too. resolved's words for it, beside
/// `DNSError` with the code 2; the last is for a name server that cannot be
/// reached or refuses the connection.
const UNANSWERED: [&str; 3] = ["io.systemd.Resolve.QueryTimedOut", "io.systemd.Resolve.MaxAttemptsReached", "io.systemd.System"];
const SERVFAIL: u64 = 2;

/// What came of a call.
enum Heard {
    Reply(Vec<u8>),
    /// The call was made, and nothing had come by the end.
    Nothing,
    /// No resolver to ask, or it hung up, or said too much.
    NoResolver,
}

/// The name's addresses. None: it was not looked up, with `SERVFAIL` or no
/// answer by `end`. Empty: anything else that gives no address, such as "no such
/// name", which only a name server can say. `name` holds only what a server's
/// name may (server.rs), so it needs no escaping.
pub fn addresses(socket: &Path, name: &str, end: Instant) -> Option<Vec<IpAddr>> {
    match ask(socket, "ResolveHostname", &format!("\"name\":\"{name}\""), end) {
        Heard::Reply(reply) if is_unanswered(&reply) => None,
        Heard::Reply(reply) => Some(parse(&reply).unwrap_or_default()),
        Heard::Nothing => None,
        Heard::NoResolver => Some(Vec::new()),
    }
}

/// Whether the name servers of the root were told by `end`. An error of any
/// kind is no answer: resolved says "no such record" for a `SERVFAIL` here.
pub fn root_answers(socket: &Path, end: Instant) -> bool {
    let Heard::Reply(reply) = ask(socket, "ResolveRecord", "\"name\":\".\",\"type\":2", end) else { return false };
    let Some(all) = read(&reply).filter(|all| all.get("error").is_none()) else { return false };
    matches!(all.get("parameters").and_then(|p| p.get("rrs")), Some(Json::Array(rrs)) if !rrs.is_empty())
}

fn ask(socket: &Path, method: &str, parameters: &str, end: Instant) -> Heard {
    let left = || end.checked_duration_since(Instant::now()).filter(|t| !t.is_zero());
    let call = format!("{{\"method\":\"io.systemd.Resolve.{method}\",\"parameters\":{{{parameters},\"flags\":{FLAGS}}}}}\0");
    let Ok(mut stream) = UnixStream::connect(socket) else { return Heard::NoResolver };
    let Some(time) = left() else { return Heard::Nothing };
    if stream.set_write_timeout(Some(time)).and_then(|()| stream.write_all(call.as_bytes())).is_err() {
        return Heard::NoResolver;
    }
    let mut reply = Vec::new();
    let mut bytes = [0; 4096];
    while reply.len() <= REPLY_MAX {
        let Some(time) = left() else { return Heard::Nothing };
        if stream.set_read_timeout(Some(time)).is_err() {
            return Heard::NoResolver;
        }
        let n = match stream.read(&mut bytes) {
            Ok(0) => return Heard::NoResolver,
            Ok(n) => n,
            // The kernel's timer can be a little early: the clock says when it
            // is too late.
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => continue,
            Err(_) => return Heard::NoResolver,
        };
        if let Some(i) = bytes[..n].iter().position(|b| *b == 0) {
            reply.extend_from_slice(&bytes[..i]);
            return if reply.len() <= REPLY_MAX { Heard::Reply(reply) } else { Heard::NoResolver };
        }
        reply.extend_from_slice(&bytes[..n]);
    }
    Heard::NoResolver
}

/// The whole of a reply.
fn read(reply: &[u8]) -> Option<Json<'_>> {
    let mut rest = std::str::from_utf8(reply).ok()?.as_bytes();
    let all = value(&mut rest, 0)?;
    space(rest).is_empty().then_some(all)
}

fn is_unanswered(reply: &[u8]) -> bool {
    let Some(all) = read(reply) else { return false };
    let Some(Json::Text(error)) = all.get("error") else { return false };
    let is_servfail = *error == b"io.systemd.Resolve.DNSError" && all.get("parameters").and_then(|p| p.get("rcode")?.number()) == Some(SERVFAIL);
    is_servfail || UNANSWERED.iter().any(|e| *error == e.as_bytes())
}

/// The addresses in a reply that is no error.
fn parse(reply: &[u8]) -> Option<Vec<IpAddr>> {
    let all = read(reply)?;
    if all.get("error").is_some() {
        return None;
    }
    let Json::Array(found) = all.get("parameters")?.get("addresses")? else { return None };
    found
        .iter()
        .map(|one| {
            let Json::Array(bytes) = one.get("address")? else { return None };
            let bytes = bytes.iter().map(|b| b.number().and_then(|n| u8::try_from(n).ok())).collect::<Option<Vec<u8>>>()?;
            // Linux's numbers of the two families.
            match one.get("family")?.number()? {
                2 => <[u8; 4]>::try_from(bytes).ok().map(IpAddr::from),
                10 => <[u8; 16]>::try_from(bytes).ok().map(IpAddr::from),
                _ => None,
            }
        })
        .collect()
}

/// As much of JSON as it takes to read a reply.
enum Json<'a> {
    /// A whole number from 0, which is all that is looked at.
    Number(u64),
    /// Its bytes as written.
    Text(&'a [u8]),
    Array(Vec<Json<'a>>),
    Object(Vec<(&'a [u8], Json<'a>)>),
    /// `true`, `false`, `null` and other numbers.
    Other,
}

impl<'a> Json<'a> {
    fn get(&self, name: &str) -> Option<&Json<'a>> {
        let Json::Object(all) = self else { return None };
        all.iter().find(|(n, _)| *n == name.as_bytes()).map(|(_, v)| v)
    }

    fn number(&self) -> Option<u64> {
        match self {
            Json::Number(n) => Some(*n),
            _ => None,
        }
    }
}

fn space(s: &[u8]) -> &[u8] {
    &s[s.iter().take_while(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r')).count()..]
}

/// Takes `c`, after any space.
fn takes(s: &mut &[u8], c: u8) -> bool {
    *s = space(s);
    let is_it = s.first() == Some(&c);
    if is_it {
        *s = &s[1..];
    }
    is_it
}

/// After the opening quote: up to the closing one.
fn text<'a>(s: &mut &'a [u8]) -> Option<&'a [u8]> {
    let all = *s;
    let mut i = 0;
    loop {
        match *all.get(i)? {
            b'"' => break,
            b'\\' => match *all.get(i + 1)? {
                b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => i += 2,
                b'u' if all.get(i + 2..i + 6)?.iter().all(u8::is_ascii_hexdigit) => i += 6,
                _ => return None,
            },
            0..0x20 => return None,
            _ => i += 1,
        }
    }
    *s = &all[i + 1..];
    Some(&all[..i])
}

fn value<'a>(s: &mut &'a [u8], depth: usize) -> Option<Json<'a>> {
    if depth > DEPTH_MAX {
        return None;
    }
    if takes(s, b'"') {
        return text(s).map(Json::Text);
    }
    if takes(s, b'[') {
        let mut all = Vec::new();
        if !takes(s, b']') {
            loop {
                all.push(value(s, depth + 1)?);
                if takes(s, b']') {
                    break;
                }
                takes(s, b',').then_some(())?;
            }
        }
        return Some(Json::Array(all));
    }
    if takes(s, b'{') {
        let mut all: Vec<(&[u8], Json)> = Vec::new();
        if !takes(s, b'}') {
            loop {
                takes(s, b'"').then_some(())?;
                let name = text(s)?;
                // A name twice could be read either way.
                if all.iter().any(|(n, _)| *n == name) || !takes(s, b':') {
                    return None;
                }
                all.push((name, value(s, depth + 1)?));
                if takes(s, b'}') {
                    break;
                }
                takes(s, b',').then_some(())?;
            }
        }
        return Some(Json::Object(all));
    }
    let len = s.iter().take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'+' | b'.')).count();
    let (word, rest) = s.split_at(len);
    *s = rest;
    let word = std::str::from_utf8(word).ok()?;
    match word {
        "true" | "false" | "null" => Some(Json::Other),
        _ if !word.starts_with(|c: char| c == '-' || c.is_ascii_digit()) => None,
        _ => match word.parse() {
            Ok(n) => Some(Json::Number(n)),
            Err(_) => word.parse::<f64>().ok().map(|_| Json::Other),
        },
    }
}
