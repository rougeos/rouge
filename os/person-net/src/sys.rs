//! The few calls of the kernel's that std has no word for.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::{UnixDatagram, UnixStream};

pub type Res<T> = Result<T, String>;

/// Says what failed, with the kernel's reason.
pub fn ok(what: &str, r: i64) -> Res<i64> {
    if r < 0 {
        Err(format!("{what}: {}", io::Error::last_os_error()))
    } else {
        Ok(r)
    }
}

pub fn uid() -> u32 {
    unsafe { libc::getuid() }
}

pub fn gid() -> u32 {
    unsafe { libc::getgid() }
}

/// An account of a person's: not root and not one of the system's.
pub fn is_person(uid: u32) -> bool {
    uid >= 1000 && uid != 65534
}

/// One line for the journal, and for whoever reads our errors.
pub fn journal(priority: u8, line: &str) {
    eprintln!("rouge-person-net: {line}");
    let line = line.replace('\n', " ");
    let message = format!("PRIORITY={priority}\nSYSLOG_IDENTIFIER=rouge-person-net\nMESSAGE={line}\n");
    if let Ok(s) = UnixDatagram::unbound() {
        let _ = s.send_to(message.as_bytes(), "/run/systemd/journal/socket");
    }
}

pub fn unshare(flags: libc::c_int) -> Res<()> {
    ok("unshare", unsafe { libc::unshare(flags) } as i64).map(drop)
}

pub fn setns(fd: &OwnedFd, flags: libc::c_int) -> Res<()> {
    ok("setns", unsafe { libc::setns(fd.as_raw_fd(), flags) } as i64).map(drop)
}

pub fn pidfd(pid: i32) -> Res<OwnedFd> {
    let fd = ok("pidfd_open", unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) } as i64)?;
    Ok(unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
}

/// Whether the process behind this pidfd has ended, waiting up to `ms`.
pub fn ended(pidfd: &OwnedFd, ms: i32) -> bool {
    let mut p = libc::pollfd { fd: pidfd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    unsafe { libc::poll(&mut p, 1, ms) > 0 }
}

/// Forks. The caller has one thread.
pub fn fork() -> Res<i32> {
    ok("fork", unsafe { libc::fork() } as i64).map(|p| p as i32)
}

/// A child dies with its parent, and stays one that its owner may look at
/// (a change of user namespace would otherwise take that away, with the
/// files of /proc/self).
pub fn child() {
    unsafe {
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
        libc::prctl(libc::PR_SET_DUMPABLE, 1);
    }
}

#[repr(C, align(8))]
struct Control([u8; 64]);

/// Sends two open files to the other end of a socket.
pub fn send_two(to: &UnixStream, files: [RawFd; 2]) -> Res<()> {
    let mut byte = [1u8];
    let mut iov = libc::iovec { iov_base: byte.as_mut_ptr().cast(), iov_len: 1 };
    let mut control = Control([0; 64]);
    unsafe {
        let mut msg: libc::msghdr = std::mem::zeroed();
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        msg.msg_control = control.0.as_mut_ptr().cast();
        msg.msg_controllen = libc::CMSG_SPACE(8) as _;
        let c = libc::CMSG_FIRSTHDR(&msg);
        (*c).cmsg_level = libc::SOL_SOCKET;
        (*c).cmsg_type = libc::SCM_RIGHTS;
        (*c).cmsg_len = libc::CMSG_LEN(8) as _;
        std::ptr::copy_nonoverlapping(files.as_ptr(), libc::CMSG_DATA(c).cast::<RawFd>(), 2);
        ok("sendmsg", libc::sendmsg(to.as_raw_fd(), &msg, 0) as i64).map(drop)
    }
}

/// The two files that `send_two` sent.
pub fn receive_two(from: &UnixStream) -> Res<[OwnedFd; 2]> {
    let mut byte = [0u8];
    let mut iov = libc::iovec { iov_base: byte.as_mut_ptr().cast(), iov_len: 1 };
    let mut control = Control([0; 64]);
    unsafe {
        let mut msg: libc::msghdr = std::mem::zeroed();
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        msg.msg_control = control.0.as_mut_ptr().cast();
        msg.msg_controllen = control.0.len() as _;
        ok("recvmsg", libc::recvmsg(from.as_raw_fd(), &mut msg, libc::MSG_CMSG_CLOEXEC) as i64)?;
        let c = libc::CMSG_FIRSTHDR(&msg);
        if c.is_null() || (*c).cmsg_type != libc::SCM_RIGHTS || (*c).cmsg_len as usize != libc::CMSG_LEN(8) as usize {
            return Err("the sockets for names did not arrive".into());
        }
        let mut got = [0 as RawFd; 2];
        std::ptr::copy_nonoverlapping(libc::CMSG_DATA(c).cast::<RawFd>(), got.as_mut_ptr(), 2);
        Ok(got.map(|f| OwnedFd::from_raw_fd(f)))
    }
}

/// Turns the loopback interface of this network on.
pub fn loopback_up() -> Res<()> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("socket: {e}"))?;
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

/// The user who made this user namespace.
pub fn owner(ns: &std::fs::File) -> Res<u32> {
    const NS_GET_OWNER_UID: u32 = 0xb704;
    let mut uid: libc::uid_t = u32::MAX;
    ok("NS_GET_OWNER_UID", unsafe { libc::ioctl(ns.as_raw_fd(), NS_GET_OWNER_UID as _, &mut uid) } as i64)?;
    Ok(uid)
}

/// The name of an account, as /etc/subuid may give it.
pub fn user_name(uid: u32) -> Option<String> {
    unsafe {
        let mut entry: libc::passwd = std::mem::zeroed();
        let mut buffer = vec![0 as libc::c_char; 16384];
        let mut found = std::ptr::null_mut();
        libc::getpwuid_r(uid, &mut entry, buffer.as_mut_ptr(), buffer.len(), &mut found);
        if found.is_null() {
            return None;
        }
        std::ffi::CStr::from_ptr(entry.pw_name).to_str().ok().map(str::to_owned)
    }
}
