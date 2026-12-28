//! Whoever goes into the person's network: the helper that joins it to the
//! computer's, Podman, and the sandboxes of apps.

use crate::sys::{self, Namespaces, Res};
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::UdpSocket;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};

/// The person's holder's socket, by way of its folder opened once: the folder
/// must be theirs and nobody else's to write.
fn connect(uid: u32) -> Res<UnixStream> {
    let path = format!("/run/user/{uid}/rouge-person-net");
    let folder = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(&path)
        .map_err(|e| format!("{path}: {e}"))?;
    let m = folder.metadata().map_err(|e| format!("{path}: {e}"))?;
    if m.uid() != uid || m.mode() & 0o022 != 0 {
        return Err(format!("{path} is not the person's own folder"));
    }
    UnixStream::connect(format!("/proc/self/fd/{}/socket", folder.as_raw_fd())).map_err(|e| format!("{path}/socket: {e}"))
}

/// The namespaces from the holder, checked, and the connection, which ends
/// when the holder does. A holder that is starting is waited for on the
/// socket itself; where there is no socket yet, it is tried again, less and
/// less often, up to `limit` (none: for ever).
fn ask(uid: u32, limit: Option<Duration>) -> Res<(Namespaces, UnixStream)> {
    let start = Instant::now();
    let mut pause = Duration::from_millis(20);
    loop {
        let left = limit.map(|l| l.saturating_sub(start.elapsed()).max(Duration::from_millis(100)));
        let got = connect(uid).and_then(|s| {
            s.set_read_timeout(left).map_err(|e| format!("socket: {e}"))?;
            let [user, net, mounts, inner] = sys::receive_files::<4>(s.as_raw_fd())?;
            let ns = Namespaces { user: user.into(), net: net.into(), mounts: mounts.into(), inner: inner.into() };
            ns.check(uid)?;
            Ok((ns, s))
        });
        match got {
            Ok(got) => return Ok(got),
            Err(e) if limit.is_some_and(|l| start.elapsed() >= l) => return Err(e),
            Err(_) => std::thread::sleep(pause),
        }
        pause = (pause * 2).min(Duration::from_secs(1));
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
    match ask(sys::uid(), Some(Duration::from_secs(5))) {
        Ok((ns, _)) => {
            // All of these or no start: half way in is no place to be.
            sys::setns(&ns.user, libc::CLONE_NEWUSER)?;
            sys::setns(&ns.net, libc::CLONE_NEWNET)?;
            sys::setns(&ns.inner, libc::CLONE_NEWUSER)?;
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
    let (ns, _) = ask(uid, Some(Duration::from_secs(30)))?;
    let folder = std::env::current_dir().ok();
    sys::setns(&ns.user, libc::CLONE_NEWUSER)?;
    sys::setns(&ns.net, libc::CLONE_NEWNET)?;
    sys::setns(&ns.mounts, libc::CLONE_NEWNS)?;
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

/// Whether this unit is kept from sending through the loopback interface to
/// `address`. Only "not permitted" says so. `None`: the computer has no such
/// address at all.
fn kept_off(address: &str) -> Res<Option<()>> {
    let listener = match UdpSocket::bind(address) {
        Ok(s) => s,
        Err(e) if address.starts_with('[') && matches!(e.raw_os_error(), Some(libc::EADDRNOTAVAIL | libc::EAFNOSUPPORT)) => {
            return Ok(None)
        }
        Err(e) => return Err(format!("test socket {address}: {e}")),
    };
    let at = listener.local_addr().map_err(|e| format!("test socket: {e}"))?;
    let sender = UdpSocket::bind(address).map_err(|e| format!("test socket {address}: {e}"))?;
    match sender.send_to(b"here?", at) {
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Ok(Some(())),
        Err(e) => Err(format!("cannot tell whether this unit is kept off {address}: {e}: no network")),
        Ok(_) => Err(format!("this unit is not kept off the computer's own addresses ({address}): no network")),
    }
}

/// A process of ours in H that holds the network open, for as long as the
/// helper lives. pasta closes what it inherits and opens the network's path
/// after it has joined H, from where it may look into a process that is in H,
/// not into this one.
fn keeper(ns: &Namespaces) -> Res<i32> {
    let (mut here, mut there) = UnixStream::pair().map_err(|e| format!("socketpair: {e}"))?;
    let pid = sys::fork()?;
    if pid == 0 {
        drop(here);
        match sys::setns(&ns.user, libc::CLONE_NEWUSER) {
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

fn inode(f: &File) -> Res<u64> {
    f.metadata().map(|m| m.ino()).map_err(|e| format!("namespace: {e}"))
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
        kept_off(address)?;
    }
    // No limit: the helper starts beside the person's manager.
    let (ns, holder) = ask(uid, None)?;
    let keeper = keeper(&ns)?;
    let mut pasta = Command::new("/usr/bin/pasta")
        .args(["--config-net", "-q", "-f"])
        // The name inside, whatever the computer's interface is called, and
        // when it has none.
        .args(["-I", "eth0"])
        // The largest packet, pasta's own default. pasta hands on what is in
        // a packet, not the packet, and none that is a piece of one: with a
        // smaller size a larger datagram is lost, and downloads are slower.
        .args(["-m", "65520"])
        // Left out, pasta offers this computer's ports inside and the apps'
        // ports outside.
        .args(["-t", "none", "-u", "none", "-T", "none", "-U", "none", "--no-map-gw"])
        // Addresses of its own, so that an app has its network before the
        // computer has one: IPv4 from the block for use inside one computer
        // (RFC 7335), and a private IPv6.
        .args(["-a", "192.0.0.2", "-n", "29", "-g", "192.0.0.1"])
        .args(["-a", "fd5a:7f2c:9b1e::15", "-g", "fe80::2"])
        .arg("--userns")
        .arg(format!("/proc/{}/fd/{}", std::process::id(), ns.user.as_raw_fd()))
        .arg("--netns")
        .arg(format!("/proc/{keeper}/fd/{}", ns.net.as_raw_fd()))
        .spawn()
        .map_err(|e| format!("pasta: {e}"))?;
    let ended = follow(uid, &ns, holder, &mut pasta);
    let _ = pasta.kill();
    let _ = pasta.wait();
    ended
}

/// Waits for pasta. A holder that ends and comes back with the same network
/// changes nothing; another network ends this helper, to be started again.
fn follow(uid: u32, ns: &Namespaces, holder: UnixStream, pasta: &mut std::process::Child) -> Res<()> {
    let pasta_ends = sys::pidfd(pasta.id() as i32)?;
    let mut holder = Some(holder);
    loop {
        let mut watched = vec![(pasta_ends.as_raw_fd(), libc::POLLIN)];
        watched.extend(holder.iter().map(|s| (s.as_raw_fd(), libc::POLLIN)));
        let got = sys::poll(&watched, if holder.is_some() { -1 } else { 1000 })?;
        if got[0] != 0 {
            return Err(format!("pasta ended: {:?}", pasta.try_wait()));
        }
        if holder.is_some() {
            if got[1] != 0 {
                holder = None;
            }
        } else if let Ok((now, s)) = ask(uid, Some(Duration::from_secs(5))) {
            if inode(&now.net)? != inode(&ns.net)? {
                return Err("the person has another network now".into());
            }
            holder = Some(s);
        }
    }
}
