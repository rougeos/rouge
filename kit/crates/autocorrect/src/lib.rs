//! The rule that corrects a typed word (kit/docs/proposals/autocorrect.md and
//! autocorrect-data.md; D216), with its word lists and their loader. It names no renderer and
//! no dictionary: the caller says which words the user's dictionary accepts.
//!
//! The rule, for one language: a typed word is corrected only when
//! - every letter of it is a small letter of the language's alphabet (so no capital, digit,
//!   apostrophe, dot, `@`, `/` or `_`, and no letter of another script), and it is at most
//!   [`MAX_LETTERS`] letters long;
//! - the user's dictionary rejects it, and it is not among the list's known words (its top
//!   300,000, which hold the names, brands and slang the dictionary lacks);
//! - of the words one edit away (a letter dropped, added or replaced, two neighbours swapped,
//!   keeping the first letter or swapping the first two) that the dictionary accepts, the most
//!   frequent is in the list's top 20,000 and at least [`RATIO`] times as frequent as the next
//!   one; a known word outside the top counts as frequent as the last word of the top;
//! - and that word is not on the language's never list (words it never corrects into).
//!
//! Two variants, off by default, lift the protection of known words for the common misspellings
//! in print: a known word outside the top whose correction is among the [`COMMON_TOP`] most
//! frequent words ([`Variant::CommonTypos`]), and the same only when the correction swaps two
//! neighbouring letters or doubles or undoubles a letter ([`Variant::CommonSlips`]). They are a
//! dev setting while the owner chooses (T343).
//!
//! Where it runs: on the thread that asks, which may be an interface thread. It waits for
//! nothing: a [`Library`] loads a language's lists on a thread of its own and answers `None`
//! until they are there, and the dictionary's answer is the caller's, which says `None` when it
//! does not know (then nothing is corrected). A correction costs a few hundred look-ups in
//! sorted lists and one call to the dictionary.

mod load;

pub use load::{data_dirs, read, Library};

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::atomic::{AtomicU8, Ordering};

/// How many times as frequent as the next candidate the correction must be.
pub const RATIO: f64 = 30.0;

/// For [`Variant::CommonTypos`]: how high in the top a known word's correction must rank.
pub const COMMON_TOP: usize = 1_000;

/// Which form of the rule corrects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// The rule as measured and shipped: a known word is never corrected.
    Measured,
    /// Also a known word outside the top whose correction ranks in the first [`COMMON_TOP`]
    /// (`teh`, `thier`, `goverment`): the bench's "A-1000" (docs/proposals/autocorrect.md).
    CommonTypos,
    /// [`Self::CommonTypos`], but only a correction that swaps two neighbouring letters (`teh`),
    /// drops one of a doubled pair (`untill`) or doubles a letter (`adress`): the bench's
    /// "A-1000-T2".
    CommonSlips,
}

static VARIANT: AtomicU8 = AtomicU8::new(0);

/// Dev setting (T343): the variant that corrects in this process, until the owner chooses one.
/// Set from the canvas; not an interface to write an app against.
pub fn set_variant(variant: Variant) {
    VARIANT.store(variant as u8, Ordering::Relaxed);
}

static DEV_STAND_IN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Dev setting (T343): where the platform's checker cannot be asked which words it accepts
/// (macOS), let the English word list stand in for the dictionary ([`Words::dev_stand_in_accepts`]), so
/// that the owner can type into the canvas there. Never on our OS, whose dictionary is real.
pub fn set_dev_stand_in(on: bool) {
    DEV_STAND_IN.store(on, Ordering::Relaxed);
}

/// Whether the dev stand-in is on.
pub fn dev_stand_in() -> bool {
    DEV_STAND_IN.load(Ordering::Relaxed)
}

/// The variant that corrects in this process ([`Variant::Measured`] unless set).
pub fn variant() -> Variant {
    match VARIANT.load(Ordering::Relaxed) {
        1 => Variant::CommonTypos,
        2 => Variant::CommonSlips,
        _ => Variant::Measured,
    }
}

