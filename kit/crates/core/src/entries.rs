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
//! - all folders together, at most [`MAX_FILES`] names are looked at and [`MAX_TOTAL_BYTES`] read,
//!   the image's folder first, so that nothing in the person's can keep an app of the image out;
//! - a folder reached by a link is not entered, nor one deeper than [`MAX_DEPTH`].
//!
//! What a disk that never answers costs is the caller's to bound (crate::stuck).

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::opens;

/// The most one file may hold. The longest entries, with a name in every language, are about a
/// tenth of it.
pub const MAX_FILE_BYTES: u64 = 512 * 1024;
/// The most names looked at in all the folders of a reading, whatever they are.
pub const MAX_FILES: usize = 8192;
/// The most read in all the files of a reading.
pub const MAX_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
/// How deep a folder may be under `applications`: its parts are joined with `-` in an entry's id.
pub const MAX_DEPTH: usize = 4;
/// The most kinds kept of one entry, and apps of one line of a list.
pub const MAX_KINDS: usize = 1024;
/// The most characters of an app's name.
pub const MAX_NAME_CHARS: usize = 64;
/// The most arguments a command line may make.
pub const MAX_ARGS: usize = 256;
/// The most bytes one argument may come to, its codes filled in (what the system takes).
pub const MAX_ARG_BYTES: usize = 128 * 1024;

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
    /// Kept out of the lists of apps (`NoDisplay`). It may still open files.
    pub is_unlisted: bool,
    /// Reached on the session bus (`DBusActivatable`).
    pub is_on_bus: bool,
    /// A Flatpak's (`X-Flatpak`, which Flatpak writes as it exports an entry).
    pub is_flatpak: bool,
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

    /// How good a language is, 0 the best; None for one not looked for.
    fn rank(&self, language: &str) -> Option<usize> {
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
fn one_kind(s: &str) -> Option<String> {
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
            "DBusActivatable" => e.is_on_bus = is_true(value),
            "X-Flatpak" => e.is_flatpak = !value.is_empty(),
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
    if is_removed {
        return Parsed::Removed;
    }
    if kind != "Application" {
        return Parsed::NotAnApp;
    }
    e.name = name.map(|(_, v)| clean(&unescape(v))).filter(|n| !n.is_empty()).unwrap_or_else(|| clean(id));
    Parsed::App(Box::new(e))
}

/// Why a command line cannot be made into arguments for a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadCommand {
    /// The entry has none, or an empty one.
    None,
    /// A quote left open, a backslash at the end, more than [`MAX_ARGS`] arguments, or one of
    /// more than [`MAX_ARG_BYTES`].
    Malformed,
    /// A field code that is not one, or one inside quotes: `sh -c "view %f"` would have the shell
    /// read the file's name as a command. Or one in the program's own word, where the file itself
    /// could be what is run.
    BadCode,
    /// No place for a file (`%f`, `%F`, `%u`, `%U`), or more than one.
    NoPlace,
}

impl Entry {
    /// The entry's command line for the file at `path`, as arguments: the program first, each
    /// argument's bytes as they are passed. Quotes and backslashes are read as the specification
    /// and the platform's reader have them; nothing else has a meaning, `$`, `;` and `>` included.
    pub fn command(&self, path: &[u8]) -> Result<Vec<Vec<u8>>, BadCommand> {
        let line = self.exec.as_deref().ok_or(BadCommand::None)?;
        let mut out: Vec<Vec<u8>> = Vec::new();
        let mut places = 0;
        for word in words(line)? {
            // `%i` alone is two arguments, or none.
            if let [(b'%', false), (b'i', false)] = word[..] {
                if out.is_empty() {
                    return Err(BadCommand::BadCode);
                }
                if let Some(icon) = &self.icon {
                    out.extend([b"--icon".to_vec(), icon.clone().into_bytes()]);
                }
                continue;
            }
            let mut arg = Vec::with_capacity(word.len());
            let mut had_code = false;
            let mut letters = word.iter();
            while let Some(&(b, is_quoted)) = letters.next() {
                if arg.len() > MAX_ARG_BYTES {
                    return Err(BadCommand::Malformed);
                }
                if b != b'%' {
                    arg.push(b);
                    continue;
                }
                let Some(&(code, _)) = letters.next() else { return Err(BadCommand::BadCode) };
                if code == b'%' {
                    arg.push(b'%');
                    continue;
                }
                if is_quoted {
                    return Err(BadCommand::BadCode);
                }
                had_code = true;
                match code {
                    b'f' | b'F' => {
                        places += 1;
                        arg.extend_from_slice(path);
                    }
                    b'u' | b'U' => {
                        places += 1;
                        arg.extend_from_slice(file_uri(path).as_bytes());
                    }
                    b'c' => arg.extend_from_slice(self.name.as_bytes()),
                    b'k' => arg.extend_from_slice(self.file.as_os_str().as_encoded_bytes()),
                    // Of older specifications, to be taken out.
                    b'd' | b'D' | b'n' | b'N' | b'v' | b'm' => {}
                    _ => return Err(BadCommand::BadCode),
                }
            }
            if had_code && out.is_empty() {
                return Err(BadCommand::BadCode);
            }
            // A word that was only a code with nothing to say is no argument.
            if !(had_code && arg.is_empty()) {
                out.push(arg);
            }
            if out.len() > MAX_ARGS {
                return Err(BadCommand::Malformed);
            }
        }
        match out.first() {
            None => return Err(BadCommand::None),
            Some(program) if program.is_empty() => return Err(BadCommand::Malformed),
            Some(_) => {}
        }
        if places == 1 { Ok(out) } else { Err(BadCommand::NoPlace) }
    }

