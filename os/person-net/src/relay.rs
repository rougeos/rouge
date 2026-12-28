//! What lets an app find the devices of the home network (task T2333): its
//! question to all of them, and their answers, over mDNS, SSDP and
//! WS-Discovery (kinds.rs).
//!
//! Inside, a socket for each kind hears what apps ask. Outside, one for each
//! kind and home network sends a question of ours and hears what devices say
//! to all; who asked from a port of its own gets a socket of its own for a
//! few seconds. An answer goes in as it came, under the device's own address.
//!
//! The right to send under another's address is one that a socket has. A
//! short child in the person's network opens those; this process never has a
//! right over anything.

use crate::kinds::Kind;
use crate::sys::{self, ok, Child, Namespaces, Res};
use crate::join;
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6, UdpSocket};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::path::Path;
use std::time::{Duration, Instant};

/// How long who asked is given the answers. A device may take 2 of these
/// (kinds.rs) and be asked again in the meantime.
const OPEN: Duration = Duration::from_secs(6);
/// How many questions are open at once. An app that asks again from the same
/// port takes no new place.
const PLACES: usize = 32;
/// Questions out, for all apps together: so many a second, so many at once.
/// Ten programs that start together: Chromium (dial_service_impl.cc,
/// kDialMaxRequests), python-zeroconf (_services/browser.py, STARTUP_QUERIES)
/// and python-ws-discovery (udp.py, MULTICAST_UDP_REPEAT) ask 4 times each.
const QUESTIONS: (u32, u32) = (10, 40);
/// Answers in, the same: a device may answer one search ten times.
const ANSWERS: (u32, u32) = (100, 400);
/// The largest answer: what mDNS allows (RFC 6762, 17).
const LARGEST: usize = 9000;
/// How many datagrams of one socket are taken before the others' turn.
const AT_ONCE: usize = 64;

/// Every way to ask, over IPv4 and over IPv6: what the sockets inside are for,
/// in their order.
const WAYS: [(Kind, bool); 6] =
    [(Kind::Mdns, false), (Kind::Mdns, true), (Kind::Ssdp, false), (Kind::Ssdp, true), (Kind::Wsd, false), (Kind::Wsd, true)];

/// One network of the computer's that a device may be on.
#[derive(Clone, Debug, PartialEq)]
struct Home {
    link: u32,
    /// How often its connection was lost. What is there afterwards may look
    /// the same and be another network.
    lost: String,
    /// The computer's addresses there, and how many bits are the network's.
    nets: Vec<(IpAddr, u32)>,
}

#[derive(Default)]
struct Computer {
    homes: Vec<Home>,
    /// Every address of this computer.
    own: BTreeSet<IpAddr>,
}

fn in_net(who: IpAddr, (net, bits): (IpAddr, u32)) -> bool {
    // As one number, from the top.
    let whole = |a: IpAddr| match a {
        IpAddr::V4(a) => (u32::from(a) as u128) << 96,
        IpAddr::V6(a) => u128::from(a),
    };
    who.is_ipv4() == net.is_ipv4() && (bits == 0 || (whole(who) ^ whole(net)) >> (128 - bits) == 0)
}

impl Computer {
    /// Whether an answer that came by `home` may be a device's there. What
    /// network it is, and whose, makes no difference: as for the helper.
    fn takes(&self, home: &Home, who: IpAddr) -> bool {
        !self.own.contains(&who) && home.nets.iter().any(|n| in_net(who, *n))
    }

