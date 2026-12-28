//! The holder: the person's network, and the two user namespaces it lives in.
//!
//! H is mapped as rootless Podman maps: the person is 0 and their subordinate
//! IDs follow. It owns the network and a mount namespace, so that Podman can
//! join it as it would its own. M is a user namespace inside H where the
//! person has their own number again: apps run there, with no right over the
//! network, which H owns.
//!
//! No process lives in any of them: the holder keeps them open, gives them to
//! whoever asks on its socket, and leaves them with the person's service
//! manager (the file descriptor store), so that a holder that ends and comes
//! back has the same network. Beside it, one child answers names.

use crate::names;
use crate::sys::{self, ok, Namespaces, Res};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, UdpSocket};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixDatagram, UnixListener, UnixStream};
use std::process::Command;
use std::time::Duration;

/// Everything that is kept, by the names it has in the store.
const KEPT: [&str; 6] = ["user", "net", "mounts", "inner", "udp", "tcp"];

struct Kept {
    namespaces: Namespaces,
    udp: UdpSocket,
    tcp: TcpListener,
}

/// The ranges that /etc/subuid or /etc/subgid gives this account, as lines of
/// a map (inside, outside, count), with the account itself as 0.
pub fn map(own: u32, uid: u32, name: Option<&str>, file: &str) -> Vec<[u32; 3]> {
    let number = uid.to_string();
    let mut lines = vec![[0, own, 1]];
    let mut next = 1u32;
    for line in file.lines() {
        let mut f = line.trim().split(':');
        let (Some(who), Some(start), Some(count), None) = (f.next(), f.next(), f.next(), f.next()) else { continue };
        if who != number && Some(who) != name {
            continue;
        }
        let (Ok(start), Ok(count)) = (start.parse::<u32>(), count.parse::<u32>()) else { continue };
        let Some(after) = next.checked_add(count) else { continue };
        if count > 0 {
            lines.push([next, start, count]);
            next = after;
        }
    }
    lines
}

/// Writes the maps of the process `pid`, which has made a user namespace.
fn write_maps(pid: i32, uid: u32, gid: u32) -> Res<()> {
    let name = sys::user_name(uid)?;
    for (tool, file, short, own) in [("newuidmap", "/etc/subuid", "uid_map", uid), ("newgidmap", "/etc/subgid", "gid_map", gid)] {
        // No file gives nothing. One that cannot be read says nothing about
        // what the person has: an error, and tried again.
        let text = match std::fs::read_to_string(file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{file}: {e}")),
            read => read.unwrap_or_default(),
        };
        let lines = map(own, uid, name.as_deref(), &text);
        let long = lines.len() > 1
            && match Command::new(format!("/usr/bin/{tool}"))
                .arg(pid.to_string())
                .args(lines.iter().flatten().map(u32::to_string))
                .status()
            {
                Ok(s) => s.success(),
                Err(e) => {
                    sys::journal(3, &format!("{tool}: {e}"));
                    false
                }
            };
        if !long {
            // The network still works, containers do not.
            sys::journal(4, &format!("no subordinate IDs from {file}"));
            if short == "gid_map" {
                std::fs::write(format!("/proc/{pid}/setgroups"), "deny").map_err(|e| format!("setgroups: {e}"))?;
            }
            std::fs::write(format!("/proc/{pid}/{short}"), format!("0 {own} 1")).map_err(|e| format!("{short}: {e}"))?;
        }
    }
    Ok(())
}

fn say(to: &mut UnixStream, bytes: &[u8]) -> Res<()> {
    to.write_all(bytes).map_err(|e| format!("to the other process: {e}"))
}

fn hear<const N: usize>(from: &mut UnixStream) -> Res<[u8; N]> {
    let mut b = [0; N];
    from.read_exact(&mut b).map_err(|_| "the other process ended".to_string())?;
    Ok(b)
}

fn wait_for_ever() -> ! {
    loop {
        unsafe { libc::pause() };
    }
}

