//! The apps family: the source `apps.names`, the name of every installed app by its id; and
//! `apps.pictured`, for the desktop's program alone.
//!
//! What the app is told of the names, one line each time they change:
//! - a value: `apps`, a row for every id that has a name (none is a value too): the id, the name,
//!   what it is (`IS_APP` and the others, added), and where it has an icon, three more: `n`, the
//!   file's name in the folder `n` of `iconFolders`, and a text that is another when the file is.
//!   The first value holds the image's alone, the others' come in the next, a moment later.
//!   `isWhole` says that every folder was read: until then, an app that is not there may be installed;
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
//! the image's name, whatever the person's folders say. Who names an id gives its icon (icons.rs).
//!
//! `apps.pictured`, served on demand: the ids of the apps whose windows may be kept as pictures for
//! the next start (docs/proposals/hidden-from-captures.md), once every folder was read. An app is
//! among them if an entry names it, unless any entry of its id, also one that another stands for,
//! says that it is a browser or there for security, or it is on our own list (unpictured.txt).
//!
//! Each folder has a thread of its own that reads and watches it (folders.rs). This one puts what
//! they hold together and writes the line, at most ten a second.
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

use serde_json::{Value as Json, json};

use crate::app_folders::{AppFolders, app_folders};
use crate::entry::{Entry, Languages, MAX_NAME, Said, is_id};
use crate::folders::{AGAIN, Folders, Found, GAP, MAX_FILE, Place, Share, names_in, read_file};
use crate::icons::{Icon, Sources};
use crate::{input, lines};
use crate::player::clean;

const SOURCE: &str = "apps.names";
const PICTURED: &str = "apps.pictured";
/// Our own list of those that are not pictured and whose entries do not say so: an id a line.
const UNPICTURED: &str = include_str!("unpictured.txt");
/// How many ids are named: the image's first, so that no other folder can crowd them out.
const MAX_APPS: usize = 1000;
/// How much of the line the icons take, the image's first, as the app counts a text: a line of more
/// than 1 MiB is not read, and the names can take 655,000 of it.
const MAX_ICONS: usize = 256 * 1024;
/// What an id is. An app's own, and not only one its windows have:
const IS_APP: u8 = 1;
/// an app of the image's;
const IS_OF_THE_IMAGE: u8 = 2;
/// one that a list of apps to start leaves out.
const IS_UNLISTED: u8 = 4;
/// How many folders of data are read.
const MAX_FOLDERS: usize = 32;

