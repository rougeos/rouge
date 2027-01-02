//! Which names of a folder the filters of a file dialog let through (packages/apps/README.md, "Filters of a
//! file dialog"). By the names alone: no file is looked at.
//!
//! A name passes a filter that has one pattern or one kind for it:
//!
//! - A pattern is a glob, its case kept.
//! - A kind is a MIME type or `type/*`. The name's own kinds are what the MIME database's globs say, and
//!   everything they are subclasses of, so that `text/plain` lets `x.py` through. Aliases count.
//! - `*/*` and `application/octet-stream` let every name through, as the pattern `*` does.
//! - Every kind is an octet stream in the end. A `type/*` does not follow that last step: `application/*`
//!   would let every name through.
//! - A name the database has no glob for passes by a pattern, or a filter for every file. It is said to be
//!   unknown, so that a dialog can show it all the same.
//!
//! A name that is not text is matched with a stand-in for what is not (U+FFFD), whatever a dialog shows for it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::globs::Glob;
use crate::app_kinds::{self, AppKinds};
use crate::opens::{ANY_FILE, MimeDb, counts_for_type};

/// One filter: a name passes by any of the two.
pub struct Filter {
    pub kinds: Vec<String>,
    pub patterns: Vec<String>,
}

/// Bits, the lowest of a byte first. Of a name: whether its kind is unknown, then one for each filter.
type Bits = Vec<u8>;

fn add(to: &mut [u8], bits: &[u8]) {
    to.iter_mut().zip(bits).for_each(|(to, bits)| *to |= bits);
}

/// The filters that name a thing, by that thing.
struct Named {
    stride: usize,
    filters: HashMap<String, Bits>,
}

impl Named {
    fn new(stride: usize) -> Named {
        Named { stride, filters: HashMap::new() }
    }

    fn add(&mut self, name: &str, bits: &[u8]) {
        let stride = self.stride;
        add(self.filters.entry(name.to_string()).or_insert_with(|| vec![0; stride]), bits);
    }

    fn add_to(&self, row: &mut [u8], name: &str) {
        if let Some(bits) = self.filters.get(name) {
            add(row, bits);
        }
    }
}

/// The filters that ask for a kind, over the database.
struct Kinds {
    db: MimeDb,
    /// The kinds that apps define, where a filter names one the database does not have.
    apps: Option<AppKinds>,
    /// By a MIME type, past aliases.
    kinds: Named,
    /// By the first half of a `type/*`.
    types: Named,
    /// What each of the database's kinds came to, so that each is followed once.
    known: HashMap<u32, Bits>,
}

impl Kinds {
    /// Adds the filters that `name` passes by its kinds, or that these are unknown.
    fn add_to(&mut self, row: &mut [u8], name: &str) {
        let Kinds { db, apps, kinds, types, known } = self;
        let found = db.kind_indexes(name);
        if found.is_empty() {
            let of_apps = apps.as_ref().map_or(&[][..], |apps| apps.of_name(name));
            if of_apps.is_empty() {
                row[0] |= 1;
            }
            for kind in of_apps {
                kinds.add_to(row, kind);
                types.add_to(row, kind.split('/').next().unwrap_or_default());
            }
        }
        for index in found {
            let bits = known.entry(index).or_insert_with(|| {
                let mut bits: Bits = vec![0; kinds.stride];
                for (step, kind) in db.lineage(index).iter().enumerate() {
                    kinds.add_to(&mut bits, kind);
                    if counts_for_type(step, kind) {
                        types.add_to(&mut bits, kind.split('/').next().unwrap_or_default());
                    }
                }
                bits
            });
            add(row, bits);
        }
    }
}

