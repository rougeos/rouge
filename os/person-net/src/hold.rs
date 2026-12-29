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
//! back has the same network. In the same loop it answers names.

use crate::names::{self, Names};
use crate::sys::{self, hear, ok, say, Child, Namespaces, Res};
use std::collections::HashMap;
use std::fs::File;
use std::net::{TcpListener, UdpSocket};
use std::os::unix::fs::MetadataExt;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::Command;
use std::time::{Duration, Instant};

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

/// Until the other process lets this one go, or has ended.
fn stay(line: &mut UnixStream) -> Res<()> {
    let _ = hear::<1>(line);
    Ok(())
}

/// In a process of its own, which becomes H: makes the network, the mounts
/// and M, and stays until the holder has opened them.
fn in_h(main: &mut UnixStream, uid: u32, gid: u32) -> Res<()> {
    sys::unshare(libc::CLONE_NEWUSER)?;
    sys::open_to_look();
    say(main, b"u")?;
    hear::<1>(main)?; // the maps are written
    sys::unshare(libc::CLONE_NEWNS | libc::CLONE_NEWNET)?;
    ok("mount", unsafe {
        libc::mount(std::ptr::null(), c"/".as_ptr(), std::ptr::null(), libc::MS_REC | libc::MS_SLAVE, std::ptr::null())
    } as i64)?;
    sys::link_flags(c"lo", libc::IFF_UP)?;
    // A new network lets nobody ping. The person's own group may, as on any
    // computer.
    std::fs::write("/proc/sys/net/ipv4/ping_group_range", "0 0").map_err(|e| format!("ping_group_range: {e}"))?;
    let mut m = Child::new(|line| {
        sys::unshare(libc::CLONE_NEWUSER)?;
        sys::open_to_look();
        for (file, text) in [("setgroups", "deny".into()), ("uid_map", format!("{uid} 0 1")), ("gid_map", format!("{gid} 0 1"))] {
            std::fs::write(format!("/proc/self/{file}"), text).map_err(|e| format!("{file}: {e}"))?;
        }
        say(line, b"m")?;
        stay(line)
    })?;
    hear::<1>(&mut m.line)?;
    say(main, &m.pid.to_le_bytes())?;
    stay(main)
}

/// A new network. Both processes end here; what is open stays.
fn make(uid: u32, gid: u32) -> Res<Namespaces> {
    let mut h = Child::new(|line| in_h(line, uid, gid))?;
    hear::<1>(&mut h.line)?;
    write_maps(h.pid, uid, gid)?;
    say(&mut h.line, b"w")?;
    let m = i32::from_le_bytes(hear::<4>(&mut h.line)?);
    let open = |pid: i32, ns: &str| File::open(format!("/proc/{pid}/ns/{ns}")).map_err(|e| format!("{ns}: {e}"));
    let ns = Namespaces { user: open(h.pid, "user")?, net: open(h.pid, "net")?, mounts: open(h.pid, "mnt")?, inner: open(m, "user")? };
    ns.check(uid)?;
    Ok(ns)
}

/// The two sockets inside the network on which names are asked for, made by a
/// child that goes in for it.
fn listeners(ns: &Namespaces) -> Res<(UdpSocket, TcpListener)> {
    let child = Child::new(|line| {
        sys::setns(&ns.user, libc::CLONE_NEWUSER)?;
        sys::setns(&ns.net, libc::CLONE_NEWNET)?;
        let udp = UdpSocket::bind(names::HERE).map_err(|e| format!("names (UDP): {e}"))?;
        let tcp = TcpListener::bind(names::HERE).map_err(|e| format!("names (TCP): {e}"))?;
        sys::send_files(line.as_raw_fd(), b"s", &[udp.as_raw_fd(), tcp.as_raw_fd()])
    })?;
    let [udp, tcp] = sys::receive_files(child.line.as_raw_fd())?;
    Ok((udp.into(), tcp.into()))
}

