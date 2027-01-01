//! The one reader of desktop entries and of the lists of default apps (docs/proposals/open-file.md):
//! for opening a file in another app (crate::apps), and for the names of installed apps.
//!
//! **These files are not trusted.** Any program of the person can write one in their folders, and
//! an installed app brings its own. So nothing here follows what a file says: it is read within a
//! bound, turned into plain values, and a file or a line that is not of its form is left out, the
//! rest kept. No command line is given to a shell, here or later: [`Entry::command`] makes a list
//! of arguments, and refuses a line whose meaning would need one.
//!
//! What bounds a reading, whatever the folders hold:
//! - a file is a regular one of at most [`MAX_FILE_BYTES`], read to there and never further, and
//!   left out when it is longer (cut short, it could say something else);
//! - of one app, at most [`AN_APP`] is kept: its first entries and kinds in the order of their files' names. The
//!   rest is not read, so that an app that brings thousands takes no other's place. The person's own folder is one
//!   such app, with [`THE_PERSON`]'s bounds; the image's folder has none;
//! - all folders together, at most [`MAX_NAMES`] names are listed, [`MAX_FILES`] files looked at and
//!   [`MAX_TOTAL_BYTES`] read, what is then left out counted too, and the image's folder first, so that
//!   nothing in the person's can keep an app of the image out;
//! - a folder reached by a link is not entered, nor one deeper than [`MAX_DEPTH`].
//!
//! What a disk that never answers costs is the caller's to bound (crate::stuck).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{File, Metadata};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::{launch, opens};

/// The most one file may hold. The longest entries, with a name in every language, are about a
/// tenth of it.
pub const MAX_FILE_BYTES: u64 = 512 * 1024;
/// The most names listed in all the folders of a reading, whatever they are.
pub const MAX_NAMES: usize = 65_536;
/// The most files looked at in all the folders of a reading.
pub const MAX_FILES: usize = 8192;
/// The most read in all the files of a reading.
pub const MAX_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
/// How deep a folder may be under `applications`: its parts are joined with `-` in an entry's id.
pub const MAX_DEPTH: usize = 4;
/// The most kinds kept of one entry, and apps of one line of a list.
pub const MAX_KINDS: usize = 1024;
/// What is kept of the entries that one app brings.
#[derive(Clone, Copy, Debug)]
pub struct Share {
    pub entries: usize,
    /// Of all its entries together, one that two of them declare counted twice.
    pub kinds: usize,
    pub bytes: u64,
}

/// Of an installed app. An office suite has about ten entries, and a few hundred kinds.
pub const AN_APP: Share = Share { entries: 64, kinds: MAX_KINDS, bytes: 4 * 1024 * 1024 };
/// Of the person's own folder: a program can put an entry there for each game or page.
pub const THE_PERSON: Share = Share { entries: 512, kinds: MAX_KINDS, bytes: 8 * 1024 * 1024 };

/// The most characters of an app's name.
pub const MAX_NAME_CHARS: usize = 64;
/// The most arguments a command line may make.
pub const MAX_ARGS: usize = 256;
/// The most bytes one argument may come to, its codes filled in: what the system takes, with the
/// zero that ends it.
pub const MAX_ARG_BYTES: usize = 128 * 1024 - 1;

/// The group of a desktop entry that describes the app, and of a list that holds the defaults.
const ENTRY: &str = "Desktop Entry";
const DEFAULTS: &str = "Default Applications";

/// An installed app, as its desktop entry gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The entry's file name without `.desktop`, its folders under `applications` joined with `-`.
    pub id: String,
    /// The entry's own file.
    pub file: PathBuf,
    /// Its folder is the image's.
    pub is_image: bool,
    /// Its name in the session's language, cleaned and cut ([`clean`]); its id when it has none.
    pub name: String,
    /// The window class it gives its windows, for an app whose windows do not carry its id.
    pub wm_class: Option<String>,
    /// The kinds it declares, lowercased: the names as written, no wildcard.
    pub kinds: Vec<String>,
    /// Kept out of the menus of apps (`NoDisplay`); it opens files as any other.
    pub is_unlisted: bool,
    /// Reached on the session bus (`DBusActivatable`, or our own `X-Rouge-OnBus`, for an app whose
    /// entry standard launchers are to run: T1315).
    pub is_on_bus: bool,
    /// A Flatpak's (`X-Flatpak`, which Flatpak writes as it exports an entry).
    pub is_flatpak: bool,
    /// A Flatpak's that only shows files ([`opens_read_only`]): the Flatpak app that is given a file
    /// with the right to read alone. None for every other app, which gets a file as its line says.
    pub read_only_app: Option<String>,
    /// Says it is a web browser (`Categories` holds `WebBrowser`), and is not only one that takes links.
    pub is_web_browser: bool,
    /// Runs in a terminal (`Terminal`).
    pub needs_terminal: bool,
    /// Its command line, and the program without which it counts as not installed.
    pub exec: Option<String>,
    pub try_exec: Option<String>,
    /// The folder it runs in.
    pub dir: Option<String>,
    icon: Option<String>,
}

/// What a file named `.desktop` came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Parsed {
    App(Box<Entry>),
    /// `Hidden=true`: the app counts as removed, in this folder and those read after it.
    Removed,
    /// Not an app's entry, or not an entry.
    NotAnApp,
}

/// The languages a name is looked for in, best first (the Desktop Entry Specification's order).
#[derive(Clone, Debug, Default)]
pub struct Locale(Vec<String>);

impl Locale {
    /// From a locale's name (`fr_FR.UTF-8@euro`); none for `C`, `POSIX` and nothing.
    pub fn new(name: &str) -> Locale {
        let (rest, modifier) = name.split_once('@').map_or((name, None), |(r, m)| (r, Some(m)));
        let place = rest.split('.').next().unwrap_or(rest);
        let language = place.split('_').next().unwrap_or(place);
        if matches!(language, "" | "C" | "POSIX") {
            return Locale::default();
        }
        let mut out = Vec::new();
        for base in [place, language] {
            if let Some(m) = modifier {
                out.push(format!("{base}@{m}"));
            }
            out.push(base.to_string());
        }
        out.dedup();
        Locale(out)
    }

    /// The session's, from its variables.
    pub fn from_env() -> Locale {
        let set = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        Locale::new(&set("LC_ALL").or_else(|| set("LC_MESSAGES")).or_else(|| set("LANG")).unwrap_or_default())
    }

    /// The languages looked for, the best first.
    pub(crate) fn tags(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }

    /// How good a language is, 0 the best; None for one not looked for.
    pub(crate) fn rank(&self, language: &str) -> Option<usize> {
        self.0.iter().position(|l| l == language)
    }
}

/// Text from a file as it may be shown: without control characters, line and paragraph separators
/// and the controls that turn text around, cut at [`MAX_NAME_CHARS`], no blank at its ends.
pub fn clean(s: &str) -> String {
    let kept = |c: &char| !(c.is_control() || matches!(*c, '\u{2028}' | '\u{2029}' | '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'));
    s.trim().chars().filter(kept).take(MAX_NAME_CHARS).collect::<String>().trim().to_string()
}

/// The keys and values of the groups named `group`, in the file's order, and whether the first
/// group is that one. A line that is not text, or holds a NUL, is left out; a line that starts a
/// group ends the one before it whatever it holds.
fn keys<'a>(bytes: &'a [u8], group: &str) -> (Vec<(&'a str, &'a str)>, bool) {
    let mut out = Vec::new();
    let mut is_in = false;
    let mut is_first = None;
    for line in bytes.split(|&b| b == b'\n') {
        let line = line.trim_ascii();
        if line.first() == Some(&b'[') {
            is_in = line.strip_prefix(b"[").and_then(|l| l.strip_suffix(b"]")) == Some(group.as_bytes());
            is_first.get_or_insert(is_in);
            continue;
        }
        if !is_in || line.is_empty() || line[0] == b'#' || line.contains(&0) {
            continue;
        }
        let Ok(line) = std::str::from_utf8(line) else { continue };
        if let Some((key, value)) = line.split_once('=') {
            out.push((key.trim_ascii_end(), value.trim_ascii_start()));
        }
    }
    (out, is_first == Some(true))
}

