//! Holders: who holds a file, a folder, a mount, a port, a lock, a device,
//! or the machine awake (spec 32 section 1.2). Each call walks /proc at that
//! moment; nothing is kept between calls.
//!
//! Nothing is opened through another process's paths: descriptors, working
//! folders and roots are looked at through /proc/<pid>/{fd,cwd,root} with
//! statx (the object the process holds, no lookup by name, and
//! AT_STATX_DONT_SYNC so a remote or FUSE file system answers from its
//! cache) and readlink; mapped files and other namespaces' mounts only by
//! reading /proc/<pid>/maps and /proc/<pid>/mountinfo.
//!
//! Each process is held by a pidfd from before its entries are read until
//! it is named, so a PID reused meanwhile cannot be named in its place; a
//! process that ended during its look is left out. Every read is a stream
//! with a bound on each line, and the whole look has a deadline. A look
//! that could not be completed (a /proc entry that could not be read while
//! its process still ran, the deadline) is an error, never an empty answer.

use crate::diag;
use crate::identify::{self, Caller};
use crate::names::Names;
use crate::subject::{Holder, Protocol, Subject};
use crate::sys::{self, Deadline, MountLine, Stat};
use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;

/// What is asked about, once resolved.
#[derive(Debug, Clone)]
pub enum Target {
    /// A file, a folder or a mount point: what statx says of it, and its path
    /// as the host sees it, only when that path was checked to lead to this
    /// same file in the host's mount namespace (see `server::target`).
    /// Without it the answer is by identity only (device and inode).
    Path { st: Stat, path: Option<Vec<u8>> },
    /// A device node by number. A block device also brings in the devices
    /// built on it (a whole disk's partitions, device-mapper and other
    /// layers on top) and the file systems mounted from any of them.
    Device { rdev: u64, block: bool },
    Port { port: u16, protocol: Option<Protocol>, address: Option<IpAddr> },
    /// Locks on a file.
    Lock { st: Stat },
    /// logind's inhibitors of "sleep", "shutdown", "idle", ...
    Inhibitor { what: String },
}

/// A process holds the target, in this way.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Hit {
    pub pid: i32,
    pub how: String,
}

/// What a look found: the hits, each holding process held by a pidfd, and
/// the ways something holds the target that could not be put to a process
/// (an inhibitor whose process logind names could not be established).
#[derive(Debug, Default)]
pub struct Walk {
    pub hits: Vec<Hit>,
    pub pidfds: HashMap<i32, OwnedFd>,
    pub unidentified: Vec<String>,
}

/// `path` is `dir` or beneath it. An empty folder is beneath nothing.
pub fn under(path: &[u8], dir: &[u8]) -> bool {
    if dir.is_empty() || path.is_empty() {
        return false;
    }
    if dir == b"/" {
        return path.starts_with(b"/");
    }
    path == dir || path.strip_prefix(dir).is_some_and(|r| r.starts_with(b"/"))
}

/// The same for a path of which only the beginning `p` is known (a line
/// cut at `sys::FIELD_MAX`): None if that beginning cannot tell.
pub fn under_prefix(p: &[u8], dir: &[u8]) -> Option<bool> {
    if dir.is_empty() || p.is_empty() {
        return Some(false);
    }
    if dir == b"/" {
        return Some(p.starts_with(b"/"));
    }
    if p.len() > dir.len() {
        return Some(p.starts_with(dir) && p[dir.len()] == b'/');
    }
    if dir.starts_with(p) {
        None
    } else {
        Some(false)
    }
}

/// One mapping of /proc/<pid>/maps that is a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapLine {
    pub dev: u64,
    pub ino: u64,
    /// The path, with maps's one escape (\012, a newline) undone. If `cut`,
    /// only its beginning.
    pub path: Vec<u8>,
    /// Marked " (deleted)" (unknown, so false, if cut).
    pub deleted: bool,
    pub cut: bool,
}

/// The fields of maps that come before the path.
const MAPS_FIELDS: usize = 6;

/// A line of maps from its fields: Ok(None) for a mapping of no file (its
/// inode is 0), an error for a line that is not maps's form. Only the path
/// may have been cut.
pub fn parse_maps_fields(f: &[Vec<u8>], cut: &[bool]) -> std::io::Result<Option<MapLine>> {
    let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "a line of maps could not be read");
    if f.len() < 5 || cut[..5].iter().any(|c| *c) {
        return Err(bad());
    }
    let ino: u64 = std::str::from_utf8(&f[4]).ok().and_then(|x| x.parse().ok()).ok_or_else(bad)?;
    let d = std::str::from_utf8(&f[3]).map_err(|_| bad())?;
    let (ma, mi) = d.split_once(':').ok_or_else(bad)?;
    let (ma, mi) = (u32::from_str_radix(ma, 16).map_err(|_| bad())?, u32::from_str_radix(mi, 16).map_err(|_| bad())?);
    if ino == 0 {
        return Ok(None);
    }
    let rest: &[u8] = f.get(5).map(|v| v.as_slice()).unwrap_or(b"");
    let is_cut = cut.get(5).copied().unwrap_or(false);
    let start = rest.iter().position(|c| *c != b' ').unwrap_or(rest.len());
    let mut path = &rest[start..];
    let deleted = !is_cut && path.ends_with(b" (deleted)");
    if deleted {
        path = &path[..path.len() - b" (deleted)".len()];
    }
    let mut p = Vec::with_capacity(path.len());
    let mut i = 0;
    while i < path.len() {
        if path[i..].starts_with(b"\\012") {
            p.push(b'\n');
            i += 4;
        } else {
            p.push(path[i]);
            i += 1;
        }
    }
    Ok(Some(MapLine { dev: sys::makedev(ma, mi), ino, path: p, deleted, cut: is_cut }))
}

/// A line of maps already in memory (tests).
pub fn parse_maps_line(l: &[u8]) -> std::io::Result<Option<MapLine>> {
    let (f, cut) = sys::split_fields(l, MAPS_FIELDS);
    parse_maps_fields(&f, &cut)
}

/// The locks of an open file, from its fdinfo read line by line, checked
/// against the file statx saw through the same descriptor: fdinfo's own
/// `ino:` and `mnt_id:` and each lock's inode must be that file's, or the
/// descriptor was closed and reused in between and nothing is counted.
pub struct LockScan {
    ino: u64,
    mnt_id: u64,
    seen_ino: Option<u64>,
    seen_mnt: Option<u64>,
    shared: bool,
    exclusive: bool,
}

impl LockScan {
    pub fn new(ino: u64, mnt_id: u64) -> LockScan {
        LockScan { ino, mnt_id, seen_ino: None, seen_mnt: None, shared: false, exclusive: false }
    }

    pub fn line(&mut self, l: &str) {
        let num = |v: &str| v.trim().parse::<u64>().ok();
        if let Some(v) = l.strip_prefix("ino:") {
            self.seen_ino = num(v);
        } else if let Some(v) = l.strip_prefix("mnt_id:") {
            self.seen_mnt = num(v);
        } else if let Some(v) = l.strip_prefix("lock:") {
            if v.contains("->") {
                return;
            }
            let f: Vec<&str> = v.split_whitespace().collect();
            if !f.get(1).is_some_and(|k| matches!(*k, "POSIX" | "FLOCK" | "OFDLCK")) {
                return;
            }
            // MAJ:MIN:INODE of the locked file.
            let lino = f.iter().find(|x| x.matches(':').count() == 2).and_then(|x| x.rsplit(':').next()?.parse::<u64>().ok());
            if lino != Some(self.ino) {
                return;
            }
            if f.contains(&"WRITE") {
                self.exclusive = true;
            } else {
                self.shared = true;
            }
        }
    }

    pub fn finish(&self) -> Vec<String> {
        if self.seen_ino != Some(self.ino) || self.seen_mnt != Some(self.mnt_id) {
            return Vec::new();
        }
        let mut out = Vec::new();
        if self.exclusive {
            out.push("lock (exclusive)".to_string());
        }
        if self.shared {
            out.push("lock (shared)".to_string());
        }
        out
    }
}

/// The same, from fdinfo's text (tests).
pub fn fdinfo_locks(text: &str, ino: u64, mnt_id: u64) -> Vec<String> {
    let mut s = LockScan::new(ino, mnt_id);
    text.lines().for_each(|l| s.line(l));
    s.finish()
}

/// Whether `copy`, a mount in another namespace, is the file system of
/// `target` and would stay when `target` is unmounted: a copy that is a
/// peer or a slave of the target's peer group is unmounted with it (mount
/// propagation), so it holds nothing (most system services' namespaces).
/// The source is compared as the parsed field (as the account service does,
/// os/accounts/src/folder.rs, `has_source`), never as a substring; for a
/// source that is no path (tmpfs and the like), the device number.
pub fn holds_copy(copy: &MountLine, target: &MountLine) -> bool {
    let same_fs = copy.fstype == target.fstype && if target.source.starts_with(b"/") { copy.source == target.source } else { copy.dev == target.dev };
    let follows = target.shared.is_some() && (copy.shared == target.shared || copy.master == target.shared);
    same_fs && !follows
}

/// One path to look for.
#[derive(Debug)]
pub struct PathCheck {
    st: Stat,
    /// The host's path, checked (see `Target::Path`).
    path: Option<Vec<u8>>,
    folder: bool,
    /// The target is a mount point of the host's, checked (its path), whose
    /// root is the root of its file system: anything on that file system
    /// (its device) is beneath it. A bind mount of a folder is not: only
    /// what is beneath that folder by path is.
    whole_fs: bool,
    /// For a mount point of the host's that mounts its file system's root:
    /// its line in the host's mountinfo (for other namespaces' copies).
    mount: Option<MountLine>,
    /// The file system's device as mountinfo and maps show it (a btrfs
    /// subvolume's statx device differs from it, and a snapshot shares it
    /// and the inode numbers), if the mount is the host's.
    sb_dev: Option<u64>,
}

