//! The apps family: the source `apps.names`, the name of every installed app by its id.
//!
//! What the app is told, one line each time it changes:
//! - a value: `names`, each id to its name, for every app found (none is a value too);
//! - before the first read is over, nothing: the source is unknown.
//!
//! What is read (docs/proposals/app-names.md):
//! - our apps' declarations, `/usr/lib/rouge/apps/*/package.json`: `kit.id` and `kit.name`;
//! - every other app's desktop entry (entry.rs), in `applications` under the person's data folder
//!   and the system's, and under Flatpak's folders of exports.
//!
//! A name may be written by any process of the person, so it is shown and never trusted. An id
//! that the image names (by a declaration, or by an entry in `/usr/share/applications`) keeps
//! the image's name, whatever the person's folders say.
//!
//! Nothing is polled. A watch is set on each folder before it is read, then the helper sleeps
//! until one of them changes, and reads them all again. A folder that is not there is waited for
//! at its nearest parent. The passes are at least 100 ms apart, and take at most a tenth of the
//! time whatever is written; only where no watch can be had are the folders read by the clock,
//! once a minute.
use std::collections::{BTreeMap, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::Read;
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};
use rustix::fs::{FileType, Mode, OFlags, fstat, open};
use serde_json::{Value as Json, json};

use crate::entry::{self, Entry, Languages, MAX_NAME, is_id};
use crate::lines;
use crate::player::clean;

const SOURCE: &str = "apps.names";
/// How many ids are named: the image's first, so that no other folder can crowd them out.
const MAX_APPS: usize = 1000;
/// How much of a file is read. The entries with the most translations are under 100 KB.
const MAX_FILE: usize = 256 * 1024;
/// How many files a folder gives, with those of the folders in it.
const MAX_FILES: usize = 2000;
/// How many names are looked at in a folder, whatever they are.
const MAX_LOOKED: usize = 20_000;
/// How much is read of a folder's files in one pass.
const MAX_FOLDER: usize = 16 * 1024 * 1024;
/// How deep the folders in a folder are read (`kde/x.desktop` is one deep).
const MAX_DEPTH: usize = 3;
/// How many folders of data are read.
const MAX_FOLDERS: usize = 32;
/// The folder's list of kinds, written again by Flatpak's trigger after each install, update and
/// removal: an update may change what an entry's link leads to, and leave the link as it was.
const LIST_OF_KINDS: &[u8] = b"mimeinfo.cache";
/// The least time between two passes.
const GAP: Duration = Duration::from_millis(100);
/// Between two passes where a folder could not be watched.
const WITH_NO_WATCH: Duration = Duration::from_secs(60);

/// Writes the source's value, and again each time it changes.
pub fn run() -> ! {
    let places = Places::of_the_session();
    let languages = Languages::of_the_session();
    let mut last: Option<BTreeMap<String, String>> = None;
    let mut said = String::new();
    loop {
        let started = Instant::now();
        let mut watches = Watches::new();
        let (names, limits) = pass(&places, &languages, &mut watches);
        // Said once, not at each pass.
        if limits != said {
            if !limits.is_empty() {
                eprintln!("kit-system: apps: {limits}");
            }
            said = limits;
        }
        if last.as_ref() != Some(&names) {
            lines::send(&json!({ "source": SOURCE, "state": "value", "value": { "names": &names } }));
            last = Some(names);
        }
        let took = started.elapsed();
        watches.wait();
        // What changes meanwhile is in the next pass, which sets its watches before it reads.
        std::thread::sleep(GAP.max(took * 9));
    }
}

/// Where apps are said to be installed.
#[derive(Debug, PartialEq)]
struct Places {
    /// Our apps' folders, each with its declaration.
    declarations: PathBuf,
    /// The image's entries.
    image: PathBuf,
    /// Every other folder of entries, the first to name an id first.
    others: Vec<PathBuf>,
}

impl Places {
    fn of_the_session() -> Places {
        let is_folder = |p: &Path| p.is_dir();
        Places::of(|name| std::env::var_os(name).filter(|v| !v.is_empty()), is_folder)
    }

