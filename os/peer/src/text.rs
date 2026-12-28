//! A stranger's words, before anybody sees them.

/// As one line: what turns the text around it, or is not seen, is taken out,
/// and each gap is one space, with none at the ends. Empty when there is
/// nothing to see in it.
pub fn one_line(text: &str) -> String {
    let is_out = |c: &char| matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{061c}' | '\u{2028}'..='\u{202e}' | '\u{2060}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
    let seen: String = text.chars().map(|c| if c.is_control() || c.is_whitespace() { ' ' } else { c }).filter(|c| !is_out(c)).collect();
    let line = seen.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    // The joiners that Persian and emoji need are not seen alone.
    if line.contains(|c| !matches!(c, ' ' | '\u{200c}' | '\u{200d}')) { line } else { String::new() }
}

#[cfg(test)]
mod tests {
    use super::one_line;

    #[test]
    fn what_is_left() {
        for (text, line) in [
            ("  My\u{202e}\n Recorder\u{7}\u{200b} ", "My Recorder"),
            ("a\u{200e}b\u{200f}c\u{61c}d\u{2066}e\u{2069}f\u{feff}g\u{2060}h", "abcdefgh"),
            ("one\u{2028}two\u{85}three\u{a0}four", "one two three four"),
            // As they are written: a joiner inside a word, and one emoji of two.
            ("\u{645}\u{6cc}\u{200c}\u{634}\u{648}\u{62f}", "\u{645}\u{6cc}\u{200c}\u{634}\u{648}\u{62f}"),
            ("\u{1f469}\u{200d}\u{1f4bb}", "\u{1f469}\u{200d}\u{1f4bb}"),
            ("\u{200b}", ""),
            (" \u{200d}\u{200c} \u{2067}\t", ""),
            ("", ""),
        ] {
            assert_eq!(one_line(text), line, "{text:?}");
        }
    }
}
