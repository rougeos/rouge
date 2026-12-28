//! Whoever goes into the person's network: the helper that joins it to the
//! computer's, Podman, and the sandboxes of apps.

use crate::hold::folder;
use crate::sys::{self, Res};
use std::ffi::OsString;
use std::fs::File;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};

/// The person's holder, checked to be theirs.
struct Holder {
    /// The process in H: the network, the mounts and H.
    h: OwnedFd,
    /// H itself and its network, held open, for what takes paths.
    user: File,
    net: File,
    /// The process in M.
    m: OwnedFd,
}

/// A process of the person's holder unit with a user namespace of their own,
/// and that namespace.
fn theirs(pid: i32, uid: u32) -> Res<(OwnedFd, File)> {
    let fd = sys::pidfd(pid)?;
    let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).map_err(|e| format!("cgroup of {pid}: {e}"))?;
    let ns = File::open(format!("/proc/{pid}/ns/user")).map_err(|e| format!("namespace of {pid}: {e}"))?;
    if !in_holder_unit(&cgroup, uid) || sys::owner(&ns)? != uid || sys::ended(&fd, 0) {
        return Err(format!("process {pid} is not the person's holder"));
    }
    Ok((fd, ns))
}

/// Whether /proc/PID/cgroup names the holder's unit of this person.
fn in_holder_unit(cgroup: &str, uid: u32) -> bool {
    let manager = format!("0::/user.slice/user-{uid}.slice/user@{uid}.service/");
    cgroup.lines().any(|l| l.starts_with(&manager) && l.ends_with("/rouge-person-net.service"))
}

