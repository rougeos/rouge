//! The engine of one environment: Podman's service, in a view of the files
//! that holds the system, the engine's own store and the environment's
//! folders, and nothing else of the person's.
//!
//! It is started as `rouge-person-net podman rouge-env engine ID`, so that it
//! is already in the person's network and in the user namespace in which the
//! person is 0. Without that network the launcher does not come this far.
//! The engine then has a user namespace of its own below that one, with the
//! same ID map, and uses the person's network.
//!
//! `engine` is the process that the unit starts. It stays outside the view and
//! decides how long there is an engine (`life`); `start` makes one.

use crate::{kept, life};
use crate::record::{Person, Record, Res, by_fd, open_directory};
use std::ffi::{CStr, CString};
use std::fs::File;
use std::io::{BufRead, BufReader, Error, Read, Write};
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What Podman's service reads on top of the image's settings where the
/// network's element has put it: a container reaches what an app listens to.
const NETWORK_CONF: &str = "/usr/share/rouge/person-net/containers.conf";

fn c(path: &Path) -> CString {
    CString::new(path.as_os_str().as_bytes()).expect("a path")
}

fn ok(what: &str, result: libc::c_int) -> Res<()> {
    if result < 0 {
        return Err(format!("{what}: {}", Error::last_os_error()));
    }
    Ok(())
}

fn mount(source: &Path, target: &Path, kind: &CStr, flags: libc::c_ulong, data: &CStr) -> Res<()> {
    let result = unsafe {
        libc::mount(
            c(source).as_ptr(),
            c(target).as_ptr(),
            kind.as_ptr(),
            flags,
            data.as_ptr().cast(),
        )
    };
    ok(
        &format!("mount {} on {}", source.display(), target.display()),
        result,
    )
}

