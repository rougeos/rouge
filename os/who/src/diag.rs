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

/// A socket on the port: its inode and whether it listens (TCP LISTEN, or
/// a UDP socket that is only bound) or is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sock {
    pub inode: u64,
    pub listening: bool,
}

fn addr_of(family: u8, b: &[u8; 16]) -> IpAddr {
    if family == libc::AF_INET as u8 {
        IpAddr::from([b[0], b[1], b[2], b[3]])
    } else {
        IpAddr::from(*b)
    }
}

/// Whether a socket's local address answers for `want`: the same address,
/// an unspecified (any) address, or the IPv4 address mapped in IPv6.
pub fn addr_matches(local: IpAddr, want: Option<IpAddr>) -> bool {
    let Some(w) = want else { return true };
    if local.is_unspecified() || local == w {
        return true;
    }
    match (local, w) {
        (IpAddr::V6(l), IpAddr::V4(w4)) => l.to_ipv4_mapped() == Some(w4),
        (IpAddr::V4(l4), IpAddr::V6(w6)) => w6.to_ipv4_mapped() == Some(l4),
        _ => false,
    }
}

fn dump(family: u8, proto: Protocol, port: u16, addr: Option<IpAddr>, out: &mut Vec<Sock>) -> std::io::Result<()> {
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
            return Err(std::io::Error::last_os_error());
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
                    if sport == port && addr_matches(addr_of(m.family, &m.id.src), addr) && m.inode != 0 {
                        let listening = match proto {
                            Protocol::Tcp => m.state == TCP_LISTEN,
                            // An unconnected UDP socket shows as CLOSE.
                            Protocol::Udp => m.state == TCP_CLOSE,
                        };
                        out.push(Sock { inode: m.inode as u64, listening });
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
/// the host's, spec 03).
pub fn sockets(port: u16, proto: Option<Protocol>, addr: Option<IpAddr>) -> std::io::Result<Vec<Sock>> {
    let mut out = Vec::new();
    let protos: &[Protocol] = match proto {
        Some(Protocol::Tcp) => &[Protocol::Tcp],
        Some(Protocol::Udp) => &[Protocol::Udp],
        None => &[Protocol::Tcp, Protocol::Udp],
    };
    for p in protos {
        for fam in [libc::AF_INET as u8, libc::AF_INET6 as u8] {
            dump(fam, *p, port, addr, &mut out)?;
        }
    }
    Ok(out)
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
    fn addresses() {
        let any6: IpAddr = "::".parse().unwrap();
        let lo: IpAddr = "127.0.0.1".parse().unwrap();
        assert!(addr_matches(any6, Some(lo)));
        assert!(addr_matches(lo, Some(lo)));
        assert!(addr_matches("::ffff:127.0.0.1".parse().unwrap(), Some(lo)));
        assert!(!addr_matches("10.0.0.1".parse().unwrap(), Some(lo)));
        assert!(addr_matches("10.0.0.1".parse().unwrap(), None));
    }

    #[test]
    fn a_listening_socket_is_found() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let s = sockets(port, Some(Protocol::Tcp), None).unwrap();
        assert!(s.iter().any(|s| s.listening), "{s:?}");
        let ino = std::fs::read_dir("/proc/self/fd").unwrap().flatten().find_map(|e| {
            let t = std::fs::read_link(e.path()).ok()?.to_string_lossy().into_owned();
            t.strip_prefix("socket:[")?.strip_suffix(']')?.parse::<u64>().ok().filter(|i| s.iter().any(|x| x.inode == *i))
        });
        assert!(ino.is_some());
    }
}