/// A string's escapes (`\s`, `\n`, `\t`, `\r`, `\\`) read; any other is kept as it is written.
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') | None => out.push('\\'),
            Some(other) => out.extend(['\\', other]),
        }
    }
    out
}

fn is_true(value: &str) -> bool {
    matches!(value, "true" | "1")
}

/// A kind as an entry or a list may name it: one kind, never a wildcard; lowercased.
pub(crate) fn one_kind(s: &str) -> Option<String> {
    let s = s.trim_ascii();
    (opens::is_declarable(s) && !s.ends_with("/*")).then(|| s.to_ascii_lowercase())
}

/// The entry `id` from its file's bytes. A key written twice counts as written last, as the
/// platform's reader has it.
pub fn parse_entry(id: &str, file: &Path, is_image: bool, bytes: &[u8], locale: &Locale) -> Parsed {
    let (pairs, is_entry) = keys(bytes, ENTRY);
    if !is_entry {
        return Parsed::NotAnApp;
    }
    let mut kind = "";
    let mut flatpak = "";
    let mut is_removed = false;
    // The name, and how good its language is: None for the one without a language.
    let mut name: Option<(Option<usize>, &str)> = None;
    let mut e = Entry {
        id: id.to_string(),
        file: file.to_path_buf(),
        is_image,
        name: String::new(),
        wm_class: None,
        kinds: Vec::new(),
        is_unlisted: false,
        is_on_bus: false,
        is_flatpak: false,
        read_only_app: None,
        is_web_browser: false,
        needs_terminal: false,
        exec: None,
        try_exec: None,
        dir: None,
        icon: None,
    };
    let text = |v: &str| Some(unescape(v)).filter(|v| !v.is_empty());
    for (key, value) in pairs {
        match key {
            "Type" => kind = value,
            "Hidden" => is_removed = is_true(value),
            "Name" => {
                if name.is_none_or(|(rank, _)| rank.is_none()) {
                    name = Some((None, value));
                }
            }
            "StartupWMClass" => e.wm_class = text(value),
            "MimeType" => {
                let mut seen = HashSet::new();
                e.kinds = value.split(';').filter_map(one_kind).filter(|k| seen.insert(k.clone())).take(MAX_KINDS).collect();
            }
            "NoDisplay" => e.is_unlisted = is_true(value),
            "DBusActivatable" | "X-Rouge-OnBus" => e.is_on_bus |= is_true(value),
            "X-Flatpak" => flatpak = value,
            "Categories" => e.is_web_browser = value.split(';').any(|category| category == "WebBrowser"),
            "Terminal" => e.needs_terminal = is_true(value),
            "Exec" => e.exec = text(value),
            "TryExec" => e.try_exec = text(value),
            "Path" => e.dir = text(value),
            "Icon" => e.icon = text(value),
            _ => {
                if let Some(language) = key.strip_prefix("Name[").and_then(|k| k.strip_suffix(']'))
                    && let Some(rank) = locale.rank(language)
                    && name.is_none_or(|(best, _)| best.is_none_or(|b| rank <= b))
                {
                    name = Some((Some(rank), value));
                }
            }
        }
    }
    e.is_flatpak = !flatpak.is_empty();
    e.read_only_app = (e.is_flatpak && holds_to_reading(bytes)).then(|| flatpak.to_string());
    if is_removed {
        return Parsed::Removed;
    }
    if kind != "Application" {
        return Parsed::NotAnApp;
    }
    e.name = name.map(|(_, v)| clean(&unescape(v))).filter(|n| !n.is_empty()).unwrap_or_else(|| clean(id));
    Parsed::App(Box::new(e))
}

/// The line of an app that only shows files (D239).
const READ_ONLY_WORD: &str = "X-Rouge-OpensReadOnly";
/// The same, among an app's tags (`X-Flatpak-Tags`): Flatpak drops the keys that it does not know from
/// each entry that it installs, ours among them, and writes the tags that the app's package names.
const READ_ONLY_TAG: &str = "opens-read-only";
/// The entry of an app that is read whole. An entry with every language's texts is some 30 KB.
pub const MAX_WHOLE_BYTES: u64 = 256 * 1024;

/// Whether an entry says that its app only shows files. The one reading of the word, for the opener
/// and for the file dialogs' backend (desktop/portal, `dialogs/entry.rs`), in the first
/// `[Desktop Entry]` group, not in an action's: the line `X-Rouge-OpensReadOnly=true` with no other
/// spelling of its value, or, in an entry that Flatpak installed (`X-Flatpak`), the tag
/// `opens-read-only` as one whole item of `X-Flatpak-Tags`.
pub fn opens_read_only(text: &str) -> bool {
    let own = text.lines().skip_while(|line| line.trim_end() != "[Desktop Entry]").skip(1).take_while(|line| !line.starts_with('['));
    let (mut is_flatpak, mut is_tagged) = (false, false);
    for (key, value) in own.filter_map(|line| line.split_once('=')) {
        match (key.trim_end(), value.trim()) {
            (READ_ONLY_WORD, "true") => return true,
            ("X-Flatpak", id) => is_flatpak |= !id.is_empty(),
            ("X-Flatpak-Tags", tags) => is_tagged |= has_item(tags, READ_ONLY_TAG),
            _ => {}
        }
    }
    is_flatpak && is_tagged
}

/// Whether a list of strings (`;` after each, `\;` for one that is part of an item) holds the item. A
/// word without escapes is what is sought, so an item with one is another.
fn has_item(list: &str, item: &str) -> bool {
    let mut is_escaped = false;
    let ends_an_item = |c: char| {
        let ends = c == ';' && !is_escaped;
        is_escaped = c == '\\' && !is_escaped;
        ends
    };
    list.split(ends_an_item).any(|found| found == item)
}

/// Whether an app of Flatpak's with this entry is given files for reading alone. An entry that the
/// file dialogs' backend cannot read whole, which then gives reading only, says so too.
fn holds_to_reading(bytes: &[u8]) -> bool {
    bytes.len() as u64 > MAX_WHOLE_BYTES || std::str::from_utf8(bytes).map_or(true, opens_read_only)
}

/// Whether a shell would run argument `at`, the file's name: a shell is named before it, and it is what
/// follows a `-c` (`sh -c %f`, also behind `env`, or as a Flatpak's `--command=sh`). A file named
/// `a;reboot;.png` would then be a command. A name that a shell only passes on is an argument as any
/// other: `sh -c 'view "$1"' sh %f`. A script's own `-c` is taken for the shell's: which words are a
/// shell's options is not known here.
fn is_run_by_a_shell(args: &[Vec<u8>], at: usize) -> bool {
    const SHELLS: [&[u8]; 12] = [b"sh", b"bash", b"rbash", b"dash", b"ash", b"zsh", b"ksh", b"mksh", b"yash", b"fish", b"csh", b"tcsh"];
    let is_shell = |a: &Vec<u8>| {
        let program = a.strip_prefix(b"--command=").unwrap_or(a);
        program.rsplit(|&b| b == b'/').next().is_some_and(|name| SHELLS.contains(&name))
    };
    // Read up to the first slash: a file's name at the end of an option has no say in it.
    let takes_code = |a: &Vec<u8>| {
        let option = a.split(|&b| b == b'/').next().unwrap_or(a);
        option.starts_with(b"--command") || (option.starts_with(b"-") && !option.starts_with(b"--") && option.contains(&b'c'))
    };
    let is_passed_over = |a: &Vec<u8>| a.starts_with(b"-") || matches!(&a[..], b"@@" | b"@@u");
    args[..at].iter().any(is_shell) && (takes_code(&args[at]) || args[..at].iter().rev().take_while(|a| is_passed_over(a)).any(takes_code))
}

