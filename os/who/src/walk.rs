//! The look itself: every process that can be read, once.
//!
//! Nothing of the target is asked of its file system: a disk that does not answer must not hang the
//! look. What a process holds is read from `/proc` alone: the mount of each descriptor (`fdinfo`), the
//! mount lists, and the text of the links.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Read};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use rustix::fs::{openat, readlinkat, Dir, Mode, OFlags, CWD};

use crate::proc::{self, Dev, Mount};
use crate::unit::is_taken_out;
use crate::{documents, Answer, Holder, How, Limit, Who};

#[derive(Clone, Copy)]
pub struct Max {
    pub processes: usize,
    /// Descriptors and mappings, of all processes together.
    pub entries: usize,
}

pub const MAX: Max = Max { processes: 8192, entries: 200_000 };

/// The most that is read of each of these texts but a mount list, which is read whole: one that is cut
/// hides a disk. Of the others a cut one names less and never another: a control group and a
/// `.flatpak-info` count by whole lines alone, and what is read of `fdinfo` is in its first lines.
const TEXT_BYTES: u64 = 1 << 16;

/// The portals hold files for others: an app's document, a drive that an app was given.
const HOLD_FOR_OTHERS: [&str; 2] = ["xdg-document-portal.service", "rouge-portal.service"];

/// One folder of the question.
struct Place {
    dev: Dev,
    folder: PathBuf,
    /// The folder is where a whole file system is mounted: all of that device is in it.
    is_whole: bool,
}

/// The mounts of one mount namespace, by their number.
type Mounts = Rc<HashMap<u64, Mount>>;

/// What one process has of the target.
#[derive(Default)]
struct Seen {
    is_holding: bool,
    writes: bool,
    /// Documents of the portal that it has something of, and whether it can write to one.
    documents: Vec<(String, bool)>,
}

impl Seen {
    fn holds(&mut self, writes: bool) {
        self.is_holding = true;
        self.writes |= writes;
    }
}

struct Walk {
    places: Vec<Place>,
    deadline: Instant,
    max: Max,
    entries: usize,
    not_whole: Option<Limit>,
    own_namespace: Option<OsString>,
    mounts: HashMap<OsString, Mounts>,
}

impl Walk {
    fn miss(&mut self, why: Limit) {
        self.not_whole.get_or_insert(why);
    }

    /// Whether there is time and room for one more descriptor or mapping.
    fn goes_on(&mut self) -> bool {
        self.entries += 1;
        if self.entries > self.max.entries {
            self.miss(Limit::Descriptors);
            false
        } else if self.entries.is_multiple_of(64) && Instant::now() >= self.deadline {
            self.miss(Limit::Time);
            false
        } else {
            true
        }
    }

    /// Whether a thing on this mount, seen at this path, is in the question.
    fn is_in(&self, dev: Dev, path: &Path) -> bool {
        self.places.iter().any(|place| place.dev == dev && (place.is_whole || path.starts_with(&place.folder)))
    }

    /// Notes a thing that the process has on this mount.
    fn note(&self, seen: &mut Seen, mount: Option<&Mount>, dev: Option<Dev>, path: &Path, writes: bool) {
        if mount.is_some_and(|mount| mount.is_documents) {
            if let Some(id) = documents::id(path) {
                seen.documents.push((id, writes));
            }
        } else if let Some(dev) = dev.or(mount.map(|mount| mount.dev)) {
            if self.is_in(dev, path) {
                seen.holds(writes);
            }
        }
    }

    /// The mounts that the process sees, read once for each namespace.
    fn mounts(&mut self, process: &OwnedFd) -> Option<(Mounts, bool)> {
        let namespace = link(process, "ns/mnt")?.into_os_string();
        let is_own = self.own_namespace.as_ref() == Some(&namespace);
        if let Some(mounts) = self.mounts.get(&namespace) {
            return Some((mounts.clone(), is_own));
        }
        let text = read(process, "mountinfo", u64::MAX)?;
        let mounts: Mounts = Rc::new(text.split(|b| *b == b'\n').filter_map(proc::mount).map(|m| (m.id, m)).collect());
        self.mounts.insert(namespace, mounts.clone());
        Some((mounts, is_own))
    }

