//! People's units, as control groups. Everything under a person's manager is
//! that person's to write, so a path there is opened from the person's own
//! folder downwards, following no link and crossing no mount.

use crate::apps::{self, Apps};
use crate::names;
use crate::procs::Stat;
use rouge_peer::PEOPLE;
use std::ffi::CString;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// The slices of a person's manager whose units are apps, agents and
/// containers. `session.slice` is the desktop's own, `init.scope` the
/// manager, `rougeinstall.slice` where apps are downloaded and installed: it
/// is never paused, a write would stop in the middle of it, and it has its own
/// limit on memory (T2605).
pub const SLICES: [&str; 3] = ["app.slice", "user.slice", "background.slice"];
/// Bounds on a person's tree, which they can grow as they like.
const DEEPEST: usize = 8;
const MOST_DIRS: usize = 4096;
/// The most units of one person that are paused, and the longest path: what
/// is kept of them is the guard's memory.
pub const MOST_UNITS: usize = 512;
const LONGEST: usize = 512;
/// That a person has more groups than are looked at was said.
pub static SAID_TOO_MANY: AtomicBool = AtomicBool::new(false);
/// Groups below one unit. One with more is not paused: whether its manager
/// waits for something in it could not be told in time.
const MOST_BELOW: usize = 512;
/// The most of one group's list of processes that is read.
const MOST_PROCS: u64 = 1 << 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub uid: u32,
    /// From the person's manager's folder: `app.slice/x.scope`.
    pub path: String,
    /// The control group's ID (its inode).
    pub id: u64,
    pub bytes: u64,
}

impl Unit {
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
}

/// `openat2` below `dir`: no link, no mount, never upwards.
pub(crate) fn open_at(dir: &impl AsRawFd, path: &str, flags: i32) -> io::Result<OwnedFd> {
    #[repr(C)]
    struct How {
        flags: u64,
        mode: u64,
        resolve: u64,
    }
    const NO_XDEV: u64 = 0x01;
    const NO_MAGICLINKS: u64 = 0x02;
    const NO_SYMLINKS: u64 = 0x04;
    const BENEATH: u64 = 0x08;
    let how = How { flags: (flags | libc::O_CLOEXEC | libc::O_NOFOLLOW) as u64, mode: 0, resolve: NO_XDEV | NO_MAGICLINKS | NO_SYMLINKS | BENEATH };
    let c = CString::new(path).map_err(|_| io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: a path and a struct of the size given.
    let fd = unsafe { libc::syscall(libc::SYS_openat2, dir.as_raw_fd(), c.as_ptr(), &how as *const How, std::mem::size_of::<How>()) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(fd as i32) })
}

/// The cgroup file system and `/proc`, or folders a test made like them.
pub struct Tree {
    pub root: PathBuf,
    pub proc: PathBuf,
}

impl Default for Tree {
    fn default() -> Self {
        Tree { root: "/sys/fs/cgroup".into(), proc: "/proc".into() }
    }
}

impl Tree {
    fn top(&self) -> io::Result<File> {
        File::open(&self.root)
    }

    /// The folder of a person's manager.
    fn person(&self, uid: u32) -> io::Result<OwnedFd> {
        let path = format!("user.slice/user-{uid}.slice/user@{uid}.service");
        open_at(&self.top()?, &path, libc::O_RDONLY | libc::O_DIRECTORY)
    }

    /// Whether a person has a slice: from sign-in to the end of sign-out.
    pub fn has_slice(&self, uid: u32) -> bool {
        self.root.join(format!("user.slice/user-{uid}.slice")).is_dir()
    }

    /// The people whose manager runs.
    pub fn people(&self) -> Vec<u32> {
        let Ok(entries) = fs::read_dir(self.root.join("user.slice")) else { return Vec::new() };
        let mut all: Vec<u32> = entries
            .filter_map(|e| e.ok()?.file_name().to_str()?.strip_prefix("user-")?.strip_suffix(".slice")?.parse().ok())
            .filter(|u| PEOPLE.contains(u) && self.person(*u).is_ok())
            .collect();
        all.sort_unstable();
        all
    }

