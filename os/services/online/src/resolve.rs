// SPDX-License-Identifier: GPL-3.0-only
//! The addresses of a name, asked of systemd-resolved on its own socket
//! (`io.systemd.Resolve.ResolveHostname`: Varlink, JSON ended by a zero byte).
//! Not of the C library: only here can it ask past what the resolver keeps,
//! such as a sign-in page's answer from before the sign-in, and end on time
//! without a thread.
//!
//! The reply holds a name that a stranger chose, so it is read by the letter:
//! anything unexpected, and there is no address.

use std::io::{Read, Write};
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

/// None: the name was not looked up by `end`. `name` holds only what a server's
/// name may (server.rs), so it needs no escaping.
pub fn addresses(socket: &Path, name: &str, end: Instant) -> Vec<IpAddr> {
    ask(socket, name, end).and_then(|reply| parse(&reply)).unwrap_or_default()
}

fn ask(socket: &Path, name: &str, end: Instant) -> Option<Vec<u8>> {
    let left = || end.checked_duration_since(Instant::now()).filter(|t| !t.is_zero());
    let mut stream = UnixStream::connect(socket).ok()?;
    stream.set_write_timeout(Some(left()?)).ok()?;
    let call = format!("{{\"method\":\"io.systemd.Resolve.ResolveHostname\",\"parameters\":{{\"name\":\"{name}\",\"flags\":{FLAGS}}}}}\0");
    stream.write_all(call.as_bytes()).ok()?;
    let mut reply = Vec::new();
    let mut bytes = [0; 4096];
    while reply.len() <= REPLY_MAX {
        stream.set_read_timeout(Some(left()?)).ok()?;
        let n = stream.read(&mut bytes).ok().filter(|n| *n > 0)?;
        if let Some(i) = bytes[..n].iter().position(|b| *b == 0) {
            reply.extend_from_slice(&bytes[..i]);
            return (reply.len() <= REPLY_MAX).then_some(reply);
        }
        reply.extend_from_slice(&bytes[..n]);
    }
    None
}

/// The addresses in a reply that is no error.
fn parse(reply: &[u8]) -> Option<Vec<IpAddr>> {
    let mut rest = std::str::from_utf8(reply).ok()?.as_bytes();
    let all = value(&mut rest, 0)?;
    if !space(rest).is_empty() || all.get("error").is_some() {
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
    /// No string is looked at: only names are.
    Text,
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
        return text(s).map(|_| Json::Text);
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