/// Why a command line cannot be made into arguments for a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadCommand {
    /// The entry has none, or an empty one.
    None,
    /// A quote left open, a backslash at the end, more than [`MAX_ARGS`] arguments, or one of
    /// more than [`MAX_ARG_BYTES`].
    Malformed,
    /// A field code that is not one, or a percent sign or a code's letter inside quotes. Or a place
    /// for the file inside another word, but for the end of an option (`--file=%f`, never `%F`): `sh -c 'view
    /// '%f` would have the shell read the file's name as a command, as `sh -c %f` would. Or a code in
    /// the program's own word, where the file itself could be what is run.
    BadCode,
    /// No place for a file (`%f`, `%F`, `%u`, `%U`), or more than one.
    NoPlace,
    /// Several files, and a line that takes one (`%f`, `%u`).
    TakesOne,
}

impl Entry {
    /// The entry's command line for the files at `paths`, as arguments: the program first, each
    /// argument's bytes as they are passed. Quotes and backslashes are read as the specification and the
    /// platform's reader have them; nothing else has a meaning, `$`, `;` and `>` included.
    ///
    /// With no file it is the line that starts the app alone: the files' places are left out, an option
    /// that ends in one with it (`--file=%f`). Where they stand then matters to nobody, so a line that
    /// cannot be trusted with a file starts all the same.
    pub fn command(&self, paths: &[&[u8]]) -> Result<Vec<Vec<u8>>, BadCommand> {
        let line = self.exec.as_deref().ok_or(BadCommand::None)?;
        let (path, others) = paths.split_first().map_or((None, paths), |(&first, others)| (Some(first), others));
        let mut out = Args { list: Vec::new(), most: MAX_ARGS + others.len() };
        let (mut places, mut place) = (0, 0);
        for word in words(line)? {
            let is_program = out.list.is_empty();
            // `%i` alone is two arguments, or none.
            if let [(b'%', false), (b'i', false)] = word[..] {
                if is_program {
                    return Err(BadCommand::BadCode);
                }
                if let Some(icon) = &self.icon {
                    out.add(b"--icon".to_vec())?;
                    out.add(icon.clone().into_bytes())?;
                }
                continue;
            }
            let is_option = word.first() == Some(&(b'-', false)) && word.iter().all(|&(_, is_quoted)| !is_quoted);
            let mut arg = Vec::with_capacity(word.len());
            let (mut had_code, mut is_left_out) = (false, false);
            // The files after the first, which come as arguments of their own after its.
            let mut more: Vec<Vec<u8>> = Vec::new();
            let mut at = 0;
            while let Some(&(b, is_quoted)) = word.get(at) {
                // Here too, and not only once it is whole: a line of codes can come to far more.
                if arg.len() > MAX_ARG_BYTES {
                    return Err(BadCommand::Malformed);
                }
                at += 1;
                if b != b'%' {
                    arg.push(b);
                    continue;
                }
                let Some(&(code, _)) = word.get(at).filter(|&&(_, is_code_quoted)| path.is_none() || !(is_quoted || is_code_quoted)) else { return Err(BadCommand::BadCode) };
                at += 1;
                if code == b'%' {
                    arg.push(b'%');
                    continue;
                }
                had_code = true;
                if matches!(code, b'f' | b'F' | b'u' | b'U') {
                    let Some(path) = path else {
                        is_left_out = is_option && at == word.len();
                        continue;
                    };
                    // The two that stand for several files are arguments of their own, always.
                    if word.len() != 2 && !(is_option && at == word.len() && matches!(code, b'f' | b'u')) {
                        return Err(BadCommand::BadCode);
                    }
                    if matches!(code, b'f' | b'u') && !others.is_empty() {
                        return Err(BadCommand::TakesOne);
                    }
                    (places, place) = (places + 1, out.list.len());
                    let as_argument = |p: &[u8]| if matches!(code, b'f' | b'F') { p.to_vec() } else { file_uri(p).into_bytes() };
                    arg.extend(as_argument(path));
                    more = others.iter().map(|p| as_argument(p)).collect();
                    continue;
                }
                match code {
                    b'c' => arg.extend_from_slice(self.name.as_bytes()),
                    b'k' => arg.extend_from_slice(self.file.as_os_str().as_encoded_bytes()),
                    // Of older specifications, to be taken out.
                    b'd' | b'D' | b'n' | b'N' | b'v' | b'm' => {}
                    _ => return Err(BadCommand::BadCode),
                }
            }
            if had_code && is_program {
                return Err(BadCommand::BadCode);
            }
            // A word that was only a code with nothing to say is no argument.
            if !(is_left_out || had_code && arg.is_empty()) {
                out.add(arg)?;
            }
            for file in more {
                out.add(file)?;
            }
        }
        match out.list.first() {
            None => return Err(BadCommand::None),
            Some(program) if program.is_empty() => return Err(BadCommand::Malformed),
            Some(_) => {}
        }
        match places {
            _ if path.is_none() => Ok(out.list),
            1 if is_run_by_a_shell(&out.list, place) => Err(BadCommand::BadCode),
            1 => Ok(out.list),
            _ => Err(BadCommand::NoPlace),
        }
    }

    /// The program its command line runs, as the line names it, also when the line has no place for a
    /// file. None with no line, or one whose program cannot be read.
    pub fn program(&self) -> Option<String> {
        let mut word = words(self.exec.as_deref()?).ok()?.into_iter().next()?.into_iter();
        let mut program = Vec::new();
        while let Some((b, is_quoted)) = word.next() {
            if b == b'%' && (is_quoted || word.next() != Some((b'%', false))) {
                return None;
            }
            program.push(b);
        }
        String::from_utf8(program).ok().filter(|p| !p.is_empty())
    }

    /// Whether the entry can be handed a file at all: on the bus, or by a command line with a place
    /// for one. An app that needs a terminal cannot in either way, until there is one to start it in.
    pub fn takes_files(&self) -> bool {
        !self.needs_terminal && (self.is_reached_on_bus() || self.command(&[b"/"]).is_ok())
    }

    /// Whether its command line takes several files at one start (`%F`, `%U`).
    pub fn takes_several(&self) -> bool {
        self.command(&[b"/", b"/"]).is_ok()
    }

    /// Whether files go to it on the session bus. A Flatpak's never do: it would be given a path
    /// that its sandbox cannot see, where its command line has its files passed on to it.
    pub fn is_reached_on_bus(&self) -> bool {
        self.is_on_bus && !self.is_flatpak
    }
}

/// A command line's arguments, as many and as long as they may be.
struct Args {
    list: Vec<Vec<u8>>,
    /// [`MAX_ARGS`], and the files after the first beside them.
    most: usize,
}

impl Args {
    fn add(&mut self, arg: Vec<u8>) -> Result<(), BadCommand> {
        if self.list.len() == self.most || arg.len() > MAX_ARG_BYTES {
            return Err(BadCommand::Malformed);
        }
        self.list.push(arg);
        Ok(())
    }
}

/// One byte of a command line's word, and whether it was quoted.
type Letter = (u8, bool);

