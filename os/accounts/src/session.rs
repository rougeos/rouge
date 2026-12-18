//! What a folder needs for the user's session beyond its three folders
//! (spec 04 section 9.3, spec 03 section 4.1): two btrfs subvolumes in
//! `config`, so that a snapshot of `config` leaves them out (everything in
//! them can be downloaded or rebuilt again):
//!
//! - `config/flatpak`, the user's Flatpak installation (FLATPAK_USER_DIR).
//!   It is not under `config/cache`, because an app granted `xdg-cache`
//!   would then reach the installation: its overrides and every app's code.
//! - `config/cache`, the session's XDG_CACHE_HOME.
//!
//! The session's variables themselves are set by PAM (own/rouge-signin,
//! own/rouge-session-env.conf) and by a systemd user environment generator
//! (own/50-rouge-session), not here.
//!
//! Made when the folder is made, and at each sign-in if missing (a folder
//! made before they existed, or the user removed one). `config` is the
//! user's, so the subvolume is made by a child process with the user's
//! credentials and umask 077: it is the user's, 0700, from the moment it
//! exists, and the service never changes the owner or mode of anything in
//! the folder. The folder is reached through descriptors only, with no
//! link followed.
//!
//! What is already at the name is left alone, with two exceptions, which
//! are removed and made again: an empty directory that is not the user's
//! (left by an earlier build, which made it as root and changed its owner
//! afterwards, by a stop between the two), and the empty placeholder that
//! a restored snapshot of `config` shows in place of a nested subvolume
//! (inode 2, owned as the subvolume was). Anything else is left and
//! reported in the sign-in's reply.

use crate::steps::Res;
use crate::sys::{self, Beneath};
use std::os::fd::{AsRawFd, RawFd};

/// BTRFS_IOC_SUBVOL_CREATE: _IOW(0x94, 14, struct btrfs_ioctl_vol_args),
/// the same number on every architecture.
const BTRFS_IOC_SUBVOL_CREATE: libc::c_ulong = 0x5000_940e;

/// The subvolumes, in the order they are made.
pub const SUBVOLUMES: [&str; 2] = ["flatpak", "cache"];

#[repr(C)]
struct VolArgs {
    fd: i64,
    name: [u8; 4088],
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// It was missing and is made.
    Made,
    /// An empty directory that was not the user's was there: removed and made.
    Repaired,
    /// The user's subvolume is there.
    Present,
    /// Something else is there; left as it is. The text says what.
    Left(String),
}

/// Make the subvolume `name` in the directory `dir` as the user: a forked
/// child drops its groups, gid and uid, sets umask 077 and calls the ioctl.
/// The kernel lets the owner of a directory make a subvolume in it; the new
/// subvolume's root is then the user's, mode 0700.
fn create_as_user(dir: RawFd, name: &str, uid: u32, gid: u32) -> std::io::Result<()> {
    let mut args = VolArgs { fd: 0, name: [0; 4088] };
    if name.is_empty() || name.len() >= args.name.len() || name.contains('/') {
        return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
    }
    args.name[..name.len()].copy_from_slice(name.as_bytes());
    // SAFETY: between fork and _exit the child makes only async-signal-safe
    // system calls on memory prepared before the fork, and never returns.
    let pid = unsafe { libc::fork() };
    if pid < 0 {
        return Err(std::io::Error::last_os_error());
    }
    if pid == 0 {
        unsafe {
            let errno = || *libc::__errno_location();
            if libc::setgroups(0, std::ptr::null()) != 0
                || libc::setresgid(gid, gid, gid) != 0
                || libc::setresuid(uid, uid, uid) != 0
            {
                libc::_exit(errno().clamp(1, 255));
            }
            libc::umask(0o077);
            if libc::ioctl(dir, BTRFS_IOC_SUBVOL_CREATE as _, &args as *const VolArgs) != 0 {
                libc::_exit(errno().clamp(1, 255));
            }
            libc::_exit(0);
        }
    }
    let mut status = 0;
    loop {
        // SAFETY: waits for the child made above.
        let r = unsafe { libc::waitpid(pid, &mut status, 0) };
        if r == pid {
            break;
        }
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() != Some(libc::EINTR) {
            return Err(e);
        }
    }
    if libc::WIFEXITED(status) {
        match libc::WEXITSTATUS(status) {
            0 => Ok(()),
            code => Err(std::io::Error::from_raw_os_error(code)),
        }
    } else {
        Err(std::io::Error::other("the child making the subvolume did not exit"))
    }
}