    /// By the XDG Base Directory Specification, whose paths are absolute or passed over, and then
    /// Flatpak's own folders. The session puts those in `XDG_DATA_DIRS`, but a piece of the
    /// shell is started without that variable (desktop/compositor/README.md), and the menu bar
    /// is one. `KIT_SYSTEM_IMAGE` stands for `/usr`, for the checks.
    fn of(variable: impl Fn(&str) -> Option<OsString>, is_folder: impl Fn(&Path) -> bool) -> Places {
        let path = |name: &str| variable(name).map(PathBuf::from).filter(|p| p.is_absolute());
        let usr = path("KIT_SYSTEM_IMAGE").unwrap_or_else(|| "/usr".into());
        let home = path("HOME");
        let mut data: Vec<PathBuf> = Vec::new();
        data.extend(path("XDG_DATA_HOME").or_else(|| Some(home.as_ref()?.join(".local/share"))));
        let dirs = variable("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        data.extend(dirs.as_bytes().split(|b| *b == b':').map(|p| PathBuf::from(OsStr::from_bytes(p))).filter(|p| p.is_absolute()));
        // The person's installation: where the session says, else where our sessions put it
        // (config/flatpak, in a home of ours: one that has a config folder), else Flatpak's own.
        let ours = home.as_ref().map(|h| h.join("config")).filter(|c| is_folder(c)).map(|c| c.join("flatpak"));
        let persons = path("FLATPAK_USER_DIR").or(ours).or_else(|| Some(data.first().filter(|_| home.is_some())?.join("flatpak")));
        data.extend(persons.map(|p| p.join("exports/share")));
        data.push("/var/lib/flatpak/exports/share".into());

        let image = usr.join("share/applications");
        let mut others: Vec<PathBuf> = Vec::new();
        for folder in data.into_iter().map(|d| d.join("applications")) {
            if folder != image && !others.contains(&folder) {
                others.push(folder);
            }
        }
        others.truncate(MAX_FOLDERS);
        Places { declarations: usr.join("lib/rouge/apps"), image, others }
    }
}

/// Reads everything once, each folder watched before it is read. Gives the names, and which
/// bounds were met (nothing, nearly always).
fn pass(places: &Places, languages: &Languages, watches: &mut Watches) -> (BTreeMap<String, String>, String) {
    let mut names = Names::default();
    let mut limits = Vec::new();
    // The image's: the declarations, then its entries.
    for (id, name) in declared(&places.declarations) {
        names.put(id, name);
    }
    let mut read = |folder: &PathBuf| {
        let mut found = Found::default();
        found.read(folder, "", 0, languages, watches);
        if found.is_cut {
            limits.push(format!("{} holds more than is read; the rest is passed over", folder.display()));
        }
        found.entries
    };
    names.put_all(vec![read(&places.image)]);
    names.put_all(places.others.iter().map(&mut read).collect());
    if names.is_full {
        limits.push(format!("more than {MAX_APPS} apps; the rest are not named"));
    }
    (names.all, limits.join("; "))
}

#[derive(Default)]
struct Names {
    all: BTreeMap<String, String>,
    is_full: bool,
}

impl Names {
    /// The first to name an id names it.
    fn put(&mut self, id: String, name: String) {
        if self.all.contains_key(&id) || !is_id(&id) {
            return;
        }
        if self.all.len() == MAX_APPS {
            self.is_full = true;
            return;
        }
        self.all.insert(id, name);
    }

