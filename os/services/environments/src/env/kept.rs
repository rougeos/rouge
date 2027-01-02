//! What of an environment is kept outside its containers (T3153): the home of
//! the user that commands run as, and `/home/linuxbrew`, as the folders `home`
//! and `brew` beside the record.
//!
//! The mark `home-kept` says how it stands. With no mark the container is the
//! truth: the folders are thrown away and filled again, into `home.new` and
//! `brew.new` from an image by `cp -a` in a container of it, so that nothing of
//! an image is followed on the computer. The engine's view has whichever is to
//! be written at `home` and `brew` (view.rs), and a rename does not move a
//! mount, so the engine need not start again. Nothing here is read, listed or
//! followed by the service once it is filled.

use crate::record::{Person, Record, Res, by_fd, open_directory};
use crate::{PERSON_NET, client, link};
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Homebrew's folder in a container.
pub const BREW: &str = "/home/linuxbrew";
/// The main container's label where it was made with the two.
pub const LABEL: &str = "rouge.kept";
const MARK: &str = "home-kept";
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
    /// They are the truth.
    Yes,
    /// The image has no `cp`: everything stays in the container, for good.
    No,
    NotYet,
}

/// Only a mark that is not there is "not yet": what cannot be read is an error,
/// as "not yet" lets the folders be thrown away.
pub fn mark(person: &Person, id: &str) -> Res<Kept> {
    let path = person.folder_of(id).join(MARK);
    match std::fs::read_to_string(&path) {
        Ok(said) if said == "yes" => Ok(Kept::Yes),
        Ok(said) if said == "no" => Ok(Kept::No),
        Ok(_) => Err(format!("{}: not a word of ours", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Kept::NotYet),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Written once the folders are on the disk, not only in memory: from here on
/// the containers they were filled from are thrown away.
fn write_mark(person: &Person, id: &str, said: &str) -> Res<()> {
    let folder = person.folder_of(id);
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    let held = File::open(&folder).map_err(failed)?;
    // SAFETY: a descriptor that is open.
    if unsafe { libc::syncfs(held.as_raw_fd()) } < 0 {
        return Err(failed(std::io::Error::last_os_error()));
    }
    let new = folder.join("home-kept.new");
    let _ = std::fs::remove_file(&new);
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&new)
        .and_then(|mut f| f.write_all(said.as_bytes()).and_then(|()| f.sync_all()))
        .and_then(|()| std::fs::rename(&new, folder.join(MARK)))
        .and_then(|()| held.sync_all())
        .map_err(failed)?;
    link::changed(person);
    Ok(())
}

/// For the engine's view, made where they are not there and opened through no
/// link: where to find what is written at `home` and `brew` there. With no mark
/// what an earlier try left goes first. Runs in the person's user namespace.
pub fn sources(person: &Person, id: &str) -> Res<Vec<(PathBuf, OwnedFd)>> {
    let kept = mark(person, id)?;
    if kept == Kept::No {
        return Ok(Vec::new());
    }
    let folder = person.folder_of(id);
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    let own = open_directory(&folder).map_err(failed)?;
    FOLDERS
        .iter()
        .map(|&(name, mode)| {
            let mut source = name.to_owned();
            if kept == Kept::NotYet {
                source.push_str(".new");
                for old in [name, &source] {
                    remove_tree(&by_fd(&own).join(old)).map_err(failed)?;
                }
            }
            let path = by_fd(&own).join(&source);
            match std::fs::DirBuilder::new().mode(mode).create(&path) {
                // The mode whatever the umask is.
                Ok(()) => std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).map_err(failed)?,
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                Err(e) => return Err(failed(e)),
            }
            let opened = open_directory(&folder.join(&source)).map_err(failed)?;
            Ok((folder.join(name), opened))
        })
        .collect()
}

/// `rouge-env empty ID`, in the person's user namespace: empties the folders
/// before they are filled in an engine that runs on. The folders stay, as the
/// view has them. Never once they are marked.
pub fn empty(person: &Person, id: &str) -> Res<()> {
    if mark(person, id)? != Kept::NotYet {
        return Err("the folders are kept: not emptied".into());
    }
    let folder = person.folder_of(id);
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    let own = open_directory(&folder).map_err(failed)?;
    for (name, _) in FOLDERS {
        for name in [name.to_owned(), format!("{name}.new")] {
            match open_directory(&folder.join(&name)) {
                Ok(_) => empty_folder(&by_fd(&own).join(&name)).map_err(failed)?,
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(failed(e)),
            }
        }
    }
    Ok(())
}

/// `empty`, from outside the person's user namespace.
fn empty_by_command(id: &str) -> Res<()> {
    let own = std::env::current_exe().map_err(|e| format!("our own path: {e}"))?;
    let emptied = Command::new(PERSON_NET).arg("podman").arg(own).args(["empty", id]).stdin(Stdio::null()).status();
    if !emptied.map_err(|e| format!("{PERSON_NET}: {e}"))?.success() {
        return Err("the folders could not be emptied".into());
    }
    Ok(())
}

/// Fills the folders from `image` and marks them. `Err`: not done, and the
/// folders are not the truth. With the environment's lock and a running engine.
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
    match done.status.code() {
        Some(0) => {}
        Some(127) => {
            for (name, _) in FOLDERS {
                let _ = std::fs::remove_dir(folder.join(format!("{name}.new")));
            }
            return write_mark(person, id, "no");
        }
        _ => {
            // A copy that did not fit is not left to take the room.
            let _ = empty_by_command(id);
            return Err(format!("the home was not copied: {}", String::from_utf8_lossy(&done.stderr).trim()));
        }
    }
    cut("copied");
    for (name, _) in FOLDERS {
        match std::fs::rename(folder.join(format!("{name}.new")), folder.join(name)) {
            // Renamed already, by a try that did not come as far as the mark.
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            done => done.map_err(|e| format!("{}: {e}", folder.display()))?,
        }
        cut("renamed");
    }
    cut("unmarked");
    write_mark(person, id, "yes")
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
    fn a_mark_that_cannot_be_read_is_not_taken_for_none() {
        let top = folder();
        let person = Person { uid: 0, home: top.clone(), runtime: top.clone() };
        let id = new_id().unwrap();
        let own = person.folder_of(&id);
        std::fs::create_dir_all(&own).unwrap();
        assert_eq!(mark(&person, &id), Ok(Kept::NotYet));
        std::fs::write(own.join(MARK), "yes").unwrap();
        assert_eq!(mark(&person, &id), Ok(Kept::Yes));
        assert!(empty(&person, &id).is_err());
        for bad in ["", "ye"] {
            std::fs::write(own.join(MARK), bad).unwrap();
            assert!(mark(&person, &id).is_err() && sources(&person, &id).is_err(), "{bad:?}");
        }
        std::fs::remove_file(own.join(MARK)).unwrap();
        std::fs::create_dir(own.join(MARK)).unwrap();
        assert!(mark(&person, &id).is_err());
        std::fs::remove_dir_all(top).unwrap();
    }
}
