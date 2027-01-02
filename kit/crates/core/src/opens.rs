//! What an app opens (T558; docs/app-structure.md, "What an app opens"; the design in
//! docs/proposals/opens.md): the kinds its declaration names (`kit.opens`, which the launcher
//! passes as `KIT_OPENS`), the kind of a path, and the check an open launch passes before any of
//! the app's code sees it, on the bus and from the command line alike.
//!
//! The kind of a path:
//!
//! - A folder, by `stat`, which follows links: `inode/directory`.
//! - Another thing that is not a regular file (a socket, a pipe, a device): its own `inode/` kind,
//!   whatever its name says.
//! - A regular file: by its name, the last part of the path as given, against the globs of the
//!   MIME database (`globs2`), never by its content. The weightiest globs that match are kept,
//!   then the longest of those; when they name more than one kind, the file may be any of them
//!   (the database would read the content to choose, which this never does), and the open is
//!   taken if any of them is declared. No glob: `application/octet-stream`.
//! - A path that cannot be `stat`ed: refused, `Unreadable`.
//!
//! A kind is declared when it, or a kind it is a subclass of, matches one the app names: the
//! database's `subclasses`, and the two subclasses the database's specification makes implicit
//! (every `text/` kind is a `text/plain`; every kind but the `inode/` ones is an
//! `application/octet-stream`), followed to [`MAX_DEPTH`] steps, so that a loop in the file ends.
//! `type/*` matches every kind under its type, but for that last step: every file is an octet stream in
//! the end, and `application/*` is not every file ([`counts_for_type`]). Kinds are compared without case, after the
//! database's `aliases`.
//!
//! The database of this check is always the image's, `/usr/share/mime`, whatever the environment says: the
//! kinds that installed apps define (crate::app_kinds), which the opener and the file dialogs read
//! too, are not read here. It is read once, before
//! the first path of the first open is judged, and only for an app that declares a kind outside
//! `inode/`: one that opens only folders (or other `inode/` kinds, taken as written) never reads
//! it. So a request gets one decision whatever the order of its paths. A line of its files that
//! is not text is left out, the rest kept. Where it is missing every file is
//! `application/octet-stream`, said once in the app's log. A person's own additions to it (under
//! their home) are not read.
//!
//! An app may also declare the one place whose files and folders it opens (`kit.opensWithin`,
//! T630), by a word: "home", the folder the person's own files are in. A path is judged against it
//! before its kind ([`Within`]).
//!
//! An app may declare schemes of links it takes as well (`kit.links`, T646; `KIT_LINKS`). An open
//! with such a link names no file: [`launch::check_link`] is its whole check, before any of the
//! above and with nothing read.
//!
//! The check is a gate on what the app is asked to do, not a guarantee about the file: the path
//! may be replaced between the check and the app's own open, and the app handles what it finds.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use crate::globs::{Glob, WILDCARDS};
use crate::launch::{self, Refusal};
use crate::stuck::{Late, Stuck};

/// A folder's kind.
pub const FOLDER: &str = "inode/directory";
/// A file no glob names: any stream of bytes.
pub const ANY_FILE: &str = "application/octet-stream";
/// How many subclass steps are followed from a kind before giving up: the database's chains are
/// at most four or five deep.
pub const MAX_DEPTH: usize = 16;
/// The most kinds an app may declare.
pub const MAX_DECLARED: usize = 256;
/// Where the image's MIME database is.
pub const MIME_DIR: &str = "/usr/share/mime";

/// One part of a MIME type, as RFC 6838 names them: a letter or a digit, then at most 126 of
/// letters, digits and `!#$&^_.+-`.
fn is_mime_part(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty() && b.len() <= 127 && b[0].is_ascii_alphanumeric() && b.iter().all(|c| c.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(c))
}

/// Whether `kind` is one an app may declare: `type/subtype` or `type/*` (declaration.mjs,
/// kindProblem, is the same rule).
pub fn is_declarable(kind: &str) -> bool {
    match kind.split_once('/') {
        Some((t, s)) => is_mime_part(t) && (s == "*" || is_mime_part(s)),
        None => false,
    }
}

/// The kinds as the launcher passes them (`KIT_OPENS`): separated by commas, each declarable;
/// lowercased. Empty: none.
pub fn parse_opens(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for k in s.split(',').filter(|k| !k.is_empty()) {
        if !is_declarable(k) {
            return Err(format!("{} is not a MIME type (type/subtype or type/*)", launch::printable(k)));
        }
        let k = k.to_ascii_lowercase();
        if !out.contains(&k) {
            out.push(k);
        }
        if out.len() > MAX_DECLARED {
            return Err(format!("more than {MAX_DECLARED} kinds"));
        }
    }
    Ok(out)
}

/// One glob of the database: how it ranks among those that match a name (its weight, whether it is a
/// whole name, its length, whether it keeps case), and the kind it gives.
struct Rule {
    rank: (u32, bool, usize, bool),
    /// An index into [`MimeDb::kinds`].
    kind: u32,
    /// Its place in the database.
    order: u32,
}

/// Rules by what finds them, so that a name is not tried against every one of them.
#[derive(Default)]
struct Rules {
    /// Those for one name (`makefile`).
    whole: HashMap<Box<str>, Vec<Rule>>,
    /// Those for an ending with a dot (`.tar.gz`, of `*.tar.gz`): nearly all.
    endings: HashMap<Box<str>, Vec<Rule>>,
    /// The rest (`*~`, `readme*`, `*.[0-9]mod`), each tried.
    others: Vec<(Glob, Rule)>,
}

impl Rules {
    fn add(&mut self, pattern: &str, rule: Rule) {
        if !pattern.contains(WILDCARDS) {
            return self.whole.entry(pattern.into()).or_default().push(rule);
        }
        match pattern.strip_prefix('*').filter(|end| end.starts_with('.') && !end.contains(WILDCARDS)) {
            Some(end) => self.endings.entry(end.into()).or_default().push(rule),
            None => self.others.push((Glob::new(pattern), rule)),
        }
    }

    /// Gives `offer` each rule that matches `name`.
    fn each<'a>(&'a self, name: &str, offer: &mut impl FnMut(&'a Rule)) {
        self.whole.get(name).into_iter().flatten().for_each(&mut *offer);
        for (at, _) in name.match_indices('.') {
            self.endings.get(&name[at..]).into_iter().flatten().for_each(&mut *offer);
        }
        if !self.others.is_empty() {
            let chars: Vec<char> = name.chars().collect();
            self.others.iter().filter(|(glob, _)| glob.matches(&chars)).for_each(|(_, rule)| offer(rule));
        }
    }
}

/// The parts of the MIME database the check reads: globs, subclasses and aliases (the
/// shared-mime-info specification's `globs2`, `subclasses` and `aliases` files). Kinds lowercased.
#[derive(Default)]
pub struct MimeDb {
    kinds: Vec<Box<str>>,
    /// The names of `kinds` that have capitals in the database, as they are there.
    capitals: HashMap<Box<str>, Box<str>>,
    /// The globs that keep case, for a name as it is.
    as_written: Rules,
    /// The others, lowercased, for a name lowercased.
    any_case: Rules,
    parents: HashMap<Box<str>, Vec<Box<str>>>,
    aliases: HashMap<Box<str>, Box<str>>,
}