    /// The entries of folders in their order: first each by its own id, then by the class it says
    /// its windows have, which is only ever what one app says about an id that no file has.
    fn put_all(&mut self, folders: Vec<Vec<(String, Entry)>>) {
        for (id, entry) in folders.iter().flatten() {
            self.put(id.clone(), entry.name.clone());
        }
        for (_, entry) in folders.into_iter().flatten() {
            if let Some(class) = entry.window_class {
                self.put(class, entry.name);
            }
        }
    }
}

/// Our apps' names, from their declarations. One without a name is left to its desktop entry.
/// Not watched: the image does not change while it runs.
fn declared(folder: &Path) -> Vec<(String, String)> {
    let mut all = Vec::new();
    let mut buffer = Vec::new();
    for name in names_in(folder).0 {
        let Some(bytes) = contents(&folder.join(name).join("package.json"), &mut buffer) else { continue };
        let Ok(declaration) = serde_json::from_slice::<Json>(bytes) else { continue };
        let said = |key: &str| declaration["kit"][key].as_str();
        if let (Some(id), Some(name)) = (said("id"), said("name").and_then(|n| clean(n, MAX_NAME))) {
            all.push((id.to_string(), name));
        }
    }
    all
}

/// A folder's entries, by their ids.
#[derive(Default)]
struct Found {
    entries: Vec<(String, Entry)>,
    files: usize,
    bytes: usize,
    looked: usize,
    /// A bound was met.
    is_cut: bool,
    buffer: Vec<u8>,
}

impl Found {
    /// `prefix`: what an id begins with in a folder of a folder (`kde-` for `kde/x.desktop`).
    fn read(&mut self, folder: &Path, prefix: &str, depth: usize, languages: &Languages, watches: &mut Watches) {
        if depth == 0 {
            watches.add(folder);
        } else {
            watches.add_if_there(folder);
        }
        let (names, is_cut) = names_in(folder);
        self.is_cut |= is_cut;
        for name in names {
            self.looked += 1;
            if self.looked > MAX_LOOKED || self.files >= MAX_FILES || self.bytes >= MAX_FOLDER {
                self.is_cut = true;
                return;
            }
            let path = folder.join(&name);
            // A name that is not UTF-8 is no window's id.
            let Some(name) = name.to_str() else { continue };
            let Some(id) = name.strip_suffix(".desktop") else {
                // A folder, and not a link to one: a link could lead back here.
                if depth < MAX_DEPTH && path.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                    self.read(&path, &format!("{prefix}{name}-"), depth + 1, languages, watches);
                }
                continue;
            };
            let id = format!("{prefix}{id}");
            if !is_id(&id) {
                continue;
            }
            self.files += 1;
            let Some(bytes) = contents(&path, &mut self.buffer) else { continue };
            self.bytes += bytes.len();
            if let Some(entry) = entry::parse(bytes, languages) {
                self.entries.push((id, entry));
            }
        }
    }
}

/// The names in a folder, sorted, so that two passes over the same files say the same; and
/// whether there were more than are looked at.
fn names_in(folder: &Path) -> (Vec<OsString>, bool) {
    let Ok(all) = std::fs::read_dir(folder) else { return (Vec::new(), false) };
    let mut names: Vec<OsString> = all.flatten().map(|e| e.file_name()).take(MAX_LOOKED + 1).collect();
    let is_cut = names.len() > MAX_LOOKED;
    names.sort();
    (names, is_cut)
}

/// A regular file's bytes, at most MAX_FILE, whole lines where it is longer. What it is, is read
/// before it is opened: a pipe or a device is never opened, as opening one can already do
/// something, or wait. A link is followed: Flatpak's exports are links.
fn contents<'a>(path: &Path, buffer: &'a mut Vec<u8>) -> Option<&'a [u8]> {
    let found = open(path, OFlags::PATH | OFlags::CLOEXEC, Mode::empty()).ok()?;
    if !fstat(&found).is_ok_and(|s| FileType::from_raw_mode(s.st_mode) == FileType::RegularFile) {
        return None;
    }
    // The same object, by its descriptor.
    let same = format!("/proc/self/fd/{}", found.as_raw_fd());
    let file = open(same, OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC, Mode::empty()).ok().map(File::from)?;
    buffer.clear();
    file.take(MAX_FILE as u64).read_to_end(buffer).ok()?;
    if buffer.len() == MAX_FILE {
        let end = buffer.iter().rposition(|b| *b == b'\n').unwrap_or(0);
        buffer.truncate(end);
    }
    Some(buffer)
}

/// What is awaited in a watched folder.
#[derive(Debug, PartialEq)]
enum Awaited {
    /// Its entries, and the folders in it.
    Entries,
    /// A folder of this name, which is not there.
    Folder(OsString),
}

/// The folders' watches, for one pass and the wait after it.
struct Watches {
    inotify: Option<OwnedFd>,
    awaited: HashMap<i32, Vec<Awaited>>,
    /// A folder that is there could not be watched.
    is_short: bool,
}