    /// Whether the entry can be handed a file at all: on the bus, or by a command line with a place
    /// for one. An app that needs a terminal cannot, until there is one to start it in.
    pub fn takes_files(&self) -> bool {
        self.is_reached_on_bus() || (!self.needs_terminal && self.command(b"/").is_ok())
    }

    /// Whether files go to it on the session bus. A Flatpak's never do: it would be given a path
    /// that its sandbox cannot see, where its command line has its files passed on to it.
    pub fn is_reached_on_bus(&self) -> bool {
        self.is_on_bus && !self.is_flatpak
    }
}

/// One byte of a command line's word, and whether it was quoted.
type Letter = (u8, bool);

/// A command line's words, their quotes taken off.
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
    Ok(out)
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

/// A list of default apps (`mimeapps.list`): for each kind, the ids of its line, first best.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Defaults(HashMap<String, Vec<String>>);

impl Defaults {
    /// From the list's bytes: its `[Default Applications]` only. An association someone added is
    /// no proof that an app opens a kind, and is not read.
    pub fn parse(bytes: &[u8]) -> Defaults {
        let mut out = HashMap::new();
        for (kind, apps) in keys(bytes, DEFAULTS).0 {
            let ids: Vec<String> = apps.split(';').filter_map(|a| a.trim_ascii().strip_suffix(".desktop")).filter(|a| !a.is_empty()).take(MAX_KINDS).map(str::to_string).collect();
            if let Some(kind) = one_kind(kind)
                && !ids.is_empty()
            {
                out.insert(kind, ids);
            }
        }
        Defaults(out)
    }

    /// The list in `file`; an empty one when there is none, or it cannot be read within bounds.
    pub fn read(file: &Path) -> Defaults {
        read_within(file, MAX_FILE_BYTES).map(|b| Defaults::parse(&b)).unwrap_or_default()
    }

    /// The ids named for `kind`; none is an empty list.
    pub fn for_kind(&self, kind: &str) -> &[String] {
        self.0.get(kind).map_or(&[], Vec::as_slice)
    }
}

/// A folder of desktop entries.
#[derive(Clone, Debug)]
pub struct Folder {
    pub path: PathBuf,
    pub is_image: bool,
}