impl MimeDb {
    /// The database from its files' bytes. A line that cannot be read (not text, or not of the
    /// file's form) is left out: the database is the system's, and one bad line does not lose the
    /// rest.
    pub fn parse(globs2: &[u8], subclasses: &[u8], aliases: &[u8]) -> MimeDb {
        let mut db = MimeDb::default();
        let mut index: HashMap<String, u32> = HashMap::new();
        for (order, line) in text_lines(globs2).enumerate() {
            // weight:kind:glob[:flags], the glob holding no colon in practice; flags after it.
            let mut parts = line.splitn(4, ':');
            let (Some(weight), Some(kind), Some(pattern)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let Ok(weight) = weight.parse::<u32>() else { continue };
            // `__NOGLOBS__` clears the globs of a database read before this one: one is read here.
            if pattern.is_empty() || pattern == "__NOGLOBS__" || !kind.contains('/') {
                continue;
            }
            let is_case_sensitive = parts.next().is_some_and(|flags| flags.split(',').any(|f| f == "cs"));
            let written = kind;
            let kind = kind.to_ascii_lowercase();
            if kind != written {
                db.capitals.insert(kind.as_str().into(), written.into());
            }
            let next = db.kinds.len() as u32;
            let i = *index.entry(kind.clone()).or_insert_with(|| {
                db.kinds.push(kind.into());
                next
            });
            let (rules, pattern) = if is_case_sensitive { (&mut db.as_written, pattern.to_string()) } else { (&mut db.any_case, pattern.to_lowercase()) };
            let rank = (weight, !pattern.contains(WILDCARDS), pattern.chars().count(), is_case_sensitive);
            rules.add(&pattern, Rule { rank, kind: i, order: order as u32 });
        }
        for line in text_lines(subclasses) {
            if let Some((child, parent)) = line.split_once(' ') {
                db.parents.entry(child.to_ascii_lowercase().into()).or_default().push(parent.trim().to_ascii_lowercase().into());
            }
        }
        for line in text_lines(aliases) {
            if let Some((alias, kind)) = line.split_once(' ') {
                db.aliases.insert(alias.to_ascii_lowercase().into(), kind.trim().to_ascii_lowercase().into());
            }
        }
        db
    }

    /// The kind `kind` names, past an alias; lowercased.
    pub fn canonical(&self, kind: &str) -> String {
        let k = kind.to_ascii_lowercase();
        self.aliases.get(k.as_str()).map(|c| c.to_string()).unwrap_or(k)
    }

    /// The kinds that a glob gives, past aliases. One can come more than once.
    pub fn kinds(&self) -> impl Iterator<Item = String> {
        self.kinds.iter().map(|kind| self.canonical(kind))
    }

    /// Whether the database has `kind` (lowercased) at all: by a glob, an alias or a subclass.
    pub fn knows(&self, kind: &str) -> bool {
        self.aliases.contains_key(kind)
            || self.aliases.values().any(|k| &**k == kind)
            || self.parents.contains_key(kind)
            || self.parents.values().any(|all| all.iter().any(|k| &**k == kind))
            || self.kinds.iter().any(|k| &**k == kind)
    }

    /// The file that describes `kind` (canonical, lowercased), in the database's folder.
    pub fn file_of(&self, kind: &str) -> String {
        format!("{}.xml", self.capitals.get(kind).map_or(kind, |written| &**written))
    }

    /// Of each kind, past aliases, the endings that give it to a file (`png`, `tar.gz`), in the database's order.
    pub fn endings(&self) -> HashMap<String, Vec<String>> {
        let each = [&self.any_case, &self.as_written].into_iter().flat_map(|rules| &rules.endings);
        let mut all: Vec<(u32, &str, String)> = each.flat_map(|(ending, rules)| rules.iter().map(move |rule| (rule.order, &ending[..], self.canonical(&self.kinds[rule.kind as usize])))).collect();
        all.sort();
        let mut out: HashMap<String, Vec<String>> = HashMap::new();
        for (_, ending, kind) in all {
            // Another kind may have the ending with more weight.
            if self.file_kinds(&format!("a{ending}")).contains(&kind) {
                let own = out.entry(kind).or_default();
                let ending = ending[1..].to_string();
                if !own.contains(&ending) {
                    own.push(ending);
                }
            }
        }
        out
    }

    /// The kinds a file of this name may be, as the shared MIME-info specification ranks globs:
    /// every glob competes, one that keeps case against the name as it is and the others against
    /// it lowercased; the weightiest win, then a whole name (`Makefile`) before a pattern, then the
    /// longest pattern, then, at the same weight and length, one that keeps case (`main.C` is C++,
    /// not C). None when no glob matches.
    pub fn kinds_of_name(&self, name: &str) -> Vec<String> {
        self.kind_indexes(name).into_iter().map(|i| self.kinds[i as usize].to_string()).collect()
    }

    /// [`kinds_of_name`](Self::kinds_of_name), each as a number of this database's own, for
    /// [`lineage`](Self::lineage).
    pub fn kind_indexes<'a>(&'a self, name: &str) -> Vec<u32> {
        let mut best: Vec<&'a Rule> = Vec::new();
        let mut offer = |rule: &'a Rule| {
            match best.first().map_or(Ordering::Greater, |b| rule.rank.cmp(&b.rank)) {
                Ordering::Less => return,
                Ordering::Equal => {}
                Ordering::Greater => best.clear(),
            }
            best.push(rule);
        };
        self.any_case.each(&name.to_lowercase(), &mut offer);
        self.as_written.each(name, &mut offer);
        best.sort_by_key(|rule| rule.order);
        let mut found: Vec<u32> = Vec::with_capacity(best.len());
        for rule in best {
            if !found.contains(&rule.kind) {
                found.push(rule.kind);
            }
        }
        found
    }

    /// The kind that [`kind_indexes`](Self::kind_indexes) gave as `index`, past aliases, then every kind it is a
    /// subclass of.
    pub fn lineage(&self, index: u32) -> Vec<String> {
        self.with_parents(self.canonical(&self.kinds[index as usize]))
    }

    /// The database in the folder `dir`: its globs are needed, the rest may be missing.
    pub fn read(dir: &Path) -> std::io::Result<MimeDb> {
        let read = |f: &str| std::fs::read(dir.join(f));
        Ok(MimeDb::parse(&read("globs2")?, &read("subclasses").unwrap_or_default(), &read("aliases").unwrap_or_default()))
    }

    /// The kinds a regular file of this name is, past aliases: at least one, [`ANY_FILE`] when no
    /// glob matches.
    pub fn file_kinds(&self, name: &str) -> Vec<String> {
        let found = self.kinds_of_name(name);
        if found.is_empty() { vec![ANY_FILE.to_string()] } else { found.iter().map(|k| self.canonical(k)).collect() }
    }

    /// The kinds `kind` is a subclass of, from the database and the two implicit rules.
    fn parents_of(&self, kind: &str) -> Vec<String> {
        let mut out: Vec<String> = self.parents.get(kind).map(|p| p.iter().map(|k| self.canonical(k)).collect()).unwrap_or_default();
        if kind.starts_with("text/") && kind != "text/plain" {
            out.push("text/plain".into());
        }
        if !kind.starts_with("inode/") && kind != ANY_FILE {
            out.push(ANY_FILE.into());
        }
        out
    }

    /// `kind` (canonical, lowercased), then every kind it is a subclass of: the chain followed to
    /// [`MAX_DEPTH`] steps.
    fn with_parents(&self, kind: String) -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        let mut step = vec![kind];
        for _ in 0..=MAX_DEPTH {
            let mut next = Vec::new();
            for k in step {
                if !seen.contains(&k) {
                    next.extend(self.parents_of(&k));
                    seen.push(k);
                }
            }
            step = next;
        }
        seen
    }

    /// Whether `kind` (canonical, lowercased) is, or is a subclass of, one that `declared`
    /// (lowercased; `type/*` allowed) matches.
    pub fn is_declared(&self, kind: &str, declared: &[String]) -> bool {
        let declared: Vec<String> = declared.iter().map(|d| if d.ends_with("/*") { d.clone() } else { self.canonical(d) }).collect();
        self.with_parents(kind.to_string()).iter().enumerate().any(|(step, k)| declared.iter().any(|d| kind_matches(d, step, k)))
    }
}

/// The lines of a database file that are text and not comments, without their line ends.
fn text_lines(b: &[u8]) -> impl Iterator<Item = &str> {
    b.split(|&c| c == b'\n')
        .filter_map(|l| std::str::from_utf8(l).ok())
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// Whether a `type/*` is asked about `kind`, which is `step` places up a file's [lineage](MimeDb::lineage), the
/// file's own kind at 0: not about the octet stream that every file is in the end.
pub fn counts_for_type(step: usize, kind: &str) -> bool {
    step == 0 || kind != ANY_FILE
}

/// Whether the declared `d` (lowercased) names `kind`, `step` places up a file's lineage: the same, or `type/*`
/// of its type.
fn kind_matches(d: &str, step: usize, kind: &str) -> bool {
    match d.strip_suffix("/*") {
        Some(t) => counts_for_type(step, kind) && kind.split_once('/').is_some_and(|(kt, _)| kt == t),
        None => d == kind,
    }
}

/// What a path is, as the check reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathKind {
    Folder,
    /// A regular file: its kinds are its name's.
    File,
    /// Neither: its own `inode/` kind.
    Other(&'static str),
}

/// What `path` is, read with `stat` (links followed); Err when it cannot be read.
pub fn kind_at(path: &Path) -> std::io::Result<PathKind> {
    let ty = std::fs::metadata(path)?.file_type();
    if ty.is_dir() {
        return Ok(PathKind::Folder);
    }
    if ty.is_file() {
        return Ok(PathKind::File);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileTypeExt;
        if ty.is_socket() {
            return Ok(PathKind::Other("inode/socket"));
        }
        if ty.is_fifo() {
            return Ok(PathKind::Other("inode/fifo"));
        }
        if ty.is_char_device() {
            return Ok(PathKind::Other("inode/chardevice"));
        }
        if ty.is_block_device() {
            return Ok(PathKind::Other("inode/blockdevice"));
        }
    }
    Ok(PathKind::Other("inode/x-unknown"))
}

/// The folder of the account that holds the person's own files, which they see as Files (`~/files`). Its
/// name is here and nowhere else in Rust; the desktop's portal reads it too.
pub const FILES_FOLDER: &str = "files";
/// The account's Trash, beside it (`~/trash`).
const TRASH_FOLDER: &str = "trash";

/// The one place an app opens files and folders in (`kit.opensWithin`), as the environment names
/// it: absolute, its links not followed.
///
/// A path is judged in two steps, and the whole rule is in [`judge`](Self::judge):
///
/// 1. By its text, with nothing of it read: it must lie under the place, as the environment names
///    it or with its links followed. A path written outside is refused the same whether it is
///    there or not.
/// 2. With its links followed: where it leads must lie under the place too. A path written inside
///    that cannot be followed is unreadable, a link in the place to something outside that is not
///    there included.
///
/// Where the place itself cannot be found, every path is refused.
///
/// The account's Trash, `~/trash` beside the place, is opened too: the folder itself, by its own
/// name and no other, so that the Trash can be shown as any folder is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Within(Option<PathBuf>);

impl Within {
    /// The place `word` names (`KIT_OPENS_WITHIN`), for the account's folder `home` (`HOME`);
    /// Err for a word that names none. "home" is the folder `files` in the account's folder. An
    /// account's folder that is missing, not absolute, or written with `..` names no place: every
    /// path is refused.
    pub fn parse(word: &str, home: Option<&Path>) -> Result<Within, String> {
        let is_plain = |h: &&Path| h.is_absolute() && !h.components().any(|part| part == Component::ParentDir);
        match word {
            "home" => Ok(Within(home.filter(is_plain).map(|h| h.join(FILES_FOLDER)))),
            other => Err(format!("{} names no place (home is the one there is)", launch::printable(other))),
        }
    }

    /// Whether the folder at `relative` in the place (empty: the place) leads nowhere outside it.
    /// One that cannot be read is not said to: who looks at it next finds that out. None: the place
    /// itself cannot be resolved, and nothing is said.
    #[cfg(unix)]
    pub(crate) fn holds(&self, relative: &[u8]) -> Option<bool> {
        use std::os::unix::ffi::OsStrExt;
        let place = self.0.as_deref()?;
        let path = place.join(std::ffi::OsStr::from_bytes(relative));
        #[cfg(feature = "test-hooks")]
        wait_as_a_slow_disk(&path);
        // A place that cannot be resolved says nothing of what is in it.
        std::fs::canonicalize(place).ok()?;
        Some(self.judge(&path) != Err(Refusal::NotInHome))
    }

    #[cfg(not(unix))]
    pub(crate) fn holds(&self, _relative: &[u8]) -> Option<bool> {
        None
    }

    /// Whether `path` (absolute) lies in the place: [`NotInHome`](Refusal::NotInHome) when not,
    /// [`Unreadable`](Refusal::Unreadable) for one written inside it that cannot be read. The
    /// place is looked at anew for each path: it may be made after the app started.
    fn judge(&self, path: &Path) -> Result<(), Refusal> {
        let place = self.0.as_deref().ok_or(Refusal::NotInHome)?;
        let real_place = std::fs::canonicalize(place).map_err(|_| Refusal::NotInHome)?;
        let written = without_dots(path);
        if is_the_trash(place, &real_place, &written, path) {
            return Ok(());
        }
        if !written.starts_with(place) && !written.starts_with(&real_place) {
            return Err(Refusal::NotInHome);
        }
        let real = std::fs::canonicalize(path).map_err(|_| Refusal::Unreadable { path: launch::shown(path) })?;
        if real.starts_with(&real_place) { Ok(()) } else { Err(Refusal::NotInHome) }
    }
}

/// Whether `path`, written as `written`, is the Trash beside the place, and leads where that does.
fn is_the_trash(place: &Path, real_place: &Path, written: &Path, path: &Path) -> bool {
    let beside = |place: &Path| place.parent().map(|account| account.join(TRASH_FOLDER));
    let (Some(named), Some(real)) = (beside(place), beside(real_place)) else { return false };
    (written == named || written == real) && std::fs::canonicalize(path).is_ok_and(|found| found == real)
}

/// An absolute path with its `.` and `..` parts worked out by its text alone.
fn without_dots(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            part => out.push(part),
        }
    }
    out
}