/// The files that the service manager hands to this start, by name.
fn handed() -> Vec<(String, OwnedFd)> {
    let ours = std::env::var("LISTEN_PID").ok().and_then(|p| p.parse::<u32>().ok()) == Some(std::process::id());
    let count: RawFd = std::env::var("LISTEN_FDS").ok().and_then(|n| n.parse().ok()).filter(|_| ours).unwrap_or(0);
    let names = std::env::var("LISTEN_FDNAMES").unwrap_or_default();
    names
        .split(':')
        .chain(std::iter::repeat(""))
        .zip(3..3 + count)
        .map(|(name, fd)| {
            unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) };
            (name.to_owned(), unsafe { OwnedFd::from_raw_fd(fd) })
        })
        .collect()
}

/// What the manager kept from the holder before: the four, each once.
fn restore(uid: u32, files: Vec<(String, OwnedFd)>) -> Res<Namespaces> {
    let whole = files.len() == 4;
    let mut files: HashMap<String, OwnedFd> = files.into_iter().collect();
    let mut take = |name| files.remove(name).filter(|_| whole).map(File::from).ok_or("not the four namespaces, each once");
    let ns = Namespaces { user: take("user")?, net: take("net")?, mounts: take("mounts")?, inner: take("inner")? };
    ns.check(uid)?;
    Ok(ns)
}

/// Says which network this is, in a file beside the socket: what stays in the
/// network learns from it that there is another one (os/services/environments).
fn note(ns: &Namespaces) -> Res<()> {
    let inode = ns.net.metadata().map_err(|e| format!("the network: {e}"))?.ino();
    let folder = format!("{}/rouge-person-net", std::env::var("XDG_RUNTIME_DIR").map_err(|_| "no XDG_RUNTIME_DIR")?);
    let new = format!("{folder}/network.new");
    std::fs::write(&new, format!("{inode}\n"))
        .and_then(|()| std::fs::rename(&new, format!("{folder}/network")))
        .map_err(|e| format!("{folder}/network: {e}"))
}

/// How many who asked stay connected, to learn that the holder has ended:
/// well over the programs that do. One past it takes the close for that end.
const STAYING: usize = 64;

/// How long after a failed start of the names the next one is tried.
const AGAIN: Duration = Duration::from_secs(10);

pub fn hold() -> Res<()> {
    let (uid, gid) = (sys::uid(), sys::gid());
    if !sys::is_person(uid) {
        return Ok(());
    }
    let mut files = handed();
    let at = files.iter().position(|(n, _)| n == "listen").ok_or("no socket from the service manager")?;
    let listener = UnixListener::from(files.swap_remove(at).1);
    listener.set_nonblocking(true).map_err(|e| format!("socket: {e}"))?;
    let kept: Vec<String> = files.iter().map(|(n, _)| n.clone()).collect();
    let ns = match restore(uid, files) {
        Ok(ns) => ns,
        Err(e) => {
            if !kept.is_empty() {
                sys::journal(3, &format!("what was kept is not taken: {e}"));
            }
            for name in kept {
                sys::notify(&format!("FDSTOREREMOVE=1\nFDNAME={name}"), &[])?;
            }
            let ns = make(uid, gid)?;
            for (name, file) in [("user", &ns.user), ("net", &ns.net), ("mounts", &ns.mounts), ("inner", &ns.inner)] {
                sys::notify(&format!("FDSTORE=1\nFDNAME={name}\nFDPOLL=0"), &[file.as_raw_fd()])?;
            }
            ns
        }
    };
    // The network is given out all the same.
    if let Err(e) = note(&ns) {
        sys::journal(3, &e);
    }
    let gives = [&ns.user, &ns.net, &ns.mounts, &ns.inner].map(|f| f.as_raw_fd());

    sys::notify("READY=1", &[])?;
    answer(&listener, &gives, AGAIN, || listeners(&ns).and_then(|(udp, tcp)| Names::new(udp, tcp, names::THERE)))
}

