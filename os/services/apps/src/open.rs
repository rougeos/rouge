//! Which apps are open, for `List`, and the mark of it that `List` and
//! `Watch` both carry (os/docs/apps-service.md). The mark is of what is open,
//! not of when: a reader whose `List` has another one than its `Watch` has not
//! seen what is there, also when that was there for a moment only.
//!
//! What Flatpak notes of each start is read here and not by its library, which
//! opens and reads whatever it finds: the service stays for as long as the
//! session, and `info` holds text of an app's maker.

use crate::apps::Apps;
use crate::changed;
use crate::flatpak::KeyFile;
use crate::sources;
use crate::wire::Or;
use std::collections::BTreeSet;
use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{ErrorKind, Read as _};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How often the watchers look, together.
const EVERY: Duration = Duration::from_secs(1);
/// The entries of Flatpak's folder that are looked at: two for each start,
/// which stays until Flatpak clears it at a later one.
const ENTRIES_MAX: usize = 1024;
/// The bytes of a start's `pid` and `info`. The second says what the app's own
/// metadata says, which is held to 64 KiB at the install, and little more.
const PID_MAX: u64 = 64;
const INFO_MAX: u64 = 256 << 10;

/// An app that is open: one start of it, and the build that it is of.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Running {
    pub id: String,
    pub branch: String,
    /// Empty when Flatpak's note of the start does not say.
    pub commit: String,
    /// The extensions of the app's own that the start took, in order: not the
    /// runtime's. Part of the mark, so that a start with another build of one
    /// (the web engine, say) is told from the one before it.
    pub took: Vec<Took>,
}

/// An extension that a start took, in the build that it took.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Took {
    pub id: String,
    /// As the app declares it; without a word there, the app's own.
    pub branch: String,
    pub commit: String,
}

/// The apps that are open. `not-known` when that cannot be told: see `of`.
pub fn now() -> Or<Vec<Running>> {
    of(&folder()?)
}

/// Flatpak's folder of the session.
fn folder() -> Or<PathBuf> {
    let session = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()).ok_or("not-known")?;
    Ok(session.join(".flatpak"))
}

/// The ids of what is in use: the open apps, and of each start the runtime and
/// the extensions that it took.
pub fn in_use() -> Or<BTreeSet<String>> {
    in_use_of(&folder()?)
}

/// As `in_use`, by the notes in Flatpak's folder.
pub fn in_use_of(folder: &Path) -> Or<BTreeSet<String>> {
    Ok(starts(folder)?.into_iter().flat_map(|s| s.uses.into_iter().chain([s.running.id])).collect())
}

/// One open start of an app, and what else it took.
struct Start {
    running: Running,
    uses: Vec<String>,
}

/// What is open by the notes in Flatpak's folder, a folder for each start with
/// a number for its name. Without the folder no app was ever started.
/// `not-known`: it cannot be listed, or a note cannot be read, is not a plain
/// file, or there is more of it than any real one has.
pub fn of(folder: &Path) -> Or<Vec<Running>> {
    Ok(starts(folder)?.into_iter().map(|s| s.running).collect())
}

fn starts(folder: &Path) -> Or<Vec<Start>> {
    let entries = match std::fs::read_dir(folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries.map_err(|_| "not-known")?,
    };
    let mut open = Vec::new();
    for (before, entry) in entries.enumerate() {
        if before == ENTRIES_MAX {
            return Err("not-known");
        }
        let entry = entry.map_err(|_| "not-known")?;
        // Beside each is a folder of the start's own, which is not read.
        if entry.file_name().as_encoded_bytes().iter().all(u8::is_ascii_digit) && entry.file_type().map_err(|_| "not-known")?.is_dir() {
            open.extend(start(&entry.path())?);
        }
    }
    Ok(open)
}

