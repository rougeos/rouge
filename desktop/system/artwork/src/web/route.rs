//! The kernel's own way to an address, asked over netlink: it must be the default route, through a
//! gateway, in the main table. That refuses this machine's own addresses, a device on a network it is
//! directly on (which can have a public IPv6 address), the gateway itself, and a network a VPN adds by
//! a route or a table of its own.
use std::net::IpAddr;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::sync::atomic::{AtomicU32, Ordering};

const RTM_NEWROUTE: u16 = 24;
const RTM_GETROUTE: u16 = 26;
const NLM_F_REQUEST: u16 = 1;
/// The route that was matched, as it is in the table, and not the way to the one address.
const RTM_F_FIB_MATCH: u32 = 0x2000;
const RTA_DST: u16 = 1;
const RTA_GATEWAY: u16 = 5;
const RTA_TABLE: u16 = 15;
const RTA_VIA: u16 = 18;
const RTN_UNICAST: u8 = 1;
const RT_TABLE_MAIN: u32 = 254;
const HEADER: usize = 16;
const ROUTE: usize = 12;

pub fn is_default(ip: IpAddr) -> bool {
    static ASKED: AtomicU32 = AtomicU32::new(1);
    let sequence = ASKED.fetch_add(1, Ordering::Relaxed);
    ask(&request(ip, sequence), sequence).is_some_and(|reply| is_through_the_default(&reply, ip))
}

fn request(ip: IpAddr, sequence: u32) -> Vec<u8> {
    let (family, address) = match ip {
        IpAddr::V4(ip) => (libc::AF_INET, ip.octets().to_vec()),
        IpAddr::V6(ip) => (libc::AF_INET6, ip.octets().to_vec()),
    };
    let attribute = 4 + address.len();
    let mut out = Vec::new();
    out.extend(((HEADER + ROUTE + attribute) as u32).to_ne_bytes());
    out.extend(RTM_GETROUTE.to_ne_bytes());
    out.extend(NLM_F_REQUEST.to_ne_bytes());
    out.extend(sequence.to_ne_bytes());
    out.extend([0; 4]); // Port: ours is the kernel's to give.
    out.extend([family as u8, (address.len() * 8) as u8, 0, 0, 0, 0, 0, 0]);
    out.extend(RTM_F_FIB_MATCH.to_ne_bytes());
    out.extend((attribute as u16).to_ne_bytes());
    out.extend(RTA_DST.to_ne_bytes());
    out.extend(address);
    out
}

fn ask(request: &[u8], sequence: u32) -> Option<Vec<u8>> {
    let socket = unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_CLOEXEC, libc::NETLINK_ROUTE) };
    if socket < 0 {
        return None;
    }
    let socket = unsafe { OwnedFd::from_raw_fd(socket) };
    // A kernel that does not answer is no route.
    let limit = libc::timeval { tv_sec: 1, tv_usec: 0 };
    let size = size_of::<libc::timeval>() as libc::socklen_t;
    let set = unsafe { libc::setsockopt(socket.as_raw_fd(), libc::SOL_SOCKET, libc::SO_RCVTIMEO, (&raw const limit).cast(), size) };
    let sent = unsafe { libc::send(socket.as_raw_fd(), request.as_ptr().cast(), request.len(), 0) };
    if set != 0 || sent != request.len() as isize {
        return None;
    }
    receive(socket.as_raw_fd(), sequence)
}

/// The kernel's answer to the question numbered `sequence`, whole. Anything else is passed over: the
/// kernel sends from port 0, which no process can have.
fn receive(socket: RawFd, sequence: u32) -> Option<Vec<u8>> {
    for _ in 0..8 {
        let mut reply = vec![0; 4096];
        let mut from: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
        let size = size_of::<libc::sockaddr_nl>() as libc::socklen_t;
        let mut from_size = size;
        // With the length the message had, whether or not it fitted.
        let got = unsafe {
            libc::recvfrom(socket, reply.as_mut_ptr().cast(), reply.len(), libc::MSG_TRUNC, (&raw mut from).cast(), &mut from_size)
        };
        let got = usize::try_from(got).ok()?;
        if from_size == size && is_the_answer(&from, &reply, got, sequence) {
            reply.truncate(got);
            return Some(reply);
        }
    }
    None
}

/// Whether a message of `got` bytes, of which `reply` holds what fitted, is the kernel's own, whole,
/// and answers the question numbered `sequence`.
fn is_the_answer(from: &libc::sockaddr_nl, reply: &[u8], got: usize, sequence: u32) -> bool {
    let is_kernel = from.nl_family == libc::AF_NETLINK as libc::sa_family_t && from.nl_pid == 0;
    is_kernel && got <= reply.len() && got >= HEADER && reply.get(8..12) == Some(&sequence.to_ne_bytes()[..])
}

