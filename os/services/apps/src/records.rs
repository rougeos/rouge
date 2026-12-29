//! The record of an installed app, `~/apps/<id>/app.toml` (spec 03, 4.2), and
//! the copy of all of them that the service reads. An app in its sandbox is
//! given only folders inside `~/apps/<id>`, never that folder, so it can
//! neither read nor change its record. Only the second half writes, one at a
//! time (halves.rs): after an install or an update, around a removal, and at
//! each start of the service.
//!
//! The service cannot see `~/apps`: it reads what sources send. So the copy,
//! `rouge-records/index.json` in the account's installation, which the
//! service's unit only reads. The records are the truth.

use crate::apps::{install_of, Apps};
use crate::catalogue;
use crate::flatpak::{Installed, Kind};
use crate::names;
use crate::wire::{InstalledIcon, KeptApp, KeptBranch, Or, Place, PictureKind};
use rouge_peer::state;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error, Read, Result as Io};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The record's name in the app's folder.
pub const FILE: &str = "app.toml";
/// The folder of the copy, in the account's installation.
pub const COPY_DIR: &str = "rouge-records";
const COPY: &str = "index.json";
const RECORD_MAX: usize = 64 << 10;
const COPY_MAX: usize = 4 << 20;
/// How many kept apps `List` says; it says how many more there are.
pub const KEPT_MAX: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Installed,
    /// The program is gone, or going; the data is kept.
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Branch {
    pub branch: String,
    pub source: String,
    /// Random, made at the install and kept through updates.
    pub installation: String,
    pub installed: u64,
    /// What tells Flatpak's install: another one is another install.
    pub flatpak: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub name: Option<String>,
    /// The file beside the record, kept from a removal.
    pub icon: Option<String>,
    pub state: State,
    pub removed: Option<u64>,
    pub branches: Vec<Branch>,
}

pub type All = BTreeMap<String, Record>;

impl Record {
    /// TOML, one value a line. A text is written as JSON writes it, which
    /// TOML reads the same.
    pub fn write(&self) -> String {
        let text = |t: &str| serde_json::to_string(t).unwrap_or_default();
        let mut out = format!("# Written by the apps service.\nid = {}\n", text(&self.id));
        for (key, value) in [("name", &self.name), ("icon", &self.icon)] {
            if let Some(value) = value {
                out += &format!("{key} = {}\n", text(value));
            }
        }
        out += &format!("state = \"{}\"\n", if self.state == State::Installed { "installed" } else { "removed" });
        if let Some(removed) = self.removed {
            out += &format!("removed = {removed}\n");
        }
        for b in &self.branches {
            out += &format!(
                "\n[[branch]]\nbranch = {}\nsource = {}\ninstallation = {}\ninstalled = {}\nflatpak = {}\n",
                text(&b.branch),
                text(&b.source),
                text(&b.installation),
                b.installed,
                text(&b.flatpak)
            );
        }
        out
    }

    /// Reads what `write` writes. None for anything else.
    pub fn read(text: &str) -> Option<Record> {
        let mut top = BTreeMap::new();
        let mut branches: Vec<BTreeMap<&str, serde_json::Value>> = Vec::new();
        for line in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            if line == "[[branch]]" {
                branches.push(BTreeMap::new());
                continue;
            }
            let (key, value) = line.split_once(" = ")?;
            branches.last_mut().unwrap_or(&mut top).insert(key, serde_json::from_str(value).ok()?);
        }
        let text = |of: &BTreeMap<&str, serde_json::Value>, key| Some(of.get(key)?.as_str()?.to_string());
        let branch = |b: &BTreeMap<&str, serde_json::Value>| {
            Some(Branch { branch: text(b, "branch")?, source: text(b, "source")?, installation: text(b, "installation")?, installed: b.get("installed")?.as_u64()?, flatpak: text(b, "flatpak")? })
        };
        Some(Record {
            id: text(&top, "id")?,
            name: text(&top, "name"),
            icon: text(&top, "icon").filter(|i| i == "icon.png" || i == "icon.svg"),
            state: match text(&top, "state")?.as_str() {
                "installed" => State::Installed,
                "removed" => State::Removed,
                _ => return None,
            },
            removed: top.get("removed").and_then(serde_json::Value::as_u64),
            branches: branches.iter().map(branch).collect::<Option<_>>()?,
        })
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn random() -> Io<String> {
    let mut bytes = [0u8; 16];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// The app's folder, if it is a folder and no link to one.
fn folder(home: &Path, id: &str) -> PathBuf {
    home.join("apps").join(id)
}

fn is_folder(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|m| m.is_dir())
}

/// The folder, made for one that is not there.
fn made(home: &Path, id: &str) -> Io<PathBuf> {
    let folder = folder(home, id);
    if !is_folder(&folder) {
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder)?;
        if !is_folder(&folder) {
            return Err(Error::other("the app's folder is a link"));
        }
    }
    Ok(folder)
}

