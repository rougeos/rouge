//! Why an app wants something, in its own words: the section
//! `[X-Rouge-Permissions]` of its package (D450, "The form"). Flatpak passes
//! over it, and nobody has checked what stands there.

use crate::flatpak::KeyFile;
use serde::{Deserialize, Serialize};

const SECTION: &str = "X-Rouge-Permissions";
/// The words that may have a reason.
const WORDS: [&str; 5] = ["files", "notifications", "microphone", "camera", "location"];
/// In characters. A longer one is passed over, never cut: a part of a sentence
/// can say something else.
const LONGEST: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Why {
    pub word: String,
    pub text: String,
}

/// The reasons of an app's own file, each in the first of the person's
/// languages (locales, in their order) that it has. The line with no language
/// is English.
pub fn of(metadata: &[u8], languages: &[String]) -> Vec<Why> {
    let Ok(file) = KeyFile::with_translations(metadata) else { return Vec::new() };
    let mut spelled: Vec<String> = Vec::new();
    for language in languages {
        let with_region = language.split(['.', '@']).next().unwrap_or_default();
        let plain = with_region.split('_').next().unwrap_or_default();
        if matches!(plain, "en" | "C" | "POSIX" | "") {
            break;
        }
        // Singapore writes as the mainland does.
        let with_region = if with_region == "zh_SG" { "zh_CN" } else { with_region };
        spelled.extend([with_region, plain].map(|l| format!("[{l}]")));
    }
    spelled.push(String::new());
    let text = |word: &str| spelled.iter().filter_map(|l| file.text(SECTION, &format!("{word}{l}")).ok()).find(|t| is_a_line(t));
    WORDS.iter().filter_map(|word| Some(Why { word: word.to_string(), text: text(word)? })).collect()
}

/// One short line, with nothing that turns the text around it.
fn is_a_line(text: &str) -> bool {
    let is_bad = |c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    !text.trim().is_empty() && text.chars().count() <= LONGEST && !text.contains(is_bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn microphone(lines: &str, languages: &[&str]) -> Option<String> {
        let file = format!("[Application]\nname=a.b.C\n\n[{SECTION}]\n{lines}\n");
        let languages: Vec<String> = languages.iter().map(|l| l.to_string()).collect();
        of(file.as_bytes(), &languages).into_iter().find(|w| w.word == "microphone").map(|w| w.text)
    }

    #[test]
    fn the_first_language_that_it_has() {
        let all = "microphone=To talk\nmicrophone[fr]=Pour parler\nmicrophone[pt_BR]=Para falar\nmicrophone[pt]=Para falar em Portugal\nmicrophone[zh_CN]=\u{901a}\u{8bdd}";
        for (languages, text) in [
            (&[][..], "To talk"),
            (&["fr_CH.UTF-8"], "Pour parler"),
            (&["pt_BR.UTF-8"], "Para falar"),
            (&["pt_PT.UTF-8"], "Para falar em Portugal"),
            (&["zh_SG.UTF-8"], "\u{901a}\u{8bdd}"),
            (&["zh_TW.UTF-8"], "To talk"),
            (&["de_DE.UTF-8", "fr_FR.UTF-8"], "Pour parler"),
            // English is read, so nothing after it is.
            (&["en_US.UTF-8", "fr_FR.UTF-8"], "To talk"),
            (&["de_DE.UTF-8", "en_GB.UTF-8", "fr_FR.UTF-8"], "To talk"),
            (&["C.UTF-8", "fr_FR.UTF-8"], "To talk"),
            (&["ca_ES.UTF-8@valencia"], "To talk"),
        ] {
            assert_eq!(microphone(all, languages).as_deref(), Some(text), "{languages:?}");
        }
        assert_eq!(microphone("microphone[fr]=Pour parler", &["de_DE.UTF-8"]), None, "no line without a language");
    }

    #[test]
    fn a_line_that_is_none_is_passed_over() {
        let fr = &["fr_FR.UTF-8"];
        let longest = "\u{e9}".repeat(120);
        assert_eq!(microphone(&format!("microphone={longest}"), fr), Some(longest.clone()));
        for bad in [format!("{longest}x"), "one\\ntwo".into(), "a\u{202e}b".into(), "a\u{2066}b".into(), "a\u{7}b".into(), "a\\qb".into(), "  ".into(), String::new()] {
            assert_eq!(microphone(&format!("microphone=To talk\nmicrophone[fr]={bad}"), fr).as_deref(), Some("To talk"), "{bad:?}");
            assert_eq!(microphone(&format!("microphone={bad}"), fr), None, "{bad:?}");
        }
        // An escape of the file's form is no part of the text.
        assert_eq!(microphone("microphone=A\\\\B\\sC", fr).as_deref(), Some("A\\B C"));
    }

    #[test]
    fn only_words_that_are_known() {
        let of = |text: &str| of(text.as_bytes(), &[]).into_iter().map(|w| w.word).collect::<Vec<_>>();
        assert_eq!(of(&format!("[{SECTION}]\ncamera=A\nfiles=B\nnetwork=C\nmicrophone=\n")), ["files", "camera"]);
        assert_eq!(of("[Context]\nmicrophone=A\n"), Vec::<String>::new());
        assert_eq!(of("no file"), Vec::<String>::new());
    }
}