fn make_dir(path: &Path) -> Res<()> {
    std::fs::create_dir_all(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn link(to: &str, at: &Path) -> Res<()> {
    std::os::unix::fs::symlink(to, at).map_err(|e| format!("{}: {e}", at.display()))
}

/// The view while it is built, under `root`.
struct View(PathBuf);

impl View {
    fn at(&self, path: &Path) -> PathBuf {
        self.0.join(path.strip_prefix("/").unwrap_or(path))
    }

    /// `source` at `path` of the view, with what is mounted under it. A mount
    /// that came from the computer cannot be taken off alone, so nothing under
    /// it can be uncovered.
    fn bind(&self, source: &Path, path: &Path) -> Res<()> {
        let target = self.at(path);
        make_dir(&target)?;
        mount(source, &target, c"", libc::MS_BIND | libc::MS_REC, c"")
    }

    fn file(&self, source: &Path) -> Res<()> {
        let target = self.at(source);
        make_dir(target.parent().ok_or("a file with no folder")?)?;
        std::fs::File::create(&target).map_err(|e| format!("{}: {e}", target.display()))?;
        mount(source, &target, c"", libc::MS_BIND, c"")
    }

    fn filesystem(&self, kind: &CStr, path: &str, flags: libc::c_ulong, data: &CStr) -> Res<()> {
        let target = self.at(Path::new(path));
        make_dir(&target)?;
        mount(
            Path::new(kind.to_str().expect("a kind")),
            &target,
            kind,
            flags,
            data,
        )
    }

    /// Read only, but for what has been mounted under it.
    fn read_only(&self, path: &str) -> Res<()> {
        let target = self.at(Path::new(path));
        // The flags that the computer's mount has are locked: named again.
        let mut fs: libc::statvfs = unsafe { std::mem::zeroed() };
        ok("statvfs", unsafe {
            libc::statvfs(c(&target).as_ptr(), &mut fs)
        })?;
        let mut flags = libc::MS_BIND | libc::MS_REMOUNT | libc::MS_RDONLY;
        for (had, keep) in [
            (libc::ST_NOSUID, libc::MS_NOSUID),
            (libc::ST_NODEV, libc::MS_NODEV),
            (libc::ST_NOEXEC, libc::MS_NOEXEC),
            (libc::ST_NOATIME, libc::MS_NOATIME),
            (libc::ST_NODIRATIME, libc::MS_NODIRATIME),
            (libc::ST_RELATIME, libc::MS_RELATIME),
        ] {
            if fs.f_flag & had != 0 {
                flags |= keep;
            }
        }
        ok(&format!("{path} read-only"), unsafe {
            libc::mount(
                std::ptr::null(),
                c(&target).as_ptr(),
                std::ptr::null(),
                flags,
                std::ptr::null(),
            )
        })
    }
}

/// What has to be opened before anything is covered.
struct Sources {
    store: OwnedFd,
    tmp: OwnedFd,
    run: OwnedFd,
    folders: Vec<(PathBuf, OwnedFd)>,
    /// The kept home and Homebrew, by where they are in the view.
    kept: Vec<(PathBuf, OwnedFd)>,
}

/// Opens them in this mount namespace. Containers can write the store and
/// the folders, so none of these is reached through a symbolic link.
fn sources(person: &Person, record: &Record) -> Res<Sources> {
    let store = person.folder_of(&record.id).join("store");
    let name = person.run_of(&record.id);
    let parent = name.parent().ok_or("a path with no folder")?;
    make_dir(parent)?;
    // Through the opened folder: what is removed, made and opened up here is
    // not somewhere a link leads.
    let parent = open_directory(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    let run = by_fd(&parent).join(name.file_name().ok_or("a path with no name")?);
    // Emptied at each start: what the last engine left says that containers
    // run which do not.
    match std::fs::remove_dir_all(&run) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("{}: {e}", run.display()));
        }
        _ => {}
    }
    make_dir(&run)?;
    // The sockets of the sessions' holders. Whatever user an image has may
    // make one; from outside, the runtime folder above keeps others out.
    let holders = run.join("sessions");
    make_dir(&holders)?;
    open_directory(&name.join("sessions"))
        .and_then(|holders| std::fs::set_permissions(by_fd(&holders), std::os::unix::fs::PermissionsExt::from_mode(0o1777)))
        .map_err(|e| format!("{}: {e}", holders.display()))?;
    let opened = |path: &Path| open_directory(path).map_err(|e| format!("{}: {e}", path.display()));
    // What a removal that was cut off has moved aside goes first: it is large.
    let own = opened(&person.folder_of(&record.id))?;
    let gone = by_fd(&own).join("store.gone");
    // What cannot be deleted stays; the environment works all the same.
    if let Err(e) = std::fs::remove_dir_all(&gone)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        rouge_peer::log!("rouge-env: {}: {e}", gone.display());
    }
    // A removal that was cut off has moved it aside.
    match std::fs::create_dir(&store) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => {
            return Err(format!("{}: {e}", store.display()));
        }
        _ => {}
    }
    let held = opened(&store)?;
    let tmp = by_fd(&held).join("tmp");
    match std::fs::create_dir(&tmp) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => {
            return Err(format!("{}: {e}", store.display()));
        }
        _ => {}
    }
    let tmp = opened(&store.join("tmp"))?;
    empty(&tmp);
    let mut folders = record.folders.clone();
    // A folder inside another goes on top of it.
    folders.sort();
    Ok(Sources {
        kept: kept::sources(person, &record.id)?,
        tmp,
        store: held,
        run: opened(&name)?,
        folders: folders
            .into_iter()
            .map(|f| person.open_folder(&f).map(|fd| (f, fd)))
            .collect::<Res<_>>()?,
    })
}

