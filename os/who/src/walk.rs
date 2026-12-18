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

use crate::diag;
use crate::identify::{self, Caller, Found};
use crate::names::Names;
use crate::subject::{Holder, Protocol};
use crate::sys::{self, Stat};
use std::collections::HashMap;
use std::net::IpAddr;

/// What is asked about, once resolved.
#[derive(Debug, Clone)]
pub enum Target {
    /// A file, a folder or a mount point: what statx says of it, and its path
    /// as the host sees it (for "beneath" and for mapped files).
    Path { st: Stat, path: String },
    /// A device node by number (character or block).
    Device { rdev: u64, block: bool },
    Port { port: u16, protocol: Option<Protocol>, address: Option<IpAddr> },
    /// Locks on a file.
    Lock { st: Stat },
    /// logind's inhibitors of "sleep", "shutdown", "idle", ...
    Inhibitor { what: String },
}

/// A process holds the target, in this way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub pid: i32,
    pub how: String,
}

fn under(path: &str, dir: &str) -> bool {
    if dir == "/" {
        return path.starts_with('/');
    }
    path == dir || path.strip_prefix(dir).is_some_and(|r| r.starts_with('/'))
}

/// One line of /proc/<pid>/maps: (device, inode, path).
pub fn parse_maps(text: &str) -> Vec<(u64, u64, String)> {
    let mut out: Vec<(u64, u64, String)> = Vec::new();
    for l in text.lines() {
        let mut f = l.splitn(6, ' ');
        let (_, _, _, dev, ino) = (f.next(), f.next(), f.next(), f.next(), f.next());
        let (Some(dev), Some(ino)) = (dev, ino) else { continue };
        let Ok(ino) = ino.parse::<u64>() else { continue };
        if ino == 0 {
            continue;
        }
        let path = f.next().unwrap_or("").trim_start().trim_end_matches(" (deleted)").to_string();
        let Some((ma, mi)) = dev.split_once(':') else { continue };
        let (Ok(ma), Ok(mi)) = (u32::from_str_radix(ma, 16), u32::from_str_radix(mi, 16)) else { continue };
        let e = (sys::makedev(ma, mi), ino, path);
        if !out.contains(&e) {
            out.push(e);
        }
    }
    out
}

/// The locks of an open file, from its fdinfo: "lock (shared)" or "lock
/// (exclusive)" for each POSIX, flock or OFD lock held through it.
pub fn fdinfo_locks(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("lock:"))
        .filter(|l| !l.contains("->"))
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            let kind = *f.get(1)?;
            if !matches!(kind, "POSIX" | "FLOCK" | "OFDLCK") {
                return None;
            }
            Some(if f.contains(&"WRITE") { "lock (exclusive)".to_string() } else { "lock (shared)".to_string() })
        })
        .collect()
}

/// For a mount point: the sources to look for in other namespaces, as in
/// the account service (os/accounts/src/folder.rs, `has_source`): the
/// mount's source field, parsed, never a substring. For a source that is
/// no path (tmpfs and the like), the file system's device number instead.
fn mount_of(mnt_id: u64) -> Option<sys::MountLine> {
    let t = std::fs::read_to_string("/proc/1/mountinfo").ok()?;
    sys::parse_mountinfo(&t).into_iter().find(|m| m.id == mnt_id)
}

/// Whether `copy`, a mount in another namespace, is the file system of
/// `target` and would stay when `target` is unmounted: a copy that is a
/// peer or a slave of the target's peer group is unmounted with it (mount
/// propagation), so it holds nothing (most system services' namespaces).
pub fn holds_copy(copy: &sys::MountLine, target: &sys::MountLine) -> bool {
    let same_fs = copy.fstype == target.fstype && if target.source.starts_with('/') { copy.source == target.source } else { copy.dev == target.dev };
    let follows = target.shared.is_some() && (copy.shared == target.shared || copy.master == target.shared);
    same_fs && !follows
}

