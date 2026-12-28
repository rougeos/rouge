//! The holder: the person's network, and the two user namespaces it lives in.
//!
//! H is mapped as rootless Podman maps: the person is 0 and their subordinate
//! IDs follow. It owns the network and a mount namespace, so that Podman can
//! join it as it would its own. M is a user namespace inside H where the
//! person has their own number again: apps run there, with no right over the
//! network, which H owns.
//!
//! Three processes: the one that started (answers names and watches), the one
//! that stays in H, and the one that stays in M.

use crate::names;
use crate::sys::{self, ok, Res};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::Command;

/// Where the holder says who it is, in the person's runtime folder.
pub fn folder(uid: u32) -> PathBuf {
    PathBuf::from(format!("/run/user/{uid}/rouge-person-net"))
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
    let name = sys::user_name(uid);
    for (tool, file, own) in [("newuidmap", "/etc/subuid", uid), ("newgidmap", "/etc/subgid", gid)] {
        let lines = map(own, uid, name.as_deref(), &std::fs::read_to_string(file).unwrap_or_default());
        if lines.len() > 1 {
            let done = Command::new(format!("/usr/bin/{tool}"))
                .arg(pid.to_string())
                .args(lines.iter().flatten().map(u32::to_string))
                .status()
                .map_err(|e| format!("{tool}: {e}"))?;
            if !done.success() {
                return Err(format!("{tool} failed"));
            }
        } else {
            // No ranges of their own: the network still works, containers do not.
            sys::journal(4, &format!("no subordinate IDs in {file}"));
            let short = if tool == "newuidmap" { "uid_map" } else { "gid_map" };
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

/// The process that stays in H. Makes everything, then waits for M to end.
fn in_h(main: &mut UnixStream, uid: u32, gid: u32) -> Res<()> {
    sys::child();
    sys::unshare(libc::CLONE_NEWUSER)?;
    unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 1) };
    say(main, b"u")?;
    hear::<1>(main)?; // the maps are written
    sys::unshare(libc::CLONE_NEWNS | libc::CLONE_NEWNET)?;
    ok("mount", unsafe {
        libc::mount(std::ptr::null(), c"/".as_ptr(), std::ptr::null(), libc::MS_REC | libc::MS_SLAVE, std::ptr::null())
    } as i64)?;
    sys::loopback_up()?;
    let udp = std::net::UdpSocket::bind(names::HERE).map_err(|e| format!("names (UDP): {e}"))?;
    let tcp = std::net::TcpListener::bind(names::HERE).map_err(|e| format!("names (TCP): {e}"))?;
    sys::send_two(main, [udp.as_raw_fd(), tcp.as_raw_fd()])?;
    drop((udp, tcp));

    let (mut here, mut there) = UnixStream::pair().map_err(|e| format!("socketpair: {e}"))?;
    let m = sys::fork()?;
    if m == 0 {
        drop(here);
        let made = (|| -> Res<()> {
            sys::child();
            sys::unshare(libc::CLONE_NEWUSER)?;
            unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 1) };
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
        loop {
            unsafe { libc::pause() };
        }
    }
    drop(there);
    hear::<1>(&mut here)?;
    say(main, &m.to_le_bytes())?;
    let mut status = 0;
    unsafe { libc::waitpid(m, &mut status, 0) };
    Err("the process in the inner namespace ended".into())
}

/// Forks the process that answers names.
fn answer(udp: &std::os::fd::OwnedFd, tcp: &std::os::fd::OwnedFd) -> Res<i32> {
    let pid = sys::fork()?;
    if pid == 0 {
        sys::child();
        let (udp, tcp) = match (udp.try_clone(), tcp.try_clone()) {
            (Ok(u), Ok(t)) => (u.into(), t.into()),
            _ => std::process::exit(1),
        };
        names::serve(udp, tcp);
        std::process::exit(1);
    }
    Ok(pid)
}

pub fn hold() -> Res<()> {
    let (uid, gid) = (sys::uid(), sys::gid());
    if !sys::is_person(uid) {
        return Ok(());
    }
    let dir = folder(uid);
    let state = dir.join("holder");
    match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(format!("{}: {e}", dir.display())),
        _ => {}
    }
    // Whatever mode someone of the person's made it with.
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).map_err(|e| format!("{}: {e}", dir.display()))?;
    let made = std::fs::symlink_metadata(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if !made.is_dir() || made.uid() != uid || made.mode() & 0o077 != 0 {
        return Err(format!("{} is not the person's own folder", dir.display()));
    }
    let _ = std::fs::remove_file(&state);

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
    hear::<1>(&mut here)?;
    write_maps(h, uid, gid)?;
    say(&mut here, b"w")?;
    let [udp, tcp] = sys::receive_two(&here)?;
    let m = i32::from_le_bytes(hear::<4>(&mut here)?);

    let mut names_pid = answer(&udp, &tcp)?;
    let new = dir.join("holder.new");
    std::fs::write(&new, format!("{h} {m}\n"))
        .and_then(|()| std::fs::rename(&new, &state))
        .map_err(|e| format!("{}: {e}", state.display()))?;

    loop {
        let mut status = 0;
        let ended = ok("wait", unsafe { libc::wait(&mut status) } as i64)? as i32;
        if ended == h {
            let _ = std::fs::remove_file(&state);
            return Err("the person's network ended".into());
        }
        if ended == names_pid {
            sys::journal(3, "the process that answers names ended; starting it again");
            std::thread::sleep(std::time::Duration::from_secs(1));
            names_pid = answer(&udp, &tcp)?;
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
