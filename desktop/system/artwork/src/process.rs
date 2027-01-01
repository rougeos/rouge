//! The process behind a connection of the session bus, and the app it is, where that is certain.
//!
//! What an app says of itself names nobody: any program can take a player's name, or say any words
//! (D408). A sandboxed app does not speak on the bus itself, a proxy process does
//! (os/docs/service.md), so nothing seen in that process says that it is not sandboxed. What names
//! the app is the control group the process is in: a scope made for one running instance of a
//! sandboxed app, or the unit the image ships for one of its own apps. A sandboxed app can leave
//! neither, nor enter another. A program outside every sandbox could enter one, as it could do
//! anything else in the person's name. Every doubt here is "not known", and a process not known is
//! given less, never more.
use std::collections::HashMap;
use std::io::Read;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::path::{Path, PathBuf};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use zbus::Connection;
use zbus::zvariant::{OwnedValue, Value};

use crate::folder;

/// The longest of the small files read here: a group's name, an instance's facts.
const MAX_FACTS: u64 = 64 * 1024;

pub struct Process {
    user: Option<u32>,
    /// As the bus gives it: never another one, even once its number is another's.
    process: Option<OwnedFd>,
}

impl Process {
    /// The process that holds the connection `unique`, asked of the bus itself.
    pub async fn behind(conn: &Connection, unique: &str) -> zbus::Result<Process> {
        let bus = "org.freedesktop.DBus";
        let reply = conn.call_method(Some(bus), "/org/freedesktop/DBus", Some(bus), "GetConnectionCredentials", &(unique,)).await?;
        let credentials: HashMap<String, OwnedValue> = reply.body().deserialize()?;
        let user = credentials.get("UnixUserID").and_then(|v| match &**v {
            Value::U32(user) => Some(*user),
            _ => None,
        });
        let process = credentials.get("ProcessFD").and_then(|v| match &**v {
            Value::Fd(fd) => fd.as_fd().try_clone_to_owned().ok(),
            _ => None,
        });
        Ok(Process { user, process })
    }

    /// The id of the app this process is, if that is certain: a sandboxed app, or an app of the
    /// image that runs in the unit shipped for it in the folder `units`.
    pub fn app(&self, group_of: fn(i32) -> Option<String>, units: &Path) -> Option<String> {
        self.sandboxed_app(group_of).or_else(|| self.app_of_a_unit(group_of, units))
    }

    /// The id of the sandboxed app this process is, if that is certain (`sandbox`).
    pub fn sandboxed_app(&self, group_of: fn(i32) -> Option<String>) -> Option<String> {
        self.sandbox(group_of).map(|(app, _)| app)
    }

    /// The sandboxed app this process is, by its id and its running instance, if that is certain: it
    /// is in the scope of that instance, whose own facts, out of the app's reach, say the same.
    pub fn sandbox(&self, group_of: fn(i32) -> Option<String>) -> Option<(String, String)> {
        self.sandbox_and_facts(group_of).map(|(app, instance, _)| (app, instance))
    }

    /// Whether its control group is one of a sandbox's instance, whether or not that is confirmed: one that is
    /// and is not known by `sandbox` is nobody's, and never a program in no sandbox.
    pub fn is_in_a_sandboxs_group(&self, group_of: fn(i32) -> Option<String>) -> bool {
        self.known_by(group_of, |group| Some(names_a_sandbox(group))).unwrap_or(false)
    }

    /// `sandbox`, with the instance's facts as they were read to know it: they are read once.
    fn sandbox_and_facts(&self, group_of: fn(i32) -> Option<String>) -> Option<(String, String, String)> {
        self.known_by(group_of, |group| {
            let (app, instance) = scope(group)?;
            let facts = folder::instance(&instance)?;
            let info = small(facts.info)?;
            let is_same_app = name_in(&info).is_some_and(|name| name == app);
            let other: i32 = small(facts.pid)?.trim().parse().ok()?;
            (is_same_app && group_of(other).as_deref() == Some(group)).then_some((app, instance, info))
        })
    }

