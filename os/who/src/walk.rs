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

/// What a look found: the hits, and each holding process held by a pidfd.
#[derive(Debug, Default)]
pub struct Walk {
    pub hits: Vec<Hit>,
    pub pidfds: HashMap<i32, OwnedFd>,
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

/// One line of /proc/<pid>/maps: (device, inode, path, deleted). maps
/// escapes only a newline in a name (as \012).
pub fn parse_maps_line(l: &[u8]) -> Option<(u64, u64, Vec<u8>, bool)> {
    let mut f = l.splitn(6, |c| *c == b' ');
    let (_, _, _, dev, ino) = (f.next()?, f.next()?, f.next()?, f.next()?, f.next()?);
    let ino: u64 = std::str::from_utf8(ino).ok()?.parse().ok()?;
    if ino == 0 {
        return None;
    }
    let rest = f.next().unwrap_or(b"");
    let start = rest.iter().position(|c| *c != b' ').unwrap_or(rest.len());
    let mut path = &rest[start..];
    let deleted = path.ends_with(b" (deleted)");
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
    let d = std::str::from_utf8(dev).ok()?;
    let (ma, mi) = d.split_once(':')?;
    let (ma, mi) = (u32::from_str_radix(ma, 16).ok()?, u32::from_str_radix(mi, 16).ok()?);
    Some((sys::makedev(ma, mi), ino, p, deleted))
}

/// The locks of an open file, from its fdinfo, checked against the file
/// statx saw through the same descriptor: fdinfo's own `ino:` and `mnt_id:`
/// and each lock's inode must be that file's, or the descriptor was closed
/// and reused in between and nothing is counted.
pub fn fdinfo_locks(text: &str, ino: u64, mnt_id: u64) -> Vec<String> {
    let field = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)).and_then(|v| v.trim().parse::<u64>().ok());
    if field("ino:") != Some(ino) || field("mnt_id:") != Some(mnt_id) {
        return Vec::new();
    }
    text.lines()
        .filter_map(|l| l.strip_prefix("lock:"))
        .filter(|l| !l.contains("->"))
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            if !matches!(*f.get(1)?, "POSIX" | "FLOCK" | "OFDLCK") {
                return None;
            }
            // MAJ:MIN:INODE of the locked file.
            let lino: u64 = f.iter().find(|x| x.matches(':').count() == 2)?.rsplit(':').next()?.parse().ok()?;
            if lino != ino {
                return None;
            }
            Some(if f.contains(&"WRITE") { "lock (exclusive)".to_string() } else { "lock (shared)".to_string() })
        })
        .collect()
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
struct PathCheck {
    st: Stat,
    /// The host's path, checked (see `Target::Path`).
    path: Option<Vec<u8>>,
    folder: bool,
    root_mount: bool,
    /// For a mount point: its line in the host's mountinfo.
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

struct Ctx<'a> {
    me: i32,
    deadline: &'a Deadline,
    host_ns: std::path::PathBuf,
    host: HashMap<u64, MountLine>,
    host_root: OwnedFd,
    /// Other namespaces looked at: does it hold the i-th path's mount.
    ns_seen: HashMap<(std::path::PathBuf, usize), bool>,
}

/// A /proc read: Ok(None) when the process or descriptor is gone.
fn soft<T>(r: std::io::Result<T>) -> std::io::Result<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(e) if sys::gone(&e) => Ok(None),
        Err(e) => Err(e),
    }
}

fn link(p: &str) -> std::io::Result<Vec<u8>> {
    std::fs::read_link(p).map(|l| l.as_os_str().as_bytes().to_vec())
}

fn ctx_err(pid: i32, what: &str, e: std::io::Error) -> std::io::Error {
    if e.kind() == std::io::ErrorKind::TimedOut {
        return e;
    }
    std::io::Error::other(format!("could not look at process {pid} ({what}): {e}"))
}