fn kind(st: &libc::stat) -> &'static str {
    match st.st_mode & libc::S_IFMT {
        libc::S_IFDIR => "a directory",
        libc::S_IFLNK => "a symbolic link",
        libc::S_IFREG => "a file",
        _ => "a special file",
    }
}

/// Whether the directory `name` in `dir` is empty; opened with no link
/// followed, and checked to be the object that was looked at (`seen`).
fn is_empty_dir(dir: RawFd, name: &str, seen: &libc::stat) -> std::io::Result<bool> {
    let d = sys::open_beneath(dir, name, libc::O_RDONLY | libc::O_DIRECTORY, Beneath::AnyMount)?;
    let st = sys::fstat(d.as_raw_fd())?;
    if st.st_dev != seen.st_dev || st.st_ino != seen.st_ino {
        return Ok(false);
    }
    let mut it = std::fs::read_dir(format!("/proc/self/fd/{}", d.as_raw_fd()))?;
    Ok(it.next().is_none())
}

/// Make `config/<name>` beneath the folder's root `home` (a path the
/// service made or mounted) as the user's own subvolume.
pub fn make_subvolume(home: &str, name: &str, uid: u32, gid: u32) -> Res<Outcome> {
    let root = sys::open_dir(home)?;
    let config = sys::open_beneath(root.as_raw_fd(), "config", libc::O_RDONLY | libc::O_DIRECTORY, Beneath::AnyMount)
        .map_err(|e| format!("{home}/config: {e}"))?;
    let at = format!("{home}/config/{name}");
    let err = |e: std::io::Error| format!("{at}: {e}");
    match create_as_user(config.as_raw_fd(), name, uid, gid) {
        Ok(()) => return Ok(Outcome::Made),
        Err(e) if e.raw_os_error() == Some(libc::EEXIST) => {}
        Err(e) => return Err(format!("{at}: making the subvolume: {e}")),
    }
    let st = sys::stat_at(config.as_raw_fd(), name).map_err(err)?;
    let is_dir = st.st_mode & libc::S_IFMT == libc::S_IFDIR;
    if !is_dir {
        return Ok(Outcome::Left(format!("{at} is {}, left as it is", kind(&st))));
    }
    // The placeholder a snapshot shows in place of a nested subvolume:
    // inode 2 (BTRFS_EMPTY_SUBVOL_DIR_OBJECTID), always empty, owned as the
    // subvolume was. It can only be removed.
    let placeholder = st.st_ino == 2;
    if st.st_uid == uid && !placeholder {
        // A subvolume's root directory has inode 256.
        if st.st_ino == 256 {
            return Ok(Outcome::Present);
        }
        return Ok(Outcome::Left(format!(
            "{at} is a plain directory of the user's, not a subvolume; left as it is (a snapshot of config includes it)"
        )));
    }
    if !is_empty_dir(config.as_raw_fd(), name, &st).map_err(err)? {
        return Ok(Outcome::Left(format!("{at} is a directory owned by uid {} and not empty; left as it is", st.st_uid)));
    }
    let n = std::ffi::CString::new(name).map_err(|_| format!("{at}: bad name"))?;
    // SAFETY: removes the entry `name` in the open directory if it is an
    // empty directory (or an empty subvolume, or a snapshot's placeholder);
    // never follows a link.
    if unsafe { libc::unlinkat(config.as_raw_fd(), n.as_ptr(), libc::AT_REMOVEDIR) } != 0 {
        return Err(format!("{at}: removing the empty directory: {}", std::io::Error::last_os_error()));
    }
    create_as_user(config.as_raw_fd(), name, uid, gid).map_err(|e| format!("{at}: making the subvolume again: {e}"))?;
    Ok(Outcome::Repaired)
}

