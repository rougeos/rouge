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
//!   A user's installation is reached from `/home/<user>/config` (a mount
//!   the account service makes): the way to that folder is looked up one
//!   name at a time on the host's local file systems only
//!   (`sys::lookup_local`), and from it nothing crosses onto any other file
//!   system (RESOLVE_NO_XDEV), so nothing a user mounts there or on it can
//!   make the service wait; the file read must be owned by that user.
//! - Units we ship: a small table in the image (`/usr/share/rouge/who/names`,
//!   from os/who/names), else the unit's `Description=` from its unit file
//!   (system units only; no program is started), else the unit's name.
//!   Descriptions from the image's and /etc's unit files are kept for the
//!   life of the service.
//!
//! Every name is cleaned of control characters before it is sent.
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
                "Name" if name.is_none() && !v.is_empty() => name = Some(clean(v)),
                "Icon" if icon.is_none() && !v.is_empty() => icon = Some(clean(v)),
                _ => {}
            }
        }
    }
    (name, icon)
}

/// At most 200 characters, with no control character.
pub fn clean(v: &str) -> String {
    v.chars().filter(|c| !c.is_control()).take(200).collect()
}

/// Names looked up during one call (no answer is kept between calls).
pub struct Names {
    root: Option<OwnedFd>,
    deadline: sys::Deadline,
    /// The host's mounts, read when first needed.
    host: Option<HashMap<u64, sys::MountLine>>,
    table: HashMap<String, String>,
    apps: HashMap<(Option<u32>, String), (Option<String>, Option<String>)>,
    descriptions: HashMap<String, Option<String>>,
}

impl Names {
    /// Names for one call, within its deadline.
    pub fn new(deadline: &sys::Deadline) -> Names {
        let table = std::fs::read_to_string(TABLE).map(|t| parse_table(&t)).unwrap_or_default();
        Names { root: sys::host_root().ok(), deadline: deadline.clone(), host: None, table, apps: HashMap::new(), descriptions: HashMap::new() }
    }

    #[cfg(test)]
    pub fn with_table(text: &str) -> Names {
        Names { root: None, deadline: sys::Deadline::after(std::time::Duration::from_secs(60)), host: None, table: parse_table(text), apps: HashMap::new(), descriptions: HashMap::new() }
    }

    /// `rel` beneath `base` (beneath the host's root, no link on the way to
    /// `base`); `user`: `base` reached on local file systems only, and `rel`
    /// within `base`'s file system only, owned by that user.
    fn read_beneath(&mut self, base: &str, rel: &str, user: Option<u32>) -> Option<String> {
        let root = self.root.as_ref()?;
        let dir = if user.is_some() {
            if self.host.is_none() {
                self.host = Some(sys::host_mounts(&self.deadline).ok()?);
            }
            let host = self.host.as_ref()?;
            let d = sys::lookup_local(root, base.as_bytes(), host, &self.deadline).ok()??;
            // The folder itself is looked into: it must be local too.
            let s = sys::fstat(d.as_raw_fd()).ok()?;
            if !host.get(&s.mnt_id).is_some_and(|m| sys::local_fs(&m.fstype)) {
                return None;
            }
            d
        } else {
            sys::openat2(root.as_raw_fd(), base, libc::O_PATH | libc::O_DIRECTORY, sys::BENEATH_STRICT).ok()?
        };
        let xdev = if user.is_some() { sys::RESOLVE_NO_XDEV } else { 0 };
        sys::read_checked(dir.as_raw_fd(), rel, sys::RESOLVE_BENEATH | sys::RESOLVE_NO_MAGICLINKS | xdev, DESKTOP_MAX, user).ok()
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
            let mut places: Vec<(String, String, Option<u32>)> = Vec::new();
            if let (Some(u), Some(user)) = (uid, uid.and_then(user_name)) {
                places.push((format!("home/{user}/config"), format!("flatpak/exports/share/applications/{file}"), Some(u)));
            }
            places.push(("var/lib/flatpak".into(), format!("exports/share/applications/{file}"), None));
            places.push(("usr/share/applications".into(), file.clone(), None));
            for (base, rel, user) in places {
                if let Some(t) = self.read_beneath(&base, &rel, user) {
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
        let d = self.root.as_ref().and_then(|r| description(r, unit));
        self.descriptions.insert(unit.to_string(), d.clone());
        d
    }
}

/// Where systemd looks for a system unit's file, first first (systemd.unit(5)).
const UNIT_DIRS: [&str; 8] = [
    "etc/systemd/system.control",
    "run/systemd/system.control",
    "run/systemd/transient",
    "etc/systemd/system",
    "run/systemd/system",
    "run/systemd/generator",
    "usr/lib/systemd/system",
    "run/systemd/generator.late",
];

/// Descriptions read from the image's and /etc's unit files, for the life
/// of the service (those under /run change and are read each time).
static KEPT: std::sync::Mutex<Option<HashMap<String, Option<String>>>> = std::sync::Mutex::new(None);

/// `Description=` in a unit file's `[Unit]` group.
pub fn parse_description(text: &str) -> Option<String> {
    let mut in_unit = false;
    let mut out = None;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_unit = l == "[Unit]";
            continue;
        }
        if in_unit {
            if let Some(v) = l.strip_prefix("Description=") {
                out = Some(clean(v.trim()));
            }
        }
    }
    out.filter(|d| !d.is_empty())
}