impl Ctx<'_> {
    /// Whether `p`, a path a process sees, leads in the host (beneath the
    /// host's root, no link followed) to the file with inode `ino` on device
    /// `dev` (statx's device, or the superblock's as maps shows it).
    fn resolves(&self, p: &[u8], dev: u64, ino: u64) -> bool {
        let Some(rel) = p.strip_prefix(b"/") else { return false };
        let rel: &[u8] = if rel.is_empty() { b"." } else { rel };
        sys::openat2_b(self.host_root.as_raw_fd(), rel, libc::O_PATH | libc::O_NOFOLLOW, sys::BENEATH_STRICT)
            .and_then(|fd| sys::fstat(fd.as_raw_fd()))
            .is_ok_and(|s| s.ino == ino && (s.dev == dev || self.host.get(&s.mnt_id).is_some_and(|m| m.dev == dev)))
    }

    /// The process's descriptor, working folder or root `s` (at path `p`)
    /// is the target or inside it. "Beneath" by path only if the target's
    /// path is the host's, and this one is too: its mount is one of the
    /// host's, or (a sandbox's copy of a host folder) the path leads in the
    /// host to this same file. A process's own mount over a host path
    /// counts for nothing.
    fn path_matches(&self, pc: &PathCheck, s: &Stat, p: &[u8]) -> bool {
        if (s.dev, s.ino) == (pc.st.dev, pc.st.ino) {
            return true;
        }
        if !pc.folder {
            return false;
        }
        if pc.root_mount && s.dev == pc.st.dev {
            return true;
        }
        match &pc.path {
            Some(dir) => under(p, dir) && (self.host.contains_key(&s.mnt_id) || self.resolves(p, s.dev, s.ino)),
            None => false,
        }
    }

    /// A mapping (device and inode as maps shows them, path) of a process,
    /// `in_host` if the process is in the host's mount namespace.
    fn map_matches(&self, pc: &PathCheck, dev: u64, ino: u64, p: &[u8], deleted: bool, in_host: bool) -> bool {
        let st = &pc.st;
        if ino == st.ino {
            if dev == st.dev {
                return true;
            }
            // The superblock's device (btrfs): a snapshot has the same
            // device and inode, so the path must lead to this very file.
            let alias = pc.sb_dev.is_none_or(|d| d == dev);
            if alias && !deleted && pc.path.is_some() && ((in_host && pc.path.as_deref() == Some(p)) || self.resolves(p, st.dev, st.ino)) {
                return true;
            }
        }
        if !pc.folder {
            return false;
        }
        if pc.root_mount && dev == st.dev {
            return true;
        }
        match &pc.path {
            Some(dir) => under(p, dir) && (in_host || self.resolves(p, dev, ino)),
            None => false,
        }
    }

    /// What one process holds. Ok(empty) if it ended during the look.
    fn look(&mut self, pid: i32, pidfd: &OwnedFd, plan: &Plan) -> std::io::Result<Vec<String>> {
        let mut hows: Vec<String> = Vec::new();
        let add = |hows: &mut Vec<String>, h: &str| {
            if !hows.iter().any(|x| x == h) {
                hows.push(h.to_string());
            }
        };
        let paths = !plan.paths.is_empty();
        let ns = if paths {
            match soft(std::fs::read_link(format!("/proc/{pid}/ns/mnt"))).map_err(|e| ctx_err(pid, "mount namespace", e))? {
                Some(n) => Some(n),
                None => return Ok(hows),
            }
        } else {
            None
        };
        let in_host = ns.as_ref() == Some(&self.host_ns);
        if paths {
            for (what, how) in [("cwd", "working folder"), ("root", "root folder")] {
                let p = format!("/proc/{pid}/{what}");
                let Some(l) = soft(link(&p)).map_err(|e| ctx_err(pid, what, e))? else { continue };
                let Some(s) = soft(sys::statx(libc::AT_FDCWD, &p, 0)).map_err(|e| ctx_err(pid, what, e))? else { continue };
                for pc in &plan.paths {
                    // Most processes' root is the host's root, or a
                    // sandbox's own ("/" to readlink): such a root holds
                    // only the root itself (a sandbox's mounts are looked
                    // at below); a chroot holds what it is beneath.
                    if what == "root" && l == b"/" && (s.dev, s.ino) != (pc.st.dev, pc.st.ino) {
                        continue;
                    }
                    if self.path_matches(pc, &s, &l) {
                        add(&mut hows, how);
                    }
                }
            }
        }
        let dir = format!("/proc/{pid}/fd");
        let Some(rd) = soft(std::fs::read_dir(&dir)).map_err(|e| ctx_err(pid, "descriptors", e))? else { return Ok(hows) };
        for (i, e) in rd.enumerate() {
            if i % 512 == 511 {
                self.deadline.check()?;
            }
            let Some(e) = soft(e).map_err(|e| ctx_err(pid, "descriptors", e))? else { break };
            let name = e.file_name();
            let n = name.to_string_lossy();
            let fdp = format!("{dir}/{n}");
            let Some(l) = soft(link(&fdp)).map_err(|e| ctx_err(pid, "a descriptor", e))? else { continue };
            if !plan.socks.is_empty() {
                if let Some(ino) = l.strip_prefix(b"socket:[").and_then(|r| r.strip_suffix(b"]")).and_then(|n| std::str::from_utf8(n).ok()?.parse::<u64>().ok()) {
                    if let Some(s) = plan.socks.get(&ino) {
                        if !s.if_dual_stack || self.dual_stack(pid, pidfd, &n)? {
                            add(&mut hows, if s.listening { "listening" } else { "connected" });
                        }
                    }
                    continue;
                }
            }
            if !l.starts_with(b"/") {
                continue;
            }
            let Some(s) = soft(sys::statx(libc::AT_FDCWD, &fdp, 0)).map_err(|e| ctx_err(pid, "a descriptor", e))? else { continue };
            if !plan.devs.is_empty() && s.is_dev() && plan.devs.contains(&s.rdev) && (s.mode & libc::S_IFMT == libc::S_IFBLK) == plan.block {
                add(&mut hows, "open");
            }
            if let Some(st) = &plan.lock {
                if (s.dev, s.ino) == (st.dev, st.ino) {
                    let Some(info) = soft(sys::read_small(&format!("/proc/{pid}/fdinfo/{n}"), 256 << 10)).map_err(|e| ctx_err(pid, "fdinfo", e))? else { continue };
                    for how in fdinfo_locks(&String::from_utf8_lossy(&info), s.ino, s.mnt_id) {
                        add(&mut hows, &how);
                    }
                }
            }
            for pc in &plan.paths {
                if self.path_matches(pc, &s, &l) {
                    add(&mut hows, "open");
                }
            }
        }
        if paths {
            let mut mapped = false;
            let r = sys::each_line(&format!("/proc/{pid}/maps"), 8 << 10, self.deadline, |l| {
                if let Some((dev, ino, p, deleted)) = parse_maps_line(l) {
                    if plan.paths.iter().any(|pc| self.map_matches(pc, dev, ino, &p, deleted, in_host)) {
                        mapped = true;
                        return false;
                    }
                }
                true
            });
            if soft(r).map_err(|e| ctx_err(pid, "maps", e))?.is_none() {
                return Ok(hows);
            }
            if mapped {
                add(&mut hows, "mapped");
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
                            let r = sys::each_line(&format!("/proc/{pid}/mountinfo"), sys::MOUNT_LINE_MAX, self.deadline, |l| {
                                h = sys::parse_mount_line(l).is_some_and(|m| holds_copy(&m, tm));
                                !h
                            });
                            if soft(r).map_err(|e| ctx_err(pid, "mountinfo", e))?.is_none() {
                                return Ok(hows);
                            }
                            self.ns_seen.insert(key, h);
                            h
                        }
                    };
                    if held {
                        add(&mut hows, "mounted");
                    }
                }
            }
        }
        Ok(hows)
    }

    /// Whether descriptor `n` of the process, an IPv6 socket on `::`, also
    /// answers for IPv4 (not IPV6_V6ONLY): a copy of it is taken for the
    /// time of one getsockopt.
    fn dual_stack(&self, pid: i32, pidfd: &OwnedFd, n: &str) -> std::io::Result<bool> {
        let Ok(fd) = n.parse::<i32>() else { return Ok(false) };
        let s = match sys::pidfd_getfd(pidfd.as_raw_fd(), fd) {
            Ok(s) => s,
            Err(e) if matches!(e.raw_os_error(), Some(libc::EBADF) | Some(libc::ESRCH)) => return Ok(false),
            Err(e) => return Err(ctx_err(pid, "a socket", e)),
        };
        let mut v: libc::c_int = 0;
        let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
        // SAFETY: getsockopt fills one int.
        let r = unsafe { libc::getsockopt(s.as_raw_fd(), libc::IPPROTO_IPV6, libc::IPV6_V6ONLY, (&mut v as *mut libc::c_int).cast(), &mut len) };
        if r != 0 {
            return Err(ctx_err(pid, "a socket", std::io::Error::last_os_error()));
        }
        Ok(v == 0)
    }
}

