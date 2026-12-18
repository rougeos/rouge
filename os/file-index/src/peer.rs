//! Who is on the other end of a socket (spec 32 section 1.2, spec 33
//! section 5.3): the peer's user from the kernel (`SO_PEERCRED`), the
//! process held by a pidfd (`SO_PEERPIDFD`) while its cgroup is read, and
//! the cgroup naming what it is. A process cannot leave its cgroup without
//! the service manager, which a sandboxed app cannot reach.

use std::io;
use std::os::fd::RawFd;

const SO_PEERPIDFD: libc::c_int = 77;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cred {
    pub pid: i32,
    pub uid: u32,
    /// The peer's cgroup, read while its pidfd held it.
    pub cgroup: String,
}

/// The peer's credentials and cgroup. Fails if the process has gone, and
/// fails closed if the kernel cannot give a pidfd for it (`SO_PEERPIDFD`,
/// Linux 6.5): a PID alone may name another process by the time its cgroup
/// is read.
pub fn cred(fd: RawFd) -> io::Result<Cred> {
    // SAFETY: getsockopt fills one ucred of the size given.
    let mut c: libc::ucred = unsafe { std::mem::zeroed() };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    if unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, libc::SO_PEERCRED, (&mut c as *mut libc::ucred).cast(), &mut len) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let mut pidfd: libc::c_int = -1;
    let mut plen = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: as above, one int.
    let pidfd = if unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, SO_PEERPIDFD, (&mut pidfd as *mut libc::c_int).cast(), &mut plen) } == 0 && pidfd >= 0 {
        Ok(crate::fsx::Fd(pidfd))
    } else {
        Err(io::Error::last_os_error())
    };
    held(c.pid, c.uid, pidfd, |pid| std::fs::read_to_string(format!("/proc/{pid}/cgroup")))
}

