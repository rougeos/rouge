//! A link between an app and environments (spec 43 section 3; task T2356), in
//! the app's record, `~/apps/<app id>/rouge-link`, which no app sees. Our
//! Flatpak reads it too, at each start (patch 0021), and gives the app the
//! folders listed. Also the requests for a link, and the commands that a
//! linked app has running.

use crate::record::{Person, Res, check_id};
use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

/// The file of a link in the app's record.
const FILE: &str = "rouge-link";
/// The variable that marks the processes of a linked app's command, as
/// `APP:ENVIRONMENT:N`.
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
    static WRITTEN: AtomicU64 = AtomicU64::new(0);
    // A name of its own, which is no app's id.
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let number = WRITTEN.fetch_add(1, Ordering::Relaxed);
    let new = path.with_file_name(format!(".{name}.{}.{number}", std::process::id()));
    let _ = std::fs::remove_file(&new);
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
    let written = file.write_all(text).and_then(|()| std::fs::rename(&new, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    written
}

/// Held around every change of a link (`is_change`), and by the start of a
/// command from its last look to the moment that the engine has the command.
/// One that waits to change is not passed by new starts.
pub fn lock(person: &Person, is_change: bool) -> Res<[File; 2]> {
    let folder = runtime(person);
    let failed = |e: std::io::Error| format!("the links' lock: {e}");
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder).map_err(failed)?;
    let held = |name: &str, how: libc::c_int| -> Res<File> {
        let mut options = std::fs::OpenOptions::new();
        let file = options.append(true).create(true).mode(0o600).open(folder.join(name)).map_err(failed)?;
        // SAFETY: a descriptor that is open.
        while unsafe { libc::flock(file.as_raw_fd(), how) } != 0 {
            let e = std::io::Error::last_os_error();
            if e.kind() != std::io::ErrorKind::Interrupted {
                return Err(failed(e));
            }
        }
        Ok(file)
    };
    let gate = held("links.gate", libc::LOCK_EX)?;
    let links = held("links.lock", if is_change { libc::LOCK_EX } else { libc::LOCK_SH })?;
    // Who only reads lets the next one through the gate.
    if is_change {
        return Ok([gate, links]);
    }
    drop(gate);
    Ok([links.try_clone().map_err(failed)?, links])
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
/// it is gone. One that fails does not keep the others as they were.
pub fn follow(person: &Person, changed: &str) -> Res<()> {
    let _lock = lock(person, true)?;
    let mut failed = Ok(());
    for (app, mut link) in all(person) {
        if !link.environments.iter().any(|e| e == changed) {
            continue;
        }
        link.environments.retain(|e| person.load(e).is_ok());
        link.folders = folders_of(person, &link.environments);
        failed = save(person, &app, &link).and(failed);
    }
    self::changed(person);
    failed
}

/// The name that our service answers, and that an app's package asks to talk to.
const HOST: &str = "org.freedesktop.Flatpak";

/// Whether an app's package asks to talk to `HOST` on the session bus, as our
/// Flatpak's ceiling takes it on an account with dev mode (patch 0021): that
/// name exactly, `talk` or `own` (cut to talk). The last line said counts.
fn asks_for_host(metadata: &str) -> bool {
    let (mut inside, mut asks) = (false, false);
    for line in metadata.lines().map(str::trim_start) {
        if line.starts_with('[') {
            inside = line.trim_end() == "[Session Bus Policy]";
        } else if inside
            && let Some((name, value)) = line.split_once('=')
            && name.trim_end() == HOST
        {
            asks = matches!(value.trim_start(), "talk" | "own");
        }
    }
    asks
}

fn flatpak(words: &[&str]) -> Res<String> {
    let done = Command::new("/usr/bin/flatpak")
        .args(words)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("flatpak: {e}"))?;
    if !done.status.success() {
        return Err(format!("flatpak {}: {}", words[0], String::from_utf8_lossy(&done.stderr).trim()));
    }
    String::from_utf8(done.stdout).map_err(|_| format!("flatpak {}: not text", words[0]))
}

/// The installed apps, of every installation, whose package asks to run
/// commands: each app's package is the one that `install_of` finds. What the
/// person's overrides grant is not looked at.
pub fn host_apps() -> Res<Vec<String>> {
    let listed = flatpak(&["list", "--app", "--columns=application"])?;
    let mut apps: Vec<String> =
        listed.lines().filter(|a| rouge_peer::valid_app_id(a)).map(str::to_owned).collect();
    apps.sort();
    apps.dedup();
    // One that was removed meanwhile is not listed.
    apps.retain(|app| flatpak(&["info", "--show-metadata", "--", app]).is_ok_and(|m| asks_for_host(&m)));
    Ok(apps)
}

