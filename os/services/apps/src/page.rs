//! `/usr/libexec/rouge-apps/settings-page APP-ID COMMIT` (os/docs/apps-service.md,
//! "Settings of our own apps"): runs the one command of an app's settings
//! page, `/app/bin/settings-page`, of the copy that an ordinary start would
//! take, in a sandbox that holds nothing of the person's but the app's `data`
//! folder. Settings holds its two pipes; nothing of them is read here. It is
//! rouge-apps under another name, so that one rule says which copy and whether
//! it is ours.

use crate::apps::Apps;
use crate::description::{self, open_beneath};
use crate::wire::{is_app_id, Reason};
use std::fs::{File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::os::unix::net::UnixStream;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const BAD_WORDS: u8 = 64;
const ANOTHER_BUILD: u8 = 65;
const NO_PAGE: u8 = 66;
const OPEN: u8 = 67;
const NOT_STARTED: u8 = 69;

/// How long the start that only makes the app's folder may take.
const MAKE_TIME: Duration = Duration::from_secs(10);
/// Where Flatpak finds the two descriptors: far from those that the start of a
/// process uses itself.
const DATA_FD: RawFd = 100;
const STARTED_FD: RawFd = 101;
/// What `flatpak run` is given of the session: what it needs itself, and the
/// language. Of these the page is not given the first three.
const NOT_FOR_THE_PAGE: [&str; 3] = ["DBUS_SESSION_BUS_ADDRESS", "FLATPAK_USER_DIR", "FLATPAK_APP_DATA_DIR"];
const PASSED: [&str; 4] = ["HOME", "XDG_RUNTIME_DIR", "LANG", "LANGUAGE"];

/// The exit code.
pub fn work(words: &[String]) -> u8 {
    match run(words) {
        Ok(code) => code,
        Err((code, why)) => {
            rouge_peer::log!("settings-page: {why}");
            code
        }
    }
}

type Refusal = (u8, String);

fn run(words: &[String]) -> Result<u8, Refusal> {
    let is_commit = |c: &str| c.len() == 64 && c.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    let [id, commit] = words else { return Err((BAD_WORDS, "it takes an app's id and a build's commit".into())) };
    if !is_app_id(id) || !is_commit(commit) {
        return Err((BAD_WORDS, "that is no app's id with a build's commit".into()));
    }
    // From here on all that is said is the app's, in the journal.
    journal(id);
    let not = |why: String| (NOT_STARTED, why);
    let folder = |variable: &str| {
        let folder = std::env::var_os(variable).map(PathBuf::from).filter(|p| p.is_absolute());
        folder.ok_or_else(|| (NOT_STARTED, format!("{variable} does not name a folder")))
    };
    let (home, session) = (folder("HOME")?, folder("XDG_RUNTIME_DIR")?);
    let apps = Apps::of_account(folder("FLATPAK_USER_DIR")?, &session.join("rouge-apps"));
    let page = apps.page(id).map_err(|reason| match reason {
        Reason::UnknownApp => (NO_PAGE, format!("{id} is not installed")),
        _ => not(format!("{id}: the apps cannot be read")),
    })?;
    let page = page.ok_or_else(|| (NO_PAGE, format!("{id} is not an app of ours")))?;
    if page.commit != *commit {
        return Err((ANOTHER_BUILD, format!("{id}: a start now would take another build")));
    }
    match description::read(&page.build, false) {
        Some(Ok(_)) => {}
        Some(Err(e)) => return Err((NO_PAGE, format!("{id}: its description cannot be used: {}: {}", e.word, e.why.escape_debug()))),
        None => return Err((NO_PAGE, format!("{id} describes no settings"))),
    }
    if page.build.join("files/bin/settings-page").symlink_metadata().is_err() {
        return Err(not(format!("{id} has no /app/bin/settings-page")));
    }

    // Held for as long as this process lives, and by no other: the kernel lets
    // go of it however this ends.
    let _lock = lock(&session.join("rouge-apps/pages"), id)?;

    let start = |command: &str| {
        let mut flatpak = Command::new("/usr/bin/flatpak");
        flatpak.env_clear().env("PATH", "/usr/bin");
        let passed = std::env::vars_os().filter(|(name, _)| {
            name.to_str().is_some_and(|n| PASSED.contains(&n) || NOT_FOR_THE_PAGE.contains(&n) || n.starts_with("LC_"))
        });
        flatpak.envs(passed);
        let mut template = home.join("apps").into_os_string();
        template.push("/{id}");
        flatpak.env("FLATPAK_APP_DATA_DIR", template);
        // A sandbox with nothing; `--running-copy`: nothing that the person
        // could be asked about is given, and they are not asked.
        flatpak.args(["run", "--sandbox", "--die-with-parent", "--running-copy=settings-page"]);
        flatpak.arg(format!("--arch={}", page.arch)).arg(format!("--branch={}", page.branch)).arg(format!("--commit={commit}"));
        flatpak.arg(format!("--command={command}"));
        flatpak
    };

    let data = match data_folder(&home, id).map_err(not)? {
        Some(data) => data,
        None => {
            // Flatpak makes an app's folder at each start, and nothing else
            // does: a start of the runtime's `true`, which runs nothing of the
            // app's.
            let mut empty = start("/usr/bin/true");
            empty.arg(id).stdin(Stdio::null()).stdout(Stdio::null());
            let mut child = spawn(empty, Vec::new()).map_err(|e| not(format!("flatpak: {e}")))?;
            let made = wait_until(&mut child, Instant::now() + MAKE_TIME).map_err(|e| not(format!("flatpak: {e}")))?;
            if !made.is_some_and(|s| s.success()) {
                return Err(not(format!("{id}: its folder was not made: {made:?}")));
            }
            data_folder(&home, id).map_err(not)?.ok_or_else(|| not(format!("{id} has no data folder")))?
        }
    };

    let (mut started, tell) = pipe().map_err(|e| not(format!("a pipe: {e}")))?;
    let path = home.join("apps").join(id).join("data");
    let mut real = start("/app/bin/settings-page");
    for name in NOT_FOR_THE_PAGE {
        real.arg(format!("--unset-env={name}"));
    }
    let mut variable = std::ffi::OsString::from("--env=XDG_DATA_HOME=");
    variable.push(&path);
    real.arg(variable);
    real.arg(format!("--bind-fd={DATA_FD}")).arg(format!("--instance-id-fd={STARTED_FD}")).arg(id);
    let mut child = spawn(real, vec![(data.into(), DATA_FD), (tell, STARTED_FD)]).map_err(|e| not(format!("flatpak: {e}")))?;
    let end = child.wait().map_err(|e| not(format!("flatpak: {e}")))?;
    // Flatpak tells the sandbox's number just before it makes it. Without one
    // the end is Flatpak's and not the page's.
    let mut word = [0u8; 1];
    if !matches!(started.read(&mut word), Ok(1)) {
        return Err(not(format!("{id}: the sandbox was not made: {end:?}")));
    }
    Ok(code(end))
}

fn code(end: ExitStatus) -> u8 {
    end.code().or_else(|| end.signal().map(|s| 128 + s)).and_then(|c| u8::try_from(c).ok()).unwrap_or(NOT_STARTED)
}

/// A process that ends when this one does, with no open file of ours but the
/// three standard ones and those that are named, each at its number. Called on
/// the thread that waits for it: the kernel's signal is of the thread.
fn spawn(mut command: Command, files: Vec<(OwnedFd, RawFd)>) -> std::io::Result<Child> {
    let this = std::process::id();
    let moved: Vec<(RawFd, RawFd)> = files.iter().map(|(file, at)| (file.as_raw_fd(), *at)).collect();
    // SAFETY: between the fork and the start only calls of the kernel's, on
    // numbers; the files live until the start is over.
    unsafe {
        command.pre_exec(move || {
            let ok = |r: i32| if r < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) };
            ok(libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL))?;
            // It ended before the line above.
            if libc::getppid() as u32 != this {
                return Err(std::io::ErrorKind::Other.into());
            }
            ok(libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, libc::CLOSE_RANGE_CLOEXEC) as i32)?;
            for (from, at) in &moved {
                ok(libc::dup2(*from, *at))?;
            }
            Ok(())
        });
    }
    command.spawn()
}

