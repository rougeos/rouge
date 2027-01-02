//! The engine's life, seen from outside its view: it ends when no container
//! has run for a while and starts again at the next call, and it ends for good
//! when dev mode goes off or the person's network is another one.
//!
//! The process that the unit starts stays for all of that. It holds the socket
//! that the service manager listens on and never exits to save memory, as the
//! socket closes what waits when the service exits (os/docs/service.md). So a
//! call that comes while the engine ends waits in the socket's queue for the
//! next one. Nothing here wakes by itself but one deadline, armed only while
//! no container runs.
//!
//! Told to end (a `stop`, a sign-out, a shutdown: SIGTERM), it asks what runs
//! in the containers to end, waits a moment, and only then kills. The unit's
//! `KillMode=mixed` leaves the asking to us. A program at a terminal is asked
//! with a SIGHUP too, and a shell only after what it runs.

use crate::record::{Person, Res, dev_mode_of};
use crate::{link, view};
use std::ffi::CString;
use std::fs::File;
use std::io::{Error, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant};

/// How long no container runs before the engine ends.
const IDLE: Duration = Duration::from_secs(300);
/// A client that stays connected is looked at again, less and less often.
const BUSY: Duration = Duration::from_secs(3600);
/// The socket of the service manager.
const SOCKET: i32 = 3;
/// How long what runs in the containers has to end when asked, all of it
/// together: under the unit's `TimeoutStopSec=`. A sign-out gives less, the
/// account service's own 5 s (os/accounts/src/procs.rs).
pub const GRACE: Duration = Duration::from_secs(10);
/// How long a shell at a terminal waits, at most, for what runs in it, before
/// it is hung up on: its end hangs up on them too, and ends one that saves at
/// SIGTERM alone. Less than the 5 s of a sign-out, so that the shell too is
/// told while it lasts.
const SHELLS: Duration = Duration::from_secs(4);
/// What the main container runs, to stay. It takes no SIGTERM: a sign-out
/// sends one to every process at once, and the container ending at it would
/// kill the programs that were run in it while they still save.
pub const KEEP: &str = "trap '' TERM; exec sleep infinity";

/// Why an engine may not go on, as `rouge-env list` says it.
const OFF: &str = "Developer Mode is off";
const UNKNOWN: &str = "it is not known whether Developer Mode is on";
const ELSEWHERE: &str = "your network was replaced, and the environment was stopped";

/// The accounts' files and the holder's note of its network. An event on any
/// of it says only: look again.
pub struct Watch {
    events: File,
    folders: [(std::path::PathBuf, u32); 3],
}

impl Watch {
    pub fn new(person: &Person) -> Res<Watch> {
        // SAFETY: the new descriptor is ours alone.
        let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
        if fd < 0 {
            return Err(format!("inotify: {}", Error::last_os_error()));
        }
        // SAFETY: as above.
        let events = File::from(unsafe { OwnedFd::from_raw_fd(fd) });
        let changed = libc::IN_MOVED_TO | libc::IN_CLOSE_WRITE;
        let watch = Watch {
            events,
            folders: [
                // The account service takes its folder away and makes it anew.
                ("/run/rouge".into(), libc::IN_CREATE | libc::IN_MOVED_TO),
                ("/run/rouge/accounts-list".into(), changed),
                (person.runtime.join("rouge-person-net"), changed),
            ],
        };
        watch.add()?;
        Ok(watch)
    }

    fn add(&self) -> Res<()> {
        for (folder, what) in &self.folders {
            let path = CString::new(folder.as_os_str().as_bytes()).expect("a path");
            // SAFETY: a descriptor that is open and a text that lives through it.
            let added =
                unsafe { libc::inotify_add_watch(self.events.as_raw_fd(), path.as_ptr(), *what) };
            let e = Error::last_os_error();
            if added < 0 && e.kind() != std::io::ErrorKind::NotFound {
                return Err(format!("{}: {e}", folder.display()));
            }
        }
        Ok(())
    }

