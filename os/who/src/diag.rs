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
    // A kernel may lack one of the diagnostics modules (udp_diag, for one):
    // what the others answer is kept, and only if none answers is it an error.
    let mut errors = Vec::new();
    let mut answered = false;
    for p in protos {
        for fam in [libc::AF_INET as u8, libc::AF_INET6 as u8] {
            let v6 = fam == libc::AF_INET6 as u8;
            match dump(fam, *p, port, addr, &mut out) {
                Ok(()) => answered = true,
                // The kernel has no handler for it (inet_diag or tcp_diag
                // and udp_diag not built: ENOENT): /proc/net says the same.
                Err(e) => match proc_net(*p, v6, port, addr, &mut out) {
                    Ok(()) => answered = true,
                    Err(e2) => errors.push(format!("{} over IPv{}: {e}; /proc/net: {e2}", p.as_str(), if v6 { 6 } else { 4 })),
                },
            }
        }
    }
    if !answered {
        return Err(std::io::Error::other(format!("socket diagnostics: {}", errors.join("; "))));
    }
    if !errors.is_empty() {
        eprintln!("socket diagnostics, in part: {}", errors.join("; "));
    }
    Ok(out)
}

/// The same from /proc/net/{tcp,tcp6,udp,udp6} (this network namespace):
/// local address and port, state, inode.
fn proc_net(proto: Protocol, v6: bool, port: u16, addr: Option<IpAddr>, out: &mut Vec<Sock>) -> std::io::Result<()> {
    let name = format!("/proc/net/{}{}", proto.as_str(), if v6 { "6" } else { "" });
    let text = std::fs::read_to_string(name)?;
    out.extend(parse_proc_net(&text, proto, port, addr));
    Ok(())
}

fn hex_addr(h: &str) -> Option<IpAddr> {
    // Each 32-bit word is printed in the machine's byte order.
    let words: Vec<u32> = (0..h.len() / 8).map(|i| u32::from_str_radix(&h[i * 8..i * 8 + 8], 16).ok()).collect::<Option<_>>()?;
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
    match bytes.len() {
        4 => Some(IpAddr::from([bytes[0], bytes[1], bytes[2], bytes[3]])),
        16 => Some(IpAddr::from(<[u8; 16]>::try_from(bytes).ok()?)),
        _ => None,
    }
}

pub fn parse_proc_net(text: &str, proto: Protocol, port: u16, addr: Option<IpAddr>) -> Vec<Sock> {
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            let (a, p) = f.get(1)?.split_once(':')?;
            if u16::from_str_radix(p, 16).ok()? != port || !addr_matches(hex_addr(a)?, addr) {
                return None;
            }
            let state = u8::from_str_radix(f.get(3)?, 16).ok()?;
            let inode: u64 = f.get(9)?.parse().ok()?;
            let listening = match proto {
                Protocol::Tcp => state == TCP_LISTEN,
                Protocol::Udp => state == TCP_CLOSE,
            };
            (inode != 0).then_some(Sock { inode, listening })
        })
        .collect()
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
        assert_eq!(parse_proc_net(t, Protocol::Tcp, 47315, None), vec![Sock { inode: 4242, listening: true }]);
        assert_eq!(parse_proc_net(t, Protocol::Tcp, 47315, Some(lo)).len(), 1);
        assert!(parse_proc_net(t, Protocol::Tcp, 47315, Some("10.0.0.1".parse().unwrap())).is_empty());
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let mut v = Vec::new();
        proc_net(Protocol::Tcp, false, port, Some(lo), &mut v).unwrap();
        assert!(v.iter().any(|s| s.listening), "{v:?}");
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