    /// What one process holds. A process that ends meanwhile, or that is not the person's to read,
    /// gives what was read of it so far, and that is nothing as a rule.
    fn process(&mut self, process: &OwnedFd) -> Seen {
        let mut seen = Seen::default();
        // Another person's process, or one that keeps to itself, ends here: its links cannot be read.
        let Some((mounts, is_own)) = self.mounts(process) else { return seen };
        // A mount of its own of the disk keeps the disk in use after ours is gone.
        if !is_own && mounts.values().any(|m| m.is_private && self.places.iter().any(|p| p.is_whole && p.dev == m.dev)) {
            seen.holds(false);
        }
        for name in ["cwd", "root"] {
            let Ok(handle) = openat(process, name, OFlags::PATH | OFlags::CLOEXEC, Mode::empty()) else { continue };
            let info = read(CWD, &format!("/proc/self/fdinfo/{}", handle.as_raw_fd()), TEXT_BYTES);
            if let (Some((id, _)), Some(path)) = (info.as_deref().and_then(proc::descriptor), link(process, name)) {
                self.note(&mut seen, mounts.get(&id), None, &path, false);
            }
        }
        let names = openat(process, "fd", OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC, Mode::empty()).and_then(|fd| Dir::read_from(&fd));
        for entry in names.into_iter().flatten().map_while(Result::ok) {
            if seen.writes || !self.goes_on() {
                break;
            }
            let name = entry.file_name().to_bytes();
            let Ok(name) = std::str::from_utf8(name) else { continue };
            let Some((id, flags)) = read(process, &format!("fdinfo/{name}"), TEXT_BYTES).as_deref().and_then(proc::descriptor) else { continue };
            let Some(mount) = mounts.get(&id) else { continue };
            if !mount.is_documents && !self.places.iter().any(|place| place.dev == mount.dev) {
                continue;
            }
            if let Some(path) = link(process, &format!("fd/{name}")) {
                self.note(&mut seen, Some(mount), None, &path, proc::can_write(flags));
            }
        }
        if let Ok(maps) = openat(process, "maps", OFlags::RDONLY | OFlags::CLOEXEC, Mode::empty()) {
            let documents: Vec<Dev> = mounts.values().filter(|m| m.is_documents).map(|m| m.dev).collect();
            let mut maps = BufReader::new(File::from(maps));
            let mut line = Vec::new();
            while !seen.writes && self.goes_on() {
                line.clear();
                if !matches!((&mut maps).take(TEXT_BYTES).read_until(b'\n', &mut line), Ok(1..)) {
                    break;
                }
                let Some((dev, path, writes)) = proc::mapping(&line) else { continue };
                if documents.contains(&dev) {
                    if let Some(id) = documents::id(&path) {
                        seen.documents.push((id, writes));
                    }
                } else {
                    self.note(&mut seen, None, Some(dev), &path, writes);
                }
            }
        }
        seen
    }
}

fn read(dir: impl std::os::fd::AsFd, name: &str, most: u64) -> Option<Vec<u8>> {
    let file = openat(dir, name, OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC, Mode::empty()).ok()?;
    let mut text = Vec::new();
    File::from(file).take(most).read_to_end(&mut text).ok()?;
    Some(text)
}

fn link(dir: &OwnedFd, name: &str) -> Option<PathBuf> {
    Some(OsString::from_vec(readlinkat(dir, name, Vec::new()).ok()?.into_bytes()).into())
}