    /// Every unit of a person with processes, in the slices for apps.
    pub fn units(&self, uid: u32) -> Vec<Unit> {
        let mut out = Vec::new();
        let Ok(base) = self.person(uid) else { return out };
        // Taken from the end: apps' slice first, so that the bounds leave
        // out the others.
        let mut todo: Vec<(String, usize)> = SLICES.iter().rev().map(|s| (s.to_string(), 1)).collect();
        let mut seen = 0;
        while let Some((path, depth)) = todo.pop() {
            let Ok(dir) = open_at(&base, &path, libc::O_RDONLY | libc::O_DIRECTORY) else { continue };
            let Ok(entries) = fs::read_dir(format!("/proc/self/fd/{}", dir.as_raw_fd())) else { continue };
            for e in entries.filter_map(Result::ok) {
                if !e.file_type().is_ok_and(|t| t.is_dir()) {
                    continue;
                }
                let Ok(name) = e.file_name().into_string() else { continue };
                seen += 1;
                if seen > MOST_DIRS {
                    // Once a pause, not at every look.
                    if !SAID_TOO_MANY.swap(true, Ordering::Relaxed) {
                        rouge_peer::log!("uid {uid}: more than {MOST_DIRS} control groups; the rest are not looked at");
                    }
                    return out;
                }
                let below = format!("{path}/{name}");
                if out.len() >= MOST_UNITS {
                    return out;
                }
                if below.len() > LONGEST {
                    continue;
                }
                if names::is_slice(&name) {
                    if depth < DEEPEST {
                        todo.push((below, depth + 1));
                    }
                } else if names::is_unit(&name) {
                    out.extend(self.unit_at(&base, uid, below));
                }
            }
        }
        out
    }

    fn unit_at(&self, base: &OwnedFd, uid: u32, path: String) -> Option<Unit> {
        let dir = open_at(base, &path, libc::O_RDONLY | libc::O_DIRECTORY).ok()?;
        if !read_in(&dir, "cgroup.events").ok()?.lines().any(|l| l == "populated 1") {
            return None;
        }
        let bytes = memory(&dir);
        let id = File::from(dir).metadata().ok()?.ino();
        Some(Unit { uid, path, id, bytes })
    }

    /// The unit's memory now, resident and swapped out.
    pub fn bytes(&self, uid: u32, path: &str, id: u64) -> io::Result<u64> {
        Ok(memory(&self.folder(uid, path, id)?))
    }

    /// Whether the group has a process.
    pub fn populated(&self, uid: u32, path: &str, id: u64) -> io::Result<bool> {
        let dir = self.folder(uid, path, id)?;
        Ok(read_in(&dir, "cgroup.events")?.lines().any(|l| l == "populated 1"))
    }

    /// The unit's resident memory now.
    pub fn current(&self, uid: u32, path: &str, id: u64) -> io::Result<u64> {
        let dir = self.folder(uid, path, id)?;
        read_in(&dir, "memory.current")?.trim().parse().map_err(|_| io::ErrorKind::InvalidData.into())
    }

    /// The unit's processes, those of the groups below it too, in the order
    /// of their numbers.
    pub fn processes(&self, uid: u32, path: &str, id: u64) -> io::Result<Vec<u32>> {
        let top = self.folder(uid, path, id)?;
        let mut all = Vec::new();
        let mut todo: Vec<(OwnedFd, usize)> = vec![(top, 0)];
        let mut seen = 0;
        while let Some((dir, depth)) = todo.pop() {
            match procs_of(&dir) {
                Ok(here) => all.extend(here),
                // A threaded group: its processes are listed above it. One
                // below that is gone has none.
                Err(e) if depth > 0 && (is_gone(&e) || e.raw_os_error() == Some(libc::EOPNOTSUPP)) => {}
                Err(e) => return Err(e),
            }
            if depth >= DEEPEST {
                continue;
            }
            for e in fs::read_dir(format!("/proc/self/fd/{}", dir.as_raw_fd()))?.filter_map(Result::ok) {
                if !e.file_type().is_ok_and(|t| t.is_dir()) {
                    continue;
                }
                seen += 1;
                if seen > MOST_BELOW {
                    return Err(io::Error::other("too many groups below it"));
                }
                let Some(name) = e.file_name().to_str().map(str::to_string) else { continue };
                match open_at(&dir, &name, libc::O_RDONLY | libc::O_DIRECTORY) {
                    Ok(below) => todo.push((below, depth + 1)),
                    Err(e) if is_gone(&e) => {}
                    Err(e) => return Err(e),
                }
            }
        }
        all.sort_unstable();
        Ok(all)
    }