/// Gives the four files to whoever asks, and answers names: the holder's loop.
fn answer(listener: &UnixListener, gives: &[RawFd], again: Duration, mut begin: impl FnMut() -> Res<Names>) -> Res<()> {
    let mut names: Option<Names> = None;
    let mut next = Instant::now();
    let mut staying: Vec<UnixStream> = Vec::new();
    loop {
        if names.is_none() && Instant::now() >= next {
            // The network is given out all the same, and this tried again,
            // not at once: whoever asks wakes the loop.
            match begin() {
                Ok(n) => names = Some(n),
                Err(e) => {
                    sys::journal(3, &format!("names are not answered: {e}"));
                    next = Instant::now() + again;
                }
            }
        }
        let mut watched = vec![(listener.as_raw_fd(), libc::POLLIN)];
        watched.extend(staying.iter().map(|s| (s.as_raw_fd(), libc::POLLIN)));
        let first = watched.len();
        let wait = match &names {
            Some(n) => n.watch(&mut watched),
            None => sys::ms_until(Some(next)),
        };
        let got = sys::poll(&watched, wait)?;
        if let Some(n) = &mut names {
            n.turn(&got[first..]);
        }
        // Who has closed, or says anything, is let go.
        let mut said = got[1..first].iter();
        staying.retain(|_| said.next() == Some(&0));
        if got[0] != 0 {
            if let Some((s, _)) = sys::accepted(listener.accept()) {
                match sys::send_files(s.as_raw_fd(), b"1", gives) {
                    // Those who stay are never put out for one who comes and goes.
                    Ok(()) if staying.len() < STAYING => staying.push(s),
                    Ok(()) => {}
                    Err(e) => sys::journal(4, &e),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{answer, map};
    use crate::names::Names;
    use crate::sys;
    use std::io::{self, Read};
    use std::os::fd::AsRawFd;
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    /// The holder's loop, with names that never start: where it is asked, and
    /// how often it tried to start them.
    fn holder(name: &str, again: Duration) -> (SocketAddr, Arc<AtomicUsize>) {
        let at = SocketAddr::from_abstract_name(format!("rouge-hold-test-{}-{name}", std::process::id())).unwrap();
        let listener = UnixListener::bind_addr(&at).unwrap();
        listener.set_nonblocking(true).unwrap();
        let tries = Arc::new(AtomicUsize::new(0));
        let counted = tries.clone();
        std::thread::spawn(move || {
            let file = std::fs::File::open("/dev/null").unwrap();
            answer(&listener, &[file.as_raw_fd(); 4], again, || -> Result<Names, String> {
                counted.fetch_add(1, Ordering::SeqCst);
                Err("not here".into())
            })
        });
        (at, tries)
    }

    /// One who asks, and has been given the files.
    fn asks(at: &SocketAddr) -> UnixStream {
        let s = UnixStream::connect_addr(at).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        sys::receive_files::<4>(s.as_raw_fd()).unwrap();
        s
    }

    #[test]
    fn everybody_who_stays_is_kept() {
        let (at, _) = holder("stay", Duration::from_secs(10));
        let mut staying: Vec<UnixStream> = (0..20).map(|_| asks(&at)).collect();
        // Another one, so that the loop has been round since the last.
        asks(&at);
        for (n, s) in staying.iter_mut().enumerate() {
            s.set_nonblocking(true).unwrap();
            let heard = s.read(&mut [0]).map_err(|e| e.kind());
            assert_eq!(heard.err(), Some(io::ErrorKind::WouldBlock), "number {} was let go", n + 1);
        }
    }

    #[test]
    fn names_that_do_not_start_are_not_tried_again_for_each_who_asks() {
        let (at, tries) = holder("names", Duration::from_secs(60));
        for _ in 0..5 {
            asks(&at);
        }
        assert_eq!(tries.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn names_that_do_not_start_are_tried_again_in_time() {
        let (_, tries) = holder("later", Duration::from_millis(50));
        let end = Instant::now() + Duration::from_secs(3);
        while tries.load(Ordering::SeqCst) < 3 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(tries.load(Ordering::SeqCst) >= 3);
    }

    #[test]
    fn an_accept_that_keeps_failing_is_not_tried_at_once() {
        let began = Instant::now();
        let full: io::Result<()> = Err(io::Error::from_raw_os_error(libc::EMFILE));
        assert_eq!(sys::accepted(full), None);
        assert!(began.elapsed() >= Duration::from_millis(100));
    }

    #[test]
    fn the_person_is_zero_and_their_ranges_follow() {
        let file = "other:100000:65536\nnoa:200000:65536\n1000:300000:10\nbad line\n";
        assert_eq!(map(1000, 1000, Some("noa"), file), [[0, 1000, 1], [1, 200000, 65536], [65537, 300000, 10]]);
        assert_eq!(map(1001, 1001, Some("kim"), file), [[0, 1001, 1]]);
    }
}
