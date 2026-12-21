//! The floors: the rule with the shipped lists and a real dictionary, on the committed Tatoeba
//! sample (and, for English, on our own docs), held to the figures the bench measured
//! (kit/docs/proposals/autocorrect-data.md; tests/bench/autocorrect). Ignored by a plain
//! `cargo test`: it needs the dictionaries, which fetch-dictionaries.sh fetches. The workflow
//! runs it in a step of its own when the crate, its data or the step change, and on asking:
//!
//!   bash crates/autocorrect/tests/fetch-dictionaries.sh DIR
//!   KIT_AUTOCORRECT_DICTIONARIES=DIR cargo test -p kit-autocorrect --test floors -- --ignored --nocapture
//!
//! Two measures, as the bench's:
//! - slips: typing slips made from the sample's words (a neighbouring key instead of the right
//!   one, a neighbouring key added, a letter dropped, two letters swapped); of those the
//!   dictionary rejects, the share corrected to the intended word, and the share of corrections
//!   that are right;
//! - changes: on correct text, how many words the rule changes per 10,000 (each a wrong change,
//!   unless the text itself was wrong).
//!
//! The dev variants of the rule (`Variant::CommonTypos`, `Variant::CommonSlips`; T343) have
//! floors of their own, held so that the figures measured for them stay true while the owner
//! chooses; they say nothing about the default, which keeps its own.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use kit_autocorrect::{Variant, Words};

/// What a language is held to. The floors sit a little below what the run measured on
/// 2026-12-21 (in each comment), so that a change that makes the rule worse fails and noise
/// does not.
struct Floors {
    /// Least share of the rejected slips corrected to the intended word.
    fixed: f64,
    /// Least share of corrections that are right.
    precision: f64,
    /// Most changes per 10,000 words of the sample's sentences.
    changes_per_10k: f64,
}

const SLIPS: usize = 5000;

fn floors(language: &str, variant: Variant) -> Floors {
    match variant {
        Variant::Measured => {}
        Variant::CommonTypos => return variant_floors(language, true),
        Variant::CommonSlips => return variant_floors(language, false),
    }
    match language {
        // Measured: 3,320 slips rejected, 1,637 right, 23 wrong (49.3%, 98.6%); 3 changes in
        // 122,545 words (0.24 per 10,000), all three typos of the sample's own. The bench, on
        // all held-out sentences, gave 49.2% and 98.6%.
        "en" => Floors { fixed: 0.47, precision: 0.975, changes_per_10k: 0.5 },
        // Measured: 3,246 rejected, 1,661 right, 31 wrong (51.2%, 98.2%); 8 changes in 125,921
        // words (0.64 per 10,000), each a typo of the sample's own.
        "de" => Floors { fixed: 0.49, precision: 0.97, changes_per_10k: 1.0 },
        _ => unreachable!(),
    }
}

/// The floors of the dev variants (`wide`: common typos; else common slips).
fn variant_floors(language: &str, wide: bool) -> Floors {
    match (language, wide) {
        // Measured on 2026-12-21, on the same slips and sample as the default:
        // 1,851 right, 52 wrong (55.8%, 97.3%); 6 changes (0.49 per 10,000): casus, frei, ube.
        ("en", true) => Floors { fixed: 0.54, precision: 0.965, changes_per_10k: 0.8 },
        // 1,675 right, 24 wrong (50.5%, 98.6%); the default's 3 changes (0.24 per 10,000).
        ("en", false) => Floors { fixed: 0.49, precision: 0.975, changes_per_10k: 0.5 },
        // 1,844 right, 60 wrong (56.8%, 96.8%); 12 changes (0.95 per 10,000): eignem, eigner, ess,
        // jetzo beside the default's.
        ("de", true) => Floors { fixed: 0.55, precision: 0.955, changes_per_10k: 1.3 },
        // 1,700 right, 32 wrong (52.4%, 98.2%); 9 changes (0.71 per 10,000): ess beside the
        // default's.
        ("de", false) => Floors { fixed: 0.51, precision: 0.97, changes_per_10k: 1.0 },
        _ => unreachable!(),
    }
}

