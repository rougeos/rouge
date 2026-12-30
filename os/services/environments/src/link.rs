//! A link between an app and environments (spec 43 section 3; task T2356), in
//! the app's record, `~/apps/<app id>/rouge-link`, which no app sees. Our
//! Flatpak reads it too, at each start (patch 0021), and gives the app the
//! folders listed. Also the requests for a link, and the commands that a
//! linked app has running.

use crate::record::{Person, Res, check_id};
use std::collections::HashSet;
use std::io::Write;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// How the service that answers host commands hands an app's variables to
/// `rouge-env host`: in its environment, under names of ours. Never as
/// arguments, which every account of the computer can read.
pub const GIVEN: &str = "ROUGE_APP_ENV_";
/// The file of a link in the app's record.
const FILE: &str = "rouge-link";
/// The variable that marks the processes of a linked app's command, as
/// `APP:ID`.
pub const MARK: &str = "ROUGE_HOST_COMMAND";

#[derive(Default, Debug, Clone, PartialEq)]
pub struct Link {
    /// Which install of the app this is (patch 0014's words for it).
    pub install: String,
    /// The environment linked first leads: commands run there.
    pub environments: Vec<String>,
    /// The folders of all of them, for Flatpak.
    pub folders: Vec<PathBuf>,
    /// The person said "Don't Link".
    pub refused: bool,
}

/// An item of a list as GKeyFile writes it.
fn escaped(item: &str) -> String {
    item.replace('\\', "\\\\").replace(';', "\\;")
}

fn items(value: &str) -> Vec<String> {
    let (mut found, mut item, mut chars) = (Vec::new(), String::new(), value.chars());
    while let Some(c) = chars.next() {
        match c {
            ';' => found.push(std::mem::take(&mut item)),
            '\\' => item.extend(chars.next()),
            _ => item.push(c),
        }
    }
    if !item.is_empty() {
        found.push(item);
    }
    found
}

impl Link {
    pub fn text(&self) -> String {
        let list = |all: Vec<String>| all.iter().map(|i| escaped(i) + ";").collect::<String>();
        let folders = self.folders.iter().filter_map(|f| f.to_str().map(str::to_owned)).collect();
        format!(
            "[link]\ninstall={}\nenvironments={}\nfolders={}\nrefused={}\n",
            self.install,
            list(self.environments.clone()),
            list(folders),
            self.refused
        )
    }

    pub fn read(text: &str) -> Option<Link> {
        let mut lines = text.lines();
        if lines.next() != Some("[link]") {
            return None;
        }
        let mut link = Link::default();
        for line in lines {
            match line.split_once('=')? {
                ("install", v) => link.install = v.into(),
                ("environments", v) => {
                    link.environments = items(v).into_iter().filter(|i| check_id(i).is_ok()).collect();
                }
                ("folders", v) => link.folders = items(v).into_iter().map(PathBuf::from).collect(),
                ("refused", v) => link.refused = v == "true",
                _ => {}
            }
        }
        Some(link)
    }
}

/// Where apps' records are, `{id}` for the app (the session's
/// `FLATPAK_APP_DATA_DIR`).
fn template(person: &Person) -> String {
    std::env::var("FLATPAK_APP_DATA_DIR")
        .ok()
        .filter(|t| t.starts_with('/') && t.ends_with("/{id}"))
        .unwrap_or_else(|| format!("{}/apps/{{id}}", person.home.display()))
}

fn record_of(person: &Person, app: &str) -> Res<PathBuf> {
    if !rouge_peer::valid_app_id(app) {
        return Err("not an app's id".into());
    }
    Ok(PathBuf::from(template(person).replace("{id}", app)))
}

pub fn load(person: &Person, app: &str) -> Option<Link> {
    let path = record_of(person, app).ok()?.join(FILE);
    Link::read(&std::fs::read_to_string(path).ok()?)
}

pub fn save(person: &Person, app: &str, link: &Link) -> Res<()> {
    let folder = record_of(person, app)?;
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder).map_err(failed)?;
    write_new(&folder.join(FILE), link.text().as_bytes()).map_err(failed)?;
    changed(person);
    Ok(())
}

/// Replaces `path` whole.
fn write_new(path: &Path, text: &[u8]) -> std::io::Result<()> {
    let new = path.with_extension(format!("new-{}", std::process::id()));
    let _ = std::fs::remove_file(&new);
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
    file.write_all(text)?;
    std::fs::rename(&new, path)
}

/// Every app that has a link or a no, by id.
pub fn all(person: &Person) -> Vec<(String, Link)> {
    let template = template(person);
    let top = template.trim_end_matches("/{id}");
    let mut found: Vec<_> = std::fs::read_dir(top)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter_map(|app| load(person, &app).map(|link| (app, link)))
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// The folders of these environments, each once. One that is gone has none.
pub fn folders_of(person: &Person, environments: &[String]) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    environments
        .iter()
        .filter_map(|id| person.load(id).ok())
        .flat_map(|r| r.folders)
        .filter(|f| seen.insert(f.clone()))
        .collect()
}

