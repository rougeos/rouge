//! Opening a folder below an open one, by its path inside it (packages/fs/README.md), for an app
//! that has proven once which folder or disk it opened and starts everything else from there: a full
//! path can lead to another disk that has come to the same place meanwhile.
//!
//! What is opened is inside the folder given and on its mount, whatever is renamed or replaced while
//! it is looked up.
//!
//! - Linux: one call of the system's, `openat2`, with `RESOLVE_BENEATH` (never above the folder
//!   given, and no absolute link), `RESOLVE_NO_XDEV` (never onto another mount; a btrfs subvolume
//!   is no mount) and `RESOLVE_NO_MAGICLINKS`. A link that stays inside is followed. Without
//!   `openat2` the answer is `ENOSYS`, never a weaker walk.
//! - macOS and others: no such call. The path is walked name by name, a link is never followed
//!   (also one that stays inside) and another device is outside.
//!
//! It blocks, as `std::fs` does.

use std::ffi::{CString, OsStr};
use std::fmt;
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;

/// Why a folder was not opened. Nothing is left open in each case.
#[derive(Debug)]
pub enum OpenFolderError {
    /// Nothing is at the path (or a name on the way is too much for the system to find).
    Missing,
    /// The path, or a name on the way, is not a folder's.
    NotFolder,
    /// The path leads out of the folder given, or onto another mount.
    Outside,
    /// The path is empty, begins with `/` or holds a NUL: refused before any call.
    InvalidName,
    /// The system refused for another reason (no permission, no `openat2`, ...): its own error,
    /// which names no path.
    Other(io::Error),
}

impl fmt::Display for OpenFolderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenFolderError::Missing => f.write_str("the folder is not there"),
            OpenFolderError::NotFolder => f.write_str("what is there is not a folder"),
            OpenFolderError::Outside => f.write_str("the path leads out of the folder"),
            OpenFolderError::InvalidName => f.write_str("this is not a path inside a folder"),
            OpenFolderError::Other(e) => write!(f, "the folder could not be opened: {e}"),
        }
    }
}

impl std::error::Error for OpenFolderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            OpenFolderError::Other(e) => Some(e),
            _ => None,
        }
    }
}

/// Opens the folder at `path` below `directory`, for reading. `.` is the folder itself again.
pub fn open_folder_below(directory: BorrowedFd<'_>, path: &OsStr) -> Result<File, OpenFolderError> {
    let bytes = path.as_bytes();
    if bytes.is_empty() || bytes.starts_with(b"/") {
        return Err(OpenFolderError::InvalidName);
    }
    let path = CString::new(bytes).map_err(|_| OpenFolderError::InvalidName)?;
    open(directory, &path)
}

/// How often a lookup is asked for again where the system could not tell that it stayed inside,
/// because something was renamed while it went up (`..`).
#[cfg(target_os = "linux")]
const TRIES: u32 = 64;