/// The folders, each with the mount that it is on, from our own mount list.
fn places(folders: &[PathBuf], mounts: &[Mount]) -> Vec<Place> {
    let place = |folder: &PathBuf| {
        let is_plain = folder.is_absolute() && !folder.components().any(|c| c.as_os_str() == OsStr::new(".."));
        // The longest mount point, and of two at one place the later, which covers the other.
        let on = mounts.iter().filter(|m| is_plain && folder.starts_with(&m.point)).max_by_key(|m| m.point.as_os_str().len())?;
        let is_whole = on.point == *folder && on.root == Path::new("/");
        Some(Place { dev: on.dev, folder: folder.components().collect(), is_whole })
    };
    folders.iter().filter_map(place).collect()
}

/// Who a process is that holds something: its app, or the name it gives itself.
fn who(process: &OwnedFd, app: Option<String>, is_flatpak: bool) -> Who {
    if let Some(id) = app {
        // Flatpak's own file, at the root of the sandbox. Never the process's environment.
        let info = is_flatpak.then(|| read(process, "root/.flatpak-info", TEXT_BYTES)).flatten();
        let environment = info.and_then(|info| proc::environment(&String::from_utf8_lossy(&info)));
        return Who::App { id, environment };
    }
    let name = read(process, "comm", TEXT_BYTES).unwrap_or_default();
    let name: String = String::from_utf8_lossy(&name).chars().filter(|c| !is_taken_out(*c)).collect();
    if name.is_empty() { Who::NotKnown } else { Who::Program { name } }
}