/// Most changes per 10,000 words of our own docs (specs/ and decisions/, English). A rate, since
/// the docs grow. Measured: 218 changes in 512,674 words (4.25 per 10,000), nearly all names of
/// software and terms of the trade typed in small letters (envd, restic, repart, modeset), a few
/// real typos (fundations, negociable, arbitratry, inpout).
const DOCS_CHANGES_PER_10K: f64 = 5.0;
/// The same for the dev variants. Measured: common typos 291 changes (5.67 per 10,000), the 73
/// beyond the default's names and words of the trade lifted (alsa, asker, aes); common slips the
/// default's 218 (4.25).
const DOCS_CHANGES_PER_10K_COMMON_TYPOS: f64 = 6.5;
const DOCS_CHANGES_PER_10K_COMMON_SLIPS: f64 = 5.0;

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn words(language: &str) -> Words {
    kit_autocorrect::read(language, &[crate_dir().join("data")]).expect("the shipped lists")
}

/// A Hunspell pair, decoded from ISO 8859-1 when its affix file says so (de_DE_frami).
fn dictionary(language: &str) -> spellbook::Dictionary {
    let dir = std::env::var_os("KIT_AUTOCORRECT_DICTIONARIES")
        .map(PathBuf::from)
        .expect("KIT_AUTOCORRECT_DICTIONARIES names the folder fetch-dictionaries.sh filled");
    let read = |ext: &str| {
        let name = if language == "en" { "en_US" } else { "de_DE_frami" };
        let path = dir.join(format!("{name}.{ext}"));
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let (aff, dic) = (read("aff"), read("dic"));
    let latin1 = String::from_utf8_lossy(&aff).lines().any(|l| l.trim() == "SET ISO8859-1");
    let text = |b: Vec<u8>| if latin1 { b.iter().map(|&c| c as char).collect() } else { String::from_utf8(b).expect("UTF-8") };
    let aff = text(aff).replacen("SET ISO8859-1", "SET UTF-8", 1);
    spellbook::Dictionary::new(&aff, &text(dic)).expect("the dictionary parses")
}

/// The sample's sentences (`id<TAB>sentence`). Swapping the sample for a fetched one is this
/// function only.
fn sentences(language: &str) -> Vec<String> {
    let path = crate_dir().join(format!("tests/data/{language}.tatoeba.tsv.gz"));
    let mut text = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(std::fs::File::open(&path).expect("the sample")), &mut text).expect("gzip");
    text.lines().filter_map(|l| l.split_once('\t').map(|(_, s)| s.to_string())).collect()
}

/// Words of a sentence, as the bench takes them: split on anything that is not a letter, a digit,
/// `_`, an apostrophe, a dot, `@` or `/`, with what is not a letter or a digit stripped at the
/// edges; only tokens with a letter.
fn tokens(sentence: &str) -> Vec<&str> {
    let keep = |c: char| c.is_alphanumeric() || "_'’.@/".contains(c);
    sentence
        .split(|c: char| !keep(c))
        .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|t| t.chars().any(char::is_alphabetic))
        .collect()
}

/// A small fixed generator (splitmix64), so that the slips are the same on every run.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

/// Each letter's neighbouring keys: beside it, and the two above and below it.
fn neighbours(language: &str) -> HashMap<char, Vec<char>> {
    let keys: &[&str] = if language == "en" { &["qwertyuiop", "asdfghjkl", "zxcvbnm"] } else { &["qwertzuiopü", "asdfghjklöä", "yxcvbnm"] };
    let rows: Vec<Vec<char>> = keys.iter().map(|r| r.chars().collect()).collect();
    let mut out = HashMap::new();
    for (r, row) in rows.iter().enumerate() {
        for (i, &c) in row.iter().enumerate() {
            let (r, i) = (r as isize, i as isize);
            let near = [(r, i - 1), (r, i + 1), (r - 1, i), (r - 1, i + 1), (r + 1, i - 1), (r + 1, i)];
            let found = near
                .iter()
                .filter(|&&(rr, ii)| rr >= 0 && ii >= 0 && (rr as usize) < rows.len() && (ii as usize) < rows[rr as usize].len())
                .map(|&(rr, ii)| rows[rr as usize][ii as usize])
                .collect();
            out.insert(c, found);
        }
    }
    out
}

