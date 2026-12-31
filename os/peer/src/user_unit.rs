//! Whether a process is one service of a person's own manager, in its
//! `session.slice`: for the desktop, which is told of a caller on the session
//! bus by a pidfd (GetConnectionCredentials, `ProcessFD`), as when it asks
//! whether that is the system's screen reader.

use crate::{group_of, sys, Kernel};
use std::os::fd::{AsRawFd, BorrowedFd};

/// True only when the process of `pidfd` is alive, runs with the user ID
/// `uid`, and its control group is exactly that of the service `unit` in the
/// `session.slice` of that person's manager, with nothing below it. Anything
/// that cannot be read or judged is false.
///
/// It says where the process is, and no more. Whether the unit's own files
/// are the image's is the caller's to ask of the manager. And a person's
/// unsandboxed program can start a unit of any name that is free, or move
/// itself into one (the crate's "What it cannot tell"): only a sandboxed app
/// cannot.
pub fn is_in_user_unit(pidfd: BorrowedFd<'_>, uid: u32, unit: &str) -> bool {
    // A pidfd can be read once its process has ended.
    let is_running = || {
        let mut p = libc::pollfd { fd: pidfd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one pollfd, for a descriptor that is open; it does not wait.
        unsafe { libc::poll(&mut p, 1, 0) == 0 }
    };
    match pidfd.try_clone_to_owned() {
        Ok(own) => judge(&sys::Real, &own, uid, unit, is_running),
        Err(_) => false,
    }
}

/// The rule, over what the kernel says: the group is read as for a caller.
pub(crate) fn judge<K: Kernel>(k: &K, pidfd: &K::Pidfd, uid: u32, unit: &str, is_running: impl Fn() -> bool) -> bool {
    if !unit.ends_with(".service") || unit.contains('/') {
        return false;
    }
    let Ok(a) = k.info(pidfd) else { return false };
    if a.pid <= 0 || a.euid != uid {
        return false;
    }
    let service = format!("/user.slice/user-{uid}.slice/user@{uid}.service/session.slice/{unit}");
    group_of(k, pidfd, a).is_ok_and(|path| path == service) && is_running()
}