/// Both subvolumes, when the folder is made: any outcome but made or
/// present is an error there (the folder is new).
pub fn at_creation(home: &str, uid: u32, gid: u32) -> Res<()> {
    for name in SUBVOLUMES {
        match make_subvolume(home, name, uid, gid)? {
            Outcome::Made | Outcome::Present => {}
            other => return Err(format!("{home}/config/{name}: {other:?}")),
        }
    }
    Ok(())
}

/// At sign-in, with the folder attached at `home`: best effort, what is
/// not plain is reported in the reply and never fails the sign-in.
pub fn at_signin(home: &str, uid: u32, gid: u32) -> Option<String> {
    let mut notes = Vec::new();
    for name in SUBVOLUMES {
        match make_subvolume(home, name, uid, gid) {
            Ok(Outcome::Present) => {}
            Ok(Outcome::Made) => notes.push(format!("config/{name} made")),
            Ok(Outcome::Repaired) => notes.push(format!("config/{name} repaired (an empty directory not the user's was there)")),
            Ok(Outcome::Left(s)) | Err(s) => {
                eprintln!("{s}");
                notes.push(s);
            }
        }
    }
    if notes.is_empty() {
        None
    } else {
        Some(notes.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::Path;
    use std::process::Command;

    const NEEDS: &str = "needs root and a btrfs mount named by ROUGE_TEST_BTRFS: sudo ROUGE_TEST_BTRFS=/mnt/x <test binary> --ignored";
    const UID: u32 = 4242;
    const GID: u32 = 4243;

    fn sh(args: &[&str]) {
        let s = Command::new(args[0]).args(&args[1..]).status().unwrap();
        assert!(s.success(), "{args:?}");
    }

    /// A folder root like the service's: root's 0750, with `config` a
    /// subvolume of the user's, 0700.
    fn folder(tag: &str) -> String {
        let base = std::env::var("ROUGE_TEST_BTRFS").expect(NEEDS);
        let home = format!("{base}/session-{tag}-{}", std::process::id());
        std::fs::create_dir(&home).unwrap();
        std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o750)).unwrap();
        sh(&["btrfs", "-q", "subvolume", "create", &format!("{home}/config")]);
        std::os::unix::fs::chown(format!("{home}/config"), Some(UID), Some(GID)).unwrap();
        std::fs::set_permissions(format!("{home}/config"), std::fs::Permissions::from_mode(0o700)).unwrap();
        home
    }

    fn is_users_subvolume(p: &str) {
        let m = std::fs::symlink_metadata(p).unwrap();
        assert!(m.is_dir(), "{p}");
        assert_eq!((m.ino(), m.uid(), m.gid(), m.mode() & 0o7777), (256, UID, GID, 0o700), "{p}");
    }

    fn drop_subvolume(p: &str) {
        sh(&["btrfs", "-q", "subvolume", "delete", p]);
    }

    #[test]
    #[ignore = "needs root and a btrfs mount: see NEEDS"]
    fn made_as_the_user_then_present() {
        let home = folder("made");
        assert_eq!(make_subvolume(&home, "flatpak", UID, GID), Ok(Outcome::Made));
        is_users_subvolume(&format!("{home}/config/flatpak"));
        assert_eq!(make_subvolume(&home, "flatpak", UID, GID), Ok(Outcome::Present));
        assert_eq!(at_creation(&home, UID, GID), Ok(()));
        is_users_subvolume(&format!("{home}/config/cache"));
    }

    #[test]
    #[ignore = "needs root and a btrfs mount: see NEEDS"]
    fn a_root_owned_empty_entry_is_repaired() {
        let home = folder("repair");
        let p = format!("{home}/config/flatpak");
        // A plain directory, root's (an earlier build stopped before chown).
        std::fs::create_dir(&p).unwrap();
        assert_eq!(make_subvolume(&home, "flatpak", UID, GID), Ok(Outcome::Repaired));
        is_users_subvolume(&p);
        // An empty subvolume, root's (the earlier build's other leftover).
        drop_subvolume(&p);
        sh(&["btrfs", "-q", "subvolume", "create", &p]);
        assert_eq!(make_subvolume(&home, "flatpak", UID, GID), Ok(Outcome::Repaired));
        is_users_subvolume(&p);
    }

    #[test]
    #[ignore = "needs root and a btrfs mount: see NEEDS"]
    fn a_snapshots_placeholder_is_repaired() {
        let home = folder("snap");
        assert_eq!(make_subvolume(&home, "flatpak", UID, GID), Ok(Outcome::Made));
        std::fs::write(format!("{home}/config/flatpak/f"), b"x").unwrap();
        // A snapshot of config, as a restore would put it in place: its
        // nested subvolume shows as an empty placeholder.
        let restored = format!("{home}-restored");
        std::fs::create_dir(&restored).unwrap();
        sh(&["btrfs", "-q", "subvolume", "snapshot", &format!("{home}/config"), &format!("{restored}/config")]);
        let ph = std::fs::symlink_metadata(format!("{restored}/config/flatpak")).unwrap();
        eprintln!("placeholder: inode {}, uid {}, mode {:o}, dir {}", ph.ino(), ph.uid(), ph.mode(), ph.is_dir());
        assert_eq!(std::fs::read_dir(format!("{restored}/config/flatpak")).unwrap().count(), 0);
        assert_eq!(make_subvolume(&restored, "flatpak", UID, GID), Ok(Outcome::Repaired));
        is_users_subvolume(&format!("{restored}/config/flatpak"));
    }

    #[test]
    #[ignore = "needs root and a btrfs mount: see NEEDS"]
    fn other_entries_are_left() {
        let home = folder("left");
        let p = format!("{home}/config/flatpak");
        // The user's plain directory.
        std::fs::create_dir(&p).unwrap();
        std::os::unix::fs::chown(&p, Some(UID), Some(GID)).unwrap();
        let r = make_subvolume(&home, "flatpak", UID, GID).unwrap();
        assert!(matches!(&r, Outcome::Left(s) if s.contains("plain directory")), "{r:?}");
        assert_ne!(std::fs::symlink_metadata(&p).unwrap().ino(), 256);
        std::fs::remove_dir(&p).unwrap();
        // A directory not the user's, not empty.
        std::fs::create_dir(&p).unwrap();
        std::fs::write(format!("{p}/keep"), b"x").unwrap();
        let r = make_subvolume(&home, "flatpak", UID, GID).unwrap();
        assert!(matches!(&r, Outcome::Left(s) if s.contains("not empty")), "{r:?}");
        assert!(Path::new(&format!("{p}/keep")).exists());
        std::fs::remove_dir_all(&p).unwrap();
        // A link to a directory outside: not followed, the target untouched.
        let outside = format!("{home}-outside");
        std::fs::create_dir(&outside).unwrap();
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink(&outside, &p).unwrap();
        let r = make_subvolume(&home, "flatpak", UID, GID).unwrap();
        assert!(matches!(&r, Outcome::Left(s) if s.contains("symbolic link")), "{r:?}");
        assert!(std::fs::symlink_metadata(&p).unwrap().file_type().is_symlink());
        let m = std::fs::symlink_metadata(&outside).unwrap();
        assert_eq!((m.uid(), m.mode() & 0o7777, std::fs::read_dir(&outside).unwrap().count()), (0, 0o755, 0));
        // A file.
        std::fs::remove_file(&p).unwrap();
        std::fs::write(&p, b"").unwrap();
        let r = make_subvolume(&home, "flatpak", UID, GID).unwrap();
        assert!(matches!(&r, Outcome::Left(s) if s.contains("a file")), "{r:?}");
    }

    #[test]
    #[ignore = "needs root and a btrfs mount: see NEEDS"]
    fn at_signin_reports_and_never_fails() {
        let home = folder("signin");
        let first = at_signin(&home, UID, GID).unwrap();
        assert!(first.contains("config/flatpak made") && first.contains("config/cache made"), "{first}");
        assert_eq!(at_signin(&home, UID, GID), None);
        drop_subvolume(&format!("{home}/config/cache"));
        std::os::unix::fs::symlink("/tmp", format!("{home}/config/cache")).unwrap();
        let r = at_signin(&home, UID, GID).unwrap();
        assert!(r.contains("symbolic link"), "{r}");
    }
}