    /// `at`: the kernel's folder of interfaces.
    fn now(at: &Path) -> Res<Computer> {
        let mut all = Computer::default();
        let mut first: *mut libc::ifaddrs = std::ptr::null_mut();
        ok("getifaddrs", unsafe { libc::getifaddrs(&mut first) } as i64)?;
        let mut next = first;
        while !next.is_null() {
            let one = unsafe { &*next };
            next = one.ifa_next;
            let (Some(a), Some(mask)) = (ip(one.ifa_addr), ip(one.ifa_netmask)) else { continue };
            all.own.insert(a);
            let name = unsafe { std::ffi::CStr::from_ptr(one.ifa_name) };
            let at = at.join(name.to_string_lossy().as_ref());
            // One that has gone meanwhile has no such file either.
            let Ok(lost) = std::fs::read_to_string(at.join("carrier_down_count")) else { continue };
            if !is_home(&at, one.ifa_flags as libc::c_int) {
                continue;
            }
            let bits = match mask {
                IpAddr::V4(m) => u32::from(m).count_ones(),
                IpAddr::V6(m) => u128::from(m).count_ones(),
            };
            let link = unsafe { libc::if_nametoindex(name.as_ptr()) };
            match all.homes.iter_mut().find(|h| h.link == link) {
                Some(h) => h.nets.push((a, bits)),
                None => all.homes.push(Home { link, lost, nets: vec![(a, bits)] }),
            }
        }
        unsafe { libc::freeifaddrs(first) };
        Ok(all)
    }
}

fn ip(a: *const libc::sockaddr) -> Option<IpAddr> {
    unsafe {
        match a.as_ref()?.sa_family as libc::c_int {
            libc::AF_INET => Some(Ipv4Addr::from(u32::from_be((*a.cast::<libc::sockaddr_in>()).sin_addr.s_addr)).into()),
            libc::AF_INET6 => Some(Ipv6Addr::from((*a.cast::<libc::sockaddr_in6>()).sin6_addr.s6_addr).into()),
            _ => None,
        }
    }
}

/// Whether an interface is a cable or Wi-Fi in use: a device of its own, not
/// one that a program made (a VPN, a bridge, a container's), nor a part of one.
fn is_home(at: &Path, flags: libc::c_int) -> bool {
    let up = libc::IFF_UP | libc::IFF_RUNNING;
    flags & up == up
        && std::fs::read_to_string(at.join("type")).is_ok_and(|t| t.trim() == "1")
        && at.join("device").exists()
        && !at.join("master").exists()
}

/// A socket with word of each change of an interface or an address.
fn changes() -> Res<UdpSocket> {
    unsafe {
        let kind = libc::SOCK_RAW | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC;
        let fd = ok("netlink", libc::socket(libc::AF_NETLINK, kind, libc::NETLINK_ROUTE) as i64)?;
        let s = OwnedFd::from_raw_fd(fd as RawFd);
        let mut a: libc::sockaddr_nl = std::mem::zeroed();
        a.nl_family = libc::AF_NETLINK as _;
        a.nl_groups = (libc::RTMGRP_LINK | libc::RTMGRP_IPV4_IFADDR | libc::RTMGRP_IPV6_IFADDR) as _;
        let size = std::mem::size_of_val(&a) as _;
        ok("netlink", libc::bind(s.as_raw_fd(), (&a as *const libc::sockaddr_nl).cast(), size) as i64)?;
        Ok(s.into())
    }
}

/// So many a second, and more at once after a rest.
struct Limit {
    rate: f64,
    most: f64,
    left: f64,
    at: Instant,
    over: u32,
}

impl Limit {
    fn new((rate, most): (u32, u32), now: Instant) -> Limit {
        Limit { rate: rate.into(), most: most.into(), left: most.into(), at: now, over: 0 }
    }

    fn allows(&mut self, now: Instant) -> bool {
        self.left = (self.left + now.duration_since(self.at).as_secs_f64() * self.rate).min(self.most);
        self.at = now;
        let allows = self.left >= 1.0;
        if allows {
            self.left -= 1.0;
        } else {
            self.over += 1;
        }
        allows
    }
}

