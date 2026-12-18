//! The sockets on a port, from the kernel's socket diagnostics
//! (NETLINK_SOCK_DIAG, inet_diag; what `ss` uses): each socket's inode,
//! which the /proc walk then maps to processes.

use crate::subject::Protocol;
use std::net::IpAddr;

const SOCK_DIAG_BY_FAMILY: u16 = 20;
const NLMSG_ERROR: u16 = 2;
const NLMSG_DONE: u16 = 3;
const TCP_LISTEN: u8 = 10;
const TCP_CLOSE: u8 = 7;

#[repr(C)]
#[derive(Clone, Copy)]
struct SockId {
    sport: [u8; 2],
    dport: [u8; 2],
    src: [u8; 16],
    dst: [u8; 16],
    ifindex: u32,
    cookie: [u32; 2],
}

#[repr(C)]
struct Req {
    hdr: libc::nlmsghdr,
    family: u8,
    protocol: u8,
    ext: u8,
    pad: u8,
    states: u32,
    id: SockId,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Msg {
    family: u8,
    state: u8,
    timer: u8,
    retrans: u8,
    id: SockId,
    expires: u32,
    rqueue: u32,
    wqueue: u32,
    uid: u32,
    inode: u32,
}

/// A socket on the port: its inode, whether it listens (TCP LISTEN, or a
/// UDP socket that is only bound) or is connected, and whether it answers
/// for the address asked only if it is not IPV6_V6ONLY (an IPv6 socket on
/// the any address, asked about an IPv4 address): neither /proc/net nor the
/// diagnostics this kernel has say which, so the walk asks the socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sock {
    pub inode: u64,
    pub listening: bool,
    pub if_dual_stack: bool,
}

fn addr_of(family: u8, b: &[u8; 16]) -> IpAddr {
    if family == libc::AF_INET as u8 {
        IpAddr::from([b[0], b[1], b[2], b[3]])
    } else {
        IpAddr::from(*b)
    }
}

/// Whether a socket bound to `local` answers for `want`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match {
    No,
    Yes,
    /// An IPv6 socket on `::` and an IPv4 address: only if it is not
    /// IPV6_V6ONLY.
    IfDualStack,
}

/// Whether a socket's local address answers for `want` (None: any address).
/// Within a family: the same address, or either one the any address. An
/// IPv6 socket on an IPv4-mapped address is that IPv4 address. Across
/// families: an IPv4 socket never answers for an IPv6 address (except a
/// mapped one, or `::`, which a dual-stack bind would take); an IPv6 socket
/// on `::` answers for an IPv4 address only if it is dual-stack.
pub fn addr_match(local: IpAddr, want: Option<IpAddr>) -> Match {
    let Some(w) = want else { return Match::Yes };
    let yes = |b: bool| if b { Match::Yes } else { Match::No };
    let as_v4 = |a: IpAddr| match a {
        IpAddr::V4(a) => Some(a),
        IpAddr::V6(a) => a.to_ipv4_mapped(),
    };
    match (local, w) {
        (IpAddr::V4(l), IpAddr::V4(w)) => yes(l.is_unspecified() || w.is_unspecified() || l == w),
        (IpAddr::V6(l), IpAddr::V6(w)) => yes(l.is_unspecified() || w.is_unspecified() || l == w),
        (IpAddr::V4(l), IpAddr::V6(w)) => {
            if w.is_unspecified() {
                return Match::Yes;
            }
            match as_v4(IpAddr::V6(w)) {
                Some(w4) => yes(l.is_unspecified() || w4.is_unspecified() || l == w4),
                None => Match::No,
            }
        }
        (IpAddr::V6(l), IpAddr::V4(w)) => {
            if l.is_unspecified() {
                return Match::IfDualStack;
            }
            match as_v4(IpAddr::V6(l)) {
                Some(l4) => yes(l4.is_unspecified() || w.is_unspecified() || l4 == w),
                None => Match::No,
            }
        }
    }
}