pub fn look(folders: &[PathBuf], within: Duration, max: Max) -> Answer {
    let deadline = Instant::now() + within;
    let own = read(CWD, "/proc/self/mountinfo", u64::MAX).unwrap_or_default();
    let places = places(folders, &own.split(|b| *b == b'\n').filter_map(proc::mount).collect::<Vec<_>>());
    let is_short = places.len() < folders.len();
    let own_namespace = std::fs::read_link("/proc/self/ns/mnt").ok().map(PathBuf::into_os_string);
    let mut walk = Walk { places, deadline, max, entries: 0, not_whole: None, own_namespace, mounts: HashMap::new() };
    if is_short {
        walk.miss(Limit::Failed);
    }

    let uid = rustix::process::getuid().as_raw();
    let own_pid = std::process::id().to_string();
    let mut found = BTreeMap::<Who, (bool, BTreeSet<String>)>::new();
    let mut add = |who: Who, writes: bool, unit: &Option<String>| {
        let holder = found.entry(who).or_default();
        holder.0 |= writes;
        holder.1.extend(unit.clone());
    };
    // Those with something of the portal's: what it is, is asked once, after the walk.
    let mut through = Vec::new();
    let mut processes = 0;
    let Ok(all) = std::fs::read_dir("/proc") else {
        return Answer { holders: Vec::new(), not_whole: Some(Limit::Failed) };
    };
    for entry in all {
        let Ok(entry) = entry else {
            walk.miss(Limit::Failed);
            break;
        };
        let name = entry.file_name();
        let Some(pid) = name.to_str().filter(|name| name.bytes().all(|b| b.is_ascii_digit())) else { continue };
        if pid == own_pid || walk.places.is_empty() {
            continue;
        }
        processes += 1;
        if processes > max.processes {
            walk.miss(Limit::Processes);
            break;
        }
        if Instant::now() >= deadline {
            walk.miss(Limit::Time);
            break;
        }
        // One open folder for all that is read: a number that is used again cannot mix two processes.
        let process = match openat(CWD, entry.path(), OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC, Mode::empty()) {
            Ok(process) => process,
            Err(error) => {
                if std::io::Error::from(error).kind() != ErrorKind::NotFound {
                    walk.miss(Limit::Failed);
                }
                continue;
            }
        };
        let cgroup = read(&process, "cgroup", TEXT_BYTES).unwrap_or_default();
        let (unit, app) = proc::unit(&String::from_utf8_lossy(&cgroup), uid);
        if unit.as_deref().is_some_and(|unit| HOLD_FOR_OTHERS.contains(&unit)) {
            continue;
        }
        let seen = walk.process(&process);
        if !seen.is_holding && seen.documents.is_empty() {
            continue;
        }
        let is_flatpak = unit.as_deref().is_some_and(|unit| unit.starts_with("app-flatpak-"));
        let who = who(&process, app, is_flatpak);
        if seen.is_holding {
            add(who.clone(), seen.writes, &unit);
        }
        if !seen.documents.is_empty() {
            through.push((who, unit, seen.documents));
        }
    }

    if !through.is_empty() {
        match documents::list(deadline.saturating_duration_since(Instant::now())) {
            Some(files) => {
                for (who, unit, held) in through {
                    for (id, writes) in held {
                        if files.get(&id).is_some_and(|file| walk.places.iter().any(|p| file.starts_with(&p.folder))) {
                            add(who.clone(), writes, &unit);
                        }
                    }
                }
            }
            None => walk.miss(Limit::Documents),
        }
    }

    let holders = found.into_iter().map(|(who, (writes, units))| Holder { who, writes, how: How::Open, units: units.into_iter().collect() });
    Answer { holders: holders.collect(), not_whole: walk.not_whole }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, Write};
    use std::process::{Child, Command, Stdio};

    /// A shell that holds `folder` as its working folder and `files` more descriptors in it.
    fn holder(folder: &Path, files: usize) -> Child {
        let code = format!("cd \"$1\" && python3 -I -c 'import sys\nk = [open(\"f\", \"w+\") for i in range({files})]\nprint(\"ready\", flush=True)\nsys.stdin.read()'");
        let mut child = Command::new("sh").args(["-c", &code, "sh"]).arg(folder).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.as_mut().unwrap()).read_line(&mut line).unwrap();
        assert_eq!(line, "ready\n");
        child
    }

    fn end(mut child: Child) {
        let _ = child.stdin.take().map(|mut pipe| pipe.flush());
        child.wait().unwrap();
    }

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("rouge-who-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        folder.canonicalize().unwrap()
    }

    #[test]
    fn each_limit_is_part_of_the_answer() {
        let folder = folder("limits");
        let child = holder(&folder, 8);
        let folders = [folder.clone()];
        let ten = Duration::from_secs(10);
        assert_eq!(look(&folders, ten, MAX).not_whole, None);
        assert_eq!(look(&folders, ten, Max { processes: 1, ..MAX }).not_whole, Some(Limit::Processes));
        assert_eq!(look(&folders, ten, Max { entries: 1, ..MAX }).not_whole, Some(Limit::Descriptors));
        assert_eq!(look(&folders, Duration::ZERO, MAX).not_whole, Some(Limit::Time));
        assert_eq!(look(&[PathBuf::from("not/absolute")], ten, MAX).not_whole, Some(Limit::Failed));
        end(child);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_process_that_ends_in_the_middle() {
        let folder = folder("ended");
        let child = holder(&folder, 1);
        let process = openat(CWD, format!("/proc/{}", child.id()), OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC, Mode::empty()).unwrap();
        let own = read(CWD, "/proc/self/mountinfo", u64::MAX).unwrap();
        let mounts: Vec<Mount> = own.split(|b| *b == b'\n').filter_map(proc::mount).collect();
        let mut walk = Walk { places: places(std::slice::from_ref(&folder), &mounts), deadline: Instant::now() + Duration::from_secs(10), max: MAX, entries: 0, not_whole: None, own_namespace: None, mounts: HashMap::new() };
        assert!(walk.process(&process).is_holding);
        end(child);
        // Its folder in /proc is still open here, and another process may have its number by now.
        let seen = walk.process(&process);
        assert!(!seen.is_holding && seen.documents.is_empty());
        assert_eq!(walk.not_whole, None);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