/// The peer's cgroup, read while `pidfd` holds the process; refused with
/// no pidfd, with no PID (a peer in another PID namespace), or if the
/// process is gone once the cgroup is read.
fn held(pid: i32, uid: u32, pidfd: io::Result<crate::fsx::Fd>, read: impl Fn(i32) -> io::Result<String>) -> io::Result<Cred> {
    let pidfd = pidfd.map_err(|e| io::Error::other(format!("no pidfd for the peer ({e}): refused")))?;
    if pid <= 0 {
        return Err(io::Error::other("the peer has no PID here"));
    }
    let cg = read(pid)?;
    // SAFETY: signal 0 to a pidfd only checks that the process lives.
    let r = unsafe { libc::syscall(libc::SYS_pidfd_send_signal, pidfd.raw(), 0, std::ptr::null::<libc::siginfo_t>(), 0) };
    let e = io::Error::last_os_error().raw_os_error();
    // Only ESRCH means gone. EPERM means alive but not ours to signal: the
    // root helper has no CAP_KILL, and another user's process is never its
    // to signal (found in the VM test, run 50281492877).
    if r != 0 && e != Some(libc::EPERM) {
        return Err(io::Error::other("the peer has gone"));
    }
    let cgroup = cg.lines().find_map(|l| l.strip_prefix("0::")).ok_or_else(|| io::Error::other("no cgroup v2 line"))?.trim().to_string();
    Ok(Cred { pid, uid, cgroup })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Caller {
    /// A process of the user's own session.slice: the desktop shell.
    Desktop,
    /// One of the system's own apps, by its app ID.
    SystemApp(String),
}

/// The query socket's rule: the same user, and either the desktop (the
/// user's session.slice) or one of `apps` (host apps on the image's list,
/// in their own scope or service, named by exactly that ID). A Flatpak
/// app's scope, an app started by a named launcher, an environment, another
/// user, root: refused.
pub fn caller(c: &Cred, my_uid: u32, apps: &[String]) -> Result<Caller, String> {
    if c.uid != my_uid {
        return Err(format!("uid {} is not this index's user", c.uid));
    }
    let base = format!("/user.slice/user-{my_uid}.slice/user@{my_uid}.service/");
    let rest = c.cgroup.strip_prefix(&base).ok_or_else(|| format!("cgroup {} is not this user's service manager's", c.cgroup))?;
    if rest.starts_with("session.slice/") {
        return Ok(Caller::Desktop);
    }
    if let Some(unit) = rest.strip_prefix("app.slice/") {
        if unit.contains('/') {
            return Err(format!("cgroup {} is below an app's unit", c.cgroup));
        }
        if let Some(id) = app_id(unit) {
            if let Some(a) = apps.iter().find(|a| **a == id) {
                return Ok(Caller::SystemApp(a.clone()));
            }
        }
    }
    Err(format!("cgroup {} is neither the desktop nor a system app", c.cgroup))
}

/// `app-<id>-<random>.scope`, `app-<id>@<random>.service` or
/// `app-<id>.service` (systemd's naming for desktop apps) to `<id>`,
/// unescaped. A raw '-' in what would be the ID means a launcher's name
/// before it (`app-<launcher>-<id>-...`): not an app the list can name, so
/// None. IDs on the list are reverse-DNS names, which hold no '-'.
fn app_id(unit: &str) -> Option<String> {
    let s = unit.strip_prefix("app-")?;
    let body = if let Some(b) = s.strip_suffix(".scope") {
        let (id, random) = b.rsplit_once('-')?;
        if random.is_empty() {
            return None;
        }
        id
    } else if let Some(b) = s.strip_suffix(".service") {
        match b.split_once('@') {
            Some((id, random)) if !random.is_empty() => id,
            Some(_) => return None,
            None => b,
        }
    } else {
        return None;
    };
    if body.is_empty() || body.contains('-') {
        return None;
    }
    Some(body.replace("\\x2d", "-"))
}

/// The root helper's rule: only the user's own index service may ask.
pub fn is_index_service(c: &Cred) -> bool {
    let u = c.uid;
    u != 0 && c.cgroup == format!("/user.slice/user-{u}.slice/user@{u}.service/session.slice/rouge-file-index.service")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(uid: u32, cg: &str) -> Cred {
        Cred { pid: 1, uid, cgroup: cg.into() }
    }

    #[test]
    fn the_desktop_and_system_apps_only() {
        let apps = vec!["org.rouge.Files".to_string()];
        let u = "/user.slice/user-1000.slice/user@1000.service";
        assert_eq!(caller(&c(1000, &format!("{u}/session.slice/rouge-shell.service")), 1000, &apps), Ok(Caller::Desktop));
        assert_eq!(caller(&c(1000, &format!("{u}/app.slice/app-org.rouge.Files-1234.scope")), 1000, &apps), Ok(Caller::SystemApp("org.rouge.Files".into())));
        assert_eq!(caller(&c(1000, &format!("{u}/app.slice/app-org.rouge.Files@ab12.service")), 1000, &apps), Ok(Caller::SystemApp("org.rouge.Files".into())));
        assert_eq!(caller(&c(1000, &format!("{u}/app.slice/app-org.rouge.Files.service")), 1000, &apps), Ok(Caller::SystemApp("org.rouge.Files".into())));
        for bad in [
            // Anything before the ID: a launcher's name, which a user's own
            // unit can claim (the suffix match took these).
            format!("{u}/app.slice/app-flatpak-org.rouge.Files-1234.scope"),
            format!("{u}/app.slice/app-podman-org.rouge.Files-1.scope"),
            format!("{u}/app.slice/app-gnome-org.rouge.Files@ab12.service"),
            format!("{u}/app.slice/app-evil.org.rouge.Files-1.scope"),
            format!("{u}/app.slice/app-org.rouge.Files.evil-1.scope"),
            format!("{u}/app.slice/app-org.rouge.Files-.scope"),
            format!("{u}/app.slice/app-org.rouge.Files@.service"),
            format!("{u}/app.slice/app-flatpak-org.example.App-99.scope"),
            format!("{u}/app.slice/run-u12.service"),
            format!("{u}/background.slice/x.service"),
            format!("{u}/app.slice/app-org.rouge.Files-1.scope/sub"),
            "/user.slice/user-1000.slice/session-3.scope".to_string(),
            "/system.slice/x.service".to_string(),
        ] {
            assert!(caller(&c(1000, &bad), 1000, &apps).is_err(), "{bad}");
        }
        assert!(caller(&c(1001, &format!("{u}/session.slice/x.service")), 1000, &apps).is_err());
        assert!(caller(&c(0, "/user.slice/user-0.slice/user@0.service/session.slice/x.service"), 1000, &apps).is_err());
    }

    #[test]
    fn no_pidfd_or_no_pid_is_refused() {
        let ok = |_: i32| Ok("0::/user.slice/x\n".to_string());
        // A kernel without SO_PEERPIDFD: refused, whatever the cgroup says.
        assert!(held(std::process::id() as i32, 1000, Err(io::Error::from_raw_os_error(libc::ENOPROTOOPT)), ok).is_err());
        // A peer with no PID in this namespace.
        // SAFETY: a pidfd of this process, owned by the Fd.
        let me = || crate::fsx::Fd(unsafe { libc::syscall(libc::SYS_pidfd_open, std::process::id(), 0) } as i32);
        assert!(held(0, 1000, Ok(me()), ok).is_err());
        // This process, held by its pidfd: accepted.
        let got = held(std::process::id() as i32, 1000, Ok(me()), ok).unwrap();
        assert_eq!(got.cgroup, "/user.slice/x");
    }

    #[test]
    fn only_the_index_service_may_ask_the_helper() {
        assert!(is_index_service(&c(1000, "/user.slice/user-1000.slice/user@1000.service/session.slice/rouge-file-index.service")));
        assert!(!is_index_service(&c(1001, "/user.slice/user-1000.slice/user@1000.service/session.slice/rouge-file-index.service")));
        assert!(!is_index_service(&c(1000, "/user.slice/user-1000.slice/user@1000.service/app.slice/rouge-file-index.service")));
        assert!(!is_index_service(&c(0, "/user.slice/user-0.slice/user@0.service/session.slice/rouge-file-index.service")));
    }
}
