//! The rule's mechanics on hand-made lists and a dictionary of a few words. Offline, every run.

use std::sync::Mutex;

use std::sync::Arc;

use kit_autocorrect::{Library, Words, correction_in};

/// Lists: the top (with counts), then the other known words, sorted.
fn lists(top: &[(&str, u32)], known: &[&str]) -> String {
    let mut known: Vec<&str> = known.to_vec();
    known.sort();
    let mut out = format!(
        "kit-autocorrect words 1 front-coded\nlanguage en\nalphabet abcdefghijklmnopqrstuvwxyz\nsource a test\ntop {}\nknown {}\n\n",
        top.len(),
        top.len() + known.len()
    );
    for (w, n) in top {
        out += &format!("{w}\t{n}\n");
    }
    let mut previous = "";
    for w in known {
        let shared = previous.chars().zip(w.chars()).take_while(|(a, b)| a == b).count();
        out += &format!("{}{}\n", char::from(b'0' + shared as u8), &w[shared..]);
        previous = w;
    }
    out
}

fn words(top: &[(&str, u32)], known: &[&str], never: &str) -> Words {
    Words::from_text(&lists(top, known), never).expect("the lists parse")
}

/// A dictionary that accepts `accepted` and nothing else.
fn dictionary<'a>(accepted: &'a [&'a str]) -> impl Fn(&[&str]) -> Option<Vec<bool>> + 'a {
    move |asked| Some(asked.iter().map(|w| accepted.contains(w)).collect())
}

fn standard() -> Words {
    words(&[("the", 100_000), ("then", 3_000), ("and", 90_000), ("hello", 2_000), ("help", 1_900)], &["teh", "zebu"], "")
}

#[test]
fn corrects_a_slip_into_the_frequent_word() {
    let w = words(&[("the", 100_000), ("then", 3_000)], &[], "");
    assert_eq!(w.correction("hte", dictionary(&["the", "then"])), Some("the".into()), "the first two swapped");
    assert_eq!(w.correction("thw", dictionary(&["the", "then"])), Some("the".into()), "a letter replaced");
    assert_eq!(w.correction("thhe", dictionary(&["the", "then"])), Some("the".into()), "a letter added");
}

#[test]
fn leaves_alone_what_a_guard_keeps() {
    let w = standard();
    let d = &["the", "then", "and", "hello", "help"];
    for word in ["Thw", "THW", "th3", "th'e", "th’e", "th.e", "th@e", "th/e", "th_e", "thé", "th-e", "", "θhw"] {
        assert_eq!(w.correction(word, dictionary(d)), None, "{word:?}");
    }
    let long = "a".repeat(kit_autocorrect::MAX_LETTERS + 1);
    assert!(!w.is_correctable(&long));
    assert!(w.is_correctable(&"a".repeat(kit_autocorrect::MAX_LETTERS)));
}

#[test]
fn leaves_alone_a_word_the_dictionary_accepts_or_the_list_knows() {
    let w = standard();
    assert_eq!(w.correction("thw", dictionary(&["the", "thw"])), None, "accepted by the dictionary");
    let w = words(&[("the", 100_000)], &["thw"], "");
    assert_eq!(w.correction("thw", dictionary(&["the"])), None, "known to the list, though the dictionary rejects it");
}

#[test]
fn says_nothing_when_the_dictionary_does_not_know() {
    let w = standard();
    assert_eq!(w.correction("thw", |_| None), None);
    assert_eq!(w.correction("thw", |asked| Some(vec![false; asked.len() - 1])), None, "a short answer");
}

#[test]
fn asks_the_dictionary_once_with_the_word_first() {
    let w = standard();
    let calls = Mutex::new(Vec::new());
    let got = w.correction("thw", |asked| {
        calls.lock().unwrap().push(asked.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        Some(asked.iter().map(|a| *a == "the").collect())
    });
    assert_eq!(got, Some("the".into()));
    let calls = calls.into_inner().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0][0], "thw");
    // Only words of the list are asked about: those one edit from "thw".
    assert_eq!(calls[0][1..], ["the".to_string()]);
}

#[test]
fn needs_the_best_thirty_times_as_frequent_as_the_next() {
    // "frm" is one added letter from both "form" and "from".
    let pair = |second: u32| words(&[("form", 30_000), ("from", second)], &[], "");
    assert_eq!(pair(1_000).correction("frm", dictionary(&["form", "from"])), Some("form".into()), "30,000 is 30 times 1,000");
    assert_eq!(pair(1_001).correction("frm", dictionary(&["form", "from"])), None, "not 30 times 1,001");
    assert_eq!(pair(1_001).correction("frm", dictionary(&["form"])), Some("form".into()), "the next is not a word to the dictionary");
}