/// The devices a block device stands for: itself, a whole disk's
/// partitions, and every device built on any of them (device-mapper, md,
/// loop: sysfs's `holders`), transitively.
pub fn block_family(rdev: u64) -> HashSet<u64> {
    let dev_of = |d: &std::path::Path| -> Option<u64> {
        let t = std::fs::read_to_string(d.join("dev")).ok()?;
        let (a, b) = t.trim().split_once(':')?;
        Some(sys::makedev(a.parse().ok()?, b.parse().ok()?))
    };
    let mut out = HashSet::new();
    let mut todo = vec![rdev];
    while let Some(d) = todo.pop() {
        if !out.insert(d) || out.len() > 4096 {
            continue;
        }
        let base = std::path::PathBuf::from(format!("/sys/dev/block/{}:{}", libc::major(d), libc::minor(d)));
        if let Ok(rd) = std::fs::read_dir(&base) {
            for e in rd.flatten() {
                if e.path().join("partition").exists() {
                    todo.extend(dev_of(&e.path()));
                }
            }
        }
        if let Ok(rd) = std::fs::read_dir(base.join("holders")) {
            for e in rd.flatten() {
                todo.extend(dev_of(&std::path::Path::new("/sys/class/block").join(e.file_name())));
            }
        }
    }
    out
}