    /// Watches one more folder.
    pub fn also(&self, folder: &Path, what: u32) -> Res<()> {
        let path = CString::new(folder.as_os_str().as_bytes()).expect("a path");
        // SAFETY: as in `add`.
        let added = unsafe { libc::inotify_add_watch(self.events.as_raw_fd(), path.as_ptr(), what) };
        if added < 0 {
            return Err(format!("{}: {}", folder.display(), Error::last_os_error()));
        }
        Ok(())
    }

    /// Waits for a change until `end` at the latest, and takes what came.
    pub fn until(&mut self, end: Instant) -> Res<()> {
        poll([self.events.as_raw_fd()], Some(end))?;
        self.heard()
    }

    /// Waits for a change, and takes it.
    pub fn wait(&mut self) -> Res<()> {
        poll([self.events.as_raw_fd()], None)?;
        self.heard()
    }

    /// Takes what came, and watches a folder that has come since.
    fn heard(&mut self) -> Res<()> {
        let mut events = [0; 4096];
        while self.events.read(&mut events).is_ok_and(|n| n > 0) {}
        self.add()
    }
}

/// Whether the holder says that the person's network is not the one this
/// process is in.
fn elsewhere(person: &Person) -> bool {
    let said = std::fs::read_to_string(person.runtime.join("rouge-person-net/network"));
    let own = std::fs::metadata("/proc/self/ns/net");
    match (said.ok().and_then(|s| s.trim().parse::<u64>().ok()), own) {
        (Some(now), Ok(own)) => now != own.ino(),
        _ => false,
    }
}

/// Why a running engine has to end: only what is known ends one.
fn must_end(person: &Person) -> Option<&'static str> {
    if dev_mode_of(person.uid) == Some(false) {
        Some(OFF)
    } else if elsewhere(person) {
        Some(ELSEWHERE)
    } else {
        None
    }
}

/// Why an engine may not begin: only at "on".
fn must_not_begin(person: &Person) -> Option<&'static str> {
    match dev_mode_of(person.uid) {
        None => Some(UNKNOWN),
        _ => must_end(person),
    }
}

/// The top of the unit's cgroups, as its own processes see it.
const TOP: &str = "/sys/fs/cgroup";

/// The cgroups at and below `top`, each with its processes.
fn groups(top: &Path) -> Vec<(std::path::PathBuf, Vec<libc::pid_t>)> {
    let mut found = Vec::new();
    let mut groups = vec![top.to_owned()];
    while let Some(group) = groups.pop() {
        let inside = std::fs::read_dir(&group).into_iter().flatten().flatten();
        groups.extend(
            inside
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.path()),
        );
        let listed = std::fs::read_to_string(group.join("cgroup.procs")).unwrap_or_default();
        let pids = listed.lines().filter_map(|l| l.parse().ok()).collect();
        found.push((group, pids));
    }
    found
}

/// The processes of the unit that are called `name`.
fn processes(name: &str) -> Vec<libc::pid_t> {
    let called = |pid: &libc::pid_t| {
        // As bytes: a name need not be UTF-8.
        std::fs::read(format!("/proc/{pid}/comm")).is_ok_and(|c| c.trim_ascii_end() == name.as_bytes())
    };
    let all = groups(Path::new(TOP)).into_iter().flat_map(|(_, pids)| pids);
    all.filter(called).collect()
}

/// A container runs as long as its monitor does. A command run in one has a
/// monitor too, which Podman keeps for five minutes after it: not counted.
fn containers_run() -> bool {
    processes("conmon").iter().any(|pid| {
        std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|words| {
            !words
                .split(|&b| b == 0)
                .any(|w| w == b"--exec-process-spec")
        })
    })
}

