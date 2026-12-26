//! The image's list of what a person may answer (`words`, beside `src`). It is
//! built in: nothing can put another list in its place, and there is no file
//! to miss. A list that does not parse fails the element's tests, and stops
//! the service at its start.

const LIST: &str = include_str!("../words");
const HEADER: &str = "rouge-answers-words 1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub word: String,
    /// The line of the app's grant file that a yes becomes.
    pub line: Option<String>,
}

pub fn of_the_image() -> Vec<Word> {
    parse(LIST).expect("the image's list of words")
}

pub fn parse(list: &str) -> Result<Vec<Word>, String> {
    let mut lines = list.lines();
    if lines.next() != Some(HEADER) {
        return Err(format!("the first line is not {HEADER:?}"));
    }
    let mut words: Vec<Word> = Vec::new();
    for l in lines.filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (word, line) = l.split_once(' ').map_or((l, None), |(w, g)| (w, Some(g.to_string())));
        if word.is_empty() || !word.bytes().all(|c| c.is_ascii_lowercase()) {
            return Err(format!("{l:?}: a word is lower-case letters"));
        }
        if words.iter().any(|w| w.word == word) {
            return Err(format!("{word} is there twice"));
        }
        // Flatpak takes "KIND VALUE", printable, with no space at an end.
        let good = |g: &str| {
            g.bytes().all(|c| (b' '..=b'~').contains(&c)) && g.split_once(' ').is_some_and(|(k, v)| !k.is_empty() && !v.is_empty() && v.trim() == v)
        };
        if line.as_deref().is_some_and(|g| !good(g)) {
            return Err(format!("{l:?}: what follows the word is not \"KIND VALUE\""));
        }
        words.push(Word { word: word.into(), line });
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_images_list() {
        assert_eq!(of_the_image(), [Word { word: "notifications".into(), line: None }]);
    }

    #[test]
    fn a_list_with_a_fault_is_refused() {
        let list = |l: &str| parse(&format!("{HEADER}\n{l}\n"));
        assert_eq!(list("files filesystem ~/user").unwrap()[0].line.as_deref(), Some("filesystem ~/user"));
        for bad in ["Files", "files\nfiles", "files filesystem", "files filesystem ", "files  filesystem x", "files filesystem \u{e9}", " files"] {
            assert!(list(bad).is_err(), "{bad:?}");
        }
        assert!(parse("files\n").is_err());
    }
}
