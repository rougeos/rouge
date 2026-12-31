//! Which apps of Flatpak's run, with a window or without, and when one has ended (T2325).
//!
//! Flatpak puts each instance in a scope `app-flatpak-ID-N.scope` under the person's `app.slice`, and
//! also writes a folder `$XDG_RUNTIME_DIR/.flatpak/INSTANCE` with the app's id and a process id. It goes
//! on without the scope when it cannot make one, so both are read. A wrong yes keeps a drive open a
//! while longer; a wrong no can lose what an app saves.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::mem::MaybeUninit;
use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rouge_portal::{
    app::is_app_id,
    files::{counted, text},
};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::inotify;
use rustix::process::{Pid, PidfdFlags, pidfd_open};
use tokio::io::unix::AsyncFd;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use super::Event;

/// How deep under `app.slice` a scope is looked for: in it, or in a slice of an app's own.
const DEPTH: u8 = 3;
/// What Flatpak writes of an instance is a few KB. Its folder can be written to by any program of the
/// person's, and all of this is read on the thread that everything else waits for.
const INFO_MAX: u64 = 256 * 1024;
const INFO_IN_ALL: u64 = 16 * 1024 * 1024;
const INSTANCES_MAX: usize = 4096;

pub struct Places {
    /// The person's `app.slice`.
    pub slice: PathBuf,
    /// Flatpak's folder of its instances.
    pub instances: PathBuf,
}

/// What shows that an app runs, to be waited for.
#[derive(Default)]
pub struct Signs {
    /// `cgroup.events` of its scopes that have processes.
    events: Vec<PathBuf>,
    pids: Vec<Pid>,
}

impl Signs {
    pub fn of(events: Vec<PathBuf>) -> Self {
        Self { events, pids: Vec::new() }
    }
}

/// Whether a unit of this name starts the app: `app-ID@NUMBER.service`, the id escaped as systemd
/// does it, and cut where the whole would be too long for a unit's name.
pub fn is_unit_of(name: &str, app: &str) -> bool {
    let Some((stem, number)) = name.strip_prefix("app-").and_then(|name| name.strip_suffix(".service")).and_then(|name| name.rsplit_once('@')) else {
        return false;
    };
    let escaped = app.replace('-', "\\x2d");
    let is_cut = name.len() > MOST_OF_A_NAME.saturating_sub(4) && escaped.starts_with(stem);
    !app.is_empty() && !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()) && (stem == escaped || is_cut)
}
const MOST_OF_A_NAME: usize = 255;

/// `cgroup.events` of the unit `name` under the person's `app.slice`, where it has processes.
pub fn unit_events(places: &Places, name: &str) -> Option<PathBuf> {
    if !name.starts_with("app-") || !name.ends_with(".service") || name.contains('/') {
        return None;
    }
    find(&places.slice, name, DEPTH).map(|unit| unit.join("cgroup.events")).filter(|events| is_populated(events))
}

fn find(folder: &Path, name: &str, depth: u8) -> Option<PathBuf> {
    let depth = depth.checked_sub(1)?;
    let here = folder.join(name);
    if here.is_dir() {
        return Some(here);
    }
    fs::read_dir(folder).into_iter().flatten().flatten().filter(|entry| entry.file_name().to_str().is_some_and(|name| name.ends_with(".slice"))).find_map(|slice| find(&slice.path(), name, depth))
}

fn is_populated(events: &Path) -> bool {
    fs::read_to_string(events).is_ok_and(|text| text.lines().any(|line| line == "populated 1"))
}

/// None where the person's `app.slice` cannot be read, or there is more of the instances than there can be:
/// which apps run is then not known, which is not that none does.
pub fn running(places: &Places) -> Option<BTreeMap<String, Signs>> {
    let mut apps = BTreeMap::new();
    fs::read_dir(&places.slice).ok()?;
    scopes(&places.slice, DEPTH, &mut apps);
    let mut read = 0;
    for (n, instance) in fs::read_dir(&places.instances).into_iter().flatten().flatten().enumerate() {
        if n == INSTANCES_MAX || read > INFO_IN_ALL {
            return None;
        }
        let Some((app, pid)) = instance_of(&instance.path(), &mut read) else { continue };
        if is_alive(pid) {
            apps.entry(app).or_insert_with(Signs::default).pids.push(pid);
        }
    }
    Some(apps)
}

/// Not one that has ended and that nobody has waited for yet, whose end would be told no more.
fn is_alive(pid: Pid) -> bool {
    let Ok(process) = pidfd_open(pid, PidfdFlags::empty()) else { return false };
    // A process's handle can be read once it has ended.
    let mut handles = [PollFd::new(&process, PollFlags::IN)];
    matches!(poll(&mut handles, Some(&Timespec { tv_sec: 0, tv_nsec: 0 })), Ok(0))
}

fn scopes(folder: &Path, depth: u8, apps: &mut BTreeMap<String, Signs>) {
    let Some(depth) = depth.checked_sub(1) else { return };
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.ends_with(".slice") {
            scopes(&entry.path(), depth, apps);
        } else if let Some(app) = app_of(name) {
            let events = entry.path().join("cgroup.events");
            if is_populated(&events) {
                apps.entry(app).or_default().events.push(events);
            }
        }
    }
}

/// The app of `app-flatpak-ID-N.scope`. A `-` in an id is written `\x2d`.
fn app_of(unit: &str) -> Option<String> {
    let (id, _) = unit.strip_prefix("app-flatpak-")?.strip_suffix(".scope")?.rsplit_once('-')?;
    let id = id.replace("\\x2d", "-");
    is_app_id(&id).then_some(id)
}

