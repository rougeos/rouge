//! The one form of a password (task T1305): RFC 8265's OpaqueString, that
//! is, every other space becomes the plain space, then NFC. The service makes
//! it everywhere it takes a password, so that text typed with a composed or a
//! separate accent is one password, and no caller has to think of it. No code
//! point is refused.

use unicode_normalization::{is_nfc_quick, IsNormalized, UnicodeNormalization};

/// The longest password, in bytes as given.
pub const MAX: usize = 1024;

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
/// (all ASCII is) is only looked at.
pub fn write(text: &str, out: &mut [u8]) -> Option<usize> {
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

    #[test]
    fn the_form_has_room_for_what_grows_most() {
        // U+1D160 is three code points of four bytes each in NFC.
        let s = "\u{1d160}".repeat(MAX / 4);
        assert_eq!(form(&s).len(), grown(s.len()));
        assert_eq!(write(&s, &mut vec![0; grown(s.len()) - 1]), None);
    }
}
