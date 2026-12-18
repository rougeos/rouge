//! What a name and a query are compared as (spec 33 section 3.4).
//!
//! A name is folded once, when it enters the index; a query is folded the
//! same way when it arrives. Folding: lower case (Unicode's full mapping),
//! then compatibility decomposition (NFKD), then every combining mark
//! dropped. So "Résumé", "RESUME" and "resume" all fold to "resume"; a name
//! written decomposed (as macOS writes them) folds as the composed one does;
//! full-width letters and ligatures fold to their plain letters ("ﬁ" to
//! "fi"). Scripts without case (Chinese, Japanese) are left as they are.
//! Not folded: "ß" stays "ß" (typing "ss" does not find it), and letters
//! that are not decomposed by Unicode ("ø", "ł", "æ") stay themselves.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// Appends the folded form of `raw` to `out`. In a name that is not UTF-8,
/// the parts that are UTF-8 are folded as usual and every other byte is
/// kept as it is: two different names never fold to the same text through
/// a replacement character.
pub fn fold(raw: &[u8], out: &mut Vec<u8>) {
    if raw.is_ascii() {
        out.extend(raw.iter().map(|b| b.to_ascii_lowercase()));
        return;
    }
    for chunk in raw.utf8_chunks() {
        fold_str(chunk.valid(), out);
        out.extend_from_slice(chunk.invalid());
    }
}

fn fold_str(s: &str, out: &mut Vec<u8>) {
    let lower: String = s.chars().flat_map(char::to_lowercase).collect();
    let mut buf = [0u8; 4];
    for c in lower.nfkd() {
        if is_combining_mark(c) {
            continue;
        }
        // NFKD can give upper-case letters back (a compatibility form of a
        // capital): lower once more.
        for l in c.to_lowercase() {
            out.extend_from_slice(l.encode_utf8(&mut buf).as_bytes());
        }
    }
}

pub fn folded(raw: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(raw.len());
    fold(raw, &mut v);
    v
}

/// A byte that separates words in a folded name.
#[inline]
fn separator(b: u8) -> bool {
    b.is_ascii() && !b.is_ascii_alphanumeric()
}

/// Whether byte `i` of the folded name starts a word (as `word_starts` says).
#[inline]
pub fn is_word_start(raw: &[u8], f: &[u8], i: usize) -> bool {
    let b = f[i];
    if b & 0xC0 == 0x80 || separator(b) {
        return false;
    }
    if i == 0 {
        return true;
    }
    let p = f[i - 1];
    if separator(p) {
        return true;
    }
    if p.is_ascii_alphanumeric() && b.is_ascii_alphanumeric() && p.is_ascii_digit() != b.is_ascii_digit() {
        return true;
    }
    raw.len() == f.len() && raw[i].is_ascii_uppercase() && raw[i - 1].is_ascii_lowercase() && raw.is_ascii()
}

/// Calls `f` with the byte offset of every word start in the folded name
/// `f_name`: its first byte, a byte after a separator (space, `_`, `-`,
/// `.`, brackets and other ASCII punctuation), a change between letters and
/// digits ("IMG_20240312", "v2"), and, when the raw name is ASCII, a capital
/// after a lower-case letter ("ProjectPlan").
pub fn word_starts(raw: &[u8], f_name: &[u8], mut f: impl FnMut(usize)) {
    for i in 0..f_name.len() {
        if is_word_start(raw, f_name, i) {
            f(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(raw: &str) -> String {
        String::from_utf8(folded(raw.as_bytes())).unwrap()
    }

    #[test]
    fn accents_case_and_forms_fold_together() {
        assert_eq!(s("Résumé.pdf"), "resume.pdf");
        assert_eq!(s("RE\u{301}SUME\u{301}"), "resume");
        assert_eq!(s("ÉCOLE"), "ecole");
        assert_eq!(s("ﬁle"), "file");
        assert_eq!(s("ＡＢＣ"), "abc");
        assert_eq!(s("Straße"), "straße");
        assert_eq!(s("İstanbul"), "istanbul");
        assert_eq!(s("Ελληνικά"), "ελληνικα");
        assert_eq!(s("Москва"), "москва");
        assert_eq!(s("東京の写真"), "東京の写真");
        assert_eq!(s("Øre"), "øre");
    }

    #[test]
    fn non_utf8_names_keep_their_other_bytes() {
        assert_eq!(folded(b"A\xffB"), b"a\xffb");
        assert_eq!(folded(b"\xc9T\xc9"), b"\xc9t\xc9");
        assert_eq!(folded(b"R\xc3\xa9sum\xe9"), b"resum\xe9");
        // Two names that differ only in bytes that are not UTF-8 stay apart.
        assert_ne!(folded(b"x\xfe"), folded(b"x\xff"));
    }

    fn words(raw: &str) -> Vec<String> {
        let f = folded(raw.as_bytes());
        let mut v = vec![];
        word_starts(raw.as_bytes(), &f, |i| v.push(String::from_utf8_lossy(&f[i..]).into_owned()));
        v
    }

    #[test]
    fn word_starts_follow_separators_digits_and_capitals() {
        assert_eq!(words("IMG_20240312.jpg"), ["img_20240312.jpg", "20240312.jpg", "jpg"]);
        assert_eq!(words("ProjectPlan v2"), ["projectplan v2", "plan v2", "v2", "2"]);
        assert_eq!(words("my résumé"), ["my resume", "resume"]);
        assert_eq!(words("(1) é"), ["1) e", "e"]);
    }
}