    /// None: the process is gone, or its line cannot be understood.
    pub fn stat(&self, pid: u32) -> Option<Stat> {
        Stat::parse(&fs::read(self.proc.join(format!("{pid}/stat"))).ok()?)
    }

    /// A person's service manager: the process of its own group whose parent
    /// is the first process.
    pub fn manager(&self, uid: u32) -> Option<(u32, Stat)> {
        let dir = open_at(&self.person(uid).ok()?, "init.scope", libc::O_RDONLY | libc::O_DIRECTORY).ok()?;
        procs_of(&dir).ok()?.into_iter().filter_map(|pid| Some((pid, self.stat(pid)?))).find(|(_, s)| s.parent == 1)
    }

    /// The unit's folder, only if it is still the group that was seen.
    fn folder(&self, uid: u32, path: &str, id: u64) -> io::Result<OwnedFd> {
        let dir = open_at(&self.person(uid)?, path, libc::O_RDONLY | libc::O_DIRECTORY)?;
        if File::from(dir.try_clone()?).metadata()?.ino() != id {
            return Err(io::Error::new(io::ErrorKind::NotFound, "the unit is another one now"));
        }
        Ok(dir)
    }

    fn write(&self, uid: u32, path: &str, id: u64, file: &str, value: &str) -> io::Result<()> {
        let dir = self.folder(uid, path, id)?;
        File::from(open_at(&dir, file, libc::O_WRONLY)?).write_all(value.as_bytes())
    }

    /// Whether the unit's own `cgroup.freeze` says frozen.
    pub fn is_frozen(&self, uid: u32, path: &str, id: u64) -> io::Result<bool> {
        let dir = self.folder(uid, path, id)?;
        read_in(&dir, "cgroup.freeze").map(|s| s.trim() == "1")
    }

    pub fn freeze(&self, uid: u32, path: &str, id: u64, frozen: bool) -> io::Result<()> {
        self.write(uid, path, id, "cgroup.freeze", if frozen { "1" } else { "0" })
    }

    pub fn kill(&self, uid: u32, path: &str, id: u64) -> io::Result<()> {
        self.write(uid, path, id, "cgroup.kill", "1")
    }

    /// Push `bytes` of the unit's memory out. The kernel answers EAGAIN
    /// when it moved less.
    /// `cancelled` is asked once the file is open, right before the write,
    /// which then takes as long as the kernel takes.
    pub fn reclaim(&self, uid: u32, path: &str, id: u64, bytes: u64, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
        let dir = self.folder(uid, path, id)?;
        let mut file = File::from(open_at(&dir, "memory.reclaim", libc::O_WRONLY)?);
        if cancelled() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        // One write, never tried again: Interrupted comes back as it is.
        file.write(bytes.to_string().as_bytes()).map(|_| ())
    }
}

fn memory(dir: &OwnedFd) -> u64 {
    let number = |f: &str| read_in(dir, f).ok().and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(0);
    number("memory.current").saturating_add(number("memory.swap.current"))
}

fn procs_of(dir: &OwnedFd) -> io::Result<Vec<u32>> {
    let mut s = String::new();
    File::from(open_at(dir, "cgroup.procs", libc::O_RDONLY)?).take(MOST_PROCS).read_to_string(&mut s)?;
    Ok(s.lines().filter_map(|l| l.parse().ok()).collect())
}

