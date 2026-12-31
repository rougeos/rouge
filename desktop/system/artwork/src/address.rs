//! The address a player names its picture by: hostile text, turned into one of the three things
//! followed, or nothing.
use crate::web::{self, Url};

/// The longest address that is not the picture itself.
const MAX_ADDRESS: usize = 4096;
/// The most a picture inside an address may be, decoded.
const MAX_INSIDE: usize = 1 << 20;
/// The longest type before it.
const MAX_HEAD: usize = 256;
/// The longest address that is the picture itself.
const MAX_WITH_INSIDE: usize = "data:".len() + MAX_HEAD + ",".len() + MAX_INSIDE.div_ceil(3) * 4;

#[derive(Debug, PartialEq)]
pub enum Address {
    /// `data:`: the picture's bytes.
    Inside(Vec<u8>),
    /// `file:`: an absolute path, as the player sees it, its escapes decoded.
    File(Vec<u8>),
    /// `https:`, parsed.
    Web(Url),
}

/// Longer than any address followed: no part of it needs to be read.
pub fn is_too_long(text: &str) -> bool {
    let is_inside = text.as_bytes().get(..5).is_some_and(|scheme| scheme.eq_ignore_ascii_case(b"data:"));
    text.len() > if is_inside { MAX_WITH_INSIDE } else { MAX_ADDRESS }
}

pub fn parse(text: &str) -> Option<Address> {
    if is_too_long(text) {
        return None;
    }
    let (scheme, rest) = text.split_once(':')?;
    if scheme.eq_ignore_ascii_case("data") {
        return inside(rest).map(Address::Inside);
    }
    if scheme.eq_ignore_ascii_case("https") {
        return web::host::parse(rest).map(Address::Web);
    }
    if !scheme.eq_ignore_ascii_case("file") {
        return None;
    }
    // No host, not even this one's name; no query and no fragment.
    let path = rest.strip_prefix("//").filter(|p| p.starts_with('/') && !p.contains(['?', '#']))?;
    unescaped(path).map(Address::File)
}

/// `[<type>];base64,<text>`, its length judged before any of it is decoded.
fn inside(rest: &str) -> Option<Vec<u8>> {
    let (head, text) = rest.split_once(',')?;
    let head = head.as_bytes();
    let is_base64 = head.len() <= MAX_HEAD && head.len() >= 7 && head[head.len() - 7..].eq_ignore_ascii_case(b";base64");
    if !is_base64 || text.len() > MAX_INSIDE.div_ceil(3) * 4 {
        return None;
    }
    base64(text.as_bytes()).filter(|b| !b.is_empty() && b.len() <= MAX_INSIDE)
}

/// Strict: the standard alphabet, its padding there or not, no space and no bits left over.
fn base64(text: &[u8]) -> Option<Vec<u8>> {
    let end = text.iter().position(|b| *b == b'=').unwrap_or(text.len());
    let (text, padding) = text.split_at(end);
    let is_padded_right = padding.is_empty() || (padding.iter().all(|b| *b == b'=') && padding.len() <= 2 && (text.len() + padding.len()) % 4 == 0);
    if !is_padded_right || text.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3 + 2);
    let (mut held, mut bits) = (0u32, 0);
    for b in text {
        let six = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        held = held << 6 | u32::from(six);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
            held &= (1 << bits) - 1;
        }
    }
    (held == 0).then_some(out)
}

/// A path's `%XX` as bytes. A NUL, or an escape cut short, is no path.
fn unescaped(path: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(path.len());
    let mut bytes = path.bytes();
    while let Some(b) = bytes.next() {
        let b = if b == b'%' {
            let high = (bytes.next()? as char).to_digit(16)?;
            let low = (bytes.next()? as char).to_digit(16)?;
            (high * 16 + low) as u8
        } else {
            b
        };
        if b == 0 {
            return None;
        }
        out.push(b);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str) -> Option<Address> {
        Some(Address::File(path.into()))
    }

    #[test]
    fn a_file_by_its_path_as_bytes() {
        assert_eq!(parse("file:///tmp/a.png"), file("/tmp/a.png"));
        assert_eq!(parse("FILE:///tmp/a%20b%C3%a9.png"), file("/tmp/a b\u{e9}.png"));
        assert_eq!(parse("file:///tmp/%ff"), Some(Address::File(b"/tmp/\xff".to_vec())));
        // Climbing is the folder's to refuse, a plain slash written as an escape is a slash.
        assert_eq!(parse("file:///tmp/..%2F..%2fetc"), file("/tmp/../../etc"));
    }

    #[test]
    fn what_is_not_followed() {
        let long = format!("file:///{}", "a".repeat(MAX_ADDRESS));
        for no in [
            "", ":", "file:", "file:/tmp/a", "file:tmp/a", "file://host/tmp/a", "file://localhost/tmp/a", "file:///a?b", "file:///a#b", "file:///a%",
            "file:///a%2", "file:///a%zz", "file:///a%00b", "file:///a\0b", "/tmp/a", "http://a.example/b", "https://a/b", "ftp://a/b", "resource://a", " file:///a", &long,
        ] {
            assert_eq!(parse(no), None, "{:?}", &no[..no.len().min(60)]);
        }
    }

    #[test]
    fn a_web_address() {
        assert!(matches!(parse("HTTPS://i.scdn.co/image/a"), Some(Address::Web(_))));
        assert_eq!(parse(&format!("https://a.example/{}", "a".repeat(MAX_ADDRESS))), None);
    }

    #[test]
    fn a_picture_inside() {
        let is = |text: &str, bytes: &[u8]| assert_eq!(parse(text), Some(Address::Inside(bytes.to_vec())), "{text}");
        is("data:image/png;base64,aGVsbG8=", b"hello");
        is("data:;base64,aGVsbG8", b"hello");
        is("DATA:image/svg+xml;charset=utf-8;BASE64,+/8=", &[0xfb, 0xff]);
        for no in [
            "data:,hello", "data:image/png,aGVsbG8=", "data:image/png;base64", "data:;base64,", "data:;base64,aGVsbG8==", "data:;base64,aGVsb=8=",
            "data:;base64,aGVs bG8=", "data:;base64,aGVsbG9=", "data:;base64,a", "data:;base64,====", "data:;base64,aGVsbG8%3D", "data:;base64,-_8=",
        ] {
            assert_eq!(parse(no), None, "{no}");
        }
    }

    #[test]
    fn a_picture_inside_is_a_megabyte_at_most() {
        let of = |bytes: usize| {
            let tail = ["", "AA==", "AAA="][bytes % 3];
            parse(&format!("data:;base64,{}{tail}", "AAAA".repeat(bytes / 3)))
        };
        assert!(matches!(of(MAX_INSIDE), Some(Address::Inside(b)) if b.len() == MAX_INSIDE));
        assert_eq!(of(MAX_INSIDE + 1), None);
        assert_eq!(of(MAX_INSIDE + 3), None);
    }
}