#[derive(Default)]
struct Plan {
    paths: Vec<PathCheck>,
    devs: HashSet<u64>,
    block: bool,
    socks: HashMap<u64, diag::Sock>,
    lock: Option<Stat>,
}

/// Whether an entry of a process (a descriptor, its working folder or
/// root, a mapping) is the target or beneath it. `Unknown` when it cannot
/// be told (a path too long to be given, on the target's file system; a way
/// that crosses a file system that is not local): the process is then a
/// holder whose how is "unexamined", never left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match {
    Yes,
    No,
    Unknown,
}

/// What looking at one process may cost, in steps (about one system call
/// each, for that process's own entries: a descriptor costs 2, a line of
/// maps 1, a name looked up in the host 2, a folder walked up 4). Measured
/// on the CI's virtual machine (T113, run 50341572941): 330,000 steps (a
/// process with 150,000 descriptors and 30,000 mappings) took 1.3 s, about
/// 4 us a step. So a process costs any call at most about 0.8 s, and all of
/// one user's processes together at most about 1.6 s; the call's 10 s are
/// out of one user's reach. A desktop program has a few thousand
/// descriptors and mappings (about 10,000 steps). A process that goes over
/// is a holder whose how is "unexamined" (spec 32 section 1.2).
pub const PROCESS_STEPS: u64 = 200_000;
pub const USER_STEPS: u64 = 400_000;

/// A process went over its budget (`PROCESS_STEPS`, `USER_STEPS`).
#[derive(Debug)]
struct OverBudget;

impl std::fmt::Display for OverBudget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the process could not be examined within its budget")
    }
}

impl std::error::Error for OverBudget {}

fn is_over(e: &std::io::Error) -> bool {
    e.get_ref().is_some_and(|r| r.is::<OverBudget>())
}

/// What a path names in the host, as `Ctx::resolve` found it.
#[derive(Debug, Clone, Copy)]
enum Resolved {
    Is(Stat),
    Absent,
    Unknown,
}

/// Lookups in the host made during one call, remembered for the rest of it
/// (each path once; a prefix that leads nowhere once for every path beneath
/// it), so that one process's thousand entries, or many processes' copies
/// of one path, cost one lookup.
#[derive(Default)]
struct Lookups {
    done: HashMap<Vec<u8>, Resolved>,
    /// Prefixes that lead nowhere, by length and keyed hash (the key is the
    /// service's own, random: nobody can make two prefixes collide).
    dead: HashSet<(usize, u64)>,
    keys: std::collections::hash_map::RandomState,
}

impl Lookups {
    /// The hash of `p[..k]` at each end of a name `k` of the absolute path
    /// `p`, in order.
    fn prefixes(&self, p: &[u8]) -> Vec<(usize, u64)> {
        use std::hash::{BuildHasher, Hasher};
        let mut h = self.keys.build_hasher();
        let mut out = Vec::new();
        let mut from = 0;
        for k in 1..=p.len() {
            if k == p.len() || p[k] == b'/' {
                h.write(&p[from..k]);
                from = k;
                out.push((k, h.finish()));
            }
        }
        out
    }
}

struct Ctx<'a> {
    me: i32,
    deadline: &'a Deadline,
    host_ns: std::path::PathBuf,
    host: HashMap<u64, MountLine>,
    host_root: OwnedFd,
    /// Other namespaces looked at: does it hold the i-th path's mount.
    ns_seen: HashMap<(std::path::PathBuf, usize), bool>,
    /// Folders walked up from (`beneath_by_parents`), by (the i-th path,
    /// device, inode, mount): whether they are beneath it.
    beneath: std::cell::RefCell<HashMap<(usize, u64, u64, u64), bool>>,
    lookups: std::cell::RefCell<Lookups>,
    /// The process being looked at: steps spent, and its limit.
    spent: std::cell::Cell<u64>,
    limit: std::cell::Cell<u64>,
}

/// A /proc read: Ok(None) when the process or descriptor is gone.
fn soft<T>(r: std::io::Result<T>) -> std::io::Result<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(e) if sys::gone(&e) => Ok(None),
        Err(e) => Err(e),
    }
}

/// What readlink says of a /proc link.
enum Link {
    Path(Vec<u8>),
    /// Longer than the kernel will give (a page): the path is not known.
    Long,
    Gone,
}

fn link(p: &str) -> std::io::Result<Link> {
    match std::fs::read_link(p) {
        Ok(l) => Ok(Link::Path(l.as_os_str().as_bytes().to_vec())),
        Err(e) if e.raw_os_error() == Some(libc::ENAMETOOLONG) => Ok(Link::Long),
        Err(e) if sys::gone(&e) => Ok(Link::Gone),
        Err(e) => Err(e),
    }
}

fn ctx_err(pid: i32, what: &str, e: std::io::Error) -> std::io::Error {
    if e.kind() == std::io::ErrorKind::TimedOut || is_over(&e) {
        return e;
    }
    std::io::Error::new(e.kind(), format!("could not look at process {pid} ({what}): {e}"))
}

/// A lookup that failed: the deadline and the budget end the look; any
/// other failure means it could not be told.
fn unknown(e: std::io::Error) -> std::io::Result<Match> {
    if e.kind() == std::io::ErrorKind::TimedOut || is_over(&e) {
        Err(e)
    } else {
        Ok(Match::Unknown)
    }
}