#[test]
fn counts_a_known_word_outside_the_top_as_the_last_of_the_top() {
    // The top's last count is 1,500: "fram", known but outside the top, counts as 1,500, and
    // 30,000 is less than 30 times that.
    let w = words(&[("form", 30_000), ("cell", 1_500)], &["fram"], "");
    assert_eq!(w.correction("frm", dictionary(&["form", "fram"])), None);
    assert_eq!(w.correction("frm", dictionary(&["form"])), Some("form".into()));
}

#[test]
fn never_chooses_a_word_outside_the_top() {
    let w = words(&[("the", 100_000)], &["thwa"], "");
    assert_eq!(w.correction("thwq", dictionary(&["thwa"])), None);
}

#[test]
fn never_corrects_into_a_word_of_the_never_list() {
    let w = words(&[("shot", 30_000)], &[], "# a comment\nshot\n");
    assert!(w.is_never("shot"));
    assert_eq!(w.correction("shpt", dictionary(&["shot"])), None);
}

#[test]
fn keeps_the_first_letter_unless_it_swaps_the_first_two() {
    let w = words(&[("the", 100_000)], &[], "");
    assert_eq!(w.correction("xhe", dictionary(&["the"])), None, "the first letter replaced");
    assert_eq!(w.correction("he", dictionary(&["the"])), None, "the first letter dropped");
    assert_eq!(w.correction("hte", dictionary(&["the"])), Some("the".into()));
}

#[test]
fn makes_every_kind_of_edit() {
    let w = words(&[("abcd", 10), ("acd", 10), ("abxd", 10), ("abdc", 10), ("abcxd", 10), ("bacd", 10), ("xbcd", 10)], &[], "");
    let got = w.candidates("abcd");
    assert_eq!(got, ["abcxd", "abdc", "abxd", "acd", "bacd"], "added, swapped, replaced, dropped, the first two swapped; not the first replaced");
}

#[test]
fn refuses_lists_that_are_not_right() {
    let ok = lists(&[("the", 10)], &["abc", "abd"]);
    assert!(Words::from_text(&ok, "").is_ok());
    assert!(Words::from_text(&ok.replacen("words 1", "words 2", 1), "").is_err(), "another version");
    assert!(Words::from_text(&ok.replacen("known 3", "known 4", 1), "").is_err(), "a short file");
    assert!(Words::from_text(&ok.replacen("\n0abc\n2d\n", "\n0abd\n2c\n", 1), "").is_err(), "not sorted");
    assert!(Words::from_text(&ok.replacen("\n2d\n", "\n5d\n", 1), "").is_err(), "sharing more than there is");
    assert!(Words::parse(b"not gzip", "").is_err());
    let w = Words::from_text(&ok, "").unwrap();
    assert_eq!(w.sizes(), (1, 3));
    assert!(w.is_known("abc") && w.is_known("abd") && w.is_known("the") && !w.is_known("abe") && !w.is_known("ab"));
}

#[test]
fn loads_off_the_asking_thread_and_never_waits() {
    let dir = std::env::temp_dir().join(format!("kit-autocorrect-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut gz, lists(&[("the", 10)], &[]).as_bytes()).unwrap();
    std::fs::write(dir.join("en.words.gz"), gz.finish().unwrap()).unwrap();
    std::fs::write(dir.join("en.never"), "").unwrap();
    let library = Library::new(vec![dir.clone()]);
    assert!(library.words("en-US").is_none(), "the first ask starts the loading and answers at once");
    let mut loaded = None;
    for _ in 0..500 {
        loaded = library.words("en");
        if loaded.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(loaded.expect("loaded within five seconds").language(), "en");
    assert!(library.words("de").is_none());
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(library.words("de").is_none(), "no lists for German here");
    assert!(library.words("").is_none() && library.words("../en").is_none());
    std::fs::remove_dir_all(&dir).ok();
}

/// A field checked in several languages: a dictionary of any of them that accepts the word keeps
/// it; a language whose dictionary is not loaded takes no part; two corrections that disagree
/// correct nothing.
#[test]
fn corrects_in_several_languages_only_when_they_agree() {
    let en = Arc::new(words(&[("the", 100_000), ("then", 3_000)], &[], ""));
    let de = Arc::new(words(&[("die", 100_000), ("dir", 3_000), ("thee", 50_000)], &[], ""));
    let lists = |l: &str| match l {
        "en-US" => Some(Arc::clone(&en)),
        "de-DE" => Some(Arc::clone(&de)),
        _ => None,
    };
    let loaded = |dictionaries: &'static [(&'static str, &'static [&'static str])]| {
        move |l: &str, asked: &[&str]| {
            dictionaries.iter().find(|(d, _)| *d == l).map(|(_, ok)| asked.iter().map(|w| ok.contains(w)).collect::<Vec<bool>>())
        }
    };
    const EN: (&str, &[&str]) = ("en-US", &["the", "then"]);
    const DE: (&str, &[&str]) = ("de-DE", &["die", "dir", "hte"]);
    const FR: (&str, &[&str]) = ("fr-FR", &["thw"]);
    const DE_THEE: (&str, &[&str]) = ("de-DE", &["die", "dir", "thee"]);

    assert_eq!(correction_in(&["en-US"], "hte", lists, loaded(&[EN])), Some("the".into()));
    assert_eq!(correction_in(&["en-US", "de-DE"], "hte", lists, loaded(&[EN, DE])), None, "German accepts it");
    assert_eq!(correction_in(&["en-US", "fr-FR"], "thw", lists, loaded(&[EN, FR])), None, "French, with no lists, accepts it");
    assert_eq!(correction_in(&["en-US", "fr-FR"], "thhe", lists, loaded(&[EN, FR])), Some("the".into()), "French rejects it and has no lists");
    assert_eq!(correction_in(&["en-US", "de-DE"], "thhe", lists, loaded(&[EN])), Some("the".into()), "German not loaded");
    assert_eq!(correction_in(&["en-US", "de-DE"], "thhe", lists, loaded(&[])), None, "nothing loaded");
    // While the lists load (the library answers None), the word is left alone: the field asks
    // once, when the word ends, and never again for it.
    assert_eq!(correction_in(&["en-US"], "thhe", |_| None, loaded(&[EN])), None, "lists still loading");
    assert_eq!(correction_in(&["en-US", "de-DE"], "thhe", lists, loaded(&[EN, DE])), Some("the".into()), "German has no correction");
    assert_eq!(correction_in(&["en-US", "de-DE"], "thhe", lists, loaded(&[EN, DE_THEE])), None, "the two disagree");
}