fn read_in(dir: &OwnedFd, file: &str) -> io::Result<String> {
    let mut s = String::new();
    File::from(open_at(dir, file, libc::O_RDONLY)?).take(4096).read_to_string(&mut s)?;
    Ok(s)
}

/// All that the guard reads and writes: a test gives it a kernel of its own.
pub trait Kernel {
    fn people(&self) -> Vec<u32>;
    fn units(&self, uid: u32) -> Vec<Unit>;
    fn is_frozen(&self, unit: &Unit) -> io::Result<bool>;
    fn populated(&self, unit: &Unit) -> io::Result<bool>;
    fn bytes(&self, unit: &Unit) -> io::Result<u64>;
    fn freeze(&self, unit: &Unit, frozen: bool) -> io::Result<()>;
    /// The unit's processes, in the order of their numbers.
    fn processes(&self, unit: &Unit) -> io::Result<Vec<u32>>;
    fn stat(&self, pid: u32) -> Option<Stat>;
    /// The person's service manager, if it can be read.
    fn manager(&self, uid: u32) -> Option<(u32, Stat)>;
    fn kill(&self, unit: &Unit) -> io::Result<()>;
    /// Whether the unit is one of our own system apps, by its place and name.
    fn is_system_app(&self, _unit: &Unit) -> bool {
        false
    }
    /// The processes with work under way; None where that is not known.
    fn with_work(&self) -> Option<Vec<u32>> {
        None
    }
    /// Ask the unit's main program to end.
    fn ask_to_end(&self, _unit: &Unit) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
    /// Whether the person's slice is known to be gone, not only not seen.
    fn slice_gone(&self, uid: u32) -> bool;
    /// The list of what is paused, if there is one.
    fn load(&self) -> io::Result<Option<String>>;
    /// Replace the list, or remove it.
    fn store(&self, list: Option<&str>) -> io::Result<()>;
    /// Put aside a list that could not be read in full.
    fn set_aside(&self, list: &str);
}

/// The running system: the control groups and the list's file.
pub struct Host {
    pub tree: Tree,
    pub list: PathBuf,
    pub apps: Apps,
}

