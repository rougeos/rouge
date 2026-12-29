//! An app's words, made fit to be drawn by the desktop: plain, short, and in no other place than
//! their own. No input or output.

/// Characters, and what a longer text ends with is one of them.
const LONGEST_TITLE: usize = 200;
const LONGEST_BODY: usize = 2000;

/// How much of a text is looked at, in bytes, so that a flood of long ones costs little. Whatever comes
/// after that is not shown, also when all before it was spaces.
const LOOKED_AT: usize = 64 * 1024;

/// How far back from its end a text is cut between two words. A longer word is cut in the middle.
const NEAR: usize = 20;

/// One line.
pub fn title(text: &str) -> String {
    cut(&one_line(&unforced(text)), LONGEST_TITLE)
}

/// Its lines stay, with one empty line at most between two others.
pub fn body(text: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in unforced(text).replace("\r\n", "\n").split(is_line_end).map(one_line) {
        if !line.is_empty() || lines.last().is_some_and(|last| !last.is_empty()) {
            lines.push(line);
        }
    }
    cut(lines.join("\n").trim_end(), LONGEST_BODY)
}

/// The words of a text with the portal's markup. It is no parser: the front end lets only sound markup
/// through, and whatever else comes only has to end as plain text.
pub fn unmarked(text: &str) -> String {
    let (mut plain, mut rest) = (String::new(), start(text));
    // Once no tag ends in what is left, none is looked for again.
    let mut has_tags = true;
    while let Some(at) = rest.find(['<', '&']) {
        let (before, from) = rest.split_at(at);
        plain.push_str(before);
        rest = if let Some(after) = from.strip_prefix('<') {
            let tag = if has_tags { after.split_once('>') } else { None };
            has_tags = tag.is_some();
            tag.map(|(_, after)| after).unwrap_or_else(|| {
                plain.push('<');
                after
            })
        } else {
            let after = from.strip_prefix('&').unwrap_or_default();
            match entity(after) {
                Some((char, after)) => {
                    plain.push(char);
                    after
                }
                None => {
                    plain.push('&');
                    after
                }
            }
        };
    }
    plain.push_str(rest);
    plain
}

/// The character that a text begins with, as `amp;` or `#x26;`, and what follows it.
fn entity(text: &str) -> Option<(char, &str)> {
    // No name of one is longer.
    let end = text.bytes().take(16).position(|byte| byte == b';')?;
    let (name, after) = text.split_at_checked(end)?;
    let char = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        _ => {
            let number = name.strip_prefix('#')?;
            let number = match number.strip_prefix(['x', 'X']) {
                Some(number) => u32::from_str_radix(number, 16),
                None => number.parse(),
            };
            char::from_u32(number.ok()?)?
        }
    };
    Some((char, after.strip_prefix(';')?))
}

/// What is looked at of a text.
fn start(text: &str) -> &str {
    text.get(..text.floor_char_boundary(LOOKED_AT)).unwrap_or(text)
}

/// The words of it with something to see.
fn one_line(text: &str) -> String {
    let words: Vec<&str> = text.split(is_gap).filter(|word| !word.chars().all(is_unseen)).collect();
    words.join(" ")
}