fn load(home: &Path, id: &str) -> Option<Record> {
    let folder = folder(home, id);
    if !is_folder(&folder) {
        return None;
    }
    let bytes = state::load(&folder, FILE, RECORD_MAX).inspect_err(|e| rouge_peer::log!("rouge-apps: the record of {id} cannot be read: {e}")).ok()??;
    Record::read(std::str::from_utf8(&bytes).ok()?).filter(|r| r.id == id)
}

fn save(home: &Path, record: &Record) -> Io<()> {
    let folder = made(home, &record.id)?;
    state::save(&folder, FILE, record.write().as_bytes(), RECORD_MAX).map_err(Error::other)
}

/// Why the copy says nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum Unread {
    /// What is there is not a copy: cut, or something else's. It is made again
    /// from the records.
    Wrong,
    /// It could not be read this time: nothing is made of that.
    Failed,
}

/// The copy that the service reads. A new account has none, which is a copy
/// of nothing.
pub fn copy(account: &Path) -> Result<All, Unread> {
    match state::load(&account.join(COPY_DIR), COPY, COPY_MAX) {
        Ok(None) => Ok(All::new()),
        Ok(Some(bytes)) => serde_json::from_slice(&bytes).map_err(|e| {
            rouge_peer::log!("rouge-apps: the copy of the records is not one: {e}");
            Unread::Wrong
        }),
        Err(e) => {
            rouge_peer::log!("rouge-apps: the copy of the records cannot be read: {e}");
            Err(if e.kind() == std::io::ErrorKind::InvalidData { Unread::Wrong } else { Unread::Failed })
        }
    }
}

fn save_copy(account: &Path, all: &All) -> Io<()> {
    let dir = account.join(COPY_DIR);
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    let bytes = serde_json::to_vec(all).map_err(Error::other)?;
    if state::load(&dir, COPY, COPY_MAX).ok().flatten().as_deref() == Some(&bytes[..]) {
        return Ok(());
    }
    state::save(&dir, COPY, &bytes, COPY_MAX).map_err(Error::other)
}

/// The branches of each app of the account that the system has no copy of: an
/// app of the image has no record.
fn of_account<'a>(apps: &Apps, account: &'a [Installed]) -> Option<BTreeMap<String, Vec<&'a Installed>>> {
    let image = apps.in_image().ok()?;
    let is_apps = |i: &&Installed| i.piece.kind == Kind::App;
    let theirs: BTreeSet<&str> = image.iter().filter(is_apps).map(|i| i.piece.id.as_str()).collect();
    let mut all: BTreeMap<String, Vec<&Installed>> = BTreeMap::new();
    for i in account.iter().filter(is_apps).filter(|i| !theirs.contains(i.piece.id.as_str())) {
        all.entry(i.piece.id.clone()).or_default().push(i);
    }
    Some(all)
}