/// In a process of its own, which becomes H: makes the network, the mounts
/// and M, and stays until the holder has opened them.
fn in_h(main: &mut UnixStream, uid: u32, gid: u32) -> Res<()> {
    sys::unshare(libc::CLONE_NEWUSER)?;
    sys::child();
    say(main, b"u")?;
    hear::<1>(main)?; // the maps are written
    sys::unshare(libc::CLONE_NEWNS | libc::CLONE_NEWNET)?;
    ok("mount", unsafe {
        libc::mount(std::ptr::null(), c"/".as_ptr(), std::ptr::null(), libc::MS_REC | libc::MS_SLAVE, std::ptr::null())
    } as i64)?;
    loopback_up()?;
    // A new network lets nobody ping. The person's own group may, as on any
    // computer.
    std::fs::write("/proc/sys/net/ipv4/ping_group_range", "0 0").map_err(|e| format!("ping_group_range: {e}"))?;
    let udp = UdpSocket::bind(names::HERE).map_err(|e| format!("names (UDP): {e}"))?;
    let tcp = TcpListener::bind(names::HERE).map_err(|e| format!("names (TCP): {e}"))?;
    sys::send_files(main.as_raw_fd(), b"s", &[udp.as_raw_fd(), tcp.as_raw_fd()])?;
    drop((udp, tcp));

    let (mut here, mut there) = UnixStream::pair().map_err(|e| format!("socketpair: {e}"))?;
    let m = sys::fork()?;
    if m == 0 {
        drop(here);
        let made = (|| -> Res<()> {
            sys::unshare(libc::CLONE_NEWUSER)?;
            sys::child();
            let write = |file: &str, text: String| {
                std::fs::write(format!("/proc/self/{file}"), text).map_err(|e| format!("{file}: {e}"))
            };
            write("setgroups", "deny".into())?;
            write("uid_map", format!("{uid} 0 1"))?;
            write("gid_map", format!("{gid} 0 1"))?;
            say(&mut there, b"m")
        })();
        if let Err(e) = made {
            sys::journal(3, &e);
            std::process::exit(1);
        }
        wait_for_ever();
    }
    drop(there);
    hear::<1>(&mut here)?;
    say(main, &m.to_le_bytes())?;
    wait_for_ever();
}

/// Turns the loopback interface of this network on.
fn loopback_up() -> Res<()> {
    let s = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("socket: {e}"))?;
    unsafe {
        let mut req: libc::ifreq = std::mem::zeroed();
        req.ifr_name[0] = b'l' as _;
        req.ifr_name[1] = b'o' as _;
        ok("SIOCGIFFLAGS", libc::ioctl(s.as_raw_fd(), libc::SIOCGIFFLAGS as _, &mut req) as i64)?;
        req.ifr_ifru.ifru_flags |= libc::IFF_UP as libc::c_short;
        ok("SIOCSIFFLAGS", libc::ioctl(s.as_raw_fd(), libc::SIOCSIFFLAGS as _, &req) as i64)?;
    }
    Ok(())
}

/// A new network.
fn make(uid: u32, gid: u32) -> Res<Kept> {
    let (mut here, mut there) = UnixStream::pair().map_err(|e| format!("socketpair: {e}"))?;
    let h = sys::fork()?;
    if h == 0 {
        drop(here);
        if let Err(e) = in_h(&mut there, uid, gid) {
            sys::journal(3, &e);
        }
        std::process::exit(1);
    }
    drop(there);
    let made = (|| -> Res<Kept> {
        hear::<1>(&mut here)?;
        write_maps(h, uid, gid)?;
        say(&mut here, b"w")?;
        let [udp, tcp] = sys::receive_files::<2>(here.as_raw_fd())?;
        let m = i32::from_le_bytes(hear::<4>(&mut here)?);
        let open = |pid: i32, ns: &str| File::open(format!("/proc/{pid}/ns/{ns}")).map_err(|e| format!("{ns}: {e}"));
        Ok(Kept {
            namespaces: Namespaces { user: open(h, "user")?, net: open(h, "net")?, mounts: open(h, "mnt")?, inner: open(m, "user")? },
            udp: udp.into(),
            tcp: tcp.into(),
        })
    })();
    // Both processes end; what is open stays.
    sys::kill_and_reap(h);
    let kept = made?;
    kept.namespaces.check(uid)?;
    Ok(kept)
}

/// The files that the service manager hands to this start, by name.
fn handed() -> Vec<(String, OwnedFd)> {
    let ours = std::env::var("LISTEN_PID").ok().and_then(|p| p.parse::<u32>().ok()) == Some(std::process::id());
    let count: RawFd = std::env::var("LISTEN_FDS").ok().and_then(|n| n.parse().ok()).filter(|_| ours).unwrap_or(0);
    let names = std::env::var("LISTEN_FDNAMES").unwrap_or_default();
    names
        .split(':')
        .zip(3..3 + count)
        .map(|(name, fd)| {
            unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) };
            (name.to_owned(), unsafe { OwnedFd::from_raw_fd(fd) })
        })
        .collect()
}

/// One message to the service manager.
fn notify(text: &str, files: &[RawFd]) -> Res<()> {
    let Ok(to) = std::env::var("NOTIFY_SOCKET") else { return Ok(()) };
    let address = match to.strip_prefix('@') {
        Some(name) => SocketAddr::from_abstract_name(name),
        None => SocketAddr::from_pathname(&to),
    }
    .map_err(|e| format!("{to}: {e}"))?;
    let s = UnixDatagram::unbound().map_err(|e| format!("socket: {e}"))?;
    s.connect_addr(&address).map_err(|e| format!("{to}: {e}"))?;
    sys::send_files(s.as_raw_fd(), text.as_bytes(), files)
}