/// The engine's own temporary folder, no container's, at its start: what a
/// download that was cut off left in it. What cannot be removed stays.
fn empty(folder: &OwnedFd) {
    for entry in std::fs::read_dir(by_fd(folder)).into_iter().flatten().flatten() {
        // A link is removed itself: none is followed.
        let _ = match entry.file_type() {
            Ok(kind) if kind.is_dir() => std::fs::remove_dir_all(entry.path()),
            _ => std::fs::remove_file(entry.path()),
        };
    }
}

/// Builds the view and goes into it. Runs as process 1 of its own.
fn enter(person: &Person, record: &Record) -> Res<()> {
    let from = sources(person, record)?;
    // Any folder of this mount namespace would do: what is under it is not
    // needed any more.
    let root = View("/tmp".into());
    mount(
        Path::new("view"),
        &root.0,
        c"tmpfs",
        libc::MS_NOSUID | libc::MS_NODEV,
        c"mode=0755",
    )?;

    for folder in ["/usr", "/etc"] {
        root.bind(Path::new(folder), Path::new(folder))?;
        root.read_only(folder)?;
    }
    for name in ["bin", "sbin", "lib", "lib64", "home"] {
        if let Ok(to) = std::fs::read_link(format!("/{name}")) {
            link(
                to.to_str().ok_or("a link that is not text")?,
                &root.0.join(name),
            )?;
        }
    }
    let none = libc::MS_NOSUID | libc::MS_NODEV | libc::MS_NOEXEC;
    root.filesystem(c"proc", "/proc", none, c"")?;
    // As `kernel_files` has mounted them.
    root.bind(Path::new("/sys"), Path::new("/sys"))?;

    root.filesystem(c"tmpfs", "/dev", libc::MS_NOSUID, c"mode=0755")?;
    make_dir(&root.0.join("dev/net"))?;
    for node in [
        "null", "zero", "full", "random", "urandom", "tty", "fuse", "net/tun",
    ] {
        root.file(Path::new(&format!("/dev/{node}")))?;
    }
    root.filesystem(
        c"devpts",
        "/dev/pts",
        libc::MS_NOSUID | libc::MS_NOEXEC,
        c"newinstance,ptmxmode=0666,mode=620",
    )?;
    root.filesystem(
        c"tmpfs",
        "/dev/shm",
        libc::MS_NOSUID | libc::MS_NODEV,
        c"mode=1777",
    )?;
    root.filesystem(c"mqueue", "/dev/mqueue", none, c"")?;
    for (at, to) in [
        ("ptmx", "pts/ptmx"),
        ("fd", "/proc/self/fd"),
        ("stdin", "/proc/self/fd/0"),
        ("stdout", "/proc/self/fd/1"),
        ("stderr", "/proc/self/fd/2"),
    ] {
        link(to, &root.0.join("dev").join(at))?;
    }

    root.filesystem(
        c"tmpfs",
        "/tmp",
        libc::MS_NOSUID | libc::MS_NODEV,
        c"mode=1777",
    )?;
    root.filesystem(
        c"tmpfs",
        "/run",
        libc::MS_NOSUID | libc::MS_NODEV,
        c"mode=0755",
    )?;
    // /etc/resolv.conf is a link into it.
    let resolved = Path::new("/run/systemd/resolve");
    if resolved.is_dir() {
        root.bind(resolved, resolved)?;
        root.read_only("/run/systemd/resolve")?;
    }
    // Where it leads somewhere else, that one file.
    if let Ok(real) = std::fs::canonicalize("/etc/resolv.conf")
        && !["/etc", "/usr", "/run/systemd/resolve"]
            .iter()
            .any(|d| real.starts_with(d))
    {
        root.file(&real)?;
    }
    make_dir(&root.0.join("var/lib"))?;

    // The person's own folder, empty but for these.
    make_dir(&root.at(&person.home))?;
    let folder = person.folder_of(&record.id);
    root.bind(&by_fd(&from.store), &folder.join("store"))?;
    root.bind(&by_fd(&from.tmp), Path::new("/var/tmp"))?;
    root.bind(&by_fd(&from.run), &person.run_of(&record.id))?;
    for (path, fd) in from.kept.iter().chain(&from.folders) {
        root.bind(&by_fd(fd), path)?;
    }
    drop(from);

    ok("chdir", unsafe { libc::chdir(c(&root.0).as_ptr()) })?;
    ok(
        "pivot_root",
        unsafe { libc::syscall(libc::SYS_pivot_root, c".".as_ptr(), c".".as_ptr()) } as libc::c_int,
    )?;
    ok("the computer's files, let go", unsafe {
        libc::umount2(c".".as_ptr(), libc::MNT_DETACH)
    })?;
    ok("chdir", unsafe { libc::chdir(c"/".as_ptr()) })?;
    View("/".into()).read_only("/")
}

