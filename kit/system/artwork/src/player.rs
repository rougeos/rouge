//! The player on the session bus: what it says is playing, and whether it is positively known to be
//! a sandboxed app.
//!
//! A sandboxed app does not speak on the bus itself, a proxy process does (os/docs/service.md), so
//! nothing seen in that process says that it is not sandboxed. What names the app is the control
//! group the proxy is in, a scope made for one running instance of the app, which the app cannot
//! leave. Every doubt here is "not known", and a player not known is given less, never more.
use std::collections::HashMap;
use std::io::Read;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use zbus::Connection;
use zbus::zvariant::{OwnedValue, Value};

use crate::folder;
use crate::song::Metadata;

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER_INTERFACE: &str = "org.mpris.MediaPlayer2.Player";
/// The longest of the small files read here: a group's name, an instance's facts.
const MAX_FACTS: u64 = 64 * 1024;

pub struct Player {
    pub metadata: Metadata,
    user: Option<u32>,
    /// The process that holds the connection, as the bus gives it: never another one, even once its
    /// number is another's.
    process: Option<OwnedFd>,
}

/// The player that has `unique` on the session bus, and what it says is playing now.
pub fn read(unique: &str) -> Option<Player> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
    runtime.block_on(async {
        let conn = Connection::session().await.ok()?;
        let bus = "org.freedesktop.DBus";
        let reply = conn.call_method(Some(bus), "/org/freedesktop/DBus", Some(bus), "GetConnectionCredentials", &(unique,)).await.ok()?;
        let credentials: HashMap<String, OwnedValue> = reply.body().deserialize().ok()?;
        let user = credentials.get("UnixUserID").and_then(|v| match &**v {
            Value::U32(user) => Some(*user),
            _ => None,
        });
        let process = credentials.get("ProcessFD").and_then(|v| match &**v {
            Value::Fd(fd) => fd.as_fd().try_clone_to_owned().ok(),
            _ => None,
        });
        let reply = conn
            .call_method(Some(unique), PATH, Some("org.freedesktop.DBus.Properties"), "Get", &(PLAYER_INTERFACE, "Metadata"))
            .await
            .ok()?;
        let metadata: OwnedValue = reply.body().deserialize().ok()?;
        Some(Player { metadata: Metadata::try_from(metadata).ok()?, user, process })
    })
}

impl Player {
    /// The id of the sandboxed app this player is, if that is certain: its process is in the scope
    /// of a running instance of the app, whose own facts, out of the app's reach, say the same.
    pub fn sandboxed_app(&self, group_of: fn(i32) -> Option<String>) -> Option<String> {
        let process = self.process.as_ref()?;
        if self.user != Some(rustix::process::getuid().as_raw()) {
            return None;
        }
        let pid = pid_of(process)?;
        let group = group_of(pid)?;
        let (app, instance) = scope(&group)?;
        let facts = folder::instance(&instance)?;
        let is_same_app = name_in(&small(facts.info)?).is_some_and(|name| name == app);
        let other: i32 = small(facts.pid)?.trim().parse().ok()?;
        let is_same_scope = group_of(other).is_some_and(|g| g == group);
        // Asked last: all that was read of that number was then of the player's own process.
        (is_same_app && is_same_scope && is_running(process) && pid_of(process) == Some(pid)).then_some(app)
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

/// `…/app-flatpak-<app id>-<instance>.scope`, the last of the group's names: the app and the number
/// of its running instance. A dash of the id is escaped in it (`\x2d`), as a unit's name has it.
fn scope(group: &str) -> Option<(String, String)> {
    let name = group.rsplit('/').next()?.strip_prefix("app-flatpak-")?.strip_suffix(".scope")?;
    let (app, instance) = name.rsplit_once('-')?;
    let app = unescaped(app)?;
    let is_instance = !instance.is_empty() && instance.len() <= 20 && instance.bytes().all(|b| b.is_ascii_digit());
    (is_instance && is_app_id(&app)).then(|| (app, instance.to_string()))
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
fn is_app_id(id: &str) -> bool {
    let is_part = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    id.len() <= 255 && id.contains('.') && id.split('.').all(is_part)
}

/// `name` in the `[Application]` part of an instance's facts.
fn name_in(info: &str) -> Option<&str> {
    let mut is_there = false;
    for line in info.lines() {
        if line.starts_with('[') {
            is_there = line == "[Application]";
        } else if is_there && let Some(name) = line.strip_prefix("name=") {
            return Some(name);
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
    fn the_name_of_an_instance() {
        assert_eq!(name_in("[Application]\nname=org.a.b\nruntime=x\n\n[Context]\nshared=network;\n"), Some("org.a.b"));
        assert_eq!(name_in("[Instance]\nname=org.a.b\n"), None);
        assert_eq!(name_in("name=org.a.b\n[Application]\n[Context]\nname=org.c.d\n"), None);
        assert_eq!(name_in(""), None);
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