/// One socket on one interface: for a kind's group, or, to ask from, with a
/// port of its own. `first` sets what has to be set before it has an address.
fn socket(kind: Kind, six: bool, link: u32, to_all: bool, first: impl Fn(&OwnedFd) -> Res<()>) -> Res<UdpSocket> {
    let s = sys::udp(six)?;
    if six {
        sys::set(&s, libc::IPPROTO_IPV6, libc::IPV6_V6ONLY, &1)?;
    }
    first(&s)?;
    if to_all {
        // Beside every other program that listens for the same.
        sys::set(&s, libc::SOL_SOCKET, libc::SO_REUSEADDR, &1)?;
        sys::set(&s, libc::SOL_SOCKET, libc::SO_REUSEPORT, &1)?;
        let group = group(kind, six, link);
        sys::bind(&s, group)?;
        match group.ip() {
            IpAddr::V4(g) => {
                let imr_multiaddr = libc::in_addr { s_addr: u32::from(g).to_be() };
                let there = libc::ip_mreqn { imr_multiaddr, imr_address: libc::in_addr { s_addr: 0 }, imr_ifindex: link as _ };
                sys::set(&s, libc::IPPROTO_IP, libc::IP_ADD_MEMBERSHIP, &there)?;
            }
            IpAddr::V6(g) => {
                let there = libc::ipv6_mreq { ipv6mr_multiaddr: libc::in6_addr { s6_addr: g.octets() }, ipv6mr_interface: link };
                sys::set(&s, libc::IPPROTO_IPV6, libc::IPV6_ADD_MEMBERSHIP, &there)?;
            }
        }
    }
    if kind == Kind::Mdns {
        // Both ways, as some look at it (RFC 6762, 11).
        let (level, one, all) = match six {
            false => (libc::IPPROTO_IP, libc::IP_TTL, libc::IP_MULTICAST_TTL),
            true => (libc::IPPROTO_IPV6, libc::IPV6_UNICAST_HOPS, libc::IPV6_MULTICAST_HOPS),
        };
        sys::set(&s, level, one, &255)?;
        sys::set(&s, level, all, &255)?;
    }
    Ok(s.into())
}

/// Whom a question of this kind is for, on that interface.
fn group(kind: Kind, six: bool, link: u32) -> SocketAddr {
    match kind.group(six) {
        IpAddr::V6(g) => SocketAddrV6::new(g, kind.port(), 0, link).into(),
        g => SocketAddr::new(g, kind.port()),
    }
}

/// A socket on a home network, which hears nothing of this computer: not what
/// a program here sends to all, nor what one sends to its port by an address
/// of this computer's. Our questions are not given to programs here either.
fn outside(kind: Kind, six: bool, link: u32, to_all: bool) -> Res<UdpSocket> {
    socket(kind, six, link, to_all, |s| {
        sys::set(s, libc::SOL_SOCKET, libc::SO_BINDTOIFINDEX, &link)?;
        // By the kernel's marks: not a copy of what was sent from here, and
        // come in by this very interface. A bind alone does not say the last.
        let (load, is, end) = (0x20, 0x15, 0x06);
        let mark = |n: i32| (libc::SKF_AD_OFF + n) as u32;
        let line = |code, jt, jf, k| libc::sock_filter { code, jt, jf, k };
        let mut lines = [
            line(load, 0, 0, mark(libc::SKF_AD_PKTTYPE)),
            line(is, 3, 0, libc::PACKET_LOOPBACK as u32),
            line(load, 0, 0, mark(libc::SKF_AD_IFINDEX)),
            line(is, 0, 1, link),
            line(end, 0, 0, 0x40000),
            line(end, 0, 0, 0),
        ];
        let filter = libc::sock_fprog { len: lines.len() as _, filter: lines.as_mut_ptr() };
        sys::set(s, libc::SOL_SOCKET, libc::SO_ATTACH_FILTER, &filter)?;
        let (level, name) = if six { (libc::IPPROTO_IPV6, libc::IPV6_MULTICAST_LOOP) } else { (libc::IPPROTO_IP, libc::IP_MULTICAST_LOOP) };
        sys::set(s, level, name, &0)
    })
}

