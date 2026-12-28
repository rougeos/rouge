//! The few calls of the kernel's that std has no word for.

use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixDatagram;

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

pub fn setns(fd: &impl AsRawFd, flags: libc::c_int) -> Res<()> {
    ok("setns", unsafe { libc::setns(fd.as_raw_fd(), flags) } as i64).map(drop)
}

pub fn pidfd(pid: i32) -> Res<OwnedFd> {
    let fd = ok("pidfd_open", unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) } as i64)?;
    Ok(unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
}

/// Waits until one of the files can be read or its other end is gone, or the
/// time is over (`ms` below 0: for ever). Says which.
pub fn poll(files: &[(RawFd, libc::c_short)], ms: i32) -> Res<Vec<libc::c_short>> {
    let mut p: Vec<libc::pollfd> = files.iter().map(|&(fd, events)| libc::pollfd { fd, events, revents: 0 }).collect();
    loop {
        let r = unsafe { libc::poll(p.as_mut_ptr(), p.len() as _, ms) };
        if r >= 0 {
            return Ok(p.iter().map(|x| x.revents).collect());
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return ok("poll", -1).map(|_| Vec::new());
        }
    }
}

/// Forks. The caller has one thread.
pub fn fork() -> Res<i32> {
    ok("fork", unsafe { libc::fork() } as i64).map(|p| p as i32)
}

pub fn kill_and_reap(pid: i32) {
    unsafe {
        libc::kill(pid, libc::SIGKILL);
        libc::waitpid(pid, std::ptr::null_mut(), 0);
    }
}

/// A child dies with its parent, and stays one that its owner may look at
/// (a change of user namespace would otherwise take that away, with the
/// files of /proc/self). Called after the last such change.
pub fn child() {
    unsafe {
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
        libc::prctl(libc::PR_SET_DUMPABLE, 1);
    }
}

#[repr(C, align(8))]
struct Control([u8; 128]);

/// The most open files of one message.
const MOST: usize = 8;

/// Sends `data` with open files through a connected socket.
pub fn send_files(to: RawFd, data: &[u8], files: &[RawFd]) -> Res<()> {
    assert!(files.len() <= MOST && !data.is_empty());
    let mut iov = libc::iovec { iov_base: data.as_ptr() as *mut _, iov_len: data.len() };
    let mut control = Control([0; 128]);
    let size = std::mem::size_of_val(files) as u32;
    unsafe {
        let mut msg: libc::msghdr = std::mem::zeroed();
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        if !files.is_empty() {
            msg.msg_control = control.0.as_mut_ptr().cast();
            msg.msg_controllen = libc::CMSG_SPACE(size) as _;
            let c = libc::CMSG_FIRSTHDR(&msg);
            (*c).cmsg_level = libc::SOL_SOCKET;
            (*c).cmsg_type = libc::SCM_RIGHTS;
            (*c).cmsg_len = libc::CMSG_LEN(size) as _;
            std::ptr::copy_nonoverlapping(files.as_ptr(), libc::CMSG_DATA(c).cast::<RawFd>(), files.len());
        }
        ok("sendmsg", libc::sendmsg(to, &msg, libc::MSG_NOSIGNAL) as i64).map(drop)
    }
}

/// Exactly `N` open files that came with one message.
pub fn receive_files<const N: usize>(from: RawFd) -> Res<[OwnedFd; N]> {
    let mut byte = [0u8; 16];
    let mut iov = libc::iovec { iov_base: byte.as_mut_ptr().cast(), iov_len: byte.len() };
    let mut control = Control([0; 128]);
    unsafe {
        let mut msg: libc::msghdr = std::mem::zeroed();
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        msg.msg_control = control.0.as_mut_ptr().cast();
        msg.msg_controllen = control.0.len() as _;
        if ok("recvmsg", libc::recvmsg(from, &mut msg, libc::MSG_CMSG_CLOEXEC) as i64)? == 0 {
            return Err("the other end closed".into());
        }
        let c = libc::CMSG_FIRSTHDR(&msg);
        let mut got = Vec::new();
        if !c.is_null() && (*c).cmsg_type == libc::SCM_RIGHTS {
            let n = ((*c).cmsg_len as usize - libc::CMSG_LEN(0) as usize) / std::mem::size_of::<RawFd>();
            for i in 0..n {
                got.push(OwnedFd::from_raw_fd(libc::CMSG_DATA(c).cast::<RawFd>().add(i).read_unaligned()));
            }
        }
        got.try_into().map_err(|_| "not the files that were to come".into())
    }
}

const NS_GET_USERNS: u32 = 0xb701;
const NS_GET_PARENT: u32 = 0xb702;
const NS_GET_OWNER_UID: u32 = 0xb704;

fn related(ns: &impl AsRawFd, request: u32) -> Res<File> {
    let fd = ok("namespace ioctl", unsafe { libc::ioctl(ns.as_raw_fd(), request as _) } as i64)?;
    Ok(unsafe { File::from_raw_fd(fd as RawFd) })
}

fn same(a: &File, b: &File) -> Res<bool> {
    let of = |f: &File| f.metadata().map(|m| (m.dev(), m.ino())).map_err(|e| format!("namespace: {e}"));
    Ok(of(a)? == of(b)?)
}

/// The namespaces of a person's network: H, the network, H's mounts, and M.
pub struct Namespaces {
    pub user: File,
    pub net: File,
    pub mounts: File,
    pub inner: File,
}

impl Namespaces {
    /// Whether these are what they are taken for: a user namespace of this
    /// person's that is not ours, its own network and mounts, and a user
    /// namespace of theirs inside it.
    pub fn check(&self, uid: u32) -> Res<()> {
        for ns in [&self.user, &self.inner] {
            let mut owner: libc::uid_t = u32::MAX;
            ok("NS_GET_OWNER_UID", unsafe { libc::ioctl(ns.as_raw_fd(), NS_GET_OWNER_UID as _, &mut owner) } as i64)?;
            if owner != uid {
                return Err("a namespace is not this person's".into());
            }
        }
        let ours = File::open("/proc/self/ns/user").map_err(|e| format!("our namespace: {e}"))?;
        if same(&self.user, &ours)?
            || !same(&related(&self.net, NS_GET_USERNS)?, &self.user)?
            || !same(&related(&self.mounts, NS_GET_USERNS)?, &self.user)?
            || !same(&related(&self.inner, NS_GET_PARENT)?, &self.user)?
        {
            return Err("the namespaces do not belong together".into());
        }
        Ok(())
    }
}

/// The name of an account, as /etc/subuid may give it.
pub fn user_name(uid: u32) -> Res<Option<String>> {
    unsafe {
        let mut entry: libc::passwd = std::mem::zeroed();
        let mut buffer = vec![0 as libc::c_char; 16384];
        let mut found = std::ptr::null_mut();
        match libc::getpwuid_r(uid, &mut entry, buffer.as_mut_ptr(), buffer.len(), &mut found) {
            0 if found.is_null() => Ok(None),
            0 => Ok(std::ffi::CStr::from_ptr(entry.pw_name).to_str().ok().map(str::to_owned)),
            e => Err(format!("the account {uid}: {}", io::Error::from_raw_os_error(e))),
        }
    }
}