fn read_holder(uid: u32) -> Res<Holder> {
    let dir = folder(uid);
    let made = std::fs::symlink_metadata(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if !made.is_dir() || made.uid() != uid || made.mode() & 0o077 != 0 {
        return Err(format!("{} is not the person's own folder", dir.display()));
    }
    let mut text = String::new();
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(dir.join("holder"))
        .and_then(|f| f.take(64).read_to_string(&mut text))
        .map_err(|e| format!("the holder's file: {e}"))?;
    let mut pids = text.split_whitespace().map(|p| p.parse::<i32>().ok().filter(|p| *p > 1));
    let (Some(Some(h)), Some(Some(m)), None) = (pids.next(), pids.next(), pids.next()) else {
        return Err("the holder's file is not two processes".into());
    };
    let ((h_fd, user), (m_fd, _)) = (theirs(h, uid)?, theirs(m, uid)?);
    let net = File::open(format!("/proc/{h}/ns/net")).map_err(|e| format!("network of {h}: {e}"))?;
    // Looked at again with everything open: while it lives, its number was
    // its own, so what is open is its.
    if sys::ended(&h_fd, 0) {
        return Err("the holder ended".into());
    }
    Ok(Holder { h: h_fd, user, net, m: m_fd })
}

/// Waits for the holder, up to `limit`.
fn wait_for_holder(uid: u32, limit: Duration) -> Res<Holder> {
    let start = Instant::now();
    loop {
        match read_holder(uid) {
            Ok(h) => return Ok(h),
            Err(e) if start.elapsed() >= limit => return Err(e),
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

fn run(command: &mut Command) -> Res<()> {
    let program = command.get_program().to_string_lossy().into_owned();
    Err(format!("{program}: {}", command.exec()))
}

/// Flatpak's launcher: `enter BWRAP ARGS...`. Into the network through H,
/// then into M, where the person has their own number. Without a holder the
/// sandbox gets a network of its own with nothing in it, never the computer's.
pub fn enter(mut args: Vec<OsString>) -> Res<()> {
    if args.is_empty() {
        return Err("enter: no program".into());
    }
    let program = args.remove(0);
    let mut command = Command::new(&program);
    match wait_for_holder(sys::uid(), Duration::from_secs(5)) {
        Ok(holder) => {
            // Either both of these or no start: half way in is no place to be.
            sys::setns(&holder.h, libc::CLONE_NEWUSER | libc::CLONE_NEWNET)?;
            sys::setns(&holder.m, libc::CLONE_NEWUSER)?;
        }
        Err(e) => {
            sys::journal(4, &format!("an app starts with no network: {e}"));
            command.arg("--unshare-net");
        }
    }
    run(command.args(args))
}

/// Podman's service: into H as Podman's own user namespace, with its mounts
/// and the network. Never outside them.
pub fn podman(mut args: Vec<OsString>) -> Res<()> {
    if args.is_empty() {
        return Err("podman: no program".into());
    }
    let (uid, gid) = (sys::uid(), sys::gid());
    let holder = wait_for_holder(uid, Duration::from_secs(30))?;
    let folder = std::env::current_dir().ok();
    sys::setns(&holder.h, libc::CLONE_NEWUSER | libc::CLONE_NEWNS | libc::CLONE_NEWNET)?;
    if let Some(f) = folder {
        let _ = std::env::set_current_dir(f);
    }
    let program = args.remove(0);
    run(Command::new(program)
        .args(args)
        // What Podman sets for itself when it has made its namespace, so that
        // it takes this one for its own.
        .env("_CONTAINERS_USERNS_CONFIGURED", "done")
        .env("_CONTAINERS_ROOTLESS_UID", uid.to_string())
        .env("_CONTAINERS_ROOTLESS_GID", gid.to_string()))
}

/// Whether a connection to this computer's own address gets through.
fn reaches_here(address: &str) -> Res<bool> {
    let listener = TcpListener::bind(address).map_err(|e| format!("test socket {address}: {e}"))?;
    let at: SocketAddr = listener.local_addr().map_err(|e| format!("test socket: {e}"))?;
    Ok(TcpStream::connect_timeout(&at, Duration::from_millis(250)).is_ok())
}

/// A process of ours in H that holds the network open, for as long as the
/// helper lives. pasta opens the network's path after it has joined H, and
/// from there it may look into a process that is in H, not into this one.
fn keeper(holder: &Holder) -> Res<i32> {
    let (mut here, mut there) = UnixStream::pair().map_err(|e| format!("socketpair: {e}"))?;
    let pid = sys::fork()?;
    if pid == 0 {
        drop(here);
        match sys::setns(&holder.user, libc::CLONE_NEWUSER) {
            Ok(()) => {
                sys::child();
                if there.write_all(b"k").is_err() {
                    std::process::exit(1);
                }
                loop {
                    unsafe { libc::pause() };
                }
            }
            Err(e) => {
                sys::journal(3, &e);
                std::process::exit(1);
            }
        }
    }
    drop(there);
    here.read_exact(&mut [0]).map_err(|_| "no way into the person's namespace".to_string())?;
    Ok(pid)
}

/// The helper: pasta, between the person's network and the computer's. Its
/// unit keeps every socket of it off the interface that all traffic to this
/// computer takes; this looks that it does, each time, before anything.
pub fn helper() -> Res<()> {
    let uid = sys::uid();
    if !sys::is_person(uid) {
        return Err("the helper runs as a person".into());
    }
    for address in ["127.0.0.1:0", "[::1]:0"] {
        if reaches_here(address)? {
            return Err("this unit is not kept off the computer's own addresses: no network".into());
        }
    }
    // No limit: the unit is up before the person's manager has started much.
    let holder = loop {
        match read_holder(uid) {
            Ok(h) => break h,
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    };
    let keeper = keeper(&holder)?;
    // pasta closes what it inherits: it is given our open files by path, so a
    // process number that is used again does not matter.
    let mut pasta = Command::new("/usr/bin/pasta")
        .args(["--config-net", "-q", "-f"])
        // The name inside, whatever the computer's interface is called, and
        // when it has none.
        .args(["-I", "eth0"])
        // Left out, pasta offers this computer's ports inside and the apps'
        // ports outside.
        .args(["-t", "none", "-u", "none", "-T", "none", "-U", "none", "--no-map-gw"])
        // Addresses of its own, so that an app has its network before the
        // computer has one.
        .args(["-a", "10.0.2.15", "-n", "24", "-g", "10.0.2.2"])
        .args(["-a", "fd5a:7f2c:9b1e::15", "-g", "fe80::2"])
        .arg("--userns")
        .arg(format!("/proc/{}/fd/{}", std::process::id(), holder.user.as_raw_fd()))
        .arg("--netns")
        .arg(format!("/proc/{keeper}/fd/{}", holder.net.as_raw_fd()))
        .spawn()
        .map_err(|e| format!("pasta: {e}"))?;
    loop {
        if sys::ended(&holder.h, 500) {
            let _ = pasta.kill();
            let _ = pasta.wait();
            return Err("the person's network ended".into());
        }
        match pasta.try_wait() {
            Ok(None) => {}
            Ok(Some(status)) => return Err(format!("pasta ended: {status}")),
            Err(e) => return Err(format!("pasta: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::in_holder_unit;

    #[test]
    fn only_the_holder_unit_of_this_person() {
        let good = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/rouge-person-net.service\n";
        assert!(in_holder_unit(good, 1000));
        assert!(!in_holder_unit(good, 1001));
        assert!(!in_holder_unit("0::/user.slice/user-1000.slice/user@1000.service/app.slice/x.scope\n", 1000));
        assert!(!in_holder_unit("0::/user.slice/user-1000.slice/session-2.scope/rouge-person-net.service\n", 1000));
    }
}