/// The sockets inside, which may send under any address.
fn inside(ns: &Namespaces) -> Res<[UdpSocket; 6]> {
    let child = Child::new(|line| {
        sys::setns(&ns.user, libc::CLONE_NEWUSER)?;
        sys::setns(&ns.net, libc::CLONE_NEWNET)?;
        let link = unsafe { libc::if_nametoindex(join::INSIDE.as_ptr()) };
        if link == 0 {
            return Err("the person's network has no way out yet".into());
        }
        let open = |(kind, six)| {
            let (level, name) = if six { (libc::IPPROTO_IPV6, libc::IPV6_TRANSPARENT) } else { (libc::IPPROTO_IP, libc::IP_TRANSPARENT) };
            socket(kind, six, link, true, |s| sys::set(s, level, name, &1))
        };
        let all = WAYS.into_iter().map(open).collect::<Res<Vec<_>>>()?;
        let files: Vec<RawFd> = all.iter().map(|s| s.as_raw_fd()).collect();
        sys::send_files(line.as_raw_fd(), b"s", &files)
    })?;
    Ok(sys::receive_files::<6>(child.line.as_raw_fd())?.map(Into::into))
}

/// A socket on a home network: for what devices say to all, and to ask for all
/// to hear; or, with an asker, for who asked from a port of its own.
struct Ear {
    way: usize,
    link: u32,
    socket: UdpSocket,
    asker: Option<SocketAddr>,
    /// For an asker's.
    until: Instant,
}

struct Relay {
    inside: [UdpSocket; 6],
    /// The interface inside.
    link: u32,
    computer: Computer,
    ears: Vec<Ear>,
    questions: Limit,
    answers: Limit,
    gave_way: u32,
    said: Option<Instant>,
}

impl Relay {
    fn new(inside: [UdpSocket; 6], now: Instant) -> Res<Relay> {
        let SocketAddr::V6(a) = inside[1].local_addr().map_err(|e| format!("a socket inside: {e}"))? else {
            return Err("the sockets inside are not in their order".into());
        };
        let (questions, answers) = (Limit::new(QUESTIONS, now), Limit::new(ANSWERS, now));
        Ok(Relay { inside, link: a.scope_id(), computer: Computer::default(), ears: Vec::new(), questions, answers, gave_way: 0, said: None })
    }

    /// The computer's networks as they are now. What was asked on one that is
    /// gone, or another now, is not asked on the next.
    fn look(&mut self, computer: Computer, now: Instant) {
        let stays = |link| computer.homes.iter().any(|h| h.link == link && self.computer.homes.contains(h));
        self.ears.retain(|e| stays(e.link));
        for home in computer.homes.iter().filter(|h| !self.computer.homes.contains(h)) {
            for (way, (kind, six)) in WAYS.into_iter().enumerate() {
                if home.nets.iter().any(|(a, _)| a.is_ipv6() == six) {
                    match outside(kind, six, home.link, true) {
                        Ok(socket) => self.ears.push(Ear { way, link: home.link, socket, asker: None, until: now }),
                        // It may have gone meanwhile: there is word of that.
                        Err(e) => sys::journal(4, &format!("one way to ask a home network is not open: {e}")),
                    }
                }
            }
        }
        self.computer = computer;
    }

    /// Adds what is waited for, and says for how many milliseconds at most.
    fn watch(&self, watched: &mut Vec<(RawFd, libc::c_short)>) -> i32 {
        let sockets = self.inside.iter().chain(self.ears.iter().map(|e| &e.socket));
        watched.extend(sockets.map(|s| (s.as_raw_fd(), libc::POLLIN)));
        sys::ms_until(self.ears.iter().filter(|e| e.asker.is_some()).map(|e| e.until).min())
    }

    /// Does what can be done, by what `watch` had added.
    fn turn(&mut self, got: &[libc::c_short], now: Instant) {
        let mut buffer = [0; LARGEST + 1];
        let (asked, answered) = got.split_at(self.inside.len());
        for (e, _) in self.ears.iter().zip(answered).filter(|(_, got)| **got != 0) {
            let (kind, six) = WAYS[e.way];
            let to = e.asker.unwrap_or(group(kind, six, self.link));
            for _ in 0..AT_ONCE {
                let Ok((n, who)) = e.socket.recv_from(&mut buffer) else { break };
                let home = self.computer.homes.iter().find(|h| h.link == e.link);
                if n <= LARGEST
                    && home.is_some_and(|h| self.computer.takes(h, who.ip()))
                    && kind.answers(&buffer[..n], e.asker.is_none())
                    && self.answers.allows(now)
                {
                    let _ = sys::send_from(&self.inside[e.way], &buffer[..n], to, who.ip(), self.link);
                }
            }
        }
        self.ears.retain(|e| e.asker.is_none() || e.until > now);
        for way in (0..WAYS.len()).filter(|w| asked[*w] != 0) {
            for _ in 0..AT_ONCE {
                let Ok((n, asker)) = self.inside[way].recv_from(&mut buffer) else { break };
                self.ask(way, &buffer[..n], asker, now);
            }
        }
    }