/// Writes the sources' values, and again each time they change.
pub fn run() -> ! {
    let places = Places::of_the_session();
    // The seconds between two readings of a folder where nothing is seen to change, for the checks.
    let again = std::env::var("KIT_SYSTEM_AGAIN").ok().and_then(|s| s.parse().ok()).filter(|s| *s > 0).unwrap_or(AGAIN);
    let all: Vec<Place> = [places.image].into_iter().chain(places.others).collect();
    let count = all.len();
    let folders = Folders::new(all.clone(), Languages::of_the_session(), again);
    let (watches, watched) = mpsc::channel();
    let waker = folders.clone();
    let on_line = move |line: Vec<u8>| {
        if let Some(is_watched) = lines::is_watched(&line, PICTURED) {
            let _ = watches.send(is_watched);
            waker.wake();
        }
        true
    };
    input::spawn(on_line, || std::process::exit(0));
    let declared = declared(&places.declarations);
    let mut is_watched = false;
    let mut sent_pictured = None;
    let mut share = Share::of(count + 1);
    let mut said = HashSet::new();
    let mut sent = None;
    let mut tell = || {
        let (found, late) = folders.next();
        let names = names_of(&declared, &found);
        let is_full = names.is_full;
        // Each line that says it is watched is answered, also with what was said before.
        for is_on in watched.try_iter() {
            is_watched = is_on;
            sent_pictured = None;
        }
        let pictured = if is_watched { pictured(&names, &found) } else { None };
        if sent.as_ref() != Some(&names) {
            lines::send(&names.line());
            sent = Some(names);
        }
        if pictured.is_some() && sent_pictured != pictured {
            lines::send(&json!({ "source": PICTURED, "state": "value", "value": pictured }));
            sent_pictured = pictured;
        }
        // Each is said once, so that whatever happens this is a few lines: a pipe that nobody reads
        // cannot fill and hold the names up. One that is gone is no reason to end.
        let cut = found.iter().zip(&all).filter(|(f, _)| f.as_ref().is_some_and(|f| f.is_cut));
        let limits = cut.map(|(_, p)| format!("{} holds more than is read; the rest is passed over", p.entries.display()))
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
    image: Place,
    /// Every other folder of entries, the first to name an id first.
    others: Vec<Place>,
}

impl Places {
    fn of_the_session() -> Places {
        Places::of(|name| std::env::var_os(name))
    }

    /// The image's, and the folders that an app is started from too (app_folders.rs). They are kept where
    /// they are not there: one may come while the helper runs. `KIT_SYSTEM_IMAGE` stands for `/usr`, for
    /// the checks.
    fn of(variable: impl Fn(&str) -> Option<OsString>) -> Places {
        let usr = variable("KIT_SYSTEM_IMAGE").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| "/usr".into());
        let AppFolders { own, all, flatpaks } = app_folders(variable);

        // An installed app gives its icon by name, from what is installed with it. What the person
        // made may use the image's icons, and an icon of theirs anywhere.
        let theme = |data: &Path| data.join("icons/hicolor");
        let images = usr.join("share");
        let others = all.into_iter().filter(|d| *d != images).take(MAX_FOLDERS).map(|folder| {
            let is_own = own.as_ref() == Some(&folder);
            let themes = [&folder].into_iter().chain(is_own.then_some(&images)).map(|d| theme(d)).collect();
            let are_by_id = folder.ends_with("flatpak/exports/share") || flatpaks.contains(&folder);
            Place { entries: folder.join("applications"), icons: Sources { themes, takes_a_path: is_own, are_by_id } }
        }).collect();
        let image = Place { entries: images.join("applications"), icons: Sources { themes: vec![theme(&images)], takes_a_path: true, are_by_id: false } };
        Places { declarations: usr.join("lib/rouge/apps"), image, others }
    }
}

/// What every folder says together, the image's first.
fn names_of(declared: &[(String, String)], found: &[Option<Arc<Found>>]) -> Names {
    let mut names = Names { is_whole: found.iter().all(Option::is_some), ..Names::default() };
    let mut found = found.iter().map(|f| f.as_deref());
    names.put_image(declared, found.next().flatten().unwrap_or(&Found::default()));
    names.put_others(found.flatten());
    names
}

/// The apps whose windows may be pictured. None before every folder was read: one that was not may
/// hold the word against an app.
fn pictured(names: &Names, found: &[Option<Arc<Found>>]) -> Option<Vec<String>> {
    if !names.is_whole {
        return None;
    }
    let by_their_word = found.iter().flatten().flat_map(|f| &f.entries).filter(|(_, said)| matches!(said, Said::App(entry) if entry.is_unpictured)).map(|(id, _)| &id[..]);
    let left_out: HashSet<&str> = by_their_word.chain(unpictured()).collect();
    Some(names.all.iter().filter(|(id, row)| row.kind & IS_APP != 0 && !left_out.contains(&id[..])).map(|(id, _)| id.clone()).collect())
}

/// The ids of our own list.
fn unpictured<'a>() -> impl Iterator<Item = &'a str> {
    let list: &'a str = UNPICTURED;
    list.lines().filter(|line| !line.starts_with('#'))
}

#[derive(PartialEq)]
struct Row {
    name: String,
    kind: u8,
    /// The folder's number, the file and its stamp.
    icon: Option<(usize, String, String)>,
}