/// Which install of the app is there now, as patch 0014 tells it: the number
/// and the birth of its folder `app/ID`. None: the app is not installed.
pub fn install_of(app: &str) -> Option<String> {
    let location = PathBuf::from(flatpak(&["info", "--show-location", "--", app]).ok()?.trim_end());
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
        // A dismissal that a request crossed wins.
        .filter(|app| rouge_peer::valid_app_id(app) && !dismissed_of(person, app).exists())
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
    // The mark before the request goes: one made meanwhile is not shown.
    if dismissed {
        let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(runtime(person).join("requests.d"));
        if let Err(e) = std::fs::write(dismissed_of(person, app), "") {
            rouge_peer::log!("rouge-environments: a request of {app}: {e}");
        }
    } else {
        let _ = std::fs::remove_file(dismissed_of(person, app));
    }
    let had = std::fs::remove_file(request_of(person, app)).is_ok();
    // One made meanwhile may have been read before the mark hid it.
    if had || dismissed {
        changed(person);
    }
}

/// The unit of the service that starts an app's commands: their clients of the
/// engine run in it.
pub const SERVICE: &str = "rouge-environments-sessions.service";
/// The longest that ending commands goes on looking for more.
const PASSES: u32 = 50;

pub fn engine(environment: &str) -> String {
    format!("rouge-environments-engine@{environment}.service")
}

/// The control group of a unit of the person's manager, if it has one.
pub fn group_of(unit: &str) -> Option<PathBuf> {
    let said = Command::new("/usr/bin/systemctl")
        .args(["--user", "show", "-P", "ControlGroup", unit])
        .stdin(Stdio::null())
        .output();
    let group = said.ok().and_then(|o| String::from_utf8(o.stdout).ok())?;
    let group = group.trim();
    (!group.is_empty()).then(|| PathBuf::from(format!("/sys/fs/cgroup{group}")))
}

/// The processes of a control group and below.
fn processes(group: &Path) -> Vec<i32> {
    let mut groups = vec![group.to_owned()];
    let mut found = Vec::new();
    while let Some(group) = groups.pop() {
        let inside = std::fs::read_dir(&group).into_iter().flatten().flatten();
        groups.extend(inside.filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()));
        let listed = std::fs::read_to_string(group.join("cgroup.procs")).unwrap_or_default();
        found.extend(listed.lines().filter_map(|l| l.parse::<i32>().ok()));
    }
    found
}

/// More than a command's variables can be, with the holder's.
const ENVIRON: u64 = 4 << 20;

fn environ_of(pid: i32) -> Vec<u8> {
    let mut read = Vec::new();
    let opened = std::fs::File::open(format!("/proc/{pid}/environ"));
    let _ = opened.and_then(|f| f.take(ENVIRON).read_to_end(&mut read));
    read
}

/// The value of the mark in a `/proc/PID/environ`.
fn mark_in(environ: &[u8]) -> Option<&[u8]> {
    environ.split(|&b| b == 0).find_map(|v| v.strip_prefix(MARK.as_bytes())?.strip_prefix(b"="))
}

/// A process's parent, and when it started: its number with that is one
/// process, whoever its parent comes to be.
fn parent_and_start(pid: i32) -> Option<(i32, u64)> {
    let stat = std::fs::read(format!("/proc/{pid}/stat")).ok()?;
    let stat = String::from_utf8_lossy(&stat);
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace();
    let parent = fields.nth(1)?.parse().ok()?;
    Some((parent, fields.nth(17)?.parse().ok()?))
}

/// Which of a command's processes a signal is for. The first of them is the
/// holder's `--run` (src/session/main.rs), which stays for the others to be
/// found by.
#[derive(Clone, Copy, PartialEq)]
pub enum Reach {
    All,
    /// All but the first: the program and what it started.
    Program,
    /// The program alone.
    Leader,
}

