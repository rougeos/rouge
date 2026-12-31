//! The shell's pieces from folders (README, "The shell's pieces from
//! folders"): one file `NAME.shell` a piece, `key = value` lines, read once
//! at start from the image's folder, then the machine's.
//!
//! Every check and every read goes through one open descriptor: the folder
//! is opened with `O_NOFOLLOW` and checked with `fstat`, each file is opened
//! from it with `openat(O_NOFOLLOW | O_NONBLOCK)`, checked with `fstat`,
//! and read from that same descriptor, at most `MAX_FILE` + 1 bytes. So no
//! symbolic link is followed, nothing changes between the check and the
//! read, and a pipe or a file that lies about its size cannot hang the
//! compositor or fill its memory.

use std::{
    collections::BTreeMap,
    ffi::{CStr, CString, OsStr},
    io::Read,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{ffi::OsStrExt, fs::MetadataExt},
    },
    path::{Path, PathBuf},
};

use crate::shell::ShellProc;

/// The default folders, lowest first; both root's.
pub const DEFAULT_FOLDERS: [&str; 2] = ["/usr/share/rouge/shell.d", "/etc/rouge/shell.d"];

const MAX_FILE: usize = 4096;
const DEFAULT_ORDER: u32 = 500;
const MAX_ORDER: u32 = 999;
/// The longest namespace of a surface that a file names.
const MAX_NAMESPACE: usize = 128;

/// Whether a folder or file of the default folders, or the program a piece
/// names, may be trusted: owned by root and writable by nobody else.
pub fn trusted(uid: u32, mode: u32) -> Result<(), &'static str> {
    if uid != 0 {
        return Err("not owned by root");
    }
    if mode & 0o022 != 0 {
        return Err("writable by others than root");
    }
    Ok(())
}

/// The verdict on the program a piece names, from what is known of its
/// resolved file: a regular file, root's in strict mode, and executable by
/// this user (`access(X_OK)`, not "an execute bit").
pub fn program_verdict(is_file: bool, uid: u32, mode: u32, executable: bool, strict: bool) -> Result<(), &'static str> {
    if !is_file {
        return Err("not a regular file");
    }
    if strict {
        trusted(uid, mode)?;
    }
    if !executable {
        return Err("not executable by this user");
    }
    Ok(())
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Blanks are spaces and tabs, nothing else.
fn is_blank(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// What a piece's file declares.
#[derive(Debug, PartialEq)]
pub struct Decl {
    pub order: u32,
    pub argv: Vec<String>,
    /// `reserves = yes`: the piece keeps space from windows (an exclusive
    /// zone), so READY=1 waits for that zone (shell.rs; T351).
    pub reserves: bool,
    /// `zones = com.example.Shell.menu-bar com.example.Shell.dock`: the
    /// namespaces of the layer surfaces of its that keep that space, so
    /// READY=1 waits for the zone of each (shell.rs; T780). Empty: the file
    /// does not say which, and the first zone counts. Needs `reserves = yes`.
    pub zones: Vec<String>,
    /// `shows = no`: the piece makes no surface (a service that only
    /// listens), so READY=1 does not wait for it (shell.rs; T1505). Cannot be
    /// with `reserves = yes` or a `launcher`, which are surfaces of its.
    pub shows: bool,
    /// `feed = yes`: the piece is handed the focused window's feed (feed.rs;
    /// T431). Only a piece that shows it asks.
    pub feed: bool,
    /// `keys = system`: the piece is told on its feed of the system keys the
    /// compositor keeps (volume, brightness, the keyboard's light, the media
    /// keys) and of Caps Lock's state (feed.rs; T555). Needs `feed = yes`.
    pub keys: bool,
    /// `awake = yes`: the piece is told on its feed which apps keep the screen
    /// on, and says there which one the person stops (awake.rs; T868). Needs
    /// `feed = yes`.
    pub awake: bool,
    /// `apps = yes`: the piece is told on its feed how each of the person's
    /// apps is, and may have it asked or a program ended there (apps.rs; T662).
    /// Needs `feed = yes`.
    pub apps: bool,
    /// `restores = yes`: the piece is told on its feed which apps of the last
    /// session it is to start, and says there what the person wants of them
    /// (restore.rs; T426). Needs `feed = yes`.
    pub restores: bool,
    /// `app_menus = yes`: the piece is told on its feed where the menus of the
    /// window in front are, and whose window it is, and says there that the
    /// person chose an item (app_menus.rs; T741). Needs `feed = yes`.
    pub app_menus: bool,
    /// `may_lock = yes`: the piece may ask on its feed for the screen to be
    /// locked, and is told there whether it can be (feed.rs; T1516). Needs
    /// `feed = yes`.
    pub may_lock: bool,
    /// `launcher = com.example.Shell.launcher`: the namespace of the layer
    /// surface of its that is kept off the screen and shown at the launcher's
    /// key (launcher.rs; T972). Needs `feed = yes`.
    pub launcher: Option<String>,
    /// `switcher = com.example.Shell.switcher`: the namespace of the layer surface of its that
    /// shows the apps while one is chosen (switcher_row.rs; T2208). Needs `feed = yes`.
    pub switcher: Option<String>,
    /// `words = com.example.Shell.words`: the namespace of the layer surface of its that shows the
    /// words that a typing method offers (word_list.rs; T1922). It is told what the person is typing
    /// then. Needs `feed = yes`.
    pub words: Option<String>,
    /// `dock = com.example.Shell.dock`: the piece is told on its feed of the person's windows, and
    /// brings one forward at their press; this is the namespace of the layer surface of its that
    /// shows them (dock.rs; T2390). Needs `feed = yes`.
    pub dock: Option<String>,
    /// `area = com.example.Shell.column`: the piece may have the end edge of the
    /// desktop's area moved in, on its feed, and this is the namespace of the layer
    /// surface of its that lies beside it (edge.rs; T1731). It also says there
    /// whether motion is reduced. Needs `feed = yes`.
    pub area: Option<String>,
    /// `questions = com.example.Shell.question`: the piece draws the system's questions, and this
    /// is the namespace of the layer surface of its that shows them (questions.rs; T1734). Needs
    /// `feed = yes`.
    pub questions: Option<String>,
    /// `banners = com.example.Shell.banners`: the namespace of the layer surface of its that shows
    /// notifications as they come. The key that goes to what waits gives it the keyboard, and the
    /// piece is told on its feed where that key went (waiting_key.rs; T2431). Needs `feed = yes`.
    pub banners: Option<String>,
    /// `memory = com.example.Shell.memory`: the piece asks the person about the apps that are paused as
    /// memory runs out, and this is the namespace of the layer surface of its that does (paused.rs;
    /// T1485). Needs `feed = yes`.
    pub memory: Option<String>,
    /// `ends = yes`: the piece may order on its feed that the other windows be
    /// asked to close before a session ends (closing.rs).
    pub ends: bool,
    /// `menu = com.example.Shell.menu-bar`: the namespace of the layer surface
    /// of its that is given the keyboard at the menu's key, to open its menu
    /// with (menu_key.rs; T2200).
    pub menu: Option<String>,
    /// `lock = yes`: the piece draws the locked screen, on a line of its own
    /// (lock_program.rs; T2218). It has nothing else to do with the desktop: no
    /// feed, no space of it, and nothing that says so.
    pub lock: bool,
    /// `personal_setup = yes`: the piece asks a new person for their theme, wallpaper and accent before
    /// the desktop (personal_setup.rs; T2946). It is started only while that is due.
    pub personal_setup: bool,
}

/// Whether `value` can be a layer surface's namespace, as `key` gives it.
fn check_namespace(key: &str, value: &str) -> Result<(), String> {
    if value.is_empty() || value.len() > MAX_NAMESPACE || !value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_')) {
        return Err(format!("`{key}` must be a surface's namespace (letters, digits, `.`, `-` and `_`, at most {MAX_NAMESPACE}), not `{value}`"));
    }
    Ok(())
}