/// Slips made from `pool`, each with the word it was made from.
fn slips(pool: &[&str], language: &str) -> Vec<(String, String)> {
    let near = neighbours(language);
    let mut rng = Rng(314);
    let mut out = Vec::new();
    while out.len() < SLIPS {
        let w: Vec<char> = pool[rng.below(pool.len())].chars().collect();
        let kind = rng.below(4);
        let i = rng.below(w.len());
        let mut s = w.clone();
        match kind {
            0 if near.contains_key(&w[i]) => s[i] = near[&w[i]][rng.below(near[&w[i]].len())],
            1 if near.contains_key(&w[i]) => s.insert(i + 1, near[&w[i]][rng.below(near[&w[i]].len())]),
            2 if w.len() > 2 => {
                s.remove(i);
            }
            3 if w.len() > 2 && i + 1 < w.len() && w[i] != w[i + 1] => s.swap(i, i + 1),
            _ => continue,
        }
        out.push((s.into_iter().collect(), w.into_iter().collect()));
    }
    out
}

fn correct(words: &Words, dictionary: &spellbook::Dictionary, variant: Variant, word: &str) -> Option<String> {
    words.correction_as(variant, word, |asked| Some(asked.iter().map(|w| dictionary.check(w)).collect()))
}

/// The changes the rule makes over `tokens` (each occurrence), with the dictionary's view.
fn changes<'a>(words: &Words, dictionary: &spellbook::Dictionary, variant: Variant, tokens: &[&'a str]) -> Vec<(&'a str, String)> {
    let mut memo: HashMap<&str, Option<String>> = HashMap::new();
    let mut out = Vec::new();
    for &t in tokens {
        let c = memo.entry(t).or_insert_with(|| if dictionary.check(t) { None } else { correct(words, dictionary, variant, t) });
        if let Some(c) = c {
            out.push((t, c.clone()));
        }
    }
    out
}

fn check(language: &str, variant: Variant) {
    let words = words(language);
    let dictionary = dictionary(language);
    let floors = floors(language, variant);
    let sentences = sentences(language);
    let toks: Vec<&str> = sentences.iter().flat_map(|s| tokens(s)).collect();

    let alphabet: HashSet<char> = words.alphabet().iter().copied().collect();
    let pool: Vec<&str> = toks.iter().copied().filter(|w| w.chars().count() >= 2 && w.chars().all(|c| alphabet.contains(&c))).collect();
    let made = slips(&pool, language);
    let mut intended: HashMap<String, HashSet<String>> = HashMap::new();
    for (s, w) in made {
        intended.entry(s).or_default().insert(w);
    }
    let rejected: Vec<(&String, &HashSet<String>)> = intended.iter().filter(|(s, _)| !dictionary.check(s)).collect();
    let started = std::time::Instant::now();
    let (mut right, mut wrong) = (0usize, 0usize);
    for (s, w) in &rejected {
        match correct(&words, &dictionary, variant, s) {
            Some(c) if w.contains(&c) => right += 1,
            Some(_) => wrong += 1,
            None => {}
        }
    }
    let per_word = started.elapsed() / rejected.len().max(1) as u32;
    let fixed = right as f64 / rejected.len() as f64;
    let precision = right as f64 / (right + wrong).max(1) as f64;

    let found = changes(&words, &dictionary, variant, &toks);
    let per_10k = found.len() as f64 * 10_000.0 / toks.len() as f64;
    println!(
        "{language} ({variant:?}): slips {} made, {} rejected, {right} right, {wrong} wrong: fixed {:.1}%, precision {:.1}%; \
         sample {} sentences, {} words, {} changes, {per_10k:.2} per 10,000; {:?} per slip corrected or not",
        SLIPS,
        rejected.len(),
        fixed * 100.0,
        precision * 100.0,
        sentences.len(),
        toks.len(),
        found.len(),
        per_word,
    );
    let mut seen: Vec<String> = found.iter().map(|(t, c)| format!("{t} -> {c}")).collect::<HashSet<_>>().into_iter().collect();
    seen.sort();
    println!("{language}: the sample's changes: {}", seen.join(", "));
    assert!(fixed >= floors.fixed, "{language}: fixed {fixed:.4} under its floor {}", floors.fixed);
    assert!(precision >= floors.precision, "{language}: precision {precision:.4} under its floor {}", floors.precision);
    assert!(per_10k <= floors.changes_per_10k, "{language}: {per_10k:.2} changes per 10,000 words, over its ceiling {}", floors.changes_per_10k);
}