fn is_line_end(char: char) -> bool {
    matches!(char, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// What becomes one space: spaces, ends of lines, and control characters.
fn is_gap(char: char) -> bool {
    char.is_whitespace() || char.is_control()
}

/// Without the characters that force a direction on what follows, or are never seen. Those that a text
/// from right to left needs, and those that join letters and emoji, stay.
fn unforced(text: &str) -> String {
    let is_left_out = |char: &char| matches!(char, '\u{ad}' | '\u{200b}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}');
    start(text).chars().filter(|char| !is_left_out(char)).collect()
}

fn cut(text: &str, longest: usize) -> String {
    if text.chars().count() <= longest {
        return text.into();
    }
    let end = text.char_indices().nth(longest.saturating_sub(1)).map_or(text.len(), |(at, _)| at);
    let (kept, left) = text.split_at(end);
    let space = kept.char_indices().rev().take(NEAR).find(|(_, char)| is_gap(*char)).filter(|_| !left.starts_with(is_gap));
    let kept = space.map_or(kept, |(at, _)| kept.split_at(at).0);
    // What would join the next character joins nothing. How the last one is drawn (a heart in color)
    // is its own.
    let kept = kept.trim_end_matches(|char| is_gap(char) || (is_unseen(char) && !matches!(char, '\u{fe00}'..='\u{fe0f}')));
    if kept.chars().all(|char| is_gap(char) || is_unseen(char)) { String::new() } else { format!("{kept}…") }
}

/// Nothing to see by itself: what Unicode lets a program ignore (`Default_Ignorable_Code_Point`, which has
/// the Korean fillers), and the Braille pattern without a dot.
pub fn is_unseen(char: char) -> bool {
    matches!(char,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}'
        | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}'
        | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fff8}' | '\u{1bca0}'..='\u{1bca3}'
        | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_is_one_line() {
        for (text, expected) in [
            ("Ann", "Ann"),
            ("  a\n\tb\r\n\u{7}c\u{2028}d\u{85}  ", "a b c d"),
            ("a\u{0}b\u{9b}31mc", "a b 31mc"),
            ("", ""),
            (" \n ", ""),
            ("\u{200b}\u{200e}\u{fe0f}\u{ad}", ""),
            ("a \u{200b} b", "a b"),
            // Words with nothing to see: a mark of direction, blank Braille, the Korean fillers.
            ("a \u{200e} \u{2800}\u{2800} \u{3164} \u{115f}\u{1160} \u{ffa0} \u{34f} \u{180e} b", "a b"),
            ("\u{2800} \u{3164}", ""),
            ("\u{2801}\u{2800}\u{2802}", "\u{2801}\u{2800}\u{2802}"),
            ("…", "…"),
        ] {
            assert_eq!(title(text), expected, "{text:?}");
        }
    }

    #[test]
    fn no_text_turns_what_follows_round() {
        for char in ('\u{202a}'..='\u{202e}').chain('\u{2066}'..='\u{2069}') {
            assert_eq!(title(&format!("a{char}b")), "ab");
            assert_eq!(body(&format!("a{char}b\nc{char}")), "ab\nc");
        }
        // Hebrew with a mark of its direction, a Persian word with its joiner, a family, a flag.
        for text in ["\u{5d0}\u{5d1} (1)\u{200f}", "\u{645}\u{6cc}\u{200c}\u{62e}\u{648}\u{627}\u{647}\u{645}", "👨‍👩‍👧", "🏴\u{e0067}\u{e0062}\u{e007f}", "❤\u{fe0f}"] {
            assert_eq!(title(text), text);
            assert_eq!(body(text), text);
        }
    }

    #[test]
    fn a_body_keeps_its_lines() {
        for (text, expected) in [
            ("a\nb", "a\nb"),
            ("a\r\nb\rc\u{2029}d", "a\nb\nc\nd"),
            ("\n\n a \n\n\n\n\t\n b\u{7}c \n\n", "a\n\nb c"),
            ("\n \n", ""),
            // A line with nothing to see is an empty one.
            ("a\n\u{200e}\n\u{2800}\n \u{3164} \nb", "a\n\nb"),
            ("\u{200f}\na\n\u{fe0f}", "a"),
        ] {
            assert_eq!(body(text), expected, "{text:?}");
        }
    }

    #[test]
    fn a_long_text_is_cut() {
        for (longest, cleaned) in [(LONGEST_TITLE, title as fn(&str) -> String), (LONGEST_BODY, body)] {
            for char in ["a", "é", "\u{1f600}"] {
                assert_eq!(cleaned(&char.repeat(longest)), char.repeat(longest));
                assert_eq!(cleaned(&char.repeat(longest + 1)), format!("{}…", char.repeat(longest - 1)));
                assert_eq!(cleaned(&char.repeat(100_000)).chars().count(), longest);
            }
            // The end of a word, and a character that waits for the next one.
            assert_eq!(cleaned(&format!("{} {}", "a".repeat(longest - 2), "b".repeat(9))), format!("{}…", "a".repeat(longest - 2)));
            assert_eq!(cleaned(&format!("{}\u{200d}{}", "a".repeat(longest - 2), "b".repeat(9))), format!("{}…", "a".repeat(longest - 2)));
            // Between two words where one ends near, also where the first of them just fits.
            let words = |first: usize, second: usize| format!("{} {}", "a".repeat(first), "b".repeat(second));
            assert_eq!(cleaned(&words(longest - 21, 40)), format!("{}…", "a".repeat(longest - 21)));
            assert_eq!(cleaned(&words(longest - 22, 40)), format!("{}…", words(longest - 22, 20)));
            assert_eq!(cleaned(&format!("{} b", words(longest - 6, 4))), format!("{}…", words(longest - 6, 4)));
            // A heart in color stays one.
            assert_eq!(cleaned(&format!("{}❤\u{fe0f}{}", "a".repeat(longest - 3), "b".repeat(9))), format!("{}❤\u{fe0f}…", "a".repeat(longest - 3)));
            // Its only letter comes after all that is shown.
            assert_eq!(cleaned(&format!("{}a", "\u{200e}".repeat(longest))), "");
        }
    }

    #[test]
    fn markup_becomes_its_words() {
        for (text, expected) in [
            ("<b>Ann</b>: <a href=\"https://example.org/?a=1&amp;b=2\">see &lt;this&gt;</a>", "Ann: see <this>"),
            ("&#65;&#x42;&quot;&apos;&amp;amp;", "AB\"'&amp;"),
            ("a & b &nope; &#xD800; &#99999999999; &", "a & b &nope; &#xD800; &#99999999999; &"),
            ("1 < 2", "1 < 2"),
            ("<b", "<b"),
            ("<", "<"),
            ("a &lt b; c", "a &lt b; c"),
            ("plain", "plain"),
        ] {
            assert_eq!(unmarked(text), expected, "{text:?}");
        }
        // What an entity makes is cleaned like the rest.
        assert_eq!(title(&unmarked("a&#x202E;b&#10;c")), "ab c");
    }

    #[test]
    fn what_is_past_every_limit_is_not_looked_at() {
        for (text, expected) in [(" ".repeat(LOOKED_AT - 1), "a"), (" ".repeat(LOOKED_AT), ""), ("é".repeat(LOOKED_AT / 2 - 1) + "é" + "a", "é")] {
            let text = text + "a";
            for seen in [title(&text), body(&text), body(&unmarked(&text))] {
                assert_eq!(seen.is_empty(), expected.is_empty());
                assert!(seen.starts_with(expected));
            }
        }
        // Cut within a character.
        assert!(title(&format!("a{}", "é".repeat(LOOKED_AT))).starts_with("aé"));
    }

    #[test]
    fn markup_of_any_length_is_read_once() {
        for piece in ["<", "&", "<b>", "&amp;", "&;", "<&"] {
            let text = piece.repeat(500_000 / piece.len());
            let start = std::time::Instant::now();
            let _ = body(&unmarked(&text));
            assert!(start.elapsed().as_secs() < 2, "{piece:?} took {:?}", start.elapsed());
        }
    }
}
