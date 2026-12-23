//! The apps family: the source `apps.names`, the name of every installed app by its id.
//!
//! What the app is told, one line each time it changes:
//! - a value: `names`, each id to its name, for every app found (none is a value too). The first
//!   holds the image's alone, the others' come in the next, a moment later;
//! - before the image is read, nothing: the source is unknown. Where its folder of entries has not
//!   answered in 5 s, the first value goes with the declarations' names alone.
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
//! Each folder has a thread of its own that reads and watches it (folders.rs). This one puts what
//! they hold together and writes the line, at most ten a second.
use std::collections::{BTreeMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::entry::{Languages, MAX_NAME, Said, is_id};
use crate::folders::{AGAIN, Folders, Found, GAP, MAX_FILE, Share, names_in, read_file};
use crate::lines;
use crate::player::clean;

const SOURCE: &str = "apps.names";
/// How many ids are named: the image's first, so that no other folder can crowd them out.
const MAX_APPS: usize = 1000;
/// How many folders of data are read.
const MAX_FOLDERS: usize = 32;

/// Writes the source's value, and again each time it changes.
pub fn run() -> ! {
    let places = Places::of_the_session();
    let declared = declared(&places.declarations);
    // The seconds between two readings of a folder where nothing is seen to change, for the checks.
    let again = std::env::var("KIT_SYSTEM_AGAIN").ok().and_then(|s| s.parse().ok()).filter(|s| *s > 0).unwrap_or(AGAIN);
    let paths: Vec<PathBuf> = [places.image].into_iter().chain(places.others).collect();
    let count = paths.len();
    let folders = Folders::new(paths.clone(), Languages::of_the_session(), again);
    let mut share = Share::of(count + 1);
    let mut said = HashSet::new();
    let mut sent = None;
    let mut tell = || {
        let (found, late) = folders.next();
        let (names, is_full) = names_of(&declared, &found);
        if sent.as_ref() != Some(&names) {
            lines::send(&json!({ "source": SOURCE, "state": "value", "value": { "names": &names } }));
            sent = Some(names);
        }
        // Each is said once, so that whatever happens this is a few lines: a pipe that nobody reads
        // cannot fill and hold the names up. One that is gone is no reason to end.
        let cut = found.iter().zip(&paths).filter(|(f, _)| f.as_ref().is_some_and(|f| f.is_cut));
        let limits = cut.map(|(_, p)| format!("{} holds more than is read; the rest is passed over", p.display()))
            .chain(is_full.then(|| format!("more than {MAX_APPS} apps; the rest are not named")))
            .chain(late.iter().map(|p| format!("{} does not answer; its names stay as they were", p.display())));
        for limit in limits {
            if !said.contains(&limit) {
                let _ = writeln!(std::io::stderr(), "kit-system: apps: {limit}");
                said.insert(limit);
            }
        }
    };
    // The image's names are told before any other folder is touched.
    folders.start(0);
    tell();
    (1..count).for_each(|at| folders.start(at));
    // The others' together, where they all answer at once.
    folders.wait_for_the_first(1..count, GAP);
    loop {
        tell();
        share.rest();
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
        Places::of(|name| std::env::var_os(name).filter(|v| !v.is_empty()))
    }

    /// By the XDG Base Directory Specification, whose paths are absolute or passed over, and then
    /// Flatpak's own folders. The session puts those in `XDG_DATA_DIRS`, but a piece of the
    /// shell is started without that variable (desktop/compositor/README.md), and the menu bar
    /// is one. `KIT_SYSTEM_IMAGE` stands for `/usr`, for the checks.
    fn of(variable: impl Fn(&str) -> Option<OsString>) -> Places {
        let path = |name: &str| variable(name).map(PathBuf::from).filter(|p| p.is_absolute());
        let usr = path("KIT_SYSTEM_IMAGE").unwrap_or_else(|| "/usr".into());
        let home = path("HOME");
        let mut data: Vec<PathBuf> = Vec::new();
        data.extend(path("XDG_DATA_HOME").or_else(|| Some(home.as_ref()?.join(".local/share"))));
        let dirs = variable("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        data.extend(dirs.as_bytes().split(|b| *b == b':').map(|p| PathBuf::from(OsStr::from_bytes(p))).filter(|p| p.is_absolute()));
        // The person's installation: where the session says; else both where our sessions put it
        // and Flatpak's own place, as either may come while the helper runs.
        match (path("FLATPAK_USER_DIR"), &home) {
            (Some(persons), _) => data.push(persons.join("exports/share")),
            (None, Some(home)) => data.extend([home.join("config"), data[0].clone()].map(|p| p.join("flatpak/exports/share"))),
            (None, None) => {}
        }
        data.push(path("FLATPAK_SYSTEM_DIR").unwrap_or_else(|| "/var/lib/flatpak".into()).join("exports/share"));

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

/// What every folder says together, the image's first; and whether that is more than are named.
fn names_of(declared: &[(String, String)], found: &[Option<Arc<Found>>]) -> (BTreeMap<String, String>, bool) {
    let mut names = Names::default();
    let mut found = found.iter().map(|f| f.as_deref());
    names.put_image(declared, found.next().flatten().unwrap_or(&Found::default()));
    names.put_others(found.flatten());
    (names.all, names.is_full)
}

#[derive(Default)]
struct Names {
    all: BTreeMap<String, String>,
    is_full: bool,
}

impl Names {
    /// The first to name an id names it. Gives whether this one does.
    fn put(&mut self, id: &str, name: &str) -> bool {
        if self.all.contains_key(id) || !is_id(id) {
            return false;
        }
        if self.all.len() == MAX_APPS {
            self.is_full = true;
            return false;
        }
        self.all.insert(id.into(), name.into());
        true
    }

    /// The declarations, the entries by their own ids, then the classes that entries say their
    /// windows have: each named as its entry's id is, which a declaration may have named.
    fn put_image(&mut self, declared: &[(String, String)], image: &Found) {
        for (id, name) in declared {
            self.put(id, name);
        }
        let apps = || image.entries.iter().filter_map(|(id, said)| if let Said::App(entry) = said { Some((id, entry)) } else { None });
        for (id, entry) in apps() {
            self.put(id, &entry.name);
        }
        for (id, entry) in apps() {
            if let (Some(class), Some(name)) = (&entry.window_class, self.all.get(id).cloned()) {
                self.put(class, &name);
            }
        }
    }

    /// The entries of the other folders, in their order: each by its own id, then the classes, only
    /// of those that name their id. An entry stands for every later one of its id: with a name, or
    /// by saying that the app was removed.
    fn put_others<'a>(&mut self, folders: impl Iterator<Item = &'a Found>) {
        let mut removed = HashSet::new();
        let mut classes = Vec::new();
        for (id, said) in folders.flat_map(|f| &f.entries) {
            match said {
                Said::Removed => {
                    removed.insert(id);
                }
                Said::App(entry) => {
                    if !removed.contains(id) && self.put(id, &entry.name) {
                        classes.extend(entry.window_class.as_ref().map(|class| (class, &entry.name)));
                    }
                }
            }
        }
        for (class, name) in classes {
            self.put(class, name);
        }
    }
}

/// Our apps' names, from their declarations. One without a name is left to its desktop entry.
/// Not watched: the image does not change while it runs.
fn declared(folder: &Path) -> Vec<(String, String)> {
    let mut all = Vec::new();
    let mut buffer = Vec::new();
    for (name, _) in names_in(folder).names {
        if !read_file(&folder.join(name).join("package.json"), MAX_FILE, &mut buffer) {
            continue;
        }
        let Ok(declaration) = serde_json::from_slice::<Json>(&buffer) else { continue };
        let said = |key: &str| declaration["kit"][key].as_str();
        if let (Some(id), Some(name)) = (said("id"), said("name").and_then(|n| clean(n, MAX_NAME))) {
            all.push((id.to_string(), name));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::entry::{self, Entry};

    fn places(variables: &[(&str, &str)]) -> Places {
        Places::of(|name| variables.iter().find(|(n, _)| *n == name).map(|(_, v)| v.into()))
    }

    fn others(variables: &[(&str, &str)]) -> Vec<String> {
        places(variables).others.iter().map(|p| p.to_str().unwrap().strip_suffix("/applications").unwrap().to_string()).collect()
    }

    #[test]
    fn where_apps_are_installed() {
        // As the bar has it on our image: the person's data folder said, XDG_DATA_DIRS not.
        assert_eq!(
            others(&[("HOME", "/home/u"), ("XDG_DATA_HOME", "/home/u/config/xdg/data")]),
            ["/home/u/config/xdg/data", "/usr/local/share", "/home/u/config/flatpak/exports/share", "/home/u/config/xdg/data/flatpak/exports/share",
             "/var/lib/flatpak/exports/share"]
        );
        // As a program of the session has it: the same folders but the one it need not guess.
        assert_eq!(
            others(&[("HOME", "/home/u"), ("XDG_DATA_HOME", "/home/u/config/xdg/data"), ("FLATPAK_USER_DIR", "/home/u/config/flatpak"),
                     ("XDG_DATA_DIRS", "/home/u/config/flatpak/exports/share:/var/lib/flatpak/exports/share:/usr/local/share:/usr/share")]),
            ["/home/u/config/xdg/data", "/home/u/config/flatpak/exports/share", "/var/lib/flatpak/exports/share", "/usr/local/share"]
        );
        // Another system's session, and one that says nothing.
        assert_eq!(
            others(&[("HOME", "/home/u")]),
            ["/home/u/.local/share", "/usr/local/share", "/home/u/config/flatpak/exports/share", "/home/u/.local/share/flatpak/exports/share",
             "/var/lib/flatpak/exports/share"]
        );
        assert_eq!(others(&[]), ["/usr/local/share", "/var/lib/flatpak/exports/share"]);
        assert_eq!(others(&[("FLATPAK_SYSTEM_DIR", "/srv/flatpak")]), ["/usr/local/share", "/srv/flatpak/exports/share"]);
        // A path that is not absolute is passed over.
        assert_eq!(others(&[("XDG_DATA_HOME", "x"), ("XDG_DATA_DIRS", "a::/b")]), ["/b", "/var/lib/flatpak/exports/share"]);
        let p = places(&[("KIT_SYSTEM_IMAGE", "/tmp/i")]);
        assert_eq!((p.declarations, p.image), ("/tmp/i/lib/rouge/apps".into(), "/tmp/i/share/applications".into()));
        assert_eq!(p.others[1], Path::new("/usr/share/applications"), "no more the image's");
        let many: Vec<String> = (0..1000).map(|i| format!("/{i}")).collect();
        assert_eq!(others(&[("XDG_DATA_DIRS", &many.join(":"))]).len(), MAX_FOLDERS);
    }

    fn folder(entries: &[(&str, &str, Option<&str>)]) -> Option<Arc<Found>> {
        let said = |name: &str, class: Option<&str>| if name == "(removed)" { Said::Removed } else { Said::App(Entry { name: name.into(), window_class: class.map(Into::into) }) };
        Some(Arc::new(Found { entries: entries.iter().map(|(id, name, class)| (id.to_string(), said(name, *class))).collect(), is_cut: false }))
    }

    fn told(declared: &[(&str, &str)], folders: &[Option<Arc<Found>>]) -> Vec<(String, String)> {
        let declared: Vec<_> = declared.iter().map(|(id, name)| (id.to_string(), name.to_string())).collect();
        names_of(&declared, folders).0.into_iter().collect()
    }

    fn pairs(want: &[(&str, &str)]) -> Vec<(String, String)> {
        want.iter().map(|(id, name)| (id.to_string(), name.to_string())).collect()
    }

    #[test]
    fn who_names_an_id() {
        let image = folder(&[("ours", "Entry", Some("ours-window")), ("tool", "Tool", Some("tool-window")), ("gone", "(removed)", None)]);
        let first = folder(&[
            ("ours", "Bank", None), ("evil", "Bank", Some("ours")), ("tool-window", "Bank", None), ("early", "First class", Some("late")),
            ("both", "First folder", None), ("tool", "(removed)", None),
        ]);
        let second = folder(&[("both", "Second folder", None), ("late", "By its file", None), ("\u{202e}", "X", None), ("gone", "Not here", None)]);
        let want = pairs(&[
            ("both", "First folder"), ("early", "First class"), ("evil", "Bank"), ("gone", "Not here"), ("late", "By its file"), ("ours", "Declared"),
            ("ours-window", "Declared"), ("tool", "Tool"), ("tool-window", "Tool"),
        ]);
        assert_eq!(told(&[("ours", "Declared")], &[image.clone(), first, second.clone()]), want);
        // A folder not read yet says nothing, and holds up no other.
        assert_eq!(told(&[], &[None, None, second]), pairs(&[("both", "Second folder"), ("gone", "Not here"), ("late", "By its file")]));
        assert_eq!(told(&[], &[image, None]).len(), 4);
    }

    #[test]
    fn an_entry_stands_for_every_later_one_of_its_id() {
        let person = folder(&[("editor", "(removed)", None), ("notes", "New Notes", Some("new-window"))]);
        let site = folder(&[("editor", "Editor", Some("editor-window")), ("notes", "Old Notes", Some("old-window")), ("other", "Other", None)]);
        assert_eq!(told(&[], &[folder(&[]), person.clone(), site.clone()]), pairs(&[("new-window", "New Notes"), ("notes", "New Notes"), ("other", "Other")]));
        // In the other order nothing is removed.
        assert_eq!(
            told(&[], &[folder(&[]), site, person]),
            pairs(&[("editor", "Editor"), ("editor-window", "Editor"), ("notes", "Old Notes"), ("old-window", "Old Notes"), ("other", "Other")])
        );
    }

    /// The package reads a line of at most 1 MiB, counted as JavaScript counts a text.
    #[test]
    fn the_longest_line_is_one_the_package_reads() {
        // Ids and names of nothing but what JSON writes as two: the longest there can be.
        let id = |i: usize| (0..entry::MAX_ID).map(|bit| if bit < 16 && i >> bit & 1 == 1 { '"' } else { '\\' }).collect::<String>();
        let entries = (0..2 * MAX_APPS).map(|i| (id(i), Said::App(Entry { name: "\"".repeat(MAX_NAME), window_class: None }))).collect();
        let (names, is_full) = names_of(&[], &[None, Some(Arc::new(Found { entries, is_cut: false }))]);
        assert!(is_full && names.len() == MAX_APPS);
        let line = json!({ "source": SOURCE, "state": "value", "value": { "names": names } }).to_string();
        let length = line.encode_utf16().count();
        println!("apps: the longest line: {length}");
        assert!(length > MAX_APPS * 2 * (entry::MAX_ID + MAX_NAME) && length < 1 << 20, "{length}");
        // A character of two units, in a name: as many as an escaped one.
        assert_eq!("\u{1f3b5}".encode_utf16().count(), json!("\"").to_string().len() - 2);
    }
}