/// The common slips (T343): a known word outside the top is corrected when its correction swaps
/// two neighbours, drops one of a doubled pair or doubles a letter; any other known word is left
/// alone (`wifi`, the owner's example).
#[test]
fn corrects_a_known_word_only_as_a_common_slip() {
    let top = [("the", 900_000), ("until", 800_000), ("address", 700_000), ("wife", 600_000), ("per", 500_000), ("government", 400_000)];
    let known = ["teh", "untill", "adress", "wifi", "perf", "goverment"];
    let w = words(&top, &known, "");
    let d = dictionary(&["the", "until", "address", "wife", "per", "government"]);
    for (typed, want) in [("teh", "the"), ("untill", "until"), ("adress", "address")] {
        assert_eq!(w.correction(typed, &d), Some(want.into()), "{typed}");
    }
    for typed in ["wifi", "perf", "goverment"] {
        assert_eq!(w.correction(typed, &d), None, "{typed}: a letter replaced, added or dropped");
    }
}

/// A common slip's correction is one of the first 1,000 words, and a word of the top is never
/// corrected.
#[test]
fn a_common_slip_goes_into_one_of_the_first_words_only() {
    // A top of 1,002 words: "the" first, "zebra" the 1,001st, "hte" the last; "teh" and "zebar"
    // known outside it.
    let fillers: Vec<String> = (0..999).map(|i| format!("q{}", spell(i))).collect();
    let mut top: Vec<(&str, u32)> = vec![("the", 900_000)];
    top.extend(fillers.iter().map(|f| (f.as_str(), 1_000)));
    top.push(("zebra", 900));
    top.push(("hte", 800));
    let w = words(&top, &["teh", "zebar"], "");
    let d = dictionary(&["the", "zebra"]);
    assert_eq!(w.correction("teh", &d), Some("the".into()), "into the first word");
    assert_eq!(w.correction("zebar", &d), None, "into the 1,001st");
    assert_eq!(w.correction("hte", &d), None, "a word of the top");
}

/// Letters for the n-th filler word, so that fillers are distinct words of the alphabet.
fn spell(mut n: usize) -> String {
    let mut s = String::new();
    loop {
        s.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
        if n == 0 {
            return s;
        }
    }
}

/// The dev stand-in for a dictionary (T343): the top, and known words that are not one edit from
/// one of the first words; nothing the list does not know.
#[test]
fn the_dev_stand_in_refuses_known_slips_of_the_first_words() {
    let w = words(&[("the", 900_000), ("wife", 800_000)], &["teh", "wifi", "renderer", "rendered"], "");
    assert!(w.dev_stand_in_accepts("the"), "a word of the top");
    assert!(w.dev_stand_in_accepts("renderer"), "known, and no first word one edit away");
    assert!(!w.dev_stand_in_accepts("teh"), "known, one edit from a first word");
    assert!(!w.dev_stand_in_accepts("wifi"), "the same");
    assert!(!w.dev_stand_in_accepts("becasue"), "unknown to the list");
}