/// What the manager kept from the holder before, if all of it is there.
fn restore(uid: u32, files: &mut Vec<(String, OwnedFd)>) -> Option<Kept> {
    let mut take = |name: &str| {
        let at = files.iter().position(|(n, _)| n == name)?;
        Some(files.swap_remove(at).1)
    };
    let [user, net, mounts, inner, udp, tcp] = KEPT.map(&mut take);
    let kept = Kept {
        namespaces: Namespaces { user: user?.into(), net: net?.into(), mounts: mounts?.into(), inner: inner?.into() },
        udp: udp?.into(),
        tcp: tcp?.into(),
    };
    match kept.namespaces.check(uid) {
        Ok(()) => Some(kept),
        Err(e) => {
            sys::journal(3, &format!("what was kept is not taken: {e}"));
            None
        }
    }
}

fn store(kept: &Kept) -> Res<()> {
    let n = &kept.namespaces;
    let files = [n.user.as_raw_fd(), n.net.as_raw_fd(), n.mounts.as_raw_fd(), n.inner.as_raw_fd(), kept.udp.as_raw_fd(), kept.tcp.as_raw_fd()];
    for (name, file) in KEPT.iter().zip(files) {
        notify(&format!("FDSTORE=1\nFDNAME={name}\nFDPOLL=0"), &[file])?;
    }
    Ok(())
}

/// Forks the process that answers names; its pidfd.
fn answer(kept: &Kept) -> Res<(i32, OwnedFd)> {
    let pid = sys::fork()?;
    if pid == 0 {
        sys::child();
        let (Ok(udp), Ok(tcp)) = (kept.udp.try_clone(), kept.tcp.try_clone()) else { std::process::exit(1) };
        if let Err(e) = names::serve(udp, tcp) {
            sys::journal(3, &e);
        }
        std::process::exit(1);
    }
    Ok((pid, sys::pidfd(pid)?))
}

/// How many who asked stay connected, to learn that the holder has ended.
const STAYING: usize = 8;

pub fn hold() -> Res<()> {
    let (uid, gid) = (sys::uid(), sys::gid());
    if !sys::is_person(uid) {
        return Ok(());
    }
    let mut files = handed();
    let at = files.iter().position(|(n, _)| n == "listen").ok_or("no socket from the service manager")?;
    let listener = UnixListener::from(files.swap_remove(at).1);
    let kept = match restore(uid, &mut files) {
        Some(kept) => kept,
        None => {
            // What is left of an incomplete store is dropped first.
            for name in KEPT {
                notify(&format!("FDSTOREREMOVE=1\nFDNAME={name}"), &[])?;
            }
            let kept = make(uid, gid)?;
            store(&kept)?;
            kept
        }
    };
    let n = &kept.namespaces;
    let gives = [n.user.as_raw_fd(), n.net.as_raw_fd(), n.mounts.as_raw_fd(), n.inner.as_raw_fd()];

    let mut names_child: Option<(i32, OwnedFd)> = None;
    let mut wait = 1;
    let mut staying: Vec<UnixStream> = Vec::new();
    notify("READY=1", &[])?;
    loop {
        if names_child.is_none() {
            match answer(&kept) {
                Ok(child) => names_child = Some(child),
                Err(e) => sys::journal(3, &format!("names are not answered, tried again: {e}")),
            }
        }
        let mut watched = vec![(listener.as_raw_fd(), libc::POLLIN)];
        watched.extend(names_child.iter().map(|(_, fd)| (fd.as_raw_fd(), libc::POLLIN)));
        let first = watched.len();
        watched.extend(staying.iter().map(|s| (s.as_raw_fd(), libc::POLLIN)));
        let timeout = if names_child.is_none() { wait * 1000 } else { -1 };
        let got = sys::poll(&watched, timeout)?;
        if names_child.is_none() {
            wait = (wait * 2).min(60);
        }
        // Who has closed, or says anything, is let go.
        let mut at = first;
        staying.retain(|_| {
            at += 1;
            got[at - 1] == 0
        });
        if let Some((pid, _)) = names_child.as_ref().filter(|_| got[1] != 0) {
            unsafe { libc::waitpid(*pid, std::ptr::null_mut(), 0) };
            sys::journal(3, "the process that answers names ended; starting it again");
            names_child = None;
            std::thread::sleep(Duration::from_secs(1));
        }
        if got[0] != 0 {
            match listener.accept() {
                Ok((s, _)) => match sys::send_files(s.as_raw_fd(), b"1", &gives) {
                    Ok(()) => {
                        if staying.len() == STAYING {
                            staying.remove(0);
                        }
                        staying.push(s);
                    }
                    Err(e) => sys::journal(4, &e),
                },
                Err(e) => {
                    sys::journal(3, &format!("accept: {e}"));
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::map;

    #[test]
    fn the_person_is_zero_and_their_ranges_follow() {
        let file = "other:100000:65536\nnoa:200000:65536\n1000:300000:10\nbad line\n";
        assert_eq!(map(1000, 1000, Some("noa"), file), [[0, 1000, 1], [1, 200000, 65536], [65537, 300000, 10]]);
        assert_eq!(map(1001, 1001, Some("kim"), file), [[0, 1001, 1]]);
    }
}
