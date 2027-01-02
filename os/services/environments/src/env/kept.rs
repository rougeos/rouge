//! What of an environment is kept outside its containers (T3153): the home of
//! the user that commands run as, and `/home/linuxbrew`, as the folders `home`
//! and `brew` of the folder `kept` beside the record.
//!
//! That `kept` is there is the word that it is the truth: it is never emptied,
//! replaced or removed but with the environment. Without it the container is
//! the truth, and `kept.new` is filled from an image by `cp -a` in a container
//! of it, so that nothing of an image is followed on the computer, then renamed
//! to `kept`. The engine's view has whichever of the two is to be written at
//! `home` and `brew` (view.rs), and a rename does not move a mount, so the
//! engine need not start again. Nothing here is read, listed or followed by the
//! service once it is filled.

use crate::record::{Person, Record, Res, by_fd, open_directory};
use crate::{PERSON_NET, client, link};
use std::ffi::{CString, OsStr};
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Homebrew's folder in a container.
pub const BREW: &str = "/home/linuxbrew";
/// The main container's label where it was made with the two.
pub const LABEL: &str = "rouge.kept";
const KEPT: &str = "kept";
const NEW: &str = "kept.new";
/// The image has no `cp`. Lost, it costs one more try.
const NOT_KEPT: &str = "not-kept";
/// The folders, with their modes: Homebrew's can be passed through by others.
pub const FOLDERS: [(&str, u32); 2] = [("home", 0o700), ("brew", 0o755)];
/// The container that fills them.
const FILL: &str = "rouge-fill";
/// In `kept.new`, which no container is given: the word of the `empty` asked for now.
const TURN: &str = "turn";
/// How long the copy may take, and how long `keep` waits for an `empty`.
const COPYING: Duration = Duration::from_secs(15 * 60);
const EMPTYING: Duration = Duration::from_secs(10);
/// `$1`: the home. 127: the image has no `cp`.
const COPY: &str = "command -v cp >/dev/null || exit 127
[ ! -d \"$1\" ] || cp -a \"$1/.\" /run/rouge-fill/home/ || exit 1
[ ! -d /home/linuxbrew ] || cp -a /home/linuxbrew/. /run/rouge-fill/brew/ || exit 1";

/// For the engine's test alone: ends this process where the file
/// `rouge-env-cut` of the runtime folder names `point`, as a power cut would
/// end it; or holds it there while the file says `hold POINT`. Not in the
/// program that ships (the feature `cuts`).
pub fn cut(point: &str) {
    #[cfg(feature = "cuts")]
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        let said = || std::fs::read_to_string(Path::new(&runtime).join("rouge-env-cut")).unwrap_or_default();
        if said() == point {
            // SAFETY: no conditions.
            unsafe { libc::_exit(86) }
        }
        while said() == format!("hold {point}") {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    let _ = point;
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Kept {
    /// `kept` is the truth.
    Yes,
    /// The image has no `cp`: everything stays in the container.
    No,
    NotYet,
}

/// Only what is not there is "not yet": what cannot be looked at, or is no
/// folder, is an error, as "not yet" lets the container be copied over it.
pub fn state(person: &Person, id: &str) -> Res<Kept> {
    let folder = person.folder_of(id);
    let found = |name: &str| {
        let path = folder.join(name);
        match std::fs::symlink_metadata(&path) {
            Ok(found) => Ok(Some(found)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    };
    match found(KEPT)? {
        Some(kept) if kept.is_dir() => Ok(Kept::Yes),
        Some(_) => Err(format!("{}: no folder", folder.join(KEPT).display())),
        None if found(NOT_KEPT)?.is_some() => Ok(Kept::No),
        None => Ok(Kept::NotYet),
    }
}

/// A folder with exactly this mode, whatever the umask is, if it is not there.
fn make(path: &Path, mode: u32) -> std::io::Result<()> {
    match std::fs::DirBuilder::new().mode(mode).create(path) {
        Ok(()) => std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}

/// For the engine's view, made where they are not there and opened through no
/// link: where to find what is written at `home` and `brew` there. Nothing is
/// removed. Runs in the person's user namespace.
pub fn sources(person: &Person, id: &str) -> Res<Vec<(PathBuf, OwnedFd)>> {
    let within = match state(person, id)? {
        Kept::Yes => KEPT,
        Kept::NotYet => NEW,
        Kept::No => return Ok(Vec::new()),
    };
    let folder = person.folder_of(id);
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    let own = open_directory(&folder).map_err(failed)?;
    make(&by_fd(&own).join(within), 0o700).map_err(failed)?;
    FOLDERS
        .iter()
        .map(|&(name, mode)| {
            make(&by_fd(&own).join(within).join(name), mode).map_err(failed)?;
            let opened = open_directory(&folder.join(within).join(name)).map_err(failed)?;
            Ok((folder.join(name), opened))
        })
        .collect()
}

/// `rouge-env empty ID WORD`, in the person's user namespace: empties what is in
/// `kept.new`, before it is filled. Its folders stay, as the view has them.
/// Nothing without its word: one whose asker was killed may come late.
pub fn empty(person: &Person, id: &str, word: &str) -> Res<()> {
    let folder = person.folder_of(id).join(NEW);
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    // Not `open_directory`: what it gives cannot be locked.
    let new = match open_here(&folder) {
        Ok(new) => File::from(new),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(failed(e)),
    };
    // Not while `keep` renames it, and not once it has: what is held must
    // still have the name.
    lock(&new, 0).map_err(failed)?;
    let (held, named) = (new.metadata().map_err(failed)?, std::fs::symlink_metadata(&folder));
    if !named.is_ok_and(|n| (n.dev(), n.ino()) == (held.dev(), held.ino())) {
        return Ok(());
    }
    let new = OwnedFd::from(new);
    if !std::fs::read_to_string(by_fd(&new).join(TURN)).is_ok_and(|said| said == word) {
        return Ok(());
    }
    for (name, _) in FOLDERS {
        match open_below(&new, OsStr::new(name)) {
            Ok(inner) => empty_folder(&inner).map_err(failed)?,
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(failed(e)),
        }
    }
    Ok(())
}

fn lock(folder: &File, how: libc::c_int) -> std::io::Result<()> {
    // SAFETY: a descriptor that is open.
    match unsafe { libc::flock(folder.as_raw_fd(), libc::LOCK_EX | how) } {
        0 => Ok(()),
        _ => Err(std::io::Error::last_os_error()),
    }
}

/// `empty`, from outside the person's user namespace, after a fill container
/// that a command which was killed left running, and would go on writing.
pub fn clear(person: &Person, id: &str) -> Res<()> {
    let mut gone = client(person, id);
    gone.args(["rm", "--force", "--ignore", "--time=0", FILL]);
    crate::ask(gone, "podman rm")?;
    empty_by_command(person, id)
}

fn empty_by_command(person: &Person, id: &str) -> Res<()> {
    let own = std::env::current_exe().map_err(|e| format!("our own path: {e}"))?;
    let (turn, word) = (person.folder_of(id).join(NEW).join(TURN), crate::record::new_id()?);
    match std::fs::write(&turn, &word) {
        // No `kept.new`: nothing to empty.
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        written => written.map_err(|e| format!("{}: {e}", turn.display()))?,
    }
    let emptied = Command::new(PERSON_NET).arg("podman").arg(own).args(["empty", id, &word]).stdin(Stdio::null()).status();
    let _ = std::fs::remove_file(&turn);
    if !emptied.map_err(|e| format!("{PERSON_NET}: {e}"))?.success() {
        return Err("kept.new could not be emptied".into());
    }
    Ok(())
}

/// `kept.new` takes the name `kept`, on the disk and not only in memory: from
/// here on the containers it was filled from are thrown away. Never over what
/// is there.
fn keep(folder: &Path) -> std::io::Result<()> {
    let held = File::open(folder)?;
    // An `empty` that still runs is waited for, but not for ever.
    let new = File::open(folder.join(NEW))?;
    let until = Instant::now() + EMPTYING;
    while let Err(e) = lock(&new, libc::LOCK_NB) {
        if e.kind() != ErrorKind::WouldBlock || Instant::now() >= until {
            return Err(e);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // SAFETY: a descriptor that is open.
    if unsafe { libc::syncfs(held.as_raw_fd()) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let [new, kept] = [NEW, KEPT].map(|name| CString::new(folder.join(name).as_os_str().as_bytes()));
    let (new, kept) = (new?, kept?);
    // SAFETY: two texts that live through the call.
    let renamed = unsafe { libc::renameat2(libc::AT_FDCWD, new.as_ptr(), libc::AT_FDCWD, kept.as_ptr(), libc::RENAME_NOREPLACE) };
    if renamed < 0 {
        return Err(std::io::Error::last_os_error());
    }
    cut("renamed");
    held.sync_all()
}

/// That the name `kept` is on the disk, before a container goes that it was
/// filled from.
pub fn settle(person: &Person, id: &str) -> Res<()> {
    let folder = person.folder_of(id);
    File::open(&folder).and_then(|f| f.sync_all()).map_err(|e| format!("{}: {e}", folder.display()))
}

/// The end of what is read from `from`: no more than a few lines are held.
fn tail(mut from: impl Read) -> String {
    let (mut last, mut some) = (Vec::new(), [0; 4096]);
    while let Ok(n @ 1..) = from.read(&mut some) {
        last.extend_from_slice(&some[..n]);
        last.drain(..last.len().saturating_sub(some.len()));
    }
    String::from_utf8_lossy(&last).into_owned()
}

fn copy_limit() -> Duration {
    #[cfg(feature = "cuts")]
    if let Some(seconds) = std::env::var("ROUGE_ENV_COPY_LIMIT").ok().and_then(|s| s.parse().ok()) {
        return Duration::from_secs(seconds);
    }
    COPYING
}

/// Everything stays in the container, and what was copied goes.
fn not_kept(folder: &Path, person: &Person, id: &str) -> std::io::Result<()> {
    let _ = empty_by_command(person, id);
    for (name, _) in FOLDERS {
        let _ = std::fs::remove_dir(folder.join(NEW).join(name));
    }
    let _ = std::fs::remove_dir(folder.join(NEW));
    std::fs::write(folder.join(NOT_KEPT), "")
}

/// Fills `kept` from `image`. `Err`: not done, and the container is still the
/// truth. With the environment's lock and a running engine.
pub fn fill(person: &Person, record: &Record, image: &str) -> Res<()> {
    let id = &record.id;
    let folder = person.folder_of(id);
    let mut run = client(person, id);
    run.args(["run", "--rm", "--name", FILL, "--user=0:0", "--network=none", "--pull=missing", "--log-driver=none"]);
    for (name, _) in FOLDERS {
        run.arg("-v").arg(format!("{}:/run/rouge-fill/{name}", folder.join(name).display()));
    }
    run.args(["--entrypoint", "sh", image, "-c", COPY, "sh"]).arg(&record.home);
    run.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    let mut copying = run.spawn().map_err(|e| format!("podman: {e}"))?;
    cut("copying");
    let said = copying.stderr.take().map(|from| std::thread::spawn(move || tail(from)));
    let until = Instant::now() + copy_limit();
    let status = loop {
        match copying.try_wait().map_err(|e| format!("podman: {e}"))? {
            Some(status) => break Some(status),
            None if Instant::now() >= until => break None,
            None => std::thread::sleep(Duration::from_millis(100)),
        }
    };
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    // The image's home is another one where its user is not root.
    let is_of_another = || -> Res<bool> {
        let mut inspect = client(person, id);
        inspect.args(["image", "inspect", "--format", "{{.Config.User}}", image]);
        let user = crate::ask(inspect, "podman inspect")?;
        Ok(!matches!(user.split(':').next(), Some("" | "0" | "root")))
    };
    match status.map(|s| s.code()) {
        Some(Some(0)) if !is_of_another()? => {}
        Some(Some(0 | 127)) => return not_kept(&folder, person, id).map_err(failed),
        Some(_) => {
            // A copy that did not fit is not left to take the room.
            let _ = empty_by_command(person, id);
            let said = said.and_then(|t| t.join().ok()).unwrap_or_default();
            return Err(format!("the home was not copied: {}", said.trim()));
        }
        None => {
            rouge_peer::log!("rouge-env: {id}: the copy of the home did not end");
            clear(person, id)?;
            let _ = copying.kill();
            let _ = copying.wait();
            return not_kept(&folder, person, id).map_err(failed);
        }
    }
    cut("copied");
    keep(&folder).map_err(failed)?;
    link::changed(person);
    Ok(())
}

/// Removes what is at `path`, whatever it is; nothing where nothing is. No
/// link is followed, and no depth is too great: folders are moved up to the top
/// and emptied there, so that no more than two are open at a time. What the
/// path leads through must be ours.
pub fn remove_tree(path: &Path) -> std::io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
        Ok(found) if !found.is_dir() => std::fs::remove_file(path),
        Ok(_) => {
            empty_folder(&open_here(path)?)?;
            std::fs::remove_dir(path)
        }
    }
}

/// A folder that is open, or an error where `path` is a link or no folder.
pub fn open_here(path: &Path) -> std::io::Result<OwnedFd> {
    let options = libc::O_DIRECTORY | libc::O_NOFOLLOW;
    std::fs::OpenOptions::new().read(true).custom_flags(options).open(path).map(OwnedFd::from)
}

/// The folder `name` of the open folder `above`: no link, and nothing that
/// another filesystem is mounted on (a btrfs subvolume is no mount).
fn open_below(above: &OwnedFd, name: &OsStr) -> std::io::Result<OwnedFd> {
    let name = CString::new(name.as_bytes())?;
    // SAFETY: zeroed asks for nothing.
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    how.flags = (libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) as u64;
    how.resolve = libc::RESOLVE_NO_XDEV | libc::RESOLVE_NO_SYMLINKS;
    // SAFETY: a text and a structure of the size said, both live through it.
    let fd = unsafe { libc::syscall(libc::SYS_openat2, above.as_raw_fd(), name.as_ptr(), &how, size_of::<libc::open_how>()) };
    match i32::try_from(fd) {
        // SAFETY: a descriptor that the call has just made.
        Ok(fd @ 0..) => Ok(unsafe { OwnedFd::from_raw_fd(fd) }),
        _ => Err(std::io::Error::last_os_error()),
    }
}

/// `remove_tree` of all that is in the open folder `top`.
fn empty_folder(top: &OwnedFd) -> std::io::Result<()> {
    let mut moved: u64 = 0;
    loop {
        let mut is_empty = true;
        for entry in std::fs::read_dir(by_fd(top))? {
            let entry = entry?;
            is_empty = false;
            if !entry.file_type()?.is_dir() {
                std::fs::remove_file(entry.path())?;
                continue;
            }
            let folder = match open_below(top, &entry.file_name()) {
                // Listed before it was removed or renamed here.
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                other => other?,
            };
            for inner in std::fs::read_dir(by_fd(&folder))? {
                let inner = inner?;
                if !inner.file_type()?.is_dir() {
                    std::fs::remove_file(inner.path())?;
                    continue;
                }
                loop {
                    moved += 1;
                    match std::fs::rename(inner.path(), by_fd(top).join(format!(".gone-{moved}"))) {
                        // Taken by a name of the person's: an empty folder is
                        // replaced, which was to go anyway.
                        Err(e) if matches!(e.raw_os_error(), Some(libc::ENOTEMPTY | libc::EEXIST | libc::ENOTDIR)) => {}
                        // Another subvolume, a mount, or a folder that may not
                        // be moved: emptied where it is; a mount is refused.
                        Err(e) if matches!(e.raw_os_error(), Some(libc::EXDEV | libc::EACCES | libc::EBUSY)) => {
                            empty_folder(&open_below(&folder, &inner.file_name())?)?;
                            std::fs::remove_dir(inner.path())?;
                            break;
                        }
                        done => {
                            done?;
                            break;
                        }
                    }
                }
            }
            match std::fs::remove_dir(entry.path()) {
                // Something was passed over while it changed: the next round.
                Err(e) if matches!(e.raw_os_error(), Some(libc::ENOTEMPTY | libc::ENOENT)) => {}
                done => done?,
            }
        }
        if is_empty {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::new_id;

    fn folder() -> PathBuf {
        let top = std::env::temp_dir().join(format!("rouge-env-kept-{}", new_id().unwrap()));
        std::fs::create_dir_all(&top).unwrap();
        top
    }

    #[test]
    fn a_tree_goes_however_deep_and_no_link_is_followed() {
        let top = folder();
        std::fs::create_dir_all(top.join("outside/kept")).unwrap();
        let tree = top.join("tree");
        std::fs::create_dir(&tree).unwrap();
        // Deeper than a path may be long, and than files may be open.
        let mut held = open_here(&tree).unwrap();
        for _ in 0..5000 {
            std::fs::create_dir(by_fd(&held).join("d")).unwrap();
            held = open_here(&by_fd(&held).join("d")).unwrap();
        }
        std::fs::write(by_fd(&held).join("f"), "x").unwrap();
        drop(held);
        // The names that a folder moved up takes.
        std::fs::create_dir_all(tree.join(".gone-1/in")).unwrap();
        std::fs::write(tree.join(".gone-2"), "x").unwrap();
        std::fs::create_dir_all(tree.join("a/b/c")).unwrap();
        std::os::unix::fs::symlink(top.join("outside"), tree.join("a/out")).unwrap();
        std::os::unix::fs::symlink(top.join("outside"), tree.join("a/b/c/out")).unwrap();
        remove_tree(&tree).unwrap();
        assert!(!tree.exists() && top.join("outside/kept").is_dir());
        // A link in its place goes itself.
        std::os::unix::fs::symlink(top.join("outside"), &tree).unwrap();
        remove_tree(&tree).unwrap();
        assert!(std::fs::symlink_metadata(&tree).is_err() && top.join("outside/kept").is_dir());
        remove_tree(&tree).unwrap();
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn what_is_kept_is_never_taken_for_not_yet_and_never_emptied() {
        let top = folder();
        let person = Person { uid: 0, home: top.clone(), runtime: top.clone() };
        let id = new_id().unwrap();
        let own = person.folder_of(&id);
        std::fs::create_dir_all(&own).unwrap();
        assert_eq!(state(&person, &id), Ok(Kept::NotYet));
        // What an earlier try left stays where it is filled.
        assert_eq!(sources(&person, &id).unwrap().len(), 2);
        std::fs::write(own.join("kept.new/home/half"), "x").unwrap();
        std::fs::write(own.join(NOT_KEPT), "").unwrap();
        assert_eq!(state(&person, &id), Ok(Kept::No));
        std::fs::remove_file(own.join(NOT_KEPT)).unwrap();
        keep(&own).unwrap();
        // Kept wins over the other word, and over a try that is there again.
        std::fs::write(own.join(NOT_KEPT), "").unwrap();
        std::fs::create_dir_all(own.join("kept.new/home")).unwrap();
        assert_eq!(state(&person, &id), Ok(Kept::Yes));
        assert!(keep(&own).is_err());
        std::fs::write(own.join("kept.new/home/again"), "x").unwrap();
        // Without the word of now, and with an older one: nothing.
        empty(&person, &id, "now").unwrap();
        std::fs::write(own.join("kept.new/turn"), "now").unwrap();
        empty(&person, &id, "older").unwrap();
        assert!(own.join("kept.new/home/again").exists());
        empty(&person, &id, "now").unwrap();
        assert!(own.join("kept.new/home").is_dir() && !own.join("kept.new/home/again").exists());
        std::fs::remove_dir(own.join("kept/brew")).unwrap();
        assert_eq!(sources(&person, &id).unwrap().len(), 2);
        assert!(own.join("kept/home/half").is_file() && own.join("kept/brew").is_dir());
        // No folder in its place: an error, and nothing goes.
        std::fs::rename(own.join(KEPT), own.join("aside")).unwrap();
        std::os::unix::fs::symlink(own.join("aside"), own.join(KEPT)).unwrap();
        assert!(state(&person, &id).is_err() && sources(&person, &id).is_err());
        std::fs::remove_file(own.join(KEPT)).unwrap();
        std::fs::write(own.join(KEPT), "x").unwrap();
        assert!(state(&person, &id).is_err() && sources(&person, &id).is_err());
        assert!(own.join("aside/home/half").is_file());
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn emptying_and_renaming_do_not_cross() {
        let top = folder();
        let person = Person { uid: 0, home: top.clone(), runtime: top.clone() };
        let id = new_id().unwrap();
        let own = person.folder_of(&id);
        std::fs::create_dir_all(own.join("kept.new/home")).unwrap();
        std::fs::write(own.join("kept.new/home/copied"), "x").unwrap();
        std::fs::write(own.join("kept.new/turn"), "now").unwrap();
        // What `keep` holds while it renames.
        let held = File::from(open_here(&own.join(NEW)).unwrap());
        lock(&held, 0).unwrap();
        let other = Person { uid: 0, home: top.clone(), runtime: top.clone() };
        let emptying = std::thread::spawn({
            let id = id.clone();
            move || empty(&other, &id, "now")
        });
        std::thread::sleep(Duration::from_millis(300));
        assert!(!emptying.is_finished() && own.join("kept.new/home/copied").exists());
        // Renamed meanwhile, and a new try made: what was held has another name.
        std::fs::rename(own.join(NEW), own.join(KEPT)).unwrap();
        drop(held);
        emptying.join().unwrap().unwrap();
        assert!(own.join("kept/home/copied").is_file());
        std::fs::remove_dir_all(top).unwrap();
    }
}