fn path_check(st: Stat, path: Option<Vec<u8>>, host: &HashMap<u64, MountLine>) -> PathCheck {
    let folder = st.is_dir();
    let root_mount = folder && st.mount_root;
    let m = host.get(&st.mnt_id).cloned();
    PathCheck { st, path, folder, root_mount, sb_dev: m.as_ref().map(|m| m.dev), mount: if root_mount { m } else { None } }
}

/// The mounts in the host's namespace of a device in `devs`: by the
/// device number mountinfo shows, or by its source when that is a device
/// node in /dev (btrfs shows a device number of its own), looked up beneath
/// the host's root, never by text.
fn mounts_of(devs: &HashSet<u64>, host: &HashMap<u64, MountLine>, root: &OwnedFd) -> std::io::Result<Vec<MountLine>> {
    let mut seen: HashMap<Vec<u8>, bool> = HashMap::new();
    let mut out = Vec::new();
    for m in host.values() {
        let from = devs.contains(&m.dev)
            || (m.source.starts_with(b"/dev/") && {
                match seen.get(&m.source) {
                    Some(b) => *b,
                    None => {
                        let b = match sys::openat2_b(root.as_raw_fd(), &m.source[1..], libc::O_PATH, sys::RESOLVE_BENEATH | sys::RESOLVE_NO_MAGICLINKS).and_then(|fd| sys::fstat(fd.as_raw_fd())) {
                            Ok(s) => s.mode & libc::S_IFMT == libc::S_IFBLK && devs.contains(&s.rdev),
                            Err(e) if matches!(e.raw_os_error(), Some(libc::ENOENT) | Some(libc::ENOTDIR) | Some(libc::ELOOP)) => false,
                            Err(e) => return Err(std::io::Error::other(format!("the source of a mount: {e}"))),
                        };
                        seen.insert(m.source.clone(), b);
                        b
                    }
                }
            });
        if from {
            out.push(m.clone());
        }
    }
    Ok(out)
}