/// Whether the engine has taken a connection that is still open. One that
/// waits to be taken has no inode yet. `None`: not to be told.
fn connected(socket: &Path) -> Option<bool> {
    // The socket is in the network of the service manager, our parent, and
    // not in ours.
    // SAFETY: no conditions.
    let manager = unsafe { libc::getppid() };
    connected_in(&format!("/proc/{manager}/net/unix"), socket)
}

/// The same, by the table of sockets of the network that the socket is in.
pub fn connected_in(table: &str, socket: &Path) -> Option<bool> {
    let table = std::fs::read(table).ok()?;
    let socket = socket.to_str()?;
    let mut listens = false;
    let mut taken = false;
    for line in String::from_utf8_lossy(&table).lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() == 8 && words[7] == socket {
            if words[3] == "00010000" {
                listens = true;
            } else if words[6] != "0" {
                taken = true;
            }
        }
    }
    // Without the listener the table is not the one we look for.
    listens.then_some(taken)
}

fn signal(pid: libc::pid_t, what: i32) {
    // SAFETY: no conditions.
    unsafe { libc::kill(pid, what) };
}

fn stopped(pid: libc::pid_t) -> bool {
    stat(pid)
        .first()
        .is_none_or(|state| matches!(state.as_str(), "" | "T" | "t" | "Z"))
}

/// Ends every process of the engine, and returns once none is left.
fn end(engine: libc::pid_t) {
    signal(engine, libc::SIGKILL);
    view::wait(engine, None);
}

/// The words that a process was started with.
fn words(pid: libc::pid_t) -> Vec<u8> {
    std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default()
}

/// The fields of /proc/PID/stat after the name: state, parent, group,
/// session, terminal.
fn stat(pid: libc::pid_t) -> Vec<String> {
    // As bytes: the name, which is skipped, need not be UTF-8.
    let bytes = std::fs::read(format!("/proc/{pid}/stat")).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let fields = text.rsplit_once(") ").map(|(_, rest)| rest);
    fields
        .unwrap_or_default()
        .split(' ')
        .map(str::to_owned)
        .collect()
}

/// The signals that a process catches, and those it takes no notice of, a bit
/// each.
fn dispositions(pid: libc::pid_t) -> (u64, u64) {
    let bytes = std::fs::read(format!("/proc/{pid}/status")).unwrap_or_default();
    let status = String::from_utf8_lossy(&bytes);
    let set = |name: &str| {
        let line = status.lines().find_map(|l| l.strip_prefix(name));
        line.and_then(|l| u64::from_str_radix(l.trim(), 16).ok()).unwrap_or(0)
    };
    (set("SigCgt:"), set("SigIgn:"))
}

/// What asks a process to end now: whether a SIGHUP, and whether a SIGTERM.
/// `None`: it is a shell at a terminal, which takes no SIGTERM, and whose
/// hang-up has to wait. One that catches only one of the two is sent that one:
/// the other would end it before it has saved.
fn asks(at_terminal: bool, catches: u64, ignores: u64) -> Option<(bool, bool)> {
    let bit = |signal: i32| 1u64 << (signal - 1);
    let (hup, term) = (catches & bit(libc::SIGHUP) != 0, catches & bit(libc::SIGTERM) != 0);
    if !at_terminal {
        return Some((false, true));
    }
    if ignores & bit(libc::SIGTERM) != 0 {
        return None;
    }
    Some((hup || !term, term || !hup))
}

