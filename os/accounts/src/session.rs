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
//! user's, so whatever changes it is done with the user's file identity: a
//! short-lived thread of the service unshares its file-system attributes
//! (so that its umask is its own), takes the user's fsgid and fsuid (its
//! real and effective IDs stay root's, so the user cannot signal it, and
//! the kernel drops its file capabilities, so every permission check is the
//! user's), sets umask 077 and makes the subvolume, which is then the
//! user's, 0700, from the moment it exists. The service never changes the
//! owner or mode of anything in the folder, and never removes anything in
//! it by name as root. The folder is reached through descriptors only,
//! with no link followed.
//!
//! What is already at the name is left alone, with one exception: the
//! empty placeholder that a restored snapshot of `config` shows in place
//! of a nested subvolume (inode 2 on btrfs), which is removed, by the same
//! kind of thread with the user's identity, and the subvolume made again.
//! Anything else is left and reported in the sign-in's reply.

use crate::steps::Res;
use crate::sys;
use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::mpsc;
use std::time::Duration;

/// BTRFS_IOC_SUBVOL_CREATE: _IOW(0x94, 14, struct btrfs_ioctl_vol_args),
/// the same number on every architecture.
const BTRFS_IOC_SUBVOL_CREATE: libc::c_ulong = 0x5000_940e;
const BTRFS_SUPER_MAGIC: i64 = 0x9123_683e;
/// The inode number of a subvolume's root directory, and of the empty
/// placeholder a snapshot shows in place of a nested subvolume, on btrfs.
const SUBVOL_ROOT_INO: u64 = 256;
const PLACEHOLDER_INO: u64 = 2;
/// How long the service waits for the thread that acts as the user.
const AS_USER_BOUND: Duration = Duration::from_secs(10);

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
    /// A snapshot's placeholder was there: removed and made.
    Repaired,
    /// The user's subvolume is there.
    Present,
    /// Something else is there; left as it is. The text says what.
    Left(String),
}

#[derive(Clone, Copy)]
pub(crate) enum Act {
    Create,
    Mkdir,
    RemoveDir,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() < 4088 && name != "." && name != ".." && !name.contains('/') && !name.contains('\0')
}

/// Run one act on `name` in the directory `dir` with the user's file
/// identity, in a thread of its own; waits at most AS_USER_BOUND.
pub(crate) fn as_user(dir: &OwnedFd, name: &str, uid: u32, gid: u32, act: Act) -> std::io::Result<()> {
    if uid == 0 || gid == 0 || !valid_name(name) {
        return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
    }
    let dir = dir.try_clone()?;
    let name = std::ffi::CString::new(name).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new().name("as-user".into()).spawn(move || {
        let _ = tx.send(as_user_here(&dir, &name, uid, gid, act));
    })?;
    match rx.recv_timeout(AS_USER_BOUND) {
        Ok(r) => r,
        Err(_) => Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "the thread acting as the user did not come back")),
    }
}

/// The thread's body. Its file identity and umask are its own after
/// unshare(CLONE_FS) and the raw setfsgid and setfsuid calls (the libc
/// wrappers of the set*id family change every thread of the process); the
/// thread ends after one act, so nothing else ever runs with them.
fn as_user_here(dir: &OwnedFd, name: &std::ffi::CStr, uid: u32, gid: u32, act: Act) -> std::io::Result<()> {
    let err = std::io::Error::last_os_error;
    // SAFETY: plain system calls on this thread's own attributes.
    unsafe {
        if libc::unshare(libc::CLONE_FS) != 0 {
            return Err(err());
        }
        libc::syscall(libc::SYS_setfsgid, gid as libc::c_long);
        libc::syscall(libc::SYS_setfsuid, uid as libc::c_long);
        // Each call returns the previous value whatever happens: ask again
        // with an invalid ID (which changes nothing) to see the current one.
        if libc::syscall(libc::SYS_setfsgid, -1 as libc::c_long) != gid as libc::c_long
            || libc::syscall(libc::SYS_setfsuid, -1 as libc::c_long) != uid as libc::c_long
        {
            return Err(std::io::Error::from_raw_os_error(libc::EPERM));
        }
        libc::umask(0o077);
        match act {
            Act::Create => {
                let mut args = VolArgs { fd: 0, name: [0; 4088] };
                let b = name.to_bytes();
                args.name[..b.len()].copy_from_slice(b);
                // The ioctl makes a subvolume named `name` in the open
                // directory, as the fsuid; it fails if anything has that
                // name (a link is never followed).
                if libc::ioctl(dir.as_raw_fd(), BTRFS_IOC_SUBVOL_CREATE as _, &args as *const VolArgs) != 0 {
                    return Err(err());
                }
            }
            Act::Mkdir => {
                if libc::mkdirat(dir.as_raw_fd(), name.as_ptr(), 0o700) != 0 {
                    return Err(err());
                }
            }
            Act::RemoveDir => {
                if libc::unlinkat(dir.as_raw_fd(), name.as_ptr(), libc::AT_REMOVEDIR) != 0 {
                    return Err(err());
                }
            }
        }
    }
    Ok(())
}

fn is_btrfs(fd: &OwnedFd) -> std::io::Result<bool> {
    // SAFETY: fstatfs fills the struct.
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatfs(fd.as_raw_fd(), &mut st) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(st.f_type as i64 == BTRFS_SUPER_MAGIC)
}

