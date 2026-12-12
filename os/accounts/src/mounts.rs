//! The read-only root of a signed-in user's folder (spec 04 section 1.1).
//!
//! homed mounts the folder at /home/<user>. To lock it, each of the three
//! folders (apps, config, user) is bound onto itself, then the folder's own
//! mount is made read-only: nothing, the user's programs or root, can then
//! add, rename or remove an entry in the root through it, and the three
//! folders stay writable. homed must be able to write the root during every
//! change to the user record, and the binds must be gone before it signs the
//! user out (proof, step 1), so the service lifts the lock around those.

use crate::util;
use std::path::Path;

pub const FOLDERS: [&str; 3] = ["apps", "config", "user"];

struct Mount {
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
            Some(Mount { point: unescape(f[4]), opts: f[5].to_string() })
        })
        .collect()
}

/// The topmost mount at exactly `path`, if any: its per-mount options.
fn top(path: &str) -> Option<String> {
    mounts().into_iter().rfind(|m| m.point == path).map(|m| m.opts)
}

/// Every mount point whose source is `dev` (for example a folder's
/// encrypted device), last mounted first.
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
    util::must("mount", &["-o", "remount,bind,ro", home])?;
    if !locked(home) {
        return Err(format!("{home}: the root is still writable after locking"));
    }
    Ok(())
}

/// Make the root writable again, keeping the folders' binds: for homed's
/// record writes while the user is signed in.
pub fn open_root(home: &str) -> Result<(), String> {
    if let Some(o) = top(home) {
        if ro(&o) {
            util::must("mount", &["-o", "remount,bind,rw", home])?;
        }
    }
    Ok(())
}

/// Remove the lock entirely, for sign-out: root writable, binds gone.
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