/// Podman's service, in the view. It takes the socket that the person's
/// service manager listens on, which is not in the view, so that no container
/// can put another in its place.
fn podman(person: &Person, record: &Record) -> Res<Command> {
    let id = &record.id;
    let run = person.run_of(id);
    let store = person.folder_of(id).join("store");
    let listen = std::env::var("LISTEN_FDS").map_err(|_| "no socket from the service manager")?;
    let mut command = Command::new("/usr/bin/sh");
    command
        // The socket is for the process that Podman will be.
        .args([
            "-c",
            "export LISTEN_PID=$$; exec \"$@\"",
            "sh",
            "/usr/bin/podman",
        ])
        .arg("--root")
        .arg(store.join("graph"))
        .arg("--runroot")
        .arg(run.join("containers"))
        .arg("--tmpdir")
        .arg(run.join("libpod"))
        // No session bus and no journal are in the view.
        .args([
            "--storage-driver",
            "overlay",
            "--cgroup-manager",
            "cgroupfs",
            "--events-backend",
            "file",
        ])
        .args(["system", "service", "--time=0"])
        .env_clear()
        .env("PATH", "/usr/bin:/usr/sbin:/bin:/sbin")
        .env("HOME", &person.home)
        .env("XDG_RUNTIME_DIR", &run)
        .env("XDG_CONFIG_HOME", "/tmp/config")
        .env("TMPDIR", "/var/tmp")
        .env("LISTEN_FDS", listen)
        // As `rouge-person-net podman` sets them: Podman takes this user
        // namespace for the one it would have made.
        .env("_CONTAINERS_USERNS_CONFIGURED", "done")
        .env("_CONTAINERS_ROOTLESS_UID", person.uid.to_string())
        .env(
            "_CONTAINERS_ROOTLESS_GID",
            std::env::var("_CONTAINERS_ROOTLESS_GID").unwrap_or_else(|_| person.uid.to_string()),
        );
    if Path::new(NETWORK_CONF).exists() {
        command.env("CONTAINERS_CONF_OVERRIDE", NETWORK_CONF);
    }
    Ok(command)
}

/// Puts this process in a cgroup below its unit's, which stays the top of what
/// the engine sees, so that the engine can give containers cgroups of their
/// own.
fn leave_the_top() -> Res<()> {
    let text =
        std::fs::read_to_string("/proc/self/cgroup").map_err(|e| format!("our cgroup: {e}"))?;
    let unit = text
        .lines()
        .find_map(|l| l.strip_prefix("0::/"))
        .ok_or("no cgroup of the second kind")?;
    let own = Path::new("/sys/fs/cgroup").join(unit).join("engine");
    ok("unshare the cgroups", unsafe {
        libc::unshare(libc::CLONE_NEWCGROUP)
    })?;
    make_dir(&own)?;
    std::fs::write(own.join("cgroup.procs"), "0").map_err(|e| format!("{}: {e}", own.display()))
}

