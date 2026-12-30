//! The few calls of the kernel's that std has no word for.

use std::ffi::CStr;
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, SocketAddrV4, TcpStream, UdpSocket};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::{SocketAddr as LocalAddr, UnixDatagram, UnixStream};
use std::path::Path;
use std::time::Instant;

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
    let whole = line.replace('\n', " ");
    let message = format!("PRIORITY={priority}\nSYSLOG_IDENTIFIER=rouge-person-net\nMESSAGE={whole}\n");
    let sent = UnixDatagram::unbound().and_then(|s| s.send_to(message.as_bytes(), "/run/systemd/journal/socket")).is_ok();
    // In a unit, standard error is the journal already (systemd.exec(5)).
    let errors = std::fs::metadata("/proc/self/fd/2").map(|m| format!("{}:{}", m.dev(), m.ino()));
    if !sent || errors.ok() != std::env::var("JOURNAL_STREAM").ok() {
        eprintln!("rouge-person-net: {line}");
    }
}

/// One message to the service manager.
pub fn notify(text: &str, files: &[RawFd]) -> Res<()> {
    let Ok(to) = std::env::var("NOTIFY_SOCKET") else { return Ok(()) };
    let address = match to.strip_prefix('@') {
        Some(name) => LocalAddr::from_abstract_name(name),
        None => LocalAddr::from_pathname(&to),
    }
    .map_err(|e| format!("{to}: {e}"))?;
    let s = UnixDatagram::unbound().map_err(|e| format!("socket: {e}"))?;
    s.connect_addr(&address).map_err(|e| format!("{to}: {e}"))?;
    send_files(s.as_raw_fd(), text.as_bytes(), files)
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

/// The same call again for as long as a signal cuts it short.
pub fn again<T: PartialOrd + From<i8>>(mut call: impl FnMut() -> T) -> T {
    loop {
        let r = call();
        if r >= T::from(0) || io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return r;
        }
    }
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

/// For `poll`: the time until then, or for ever.
pub fn ms_until(next: Option<Instant>) -> i32 {
    next.map_or(-1, |t| t.saturating_duration_since(Instant::now()).as_millis() as i32 + 1)
}

/// A child that does one piece of work and ends. It is ended and reaped, if it
/// has not, when this is dropped.
pub struct Child {
    pub pid: i32,
    /// The other end of the socket that the work is given.
    pub line: UnixStream,
}

impl Child {
    /// The caller has one thread.
    pub fn new(work: impl FnOnce(&mut UnixStream) -> Res<()>) -> Res<Child> {
        let (line, mut theirs) = UnixStream::pair().map_err(|e| format!("socketpair: {e}"))?;
        let parent = std::process::id();
        let pid = ok("fork", unsafe { libc::fork() } as i64)? as i32;
        if pid == 0 {
            drop(line);
            // It ends with its parent, also in the middle of its work.
            unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) };
            if std::os::unix::process::parent_id() != parent {
                std::process::exit(1);
            }
            let done = work(&mut theirs);
            if let Err(e) = &done {
                journal(3, e);
            }
            std::process::exit(done.is_err() as i32);
        }
        Ok(Child { pid, line })
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        unsafe {
            libc::kill(self.pid, libc::SIGKILL);
            again(|| libc::waitpid(self.pid, std::ptr::null_mut(), 0));
        }
    }
}

pub fn say(to: &mut UnixStream, bytes: &[u8]) -> Res<()> {
    to.write_all(bytes).map_err(|e| format!("to the other process: {e}"))
}

pub fn hear<const N: usize>(from: &mut UnixStream) -> Res<[u8; N]> {
    let mut b = [0; N];
    from.read_exact(&mut b).map_err(|_| "the other process ended".to_string())?;
    Ok(b)
}

/// An address in one size, IPv4 as IPv6 writes it.
pub fn octets(a: IpAddr) -> [u8; 16] {
    match a {
        IpAddr::V4(a) => a.to_ipv6_mapped().octets(),
        IpAddr::V6(a) => a.octets(),
    }
}

/// Says a few addresses to the other process; `hear_addresses` takes them.
pub fn say_addresses(to: &mut UnixStream, all: &[IpAddr]) -> Res<()> {
    // As many as one byte can say.
    let all = &all[..all.len().min(255)];
    say(to, &[all.len() as u8])?;
    all.iter().try_for_each(|a| say(to, &octets(*a)))
}

pub fn hear_addresses(from: &mut UnixStream) -> Res<std::collections::BTreeSet<IpAddr>> {
    let [n] = hear(from)?;
    (0..n).map(|_| Ok(std::net::Ipv6Addr::from(hear::<16>(from)?).to_canonical())).collect()
}

/// Lets the other processes of this account look into this one (the files of
/// /proc/PID), which a change of user namespace takes away.
pub fn open_to_look() {
    unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 1) };
}