/// Every process holding the target, with how, each held by a pidfd.
pub fn walk(target: &Target, deadline: &Deadline) -> std::io::Result<Walk> {
    deadline.check()?;
    if let Target::Inhibitor { what } = target {
        return inhibitors(what);
    }
    let host_root = sys::host_root()?;
    let host = sys::host_mounts(deadline)?;
    let mut plan = Plan::default();
    match target {
        Target::Inhibitor { .. } => unreachable!(),
        Target::Port { port, protocol, address } => {
            for s in diag::sockets(*port, *protocol, *address)? {
                plan.socks.insert(s.inode, s);
            }
            if plan.socks.is_empty() {
                return Ok(Walk::default());
            }
        }
        Target::Lock { st } => plan.lock = Some(*st),
        Target::Device { rdev, block } => {
            plan.block = *block;
            plan.devs = if *block { block_family(*rdev) } else { HashSet::from([*rdev]) };
            if *block {
                // Each file system mounted from one of them, as its mount
                // point: what is open, mapped or worked in beneath it, and
                // other namespaces' copies.
                for m in mounts_of(&plan.devs, &host, &host_root)? {
                    let rel: &[u8] = if m.point == b"/" { b"." } else { &m.point[1..] };
                    let fd = sys::openat2_b(host_root.as_raw_fd(), rel, libc::O_PATH | libc::O_NOFOLLOW, sys::BENEATH_STRICT)
                        .map_err(|e| std::io::Error::other(format!("mount point {}: {e}", String::from_utf8_lossy(&m.point))))?;
                    let st = sys::fstat(fd.as_raw_fd())?;
                    if st.mnt_id != m.id {
                        return Err(std::io::Error::other(format!("{} is covered by another mount: what is beneath it cannot be looked at", String::from_utf8_lossy(&m.point))));
                    }
                    plan.paths.push(path_check(st, Some(m.point.clone()), &host));
                }
            }
        }
        Target::Path { st, path } => plan.paths.push(path_check(*st, path.clone(), &host)),
    }
    let host_ns = std::fs::read_link("/proc/1/ns/mnt")?;
    let mut ctx = Ctx { me: std::process::id() as i32, deadline, host_ns, host, host_root, ns_seen: HashMap::new() };
    let mut out = Walk::default();
    for pid in sys::pids()? {
        deadline.check()?;
        if pid == ctx.me {
            continue;
        }
        let pidfd = match sys::pidfd_open(pid) {
            Ok(p) => p,
            Err(e) if sys::gone(&e) => continue,
            Err(e) => return Err(ctx_err(pid, "pidfd", e)),
        };
        let hows = ctx.look(pid, &pidfd, &plan)?;
        // Read while it ran: if it has ended since, what was read may be
        // its own or nothing; it holds nothing now.
        if hows.is_empty() || !sys::pidfd_alive(pidfd.as_raw_fd()) {
            continue;
        }
        for how in hows {
            out.hits.push(Hit { pid, how });
        }
        out.pidfds.insert(pid, pidfd);
    }
    Ok(out)
}

/// logind's inhibitors of `what`, from its list (org.freedesktop.login1
/// ListInhibitors, through busctl, with a time limit and a bound on its
/// output). The subject comes from the PID, never from the "who" the
/// inhibitor wrote. logind gives a PID: it is held by a pidfd as soon as
/// the list is read; a PID reused between logind's answer and that is the
/// one gap left.
fn inhibitors(what: &str) -> std::io::Result<Walk> {
    let out = sys::run(
        "/usr/bin/busctl",
        &["--json=short", "call", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "ListInhibitors"],
        std::time::Duration::from_secs(5),
        1 << 20,
    )
    .map_err(|e| std::io::Error::other(format!("logind's list of inhibitors could not be read: {e}")))?;
    let v: serde_json::Value = serde_json::from_slice(&out).map_err(std::io::Error::other)?;
    let mut w = Walk::default();
    for h in parse_inhibitors(&v, what) {
        if !w.pidfds.contains_key(&h.pid) {
            match sys::pidfd_open(h.pid) {
                Ok(p) => {
                    w.pidfds.insert(h.pid, p);
                }
                Err(e) if sys::gone(&e) => continue,
                Err(e) => return Err(e),
            }
        }
        w.hits.push(h);
    }
    Ok(w)
}