/// Every process holding the target, with how.
pub fn hits(target: &Target) -> std::io::Result<Vec<Hit>> {
    let mut out = Vec::new();
    let me = std::process::id() as i32;
    match target {
        Target::Inhibitor { what } => return inhibitors(what),
        Target::Port { port, protocol, address } => {
            let socks = diag::sockets(*port, *protocol, *address)?;
            if socks.is_empty() {
                return Ok(out);
            }
            for pid in sys::pids() {
                if pid == me {
                    continue;
                }
                for (link, _) in fds(pid) {
                    let Some(ino) = link.strip_prefix("socket:[").and_then(|r| r.strip_suffix(']')).and_then(|n| n.parse::<u64>().ok()) else { continue };
                    if let Some(s) = socks.iter().find(|s| s.inode == ino) {
                        push(&mut out, pid, if s.listening { "listening" } else { "connected" });
                    }
                }
            }
        }
        Target::Lock { st } => {
            // Not /proc/locks: it hides a lock whose taker has ended (a
            // flock taken by flock(1) on a descriptor it was handed shows
            // PID 0 and is left out), and an OFD lock has PID -1 there. The
            // descriptors' fdinfo shows each lock held through them.
            for pid in sys::pids() {
                for (link, n) in fds(pid) {
                    if !link.starts_with('/') {
                        continue;
                    }
                    let Ok(s) = sys::statx(libc::AT_FDCWD, &format!("/proc/{pid}/fd/{n}"), 0) else { continue };
                    if (s.dev, s.ino) != (st.dev, st.ino) {
                        continue;
                    }
                    let info = std::fs::read_to_string(format!("/proc/{pid}/fdinfo/{n}")).unwrap_or_default();
                    for how in fdinfo_locks(&info) {
                        push(&mut out, pid, &how);
                    }
                }
            }
        }
        Target::Device { rdev, block } => {
            // Here a capture monitor's answer would come in (spec 32 section
            // 4.2, a later step): for a sound or camera node held by
            // PipeWire, the app PipeWire serves, not PipeWire. Not built.
            for pid in sys::pids() {
                if pid == me {
                    continue;
                }
                for (link, n) in fds(pid) {
                    if !link.starts_with("/dev/") && !link.starts_with('/') {
                        continue;
                    }
                    let Ok(s) = sys::statx(libc::AT_FDCWD, &format!("/proc/{pid}/fd/{n}"), 0) else { continue };
                    let is_block = s.mode & libc::S_IFMT == libc::S_IFBLK;
                    if s.is_dev() && s.rdev == *rdev && is_block == *block {
                        push(&mut out, pid, "open");
                    }
                }
            }
        }
        Target::Path { st, path } => {
            let folder = st.is_dir();
            let root_mount = folder && st.mount_root;
            let host_ns = std::fs::read_link("/proc/1/ns/mnt").ok();
            let target_mount = if root_mount { mount_of(st.mnt_id) } else { None };
            // The file system's device as mountinfo and maps show it (a
            // btrfs subvolume's statx device differs from it).
            let sb_dev = mount_of(st.mnt_id).map(|m| m.dev);
            let matches = |s: &Stat, p: &str| -> bool {
                if (s.dev, s.ino) == (st.dev, st.ino) {
                    return true;
                }
                // Beneath a folder by path, whatever file system it is on (a
                // mount under the folder is inside it), or anything on the
                // file system of a mount point.
                folder && ((root_mount && s.dev == st.dev) || under(p, path))
            };
            let mut ns_seen: HashMap<std::path::PathBuf, bool> = HashMap::new();
            for pid in sys::pids() {
                if pid == me {
                    continue;
                }
                for (what, how) in [("cwd", "working folder"), ("root", "root folder")] {
                    let p = format!("/proc/{pid}/{what}");
                    let link = std::fs::read_link(&p).map(|l| l.to_string_lossy().into_owned()).unwrap_or_default();
                    if what == "root" && link == "/" && path != "/" {
                        // The host's root, or a sandbox's own: the sandbox's
                        // mounts are looked at below.
                        if !matches!(sys::statx(libc::AT_FDCWD, &p, 0), Ok(s) if (s.dev, s.ino) == (st.dev, st.ino)) {
                            continue;
                        }
                    }
                    if let Ok(s) = sys::statx(libc::AT_FDCWD, &p, 0) {
                        if matches(&s, &link) {
                            push(&mut out, pid, how);
                        }
                    }
                }
                for (link, n) in fds(pid) {
                    if !link.starts_with('/') {
                        continue;
                    }
                    if let Ok(s) = sys::statx(libc::AT_FDCWD, &format!("/proc/{pid}/fd/{n}"), 0) {
                        if matches(&s, &link) {
                            push(&mut out, pid, "open");
                        }
                    }
                }
                if let Ok(m) = std::fs::read_to_string(format!("/proc/{pid}/maps")) {
                    for (dev, ino, p) in parse_maps(&m) {
                        let exact = ino == st.ino && (Some(dev) == sb_dev || dev == st.dev || p == *path);
                        if exact || (folder && under(&p, path) && (root_mount || Some(dev) == sb_dev || dev == st.dev)) {
                            push(&mut out, pid, "mapped");
                            break;
                        }
                    }
                }
                // Another mount namespace that has the same file system
                // mounted keeps it busy after it is unmounted here.
                if let Some(tm) = &target_mount {
                    let Ok(ns) = std::fs::read_link(format!("/proc/{pid}/ns/mnt")) else { continue };
                    if Some(&ns) == host_ns.as_ref() {
                        continue;
                    }
                    let held = match ns_seen.get(&ns) {
                        Some(h) => *h,
                        None => {
                            let h = std::fs::read_to_string(format!("/proc/{pid}/mountinfo"))
                                .map(|t| sys::parse_mountinfo(&t).iter().any(|m| holds_copy(m, tm)))
                                .unwrap_or(false);
                            ns_seen.insert(ns, h);
                            h
                        }
                    };
                    if held {
                        push(&mut out, pid, "mounted");
                    }
                }
            }
        }
    }
    Ok(out)
}