/// Sends `signal` to the processes of `group` whose mark `is` takes and to
/// those that these started, as far as `to` says, what was started before what
/// started it. Gives those it was for, each by number and start. One that
/// cleared its variables, or runs as another user of the container, is found by
/// its parent for as long as that one runs (spec 43 section 3).
pub fn signal(group: &Path, is: impl Fn(&[u8]) -> bool, signal: i32, to: Reach) -> Vec<(i32, u64)> {
    let all: Vec<(i32, i32, u64)> = processes(group)
        .into_iter()
        .filter_map(|pid| parent_and_start(pid).map(|(parent, start)| (pid, parent, start)))
        .collect();
    let mut found: HashSet<i32> = all
        .iter()
        .filter(|p| mark_in(&environ_of(p.0)).is_some_and(&is))
        .map(|p| p.0)
        .collect();
    loop {
        let more: Vec<i32> = all
            .iter()
            .filter(|(pid, parent, _)| !found.contains(pid) && found.contains(parent))
            .map(|p| p.0)
            .collect();
        if more.is_empty() {
            break;
        }
        found.extend(more);
    }
    let is_first = |pid: i32| all.iter().any(|p| p.0 == pid && !found.contains(&p.1));
    // Below the first one there is the program, which started before all that
    // the first one took over from it since.
    let leader = all
        .iter()
        .filter(|p| found.contains(&p.0) && found.contains(&p.1) && is_first(p.1))
        .min_by_key(|p| (p.2, p.0))
        .map(|p| p.0);
    // How many of the found are above one.
    let depth = |pid: i32| {
        let parent = |pid: i32| all.iter().find(|p| p.0 == pid).map(|p| p.1).filter(|p| found.contains(p));
        std::iter::successors(parent(pid), |&p| parent(p)).take(all.len()).count()
    };
    let mut targets: Vec<(i32, u64, usize)> = all
        .iter()
        .filter(|(pid, parent, _)| {
            found.contains(pid)
                && match to {
                    Reach::All => true,
                    Reach::Program => found.contains(parent),
                    Reach::Leader => leader == Some(*pid),
                }
        })
        .map(|&(pid, _, start)| (pid, start, depth(pid)))
        .collect();
    targets.sort_by_key(|t| std::cmp::Reverse(t.2));
    for &(pid, start, _) in &targets {
        // One descriptor at a time: however many there are.
        // SAFETY: no conditions; a new descriptor of ours.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
        if fd < 0 {
            continue;
        }
        // SAFETY: as above.
        let fd = unsafe { OwnedFd::from_raw_fd(fd as i32) };
        // The number was not given to another in between.
        if parent_and_start(pid).is_some_and(|now| now.1 == start) {
            // SAFETY: a descriptor that is open and no information.
            unsafe {
                libc::syscall(libc::SYS_pidfd_send_signal, fd.as_raw_fd(), signal, std::ptr::null::<u8>(), 0)
            };
        }
    }
    targets.into_iter().map(|t| (t.0, t.1)).collect()
}