impl Ctx<'_> {
    /// Spend `n` steps of the process's budget.
    fn charge(&self, n: u64) -> std::io::Result<()> {
        let s = self.spent.get().saturating_add(n);
        self.spent.set(s);
        if s > self.limit.get() {
            return Err(std::io::Error::other(OverBudget));
        }
        Ok(())
    }

    /// The host's mount that `p` is under, by the mount table alone (the
    /// longest mount point that `p` is beneath; any of several stacked
    /// there).
    fn covering(&self, p: &[u8]) -> Vec<&MountLine> {
        let mut best = 0;
        let mut out = Vec::new();
        for m in self.host.values() {
            if m.cut || !under(p, &m.point) {
                continue;
            }
            match m.point.len().cmp(&best) {
                std::cmp::Ordering::Greater => {
                    best = m.point.len();
                    out = vec![m];
                }
                std::cmp::Ordering::Equal => out.push(m),
                std::cmp::Ordering::Less => {}
            }
        }
        out
    }

    /// What `p`, a path a process sees, names in the host (beneath the
    /// host's root, no link followed, never into a file system that is not
    /// local: `sys::lookup_local_upto`). Looked up only if the host's mount
    /// that covers `p` (by the mount table alone) is on `dev`, the device of
    /// the entry being matched (`sb`: as maps shows it; else statx's, which
    /// for btrfs is a subvolume's own): otherwise it cannot be the same
    /// file, and nothing is looked up. Each path, and each prefix that leads
    /// nowhere, is looked up once a call.
    fn resolve(&self, p: &[u8], dev: u64, sb: bool) -> std::io::Result<Resolved> {
        let Some(rel) = p.strip_prefix(b"/") else { return Ok(Resolved::Absent) };
        if !self.covering(p).iter().any(|m| m.dev == dev || (!sb && m.fstype == b"btrfs")) {
            return Ok(Resolved::Absent);
        }
        self.charge(1)?;
        if let Some(r) = self.lookups.borrow().done.get(p) {
            return Ok(*r);
        }
        let prefixes = self.lookups.borrow().prefixes(p);
        if prefixes.iter().any(|k| self.lookups.borrow().dead.contains(k)) {
            self.lookups.borrow_mut().done.insert(p.to_vec(), Resolved::Absent);
            return Ok(Resolved::Absent);
        }
        self.charge(2 * prefixes.len() as u64)?;
        let r = match sys::lookup_local_upto(&self.host_root, rel, &self.host, self.deadline) {
            Ok(Ok(fd)) => match sys::fstat(fd.as_raw_fd()) {
                Ok(s) => Resolved::Is(s),
                Err(_) => Resolved::Unknown,
            },
            Ok(Err(sys::Stop::Absent(n))) => {
                // rel[..n] is p[..n + 1].
                if let Some(k) = prefixes.iter().find(|k| k.0 == n + 1) {
                    self.lookups.borrow_mut().dead.insert(*k);
                }
                Resolved::Absent
            }
            Ok(Err(sys::Stop::Unknown)) => Resolved::Unknown,
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => return Err(e),
            Err(_) => Resolved::Unknown,
        };
        self.lookups.borrow_mut().done.insert(p.to_vec(), r);
        Ok(r)
    }

    /// The process's descriptor, working folder or root `s` (at path `p`,
    /// None if too long to be given; `magic` is its /proc link) is the i-th
    /// target or inside it. "Beneath" by path only if the target's path is
    /// the host's, and this one is too: its mount is one of the host's, or
    /// (a sandbox's copy of a host folder) the path leads in the host to
    /// this same file. A process's own mount over a host path counts for
    /// nothing.
    fn path_matches(&self, i: usize, pc: &PathCheck, s: &Stat, p: Option<&[u8]>, magic: &str) -> std::io::Result<Match> {
        if (s.dev, s.ino) == (pc.st.dev, pc.st.ino) {
            return Ok(Match::Yes);
        }
        if !pc.folder {
            return Ok(Match::No);
        }
        if pc.whole_fs && s.dev == pc.st.dev {
            return Ok(Match::Yes);
        }
        let Some(dir) = &pc.path else { return Ok(Match::No) };
        match p {
            Some(p) if !under(p, dir) => Ok(Match::No),
            Some(_) if self.host.contains_key(&s.mnt_id) => Ok(Match::Yes),
            Some(p) => Ok(match self.resolve(p, s.dev, false)? {
                Resolved::Is(h) if (h.dev, h.ino) == (s.dev, s.ino) => Match::Yes,
                Resolved::Is(_) | Resolved::Absent => Match::No,
                Resolved::Unknown => Match::Unknown,
            }),
            None => self.deep(i, pc, dir, s, magic),
        }
    }

    /// An entry whose path is too long to be given. On a mount of the
    /// host's: beneath the target if its mount point is; if the target is
    /// on that same mount, a folder is walked up through its parents and a
    /// file cannot be told; otherwise not beneath. Not on a host mount (a
    /// namespace's own): not beneath unless it is on the target's file
    /// system, where it cannot be told.
    fn deep(&self, i: usize, pc: &PathCheck, dir: &[u8], s: &Stat, magic: &str) -> std::io::Result<Match> {
        let Some(m) = self.host.get(&s.mnt_id) else {
            return Ok(if s.dev == pc.st.dev || pc.sb_dev == Some(s.dev) { Match::Unknown } else { Match::No });
        };
        if !m.cut && under(&m.point, dir) {
            return Ok(Match::Yes);
        }
        if m.id != pc.st.mnt_id {
            return Ok(if m.cut { Match::Unknown } else { Match::No });
        }
        if !s.is_dir() || !sys::local_fs(&m.fstype) {
            return Ok(Match::Unknown);
        }
        self.beneath_by_parents(i, magic, pc)
    }

    /// Whether the folder `magic` (a /proc link), on the target's own
    /// mount, is the target folder or beneath it, found by going up through
    /// its parents ("..", which asks nothing of the file system) within that
    /// mount, at most 4096 steps. Each folder passed is remembered for the
    /// rest of the call, so a tree is walked up once.
    fn beneath_by_parents(&self, i: usize, magic: &str, pc: &PathCheck) -> std::io::Result<Match> {
        let c = std::ffi::CString::new(magic).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
        // SAFETY: a valid C string; O_PATH opens nothing for reading.
        let r = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC) };
        if r < 0 {
            let e = std::io::Error::last_os_error();
            return if sys::gone(&e) { Ok(Match::No) } else { unknown(e) };
        }
        // SAFETY: a new descriptor that we own.
        let mut cur = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(r) };
        let dotdot = std::ffi::CString::new("..").unwrap();
        let mut passed = Vec::new();
        let mut s = match sys::fstat(cur.as_raw_fd()) {
            Ok(s) => s,
            Err(e) => return unknown(e),
        };
        let found = loop {
            if passed.len() >= 4096 {
                break Match::Unknown;
            }
            self.charge(4)?;
            if passed.len() % 64 == 63 {
                self.deadline.check()?;
            }
            let key = (i, s.dev, s.ino, s.mnt_id);
            if let Some(b) = self.beneath.borrow().get(&key) {
                break if *b { Match::Yes } else { Match::No };
            }
            passed.push(key);
            if (s.dev, s.ino) == (pc.st.dev, pc.st.ino) {
                break Match::Yes;
            }
            if s.mnt_id != pc.st.mnt_id {
                break Match::No;
            }
            // SAFETY: a valid C string, relative to a descriptor we own.
            let r = unsafe { libc::openat(cur.as_raw_fd(), dotdot.as_ptr(), libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC) };
            if r < 0 {
                return unknown(std::io::Error::last_os_error());
            }
            // SAFETY: a new descriptor that we own.
            let up = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(r) };
            let su = match sys::fstat(up.as_raw_fd()) {
                Ok(su) => su,
                Err(e) => return unknown(e),
            };
            // The top of the mount (or of everything): the target is not
            // above it here.
            if (su.dev, su.ino, su.mnt_id) == (s.dev, s.ino, s.mnt_id) || su.mnt_id != s.mnt_id {
                break Match::No;
            }
            cur = up;
            s = su;
        };
        if found != Match::Unknown {
            let mut memo = self.beneath.borrow_mut();
            for k in passed {
                memo.insert(k, found == Match::Yes);
            }
        }
        Ok(found)
    }

    /// A mapping of a process, `in_host` if the process is in the host's
    /// mount namespace. A mapping whose path was cut is matched by its
    /// device and inode, and by the beginning of its path in the host's
    /// namespace; in another namespace, on the target's file system, it
    /// cannot be told.
    fn map_matches(&self, pc: &PathCheck, m: &MapLine, in_host: bool) -> std::io::Result<Match> {
        let st = &pc.st;
        let mut unsure = false;
        if m.ino == st.ino {
            if m.dev == st.dev {
                return Ok(Match::Yes);
            }
            // The superblock's device (btrfs): a snapshot has the same
            // device and inode, so the path must lead to this very file.
            if pc.sb_dev == Some(m.dev) && pc.path.is_some() {
                if m.deleted || m.cut {
                    unsure = true;
                } else if in_host && pc.path.as_deref() == Some(m.path.as_slice()) {
                    return Ok(Match::Yes);
                } else {
                    match self.resolve(&m.path, m.dev, true)? {
                        Resolved::Is(h) if (h.dev, h.ino) == (st.dev, st.ino) => return Ok(Match::Yes),
                        Resolved::Unknown => unsure = true,
                        _ => {}
                    }
                }
            }
        }
        let or = |b: bool| Ok(if b { Match::Yes } else if unsure { Match::Unknown } else { Match::No });
        if !pc.folder {
            return or(false);
        }
        if pc.whole_fs && m.dev == st.dev {
            return Ok(Match::Yes);
        }
        let Some(dir) = &pc.path else { return or(false) };
        let on_target_fs = m.dev == st.dev || pc.sb_dev == Some(m.dev);
        if m.cut {
            return match under_prefix(&m.path, dir) {
                Some(true) if in_host => Ok(Match::Yes),
                Some(true) | None if on_target_fs => Ok(Match::Unknown),
                _ => or(false),
            };
        }
        if !under(&m.path, dir) {
            return or(false);
        }
        if in_host {
            return Ok(Match::Yes);
        }
        match self.resolve(&m.path, m.dev, true)? {
            Resolved::Is(h) if h.ino == m.ino && (h.dev == m.dev || self.host.get(&h.mnt_id).is_some_and(|x| x.dev == m.dev)) => Ok(Match::Yes),
            Resolved::Unknown => Ok(Match::Unknown),
            _ => or(false),
        }
    }

    /// What one process holds, within `limit` steps. Ok(empty) if it
    /// ended during the look. A process that may hold the target, but could
    /// not be examined within its budget or has an entry of which it cannot
    /// be told, holds it as "unexamined" (if in no other way found).
    fn look(&mut self, pid: i32, pidfd: &OwnedFd, plan: &Plan, limit: u64) -> std::io::Result<Vec<String>> {
        self.spent.set(0);
        self.limit.set(limit);
        let mut hows = Vec::new();
        let mut unsure = false;
        let r = if limit == 0 { Err(std::io::Error::other(OverBudget)) } else { self.look_in(pid, pidfd, plan, &mut hows, &mut unsure) };
        match r {
            Ok(()) => {}
            Err(e) if is_over(&e) => unsure = true,
            Err(e) => return Err(e),
        }
        if unsure && hows.is_empty() {
            hows.push("unexamined".to_string());
        }
        Ok(hows)
    }

    fn look_in(&mut self, pid: i32, pidfd: &OwnedFd, plan: &Plan, hows: &mut Vec<String>, unsure: &mut bool) -> std::io::Result<()> {
        let add = |hows: &mut Vec<String>, h: &str| {
            if !hows.iter().any(|x| x == h) {
                hows.push(h.to_string());
            }
        };
        let hows = &mut *hows;
        let paths = !plan.paths.is_empty();
        let ns = if paths {
            match soft(std::fs::read_link(format!("/proc/{pid}/ns/mnt"))).map_err(|e| ctx_err(pid, "mount namespace", e))? {
                Some(n) => Some(n),
                None => return Ok(()),
            }
        } else {
            None
        };
        let in_host = ns.as_ref() == Some(&self.host_ns);
        if paths {
            for (what, how) in [("cwd", "working folder"), ("root", "root folder")] {
                let p = format!("/proc/{pid}/{what}");
                self.charge(2)?;
                let l = match link(&p).map_err(|e| ctx_err(pid, what, e))? {
                    Link::Gone => continue,
                    Link::Path(l) => Some(l),
                    Link::Long => None,
                };
                let Some(s) = soft(sys::statx(libc::AT_FDCWD, &p, 0)).map_err(|e| ctx_err(pid, what, e))? else { continue };
                for (i, pc) in plan.paths.iter().enumerate() {
                    // Most processes' root is the host's root, or a
                    // sandbox's own ("/" to readlink): such a root holds
                    // only the root itself (a sandbox's mounts are looked
                    // at below); a chroot holds what it is beneath.
                    if what == "root" && l.as_deref() == Some(b"/") && (s.dev, s.ino) != (pc.st.dev, pc.st.ino) {
                        continue;
                    }
                    match self.path_matches(i, pc, &s, l.as_deref(), &p).map_err(|e| ctx_err(pid, what, e))? {
                        Match::Yes => add(hows, how),
                        Match::Unknown => *unsure = true,
                        Match::No => {}
                    }
                }
            }
        }
        let files = !plan.devs.is_empty() || plan.lock.is_some() || paths;
        let only_paths = plan.devs.is_empty() && plan.lock.is_none() && plan.socks.is_empty();
        let dir = format!("/proc/{pid}/fd");
        let Some(rd) = soft(std::fs::read_dir(&dir)).map_err(|e| ctx_err(pid, "descriptors", e))? else { return Ok(()) };
        for (i, e) in rd.enumerate() {
            if i % 512 == 511 {
                self.deadline.check()?;
            }
            // Asked only about paths, and it holds one open: the rest of its
            // descriptors add nothing.
            if only_paths && hows.iter().any(|h| h == "open") {
                break;
            }
            let Some(e) = soft(e).map_err(|e| ctx_err(pid, "descriptors", e))? else { break };
            let name = e.file_name();
            let n = name.to_string_lossy();
            let fdp = format!("{dir}/{n}");
            self.charge(2)?;
            let l = match link(&fdp).map_err(|e| ctx_err(pid, "a descriptor", e))? {
                Link::Gone => continue,
                Link::Path(l) => Some(l),
                Link::Long => None,
            };
            if let Some(l) = &l {
                if let Some(ino) = l.strip_prefix(b"socket:[").and_then(|r| r.strip_suffix(b"]")).and_then(|n| std::str::from_utf8(n).ok()?.parse::<u64>().ok()) {
                    if let Some(s) = plan.socks.get(&ino) {
                        if !s.if_dual_stack || self.dual_stack(pid, pidfd, &n, ino)? {
                            add(hows, if s.listening { "listening" } else { "connected" });
                        }
                    }
                    continue;
                }
                if !l.starts_with(b"/") {
                    continue;
                }
            }
            if !files {
                continue;
            }
            let Some(s) = soft(sys::statx(libc::AT_FDCWD, &fdp, 0)).map_err(|e| ctx_err(pid, "a descriptor", e))? else { continue };
            if !plan.devs.is_empty() && s.is_dev() && plan.devs.contains(&s.rdev) && (s.mode & libc::S_IFMT == libc::S_IFBLK) == plan.block {
                add(hows, "open");
            }
            if let Some(st) = &plan.lock {
                if (s.dev, s.ino) == (st.dev, st.ino) {
                    let mut scan = LockScan::new(s.ino, s.mnt_id);
                    self.charge(16)?;
                    let r = sys::each_line(&format!("/proc/{pid}/fdinfo/{n}"), 4096, self.deadline, |l| {
                        scan.line(&String::from_utf8_lossy(l));
                        true
                    });
                    if soft(r).map_err(|e| ctx_err(pid, "fdinfo", e))?.is_none() {
                        continue;
                    }
                    for how in scan.finish() {
                        add(hows, &how);
                    }
                }
            }
            // Once it holds the target open, its other descriptors add
            // nothing to that.
            if hows.iter().any(|h| h == "open") {
                continue;
            }
            for (i, pc) in plan.paths.iter().enumerate() {
                match self.path_matches(i, pc, &s, l.as_deref(), &fdp).map_err(|e| ctx_err(pid, "a descriptor", e))? {
                    Match::Yes => add(hows, "open"),
                    Match::Unknown => *unsure = true,
                    Match::No => {}
                }
            }
        }
        if paths {
            let mut mapped = false;
            let mut maybe = false;
            let this = &*self;
            let r = sys::each_record(&format!("/proc/{pid}/maps"), MAPS_FIELDS, sys::FIELD_MAX, self.deadline, |f, cut| {
                this.charge(1)?;
                if let Some(m) = parse_maps_fields(f, cut)? {
                    for pc in &plan.paths {
                        match this.map_matches(pc, &m, in_host)? {
                            Match::Yes => {
                                mapped = true;
                                return Ok(false);
                            }
                            Match::Unknown => maybe = true,
                            Match::No => {}
                        }
                    }
                }
                Ok(true)
            });
            if soft(r).map_err(|e| ctx_err(pid, "maps", e))?.is_none() {
                return Ok(());
            }
            *unsure |= maybe;
            if mapped {
                add(hows, "mapped");
            }
            // Another mount namespace that has the same file system mounted
            // keeps it busy after it is unmounted here.
            if let Some(ns) = ns.filter(|_| !in_host) {
                for (i, pc) in plan.paths.iter().enumerate() {
                    let Some(tm) = &pc.mount else { continue };
                    let key = (ns.clone(), i);
                    let held = match self.ns_seen.get(&key) {
                        Some(h) => *h,
                        None => {
                            let mut h = false;
                            let this = &*self;
                            let r = sys::each_mount(&format!("/proc/{pid}/mountinfo"), self.deadline, |m| {
                                this.charge(1)?;
                                h = holds_copy(&m, tm);
                                Ok(!h)
                            });
                            if soft(r).map_err(|e| ctx_err(pid, "mountinfo", e))?.is_none() {
                                return Ok(());
                            }
                            self.ns_seen.insert(key, h);
                            h
                        }
                    };
                    if held {
                        add(hows, "mounted");
                    }
                }
            }
        }
        Ok(())
    }

    /// Whether descriptor `n` of the process, an IPv6 socket on `::` with
    /// inode `ino`, also answers for IPv4 (not IPV6_V6ONLY): a copy of it is
    /// taken for the time of one getsockopt. If the descriptor is no longer
    /// that socket (closed, or reused for something else), this process
    /// does not hold it there.
    fn dual_stack(&self, pid: i32, pidfd: &OwnedFd, n: &str, ino: u64) -> std::io::Result<bool> {
        self.charge(3)?;
        let Ok(fd) = n.parse::<i32>() else { return Ok(false) };
        let s = match sys::pidfd_getfd(pidfd.as_raw_fd(), fd) {
            Ok(s) => s,
            Err(e) if matches!(e.raw_os_error(), Some(libc::EBADF) | Some(libc::ESRCH)) => return Ok(false),
            Err(e) => return Err(ctx_err(pid, "a socket", e)),
        };
        if !sys::fstat(s.as_raw_fd()).is_ok_and(|x| x.ino == ino) {
            return Ok(false);
        }
        let mut v: libc::c_int = 0;
        let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
        // SAFETY: getsockopt fills one int.
        let r = unsafe { libc::getsockopt(s.as_raw_fd(), libc::IPPROTO_IPV6, libc::IPV6_V6ONLY, (&mut v as *mut libc::c_int).cast(), &mut len) };
        if r != 0 {
            let e = std::io::Error::last_os_error();
            if matches!(e.raw_os_error(), Some(libc::ENOTSOCK) | Some(libc::ENOPROTOOPT) | Some(libc::EOPNOTSUPP)) {
                return Ok(false);
            }
            return Err(ctx_err(pid, "a socket", e));
        }
        Ok(v == 0)
    }
}