// The netlink dump below does not check for an interrupted dump
// (NLM_F_DUMP_INTR) or a truncated message: on this OS's kernel the
// diagnostics answer ENOENT and every port is read from /proc/net instead
// (spec 32 section 9). If socket diagnostics are turned on in the kernel,
// those checks come first.
fn dump(family: u8, proto: Protocol, port: u16, addr: Option<IpAddr>, deadline: &crate::sys::Deadline, out: &mut Vec<Sock>) -> std::io::Result<()> {
    // SAFETY: plain socket call.
    let fd = unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, libc::NETLINK_SOCK_DIAG) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: we own fd.
    let fd = unsafe { <std::os::fd::OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(fd) };
    use std::os::fd::AsRawFd;
    let mut req: Req = unsafe { std::mem::zeroed() };
    req.hdr.nlmsg_len = std::mem::size_of::<Req>() as u32;
    req.hdr.nlmsg_type = SOCK_DIAG_BY_FAMILY;
    req.hdr.nlmsg_flags = (libc::NLM_F_REQUEST | libc::NLM_F_DUMP) as u16;
    req.hdr.nlmsg_seq = 1;
    req.family = family;
    req.protocol = match proto {
        Protocol::Tcp => libc::IPPROTO_TCP as u8,
        Protocol::Udp => libc::IPPROTO_UDP as u8,
    };
    req.states = !0u32;
    // Its answers are waited for no longer than the call has left.
    let left = deadline.left()?;
    let tv = libc::timeval { tv_sec: left.as_secs() as libc::time_t, tv_usec: left.subsec_micros().max(1) as libc::suseconds_t };
    // SAFETY: setsockopt with one timeval.
    if unsafe { libc::setsockopt(fd.as_raw_fd(), libc::SOL_SOCKET, libc::SO_RCVTIMEO, (&tv as *const libc::timeval).cast(), std::mem::size_of::<libc::timeval>() as libc::socklen_t) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: sending the request struct as bytes.
    let r = unsafe { libc::send(fd.as_raw_fd(), (&req as *const Req).cast(), std::mem::size_of::<Req>(), 0) };
    if r < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let mut buf = vec![0u8; 32 << 10];
    let hdr = std::mem::size_of::<libc::nlmsghdr>();
    loop {
        // SAFETY: receiving into our buffer.
        let n = unsafe { libc::recv(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len(), 0) };
        if n < 0 {
            let e = std::io::Error::last_os_error();
            if e.kind() == std::io::ErrorKind::WouldBlock {
                deadline.check()?;
            }
            return Err(e);
        }
        let n = n as usize;
        if n == 0 {
            return Ok(());
        }
        let mut off = 0;
        while off + hdr <= n {
            // SAFETY: an aligned-enough read of a header the kernel wrote.
            let h: libc::nlmsghdr = unsafe { std::ptr::read_unaligned(buf[off..].as_ptr().cast()) };
            let len = h.nlmsg_len as usize;
            if len < hdr || off + len > n {
                return Ok(());
            }
            match h.nlmsg_type {
                NLMSG_DONE => return Ok(()),
                NLMSG_ERROR => {
                    let e: i32 = if len >= hdr + 4 { unsafe { std::ptr::read_unaligned(buf[off + hdr..].as_ptr().cast()) } } else { 0 };
                    return if e == 0 { Ok(()) } else { Err(std::io::Error::from_raw_os_error(-e)) };
                }
                SOCK_DIAG_BY_FAMILY if len >= hdr + std::mem::size_of::<Msg>() => {
                    // SAFETY: the message body is an inet_diag_msg.
                    let m: Msg = unsafe { std::ptr::read_unaligned(buf[off + hdr..].as_ptr().cast()) };
                    let sport = u16::from_be_bytes(m.id.sport);
                    let matched = addr_match(addr_of(m.family, &m.id.src), addr);
                    if sport == port && matched != Match::No && m.inode != 0 {
                        let listening = match proto {
                            Protocol::Tcp => m.state == TCP_LISTEN,
                            // An unconnected UDP socket shows as CLOSE.
                            Protocol::Udp => m.state == TCP_CLOSE,
                        };
                        out.push(Sock { inode: m.inode as u64, listening, if_dual_stack: matched == Match::IfDualStack });
                    }
                }
                _ => {}
            }
            off += (len + 3) & !3;
        }
    }
}

