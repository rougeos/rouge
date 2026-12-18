//! Names and icons for subjects.
//!
//! - Apps: the `Name=` and `Icon=` of the app's desktop file, exported by
//!   Flatpak into the user's installation (`~/config/flatpak`, spec 03
//!   section 4.1), then the system installation, then the image's own
//!   applications. Every file is opened beneath its installation's folder
//!   (openat2 RESOLVE_BENEATH, no magic links): Flatpak's exports are
//!   relative symbolic links inside the installation, which are followed;
//!   nothing can lead the service out of it. Only a regular file of at most
//!   64 KiB is read.
//! - Units we ship: a small table in the image (`/usr/share/rouge/who/names`,
//!   from os/who/names), else the unit's `Description=` (system units only),
//!   else the unit's name.
//!
//! Names are English; see `crate::subject` for where a message id would go.

use crate::sys;
use std::collections::HashMap;
use std::os::fd::{AsRawFd, OwnedFd};

pub const TABLE: &str = "/usr/share/rouge/who/names";
const DESKTOP_MAX: u64 = 64 << 10;

/// The table: unit (or a unit's prefix ending in '@' for templates) to name.
pub fn parse_table(text: &str) -> HashMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t').map(|(u, n)| (u.trim().to_string(), n.trim().to_string())))
        .collect()
}

/// The name in the table for `unit`: the unit itself, or its template
/// (`getty@tty1.service` finds `getty@.service`).
pub fn table_name(table: &HashMap<String, String>, unit: &str) -> Option<String> {
    if let Some(n) = table.get(unit) {
        return Some(n.clone());
    }
    let (pre, rest) = unit.split_once('@')?;
    let ext = rest.rsplit_once('.').map(|(_, e)| e)?;
    table.get(&format!("{pre}@.{ext}")).cloned()
}

/// `Name=` and `Icon=` of a desktop file's `[Desktop Entry]` group (the
/// untranslated keys).
pub fn parse_desktop(text: &str) -> (Option<String>, Option<String>) {
    let (mut name, mut icon) = (None, None);
    let mut in_entry = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_entry = l == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            let v = v.trim();
            match k.trim() {
                "Name" if name.is_none() && !v.is_empty() => name = Some(v.chars().take(200).collect()),
                "Icon" if icon.is_none() && !v.is_empty() => icon = Some(v.chars().take(200).collect()),
                _ => {}
            }
        }
    }
    (name, icon)
}

/// Names looked up during one call (no answer is kept between calls).
pub struct Names {
    root: Option<OwnedFd>,
    table: HashMap<String, String>,
    apps: HashMap<(Option<u32>, String), (Option<String>, Option<String>)>,
    descriptions: HashMap<String, Option<String>>,
}

impl Names {
    pub fn new() -> Names {
        let table = std::fs::read_to_string(TABLE).map(|t| parse_table(&t)).unwrap_or_default();
        Names { root: sys::host_root().ok(), table, apps: HashMap::new(), descriptions: HashMap::new() }
    }

    #[cfg(test)]
    pub fn with_table(text: &str) -> Names {
        Names { root: None, table: parse_table(text), apps: HashMap::new(), descriptions: HashMap::new() }
    }

    fn read_beneath(&self, base: &str, rel: &str) -> Option<String> {
        let root = self.root.as_ref()?;
        // The installation's folder: no link anywhere on the way to it.
        let dir = sys::openat2(root.as_raw_fd(), base, libc::O_PATH | libc::O_DIRECTORY, sys::RESOLVE_BENEATH | sys::RESOLVE_NO_SYMLINKS | sys::RESOLVE_NO_MAGICLINKS).ok()?;
        let f = sys::openat2(dir.as_raw_fd(), rel, libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOCTTY, sys::RESOLVE_BENEATH | sys::RESOLVE_NO_MAGICLINKS).ok()?;
        sys::read_regular(&f, DESKTOP_MAX).ok()
    }