/// A command line's words, their quotes taken off: at most [`MAX_ARGS`].
fn words(line: &str) -> Result<Vec<Vec<Letter>>, BadCommand> {
    let mut out: Vec<Vec<Letter>> = Vec::new();
    let mut word: Option<Vec<Letter>> = None;
    let mut bytes = line.bytes();
    while let Some(b) = bytes.next() {
        match b {
            b' ' | b'\t' | b'\n' | b'\r' => {
                out.extend(word.take());
                if out.len() > MAX_ARGS {
                    return Err(BadCommand::Malformed);
                }
            }
            b'\\' => {
                let next = bytes.next().ok_or(BadCommand::Malformed)?;
                word.get_or_insert_default().push((next, true));
            }
            b'\'' => {
                let word = word.get_or_insert_default();
                loop {
                    match bytes.next().ok_or(BadCommand::Malformed)? {
                        b'\'' => break,
                        b => word.push((b, true)),
                    }
                }
            }
            b'"' => {
                let word = word.get_or_insert_default();
                loop {
                    match bytes.next().ok_or(BadCommand::Malformed)? {
                        b'"' => break,
                        b'\\' => match bytes.next().ok_or(BadCommand::Malformed)? {
                            b @ (b'"' | b'`' | b'$' | b'\\') => word.push((b, true)),
                            b => word.extend([(b'\\', true), (b, true)]),
                        },
                        b => word.push((b, true)),
                    }
                }
            }
            b => word.get_or_insert_default().push((b, false)),
        }
    }
    out.extend(word);
    if out.len() > MAX_ARGS { Err(BadCommand::Malformed) } else { Ok(out) }
}

/// A `file:` URI for a path's bytes: every byte but letters, digits, `/` and `-._~` escaped, so
/// that it carries a name that is not text.
pub fn file_uri(path: &[u8]) -> String {
    let mut out = String::with_capacity(7 + path.len());
    out.push_str("file://");
    for &b in path {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A list of default apps (`mimeapps.list`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Defaults {
    /// For each kind, what its line names, first best, as written: an entry's file name, or a word
    /// that no entry has.
    lines: HashMap<String, Vec<String>>,
    /// It is there and could not be read, or is too long: what it says is not known.
    pub is_unread: bool,
}

impl Defaults {
    /// From the list's bytes: its `[Default Applications]` only. An association someone added is
    /// no proof that an app opens a kind, and is not read.
    pub fn parse(bytes: &[u8]) -> Defaults {
        // What is not text is kept as a sign of it: a line whose name cannot be read is a choice
        // still, of an app that is not there.
        let text = String::from_utf8_lossy(bytes).replace('\0', "\u{fffd}");
        let mut lines = HashMap::new();
        for (kind, names) in keys(text.as_bytes(), DEFAULTS).0 {
            let Some(kind) = one_kind(kind) else { continue };
            lines.insert(kind, names.split(';').map(str::trim_ascii).filter(|n| !n.is_empty()).take(MAX_KINDS).map(str::to_string).collect());
        }
        Defaults { lines, is_unread: false }
    }

    /// The list in `file`; an empty one when there is none.
    pub fn read(file: &Path) -> Defaults {
        read_list(file).map_or_else(|_| Defaults { is_unread: true, ..Default::default() }, |bytes| Defaults::parse(&bytes.unwrap_or_default()))
    }

    /// The list without its lines for `kinds`.
    pub(crate) fn without(mut self, kinds: &[String]) -> Defaults {
        self.lines.retain(|kind, _| !kinds.contains(kind));
        self
    }

    /// What the line for `kind` names; none is an empty list.
    pub fn for_kind(&self, kind: &str) -> &[String] {
        self.lines.get(kind).map_or(&[], Vec::as_slice)
    }
}

/// The bytes of the list of default apps in `file`; None when there is none.
pub(crate) fn read_list(file: &Path) -> io::Result<Option<Vec<u8>>> {
    match read_within(file, MAX_FILE_BYTES, &mut { MAX_FILE_BYTES }) {
        // Not there. A link to a list that is not is one that cannot be read.
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) && file.symlink_metadata().is_err() => Ok(None),
        read => read.map(Some),
    }
}

/// The kinds of a list that has one a line; none when it is not there or cannot be read.
pub fn read_kinds(file: &Path) -> HashSet<String> {
    let bytes = read_within(file, MAX_FILE_BYTES, &mut { MAX_FILE_BYTES }).unwrap_or_default();
    bytes.split(|&b| b == b'\n').filter_map(|line| one_kind(std::str::from_utf8(line).ok()?)).collect()
}

/// A text, and the language it is written in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub text: String,
    /// A BCP 47 tag ([`language_tag`]). None where the file did not say.
    pub language: Option<String>,
}

/// A kind's name in the best language there is, cleaned as an app's is, from the kind's own file in the MIME
/// database.
pub fn read_comment(file: &Path, locale: &Locale) -> Option<Text> {
    let bytes = read_within(file, MAX_FILE_BYTES, &mut { MAX_FILE_BYTES }).ok()?;
    comment(std::str::from_utf8(&bytes).ok()?, locale)
}

/// The text of the best `<comment>`: one for each language (`xml:lang="pt-BR"`), and one without.
fn comment(xml: &str, locale: &Locale) -> Option<Text> {
    let all = xml.split("<comment").skip(1).filter_map(|element| {
        let (attributes, rest) = element.split_once('>')?;
        let (text, _) = rest.split_once("</comment>")?;
        let language = attributes.split_once("xml:lang=\"").and_then(|(_, rest)| rest.split_once('"'));
        let rank = language.map_or(Some(usize::MAX), |(language, _)| locale.rank(&language.replace('-', "_")))?;
        Some((rank, language, text))
    });
    let (_, language, text) = all.min_by_key(|(rank, ..)| *rank)?;
    let text = Some(clean(&unreferenced(text))).filter(|name| !name.is_empty())?;
    Some(Text { text, language: language.and_then(|(language, _)| language_tag(language)) })
}

/// The BCP 47 tag of a language as a file writes it: `pt_BR` or `pt-BR`, `sr@latin`, `zh_TW`. Put together
/// from checked parts only, so that what reads tags (JavaScript's `Intl`) takes every one of them. None for
/// `C`, `POSIX` and anything that is not a language, a script and a region.
pub(crate) fn language_tag(written: &str) -> Option<String> {
    let (rest, modifier) = written.split_once('@').map_or((written, None), |(r, m)| (r, Some(m)));
    let mut parts = rest.split('.').next()?.split(['_', '-']).peekable();
    let is_letters = |part: &str| part.bytes().all(|b| b.is_ascii_alphabetic());
    let language = parts.next().filter(|l| (2..=3).contains(&l.len()) && is_letters(l))?;
    let mut tag = language.to_ascii_lowercase();
    // A modifier names a script, or a variant of the language; `euro`, a currency, is neither.
    let script = match modifier {
        Some("latin") => Some("Latn"),
        Some("cyrillic") => Some("Cyrl"),
        Some("devanagari") => Some("Deva"),
        _ => None,
    };
    if let Some(written) = parts.next_if(|p| p.len() == 4 && is_letters(p)) {
        let (first, others) = written.split_at(1);
        tag = format!("{tag}-{}{}", first.to_ascii_uppercase(), others.to_ascii_lowercase());
    } else if let Some(script) = script {
        tag = format!("{tag}-{script}");
    }
    if let Some(region) = parts.next_if(|p| (p.len() == 2 && is_letters(p)) || (p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit()))) {
        tag = format!("{tag}-{}", region.to_ascii_uppercase());
    }
    if parts.next().is_some() {
        return None;
    }
    let variant = modifier.filter(|m| script.is_none() && (5..=8).contains(&m.len()) && m.bytes().all(|b| b.is_ascii_alphanumeric()));
    if let Some(variant) = variant {
        tag = format!("{tag}-{}", variant.to_ascii_lowercase());
    }
    Some(tag)
}