/// What still runs in containers, but for what only holds the main one: the
/// processes in the main container, and those in the others.
fn in_containers(top: &Path) -> (Vec<libc::pid_t>, Vec<libc::pid_t>) {
    let (mut main, mut others) = (Vec::new(), Vec::new());
    for (group, pids) in groups(top) {
        // A container's cgroup, and what it makes below it, is named by its
        // ID; the engine's own and its monitors' are not.
        let container = group.components().any(|c| {
            let c = c.as_os_str().as_bytes();
            c.len() == 64 && c.iter().all(u8::is_ascii_hexdigit)
        });
        if !container {
            continue;
        }
        let keeps = |pid: libc::pid_t| words(pid).split(|&b| b == 0).any(|w| w == KEEP.as_bytes());
        // Its first process names what it runs.
        let init = pids.iter().copied().find(|&p| keeps(p));
        match init {
            Some(init) => main.extend(pids.into_iter().filter(|&p| {
                let held =
                    stat(p).get(1) == Some(&init.to_string()) && words(p) == b"sleep\0infinity\0";
                p != init && !held
            })),
            None => others.extend(pids),
        }
    }
    (main, others)
}

/// Whether anything of the person's runs in a container of the engine whose
/// unit's cgroup is `group`: what a stop would ask to end. From outside its
/// view.
pub fn programs_run(group: &Path) -> bool {
    let (main, others) = in_containers(group);
    !main.is_empty() || !others.is_empty()
}

/// A client of the engine, to ask it to stop containers. Not waited for: a
/// Podman that was told to end itself, at a sign-out, answers nobody.
fn podman(socket: &Path, args: &[&str]) -> Option<Child> {
    Command::new("/usr/bin/podman")
        .arg("--url")
        .arg(format!("unix://{}", socket.display()))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()
}