/// Kills what carries one of `marks`, and what that started, until a pass over
/// `groups` finds none. All are stopped first, again until no pass finds one
/// that the one before had not, so that none starts another or loses the parent
/// it is found by.
pub fn kill(groups: &[PathBuf], marks: &[String]) {
    let is = |mark: &[u8]| marks.iter().any(|m| mark == m.as_bytes());
    let send = |what: i32| -> Vec<(i32, u64)> { groups.iter().flat_map(|g| signal(g, is, what, Reach::All)).collect() };
    for _ in 0..PASSES {
        let mut stopped = HashSet::new();
        for _ in 0..PASSES {
            let before = stopped.len();
            stopped.extend(send(libc::SIGSTOP));
            if stopped.len() == before {
                break;
            }
        }
        if send(libc::SIGKILL).is_empty() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    rouge_peer::log!("rouge-env: processes of a command that do not end");
}

/// The commands that `app` has in these environments: where they are looked
/// for, and their marks. Asked while the links are held for a change, when no
/// command is between its start and its mark: what starts later is not ended.
pub struct Running {
    groups: Vec<PathBuf>,
    marks: Vec<String>,
}

pub fn running(environments: &[String], app: &str) -> Running {
    let units = std::iter::once(SERVICE.to_owned()).chain(environments.iter().map(|e| engine(e)));
    let groups: Vec<PathBuf> = units.filter_map(|u| group_of(&u)).collect();
    let prefixes: Vec<String> = environments.iter().map(|e| format!("{app}:{e}:")).collect();
    let marks = marks(&groups, &prefixes);
    Running { groups, marks }
}

fn marks(groups: &[PathBuf], prefixes: &[String]) -> Vec<String> {
    let found: HashSet<String> = groups
        .iter()
        .flat_map(|g| processes(g))
        .filter_map(|pid| String::from_utf8(mark_in(&environ_of(pid))?.to_vec()).ok())
        .filter(|mark| prefixes.iter().any(|p| mark.starts_with(p.as_str())))
        .collect();
    found.into_iter().collect()
}

impl Running {
    /// Ends them. The clients first, so that none starts one after this has
    /// looked.
    pub fn end(self) {
        kill(&self.groups, &self.marks);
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
            folders: vec!["/h/files/a;b".into(), "/h/files/c\\d e ".into()],
            refused: true,
        };
        assert_eq!(Link::read(&link.text()), Some(link));
        let none = Link::default();
        assert_eq!(Link::read(&none.text()), Some(none));
        assert_eq!(Link::read("environments=0123456789ab;\n"), None);
        assert_eq!(Link::read("[link]\nenvironments=../x;\n").unwrap().environments, Vec::<String>::new());
    }

    #[test]
    fn a_child_with_no_mark_ends_though_its_parent_is_killed_first() {
        let group = std::env::temp_dir().join(format!("rouge-env-kill-{}", std::process::id()));
        std::fs::create_dir_all(&group).unwrap();
        let script = "for i in $(seq 400); do env -i sleep 60 & done; echo up; wait";
        let mut parent = std::process::Command::new("sh")
            .args(["-c", script])
            .env(MARK, "a.b:kill:1")
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut up = [0; 3];
        std::io::Read::read_exact(parent.stdout.as_mut().unwrap(), &mut up).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        let children = format!("/proc/{0}/task/{0}/children", parent.id());
        let children: Vec<i32> =
            std::fs::read_to_string(children).unwrap().split_whitespace().map(|p| p.parse().unwrap()).collect();
        assert_eq!(children.len(), 400);
        // The parent first, as a group may list them.
        let listed: String = std::iter::once(parent.id() as i32).chain(children.iter().copied()).map(|p| format!("{p}\n")).collect();
        std::fs::write(group.join("cgroup.procs"), listed).unwrap();
        assert_eq!(signal(&group, |m| m == b"a.b:kill:1", libc::SIGKILL, Reach::All).len(), 401);
        parent.wait().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        let left: Vec<&i32> = children
            .iter()
            .filter(|p| std::fs::read_to_string(format!("/proc/{p}/cmdline")).is_ok_and(|c| !c.is_empty()))
            .collect();
        for p in &left {
            // SAFETY: what this test started.
            unsafe { libc::kill(**p, libc::SIGKILL) };
        }
        std::fs::remove_dir_all(group).unwrap();
        assert!(left.is_empty(), "{} run on", left.len());
    }

    #[test]
    fn a_dismissal_that_a_request_crossed_wins_and_no_file_is_left_of_a_failed_write() {
        let (top, person) = person_at("crossed");
        let folder = runtime(&person).join("requests.d");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(request_of(&person, "a.b"), "1").unwrap();
        std::fs::write(dismissed_of(&person, "a.b"), "").unwrap();
        assert!(requests(&person).is_empty());
        std::fs::create_dir(folder.join("taken")).unwrap();
        assert!(write_new(&folder.join("taken"), b"x").is_err());
        let left = std::fs::read_dir(&folder).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with('.'));
        assert_eq!(left.count(), 0);
        std::fs::remove_dir_all(top).unwrap();
    }

    /// A `sh` with the mark and two children, listed as a group would be.
    fn family(name: &str, mark: &str) -> (PathBuf, std::process::Child, Vec<i32>) {
        let group = std::env::temp_dir().join(format!("rouge-env-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&group).unwrap();
        let script = "sleep 60 & sleep 0.1; sleep 61 & echo up; wait";
        let mut parent = std::process::Command::new("sh")
            .args(["-c", script])
            .env(MARK, mark)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut up = [0; 3];
        std::io::Read::read_exact(parent.stdout.as_mut().unwrap(), &mut up).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(200));
        let children = format!("/proc/{0}/task/{0}/children", parent.id());
        let children: Vec<i32> =
            std::fs::read_to_string(children).unwrap().split_whitespace().map(|p| p.parse().unwrap()).collect();
        assert_eq!(children.len(), 2);
        let listed: String = std::iter::once(parent.id() as i32).chain(children.iter().copied()).map(|p| format!("{p}\n")).collect();
        std::fs::write(group.join("cgroup.procs"), listed).unwrap();
        (group, parent, children)
    }

    #[test]
    fn the_leader_is_the_child_that_started_first_and_children_go_first() {
        let (group, mut parent, children) = family("leader", "a.b:e:1");
        let is = |m: &[u8]| m == b"a.b:e:1";
        let numbers = |to| signal(&group, is, 0, to).into_iter().map(|p| p.0).collect::<Vec<_>>();
        assert_eq!(numbers(Reach::Leader), [children[0]]);
        assert_eq!(numbers(Reach::All), [children[0], children[1], parent.id() as i32]);
        signal(&group, is, libc::SIGKILL, Reach::All);
        parent.wait().unwrap();
        std::fs::remove_dir_all(group).unwrap();
    }

    #[test]
    fn a_mark_is_ended_only_whole() {
        let (group, mut parent, children) = family("whole", "a.b:e:12");
        kill(std::slice::from_ref(&group), &["a.b:e:".to_owned(), "a.b:e:1".to_owned()]);
        assert!(parent.try_wait().unwrap().is_none(), "ended by a part of its mark");
        kill(std::slice::from_ref(&group), &["a.b:e:12".to_owned()]);
        parent.wait().unwrap();
        for child in children {
            // SAFETY: what this test started, ended already or not.
            unsafe { libc::kill(child, libc::SIGKILL) };
        }
        std::fs::remove_dir_all(group).unwrap();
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

    fn person_at(name: &str) -> (PathBuf, Person) {
        let top = std::env::temp_dir().join(format!("rouge-link-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        std::fs::create_dir_all(&top).unwrap();
        let person = Person { uid: 0, home: top.clone(), runtime: top.clone() };
        (top, person)
    }

    #[test]
    fn a_change_waits_for_the_starts_and_no_later_start_passes_it() {
        use std::sync::mpsc::channel;
        use std::time::Duration;
        let (top, person) = person_at("lock");
        let starting = lock(&person, false).unwrap();
        let (told, heard) = channel();
        std::thread::scope(|scope| {
            let (change, later, told_later, person) = (told.clone(), Duration::from_millis(100), told, &person);
            scope.spawn(move || {
                let _held = lock(person, true).unwrap();
                change.send("change").unwrap();
            });
            std::thread::sleep(later);
            scope.spawn(move || {
                let _held = lock(person, false).unwrap();
                told_later.send("start").unwrap();
            });
            assert!(heard.recv_timeout(Duration::from_millis(300)).is_err());
            drop(starting);
            assert_eq!(heard.recv().unwrap(), "change");
            assert_eq!(heard.recv().unwrap(), "start");
        });
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn files_written_at_once_each_have_a_name_that_is_no_app() {
        let (top, _) = person_at("names");
        std::thread::scope(|scope| {
            for _ in 0..16 {
                scope.spawn(|| {
                    for _ in 0..2000 {
                        write_new(&top.join("org.a.b"), b"x").unwrap();
                        write_new(&top.join("org.a.c"), b"y").unwrap();
                    }
                });
            }
        });
        assert_eq!(std::fs::read(top.join("org.a.b")).unwrap(), b"x");
        assert_eq!(std::fs::read_dir(&top).unwrap().count(), 2);
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_link_that_cannot_be_written_does_not_keep_the_others_as_they_were() {
        use std::os::unix::fs::PermissionsExt;
        let (top, person) = person_at("follow");
        let link = Link { environments: vec!["0123456789ab".into()], ..Link::default() };
        for app in ["a.a", "b.b", "c.c"] {
            save(&person, app, &link).unwrap();
        }
        let shut = top.join("apps/b.b");
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o500)).unwrap();
        // Root writes whatever the mode says.
        if std::fs::write(shut.join("probe"), "").is_err() {
            assert!(follow(&person, "0123456789ab").is_err());
            assert!(load(&person, "a.a").unwrap().environments.is_empty());
            assert!(load(&person, "c.c").unwrap().environments.is_empty());
        }
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o700)).unwrap();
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

    #[test]
    fn a_package_asks_by_its_own_session_bus_line() {
        let policy = |lines: &str| asks_for_host(&format!("[Application]\nname=a.b.C\n\n[Session Bus Policy]\n{lines}"));
        assert!(policy("org.freedesktop.Flatpak=talk\n"));
        assert!(policy("x.y=talk\norg.freedesktop.Flatpak = own\n"));
        for no in [
            "",
            "org.freedesktop.Flatpak=see\n",
            "org.freedesktop.Flatpak=none\n",
            "org.freedesktop.Flatpak=talk\norg.freedesktop.Flatpak=none\n",
            "org.freedesktop.Flatpak.*=talk\n",
            "org.freedesktop.*=talk\n",
            "org.freedesktop.Flatpak2=talk\n",
            "[System Bus Policy]\norg.freedesktop.Flatpak=talk\n",
        ] {
            assert!(!policy(no), "{no:?}");
        }
        assert!(!asks_for_host("[Context]\nsockets=session-bus;\n"));
    }
}