/// A stream socket on its way to `address`. Nothing waits for it to arrive.
fn connecting<A>(family: libc::c_int, address: &A, size: libc::socklen_t) -> io::Result<OwnedFd> {
    unsafe {
        let fd = libc::socket(family, libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC, 0);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let fd = OwnedFd::from_raw_fd(fd);
        if libc::connect(fd.as_raw_fd(), (address as *const A).cast(), size) < 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() != Some(libc::EINPROGRESS) {
                return Err(e);
            }
        }
        Ok(fd)
    }
}

/// An address as the kernel takes it.
fn address(a: SocketAddr) -> (libc::sockaddr_in6, libc::socklen_t) {
    let mut six: libc::sockaddr_in6 = unsafe { std::mem::zeroed() };
    match a {
        SocketAddr::V4(a) => {
            let four = (&mut six as *mut libc::sockaddr_in6).cast::<libc::sockaddr_in>();
            let sin_addr = libc::in_addr { s_addr: u32::from(*a.ip()).to_be() };
            // The shorter of the two, in the longer one's place.
            unsafe { *four = libc::sockaddr_in { sin_family: libc::AF_INET as _, sin_port: a.port().to_be(), sin_addr, sin_zero: [0; 8] } };
            (six, std::mem::size_of::<libc::sockaddr_in>() as _)
        }
        SocketAddr::V6(a) => {
            six.sin6_family = libc::AF_INET6 as _;
            six.sin6_port = a.port().to_be();
            six.sin6_addr.s6_addr = a.ip().octets();
            six.sin6_scope_id = a.scope_id();
            (six, std::mem::size_of::<libc::sockaddr_in6>() as _)
        }
    }
}

pub fn connect_tcp(to: SocketAddrV4) -> io::Result<TcpStream> {
    let (a, size) = address(to.into());
    connecting(libc::AF_INET, &a, size).map(TcpStream::from)
}