/// Whether the reply is the main table's route of no length (the default) to elsewhere, through a
/// gateway that is not `ip` itself. Anything else, an error included, is not.
fn is_through_the_default(reply: &[u8], ip: IpAddr) -> bool {
    let number = |at: usize| Some(u16::from_ne_bytes(reply.get(at..at + 2)?.try_into().ok()?));
    let length = reply.get(..4).map_or(0, |b| u32::from_ne_bytes(b.try_into().unwrap_or_default()) as usize);
    if length < HEADER + ROUTE || length > reply.len() || number(4) != Some(RTM_NEWROUTE) {
        return false;
    }
    let route = &reply[HEADER..HEADER + ROUTE];
    let (destination_length, kind) = (route[1], route[7]);
    // The header's byte cannot hold a table's number past 255: the attribute is the whole of it.
    let mut table = Some(u32::from(route[4]));
    let mut gateway: Option<&[u8]> = None;
    let mut at = HEADER + ROUTE;
    while at + 4 <= length {
        let (Some(size), Some(what)) = (number(at), number(at + 2)) else { return false };
        if size < 4 || at + usize::from(size) > length {
            return false;
        }
        let value = &reply[at + 4..at + usize::from(size)];
        match what {
            RTA_TABLE => table = value.try_into().ok().map(u32::from_ne_bytes),
            RTA_GATEWAY => gateway = Some(value),
            RTA_VIA => gateway = value.get(2..), // After its address family.
            _ => {}
        }
        at += usize::from(size).next_multiple_of(4);
    }
    let is_elsewhere = gateway.is_some_and(|gateway| match ip {
        IpAddr::V4(ip) => gateway != ip.octets(),
        IpAddr::V6(ip) => gateway != ip.octets(),
    });
    destination_length == 0 && kind == RTN_UNICAST && table == Some(RT_TABLE_MAIN) && is_elsewhere
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASKED: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 7));
    const GATEWAY: (u16, &[u8]) = (RTA_GATEWAY, &[192, 0, 2, 1]);

    fn reply(kind: u16, destination_length: u8, route_type: u8, attributes: &[(u16, &[u8])]) -> Vec<u8> {
        let mut out = vec![0; HEADER + ROUTE];
        out[HEADER + 1] = destination_length;
        out[HEADER + 4] = RT_TABLE_MAIN as u8;
        out[HEADER + 7] = route_type;
        for (what, value) in attributes {
            out.extend((4 + value.len() as u16).to_ne_bytes());
            out.extend(what.to_ne_bytes());
            out.extend(*value);
            out.resize(out.len().next_multiple_of(4), 0);
        }
        let length = (out.len() as u32).to_ne_bytes();
        out[..4].copy_from_slice(&length);
        out[4..6].copy_from_slice(&kind.to_ne_bytes());
        out
    }

    #[test]
    fn only_the_default_route_through_a_gateway() {
        let via = (RTA_VIA, &[2, 0, 192, 0, 2, 1][..]);
        assert!(is_through_the_default(&reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[GATEWAY]), ASKED));
        assert!(is_through_the_default(&reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[(RTA_DST, &[0; 4]), via]), ASKED));
        for no in [
            reply(RTM_NEWROUTE, 24, RTN_UNICAST, &[GATEWAY]), // A route of its own: a VPN's.
            reply(RTM_NEWROUTE, 1, RTN_UNICAST, &[GATEWAY]),
            reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[]),  // On the link.
            reply(RTM_NEWROUTE, 0, 2, &[GATEWAY]),     // This machine's own.
            reply(2, 0, RTN_UNICAST, &[GATEWAY]),      // An error.
            reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[GATEWAY])[..30].to_vec(),
            Vec::new(),
        ] {
            assert!(!is_through_the_default(&no, ASKED), "{no:?}");
        }
    }

    #[test]
    fn only_the_main_table_s() {
        let of = |byte: u8, attributes: &[(u16, &[u8])]| {
            let mut out = reply(RTM_NEWROUTE, 0, RTN_UNICAST, attributes);
            out[HEADER + 4] = byte;
            is_through_the_default(&out, ASKED)
        };
        let (main, own) = (RT_TABLE_MAIN.to_ne_bytes(), 51820u32.to_ne_bytes());
        assert!(of(254, &[(RTA_TABLE, &main), GATEWAY]));
        assert!(of(0, &[(RTA_TABLE, &main), GATEWAY]), "the attribute is what counts");
        assert!(!of(254, &[(RTA_TABLE, &own), GATEWAY]));
        assert!(!of(252, &[(RTA_TABLE, &own), GATEWAY]), "as the kernel writes a number past 255");
        assert!(!of(100, &[GATEWAY]));
        assert!(!of(254, &[(RTA_TABLE, &main[..2]), GATEWAY]), "a number cut short");
    }

    #[test]
    fn never_the_gateway_itself() {
        let six: IpAddr = "2001:db8::1".parse().unwrap();
        let IpAddr::V6(bytes) = six else { unreachable!() };
        let itself = (RTA_GATEWAY, &[192, 0, 2, 7][..]);
        assert!(!is_through_the_default(&reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[itself]), ASKED));
        assert!(!is_through_the_default(&reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[(RTA_VIA, &[2, 0, 192, 0, 2, 7])]), ASKED));
        assert!(!is_through_the_default(&reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[(RTA_GATEWAY, &bytes.octets())]), six));
        assert!(is_through_the_default(&reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[(RTA_GATEWAY, &bytes.octets())]), "2001:db8::2".parse().unwrap()));
    }

    /// A netlink socket of `protocol` with a port of its own, which waits 200 ms for a message.
    fn netlink(protocol: libc::c_int) -> (OwnedFd, libc::sockaddr_nl) {
        unsafe {
            let socket = libc::socket(libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_CLOEXEC, protocol);
            assert!(socket >= 0);
            let socket = OwnedFd::from_raw_fd(socket);
            let mut address: libc::sockaddr_nl = std::mem::zeroed();
            address.nl_family = libc::AF_NETLINK as _;
            let mut size = size_of::<libc::sockaddr_nl>() as libc::socklen_t;
            assert_eq!(libc::bind(socket.as_raw_fd(), (&raw const address).cast(), size), 0);
            assert_eq!(libc::getsockname(socket.as_raw_fd(), (&raw mut address).cast(), &mut size), 0);
            let limit = libc::timeval { tv_sec: 0, tv_usec: 200_000 };
            let length = size_of::<libc::timeval>() as libc::socklen_t;
            assert_eq!(libc::setsockopt(socket.as_raw_fd(), libc::SOL_SOCKET, libc::SO_RCVTIMEO, (&raw const limit).cast(), length), 0);
            (socket, address)
        }
    }

    /// Another process sends `message` to the port `to`: 0, or what the kernel refused it with.
    fn sent_by_another(protocol: libc::c_int, to: &libc::sockaddr_nl, message: &[u8]) -> libc::c_int {
        unsafe {
            let child = libc::fork();
            assert!(child >= 0);
            if child == 0 {
                let socket = libc::socket(libc::AF_NETLINK, libc::SOCK_RAW, protocol);
                let size = size_of::<libc::sockaddr_nl>() as libc::socklen_t;
                let sent = libc::sendto(socket, message.as_ptr().cast(), message.len(), 0, std::ptr::from_ref(to).cast(), size);
                libc::_exit(if sent < 0 { *libc::__errno_location() } else { 0 });
            }
            let mut status = 0;
            assert_eq!(libc::waitpid(child, &mut status, 0), child);
            assert!(libc::WIFEXITED(status));
            libc::WEXITSTATUS(status)
        }
    }

    #[test]
    fn only_the_kernel_s_answer() {
        let mut forged = reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[GATEWAY]);
        forged[8..12].copy_from_slice(&7u32.to_ne_bytes());
        // This protocol lets any process send to another's port; a route socket may not.
        let (ours, at) = netlink(libc::NETLINK_USERSOCK);
        assert_eq!(sent_by_another(libc::NETLINK_USERSOCK, &at, &forged), 0);
        assert_eq!(receive(ours.as_raw_fd(), 7), None);
        let (ours, at) = netlink(libc::NETLINK_ROUTE);
        let refused = sent_by_another(libc::NETLINK_ROUTE, &at, &forged);
        eprintln!("route: another process's message to a route socket: {refused}");
        assert!(refused == 0 || refused == libc::EPERM, "{refused}");
        assert_eq!(receive(ours.as_raw_fd(), 7), None);
    }

    #[test]
    fn whole_and_of_our_question() {
        let mut from: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
        from.nl_family = libc::AF_NETLINK as _;
        let mut message = reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[GATEWAY]);
        message[8..12].copy_from_slice(&7u32.to_ne_bytes());
        let got = message.len();
        assert!(is_the_answer(&from, &message, got, 7));
        assert!(!is_the_answer(&from, &message, got, 8), "another question's");
        assert!(!is_the_answer(&from, &message, got + 1, 7), "cut off");
        assert!(!is_the_answer(&from, &message, 8, 7), "too short");
        from.nl_pid = 1;
        assert!(!is_the_answer(&from, &message, got, 7), "a process's");
    }

    #[test]
    fn this_machine_is_not_beyond_a_gateway() {
        assert!(!is_default("127.0.0.1".parse().unwrap()));
        assert!(!is_default("::1".parse().unwrap()));
    }
}
