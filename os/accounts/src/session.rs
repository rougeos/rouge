//! What a folder needs for the user's session beyond its three folders
//! (spec 04 section 9.3, spec 03 section 4.1): `config/cache`, the
//! session's XDG_CACHE_HOME, which holds the user's Flatpak installation
//! (`config/cache/flatpak`, FLATPAK_USER_DIR). It is a btrfs subvolume of
//! its own, so that a snapshot of `config` leaves it out: everything in it
//! can be downloaded or rebuilt again.
//!
//! The session's variables themselves are set by PAM (own/rouge-signin,
//! own/rouge-session-env.conf) and by a systemd user environment generator
//! (own/50-rouge-session), not here.
//!
//! Made when the folder is made, and at each sign-in if it is missing (a
//! folder made before it existed, or the user removed it). The inside of
//! a folder is the owner's to change, so it is reached through descriptors
//! only, with no link followed: if anything at all is at `config/cache`,
//! it is left as it is.

use crate::steps::Res;
use crate::sys::{self, Beneath};
use std::os::fd::AsRawFd;

/// BTRFS_IOC_SUBVOL_CREATE: _IOW(0x94, 14, struct btrfs_ioctl_vol_args),
/// the same number on every architecture.
const BTRFS_IOC_SUBVOL_CREATE: libc::c_ulong = 0x5000_940e;

#[repr(C)]
struct VolArgs {
    fd: i64,
    name: [u8; 4088],
}

/// Make `config/cache` beneath the folder's root `home` (a path the
/// service made or mounted), owned by the user, 0700, as a subvolume.
/// Returns whether it was made (false: something was already there).
pub fn make_cache(home: &str, uid: u32, gid: u32) -> Res<bool> {
    let root = sys::open_dir(home)?;
    let config = sys::open_beneath(root.as_raw_fd(), "config", libc::O_RDONLY | libc::O_DIRECTORY, Beneath::AnyMount)
        .map_err(|e| format!("{home}/config: {e}"))?;
    match sys::stat_at(config.as_raw_fd(), "cache") {
        Ok(_) => return Ok(false),
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {}
        Err(e) => return Err(format!("{home}/config/cache: {e}")),
    }
    let mut args = VolArgs { fd: 0, name: [0; 4088] };
    args.name[..5].copy_from_slice(b"cache");
    // SAFETY: the ioctl reads a btrfs_ioctl_vol_args from a valid pointer;
    // it makes a subvolume named `cache` in the open directory, and fails
    // if anything has that name (a link is never followed).
    if unsafe { libc::ioctl(config.as_raw_fd(), BTRFS_IOC_SUBVOL_CREATE as _, &args as *const VolArgs) } != 0 {
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() == Some(libc::EEXIST) {
            return Ok(false);
        }
        return Err(format!("{home}/config/cache: making the subvolume: {e}"));
    }
    let cache = sys::open_beneath(config.as_raw_fd(), "cache", libc::O_RDONLY | libc::O_DIRECTORY, Beneath::AnyMount)
        .map_err(|e| format!("{home}/config/cache: {e}"))?;
    // SAFETY: an open descriptor of the new directory.
    if unsafe { libc::fchown(cache.as_raw_fd(), uid, gid) } != 0 || unsafe { libc::fchmod(cache.as_raw_fd(), 0o700) } != 0 {
        return Err(format!("{home}/config/cache: {}", std::io::Error::last_os_error()));
    }
    Ok(true)
}

/// At sign-in, with the folder attached at `home`: best effort, a failure
/// is reported in the reply and never fails the sign-in.
pub fn at_signin(home: &str, uid: u32, gid: u32) -> Option<String> {
    match make_cache(home, uid, gid) {
        Ok(true) => Some("config/cache made".into()),
        Ok(false) => None,
        Err(e) => {
            eprintln!("{home}: {e}");
            Some(e)
        }
    }
}