fn push(out: &mut Vec<Hit>, pid: i32, how: &str) {
    let h = Hit { pid, how: how.to_string() };
    if !out.contains(&h) {
        out.push(h);
    }
}

/// A process's descriptors: (what they point at, number).
fn fds(pid: i32) -> Vec<(String, String)> {
    let Ok(rd) = std::fs::read_dir(format!("/proc/{pid}/fd")) else { return Vec::new() };
    rd.flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            let l = std::fs::read_link(e.path()).ok()?.to_string_lossy().into_owned();
            Some((l, n))
        })
        .collect()
}

/// logind's inhibitors of `what`, from its list (org.freedesktop.login1
/// ListInhibitors, through busctl). The subject comes from the PID, never
/// from the "who" the inhibitor wrote.
fn inhibitors(what: &str) -> std::io::Result<Vec<Hit>> {
    let out = std::process::Command::new("busctl")
        .args(["--json=short", "call", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "ListInhibitors"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()?;
    if !out.status.success() {
        return Err(std::io::Error::other("logind's list of inhibitors could not be read"));
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(std::io::Error::other)?;
    Ok(parse_inhibitors(&v, what))
}

pub fn parse_inhibitors(v: &serde_json::Value, what: &str) -> Vec<Hit> {
    let mut out = Vec::new();
    let list = v.get("data").and_then(|d| d.get(0)).and_then(|d| d.as_array()).cloned().unwrap_or_default();
    for i in list {
        let Some(a) = i.as_array() else { continue };
        let (Some(w), Some(mode), Some(pid)) = (a.first().and_then(|x| x.as_str()), a.get(3).and_then(|x| x.as_str()), a.get(5).and_then(|x| x.as_i64())) else { continue };
        if w.split(':').any(|x| x == what) {
            push(&mut out, pid as i32, &format!("{} {what}", if mode == "delay" { "delays" } else { "inhibits" }));
        }
    }
    out
}

/// The holders, as `caller` may see them: one per subject and way, with
/// the PIDs it may be given.
pub fn holders(target: &Target, caller: Caller, names: &mut Names) -> std::io::Result<Vec<Holder>> {
    let hits = hits(target)?;
    let mut found: HashMap<i32, Found> = HashMap::new();
    let mut out: Vec<Holder> = Vec::new();
    for h in hits {
        let f = found.entry(h.pid).or_insert_with(|| identify::identify(h.pid, None, names)).clone();
        let (subject, show) = identify::view(&f, caller);
        // The detail names PIDs; one holder per subject and way gathers them.
        let key_subject = crate::subject::Subject { detail: String::new(), ..subject.clone() };
        match out.iter_mut().find(|x| x.how == h.how && crate::subject::Subject { detail: String::new(), ..x.subject.clone() } == key_subject) {
            Some(x) => {
                if show && !x.pids.contains(&h.pid) {
                    x.pids.push(h.pid);
                }
            }
            None => out.push(Holder { subject, how: h.how, pids: if show { vec![h.pid] } else { vec![] } }),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_locks_and_inhibitors() {
        let m = "7f00-7f01 r-xp 00000000 fd:01 1234 /usr/lib/libc.so.6\n7f02-7f03 rw-p 00000000 00:00 0 \n7f04-7f05 r--p 00000000 00:2f 99 /home/u/user/my file (deleted)\n";
        let p = parse_maps(m);
        assert_eq!(p, vec![(sys::makedev(0xfd, 1), 1234, "/usr/lib/libc.so.6".into()), (sys::makedev(0, 0x2f), 99, "/home/u/user/my file".into())]);
        let fi = "pos:\t0\nflags:\t02\nlock:\t1: FLOCK  ADVISORY  WRITE 33 00:2f:99 0 EOF\nlock:\t2: OFDLCK ADVISORY  READ  -1 00:2f:99 0 EOF\n";
        assert_eq!(fdinfo_locks(fi), vec!["lock (exclusive)", "lock (shared)"]);
        let v = serde_json::json!({"type": "a(ssssuu)", "data": [[["sleep:shutdown", "x", "y", "block", 1000, 42], ["idle", "x", "y", "block", 0, 7], ["shutdown", "z", "w", "delay", 0, 8]]]});
        assert_eq!(parse_inhibitors(&v, "shutdown"), vec![Hit { pid: 42, how: "inhibits shutdown".into() }, Hit { pid: 8, how: "delays shutdown".into() }]);
        let mi = sys::parse_mountinfo("50 1 0:60 / /home/u1/user/mnt rw shared:30 - tmpfs who-test rw\n\
            70 69 0:60 / /home/u1/user/mnt rw master:30 - tmpfs who-test rw\n\
            80 79 0:60 / /home/u1/user/mnt rw - tmpfs who-test rw\n\
            81 79 0:61 / /x rw - tmpfs who-test rw\n");
        assert!(!holds_copy(&mi[1], &mi[0]), "a slave follows the unmount");
        assert!(holds_copy(&mi[2], &mi[0]), "a private copy holds it");
        assert!(!holds_copy(&mi[3], &mi[0]), "another file system");
        assert!(under("/home/u1/user/x", "/home/u1"));
        assert!(!under("/home/u10", "/home/u1"));
        assert!(under("/a", "/"));
    }

    // The walk, on this machine: this process's own descriptors are left
    // out, so a child holds things.
    #[test]
    fn a_child_holding_a_file_and_a_lock_is_found() {
        let dir = std::env::temp_dir().join(format!("who-walk-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("held");
        std::fs::write(&f, b"x").unwrap();
        let mut child = std::process::Command::new("flock").arg("-x").arg(&f).arg("sleep").arg("30").spawn().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        let st = sys::statx(libc::AT_FDCWD, f.to_str().unwrap(), 0).unwrap();
        let h = hits(&Target::Path { st, path: f.to_string_lossy().into() }).unwrap();
        let ok_open = h.iter().any(|x| x.pid == child.id() as i32 && x.how == "open");
        let l = hits(&Target::Lock { st }).unwrap();
        let ok_lock = l.iter().any(|x| x.how == "lock (exclusive)");
        let dst = sys::statx(libc::AT_FDCWD, dir.to_str().unwrap(), 0).unwrap();
        let d = hits(&Target::Path { st: dst, path: dir.to_string_lossy().into() }).unwrap();
        let ok_dir = d.iter().any(|x| x.pid == child.id() as i32);
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(ok_open, "{h:?}");
        assert!(ok_lock, "{l:?}");
        assert!(ok_dir, "{d:?}");
    }
}