/// Every socket whose local port is `port` (TCP and UDP unless one is
/// named; IPv4 and IPv6), in this network namespace (the host's: the
/// service has no network namespace of its own, and Flatpak apps share
/// the host's, spec 03). Each protocol and family is read from the
/// kernel's diagnostics, or else from /proc/net; one that neither answers
/// is an error of the whole answer. IPv6 is left out only when the kernel
/// has none (no /proc/sys/net/ipv6), which is not the same as a read that
/// failed.
pub fn sockets(port: u16, proto: Option<Protocol>, addr: Option<IpAddr>, deadline: &crate::sys::Deadline) -> std::io::Result<Vec<Sock>> {
    let ipv6 = std::path::Path::new("/proc/sys/net/ipv6").try_exists()?;
    collect(proto, ipv6, |p, v6, out| {
        let fam = if v6 { libc::AF_INET6 as u8 } else { libc::AF_INET as u8 };
        match dump(fam, p, port, addr, deadline, out) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => Err(e),
            // The kernel has no handler for it (inet_diag or tcp_diag and
            // udp_diag not built: ENOENT, as on this OS's kernel): /proc/net
            // says the same.
            Err(e) => proc_net(p, v6, port, addr, deadline, out).map_err(|e2| std::io::Error::new(e2.kind(), format!("diagnostics: {e}; /proc/net: {e2}"))),
        }
    })
}

/// The sockets from every protocol and family asked, each from `src`; any
/// one that fails fails the whole.
pub fn collect(proto: Option<Protocol>, ipv6: bool, mut src: impl FnMut(Protocol, bool, &mut Vec<Sock>) -> std::io::Result<()>) -> std::io::Result<Vec<Sock>> {
    let mut out = Vec::new();
    let protos: &[Protocol] = match proto {
        Some(Protocol::Tcp) => &[Protocol::Tcp],
        Some(Protocol::Udp) => &[Protocol::Udp],
        None => &[Protocol::Tcp, Protocol::Udp],
    };
    for p in protos {
        for v6 in [false, true] {
            if v6 && !ipv6 {
                continue;
            }
            src(*p, v6, &mut out).map_err(|e| std::io::Error::new(e.kind(), format!("the {} sockets over IPv{} could not be read: {e}", p.as_str(), if v6 { 6 } else { 4 })))?;
        }
    }
    Ok(out)
}

/// The same from /proc/net/{tcp,tcp6,udp,udp6} (this network namespace):
/// local address and port, state, inode.
fn proc_net(proto: Protocol, v6: bool, port: u16, addr: Option<IpAddr>, deadline: &crate::sys::Deadline, out: &mut Vec<Sock>) -> std::io::Result<()> {
    let name = format!("/proc/net/{}{}", proto.as_str(), if v6 { "6" } else { "" });
    let mut first = true;
    crate::sys::each_line(&name, 1024, deadline, |l| {
        if !std::mem::take(&mut first) {
            if let Some(s) = std::str::from_utf8(l).ok().and_then(|l| proc_net_line(l, proto, port, addr)) {
                out.push(s);
            }
        }
        true
    })
}

fn hex_addr(h: &str) -> Option<IpAddr> {
    // Each 32-bit word is printed in the machine's byte order.
    if !h.is_ascii() || h.len() % 8 != 0 {
        return None;
    }
    let words: Vec<u32> = (0..h.len() / 8).map(|i| u32::from_str_radix(&h[i * 8..i * 8 + 8], 16).ok()).collect::<Option<_>>()?;
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
    match bytes.len() {
        4 => Some(IpAddr::from([bytes[0], bytes[1], bytes[2], bytes[3]])),
        16 => Some(IpAddr::from(<[u8; 16]>::try_from(bytes).ok()?)),
        _ => None,
    }
}

fn proc_net_line(l: &str, proto: Protocol, port: u16, addr: Option<IpAddr>) -> Option<Sock> {
    let f: Vec<&str> = l.split_whitespace().collect();
    let (a, p) = f.get(1)?.split_once(':')?;
    if u16::from_str_radix(p, 16).ok()? != port {
        return None;
    }
    let matched = addr_match(hex_addr(a)?, addr);
    if matched == Match::No {
        return None;
    }
    let state = u8::from_str_radix(f.get(3)?, 16).ok()?;
    let inode: u64 = f.get(9)?.parse().ok()?;
    let listening = match proto {
        Protocol::Tcp => state == TCP_LISTEN,
        Protocol::Udp => state == TCP_CLOSE,
    };
    (inode != 0).then_some(Sock { inode, listening, if_dual_stack: matched == Match::IfDualStack })
}