/// What only the user namespace that owns the person's network may mount: a
/// sysfs that shows that network, with nothing mounted in it that could be
/// uncovered, and the unit's own cgroups.
fn kernel_files() -> Res<()> {
    let none = libc::MS_NOSUID | libc::MS_NODEV | libc::MS_NOEXEC;
    mount(Path::new("sysfs"), Path::new("/sys"), c"sysfs", none, c"")?;
    let groups = Path::new("/sys/fs/cgroup");
    mount(Path::new("cgroup2"), groups, c"cgroup2", none, c"")
}

/// Every ID of a map as itself: what a namespace below has, to have the same.
fn same_map(map: &str) -> String {
    map.lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let (inside, _, count) = (words.next()?, words.next()?, words.next()?);
            Some(format!("{inside} {inside} {count}\n"))
        })
        .collect()
}

/// Goes into a user namespace of its own with the ID map of this one. A child
/// that stays behind writes the map: only from here may more than one ID be
/// given.
fn own_user_namespace() -> Res<()> {
    let mut maps = Vec::new();
    for name in ["uid_map", "gid_map"] {
        let map = std::fs::read_to_string(format!("/proc/self/{name}"))
            .map_err(|e| format!("{name}: {e}"))?;
        maps.push((name, same_map(&map)));
    }
    let (mut here, mut there) = UnixStream::pair().map_err(|e| format!("a socket pair: {e}"))?;
    let parent = std::process::id();
    // SAFETY: there is one thread.
    let child = unsafe { libc::fork() };
    ok("fork", child)?;
    if child == 0 {
        drop(here);
        let written = there.read_exact(&mut [0]).is_ok()
            && maps
                .iter()
                .all(|(name, map)| std::fs::write(format!("/proc/{parent}/{name}"), map).is_ok());
        // SAFETY: no conditions.
        unsafe { libc::_exit(i32::from(!written)) }
    }
    drop(there);
    ok("a user namespace", unsafe {
        libc::unshare(libc::CLONE_NEWUSER)
    })?;
    here.write_all(b"u")
        .map_err(|e| format!("a socket pair: {e}"))?;
    if wait(child, None) != 0 {
        return Err("the ID map of the engine's user namespace could not be written".into());
    }
    Ok(())
}

/// Waits until `child` ends, and takes away every other process that ends,
/// saying so to `tell`.
pub fn wait(child: libc::pid_t, mut tell: Option<&mut File>) -> i32 {
    loop {
        let mut status = 0;
        let ended = unsafe { libc::waitpid(-1, &mut status, 0) };
        if ended == child {
            return if libc::WIFEXITED(status) {
                libc::WEXITSTATUS(status)
            } else {
                128 + libc::WTERMSIG(status)
            };
        }
        if ended < 0 && Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
            return 1;
        }
        if ended > 0
            && let Some(tell) = &mut tell
        {
            // A pipe that is full says it already.
            let _ = tell.write(b".");
        }
    }
}

/// Takes away what ends, until nothing is left or `limit` is over.
fn linger(limit: Duration) {
    let began = std::time::Instant::now();
    while began.elapsed() < limit {
        match unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) } {
            0 => std::thread::sleep(Duration::from_millis(20)),
            n if n > 0 => {}
            _ => return,
        }
    }
}

/// Podman's service, until it ends. What it says goes on to the journal; the
/// last line of a service that failed is why the engine did not start.
fn serve(person: &Person, record: &Record, tell: &mut File) -> Res<i32> {
    let mut service = podman(person, record)?
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("podman: {e}"))?;
    let said = BufReader::new(service.stderr.take().ok_or("no pipe")?);
    let last = Arc::new(Mutex::new(String::new()));
    let keep = Arc::clone(&last);
    let reader = std::thread::spawn(move || {
        for line in said.split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line).into_owned();
            let _ = writeln!(std::io::stderr(), "{line}");
            if let Ok(mut last) = keep.lock() {
                *last = line;
            }
        }
    });
    let code = wait(service.id() as libc::pid_t, Some(tell));
    if code == 0 {
        // It was told to end, at a sign-out as everything of the person is.
        // What it started ends with this process: it stays for as long as the
        // containers may take, and the outer process ends it sooner.
        linger(life::GRACE);
        return Ok(0);
    }
    // What it started may hold the pipe open: not waited for for long.
    for _ in 0..100 {
        if reader.is_finished() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let last = last.lock().map(|l| l.clone()).unwrap_or_default();
    Err(format!("Podman ended with {code}: {last}"))
}

