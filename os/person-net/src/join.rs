//! Whoever goes into the person's network: the helper that joins it to the
//! computer's, Podman, and the sandboxes of apps.

use crate::sys::{self, hear, say, Child, Namespaces, Res};
use std::ffi::OsString;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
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
    sys::connect_unix(format!("/proc/self/fd/{}/socket", folder.as_raw_fd()).as_ref()).map_err(|e| format!("{path}/socket: {e}"))
}

/// The namespaces from the holder, checked, and the connection, which ends
/// when the holder does. A holder that is starting is waited for on the
/// socket itself; where there is no socket yet, it is tried again, less and
/// less often. All of it is over after `limit` (none: never).
pub fn ask(uid: u32, limit: Option<Duration>) -> Res<(Namespaces, UnixStream)> {
    let end = limit.map(|l| Instant::now() + l);
    let left = || end.map(|e| e.saturating_duration_since(Instant::now()));
    let mut pause = Duration::from_millis(20);
    loop {
        let got = connect(uid).and_then(|s| {
            let ms = left().map_or(-1, |l| l.as_millis() as i32);
            if sys::poll(&[(s.as_raw_fd(), libc::POLLIN)], ms)?[0] == 0 {
                return Err("the holder does not answer".into());
            }
            let [user, net, mounts, inner] = sys::receive_files(s.as_raw_fd())?.map(Into::into);
            let ns = Namespaces { user, net, mounts, inner };
            ns.check(uid)?;
            Ok((ns, s))
        });
        match got {
            Err(_) if left() != Some(Duration::ZERO) => std::thread::sleep(left().map_or(pause, |l| l.min(pause))),
            got => return got,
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

/// Whether this unit is kept from sending to `to`. Only "not permitted" says
/// so. Where there is no way to it, no app gets there either; the loopback
/// interface is on every computer.
fn kept_off(to: SocketAddr) -> Res<()> {
    let any = if to.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
    let sent = UdpSocket::bind(any).and_then(|s| {
        s.set_broadcast(true)?;
        s.send_to(b"here?", to)
    });
    match sent.map_err(|e| (e.raw_os_error(), e)) {
        Err((Some(libc::EPERM), _)) => Ok(()),
        Err((Some(libc::ENETUNREACH | libc::EHOSTUNREACH | libc::EADDRNOTAVAIL | libc::EAFNOSUPPORT), _))
            if to.ip() != Ipv4Addr::LOCALHOST =>
        {
            Ok(())
        }
        Err((_, e)) => Err(format!("cannot tell whether this unit is kept off {to}: {e}: no network")),
        Ok(_) => Err(format!("this unit is not kept off the computer's own programs ({to}): no network")),
    }
}

/// A process of ours in H that holds the network open until pasta has it.
/// pasta closes what it inherits and opens the network's path after it has
/// joined H, from where it may look into a process that is in H, not into
/// this one. It makes the interface that pasta takes, and ends once it has.
///
/// pasta is handed nothing that is sent to a group. The unit's rule against it
/// is the other half: both are needed.
fn keeper(ns: &Namespaces, holder: &UnixStream) -> Res<Child> {
    let mut child = Child::new(|line| {
        sys::setns(&ns.user, libc::CLONE_NEWUSER)?;
        for not_needed in [ns.user.as_raw_fd(), ns.mounts.as_raw_fd(), ns.inner.as_raw_fd(), holder.as_raw_fd()] {
            unsafe { libc::close(not_needed) };
        }
        sys::setns(&ns.net, libc::CLONE_NEWNET)?;
        sys::open_to_look();
        // Broadcast and the third are how the two addresses of pasta's side
        // are asked for.
        let tun = sys::tap(INSIDE, &[PASTA, [0xff; 6], [0x33, 0x33, 0xff, 0, 0, 2]])?;
        sys::send_files(line.as_raw_fd(), b"t", &[tun.as_raw_fd()])?;
        // Two that have it open are one too many for pasta.
        drop(tun);
        say(line, b"k")?;
        while sys::link_flags(INSIDE, 0)? & libc::IFF_RUNNING == 0 && sys::poll(&[(line.as_raw_fd(), libc::POLLIN)], 50)?[0] == 0 {}
        Ok(())
    })?;
    let [tun] = sys::receive_files(child.line.as_raw_fd()).map_err(|_| "no way into the person's network, or no interface there")?;
    hear::<1>(&mut child.line)?;
    // The computer's root has the group 0, which no person and no app is in.
    // It is set from here, as a group is one of the caller's user namespace.
    sys::stays(&tun.into(), 0)?;
    Ok(child)
}

/// The network's interface inside, whatever the computer's is called, and
/// when it has none.
pub const INSIDE: &std::ffi::CStr = c"eth0";

/// The hardware address of pasta's side of it, pasta's own default.
const PASTA: [u8; 6] = [0x9a, 0x55, 0x9a, 0x55, 0x9a, 0x55];

/// The helper: pasta, between the person's network and the computer's. Its
/// unit keeps every socket of it off the interface that all traffic to this
/// computer takes; this looks that it does, each time, before anything.
pub fn helper() -> Res<()> {
    let uid = sys::uid();
    if !sys::is_person(uid) {
        return Err("the helper runs as a person".into());
    }
    for to in ["127.0.0.1:9", "[::1]:9", "224.0.0.251:9", "255.255.255.255:9", "[ff05::c]:9"] {
        kept_off(to.parse().expect("an address"))?;
    }
    // No limit: the helper starts beside the person's manager.
    let (ns, holder) = ask(uid, None)?;
    let keeper = keeper(&ns, &holder)?;
    let mut pasta = Command::new("/usr/bin/pasta")
        .args(["--config-net", "-q", "-f"])
        // It has the network open and needs no path to it: the keeper ends.
        .arg("--no-netns-quit")
        .args(["-I", INSIDE.to_str().expect("a name")])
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
        // Its side keeps its hardware address, also when a device at home has
        // one of these two addresses: else pasta takes over that device's.
        .args(["-M", &PASTA.map(|b| format!("{b:02x}")).join(":")])
        .args(["--map-guest-addr", "192.0.0.1", "--map-guest-addr", "fe80::2"])
        .arg("--userns")
        .arg(format!("/proc/{}/fd/{}", std::process::id(), ns.user.as_raw_fd()))
        .arg("--netns")
        .arg(format!("/proc/{}/fd/{}", keeper.pid, ns.net.as_raw_fd()))
        .spawn()
        .map_err(|e| format!("pasta: {e}"))?;
    let ended = follow(uid, &ns, holder, keeper, &mut pasta);
    let _ = pasta.kill();
    let _ = pasta.wait();
    ended
}

/// Keeps to the person's network, `ended` being whether the holder has: one
/// that comes back with the same network changes nothing; another network is
/// an error, which ends the unit, to be started again.
pub fn keep(uid: u32, ns: &Namespaces, holder: &mut Option<UnixStream>, ended: bool) -> Res<()> {
    if ended {
        *holder = None;
    } else if holder.is_none() {
        // One short try each time.
        if let Ok((now, s)) = ask(uid, Some(Duration::from_millis(200))) {
            if !sys::same(&now.net, &ns.net)? {
                return Err("the person has another network now".into());
            }
            *holder = Some(s);
        }
    }
    Ok(())
}

/// Waits for pasta.
fn follow(uid: u32, ns: &Namespaces, holder: UnixStream, keeper: Child, pasta: &mut std::process::Child) -> Res<()> {
    let pasta_ends = sys::pidfd(pasta.id() as i32)?;
    let (mut holder, mut keeper) = (Some(holder), Some(keeper));
    loop {
        let line = |s: Option<&UnixStream>| (s.map_or(-1, |s| s.as_raw_fd()), libc::POLLIN);
        let watched = [(pasta_ends.as_raw_fd(), libc::POLLIN), line(holder.as_ref()), line(keeper.as_ref().map(|k| &k.line))];
        let got = sys::poll(&watched, if holder.is_some() { -1 } else { 1000 })?;
        if got[0] != 0 {
            return Err(format!("pasta ended: {:?}", pasta.try_wait()));
        }
        if got[2] != 0 {
            keeper = None;
            // pasta has the interface, which is made anew each time.
            sys::notify("READY=1", &[])?;
        }
        keep(uid, ns, &mut holder, got[1] != 0)?;
    }
}