/// Writes anew the folders of every link to `changed`, and takes it out where
/// it is gone.
pub fn follow(person: &Person, changed: &str) -> Res<()> {
    for (app, mut link) in all(person) {
        if !link.environments.iter().any(|e| e == changed) {
            continue;
        }
        link.environments.retain(|e| person.load(e).is_ok());
        link.folders = folders_of(person, &link.environments);
        save(person, &app, &link)?;
    }
    self::changed(person);
    Ok(())
}

/// Which install of the app is there now, as patch 0014 tells it: the number
/// and the birth of its folder `app/ID`. None: the app is not installed.
pub fn install_of(app: &str) -> Option<String> {
    let done = Command::new("/usr/bin/flatpak")
        .args(["info", "--show-location", "--", app])
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|done| done.status.success())?;
    let location = PathBuf::from(String::from_utf8(done.stdout).ok()?.trim_end());
    let folder = location
        .ancestors()
        .find(|a| a.parent().and_then(|p| p.file_name()).is_some_and(|n| n == "app"))?;
    let found = std::fs::symlink_metadata(folder).ok()?;
    let born = found.created().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    Some(match born {
        Some(born) => format!("{:x}-{:x}", found.ino(), born.as_nanos() as u64),
        None => "none".into(),
    })
}

fn runtime(person: &Person) -> PathBuf {
    person.runtime.join("rouge-environments")
}

fn request_of(person: &Person, app: &str) -> PathBuf {
    runtime(person).join("requests.d").join(app)
}

/// The mark of a request that was closed, not answered: until sign-out.
fn dismissed_of(person: &Person, app: &str) -> PathBuf {
    runtime(person).join("requests.d").join(format!("{app}!dismissed"))
}

/// Tells whoever watches `requests` that `Links` or `Requests` may answer
/// differently now.
pub fn changed(person: &Person) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let made = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(runtime(person));
    let written = made.and_then(|()| write_new(&runtime(person).join("requests"), now.as_nanos().to_string().as_bytes()));
    if let Err(e) = written {
        rouge_peer::log!("rouge-environments: the requests' file: {e}");
    }
}

/// Keeps that `app`, in its sandbox `instance`, asked for a link: one request
/// for an app, and none after a dismissal. A no is the caller's to look at.
pub fn ask_for(person: &Person, app: &str, instance: &str) {
    if !rouge_peer::valid_app_id(app)
        || dismissed_of(person, app).exists()
        || request_of(person, app).exists()
    {
        return;
    }
    let made = std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(runtime(person).join("requests.d"))
        .and_then(|()| write_new(&request_of(person, app), instance.as_bytes()));
    match made {
        Ok(()) => changed(person),
        Err(e) => rouge_peer::log!("rouge-environments: a request of {app}: {e}"),
    }
}

/// The open requests: each app and its sandbox.
pub fn requests(person: &Person) -> Vec<(String, String)> {
    let mut found: Vec<_> = std::fs::read_dir(runtime(person).join("requests.d"))
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|app| rouge_peer::valid_app_id(app))
        .filter_map(|app| {
            let instance = std::fs::read_to_string(request_of(person, &app)).ok()?;
            Some((app, instance))
        })
        .collect();
    found.sort();
    found
}

/// Ends the request of `app`; `dismissed`: no other until sign-out.
pub fn close_request(person: &Person, app: &str, dismissed: bool) {
    if !rouge_peer::valid_app_id(app) {
        return;
    }
    let had = std::fs::remove_file(request_of(person, app)).is_ok();
    if dismissed {
        if let Err(e) = std::fs::write(dismissed_of(person, app), "") {
            rouge_peer::log!("rouge-environments: a request of {app}: {e}");
        }
    } else {
        let _ = std::fs::remove_file(dismissed_of(person, app));
    }
    if had {
        changed(person);
    }
}

/// The unit of the service that starts an app's commands: their clients of the
/// engine run in it.
pub const SERVICE: &str = "rouge-environments-sessions.service";

pub fn engine(environment: &str) -> String {
    format!("rouge-environments-engine@{environment}.service")
}

/// The processes of a unit of the person's manager and below.
fn processes(unit: &str) -> Vec<i32> {
    let said = Command::new("/usr/bin/systemctl")
        .args(["--user", "show", "-P", "ControlGroup", unit])
        .stdin(Stdio::null())
        .output();
    let group = said.ok().and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
    let group = group.trim();
    if group.is_empty() {
        return Vec::new();
    }
    let mut groups = vec![PathBuf::from(format!("/sys/fs/cgroup{group}"))];
    let mut found = Vec::new();
    while let Some(group) = groups.pop() {
        let inside = std::fs::read_dir(&group).into_iter().flatten().flatten();
        groups.extend(inside.filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()));
        let listed = std::fs::read_to_string(group.join("cgroup.procs")).unwrap_or_default();
        found.extend(listed.lines().filter_map(|l| l.parse::<i32>().ok()));
    }
    found
}