/// A piece's file, parsed: `None` if it is empty (only blanks and line
/// ends), which removes the piece. The program is not checked here.
pub fn parse_text(text: &str) -> Result<Option<Decl>, String> {
    if text.chars().all(|c| is_blank(c) || c == '\n') {
        return Ok(None);
    }
    let (mut command, mut order, mut reserves, mut shows, mut feed, mut keys, mut awake, mut apps, mut restores, mut app_menus, mut may_lock, mut launcher, mut switcher, mut words, mut area, mut questions, mut banners, mut memory, mut menu, mut lock, mut ends, mut zones, mut dock, mut personal_setup) =
        (None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None);
    for (n, line) in text.split('\n').enumerate() {
        let line = line.trim_matches(is_blank);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {}: not `key = value`", n + 1));
        };
        let (key, value) = (key.trim_matches(is_blank), value.trim_matches(is_blank));
        let slot = match key {
            "command" => &mut command,
            "order" => &mut order,
            "reserves" => &mut reserves,
            "zones" => &mut zones,
            "shows" => &mut shows,
            "feed" => &mut feed,
            "keys" => &mut keys,
            "awake" => &mut awake,
            "apps" => &mut apps,
            "restores" => &mut restores,
            "app_menus" => &mut app_menus,
            "may_lock" => &mut may_lock,
            "launcher" => &mut launcher,
            "switcher" => &mut switcher,
            "words" => &mut words,
            "dock" => &mut dock,
            "area" => &mut area,
            "questions" => &mut questions,
            "banners" => &mut banners,
            "memory" => &mut memory,
            "menu" => &mut menu,
            "ends" => &mut ends,
            "lock" => &mut lock,
            "personal_setup" => &mut personal_setup,
            _ => return Err(format!("line {}: unknown key `{key}`", n + 1)),
        };
        if slot.is_some() {
            return Err(format!("line {}: `{key}` given twice", n + 1));
        }
        *slot = Some(value.to_string());
    }
    let command = command.ok_or("no `command`")?;
    let argv: Vec<String> = command.split(is_blank).filter(|a| !a.is_empty()).map(str::to_string).collect();
    if argv.is_empty() {
        return Err("an empty `command`".into());
    }
    let order = match order {
        None => DEFAULT_ORDER,
        Some(o) => match o.parse::<u32>() {
            Ok(v) if !o.is_empty() && o.len() <= 3 && o.bytes().all(|b| b.is_ascii_digit()) && v <= MAX_ORDER => v,
            _ => return Err(format!("`order` must be digits, 0 to {MAX_ORDER}, not `{o}`")),
        },
    };
    let reserves = match reserves.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(r) => return Err(format!("`reserves` must be `yes` or `no`, not `{r}`")),
    };
    let shows = match shows.as_deref() {
        None | Some("yes") => true,
        Some("no") => false,
        Some(s) => return Err(format!("`shows` must be `yes` or `no`, not `{s}`")),
    };
    let zones: Vec<String> = match &zones {
        None => Vec::new(),
        Some(_) if !reserves => return Err("`zones` names the surfaces that keep space, so it needs `reserves = yes`".into()),
        Some(z) if z.is_empty() => return Err("`zones` names no surface".into()),
        Some(z) => z.split(is_blank).filter(|n| !n.is_empty()).map(str::to_string).collect(),
    };
    for name in &zones {
        check_namespace("zones", name)?;
    }
    if reserves && !shows {
        return Err("`reserves = yes` keeps space with a surface, so it cannot be `shows = no`".into());
    }
    let feed = match feed.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(f) => return Err(format!("`feed` must be `yes` or `no`, not `{f}`")),
    };
    let keys = match keys.as_deref() {
        None | Some("no") => false,
        Some("system") => true,
        Some(k) => return Err(format!("`keys` must be `system` or `no`, not `{k}`")),
    };
    if keys && !feed {
        return Err("`keys = system` comes on the feed, so it needs `feed = yes`".into());
    }
    let awake = match awake.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(a) => return Err(format!("`awake` must be `yes` or `no`, not `{a}`")),
    };
    if awake && !feed {
        return Err("`awake = yes` comes on the feed, so it needs `feed = yes`".into());
    }
    let apps = match apps.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(a) => return Err(format!("`apps` must be `yes` or `no`, not `{a}`")),
    };
    if apps && !feed {
        return Err("`apps = yes` comes on the feed, so it needs `feed = yes`".into());
    }
    let restores = match restores.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(r) => return Err(format!("`restores` must be `yes` or `no`, not `{r}`")),
    };
    if restores && !feed {
        return Err("`restores = yes` comes on the feed, so it needs `feed = yes`".into());
    }
    let app_menus = match app_menus.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(a) => return Err(format!("`app_menus` must be `yes` or `no`, not `{a}`")),
    };
    if app_menus && !feed {
        return Err("`app_menus = yes` comes on the feed, so it needs `feed = yes`".into());
    }
    let may_lock = match may_lock.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(m) => return Err(format!("`may_lock` must be `yes` or `no`, not `{m}`")),
    };
    if may_lock && !feed {
        return Err("`may_lock = yes` is asked for on the feed, so it needs `feed = yes`".into());
    }
    if let Some(l) = &launcher {
        check_namespace("launcher", l)?;
        if !feed {
            return Err("`launcher` is told on the feed, so it needs `feed = yes`".into());
        }
    }
    if launcher.is_some() && !shows {
        return Err("`launcher` is a surface of the piece's, so it cannot be `shows = no`".into());
    }
    if let Some(s) = &switcher {
        check_namespace("switcher", s)?;
        if !feed {
            return Err("`switcher` is told on the feed, so it needs `feed = yes`".into());
        }
        if !shows {
            return Err("`switcher` is a surface of the piece's, so it cannot be `shows = no`".into());
        }
        if switcher == launcher || switcher == area {
            return Err("`switcher`, `area` and `launcher` are surfaces of their own, so they need names of their own".into());
        }
    }
    if let Some(a) = &area {
        check_namespace("area", a)?;
        if !feed {
            return Err("`area` is asked for on the feed, so it needs `feed = yes`".into());
        }
        if !shows {
            return Err("`area` names a surface of the piece's, so it cannot be `shows = no`".into());
        }
        if area == launcher {
            return Err("`area` and `launcher` are two surfaces, so they need two names".into());
        }
    }
    if let Some(q) = &questions {
        check_namespace("questions", q)?;
        if !feed || !shows {
            return Err("`questions` names a surface of the piece's and is told on the feed, so it needs `feed = yes` and not `shows = no`".into());
        }
        if [&launcher, &switcher, &area, &menu].into_iter().any(|other| other.as_ref() == Some(q)) {
            return Err("`questions` is a surface of its own, so it needs its own name".into());
        }
    }
    if let Some(b) = &banners {
        check_namespace("banners", b)?;
        if !feed || !shows {
            return Err("`banners` names a surface of the piece's and is told on the feed, so it needs `feed = yes` and not `shows = no`".into());
        }
        if [&launcher, &switcher, &words, &area, &questions, &menu, &dock].into_iter().any(|other| other.as_ref() == Some(b)) {
            return Err("`banners` is a surface of its own, so it needs its own name".into());
        }
    }
    if let Some(d) = &dock {
        check_namespace("dock", d)?;
        if !feed || !shows {
            return Err("`dock` names a surface of the piece's and is told on the feed, so it needs `feed = yes` and not `shows = no`".into());
        }
        if [&launcher, &switcher, &area, &questions, &menu].into_iter().any(|other| other.as_ref() == Some(d)) {
            return Err("`dock` is a surface of its own, so it needs its own name".into());
        }
    }
    if let Some(w) = &words {
        check_namespace("words", w)?;
        if !feed || !shows {
            return Err("`words` names a surface of the piece's and is told on the feed, so it needs `feed = yes` and not `shows = no`".into());
        }
        if [&launcher, &switcher, &dock, &area, &questions, &menu].into_iter().any(|other| other.as_ref() == Some(w)) {
            return Err("`words` is a surface of its own, so it needs its own name".into());
        }
    }
    if let Some(m) = &memory {
        check_namespace("memory", m)?;
        if !feed || !shows {
            return Err("`memory` names a surface of the piece's and is told on the feed, so it needs `feed = yes` and not `shows = no`".into());
        }
        if [&launcher, &switcher, &area, &questions, &banners, &menu, &dock, &words].into_iter().any(|other| other.as_ref() == Some(m)) {
            return Err("`memory` is a surface of its own, so it needs its own name".into());
        }
    }
    let lock = match lock.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(l) => return Err(format!("`lock` must be `yes` or `no`, not `{l}`")),
    };
    // (All else that a piece may ask for needs the feed.)
    if lock && (feed || reserves || !shows) {
        return Err("`lock = yes` draws the locked screen and is told of nothing else, so it cannot be with `feed`, `reserves` or `shows = no`".into());
    }
    let personal_setup = match personal_setup.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(p) => return Err(format!("`personal_setup` must be `yes` or `no`, not `{p}`")),
    };
    if personal_setup && (lock || feed || reserves || !shows) {
        return Err("`personal_setup = yes` covers the desktop and is told of nothing, so it cannot be with `lock`, `feed`, `reserves` or `shows = no`".into());
    }
    let ends = match ends.as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(e) => return Err(format!("`ends` must be `yes` or `no`, not `{e}`")),
    };
    if ends && !feed {
        return Err("`ends = yes` is asked for on the feed, so it needs `feed = yes`".into());
    }
    if let Some(m) = &menu {
        check_namespace("menu", m)?;
        if !shows {
            return Err("`menu` names a surface of the piece's, so it cannot be `shows = no`".into());
        }
        if menu == launcher || menu == area || menu == switcher {
            return Err("`menu`, `launcher`, `switcher` and `area` are different surfaces, so they need different names".into());
        }
    }
    Ok(Some(Decl { order, argv, reserves, zones, shows, feed, keys, awake, apps, restores, app_menus, may_lock, launcher, switcher, words, dock, area, questions, banners, memory, menu, lock, ends, personal_setup }))
}

