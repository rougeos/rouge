//! The shipped lists (data/): they parse, are of their language, and hold what the rule needs.
//! Their bytes are checked against data/SHA256SUMS by the workflow's unit job. Offline, every
//! run.

use std::path::PathBuf;

use kit_autocorrect::Words;

fn words(language: &str) -> Words {
    kit_autocorrect::read(language, &[PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data")]).expect("the shipped lists")
}

/// A dictionary that accepts what the list knows: enough to see the rule work on real lists.
fn by_the_list(w: &Words) -> impl Fn(&[&str]) -> Option<Vec<bool>> + '_ {
    move |asked| Some(asked.iter().enumerate().map(|(i, a)| i > 0 && w.is_known(a)).collect())
}

#[test]
fn english() {
    let w = words("en");
    let (top, known) = w.sizes();
    assert!((19_900..=20_000).contains(&top) && (290_000..=300_000).contains(&known), "{top} {known}");
    assert_eq!(w.alphabet().iter().collect::<String>(), "abcdefghijklmnopqrstuvwxyz");
    for word in ["the", "because", "receive", "which"] {
        assert!(w.is_known(word), "{word}");
    }
    assert!(w.is_never("fuck"), "the never list is loaded");
    assert_eq!(w.correction("becasue", by_the_list(&w)), Some("because".into()));
    // Slips common enough to be among the known words: two letters swapped, one doubled.
    for (typed, want) in [("becuase", "because"), ("teh", "the"), ("untill", "until")] {
        assert!(w.is_known(typed), "{typed}");
        assert_eq!(w.correction(typed, by_the_list(&w)), Some(want.into()), "{typed}");
    }
    // Any other known word is left alone.
    assert!(w.is_known("wifi"));
    assert_eq!(w.correction("wifi", by_the_list(&w)), None);
}

#[test]
fn german() {
    let w = words("de");
    let (top, known) = w.sizes();
    assert!((19_900..=20_000).contains(&top) && (290_000..=300_000).contains(&known), "{top} {known}");
    assert_eq!(w.alphabet().iter().collect::<String>(), "abcdefghijklmnopqrstuvwxyzäöüß");
    for word in ["der", "und", "für", "straße"] {
        assert!(w.is_known(word), "{word}");
    }
    assert!(w.is_correctable("schön") && !w.is_correctable("Schön"));
    assert_eq!(w.correction("nicth", by_the_list(&w)), Some("nicht".into()));
}

#[test]
fn never_lists_hold_single_words() {
    for language in ["en", "de"] {
        let never = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("data/{language}.never"))).unwrap();
        for word in never.lines().filter(|l| !l.starts_with('#')) {
            assert!(!word.is_empty() && !word.contains(' ') && word == word.to_lowercase(), "{language}.never: {word:?}");
        }
    }
}