/// What an app opens, and the database it tells files by, read when first needed.
pub struct Opens {
    declared: Vec<String>,
    /// The schemes of the links it takes, lowercase.
    links: Vec<String>,
    within: Option<Within>,
    dir: PathBuf,
    db: OnceLock<Option<MimeDb>>,
}

impl Opens {
    /// The kinds `declared` (lowercased, from [`parse_opens`]), files told by the database in `dir`.
    pub fn new(declared: Vec<String>, dir: impl Into<PathBuf>) -> Opens {
        Opens { declared, links: Vec::new(), within: None, dir: dir.into(), db: OnceLock::new() }
    }

    /// The same, taking links of `schemes` too. What is no scheme of links is left out, said in one line:
    /// `file` above all, whose addresses are judged as the files they name.
    pub fn links(self, schemes: Vec<String>) -> Opens {
        let (links, bad): (Vec<String>, Vec<String>) = schemes.into_iter().partition(|s| launch::is_link_scheme(s));
        for scheme in bad {
            eprintln!("kit: KIT_LINKS: {} is not a scheme of links: left out", launch::printable(&scheme));
        }
        Opens { links, ..self }
    }

    /// The same, opening only what lies in `within`.
    pub fn within(self, within: Within) -> Opens {
        Opens { within: Some(within), ..self }
    }

    /// From the launcher's `KIT_OPENS`, the database at [`MIME_DIR`]: no variable moves it, so a
    /// caller that sets a start's environment cannot hand it a database of its own (the unit
    /// tests give theirs to [`Opens::new`]; the behaviour checks' build, with the `test-hooks`
    /// feature, reads `KIT_TEST_MIME_DIR`). Kinds that cannot be read are said in one line, and
    /// the app opens nothing; so is a place (`KIT_OPENS_WITHIN`) that is no word of ours. A scheme
    /// (`KIT_LINKS`) that is none is left out, said the same way.
    pub fn from_env() -> Opens {
        Opens::from_vars(|name| std::env::var_os(name))
    }

    /// [`from_env`](Self::from_env), each variable read by `var`.
    fn from_vars(var: impl Fn(&str) -> Option<OsString>) -> Opens {
        let mut declared = match parse_opens(&var("KIT_OPENS").unwrap_or_default().to_string_lossy()) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("kit: KIT_OPENS: {e}: the app opens nothing");
                Vec::new()
            }
        };
        let within = var("KIT_OPENS_WITHIN").and_then(|word| {
            Within::parse(&word.to_string_lossy(), var("HOME").as_deref().map(Path::new))
                .map_err(|e| {
                    eprintln!("kit: KIT_OPENS_WITHIN: {e}: the app opens nothing");
                    declared.clear();
                })
                .ok()
        });
        #[cfg(feature = "test-hooks")]
        let dir = var("KIT_TEST_MIME_DIR").map_or_else(|| PathBuf::from(MIME_DIR), PathBuf::from);
        #[cfg(not(feature = "test-hooks"))]
        let dir = MIME_DIR;
        let schemes = var("KIT_LINKS").unwrap_or_default();
        let links = schemes.to_string_lossy().split(',').filter(|s| !s.is_empty()).map(str::to_string).collect();
        Opens { within, ..Opens::new(declared, dir) }.links(links)
    }

    /// The kinds the app declares.
    pub fn declared(&self) -> &[String] {
        &self.declared
    }

    /// The database, read the first time; None where it is missing (said once).
    fn db(&self) -> Option<&MimeDb> {
        self.db
            .get_or_init(|| match MimeDb::read(&self.dir) {
                Ok(db) => Some(db),
                Err(e) => {
                    eprintln!(
                        "kit: no MIME database at {} ({e}): every file is {ANY_FILE} to the check of what this app opens",
                        launch::printable(&self.dir.join("globs2").to_string_lossy())
                    );
                    None
                }
            })
            .as_ref()
    }

    /// Whether the app declares a kind a regular file can be: one not under `inode/`.
    fn opens_files(&self) -> bool {
        self.declared.iter().any(|d| !d.starts_with("inode/"))
    }

    /// An open that comes on the bus, its URIs as given: path by path in the order given, each its
    /// name ([`launch::check_open_each`]) and then its kind, the refusal the first path's that
    /// fails. An app that declares nothing refuses it before any path is read (`OpensNothing`,
    /// which names no path: it is about the app). A link of a scheme the app declares comes first,
    /// and names no path.
    ///
    /// Inline, with no bound: one that comes on the bus goes through a [`Judge`].
    pub fn check_uris(&self, uris: &[String]) -> Result<launch::Launch, Refusal> {
        self.check_uris_with(uris, kind_at, |_| {})
    }

    /// [`check_uris`](Self::check_uris), with what a path is read by `kind_of`, and `at` told
    /// each path before it is read.
    fn check_uris_with(&self, uris: &[String], kind_of: impl Fn(&Path) -> std::io::Result<PathKind>, mut at: impl FnMut(&Path)) -> Result<launch::Launch, Refusal> {
        if let Some(link) = launch::check_link(uris, &self.links) {
            return link;
        }
        if !uris.is_empty() && uris.len() <= launch::MAX_URIS {
            self.ready()?;
        }
        launch::check_open_each(uris, |p| {
            at(p);
            self.check_one(p, &kind_of)
        })
    }

    /// This start's own open (its command line's paths, absolute), as [`check_uris`](Self::check_uris).
    /// After `--uris` (a desktop entry's `%U`) an address stands as written: a link of a scheme the
    /// app declares is judged as one on the bus, and a `file:` URI of this machine is the path it
    /// names. Any other address is refused (`NotAFile`), never taken for a path or left out.
    pub fn check_own(&self, given: &[OsString]) -> Result<launch::Launch, Refusal> {
        let texts: Vec<String> = given.iter().map(|p| p.to_string_lossy().into_owned()).collect();
        if let Some(link) = launch::check_link(&texts, &self.links) {
            return link;
        }
        let paths = given
            .iter()
            .map(|p| match p.to_str() {
                // A path was made absolute by the launcher.
                Some(uri) if !uri.starts_with('/') && uri.contains(':') => launch::file_path(uri),
                _ => Ok(p.clone()),
            })
            .collect::<Result<Vec<_>, _>>()?;
        if !paths.is_empty() && paths.len() <= launch::MAX_URIS {
            self.ready()?;
        }
        launch::check_own_open_each(&paths, |p| self.check_one(p, kind_at))
    }

    /// The check of the kinds of `paths` (absolute, names already checked): each of a kind the
    /// app declares, or the whole open refused, naming the first path refused.
    pub fn check(&self, paths: &[OsString]) -> Result<(), Refusal> {
        self.check_with(paths, kind_at)
    }

    /// [`check`](Self::check), with what a path is read by `kind_of` (the tests' file system).
    pub fn check_with(&self, paths: &[OsString], kind_of: impl Fn(&Path) -> std::io::Result<PathKind>) -> Result<(), Refusal> {
        self.ready()?;
        paths.iter().try_for_each(|p| self.check_one(Path::new(p), &kind_of))
    }

    /// Before the first path: an app that declares nothing refuses, and the database is read when
    /// any declared kind could be told by it (a kind outside `inode/`), so that no path's decision
    /// depends on whether one before it was a file.
    fn ready(&self) -> Result<(), Refusal> {
        if self.declared.is_empty() {
            return Err(Refusal::OpensNothing);
        }
        if self.opens_files() {
            self.db();
        }
        Ok(())
    }

    /// One path against what the app declares ([`ready`](Self::ready) first): its place, then its
    /// kind.
    fn check_one(&self, path: &Path, kind_of: impl Fn(&Path) -> std::io::Result<PathKind>) -> Result<(), Refusal> {
        if let Some(within) = &self.within {
            within.judge(path)?;
        }
        let refused = |kind: Option<String>| Refusal::KindNotOpened { path: launch::shown(path), kind, opens: self.declared.clone() };
        let kinds = match kind_of(path) {
            Err(_) => return Err(Refusal::Unreadable { path: launch::shown(path) }),
            Ok(PathKind::Folder) => vec![FOLDER.to_string()],
            Ok(PathKind::Other(k)) => vec![k.to_string()],
            // An app that opens only folders: any file is refused, with no database read.
            Ok(PathKind::File) if !self.opens_files() => return Err(refused(None)),
            // Only the matching of globs reads the name as text.
            Ok(PathKind::File) => match self.db() {
                Some(db) => db.file_kinds(&path.file_name().unwrap_or_default().to_string_lossy()),
                None => vec![ANY_FILE.to_string()],
            },
        };
        let empty = MimeDb::default();
        let db = self.db.get().and_then(|d| d.as_ref()).unwrap_or(&empty);
        if !kinds.iter().any(|k| db.is_declared(k, &self.declared)) {
            return Err(refused(kinds.into_iter().next()));
        }
        Ok(())
    }
}