/// The correction of `word` in a field checked in several languages: `None` when the dictionary
/// of any of them accepts the word, or when none of them is loaded; else the correction their
/// rules agree on, and `None` when two give different ones. A language takes part when its
/// dictionary is loaded (`accepted` answers for it) and it has lists (`words_of` gives them);
/// a loaded language without lists only vetoes, by accepting the word.
pub fn correction_in(
    languages: &[&str],
    word: &str,
    variant: Variant,
    words_of: impl Fn(&str) -> Option<std::sync::Arc<Words>>,
    accepted: impl Fn(&str, &[&str]) -> Option<Vec<bool>>,
) -> Option<String> {
    let mut loaded = Vec::new();
    for &language in languages {
        match accepted(language, &[word]).and_then(|v| v.first().copied()) {
            Some(true) => return None,
            Some(false) => loaded.push(language),
            None => {}
        }
    }
    let mut found: Option<String> = None;
    for &language in &loaded {
        let Some(words) = words_of(language) else { continue };
        if let Some(c) = words.correction_as(variant, word, |asked| accepted(language, asked)) {
            match &found {
                Some(f) if *f != c => return None,
                _ => found = Some(c),
            }
        }
    }
    found
}

/// Longer words are left alone (their candidates grow with their length, and a word this long
/// is rarely a slip of the fingers).
pub const MAX_LETTERS: usize = 32;

/// One language's lists, as `data/LANG.words.gz` and `data/LANG.never` hold them.
pub struct Words {
    language: String,
    alphabet: Vec<char>,
    /// The top words with their counts per billion.
    top: HashMap<Box<str>, f64>,
    /// The first [`COMMON_TOP`] words of the top.
    common: HashSet<Box<str>>,
    /// The count of the last word of the top: what a known word outside it counts as.
    ceiling: f64,
    /// The other known words, sorted, one after another; `starts` holds where each begins.
    known: String,
    starts: Vec<u32>,
    never: HashSet<Box<str>>,
}

impl Words {
    /// From the bytes of a `LANG.words.gz` file and the text of its `LANG.never` file.
    pub fn parse(words_gz: &[u8], never: &str) -> Result<Words, String> {
        let mut text = String::new();
        flate2::read::GzDecoder::new(words_gz).read_to_string(&mut text).map_err(|e| format!("not a gzip file of UTF-8 text: {e}"))?;
        Words::from_text(&text, never)
    }