/// The value of the mark in a `/proc/PID/environ`.
fn mark_in(environ: &[u8]) -> Option<&[u8]> {
    environ.split(|&b| b == 0).find_map(|v| v.strip_prefix(MARK.as_bytes())?.strip_prefix(b"="))
}

fn parent_of(pid: i32) -> Option<i32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()
}

/// Sends `signal` to the processes of `unit` whose mark `is` takes;
/// with `leaders` only to those whose parent has none. Gives how many were
/// found. A process that cleared its variables is not one (spec 43).
pub fn signal(unit: &str, is: impl Fn(&[u8]) -> bool, signal: i32, leaders: bool) -> usize {
    let mut found = Vec::new();
    for pid in processes(unit) {
        // The descriptor first: what is read and signalled is one process.
        // SAFETY: no conditions; a new descriptor of ours.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
        if fd < 0 {
            continue;
        }
        // SAFETY: as above.
        let fd = unsafe { OwnedFd::from_raw_fd(fd as i32) };
        let environ = std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
        if mark_in(&environ).is_some_and(&is) {
            found.push((pid, fd));
        }
    }
    let marked: HashSet<i32> = found.iter().map(|(pid, _)| *pid).collect();
    for (pid, fd) in &found {
        if leaders && parent_of(*pid).is_some_and(|p| marked.contains(&p)) {
            continue;
        }
        // SAFETY: a descriptor that is open and no information.
        unsafe {
            libc::syscall(libc::SYS_pidfd_send_signal, fd.as_raw_fd(), signal, std::ptr::null::<u8>(), 0)
        };
    }
    found.len()
}

/// Ends every command that `app` has running in these environments. The
/// clients first, so that none starts one after this has looked.
pub fn end_commands(environments: &[String], app: &str) {
    let prefix = format!("{app}:");
    let units: Vec<String> = std::iter::once(SERVICE.to_owned()).chain(environments.iter().map(|e| engine(e))).collect();
    let end = || {
        units.iter().map(|u| signal(u, |m| m.starts_with(prefix.as_bytes()), libc::SIGKILL, false)).sum::<usize>()
    };
    // Again after a moment: one that a killed client had asked for may only now
    // be there.
    if end() > 0 {
        std::thread::sleep(std::time::Duration::from_millis(300));
        end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_reads_back_as_written() {
        let link = Link {
            install: "1a-2b".into(),
            environments: vec!["0123456789ab".into(), "ba9876543210".into()],
            folders: vec!["/h/user/a;b".into(), "/h/user/c\\d e ".into()],
            refused: true,
        };
        assert_eq!(Link::read(&link.text()), Some(link));
        let none = Link::default();
        assert_eq!(Link::read(&none.text()), Some(none));
        assert_eq!(Link::read("environments=0123456789ab;\n"), None);
        assert_eq!(Link::read("[link]\nenvironments=../x;\n").unwrap().environments, Vec::<String>::new());
    }

    #[test]
    fn a_mark_is_a_whole_variable() {
        assert_eq!(mark_in(b"A=1\0ROUGE_HOST_COMMAND=a.b:7\0"), Some(&b"a.b:7"[..]));
        assert_eq!(mark_in(b"XROUGE_HOST_COMMAND=a\0ROUGE_HOST_COMMANDS=b\0"), None);
    }

    #[test]
    fn the_watched_file_tells_of_each_change_of_the_links() {
        let top = std::env::temp_dir().join(format!("rouge-link-watched-{}", std::process::id()));
        let person = Person { uid: 0, home: top.clone(), runtime: top.clone() };
        let seen = || std::fs::read_to_string(top.join("rouge-environments/requests")).unwrap_or_default();
        let link = Link { environments: vec!["0123456789ab".into()], ..Link::default() };
        save(&person, "a.b", &link).unwrap();
        let linked = seen();
        assert!(!linked.is_empty());
        // The environment is not there: as after its removal.
        follow(&person, "0123456789ab").unwrap();
        assert_ne!(seen(), linked);
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn one_request_an_app_and_none_after_a_dismissal() {
        let top = std::env::temp_dir().join(format!("rouge-link-test-{}", std::process::id()));
        let person = Person { uid: 0, home: top.clone(), runtime: top.clone() };
        std::fs::create_dir_all(top.join("rouge-environments")).unwrap();
        ask_for(&person, "a.b", "1");
        ask_for(&person, "a.b", "2");
        assert_eq!(requests(&person), [("a.b".to_owned(), "1".to_owned())]);
        close_request(&person, "a.b", true);
        ask_for(&person, "a.b", "3");
        assert!(requests(&person).is_empty());
        close_request(&person, "a.b", false);
        ask_for(&person, "a.b", "4");
        assert_eq!(requests(&person).len(), 1);
        std::fs::remove_dir_all(top).unwrap();
    }
}
