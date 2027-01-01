//! The words for a person's folders that an app names (T2882, D443): the form
//! that Flatpak writes (patch 0023), for the services that keep, ask and show
//! them. `folder:rw:NAME` or `folder:ro:NAME`; all after the second colon is
//! the name as it is, colons and backslashes included.

/// The standard folders that an app can name by a word of Flatpak's.
const BASES: [&str; 6] = ["xdg-desktop", "xdg-documents", "xdg-download", "xdg-music", "xdg-pictures", "xdg-videos"];
/// Their names on disk: a folder under one of them has the word's form only.
const ON_DISK: [&str; 6] = ["Desktop", "Documents", "Downloads", "Music", "Pictures", "Videos"];
/// What Flatpak reads at the end of an entry as how it is given.
const MODES: [&str; 3] = [":ro", ":rw", ":create"];
/// The longest name of a folder, in characters.
pub const NAME_MAX: usize = 64;
/// The longest word of a folder, in bytes: a character is four at most.
pub const WORD_MAX: usize = "folder:rw:".len() + 4 * NAME_MAX;
/// The most folder words that are kept of one app.
pub const KEPT_MAX: usize = 24;

/// The name in a folder's word, and whether it is for writing too. None: it is
/// no such word.
pub fn parse(word: &str) -> Option<(&str, bool)> {
    let (name, is_write) = match word.strip_prefix("folder:rw:") {
        Some(name) => (name, true),
        None => (word.strip_prefix("folder:ro:")?, false),
    };
    // No empty part, nothing hidden, no "." and no "..".
    let are_parts = |p: &str| p.split('/').all(|p| !p.is_empty() && !p.starts_with('.'));
    let is_one = match name.strip_prefix("~/files/") {
        // A folder of the person's own, which has no word of Flatpak's.
        Some(own) => are_parts(own) && !ON_DISK.contains(&own.split('/').next().unwrap_or(own)),
        None => name.split_once('/').map_or_else(|| name == "files" || BASES.contains(&name), |(base, below)| BASES.contains(&base) && are_parts(below)),
    };
    // All of the person's folders to change them is the word `files` alone.
    let is_one = is_one && !MODES.iter().any(|m| name.ends_with(m));
    (is_one && word != "folder:rw:files" && name.chars().count() <= NAME_MAX && !name.chars().any(is_refused)).then_some((name, is_write))
}

/// Whether the folder of one name holds that of another: itself, or one below.
pub fn holds(outer: &str, inner: &str) -> bool {
    outer == "files" || inner.strip_prefix(outer).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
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
        assert_eq!(parse("folder:ro:files"), Some(("files", false)));
        for name in ["~/files/Projects", "~/files/Projects/a", "xdg-download", "xdg-documents/Zoom", "xdg-documents/a:ro/b", "xdg-documents/a:row", "~/files/Downloads2", r"xdg-documents/a\b", r"xdg-documents/a\:b", "xdg-pictures/Vivaldi Captures", &longest] {
            assert_eq!(parse(&format!("folder:rw:{name}")), Some((name, true)), "{name}");
            assert_eq!(parse(&format!("folder:ro:{name}")), Some((name, false)), "{name}");
        }
        let longer = format!("{longest}x");
        for name in ["", "home", "host", "~/x", "~/files", "~/files/", "~/files/.x", "~/files/a/..", "files/Projects", "user", "~/trash", "~/trash/files", "~/config", "~/apps", "~", "/home", "xdg-templates", "xdg-config/x", "Downloads", "/media", "xdg-download/", "xdg-download//x", "xdg-download/..", "xdg-download/../x", "xdg-download/.", "xdg-download/.x", "xdg-download/a\nb", "xdg-download/a\u{202e}b", "xdg-download/a\u{2066}b", "xdg-documents/a:ro", "xdg-documents/a:rw", "~/files/a:create", "~/files/Downloads", "~/files/Documents/Work", "~/files/Desktop", "~/files/Music", "~/files/Pictures", "~/files/Videos", &longer] {
            assert_eq!(parse(&format!("folder:rw:{name}")), None, "{name:?}");
        }
        for word in ["folder:xdg-download", "folder:create:xdg-download", "folder::xdg-download", "folder:rw:files", "folder:ro:user", "folder:rw:~/user/Projects", "files", "folder:rw"] {
            assert_eq!(parse(word), None, "{word}");
        }
    }

    #[test]
    fn one_folder_holds_another() {
        assert!(holds("files", "xdg-download") && holds("xdg-documents", "xdg-documents") && holds("xdg-documents", "xdg-documents/Zoom"));
        assert!(!holds("xdg-documents/Zoom", "xdg-documents") && !holds("xdg-documents", "xdg-documents2") && !holds("xdg-download", "files"));
    }
}