    /// From the text of a words file (gunzipped) and of a never file.
    pub fn from_text(words: &str, never: &str) -> Result<Words, String> {
        let mut lines = words.split('\n');
        if lines.next() != Some("kit-autocorrect words 1 front-coded") {
            return Err("not a kit-autocorrect words file of version 1".into());
        }
        let mut field = HashMap::new();
        for line in lines.by_ref() {
            if line.is_empty() {
                break;
            }
            let (k, v) = line.split_once(' ').ok_or_else(|| format!("a header line without a value: {line:?}"))?;
            field.insert(k, v);
        }
        let get = |k: &str| field.get(k).copied().ok_or_else(|| format!("no {k} in the header"));
        let number = |k: &str| get(k)?.parse::<usize>().map_err(|_| format!("{k} is not a number"));
        let language = get("language")?.to_string();
        let alphabet: Vec<char> = get("alphabet")?.chars().collect();
        let (top_len, known_len) = (number("top")?, number("known")?);
        if alphabet.is_empty() || top_len == 0 || known_len < top_len {
            return Err("an empty alphabet or list".into());
        }

        let mut top = HashMap::with_capacity(top_len);
        let mut common = HashSet::with_capacity(COMMON_TOP);
        let mut ceiling = f64::INFINITY;
        for i in 0..top_len {
            let line = lines.next().ok_or("the file ends inside the top")?;
            let (w, n) = line.split_once('\t').ok_or_else(|| format!("a top line without a count: {line:?}"))?;
            let n: f64 = n.parse().map_err(|_| format!("a count that is not a number: {line:?}"))?;
            ceiling = ceiling.min(n);
            if i < COMMON_TOP {
                common.insert(Box::from(w));
            }
            top.insert(Box::from(w), n);
        }
        if top.len() != top_len {
            return Err("a word twice in the top".into());
        }

        let mut known = String::new();
        let mut starts = Vec::with_capacity(known_len - top_len);
        // Each line: one character, '0' plus how many characters it shares with the word
        // before, then the rest of the word.
        let mut previous = 0..0;
        for _ in top_len..known_len {
            let line = lines.next().ok_or("the file ends inside the known words")?;
            let mut chars = line.chars();
            let shared = chars.next().and_then(|c| (c as usize).checked_sub('0' as usize)).ok_or("a known word without its shared length")?;
            let head: String = known[previous.clone()].chars().take(shared).collect();
            if head.chars().count() != shared {
                return Err(format!("a known word sharing more than the word before has: {line:?}"));
            }
            let start = known.len();
            known.push_str(&head);
            known.push_str(chars.as_str());
            if start == known.len() || (!starts.is_empty() && known[start..] <= known[previous.clone()]) {
                return Err(format!("the known words are empty or not sorted at {:?}", &known[start..]));
            }
            starts.push(u32::try_from(start).map_err(|_| "the known words are too long")?);
            previous = start..known.len();
        }
        if lines.any(|l| !l.is_empty()) {
            return Err("lines after the known words".into());
        }

        let never = never.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(Box::from).collect();
        Ok(Words { language, alphabet, top, common, ceiling, known, starts, never })
    }

    /// The language the lists are of (`en`).
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The small letters of the language: a word of others is never corrected.
    pub fn alphabet(&self) -> &[char] {
        &self.alphabet
    }

    /// How many words the top holds, and how many the known words, the top included.
    pub fn sizes(&self) -> (usize, usize) {
        (self.top.len(), self.top.len() + self.starts.len())
    }

