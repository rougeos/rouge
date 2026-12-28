//! A file of a sandboxed app's own, by the path the app sees it at: found from a folder the app
//! cannot replace, with no link followed on the way, the app's own folder itself included. An app
//! that can write beside its folder could otherwise put a link in its place, which means nothing
//! in its sandbox and names a person's folder here.
use std::ffi::OsString;
use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use rustix::fs::{FileType, Mode, OFlags, ResolveFlags, fstat, open as open_path, openat2};

/// Inside the walk, in every step: nothing above, no link, no link of the kernel's (`/proc`).
const STEP: ResolveFlags = ResolveFlags::BENEATH.union(ResolveFlags::NO_SYMLINKS).union(ResolveFlags::NO_MAGICLINKS);

/// Those of an app's own folders in `~/apps/<id>` that a picture is taken from, each at the same path in
/// its sandbox: its data, its cache, and its temporary files (its `TMPDIR`).
const AT_HOME: [&str; 3] = ["data", "cache", "tmp"];

/// The facts of a running instance, in files the app cannot reach.
pub struct Instance {
    pub info: File,
    pub pid: File,
}

pub fn instance(number: &str) -> Option<Instance> {
    let dir = walk(&variable("XDG_RUNTIME_DIR")?, &[".flatpak", number], is_account)?;
    Some(Instance { info: file_beneath(&dir, b"info")?, pid: file_beneath(&dir, b"pid")? })
}

/// The session's runtime folder.
pub fn session() -> Option<PathBuf> {
    variable("XDG_RUNTIME_DIR").map(PathBuf::from)
}

/// The file `name` in the session's runtime folder, open to be read, if it is a regular file of the
/// account's.
pub fn in_session(name: &str) -> Option<File> {
    file_beneath(&walk(&variable("XDG_RUNTIME_DIR")?, &[], is_account)?, name.as_bytes())
}

/// The file the app `id` names by `path`, open to be read, if it is a regular file of the account's
/// in one of the app's own folders.
pub fn open(id: &str, path: &[u8]) -> Option<File> {
    let runtime = variable("XDG_RUNTIME_DIR")?;
    let home = variable("HOME")?;
    let beneath = |root: &[u8], names: &[&str]| -> Option<Vec<u8>> {
        let mut folder = root.to_vec();
        for name in names {
            folder.push(b'/');
            folder.extend_from_slice(name.as_bytes());
        }
        path.strip_prefix(&folder[..])?.strip_prefix(b"/").map(<[u8]>::to_vec)
    };
    let (root, names, rest, is_start): (_, _, _, Owner) = if let Some(rest) = beneath(b"", &["tmp"]) {
        // Its /tmp, kept outside under its id, for all its running instances.
        (&runtime, [".flatpak", id, "tmp"].to_vec(), rest, is_account)
    } else if let Some((name, rest)) = AT_HOME.into_iter().find_map(|name| Some((name, beneath(home.as_bytes(), &["apps", id, name])?))) {
        (&home, ["apps", id, name].to_vec(), rest, is_home_owner)
    } else {
        (&runtime, ["app", id].to_vec(), beneath(runtime.as_bytes(), &["app", id])?, is_account)
    };
    file_beneath(&walk(root, &names, is_start)?, &rest)
}

/// An absolute path the environment names, without a slash at its end.
fn variable(name: &str) -> Option<OsString> {
    let mut path = std::env::var_os(name)?.into_vec();
    while path.last() == Some(&b'/') {
        path.pop();
    }
    path.starts_with(b"/").then(|| OsString::from_vec(path))
}

/// Down from `root`, which is of an owner `is_start` takes, one name at a time: each a directory of
/// the account's, none a link.
fn walk(root: &OsString, names: &[&str], is_start: Owner) -> Option<OwnedFd> {
    let flags = OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let mut dir = open_path(Path::new(root), flags, Mode::empty()).ok().filter(|dir| is_of(dir, is_start))?;
    for name in names {
        dir = openat2(&dir, *name, flags, Mode::empty(), STEP).ok().filter(|dir| is_of(dir, is_account))?;
    }
    Some(dir)
}

/// Whether a file's owner will do, given the account's number.
type Owner = fn(owner: u32, account: u32) -> bool;

fn is_account(owner: u32, account: u32) -> bool {
    owner == account
}

/// A home may be root's too, as on the system's image, where the top of a person's folder is root's
/// and what lies in it is theirs: nobody but root can change what is in such a folder's place.
fn is_home_owner(owner: u32, account: u32) -> bool {
    owner == account || owner == 0
}

fn is_of(file: &OwnedFd, is_owner: Owner) -> bool {
    fstat(file).is_ok_and(|s| is_owner(s.st_uid, rustix::process::getuid().as_raw()))
}

/// The regular file of the account's at `path` beneath `dir`, on the same mount. What it is, is
/// read before it is opened: a pipe or a device is never opened, as opening one can already do
/// something, or wait.
fn file_beneath(dir: &OwnedFd, path: &[u8]) -> Option<File> {
    let path = Path::new(std::ffi::OsStr::from_bytes(path));
    let found = openat2(dir, path, OFlags::PATH | OFlags::CLOEXEC, Mode::empty(), STEP | ResolveFlags::NO_XDEV).ok()?;
    let is_regular = fstat(&found).is_ok_and(|s| FileType::from_raw_mode(s.st_mode) == FileType::RegularFile);
    if !is_regular || !is_of(&found, is_account) {
        return None;
    }
    // The same object, by its descriptor.
    let same = format!("/proc/self/fd/{}", found.as_raw_fd());
    open_path(same, OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC, Mode::empty()).ok().map(File::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A third account's folder cannot be made without root, so the rule itself is checked.
    #[test]
    fn a_home_is_the_accounts_or_roots() {
        assert!(is_home_owner(1000, 1000) && is_home_owner(0, 1000));
        assert!(!is_home_owner(1001, 1000) && !is_home_owner(65534, 1000));
        assert!(is_account(1000, 1000) && !is_account(0, 1000));
    }
}