/// The record of an app that is installed, from what Flatpak says of it and
/// what was known before: of an install that is the same, its identifier and
/// date stay.
fn installed(apps: &Apps, id: &str, branches: &[&Installed], known: [Option<&Record>; 2]) -> Io<Record> {
    let branch = |i: &&Installed| -> Io<Branch> {
        let (mark, born) = install_of(&apps.folder(&i.piece)).map_err(Error::other)?;
        let known = known.iter().flatten().flat_map(|r| &r.branches).find(|b| b.branch == i.piece.branch && b.flatpak == mark);
        let (installation, installed) = match known {
            Some(b) => (b.installation.clone(), b.installed),
            None => (random()?, born),
        };
        Ok(Branch { branch: i.piece.branch.clone(), source: i.source.clone(), installation, installed, flatpak: mark })
    };
    let current = branches.iter().find(|i| i.is_current).or(branches.first());
    let name = current.and_then(|i| names::clean(i.name.as_deref()?));
    Ok(Record {
        id: id.into(),
        name: name.or_else(|| known.iter().flatten().find_map(|r| r.name.clone())),
        icon: None,
        state: State::Installed,
        removed: None,
        branches: branches.iter().map(branch).collect::<Io<_>>()?,
    })
}

/// A removal that was cut: the record says removed, and an install of it that
/// the removal was about is still there.
pub fn cut_removals(apps: &Apps, home: &Path, account: &[Installed]) -> Vec<String> {
    let is_cut = |(id, branches): &(String, Vec<&Installed>)| {
        let Some(record) = load(home, id).filter(|r| r.state == State::Removed) else { return false };
        branches.iter().any(|i| install_of(&apps.folder(&i.piece)).is_ok_and(|(mark, _)| record.branches.iter().any(|b| b.flatpak == mark)))
    };
    of_account(apps, account).into_iter().flatten().filter(is_cut).map(|(id, _)| id).collect()
}

/// Brings the records up to what is installed, and the copy up to the records.
/// `account` is a whole list that was read: what it does not have is not
/// installed. A record that says removed stays for as long as its install is
/// there: that is `cut_removals`' to finish. An app whose record cannot be
/// read or written keeps its place in the copy, and so its identifier.
///
/// A copy that could not be read stops all of it: what it knew is not to be
/// written over, and the next start tries again. One that is wrong stays wrong,
/// so it is made again from the records, which hold the identifiers. It was
/// of this installation: an app that a record calls installed and that is not
/// here was uninstalled. Only that the person deleted a folder is forgotten.
pub fn sync(apps: &Apps, home: &Path, account: &[Installed]) {
    let Some(ours) = of_account(apps, account) else { return };
    let Ok(image) = apps.in_image() else { return };
    let (known, is_wrong) = match copy(&apps.account) {
        Ok(known) => (known, false),
        Err(Unread::Wrong) => (All::new(), true),
        Err(Unread::Failed) => return,
    };
    let mut all = All::new();
    for (id, branches) in &ours {
        let (there, copied) = (load(home, id), known.get(id));
        let new = match installed(apps, id, branches, [there.as_ref(), copied]) {
            Ok(new) => new,
            Err(e) => {
                rouge_peer::log!("rouge-apps: no record of {id}: {e}");
                all.extend(copied.map(|r| (id.clone(), r.clone())));
                continue;
            }
        };
        let before = there.as_ref().or(copied);
        let is_cut = before.is_some_and(|r| r.state == State::Removed && new.branches.iter().any(|b| r.branches.iter().any(|o| o.flatpak == b.flatpak)));
        // The person deleted the folder of an install that had its record:
        // none is made again.
        let is_deleted = !folder(home, id).exists() && copied.is_some_and(|k| k.branches.iter().any(|o| new.branches.iter().any(|b| b.flatpak == o.flatpak)));
        let record = match before {
            Some(before) if is_cut => before.clone(),
            _ => new,
        };
        if !is_deleted && there.as_ref() != Some(&record) {
            if let Err(e) = save(home, &record) {
                rouge_peer::log!("rouge-apps: the record of {id} is not written: {e}");
                all.insert(id.clone(), copied.cloned().unwrap_or(record));
                continue;
            }
        }
        all.insert(id.clone(), record);
    }
    // What is not installed and has its folder still.
    let is_here: BTreeSet<&str> = account.iter().chain(&image).filter(|i| i.piece.kind == Kind::App).map(|i| i.piece.id.as_str()).collect();
    let folders = std::fs::read_dir(home.join("apps")).into_iter().flatten().flatten().filter_map(|f| f.file_name().into_string().ok());
    for id in folders.filter(|id| !ours.contains_key(id)) {
        let Some(mut record) = load(home, &id) else { continue };
        if record.state == State::Installed {
            // Uninstalled without the service. Only an install that the copy
            // knew was here: a restored account has its records before it has
            // its installation, and the copy lies in that.
            let was_here = !is_here.contains(id.as_str()) && (is_wrong || known.get(&id).is_some_and(|k| k.state == State::Installed));
            if !was_here {
                continue;
            }
            (record.state, record.removed) = (State::Removed, Some(now()));
            // No removal of ours was cut: an install that comes later stays.
            record.branches.iter_mut().for_each(|b| b.flatpak.clear());
            if let Err(e) = save(home, &record) {
                rouge_peer::log!("rouge-apps: the record of {id} does not say that it is removed: {e}");
                // Tried again at the next start, as it was known.
                all.extend(known.get(&id).map(|r| (id.clone(), r.clone())));
                continue;
            }
        }
        all.insert(id, record);
    }
    if let Err(e) = save_copy(&apps.account, &all) {
        rouge_peer::log!("rouge-apps: the copy of the records is not written: {e}");
    }
}