/// The program, resolved and checked; the resolved path is what runs.
fn check_program(program: &str, strict: bool) -> Result<String, String> {
    let fail = |why: &dyn std::fmt::Display| format!("the program `{program}` cannot be run: {why}");
    if !program.starts_with('/') {
        return Err(fail(&"not an absolute path"));
    }
    let resolved = std::fs::canonicalize(program).map_err(|e| fail(&e))?;
    let meta = std::fs::metadata(&resolved).map_err(|e| fail(&e))?;
    let c = CString::new(resolved.as_os_str().as_bytes()).map_err(|e| fail(&e))?;
    // SAFETY: a valid C string.
    let executable = unsafe { libc::access(c.as_ptr(), libc::X_OK) } == 0;
    program_verdict(meta.is_file(), meta.uid(), meta.mode(), executable, strict)
        .map_err(|why| fail(&format_args!("{} is {why}", resolved.display())))?;
    resolved.into_os_string().into_string().map_err(|_| fail(&"its resolved path is not UTF-8"))
}

fn cstr(p: &[u8]) -> std::io::Result<CString> {
    CString::new(p).map_err(|_| std::io::Error::other("a NUL in the path"))
}

fn fstat(fd: &OwnedFd) -> std::io::Result<libc::stat> {
    // SAFETY: an open descriptor and a buffer of the right type.
    unsafe {
        let mut st: libc::stat = std::mem::zeroed();
        if libc::fstat(fd.as_raw_fd(), &mut st) < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(st)
    }
}