pub fn parse_inhibitors(v: &serde_json::Value, what: &str) -> Vec<Hit> {
    let mut out: Vec<Hit> = Vec::new();
    let list = v.get("data").and_then(|d| d.get(0)).and_then(|d| d.as_array()).cloned().unwrap_or_default();
    for i in list {
        let Some(a) = i.as_array() else { continue };
        let (Some(w), Some(mode), Some(pid)) = (a.first().and_then(|x| x.as_str()), a.get(3).and_then(|x| x.as_str()), a.get(5).and_then(|x| x.as_i64())) else { continue };
        if w.split(':').any(|x| x == what) && pid > 0 && pid <= i32::MAX as i64 {
            let h = Hit { pid: pid as i32, how: format!("{} {what}", if mode == "delay" { "delays" } else { "inhibits" }) };
            if !out.contains(&h) {
                out.push(h);
            }
        }
    }
    out
}

/// The holders, as `caller` may see them: one per subject and way, with
/// the PIDs it may be given and a detail made for the group.
pub fn name(w: &Walk, caller: Caller, names: &mut Names) -> Vec<Holder> {
    let mut found: HashMap<i32, identify::Found> = HashMap::new();
    struct G {
        subject: Subject,
        how: String,
        pids: Vec<i32>,
        details: Vec<String>,
    }
    let mut groups: Vec<G> = Vec::new();
    let mut index: HashMap<(Subject, String), usize> = HashMap::new();
    for h in &w.hits {
        let f = found.entry(h.pid).or_insert_with(|| identify::identify(h.pid, w.pidfds.get(&h.pid), caller, names)).clone();
        let (subject, show) = identify::view(&f, caller);
        let key = (Subject { detail: String::new(), ..subject.clone() }, h.how.clone());
        let i = *index.entry(key).or_insert_with(|| {
            groups.push(G { subject: subject.clone(), how: h.how.clone(), pids: Vec::new(), details: Vec::new() });
            groups.len() - 1
        });
        let g = &mut groups[i];
        if show && !g.pids.contains(&h.pid) {
            g.pids.push(h.pid);
        }
        if !g.details.contains(&subject.detail) {
            g.details.push(subject.detail);
        }
    }
    groups
        .into_iter()
        .map(|g| Holder { subject: Subject { detail: group_detail(&g.details), ..g.subject }, how: g.how, pids: g.pids })
        .collect()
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
    Ok(name(&w, caller, names))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dl() -> Deadline {
        Deadline::after(std::time::Duration::from_secs(60))
    }

    #[test]
    fn maps_locks_and_inhibitors() {
        let p = parse_maps_line(b"7f00-7f01 r-xp 00000000 fd:01 1234                       /usr/lib/libc.so.6").unwrap();
        assert_eq!(p, (sys::makedev(0xfd, 1), 1234, b"/usr/lib/libc.so.6".to_vec(), false));
        assert!(parse_maps_line(b"7f02-7f03 rw-p 00000000 00:00 0 ").is_none());
        let d = parse_maps_line(b"7f04-7f05 r--p 00000000 00:2f 99 /home/u/user/my file (deleted) (deleted)").unwrap();
        assert_eq!((d.2.as_slice(), d.3), (&b"/home/u/user/my file (deleted)"[..], true));
        // A name that is not UTF-8, and a newline in a name.
        let n = parse_maps_line(b"7f04-7f05 r--p 00000000 00:2f 99 /x/\xff\\012y").unwrap();
        assert_eq!(n.2, b"/x/\xff\ny".to_vec());
        let fi = "pos:\t0\nflags:\t02\nmnt_id:\t40\nino:\t99\nlock:\t1: FLOCK  ADVISORY  WRITE 33 00:2f:99 0 EOF\nlock:\t2: OFDLCK ADVISORY  READ  -1 00:2f:99 0 EOF\n";
        assert_eq!(fdinfo_locks(fi, 99, 40), vec!["lock (exclusive)", "lock (shared)"]);
        // The descriptor was reused for another file between statx and fdinfo.
        assert!(fdinfo_locks(fi, 98, 40).is_empty());
        assert!(fdinfo_locks(fi, 99, 41).is_empty());
        let v = serde_json::json!({"type": "a(ssssuu)", "data": [[["sleep:shutdown", "x", "y", "block", 1000, 42], ["idle", "x", "y", "block", 0, 7], ["shutdown", "z", "w", "delay", 0, 8]]]});
        assert_eq!(parse_inhibitors(&v, "shutdown"), vec![Hit { pid: 42, how: "inhibits shutdown".into() }, Hit { pid: 8, how: "delays shutdown".into() }]);
        let mi = sys::parse_mountinfo(b"50 1 0:60 / /home/u1/user/mnt rw shared:30 - tmpfs who-test rw\n\
            70 69 0:60 / /home/u1/user/mnt rw master:30 - tmpfs who-test rw\n\
            80 79 0:60 / /home/u1/user/mnt rw - tmpfs who-test rw\n\
            81 79 0:61 / /x rw - tmpfs who-test rw\n");
        assert!(!holds_copy(&mi[1], &mi[0]), "a slave follows the unmount");
        assert!(holds_copy(&mi[2], &mi[0]), "a private copy holds it");
        assert!(!holds_copy(&mi[3], &mi[0]), "another file system");
        assert!(under(b"/home/u1/user/x", b"/home/u1"));
        assert!(!under(b"/home/u10", b"/home/u1"));
        assert!(under(b"/a", b"/"));
        assert!(!under(b"/a", b""), "an empty folder is beneath nothing");
        assert_eq!(group_detail(&["u; /bin/x; PID 5".into(), "u; /bin/x; PID 6".into()]), "u; /bin/x; PIDs 5, 6");
        assert_eq!(group_detail(&["u; /bin/x; PID 5".into(), "u; /bin/y; PID 6".into()]), "u; /bin/x; PID 5 | u; /bin/y; PID 6");
        assert_eq!(group_detail(&["u.service".into()]), "u.service");
    }

    fn child_holding(f: &std::path::Path) -> std::process::Child {
        let c = std::process::Command::new("flock").arg("-x").arg(f).arg("sleep").arg("30").spawn().unwrap();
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
        let dir = std::env::temp_dir().join(format!("who-walk-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("held");
        std::fs::write(&f, b"x").unwrap();
        let mut child = child_holding(&f);
        let root = unsafe { libc::geteuid() } == 0;
        let h = walk(&path_target(&f), &dl());
        if !root {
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
        // The holder ends before it is named: it is named as gone, never as
        // whatever has its PID now.
        let _ = child.kill();
        let _ = child.wait();
        let mut names = Names::with_table("");
        let named = name(&h, Caller::System, &mut names);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(ok_open, "{h:?}");
        assert!(ok_lock, "{l:?}");
        assert!(ok_dir, "{d:?}");
        assert!(no_path, "{d2:?}");
        assert!(named.iter().all(|x| x.subject.kind == crate::subject::Kind::Gone || x.pids.iter().all(|p| *p != child.id() as i32)), "{named:?}");
    }

    #[test]
    fn a_deadline_passed_is_an_error() {
        let f = std::env::temp_dir();
        let past = Deadline(std::time::Instant::now() - std::time::Duration::from_secs(1));
        let e = walk(&path_target(&f), &past).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::TimedOut);
    }
}