/// Starts Podman's service in a view of its own, as process 1 of the engine's
/// processes: when it ends, they all do. Gives its number, and a pipe that
/// says when a process of it ended and closes when all have.
pub fn start(person: &Person, id: &str) -> Res<(libc::pid_t, File)> {
    // Anew each time: its folders may be others by now.
    let record = person.load(id)?;
    // For who asks whether they are still the record's (main.rs).
    let folders = serde_json::to_vec(&record.folders).map_err(|e| e.to_string())?;
    std::fs::write(person.view_of(id), folders).map_err(|e| format!("the view's folders: {e}"))?;
    // Opened here, as it is not in the view.
    let mut why = File::create(person.why_of(id)).map_err(|e| format!("why: {e}"))?;
    let mut ends = [0; 2];
    ok("pipe", unsafe {
        libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK)
    })?;
    // SAFETY: two descriptors that the call has just made.
    let [reading, mut telling] = ends.map(|fd| File::from(unsafe { OwnedFd::from_raw_fd(fd) }));
    let flags = libc::CLONE_NEWNS | libc::CLONE_NEWPID | libc::CLONE_NEWIPC | libc::SIGCHLD;
    // SAFETY: there is one thread, and with no stack this is a fork.
    let child = unsafe { libc::syscall(libc::SYS_clone, flags, 0, 0, 0, 0) } as libc::pid_t;
    ok("clone", child)?;
    if child != 0 {
        return Ok((child, reading));
    }
    drop(reading);
    // The outer process's own: in here SIGTERM is as it was, so that the
    // process 1 of the engine is not ended by one.
    // SAFETY: no conditions.
    unsafe { libc::signal(libc::SIGTERM, libc::SIG_DFL) };
    let served = (|| {
        ok("prctl", unsafe {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL)
        })?;
        enter(person, &record)?;
        serve(person, &record, &mut telling)
    })();
    match served {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            let _ = why.write_all(e.as_bytes());
            rouge_peer::log!("rouge-env: the engine of {id} does not start: {e}");
            std::process::exit(1)
        }
    }
}

/// Runs the engine of `id` for as long as it may. Why it did not start is left
/// for `rouge-env` to say: a person cannot read the journal.
pub fn engine(id: &str) -> Res<i32> {
    let uid = std::env::var("_CONTAINERS_ROOTLESS_UID")
        .ok()
        .and_then(|u| u.parse().ok())
        .ok_or("the engine is started through the person's network (rouge-person-net podman)")?;
    let person = Person::of(uid)?;
    let _ = std::fs::remove_file(person.why_of(id));
    let done = (|| {
        person.load(id)?;
        leave_the_top()?;
        ok("unshare", unsafe { libc::unshare(libc::CLONE_NEWNS) })?;
        ok("mount", unsafe {
            libc::mount(
                std::ptr::null(),
                c"/".as_ptr(),
                std::ptr::null(),
                libc::MS_REC | libc::MS_PRIVATE,
                std::ptr::null(),
            )
        })?;
        kernel_files()?;
        own_user_namespace()?;
        life::live(&person, id)
    })();
    if let Err(e) = &done {
        let _ = std::fs::write(person.why_of(id), e);
        crate::link::changed(&person);
    }
    done.map_err(|e| format!("the engine of {id} does not start: {e}"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_namespace_below_has_every_id_as_itself() {
        let map = "         0       1000          1\n         1     100000      65536\n";
        assert_eq!(super::same_map(map), "0 0 1\n1 1 65536\n");
    }
}
