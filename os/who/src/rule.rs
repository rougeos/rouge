//! The rule of spec 32 section 1.1: a process's cgroup names its subject.
//!
//! A pure function of the cgroup path (the `0::` line of
//! `/proc/<pid>/cgroup`), so it is tested by table without a machine. A
//! process cannot leave its cgroup without the service manager's help, and
//! sandboxed apps cannot reach the service manager, so the place is
//! trustworthy enough; the Flatpak cross-check (`.flatpak-info`) is applied
//! on top of it by the caller (`crate::identify`).

/// Where a process sits, as its cgroup says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// The root cgroup (kernel threads) or `init.scope` (systemd itself).
    Kernel { init: bool },
    /// A system unit: `system.slice/...<unit>`.
    System { unit: String },
    /// A virtual machine or a container: `machine.slice/...<unit>`. Not the
    /// system: it may not ask (spec 32 section 1.2).
    Machine { unit: String },
    /// An app: `app[-<launcher>]-<id>-<random>.scope` or
    /// `app[-<launcher>]-<id>[@<random>].service` under a user's manager,
    /// outside `session.slice` (systemd.io, "Desktop Environments").
    App { uid: u32, id: String, launcher: Option<String>, unit: String },
    /// A part of a user's desktop: a unit in `session.slice`, the user's
    /// service manager itself, or another unit of the user's manager that is
    /// not an app (`slice` says which).
    Desktop { uid: u32, unit: String, slice: String },
    /// A login session's scope, `user-<uid>.slice/session-<n>.scope`.
    Session { uid: u32, unit: String },
    /// An environment (an agent's or a developer's): a slice of envd's
    /// directly under the user's slice (spec 05). The name is envd's to give.
    Environment { uid: u32, id: String },
    /// Nothing the rule knows.
    Unknown,
}

impl Place {
    /// The user whose slice the process is in, if any.
    pub fn uid(&self) -> Option<u32> {
        match self {
            Place::App { uid, .. } | Place::Desktop { uid, .. } | Place::Session { uid, .. } | Place::Environment { uid, .. } => Some(*uid),
            _ => None,
        }
    }
}