    /// What an app said to all inside: if it is a question, asks ours at home.
    fn ask(&mut self, way: usize, said: &[u8], asker: SocketAddr, now: Instant) {
        let (kind, six) = WAYS[way];
        // Only mDNS has answers for all to hear; of the others each is for the
        // port that asked, whatever its number.
        let to_all = kind == Kind::Mdns && asker.port() == kind.port();
        let Some(ours) = kind.question(said, six, to_all) else { return };
        if !self.questions.allows(now) {
            return;
        }
        let asker = (!to_all).then_some(asker);
        if asker.is_some() {
            self.open(way, asker, now);
        }
        for e in self.ears.iter().filter(|e| (e.way, e.asker) == (way, asker)) {
            let _ = e.socket.send_to(&ours, group(kind, six, e.link));
        }
    }

    /// A socket on each home network for this asker, for the next seconds: the
    /// same as before, if they asked already.
    fn open(&mut self, way: usize, asker: Option<SocketAddr>, now: Instant) {
        let theirs = |e: &Ear| (e.way, e.asker) == (way, asker);
        if !self.ears.iter().any(theirs) {
            let mut open: Vec<_> = self.ears.iter().filter(|e| e.asker.is_some()).map(|e| (e.until, e.way, e.asker)).collect();
            open.sort();
            open.dedup();
            if open.len() >= PLACES {
                self.ears.retain(|e| (e.way, e.asker) != (open[0].1, open[0].2));
                self.gave_way += 1;
            }
        }
        let (kind, six) = WAYS[way];
        let links: Vec<u32> = self.ears.iter().filter(|e| e.way == way && e.asker.is_none()).map(|e| e.link).collect();
        for link in links {
            if !self.ears.iter().any(|e| theirs(e) && e.link == link) {
                let socket = outside(kind, six, link, false);
                self.ears.extend(socket.map(|socket| Ear { way, link, socket, asker, until: now }));
            }
        }
        self.ears.iter_mut().filter(|e| theirs(e)).for_each(|e| e.until = now + OPEN);
    }

    /// What was over the limits, for the journal, once a minute at most: how
    /// many, and nothing of who.
    fn over(&mut self, now: Instant) -> Option<String> {
        let counts = [self.questions.over, self.answers.over, self.gave_way];
        if counts == [0; 3] || self.said.is_some_and(|t| now.duration_since(t) < Duration::from_secs(60)) {
            return None;
        }
        self.said = Some(now);
        (self.questions.over, self.answers.over, self.gave_way) = (0, 0, 0);
        let [questions, answers, gave_way] = counts;
        Some(format!("over the limits: {questions} questions and {answers} answers dropped, {gave_way} open questions gave way"))
    }
}