pub fn parse_proc_net(text: &str, proto: Protocol, port: u16, addr: Option<IpAddr>) -> Vec<Sock> {
    text.lines().skip(1).filter_map(|l| proc_net_line(l, proto, port, addr)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_the_kernels() {
        assert_eq!(std::mem::size_of::<SockId>(), 48);
        assert_eq!(std::mem::size_of::<Req>(), 16 + 56);
        assert_eq!(std::mem::size_of::<Msg>(), 72);
    }

    #[test]
    fn proc_net_lines() {
        let t = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   \
                 0: 0100007F:B8D3 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 4242 1 0 100 0 0 10 0\n   \
                 1: 0100007F:0050 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 77 1 0 100 0 0 10 0\n";
        let lo: IpAddr = "127.0.0.1".parse().unwrap();
        assert_eq!(parse_proc_net(t, Protocol::Tcp, 47315, None), vec![Sock { inode: 4242, listening: true, if_dual_stack: false }]);
        assert_eq!(parse_proc_net(t, Protocol::Tcp, 47315, Some(lo)).len(), 1);
        assert!(parse_proc_net(t, Protocol::Tcp, 47315, Some("10.0.0.1".parse().unwrap())).is_empty());
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let mut v = Vec::new();
        let d = crate::sys::Deadline::after(std::time::Duration::from_secs(60));
        proc_net(Protocol::Tcp, false, port, Some(lo), &d, &mut v).unwrap();
        assert!(v.iter().any(|s| s.listening), "{v:?}");
    }

    #[test]
    fn addresses() {
        let ip = |s: &str| -> IpAddr { s.parse().unwrap() };
        let lo = ip("127.0.0.1");
        assert_eq!(addr_match(ip("::"), Some(lo)), Match::IfDualStack);
        assert_eq!(addr_match(lo, Some(lo)), Match::Yes);
        assert_eq!(addr_match(ip("::ffff:127.0.0.1"), Some(lo)), Match::Yes);
        assert_eq!(addr_match(ip("10.0.0.1"), Some(lo)), Match::No);
        assert_eq!(addr_match(ip("10.0.0.1"), None), Match::Yes);
        // The IPv4 any address does not answer for IPv6.
        assert_eq!(addr_match(ip("0.0.0.0"), Some(ip("::1"))), Match::No);
        assert_eq!(addr_match(ip("0.0.0.0"), Some(lo)), Match::Yes);
        // Asking about the any address: every socket of the family.
        assert_eq!(addr_match(lo, Some(ip("0.0.0.0"))), Match::Yes);
        assert_eq!(addr_match(ip("::1"), Some(ip("::"))), Match::Yes);
        assert_eq!(addr_match(ip("::1"), Some(lo)), Match::No);
        assert!(hex_addr("0100007Fé").is_none());
    }

    #[test]
    fn a_listening_socket_is_found() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let s = sockets(port, Some(Protocol::Tcp), None, &crate::sys::Deadline::after(std::time::Duration::from_secs(60))).unwrap();
        assert!(s.iter().any(|s| s.listening), "{s:?}");
        let ino = std::fs::read_dir("/proc/self/fd").unwrap().flatten().find_map(|e| {
            let t = std::fs::read_link(e.path()).ok()?.to_string_lossy().into_owned();
            t.strip_prefix("socket:[")?.strip_suffix(']')?.parse::<u64>().ok().filter(|i| s.iter().any(|x| x.inode == *i))
        });
        assert!(ino.is_some());
    }

    // Must fix 5 of the second review: one source that fails, next to one
    // that answers with nothing, fails the whole; IPv6 is left out only when
    // the kernel has none.
    #[test]
    fn a_family_that_fails_fails_the_answer() {
        let fail_udp6 = |p: Protocol, v6: bool, _: &mut Vec<Sock>| if p == Protocol::Udp && v6 { Err(std::io::Error::from_raw_os_error(libc::EACCES)) } else { Ok(()) };
        assert!(collect(None, true, fail_udp6).is_err());
        assert!(collect(Some(Protocol::Tcp), true, fail_udp6).unwrap().is_empty());
        let no_v6 = |_: Protocol, v6: bool, _: &mut Vec<Sock>| if v6 { Err(std::io::Error::from_raw_os_error(libc::ENOENT)) } else { Ok(()) };
        assert!(collect(None, false, no_v6).unwrap().is_empty());
        assert!(collect(None, true, no_v6).is_err(), "IPv6 is there and could not be read");
        let mut asked = Vec::new();
        collect(None, true, |p, v6, _| {
            asked.push((p, v6));
            Ok(())
        })
        .unwrap();
        assert_eq!(asked.len(), 4);
        // The call's deadline passed: no socket is read.
        assert!(sockets(22, None, None, &crate::sys::Deadline::after_checks(0)).is_err());
    }
}