/// XML's text with its references (`&amp;`, `&#38;`) read; any other is kept as it is written.
fn unreferenced(mut text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    while let Some((before, after)) = text.split_once('&') {
        out.push_str(before);
        let read = after.split_once(';').and_then(|(name, rest)| Some((referenced(name)?, rest)));
        let (c, rest) = read.unwrap_or(('&', after));
        out.push(c);
        text = rest;
    }
    out + text
}

fn referenced(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let number = name.strip_prefix('#')?;
            let code = number.strip_prefix('x').map_or_else(|| number.parse(), |hex| u32::from_str_radix(hex, 16));
            char::from_u32(code.ok()?)
        }
    }
}

/// A folder of desktop entries.
#[derive(Clone, Debug)]
pub struct Folder {
    pub path: PathBuf,
    pub of: Owner,
}

/// Whose entries a folder has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Image,
    /// The person's own: any program of theirs can write there.
    Person,
    /// Those of the apps that are installed.
    Apps,
}

/// The app that brings an entry of [`Owner::Apps`]. Flatpak exports each as a link that it makes itself,
/// `../../../app/<id>/current/active/export/share/applications/<name>`, which says so before anything of the app's is
/// read. An entry that is no such link is not counted: today no installed app can put one there, and were Flatpak to
/// write another form, no app would lose an entry; only the bounds on a whole reading would be left.
fn app_of(file: &Path) -> Option<String> {
    let target = std::fs::read_link(file).ok()?;
    let mut names = target.iter().skip_while(|name| *name == "..");
    let id = names.next().filter(|name| *name == "app").and(names.next())?;
    names.next().filter(|name| *name == "current")?;
    Some(id.to_str()?.to_string())
}

/// Says once in this process that not all entries of `app` are there.
fn say_cut(app: &str) {
    static SAID: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    if SAID.lock().unwrap_or_else(PoisonError::into_inner).insert(app.to_string()) {
        let whose = if app.is_empty() { "the person's own folder of apps".to_string() } else { launch::printable(app) };
        eprintln!("kit: {whose} has more entries, or kinds of file in them, than one app may: the rest is left out");
    }
}

/// The installed apps, one for each id: the first folder that has an entry for an id decides for
/// it, and an entry that says it is removed leaves none. An id the image names is always the
/// image's entry (docs/proposals/app-names.md, 5.2), wherever its folder is in `folders`.
pub fn read_installed(folders: &[Folder], locale: &Locale) -> Vec<Entry> {
    let mut known: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    let mut names_left = MAX_NAMES;
    let mut files_left = MAX_FILES;
    let mut bytes_left = MAX_TOTAL_BYTES;
    // What each app may still have, by the folder and its id: an app installed twice is two.
    let mut shares: HashMap<(usize, String), Share> = HashMap::new();
    let (image, others): (Vec<&Folder>, Vec<&Folder>) = folders.iter().partition(|f| f.of == Owner::Image);
    for (n, folder) in image.into_iter().chain(others).enumerate() {
        // Folders still to be read: where, the id's part they give, how deep.
        let mut todo = vec![(folder.path.clone(), String::new(), 0)];
        while let Some((dir, prefix, depth)) = todo.pop() {
            let Ok(names) = std::fs::read_dir(&dir) else { continue };
            let mut items = Vec::new();
            for item in names.take(names_left) {
                names_left -= 1;
                let Ok(item) = item else { continue };
                let Ok(name) = item.file_name().into_string() else { continue };
                items.push((name, item));
            }
            items.sort_by(|(a, _), (b, _)| a.cmp(b));
            for (name, item) in items {
                if files_left == 0 || bytes_left == 0 {
                    return out;
                }
                let Ok(ty) = item.file_type() else { continue };
                if ty.is_dir() {
                    if depth + 1 < MAX_DEPTH {
                        todo.push((item.path(), format!("{prefix}{name}-"), depth + 1));
                    }
                    continue;
                }
                let Some(stem) = name.strip_suffix(".desktop").filter(|s| !s.is_empty()) else { continue };
                let id = format!("{prefix}{stem}");
                if known.contains(&id) {
                    continue;
                }
                let file = item.path();
                let app = match folder.of {
                    Owner::Image => None,
                    Owner::Person => Some((String::new(), THE_PERSON)),
                    Owner::Apps => app_of(&file).map(|app| (app, AN_APP)),
                };
                let mut share = app.map(|(app, whole)| (shares.entry((n, app.clone())).or_insert(whole), app));
                let mut most = MAX_FILE_BYTES;
                if let Some((share, app)) = &mut share {
                    if share.entries == 0 {
                        say_cut(app);
                        continue;
                    }
                    share.entries -= 1;
                    most = most.min(share.bytes);
                }
                files_left -= 1;
                let before = bytes_left;
                let read = read_within(&file, most, &mut bytes_left);
                if let Some((share, app)) = &mut share {
                    share.bytes = share.bytes.saturating_sub(before - bytes_left);
                    if read.is_err() && most < MAX_FILE_BYTES {
                        say_cut(app);
                    }
                }
                let Ok(bytes) = read else { continue };
                match parse_entry(&id, &file, folder.of == Owner::Image, &bytes, locale) {
                    Parsed::App(mut entry) => {
                        if let Some((share, app)) = share {
                            if entry.kinds.len() > share.kinds {
                                say_cut(&app);
                                entry.kinds.truncate(share.kinds);
                            }
                            share.kinds -= entry.kinds.len();
                        }
                        known.insert(id);
                        out.push(*entry);
                    }
                    Parsed::Removed => {
                        known.insert(id);
                    }
                    Parsed::NotAnApp => {}
                }
            }
        }
    }
    out
}

/// A regular file's bytes, if it holds at most `most` and what is `left` to read; what was read is
/// taken off `left`, kept or not. A link is followed (Flatpak's exports are links). It is looked at
/// before it is opened, since opening a device or a pipe can do something or wait; opened so that a
/// pipe put in its place meanwhile does not wait either; and looked at again once open. One that
/// grows while it is read is read to its bound and left out.
fn read_within(file: &Path, most: u64, left: &mut u64) -> io::Result<Vec<u8>> {
    let is_kept = |meta: Metadata| if meta.is_file() && meta.len() <= most { Ok(meta) } else { Err(io::Error::from(ErrorKind::InvalidData)) };
    is_kept(std::fs::metadata(file)?)?;
    let open = open_now(file)?;
    let mut out = Vec::with_capacity(is_kept(open.metadata()?)?.len() as usize);
    let most = most.min(*left);
    let read = open.take(most + 1).read_to_end(&mut out);
    *left = left.saturating_sub(out.len() as u64);
    read?;
    if out.len() as u64 <= most { Ok(out) } else { Err(ErrorKind::InvalidData.into()) }
}