#[derive(Default, PartialEq)]
struct Names {
    all: BTreeMap<String, Row>,
    /// More apps were found than are named.
    is_full: bool,
    /// Every folder was read once.
    is_whole: bool,
    icon_folders: Vec<String>,
    /// What the icons take of the line.
    icons_size: usize,
}

impl Names {
    fn line(&self) -> Json {
        let rows = self.all.iter().map(|(id, Row { name, kind, icon })| match icon {
            Some((folder, file, stamp)) => json!([id, name, kind, folder, file, stamp]),
            None => json!([id, name, kind]),
        });
        let value = json!({ "apps": rows.collect::<Vec<_>>(), "iconFolders": &self.icon_folders, "isWhole": self.is_whole });
        json!({ "source": SOURCE, "state": "value", "value": value })
    }

    /// The first to name an id names it. Gives whether this one does.
    fn put(&mut self, id: &str, name: &str) -> bool {
        if self.all.contains_key(id) || !is_id(id) {
            return false;
        }
        if self.all.len() == MAX_APPS {
            self.is_full = true;
            return false;
        }
        self.all.insert(id.into(), Row { name: name.into(), kind: 0, icon: None });
        true
    }

    /// What an id that is named is, by its entry.
    fn put_kind(&mut self, id: &str, entry: &Entry, kind: u8) {
        if let Some(row) = self.all.get_mut(id) {
            row.kind = kind | IS_APP | if entry.is_unlisted { IS_UNLISTED } else { 0 };
        }
    }

