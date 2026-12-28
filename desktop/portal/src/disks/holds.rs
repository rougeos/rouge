//! The volumes that are held open for apps (T2325): one handle on the root of each, whatever the number
//! of files. The kernel does not unmount what a handle is on, so the volume is not closed for a rest
//! while an app that was given a file of it runs, also when the app has nothing open itself.
use std::collections::{BTreeMap, BTreeSet};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use rustix::fs::{AtFlags, Mode, OFlags, fstat, statat};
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
    /// The files on their way (`disks.rs`, `Pending`): each ticket with its app.
    on_the_way: BTreeMap<u64, String>,
    /// None while the volume is closing.
    handle: Option<OwnedFd>,
}

pub struct Holds {
    held: BTreeMap<String, Held>,
    /// Whether a volume is mounted at the folder that a handle is on. Another in a check, whose folders
    /// are no mounts.
    pub(super) is_mounted: fn(BorrowedFd) -> bool,
}

impl Default for Holds {
    fn default() -> Self {
        Self { held: BTreeMap::new(), is_mounted }
    }
}

/// For a moment after a volume is unmounted its empty folder still stands. What a volume is mounted on
/// is of another device than what holds it.
pub(super) fn is_mounted(folder: BorrowedFd) -> bool {
    let above = statat(folder, "..", AtFlags::empty());
    fstat(folder).is_ok_and(|own| above.is_ok_and(|above| above.st_dev != own.st_dev))
}

impl Holds {
    /// The volume's root, reached and not opened (O_PATH): nothing is asked of the drive. None: no
    /// volume is mounted there, or it cannot be had. It is the proof that the volume is held.
    fn handle(&self, folder: &str) -> Option<OwnedFd> {
        let flags = OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        rustix::fs::open(folder, flags, Mode::empty()).ok().filter(|handle| (self.is_mounted)(handle.as_fd()))
    }

    /// A volume that is not there any more is forgotten, one that is closing is let go of, and one
    /// that is open again, after an eject that was refused or given up, is held again.
    pub fn follow(&mut self, volumes: &[Volume]) {
        let mut held = std::mem::take(&mut self.held);
        held.retain(|folder, held| {
            let Some(volume) = volumes.iter().find(|volume| volume.folder == *folder) else { return false };
            if volume.is_closing {
                held.handle = None;
            } else if held.handle.is_none() {
                held.handle = self.handle(folder);
            }
            true
        });
        self.held = held;
    }

    pub fn add(&mut self, volume: &Volume, app: &str) {
        if volume.is_closing {
            return;
        }
        self.held(volume).apps.insert(app.to_owned());
    }

    fn held(&mut self, volume: &Volume) -> &mut Held {
        let handle = match self.held.get(&volume.folder) {
            Some(Held { handle: Some(_), .. }) => None,
            _ => self.handle(&volume.folder),
        };
        let held = self.held.entry(volume.folder.clone()).or_insert_with(|| Held { id: volume.id.clone(), apps: BTreeSet::new(), on_the_way: BTreeMap::new(), handle: None });
        if handle.is_some() {
            held.handle = handle;
        }
        held
    }

    /// False: the volume is not held for this ticket, being closed or on its way there.
    pub fn add_on_the_way(&mut self, volume: &Volume, ticket: u64, app: &str) -> bool {
        if volume.is_closing {
            return false;
        }
        let held = self.held(volume);
        if held.handle.is_none() {
            if held.apps.is_empty() && held.on_the_way.is_empty() {
                self.held.remove(&volume.folder);
            }
            return false;
        }
        held.on_the_way.insert(ticket, app.to_owned());
        true
    }

    /// The app of the ticket is seen running: it takes a hold of its own, and the ticket goes on.
    pub fn arrived(&mut self, ticket: u64) {
        for held in self.held.values_mut() {
            if let Some(app) = held.on_the_way.get(&ticket).filter(|app| !app.is_empty()) {
                held.apps.insert(app.clone());
            }
        }
    }

    /// Lets go of the ticket. Returns the folders that are held for nobody now.
    pub fn forget(&mut self, ticket: u64) -> Vec<String> {
        let mut released = Vec::new();
        self.held.retain(|folder, held| {
            if held.on_the_way.remove(&ticket).is_none() || !held.apps.is_empty() || !held.on_the_way.is_empty() {
                return true;
            }
            released.push(folder.clone());
            false
        });
        released
    }

    /// Whether a volume is mounted at `folder`.
    pub fn is_there(&self, folder: &str) -> bool {
        self.handle(folder).is_some()
    }

    pub fn is_for(&self, volume: &Volume, app: &str) -> bool {
        self.held.get(&volume.folder).is_some_and(|held| held.apps.contains(app))
    }

    /// Whether this volume is held for anybody.
    pub fn is_held(&self, volume: &Volume) -> bool {
        self.held.contains_key(&volume.folder)
    }

    /// Lets go of what no app that runs was given. Returns the folders that are held for nobody now.
    pub fn keep(&mut self, is_running: impl Fn(&str) -> bool) -> Vec<String> {
        let mut released = Vec::new();
        self.held.retain(|folder, held| {
            held.apps.retain(|app| is_running(app));
            let is_kept = !held.apps.is_empty() || !held.on_the_way.is_empty();
            if !is_kept {
                released.push(folder.clone());
            }
            is_kept
        });
        released
    }

    /// The apps for which anything is held.
    pub fn apps(&self) -> BTreeSet<&str> {
        self.held.values().flat_map(|held| held.apps.iter().map(String::as_str)).collect()
    }

    /// For the desktop, which finds this program as the user of a drive and has to name the apps.
    /// `written`: the number of the disks' file that was read last.
    pub fn report(&self, written: u64) -> String {
        let apps = |held: &Held| held.apps.iter().chain(held.on_the_way.values()).filter(|app| !app.is_empty()).cloned().collect::<BTreeSet<_>>();
        let holds: Vec<_> = self.held.values().map(|held| json!({ "volume": held.id, "apps": apps(held) })).collect();
        json!({ "version": 1, "written": written, "holds": holds }).to_string()
    }
}
