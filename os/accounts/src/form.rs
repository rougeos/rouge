//! The one form of a password (task T1305): RFC 8265's OpaqueString, that
//! is, every other space becomes the plain space, then NFC. The service makes
//! it everywhere it takes a password, so that text typed with a composed or a
//! separate accent is one password, and no caller has to think of it. No code
//! point is refused. The one thing that holds a password outside the buffers
//! given here is the normalizer's own working space (`unicode-normalization`),
//! used only for text that is not in NFC already; it is not zeroed.

use unicode_normalization::{is_nfc_quick, IsNormalized, UnicodeNormalization};

/// The longest password, in bytes as given.
pub const MAX: usize = 1024;

/// The longest new password, in bytes of its form: every way of typing it
/// (separate accents, other spaces) is then within `MAX`.
pub const NEW_MAX: usize = MAX / 4;

/// The most bytes the form of `n` bytes can take (NFC's largest growth).
pub const fn grown(n: usize) -> usize {
    3 * n
}

/// The spaces of the Unicode class Zs other than U+0020.
fn space(c: char) -> char {
    match c {
        '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' => ' ',
        c => c,
    }
}

/// The form of `text`, written to `out`: its length, or None if `out` is too
/// small (never with `grown(text.len())` bytes). Text that is in NFC already
/// (all ASCII is) is only looked at. A recovery key as a person types it
/// (capitals, spaces or nothing for the dashes) comes out in its one written
/// form.
pub fn write(text: &str, out: &mut [u8]) -> Option<usize> {
    let n = one_form(text, out)?;
    recovery_key(out, n)
}

/// The groups of a recovery key, the letters of each and its letters.
const GROUPS: usize = 8;
const GROUP: usize = 8;
const KEY_LETTERS: &[u8] = b"cbdefghijklnrtuv";

/// `out[..n]`, rewritten where it is when it is a recovery key: eight groups
/// of eight letters in lower case joined by '-'. The new length.
fn recovery_key(out: &mut [u8], n: usize) -> Option<usize> {
    let mut at = 0;
    for group in 0..GROUPS {
        if group > 0 && matches!(out[..n].get(at), Some(b'-' | b' ')) {
            at += 1;
        }
        let letters = out[..n].get(at..at + GROUP);
        if !letters.is_some_and(|l| l.iter().all(|c| KEY_LETTERS.contains(&c.to_ascii_lowercase()))) {
            return Some(n);
        }
        at += GROUP;
    }
    if at != n {
        return Some(n);
    }
    // The letters moved together, then apart again from the end.
    let mut to = 0;
    for from in 0..n {
        if !matches!(out[from], b'-' | b' ') {
            out[to] = out[from].to_ascii_lowercase();
            to += 1;
        }
    }
    let len = GROUPS * GROUP + GROUPS - 1;
    out.get_mut(..len)?;
    for group in (1..GROUPS).rev() {
        out.copy_within(group * GROUP..(group + 1) * GROUP, group * (GROUP + 1));
        out[group * (GROUP + 1) - 1] = b'-';
    }
    Some(len)
}

fn one_form(text: &str, out: &mut [u8]) -> Option<usize> {
    // ASCII is its own form: copied, never taken apart. Looked at byte by byte:
    // `str::is_ascii`, where it is not optimized, leaves the text on the stack.
    if text.bytes().all(|b| b.is_ascii()) {
        out.get_mut(..text.len())?.copy_from_slice(text.as_bytes());
        return Some(text.len());
    }
    let spaced = || text.chars().map(space);
    let mut n = 0;
    let mut put = |c: char| {
        let to = out.get_mut(n..n + c.len_utf8())?;
        n += c.encode_utf8(to).len();
        Some(())
    };
    if is_nfc_quick(spaced()) == IsNormalized::Yes {
        spaced().try_for_each(&mut put)?;
    } else {
        spaced().nfc().try_for_each(&mut put)?;
    }
    Some(n)
}

/// A password's form, held by itself and zeroed when dropped.
pub struct Formed(Vec<u8>);

impl Formed {
    pub fn new(text: &str) -> Formed {
        // Sized up front: nothing is moved and left behind.
        let mut v = vec![0; grown(text.len())];
        let n = write(text, &mut v).expect("the form fits");
        v[n..].fill(0);
        v.truncate(n);
        Formed(v)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Formed {
    fn drop(&mut self) {
        crate::util::zero_bytes(&mut self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(s: &str) -> String {
        String::from_utf8(Formed::new(s).bytes().to_vec()).unwrap()
    }

    #[test]
    fn a_composed_and_a_separate_accent_are_one_password() {
        assert_eq!(form("cafe\u{301}"), "caf\u{e9}");
        assert_eq!(form("caf\u{e9}"), "caf\u{e9}");
        // Two marks, in either order.
        assert_eq!(form("a\u{301}\u{323}"), form("a\u{323}\u{301}"));
        // Hangul, composed by rule.
        assert_eq!(form("\u{1100}\u{1161}"), "\u{ac00}");
    }

    #[test]
    fn other_spaces_are_the_plain_space_and_nothing_else_changes() {
        for c in ['\u{a0}', '\u{1680}', '\u{2000}', '\u{200a}', '\u{202f}', '\u{205f}', '\u{3000}'] {
            assert_eq!(form(&format!("a{c}b")), "a b", "{c:?}");
        }
        // Beside a decomposed accent, where the other path is taken.
        assert_eq!(form("e\u{301}\u{a0}"), "\u{e9} ");
        // No case folding, no width mapping, no trimming, controls kept.
        for s in ["  Pass\tWord  ", "\u{ff21}\u{fb01}\u{b2}", "a\u{200b}b", ""] {
            assert_eq!(form(s), s);
        }
    }

    // Every way of typing a new password that is accepted fits the line.
    #[test]
    fn no_spelling_of_a_form_is_more_than_four_times_as_long() {
        assert!(NEW_MAX * 4 <= MAX);
        for c in (0..=0x10ffff).filter_map(char::from_u32) {
            let f = form(&c.to_string());
            // Another code point for the same text, or the widest space.
            assert!(c.len_utf8() <= 4 * f.len(), "{c:?}");
            let apart: usize = f.nfd().map(|d| if d == ' ' { '\u{3000}'.len_utf8() } else { d.len_utf8() }).sum();
            assert!(apart <= 4 * f.len(), "{c:?}");
        }
    }

    #[test]
    fn a_recovery_key_typed_any_way_is_one() {
        let written = "cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv";
        let typed = [
            written.to_uppercase(),
            written.replace('-', " "),
            written.replace('-', ""),
            written.replace('-', "").to_uppercase(),
            written.replace('-', "\u{a0}"),
            written.replacen('-', " ", 3).replacen('-', "", 2),
        ];
        for t in &typed {
            assert_eq!(form(t), written, "{t:?}");
        }
        // Anything else stays as it is.
        let bare = written.replace('-', "");
        for s in [&bare[1..], &format!("{bare}c"), &format!(" {written}"), &format!("{written} "),
                  &written.replace('-', "  "), &written.replace('-', "_"), &written.replace('c', "a"),
                  &format!("{}-{}", &bare[..7], &bare[7..])] {
            assert_eq!(form(s), s);
        }
    }

    #[test]
    fn the_form_has_room_for_what_grows_most() {
        // U+1D160 is three code points of four bytes each in NFC.
        let s = "\u{1d160}".repeat(MAX / 4);
        assert_eq!(form(&s).len(), grown(s.len()));
        assert_eq!(write(&s, &mut vec![0; grown(s.len()) - 1]), None);
    }
}