/// None when it did not end in time, and was ended.
fn wait_until(child: &mut Child, end: Instant) -> std::io::Result<Option<ExitStatus>> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if Instant::now() >= end {
            child.kill()?;
            child.wait()?;
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Reading without a wait, and writing.
fn pipe() -> std::io::Result<(File, OwnedFd)> {
    let mut ends = [0; 2];
    // SAFETY: room for the two numbers; each descriptor is new and ours.
    unsafe {
        if libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) != 0 || libc::fcntl(ends[0], libc::F_SETFL, libc::O_NONBLOCK) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok((File::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])))
    }
}

fn lock(folder: &Path, id: &str) -> Result<File, Refusal> {
    let not = |e: std::io::Error| (NOT_STARTED, format!("the lock: {e}"));
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(folder).map_err(not)?;
    let file = OpenOptions::new().create(true).truncate(false).write(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(folder.join(id)).map_err(not)?;
    // SAFETY: an open file and two flags.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        let e = std::io::Error::last_os_error();
        return Err(if e.kind() == std::io::ErrorKind::WouldBlock { (OPEN, format!("a page of {id} is open")) } else { not(e) });
    }
    Ok(file)
}

/// `~/apps/<id>/data`, opened from `~/apps` down with no link followed and no
/// mount crossed: the app can write in its own folder, and what is given to
/// the sandbox must be that folder and the person's own. None when it is not
/// there.
fn data_folder(home: &Path, id: &str) -> Result<Option<File>, String> {
    let path = || format!("{}/apps/{id}/data", home.display());
    let flags = libc::O_PATH | libc::O_DIRECTORY;
    let apps = OpenOptions::new().read(true).custom_flags(flags | libc::O_NOFOLLOW).open(home.join("apps"));
    let folder = apps.and_then(|apps| open_beneath(&apps, &format!("{id}/data"), flags, libc::RESOLVE_NO_XDEV));
    let folder = match folder {
        Ok(folder) => folder,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{} is not given: {e}", path())),
    };
    let owner = folder.metadata().map_err(|e| format!("{}: {e}", path()))?.uid();
    // SAFETY: a call with no memory of ours, which cannot fail.
    if owner != unsafe { libc::getuid() } {
        return Err(format!("{} is not given: it is not the person's", path()));
    }
    Ok(Some(folder))
}

