//! The image's list of what a person may answer (`words`, beside `src`). It is
//! built in: nothing can put another list in its place, and there is no file
//! to miss. A list that does not parse fails the element's tests, and stops
//! the service at its start.

const LIST: &str = include_str!("../words");
const HEADER: &str = "rouge-answers-words 1";

pub fn of_the_image() -> Vec<String> {
    parse(LIST).expect("the image's list of words")
}

/// The standard folders that an app can name by a word of Flatpak's.
const BASES: [&str; 6] = ["xdg-desktop", "xdg-documents", "xdg-download", "xdg-music", "xdg-pictures", "xdg-videos"];
/// The longest name of a folder, in characters.
const NAME_MAX: usize = 64;

/// The other words that may be answered, one for each folder that an app
/// names (D443, os/docs/flatpak-ceiling.md): `folder:rw:NAME` or
/// `folder:ro:NAME`. All after the second colon is the name as it is, colons
/// and backslashes included. Flatpak writes them in this form and no other.
pub fn is_folder(word: &str) -> bool {
    let Some(name) = word.strip_prefix("folder:rw:").or_else(|| word.strip_prefix("folder:ro:")) else { return false };
    // No empty part, nothing hidden, no "." and no "..".
    let are_parts = |p: &str| p.split('/').all(|p| !p.is_empty() && !p.starts_with('.'));
    let is_one = match name.strip_prefix("~/user/") {
        // A folder of the person's own, which has no word of Flatpak's.
        Some(own) => are_parts(own),
        None => name.split_once('/').map_or_else(|| name == "user" || BASES.contains(&name), |(base, below)| BASES.contains(&base) && are_parts(below)),
    };
    // All of the person's folders to change them is the word `files` alone.
    is_one && word != "folder:rw:user" && name.chars().count() <= NAME_MAX && !name.chars().any(is_refused)
}

/// Control characters, and those that change which way a line is read.
fn is_refused(c: char) -> bool {
    c.is_control() || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn parse(list: &str) -> Result<Vec<String>, String> {
    let mut lines = list.lines();
    if lines.next() != Some(HEADER) {
        return Err(format!("the first line is not {HEADER:?}"));
    }
    let mut words: Vec<String> = Vec::new();
    for word in lines.filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if !word.bytes().all(|c| c.is_ascii_lowercase()) {
            return Err(format!("{word:?}: a word is lower-case letters"));
        }
        if words.iter().any(|w| w == word) {
            return Err(format!("{word} is there twice"));
        }
        words.push(word.into());
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_images_list() {
        assert_eq!(of_the_image(), ["notifications", "files", "microphone", "reauthentication", "reached"]);
    }

    // The same names as in Flatpak's test (os/tests/flatpak-folders).
    #[test]
    fn a_folder_word_has_one_form() {
        let long = "x".repeat(NAME_MAX - "xdg-download/".len());
        let longest = format!("xdg-download/{long}");
        assert!(is_folder("folder:ro:user"));
        for name in ["~/user/Projects", "~/user/Projects/a", "xdg-download", "xdg-documents/Zoom", "xdg-documents/a:ro", r"xdg-documents/a\b", r"xdg-documents/a\:b", "xdg-pictures/Vivaldi Captures", &longest] {
            for level in ["rw", "ro"] {
                assert!(is_folder(&format!("folder:{level}:{name}")), "{name}");
            }
        }
        let longer = format!("{longest}x");
        for name in ["", "home", "host", "~/x", "~/user", "~/user/", "~/user/.x", "~/user/a/..", "user/Projects", "xdg-templates", "xdg-config/x", "Downloads", "/media", "xdg-download/", "xdg-download//x", "xdg-download/..", "xdg-download/../x", "xdg-download/.", "xdg-download/.x", "xdg-download/a\nb", "xdg-download/a\u{202e}b", "xdg-download/a\u{2066}b", &longer] {
            assert!(!is_folder(&format!("folder:rw:{name}")), "{name:?}");
        }
        for word in ["folder:xdg-download", "folder:create:xdg-download", "folder::xdg-download", "folder:rw:user", "files", "folder:rw"] {
            assert!(!is_folder(word), "{word}");
        }
    }

    #[test]
    fn a_list_with_a_fault_is_refused() {
        let list = |l: &str| parse(&format!("{HEADER}\n{l}\n"));
        assert_eq!(list("# one\nfiles\n\ncamera").unwrap(), ["files", "camera"]);
        for bad in ["Files", "files\nfiles", "files filesystem ~/user", "files ", " files", "caf\u{e9}"] {
            assert!(list(bad).is_err(), "{bad:?}");
        }
        assert!(parse("files\n").is_err());
    }
}