    /// Whether this is certainly a sandboxed app whose running instance has the network.
    pub fn has_network(&self, group_of: fn(i32) -> Option<String>) -> bool {
        self.sandbox_and_facts(group_of).is_some_and(|(_, _, info)| has_network(&info))
    }

    /// The process's number, if it is the account's and still there.
    pub fn number(&self) -> Option<i32> {
        self.known(Some)
    }

    fn app_of_a_unit(&self, group_of: fn(i32) -> Option<String>, units: &Path) -> Option<String> {
        self.known_by(group_of, |group| {
            let (app, unit) = unit(group, rustix::process::getuid().as_raw())?;
            units.join(unit).is_file().then_some(app)
        })
    }

    /// What `known` reads from the process's control group, by the rules of `known`.
    fn known_by<T>(&self, group_of: fn(i32) -> Option<String>, known: impl FnOnce(&str) -> Option<T>) -> Option<T> {
        self.known(|pid| known(&group_of(pid)?))
    }

    /// What `known` reads of the process by its number, if the process is the account's and is still
    /// there once that is read.
    fn known<T>(&self, known: impl FnOnce(i32) -> Option<T>) -> Option<T> {
        let process = self.process.as_ref()?;
        if self.user != Some(rustix::process::getuid().as_raw()) {
            return None;
        }
        let pid = pid_of(process)?;
        let told = known(pid)?;
        // Asked last: all that was read of that number was then of this process.
        (is_running(process) && pid_of(process) == Some(pid)).then_some(told)
    }
}

/// A process's control group: the one line of the one hierarchy (`0::/user.slice/…`).
pub fn group_of(pid: i32) -> Option<String> {
    let text = small(std::fs::File::open(format!("/proc/{pid}/cgroup")).ok()?)?;
    let mut lines = text.lines();
    let group = lines.next()?.strip_prefix("0::")?.to_string();
    lines.next().is_none().then_some(group)
}

/// The number of the process a process descriptor holds; `None` once it has been collected.
fn pid_of(process: &OwnedFd) -> Option<i32> {
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", process.as_raw_fd())).ok()?;
    info.lines().find_map(|l| l.strip_prefix("Pid:"))?.trim().parse().ok().filter(|pid| *pid > 0)
}

/// Whether it has not ended. Its descriptor is ready to read once it has, collected or not; a
/// signal would still be taken by one that has ended and is not collected.
fn is_running(process: &OwnedFd) -> bool {
    let mut fds = [PollFd::new(process, PollFlags::IN)];
    poll(&mut fds, Some(&Timespec { tv_sec: 0, tv_nsec: 0 })) == Ok(0)
}

/// The folder of the files (`/app` inside) of the build that a running instance of the sandboxed app `app` runs, as the
/// facts of that instance have it, which are out of the app's reach.
pub fn app_files(app: &str, instance: &str) -> Option<PathBuf> {
    let info = small(folder::instance(instance)?.info)?;
    (name_in(&info)? == app).then(|| said(&info, "[Instance]", "app-path").map(PathBuf::from))?
}

fn names_a_sandbox(group: &str) -> bool {
    group.split('/').any(|name| name.starts_with("app-flatpak-"))
}

/// `…/app-flatpak-<app id>-<instance>.scope`, the last of the group's names: the app and the number
/// of its running instance. A dash of the id is escaped in it (`\x2d`), as a unit's name has it.
fn scope(group: &str) -> Option<(String, String)> {
    let name = group.rsplit('/').next()?.strip_prefix("app-flatpak-")?.strip_suffix(".scope")?;
    let (app, instance) = name.rsplit_once('-')?;
    let app = unescaped(app)?;
    let is_instance = !instance.is_empty() && instance.len() <= 20 && instance.bytes().all(|b| b.is_ascii_digit());
    (is_instance && is_app_id(&app)).then(|| (app, instance.to_string()))
}

