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
//! Where it runs: on the thread that asks, which may be an interface thread. It waits for
//! nothing: a [`Library`] loads a language's lists on a thread of its own and answers `None`
//! until they are there, and the dictionary's answer is the caller's, which says `None` when it
//! does not know (then nothing is corrected). A correction costs a few hundred look-ups in
//! sorted lists and one call to the dictionary.

mod load;

pub use load::{data_dirs, read, Library};

use std::collections::{HashMap, HashSet};
use std::io::Read;

/// How many times as frequent as the next candidate the correction must be.
pub const RATIO: f64 = 30.0;

/// The correction of `word` in a field checked in several languages: `None` when the dictionary
/// of any of them accepts the word, or when none of them is loaded; else the correction their
/// rules agree on, and `None` when two give different ones. A language takes part when its
/// dictionary is loaded (`accepted` answers for it) and it has lists (`words_of` gives them);
/// a loaded language without lists only vetoes, by accepting the word.
pub fn correction_in(
    languages: &[&str],
    word: &str,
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
        if let Some(c) = words.correction(word, |asked| accepted(language, asked)) {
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
        let mut ceiling = f64::INFINITY;
        for _ in 0..top_len {
            let line = lines.next().ok_or("the file ends inside the top")?;
            let (w, n) = line.split_once('\t').ok_or_else(|| format!("a top line without a count: {line:?}"))?;
            let n: f64 = n.parse().map_err(|_| format!("a count that is not a number: {line:?}"))?;
            ceiling = ceiling.min(n);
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
        Ok(Words { language, alphabet, top, ceiling, known, starts, never })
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

    /// Whether the rule never corrects into `word`.
    pub fn is_never(&self, word: &str) -> bool {
        self.never.contains(word)
    }

    /// The correction of `word`, or `None`. `accepted` is asked once, with `word` first and then
    /// the candidates, and says for each whether the user's dictionary of this language accepts
    /// it (learned words included), or `None` when it does not know: then nothing is corrected.
    pub fn correction(&self, word: &str, accepted: impl FnOnce(&[&str]) -> Option<Vec<bool>>) -> Option<String> {
        if !self.is_correctable(word) || self.is_known(word) {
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
