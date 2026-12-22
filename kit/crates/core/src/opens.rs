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
//! `type/*` matches every kind under its type. Kinds are compared without case, after the
//! database's `aliases`.
//!
//! The database is the image's, `/usr/share/mime` (KIT_MIME_DIR for the tests), read once, the
//! first time a file must be told, and only for an app that declares a kind of file: one that
//! opens only folders never reads it. Where it is missing every file is
//! `application/octet-stream`, said once in the app's log. A person's own additions to it (under
//! their home) are not read.
//!
//! The check is a gate on what the app is asked to do, not a guarantee about the file: the path
//! may be replaced between the check and the app's own open, and the app handles what it finds.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::launch::{self, Refusal};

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

/// One glob of the database.
struct Glob {
    weight: u32,
    /// An index into [`MimeDb::kinds`].
    kind: u32,
    /// Lowercased unless `is_case_sensitive`.
    pattern: Box<str>,
    is_case_sensitive: bool,
}

/// The parts of the MIME database the check reads: globs, subclasses and aliases (the
/// shared-mime-info specification's `globs2`, `subclasses` and `aliases` files). Kinds lowercased.
#[derive(Default)]
pub struct MimeDb {
    kinds: Vec<Box<str>>,
    globs: Vec<Glob>,
    parents: HashMap<Box<str>, Vec<Box<str>>>,
    aliases: HashMap<Box<str>, Box<str>>,
}

