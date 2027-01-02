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
use std::ffi::CString;
use std::fs::File;
use std::io::ErrorKind;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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

/// `rouge-env empty ID`, in the person's user namespace: empties what is in
/// `kept.new`, before it is filled. Its folders stay, as the view has them.
pub fn empty(person: &Person, id: &str) -> Res<()> {
    let folder = person.folder_of(id).join(NEW);
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    let new = match open_directory(&folder) {
        Ok(new) => new,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(failed(e)),
    };
    for (name, _) in FOLDERS {
        match empty_folder(&by_fd(&new).join(name)) {
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            done => done.map_err(failed)?,
        }
    }
    Ok(())
}

/// `empty`, from outside the person's user namespace.
fn empty_by_command(id: &str) -> Res<()> {
    let own = std::env::current_exe().map_err(|e| format!("our own path: {e}"))?;
    let emptied = Command::new(PERSON_NET).arg("podman").arg(own).args(["empty", id]).stdin(Stdio::null()).status();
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

/// Fills `kept` from `image`. `Err`: not done, and the container is still the
/// truth. With the environment's lock and a running engine.
pub fn fill(person: &Person, record: &Record, image: &str) -> Res<()> {
    let id = &record.id;
    // One that a command which was killed left running would go on writing.
    let mut gone = client(person, id);
    gone.args(["rm", "--force", "--ignore", "--time=0", FILL]);
    crate::ask(gone, "podman rm")?;
    empty_by_command(id)?;
    let folder = person.folder_of(id);
    let mut run = client(person, id);
    run.args(["run", "--rm", "--name", FILL, "--user=0:0", "--network=none", "--pull=missing", "--log-driver=none"]);
    for (name, _) in FOLDERS {
        run.arg("-v").arg(format!("{}:/run/rouge-fill/{name}", folder.join(name).display()));
    }
    run.args(["--entrypoint", "sh", image, "-c", COPY, "sh"]).arg(&record.home);
    run.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    let copying = run.spawn().map_err(|e| format!("podman: {e}"))?;
    cut("copying");
    let done = copying.wait_with_output().map_err(|e| format!("podman: {e}"))?;
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    match done.status.code() {
        Some(0) => {}
        Some(127) => {
            for (name, _) in FOLDERS {
                let _ = std::fs::remove_dir(folder.join(NEW).join(name));
            }
            let _ = std::fs::remove_dir(folder.join(NEW));
            return std::fs::write(folder.join(NOT_KEPT), "").map_err(failed);
        }
        _ => {
            // A copy that did not fit is not left to take the room.
            let _ = empty_by_command(id);
            return Err(format!("the home was not copied: {}", String::from_utf8_lossy(&done.stderr).trim()));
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
            empty_folder(path)?;
            std::fs::remove_dir(path)
        }
    }
}

/// A folder that is open, or an error where `path` is a link or no folder.
fn open_here(path: &Path) -> std::io::Result<OwnedFd> {
    let options = libc::O_DIRECTORY | libc::O_NOFOLLOW;
    std::fs::OpenOptions::new().read(true).custom_flags(options).open(path).map(OwnedFd::from)
}

/// `remove_tree` of all that is in the folder at `path`.
fn empty_folder(path: &Path) -> std::io::Result<()> {
    let top = open_here(path)?;
    let mut moved: u64 = 0;
    loop {
        let mut is_empty = true;
        for entry in std::fs::read_dir(by_fd(&top))? {
            let entry = entry?;
            is_empty = false;
            if !entry.file_type()?.is_dir() {
                std::fs::remove_file(entry.path())?;
                continue;
            }
            let folder = match open_here(&entry.path()) {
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
                    match std::fs::rename(inner.path(), by_fd(&top).join(format!(".gone-{moved}"))) {
                        // Taken by a name of the person's: an empty folder is
                        // replaced, which was to go anyway.
                        Err(e) if matches!(e.raw_os_error(), Some(libc::ENOTEMPTY | libc::EEXIST | libc::ENOTDIR)) => {}
                        // Another filesystem, or a folder that may not be
                        // moved: emptied where it is.
                        Err(e) if matches!(e.raw_os_error(), Some(libc::EXDEV | libc::EACCES)) => {
                            remove_tree(&inner.path())?;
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
        empty(&person, &id).unwrap();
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
}