/// The installed apps, one for each id: the first folder that has an entry for an id decides for
/// it, and an entry that says it is removed leaves none. An id the image names is always the
/// image's entry (docs/proposals/app-names.md, 5.2), wherever its folder is in `folders`.
pub fn read_installed(folders: &[Folder], locale: &Locale) -> Vec<Entry> {
    let mut known: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    let mut files_left = MAX_FILES;
    let mut bytes_left = MAX_TOTAL_BYTES;
    let (image, others): (Vec<&Folder>, Vec<&Folder>) = folders.iter().partition(|f| f.is_image);
    for folder in image.into_iter().chain(others) {
        // Folders still to be read: where, the id's part they give, how deep.
        let mut todo = vec![(folder.path.clone(), String::new(), 0)];
        while let Some((dir, prefix, depth)) = todo.pop() {
            let Ok(names) = std::fs::read_dir(&dir) else { continue };
            for item in names {
                if files_left == 0 {
                    return out;
                }
                files_left -= 1;
                let Ok(item) = item else { continue };
                let Ok(name) = item.file_name().into_string() else { continue };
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
                let Some(bytes) = read_within(&file, MAX_FILE_BYTES.min(bytes_left)) else { continue };
                bytes_left -= bytes.len() as u64;
                match parse_entry(&id, &file, folder.is_image, &bytes, locale) {
                    Parsed::App(entry) => {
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

/// A regular file's bytes, if it holds at most `most`. A link is followed (Flatpak's exports are
/// links). It is looked at before it is opened, since opening a device or a pipe can do something
/// or wait; opened so that a pipe put in its place meanwhile does not wait either; and looked at
/// again once open. One that grows while it is read is read to `most` and left out.
pub(crate) fn read_within(file: &Path, most: u64) -> Option<Vec<u8>> {
    if !std::fs::metadata(file).ok()?.is_file() {
        return None;
    }
    let open = open_now(file).ok()?;
    let meta = open.metadata().ok()?;
    if !meta.is_file() || meta.len() > most {
        return None;
    }
    let mut out = Vec::with_capacity(meta.len() as usize);
    open.take(most + 1).read_to_end(&mut out).ok()?;
    (out.len() as u64 <= most).then_some(out)
}

/// Opens a file for reading without waiting for the other end of a pipe, nor taking a terminal.
pub(crate) fn open_now(file: &Path) -> std::io::Result<File> {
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
        app(&format!("Icon=its-icon\nExec={exec}\n")).command(b"/tmp/a b").map(|c| c.into_iter().map(|a| String::from_utf8(a).unwrap()).collect())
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
        ok(r#""/opt/My App/view" "a \"b\" \$c \\\\ \d" '' 'x "y"' z\\ z %f"#, &["/opt/My App/view", r#"a "b" $c \ \d"#, "", r#"x "y""#, "z z", "/tmp/a b"]);
        ok(
            "/usr/bin/flatpak run --command=view --file-forwarding org.example.App @@u %U @@",
            &["/usr/bin/flatpak", "run", "--command=view", "--file-forwarding", "org.example.App", "@@u", "file:///tmp/a%20b", "@@"],
        );
        // Nothing here is a shell's: what would be its signs are words like any other.
        ok("view $HOME ; rm > x | y `z` & %f", &["view", "$HOME", ";", "rm", ">", "x", "|", "y", "`z`", "&", "/tmp/a b"]);
    }

    #[test]
    fn a_command_line_that_cannot_be_trusted_with_a_file_is_refused() {
        for (exec, why) in [
            (r#"sh -c "view %f""#, BadCommand::BadCode),
            ("sh -c 'view %f'", BadCommand::BadCode),
            (r"view \%f", BadCommand::BadCode),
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
        assert_eq!(app("").command(b"/a"), Err(BadCommand::None));
        assert_eq!(command(&format!("{}%f", "a ".repeat(MAX_ARGS + 1))), Err(BadCommand::Malformed));
        assert!(!app("Terminal=true\nExec=view %f").takes_files());
        assert!(!app("DBusActivatable=true\nX-Flatpak=org.example.App\nExec=view").takes_files(), "a Flatpak goes by its command line only");
    }

    #[test]
    fn a_name_that_is_not_text_keeps_its_bytes() {
        let e = app("Exec=view %f");
        assert_eq!(e.command(b"/tmp/\xff\xfe").unwrap()[1], b"/tmp/\xff\xfe");
        assert_eq!(app("Exec=view %u").command(b"/tmp/\xff%").unwrap()[1], b"file:///tmp/%FF%25");
    }

    #[test]
    fn a_list_gives_its_default_group_only() {
        let d = Defaults::parse(
            b"[Added Associations]\nimage/png=added.desktop;\n[Default Applications]\nimage/png=a.desktop;b.desktop;\nIMAGE/GIF = c.desktop\nimage/*=d.desktop\nimage/webp=nothing\n[Removed Associations]\nimage/bmp=e.desktop\n",
        );
        assert_eq!(d.for_kind("image/png"), ["a", "b"]);
        assert_eq!(d.for_kind("image/gif"), ["c"]);
        for none in ["image/*", "image/webp", "image/bmp", "text/plain"] {
            assert!(d.for_kind(none).is_empty(), "{none}");
        }
    }
}
