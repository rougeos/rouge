//! The read-only root of a signed-in user's folder (spec 04 section 1.1).
//!
//! homed mounts the folder at /home/<user>. To lock it, each of the three
//! folders (apps, config, user) is bound onto itself, then the folder's own
//! mount is made read-only: nothing, the user's programs or root, can then
//! add, rename or remove an entry in the root through it, and the three
//! folders stay writable. homed must be able to write the root during every
//! change to the user record, and the binds must be gone before it signs the
//! user out (proof, step 1), so the service lifts the lock around those.

#[cfg(feature = "homed")]
use crate::util;
use std::path::Path;

pub const FOLDERS: [&str; 3] = ["apps", "config", "user"];

struct Mount {
    /// major:minor of the file system.
    #[cfg_attr(feature = "homed", allow(dead_code))]
    fs: String,
    point: String,
    opts: String,
}

fn unescape(s: &str) -> String {
    // mountinfo escapes space, tab, newline and backslash as \ooo.
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 4 <= b.len() {
            if let Ok(n) = u8::from_str_radix(&s[i + 1..i + 4], 8) {
                out.push(n);
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn mounts() -> Vec<Mount> {
    let text = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            if f.len() < 6 {
                return None;
            }
            Some(Mount { fs: f[2].to_string(), point: unescape(f[4]), opts: f[5].to_string() })
        })
        .collect()
}

/// The topmost mount at exactly `path`, if any: its per-mount options.
fn top(path: &str) -> Option<String> {
    mounts().into_iter().rfind(|m| m.point == path).map(|m| m.opts)
}

/// Every mount point whose source is `dev` (for example a folder's
/// encrypted device), last mounted first.
#[cfg(feature = "homed")]
pub fn points_of_source(dev: &str) -> Vec<String> {
    let text = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let mut out: Vec<String> = text
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            let sep = f.iter().position(|x| *x == "-")?;
            (f.get(sep + 2).map(|s| unescape(s)) == Some(dev.to_string())).then(|| unescape(f[4]))
        })
        .collect();
    out.reverse();
    out
}

pub fn is_mounted(path: &str) -> bool {
    top(path).is_some()
}

/// The mounts below `dir` of the file system whose mount is at `of`.
#[cfg(not(feature = "homed"))]
pub fn below_of_the_same_file_system(dir: &str, of: &str) -> Vec<String> {
    let all = mounts();
    let Some(fs) = all.iter().rfind(|m| m.point == of).map(|m| m.fs.clone()) else { return vec![] };
    let pre = format!("{dir}/");
    all.into_iter().filter(|m| m.fs == fs && m.point.starts_with(&pre)).map(|m| m.point).collect()
}

/// Whether anything is mounted below `path` (not on it).
pub fn has_under(path: &str) -> bool {
    let pre = format!("{}/", path.trim_end_matches('/'));
    mounts().iter().any(|m| m.point.starts_with(&pre))
}

fn ro(opts: &str) -> bool {
    opts.split(',').any(|o| o == "ro")
}

/// Whether the root is held read-only with every folder writable.
pub fn locked(home: &str) -> bool {
    match top(home) {
        Some(o) if ro(&o) => FOLDERS.iter().all(|d| {
            let p = format!("{home}/{d}");
            !Path::new(&p).is_dir() || top(&p).map(|o| !ro(&o)).unwrap_or(false)
        }),
        _ => false,
    }
}

/// Bind each folder onto itself, then make the root's mount read-only.
#[cfg(feature = "homed")]
pub fn lock(home: &str) -> Result<(), String> {
    if !is_mounted(home) {
        return Err(format!("{home} is not mounted"));
    }
    for d in FOLDERS {
        let p = format!("{home}/{d}");
        if Path::new(&p).is_dir() && !is_mounted(&p) {
            util::must("mount", &["--bind", &p, &p])?;
        }
    }
    remount_ro(home)?;
    if !locked(home) {
        return Err(format!("{home}: the root is still writable after locking"));
    }
    Ok(())
}

/// Make the root's mount read-only. The kernel refuses while any file on
/// that mount is open for writing ("mount point is busy"). A user's program
/// that created a file in the root during a window and keeps it open would
/// so keep the root writable for good (full Part A, run 49013926086). A
/// short race is retried; after that, the user's programs holding a file in
/// the root open for writing are killed and the remount is made again.
#[cfg(feature = "homed")]
fn remount_ro(home: &str) -> Result<(), String> {
    let mut last = String::new();
    for i in 0..40 {
        match util::must("mount", &["-o", "remount,bind,ro", home]) {
            Ok(_) => return Ok(()),
            Err(e) => last = e,
        }
        if i >= 10 {
            let killed = kill_root_writers(home);
            if !killed.is_empty() {
                rouge_peer::log!("{home}: killed programs holding files in the root open for writing: {killed:?}");
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    Err(last)
}

/// Kill (SIGKILL) every process owned by the folder's user that holds a file
/// in the folder's root (not in apps, config or user) open for writing.
/// Processes of other users, root's included, are left alone.
#[cfg(feature = "homed")]
fn kill_root_writers(home: &str) -> Vec<i32> {
    use std::os::unix::fs::MetadataExt;
    let uid = match std::fs::metadata(format!("{home}/user")) {
        Ok(m) => m.uid(),
        Err(_) => return vec![],
    };
    let prefix = format!("{home}/");
    let mut killed = vec![];
    let Ok(procs) = std::fs::read_dir("/proc") else { return killed };
    for e in procs.flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<i32>() else { continue };
        let Ok(m) = std::fs::metadata(format!("/proc/{pid}")) else { continue };
        if m.uid() != uid {
            continue;
        }
        let Ok(fds) = std::fs::read_dir(format!("/proc/{pid}/fd")) else { continue };
        let writer = fds.flatten().any(|fd| {
            let Ok(target) = std::fs::read_link(fd.path()) else { return false };
            let t = target.to_string_lossy();
            let Some(rest) = t.strip_prefix(&prefix) else { return false };
            let first = rest.split('/').next().unwrap_or("");
            if FOLDERS.contains(&first) {
                return false;
            }
            let info = std::fs::read_to_string(format!("/proc/{pid}/fdinfo/{}", fd.file_name().to_string_lossy()))
                .unwrap_or_default();
            info.lines()
                .find_map(|l| l.strip_prefix("flags:"))
                .and_then(|f| u32::from_str_radix(f.trim(), 8).ok())
                .map(|f| f & 3 != 0)
                .unwrap_or(false)
        });
        if writer {
            unsafe {
                libc::kill(pid, libc::SIGKILL);
            }
            killed.push(pid);
        }
    }
    killed
}

/// Make the root writable again, keeping the folders' binds: for homed's
/// record writes while the user is signed in.
#[cfg(feature = "homed")]
pub fn open_root(home: &str) -> Result<(), String> {
    if let Some(o) = top(home) {
        if ro(&o) {
            util::must("mount", &["-o", "remount,bind,rw", home])?;
        }
    }
    Ok(())
}

/// Remove the lock entirely, for sign-out: root writable, binds gone.
#[cfg(feature = "homed")]
pub fn release(home: &str) -> Result<(), String> {
    open_root(home)?;
    for d in FOLDERS {
        let p = format!("{home}/{d}");
        // Only our own bind sits on top of the folder inside homed's mount.
        let mut n = 0;
        while is_mounted(&p) && n < 4 {
            util::must("umount", &[&p])?;
            n += 1;
        }
    }
    Ok(())
}

/// The entries in the folder's root.
pub fn root_entries(home: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(home)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned())).collect())
        .unwrap_or_default();
    v.sort();
    v
}