/// Opens a file for reading without waiting for the other end of a pipe, nor taking a terminal.
pub(crate) fn open_now(file: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.read(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // O_NONBLOCK | O_NOCTTY, the same numbers on x86_64 and aarch64 (asm-generic/fcntl.h).
        options.custom_flags(0o4000 | 0o400);
    }
    options.open(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(text: &str) -> Entry {
        match parse_entry("org.example.App", Path::new("/a/org.example.App.desktop"), false, text.as_bytes(), &Locale::new("fr_CA.UTF-8")) {
            Parsed::App(e) => *e,
            other => panic!("{other:?}"),
        }
    }

    fn app(lines: &str) -> Entry {
        entry(&format!("[Desktop Entry]\nType=Application\nName=App\n{lines}"))
    }

    fn command(exec: &str) -> Result<Vec<String>, BadCommand> {
        app(&format!("Icon=its-icon\nExec={exec}\n")).command(&[b"/tmp/a b"]).map(|c| c.into_iter().map(|a| String::from_utf8(a).unwrap()).collect())
    }

    #[test]
    fn a_language_is_told_as_a_tag_or_not_at_all() {
        let cases = [
            ("fr", "fr"),
            ("pt_BR", "pt-BR"),
            ("pt-BR", "pt-BR"),
            ("zh_TW", "zh-TW"),
            ("zh-hant-hk", "zh-Hant-HK"),
            ("es_419", "es-419"),
            ("ast", "ast"),
            ("sr@latin", "sr-Latn"),
            ("sr_RS@latin", "sr-Latn-RS"),
            ("be@latin", "be-Latn"),
            ("uz@cyrillic", "uz-Cyrl"),
            ("ca@valencia", "ca-valencia"),
            ("ca_ES.UTF-8@valencia", "ca-ES-valencia"),
            ("de_DE@euro", "de-DE"),
        ];
        for (written, tag) in cases {
            assert_eq!(language_tag(written).as_deref(), Some(tag), "{written}");
        }
        for written in ["", "C", "C.UTF-8", "POSIX", "x-test", "e", "english", "fr_", "fr_BRA", "fr__FR", "fr_FR_x", "f1", "\u{e9}t", "@latin"] {
            assert_eq!(language_tag(written), None, "{written}");
        }
    }

    #[test]
    fn a_comment_says_its_language() {
        let xml = "<comment>Image</comment><comment xml:lang=\"sr@latin\">Slika</comment><comment xml:lang=\"zh_TW\">\u{5716}</comment><comment xml:lang=\"klingon\">x</comment>";
        let of = |locale: &str| comment(xml, &Locale::new(locale)).map(|t| (t.text, t.language));
        assert_eq!(of("sr_RS.UTF-8@latin"), Some(("Slika".into(), Some("sr-Latn".into()))));
        assert_eq!(of("zh_TW"), Some(("\u{5716}".into(), Some("zh-TW".into()))));
        assert_eq!(of("klingon"), Some(("x".into(), None)));
        assert_eq!(of("tr_TR"), Some(("Image".into(), None)));
    }

    /// The table that both readers of the word are held to: this function is theirs.
    #[test]
    fn the_word_is_read_in_its_own_part() {
        for yes in [
            "[Desktop Entry]\nX-Rouge-OpensReadOnly=true\n",
            "# a\n[Desktop Entry]\nName=a\nX-Rouge-OpensReadOnly = true \n[Desktop Action a]",
            "[Desktop Entry]\r\nX-Rouge-OpensReadOnly=true\r\n",
            "[Desktop Entry]\nX-Rouge-OpensReadOnly=false\nX-Rouge-OpensReadOnly=true",
            "[Desktop Entry]\nX-Flatpak=org.example.Viewer\nX-Flatpak-Tags=opens-read-only;\n",
            "[Desktop Entry]\nX-Flatpak-Tags = proprietary;opens-read-only;\nX-Flatpak=org.example.Viewer\n",
            "[Desktop Entry]\nX-Flatpak=org.example.Viewer\nX-Flatpak-Tags=opens-read-only",
            "[Desktop Entry]\nX-Flatpak=org.example.Viewer\nX-Flatpak-Tags=a\\\\;opens-read-only;",
        ] {
            assert!(opens_read_only(yes), "{yes}");
        }
        for no in [
            "",
            "X-Rouge-OpensReadOnly=true",
            "[Desktop Entry]\nX-Rouge-OpensReadOnly=false",
            "[Desktop Entry]\nX-Rouge-OpensReadOnly=1",
            "[Desktop Entry]\nX-Rouge-OpensReadOnly=True",
            "[Desktop Entry]\n X-Rouge-OpensReadOnly=true",
            "[Desktop Entry]\n#X-Rouge-OpensReadOnly=true",
            "[Desktop Entry]\nName=a\n[Desktop Action a]\nX-Rouge-OpensReadOnly=true",
            "[Desktop Action a]\nX-Rouge-OpensReadOnly=true",
            "[Desktop Entry]\nX-Flatpak-Tags=opens-read-only;",
            "[Desktop Entry]\nX-Flatpak=\nX-Flatpak-Tags=opens-read-only;",
            "[Desktop Entry]\nX-Flatpak=a\nX-Flatpak-Tags=opens-read-only-not;not-opens-read-only;",
            "[Desktop Entry]\nX-Flatpak=a\nX-Flatpak-Tags=a\\;opens-read-only;",
            "[Desktop Entry]\nX-Flatpak=a\nX-Flatpak-Tags=opens-read-only\\;a;",
            "[Desktop Entry]\nX-Flatpak=a\nX-Flatpak-Tags=a; opens-read-only;",
            "[Desktop Entry]\nX-Flatpak=a\nX-Other-Tags=opens-read-only;",
            "[Desktop Entry]\nX-Flatpak=a\n[Desktop Action a]\nX-Flatpak-Tags=opens-read-only;",
            "[Desktop Entry]\nX-Flatpak-Tags=opens-read-only;\n[Desktop Action a]\nX-Flatpak=a",
        ] {
            assert!(!opens_read_only(no), "{no}");
        }
    }

    #[test]
    fn only_a_flatpaks_word_holds_it_to_reading() {
        let held = |lines: &str| entry(&format!("[Desktop Entry]\nType=Application\nName=a\n{lines}\n")).read_only_app;
        assert_eq!(held("X-Flatpak=org.example.Viewer\nX-Rouge-OpensReadOnly=true").as_deref(), Some("org.example.Viewer"));
        assert_eq!(held("X-Flatpak=org.example.Viewer\nX-Flatpak-Tags=opens-read-only;").as_deref(), Some("org.example.Viewer"));
        for none in ["X-Flatpak=org.example.Editor", "X-Rouge-OpensReadOnly=true", "X-Flatpak=\nX-Rouge-OpensReadOnly=true", "X-Flatpak=org.example.Viewer\n[Desktop Action a]\nX-Rouge-OpensReadOnly=true"] {
            assert_eq!(held(none), None, "{none}");
        }
    }

    /// The file dialogs' backend says `Unreadable` of each of these, and gives reading only.
    #[test]
    fn a_flatpak_whose_entry_is_not_read_whole_is_held_to_reading() {
        let held = |more: &[u8]| {
            let text = [b"[Desktop Entry]\nType=Application\nName=a\nX-Flatpak=org.example.Editor\n".as_slice(), more].concat();
            match parse_entry("org.example.Editor", Path::new("/a.desktop"), false, &text, &Locale::new("C")) {
                Parsed::App(e) => e.read_only_app.is_some(),
                _ => panic!("an app"),
            }
        };
        assert!(!held(b"Comment=a\n"));
        assert!(held(b"Comment=\xff\n"));
        assert!(held(&vec![b'\n'; 300_000]));
    }

    #[test]
    fn an_entry_is_read_as_the_platform_reads_it() {
        let e = entry(
            "# a comment\n\n  [Desktop Entry]  \nType = Application\nName= Images \nName[fr]=Photos\nName[fr_CA]=Mes photos\nName[de]=Bilder\n\
             MimeType=image/PNG;image/jpeg; image/png;image/*;nonsense;;\nNoDisplay=true\nStartupWMClass=photos\nExec=photos %f\nX-Flatpak=org.example.App\n\
             DBusActivatable=true\nPath=/opt\n[Desktop Action New]\nName=Not this\nExec=other\nMimeType=text/plain;\n",
        );
        assert_eq!(e.name, "Mes photos");
        assert_eq!(e.kinds, ["image/png", "image/jpeg"], "lowercased, once each, no wildcard, no word that is not a kind");
        assert!(e.is_unlisted && e.is_flatpak && e.is_on_bus && !e.is_reached_on_bus());
        assert_eq!((e.wm_class.as_deref(), e.exec.as_deref(), e.dir.as_deref()), (Some("photos"), Some("photos %f"), Some("/opt")));
    }

    #[test]
    fn our_own_line_puts_an_app_on_the_bus_as_the_standard_one_does() {
        assert!(app("X-Rouge-OnBus=true\nExec=view").is_reached_on_bus());
        assert!(app("X-Rouge-OnBus=true\nDBusActivatable=false\nExec=view").is_reached_on_bus(), "either says so, in any order");
        assert!(!app("X-Rouge-OnBus=false\nExec=view").is_reached_on_bus());
        assert!(!app("X-Rouge-OnBus=true\nX-Flatpak=org.example.App\nExec=view").is_reached_on_bus());
    }

    #[test]
    fn what_is_not_an_apps_entry_is_left_out() {
        let parse = |t: &[u8]| parse_entry("a", Path::new("/a"), false, t, &Locale::default());
        assert_eq!(parse(b""), Parsed::NotAnApp);
        assert_eq!(parse(b"Type=Application\nName=No group\n"), Parsed::NotAnApp);
        assert_eq!(parse(b"[Other]\n[Desktop Entry]\nType=Application\n"), Parsed::NotAnApp, "the first group must be the entry's");
        assert_eq!(parse(b"[Desktop Entry]\nType=Link\nURL=https://example.org\n"), Parsed::NotAnApp);
        assert_eq!(parse(b"[Desktop Entry]\nName=No type\n"), Parsed::NotAnApp);
        assert_eq!(parse(b"[Desktop Entry]\nHidden=true\n"), Parsed::Removed, "a removal needs no more than that");
    }

    #[test]
    fn a_line_that_is_not_text_is_left_out_and_never_moves_a_group() {
        let e = |t: &[u8]| match parse_entry("a.b", Path::new("/a"), false, t, &Locale::default()) {
            Parsed::App(e) => *e,
            other => panic!("{other:?}"),
        };
        let read = e(b"[Desktop Entry]\nType=Application\nName=A\xff\nMimeType=a/b\0;\nExec=a %f\n[\xff]\nExec=b %f\nHidden=true\n");
        assert_eq!((read.name.as_str(), read.exec.as_deref(), read.kinds.len()), ("a.b", Some("a %f"), 0));
    }

    #[test]
    fn names_are_cleaned_and_cut() {
        assert_eq!(app("Name=\u{202e}Fi\\nles\u{7}\u{2028}").name, "Files");
        assert_eq!(app(&format!("Name={}", "é".repeat(200))).name.chars().count(), MAX_NAME_CHARS);
        assert_eq!(app("Name=\u{202e}  ").name, "org.example.App", "nothing left: the id");
    }

    #[test]
    fn languages_are_tried_best_first() {
        assert_eq!(Locale::new("sr_RS.UTF-8@latin").0, ["sr_RS@latin", "sr_RS", "sr@latin", "sr"]);
        assert_eq!(Locale::new("fr").0, ["fr"]);
        for none in ["", "C", "C.UTF-8", "POSIX"] {
            assert!(Locale::new(none).0.is_empty(), "{none}");
        }
    }

    #[test]
    fn a_command_line_is_made_into_arguments() {
        let ok = |exec: &str, args: &[&str]| assert_eq!(command(exec).unwrap(), args, "{exec}");
        ok("view %f", &["view", "/tmp/a b"]);
        ok("view  --new %F", &["view", "--new", "/tmp/a b"]);
        ok("view --file=%f", &["view", "--file=/tmp/a b"]);
        ok("view %u", &["view", "file:///tmp/a%20b"]);
        ok("view %i --title %c %U", &["view", "--icon", "its-icon", "--title", "App", "file:///tmp/a%20b"]);
        ok("view %k %f", &["view", "/a/org.example.App.desktop", "/tmp/a b"]);
        ok("view %d%m 100%% %f", &["view", "100%", "/tmp/a b"]);
        ok("view -o%u", &["view", "-ofile:///tmp/a%20b"]);
        ok("view --title=%c--%f", &["view", "--title=App--/tmp/a b"]);
        ok(r#""/opt/My App/view" "a \"b\" \$c \\\\ \d" '' 'x "y"' z\\ z %f"#, &["/opt/My App/view", r#"a "b" $c \ \d"#, "", r#"x "y""#, "z z", "/tmp/a b"]);
        ok(
            "/usr/bin/flatpak run --command=view --file-forwarding org.example.App @@u %U @@",
            &["/usr/bin/flatpak", "run", "--command=view", "--file-forwarding", "org.example.App", "@@u", "file:///tmp/a%20b", "@@"],
        );
        // A shell that passes the name on, or runs a script with it; and a `-c` with no shell.
        ok(r#"sh -c 'view "$1"' sh %f"#, &["sh", "-c", r#"view "$1""#, "sh", "/tmp/a b"]);
        ok("bash -e /opt/view --file=%f", &["bash", "-e", "/opt/view", "--file=/tmp/a b"]);
        ok("sh /opt/view -o%f", &["sh", "/opt/view", "-o/tmp/a b"]);
        ok("view -c %f", &["view", "-c", "/tmp/a b"]);
        ok("/usr/bin/flatpak run --command=view org.example.App -c @@ %f @@", &["/usr/bin/flatpak", "run", "--command=view", "org.example.App", "-c", "@@", "/tmp/a b", "@@"]);
        ok("flatpak run --command=sh org.example.App /app/view @@ %f @@", &["flatpak", "run", "--command=sh", "org.example.App", "/app/view", "@@", "/tmp/a b", "@@"]);
        // Nothing here is a shell's: what would be its signs are words like any other.
        ok("view $HOME ; rm > x | y `z` & %f", &["view", "$HOME", ";", "rm", ">", "x", "|", "y", "`z`", "&", "/tmp/a b"]);
    }

    #[test]
    fn a_command_line_with_no_file_starts_the_app_alone() {
        let ok = |exec: &str, args: &[&str]| {
            let args: Vec<_> = args.iter().map(|a| a.as_bytes().to_vec()).collect();
            assert_eq!(app(&format!("Exec={exec}")).command(&[]).unwrap(), args, "{exec}");
        };
        ok("view", &["view"]);
        ok("view --new %F", &["view", "--new"]);
        ok("view --file=%f -o%u --title=%c %U", &["view", "--title=App"]);
        ok("/usr/bin/flatpak run --file-forwarding org.example.App @@u %U @@", &["/usr/bin/flatpak", "run", "--file-forwarding", "org.example.App", "@@u", "@@"]);
        // None of these is given a file. With none there is nothing to be careful of.
        ok("sh -c %f", &["sh", "-c"]);
        ok("sh -c 'view '%f", &["sh", "-c", "view "]);
        ok(r#"sh -c "view %U 100%%""#, &["sh", "-c", "view  100%"]);
        ok("view %f %f", &["view"]);
        for (exec, why) in [("", BadCommand::None), ("%f", BadCommand::BadCode), ("view 'a", BadCommand::Malformed), ("view %x", BadCommand::BadCode), ("view 50%", BadCommand::BadCode)] {
            assert_eq!(app(&format!("Exec={exec}")).command(&[]), Err(why), "{exec}");
        }
    }

    #[test]
    fn a_program_is_known_also_when_its_line_takes_no_file() {
        let program = |exec: &str| app(&format!("Exec={exec}")).program();
        for (exec, name) in [("view", "view"), ("view \"%f\"", "view"), ("'/opt/My App/view' %x", "/opt/My App/view"), ("100%% %f", "100%")] {
            assert_eq!(program(exec).as_deref(), Some(name), "{exec}");
        }
        for exec in ["", "%f", "a%f", "'%'% %f", "'' %f", "view 'a"] {
            assert_eq!(program(exec), None, "{exec}");
        }
    }

    #[test]
    fn a_command_line_that_cannot_be_trusted_with_a_file_is_refused() {
        for (exec, why) in [
            (r#"sh -c "view %f""#, BadCommand::BadCode),
            // Alone in its word, and what a shell runs.
            ("sh -c %f", BadCommand::BadCode),
            ("/usr/bin/bash -e -lc -- %f", BadCommand::BadCode),
            ("env A=b dash -c %u", BadCommand::BadCode),
            ("bash -o pipefail -c %f", BadCommand::BadCode),
            ("fish --command=%f", BadCommand::BadCode),
            ("fish -c%f", BadCommand::BadCode),
            ("/usr/bin/flatpak run --branch=stable --command=sh --file-forwarding org.example.App -c @@ %f @@", BadCommand::BadCode),
            ("sh -c 'view %f'", BadCommand::BadCode),
            (r"view \%f", BadCommand::BadCode),
            // A place for the file inside a word, where another program could read it as its own.
            ("sh -c 'view '%f", BadCommand::BadCode),
            (r#"sh -c "view "%f"#, BadCommand::BadCode),
            (r"sh -c view\ %f", BadCommand::BadCode),
            ("sh -c view;%f", BadCommand::BadCode),
            ("view a%f", BadCommand::BadCode),
            ("view %fa", BadCommand::BadCode),
            ("view %f%c", BadCommand::BadCode),
            ("view file:%f", BadCommand::BadCode),
            ("view --file=%f.bak", BadCommand::BadCode),
            ("view --files=%F", BadCommand::BadCode),
            ("view -o%U", BadCommand::BadCode),
            ("view --file='a b'%f", BadCommand::BadCode),
            ("view '-e a='%f", BadCommand::BadCode),
            // Half in quotes, or wholly: `%%` as any other.
            ("view %'f'", BadCommand::BadCode),
            (r"view %\f", BadCommand::BadCode),
            ("view '%'f", BadCommand::BadCode),
            ("view --title '%c' %f", BadCommand::BadCode),
            ("view '100%%' %f", BadCommand::BadCode),
            ("view '%i' %f", BadCommand::BadCode),
            ("view %x %f", BadCommand::BadCode),
            ("view %f %", BadCommand::BadCode),
            ("%f", BadCommand::BadCode),
            ("%u --view", BadCommand::BadCode),
            ("/opt%f %f", BadCommand::BadCode),
            ("%d %f", BadCommand::BadCode),
            ("view", BadCommand::NoPlace),
            ("view %f %u", BadCommand::NoPlace),
            ("view \"%", BadCommand::Malformed),
            ("view 'a %f", BadCommand::Malformed),
            (r"view %f \\", BadCommand::Malformed),
            ("'' %f", BadCommand::Malformed),
            ("%i %f", BadCommand::BadCode),
        ] {
            assert_eq!(command(exec), Err(why), "{exec}");
        }
        assert_eq!(app("").command(&[b"/a"]), Err(BadCommand::None));
        assert!(!app("Terminal=true\nExec=view %f").takes_files());
        assert!(!app("DBusActivatable=true\nX-Flatpak=org.example.App\nExec=view").takes_files(), "a Flatpak goes by its command line only");
    }

    #[test]
    fn arguments_are_as_many_and_as_long_as_they_may_be_and_no_more() {
        // The last word, the icon's two and a long icon are held to the limits as all others.
        let of = |more: usize, end: &str| command(&format!("{}{end}", "a ".repeat(more)));
        assert_eq!(of(MAX_ARGS - 1, "%f").unwrap().len(), MAX_ARGS);
        assert_eq!(of(MAX_ARGS, "%f"), Err(BadCommand::Malformed));
        assert_eq!(of(MAX_ARGS - 3, "%f %i").unwrap().len(), MAX_ARGS);
        assert_eq!(of(MAX_ARGS - 2, "%f %i"), Err(BadCommand::Malformed));
        assert_eq!(words(&"a ".repeat(MAX_ARGS)).unwrap().len(), MAX_ARGS);
        assert_eq!(words(&format!("{}a", "a ".repeat(MAX_ARGS))), Err(BadCommand::Malformed));
        let icon = |n: usize| app(&format!("Icon={}\nExec=view %i %f", "i".repeat(n))).command(&[b"/a"]).map(|a| a[2].len());
        assert_eq!((icon(MAX_ARG_BYTES), icon(MAX_ARG_BYTES + 1)), (Ok(MAX_ARG_BYTES), Err(BadCommand::Malformed)));
        assert_eq!(command(&format!("view %f {}", "a".repeat(MAX_ARG_BYTES + 1))), Err(BadCommand::Malformed));
    }

    #[test]
    fn several_files_are_one_argument_each_in_their_order() {
        let of = |exec: &str, files: &[&[u8]]| {
            app(&format!("Exec={exec}")).command(files).map(|c| c.into_iter().map(|a| String::from_utf8(a).unwrap()).collect::<Vec<_>>())
        };
        let three: [&[u8]; 3] = [b"/c d", b"/a", b"/b%"];
        assert_eq!(of("view --new %F --end", &three).unwrap(), ["view", "--new", "/c d", "/a", "/b%", "--end"]);
        assert_eq!(of("view @@u %U @@", &three).unwrap(), ["view", "@@u", "file:///c%20d", "file:///a", "file:///b%25", "@@"]);
        for one in ["view %f", "view %u", "view --file=%f"] {
            assert_eq!(of(one, &three), Err(BadCommand::TakesOne), "{one}");
            assert!(of(one, &three[..1]).is_ok() && !app(&format!("Exec={one}")).takes_several());
        }
        assert!(app("Exec=view %F").takes_several() && app("Exec=view %U").takes_several());
        assert_eq!(of("sh -c %F", &three), Err(BadCommand::BadCode), "a shell would run the first");
        // The files after the first are not held to the line's own limit.
        let line = format!("{}%F", "a ".repeat(MAX_ARGS - 1));
        assert_eq!(of(&line, &[b"/".as_slice(); 256]).unwrap().len(), MAX_ARGS + 255);
        assert_eq!(of(&format!("a {line}"), &[b"/".as_slice(); 256]), Err(BadCommand::Malformed));
    }

    #[test]
    fn a_name_that_is_not_text_keeps_its_bytes() {
        let e = app("Exec=view %f");
        assert_eq!(e.command(&[b"/tmp/\xff\xfe"]).unwrap()[1], b"/tmp/\xff\xfe");
        assert_eq!(app("Exec=view %u").command(&[b"/tmp/\xff%"]).unwrap()[1], b"file:///tmp/%FF%25");
    }

    #[test]
    fn a_list_gives_its_default_group_only() {
        let d = Defaults::parse(
            b"[Added Associations]\nimage/png=added.desktop;\n[Default Applications]\nimage/png=a.desktop;b.desktop;\nIMAGE/GIF = c.desktop\nimage/*=d.desktop\nimage/x-none=;;\n[Removed Associations]\nimage/bmp=e.desktop\n",
        );
        assert_eq!(d.for_kind("image/png"), ["a.desktop", "b.desktop"]);
        assert_eq!(d.for_kind("image/gif"), ["c.desktop"]);
        for none in ["image/*", "image/x-none", "image/bmp", "text/plain"] {
            assert!(d.for_kind(none).is_empty(), "{none}");
        }
    }

    #[test]
    fn a_line_that_cannot_be_read_names_something_still() {
        let d = Defaults::parse(b"[Default Applications]\na/word=nothing\na/bytes=\xff.desktop;b.desktop\na/nul=c\0.desktop\n");
        for (kind, name) in [("a/word", "nothing"), ("a/bytes", "\u{fffd}.desktop"), ("a/nul", "c\u{fffd}.desktop")] {
            assert_eq!(d.for_kind(kind)[0], name);
        }
    }
}