/// How long the judging of one open that comes on the bus may take, all its paths together. A
/// folder on a disk that has spun down, or on a network mount that is slow and not dead, answers
/// its first `stat` after seconds, and the person who opens it gets the folder; the bound is for
/// the mount that never answers, refused then (`Stalled`, naming the path being read). It stays
/// well under the bus's default call timeout (25 s), so that the caller always gets the app's
/// answer and not the bus's.
pub const JUDGE_WITHIN: Duration = Duration::from_secs(10);
/// How long the thread that serves an app's launches waits for an open's verdict before it lets
/// the judging go on without it (T584): the answer then goes to the caller later, from another
/// thread, and the serving thread is free for the next call. Paths on a local disk that is awake
/// are judged well inside it (a `stat` from the page cache is microseconds). One open at a time is
/// judged off the serving thread: another that comes meanwhile is refused `Busy` before it begins.
pub const JUDGE_INLINE: Duration = Duration::from_millis(20);
/// The judging of opens that come on the bus, each on a thread of its own within [`JUDGE_WITHIN`]
/// (T558): the bus thread waits for its answer, never for the file system. A judging holds a
/// place in the app's count of reads from its beginning until its thread ends, past its bound or
/// let go before its verdict included (crate::stuck, one count for the judging and for the reads
/// of callers, T584): with [`MAX_STUCK`](crate::stuck::MAX_STUCK) under way, an open is refused at
/// once (`Stalled`, no path), not begun. A judging whose thread panics is answered `Failed`.
pub struct Judge {
    opens: Arc<Opens>,
    stuck: Stuck,
}

/// An open's judging, begun by [`Judge::begin`]: its verdict waited for in two steps, a short one
/// on the thread that took the call and the rest on another.
pub struct Judging {
    running: Result<crate::stuck::Running<Result<launch::Launch, Refusal>>, Late>,
    /// The path being read, for the refusal past the bound.
    at: Arc<Mutex<Option<PathBuf>>>,
    within: Duration,
}

impl Judge {
    /// `stuck`: the app's count of stuck reads, shared with the reads of its callers.
    pub fn new(opens: Opens, stuck: Stuck) -> Judge {
        Judge { opens: Arc::new(opens), stuck }
    }

    /// Whether the app takes links at all.
    pub fn takes_links(&self) -> bool {
        !self.opens.links.is_empty()
    }

    /// The verdict on an open with a link ([`launch::check_link`]), at once: nothing is read for one. None: it
    /// is an open of files.
    pub fn check_link(&self, uris: &[String]) -> Option<Result<launch::Launch, Refusal>> {
        launch::check_link(uris, &self.opens.links)
    }

    /// [`Opens::check_uris`] within [`JUDGE_WITHIN`].
    pub fn check_uris(&self, uris: Vec<String>) -> Result<launch::Launch, Refusal> {
        self.begin(uris).verdict()
    }

    /// [`Opens::check_uris`] begun on a thread of its own, within [`JUDGE_WITHIN`] from now.
    pub fn begin(&self, uris: Vec<String>) -> Judging {
        self.begin_with(uris, JUDGE_WITHIN, kind_of())
    }

    /// The same with the bound `within` and what a path is read by `kind_of` (the tests' slow file system).
    fn begin_with(&self, uris: Vec<String>, within: Duration, kind_of: fn(&Path) -> std::io::Result<PathKind>) -> Judging {
        let opens = Arc::clone(&self.opens);
        let at: Arc<Mutex<Option<PathBuf>>> = Arc::new(Mutex::new(None));
        let its_at = Arc::clone(&at);
        let running = self.stuck.begin("kit-judge", move || opens.check_uris_with(&uris, kind_of, |p| *its_at.lock().unwrap() = Some(p.to_path_buf())));
        Judging { running, at, within }
    }

    #[cfg(test)]
    fn check_uris_with(&self, uris: Vec<String>, within: Duration, kind_of: fn(&Path) -> std::io::Result<PathKind>) -> Result<launch::Launch, Refusal> {
        self.begin_with(uris, within, kind_of).verdict()
    }
}

impl Judging {
    /// The verdict if it comes within `wait` ([`JUDGE_INLINE`] on the serving thread), else the
    /// judging, still running, back.
    pub fn verdict_within(self, wait: Duration) -> Result<Result<launch::Launch, Refusal>, Judging> {
        let Judging { running, at, within } = self;
        match running {
            Err(late) => Ok(Err(stalled(late, &at))),
            Ok(running) => match running.answer_within(wait) {
                Ok(Ok(verdict)) => Ok(verdict),
                Ok(Err(late)) => Ok(Err(stalled(late, &at))),
                Err(running) => Err(Judging { running: Ok(running), at, within }),
            },
        }
    }

    /// The verdict within the judging's bound from its beginning; past it, `Stalled`, naming the
    /// path being read, and the judging keeps its place in the count until it ends. Its thread
    /// ended with no verdict (a panic): `Failed`.
    pub fn verdict(self) -> Result<launch::Launch, Refusal> {
        match self.running.map(|r| r.wait(self.within)) {
            Ok(Ok(verdict)) => verdict,
            Ok(Err(late)) | Err(late) => Err(stalled(late, &self.at)),
        }
    }
}

/// The refusal of an open whose judging gave no verdict.
fn stalled(late: Late, at: &Mutex<Option<PathBuf>>) -> Refusal {
    match late {
        Late::Full => Refusal::Stalled { path: None },
        Late::Past => Refusal::Stalled { path: at.lock().unwrap().as_deref().map(launch::shown) },
        Late::Ended => Refusal::Failed,
    }
}