    /// Whether the list knows `word` (its top 300,000): such a word is never corrected.
    pub fn is_known(&self, word: &str) -> bool {
        if self.top.contains_key(word) {
            return true;
        }
        let at = |i: usize| {
            let start = self.starts[i] as usize;
            let end = self.starts.get(i + 1).map_or(self.known.len(), |&e| e as usize);
            &self.known[start..end]
        };
        let (mut lo, mut hi) = (0, self.starts.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            match at(mid).cmp(word) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return true,
            }
        }
        false
    }

    /// Whether the rule may look at `word` at all: small letters of the alphabet only, and not
    /// too long.
    pub fn is_correctable(&self, word: &str) -> bool {
        let n = word.chars().count();
        n > 0 && n <= MAX_LETTERS && word.chars().all(|c| self.alphabet.contains(&c))
    }

    /// Dev (T343): what the stand-in for a dictionary accepts: a word of the top, and a known
    /// word that is not one edit from one of the first [`COMMON_TOP`] words (so `teh` and `wifi`
    /// are refused, as a dictionary refuses them, and `renderer` is accepted). It refuses every
    /// word the list does not know, where a real dictionary accepts many.
    pub fn dev_stand_in_accepts(&self, word: &str) -> bool {
        self.top.contains_key(word)
            || (self.is_known(word) && !self.candidates(word).iter().any(|c| self.common.contains(c.as_str())))
    }

    /// Whether the rule never corrects into `word`.
    pub fn is_never(&self, word: &str) -> bool {
        self.never.contains(word)
    }

    /// The correction of `word`, or `None`. `accepted` is asked once, with `word` first and then
    /// the candidates, and says for each whether the user's dictionary of this language accepts
    /// it (learned words included), or `None` when it does not know: then nothing is corrected.
    pub fn correction(&self, word: &str, accepted: impl FnOnce(&[&str]) -> Option<Vec<bool>>) -> Option<String> {
        self.correction_as(Variant::Measured, word, accepted)
    }

    /// [`Self::correction`] by a variant of the rule.
    pub fn correction_as(&self, variant: Variant, word: &str, accepted: impl FnOnce(&[&str]) -> Option<Vec<bool>>) -> Option<String> {
        if !self.is_correctable(word) {
            return None;
        }
        // A known word: never in the measured rule; for common typos, only outside the top, and
        // then only into one of the first words.
        let lifted = self.is_known(word);
        if lifted && (variant == Variant::Measured || self.top.contains_key(word)) {
            return None;
        }
        let candidates = self.candidates(word);
        if candidates.is_empty() {
            return None;
        }
        let mut asked: Vec<&str> = Vec::with_capacity(candidates.len() + 1);
        asked.push(word);
        asked.extend(candidates.iter().map(String::as_str));
        let verdicts = accepted(&asked)?;
        if verdicts.len() != asked.len() || verdicts[0] {
            return None;
        }
        let mut found: Vec<(f64, &str)> = candidates
            .iter()
            .zip(&verdicts[1..])
            .filter(|&(_, &ok)| ok)
            .map(|(c, _)| (self.top.get(c.as_str()).copied().unwrap_or(self.ceiling), c.as_str()))
            .collect();
        found.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.cmp(a.1)));
        let (best, chosen) = *found.first()?;
        if !self.top.contains_key(chosen) || self.never.contains(chosen) {
            return None;
        }
        if lifted && (!self.common.contains(chosen) || (variant == Variant::CommonSlips && !is_swap_or_doubling(word, chosen))) {
            return None;
        }
        if found.get(1).is_some_and(|&(next, _)| best < RATIO * next) {
            return None;
        }
        Some(chosen.to_string())
    }

    /// The words of the list one edit from `word` (see the crate's documentation), sorted.
    /// Words the list does not hold could never be chosen, nor stop a choice, so they are left
    /// out before the dictionary is asked.
    pub fn candidates(&self, word: &str) -> Vec<String> {
        let w: Vec<char> = word.chars().collect();
        let n = w.len();
        let mut out = HashSet::new();
        let mut keep = |c: Vec<char>| {
            let s: String = c.into_iter().collect();
            if !s.is_empty() && s != word && self.is_known(&s) {
                out.insert(s);
            }
        };
        for i in 1..n {
            let mut c = w.clone();
            c.remove(i);
            keep(c);
        }
        for i in 0..n.saturating_sub(1) {
            if w[i] != w[i + 1] {
                let mut c = w.clone();
                c.swap(i, i + 1);
                keep(c);
            }
        }
        for i in 1..n {
            for &a in &self.alphabet {
                if a != w[i] {
                    let mut c = w.clone();
                    c[i] = a;
                    keep(c);
                }
            }
        }
        for i in 1..=n {
            for &a in &self.alphabet {
                let mut c = w.clone();
                c.insert(i, a);
                keep(c);
            }
        }
        let mut out: Vec<String> = out.into_iter().collect();
        out.sort();
        out
    }
}

/// Whether `to` is `from` with two neighbouring letters swapped, one of a doubled pair dropped,
/// or a letter doubled.
fn is_swap_or_doubling(from: &str, to: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (from.chars().collect(), to.chars().collect());
    // `long` with its letter at `i` taken out is `short`, and that letter doubles a neighbour.
    let undoubled = |long: &[char], short: &[char]| {
        (0..long.len()).any(|i| {
            long[..i] == short[..i]
                && long[i + 1..] == short[i..]
                && ((i > 0 && long[i - 1] == long[i]) || long.get(i + 1) == Some(&long[i]))
        })
    };
    if a.len() == b.len() {
        let differ: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
        differ.len() == 2 && differ[1] == differ[0] + 1 && a[differ[0]] == b[differ[1]] && a[differ[1]] == b[differ[0]]
    } else if a.len() == b.len() + 1 {
        undoubled(&a, &b)
    } else if b.len() == a.len() + 1 {
        undoubled(&b, &a)
    } else {
        false
    }
}