/// Asks everything in the containers to end, and gives it `GRACE` at most.
/// First what was run in the main container, then every other container with
/// its own stop signal: the main one, which holds nothing by then, goes with
/// the engine.
fn ask_to_end(person: &Person, socket: &Path) {
    let began = Instant::now();
    let mut asked = Vec::new();
    let mut shells = Vec::new();
    for pid in in_containers(Path::new(TOP)).0 {
        let at_terminal = stat(pid).get(4).is_some_and(|tty| tty != "0");
        let (catches, ignores) = dispositions(pid);
        match asks(at_terminal, catches, ignores) {
            Some((hup, term)) => {
                if hup {
                    signal(pid, libc::SIGHUP);
                }
                if term {
                    signal(pid, libc::SIGTERM);
                }
                // One that is stopped hears it only when it goes on.
                signal(pid, libc::SIGCONT);
            }
            None => shells.push(pid),
        }
    }
    let mut list = None;
    let mut listed = false;
    while began.elapsed() < GRACE && dev_mode_of(person.uid) != Some(false) {
        let (main, others) = in_containers(Path::new(TOP));
        if main.is_empty() && others.is_empty() {
            break;
        }
        // Each shell is hung up on once nothing runs in its terminal session.
        let all = shells.clone();
        shells.retain(|&shell| {
            let session = stat(shell).get(3).cloned();
            let busy = main.iter().any(|p| {
                let of = stat(*p);
                !all.contains(p) && of.get(3) == session.as_ref() && of.first().is_some_and(|s| s != "Z")
            });
            if busy && began.elapsed() < SHELLS {
                return true;
            }
            signal(shell, libc::SIGHUP);
            signal(shell, libc::SIGCONT);
            false
        });
        // What was run in the main container may need the others, a database
        // say: they are asked once it has ended, or at half the time.
        if !listed && (main.is_empty() || began.elapsed() >= GRACE / 2) && !others.is_empty() {
            list = podman(socket, &["ps", "-q", "--filter", "status=running"]);
            listed = true;
        }
        if list
            .as_mut()
            .is_some_and(|l| l.try_wait().is_ok_and(|s| s.is_some()))
            && let Some(done) = list.take().and_then(|l| l.wait_with_output().ok())
        {
            let left = GRACE.saturating_sub(began.elapsed()).as_secs().max(1);
            // One each, so that a slow one does not hold up the rest.
            for id in String::from_utf8_lossy(&done.stdout).lines() {
                asked.extend(podman(socket, &["stop", "--time", &left.to_string(), id]));
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    for mut client in asked.into_iter().chain(list) {
        let _ = client.kill();
        let _ = client.wait();
    }
}

/// The pipe that a SIGTERM writes to.
static TOLD: AtomicI32 = AtomicI32::new(-1);

extern "C" fn told(_: libc::c_int) {
    // SAFETY: one byte that lives through the call; a full pipe says it already.
    unsafe { libc::write(TOLD.load(Ordering::Relaxed), b"t".as_ptr().cast(), 1) };
}

/// Takes SIGTERM from here on: the file given can be read once it has come.
fn listen_for_the_end() -> Res<OwnedFd> {
    let mut ends = [0; 2];
    // SAFETY: room for the two descriptors.
    if unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK) } < 0 {
        return Err(format!("pipe: {}", Error::last_os_error()));
    }
    TOLD.store(ends[1], Ordering::Relaxed);
    // SAFETY: the handler makes one call that a handler may make.
    unsafe {
        let handler: extern "C" fn(libc::c_int) = told;
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = handler as usize;
        action.sa_flags = libc::SA_RESTART;
        libc::sigaction(libc::SIGTERM, &action, std::ptr::null_mut());
        Ok(OwnedFd::from_raw_fd(ends[0]))
    }
}

/// Ends the engine if nobody uses it. Podman is held still while we look, so
/// that it takes no call in between: what comes now waits for the next engine.
/// `mark` is made before it ends, so that `list` does not ask it, and so start
/// it again.
fn end_if_unused(engine: libc::pid_t, socket: &Path, mark: &Path) -> bool {
    let podman = processes("podman");
    for &pid in &podman {
        signal(pid, libc::SIGSTOP);
    }
    let still = Instant::now() + Duration::from_secs(2);
    while !podman.iter().all(|&p| stopped(p)) && Instant::now() < still {
        std::thread::sleep(Duration::from_millis(1));
    }
    // Not every one of them held still: it may take a call meanwhile. None at
    // all: it is still starting.
    let held = !podman.is_empty() && podman.iter().all(|&p| stopped(p));
    let unused =
        held && !containers_run() && connected(socket) == Some(false) && File::create(mark).is_ok();
    if unused {
        end(engine);
    } else {
        for &pid in &podman {
            signal(pid, libc::SIGCONT);
        }
    }
    unused
}

/// Which of `files` have something to say, waiting until `until` at the latest.
fn poll<const N: usize>(files: [i32; N], until: Option<Instant>) -> Res<[bool; N]> {
    let mut watched = files.map(|fd| libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    });
    let ms = until.map_or(-1, |u| {
        let left = u.saturating_duration_since(Instant::now());
        i32::try_from(left.as_millis() + 1).unwrap_or(i32::MAX)
    });
    // SAFETY: as many as are named.
    let got = unsafe { libc::poll(watched.as_mut_ptr(), N as libc::nfds_t, ms) };
    if got < 0 && Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
        return Err(format!("poll: {}", Error::last_os_error()));
    }
    Ok(watched.map(|p| got > 0 && p.revents != 0))
}