/// The relay, as the person, for as long as their network is the same.
pub fn relay() -> Res<()> {
    let uid = sys::uid();
    if !sys::is_person(uid) {
        return Err("the relay runs as a person".into());
    }
    let (ns, holder) = join::ask(uid, None)?;
    let mut holder = Some(holder);
    let mut relay = Relay::new(inside(&ns)?, Instant::now())?;
    let at = Path::new("/sys/class/net");
    // Listened to before the first look, so that nothing falls between.
    let changes = changes()?;
    relay.look(Computer::now(at)?, Instant::now());
    loop {
        let mut watched = vec![(changes.as_raw_fd(), libc::POLLIN), (holder.as_ref().map_or(-1, |h| h.as_raw_fd()), libc::POLLIN)];
        let first = watched.len();
        let ms = relay.watch(&mut watched);
        let got = sys::poll(&watched, if holder.is_some() { ms } else { (ms as u32).min(1000) as i32 })?;
        let now = Instant::now();
        if got[0] != 0 {
            // Before anything goes in or out by what there was. That there was
            // a change is enough, also when there were too many to be told.
            while changes.recv(&mut [0; 16]).is_ok_and(|n| n > 0) {}
            relay.look(Computer::now(at)?, now);
        } else {
            relay.turn(&got[first..], now);
        }
        if let Some(line) = relay.over(now) {
            sys::journal(5, &line);
        }
        join::keep(uid, &ns, &mut holder, got[1] != 0)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn home(link: u32, nets: &[(&str, u32)]) -> Home {
        Home { link, lost: "1\n".into(), nets: nets.iter().map(|(n, b)| (a(n), *b)).collect() }
    }

    #[test]
    fn an_answer_is_from_a_device_on_that_network() {
        // At home; at a cafe, whose addresses may be anyone's; by a cable that
        // has only what it gave itself.
        let at_home = home(2, &[("192.168.7.2", 24), ("fe80::2", 64), ("2001:db8:1::2", 64)]);
        let cafe = home(3, &[("203.0.113.77", 25)]);
        let all = Computer { own: [a("192.168.7.2"), a("fe80::2"), a("203.0.113.77"), a("10.8.0.1"), a("2001:db8:1::2")].into(), homes: Vec::new() };
        for who in ["192.168.7.50", "fe80::50", "2001:db8:1::50"] {
            assert!(all.takes(&at_home, a(who)) && !all.takes(&cafe, a(who)), "{who}");
        }
        assert!(all.takes(&cafe, a("203.0.113.1")) && !all.takes(&at_home, a("203.0.113.1")));
        for who in ["192.168.7.2", "fe80::2", "192.168.8.1", "203.0.113.200", "2001:db8:2::1", "10.8.0.1", "127.0.0.1", "::1"] {
            assert!(!all.takes(&at_home, a(who)) && !all.takes(&cafe, a(who)), "{who}");
        }
        assert!(in_net(a("8.8.8.8"), (a("1.1.1.1"), 0)) && !in_net(a("::8"), (a("1.1.1.1"), 0)));
        assert!(in_net(a("10.0.0.1"), (a("10.0.0.1"), 32)) && !in_net(a("10.0.0.2"), (a("10.0.0.1"), 32)));
    }

    #[test]
    fn only_a_cable_or_wifi_in_use_is_a_home_network() {
        let at = std::env::temp_dir().join(format!("home-{}", std::process::id()));
        let up = libc::IFF_UP | libc::IFF_RUNNING;
        for (name, kind, has, flags, is) in [
            ("cable", "1\n", &["device"][..], up, true),
            ("not-in", "1\n", &["device"], libc::IFF_UP, false),
            ("off", "1\n", &["device"], 0, false),
            ("made", "1\n", &[], up, false),
            ("vpn", "65534\n", &[], up, false),
            ("in-a-bridge", "1\n", &["device", "master"], up, false),
            ("phone", "519\n", &["device"], up, false),
        ] {
            let folder = at.join(name);
            has.iter().for_each(|h| std::fs::create_dir_all(folder.join(h)).unwrap());
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("type"), kind).unwrap();
            assert_eq!(is_home(&folder, flags), is, "{name}");
        }
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn a_limit_lets_many_through_at_once_and_then_so_many_a_second() {
        let start = Instant::now();
        let mut limit = Limit::new(QUESTIONS, start);
        let mut passed = |ms: u64, tries: u32| (0..tries).filter(|_| limit.allows(start + Duration::from_millis(ms))).count();
        assert_eq!(passed(0, 100), 40);
        assert_eq!(passed(50, 100), 0);
        assert_eq!(passed(1050, 100), 10);
        assert_eq!(passed(60_000, 100), 40);
        assert_eq!(limit.over, 60 + 100 + 90 + 60);
    }

    /// A relay between plain sockets, with one home network: the loopback
    /// interface, which every computer has.
    fn made(now: Instant) -> Relay {
        let inside = WAYS.map(|(_, six)| UdpSocket::bind(if six { "[::]:0" } else { "0.0.0.0:0" }).unwrap());
        let mut relay = Relay::new(inside, now).unwrap();
        let one = |way| Ear { way, link: 1, socket: UdpSocket::bind("127.0.0.1:0").unwrap(), asker: None, until: now };
        relay.ears = vec![one(0), one(2)];
        relay.computer.homes = vec![home(1, &[("127.0.0.1", 8)])];
        relay
    }

    /// The ports that have asked, the oldest first.
    fn asked(relay: &Relay) -> Vec<u16> {
        let mut open: Vec<_> = relay.ears.iter().filter_map(|e| Some((e.until, e.asker?.port()))).collect();
        open.sort();
        open.into_iter().map(|(_, port)| port).collect()
    }

    const SEARCH: &[u8] = b"M-SEARCH * HTTP/1.1\r\nST: ssdp:all\r\n\r\n";

    fn port(n: u16) -> SocketAddr {
        SocketAddr::new(a("192.0.0.2"), n)
    }

    #[test]
    fn who_asks_again_takes_no_new_place_and_the_oldest_gives_way() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut relay = made(start);
        for n in 0..PLACES as u16 {
            relay.ask(2, SEARCH, port(40000 + n), at(n.into()));
        }
        // The first asks again, and is not the oldest any more.
        relay.ask(2, SEARCH, port(40000), at(100));
        assert_eq!((asked(&relay).len(), relay.gave_way), (PLACES, 0));
        relay.ask(2, SEARCH, port(50000), at(101));
        let ports = asked(&relay);
        assert_eq!((ports.len(), relay.gave_way), (PLACES, 1));
        assert_eq!((ports[0], &ports[PLACES - 2..]), (40002, &[40000, 50000][..]));
        // No question, no place; asked for all to hear, as only mDNS is,
        // neither.
        let names = b"\0\0\0\0\0\x01\0\0\0\0\0\0\x02tv\x05local\0\0\x01\0\x01";
        relay.ask(2, b"hello", port(50001), at(102));
        relay.ask(0, names, port(5353), at(103));
        assert_eq!(asked(&relay).last(), Some(&50000));
        relay.ask(0, names, port(50002), at(104));
        relay.ask(2, SEARCH, port(1900), at(105));
        assert_eq!(asked(&relay)[PLACES - 2..], [50002, 1900]);
        // When their time is over the places are free, and the groups stay.
        relay.turn(&[0; 6 + 2 + PLACES], at(105) + OPEN);
        assert_eq!((asked(&relay).len(), relay.ears.len()), (0, 2));
    }

    #[test]
    fn a_network_that_goes_ends_what_was_asked_on_it() {
        let now = Instant::now();
        let left = |homes: Vec<Home>| {
            let mut relay = made(now);
            relay.ask(2, SEARCH, port(40000), now);
            assert_eq!(asked(&relay), [40000]);
            relay.look(Computer { homes, ..Default::default() }, now);
            asked(&relay).len()
        };
        let same = home(1, &[("127.0.0.1", 8)]);
        assert_eq!(left(vec![same.clone()]), 1);
        assert_eq!(left(vec![home(9, &[]), same.clone()]), 1);
        // Gone; another there; one that looks the same after it was away.
        assert_eq!(left(vec![]), 0);
        assert_eq!(left(vec![home(1, &[("127.0.0.9", 8)])]), 0);
        assert_eq!(left(vec![Home { lost: "2\n".into(), ..same }]), 0);
    }

    #[test]
    fn the_journal_has_counts_and_a_line_a_minute() {
        let now = Instant::now();
        let mut relay = made(now);
        assert_eq!(relay.over(now), None);
        for n in 0..50 {
            relay.ask(2, SEARCH, port(40000 + n), now);
        }
        let line = "over the limits: 10 questions and 0 answers dropped, 8 open questions gave way";
        assert_eq!(relay.over(now).as_deref(), Some(line));
        relay.ask(2, SEARCH, port(1), now);
        assert_eq!(relay.over(now + Duration::from_secs(59)), None);
        assert!(relay.over(now + Duration::from_secs(60)).unwrap().contains(" 1 questions "));
    }
}
