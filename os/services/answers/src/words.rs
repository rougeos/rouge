//! The image's list of what a person may answer (`words`, beside `src`). It is
//! built in: nothing can put another list in its place, and there is no file
//! to miss. A list that does not parse fails the element's tests, and stops
//! the service at its start.

const LIST: &str = include_str!("../words");
const HEADER: &str = "rouge-answers-words 1";

pub fn of_the_image() -> Vec<String> {
    parse(LIST).expect("the image's list of words")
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

    #[test]
    fn a_list_with_a_fault_is_refused() {
        let list = |l: &str| parse(&format!("{HEADER}\n{l}\n"));
        assert_eq!(list("# one\nfiles\n\ncamera").unwrap(), ["files", "camera"]);
        for bad in ["Files", "files\nfiles", "files filesystem ~/files", "files ", " files", "caf\u{e9}"] {
            assert!(list(bad).is_err(), "{bad:?}");
        }
        assert!(parse("files\n").is_err());
    }
}