/// Standard error goes to the journal under the app's id, by the journal's own
/// socket (`sd_journal_stream_fd`). Without it, it stays where it was.
fn journal(id: &str) {
    let to = || -> std::io::Result<()> {
        let mut stream = UnixStream::connect("/run/systemd/journal/stdout")?;
        // The name, no unit, the priority (information), and four switches.
        stream.write_all(format!("{id}\n\n6\n0\n0\n0\n0\n").as_bytes())?;
        stream.shutdown(std::net::Shutdown::Read)?;
        // SAFETY: two open descriptors.
        match unsafe { libc::dup2(stream.as_raw_fd(), 2) } {
            2 => Ok(()),
            _ => Err(std::io::Error::last_os_error()),
        }
    };
    if let Err(e) = to() {
        rouge_peer::log!("settings-page: the journal: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn words_that_are_none() {
        let commit = "a".repeat(64);
        for words in [&[][..], &["a.b.C"], &["a.b.C", "x"], &["../x", &commit], &["a.b.C", &commit, "x"], &["a.b.C", &"A".repeat(64)]] {
            let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
            assert_eq!(work(&words), BAD_WORDS, "{words:?}");
        }
    }

    #[test]
    fn only_the_apps_own_folder_is_opened() {
        let dir = std::env::temp_dir().join(format!("rouge-apps-page-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let home = dir.join("home");
        let there = || data_folder(&home, "a.b.C").map(|f| f.is_some());
        assert_eq!(there(), Ok(false), "no ~/apps");
        std::fs::create_dir_all(home.join("apps/a.b.C")).unwrap();
        assert_eq!(there(), Ok(false), "never started");
        std::fs::create_dir(home.join("apps/a.b.C/data")).unwrap();
        assert_eq!(there(), Ok(true));
        // A link is refused, in the place of the folder and of the app's.
        std::fs::create_dir_all(dir.join("else/data")).unwrap();
        std::fs::remove_dir(home.join("apps/a.b.C/data")).unwrap();
        symlink(dir.join("else"), home.join("apps/a.b.C/data")).unwrap();
        assert!(there().is_err());
        std::fs::remove_dir_all(home.join("apps/a.b.C")).unwrap();
        symlink(dir.join("else"), home.join("apps/a.b.C")).unwrap();
        assert!(there().is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn one_page_at_a_time() {
        let dir = std::env::temp_dir().join(format!("rouge-apps-page-lock-{}", std::process::id()));
        let first = lock(&dir, "a.b.C").unwrap();
        assert_eq!(lock(&dir, "a.b.C").unwrap_err().0, OPEN);
        lock(&dir, "a.b.D").unwrap();
        drop(first);
        // The file stays, and holds nothing.
        lock(&dir, "a.b.C").unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