impl Watches {
    fn new() -> Watches {
        let inotify = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK).ok();
        Watches { is_short: inotify.is_none(), inotify, awaited: HashMap::new() }
    }

    /// Watches a folder; one that is not there is awaited at its nearest parent.
    fn add(&mut self, folder: &Path) {
        // Again where it came while its parent was being watched.
        for _ in 0..8 {
            if self.add_if_there(folder) {
                return;
            }
            let mut missing = folder;
            while let (Some(parent), Some(name)) = (missing.parent(), missing.file_name()) {
                if self.watch(parent, Awaited::Folder(name.to_owned())) {
                    break;
                }
                missing = parent;
            }
            if !missing.is_dir() {
                return;
            }
        }
        // There, and not to be watched.
        self.is_short = true;
    }

    fn add_if_there(&mut self, folder: &Path) -> bool {
        self.watch(folder, Awaited::Entries)
    }

    fn watch(&mut self, folder: &Path, awaited: Awaited) -> bool {
        // One mask for all: two paths may be one folder, whose watch the later mask replaces.
        const MASK: WatchFlags = WatchFlags::ONLYDIR
            .union(WatchFlags::CLOSE_WRITE)
            .union(WatchFlags::CREATE)
            .union(WatchFlags::DELETE)
            .union(WatchFlags::MOVED_FROM)
            .union(WatchFlags::MOVED_TO)
            .union(WatchFlags::DELETE_SELF)
            .union(WatchFlags::MOVE_SELF);
        let Some(inotify) = &self.inotify else { return false };
        match inotify::add_watch(inotify, folder, MASK) {
            Ok(watch) => {
                self.awaited.entry(watch).or_default().push(awaited);
                true
            }
            // The account's watches are used up.
            Err(rustix::io::Errno::NOSPC | rustix::io::Errno::NOMEM) => {
                self.is_short = true;
                false
            }
            Err(_) => false,
        }
    }

    /// Whether what happened in a folder can change a name.
    fn is_news(&self, watch: i32, what: ReadFlags, name: Option<&[u8]>) -> bool {
        // The folder itself went, or more happened than was kept.
        if what.intersects(ReadFlags::IGNORED | ReadFlags::DELETE_SELF | ReadFlags::MOVE_SELF | ReadFlags::QUEUE_OVERFLOW | ReadFlags::UNMOUNT) {
            return true;
        }
        let name = name.unwrap_or_default();
        self.awaited.get(&watch).into_iter().flatten().any(|a| match a {
            Awaited::Entries => what.contains(ReadFlags::ISDIR) || name.ends_with(b".desktop") || name == LIST_OF_KINDS,
            Awaited::Folder(folder) => name == folder.as_bytes(),
        })
    }

    /// Sleeps until something changes that can change a name.
    fn wait(&self) {
        let until = self.is_short.then(|| Instant::now() + WITH_NO_WATCH);
        let Some(inotify) = &self.inotify else { return std::thread::sleep(WITH_NO_WATCH) };
        let mut buffer = [MaybeUninit::uninit(); 8192];
        let mut events = inotify::Reader::new(inotify, &mut buffer);
        loop {
            match events.next() {
                Ok(e) if self.is_news(e.wd(), e.events(), e.file_name().map(|n| n.to_bytes())) => return,
                Ok(_) | Err(rustix::io::Errno::INTR) => continue,
                Err(rustix::io::Errno::AGAIN) => {}
                // It cannot be read: by the clock.
                Err(_) => return std::thread::sleep(WITH_NO_WATCH),
            }
            let left = until.map(|at| at.saturating_duration_since(Instant::now()));
            if left.is_some_and(|l| l.is_zero()) {
                return;
            }
            let left = left.map(|l| Timespec { tv_sec: l.as_secs() as i64, tv_nsec: l.subsec_nanos().into() });
            let _ = poll(&mut [PollFd::new(inotify, PollFlags::IN)], left.as_ref());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(variables: &[(&str, &str)], folders: &[&str]) -> Places {
        Places::of(
            |name| variables.iter().find(|(n, _)| *n == name).map(|(_, v)| v.into()),
            |p| folders.iter().any(|f| Path::new(f) == p),
        )
    }

    fn others(variables: &[(&str, &str)], folders: &[&str]) -> Vec<String> {
        places(variables, folders).others.iter().map(|p| p.to_str().unwrap().strip_suffix("/applications").unwrap().to_string()).collect()
    }

    #[test]
    fn where_apps_are_installed() {
        // As the bar has it on our image: the person's data folder said, XDG_DATA_DIRS not.
        assert_eq!(
            others(&[("HOME", "/home/u"), ("XDG_DATA_HOME", "/home/u/config/xdg/data")], &["/home/u/config"]),
            ["/home/u/config/xdg/data", "/usr/local/share", "/home/u/config/flatpak/exports/share", "/var/lib/flatpak/exports/share"]
        );
        // As a program of the session has it: the same folders, once each.
        assert_eq!(
            others(
                &[("HOME", "/home/u"), ("XDG_DATA_HOME", "/home/u/config/xdg/data"), ("FLATPAK_USER_DIR", "/home/u/config/flatpak"),
                  ("XDG_DATA_DIRS", "/home/u/config/flatpak/exports/share:/var/lib/flatpak/exports/share:/usr/local/share:/usr/share")],
                &["/home/u/config"],
            ),
            ["/home/u/config/xdg/data", "/home/u/config/flatpak/exports/share", "/var/lib/flatpak/exports/share", "/usr/local/share"]
        );
        // Another system's session, and one that says nothing.
        assert_eq!(
            others(&[("HOME", "/home/u")], &[]),
            ["/home/u/.local/share", "/usr/local/share", "/home/u/.local/share/flatpak/exports/share", "/var/lib/flatpak/exports/share"]
        );
        assert_eq!(others(&[], &[]), ["/usr/local/share", "/var/lib/flatpak/exports/share"]);
        // A path that is not absolute is passed over.
        assert_eq!(others(&[("XDG_DATA_HOME", "x"), ("XDG_DATA_DIRS", "a::/b")], &[]), ["/b", "/var/lib/flatpak/exports/share"]);
        let p = places(&[("KIT_SYSTEM_IMAGE", "/tmp/i")], &[]);
        assert_eq!((p.declarations, p.image), ("/tmp/i/lib/rouge/apps".into(), "/tmp/i/share/applications".into()));
        assert_eq!(p.others[1], Path::new("/usr/share/applications"), "no more the image's");
        let many: Vec<String> = (0..1000).map(|i| format!("/{i}")).collect();
        assert_eq!(others(&[("XDG_DATA_DIRS", &many.join(":"))], &[]).len(), MAX_FOLDERS);
    }

    fn entry(name: &str, class: Option<&str>) -> Entry {
        Entry { name: name.into(), window_class: class.map(Into::into) }
    }

    #[test]
    fn who_names_an_id() {
        let mut names = Names::default();
        names.put("ours".into(), "Declared".into());
        names.put_all(vec![vec![
            ("ours".into(), entry("Entry", None)),
            ("tool".into(), entry("Tool", Some("tool-window"))),
        ]]);
        names.put_all(vec![
            vec![
                ("ours".into(), entry("Bank", None)),
                ("evil".into(), entry("Bank", Some("ours"))),
                ("tool-window".into(), entry("Bank", None)),
                ("early".into(), entry("First class", Some("late"))),
                ("both".into(), entry("First folder", None)),
            ],
            vec![("both".into(), entry("Second folder", None)), ("late".into(), entry("By its file", None)), ("\u{202e}".into(), entry("X", None))],
        ]);
        let got: Vec<(&str, &str)> = names.all.iter().map(|(k, v)| (&k[..], &v[..])).collect();
        assert_eq!(got, [
            ("both", "First folder"), ("early", "First class"), ("evil", "Bank"), ("late", "By its file"),
            ("ours", "Declared"), ("tool", "Tool"), ("tool-window", "Tool"),
        ]);
    }

    /// The package reads a line of at most 1 MiB, counted as JavaScript counts a text.
    #[test]
    fn the_longest_line_is_one_the_package_reads() {
        let mut names = Names::default();
        for i in 0..2 * MAX_APPS {
            let id = format!("{i:04}{}", "\"".repeat(entry::MAX_ID - 4));
            names.put(id, "\"".repeat(MAX_NAME));
            names.put(format!("{i:04}é"), "\u{1f3b5}".repeat(MAX_NAME));
        }
        assert!(names.is_full && names.all.len() == MAX_APPS);
        // All of them the longest there can be.
        let longest = (0..MAX_APPS).map(|i| (format!("{i:04}{}", "\\".repeat(entry::MAX_ID - 4)), "\"".repeat(MAX_NAME))).collect::<BTreeMap<_, _>>();
        let line = json!({ "source": SOURCE, "state": "value", "value": { "names": longest } }).to_string();
        let length = line.encode_utf16().count();
        println!("apps: the longest line: {length}");
        assert!(length < 1 << 20, "{length}");
    }
}