/// Connects a socket that blocks; its write time bounds the wait.
pub fn connect(s: &impl AsRawFd, to: SocketAddr) -> io::Result<()> {
    let (a, size) = address(to);
    match unsafe { libc::connect(s.as_raw_fd(), (&a as *const libc::sockaddr_in6).cast(), size) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

pub fn connect_unix(path: &Path) -> io::Result<UnixStream> {
    let mut a: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    a.sun_family = libc::AF_UNIX as _;
    let bytes = path.as_os_str().as_bytes();
    if bytes.len() >= a.sun_path.len() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    for (to, from) in a.sun_path.iter_mut().zip(bytes) {
        *to = *from as _;
    }
    connecting(libc::AF_UNIX, &a, std::mem::size_of_val(&a) as _).map(UnixStream::from)
}

/// What an accept gave. A client that is gone again is no matter; where this
/// computer has no room, a short pause.
pub fn accepted<T>(got: io::Result<T>) -> Option<T> {
    got.map_err(|e| {
        if !matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted | io::ErrorKind::ConnectionAborted) {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    })
    .ok()
}

#[repr(C, align(8))]
struct Control([u8; 128]);

/// The most open files of one message.
const MOST: usize = 8;

/// Sends `data` with open files through a connected socket.
pub fn send_files(to: RawFd, data: &[u8], files: &[RawFd]) -> Res<()> {
    assert!(files.len() <= MOST && !data.is_empty());
    let beside = (!files.is_empty()).then_some((libc::SOL_SOCKET, libc::SCM_RIGHTS, files));
    send(to, data, None, beside).map_err(|e| format!("sendmsg: {e}"))
}

/// One message, `to` an address where the socket has none, with a control
/// message `beside` it: its level, its type, what it says.
fn send<T: Copy>(by: RawFd, data: &[u8], to: Option<SocketAddr>, beside: Option<(libc::c_int, libc::c_int, &[T])>) -> io::Result<()> {
    let mut iov = libc::iovec { iov_base: data.as_ptr() as *mut _, iov_len: data.len() };
    let mut control = Control([0; 128]);
    let mut to = to.map(address);
    unsafe {
        let mut msg: libc::msghdr = std::mem::zeroed();
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        if let Some((a, size)) = &mut to {
            msg.msg_name = (a as *mut libc::sockaddr_in6).cast();
            msg.msg_namelen = *size;
        }
        if let Some((level, kind, what)) = beside {
            let size = std::mem::size_of_val(what);
            assert!(libc::CMSG_SPACE(size as _) as usize <= control.0.len());
            msg.msg_control = control.0.as_mut_ptr().cast();
            msg.msg_controllen = libc::CMSG_SPACE(size as _) as _;
            let c = libc::CMSG_FIRSTHDR(&msg);
            (*c).cmsg_level = level;
            (*c).cmsg_type = kind;
            (*c).cmsg_len = libc::CMSG_LEN(size as _) as _;
            std::ptr::copy_nonoverlapping(what.as_ptr().cast::<u8>(), libc::CMSG_DATA(c), size);
        }
        match again(|| libc::sendmsg(by, &msg, libc::MSG_NOSIGNAL)) {
            0.. => Ok(()),
            _ => Err(io::Error::last_os_error()),
        }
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
        if ok("recvmsg", again(|| libc::recvmsg(from, &mut msg, libc::MSG_CMSG_CLOEXEC)) as i64)? == 0 {
            return Err("the other end closed".into());
        }
        let c = libc::CMSG_FIRSTHDR(&msg);
        let mut got = Vec::new();
        if !c.is_null() && (*c).cmsg_level == libc::SOL_SOCKET && (*c).cmsg_type == libc::SCM_RIGHTS {
            let n = ((*c).cmsg_len as usize - libc::CMSG_LEN(0) as usize) / std::mem::size_of::<RawFd>();
            for i in 0..n {
                got.push(OwnedFd::from_raw_fd(libc::CMSG_DATA(c).cast::<RawFd>().add(i).read_unaligned()));
            }
        }
        if msg.msg_flags & libc::MSG_CTRUNC != 0 {
            got.clear();
        }
        got.try_into().map_err(|_| "not the files that were to come".into())
    }
}

const NS_GET_USERNS: u32 = 0xb701;
const NS_GET_PARENT: u32 = 0xb702;
const NS_GET_NSTYPE: u32 = 0xb703;
const NS_GET_OWNER_UID: u32 = 0xb704;

fn related(ns: &impl AsRawFd, request: u32) -> Res<File> {
    let fd = ok("namespace ioctl", unsafe { libc::ioctl(ns.as_raw_fd(), request as _) } as i64)?;
    Ok(unsafe { File::from_raw_fd(fd as RawFd) })
}

pub fn same(a: &File, b: &File) -> Res<bool> {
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
        for (ns, kind) in [
            (&self.user, libc::CLONE_NEWUSER),
            (&self.net, libc::CLONE_NEWNET),
            (&self.mounts, libc::CLONE_NEWNS),
            (&self.inner, libc::CLONE_NEWUSER),
        ] {
            if ok("NS_GET_NSTYPE", unsafe { libc::ioctl(ns.as_raw_fd(), NS_GET_NSTYPE as _) } as i64)? != kind as i64 {
                return Err("a namespace is not of the kind it is given for".into());
            }
        }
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

fn link(name: &CStr) -> libc::ifreq {
    let mut req: libc::ifreq = unsafe { std::mem::zeroed() };
    for (to, from) in req.ifr_name.iter_mut().zip(name.to_bytes()) {
        *to = *from as _;
    }
    req
}

/// The flags of an interface of the network that this process is in, after
/// ADD is set too.
pub fn link_flags(name: &CStr, add: libc::c_int) -> Res<libc::c_int> {
    let s = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("socket: {e}"))?;
    let mut req = link(name);
    unsafe {
        ok("SIOCGIFFLAGS", libc::ioctl(s.as_raw_fd(), libc::SIOCGIFFLAGS as _, &mut req) as i64)?;
        req.ifr_ifru.ifru_flags |= add as libc::c_short;
        if add != 0 {
            ok("SIOCSIFFLAGS", libc::ioctl(s.as_raw_fd(), libc::SIOCSIFFLAGS as _, &req) as i64)?;
        }
        Ok(req.ifr_ifru.ifru_flags.into())
    }
}

/// A new interface NAME, in place of one that was left, for a program that
/// takes it later: that one is handed only what is sent to the hardware
/// addresses TO. It is there as long as this file, or for good after `stays`.
pub fn tap(name: &CStr, to: &[[u8; 6]]) -> Res<File> {
    let open = || {
        let tun = File::options().read(true).write(true).open("/dev/net/tun").map_err(|e| format!("/dev/net/tun: {e}"))?;
        let mut req = link(name);
        req.ifr_ifru.ifru_flags = (libc::IFF_TAP | libc::IFF_NO_PI) as _;
        let r = unsafe { libc::ioctl(tun.as_raw_fd(), libc::TUNSETIFF as _, &mut req) };
        if r < 0 && io::Error::last_os_error().raw_os_error() == Some(libc::EBUSY) {
            return Err("another program holds the interface of the person's network".into());
        }
        ok("TUNSETIFF", r as i64).map(|_| tun)
    };
    let left = open()?;
    ok("TUNSETPERSIST", unsafe { libc::ioctl(left.as_raw_fd(), libc::TUNSETPERSIST as _, 0) } as i64)?;
    drop(left);
    let tun = open()?;
    let mut only = [0, to.len() as u16].map(u16::to_ne_bytes).concat();
    only.extend(to.concat());
    ok("TUNSETTXFILTER", unsafe { libc::ioctl(tun.as_raw_fd(), libc::TUNSETTXFILTER as _, only.as_ptr()) } as i64)?;
    Ok(tun)
}

/// Lets the interface stay when nobody has it open. Only who has the right
/// over its network may take it then, or is in GROUP of this process's user
/// namespace.
pub fn stays(tun: &File, group: libc::gid_t) -> Res<()> {
    ok("TUNSETGROUP", unsafe { libc::ioctl(tun.as_raw_fd(), libc::TUNSETGROUP as _, group) } as i64)?;
    ok("TUNSETPERSIST", unsafe { libc::ioctl(tun.as_raw_fd(), libc::TUNSETPERSIST as _, 1) } as i64).map(drop)
}

/// A UDP socket that is not bound yet.
pub fn udp(six: bool) -> Res<OwnedFd> {
    let family = if six { libc::AF_INET6 } else { libc::AF_INET };
    let fd = ok("socket", unsafe { libc::socket(family, libc::SOCK_DGRAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC, 0) } as i64)?;
    Ok(unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
}

pub fn bind(s: &OwnedFd, to: SocketAddr) -> Res<()> {
    let (a, size) = address(to);
    ok("bind", unsafe { libc::bind(s.as_raw_fd(), (&a as *const libc::sockaddr_in6).cast(), size) } as i64).map(drop)
}

/// Sets one option of a socket, as the kernel's own type for it.
pub fn set<T>(s: &OwnedFd, level: libc::c_int, name: libc::c_int, value: &T) -> Res<()> {
    let size = std::mem::size_of::<T>() as _;
    let r = unsafe { libc::setsockopt(s.as_raw_fd(), level, name, (value as *const T).cast(), size) };
    ok(&format!("option {level}/{name}"), r as i64).map(drop)
}

/// Sends from `from`, which need not be an address of this network if the
/// socket was given the right to that, by the interface `link`.
pub fn send_from(s: &UdpSocket, said: &[u8], to: SocketAddr, from: IpAddr, link: u32) -> io::Result<()> {
    match from {
        IpAddr::V4(a) => {
            let from = libc::in_addr { s_addr: u32::from(a).to_be() };
            let info = libc::in_pktinfo { ipi_ifindex: link as _, ipi_spec_dst: from, ipi_addr: libc::in_addr { s_addr: 0 } };
            send(s.as_raw_fd(), said, Some(to), Some((libc::IPPROTO_IP, libc::IP_PKTINFO, &[info])))
        }
        IpAddr::V6(a) => {
            let info = libc::in6_pktinfo { ipi6_addr: libc::in6_addr { s6_addr: a.octets() }, ipi6_ifindex: link };
            send(s.as_raw_fd(), said, Some(to), Some((libc::IPPROTO_IPV6, libc::IPV6_PKTINFO, &[info])))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" fn nothing(_: libc::c_int) {}

    /// A signal in the middle of a wait for the other process is not its end.
    #[test]
    fn an_interrupted_wait_is_not_an_end() {
        unsafe {
            let mut a: libc::sigaction = std::mem::zeroed();
            a.sa_sigaction = nothing as *const () as usize;
            libc::sigaction(libc::SIGUSR1, &a, std::ptr::null_mut());
        }
        let (ours, theirs) = UnixStream::pair().unwrap();
        let (send, id) = std::sync::mpsc::channel();
        let waits = std::thread::spawn(move || {
            send.send(unsafe { libc::pthread_self() }).unwrap();
            receive_files::<1>(ours.as_raw_fd()).map(drop)
        });
        let id = id.recv().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(100));
        unsafe { libc::pthread_kill(id, libc::SIGUSR1) };
        std::thread::sleep(std::time::Duration::from_millis(100));
        send_files(theirs.as_raw_fd(), b"x", &[theirs.as_raw_fd()]).unwrap();
        waits.join().unwrap().unwrap();
    }

    /// A child that is at work when its parent is killed is ended with it.
    #[test]
    fn a_child_ends_with_its_parent() {
        let (mut hears, says) = UnixStream::pair().unwrap();
        let middle = unsafe { libc::fork() };
        if middle == 0 {
            let child = Child::new(|_| loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
            })
            .unwrap();
            let _ = (&says).write_all(&child.pid.to_ne_bytes());
            unsafe { libc::_exit(0) };
        }
        let pid = i32::from_ne_bytes(hear(&mut hears).unwrap());
        unsafe { libc::waitpid(middle, std::ptr::null_mut(), 0) };
        std::thread::sleep(std::time::Duration::from_millis(200));
        let state = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        unsafe { libc::kill(pid, libc::SIGKILL) };
        assert!(state.is_empty() || state.rsplit(") ").next().unwrap().starts_with(['Z', 'X']), "{state}");
    }
}