/// One start, if it is an open app. Without a pid it is not: a start writes its
/// pid last, and one that died before has none. One that is open and whose
/// note cannot be understood is `not-known`: never left out in silence.
fn start(folder: &Path) -> Or<Option<Start>> {
    let Some(pid) = note(&folder.join("pid"), PID_MAX)? else { return Ok(None) };
    let pid = std::str::from_utf8(&pid).ok().and_then(|p| p.trim().parse::<libc::pid_t>().ok()).filter(|p| *p > 0).ok_or("not-known")?;
    // SAFETY: a number above 0 and no signal: only whether it is there.
    if unsafe { libc::kill(pid, 0) } != 0 {
        return Ok(None);
    }
    // Written before the pid.
    let info = note(&folder.join("info"), INFO_MAX)?.ok_or("not-known")?;
    let info = KeyFile::read(&info).map_err(|_| "not-known")?;
    let get = |group: &str, key: &str| info.value(group, key).ok();
    // A start of a runtime alone names no app.
    let Some(id) = get("Application", "name") else { return get("Runtime", "name").map(|_| None).ok_or("not-known") };
    let branch = get("Instance", "branch").ok_or("not-known")?;
    // `runtime/ID/ARCH/BRANCH`, and lists of `ID=commit;`.
    let runtime = get("Application", "runtime").and_then(|r| Some(r.strip_prefix("runtime/")?.split('/').next()?.to_string()));
    let list = |key: &str| get("Instance", key).unwrap_or_default();
    let pairs = |list: String| list.split(';').filter_map(|e| e.split_once('=').map(|(id, commit)| (id.to_string(), commit.to_string()))).collect::<Vec<_>>();
    let own = pairs(list("app-extensions"));
    let uses = runtime.into_iter().chain(pairs(list("runtime-extensions")).into_iter().chain(own.clone()).map(|(id, _)| id)).collect();
    let mut took: Vec<Took> = own
        .into_iter()
        .map(|(id, commit)| Took { branch: get(&format!("Extension {id}"), "version").unwrap_or_else(|| branch.clone()), id, commit })
        .collect();
    took.sort();
    Ok(Some(Start { running: Running { id, branch, commit: get("Instance", "app-commit").unwrap_or_default(), took }, uses }))
}

/// A plain file of at most `max` bytes, read without waiting for anyone. None:
/// it is not there.
pub fn note(file: &Path, max: u64) -> Or<Option<Vec<u8>>> {
    // Without waiting: what stands there may be a pipe that nobody writes to.
    let opened = File::options().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW).open(file);
    let file = match opened {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        opened => opened.map_err(|_| "not-known")?,
    };
    if !file.metadata().map_err(|_| "not-known")?.is_file() {
        return Err("not-known");
    }
    let mut bytes = Vec::new();
    file.take(max + 1).read_to_end(&mut bytes).map_err(|_| "not-known")?;
    if bytes.len() as u64 > max {
        return Err("not-known");
    }
    Ok(Some(bytes))
}

/// Equal for the same builds, each as often, whatever their order.
pub fn mark(open: &[Running]) -> String {
    let mut all: Vec<&Running> = open.iter().collect();
    all.sort();
    // Its keys are fixed: a call's process and the service give the same. It is
    // compared within one image only, as both are one program of it and a new
    // image starts the service anew: it need not hold over versions.
    let mut hasher = DefaultHasher::new();
    all.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

type Read = Box<dyn Fn() -> Or<String> + Send + Sync>;

/// The mark as last read, for all who watch: one reading in `every`, however
/// many they are.
pub struct Marks {
    read: Read,
    every: Duration,
    last: Mutex<Option<(Instant, Or<String>)>>,
}

impl Marks {
    pub fn new(read: Read, every: Duration) -> Marks {
        Marks { read, every, last: Mutex::new(None) }
    }

    pub fn of_session() -> Marks {
        Marks::new(Box::new(|| now().map(|open| mark(&open))), EVERY)
    }

    /// Of the sources of an account, read as often.
    pub fn of_sources(apps: Apps) -> Marks {
        Marks::new(Box::new(move || changed::look(&apps.account, &apps.state, &sources::of_image(&apps.folders)).all), EVERY)
    }

    /// How long until the last look is old, and the next `get` looks again.
    pub fn due(&self) -> Duration {
        let last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        last.as_ref().map_or(Duration::ZERO, |(at, _)| self.every.saturating_sub(at.elapsed()))
    }

    /// The next `get` looks, however old the last look is.
    pub fn forget(&self) {
        *self.last.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    pub fn get(&self) -> Or<String> {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, mark)) = last.as_ref().filter(|(at, _)| at.elapsed() < self.every) {
            return mark.clone();
        }
        let mark = (self.read)();
        *last = Some((Instant::now(), mark.clone()));
        mark
    }
}