/// Runs the engine of `id`, and runs it again, until it fails or may not go on.
pub fn live(person: &Person, id: &str) -> Res<i32> {
    let idle = std::env::var("ROUGE_ENV_IDLE_SECONDS")
        .ok()
        .and_then(|s| s.parse().ok())
        // Nothing would be a loop, and too much no time at all.
        .map_or(IDLE, |s: u64| Duration::from_secs(s.clamp(1, 86400)));
    let mark = person.idle_of(id);
    // Watched before it is looked at: no change falls in between.
    let mut watch = Watch::new(person)?;
    let stop = listen_for_the_end()?;
    // `List` says another state after each of these.
    let say = || link::changed(person);
    let ended = |why: &str| {
        std::fs::write(person.why_of(id), why).map_err(|e| format!("why: {e}"))?;
        say();
        Ok(0)
    };
    loop {
        if let Some(why) = must_not_begin(person) {
            return ended(why);
        }
        let _ = std::fs::remove_file(&mark);
        let (engine, mut reaped) = view::start(person, id)?;
        say();
        let mut patience = idle;
        let mut deadline = Some(Instant::now() + idle);
        loop {
            let [from_engine, changed, stopped] = poll(
                [
                    reaped.as_raw_fd(),
                    watch.events.as_raw_fd(),
                    stop.as_raw_fd(),
                ],
                deadline,
            )?;
            if stopped {
                // The unit says by now that it stops.
                say();
                ask_to_end(person, &person.socket_of(id));
                end(engine);
                // The sessions have ended with it.
                say();
                return Ok(0);
            }
            if changed {
                watch.heard()?;
                if let Some(why) = must_end(person) {
                    // Said first: `list` then does not ask the engine.
                    let said = ended(why);
                    end(engine);
                    return said;
                }
            }
            if from_engine {
                // The end of the pipe is the end of the engine.
                if !reaped.read(&mut [0; 256]).is_ok_and(|n| n > 0) {
                    let code = view::wait(engine, None);
                    // Ended without a word of its own: by a signal, say.
                    let why = person.why_of(id);
                    if code != 0 && std::fs::metadata(&why).is_ok_and(|m| m.len() == 0) {
                        let _ = std::fs::write(why, format!("the engine ended with {code}"));
                    }
                    say();
                    return Ok(code);
                }
                // Something of it ended, a container's monitor perhaps.
                patience = idle;
                deadline = (!containers_run()).then(|| Instant::now() + idle);
            } else if deadline.is_some_and(|d| d <= Instant::now()) {
                if containers_run() {
                    deadline = None;
                } else if end_if_unused(engine, &person.socket_of(id), &mark) {
                    say();
                    break;
                } else {
                    patience = (patience * 2).min(BUSY);
                    deadline = Some(Instant::now() + patience);
                }
            }
        }
        loop {
            let [call, changed, stopped] =
                poll([SOCKET, watch.events.as_raw_fd(), stop.as_raw_fd()], None)?;
            if stopped {
                return Ok(0);
            }
            if changed {
                watch.heard()?;
                if let Some(why) = must_end(person) {
                    return ended(why);
                }
            }
            if call {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_is_no_utf8_hides_no_process() {
        let (tell, told) = std::sync::mpsc::channel();
        let (done, over) = std::sync::mpsc::channel::<()>();
        // A thread has a stat, a status and a name of its own.
        let named = std::thread::spawn(move || {
            // SAFETY: a text that ends in a NUL, and no conditions.
            unsafe {
                libc::prctl(libc::PR_SET_NAME, c"\xff\xfe".as_ptr());
                tell.send(libc::gettid()).unwrap();
            }
            let _ = over.recv();
        });
        let id = told.recv().unwrap();
        assert!(stat(id).len() > 4, "{:?}", stat(id));
        assert!(!stopped(id));
        assert_ne!(dispositions(id), (0, 0));
        drop(done);
        named.join().unwrap();
    }

    #[test]
    fn a_process_is_asked_with_what_it_catches_and_a_shell_is_left_to_wait() {
        let bit = |signal: i32| 1u64 << (signal - 1);
        let (hup, term) = (bit(libc::SIGHUP), bit(libc::SIGTERM));
        assert_eq!(asks(true, term, 0), Some((false, true)));
        assert_eq!(asks(true, hup, 0), Some((true, false)));
        assert_eq!(asks(true, hup | term, 0), Some((true, true)));
        assert_eq!(asks(true, 0, 0), Some((true, true)));
        assert_eq!(asks(true, hup, term), None);
        // With no terminal a hang-up is never sent: daemons read it as "read again".
        assert_eq!(asks(false, hup, term), Some((false, true)));
        // This process's own, as the kernel says them.
        let (catches, ignores) = dispositions(std::process::id() as libc::pid_t);
        assert_eq!(catches & ignores, 0);
    }
}