/// `/user.slice/user-N.slice/user@N.service/app.slice/app-<app id>.service`, exactly: the app, and
/// its unit's name. The image's units are named so (kit_core::launch::unit_name), every dash of the
/// id escaped: one that is not separates something else from the id.
fn unit(group: &str, user: u32) -> Option<(String, &str)> {
    let unit = group.strip_prefix(&format!("/user.slice/user-{user}.slice/user@{user}.service/app.slice/"))?;
    let name = unit.strip_prefix("app-")?.strip_suffix(".service")?;
    let app = unescaped(name).filter(|app| !name.contains('-') && is_app_id(app))?;
    Some((app, unit))
}

fn unescaped(name: &str) -> Option<String> {
    let mut parts = name.split("\\x");
    let mut out = parts.next()?.to_string();
    for part in parts {
        let code = u8::from_str_radix(part.get(..2)?, 16).ok().filter(u8::is_ascii_graphic)?;
        out.push(code as char);
        out.push_str(&part[2..]);
    }
    (!out.contains('\\')).then_some(out)
}

/// An app's id, as one name of a path: two parts or more of letters, digits, `_` and `-`.
pub fn is_app_id(id: &str) -> bool {
    let is_part = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    id.len() <= 255 && id.contains('.') && id.split('.').all(is_part)
}

/// Whether an instance's facts say that it shares the network.
fn has_network(info: &str) -> bool {
    said(info, "[Context]", "shared").is_some_and(|shared| shared.split(';').any(|what| what == "network"))
}

/// `name` in the `[Application]` part of an instance's facts.
fn name_in(info: &str) -> Option<&str> {
    said(info, "[Application]", "name")
}

/// What `key` is in the part `group` of an instance's facts.
fn said<'i>(info: &'i str, group: &str, key: &str) -> Option<&'i str> {
    let mut is_there = false;
    for line in info.lines() {
        if line.starts_with('[') {
            is_there = line == group;
        } else if is_there && let Some(value) = line.strip_prefix(key).and_then(|rest| rest.strip_prefix('=')) {
            return Some(value);
        }
    }
    None
}