/// The app and the process of one instance. None for a runtime's, which is no app. `read`: the bytes that were
/// read of all of them.
fn instance_of(folder: &Path, read: &mut u64) -> Option<(String, Pid)> {
    let info = counted(&folder.join("info"), INFO_MAX, read).ok()?;
    let mut lines = info.lines().skip_while(|line| *line != "[Application]").skip(1).take_while(|line| !line.starts_with('['));
    let app = lines.find_map(|line| line.strip_prefix("name="))?;
    let pid = text(&folder.join("pid"), 32).ok()?.trim().parse().ok().and_then(Pid::from_raw)?;
    is_app_id(app).then(|| (app.to_owned(), pid))
}

/// tokio's `AsyncFd::new` is deprecated for types that may give out another descriptor later. An
/// `OwnedFd` keeps its own, and the other way in, `register`, is `unsafe`, which is forbidden here.
#[allow(deprecated)]
fn waited_on(fd: OwnedFd) -> Option<AsyncFd<OwnedFd>> {
    AsyncFd::new(fd).ok()
}

/// Sends `Event::Ran` when something that was watched has changed.
pub struct Wakes {
    scopes: Option<Arc<AsyncFd<OwnedFd>>>,
    watched: HashSet<i32>,
    pids: HashMap<i32, JoinHandle<()>>,
    /// Something could not be watched since this was last asked (`has_failed`).
    is_blind: bool,
    tell: mpsc::Sender<Event>,
}

impl Wakes {
    pub fn new(tell: mpsc::Sender<Event>) -> Self {
        let queue = inotify::init(inotify::CreateFlags::CLOEXEC | inotify::CreateFlags::NONBLOCK);
        let scopes = queue.ok().and_then(waited_on).map(Arc::new);
        if let Some(queue) = scopes.clone() {
            let tell = tell.clone();
            tokio::spawn(async move {
                let mut buffer = [MaybeUninit::uninit(); 1024];
                loop {
                    let Ok(mut ready) = queue.readable().await else { return };
                    let mut events = inotify::Reader::new(queue.get_ref().as_fd(), &mut buffer);
                    while events.next().is_ok() {}
                    ready.clear_ready();
                    if tell.send(Event::Ran).await.is_err() {
                        return;
                    }
                }
            });
        }
        Self { scopes, watched: HashSet::new(), pids: HashMap::new(), is_blind: false, tell }
    }

    /// Wakes at `when`.
    pub fn at(&self, when: tokio::time::Instant) {
        let tell = self.tell.clone();
        tokio::spawn(async move {
            tokio::time::sleep_until(when).await;
            let _ = tell.send(Event::Ran).await;
        });
    }

    /// Whether something could not be watched since the last call: its end will not be told.
    pub fn has_failed(&mut self) -> bool {
        std::mem::take(&mut self.is_blind)
    }

    /// As on a system without inotify.
    #[cfg(test)]
    pub fn blind(&mut self) {
        self.scopes = None;
    }

    /// Whether any of it was not watched before: what it says is then to be read once more, for what
    /// changed before the watch was there.
    pub fn watch(&mut self, signs: &Signs) -> bool {
        let mut is_new = false;
        for events in &signs.events {
            let flags = inotify::WatchFlags::MODIFY | inotify::WatchFlags::DELETE_SELF;
            match self.scopes.as_ref().map(|queue| inotify::add_watch(queue.get_ref(), events, flags)) {
                Some(Ok(watch)) => is_new |= self.watched.insert(watch),
                _ => self.is_blind = true,
            }
        }
        for &pid in &signs.pids {
            let number = pid.as_raw_nonzero().get();
            if self.pids.get(&number).is_some_and(|waiting| !waiting.is_finished()) {
                continue;
            }
            let Some(process) = pidfd_open(pid, PidfdFlags::empty()).ok().and_then(waited_on) else {
                self.is_blind = true;
                continue;
            };
            self.pids.retain(|_, waiting| !waiting.is_finished());
            let tell = self.tell.clone();
            self.pids.insert(number, tokio::spawn(async move {
                if process.readable().await.is_ok() {
                    let _ = tell.send(Event::Ran).await;
                }
            }));
            is_new = true;
        }
        is_new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_of_a_scope() {
        assert_eq!(app_of("app-flatpak-org.example.App-5678.scope").as_deref(), Some("org.example.App"));
        assert_eq!(app_of(r"app-flatpak-org.example.A\x2dpp-1.scope").as_deref(), Some("org.example.A-pp"));
        for unit in ["app-org.example.App-1.scope", "app-flatpak-org.example.App.service", "app-flatpak-1.scope", "session.slice"] {
            assert_eq!(app_of(unit), None, "{unit}");
        }
    }

    #[test]
    fn there_is_an_end_to_what_is_read_of_the_instances() {
        let root = std::env::temp_dir().join(format!("rouge-portal-running-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let places = Places { slice: root.join("slice"), instances: root.join("instances") };
        fs::create_dir_all(&places.slice).expect("a folder");
        let mut known = Vec::new();
        for n in 1..=70_u64 {
            let folder = places.instances.join(n.to_string());
            fs::create_dir_all(&folder).expect("a folder");
            let info = fs::File::create(folder.join("info")).expect("its file");
            // One in four is longer than any is: it counts by what was read of it.
            info.set_len(if n % 4 == 0 { INFO_MAX * 2 } else { INFO_MAX }).expect("a size");
            if n > 60 {
                known.push((n, running(&places).is_some()));
            }
        }
        let _ = fs::remove_dir_all(root);
        let most = INFO_IN_ALL / INFO_MAX;
        assert!(known.iter().all(|(n, is_known)| *is_known == (*n <= most) || *n == most + 1), "{known:?}");
    }
}
