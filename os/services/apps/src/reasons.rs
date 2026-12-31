//! Why an app wants something, in its own words: the section
//! `[X-Sandbox-Permissions]` of its package (D450, "The form"). Flatpak passes
//! over it, and nobody has checked what stands there.

use crate::flatpak::KeyFile;
use crate::permissions::METADATA_MAX;
use serde::{Deserialize, Serialize};

const SECTION: &str = "X-Sandbox-Permissions";
/// The words that may have a reason.
const WORDS: [&str; 6] = ["files", "notifications", "microphone", "camera", "location", "reauthentication"];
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
/// is English, and serves where there is none of theirs.
pub fn of(metadata: &[u8], languages: &[String]) -> Vec<Why> {
    if metadata.len() > METADATA_MAX {
        return Vec::new();
    }
    let Ok(file) = KeyFile::with_translations(metadata) else { return Vec::new() };
    let mut spelled: Vec<String> = languages.iter().flat_map(|l| spellings(l)).collect();
    spelled.push(String::new());
    let text = |word: &str| spelled.iter().filter_map(|l| line(&file.text(SECTION, &format!("{word}{l}")).ok()?)).next();
    WORDS.iter().filter_map(|word| Some(Why { word: word.to_string(), text: text(word)? })).collect()
}

/// How a package may write a locale behind a word, the closest first:
/// language, region and script or variant, as in `sr_RS.UTF-8@latin`.
fn spellings(locale: &str) -> Vec<String> {
    let (rest, variant) = locale.split_once('@').map_or((locale, None), |(rest, variant)| (rest, Some(variant)));
    let with_region = rest.split('.').next().unwrap_or_default();
    let plain = with_region.split('_').next().unwrap_or_default();
    match plain {
        "" => return Vec::new(),
        "en" | "C" | "POSIX" => return vec![String::new()],
        _ => {}
    }
    // Singapore writes as the mainland does.
    let both = [if with_region == "zh_SG" { "zh_CN" } else { with_region }, plain];
    let with_variant = variant.into_iter().flat_map(|v| both.map(|l| format!("[{l}@{v}]")));
    with_variant.chain(both.map(|l| format!("[{l}]"))).collect()
}

/// One short line, or none: what is too long is not cut.
fn line(text: &str) -> Option<String> {
    let line = rouge_peer::one_line(text);
    (!line.is_empty() && line.chars().count() <= LONGEST).then_some(line)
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
            // English has its place in their order.
            (&["en_US.UTF-8", "fr_FR.UTF-8"], "To talk"),
            (&["de_DE.UTF-8", "en_GB.UTF-8", "fr_FR.UTF-8"], "To talk"),
            (&["C.UTF-8", "fr_FR.UTF-8"], "To talk"),
            (&["ca_ES.UTF-8@valencia"], "To talk"),
            (&["", "fr_FR.UTF-8"], "Pour parler"),
        ] {
            assert_eq!(microphone(all, languages).as_deref(), Some(text), "{languages:?}");
        }
        assert_eq!(microphone("microphone[fr]=Pour parler", &["de_DE.UTF-8"]), None, "no line without a language");
        // A package without English, for somebody who reads it first.
        assert_eq!(microphone("microphone[fr]=Pour parler", &["en_US.UTF-8", "fr_FR.UTF-8"]).as_deref(), Some("Pour parler"));
        let serbian = "microphone=To talk\nmicrophone[sr]=\u{417}\u{430}\nmicrophone[sr@latin]=Za\nmicrophone[sr_ME@latin]=Za ME";
        for (language, text) in [("sr_RS.UTF-8@latin", "Za"), ("sr_ME.UTF-8@latin", "Za ME"), ("sr_RS.UTF-8", "\u{417}\u{430}"), ("sr_RS@other", "\u{417}\u{430}"), ("de_DE@euro", "To talk")] {
            assert_eq!(microphone(serbian, &[language]).as_deref(), Some(text), "{language}");
        }
    }

    #[test]
    fn a_line_that_is_none_is_passed_over() {
        let fr = &["fr_FR.UTF-8"];
        let longest = "\u{e9}".repeat(120);
        assert_eq!(microphone(&format!("microphone={longest}"), fr), Some(longest.clone()));
        for bad in [format!("{longest}x"), "a\\qb".into(), "  ".into(), "\u{200b}".into(), "\u{200f}\u{202e}".into(), String::new()] {
            assert_eq!(microphone(&format!("microphone=To talk\nmicrophone[fr]={bad}"), fr).as_deref(), Some("To talk"), "{bad:?}");
            assert_eq!(microphone(&format!("microphone={bad}"), fr), None, "{bad:?}");
        }
        // What turns the text around it, or is not seen, goes, and so do the ends.
        assert_eq!(microphone("microphone= \\s To\u{200f}\u{61c}\u{202e}\\n talk\u{7}\\s", fr).as_deref(), Some("To talk"));
        // An escape of the file's form is no part of the text.
        assert_eq!(microphone("microphone=A\\\\B\\sC", fr).as_deref(), Some("A\\B C"));
    }

    #[test]
    fn only_words_that_are_known() {
        let of = |text: &str| of(text.as_bytes(), &[]).into_iter().map(|w| w.word).collect::<Vec<_>>();
        assert_eq!(of(&format!("[{SECTION}]\ncamera=A\nfiles=B\nnetwork=C\nmicrophone=\nreauthentication=D\n")), ["files", "camera", "reauthentication"]);
        assert_eq!(of("[Context]\nmicrophone=A\n"), Vec::<String>::new());
        assert_eq!(of("no file"), Vec::<String>::new());
        let long = |n: usize| format!("[{SECTION}]\nfiles=A\n#{}\n", "x".repeat(n));
        let rest = long(0).len();
        assert_eq!((of(&long(METADATA_MAX - rest)).len(), of(&long(METADATA_MAX - rest + 1)).len()), (1, 0));
    }
}