#[cfg(target_os = "linux")]
fn open(directory: BorrowedFd<'_>, path: &std::ffi::CStr) -> Result<File, OpenFolderError> {
    // SAFETY: a struct of three numbers, for which 0 is a value.
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    how.flags = (libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) as u64;
    how.resolve = libc::RESOLVE_BENEATH | libc::RESOLVE_NO_XDEV | libc::RESOLVE_NO_MAGICLINKS;
    // FAULT: from the folder's path as it is now, and never onto another device.
    use std::os::unix::fs::MetadataExt;
    let shown = std::fs::read_link(format!("/proc/self/fd/{}", directory.as_raw_fd())).map_err(OpenFolderError::Other)?;
    let shown = File::open(shown).map_err(OpenFolderError::Other)?;
    let device = shown.metadata().map_err(OpenFolderError::Other)?.dev();
    let directory = std::os::fd::AsFd::as_fd(&shown);
    let mut tried = 0;
    loop {
        // SAFETY: the path is NUL-terminated, and `how` and its size are what openat2 reads; both
        // live through the call, and the directory is borrowed for it.
        let fd = unsafe { libc::syscall(libc::SYS_openat2, directory.as_raw_fd(), path.as_ptr(), &raw const how, size_of_val(&how)) };
        if fd >= 0 {
            // SAFETY: `fd` was just returned by openat2 and nothing else holds it.
            let found = unsafe { File::from_raw_fd(fd as libc::c_int) };
            if found.metadata().map_err(OpenFolderError::Other)?.dev() != device {
                return Err(OpenFolderError::Outside);
            }
            return Ok(found);
        }
        let error = io::Error::last_os_error();
        tried += 1;
        if error.raw_os_error() != Some(libc::EAGAIN) || tried == TRIES {
            return Err(classify(error));
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn open(directory: BorrowedFd<'_>, path: &std::ffi::CStr) -> Result<File, OpenFolderError> {
    use std::os::unix::fs::MetadataExt;
    let root = File::from(directory.try_clone_to_owned().map_err(OpenFolderError::Other)?);
    let device = root.metadata().map_err(OpenFolderError::Other)?.dev();
    let mut way = vec![root];
    for name in path.to_bytes().split(|&b| b == b'/') {
        match name {
            b"" | b"." => {}
            b".." if way.len() == 1 => return Err(OpenFolderError::Outside),
            b".." => drop(way.pop()),
            _ => {
                let name = CString::new(name).map_err(|_| OpenFolderError::InvalidName)?;
                let from = way.last().expect("the folder given is never taken off").as_raw_fd();
                let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
                // SAFETY: the name is NUL-terminated and lives through the call.
                let fd = unsafe { libc::openat(from, name.as_ptr(), flags) };
                if fd < 0 {
                    let error = io::Error::last_os_error();
                    let is_link = super::stat_at(from, &name).is_ok_and(|s| s.st_mode & libc::S_IFMT == libc::S_IFLNK);
                    return Err(if is_link { OpenFolderError::Outside } else { classify(error) });
                }
                // SAFETY: `fd` was just returned by openat and nothing else holds it.
                let next = unsafe { File::from_raw_fd(fd) };
                if next.metadata().map_err(OpenFolderError::Other)?.dev() != device {
                    return Err(OpenFolderError::Outside);
                }
                way.push(next);
            }
        }
    }
    Ok(way.pop().expect("the folder given is never taken off"))
}

/// What a system error from the lookup means.
fn classify(e: io::Error) -> OpenFolderError {
    match e.raw_os_error() {
        Some(libc::ENOENT) => OpenFolderError::Missing,
        Some(libc::ENOTDIR) => OpenFolderError::NotFolder,
        Some(libc::EXDEV) => OpenFolderError::Outside,
        _ => OpenFolderError::Other(e),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Scratch;
    use super::*;
    use std::fs;
    use std::os::fd::AsFd;
    use std::os::unix::fs::symlink;

    fn below(s: &Scratch, path: &str) -> Result<File, OpenFolderError> {
        open_folder_below(s.dir().as_fd(), OsStr::new(path))
    }

    /// The names in an open folder.
    #[cfg(target_os = "linux")]
    fn names(folder: &File) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(format!("/proc/self/fd/{}", folder.as_raw_fd()))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn tree(name: &str) -> Scratch {
        let s = Scratch::new(name);
        fs::create_dir_all(s.path(b"a/b")).unwrap();
        s.write(b"a/file", "x");
        s
    }

    #[test]
    fn a_folder_inside_is_opened() {
        let s = tree("below");
        for path in ["a/b", "a//b/", "./a/b/.", "a/b/../b"] {
            let folder = below(&s, path).unwrap_or_else(|e| panic!("{path}: {e}"));
            assert!(folder.metadata().unwrap().is_dir());
        }
        below(&s, ".").unwrap();
        // It stays the folder it opened, also when it is renamed.
        let folder = below(&s, "a").unwrap();
        fs::rename(s.path(b"a"), s.path(b"renamed")).unwrap();
        #[cfg(target_os = "linux")]
        assert_eq!(names(&folder), ["b", "file"]);
        drop(folder);
    }

    #[test]
    fn what_is_not_there_is_no_folder_or_no_path_is_told_apart() {
        let s = tree("below-kinds");
        assert!(matches!(below(&s, "none"), Err(OpenFolderError::Missing)));
        assert!(matches!(below(&s, "a/none/b"), Err(OpenFolderError::Missing)));
        assert!(matches!(below(&s, "a/file"), Err(OpenFolderError::NotFolder)));
        assert!(matches!(below(&s, "a/file/b"), Err(OpenFolderError::NotFolder)));
        for path in ["", "/", "/tmp", "a\0"] {
            assert!(matches!(below(&s, path), Err(OpenFolderError::InvalidName)), "{path:?}");
        }
    }

    #[test]
    fn nothing_outside_is_opened() {
        let s = tree("below-outside");
        let away = Scratch::new("below-away");
        symlink(away.path(b""), s.path(b"absolute")).unwrap();
        symlink(format!("../{}", away.path(b"").file_name().unwrap().to_str().unwrap()), s.path(b"relative")).unwrap();
        symlink("../..", s.path(b"a/up")).unwrap();
        for path in ["..", "a/../..", "absolute", "relative", "a/up", "a/b/../../.."] {
            let opened = below(&s, path);
            assert!(matches!(opened, Err(OpenFolderError::Outside)), "{path}: {opened:?}");
        }
    }

    /// Followed on Linux; elsewhere no link is.
    #[test]
    fn a_link_that_stays_inside() {
        let s = tree("below-link");
        symlink("a/b", s.path(b"in")).unwrap();
        symlink("..", s.path(b"a/b/back")).unwrap();
        #[cfg(target_os = "linux")]
        for path in ["in", "a/b/back/file/..", "a/b/back"] {
            let opened = below(&s, path);
            if path.contains("file") {
                assert!(matches!(opened, Err(OpenFolderError::NotFolder)), "{path}: {opened:?}");
            } else {
                opened.unwrap_or_else(|e| panic!("{path}: {e}"));
            }
        }
        #[cfg(not(target_os = "linux"))]
        assert!(matches!(below(&s, "in"), Err(OpenFolderError::Outside)));
    }

    /// `/dev/shm` is a mount of its own in `/dev`.
    #[cfg(target_os = "linux")]
    #[test]
    fn another_mount_is_outside() {
        let dev = File::open("/dev").unwrap();
        let shm = File::open("/dev/shm").unwrap();
        use std::os::unix::fs::MetadataExt;
        assert_ne!(dev.metadata().unwrap().dev(), shm.metadata().unwrap().dev(), "no mount to try");
        let opened = open_folder_below(dev.as_fd(), OsStr::new("shm"));
        assert!(matches!(opened, Err(OpenFolderError::Outside)), "{opened:?}");
    }

    /// What the system answers where it has no `openat2`, or a sandbox refuses it.
    #[test]
    fn a_missing_call_is_failed_and_never_another_way() {
        for code in [libc::ENOSYS, libc::EPERM, libc::EAGAIN] {
            let error = classify(io::Error::from_raw_os_error(code));
            assert!(matches!(&error, OpenFolderError::Other(e) if e.raw_os_error() == Some(code)), "{error:?}");
        }
    }

    /// A btrfs subvolume is another device and no mount, so it is opened (`KIT_FS_SUBVOLUME`: a
    /// folder, `:`, and the name of a subvolume in it; tests/ci/fs-volumes.sh).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_subvolume_is_inside() {
        use std::os::unix::fs::MetadataExt;
        let Ok(given) = std::env::var("KIT_FS_SUBVOLUME") else { return };
        let (folder, name) = given.split_once(':').expect("FOLDER:NAME");
        let folder = File::open(folder).unwrap();
        let below = open_folder_below(folder.as_fd(), OsStr::new(name)).unwrap();
        assert_ne!(folder.metadata().unwrap().dev(), below.metadata().unwrap().dev(), "not a subvolume");
        println!("on a subvolume: opened, on another device and the same mount");
    }

    /// A mount below is outside, and a volume that another has replaced at its path between two
    /// calls is still the one that is opened from. This check mounts its volumes itself
    /// (`KIT_FS_BELOW`: `IMAGE=OTHER=FOLDER` in a list as in `PATH`, two images of one file system;
    /// tests/ci/fs-volumes.sh).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_volume_replaced_at_its_path() {
        use std::process::Command;
        let Ok(given) = std::env::var("KIT_FS_BELOW") else { return };
        let run = |program: &str, args: &[&str]| {
            let status = Command::new(program).args(args).status().unwrap();
            assert!(status.success(), "{program} {args:?}: {status}");
        };
        for volume in given.split(':') {
            let mut parts = volume.split('=');
            let (image, other, folder) = (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap());
            fs::create_dir_all(folder).unwrap();
            let mark = |name: &str| {
                fs::create_dir_all(format!("{folder}/in/{name}")).unwrap();
                fs::create_dir_all(format!("{folder}/mounted")).unwrap();
            };
            run("mount", &["-o", "loop", other, folder]);
            mark("second");
            run("umount", &[folder]);
            run("mount", &["-o", "loop", image, folder]);
            mark("first");
            // A watch, as Node's `fs.watch` sets one through an open folder's own path, keeps no
            // volume busy.
            // SAFETY: a plain call.
            let watches = unsafe { libc::inotify_init1(libc::IN_CLOEXEC) };
            assert!(watches >= 0, "{}", io::Error::last_os_error());
            {
                let disk = File::open(folder).unwrap();
                let watched = open_folder_below(disk.as_fd(), OsStr::new("in")).unwrap();
                let path = CString::new(format!("/proc/self/fd/{}", watched.as_raw_fd())).unwrap();
                // SAFETY: the path is NUL-terminated and lives through the call.
                let added = unsafe { libc::inotify_add_watch(watches, path.as_ptr(), libc::IN_CREATE) };
                assert!(added >= 0, "{}", io::Error::last_os_error());
            }
            run("umount", &[folder]);
            // SAFETY: the descriptor was returned above and is closed once.
            unsafe { libc::close(watches) };
            run("mount", &["-o", "loop", image, folder]);
            let disk = File::open(folder).unwrap();
            let below = |path: &str| open_folder_below(disk.as_fd(), OsStr::new(path));
            run("mount", &["-t", "tmpfs", "tmpfs", &format!("{folder}/mounted")]);
            let mounted = below("mounted");
            assert!(matches!(mounted, Err(OpenFolderError::Outside)), "{folder}: {mounted:?}");
            run("umount", &[&format!("{folder}/mounted")]);
            // Another volume comes to the same path.
            run("umount", &["--lazy", folder]);
            run("mount", &["-o", "loop", other, folder]);
            assert_eq!(names(&File::open(format!("{folder}/in")).unwrap()), ["second"]);
            assert_eq!(names(&below("in").unwrap()), ["first"], "{folder}: opened from the disk that was opened");
            drop(disk);
            run("umount", &[folder]);
            println!("below {folder}: a watch leaves it free; a mount is `outside`; after another disk came to the path, the first is opened from");
        }
    }
}