fn kind(st: &libc::stat) -> &'static str {
    match st.st_mode & libc::S_IFMT {
        libc::S_IFDIR => "a directory",
        libc::S_IFLNK => "a symbolic link",
        libc::S_IFREG => "a file",
        _ => "a special file",
    }
}

/// Make `config/<name>` beneath the folder's root `home` (a path the
/// service made or mounted) as the user's own subvolume.
pub fn make_subvolume(home: &str, name: &str, uid: u32, gid: u32) -> Res<Outcome> {
    let root = sys::open_dir(home)?;
    let config = sys::open_beneath(root.as_raw_fd(), "config", libc::O_RDONLY | libc::O_DIRECTORY, sys::Beneath::AnyMount)
        .map_err(|e| format!("{home}/config: {e}"))?;
    let at = format!("{home}/config/{name}");
    let err = |e: std::io::Error| format!("{at}: {e}");
    if !is_btrfs(&config).map_err(err)? {
        return Err(format!("{home}/config is not on btrfs"));
    }
    match as_user(&config, name, uid, gid, Act::Create) {
        Ok(()) => return Ok(Outcome::Made),
        Err(e) if e.raw_os_error() == Some(libc::EEXIST) => {}
        Err(e) => return Err(format!("{at}: making the subvolume as the user: {e}")),
    }
    let st = sys::stat_at(config.as_raw_fd(), name).map_err(err)?;
    if st.st_mode & libc::S_IFMT != libc::S_IFDIR {
        return Ok(Outcome::Left(format!("{at} is {}, left as it is", kind(&st))));
    }
    if st.st_ino == PLACEHOLDER_INO {
        // The kernel decides whether the user may remove it; never root.
        return match as_user(&config, name, uid, gid, Act::RemoveDir) {
            Ok(()) => match as_user(&config, name, uid, gid, Act::Create) {
                Ok(()) => Ok(Outcome::Repaired),
                Err(e) => Err(format!("{at}: making the subvolume again as the user: {e}")),
            },
            Err(e) => Ok(Outcome::Left(format!(
                "{at} is a snapshot's placeholder that the user may not remove ({e}); left as it is"
            ))),
        };
    }
    if st.st_uid == uid && st.st_ino == SUBVOL_ROOT_INO {
        return Ok(Outcome::Present);
    }
    if st.st_uid == uid {
        return Ok(Outcome::Left(format!(
            "{at} is a plain directory of the user's, not a subvolume; left as it is (a snapshot of config includes it)"
        )));
    }
    Ok(Outcome::Left(format!("{at} is a directory owned by uid {}; left as it is", st.st_uid)))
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
            Ok(Outcome::Repaired) => notes.push(format!("config/{name} repaired (a snapshot's placeholder was there)")),
            Ok(Outcome::Left(s)) | Err(s) => {
                rouge_peer::log!("{s}");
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
    fn root_owned_entries_are_left() {
        let home = folder("rootown");
        let p = format!("{home}/config/flatpak");
        // A plain directory, root's, empty: left, not removed.
        std::fs::create_dir(&p).unwrap();
        let r = make_subvolume(&home, "flatpak", UID, GID).unwrap();
        assert!(matches!(&r, Outcome::Left(s) if s.contains("owned by uid 0")), "{r:?}");
        assert_eq!(std::fs::symlink_metadata(&p).unwrap().uid(), 0);
        std::fs::remove_dir(&p).unwrap();
        // An empty subvolume, root's: left as well.
        sh(&["btrfs", "-q", "subvolume", "create", &p]);
        let r = make_subvolume(&home, "flatpak", UID, GID).unwrap();
        assert!(matches!(&r, Outcome::Left(s) if s.contains("owned by uid 0")), "{r:?}");
        let m = std::fs::symlink_metadata(&p).unwrap();
        assert_eq!((m.ino(), m.uid()), (256, 0));
    }

    #[test]
    #[ignore = "needs root and a btrfs mount: see NEEDS"]
    fn refused_where_the_user_may_not_write() {
        // config is root's, 0755: the permission check is the user's, so
        // the ioctl is refused and nothing is made.
        let home = folder("refused");
        std::os::unix::fs::chown(format!("{home}/config"), Some(0), Some(0)).unwrap();
        std::fs::set_permissions(format!("{home}/config"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let r = make_subvolume(&home, "flatpak", UID, GID);
        rouge_peer::log!("refused: {r:?}");
        assert!(matches!(&r, Err(s) if s.contains("Permission denied")), "{r:?}");
        assert!(!Path::new(&format!("{home}/config/flatpak")).exists());
        // The service's own threads are untouched: still root's file identity.
        let probe = format!("{home}/probe");
        std::fs::create_dir(&probe).unwrap();
        assert_eq!(std::fs::symlink_metadata(&probe).unwrap().uid(), 0);
    }

    #[test]
    fn bad_arguments_are_refused() {
        let d: OwnedFd = std::fs::File::open("/").unwrap().into();
        for (name, uid) in [("x", 0), ("", 5), (".", 5), ("..", 5), ("a/b", 5), ("a\0b", 5)] {
            let e = as_user(&d, name, uid, 5, Act::Create).unwrap_err();
            assert_eq!(e.raw_os_error(), Some(libc::EINVAL), "{name:?} {uid}");
        }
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
        rouge_peer::log!("placeholder: inode {}, uid {}, mode {:o}, dir {}", ph.ino(), ph.uid(), ph.mode(), ph.is_dir());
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
        assert!(matches!(&r, Outcome::Left(s) if s.contains("owned by uid 0")), "{r:?}");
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