    /// An app's name and icon. `uid` is the user whose installation is read
    /// first (None: the system's only).
    pub fn app(&mut self, uid: Option<u32>, id: &str) -> (Option<String>, Option<String>) {
        let key = (uid, id.to_string());
        if let Some(v) = self.apps.get(&key) {
            return v.clone();
        }
        let mut out = (None, None);
        if crate::rule::valid_app_id(id) {
            let file = format!("{id}.desktop");
            let mut places: Vec<(String, String)> = Vec::new();
            if let Some(user) = uid.and_then(user_name) {
                places.push((format!("home/{user}/config/flatpak"), format!("exports/share/applications/{file}")));
            }
            places.push(("var/lib/flatpak".into(), format!("exports/share/applications/{file}")));
            places.push(("usr/share/applications".into(), file.clone()));
            for (base, rel) in places {
                if let Some(t) = self.read_beneath(&base, &rel) {
                    out = parse_desktop(&t);
                    if out.0.is_some() {
                        break;
                    }
                }
            }
        }
        self.apps.insert(key, out.clone());
        out
    }

    /// A unit's name: the table, then (for a system unit) its Description=.
    pub fn unit(&mut self, unit: &str, system: bool) -> Option<String> {
        if let Some(n) = table_name(&self.table, unit) {
            return Some(n);
        }
        if !system {
            return None;
        }
        if let Some(d) = self.descriptions.get(unit) {
            return d.clone();
        }
        let d = description(unit);
        self.descriptions.insert(unit.to_string(), d.clone());
        d
    }
}

impl Default for Names {
    fn default() -> Self {
        Names::new()
    }
}

/// A system unit's Description=, from systemd.
fn description(unit: &str) -> Option<String> {
    if unit.is_empty() || unit.starts_with('-') || !unit.bytes().all(|c| c.is_ascii_graphic()) {
        return None;
    }
    let out = std::process::Command::new("systemctl")
        .args(["show", "--property=Description", "--value", "--", unit])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let d = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !d.is_empty() && d != unit).then(|| d.chars().take(200).collect())
}

/// A user's name, through the system's user database (getpwuid_r).
pub fn user_name(uid: u32) -> Option<String> {
    let mut buf = vec![0u8; 4096];
    // SAFETY: zeroed passwd is valid; getpwuid_r fills it, pointing into buf.
    let mut pw: libc::passwd = unsafe { std::mem::zeroed() };
    let mut res: *mut libc::passwd = std::ptr::null_mut();
    let r = unsafe { libc::getpwuid_r(uid, &mut pw, buf.as_mut_ptr().cast(), buf.len(), &mut res) };
    if r != 0 || res.is_null() || pw.pw_name.is_null() {
        return None;
    }
    // SAFETY: pw_name points into buf, NUL-terminated.
    let n = unsafe { std::ffi::CStr::from_ptr(pw.pw_name) }.to_string_lossy().into_owned();
    // Used as a path component: a plain name only.
    (!n.is_empty() && n != "." && n != ".." && !n.contains('/')).then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_and_templates() {
        let t = parse_table("# c\ncups.service\tPrinting\ngetty@.service\tThe login prompt\n\nbad line\n");
        assert_eq!(table_name(&t, "cups.service").as_deref(), Some("Printing"));
        assert_eq!(table_name(&t, "getty@tty1.service").as_deref(), Some("The login prompt"));
        assert_eq!(table_name(&t, "x.service"), None);
        let mut n = Names::with_table("pipewire.service\tThe sound service\n");
        assert_eq!(n.unit("pipewire.service", false).as_deref(), Some("The sound service"));
        assert_eq!(n.unit("other.service", false), None);
    }

    #[test]
    fn desktop_entry() {
        let d = "[Desktop Entry]\nName[fr]=Test\nName=Who Test\nIcon=org.rouge.Test\n[Desktop Action x]\nName=Not this\n";
        assert_eq!(parse_desktop(d), (Some("Who Test".into()), Some("org.rouge.Test".into())));
        assert_eq!(parse_desktop("[Other]\nName=x\n"), (None, None));
    }
}