/// In the behaviour checks' build (the `test-hooks` feature), with KIT_TEST_SLOW_STAT_MS: a slow disk
/// that the checks can make, of files and of programs. It waits that many milliseconds for a path whose last
/// part begins with `kit-slow`.
#[cfg(feature = "test-hooks")]
pub(crate) fn wait_as_a_slow_disk(path: &Path) {
    if path.file_name().is_some_and(|name| name.as_encoded_bytes().starts_with(b"kit-slow")) {
        let ms = std::env::var("KIT_TEST_SLOW_STAT_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        std::thread::sleep(Duration::from_millis(ms));
    }
}

/// What a path of an open on the bus is read by: [`kind_at`], or in the behaviour checks' build, with
/// KIT_TEST_SLOW_STAT_MS, the same from a slow disk ([`wait_as_a_slow_disk`]); and a path whose last
/// part begins with `kit-panic` makes the judging's thread panic.
fn kind_of() -> fn(&Path) -> std::io::Result<PathKind> {
    #[cfg(feature = "test-hooks")]
    if std::env::var_os("KIT_TEST_SLOW_STAT_MS").is_some() {
        return |path| {
            if path.file_name().is_some_and(|name| name.as_encoded_bytes().starts_with(b"kit-panic")) {
                panic!("a panic the checks asked for (a path named kit-panic)");
            }
            wait_as_a_slow_disk(path);
            kind_at(path)
        };
    }
    kind_at
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stuck::MAX_STUCK;
    use std::io::{Error, ErrorKind};

    const GLOBS: &str = "# This file was automatically generated\n\
        50:text/plain:*.txt\n\
        50:text/x-python3:*.py\n\
        50:text/x-csrc:*.c\n\
        50:text/x-c++src:*.C:cs\n\
        50:image/png:*.png\n\
        50:image/jpeg:*.jpg\n\
        50:image/jpeg:*.jpeg\n\
        50:application/x-compressed-tar:*.tar.gz\n\
        50:application/gzip:*.gz\n\
        50:text/x-makefile:makefile\n\
        10:text/x-readme:readme*\n\
        50:application/vnd.ms-excel.sheet.macroEnabled.12:*.xlsm\n\
        50:audio/x-mod:*.[0-9]mod\n\
        50:video/x-a:*.amb\n\
        50:video/x-b:*.amb\n\
        50:bad line\n\
        x:text/x-bad:*.bad\n\
        50:text/x-gone:__NOGLOBS__\n";
    const SUBCLASSES: &str = "text/x-python3 application/x-executable\n\
        text/x-csrc text/plain\n\
        application/x-compressed-tar application/gzip\n\
        application/x-loop-a application/x-loop-b\n\
        application/x-loop-b application/x-loop-a\n\
        application/x-c1 application/x-c2\n\
        application/x-c2 application/x-c3\n\
        application/x-c3 application/x-c4\n";
    const ALIASES: &str = "text/x-python text/x-python3\nimage/jpg image/jpeg\n";

    fn db() -> MimeDb {
        MimeDb::parse(GLOBS.as_bytes(), SUBCLASSES.as_bytes(), ALIASES.as_bytes())
    }

    fn opens(kinds: &[&str]) -> Opens {
        let o = Opens::new(kinds.iter().map(|k| k.to_string()).collect(), "/nonexistent");
        let _ = o.db.set(Some(db()));
        o
    }

    fn paths(p: &[&str]) -> Vec<OsString> {
        p.iter().map(OsString::from).collect()
    }

    /// A file system of folders (ending in `/`), sockets (`.sock`) and unreadable paths
    /// (`/gone/...`); every other path a regular file.
    fn fs(path: &Path) -> std::io::Result<PathKind> {
        let path = &*path.to_string_lossy();
        if path.starts_with("/gone/") {
            Err(Error::from(ErrorKind::NotFound))
        } else if path.ends_with('/') || path.ends_with("/Folder") {
            Ok(PathKind::Folder)
        } else if path.ends_with(".sock") {
            Ok(PathKind::Other("inode/socket"))
        } else {
            Ok(PathKind::File)
        }
    }

    #[test]
    fn a_name_is_told_by_the_weightiest_then_longest_glob() {
        let db = db();
        assert_eq!(db.kinds_of_name("notes.txt"), ["text/plain"]);
        assert_eq!(db.kinds_of_name("NOTES.TXT"), ["text/plain"]);
        // The longest of the same weight: a .tar.gz is not only a .gz.
        assert_eq!(db.kinds_of_name("a.tar.gz"), ["application/x-compressed-tar"]);
        assert_eq!(db.kinds_of_name("a.gz"), ["application/gzip"]);
        // Case kept only where the glob says so.
        assert_eq!(db.kinds_of_name("x.C"), ["text/x-c++src"]);
        assert_eq!(db.kinds_of_name("x.c"), ["text/x-csrc"]);
        // A literal name, and a lighter glob that loses to a weightier one.
        assert_eq!(db.kinds_of_name("Makefile"), ["text/x-makefile"]);
        assert_eq!(db.kinds_of_name("readme.txt"), ["text/plain"]);
        assert_eq!(db.kinds_of_name("readme"), ["text/x-readme"]);
        // A whole name comes before a longer pattern of its weight.
        let whole = MimeDb::parse(b"50:a/whole:build\n50:a/pattern:build*\n60:a/heavy:heavy*\n50:a/light:heavy\n", b"", b"");
        assert_eq!((whole.kinds_of_name("build"), whole.kinds_of_name("heavy")), (vec!["a/whole".to_string()], vec!["a/heavy".to_string()]));
        // Two kinds for one name: both are kept.
        assert_eq!(db.kinds_of_name("x.amb"), ["video/x-a", "video/x-b"]);
        // Nothing matches; bad lines and __NOGLOBS__ are left out.
        assert!(db.kinds_of_name("x.unknown").is_empty());
        assert!(db.kinds_of_name("x.bad").is_empty());
        assert!(db.kinds_of_name("__NOGLOBS__").is_empty());
        // Kinds in any case are lowercased.
        assert_eq!(db.kinds_of_name("book.xlsm"), ["application/vnd.ms-excel.sheet.macroenabled.12"]);
    }

    #[test]
    fn globs_that_keep_case_compete_with_the_others() {
        // The shared MIME-info specification's rule: every glob competes by weight, then by the
        // length of its pattern; one that keeps case wins only at the same weight and length.
        let db = MimeDb::parse(
            b"50:application/x-compress:*.Z:cs\n50:application/x-tarz:*.tar.Z\n10:application/x-foo:FOO*:cs\n50:image/png:*.png\n50:text/x-c++src:*.C:cs\n50:text/x-csrc:*.c\n",
            b"",
            b"",
        );
        // A longer pattern that does not keep case beats a shorter one that does.
        assert_eq!(db.kinds_of_name("archive.tar.Z"), ["application/x-tarz"]);
        assert_eq!(db.kinds_of_name("archive.Z"), ["application/x-compress"]);
        // A weightier one beats a lighter one that keeps case.
        assert_eq!(db.kinds_of_name("FOO.png"), ["image/png"]);
        assert_eq!(db.kinds_of_name("FOObar"), ["application/x-foo"]);
        // At the same weight and length, the one that keeps case.
        assert_eq!(db.kinds_of_name("main.C"), ["text/x-c++src"]);
        assert_eq!(db.kinds_of_name("main.c"), ["text/x-csrc"]);
    }

    #[test]
    fn the_index_finds_what_trying_every_glob_finds() {
        use crate::globs::tests::{Numbers, plainly};
        let mut numbers = Numbers(943);
        let mut several = 0;
        for _ in 0..100 {
            // Weights, patterns and kinds from few, so that rules meet at one rank.
            let rules: Vec<(u32, String, String, bool)> = (0..40)
                .map(|_| {
                    let pattern = numbers.text(&["a", "B", ".", ".a", "*", "*.", "?", "[ab]"], 4);
                    (50 + numbers.below(2) as u32, format!("x/k{}", numbers.below(12)), pattern, numbers.below(3) == 0)
                })
                .filter(|(_, _, pattern, _)| !pattern.is_empty())
                .collect();
            let lines: String = rules.iter().map(|(w, k, p, cs)| format!("{w}:{k}:{p}{}\n", if *cs { ":cs" } else { "" })).collect();
            let db = MimeDb::parse(lines.as_bytes(), b"", b"");
            for _ in 0..100 {
                let name = numbers.text(&["a", "A", "b", "B", ".", ".a"], 5);
                #[allow(clippy::type_complexity, reason = "a rank and its kind, compared as a tuple is")]
                let mut matching: Vec<((u32, bool, usize, bool), &String)> = Vec::new();
                for (weight, kind, pattern, is_cs) in &rules {
                    let (p, n) = if *is_cs { (pattern.clone(), name.clone()) } else { (pattern.to_lowercase(), name.to_lowercase()) };
                    let p: Vec<char> = p.chars().collect();
                    if plainly(&p, &n.chars().collect::<Vec<_>>()) {
                        matching.push(((*weight, !pattern.contains(['*', '?', '[']), p.len(), *is_cs), kind));
                    }
                }
                let best = matching.iter().map(|(rank, _)| *rank).max();
                let mut expected: Vec<&String> = Vec::new();
                for (_, kind) in matching.iter().filter(|(rank, _)| Some(*rank) == best) {
                    if !expected.contains(kind) {
                        expected.push(kind);
                    }
                }
                several += usize::from(expected.len() > 1);
                assert_eq!(db.kinds_of_name(&name).iter().collect::<Vec<_>>(), expected, "{name:?} with\n{lines}");
            }
        }
        assert!(several > 30, "only {several} names had more than one kind");
    }

    #[test]
    fn subclasses_aliases_and_wildcards_are_followed() {
        let db = db();
        let d = |k: &[&str]| k.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(db.is_declared("text/x-csrc", &d(&["text/plain"])));
        // Implicit: every text/ kind is a text/plain, every file an application/octet-stream.
        assert!(db.is_declared("text/x-python3", &d(&["text/plain"])));
        assert!(db.is_declared("image/png", &d(&["application/octet-stream"])));
        assert!(!db.is_declared(FOLDER, &d(&["application/octet-stream"])));
        // One step of the database's, and a chain of three: each step followed.
        assert!(db.is_declared("application/x-compressed-tar", &d(&["application/gzip"])));
        assert!(db.is_declared("text/x-python3", &d(&["application/x-executable"])));
        assert!(db.is_declared("application/x-c1", &d(&["application/x-c2"])));
        assert!(db.is_declared("application/x-c1", &d(&["application/x-c3"])));
        assert!(db.is_declared("application/x-c1", &d(&["application/x-c4"])));
        assert!(!db.is_declared("application/x-c2", &d(&["application/x-c1"])));
        // A declared alias is its kind.
        assert!(db.is_declared("text/x-python3", &d(&["text/x-python"])));
        assert!(db.is_declared("image/jpeg", &d(&["image/jpg"])));
        assert!(db.is_declared("image/png", &d(&["image/*"])));
        assert!(!db.is_declared("image/png", &d(&["text/*", "image/jpeg"])));
        assert!(db.is_declared("text/x-csrc", &d(&["text/*"])));
        assert!(!db.is_declared("text/plain", &d(&["text/x-csrc"])));
        // An application is not every file, though every file is an application/octet-stream in the end. A kind
        // that the database puts under an application is one, and so is a file of no known kind.
        assert!(db.is_declared("application/gzip", &d(&["application/*"])));
        assert!(!db.is_declared("image/png", &d(&["application/*"])));
        assert!(!db.is_declared("text/x-csrc", &d(&["application/*"])));
        assert!(db.is_declared("text/x-python3", &d(&["application/*"])));
        assert!(db.is_declared(ANY_FILE, &d(&["application/*"])));
        // A loop in the subclasses ends.
        assert!(!db.is_declared("application/x-loop-a", &d(&["image/png"])));
        assert!(db.is_declared("application/x-loop-a", &d(&["application/x-loop-b"])));
    }

    #[test]
    fn the_launchers_kinds_are_read() {
        assert_eq!(parse_opens(""), Ok(vec![]));
        assert_eq!(parse_opens("inode/directory,Image/*,image/*"), Ok(vec!["inode/directory".into(), "image/*".into()]));
        for bad in ["*/*", "text", "text/pla*", "text/ plain", "/x", "a/b/c"] {
            assert!(parse_opens(bad).is_err(), "{bad}");
        }
        assert!(is_declarable(&format!("text/{}", "a".repeat(127))));
        assert!(!is_declarable(&format!("text/{}", "a".repeat(128))));
    }

    #[test]
    fn an_app_that_declares_nothing_refuses_every_open() {
        assert_eq!(opens(&[]).check_with(&paths(&["/home/a/"]), fs), Err(Refusal::OpensNothing));
    }

    #[test]
    fn folders_files_and_other_things_are_told_apart() {
        let folders = opens(&["inode/directory"]);
        assert_eq!(folders.check_with(&paths(&["/home/a/", "/home/a/Folder"]), fs), Ok(()));
        assert_eq!(
            folders.check_with(&paths(&["/home/a/notes.txt"]), fs),
            Err(Refusal::KindNotOpened { path: "/home/a/notes.txt".into(), kind: None, opens: vec!["inode/directory".into()] })
        );
        let text = opens(&["text/plain"]);
        assert_eq!(text.check_with(&paths(&["/a/notes.txt", "/a/x.py", "/a/x.c"]), fs), Ok(()));
        assert_eq!(
            text.check_with(&paths(&["/a/"]), fs),
            Err(Refusal::KindNotOpened { path: "/a/".into(), kind: Some(FOLDER.into()), opens: vec!["text/plain".into()] })
        );
        // A socket named like a text file is a socket.
        assert_eq!(
            text.check_with(&paths(&["/run/a.txt.sock"]), fs),
            Err(Refusal::KindNotOpened { path: "/run/a.txt.sock".into(), kind: Some("inode/socket".into()), opens: vec!["text/plain".into()] })
        );
        // A name no glob matches is any stream of bytes.
        assert_eq!(
            text.check_with(&paths(&["/a/x.unknown"]), fs),
            Err(Refusal::KindNotOpened { path: "/a/x.unknown".into(), kind: Some(ANY_FILE.into()), opens: vec!["text/plain".into()] })
        );
        assert_eq!(opens(&["application/octet-stream"]).check_with(&paths(&["/a/x.unknown", "/a/x.png"]), fs), Ok(()));
        // Of two kinds a name may be, one declared is enough.
        assert_eq!(opens(&["video/x-b"]).check_with(&paths(&["/a/x.amb"]), fs), Ok(()));
    }

    #[test]
    fn one_path_refused_refuses_the_whole_open_naming_the_first() {
        let images = opens(&["image/*"]);
        assert_eq!(
            images.check_with(&paths(&["/a/x.png", "/a/y.txt", "/a/z.c"]), fs),
            Err(Refusal::KindNotOpened { path: "/a/y.txt".into(), kind: Some("text/plain".into()), opens: vec!["image/*".into()] })
        );
        assert_eq!(images.check_with(&paths(&["/a/x.png", "/gone/y.png"]), fs), Err(Refusal::Unreadable { path: "/gone/y.png".into() }));
    }

    #[test]
    fn a_name_that_is_not_text_is_judged_as_any_other() {
        use std::os::unix::ffi::OsStringExt;
        let odd = |b: &[u8]| vec![OsString::from_vec(b.to_vec())];
        let images = opens(&["image/*"]);
        assert_eq!(images.check_with(&odd(b"/a\xff/caf\xe9.png"), fs), Ok(()));
        // Refused with its odd bytes escaped, never as raw bytes.
        assert_eq!(
            images.check_with(&odd(b"/a/caf\xe9.txt"), fs),
            Err(Refusal::KindNotOpened { path: "/a/caf\\xE9.txt".into(), kind: Some("text/plain".into()), opens: vec!["image/*".into()] })
        );
        let r = images.check_own(&odd(b"/none/caf\xe9.png")).unwrap_err();
        assert_eq!(r.message(), "/none/caf\\xE9.png could not be read");
    }

    /// A folder of its own under the temporary one, for a test that reads files.
    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kit-opens-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_line_that_is_not_text_is_left_out_and_the_rest_kept() {
        let dir = temp("bad-line");
        std::fs::write(dir.join("globs2"), b"50:text/plain:*.txt\n50:text/x-bad\xff:*.bad\n50:image/png:*.png\n").unwrap();
        std::fs::write(dir.join("subclasses"), b"application/x-a application/x-b\napplication/x-\xfe application/x-c\napplication/x-d application/x-e\n").unwrap();
        std::fs::write(dir.join("aliases"), b"image/x-png image/png\nimage/\xff image/png\ntext/x-plain text/plain\n").unwrap();
        let o = Opens::new(vec!["image/x-png".into(), "text/x-plain".into(), "application/x-b".into(), "application/x-e".into()], &dir);
        // Read through the loader: both globs around the bad line, both subclasses, both aliases.
        let db = o.db().expect("the database is read");
        assert_eq!(db.kinds_of_name("a.txt"), ["text/plain"]);
        assert_eq!(db.kinds_of_name("a.png"), ["image/png"]);
        assert!(db.kinds_of_name("a.bad").is_empty());
        let d = |k: &[&str]| k.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(db.is_declared("application/x-a", &d(&["application/x-b"])));
        assert!(db.is_declared("application/x-d", &d(&["application/x-e"])));
        assert_eq!(db.canonical("image/x-png"), "image/png");
        assert_eq!(db.canonical("text/x-plain"), "text/plain");
        assert_eq!(o.check_with(&paths(&["/a/x.png", "/a/y.txt"]), fs), Ok(()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_request_gets_one_decision_whatever_the_order_of_its_paths() {
        // A database whose alias makes a declared kind a folder's: read before the first path,
        // so the folder is taken whether a file comes before it or not.
        let dir = temp("order");
        std::fs::write(dir.join("globs2"), "50:text/plain:*.txt\n").unwrap();
        std::fs::write(dir.join("aliases"), "application/x-folder inode/directory\n").unwrap();
        for order in [["/a/Folder", "/a/note.txt"], ["/a/note.txt", "/a/Folder"]] {
            let o = Opens::new(vec!["application/x-folder".into(), "text/plain".into()], &dir);
            assert_eq!(o.check_with(&paths(&order), fs), Ok(()), "{order:?}");
        }
        // An app that declares only `inode/` kinds never reads it: taken as written.
        let o = Opens::new(vec!["inode/directory".into()], &dir);
        assert_eq!(o.check_with(&paths(&["/a/Folder"]), fs), Ok(()));
        assert!(o.db.get().is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_starts_own_addresses_are_links_and_files() {
        let folders = Opens::new(vec!["inode/directory".into()], "/nonexistent").links(vec!["rouge-settings".into()]);
        let own = |u: &[&str]| u.iter().map(OsString::from).collect::<Vec<_>>();
        let link = "rouge-settings:apps.defaults?kind=a%20b";
        assert_eq!(folders.check_own(&own(&[link])), Ok(launch::Launch::Link { uri: link.into() }));
        assert_eq!(folders.check_own(&own(&[link, "/tmp"])), Err(Refusal::BadLink));
        assert_eq!(folders.check_own(&own(&["rouge-settings:a b"])), Err(Refusal::BadLink));
        assert_eq!(folders.check_own(&own(&["file:///tmp"])), Ok(launch::Launch::Open { paths: vec!["/tmp".into()], is_in_new_window: false }));
        assert_eq!(folders.check_own(&own(&["file://elsewhere/tmp"])), Err(Refusal::NotAFile));
        for other in ["https://example.org/", "other-scheme:x", "file:relative"] {
            assert_eq!(folders.check_own(&own(&[other])), Err(Refusal::NotAFile), "{other}");
        }
        assert_eq!(Opens::new(vec!["inode/directory".into()], "/nonexistent").check_own(&own(&[link])), Err(Refusal::NotAFile), "an app that takes no link");
    }

    #[test]
    fn a_request_is_judged_path_by_path_its_name_then_its_kind() {
        let dir = temp("path-by-path");
        std::fs::write(dir.join("note.txt"), "x").unwrap();
        let note = format!("file://{}/note.txt", dir.display());
        let folders = Opens::new(vec!["inode/directory".into()], "/nonexistent");
        let uris = |u: &[&str]| u.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // The first path's kind is refused before the second's name is read.
        assert!(matches!(folders.check_uris(&uris(&[&note, "file:///%00"])), Err(Refusal::KindNotOpened { .. })));
        // The other way round, the first path's name.
        assert_eq!(folders.check_uris(&uris(&["file:///%00", &note])), Err(Refusal::BadPath));
        // The same on the command line's route.
        let own = paths;
        assert!(matches!(folders.check_own(&own(&[&note[7..], "relative"])), Err(Refusal::KindNotOpened { .. })));
        assert_eq!(folders.check_own(&own(&["relative", &note[7..]])), Err(Refusal::BadPath));
        // An app that declares nothing refuses before any path is read, and names none; the bound
        // on the number of paths comes first.
        let nothing = Opens::new(vec![], "/nonexistent");
        assert_eq!(nothing.check_uris(&uris(&["file:///%FF"])), Err(Refusal::OpensNothing));
        assert_eq!(nothing.check_uris(&vec!["file:///a".to_string(); launch::MAX_URIS + 1]), Err(Refusal::TooMany));
        assert_eq!(nothing.check_uris(&[]), Ok(launch::Launch::Activate));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A file system that answers a `/slow/` path after 3 s (a disk spinning up) and never answers
    /// a `/dead/` one.
    fn slow_fs(path: &Path) -> std::io::Result<PathKind> {
        if path.starts_with("/slow") {
            std::thread::sleep(Duration::from_secs(3));
        } else if path.starts_with("/dead") {
            std::thread::sleep(Duration::from_secs(3600));
        }
        Ok(PathKind::Folder)
    }

    #[test]
    fn an_open_is_judged_within_its_bound_and_a_dead_path_refused_at_it() {
        let judge = Judge::new(Opens::new(vec!["inode/directory".into()], "/nonexistent"), Stuck::default());
        let uris = |u: &[&str]| u.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let within = JUDGE_WITHIN;
        // Answered at 3 s: delivered.
        assert_eq!(
            judge.check_uris_with(uris(&["file:///a", "file:///slow/b"]), within, slow_fs),
            Ok(launch::Launch::Open { paths: vec!["/a".into(), "/slow/b".into()], is_in_new_window: false })
        );
        // Never answered: refused at the bound, naming the path being read then.
        let t = std::time::Instant::now();
        assert_eq!(judge.check_uris_with(uris(&["file:///a", "file:///dead/b"]), within, slow_fs), Err(Refusal::Stalled { path: Some("/dead/b".into()) }));
        let took = t.elapsed();
        assert!(took >= within && took < within + Duration::from_secs(2), "{took:?}");
        // At MAX_STUCK stuck, refused at once, with no path; a path that answers too.
        let within = Duration::from_millis(200);
        for _ in 1..MAX_STUCK {
            assert!(matches!(judge.check_uris_with(uris(&["file:///dead/c"]), within, slow_fs), Err(Refusal::Stalled { path: Some(_) })));
        }
        let t = std::time::Instant::now();
        assert_eq!(judge.check_uris_with(uris(&["file:///a"]), within, slow_fs), Err(Refusal::Stalled { path: None }));
        assert!(t.elapsed() < Duration::from_millis(100));
        // The bus's default call timeout is 25 s: the bound is well under it.
        assert!(JUDGE_WITHIN.as_secs() * 2 <= 25);
    }

    #[test]
    fn a_stuck_judging_that_comes_back_frees_its_place() {
        fn back_fs(path: &Path) -> std::io::Result<PathKind> {
            // Long past the four waits of 100 ms, so that all four are still stuck at the fifth.
            if path.starts_with("/late") {
                std::thread::sleep(Duration::from_millis(2000));
            }
            Ok(PathKind::Folder)
        }
        let judge = Judge::new(Opens::new(vec!["inode/directory".into()], "/nonexistent"), Stuck::default());
        let within = Duration::from_millis(100);
        for _ in 0..MAX_STUCK {
            assert!(matches!(judge.check_uris_with(vec!["file:///late/x".into()], within, back_fs), Err(Refusal::Stalled { path: Some(_) })));
        }
        assert_eq!(judge.check_uris_with(vec!["file:///a".into()], within, back_fs), Err(Refusal::Stalled { path: None }));
        assert_eq!(judge.stuck.count(), MAX_STUCK);
        std::thread::sleep(Duration::from_millis(2500));
        assert_eq!(judge.stuck.count(), 0);
        assert_eq!(judge.check_uris_with(vec!["file:///a".into()], within, back_fs), Ok(launch::Launch::Open { paths: vec!["/a".into()], is_in_new_window: false }));
    }

    #[test]
    fn a_judging_not_done_inline_goes_on_and_one_let_go_is_counted_until_it_ends() {
        fn short_fs(path: &Path) -> std::io::Result<PathKind> {
            if path.starts_with("/slow") {
                std::thread::sleep(Duration::from_millis(300));
            }
            Ok(PathKind::Folder)
        }
        let judge = Judge::new(Opens::new(vec!["inode/directory".into()], "/nonexistent"), Stuck::default());
        let open = |p: &str| launch::Launch::Open { paths: vec![p.into()], is_in_new_window: false };
        // Answered within the first wait (longer here than JUDGE_INLINE, so that a busy machine
        // does not make it flaky).
        let quick = judge.begin_with(vec!["file:///a".into()], JUDGE_WITHIN, short_fs);
        assert!(matches!(quick.verdict_within(Duration::from_millis(200)), Ok(Ok(l)) if l == open("/a")));
        // Not inline: back, and its verdict later, within its bound from its beginning.
        let slow = judge.begin_with(vec!["file:///slow/b".into()], JUDGE_WITHIN, short_fs);
        let Err(slow) = slow.verdict_within(JUDGE_INLINE) else { panic!("judged inline") };
        assert_eq!(slow.verdict(), Ok(open("/slow/b")));
        assert_eq!(judge.stuck.count(), 0);
        // The bound counts from the beginning, the inline wait included.
        let late = judge.begin_with(vec!["file:///slow/c".into()], Duration::from_millis(100), short_fs);
        let Err(late) = late.verdict_within(Duration::from_millis(60)) else { panic!("judged inline") };
        let t = std::time::Instant::now();
        assert_eq!(late.verdict(), Err(Refusal::Stalled { path: Some("/slow/c".into()) }));
        assert!(t.elapsed() < Duration::from_millis(90), "{:?}", t.elapsed());
        // Let go unjudged (one pending when the app closes): counted until it ends.
        let dropped = judge.begin_with(vec!["file:///slow/d".into()], JUDGE_WITHIN, short_fs);
        let Err(dropped) = dropped.verdict_within(JUDGE_INLINE) else { panic!("judged inline") };
        drop(dropped);
        assert_eq!(judge.stuck.count(), 2);
        std::thread::sleep(Duration::from_millis(600));
        assert_eq!(judge.stuck.count(), 0);
    }

    #[test]
    fn reads_of_callers_stuck_count_against_the_judging_too() {
        // One count for the app (T584): reads of callers' roots stuck past their bound leave no
        // room for an open's judging, which is refused at once with the cause named.
        let stuck = Stuck::default();
        let judge = Judge::new(Opens::new(vec!["inode/directory".into()], "/nonexistent"), stuck.clone());
        for _ in 0..MAX_STUCK {
            assert!(stuck.run("t", Duration::from_millis(20), || std::thread::sleep(Duration::from_millis(1500))).is_err());
        }
        let t = std::time::Instant::now();
        let refused = judge.check_uris_with(vec!["file:///a".into()], Duration::from_secs(1), fs);
        assert_eq!(refused, Err(Refusal::Stalled { path: None }));
        assert!(t.elapsed() < Duration::from_millis(50));
        assert!(refused.unwrap_err().message().contains("do not answer"));
        std::thread::sleep(Duration::from_millis(1800));
        assert!(judge.check_uris_with(vec!["file:///d/".into()], Duration::from_secs(1), fs).is_ok());
    }

    #[test]
    fn the_bound_on_kinds_is_the_launchers() {
        // packages/cli/node/declaration.mjs refuses more than this many when the app is built.
        let js = include_str!("../../../packages/cli/node/declaration.mjs");
        assert!(js.contains(&format!("export const MAX_OPENS = {MAX_DECLARED};")), "declaration.mjs's MAX_OPENS is {MAX_DECLARED}");
        let many = (0..=MAX_DECLARED).map(|i| format!("application/x-test-{i}")).collect::<Vec<_>>();
        assert!(parse_opens(&many[..MAX_DECLARED].join(",")).is_ok());
        assert!(parse_opens(&many.join(",")).is_err());
    }

    #[test]
    fn without_a_database_every_file_is_any_stream_of_bytes() {
        // Through the loader: no database where it is looked for.
        let none = Opens::new(vec!["text/plain".into()], "/nonexistent");
        assert_eq!(
            none.check_with(&paths(&["/a/notes.txt"]), fs),
            Err(Refusal::KindNotOpened { path: "/a/notes.txt".into(), kind: Some(ANY_FILE.into()), opens: vec!["text/plain".into()] })
        );
        assert!(matches!(none.db.get(), Some(None)), "the loader found no database");
        let any = Opens::new(vec!["application/octet-stream".into()], "/nonexistent");
        assert_eq!(any.check_with(&paths(&["/a/notes.txt"]), fs), Ok(()));
        // A missing folder reads as no database, and only once a file must be told.
        let folders = Opens::new(vec!["inode/directory".into()], "/nonexistent");
        assert_eq!(folders.check_with(&paths(&["/a/x/"]), fs), Ok(()));
        assert!(folders.db.get().is_none());
    }

    #[test]
    fn a_real_path_is_read_by_stat() {
        let dir = std::env::temp_dir().join(format!("kit-opens-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("notes.txt"), "x").unwrap();
        let s = |p: &str| dir.join(p);
        assert_eq!(kind_at(&s("sub")).unwrap(), PathKind::Folder);
        assert_eq!(kind_at(&s("sub/")).unwrap(), PathKind::Folder);
        // `..` is the file system's: `sub/..` is the folder itself.
        assert_eq!(kind_at(&s("sub/..")).unwrap(), PathKind::Folder);
        assert_eq!(kind_at(&s("notes.txt")).unwrap(), PathKind::File);
        // A file with a slash after it is not a file: it cannot be read.
        assert!(kind_at(&s("notes.txt/")).is_err());
        assert!(kind_at(&s("missing")).is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.join("sub"), dir.join("link")).unwrap();
            assert_eq!(kind_at(&s("link")).unwrap(), PathKind::Folder);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_place_is_named_by_its_word_and_nothing_else() {
        let at = |home: &str| Within::parse("home", Some(Path::new(home))).unwrap();
        assert_eq!(at("/home/a"), Within(Some("/home/a/files".into())));
        for word in ["", "Home", "home ", "/home/a", "documents"] {
            assert!(Within::parse(word, Some(Path::new("/home/a"))).is_err(), "{word:?}");
        }
        // No account folder, one that is not absolute, or one written with `..` (which by its text
        // may be another folder than the one it leads to): no place, so every path is refused.
        for home in [None, Some(Path::new("")), Some(Path::new("a/b")), Some(Path::new("/home/a/..")), Some(Path::new("/home/../home/a"))] {
            let within = Within::parse("home", home).unwrap();
            assert_eq!(within, Within(None), "{home:?}");
            assert_eq!(within.judge("/".as_ref()), Err(Refusal::NotInHome), "{home:?}");
        }
    }

    #[test]
    fn a_home_that_is_not_there_is_not_read_as_the_folder_above_it_and_is_taken_once_made() {
        let dir = std::fs::canonicalize(temp("within-none")).unwrap();
        std::fs::create_dir_all(dir.join("other")).unwrap();
        let s = |p: &str| dir.join(p).to_string_lossy().into_owned();
        let within = Within::parse("home", Some(&dir)).unwrap();
        for p in ["", "other", "files"] {
            assert_eq!(within.judge(s(p).as_ref()), Err(Refusal::NotInHome), "{p:?}");
        }
        std::fs::create_dir_all(dir.join("files")).unwrap();
        assert_eq!(within.judge(s("files").as_ref()), Ok(()));
        assert_eq!(within.judge(s("other").as_ref()), Err(Refusal::NotInHome));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_launchers_variables_name_the_place_and_one_that_names_none_opens_nothing() {
        let dir = std::fs::canonicalize(temp("within-vars")).unwrap();
        std::fs::create_dir_all(dir.join("files")).unwrap();
        let of = |word: Option<&str>, home: Option<&str>| {
            Opens::from_vars(|name| match name {
                "KIT_OPENS" => Some("inode/directory".into()),
                "KIT_OPENS_WITHIN" => word.map(Into::into),
                "HOME" => home.map(Into::into),
                _ => None,
            })
        };
        let (account, inside) = (dir.to_string_lossy().into_owned(), [dir.join("files").into()]);
        let outside = [account.clone().into()];
        assert_eq!(of(None, None).check(&outside), Ok(()));
        assert_eq!(of(Some("home"), Some(&account)).check(&inside), Ok(()));
        assert_eq!(of(Some("home"), Some(&account)).check(&outside), Err(Refusal::NotInHome));
        // A word that is none of ours, an empty one included: nothing is opened, Home neither.
        for word in ["", "Home", "documents"] {
            assert_eq!(of(Some(word), Some(&account)).check(&inside), Err(Refusal::OpensNothing), "{word:?}");
        }
        // No account's folder, or a relative one: every path is refused.
        for home in [None, Some(""), Some("a/b")] {
            assert_eq!(of(Some("home"), home).check(&inside), Err(Refusal::NotInHome), "{home:?}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_app_takes_the_links_it_declares_and_no_file_for_them() {
        let of = |links: &'static str, opens: &'static str| {
            Opens::from_vars(move |name| match name {
                "KIT_LINKS" => Some(links.into()),
                "KIT_OPENS" => Some(opens.into()),
                _ => None,
            })
        };
        let open = |opens: &Opens, uri: &str| opens.check_uris_with(&[uri.to_string()], |p| panic!("{} was read", p.display()), |_| {});
        let link = Ok(launch::Launch::Link { uri: "one:page".into() });
        let only = of("one", "");
        assert_eq!(open(&only, "one:page"), link);
        assert_eq!(open(&only, "one:a b"), Err(Refusal::BadLink));
        assert_eq!(open(&only, "two:page"), Err(Refusal::OpensNothing));
        assert_eq!(open(&only, "file:///a"), Err(Refusal::OpensNothing));
        // Beside the kinds of file it opens.
        let both = of("one,two", "inode/directory");
        assert_eq!(open(&both, "one:page"), link);
        assert_eq!(open(&both, "three:page"), Err(Refusal::NotAFile));
        // One that declares none is told what it was before, and what is no scheme is left out.
        assert_eq!(open(&of("", "inode/directory"), "one:page"), Err(Refusal::NotAFile));
        assert_eq!(open(&of("One,file,one", ""), "one:page"), link);
        for files in [of("file", ""), Opens::new(vec![], "/nonexistent").links(vec!["file".into()])] {
            assert_eq!(open(&files, "file:///a"), Err(Refusal::OpensNothing));
        }
    }

    #[test]
    fn dots_are_worked_out_by_the_text() {
        for (path, want) in [("/a/./b/", "/a/b"), ("/a/b/../c", "/a/c"), ("/../../a", "/a"), ("/a/..", "/"), ("//a//b", "/a/b")] {
            assert_eq!(without_dots(Path::new(path)), Path::new(want), "{path}");
        }
    }

    /// An account's folder on the disk: `account/files` is Files, with `Work` in it and links out of
    /// it and back in; beside it `files2`, whose name begins as Files' does; `outside`, with a file
    /// and a link into Files; and `linked`, a link to the account's folder.
    #[cfg(unix)]
    fn account(name: &str) -> PathBuf {
        use std::os::unix::fs::symlink;
        // Its own links followed: a temporary folder is itself behind one on some systems.
        let dir = std::fs::canonicalize(temp(name)).unwrap();
        for d in ["account/files/Work", "account/files2", "outside/sub"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        std::fs::write(dir.join("account/files/note.txt"), "x").unwrap();
        std::fs::write(dir.join("outside/note.txt"), "x").unwrap();
        symlink(dir.join("outside"), dir.join("account/files/out")).unwrap();
        symlink(dir.join("account/files/Work"), dir.join("account/files/in")).unwrap();
        symlink(dir.join("account/files/Work"), dir.join("outside/back")).unwrap();
        symlink(dir.join("account"), dir.join("linked")).unwrap();
        dir
    }

    #[cfg(unix)]
    #[test]
    fn a_path_is_judged_against_home_as_written_and_as_it_leads() {
        let dir = account("within");
        let s = |p: &str| dir.join(p).to_string_lossy().into_owned();
        let within = Within::parse("home", Some(&dir.join("account"))).unwrap();
        for p in ["account/files", "account/files/", "account/files/Work", "account/files/note.txt", "account/files/in", "account/files/Work/../../files", "account/files2/../files/Work"] {
            assert_eq!(within.judge(s(p).as_ref()), Ok(()), "{p}");
        }
        for p in [
            // Outside, there or not: the same answer.
            "outside", "outside/none", "account", "account/files2", "account/files/..", "account/files/../files2",
            // A link that leads out of Files, and what is past it.
            "account/files/out", "account/files/out/sub",
            // A link outside that leads into Files: not written in Files.
            "outside/back",
        ] {
            assert_eq!(within.judge(s(p).as_ref()), Err(Refusal::NotInHome), "{p}");
        }
        assert_eq!(within.judge("/".as_ref()), Err(Refusal::NotInHome));
        // `..` past a link is the file system's: `out/..` is the folder that holds `outside`,
        // though by its text it is Files; and what is reached from there may be in Files again.
        assert_eq!(within.judge(s("account/files/in/..").as_ref()), Ok(()));
        assert_eq!(within.judge(s("account/files/out/..").as_ref()), Err(Refusal::NotInHome));
        assert_eq!(within.judge(s("account/files/out/../account/files/Work").as_ref()), Ok(()));
        // Written in Files and not there, itself or past a link that leads out: it cannot be read.
        for p in ["account/files/none", "account/files/out/none"] {
            assert_eq!(within.judge(s(p).as_ref()), Err(Refusal::Unreadable { path: s(p) }), "{p}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_home_reached_through_a_link_is_taken_as_written_and_as_it_leads() {
        let dir = account("within-linked");
        let s = |p: &str| dir.join(p).to_string_lossy().into_owned();
        let within = Within::parse("home", Some(&dir.join("linked"))).unwrap();
        for p in ["linked/files/Work", "account/files/Work", "linked/files", "account/files"] {
            assert_eq!(within.judge(s(p).as_ref()), Ok(()), "{p}");
        }
        for p in ["linked", "linked/files2", "linked/files/out", "account/files2", "outside"] {
            assert_eq!(within.judge(s(p).as_ref()), Err(Refusal::NotInHome), "{p}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `~/trash` is opened as a folder, by its own name: nothing in it, and by no other way.
    #[cfg(unix)]
    #[test]
    fn the_trash_beside_files_is_opened_as_itself_alone() {
        let dir = account("within-trash");
        for d in ["account/trash/files/Old", "account/trash/info", "account/config"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        std::os::unix::fs::symlink(dir.join("account/trash"), dir.join("account/files/bin")).unwrap();
        std::os::unix::fs::symlink(dir.join("account/trash"), dir.join("outside/bin")).unwrap();
        let s = |p: &str| dir.join(p).to_string_lossy().into_owned();
        for home in ["account", "linked"] {
            let within = Within::parse("home", Some(&dir.join(home))).unwrap();
            assert_eq!(within.judge(s(&format!("{home}/trash")).as_ref()), Ok(()), "{home}");
            assert_eq!(within.judge(s("account/trash").as_ref()), Ok(()), "{home}");
            for p in ["account/trash/files", "account/trash/files/Old", "account/trash/info", "account/config", "account/files/bin", "outside/bin"] {
                assert_eq!(within.judge(s(p).as_ref()), Err(Refusal::NotInHome), "{home}: {p}");
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_place_is_judged_before_the_kind_and_for_every_path() {
        let dir = account("within-opens");
        let uri = |p: &str| format!("file://{}", dir.join(p).to_string_lossy());
        let o = opens(&["inode/directory"]).within(Within::parse("home", Some(&dir.join("account"))).unwrap());
        assert!(o.check_uris(&[uri("account/files"), uri("account/files/Work")]).is_ok());
        // Outside, a folder, a file (of a kind the app does not open) and a path that is not there
        // are all only outside, and so is a file past a link that leads out: the kind of none is
        // read.
        let read = std::cell::Cell::new(0);
        let kind_of = |p: &Path| {
            read.set(read.get() + 1);
            kind_at(p)
        };
        for p in ["outside", "outside/note.txt", "outside/none", "account/files/out/note.txt"] {
            assert_eq!(o.check_uris_with(&[uri(p)], kind_of, |_| {}).unwrap_err(), Refusal::NotInHome, "{p}");
        }
        assert_eq!(read.get(), 0);
        assert!(o.check_uris_with(&[uri("account/files")], kind_of, |_| {}).is_ok());
        assert_eq!(read.get(), 1);
        assert_eq!(o.check_uris(&[uri("account/files"), uri("outside")]).unwrap_err(), Refusal::NotInHome);
        assert!(matches!(o.check_uris(&[uri("account/files/note.txt")]), Err(Refusal::KindNotOpened { .. })));
        // A start's own open is judged by the same rule.
        assert_eq!(o.check_own(&[dir.join("outside").into()]).unwrap_err(), Refusal::NotInHome);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn refusals_are_named_and_say_what_the_app_opens() {
        // The place's refusal names the rule and no path.
        assert_eq!(Refusal::NotInHome.name(), "com.rougeos.Launch.NotInHome");
        assert_eq!(Refusal::NotInHome.message(), "this app opens only what is in Files");
        assert_eq!(Refusal::NotInHome.logged(), Refusal::NotInHome.message());
        assert!(!Refusal::Stalled { path: Some("/home/a/secret".into()) }.logged().contains("secret"));
        let r = Refusal::KindNotOpened { path: "/a/x.txt".into(), kind: Some("text/plain".into()), opens: vec!["inode/directory".into(), "image/*".into()] };
        assert_eq!(r.name(), "com.rougeos.Launch.KindNotOpened");
        assert_eq!(r.message(), "/a/x.txt is text/plain, which this app does not open; it opens inode/directory, image/*");
        let r = Refusal::KindNotOpened { path: "/a/x.txt".into(), kind: None, opens: vec!["inode/directory".into()] };
        assert_eq!(r.message(), "/a/x.txt is a file, which this app does not open; it opens inode/directory");
        // The log is not given the path.
        assert_eq!(r.logged(), "a path is a file, which this app does not open; it opens inode/directory");
        assert!(!Refusal::Unreadable { path: "/home/a/secret".into() }.logged().contains("secret"));
        assert_eq!(Refusal::OpensNothing.name(), "com.rougeos.Launch.OpensNothing");
        assert_eq!(Refusal::Unreadable { path: "/gone/x".into() }.name(), "com.rougeos.Launch.Unreadable");
        // A path from outside is printed escaped.
        let r = Refusal::Unreadable { path: "/a/\u{1b}[31m".into() };
        assert!(!r.message().contains('\u{1b}'), "{}", r.message());
    }
}