impl Kernel for Host {
    fn people(&self) -> Vec<u32> {
        self.tree.people()
    }
    fn units(&self, uid: u32) -> Vec<Unit> {
        self.tree.units(uid)
    }
    fn is_frozen(&self, u: &Unit) -> io::Result<bool> {
        self.tree.is_frozen(u.uid, &u.path, u.id)
    }
    fn populated(&self, u: &Unit) -> io::Result<bool> {
        self.tree.populated(u.uid, &u.path, u.id)
    }
    fn bytes(&self, u: &Unit) -> io::Result<u64> {
        self.tree.bytes(u.uid, &u.path, u.id)
    }
    fn freeze(&self, u: &Unit, frozen: bool) -> io::Result<()> {
        self.tree.freeze(u.uid, &u.path, u.id, frozen)
    }
    fn processes(&self, u: &Unit) -> io::Result<Vec<u32>> {
        self.tree.processes(u.uid, &u.path, u.id)
    }
    fn stat(&self, pid: u32) -> Option<Stat> {
        self.tree.stat(pid)
    }
    fn manager(&self, uid: u32) -> Option<(u32, Stat)> {
        self.tree.manager(uid)
    }
    fn kill(&self, u: &Unit) -> io::Result<()> {
        self.tree.kill(u.uid, &u.path, u.id)
    }
    fn is_system_app(&self, u: &Unit) -> bool {
        u.path.strip_prefix("app.slice/").is_some_and(|name| self.apps.units.iter().any(|a| a == name))
    }
    fn with_work(&self) -> Option<Vec<u32>> {
        apps::with_work(&self.apps.login)
    }
    fn ask_to_end(&self, u: &Unit) -> io::Result<()> {
        // The main program alone, the child of the person's manager: it ends
        // its own helpers, and how it ends is what the manager judges.
        let (manager, _) = self.tree.manager(u.uid).ok_or(io::ErrorKind::NotFound)?;
        let is_main = |pid: u32| self.tree.stat(pid).is_some_and(|s| s.parent == manager);
        let pid = self.processes(u)?.into_iter().find(|p| is_main(*p)).ok_or(io::ErrorKind::NotFound)?;
        (self.apps.signal)(pid, &|| is_main(pid) && self.processes(u).is_ok_and(|all| all.contains(&pid)))
    }
    fn slice_gone(&self, uid: u32) -> bool {
        fs::metadata(self.tree.root.join(format!("user.slice/user-{uid}.slice"))).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
    }
    fn load(&self) -> io::Result<Option<String>> {
        match fs::read_to_string(&self.list) {
            Ok(t) => Ok(Some(t)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }
    fn store(&self, list: Option<&str>) -> io::Result<()> {
        let Some(text) = list else {
            return fs::remove_file(&self.list).or_else(|e| if e.kind() == io::ErrorKind::NotFound { Ok(()) } else { Err(e) });
        };
        let tmp = self.list.with_extension("new");
        fs::write(&tmp, text)?;
        fs::rename(tmp, &self.list)
    }
    fn set_aside(&self, list: &str) {
        let _ = fs::write(self.list.with_extension("bad"), list);
    }
}

/// Whether an error says that the control group is no longer there, and not
/// only that it could not be looked at just now.
pub fn is_gone(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::NotFound || e.raw_os_error() == Some(libc::ENODEV)
}

/// A new empty folder for a test.
#[cfg(test)]
pub fn test_dir(name: &str) -> PathBuf {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("rouge-memory-{name}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

#[cfg(test)]
pub mod fake {
    use super::*;

    /// A tree with units as the kernel shows them.
    pub fn tree(name: &str) -> Tree {
        Tree::at(test_dir(name))
    }

    impl Tree {
        /// A test's tree: its `/proc` is a folder in it.
        pub fn at(root: PathBuf) -> Tree {
            Tree { proc: root.join("proc"), root }
        }
    }

    /// A process as `/proc` shows it.
    pub fn process(t: &Tree, pid: u32, parent: u32, flags: u64, vsize: u64) {
        let d = t.proc.join(pid.to_string());
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("stat"), format!("{pid} (x) S {parent} 0 0 0 -1 {flags} 0 0 0 0 0 0 0 0 20 0 1 0 1 {vsize} 0\n")).unwrap();
    }

    pub fn dir(t: &Tree, uid: u32, path: &str) -> PathBuf {
        t.root.join(format!("user.slice/user-{uid}.slice/user@{uid}.service/{path}"))
    }

    pub fn unit(t: &Tree, uid: u32, path: &str, mib: u64) -> PathBuf {
        // A test of a limit, run with the limit gone, must end here and not
        // fill the machine's /tmp.
        static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        assert!(MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 4096, "too many units made by the tests");
        let d = dir(t, uid, path);
        fs::create_dir_all(&d).unwrap();
        for (f, v) in [
            ("cgroup.events", "populated 1\nfrozen 0\n".to_string()),
            ("cgroup.freeze", "0\n".to_string()),
            ("cgroup.kill", "\n".to_string()),
            ("memory.reclaim", String::new()),
            ("memory.current", (mib << 20).to_string()),
            ("memory.swap.current", "0\n".to_string()),
            ("cgroup.procs", String::new()),
        ] {
            fs::write(d.join(f), v).unwrap();
        }
        // The person's manager, whose number is theirs.
        let init = dir(t, uid, "init.scope");
        if path != "init.scope" {
            fs::create_dir_all(&init).unwrap();
            fs::write(init.join("cgroup.procs"), format!("{uid}\n")).unwrap();
            process(t, uid, 1, 0, 900);
        }
        d
    }

    pub fn file(t: &Tree, uid: u32, path: &str, name: &str) -> String {
        fs::read_to_string(dir(t, uid, path).join(name)).unwrap().trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::fake::*;
    use super::*;

    #[test]
    fn units_of_the_app_slices_of_people() {
        let t = tree("units");
        unit(&t, 1000, "app.slice/app-rouge-com.a.b-1.scope", 10);
        unit(&t, 1000, "app.slice/app-x.slice/x.service", 20);
        unit(&t, 1000, "user.slice/libpod-1.scope", 30);
        unit(&t, 1000, "background.slice/y.service", 1);
        unit(&t, 1000, "session.slice/rouge-shell.service", 5);
        unit(&t, 1000, "rougeinstall.slice/rouge-apps-pull@1.service", 5);
        unit(&t, 1000, "init.scope", 5);
        unit(&t, 1000, "app.slice/not-a-unit", 5);
        // A unit's own sub-groups are part of it.
        unit(&t, 1000, "app.slice/x.service/inner.scope", 5);
        unit(&t, 1000, "app.slice/x.service", 7);
        let empty = unit(&t, 1000, "app.slice/empty.scope", 5);
        fs::write(empty.join("cgroup.events"), "populated 0\n").unwrap();
        unit(&t, 0, "app.slice/root.scope", 5);
        unit(&t, 990, "app.slice/system.scope", 5);
        assert_eq!(t.people(), [1000]);
        let mut got: Vec<(String, u64)> = t.units(1000).into_iter().map(|u| (u.path, u.bytes >> 20)).collect();
        got.sort();
        let want = [
            ("app.slice/app-rouge-com.a.b-1.scope", 10),
            ("app.slice/app-x.slice/x.service", 20),
            ("app.slice/x.service", 7),
            ("background.slice/y.service", 1),
            ("user.slice/libpod-1.scope", 30),
        ];
        assert_eq!(got, want.map(|(a, b)| (a.to_string(), b)));
    }

    #[test]
    fn what_one_person_can_make_the_guard_keep_is_bounded() {
        let t = tree("many");
        for i in 0..MOST_UNITS + 10 {
            unit(&t, 1000, &format!("app.slice/a{i}.scope"), 1);
        }
        let long = "x".repeat(200);
        unit(&t, 1001, &format!("app.slice/{long}.slice/{long}.slice/{long}.scope"), 1);
        assert_eq!(t.units(1000).len(), MOST_UNITS);
        assert_eq!(t.units(1001), []);
    }

    #[test]
    fn no_link_is_followed() {
        let t = tree("links");
        let victim = unit(&t, 1001, "app.slice/v.scope", 1);
        unit(&t, 1000, "app.slice/a.scope", 1);
        std::os::unix::fs::symlink(&victim, dir(&t, 1000, "app.slice/l.scope")).unwrap();
        let units = t.units(1000);
        assert_eq!(units.len(), 1);
        // A file of the unit swapped for a link to another's.
        let u = &units[0];
        let own = dir(&t, 1000, "app.slice/a.scope").join("cgroup.freeze");
        fs::remove_file(&own).unwrap();
        std::os::unix::fs::symlink(victim.join("cgroup.freeze"), &own).unwrap();
        assert!(t.freeze(1000, &u.path, u.id, true).is_err());
        assert_eq!(file(&t, 1001, "app.slice/v.scope", "cgroup.freeze"), "0");
    }

    #[test]
    fn another_group_at_the_same_path_is_left_alone() {
        let t = tree("swap");
        unit(&t, 1000, "app.slice/a.scope", 1);
        let u = t.units(1000).remove(0);
        fs::rename(dir(&t, 1000, "app.slice/a.scope"), dir(&t, 1000, "app.slice/old.scope")).unwrap();
        unit(&t, 1000, "app.slice/a.scope", 1);
        assert!(t.kill(1000, &u.path, u.id).is_err());
        assert_eq!(file(&t, 1000, "app.slice/a.scope", "cgroup.kill"), "");
    }
}