impl MimeDb {
    /// The database from its files' text. A line that cannot be read is left out: the database is
    /// the system's, and one bad line does not lose the rest.
    pub fn parse(globs2: &str, subclasses: &str, aliases: &str) -> MimeDb {
        let mut db = MimeDb::default();
        let mut index: HashMap<String, u32> = HashMap::new();
        for line in globs2.lines().filter(|l| !l.starts_with('#')) {
            // weight:kind:glob[:flags], the glob holding no colon in practice; flags after it.
            let mut parts = line.splitn(4, ':');
            let (Some(weight), Some(kind), Some(pattern)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let Ok(weight) = weight.parse::<u32>() else { continue };
            // `__NOGLOBS__` clears the globs of a database read before this one: one is read here.
            if pattern.is_empty() || pattern == "__NOGLOBS__" || !kind.contains('/') {
                continue;
            }
            let is_case_sensitive = parts.next().is_some_and(|flags| flags.split(',').any(|f| f == "cs"));
            let kind = kind.to_ascii_lowercase();
            let next = db.kinds.len() as u32;
            let i = *index.entry(kind.clone()).or_insert_with(|| {
                db.kinds.push(kind.into());
                next
            });
            let pattern = if is_case_sensitive { pattern.into() } else { pattern.to_lowercase().into() };
            db.globs.push(Glob { weight, kind: i, pattern, is_case_sensitive });
        }
        for line in subclasses.lines().filter(|l| !l.starts_with('#')) {
            if let Some((child, parent)) = line.split_once(' ') {
                db.parents.entry(child.to_ascii_lowercase().into()).or_default().push(parent.trim().to_ascii_lowercase().into());
            }
        }
        for line in aliases.lines().filter(|l| !l.starts_with('#')) {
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

    /// The kinds a file of this name may be: those of the weightiest globs that match it, the
    /// longest of them; none when no glob does. As the shared MIME-info specification says, the
    /// globs that keep case are tried first, against the name as it is; only when none matches
    /// are the others tried, against the name lowercased (`x.C` is C++, not C).
    pub fn kinds_of_name(&self, name: &str) -> Vec<String> {
        let lower = name.to_lowercase();
        let found = self.best_globs(name, true);
        let found = if found.is_empty() { self.best_globs(&lower, false) } else { found };
        found.into_iter().map(|i| self.kinds[i as usize].to_string()).collect()
    }

    /// The kinds of the weightiest, then longest, globs of one case rule that match `subject`.
    fn best_globs(&self, subject: &str, is_case_sensitive: bool) -> Vec<u32> {
        let mut best: Option<(u32, usize)> = None;
        let mut found: Vec<u32> = Vec::new();
        for g in self.globs.iter().filter(|g| g.is_case_sensitive == is_case_sensitive) {
            if !glob_matches(&g.pattern, subject) {
                continue;
            }
            let rank = (g.weight, g.pattern.chars().count());
            match best {
                Some(b) if rank < b => {}
                Some(b) if rank == b => {
                    if !found.contains(&g.kind) {
                        found.push(g.kind);
                    }
                }
                _ => {
                    best = Some(rank);
                    found = vec![g.kind];
                }
            }
        }
        found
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

    /// Whether `kind` (canonical, lowercased) is, or is a subclass of, one that `declared`
    /// (lowercased; `type/*` allowed) matches: the chain followed to [`MAX_DEPTH`] steps.
    pub fn is_declared(&self, kind: &str, declared: &[String]) -> bool {
        let declared: Vec<String> = declared.iter().map(|d| if d.ends_with("/*") { d.clone() } else { self.canonical(d) }).collect();
        let mut seen: Vec<String> = Vec::new();
        let mut step = vec![kind.to_string()];
        for _ in 0..=MAX_DEPTH {
            let mut next = Vec::new();
            for k in step {
                if seen.contains(&k) {
                    continue;
                }
                if declared.iter().any(|d| kind_matches(d, &k)) {
                    return true;
                }
                next.extend(self.parents_of(&k));
                seen.push(k);
            }
            if next.is_empty() {
                return false;
            }
            step = next;
        }
        false
    }
}

/// Whether the declared `d` (lowercased) names `kind`: the same, or `type/*` of its type.
fn kind_matches(d: &str, kind: &str) -> bool {
    match d.strip_suffix("/*") {
        Some(t) => kind.split_once('/').is_some_and(|(kt, _)| kt == t),
        None => d == kind,
    }
}

/// A shell glob as the MIME database writes them: `*`, `?` and `[...]` (with `!` or `^` first
/// for the classes not listed, and ranges), every other character itself. Matched against a name,
/// never a path, so `*` matches `/` too.
pub fn glob_matches(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    // The last `*` met, and where in the name it was tried from: one star backtracked is enough.
    let (mut pi, mut ni) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while ni < n.len() {
        if pi < p.len() {
            match p[pi] {
                '*' => {
                    star = Some((pi, ni));
                    pi += 1;
                    continue;
                }
                '?' => {
                    pi += 1;
                    ni += 1;
                    continue;
                }
                '[' => {
                    if let Some((is_in, end)) = class_matches(&p, pi, n[ni]) {
                        if is_in {
                            pi = end;
                            ni += 1;
                            continue;
                        }
                    } else if n[ni] == '[' {
                        // No closing `]`: a `[` is itself.
                        pi += 1;
                        ni += 1;
                        continue;
                    }
                }
                c if c == n[ni] => {
                    pi += 1;
                    ni += 1;
                    continue;
                }
                _ => {}
            }
        }
        match star {
            Some((sp, sn)) => {
                pi = sp + 1;
                ni = sn + 1;
                star = Some((sp, sn + 1));
            }
            None => return false,
        }
    }
    p[pi..].iter().all(|&c| c == '*')
}

/// A `[...]` class at `p[start]` against `c`: whether `c` is in it, and where the pattern goes on
/// after it; None when it has no closing `]`.
fn class_matches(p: &[char], start: usize, c: char) -> Option<(bool, usize)> {
    let mut i = start + 1;
    let is_negated = matches!(p.get(i), Some('!' | '^'));
    if is_negated {
        i += 1;
    }
    let mut is_in = false;
    let mut is_first = true;
    while i < p.len() {
        if p[i] == ']' && !is_first {
            return Some((is_in != is_negated, i + 1));
        }
        if i + 2 < p.len() && p[i + 1] == '-' && p[i + 2] != ']' {
            if p[i] <= c && c <= p[i + 2] {
                is_in = true;
            }
            i += 3;
        } else {
            if p[i] == c {
                is_in = true;
            }
            i += 1;
        }
        is_first = false;
    }
    None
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
pub fn path_kind(path: &str) -> std::io::Result<PathKind> {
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

/// The last part of a path as given: a file's name.
fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// What an app opens, and the database it tells files by, read when first needed.
pub struct Opens {
    declared: Vec<String>,
    dir: PathBuf,
    db: OnceLock<Option<MimeDb>>,
}

impl Opens {
    /// The kinds `declared` (lowercased, from [`parse_opens`]), files told by the database in `dir`.
    pub fn new(declared: Vec<String>, dir: impl Into<PathBuf>) -> Opens {
        Opens { declared, dir: dir.into(), db: OnceLock::new() }
    }

    /// From the launcher's `KIT_OPENS`, the database at `KIT_MIME_DIR` or [`MIME_DIR`]. Kinds that
    /// cannot be read are said in one line, and the app opens nothing.
    pub fn from_env() -> Opens {
        let declared = match parse_opens(&std::env::var("KIT_OPENS").unwrap_or_default()) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("kit: KIT_OPENS: {e}: the app opens nothing");
                Vec::new()
            }
        };
        let dir = std::env::var_os("KIT_MIME_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(MIME_DIR));
        Opens::new(declared, dir)
    }

    /// The kinds the app declares.
    pub fn declared(&self) -> &[String] {
        &self.declared
    }

    /// The database, read the first time; None where it is missing (said once).
    fn db(&self) -> Option<&MimeDb> {
        self.db
            .get_or_init(|| {
                let read = |f: &str| std::fs::read_to_string(self.dir.join(f));
                match read("globs2") {
                    Ok(globs) => Some(MimeDb::parse(&globs, &read("subclasses").unwrap_or_default(), &read("aliases").unwrap_or_default())),
                    Err(e) => {
                        eprintln!(
                            "kit: no MIME database at {} ({e}): every file is {ANY_FILE} to the check of what this app opens",
                            launch::printable(&self.dir.join("globs2").to_string_lossy())
                        );
                        None
                    }
                }
            })
            .as_ref()
    }

    /// Whether the app declares a kind a regular file can be: one not under `inode/`.
    fn opens_files(&self) -> bool {
        self.declared.iter().any(|d| !d.starts_with("inode/"))
    }

    /// The check of an open of `paths` (absolute, as the launch gives them): each of a kind the
    /// app declares, or the whole open refused, naming the first path refused.
    pub fn check(&self, paths: &[String]) -> Result<(), Refusal> {
        self.check_with(paths, path_kind)
    }

    /// [`check`](Self::check), with what a path is read by `kind_of` (the tests' file system).
    pub fn check_with(&self, paths: &[String], kind_of: impl Fn(&str) -> std::io::Result<PathKind>) -> Result<(), Refusal> {
        if self.declared.is_empty() {
            return Err(Refusal::OpensNothing);
        }
        for path in paths {
            let refused = |kind: Option<String>| Refusal::KindNotOpened { path: path.clone(), kind, opens: self.declared.clone() };
            let kinds = match kind_of(path) {
                Err(_) => return Err(Refusal::Unreadable { path: path.clone() }),
                Ok(PathKind::Folder) => vec![FOLDER.to_string()],
                Ok(PathKind::Other(k)) => vec![k.to_string()],
                // An app that opens only folders: any file is refused, with no database read.
                Ok(PathKind::File) if !self.opens_files() => return Err(refused(None)),
                Ok(PathKind::File) => match self.db() {
                    Some(db) => {
                        let found = db.kinds_of_name(name_of(path));
                        if found.is_empty() { vec![ANY_FILE.to_string()] } else { found.iter().map(|k| db.canonical(k)).collect() }
                    }
                    None => vec![ANY_FILE.to_string()],
                },
            };
            let empty = MimeDb::default();
            let db = self.db.get().and_then(|d| d.as_ref()).unwrap_or(&empty);
            if !kinds.iter().any(|k| db.is_declared(k, &self.declared)) {
                return Err(refused(kinds.into_iter().next()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        application/x-loop-b application/x-loop-a\n";
    const ALIASES: &str = "text/x-python text/x-python3\nimage/jpg image/jpeg\n";

    fn db() -> MimeDb {
        MimeDb::parse(GLOBS, SUBCLASSES, ALIASES)
    }

    fn opens(kinds: &[&str]) -> Opens {
        let o = Opens::new(kinds.iter().map(|k| k.to_string()).collect(), "/nonexistent");
        let _ = o.db.set(Some(db()));
        o
    }

    fn paths(p: &[&str]) -> Vec<String> {
        p.iter().map(|s| s.to_string()).collect()
    }

    /// A file system of folders (ending in `/`), sockets (`.sock`) and unreadable paths
    /// (`/gone/...`); every other path a regular file.
    fn fs(path: &str) -> std::io::Result<PathKind> {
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
    fn globs_match_as_a_shell_does() {
        assert!(glob_matches("*.txt", "notes.txt"));
        assert!(glob_matches("*.txt", ".txt"));
        assert!(!glob_matches("*.txt", "notes.txt.bak"));
        assert!(glob_matches("*.tar.gz", "a.b.tar.gz"));
        assert!(glob_matches("readme*", "readme"));
        assert!(glob_matches("a?c", "abc"));
        assert!(!glob_matches("a?c", "ac"));
        assert!(glob_matches("*.[0-9]mod", "song.4mod"));
        assert!(!glob_matches("*.[0-9]mod", "song.xmod"));
        assert!(glob_matches("*.[!0-9]x", "a.bx"));
        assert!(!glob_matches("*.[!0-9]x", "a.1x"));
        assert!(glob_matches("[]]", "]"));
        assert!(glob_matches("a[b", "a[b"));
        assert!(glob_matches("*", ""));
        assert!(!glob_matches("?", ""));
        assert!(glob_matches("*a*b*c", "xxaxxbxxc"));
        assert!(!glob_matches("*a*b*c", "xxaxxbxx"));
        assert!(glob_matches("*.été", "x.été"));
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
    fn subclasses_aliases_and_wildcards_are_followed() {
        let db = db();
        let d = |k: &[&str]| k.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(db.is_declared("text/x-csrc", &d(&["text/plain"])));
        // Implicit: every text/ kind is a text/plain, every file an application/octet-stream.
        assert!(db.is_declared("text/x-python3", &d(&["text/plain"])));
        assert!(db.is_declared("image/png", &d(&["application/octet-stream"])));
        assert!(!db.is_declared(FOLDER, &d(&["application/octet-stream"])));
        // Through the database's chain, more than one step.
        assert!(db.is_declared("application/x-compressed-tar", &d(&["application/gzip"])));
        assert!(db.is_declared("text/x-python3", &d(&["application/x-executable"])));
        // A declared alias is its kind.
        assert!(db.is_declared("text/x-python3", &d(&["text/x-python"])));
        assert!(db.is_declared("image/jpeg", &d(&["image/jpg"])));
        assert!(db.is_declared("image/png", &d(&["image/*"])));
        assert!(!db.is_declared("image/png", &d(&["text/*", "image/jpeg"])));
        assert!(db.is_declared("text/x-csrc", &d(&["text/*"])));
        assert!(!db.is_declared("text/plain", &d(&["text/x-csrc"])));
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
    fn without_a_database_every_file_is_any_stream_of_bytes() {
        let none = Opens::new(vec!["text/plain".into()], "/nonexistent");
        let _ = none.db.set(None);
        assert_eq!(
            none.check_with(&paths(&["/a/notes.txt"]), fs),
            Err(Refusal::KindNotOpened { path: "/a/notes.txt".into(), kind: Some(ANY_FILE.into()), opens: vec!["text/plain".into()] })
        );
        let any = Opens::new(vec!["application/octet-stream".into()], "/nonexistent");
        let _ = any.db.set(None);
        assert_eq!(any.check_with(&paths(&["/a/notes.txt"]), fs), Ok(()));
        // A missing folder reads as no database, and only once a file must be told.
        let folders = Opens::new(vec!["inode/directory".into()], "/nonexistent");
        assert_eq!(folders.check_with(&paths(&["/a/x.txt"]).iter().map(|p| p.replace(".txt", "/")).collect::<Vec<_>>(), fs), Ok(()));
        assert!(folders.db.get().is_none());
    }

    #[test]
    fn a_real_path_is_read_by_stat() {
        let dir = std::env::temp_dir().join(format!("kit-opens-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("notes.txt"), "x").unwrap();
        let s = |p: &str| dir.join(p).to_string_lossy().into_owned();
        assert_eq!(path_kind(&s("sub")).unwrap(), PathKind::Folder);
        assert_eq!(path_kind(&format!("{}/", s("sub"))).unwrap(), PathKind::Folder);
        // `..` is the file system's: `sub/..` is the folder itself.
        assert_eq!(path_kind(&s("sub/..")).unwrap(), PathKind::Folder);
        assert_eq!(path_kind(&s("notes.txt")).unwrap(), PathKind::File);
        // A file with a slash after it is not a file: it cannot be read.
        assert!(path_kind(&format!("{}/", s("notes.txt"))).is_err());
        assert!(path_kind(&s("missing")).is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.join("sub"), dir.join("link")).unwrap();
            assert_eq!(path_kind(&s("link")).unwrap(), PathKind::Folder);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn refusals_are_named_and_say_what_the_app_opens() {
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
