//! The words for a person's folders that an app names (T2882, D443): the form
//! that Flatpak writes (patch 0023), for the services that keep, ask and show
//! them. `folder:rw:NAME` or `folder:ro:NAME`; all after the second colon is
//! the name as it is, colons and backslashes included.

/// The standard folders that an app can name by a word of Flatpak's.
const BASES: [&str; 6] = ["xdg-desktop", "xdg-documents", "xdg-download", "xdg-music", "xdg-pictures", "xdg-videos"];
/// The longest name of a folder, in characters.
pub const NAME_MAX: usize = 64;

/// The name in a folder's word, and whether it is for writing too. None: it is
/// no such word.
pub fn parse(word: &str) -> Option<(&str, bool)> {
    let (name, is_write) = match word.strip_prefix("folder:rw:") {
        Some(name) => (name, true),
        None => (word.strip_prefix("folder:ro:")?, false),
    };
    // No empty part, nothing hidden, no "." and no "..".
    let are_parts = |p: &str| p.split('/').all(|p| !p.is_empty() && !p.starts_with('.'));
    let is_one = match name.strip_prefix("~/user/") {
        // A folder of the person's own, which has no word of Flatpak's.
        Some(own) => are_parts(own),
        None => name.split_once('/').map_or_else(|| name == "user" || BASES.contains(&name), |(base, below)| BASES.contains(&base) && are_parts(below)),
    };
    // All of the person's folders to change them is the word `files` alone.
    (is_one && word != "folder:rw:user" && name.chars().count() <= NAME_MAX && !name.chars().any(is_refused)).then_some((name, is_write))
}

/// Whether the folder of one name holds that of another: itself, or one below.
pub fn holds(outer: &str, inner: &str) -> bool {
    outer == "user" || inner.strip_prefix(outer).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Control characters, and those that change which way a line is read.
fn is_refused(c: char) -> bool {
    c.is_control() || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    use super::*;

    // The same names as in Flatpak's test (os/tests/flatpak-folders.py).
    #[test]
    fn a_folder_word_has_one_form() {
        let long = "x".repeat(NAME_MAX - "xdg-download/".len());
        let longest = format!("xdg-download/{long}");
        assert_eq!(parse("folder:ro:user"), Some(("user", false)));
        for name in ["~/user/Projects", "~/user/Projects/a", "xdg-download", "xdg-documents/Zoom", "xdg-documents/a:ro", r"xdg-documents/a\b", r"xdg-documents/a\:b", "xdg-pictures/Vivaldi Captures", &longest] {
            assert_eq!(parse(&format!("folder:rw:{name}")), Some((name, true)), "{name}");
            assert_eq!(parse(&format!("folder:ro:{name}")), Some((name, false)), "{name}");
        }
        let longer = format!("{longest}x");
        for name in ["", "home", "host", "~/x", "~/user", "~/user/", "~/user/.x", "~/user/a/..", "user/Projects", "xdg-templates", "xdg-config/x", "Downloads", "/media", "xdg-download/", "xdg-download//x", "xdg-download/..", "xdg-download/../x", "xdg-download/.", "xdg-download/.x", "xdg-download/a\nb", "xdg-download/a\u{202e}b", "xdg-download/a\u{2066}b", &longer] {
            assert_eq!(parse(&format!("folder:rw:{name}")), None, "{name:?}");
        }
        for word in ["folder:xdg-download", "folder:create:xdg-download", "folder::xdg-download", "folder:rw:user", "files", "folder:rw"] {
            assert_eq!(parse(word), None, "{word}");
        }
    }

    #[test]
    fn one_folder_holds_another() {
        assert!(holds("user", "xdg-download") && holds("xdg-documents", "xdg-documents") && holds("xdg-documents", "xdg-documents/Zoom"));
        assert!(!holds("xdg-documents/Zoom", "xdg-documents") && !holds("xdg-documents", "xdg-documents2") && !holds("xdg-download", "user"));
    }
}