/// A system unit's Description=, from its unit file (or its template's),
/// as systemd would find it; drop-ins are not read.
fn description(root: &OwnedFd, unit: &str) -> Option<String> {
    if unit.is_empty() || unit.starts_with('-') || unit.starts_with('.') || unit.contains('/') || !unit.bytes().all(|c| c.is_ascii_graphic()) {
        return None;
    }
    if let Some(d) = KEPT.lock().ok().and_then(|k| k.as_ref().and_then(|m| m.get(unit).cloned())) {
        return d;
    }
    let mut names = vec![unit.to_string()];
    if let Some((pre, rest)) = unit.split_once('@') {
        if let Some((_, ext)) = rest.rsplit_once('.') {
            names.push(format!("{pre}@.{ext}"));
        }
    }
    for dir in UNIT_DIRS {
        for n in &names {
            let rel = format!("{dir}/{n}");
            // Unit files in /etc are often links into /usr: followed, but
            // never out of the host's root.
            let t = match sys::read_checked(root.as_raw_fd(), &rel, sys::RESOLVE_BENEATH | sys::RESOLVE_NO_MAGICLINKS, 64 << 10, None) {
                Ok(t) => t,
                Err(e) if e.raw_os_error() == Some(libc::ENOENT) => continue,
                Err(_) => return None,
            };
            let d = parse_description(&t).filter(|d| d != unit);
            if !dir.starts_with("run/") {
                if let Ok(mut k) = KEPT.lock() {
                    let m = k.get_or_insert_with(HashMap::new);
                    if m.len() < 4096 {
                        m.insert(unit.to_string(), d.clone());
                    }
                }
            }
            return d;
        }
    }
    None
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
    fn unit_file_description() {
        assert_eq!(parse_description("[Unit]\nDescription=Network Name Resolution\n[Service]\nDescription=no\n").as_deref(), Some("Network Name Resolution"));
        assert_eq!(parse_description("[Service]\nDescription=x\n"), None);
        assert_eq!(clean("a\u{1b}[31mb\u{7f}"), "a[31mb");
    }

    #[test]
    fn desktop_entry() {
        let d = "[Desktop Entry]\nName[fr]=Test\nName=Who Test\nIcon=org.rouge.Test\n[Desktop Action x]\nName=Not this\n";
        assert_eq!(parse_desktop(d), (Some("Who Test".into()), Some("org.rouge.Test".into())));
        assert_eq!(parse_desktop("[Other]\nName=x\n"), (None, None));
    }
}