/// systemd's unit name escaping undone: `\xNN` becomes the byte.
pub fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && b.get(i + 1) == Some(&b'x') {
            if let Some(h) = s.get(i + 2..i + 4).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(h);
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn uid_in(seg: &str, prefix: &str, suffix: &str) -> Option<u32> {
    let n = seg.strip_prefix(prefix)?.strip_suffix(suffix)?;
    if n.is_empty() || !n.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    n.parse().ok()
}

/// The app in a unit's name: `(launcher, id)`, or None if the unit is not
/// shaped like an app's.
pub fn app_of_unit(unit: &str) -> Option<(Option<String>, String)> {
    let (stem, ext) = unit.rsplit_once('.')?;
    let body = stem.strip_prefix("app-")?;
    let body = match ext {
        // app[-<launcher>]-<id>-<random>.scope: the random part is required.
        "scope" => {
            let (b, random) = body.rsplit_once('-')?;
            if random.is_empty() {
                return None;
            }
            b
        }
        // app[-<launcher>]-<id>[@<random>].service
        "service" => body.split('@').next().unwrap_or(""),
        _ => return None,
    };
    if body.is_empty() {
        return None;
    }
    // Flatpak does not escape the app's id, which may hold '-'
    // (app-flatpak-<id>-<pid>.scope): everything after the launcher is the id.
    if let Some(id) = body.strip_prefix("flatpak-") {
        return valid_app_id(id).then(|| (Some("flatpak".to_string()), id.to_string()));
    }
    // Otherwise the id is escaped (systemd-escape), so a '-' separates the
    // launcher, which holds none, from the id.
    let (launcher, id) = match body.split_once('-') {
        Some((l, id)) if !l.is_empty() && !id.is_empty() => (Some(l.to_string()), id),
        Some(_) => return None,
        None => (None, body),
    };
    let id = unescape(id);
    valid_app_id(&id).then_some((launcher, id))
}

/// An application id as Flatpak and the desktop entry specification allow
/// it: dot-separated elements of `[A-Za-z0-9_-]`, at least two, none empty,
/// at most 255 bytes. Anything else is not used as a name in a path.
pub fn valid_app_id(id: &str) -> bool {
    id.len() <= 255
        && id.split('.').count() >= 2
        && id.split('.').all(|e| !e.is_empty() && e.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'))
}

/// The rule: a cgroup path (as `/proc/<pid>/cgroup` gives it after `0::`) to
/// a place.
pub fn place(cgroup: &str) -> Place {
    let segs: Vec<&str> = cgroup.trim().split('/').filter(|s| !s.is_empty()).collect();
    let Some(first) = segs.first() else { return Place::Kernel { init: false } };
    // The first unit (not a slice) at or after index i.
    let unit_from = |i: usize| segs.iter().skip(i).find(|s| !s.ends_with(".slice")).map(|s| s.to_string());
    match *first {
        "init.scope" => Place::Kernel { init: true },
        "system.slice" => match unit_from(1) {
            Some(unit) => Place::System { unit },
            None => Place::Unknown,
        },
        // Whatever is in machine.slice, its own unit or none, is a virtual
        // machine's or a container's.
        "machine.slice" => Place::Machine { unit: unit_from(1).unwrap_or_else(|| "machine.slice".into()) },
        "user.slice" => {
            let Some(uid) = segs.get(1).and_then(|s| uid_in(s, "user-", ".slice")) else { return Place::Unknown };
            let Some(third) = segs.get(2) else { return Place::Unknown };
            if uid_in(third, "user@", ".service") == Some(uid) {
                let Some(slice) = segs.get(3) else {
                    return Place::Unknown;
                };
                if *slice == "init.scope" {
                    return Place::Desktop { uid, unit: format!("user@{uid}.service"), slice: String::new() };
                }
                let Some(unit) = unit_from(3) else { return Place::Unknown };
                if *slice != "session.slice" {
                    if let Some((launcher, id)) = app_of_unit(&unit) {
                        return Place::App { uid, id, launcher, unit };
                    }
                }
                return Place::Desktop { uid, unit, slice: slice.to_string() };
            }
            if third.starts_with("session-") && third.ends_with(".scope") {
                return Place::Session { uid, unit: third.to_string() };
            }
            if let Some(name) = third.strip_suffix(".slice") {
                if !name.is_empty() {
                    return Place::Environment { uid, id: unescape(name) };
                }
            }
            Place::Unknown
        }
        _ => Place::Unknown,
    }
}

/// The cgroup path from the text of `/proc/<pid>/cgroup` (the unified
/// hierarchy's `0::` line).
pub fn cgroup_of(text: &str) -> Option<&str> {
    text.lines().find_map(|l| l.strip_prefix("0::"))
}

/// The app id in the text of a `.flatpak-info` file: `name=` in
/// `[Application]` (or `[Runtime]` for a runtime run on its own).
pub fn flatpak_info_name(text: &str) -> Option<String> {
    let mut section = "";
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') && l.ends_with(']') {
            section = &l[1..l.len() - 1];
            continue;
        }
        if section == "Application" || section == "Runtime" {
            if let Some(v) = l.strip_prefix("name=") {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(uid: u32, id: &str, launcher: Option<&str>, unit: &str) -> Place {
        Place::App { uid, id: id.into(), launcher: launcher.map(Into::into), unit: unit.into() }
    }

    #[test]
    fn the_table() {
        let u = "/user.slice/user-1000.slice/user@1000.service";
        let cases: Vec<(String, Place)> = vec![
            // A Flatpak app and its helpers.
            (format!("{u}/app.slice/app-flatpak-org.rouge.Test-1234.scope"), app(1000, "org.rouge.Test", Some("flatpak"), "app-flatpak-org.rouge.Test-1234.scope")),
            (format!("{u}/app.slice/app-flatpak-org.example.My-App-77.scope"), app(1000, "org.example.My-App", Some("flatpak"), "app-flatpak-org.example.My-App-77.scope")),
            // A process in a sub-cgroup of the scope is still the app.
            (format!("{u}/app.slice/app-flatpak-org.rouge.Test-1234.scope/sub"), app(1000, "org.rouge.Test", Some("flatpak"), "app-flatpak-org.rouge.Test-1234.scope")),
            // Host apps: scope and service, with and without a launcher; an escaped '-'.
            (format!("{u}/app.slice/app-rouge-org.rouge.Files-a1b2.scope"), app(1000, "org.rouge.Files", Some("rouge"), "app-rouge-org.rouge.Files-a1b2.scope")),
            (format!("{u}/app.slice/app-org.rouge.Files@x9.service"), app(1000, "org.rouge.Files", None, "app-org.rouge.Files@x9.service")),
            (format!("{u}/app.slice/app-gnome-org.example.A\\x2dB-5.scope"), app(1000, "org.example.A-B", Some("gnome"), "app-gnome-org.example.A\\x2dB-5.scope")),
            (format!("{u}/app.slice/app-org.rouge.Settings.service"), app(1000, "org.rouge.Settings", None, "app-org.rouge.Settings.service")),
            // session.slice: the desktop, even for a unit named like an app.
            (format!("{u}/session.slice/pipewire.service"), Place::Desktop { uid: 1000, unit: "pipewire.service".into(), slice: "session.slice".into() }),
            (format!("{u}/session.slice/app-org.rouge.Shell.service"), Place::Desktop { uid: 1000, unit: "app-org.rouge.Shell.service".into(), slice: "session.slice".into() }),
            // A user unit that is not an app: part of the desktop, not session.slice.
            (format!("{u}/app.slice/dbus-broker.service"), Place::Desktop { uid: 1000, unit: "dbus-broker.service".into(), slice: "app.slice".into() }),
            (format!("{u}/background.slice/tracker.service"), Place::Desktop { uid: 1000, unit: "tracker.service".into(), slice: "background.slice".into() }),
            (format!("{u}/init.scope"), Place::Desktop { uid: 1000, unit: "user@1000.service".into(), slice: String::new() }),
            // A login session.
            ("/user.slice/user-1000.slice/session-3.scope".into(), Place::Session { uid: 1000, unit: "session-3.scope".into() }),
            // An environment's slice under the user's slice.
            ("/user.slice/user-1000.slice/env-web.slice/podman-1.scope".into(), Place::Environment { uid: 1000, id: "env-web".into() }),
            // System units, nested slices included.
            ("/system.slice/cups.service".into(), Place::System { unit: "cups.service".into() }),
            ("/system.slice/system-getty.slice/getty@tty1.service".into(), Place::System { unit: "getty@tty1.service".into() }),
            ("/system.slice/rouge-accounts.service/payload".into(), Place::System { unit: "rouge-accounts.service".into() }),
            // A virtual machine or a container is not the system.
            ("/machine.slice/libpod-abc.scope/container".into(), Place::Machine { unit: "libpod-abc.scope".into() }),
            ("/machine.slice".into(), Place::Machine { unit: "machine.slice".into() }),
            // Another user's slice: the same rule; who may see it is the caller's check.
            ("/user.slice/user-1001.slice/user@1001.service/app.slice/app-flatpak-org.rouge.Test-9.scope".into(), app(1001, "org.rouge.Test", Some("flatpak"), "app-flatpak-org.rouge.Test-9.scope")),
            // init.scope and kernel threads.
            ("/init.scope".into(), Place::Kernel { init: true }),
            ("/".into(), Place::Kernel { init: false }),
            ("".into(), Place::Kernel { init: false }),
            // Unknown shapes.
            ("/somewhere/else".into(), Place::Unknown),
            ("/user.slice/user-abc.slice/x.scope".into(), Place::Unknown),
            ("/user.slice/user-1000.slice/user@1001.service/app.slice/x.service".into(), Place::Unknown),
            ("/user.slice/user-1000.slice/user@1000.service".into(), Place::Unknown),
            ("/system.slice".into(), Place::Unknown),
            // Not shaped like an app: no random part, an id that is no id.
            (format!("{u}/app.slice/app-flatpak-.scope"), Place::Desktop { uid: 1000, unit: "app-flatpak-.scope".into(), slice: "app.slice".into() }),
            (format!("{u}/app.slice/app-x-..-1.scope"), Place::Desktop { uid: 1000, unit: "app-x-..-1.scope".into(), slice: "app.slice".into() }),
            (format!("{u}/app.slice/run-u12.scope"), Place::Desktop { uid: 1000, unit: "run-u12.scope".into(), slice: "app.slice".into() }),
        ];
        for (cg, want) in cases {
            assert_eq!(place(&cg), want, "{cg}");
        }
    }

    #[test]
    fn cgroup_and_flatpak_info() {
        assert_eq!(cgroup_of("0::/system.slice/cups.service\n"), Some("/system.slice/cups.service"));
        assert_eq!(cgroup_of("1:name=systemd:/x\n"), None);
        let info = "[Application]\nname=org.rouge.Test\nruntime=runtime/x/y/1\n\n[Instance]\ninstance-id=123\n";
        assert_eq!(flatpak_info_name(info).as_deref(), Some("org.rouge.Test"));
        assert_eq!(flatpak_info_name("[Instance]\nname=nope\n"), None);
    }

    #[test]
    fn unescaping() {
        assert_eq!(unescape("a\\x2db"), "a-b");
        assert_eq!(unescape("a\\x2"), "a\\x2");
        assert_eq!(unescape("plain"), "plain");
        assert!(valid_app_id("org.rouge.Test"));
        assert!(!valid_app_id("../etc"));
        assert!(!valid_app_id("org..x"));
        assert!(!valid_app_id("single"));
        assert!(!valid_app_id("org.x/y"));
    }
}