/// The whole of a small file as text; `None` past the limit.
fn small(file: impl Read) -> Option<String> {
    let mut text = String::new();
    file.take(MAX_FACTS + 1).read_to_string(&mut text).ok()?;
    (text.len() as u64 <= MAX_FACTS).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(group: &str, app: &str, instance: &str) {
        assert_eq!(scope(group), Some((app.to_string(), instance.to_string())), "{group}");
    }

    #[test]
    fn the_app_and_its_instance_in_a_scope() {
        let slice = "/user.slice/user-1000.slice/user@1000.service/app.slice";
        is(&format!("{slice}/app-flatpak-org.mozilla.firefox-1234567.scope"), "org.mozilla.firefox", "1234567");
        is(&format!("{slice}/app-flatpak-org.a.b\\x2dc-7.scope"), "org.a.b-c", "7");
        is(&format!("{slice}/app-flatpak-org.a.b-c-7.scope"), "org.a.b-c", "7");
    }

    #[test]
    fn a_group_that_names_no_instance_is_nobody() {
        for no in [
            "", "/", "/user.slice/user-1000.slice/session-2.scope", "/app.slice/app-org.a.b@1.service", "/app-flatpak-org.a.b-7.scope/inner",
            "/app-flatpak-org.a.b.scope", "/app-flatpak-org.a.b-.scope", "/app-flatpak-org.a.b-x7.scope", "/app-flatpak--7.scope", "/app-flatpak-a-7.scope",
            "/app-flatpak-..-7.scope", "/app-flatpak-org..b-7.scope", "/app-flatpak-org.a\\x2f..\\x2fb-7.scope", "/app-flatpak-org.a\\x2-7.scope",
            "/app-flatpak-org.a\\b-7.scope", "/app-flatpak-org.a.b-123456789012345678901.scope", "/flatpak-org.a.b-7.scope", "/app-flatpak-org.a.b-7.service",
        ] {
            assert_eq!(scope(no), None, "{no}");
        }
    }

    #[test]
    fn a_group_of_a_sandbox_confirmed_or_not() {
        for yes in ["/app.slice/app-flatpak-org.a.b-7.scope", "/app-flatpak-org.a.b-7.scope/inner", "/app-flatpak-org.a.b.scope"] {
            assert!(names_a_sandbox(yes), "{yes}");
        }
        for no in ["", "/user.slice/user-1000.slice/session-2.scope", "/app.slice/app-org.a.b.service", "/flatpak-org.a.b-7.scope"] {
            assert!(!names_a_sandbox(no), "{no}");
        }
    }

    #[test]
    fn the_app_of_a_unit() {
        let slice = "/user.slice/user-1000.slice/user@1000.service/app.slice";
        for (name, app) in [("com.rougeos.Files", "com.rougeos.Files"), ("org.a.b\\x2dc", "org.a.b-c")] {
            let unit_name = format!("app-{name}.service");
            assert_eq!(unit(&format!("{slice}/{unit_name}"), 1000), Some((app.to_string(), &*unit_name)));
        }
        for no in [
            "/", "/user.slice/user-1000.slice/session-2.scope", "/app.slice/app-org.a.b.service", "app-org.a.b.service",
            "/user.slice/user-1001.slice/user@1001.service/app.slice/app-org.a.b.service",
            "/user.slice/user-1000.slice/user@1000.service/session.slice/app-org.a.b.service",
        ] {
            assert_eq!(unit(no, 1000), None, "{no}");
        }
        for no in [
            "", "app-org.a.b.service/inner", "x.slice/app-org.a.b.service", "app-org.a.b.scope", "app-org.a.b@1.service", "app-gnome-org.a.b.service", "app-org.a.b-c.service",
            "app-a.service", "app-.service", "app-..service", "app-org.a\\x2f..\\x2fb.service", "app-flatpak-org.a.b-7.scope", "org.a.b.service",
        ] {
            assert_eq!(unit(&format!("{slice}/{no}"), 1000), None, "{no}");
        }
    }

    #[test]
    fn the_name_of_an_instance() {
        assert_eq!(name_in("[Application]\nname=org.a.b\nruntime=x\n\n[Context]\nshared=network;\n"), Some("org.a.b"));
        assert_eq!(name_in("[Instance]\nname=org.a.b\n"), None);
        assert_eq!(name_in("name=org.a.b\n[Application]\n[Context]\nname=org.c.d\n"), None);
        assert_eq!(name_in(""), None);
    }

    #[test]
    fn the_network_only_as_the_facts_say() {
        assert!(has_network("[Application]\nname=a.b\n\n[Context]\nshared=network;ipc;\n"));
        for no in ["", "[Context]\nshared=ipc;\n", "[Context]\nshared=!network;\n", "[Context]\nshared=networkx;\n", "[Instance]\nshared=network;\n", "shared=network;\n"] {
            assert!(!has_network(no), "{no:?}");
        }
    }

    #[test]
    fn a_process_ended_and_not_collected_is_not_running() {
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        let pid = rustix::process::Pid::from_child(&child);
        let process = rustix::process::pidfd_open(pid, rustix::process::PidfdFlags::empty()).unwrap();
        assert_eq!(pid_of(&process), Some(child.id() as i32));
        assert!(is_running(&process));
        child.kill().unwrap();
        let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while is_running(&process) && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!is_running(&process), "ended, not collected");
        assert_eq!(pid_of(&process), Some(child.id() as i32), "not collected");
        child.wait().unwrap();
        assert!(!is_running(&process));
        assert_eq!(pid_of(&process), None, "collected");
    }

    #[test]
    fn a_small_file_only() {
        assert_eq!(small(&b"a"[..]).as_deref(), Some("a"));
        assert_eq!(small(std::io::repeat(b'a')), None);
        assert_eq!(small(&b"\xff"[..]), None);
    }
}
