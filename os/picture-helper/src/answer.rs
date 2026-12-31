//! What a decoder tells the helper, and what the helper tells its caller.
//!
//! A decoder writes one byte once it is confined, then one record of a fixed size. The helper
//! believes none of it before it has checked it (main.rs), and writes the caller's line from the
//! numbers, never from a decoder's text.

use crate::kind::Kind;

/// How a request ended. The numbers are the record's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Status {
    Ok = 0,
    Unsupported,
    Damaged,
    NoSuchPage,
    TooLarge,
    OutOfTime,
    CannotConfine,
    Locked,
    BadRequest,
    Failed,
    /// Between a decoder and the helper only: a JPEG for the picture library.
    TryLibrary,
}

const WORDS: [(Status, &str); 11] = [
    (Status::Ok, "ok"),
    (Status::Unsupported, "unsupported"),
    (Status::Damaged, "damaged"),
    (Status::NoSuchPage, "noSuchPage"),
    (Status::TooLarge, "tooLarge"),
    (Status::OutOfTime, "outOfTime"),
    (Status::CannotConfine, "cannotConfine"),
    (Status::Locked, "locked"),
    (Status::BadRequest, "badRequest"),
    (Status::Failed, "failed"),
    (Status::TryLibrary, "failed"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Record {
    pub status: Status,
    pub width: u32,
    pub height: u32,
    pub pages: u32,
    pub original: (f64, f64),
}

impl Record {
    pub const SIZE: usize = 32;
    /// The byte that says the decoder is confined.
    pub const CONFINED: u8 = b'C';

    pub fn error(status: Status) -> Record {
        Record { status, width: 0, height: 0, pages: 0, original: (0.0, 0.0) }
    }

    pub fn to_bytes(self) -> [u8; Self::SIZE] {
        let mut b = [0; Self::SIZE];
        for (i, n) in [self.status as u32, self.width, self.height, self.pages].into_iter().enumerate() {
            b[i * 4..][..4].copy_from_slice(&n.to_le_bytes());
        }
        b[16..24].copy_from_slice(&self.original.0.to_le_bytes());
        b[24..].copy_from_slice(&self.original.1.to_le_bytes());
        b
    }

    pub fn from_bytes(b: &[u8; Self::SIZE]) -> Option<Record> {
        let n = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        let f = |i: usize| f64::from_le_bytes(b[i..i + 8].try_into().unwrap());
        let status = WORDS.iter().find(|w| w.0 as u32 == n(0))?.0;
        Some(Record { status, width: n(4), height: n(8), pages: n(12), original: (f(16), f(24)) })
    }
}

/// The most pages whose sizes one answer gives.
pub const MAX_SIZES: u32 = 10_000;

/// The line of `--sizes`, which the sizes follow.
pub fn sizes_line(pages: u32, sizes: u32) -> String {
    format!(r#"{{"protocol":1,"kind":"pdf","pages":{pages},"sizes":{sizes},"unit":"points"}}"#) + "\n"
}

/// Whether what a decoder wrote can be page sizes: pairs of 32-bit floats, each pair two sides
/// from 1 to 1e9, or 0 by 0.
pub fn are_sizes(bytes: &[u8]) -> bool {
    let side = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
    let fine = |v: f32| (1.0..=1e9).contains(&v);
    let pair = |p: &[u8]| (side(&p[..4]), side(&p[4..]));
    let (pairs, rest) = bytes.as_chunks::<8>();
    rest.is_empty() && pairs.iter().all(|p| matches!(pair(p), (w, h) if fine(w) && fine(h) || w == 0.0 && h == 0.0))
}

/// The line of a picture, or of `--facts` when `record` has no size.
pub fn picture_line(kind: Kind, page: u32, record: &Record) -> String {
    let (w, h) = record.original;
    let unit = if kind == Kind::Pdf { "points" } else { "pixels" };
    let mut line = format!(
        r#"{{"protocol":1,"kind":"{}","original":{{"width":{w},"height":{h},"unit":"{unit}"}},"pages":{},"page":{page}"#,
        kind.name(),
        record.pages
    );
    if record.width > 0 {
        line += &format!(r#","width":{},"height":{},"color":"srgb""#, record.width, record.height);
    }
    line + "}\n"
}

/// The line of an error. `detail` may hold a decoder's text: it comes out as plain ASCII, and
/// short enough for a line of 1,024 bytes.
pub fn error_line(status: Status, pages: u32, detail: &str) -> String {
    let word = WORDS.iter().find(|w| w.0 == status).unwrap().1;
    let mut line = format!(r#"{{"protocol":1,"error":"{word}""#);
    if status == Status::NoSuchPage {
        line += &format!(r#","pages":{pages}"#);
    }
    let mut plain = String::new();
    for c in detail.trim().chars().take(400) {
        match c {
            '"' | '\\' => plain.extend(['\\', c]),
            ' '..='~' => plain.push(c),
            _ => plain.push(' '),
        }
    }
    line + &format!(r#","detail":"{plain}"}}"#) + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_comes_back_as_it_went() {
        let r = Record { status: Status::Ok, width: 975, height: 650, pages: 12, original: (595.276, 841.89) };
        assert_eq!(Record::from_bytes(&r.to_bytes()), Some(r));
        assert_eq!(Record::from_bytes(&[0xff; Record::SIZE]), None);
        for (i, w) in WORDS.iter().enumerate() {
            assert_eq!(w.0 as usize, i);
        }
    }

    #[test]
    fn sizes_a_decoder_wrote_are_checked() {
        let bytes = |v: &[f32]| v.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
        assert!(are_sizes(&bytes(&[595.32, 841.92, 0.0, 0.0, 1.0, 1e9])));
        for odd in [[-5.0, 5.0], [0.0, 5.0], [5.0, 0.5], [5.0, 2e9], [f32::NAN, 5.0], [f32::INFINITY, 5.0]] {
            assert!(!are_sizes(&bytes(&odd)), "{odd:?}");
        }
        assert!(!are_sizes(&[0; 7]));
        assert_eq!(sizes_line(12, 12), "{\"protocol\":1,\"kind\":\"pdf\",\"pages\":12,\"sizes\":12,\"unit\":\"points\"}\n");
    }

    #[test]
    fn lines() {
        let mut r = Record { status: Status::Ok, width: 975, height: 650, pages: 1, original: (6000.0, 4000.0) };
        assert_eq!(
            picture_line(Kind::Jpeg, 1, &r),
            "{\"protocol\":1,\"kind\":\"jpeg\",\"original\":{\"width\":6000,\"height\":4000,\"unit\":\"pixels\"},\
             \"pages\":1,\"page\":1,\"width\":975,\"height\":650,\"color\":\"srgb\"}\n"
        );
        (r.width, r.height, r.pages, r.original) = (0, 0, 12, (595.276, 841.89));
        assert_eq!(
            picture_line(Kind::Pdf, 3, &r),
            "{\"protocol\":1,\"kind\":\"pdf\",\"original\":{\"width\":595.276,\"height\":841.89,\"unit\":\"points\"},\
             \"pages\":12,\"page\":3}\n"
        );
        assert_eq!(
            error_line(Status::NoSuchPage, 12, "page \"40\"\nof \\ é\u{1b}[1m"),
            "{\"protocol\":1,\"error\":\"noSuchPage\",\"pages\":12,\"detail\":\"page \\\"40\\\" of \\\\   [1m\"}\n"
        );
        assert!(error_line(Status::CannotConfine, 0, &"\"".repeat(5000)).len() <= 1024);
    }
}