/// The devices a block device stands for: itself, a whole disk's
/// partitions, and every device built on any of them (device-mapper, md,
/// loop: sysfs's `holders`), transitively, from the sysfs at `sys`. Any
/// part that cannot be read, or more than `limit` devices, is an error: an
/// incomplete family would leave holders out. Only an absent `holders`
/// folder is taken as "none".
pub fn block_family(rdev: u64, sys: &std::path::Path, limit: usize, deadline: &Deadline) -> std::io::Result<HashSet<u64>> {
    let bad = |what: &std::path::Path, e: std::io::Error| std::io::Error::new(e.kind(), format!("the block device's {}: {e}", what.display()));
    let dev_of = |d: &std::path::Path| -> std::io::Result<u64> {
        let f = d.join("dev");
        let t = std::fs::read_to_string(&f).map_err(|e| bad(&f, e))?;
        let (a, b) = t.trim().split_once(':').ok_or_else(|| bad(&f, std::io::ErrorKind::InvalidData.into()))?;
        let (Ok(a), Ok(b)) = (a.parse(), b.parse()) else { return Err(bad(&f, std::io::ErrorKind::InvalidData.into())) };
        Ok(sys::makedev(a, b))
    };
    let mut out = HashSet::new();
    let mut todo = vec![rdev];
    while let Some(d) = todo.pop() {
        deadline.check()?;
        if !out.insert(d) {
            continue;
        }
        if out.len() > limit {
            return Err(std::io::Error::other(format!("more than {limit} devices are built on the block device")));
        }
        let base = sys.join(format!("dev/block/{}:{}", libc::major(d), libc::minor(d)));
        for e in std::fs::read_dir(&base).map_err(|e| bad(&base, e))? {
            let e = e.map_err(|e| bad(&base, e))?;
            // Only a folder with a `partition` file is a partition; the
            // device's other entries are files and links (ENOTDIR).
            match std::fs::symlink_metadata(e.path().join("partition")) {
                Ok(_) => todo.push(dev_of(&e.path())?),
                Err(x) if x.kind() == std::io::ErrorKind::NotFound || x.raw_os_error() == Some(libc::ENOTDIR) => {}
                Err(x) => return Err(bad(&e.path(), x)),
            }
        }
        let h = base.join("holders");
        match std::fs::read_dir(&h) {
            Ok(rd) => {
                for e in rd {
                    let e = e.map_err(|e| bad(&h, e))?;
                    todo.push(dev_of(&sys.join("class/block").join(e.file_name()))?);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(bad(&h, e)),
        }
    }
    Ok(out)
}

/// What to look for, for a file, a folder or a mount point at `st`.
pub fn path_check(st: Stat, path: Option<Vec<u8>>, host: &HashMap<u64, MountLine>) -> PathCheck {
    let folder = st.is_dir();
    let m = host.get(&st.mnt_id);
    let mount_point = folder && st.mount_root && path.is_some() && m.is_some();
    let root_of_fs = mount_point && m.is_some_and(|m| m.root == b"/" && !m.cut);
    let whole_fs = root_of_fs && m.is_some_and(|m| m.dev == st.dev);
    PathCheck { st, path, folder, whole_fs, sb_dev: m.map(|m| m.dev), mount: if root_of_fs { m.cloned() } else { None } }
}

/// The mounts in the host's namespace of a device in `devs`: by the
/// device number mountinfo shows, or, for btrfs (which shows a device
/// number of its own), by its source when that is a device node: looked up
/// in /dev, beneath it and on its file system only, never by text.
fn mounts_of(devs: &HashSet<u64>, host: &HashMap<u64, MountLine>, root: &OwnedFd, deadline: &Deadline) -> std::io::Result<Vec<MountLine>> {
    let mut seen: HashMap<Vec<u8>, bool> = HashMap::new();
    let mut devdir: Option<OwnedFd> = None;
    let mut out = Vec::new();
    for m in host.values() {
        let mut from = devs.contains(&m.dev);
        if !from && m.fstype == b"btrfs" {
            if let Some(rel) = m.source.strip_prefix(b"/dev/") {
                from = match seen.get(&m.source) {
                    Some(b) => *b,
                    None => {
                        if devdir.is_none() {
                            let cannot = || std::io::Error::other("/dev could not be looked at");
                            let d = sys::lookup_local(root, b"dev", host, deadline)?.ok_or_else(cannot)?;
                            // Looked into: it must be local too.
                            if !host.get(&sys::fstat(d.as_raw_fd())?.mnt_id).is_some_and(|m| sys::local_fs(&m.fstype)) {
                                return Err(cannot());
                            }
                            devdir = Some(d);
                        }
                        let dd = devdir.as_ref().map(|d| d.as_raw_fd()).unwrap_or(-1);
                        let b = match sys::openat2_b(dd, rel, libc::O_PATH, sys::RESOLVE_BENEATH | sys::RESOLVE_NO_MAGICLINKS | sys::RESOLVE_NO_XDEV).and_then(|fd| sys::fstat(fd.as_raw_fd())) {
                            Ok(s) => s.mode & libc::S_IFMT == libc::S_IFBLK && devs.contains(&s.rdev),
                            Err(e) if matches!(e.raw_os_error(), Some(libc::ENOENT) | Some(libc::ENOTDIR) | Some(libc::ELOOP) | Some(libc::EXDEV)) => false,
                            Err(e) => return Err(std::io::Error::other(format!("the source of a mount: {e}"))),
                        };
                        seen.insert(m.source.clone(), b);
                        b
                    }
                };
            }
        }
        if from {
            out.push(m.clone());
        }
    }
    Ok(out)
}

/// Every process holding the target, with how, each held by a pidfd.
pub fn walk(target: &Target, deadline: &Deadline) -> std::io::Result<Walk> {
    walk_budget(target, deadline, PROCESS_STEPS, USER_STEPS)
}

/// `walk`, with these budgets for each process and each user's processes.
fn walk_budget(target: &Target, deadline: &Deadline, per_process: u64, per_user: u64) -> std::io::Result<Walk> {
    deadline.check()?;
    if let Target::Inhibitor { what } = target {
        return inhibitors(what, deadline);
    }
    let host_root = sys::host_root()?;
    let host = sys::host_mounts(deadline)?;
    let mut plan = Plan::default();
    match target {
        Target::Inhibitor { .. } => unreachable!(),
        Target::Port { port, protocol, address } => {
            for s in diag::sockets(*port, *protocol, *address, deadline)? {
                plan.socks.insert(s.inode, s);
            }
            if plan.socks.is_empty() {
                return Ok(Walk::default());
            }
        }
        Target::Lock { st } => plan.lock = Some(*st),
        Target::Device { rdev, block } => {
            plan.block = *block;
            plan.devs = if *block { block_family(*rdev, std::path::Path::new("/sys"), 4096, deadline)? } else { HashSet::from([*rdev]) };
            if *block {
                // Each file system mounted from one of them, as its mount
                // point: what is open, mapped or worked in beneath it, and
                // other namespaces' copies.
                for m in mounts_of(&plan.devs, &host, &host_root, deadline)? {
                    let cannot = || std::io::Error::other("a mount of the device could not be looked at (its mount point is too long, beneath a file system that is not local, or covered by another mount)");
                    if m.cut {
                        return Err(cannot());
                    }
                    let fd = sys::lookup_local(&host_root, &m.point, &host, deadline)?.ok_or_else(cannot)?;
                    let st = sys::fstat(fd.as_raw_fd())?;
                    if st.mnt_id != m.id {
                        return Err(cannot());
                    }
                    plan.paths.push(path_check(st, Some(m.point.clone()), &host));
                }
            }
        }
        Target::Path { st, path } => plan.paths.push(path_check(*st, path.clone(), &host)),
    }
    let host_ns = std::fs::read_link("/proc/1/ns/mnt")?;
    let mut ctx = Ctx {
        me: std::process::id() as i32,
        deadline,
        host_ns,
        host,
        host_root,
        ns_seen: HashMap::new(),
        beneath: Default::default(),
        lookups: Default::default(),
        spent: Default::default(),
        limit: Default::default(),
    };
    walk_with(&mut ctx, &plan, per_process, per_user)
}

/// The walk of every process, each within its budget and its owner's.
fn walk_with(ctx: &mut Ctx, plan: &Plan, per_process: u64, per_user: u64) -> std::io::Result<Walk> {
    let deadline = ctx.deadline;
    let mut out = Walk::default();
    let mut users: HashMap<u32, u64> = HashMap::new();
    for pid in sys::pids(deadline)? {
        deadline.check()?;
        if pid == ctx.me {
            continue;
        }
        let pidfd = match sys::pidfd_open(pid) {
            Ok(p) => p,
            Err(e) if sys::gone(&e) => continue,
            Err(e) => return Err(ctx_err(pid, "pidfd", e)),
        };
        let uid = match sys::uid_of(pid) {
            Ok(u) => u,
            Err(e) if sys::gone(&e) => continue,
            Err(e) => return Err(ctx_err(pid, "owner", e)),
        };
        let used = users.entry(uid).or_insert(0);
        let hows = ctx.look(pid, &pidfd, plan, per_process.min(per_user.saturating_sub(*used)))?;
        *used = used.saturating_add(ctx.spent.get().min(ctx.limit.get()));
        // Read while it ran: if it has ended since, what was read may be
        // its own or nothing; it holds nothing now.
        if hows.is_empty() || !sys::pidfd_alive(pidfd.as_raw_fd()).map_err(|e| ctx_err(pid, "pidfd", e))? {
            continue;
        }
        for how in hows {
            out.hits.push(Hit { pid, how });
        }
        out.pidfds.insert(pid, pidfd);
    }
    Ok(out)
}

/// Whether a process holds one of logind's inhibitor FIFOs open
/// (/run/systemd/inhibit/<n>.ref: logind hands its write end to the
/// program that took the inhibitor).
fn holds_inhibitor(pid: i32, deadline: &Deadline) -> std::io::Result<bool> {
    let dir = format!("/proc/{pid}/fd");
    let Some(rd) = soft(std::fs::read_dir(&dir))? else { return Ok(false) };
    for (i, e) in rd.enumerate() {
        if i % 512 == 511 {
            deadline.check()?;
        }
        let Some(e) = soft(e)? else { return Ok(false) };
        if let Link::Path(l) = link(&format!("{dir}/{}", e.file_name().to_string_lossy()))? {
            if l.starts_with(b"/run/systemd/inhibit/") && l.ends_with(b".ref") {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// logind's inhibitors of `what`, from its list (org.freedesktop.login1
/// ListInhibitors, through busctl, with what is left of the call's time
/// and a bound on its output). The subject comes from the PID, never from
/// the "who" the inhibitor wrote. logind gives a PID, not a handle: it is
/// held by a pidfd, and while it is held the observation is checked again:
/// the process must hold one of logind's inhibitor FIFOs open. A PID that
/// has ended, or whose process holds none (the inhibitor lives on in
/// another process that got the descriptor, or the PID was reused), is
/// answered as an inhibitor whose program could not be identified.
fn inhibitors(what: &str, deadline: &Deadline) -> std::io::Result<Walk> {
    let out = sys::run(
        "/usr/bin/busctl",
        &["--json=short", "call", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "ListInhibitors"],
        std::time::Duration::from_secs(5),
        1 << 20,
        deadline,
    )
    .map_err(|e| std::io::Error::new(e.kind(), format!("logind's list of inhibitors could not be read: {e}")))?;
    let v: serde_json::Value = serde_json::from_slice(&out).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let mut w = Walk::default();
    for h in parse_inhibitors(&v, what)? {
        deadline.check()?;
        if w.pidfds.contains_key(&h.pid) {
            w.hits.push(h);
            continue;
        }
        let pidfd = match sys::pidfd_open(h.pid) {
            Ok(p) => p,
            Err(e) if e.raw_os_error() == Some(libc::ESRCH) => {
                w.unidentified.push(h.how);
                continue;
            }
            Err(e) => return Err(e),
        };
        if holds_inhibitor(h.pid, deadline)? && sys::pidfd_alive(pidfd.as_raw_fd())? {
            w.pidfds.insert(h.pid, pidfd);
            w.hits.push(h);
        } else {
            w.unidentified.push(h.how);
        }
    }
    Ok(w)
}

/// The inhibitors of `what` in busctl's answer. An answer that is not the
/// list's form, or an entry that is not an inhibitor's, is an error, never
/// an empty list.
pub fn parse_inhibitors(v: &serde_json::Value, what: &str) -> std::io::Result<Vec<Hit>> {
    let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "logind's list of inhibitors is not in the form expected");
    let list = v.get("data").and_then(|d| d.get(0)).and_then(|d| d.as_array()).ok_or_else(bad)?;
    let mut out: Vec<Hit> = Vec::new();
    let mut seen: HashSet<Hit> = HashSet::new();
    for i in list {
        let a = i.as_array().filter(|a| a.len() == 6).ok_or_else(bad)?;
        let (Some(w), Some(mode), Some(pid)) = (a[0].as_str(), a[3].as_str(), a[5].as_u64()) else { return Err(bad()) };
        if pid == 0 || pid > i32::MAX as u64 {
            return Err(bad());
        }
        if w.split(':').any(|x| x == what) {
            let h = Hit { pid: pid as i32, how: format!("{} {what}", if mode == "delay" { "delays" } else { "inhibits" }) };
            if seen.insert(h.clone()) {
                out.push(h);
            }
        }
    }
    Ok(out)
}

/// The holders, as `caller` may see them: one per subject and way, with
/// the PIDs it may be given and a detail made for the group. A process that
/// could not be identified fails the call (`identify::identify`).
pub fn name(w: &Walk, caller: Caller, names: &mut Names, deadline: &Deadline) -> std::io::Result<Vec<Holder>> {
    let mut found: HashMap<i32, identify::Found> = HashMap::new();
    struct G {
        subject: Subject,
        how: String,
        pids: Vec<i32>,
        pid_set: HashSet<i32>,
        details: Vec<String>,
        detail_set: HashSet<String>,
    }
    let mut groups: Vec<G> = Vec::new();
    let mut index: HashMap<(Subject, String), usize> = HashMap::new();
    for h in &w.hits {
        let f = match found.get(&h.pid) {
            Some(f) => f.clone(),
            None => {
                let f = identify::identify(h.pid, w.pidfds.get(&h.pid), caller, names, deadline)?;
                found.insert(h.pid, f.clone());
                f
            }
        };
        let (subject, show) = identify::view(&f, caller);
        let key = (Subject { detail: String::new(), ..subject.clone() }, h.how.clone());
        let i = *index.entry(key).or_insert_with(|| {
            groups.push(G { subject: subject.clone(), how: h.how.clone(), pids: Vec::new(), pid_set: HashSet::new(), details: Vec::new(), detail_set: HashSet::new() });
            groups.len() - 1
        });
        let g = &mut groups[i];
        if show && g.pid_set.insert(h.pid) {
            g.pids.push(h.pid);
        }
        if g.detail_set.insert(subject.detail.clone()) {
            g.details.push(subject.detail);
        }
    }
    let mut out: Vec<Holder> = groups.into_iter().map(|g| Holder { subject: Subject { detail: group_detail(&g.details), ..g.subject }, how: g.how, pids: g.pids }).collect();
    let mut seen = HashSet::new();
    for how in &w.unidentified {
        if seen.insert(how.clone()) {
            out.push(Holder { subject: identify::unidentified("logind names a program that has ended, or that no longer holds this inhibitor itself"), how: how.clone(), pids: Vec::new() });
        }
    }
    Ok(out)
}

/// One detail for a group of processes: "unit; exe; PIDs 1, 2" when they
/// differ only by PID, else each one's.
pub fn group_detail(d: &[String]) -> String {
    if d.len() <= 1 {
        return d.first().cloned().unwrap_or_default();
    }
    let split: Vec<Option<(&str, &str)>> = d.iter().map(|x| x.rsplit_once("; PID ").filter(|(_, n)| n.bytes().all(|c| c.is_ascii_digit()))).collect();
    if let Some(Some((first, _))) = split.first() {
        if split.iter().all(|s| s.is_some_and(|(p, _)| p == *first)) {
            let pids: Vec<&str> = split.iter().map(|s| s.map(|(_, n)| n).unwrap_or("")).collect();
            return format!("{first}; PIDs {}", pids.join(", "));
        }
    }
    d.join(" | ")
}

/// Who holds the target, as `caller` may see it.
pub fn holders(target: &Target, caller: Caller, names: &mut Names, deadline: &Deadline) -> std::io::Result<Vec<Holder>> {
    let w = walk(target, deadline)?;
    name(&w, caller, names, deadline)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dl() -> Deadline {
        Deadline::after(std::time::Duration::from_secs(60))
    }

    fn ml(dev: u64, ino: u64, path: &[u8]) -> MapLine {
        MapLine { dev, ino, path: path.to_vec(), deleted: false, cut: false }
    }

    #[test]
    fn maps_locks_and_inhibitors() {
        let p = parse_maps_line(b"7f00-7f01 r-xp 00000000 fd:01 1234                       /usr/lib/libc.so.6").unwrap().unwrap();
        assert_eq!(p, ml(sys::makedev(0xfd, 1), 1234, b"/usr/lib/libc.so.6"));
        // A mapping of no file is a valid line that holds nothing; a line
        // that is not maps's form is an error.
        assert!(parse_maps_line(b"7f02-7f03 rw-p 00000000 00:00 0 ").unwrap().is_none());
        assert!(parse_maps_line(b"7f02-7f03 rw-p 00000000 00:00 0").unwrap().is_none());
        assert!(parse_maps_line(b"7f02-7f03 rw-p 00000000 00:00").is_err());
        assert!(parse_maps_line(b"7f02-7f03 rw-p 00000000 zz:00 5 /x").is_err());
        assert!(parse_maps_line(b"7f02-7f03 rw-p").is_err());
        let d = parse_maps_line(b"7f04-7f05 r--p 00000000 00:2f 99 /home/u/user/my file (deleted) (deleted)").unwrap().unwrap();
        assert_eq!((d.path.as_slice(), d.deleted), (&b"/home/u/user/my file (deleted)"[..], true));
        // A name that is not UTF-8, and a newline in a name.
        let n = parse_maps_line(b"7f04-7f05 r--p 00000000 00:2f 99 /x/\xff\\012y").unwrap().unwrap();
        assert_eq!(n.path, b"/x/\xff\ny".to_vec());
        let fi = "pos:\t0\nflags:\t02\nmnt_id:\t40\nino:\t99\nlock:\t1: FLOCK  ADVISORY  WRITE 33 00:2f:99 0 EOF\nlock:\t2: OFDLCK ADVISORY  READ  -1 00:2f:99 0 EOF\n";
        assert_eq!(fdinfo_locks(fi, 99, 40), vec!["lock (exclusive)", "lock (shared)"]);
        // The descriptor was reused for another file between statx and fdinfo.
        assert!(fdinfo_locks(fi, 98, 40).is_empty());
        assert!(fdinfo_locks(fi, 99, 41).is_empty());
        let v = serde_json::json!({"type": "a(ssssuu)", "data": [[["sleep:shutdown", "x", "y", "block", 1000, 42], ["idle", "x", "y", "block", 0, 7], ["shutdown", "z", "w", "delay", 0, 8], ["shutdown", "z", "w", "delay", 0, 8]]]});
        assert_eq!(parse_inhibitors(&v, "shutdown").unwrap(), vec![Hit { pid: 42, how: "inhibits shutdown".into() }, Hit { pid: 8, how: "delays shutdown".into() }]);
        // An answer in another form, or a broken entry, is an error; an
        // empty list is an answer.
        assert!(parse_inhibitors(&serde_json::json!({"type": "a(ssssuu)", "data": [[]]}), "sleep").unwrap().is_empty());
        assert!(parse_inhibitors(&serde_json::json!({"type": "a(ssssuu)"}), "sleep").is_err());
        assert!(parse_inhibitors(&serde_json::json!({"data": [[["sleep", "x", "y", "block", 0]]]}), "sleep").is_err());
        assert!(parse_inhibitors(&serde_json::json!({"data": [[["sleep", "x", "y", "block", 0, "42"]]]}), "sleep").is_err());
        let mi = sys::parse_mountinfo(b"50 1 0:60 / /home/u1/user/mnt rw shared:30 - tmpfs who-test rw\n\
            70 69 0:60 / /home/u1/user/mnt rw master:30 - tmpfs who-test rw\n\
            80 79 0:60 / /home/u1/user/mnt rw - tmpfs who-test rw\n\
            81 79 0:61 / /x rw - tmpfs who-test rw\n")
        .unwrap();
        assert!(!holds_copy(&mi[1], &mi[0]), "a slave follows the unmount");
        assert!(holds_copy(&mi[2], &mi[0]), "a private copy holds it");
        assert!(!holds_copy(&mi[3], &mi[0]), "another file system");
        assert!(under(b"/home/u1/user/x", b"/home/u1"));
        assert!(!under(b"/home/u10", b"/home/u1"));
        assert!(under(b"/a", b"/"));
        assert!(!under(b"/a", b""), "an empty folder is beneath nothing");
        assert_eq!(under_prefix(b"/home/u1/xxxx", b"/home/u1"), Some(true));
        assert_eq!(under_prefix(b"/home/u10xxx", b"/home/u1"), Some(false));
        assert_eq!(under_prefix(b"/home/u", b"/home/u1"), None);
        assert_eq!(under_prefix(b"/var", b"/home/u1"), Some(false));
        assert_eq!(group_detail(&["u; /bin/x; PID 5".into(), "u; /bin/x; PID 6".into()]), "u; /bin/x; PIDs 5, 6");
        assert_eq!(group_detail(&["u; /bin/x; PID 5".into(), "u; /bin/y; PID 6".into()]), "u; /bin/x; PID 5 | u; /bin/y; PID 6");
        assert_eq!(group_detail(&["u.service".into()]), "u.service");
    }

    fn mount(id: u64, dev: u64, root: &[u8], point: &[u8]) -> MountLine {
        MountLine { id, dev, root: root.to_vec(), point: point.to_vec(), fstype: b"ext4".to_vec(), source: b"/dev/sda1".to_vec(), shared: None, master: None, cut: false }
    }

    fn dir_stat(dev: u64, ino: u64, mnt_id: u64) -> Stat {
        Stat { dev, ino, mode: libc::S_IFDIR | 0o755, rdev: 0, mnt_id, mount_root: true, uid: 0, size: 0 }
    }

    // Must fix 1 of the second review: a mount root counts as the whole file
    // system only for a mount of the host's, checked, whose root is the file
    // system's root.
    #[test]
    fn a_mount_root_is_the_whole_file_system_only_when_it_is_one() {
        let dev = sys::makedev(8, 1);
        let host = HashMap::from([(40, mount(40, dev, b"/", b"/mnt/disk")), (41, mount(41, dev, b"/data/sub", b"/srv/sub"))]);
        // A host mount of the file system's root, its path checked: yes.
        let pc = path_check(dir_stat(dev, 2, 40), Some(b"/mnt/disk".to_vec()), &host);
        assert!(pc.whole_fs && pc.mount.is_some());
        // A host bind mount of a folder: by path only.
        let pc = path_check(dir_stat(dev, 77, 41), Some(b"/srv/sub".to_vec()), &host);
        assert!(!pc.whole_fs && pc.mount.is_none());
        // A caller's own bind mount (a mount ID that is not the host's,
        // no host path): never by device.
        let pc = path_check(dir_stat(dev, 2, 99), None, &host);
        assert!(!pc.whole_fs);
        // The host's mount, but its path could not be checked.
        let pc = path_check(dir_stat(dev, 2, 40), None, &host);
        assert!(!pc.whole_fs);
        // A root that is not the file system's device (a btrfs subvolume).
        let pc = path_check(dir_stat(sys::makedev(0, 50), 256, 40), Some(b"/mnt/disk".to_vec()), &host);
        assert!(!pc.whole_fs);
    }

    // Must fix 5: each collector fails when a source fails, next to one that
    // answers with nothing.
    #[test]
    fn a_family_that_cannot_be_read_is_an_error() {
        let d = std::env::temp_dir().join(format!("who-sysfs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let disk = d.join("dev/block/8:0");
        std::fs::create_dir_all(disk.join("sda1")).unwrap();
        std::fs::write(disk.join("sda1/partition"), "1").unwrap();
        std::fs::write(disk.join("sda1/dev"), "8:1\n").unwrap();
        std::fs::create_dir_all(disk.join("holders/dm-0")).unwrap();
        // The device's own files sit beside its partitions (run 50341572941:
        // a file there was taken for an error).
        std::fs::write(disk.join("uevent"), "MAJOR=8\n").unwrap();
        std::fs::write(disk.join("dev"), "8:0\n").unwrap();
        std::fs::create_dir_all(d.join("class/block/dm-0")).unwrap();
        std::fs::write(d.join("class/block/dm-0/dev"), "253:0\n").unwrap();
        for x in ["8:1", "253:0"] {
            std::fs::create_dir_all(d.join("dev/block").join(x)).unwrap();
        }
        let f = block_family(sys::makedev(8, 0), &d, 4096, &dl()).unwrap();
        assert_eq!(f, HashSet::from([sys::makedev(8, 0), sys::makedev(8, 1), sys::makedev(253, 0)]));
        // The limit is an error, not a family cut short.
        assert!(block_family(sys::makedev(8, 0), &d, 2, &dl()).is_err());
        // A device whose number cannot be read.
        std::fs::write(d.join("class/block/dm-0/dev"), "garbage\n").unwrap();
        assert!(block_family(sys::makedev(8, 0), &d, 4096, &dl()).is_err());
        // A device sysfs does not know.
        assert!(block_family(sys::makedev(9, 9), &d, 4096, &dl()).is_err());
        let _ = std::fs::remove_dir_all(&d);
        // This machine's own block devices, as its sysfs has them.
        let Ok(devs) = std::fs::read_dir("/sys/dev/block") else {
            crate::testenv::skip("a_family_that_cannot_be_read_is_an_error", Some("this machine's own disks"), "sysfs");
            return;
        };
        for e in devs.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let (a, b) = n.split_once(':').unwrap();
            let r = block_family(sys::makedev(a.parse().unwrap(), b.parse().unwrap()), std::path::Path::new("/sys"), 4096, &dl());
            assert!(r.is_ok(), "{n}: {r:?}");
        }
    }

    // A child that holds `f` open with an exclusive flock (as flock(1) does;
    // the build's sandbox has no flock(1)), then sleeps.
    fn child_holding(f: &std::path::Path) -> std::process::Child {
        use std::os::unix::process::CommandExt;
        let c = std::ffi::CString::new(f.as_os_str().as_bytes()).unwrap();
        let mut cmd = std::process::Command::new("sleep");
        cmd.arg("30");
        unsafe {
            cmd.pre_exec(move || {
                let fd = libc::open(c.as_ptr(), libc::O_RDWR);
                if fd < 0 || libc::flock(fd, libc::LOCK_EX) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let c = cmd.spawn().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        c
    }

    fn path_target(p: &std::path::Path) -> Target {
        let st = sys::statx(libc::AT_FDCWD, p.to_str().unwrap(), 0).unwrap();
        Target::Path { st, path: Some(p.as_os_str().as_bytes().to_vec()) }
    }

    // The walk, on this machine: this process's own descriptors are left
    // out, so a child holds things. Run as root (the look covers every
    // process); as another user it must fail, not answer in part.
    #[test]
    fn a_child_holding_a_file_and_a_lock_is_found() {
        let Some(tmp) = crate::testenv::local_temp() else {
            crate::testenv::skip("a_child_holding_a_file_and_a_lock_is_found", None, "a temporary folder on a local file system");
            return;
        };
        let dir = tmp.join(format!("who-walk-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("held");
        std::fs::write(&f, b"x").unwrap();
        let mut child = child_holding(&f);
        let root = crate::testenv::is_root();
        let h = walk(&path_target(&f), &dl());
        if !root {
            crate::testenv::skip("a_child_holding_a_file_and_a_lock_is_found", Some("the walk that finds the holders"), "root");
            assert!(h.is_err(), "a look that could not read every process must fail: {h:?}");
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_dir_all(&dir);
            return;
        }
        let h = h.unwrap();
        let ok_open = h.hits.iter().any(|x| x.pid == child.id() as i32 && x.how == "open");
        let st = sys::statx(libc::AT_FDCWD, f.to_str().unwrap(), 0).unwrap();
        let l = walk(&Target::Lock { st }, &dl()).unwrap();
        let ok_lock = l.hits.iter().any(|x| x.how == "lock (exclusive)");
        let d = walk(&path_target(&dir), &dl()).unwrap();
        let ok_dir = d.hits.iter().any(|x| x.pid == child.id() as i32);
        // Identity only: the folder without its path finds nothing beneath.
        let dst = sys::statx(libc::AT_FDCWD, dir.to_str().unwrap(), 0).unwrap();
        let d2 = walk(&Target::Path { st: dst, path: None }, &dl()).unwrap();
        let no_path = !d2.hits.iter().any(|x| x.pid == child.id() as i32);
        // The deadline passes in the middle of the call, at every point in
        // turn: the answer is TimedOut, or (once there are checks enough)
        // the whole answer; never part of it.
        let mut n = 1;
        let full = loop {
            let dn = Deadline::after_checks(n);
            match holders(&path_target(&f), Caller::System, &mut Names::with_table(""), &dn) {
                Err(e) => assert_eq!(e.kind(), std::io::ErrorKind::TimedOut, "{e}"),
                Ok(v) => break v,
            }
            n = if n < 64 { n + 1 } else { n * 2 };
        };
        let ok_full = full.iter().any(|x| x.pids.contains(&(child.id() as i32)));
        // The holder ends before it is named: it is named as gone, never as
        // whatever has its PID now.
        let _ = child.kill();
        let _ = child.wait();
        let mut names = Names::with_table("");
        let named = name(&h, Caller::System, &mut names, &dl()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(ok_open, "{h:?}");
        assert!(ok_lock, "{l:?}");
        assert!(ok_dir, "{d:?}");
        assert!(no_path, "{d2:?}");
        assert!(ok_full, "{full:?}");
        assert!(named.iter().all(|x| x.subject.kind == crate::subject::Kind::Gone || x.pids.iter().all(|p| *p != child.id() as i32)), "{named:?}");
    }

    #[test]
    fn a_deadline_passed_is_an_error() {
        let f = std::env::temp_dir();
        let past = Deadline::after_checks(0);
        let e = walk(&path_target(&f), &past).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::TimedOut);
        // In the middle of the walk (it passed the first check, and fails
        // while reading the host's mounts; as another user than root it
        // fails before, on the host's root).
        let e = walk(&path_target(&f), &Deadline::after_checks(1)).unwrap_err();
        if crate::testenv::is_root() {
            assert_eq!(e.kind(), std::io::ErrorKind::TimedOut);
        } else {
            crate::testenv::skip("a_deadline_passed_is_an_error", Some("the deadline in the middle of the walk"), "root");
        }
    }

    /// A context for the host as this process sees it (its own root and
    /// mount table, every mount taken as local: the build's sandbox has
    /// its root on whatever its host has).
    fn test_ctx(d: &Deadline) -> Ctx<'_> {
        let c = std::ffi::CString::new("/").unwrap();
        // SAFETY: a valid C string; O_PATH opens nothing for reading.
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC) };
        // SAFETY: a new descriptor that we own.
        let host_root = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(fd) };
        let mut host = HashMap::new();
        sys::each_mount("/proc/self/mountinfo", d, |m| {
            host.insert(m.id, m);
            Ok(true)
        })
        .unwrap();
        for m in host.values_mut() {
            if !sys::local_fs(&m.fstype) {
                m.fstype = b"ext4".to_vec();
            }
        }
        Ctx {
            me: std::process::id() as i32,
            deadline: d,
            host_ns: std::fs::read_link("/proc/self/ns/mnt").unwrap(),
            host,
            host_root,
            ns_seen: HashMap::new(),
            beneath: Default::default(),
            lookups: Default::default(),
            spent: Default::default(),
            limit: std::cell::Cell::new(u64::MAX),
        }
    }

    fn openat_dir(dir: &OwnedFd, name: &str, create: bool) -> OwnedFd {
        let c = std::ffi::CString::new(name).unwrap();
        // SAFETY: valid C strings, relative to a descriptor we own.
        unsafe {
            if create {
                assert_eq!(libc::mkdirat(dir.as_raw_fd(), c.as_ptr(), 0o755), 0);
            }
            let fd = libc::openat(dir.as_raw_fd(), c.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC);
            assert!(fd >= 0);
            <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(fd)
        }
    }

    fn chain(from: &OwnedFd, name: &str, levels: usize) -> OwnedFd {
        let mut cur = openat_dir(from, ".", false);
        for _ in 0..levels {
            cur = openat_dir(&cur, name, true);
        }
        cur
    }

    // Must fix of the third review (both readings): an entry too deep for
    // its path to be given is decided by its mount, or walked up once for
    // the whole call, or said to be unknown; never "no" when it could be.
    #[test]
    fn a_deep_entry_is_found_walked_once_or_unknown() {
        let Some(tmp) = crate::testenv::local_temp() else {
            crate::testenv::skip("a_deep_entry_is_found_walked_once_or_unknown", None, "a temporary folder on a local file system");
            return;
        };
        let top = tmp.join(format!("who-deep-{}", std::process::id()));
        let other = tmp.join(format!("who-deep-other-{}", std::process::id()));
        std::fs::create_dir_all(&top).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let topfd = openat_dir(&chain(&top_fd(&top), ".", 0), ".", false);
        let mid = chain(&topfd, &"a".repeat(200), 15);
        let d1 = chain(&mid, &"a".repeat(200), 15);
        let d2 = chain(&mid, &"b".repeat(200), 15);
        let c = std::ffi::CString::new("f").unwrap();
        // SAFETY: a valid C string, relative to a descriptor we own.
        let f = unsafe { libc::openat(d1.as_raw_fd(), c.as_ptr(), libc::O_CREAT | libc::O_RDWR | libc::O_CLOEXEC, 0o644) };
        assert!(f >= 0);
        // SAFETY: a new descriptor that we own.
        let f = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(f) };
        let d = dl();
        let ctx = test_ctx(&d);
        let magic = |fd: &OwnedFd| format!("/proc/self/fd/{}", fd.as_raw_fd());
        assert!(matches!(link(&magic(&d1)).unwrap(), Link::Long), "the test's folder is not too deep for its path");
        let st = |p: &std::path::Path| sys::statx(libc::AT_FDCWD, p.to_str().unwrap(), 0).unwrap();
        let pc = path_check(st(&top), Some(top.as_os_str().as_bytes().to_vec()), &ctx.host);
        let s1 = sys::fstat(d1.as_raw_fd()).unwrap();
        assert_eq!(ctx.path_matches(0, &pc, &s1, None, &magic(&d1)).unwrap(), Match::Yes);
        assert!(ctx.spent.get() >= 4 * 30);
        // A second folder of the same tree is walked up only to where the
        // first was.
        ctx.spent.set(0);
        let s2 = sys::fstat(d2.as_raw_fd()).unwrap();
        assert_eq!(ctx.path_matches(0, &pc, &s2, None, &magic(&d2)).unwrap(), Match::Yes);
        assert!(ctx.spent.get() <= 4 * 16, "{}", ctx.spent.get());
        // The same folder again (a thousand descriptors of it): one step.
        ctx.spent.set(0);
        assert_eq!(ctx.path_matches(0, &pc, &s1, None, &magic(&d1)).unwrap(), Match::Yes);
        assert_eq!(ctx.spent.get(), 4);
        // A file in it cannot be walked up from: it may be beneath.
        let sf = sys::fstat(f.as_raw_fd()).unwrap();
        assert_eq!(ctx.path_matches(0, &pc, &sf, None, &magic(&f)).unwrap(), Match::Unknown);
        // Another folder on the same mount: the deep folder is not beneath
        // it, walked up to the top of the mount.
        let pc2 = path_check(st(&other), Some(other.as_os_str().as_bytes().to_vec()), &ctx.host);
        assert_eq!(ctx.path_matches(1, &pc2, &s1, None, &magic(&d1)).unwrap(), Match::No);
        // A folder above the mount's own: its point decides, nothing walked.
        let root = std::path::Path::new("/");
        let pc3 = path_check(st(root), Some(b"/".to_vec()), &ctx.host);
        if pc3.st.mnt_id != s1.mnt_id {
            ctx.spent.set(0);
            assert_eq!(ctx.path_matches(2, &pc3, &sf, None, &magic(&f)).unwrap(), Match::Yes);
            assert_eq!(ctx.spent.get(), 0);
        } else {
            crate::testenv::skip("a_deep_entry_is_found_walked_once_or_unknown", Some("a mount beneath the target"), "a temporary folder on a mount of its own");
        }
        drop((d1, d2, mid, f, topfd));
        let _ = std::fs::remove_dir_all(&top);
        let _ = std::fs::remove_dir_all(&other);
    }

    fn top_fd(p: &std::path::Path) -> OwnedFd {
        let c = std::ffi::CString::new(p.as_os_str().as_bytes()).unwrap();
        // SAFETY: a valid C string.
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) };
        assert!(fd >= 0);
        // SAFETY: a new descriptor that we own.
        unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(fd) }
    }

    // Must fix 2 of the third review: a path is looked up in the host once
    // a call, a prefix that leads nowhere once for everything beneath it,
    // and nothing at all when the host's mount there is on another device.
    #[test]
    fn host_lookups_are_made_once_and_only_where_they_can_match() {
        let Some(tmp) = crate::testenv::local_temp() else {
            crate::testenv::skip("host_lookups_are_made_once_and_only_where_they_can_match", None, "a temporary folder on a local file system");
            return;
        };
        let dir = tmp.join(format!("who-res-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("here"), b"x").unwrap();
        let d = dl();
        let ctx = test_ctx(&d);
        let b = |p: std::path::PathBuf| p.as_os_str().as_bytes().to_vec();
        let here = b(dir.join("here"));
        let dev = ctx.covering(&here)[0].dev;
        let want = sys::statx(libc::AT_FDCWD, dir.join("here").to_str().unwrap(), 0).unwrap();
        assert!(matches!(ctx.resolve(&here, dev, true).unwrap(), Resolved::Is(s) if s.ino == want.ino));
        ctx.spent.set(0);
        assert!(matches!(ctx.resolve(&here, dev, true).unwrap(), Resolved::Is(_)));
        assert_eq!(ctx.spent.get(), 1, "a second time costs one step");
        ctx.spent.set(0);
        assert!(matches!(ctx.resolve(&b(dir.join("nothere/a/b")), dev, true).unwrap(), Resolved::Absent));
        assert!(ctx.spent.get() > 4);
        ctx.spent.set(0);
        for i in 0..1000 {
            assert!(matches!(ctx.resolve(&b(dir.join(format!("nothere/x{i}"))), dev, true).unwrap(), Resolved::Absent));
        }
        assert_eq!(ctx.spent.get(), 1000, "beneath a prefix that leads nowhere, nothing is looked up");
        // The host's mount there is on another device: not the same file,
        // and not looked up.
        ctx.spent.set(0);
        assert!(matches!(ctx.resolve(&b(dir.join("other")), dev ^ 0x5a5a, true).unwrap(), Resolved::Absent));
        assert_eq!(ctx.spent.get(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // The design change of the third review: a process that cannot be
    // examined within its budget, or whose owner's processes have spent
    // theirs, is a holder whose how is "unexamined"; the call goes on.
    #[test]
    fn a_process_over_its_budget_is_unexamined() {
        if !crate::testenv::is_root() {
            crate::testenv::skip("a_process_over_its_budget_is_unexamined", None, "root (the walk reads every process)");
            return;
        }
        let Some(tmp) = crate::testenv::local_temp() else {
            crate::testenv::skip("a_process_over_its_budget_is_unexamined", None, "a temporary folder on a local file system");
            return;
        };
        let dir = tmp.join(format!("who-budget-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("held");
        std::fs::write(&f, b"x").unwrap();
        let mut child = child_holding(&f);
        let me = child.id() as i32;
        let hows = |w: &Walk| w.hits.iter().filter(|h| h.pid == me).map(|h| h.how.clone()).collect::<Vec<_>>();
        let full = walk_budget(&path_target(&f), &dl(), PROCESS_STEPS, USER_STEPS);
        let small = walk_budget(&path_target(&f), &dl(), 3, USER_STEPS);
        let spent = walk_budget(&path_target(&f), &dl(), PROCESS_STEPS, 0);
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(hows(&full.unwrap()), vec!["open".to_string()]);
        assert_eq!(hows(&small.unwrap()), vec!["unexamined".to_string()]);
        assert_eq!(hows(&spent.unwrap()), vec!["unexamined".to_string()]);
    }
}