fn open_at(dir: Option<&OwnedFd>, path: &[u8], flags: i32) -> std::io::Result<OwnedFd> {
    let c = cstr(path)?;
    // SAFETY: a valid C string; the descriptor returned is ours.
    let fd = unsafe {
        match dir {
            Some(d) => libc::openat(d.as_raw_fd(), c.as_ptr(), flags),
            None => libc::open(c.as_ptr(), flags),
        }
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: a descriptor we were just given.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

fn is_loop(e: &std::io::Error) -> bool {
    e.raw_os_error() == Some(libc::ELOOP)
}

/// The names in an open folder, or the error that stopped the listing.
fn list(dir: &OwnedFd) -> (Vec<Vec<u8>>, Option<std::io::Error>) {
    let mut names = Vec::new();
    // SAFETY: a duplicate of our descriptor, given to fdopendir, which owns
    // it until closedir; readdir's entries are read before the next call.
    unsafe {
        let dup = libc::fcntl(dir.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 3);
        if dup < 0 {
            return (names, Some(std::io::Error::last_os_error()));
        }
        let d = libc::fdopendir(dup);
        if d.is_null() {
            let e = std::io::Error::last_os_error();
            libc::close(dup);
            return (names, Some(e));
        }
        let mut err = None;
        loop {
            *libc::__errno_location() = 0;
            let ent = libc::readdir(d);
            if ent.is_null() {
                let errno = *libc::__errno_location();
                if errno != 0 {
                    err = Some(std::io::Error::from_raw_os_error(errno));
                }
                break;
            }
            let name = CStr::from_ptr((*ent).d_name.as_ptr()).to_bytes();
            if name != b"." && name != b".." {
                names.push(name.to_vec());
            }
        }
        libc::closedir(d);
        (names, err)
    }
}

/// One file, from its folder's descriptor: `None` if it removes the piece.
fn read_file(dir: &OwnedFd, name: &[u8], strict: bool) -> Result<Option<Decl>, String> {
    let fd = open_at(Some(dir), name, libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .map_err(|e| if is_loop(&e) { "a symbolic link".to_string() } else { e.to_string() })?;
    let st = fstat(&fd).map_err(|e| e.to_string())?;
    if st.st_mode & libc::S_IFMT != libc::S_IFREG {
        return Err("not a regular file".into());
    }
    if strict {
        trusted(st.st_uid, st.st_mode)?;
    }
    let mut bytes = Vec::with_capacity(MAX_FILE + 1);
    std::fs::File::from(fd).take(MAX_FILE as u64 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_FILE {
        return Err(format!("larger than {MAX_FILE} bytes"));
    }
    let text = String::from_utf8(bytes).map_err(|_| "not UTF-8".to_string())?;
    let Some(mut decl) = parse_text(&text)? else { return Ok(None) };
    decl.argv[0] = check_program(&decl.argv[0], strict)?;
    Ok(Some(decl))
}

/// The system keys go to one piece (T555), and so do what keeps the screen on
/// (T868), the launcher (T972), the last session's apps (T426), the order to
/// lock (T1516), the desktop's area (T1731) and the locked screen (T2218): the
/// first, in the order they start, that asks (`asked`). The others that ask start without; their names
/// are returned, for the log.
fn one_with<T: Default + PartialEq>(asked: fn(&mut Decl) -> &mut T, list: &mut [(u32, String, Decl)]) -> Vec<String> {
    let asking = list.iter_mut().filter_map(|(_, name, d)| Some(asked(d)).filter(|a| **a != T::default()).map(|a| (name, a)));
    asking
        .skip(1)
        .map(|(name, a)| {
            *a = T::default();
            name.clone()
        })
        .collect()
}

/// The pieces the folders declare, in the order they start. `strict`: the
/// default folders, whose folders, files and programs must be root's.
pub fn read(folders: &[PathBuf], strict: bool) -> Vec<ShellProc> {
    // By name, the good file of the latest folder that has one.
    let mut pieces: BTreeMap<String, Decl> = BTreeMap::new();
    for folder in folders {
        let shown = folder.display();
        let dir = match open_at(None, folder.as_os_str().as_bytes(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                let why = if is_loop(&e) || e.raw_os_error() == Some(libc::ENOTDIR) { "a symbolic link or not a folder".to_string() } else { e.to_string() };
                tracing::warn!("shell pieces folder {shown}: {why}; skipped");
                continue;
            }
        };
        if strict {
            match fstat(&dir) {
                Ok(st) => {
                    if let Err(why) = trusted(st.st_uid, st.st_mode) {
                        tracing::warn!("shell pieces folder {shown}: {why}; skipped");
                        continue;
                    }
                }
                Err(e) => {
                    tracing::warn!("shell pieces folder {shown}: {e}; skipped");
                    continue;
                }
            }
        }
        let (mut names, err) = list(&dir);
        if let Some(e) = err {
            tracing::warn!("shell pieces folder {shown}: {e} while listing it; the entries not yet listed are skipped");
        }
        names.sort();
        for raw in names {
            let Some(stem) = raw.strip_suffix(b".shell") else { continue };
            let path = Path::new(folder).join(OsStr::from_bytes(&raw));
            let Ok(name) = std::str::from_utf8(stem) else {
                tracing::warn!("shell piece {}: the name is not UTF-8; skipped", path.display());
                continue;
            };
            if !valid_name(name) {
                tracing::warn!("shell piece {}: the name must be letters, digits and `-`, at most 64; skipped", path.display());
                continue;
            }
            match read_file(&dir, &raw, strict) {
                Ok(Some(p)) => {
                    pieces.insert(name.to_string(), p);
                }
                Ok(None) => {
                    if pieces.remove(name).is_some() {
                        tracing::info!("shell piece `{name}` removed by {}", path.display());
                    }
                }
                // A bad file changes nothing: an earlier folder's good file
                // of that name stays.
                Err(why) => tracing::warn!("shell piece {}: {why}; skipped", path.display()),
            }
        }
    }
    let mut list: Vec<(u32, String, Decl)> = pieces.into_iter().map(|(n, d)| (d.order, n, d)).collect();
    list.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    for name in one_with(|d| &mut d.keys, &mut list) {
        tracing::warn!("shell piece `{name}`: `keys = system` refused, an earlier piece has the system keys; it starts without them");
    }
    for name in one_with(|d| &mut d.awake, &mut list) {
        tracing::warn!("shell piece `{name}`: `awake = yes` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.apps, &mut list) {
        tracing::warn!("shell piece `{name}`: `apps = yes` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.restores, &mut list) {
        tracing::warn!("shell piece `{name}`: `restores = yes` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.app_menus, &mut list) {
        tracing::warn!("shell piece `{name}`: `app_menus = yes` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.may_lock, &mut list) {
        tracing::warn!("shell piece `{name}`: `may_lock = yes` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.launcher, &mut list) {
        tracing::warn!("shell piece `{name}`: `launcher` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.ends, &mut list) {
        tracing::warn!("shell piece `{name}`: `ends = yes` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.menu, &mut list) {
        tracing::warn!("shell piece `{name}`: `menu` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.switcher, &mut list) {
        tracing::warn!("shell piece `{name}`: `switcher` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.words, &mut list) {
        tracing::warn!("shell piece `{name}`: `words` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.dock, &mut list) {
        tracing::warn!("shell piece `{name}`: `dock` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.area, &mut list) {
        tracing::warn!("shell piece `{name}`: `area` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.questions, &mut list) {
        tracing::warn!("shell piece `{name}`: `questions` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.banners, &mut list) {
        tracing::warn!("shell piece `{name}`: `banners` refused, an earlier piece has it; it starts without");
    }
    for name in one_with(|d| &mut d.memory, &mut list) {
        tracing::warn!("shell piece `{name}`: `memory` refused, an earlier piece has it; it starts without");
    }
    // Without the lock it would lay its locked screen over the desktop.
    for refused in one_with(|d| &mut d.lock, &mut list) {
        tracing::warn!("shell piece `{refused}`: `lock = yes` refused, an earlier piece has it; it is not started");
        list.retain(|(_, name, _)| *name != refused);
    }
    for refused in one_with(|d| &mut d.personal_setup, &mut list) {
        tracing::warn!("shell piece `{refused}`: `personal_setup = yes` refused, an earlier piece has it; it is not started");
        list.retain(|(_, name, _)| *name != refused);
    }
    list.into_iter().map(|(_, name, d)| ShellProc::piece(name, d)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_root_owned_and_root_writable_is_trusted() {
        assert!(trusted(0, 0o100644).is_ok());
        assert!(trusted(0, 0o040755).is_ok());
        assert!(trusted(0, 0o100600).is_ok());
        assert_eq!(trusted(1000, 0o100644), Err("not owned by root"));
        assert_eq!(trusted(0, 0o100664), Err("writable by others than root"));
        assert_eq!(trusted(0, 0o100646), Err("writable by others than root"));
        assert_eq!(trusted(0, 0o041777), Err("writable by others than root"));
        assert_eq!(trusted(1000, 0o100600), Err("not owned by root"));
    }

    #[test]
    fn the_program_is_roots_and_executable_by_this_user() {
        // A3: root's 0755, executable: good, strict or not.
        assert_eq!(program_verdict(true, 0, 0o100755, true, true), Ok(()));
        // A root 0700 program that this user cannot execute: a bad file.
        assert_eq!(program_verdict(true, 0, 0o100700, false, true), Err("not executable by this user"));
        assert_eq!(program_verdict(true, 1000, 0o100755, true, true), Err("not owned by root"));
        assert_eq!(program_verdict(true, 0, 0o100775, true, true), Err("writable by others than root"));
        assert_eq!(program_verdict(false, 0, 0o040755, true, true), Err("not a regular file"));
        // Not strict (--shell-folders): the owner rule is off, the rest stays.
        assert_eq!(program_verdict(true, 1000, 0o100777, true, false), Ok(()));
        assert_eq!(program_verdict(true, 1000, 0o100644, false, false), Err("not executable by this user"));
    }

    fn decl(order: u32, argv: &[&str]) -> Option<Decl> {
        Some(Decl { order, argv: argv.iter().map(|a| a.to_string()).collect(), reserves: false, zones: Vec::new(), shows: true, feed: false, keys: false, awake: false, apps: false, restores: false, app_menus: false, may_lock: false, launcher: None, switcher: None, words: None, dock: None, area: None, questions: None, banners: None, memory: None, menu: None, lock: false, ends: false, personal_setup: false })
    }

    #[test]
    fn feed_is_yes_or_no_and_off_when_absent() {
        assert!(parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().feed);
        assert!(!parse_text("command = /a\nfeed = no\n").unwrap().unwrap().feed);
        assert!(!parse_text("command = /a\n").unwrap().unwrap().feed);
        for bad in ["", "Yes", "true", "1", "yes please"] {
            assert!(parse_text(&format!("command = /a\nfeed = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\nfeed = yes\nfeed = no\n").unwrap_err(), "line 3: `feed` given twice");
    }

    #[test]
    fn keys_is_system_or_no_and_needs_the_feed() {
        // T555.
        let d = parse_text("command = /a\nfeed = yes\nkeys = system\n").unwrap().unwrap();
        assert!(d.keys && d.feed);
        assert!(!parse_text("command = /a\nfeed = yes\nkeys = no\n").unwrap().unwrap().keys);
        assert!(!parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().keys);
        for bad in ["", "yes", "System", "all", "system please"] {
            assert!(parse_text(&format!("command = /a\nfeed = yes\nkeys = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\nkeys = system\n").unwrap_err(), "`keys = system` comes on the feed, so it needs `feed = yes`");
        assert_eq!(parse_text("command = /a\nfeed = no\nkeys = system\n").unwrap_err(), "`keys = system` comes on the feed, so it needs `feed = yes`");
        assert_eq!(parse_text("command = /a\nfeed = yes\nkeys = system\nkeys = no\n").unwrap_err(), "line 4: `keys` given twice");
    }

    #[test]
    fn awake_is_yes_or_no_and_needs_the_feed() {
        // T868.
        let d = parse_text("command = /a\nfeed = yes\nawake = yes\n").unwrap().unwrap();
        assert!(d.awake && d.feed && !d.keys);
        assert!(!parse_text("command = /a\nfeed = yes\nawake = no\n").unwrap().unwrap().awake);
        assert!(!parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().awake);
        for bad in ["", "Yes", "true", "system", "yes please"] {
            assert!(parse_text(&format!("command = /a\nfeed = yes\nawake = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\nawake = yes\n").unwrap_err(), "`awake = yes` comes on the feed, so it needs `feed = yes`");
        assert_eq!(parse_text("command = /a\nfeed = yes\nawake = yes\nawake = yes\n").unwrap_err(), "line 4: `awake` given twice");
    }

    #[test]
    fn apps_is_yes_or_no_and_needs_the_feed() {
        let d = parse_text("command = /a\nfeed = yes\napps = yes\n").unwrap().unwrap();
        assert!(d.apps && d.feed && !d.awake);
        assert!(!parse_text("command = /a\nfeed = yes\napps = no\n").unwrap().unwrap().apps);
        assert!(!parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().apps);
        for bad in ["true", "", "YES"] {
            assert!(parse_text(&format!("command = /a\nfeed = yes\napps = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\napps = yes\n").unwrap_err(), "`apps = yes` comes on the feed, so it needs `feed = yes`");
        assert_eq!(parse_text("command = /a\nfeed = yes\napps = yes\napps = yes\n").unwrap_err(), "line 4: `apps` given twice");
    }

    #[test]
    fn app_menus_is_yes_or_no_and_needs_the_feed() {
        let d = parse_text("command = /a\nfeed = yes\napp_menus = yes\n").unwrap().unwrap();
        assert!(d.app_menus && d.feed && !d.apps && d.menu.is_none());
        assert!(!parse_text("command = /a\nfeed = yes\napp_menus = no\n").unwrap().unwrap().app_menus);
        assert!(!parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().app_menus);
        for bad in ["Yes", "true", ""] {
            assert!(parse_text(&format!("command = /a\nfeed = yes\napp_menus = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\napp_menus = yes\n").unwrap_err(), "`app_menus = yes` comes on the feed, so it needs `feed = yes`");
        assert_eq!(parse_text("command = /a\nfeed = yes\napp_menus = yes\napp_menus = yes\n").unwrap_err(), "line 4: `app_menus` given twice");
    }

    #[test]
    fn restores_is_yes_or_no_and_needs_the_feed() {
        let d = parse_text("command = /a\nfeed = yes\nrestores = yes\n").unwrap().unwrap();
        assert!(d.restores && d.feed && !d.apps);
        assert!(!parse_text("command = /a\nfeed = yes\nrestores = no\n").unwrap().unwrap().restores);
        assert!(!parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().restores);
        for bad in ["Yes", "true", ""] {
            assert!(parse_text(&format!("command = /a\nfeed = yes\nrestores = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\nrestores = yes\n").unwrap_err(), "`restores = yes` comes on the feed, so it needs `feed = yes`");
        assert_eq!(parse_text("command = /a\nfeed = yes\nrestores = yes\nrestores = yes\n").unwrap_err(), "line 4: `restores` given twice");
    }

    #[test]
    fn may_lock_is_yes_or_no_and_needs_the_feed() {
        let d = parse_text("command = /a\nfeed = yes\nmay_lock = yes\n").unwrap().unwrap();
        assert!(d.may_lock && d.feed && !d.apps);
        assert!(!parse_text("command = /a\nfeed = yes\nmay_lock = no\n").unwrap().unwrap().may_lock);
        assert!(!parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().may_lock);
        for bad in ["true", "", "YES"] {
            assert!(parse_text(&format!("command = /a\nfeed = yes\nmay_lock = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\nmay_lock = yes\n").unwrap_err(), "`may_lock = yes` is asked for on the feed, so it needs `feed = yes`");
        assert_eq!(parse_text("command = /a\nfeed = yes\nmay_lock = yes\nmay_lock = yes\n").unwrap_err(), "line 4: `may_lock` given twice");
    }

    #[test]
    fn launcher_is_a_namespace_and_needs_the_feed() {
        // T972.
        let d = parse_text("command = /a\nfeed = yes\nlauncher = com.example.Shell.launcher\n").unwrap().unwrap();
        assert_eq!(d.launcher.as_deref(), Some("com.example.Shell.launcher"));
        assert_eq!(parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().launcher, None);
        for bad in ["", "a b", "a/b", "é", &"a".repeat(129)] {
            assert!(parse_text(&format!("command = /a\nfeed = yes\nlauncher = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\nlauncher = a.b\n").unwrap_err(), "`launcher` is told on the feed, so it needs `feed = yes`");
        assert_eq!(parse_text("command = /a\nfeed = yes\nlauncher = a\nlauncher = b\n").unwrap_err(), "line 4: `launcher` given twice");
    }

    #[test]
    fn area_is_a_namespace_of_its_own_and_needs_the_feed() {
        // T1731.
        let d = parse_text("command = /a\nfeed = yes\narea = com.example.Shell.column\n").unwrap().unwrap();
        assert_eq!((d.area.as_deref(), d.launcher), (Some("com.example.Shell.column"), None));
        assert_eq!(parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().area, None);
        for bad in ["", "a b", "a/b", "é", &"a".repeat(129)] {
            assert!(parse_text(&format!("command = /a\nfeed = yes\narea = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\narea = a.b\n").unwrap_err(), "`area` is asked for on the feed, so it needs `feed = yes`");
        assert_eq!(parse_text("command = /a\nfeed = yes\narea = a\nshows = no\n").unwrap_err(), "`area` names a surface of the piece's, so it cannot be `shows = no`");
        assert_eq!(parse_text("command = /a\nfeed = yes\narea = a\nlauncher = a\n").unwrap_err(), "`area` and `launcher` are two surfaces, so they need two names");
        assert_eq!(parse_text("command = /a\nfeed = yes\narea = a\narea = b\n").unwrap_err(), "line 4: `area` given twice");
    }

    #[test]
    fn dock_is_a_namespace_of_its_own_and_needs_the_feed() {
        // T2390.
        let d = parse_text("command = /a\nfeed = yes\ndock = com.example.Shell.dock\n").unwrap().unwrap();
        assert_eq!((d.dock.as_deref(), d.switcher), (Some("com.example.Shell.dock"), None));
        assert_eq!(parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().dock, None);
        for bad in ["", "a b", "a/b"] {
            assert!(parse_text(&format!("command = /a\nfeed = yes\ndock = {bad}\n")).is_err(), "{bad}");
        }
        let needs = "`dock` names a surface of the piece's and is told on the feed, so it needs `feed = yes` and not `shows = no`";
        assert_eq!(parse_text("command = /a\ndock = a\n").unwrap_err(), needs);
        assert_eq!(parse_text("command = /a\nfeed = yes\nshows = no\ndock = a\n").unwrap_err(), needs);
        for other in ["launcher", "switcher", "area", "questions", "menu"] {
            assert_eq!(parse_text(&format!("command = /a\nfeed = yes\ndock = a\n{other} = a\n")).unwrap_err(), "`dock` is a surface of its own, so it needs its own name", "{other}");
        }
        assert_eq!(parse_text("command = /a\nfeed = yes\ndock = a\ndock = b\n").unwrap_err(), "line 4: `dock` given twice");
    }

    #[test]
    fn banners_is_a_namespace_of_its_own_and_needs_the_feed() {
        // T2431.
        let d = parse_text("command = /a\nfeed = yes\nbanners = com.example.Shell.banners\n").unwrap().unwrap();
        assert_eq!((d.banners.as_deref(), d.questions), (Some("com.example.Shell.banners"), None));
        assert_eq!(parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().banners, None);
        assert!(parse_text("command = /a\nfeed = yes\nbanners = a b\n").is_err());
        let needs = "`banners` names a surface of the piece's and is told on the feed, so it needs `feed = yes` and not `shows = no`";
        assert_eq!(parse_text("command = /a\nbanners = a\n").unwrap_err(), needs);
        assert_eq!(parse_text("command = /a\nfeed = yes\nshows = no\nbanners = a\n").unwrap_err(), needs);
        for other in ["launcher", "switcher", "area", "questions", "menu", "dock", "words"] {
            assert_eq!(parse_text(&format!("command = /a\nfeed = yes\nbanners = a\n{other} = a\n")).unwrap_err(), "`banners` is a surface of its own, so it needs its own name", "{other}");
        }
        assert_eq!(parse_text("command = /a\nfeed = yes\nbanners = a\nbanners = b\n").unwrap_err(), "line 4: `banners` given twice");
    }

    #[test]
    fn words_is_a_namespace_of_its_own_and_needs_the_feed() {
        // T1922.
        let d = parse_text("command = /a\nfeed = yes\nwords = com.example.Shell.words\n").unwrap().unwrap();
        assert_eq!((d.words.as_deref(), d.dock), (Some("com.example.Shell.words"), None));
        assert_eq!(parse_text("command = /a\nfeed = yes\n").unwrap().unwrap().words, None);
        assert!(parse_text("command = /a\nfeed = yes\nwords = a b\n").is_err());
        let needs = "`words` names a surface of the piece's and is told on the feed, so it needs `feed = yes` and not `shows = no`";
        assert_eq!(parse_text("command = /a\nwords = a\n").unwrap_err(), needs);
        assert_eq!(parse_text("command = /a\nfeed = yes\nshows = no\nwords = a\n").unwrap_err(), needs);
        for other in ["launcher", "switcher", "dock", "area", "questions", "menu"] {
            assert_eq!(parse_text(&format!("command = /a\nfeed = yes\nwords = a\n{other} = a\n")).unwrap_err(), "`words` is a surface of its own, so it needs its own name", "{other}");
        }
    }

    #[test]
    fn memory_is_a_namespace_of_its_own_and_needs_the_feed() {
        // T1485.
        let d = parse_text("command = /a\nfeed = yes\nmemory = com.example.Shell.memory\n").unwrap().unwrap();
        assert_eq!(d.memory.as_deref(), Some("com.example.Shell.memory"));
        let needs = "`memory` names a surface of the piece's and is told on the feed, so it needs `feed = yes` and not `shows = no`";
        assert_eq!(parse_text("command = /a\nmemory = a\n").unwrap_err(), needs);
        assert_eq!(parse_text("command = /a\nfeed = yes\nshows = no\nmemory = a\n").unwrap_err(), needs);
        for other in ["launcher", "switcher", "area", "questions", "banners", "menu", "dock", "words"] {
            assert_eq!(parse_text(&format!("command = /a\nfeed = yes\nmemory = a\n{other} = a\n")).unwrap_err(), "`memory` is a surface of its own, so it needs its own name", "{other}");
        }
    }

    #[test]
    fn the_piece_of_the_locked_screen_is_told_of_nothing_else() {
        // T2218.
        assert!(parse_text("command = /a\nlock = yes\n").unwrap().unwrap().lock);
        assert!(!parse_text("command = /a\nlock = no\n").unwrap().unwrap().lock);
        assert!(!parse_text("command = /a\n").unwrap().unwrap().lock);
        for bad in ["true", "", "YES"] {
            assert!(parse_text(&format!("command = /a\nlock = {bad}\n")).is_err(), "{bad}");
        }
        for with in ["feed = yes", "feed = yes\nkeys = system", "feed = yes\nmay_lock = yes", "reserves = yes", "shows = no"] {
            assert!(parse_text(&format!("command = /a\nlock = yes\n{with}\n")).unwrap_err().starts_with("`lock = yes` draws"), "{with}");
        }
        assert_eq!(parse_text("command = /a\nlock = yes\nlock = yes\n").unwrap_err(), "line 3: `lock` given twice");
    }

    #[test]
    fn the_piece_of_personal_setup_is_told_of_nothing() {
        assert!(parse_text("command = /a\npersonal_setup = yes\n").unwrap().unwrap().personal_setup);
        assert!(!parse_text("command = /a\n").unwrap().unwrap().personal_setup);
        for bad in ["true", "", "YES"] {
            assert!(parse_text(&format!("command = /a\npersonal_setup = {bad}\n")).is_err(), "{bad}");
        }
        for with in ["lock = yes", "feed = yes", "reserves = yes", "shows = no"] {
            assert!(parse_text(&format!("command = /a\npersonal_setup = yes\n{with}\n")).unwrap_err().contains("covers the desktop"), "{with}");
        }
    }

    #[test]
    fn only_the_first_piece_that_asks_has_the_keys() {
        let keyed = |order| Decl { order, argv: vec!["/a".into()], reserves: false, zones: Vec::new(), shows: true, feed: true, keys: true, awake: order != 10, apps: order != 20, restores: order != 10, app_menus: order != 20, may_lock: order > 20, launcher: (order > 20).then(|| "a.b".into()), switcher: None, words: None, dock: (order != 10).then(|| "a.d".into()), area: (order != 10).then(|| "a.c".into()), questions: None, banners: None, memory: None, menu: None, lock: order > 10, ends: false, personal_setup: false };
        let mut list = vec![(10, "bar".to_string(), keyed(10)), (20, "plain".to_string(), Decl { keys: false, ..keyed(20) }), (30, "late".to_string(), keyed(30)), (40, "later".to_string(), keyed(40))];
        assert_eq!(one_with(|d| &mut d.keys, &mut list), ["late", "later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.keys).collect::<Vec<_>>(), [true, false, false, false]);
        // T868: the same, each on its own.
        assert_eq!(one_with(|d| &mut d.awake, &mut list), ["late", "later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.awake).collect::<Vec<_>>(), [false, true, false, false]);
        // T662: and the apps.
        assert_eq!(one_with(|d| &mut d.apps, &mut list), ["late", "later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.apps).collect::<Vec<_>>(), [true, false, false, false]);
        // T426: and the last session's.
        assert_eq!(one_with(|d| &mut d.restores, &mut list), ["late", "later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.restores).collect::<Vec<_>>(), [false, true, false, false]);
        // T741: and the apps' menus.
        assert_eq!(one_with(|d| &mut d.app_menus, &mut list), ["late", "later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.app_menus).collect::<Vec<_>>(), [true, false, false, false]);
        // T1516: and who may lock.
        assert_eq!(one_with(|d| &mut d.may_lock, &mut list), ["later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.may_lock).collect::<Vec<_>>(), [false, false, true, false]);
        // T972: and the launcher.
        assert_eq!(one_with(|d| &mut d.launcher, &mut list), ["later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.launcher.is_some()).collect::<Vec<_>>(), [false, false, true, false]);
        // T1731: and the desktop's area.
        assert_eq!(one_with(|d| &mut d.area, &mut list), ["late", "later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.area.is_some()).collect::<Vec<_>>(), [false, true, false, false]);
        // T2390: and the dock.
        assert_eq!(one_with(|d| &mut d.dock, &mut list), ["late", "later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.dock.is_some()).collect::<Vec<_>>(), [false, true, false, false]);
        // T2218: and the locked screen.
        assert_eq!(one_with(|d| &mut d.lock, &mut list), ["late", "later"]);
        assert_eq!(list.iter().map(|(_, _, d)| d.lock).collect::<Vec<_>>(), [false, true, false, false]);
        // The refused keep their feed.
        assert!(list.iter().all(|(_, _, d)| d.feed));
    }

    #[test]
    fn reserves_is_yes_or_no() {
        // T351.
        assert!(parse_text("command = /a\nreserves = yes\n").unwrap().unwrap().reserves);
        assert!(!parse_text("command = /a\nreserves = no\n").unwrap().unwrap().reserves);
        assert!(!parse_text("command = /a\n").unwrap().unwrap().reserves);
        for bad in ["Yes", "true", "1", ""] {
            assert!(parse_text(&format!("command = /a\nreserves = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\nreserves = yes\nreserves = yes\n").unwrap_err(), "line 3: `reserves` given twice");
    }

    #[test]
    fn zones_are_surfaces_of_a_piece_that_reserves() {
        // T780.
        let of = |value: &str| parse_text(&format!("command = /a\nreserves = yes\nzones = {value}\n")).map(|d| d.unwrap().zones);
        assert_eq!(of("a.b.menu-bar").unwrap(), ["a.b.menu-bar"]);
        assert_eq!(of("a.b.menu-bar \t a.b.dock").unwrap(), ["a.b.menu-bar", "a.b.dock"]);
        assert!(parse_text("command = /a\nreserves = yes\n").unwrap().unwrap().zones.is_empty());
        for bad in ["a.b/dock", "a.b.menu-bar, a.b.dock", "a".repeat(MAX_NAMESPACE + 1).as_str()] {
            assert!(of(bad).unwrap_err().starts_with("`zones` must be a surface's namespace"), "{bad}");
        }
        assert_eq!(of("").unwrap_err(), "`zones` names no surface");
        for without in ["", "reserves = no\n"] {
            assert_eq!(parse_text(&format!("command = /a\n{without}zones = a.b\n")).unwrap_err(), "`zones` names the surfaces that keep space, so it needs `reserves = yes`");
        }
    }

    #[test]
    fn shows_is_yes_or_no_and_no_needs_no_surface() {
        // T1505.
        assert!(!parse_text("command = /a\nshows = no\n").unwrap().unwrap().shows);
        assert!(parse_text("command = /a\nshows = yes\n").unwrap().unwrap().shows);
        assert!(parse_text("command = /a\n").unwrap().unwrap().shows);
        for bad in ["", "No", "false", "0", "no please"] {
            assert!(parse_text(&format!("command = /a\nshows = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\nshows = no\nshows = no\n").unwrap_err(), "line 3: `shows` given twice");
        assert_eq!(parse_text("command = /a\nshows = no\nreserves = yes\n").unwrap_err(), "`reserves = yes` keeps space with a surface, so it cannot be `shows = no`");
        assert!(parse_text("command = /a\nshows = no\nreserves = no\n").is_ok());
        assert!(parse_text("command = /a\nshows = yes\nreserves = yes\n").is_ok());
        assert_eq!(parse_text("command = /a\nfeed = yes\nlauncher = a\nshows = no\n").unwrap_err(), "`launcher` is a surface of the piece's, so it cannot be `shows = no`");
    }

    #[test]
    fn blanks_are_spaces_and_tabs_and_order_is_digits() {
        // A4.
        assert_eq!(parse_text("command =\t/a/b  x\ty\n"), Ok(decl(500, &["/a/b", "x", "y"])));
        assert_eq!(parse_text("command = /a/b\u{a0}x\n"), Ok(decl(500, &["/a/b\u{a0}x"])));
        assert_eq!(parse_text("\u{a0}command = /a\n").unwrap_err(), "line 1: unknown key `\u{a0}command`");
        assert_eq!(parse_text("command = /a\norder = 10\n"), Ok(decl(10, &["/a"])));
        for bad in ["+10", "-1", "1000", " ", "0x1", "1_0", "0010"] {
            assert!(parse_text(&format!("command = /a\norder = {bad}\n")).is_err(), "{bad}");
        }
        assert_eq!(parse_text("command = /a\norder = 007\n"), Ok(decl(7, &["/a"])));
        // Empty (blanks and line ends only) removes; comments only is bad.
        assert_eq!(parse_text(" \t\n\n"), Ok(None));
        assert_eq!(parse_text(""), Ok(None));
        assert_eq!(parse_text("# a comment\n").unwrap_err(), "no `command`");
        assert_eq!(parse_text("\u{a0}\n").unwrap_err(), "line 1: not `key = value`");
        assert_eq!(parse_text("command = \t\n").unwrap_err(), "an empty `command`");
        assert_eq!(parse_text("command = /a\ncommand = /b\n").unwrap_err(), "line 2: `command` given twice");
    }

    #[test]
    fn names() {
        assert!(valid_name("menu-bar"));
        assert!(valid_name("background2"));
        assert!(!valid_name(""));
        assert!(!valid_name("a b"));
        assert!(!valid_name("a.b"));
        assert!(!valid_name(&"a".repeat(65)));
    }
}