/// Says in the record that the app is removed, with its name and picture,
/// before the program goes. Gives what was there, to put back if the removal
/// fails. None for an app that has no record to write.
pub fn removing(apps: &Apps, home: &Path, id: &str, account: &[Installed]) -> Option<Record> {
    let branches = of_account(apps, account)?.remove(id)?;
    let known = load(home, id).or_else(|| copy(&apps.account).ok()?.remove(id));
    // A folder that the person deleted is not made again: nothing of theirs
    // is left to be said as kept.
    let folder = folder(home, id);
    if !is_folder(&folder) {
        return None;
    }
    let written = installed(apps, id, &branches, [known.as_ref(), None]).and_then(|before| {
        let mut record = before.clone();
        (record.state, record.removed) = (State::Removed, Some(now()));
        let current = branches.iter().find(|i| i.is_current).or(branches.first());
        record.icon = current.and_then(|i| {
            let of = InstalledIcon { id: id.into(), place: Place::Account, commit: i.commit.clone() };
            let (kind, bytes) = catalogue::icon(apps, 128, &of).or_else(|| catalogue::icon(apps, 64, &of))?;
            let name = if kind == PictureKind::Svg { "icon.svg" } else { "icon.png" };
            // Without a picture it is kept all the same.
            state::save(&folder, name, &bytes, bytes.len()).ok().map(|()| name.to_string())
        });
        save(home, &record)?;
        Ok(before)
    });
    written.inspect_err(|e| rouge_peer::log!("rouge-apps: the record of {id} does not say that it is removed: {e}")).ok()
}

/// Puts back what `removing` changed.
pub fn put_back(home: &Path, record: &Record) {
    if let Err(e) = save(home, record) {
        rouge_peer::log!("rouge-apps: the record of {} still says removed: {e}", record.id);
    }
}

/// What `List` says of the apps that were removed and have their data.
pub fn kept(all: &All, home: &Path, installed: &BTreeSet<&str>) -> Vec<KeptApp> {
    let text = |t: &Option<String>| -> Or<String> { t.clone().ok_or("not-given") };
    all.values()
        .filter(|r| r.state == State::Removed && !installed.contains(r.id.as_str()))
        .map(|r| KeptApp {
            id: r.id.clone(),
            name: text(&r.name),
            icon: text(&r.icon.as_ref().map(|i| folder(home, &r.id).join(i).to_string_lossy().into_owned())),
            removed: r.removed.unwrap_or_default(),
            branches: r.branches.iter().map(|b| KeptBranch { branch: b.branch.clone(), source: b.source.clone(), installation: b.installation.clone() }).collect(),
            running: false,
            has_data: "not-known",
        })
        .collect()
}