#[test]
#[ignore = "needs the dictionaries: tests/fetch-dictionaries.sh"]
fn english() {
    check("en", Variant::Measured);
}

#[test]
#[ignore = "needs the dictionaries: tests/fetch-dictionaries.sh"]
fn german() {
    check("de", Variant::Measured);
}

#[test]
#[ignore = "needs the dictionaries: tests/fetch-dictionaries.sh"]
fn english_common_typos() {
    check("en", Variant::CommonTypos);
}

#[test]
#[ignore = "needs the dictionaries: tests/fetch-dictionaries.sh"]
fn german_common_typos() {
    check("de", Variant::CommonTypos);
}

#[test]
#[ignore = "needs the dictionaries: tests/fetch-dictionaries.sh"]
fn english_common_slips() {
    check("en", Variant::CommonSlips);
}

#[test]
#[ignore = "needs the dictionaries: tests/fetch-dictionaries.sh"]
fn german_common_slips() {
    check("de", Variant::CommonSlips);
}

/// Our own prose: the repository's specs and decisions, English, under the MIT licence.
#[test]
#[ignore = "needs the dictionaries: tests/fetch-dictionaries.sh"]
fn our_docs() {
    docs(Variant::Measured, DOCS_CHANGES_PER_10K);
}

#[test]
#[ignore = "needs the dictionaries: tests/fetch-dictionaries.sh"]
fn our_docs_common_typos() {
    docs(Variant::CommonTypos, DOCS_CHANGES_PER_10K_COMMON_TYPOS);
}

#[test]
#[ignore = "needs the dictionaries: tests/fetch-dictionaries.sh"]
fn our_docs_common_slips() {
    docs(Variant::CommonSlips, DOCS_CHANGES_PER_10K_COMMON_SLIPS);
}

fn docs(variant: Variant, ceiling: f64) {
    let words = words("en");
    let dictionary = dictionary("en");
    let root = crate_dir().join("../../..");
    let mut text = Vec::new();
    for dir in ["specs", "decisions"] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(root.join(dir)).expect("the folder").map(|e| e.expect("an entry").path()).collect();
        files.sort();
        for f in files.iter().filter(|f| f.extension().is_some_and(|e| e == "md")) {
            text.push(std::fs::read_to_string(f).expect("a doc"));
        }
    }
    let toks: Vec<&str> = text.iter().flat_map(|t| t.lines()).flat_map(tokens).collect();
    let found = changes(&words, &dictionary, variant, &toks);
    let mut seen: HashMap<String, usize> = HashMap::new();
    for (t, c) in &found {
        *seen.entry(format!("{t} -> {c}")).or_default() += 1;
    }
    let mut seen: Vec<_> = seen.into_iter().collect();
    seen.sort();
    let per_10k = found.len() as f64 * 10_000.0 / toks.len() as f64;
    println!("docs ({variant:?}): {} files, {} words, {} changes, {per_10k:.2} per 10,000: {seen:?}", text.len(), toks.len(), found.len());
    assert!(per_10k <= ceiling, "{per_10k:.2} changes per 10,000 words of our docs, over their ceiling {ceiling}");
}
