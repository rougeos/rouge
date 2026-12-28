//! The volumes that are held open for apps (T2325): one handle on the root of each, whatever the number
//! of files. The kernel does not unmount what a handle is on, so the volume is not closed for a rest
//! while an app that was given a file of it runs, also when the app has nothing open itself.
use std::collections::{BTreeMap, BTreeSet};
use std::os::fd::OwnedFd;

use rustix::fs::{Mode, OFlags};
use serde_json::json;

/// An open or closing volume, as the disks' file has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Volume {
    pub id: String,
    /// Another at each opening, so it stands for the opening.
    pub folder: String,
    pub is_closing: bool,
    /// About to be closed for a rest. Each `soon` is a change of the file's volumes, at which the
    /// document portal is asked anew and the service is told that the volume may rest (`MayRest`).
    pub is_soon: bool,
}

struct Held {
    id: String,
    apps: BTreeSet<String>,
    /// None while the volume is closing.
    handle: Option<OwnedFd>,
}

#[derive(Default)]
pub struct Holds(BTreeMap<String, Held>);

/// The volume's root, reached and not opened (O_PATH): nothing is asked of the drive.
fn handle(folder: &str) -> Option<OwnedFd> {
    let flags = OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    rustix::fs::open(folder, flags, Mode::empty()).ok()
}

impl Holds {
    /// A volume that is not there any more is forgotten, one that is closing is let go of, and one
    /// that is open again, after an eject that was refused or given up, is held again.
    pub fn follow(&mut self, volumes: &[Volume]) {
        self.0.retain(|folder, held| {
            let Some(volume) = volumes.iter().find(|volume| volume.folder == *folder) else { return false };
            if volume.is_closing {
                held.handle = None;
            } else if held.handle.is_none() {
                held.handle = handle(folder);
            }
            true
        });
    }

    pub fn add(&mut self, volume: &Volume, app: &str) {
        if volume.is_closing {
            return;
        }
        let held = self.0.entry(volume.folder.clone()).or_insert_with(|| Held { id: volume.id.clone(), apps: BTreeSet::new(), handle: None });
        held.apps.insert(app.to_owned());
        if held.handle.is_none() {
            held.handle = handle(&volume.folder);
        }
    }

    pub fn is_for(&self, volume: &Volume, app: &str) -> bool {
        self.0.get(&volume.folder).is_some_and(|held| held.apps.contains(app))
    }

    /// Whether this volume is held for anybody.
    pub fn is_held(&self, volume: &Volume) -> bool {
        self.0.contains_key(&volume.folder)
    }

    /// Lets go of what no app that runs was given. Returns the folders that are held for nobody now.
    pub fn keep(&mut self, is_running: impl Fn(&str) -> bool) -> Vec<String> {
        let mut released = Vec::new();
        self.0.retain(|folder, held| {
            held.apps.retain(|app| is_running(app));
            if held.apps.is_empty() {
                released.push(folder.clone());
            }
            !held.apps.is_empty()
        });
        released
    }

    /// The apps for which anything is held.
    pub fn apps(&self) -> BTreeSet<&str> {
        self.0.values().flat_map(|held| held.apps.iter().map(String::as_str)).collect()
    }

    /// For the desktop, which finds this program as the user of a drive and has to name the apps.
    /// `written`: the number of the disks' file that was read last.
    pub fn report(&self, written: u64) -> String {
        let holds: Vec<_> = self.0.values().map(|held| json!({ "volume": held.id, "apps": held.apps })).collect();
        json!({ "version": 1, "written": written, "holds": holds }).to_string()
    }
}
