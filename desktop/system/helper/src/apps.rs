//! The apps family: the source `apps.names`, the name of every installed app by its id.
//!
//! What the app is told, one line each time it changes:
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
//! Each folder has a thread of its own that reads and watches it (folders.rs). This one puts what
//! they hold together and writes the line, at most ten a second.
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::app_folders::{AppFolders, IMAGE_APPS, app_folders};
use crate::entry::{Entry, Languages, MAX_NAME, Said, is_id};
use crate::folders::{AGAIN, Folders, Found, GAP, MAX_FILE, Place, Share, names_in, read_file};
use crate::icons::{Icon, Sources};
use crate::lines;
use crate::player::clean;

const SOURCE: &str = "apps.names";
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
/// one of ours that stays running with no window (`kit.runsWithoutWindow` in its declaration).
const STAYS: u8 = 8;
/// How many of the folders, the first, are the image's: `/usr/share` and the image's installation.
const FOLDERS_OF_THE_IMAGE: usize = 2;
/// How many folders of data are read.
const MAX_FOLDERS: usize = 32;

/// Writes the source's value, and again each time it changes.
pub fn run() -> ! {
    let places = Places::of_the_session();
    let declared = declared(&places.declarations);
    // The seconds between two readings of a folder where nothing is seen to change, for the checks.
    let again = std::env::var("KIT_SYSTEM_AGAIN").ok().and_then(|s| s.parse().ok()).filter(|s| *s > 0).unwrap_or(AGAIN);
    let all: Vec<Place> = [places.image].into_iter().chain(places.others).collect();
    let count = all.len();
    let folders = Folders::new(all.clone(), Languages::of_the_session(), again);
    let mut share = Share::of(count + 1);
    let mut said = HashSet::new();
    let mut sent = None;
    let mut tell = || {
        let (found, late) = folders.next();
        let names = names_of(&declared, &found, FOLDERS_OF_THE_IMAGE);
        let is_full = names.is_full;
        if sent.as_ref() != Some(&names) {
            lines::send(&names.line());
            sent = Some(names);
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
        // The image's installation is a part of `/usr`, and moves with it for the checks.
        let installation = usr.join(Path::new(IMAGE_APPS).strip_prefix("/usr").unwrap_or(Path::new("")));
        let moved = |d: PathBuf| if d == Path::new(IMAGE_APPS) { installation.clone() } else { d };
        let mut others: Vec<PathBuf> = all.into_iter().filter(|d| *d != images).map(moved).collect();
        // The person's own is the last, and stays however many come before it.
        if others.len() > MAX_FOLDERS {
            let persons = others.pop_if(|d| own.as_ref() == Some(d));
            others.truncate(MAX_FOLDERS - usize::from(persons.is_some()));
            others.extend(persons);
        }
        let others = others.into_iter().map(|folder| {
            let is_own = own.as_ref() == Some(&folder);
            let themes = [&folder].into_iter().chain(is_own.then_some(&images)).map(|d| theme(d)).collect();
            let are_by_id = folder.ends_with("flatpak/exports/share") || flatpaks.contains(&folder) || folder == installation;
            Place { entries: folder.join("applications"), icons: Sources { themes, takes_a_path: is_own, are_by_id } }
        }).collect();
        let image = Place { entries: images.join("applications"), icons: Sources { themes: vec![theme(&images)], takes_a_path: true, are_by_id: false } };
        Places { declarations: usr.join("lib/rouge/apps"), image, others }
    }
}

/// What every folder says together. The first `of_image` are the image's.
fn names_of(declared: &[Declared], found: &[Option<Arc<Found>>], of_image: usize) -> Names {
    let mut names = Names { is_whole: found.iter().all(Option::is_some), ..Names::default() };
    let mut found = found.iter().map(|f| f.as_deref());
    names.put_image(declared, found.next().flatten().unwrap_or(&Found::default()));
    found.by_ref().take(of_image - 1).flatten().for_each(|installed| names.put_image(&[], installed));
    names.put_others(found.flatten());
    names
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
            row.kind = (row.kind & STAYS) | kind | IS_APP | if entry.is_unlisted { IS_UNLISTED } else { 0 };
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
    fn put_image(&mut self, declared: &[Declared], image: &Found) {
        for Declared { id, name, stays } in declared {
            if self.put(id, name)
                && *stays
                && let Some(row) = self.all.get_mut(id)
            {
                row.kind = STAYS;
            }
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

/// What one of our apps declares.
struct Declared {
    id: String,
    name: String,
    stays: bool,
}

/// Our apps' names, from their declarations. One without a name is left to its desktop entry.
/// Not watched: the image does not change while it runs.
fn declared(folder: &Path) -> Vec<Declared> {
    let mut all = Vec::new();
    let mut buffer = Vec::new();
    for (name, _) in names_in(folder).names {
        if !read_file(&folder.join(name).join("package.json"), MAX_FILE, &mut buffer) {
            continue;
        }
        let Ok(declaration) = serde_json::from_slice::<Json>(&buffer) else { continue };
        let said = |key: &str| declaration["kit"][key].as_str();
        if let (Some(id), Some(name)) = (said("id"), said("name").and_then(|n| clean(n, MAX_NAME))) {
            let stays = declaration["kit"]["runsWithoutWindow"] == true;
            all.push(Declared { id: id.to_string(), name, stays });
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::entry;

    const IMAGE: &str = "/usr/share/rouge/flatpak/core/exports/share";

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
            [IMAGE, "/usr/local/share", "/home/u/config/flatpak/exports/share", "/home/u/config/xdg/data/flatpak/exports/share",
             "/var/lib/flatpak/exports/share", "/home/u/config/xdg/data"]
        );
        // As a program of the session has it: the same folders but the one it need not guess.
        assert_eq!(
            others(&[("HOME", "/home/u"), ("XDG_DATA_HOME", "/home/u/config/xdg/data"), ("FLATPAK_USER_DIR", "/home/u/config/flatpak"),
                     ("XDG_DATA_DIRS", "/home/u/config/flatpak/exports/share:/var/lib/flatpak/exports/share:/usr/local/share:/usr/share")]),
            [IMAGE, "/home/u/config/flatpak/exports/share", "/var/lib/flatpak/exports/share", "/usr/local/share", "/home/u/config/xdg/data"]
        );
        // Another system's session, and one that says nothing.
        assert_eq!(
            others(&[("HOME", "/home/u")]),
            [IMAGE, "/usr/local/share", "/home/u/config/flatpak/exports/share", "/home/u/.local/share/flatpak/exports/share", "/var/lib/flatpak/exports/share",
             "/home/u/.local/share"]
        );
        assert_eq!(others(&[]), [IMAGE, "/usr/local/share", "/var/lib/flatpak/exports/share"]);
        assert_eq!(others(&[("FLATPAK_SYSTEM_DIR", "/srv/flatpak")]), [IMAGE, "/usr/local/share", "/srv/flatpak/exports/share"]);
        // An app with base folders of its own: the session's count, and none said is the usual one.
        let own = |host: &str| others(&[("HOME", "/home/u"), ("XDG_DATA_HOME", "/ours"), ("HOST_XDG_DATA_HOME", host)]).pop().unwrap();
        assert_eq!([own("/persons"), own("")], ["/persons", "/home/u/.local/share"]);
        // A path that is not absolute is passed over.
        assert_eq!(others(&[("XDG_DATA_HOME", "x"), ("XDG_DATA_DIRS", "a::/b")]), [IMAGE, "/b", "/var/lib/flatpak/exports/share"]);
        let p = places(&[("KIT_SYSTEM_IMAGE", "/tmp/i")]);
        assert_eq!((p.declarations, p.image.entries), ("/tmp/i/lib/rouge/apps".into(), "/tmp/i/share/applications".into()));
        assert_eq!(p.others[2].entries, Path::new("/usr/share/applications"), "no more the image's");
        assert_eq!(p.others[0].entries, Path::new("/tmp/i/share/rouge/flatpak/core/exports/share/applications"));
        assert!(p.others[0].icons.are_by_id);
        let many: Vec<String> = (0..1000).map(|i| format!("/{i}")).collect();
        assert_eq!(others(&[("XDG_DATA_DIRS", &many.join(":"))]).len(), MAX_FOLDERS);
        let kept = others(&[("XDG_DATA_HOME", "/own"), ("XDG_DATA_DIRS", &many.join(":"))]);
        assert_eq!((kept.len(), kept.last().unwrap().as_str()), (MAX_FOLDERS, "/own"));
        // The person's own in the session's list too is still the last.
        assert_eq!(others(&[("XDG_DATA_HOME", "/own"), ("XDG_DATA_DIRS", "/own:/site")])[..], [IMAGE, "/site", "/var/lib/flatpak/exports/share", "/own"]);
    }

    #[test]
    fn where_their_icons_are() {
        let p = places(&[("HOME", "/home/u"), ("XDG_DATA_DIRS", "/site:/usr/share")]);
        let themes = |all: &[&str]| all.iter().map(|data| Path::new(data).join("icons/hicolor")).collect::<Vec<_>>();
        assert_eq!(p.image.icons, Sources { themes: themes(&["/usr/share"]), takes_a_path: true, are_by_id: false });
        let persons = Sources { themes: themes(&["/home/u/.local/share", "/usr/share"]), takes_a_path: true, are_by_id: false };
        let (last, installed) = p.others.split_last().unwrap();
        assert_eq!(last.icons, persons);
        assert!(installed[0].icons.are_by_id && !installed[0].icons.takes_a_path, "the image's installation");
        assert_eq!(installed[1].icons, Sources { themes: themes(&["/site"]), takes_a_path: false, are_by_id: false });
        assert!(installed[2..].iter().all(|p| p.icons.are_by_id && p.icons.themes.len() == 1 && !p.icons.takes_a_path));
        // Said in the session's list too, or where only a variable says it is Flatpak's.
        let p = places(&[("XDG_DATA_DIRS", "/a/flatpak/exports/share:/f/exports/share"), ("FLATPAK_USER_DIR", "/f")]);
        assert!(p.others[..3].iter().all(|p| p.icons.are_by_id));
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
        let declared = [Declared { id: "ours".into(), name: "Declared".into(), stays: false }];
        let names = names_of(&declared, &[
            with_icons(image, &["ours", "tool"], "/image"), with_icons(other, &["ours", "plain", "mine", "evil"], "/person"), with_icons(last, &["mine", "late"], "/last"),
        ], 1);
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
        let ours = |id: &str, name: &str, stays| Declared { id: id.into(), name: name.into(), stays };
        let declared = [ours("ours", "Ours", true), ours("bare", "Bare", false)];
        let names = names_of(&declared, &[image, hidden(folder(&[("ours", "Bank", None), ("mine", "Mine", None)])), folder(&[("mine", "Second", None)])], 1);
        let got: Vec<(&str, u8)> = names.all.iter().map(|(id, row)| (&id[..], row.kind)).collect();
        let of_the_image = IS_APP | IS_OF_THE_IMAGE;
        assert_eq!(got, [("bare", 0), ("mine", IS_APP | IS_UNLISTED), ("ours", of_the_image | STAYS), ("tool", of_the_image), ("window", 0)]);
    }

    fn folder(entries: &[(&str, &str, Option<&str>)]) -> Option<Arc<Found>> {
        let said = |name: &str, class: Option<&str>| if name == "(removed)" { Said::Removed } else { Said::App(Entry { name: name.into(), window_class: class.map(Into::into), icon: None, is_unlisted: false }) };
        Some(Arc::new(Found { entries: entries.iter().map(|(id, name, class)| (id.to_string(), said(name, *class))).collect(), ..Found::default() }))
    }

    fn told(declared: &[(&str, &str)], folders: &[Option<Arc<Found>>]) -> Vec<(String, String)> {
        let declared: Vec<_> = declared.iter().map(|(id, name)| Declared { id: id.to_string(), name: name.to_string(), stays: false }).collect();
        names_of(&declared, folders, 1).all.into_iter().map(|(id, row)| (id, row.name)).collect()
    }

    fn pairs(want: &[(&str, &str)]) -> Vec<(String, String)> {
        want.iter().map(|(id, name)| (id.to_string(), name.to_string())).collect()
    }

    #[test]
    fn the_images_installation_is_the_images() {
        let found = [
            folder(&[("tool", "Tool", None)]),
            folder(&[("com.rougeos.Software", "Software", Some("software-window"))]),
            folder(&[("com.rougeos.Software", "An Old Copy", None), ("theirs", "Theirs", None)]),
        ];
        let names = names_of(&[], &found, FOLDERS_OF_THE_IMAGE);
        let got: Vec<(&str, &str, u8)> = names.all.iter().map(|(id, row)| (&id[..], &row.name[..], row.kind)).collect();
        let of_the_image = IS_APP | IS_OF_THE_IMAGE;
        assert_eq!(got, [("com.rougeos.Software", "Software", of_the_image), ("software-window", "Software", 0), ("theirs", "Theirs", IS_APP), ("tool", "Tool", of_the_image)]);
        // Not read yet, it is not taken for the folder after it.
        let names = names_of(&[], &[found[0].clone(), None, found[2].clone()], FOLDERS_OF_THE_IMAGE);
        assert_eq!(names.all["com.rougeos.Software"].kind, IS_APP);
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
        let is_whole = |folders: &[_]| names_of(&[], folders, 1).line()["value"]["isWhole"] == json!(true);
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

    /// The package reads a line of at most 1 MiB, counted as JavaScript counts a text.
    #[test]
    fn the_longest_line_is_one_the_package_reads() {
        // Ids and names of nothing but what JSON writes as two: the longest there can be.
        let id = |i: usize| (0..entry::MAX_ID).map(|bit| if bit < 16 && i >> bit & 1 == 1 { '"' } else { '\\' }).collect::<String>();
        let entries = (0..2 * MAX_APPS).map(|i| (id(i), Said::App(Entry { name: "\"".repeat(MAX_NAME), window_class: None, icon: None, is_unlisted: false }))).collect();
        // And every icon in a folder of its own, each as long as a path can be.
        let icons = (0..2 * MAX_APPS).map(|i| (id(i), icon(&format!("/{i}{}", "\\".repeat(4000)), "x.svg"))).collect();
        let names = names_of(&[], &[None, Some(Arc::new(Found { entries, icons, is_cut: false }))], 1);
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