/// For each of `names`, in their order, `filters.len() / 8 + 1` bytes of bits, the lowest of a byte first:
/// whether its kind is unknown, then for each filter whether the name passes it. `mime` is called only when a
/// filter asks for a kind: without one, no name is said to be unknown. `apps`, the kinds that apps define
/// (crate::app_kinds), only when a filter names a kind that `mime` does not have. None, once `is_canceled`.
pub fn match_names<'a>(
    names: impl Iterator<Item = &'a [u8]>, filters: &[Filter], mime: impl FnOnce() -> MimeDb, apps: impl FnOnce(&MimeDb) -> AppKinds, is_canceled: &AtomicBool,
) -> Option<Vec<u8>> {
    let stride = filters.len() / 8 + 1;
    let (mut every, mut patterns, mut wanted) = (vec![0; stride], Named::new(stride), Named::new(stride));
    for (i, filter) in filters.iter().enumerate() {
        let mut own: Bits = vec![0; stride];
        own[(i + 1) / 8] |= 1 << ((i + 1) % 8);
        let kinds: Vec<String> = filter.kinds.iter().map(|k| k.to_ascii_lowercase()).collect();
        if filter.patterns.iter().any(|p| p == "*") || kinds.iter().any(|k| k == "*/*" || k == ANY_FILE) {
            add(&mut every, &own);
            continue;
        }
        filter.patterns.iter().for_each(|p| patterns.add(p, &own));
        kinds.iter().for_each(|k| wanted.add(k, &own));
    }
    let mut by_kind = (!wanted.filters.is_empty()).then(|| {
        let mut found = Kinds { db: mime(), apps: None, kinds: Named::new(stride), types: Named::new(stride), known: HashMap::new() };
        let is_apps = wanted.filters.iter().any(|(kind, _)| !kind.ends_with("/*") && app_kinds::may_be_an_apps(&found.db, &found.db.canonical(kind)));
        found.apps = is_apps.then(|| apps(&found.db));
        for (kind, bits) in &wanted.filters {
            match kind.strip_suffix("/*") {
                Some(of) => found.types.add(of, bits),
                None => match found.db.canonical(kind) {
                    kind if kind == ANY_FILE => add(&mut every, bits),
                    kind => found.kinds.add(&kind, bits),
                },
            }
        }
        found
    });
    let globs: Vec<(Glob, Bits)> = patterns.filters.into_iter().map(|(pattern, bits)| (Glob::new(&pattern), bits)).collect();

    let mut rows = Vec::with_capacity(names.size_hint().0 * stride);
    let mut chars: Vec<char> = Vec::new();
    for name in names {
        if is_canceled.load(Ordering::Relaxed) {
            return None;
        }
        let name = String::from_utf8_lossy(name);
        let at = rows.len();
        rows.extend_from_slice(&every);
        let row = &mut rows[at..];
        if let Some(kinds) = &mut by_kind {
            kinds.add_to(row, &name);
        }
        if !globs.is_empty() {
            chars.clear();
            chars.extend(name.chars());
            globs.iter().filter(|(glob, _)| glob.matches(&chars)).for_each(|(_, bits)| add(row, bits));
        }
    }
    Some(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GLOBS: &str = "50:text/plain:*.txt\n50:text/x-python3:*.py\n50:application/json:*.json\n50:image/png:*.png\n\
        50:image/jpeg:*.jpg\n50:image/vnd.microsoft.icon:*.ico\n50:application/gzip:*.gz\n50:video/x-a:*.amb\n50:audio/x-b:*.amb\n\
        50:application/octet-stream:*.bin\n";
    const SUBCLASSES: &str = "application/json text/plain\n";
    const ALIASES: &str = "image/jpg image/jpeg\napplication/x-any application/octet-stream\n";

    fn db() -> MimeDb {
        MimeDb::parse(GLOBS.as_bytes(), SUBCLASSES.as_bytes(), ALIASES.as_bytes())
    }

    fn filter(kinds: &[&str], patterns: &[&str]) -> Filter {
        let texts = |t: &[&str]| t.iter().map(|t| t.to_string()).collect();
        Filter { kinds: texts(kinds), patterns: texts(patterns) }
    }

    fn rows(names: &[&[u8]], filters: &[Filter], mime: impl FnOnce() -> MimeDb) -> Vec<(bool, Vec<usize>)> {
        let bits = match_names(names.iter().copied(), filters, mime, |_| AppKinds::default(), &AtomicBool::new(false)).unwrap();
        let stride = filters.len() / 8 + 1;
        assert_eq!(bits.len(), names.len() * stride);
        let is_set = |row: &[u8], bit: usize| row[bit / 8] & (1 << (bit % 8)) != 0;
        bits.chunks(stride).map(|row| (is_set(row, 0), (0..filters.len()).filter(|f| is_set(row, f + 1)).collect())).collect()
    }

    /// The names of `names` that one filter lets through.
    fn passing<'a>(names: &[&'a str], kinds: &[&str], patterns: &[&str]) -> Vec<&'a str> {
        let bytes: Vec<&[u8]> = names.iter().map(|n| n.as_bytes()).collect();
        let found = rows(&bytes, &[filter(kinds, patterns)], db);
        names.iter().zip(found).filter(|(_, (_, filters))| !filters.is_empty()).map(|(name, _)| *name).collect()
    }

    const NAMES: [&str; 9] = ["note.txt", "NOTE.TXT", "x.py", "x.json", "a.png", "a.jpg", "a.gz", "a.bin", "what.ever"];

    #[test]
    fn a_kind_lets_through_what_is_of_it() {
        assert_eq!(passing(&NAMES, &["text/plain"], &[]), ["note.txt", "NOTE.TXT", "x.py", "x.json"]);
        assert_eq!(passing(&NAMES, &["text/*"], &[]), ["note.txt", "NOTE.TXT", "x.py", "x.json"]);
        assert_eq!(passing(&NAMES, &["text/x-python3"], &[]), ["x.py"]);
        assert_eq!(passing(&NAMES, &["IMAGE/*"], &[]), ["a.png", "a.jpg"]);
        assert_eq!(passing(&NAMES, &["image/jpg"], &[]), ["a.jpg"], "an alias");
        assert_eq!(passing(&NAMES, &["application/*"], &[]), ["x.json", "a.gz", "a.bin"], "not all that is an octet stream");
        assert_eq!(passing(&["x.amb"], &["audio/x-b"], &[]), ["x.amb"], "the second of its two kinds");
        for nothing in ["", "text", "/", "text/", "image/*g", "inode/directory"] {
            assert!(passing(&NAMES, &[nothing], &[]).is_empty(), "{nothing:?}");
        }
    }

    #[test]
    fn a_pattern_keeps_its_case() {
        assert_eq!(passing(&NAMES, &[], &["*.txt"]), ["note.txt"]);
        assert_eq!(passing(&NAMES, &[], &["*.[tT][xX][tT]"]), ["note.txt", "NOTE.TXT"]);
        assert_eq!(passing(&["a.ico", "a.ICO", "a.Ico", "ico"], &[], &["*.[iI][cC][oO]"]), ["a.ico", "a.ICO", "a.Ico"]);
        assert_eq!(passing(&NAMES, &["image/*"], &["*.ever", "x.*"]), ["x.py", "x.json", "a.png", "a.jpg", "what.ever"], "both in one filter");
    }

    #[test]
    fn a_filter_for_every_file_needs_no_database() {
        for (kind, pattern) in [("*/*", "none"), ("application/octet-stream", "none"), ("Application/Octet-Stream", "none"), ("none", "*")] {
            let names: [&[u8]; 2] = [b"what.ever", b"a.png"];
            let found = rows(&names, &[filter(&[kind], &[pattern])], || panic!("read for {kind} {pattern}"));
            assert_eq!(found, [(false, vec![0]), (false, vec![0])]);
        }
        let found = rows(&[b"what.ever"], &[filter(&[], &["*.ever"])], || panic!("read for a pattern"));
        assert_eq!(found, [(false, vec![0])]);
        // By an alias: only the database knows.
        assert_eq!(passing(&NAMES, &["application/x-any"], &[]), NAMES);
    }

    #[test]
    fn a_name_without_a_kind_is_said_to_be_unknown() {
        let filters = [filter(&["image/*", "application/*"], &[]), filter(&["*/*"], &[]), filter(&["text/plain"], &["*.ever"])];
        assert_eq!(rows(&[b"what.ever", b"what", b"a.png"], &filters, db), [(true, vec![1, 2]), (true, vec![1]), (false, vec![0, 1])]);
        // Without a database every name is.
        assert_eq!(rows(&[b"a.png", b"a.ever"], &filters, MimeDb::default), [(true, vec![1]), (true, vec![1, 2])]);
    }

    #[test]
    fn a_name_that_is_not_text_is_matched_with_stand_ins() {
        let filters = [filter(&["image/png"], &[]), filter(&[], &["*.png"]), filter(&[], &["caf?.png"])];
        assert_eq!(rows(&[b"caf\xff.png", b"caf\xc3\xa9.png", b"\xff"], &filters, db), [(false, vec![0, 1, 2]), (false, vec![0, 1, 2]), (true, vec![])]);
    }

    #[test]
    fn many_filters_keep_their_places() {
        // As many as a dialog may have, each for its own names, on both sides of each byte's end.
        let filters: Vec<Filter> = (0..256).map(|i| filter(&[], &[&format!("{i}.*"), "all.*"])).collect();
        let names: Vec<String> = (0..256).map(|i| format!("{i}.x")).chain(["all.x".into(), "none".into()]).collect();
        let bytes: Vec<&[u8]> = names.iter().map(|n| n.as_bytes()).collect();
        let found = rows(&bytes, &filters, db);
        for (i, (_, passed)) in found[..256].iter().enumerate() {
            assert_eq!(passed, &[i]);
        }
        assert_eq!(found[256].1, (0..256).collect::<Vec<_>>());
        assert!(found[257].1.is_empty());
        assert!(rows(&[], &filters, db).is_empty());
        assert_eq!(rows(&[b"a.png"], &[], db), [(false, vec![])]);
    }

    #[test]
    fn a_match_given_up_ends() {
        let is_canceled = AtomicBool::new(false);
        let mut asked = 0;
        let names = std::iter::repeat_n(&b"a.png"[..], 1_000).inspect(|_| {
            asked += 1;
            is_canceled.store(asked == 10, Ordering::Relaxed);
        });
        assert!(match_names(names, &[filter(&["image/png"], &[])], db, |_| AppKinds::default(), &is_canceled).is_none());
        assert_eq!(asked, 10);
    }
}
