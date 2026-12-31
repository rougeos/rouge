//! The kernel's own way to an address, asked over netlink: it must be the default route, through a
//! gateway. That refuses this machine's own addresses, a device on a network it is directly on (which
//! can have a public IPv6 address), and a network a VPN adds by a route of its own.
use std::net::IpAddr;

const RTM_NEWROUTE: u16 = 24;
const RTM_GETROUTE: u16 = 26;
const NLM_F_REQUEST: u16 = 1;
/// The route that was matched, as it is in the table, and not the way to the one address.
const RTM_F_FIB_MATCH: u32 = 0x2000;
const RTA_DST: u16 = 1;
const RTA_GATEWAY: u16 = 5;
const RTA_VIA: u16 = 18;
const RTN_UNICAST: u8 = 1;
const HEADER: usize = 16;
const ROUTE: usize = 12;

pub fn is_default(ip: IpAddr) -> bool {
    ask(&request(ip)).is_some_and(|reply| is_through_the_default(&reply))
}

fn request(ip: IpAddr) -> Vec<u8> {
    let (family, address) = match ip {
        IpAddr::V4(ip) => (libc::AF_INET, ip.octets().to_vec()),
        IpAddr::V6(ip) => (libc::AF_INET6, ip.octets().to_vec()),
    };
    let attribute = 4 + address.len();
    let mut out = Vec::new();
    out.extend(((HEADER + ROUTE + attribute) as u32).to_ne_bytes());
    out.extend(RTM_GETROUTE.to_ne_bytes());
    out.extend(NLM_F_REQUEST.to_ne_bytes());
    out.extend([0; 8]); // Sequence and port.
    out.extend([family as u8, (address.len() * 8) as u8, 0, 0, 0, 0, 0, 0]);
    out.extend(RTM_F_FIB_MATCH.to_ne_bytes());
    out.extend((attribute as u16).to_ne_bytes());
    out.extend(RTA_DST.to_ne_bytes());
    out.extend(address);
    out
}

fn ask(request: &[u8]) -> Option<Vec<u8>> {
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::os::fd::AsRawFd;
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
    let mut reply = vec![0; 4096];
    let got = unsafe { libc::recv(socket.as_raw_fd(), reply.as_mut_ptr().cast(), reply.len(), 0) };
    reply.truncate(usize::try_from(got).ok()?);
    Some(reply)
}

/// Whether the reply is a route of no length (the default) to elsewhere, through a gateway. Anything
/// else, an error included, is not.
fn is_through_the_default(reply: &[u8]) -> bool {
    let number = |at: usize| Some(u16::from_ne_bytes(reply.get(at..at + 2)?.try_into().ok()?));
    let length = reply.get(..4).map_or(0, |b| u32::from_ne_bytes(b.try_into().unwrap_or_default()) as usize);
    if length < HEADER + ROUTE || length > reply.len() || number(4) != Some(RTM_NEWROUTE) {
        return false;
    }
    let route = &reply[HEADER..HEADER + ROUTE];
    let (destination_length, kind) = (route[1], route[7]);
    let mut at = HEADER + ROUTE;
    let mut has_gateway = false;
    while at + 4 <= length {
        let (Some(size), Some(what)) = (number(at), number(at + 2)) else { return false };
        if size < 4 || at + usize::from(size) > length {
            return false;
        }
        has_gateway |= matches!(what, RTA_GATEWAY | RTA_VIA);
        at += usize::from(size).next_multiple_of(4);
    }
    destination_length == 0 && kind == RTN_UNICAST && has_gateway
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(kind: u16, destination_length: u8, route_type: u8, attributes: &[u16]) -> Vec<u8> {
        let mut out = vec![0; HEADER + ROUTE];
        out[HEADER + 1] = destination_length;
        out[HEADER + 7] = route_type;
        for what in attributes {
            out.extend(8u16.to_ne_bytes());
            out.extend(what.to_ne_bytes());
            out.extend([1; 4]);
        }
        let length = (out.len() as u32).to_ne_bytes();
        out[..4].copy_from_slice(&length);
        out[4..6].copy_from_slice(&kind.to_ne_bytes());
        out
    }

    #[test]
    fn only_the_default_route_through_a_gateway() {
        assert!(is_through_the_default(&reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[RTA_GATEWAY])));
        assert!(is_through_the_default(&reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[RTA_DST, RTA_VIA])));
        for no in [
            reply(RTM_NEWROUTE, 24, RTN_UNICAST, &[RTA_GATEWAY]), // A route of its own: a VPN's.
            reply(RTM_NEWROUTE, 1, RTN_UNICAST, &[RTA_GATEWAY]),
            reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[]),   // On the link.
            reply(RTM_NEWROUTE, 0, 2, &[RTA_GATEWAY]),  // This machine's own.
            reply(2, 0, RTN_UNICAST, &[RTA_GATEWAY]),   // An error.
            reply(RTM_NEWROUTE, 0, RTN_UNICAST, &[RTA_GATEWAY])[..30].to_vec(),
            Vec::new(),
        ] {
            assert!(!is_through_the_default(&no), "{no:?}");
        }
    }

    #[test]
    fn this_machine_is_not_beyond_a_gateway() {
        assert!(!is_default("127.0.0.1".parse().unwrap()));
        assert!(!is_default("::1".parse().unwrap()));
    }
}