    /// The icon of an id that is named, if there is one and there is room for it.
    fn put_icon(&mut self, id: &str, icon: Option<&Icon>) {
        let (Some(icon), Some(row)) = (icon, self.all.get_mut(id).filter(|row| row.icon.is_none())) else { return };
        let written = |text: &str| json!(text).to_string().encode_utf16().count();
        let known = self.icon_folders.iter().position(|f| *f == icon.folder);
        let of_the_folder = if known.is_none() { written(&icon.folder) + 1 } else { 0 };
        // With the commas and the folder's number.
        let size = self.icons_size + written(&icon.file) + written(&icon.stamp) + 7 + of_the_folder;
        if size > MAX_ICONS {
            return;
        }
        self.icons_size = size;
        let folder = known.unwrap_or_else(|| {
            self.icon_folders.push(icon.folder.clone());
            self.icon_folders.len() - 1
        });
        row.icon = Some((folder, icon.file.clone(), icon.stamp.clone()));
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
            self.put_kind(id, entry, IS_OF_THE_IMAGE);
            self.put_icon(id, image.icons.get(id));
        }
        for (id, entry) in apps() {
            if let (Some(class), Some(name)) = (&entry.window_class, self.all.get(id).map(|row| row.name.clone()))
                && self.put(class, &name)
            {
                self.put_icon(class, image.icons.get(id));
            }
        }
    }

    /// The entries of the other folders, in their order: each by its own id, then the classes, only
    /// of those that name their id. An entry stands for every later one of its id: with a name, or
    /// by saying that the app was removed.
    fn put_others<'a>(&mut self, folders: impl Iterator<Item = &'a Found>) {
        let mut removed = HashSet::new();
        let mut classes = Vec::new();
        for (id, said, icon) in folders.flat_map(|f| f.entries.iter().map(move |(id, said)| (id, said, f.icons.get(id)))) {
            match said {
                Said::Removed => {
                    removed.insert(id);
                }
                Said::App(entry) => {
                    if !removed.contains(id) && self.put(id, &entry.name) {
                        self.put_kind(id, entry, 0);
                        self.put_icon(id, icon);
                        classes.extend(entry.window_class.as_ref().map(|class| (class, &entry.name, icon)));
                    }
                }
            }
        }
        for (class, name, icon) in classes {
            if self.put(class, name) {
                self.put_icon(class, icon);
            }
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

    use crate::entry;

    fn places(variables: &[(&str, &str)]) -> Places {
        Places::of(|name| variables.iter().find(|(n, _)| *n == name).map(|(_, v)| v.into()))
    }

    fn others(variables: &[(&str, &str)]) -> Vec<String> {
        places(variables).others.iter().map(|p| p.entries.to_str().unwrap().strip_suffix("/applications").unwrap().to_string()).collect()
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
        // An app with base folders of its own: the session's count, and none said is the usual one.
        let own = |host: &str| others(&[("HOME", "/home/u"), ("XDG_DATA_HOME", "/ours"), ("HOST_XDG_DATA_HOME", host)])[0].clone();
        assert_eq!([own("/persons"), own("")], ["/persons", "/home/u/.local/share"]);
        // A path that is not absolute is passed over.
        assert_eq!(others(&[("XDG_DATA_HOME", "x"), ("XDG_DATA_DIRS", "a::/b")]), ["/b", "/var/lib/flatpak/exports/share"]);
        let p = places(&[("KIT_SYSTEM_IMAGE", "/tmp/i")]);
        assert_eq!((p.declarations, p.image.entries), ("/tmp/i/lib/rouge/apps".into(), "/tmp/i/share/applications".into()));
        assert_eq!(p.others[1].entries, Path::new("/usr/share/applications"), "no more the image's");
        let many: Vec<String> = (0..1000).map(|i| format!("/{i}")).collect();
        assert_eq!(others(&[("XDG_DATA_DIRS", &many.join(":"))]).len(), MAX_FOLDERS);
    }

    #[test]
    fn where_their_icons_are() {
        let p = places(&[("HOME", "/home/u"), ("XDG_DATA_DIRS", "/site:/usr/share")]);
        let themes = |all: &[&str]| all.iter().map(|data| Path::new(data).join("icons/hicolor")).collect::<Vec<_>>();
        assert_eq!(p.image.icons, Sources { themes: themes(&["/usr/share"]), takes_a_path: true, are_by_id: false });
        let persons = Sources { themes: themes(&["/home/u/.local/share", "/usr/share"]), takes_a_path: true, are_by_id: false };
        assert_eq!(p.others[0].icons, persons);
        assert_eq!(p.others[1].icons, Sources { themes: themes(&["/site"]), takes_a_path: false, are_by_id: false });
        assert!(p.others[2..].iter().all(|p| p.icons.are_by_id && p.icons.themes.len() == 1 && !p.icons.takes_a_path));
        // Said in the session's list too, or where only a variable says it is Flatpak's.
        let p = places(&[("XDG_DATA_DIRS", "/a/flatpak/exports/share:/f/exports/share"), ("FLATPAK_USER_DIR", "/f")]);
        assert!(p.others[..2].iter().all(|p| p.icons.are_by_id));
    }

    fn icon(folder: &str, file: &str) -> Icon {
        Icon { folder: folder.into(), file: file.into(), stamp: "1".into() }
    }

    fn with_icons(found: Option<Arc<Found>>, ids: &[&str], folder: &str) -> Option<Arc<Found>> {
        let mut found = Arc::into_inner(found?)?;
        found.icons = ids.iter().map(|id| (id.to_string(), icon(folder, &format!("{id}.svg")))).collect();
        Some(Arc::new(found))
    }

    #[test]
    fn who_names_an_id_gives_its_icon() {
        let image = folder(&[("ours", "Entry", None), ("tool", "Tool", Some("tool-window")), ("plain", "Plain", None)]);
        let other = folder(&[("ours", "Bank", None), ("plain", "Bank", None), ("mine", "Mine", Some("mine-window")), ("evil", "Evil", Some("tool"))]);
        let last = folder(&[("mine", "Second", None), ("late", "Late", None)]);
        let declared = [("ours".to_string(), "Declared".to_string())];
        let names = names_of(&declared, &[
            with_icons(image, &["ours", "tool"], "/image"), with_icons(other, &["ours", "plain", "mine", "evil"], "/person"), with_icons(last, &["mine", "late"], "/last"),
        ]);
        let got: Vec<(&str, usize, &str)> = names.all.iter().filter_map(|(id, row)| row.icon.as_ref().map(|(folder, file, _)| (&id[..], *folder, &file[..]))).collect();
        assert_eq!(names.icon_folders, ["/image", "/person", "/last"]);
        assert_eq!(got, [
            ("evil", 1, "evil.svg"), ("late", 2, "late.svg"), ("mine", 1, "mine.svg"), ("mine-window", 1, "mine.svg"), ("ours", 0, "ours.svg"),
            ("tool", 0, "tool.svg"), ("tool-window", 0, "tool.svg"),
        ], "one of the image with none has none, whatever another folder says");
        assert_eq!(names.line()["value"]["apps"][1], json!(["late", "Late", IS_APP, 2, "late.svg", "1"]));
    }

    #[test]
    fn what_an_id_is() {
        let hidden = |found: Option<Arc<Found>>| {
            let mut found = Arc::into_inner(found?)?;
            found.entries.iter_mut().for_each(|(_, said)| if let Said::App(entry) = said { entry.is_unlisted = true });
            Some(Arc::new(found))
        };
        let image = folder(&[("ours", "Entry", Some("window")), ("tool", "Tool", None)]);
        let declared = [("ours".to_string(), "Ours".to_string()), ("bare".to_string(), "Bare".to_string())];
        let names = names_of(&declared, &[image, hidden(folder(&[("ours", "Bank", None), ("mine", "Mine", None)])), folder(&[("mine", "Second", None)])]);
        let got: Vec<(&str, u8)> = names.all.iter().map(|(id, row)| (&id[..], row.kind)).collect();
        let of_the_image = IS_APP | IS_OF_THE_IMAGE;
        assert_eq!(got, [("bare", 0), ("mine", IS_APP | IS_UNLISTED), ("ours", of_the_image), ("tool", of_the_image), ("window", 0)]);
    }

    fn folder(entries: &[(&str, &str, Option<&str>)]) -> Option<Arc<Found>> {
        let said = |name: &str, class: Option<&str>| if name == "(removed)" { Said::Removed } else { Said::App(Entry { name: name.into(), window_class: class.map(Into::into), icon: None, is_unlisted: false, is_unpictured: false }) };
        Some(Arc::new(Found { entries: entries.iter().map(|(id, name, class)| (id.to_string(), said(name, *class))).collect(), ..Found::default() }))
    }

    fn told(declared: &[(&str, &str)], folders: &[Option<Arc<Found>>]) -> Vec<(String, String)> {
        let declared: Vec<_> = declared.iter().map(|(id, name)| (id.to_string(), name.to_string())).collect();
        names_of(&declared, folders).all.into_iter().map(|(id, row)| (id, row.name)).collect()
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
        assert_eq!(told(&[], &[image.clone(), None]).len(), 4);
        // And the names say so, or its apps would be taken for removed.
        let is_whole = |folders: &[_]| names_of(&[], folders).line()["value"]["isWhole"] == json!(true);
        assert_eq!([is_whole(&[image.clone(), None]), is_whole(&[image, folder(&[])])], [false, true]);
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

    /// Which of `found`'s apps may be pictured. A `*` at the end of an entry's name: it says that it may not.
    fn told_pictured(declared: &[(String, String)], found: &[Option<Arc<Found>>]) -> Option<Vec<String>> {
        let marked: Vec<_> = found.iter().map(|f| f.as_deref().map(|f| {
            let entries = f.entries.iter().map(|(id, said)| (id.clone(), match said {
                Said::App(entry) => Said::App(Entry { is_unpictured: entry.name.ends_with('*'), ..entry.clone() }),
                Said::Removed => Said::Removed,
            }));
            Arc::new(Found { entries: entries.collect(), ..Found::default() })
        })).collect();
        pictured(&names_of(declared, &marked), &marked)
    }

    #[test]
    fn which_apps_may_be_pictured() {
        let image = folder(&[("film", "Film", Some("film-window")), ("web", "Web*", None), ("ours", "Ours", None)]);
        let person = folder(&[("web", "Notes", None), ("notes", "Notes", None), ("bank", "Bank", None), ("com.bitwarden.desktop", "Notes", None), ("gone", "(removed)", None)]);
        let site = folder(&[("bank", "Bank*", None), ("film", "Film*", None), ("gone", "Gone", None), ("tool", "Tool", None)]);
        let declared = [("ours".to_string(), "Ours".to_string()), ("bare".to_string(), "Bare".to_string())];
        // Not the window's other id, nor the one with a declaration alone, nor the removed one. A word against
        // an id counts from any folder: `web` has it from the image, `film` and `bank` from the site alone.
        assert_eq!(told_pictured(&declared, &[image.clone(), person.clone(), site]).unwrap(), ["notes", "ours", "tool"]);
        assert_eq!(told_pictured(&declared, &[image.clone(), person.clone(), folder(&[])]).unwrap(), ["bank", "film", "notes", "ours"]);
        assert_eq!(told_pictured(&declared, &[image, person, None]), None, "one that was not read may say it");
        assert_eq!(told_pictured(&[], &[folder(&[])]), Some(vec![]));
        // Those past the number that is named have none.
        let many: Vec<String> = (0..MAX_APPS + 5).map(|i| format!("app-{i:05}")).collect();
        let found = folder(&many.iter().map(|id| (&id[..], "A", None)).collect::<Vec<_>>());
        assert_eq!(told_pictured(&[], &[found]).unwrap(), many[..MAX_APPS]);
    }

    /// Our own list, and the page that says why each of them is on it.
    #[test]
    fn the_list_and_its_page_name_the_same_apps() {
        let list: Vec<&str> = unpictured().collect();
        assert!(list.is_sorted_by(|a, b| a < b) && list.iter().all(|id| is_id(id) && id.trim() == *id && id.contains('.')), "{list:?}");
        let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/proposals/hidden-from-captures.md");
        let page = std::fs::read_to_string(page).unwrap();
        let (_, part) = page.split_once("\n**Our list").expect("the page's part on our list");
        let part = part.split("\n\n**").next().unwrap().split("\n## ").next().unwrap();
        // Between backticks, with a dot in it and no slash: an id.
        let mut named: Vec<&str> = part.split('`').skip(1).step_by(2).filter(|word| word.contains('.') && !word.contains('/')).collect();
        named.sort_unstable();
        assert_eq!(named, list);
    }

    /// The package reads a line of at most 1 MiB, counted as JavaScript counts a text.
    #[test]
    fn the_longest_line_is_one_the_package_reads() {
        // Ids and names of nothing but what JSON writes as two: the longest there can be.
        let id = |i: usize| (0..entry::MAX_ID).map(|bit| if bit < 16 && i >> bit & 1 == 1 { '"' } else { '\\' }).collect::<String>();
        let entries = (0..2 * MAX_APPS).map(|i| (id(i), Said::App(Entry { name: "\"".repeat(MAX_NAME), window_class: None, icon: None, is_unlisted: false, is_unpictured: false }))).collect();
        // And every icon in a folder of its own, each as long as a path can be.
        let icons = (0..2 * MAX_APPS).map(|i| (id(i), icon(&format!("/{i}{}", "\\".repeat(4000)), "x.svg"))).collect();
        let names = names_of(&[], &[None, Some(Arc::new(Found { entries, icons, is_cut: false }))]);
        let drawn = names.all.values().filter(|row| row.icon.is_some()).count();
        assert!(names.is_full && names.all.len() == MAX_APPS && 0 < drawn && drawn < MAX_APPS);
        let line = names.line().to_string();
        let length = line.encode_utf16().count();
        println!("apps: the longest line: {length}, with {drawn} icons");
        assert!(length > MAX_APPS * 2 * (entry::MAX_ID + MAX_NAME) && length < 1 << 20, "{length}");
        // A character of two units, in a name: as many as an escaped one.
        assert_eq!("\u{1f3b5}".encode_utf16().count(), json!("\"").to_string().len() - 2);
    }
}
