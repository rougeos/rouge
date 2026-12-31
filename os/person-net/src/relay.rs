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
use std::ffi::{CStr, CString};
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
const SECOND: Duration = Duration::from_secs(1);
/// The least time from one look at the computer's networks to the next.
const LOOKS: Duration = Duration::from_millis(100);
/// While a socket could not be opened: the time to the next try, twice as long
/// each time, up to the second.
const TRIES: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(300)];
/// How many datagrams of one socket are taken before the others' turn.
const AT_ONCE: usize = 64;

/// Every way to ask, over IPv4 and over IPv6: what the sockets inside are for,
/// in their order.
const WAYS: [(Kind, bool); 6] =
    [(Kind::Mdns, false), (Kind::Mdns, true), (Kind::Ssdp, false), (Kind::Ssdp, true), (Kind::Wsd, false), (Kind::Wsd, true)];

/// One network of the computer's that a device may be on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Home {
    pub link: u32,
    /// How often its connection was lost. What is there afterwards may look
    /// the same and be another network.
    lost: String,
    /// The computer's addresses there, and how many bits are the network's.
    nets: Vec<(IpAddr, u32)>,
}

#[derive(Default)]
pub struct Computer {
    pub homes: Vec<Home>,
    /// Every address of this computer.
    own: BTreeSet<IpAddr>,
}

impl Home {
    /// The computer's addresses there that another device can name.
    pub fn addresses(&self) -> impl Iterator<Item = IpAddr> + '_ {
        let is_named = |a: &IpAddr| !matches!(a, IpAddr::V6(a) if a.is_unicast_link_local());
        self.nets.iter().map(|n| n.0).filter(is_named)
    }
}

fn in_net(who: IpAddr, (net, bits): (IpAddr, u32)) -> bool {
    // As one number, from the top.
    let whole = |a: IpAddr| match a {
        IpAddr::V4(a) => (u32::from(a) as u128) << 96,
        IpAddr::V6(a) => u128::from(a),
    };
    who.is_ipv4() == net.is_ipv4() && bits > 0 && (whole(who) ^ whole(net)) >> (128 - bits) == 0
}

impl Computer {
    /// The network of `home` as it is now, where it is still there with the
    /// address `at`: the same interface, not lost since. Other addresses may
    /// come and go.
    pub fn current(&self, home: &Home, at: IpAddr) -> Option<&Home> {
        self.homes.iter().find(|h| (h.link, &h.lost) == (home.link, &home.lost) && h.addresses().any(|a| a == at))
    }

    /// Whether an answer that came by `home` may be a device's there. What
    /// network it is, and whose, makes no difference: as for the helper.
    pub fn takes(&self, home: &Home, who: IpAddr) -> bool {
        !self.own.contains(&who) && home.nets.iter().any(|n| in_net(who, *n))
    }

    /// `at`: the kernel's folder of interfaces.
    pub fn now(at: &Path) -> Res<Computer> {
        let mut all = Computer::default();
        for (name, flags, a, mask) in addresses()? {
            all.own.insert(a);
            let at = at.join(name.to_string_lossy().as_ref());
            let Some(mask) = mask.filter(|_| is_home(&at, flags)) else { continue };
            // An interface that has gone meanwhile has no such file, or the
            // number 0. To the kernel 0 is every network.
            let Ok(lost) = std::fs::read_to_string(at.join("carrier_down_count")) else { continue };
            let link = unsafe { libc::if_nametoindex(name.as_ptr()) };
            if link == 0 {
                continue;
            }
            let bits = match mask {
                IpAddr::V4(m) => u32::from(m).count_ones(),
                IpAddr::V6(m) => u128::from(m).count_ones(),
            };
            match all.homes.iter_mut().find(|h| h.link == link) {
                Some(h) => h.nets.push((a, bits)),
                None => all.homes.push(Home { link, lost, nets: vec![(a, bits)] }),
            }
        }
        Ok(all)
    }
}

/// An address: its interface, the flags of that, and the mask, where it has one.
pub type Address = (CString, libc::c_int, IpAddr, Option<IpAddr>);

/// Every address in the network that this process is in.
pub fn addresses() -> Res<Vec<Address>> {
    let mut first: *mut libc::ifaddrs = std::ptr::null_mut();
    ok("getifaddrs", unsafe { libc::getifaddrs(&mut first) } as i64)?;
    let (mut all, mut next) = (Vec::new(), first);
    while let Some(one) = unsafe { next.as_ref() } {
        next = one.ifa_next;
        if let Some(a) = ip(one.ifa_addr) {
            let name = unsafe { CStr::from_ptr(one.ifa_name) }.to_owned();
            all.push((name, one.ifa_flags as _, a, ip(one.ifa_netmask)));
        }
    }
    unsafe { libc::freeifaddrs(first) };
    Ok(all)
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

/// Takes all that is there. More than the kernel keeps for us is no matter,
/// and it says so once in between.
fn empty(changes: &UdpSocket) {
    for _ in 0..10_000 {
        match changes.recv(&mut [0; 16]).map_err(|e| e.raw_os_error()) {
            Ok(_) | Err(Some(libc::ENOBUFS | libc::EINTR)) => {}
            Err(_) => return,
        }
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
        // Beside every other program that listens for the same, whichever of
        // the two it sets.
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
    if link == 0 {
        return Err("no interface to ask on".into());
    }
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

/// The sockets inside, which may send under any address. The person's network
/// always has IPv6 (README, Addresses).
fn inside(ns: &Namespaces) -> Res<[UdpSocket; 6]> {
    let child = Child::new(|line| {
        sys::setns(&ns.user, libc::CLONE_NEWUSER)?;
        sys::setns(&ns.net, libc::CLONE_NEWNET)?;
        let link = unsafe { libc::if_nametoindex(join::INSIDE.as_ptr()) };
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

/// The addresses that apps have inside. pasta gives the interface its own, the
/// kernel one more, which both take a moment.
fn apps(ns: &Namespaces) -> Res<BTreeSet<IpAddr>> {
    let mut child = Child::new(|line| {
        sys::setns(&ns.user, libc::CLONE_NEWUSER)?;
        sys::setns(&ns.net, libc::CLONE_NEWNET)?;
        let end = Instant::now() + Duration::from_secs(10);
        let apps = loop {
            let on_it = addresses()?.into_iter().filter(|(name, ..)| name.as_c_str() == join::INSIDE);
            let apps: Vec<IpAddr> = on_it.map(|(_, _, a, _)| a).collect();
            let own = |a: &IpAddr| matches!(a, IpAddr::V6(a) if a.is_unicast_link_local());
            if apps.iter().any(IpAddr::is_ipv4) && apps.iter().any(own) {
                break apps;
            }
            if Instant::now() > end {
                return Err("the person's network has no way out yet".into());
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        sys::say_addresses(line, &apps)
    })?;
    sys::hear_addresses(&mut child.line)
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

impl Ear {
    fn is_over(&self, now: Instant) -> bool {
        self.asker.is_some() && self.until <= now
    }
}

struct Relay {
    inside: [UdpSocket; 6],
    /// The addresses of apps inside. What we send in to all comes to our own
    /// sockets too, and has a device's.
    apps: BTreeSet<IpAddr>,
    /// A question from an address that is not one of them: its way, what it
    /// says and who asked. The address may be new.
    unknown: Option<(usize, Vec<u8>, SocketAddr)>,
    /// The interface inside.
    link: u32,
    computer: Computer,
    ears: Vec<Ear>,
    /// When to look again although nothing changed, and the pause after that.
    again: Option<Instant>,
    pause: Duration,
    questions: Limit,
    answers: Limit,
    gave_way: u32,
    said: Option<Instant>,
}

impl Relay {
    fn new(inside: [UdpSocket; 6], apps: BTreeSet<IpAddr>, now: Instant) -> Res<Relay> {
        let SocketAddr::V6(a) = inside[1].local_addr().map_err(|e| format!("a socket inside: {e}"))? else {
            return Err("the sockets inside are not in their order".into());
        };
        let (questions, answers) = (Limit::new(QUESTIONS, now), Limit::new(ANSWERS, now));
        let (link, computer, ears) = (a.scope_id(), Computer::default(), Vec::new());
        let unknown = None;
        Ok(Relay { inside, apps, unknown, link, computer, ears, again: None, pause: TRIES[0], questions, answers, gave_way: 0, said: None })
    }

    /// The computer's networks as they are now. What was asked on one that is
    /// gone, or another now, is not asked on the next. What could not be opened
    /// is tried again, and so is the look where it failed: until then no
    /// network is known.
    fn look(&mut self, computer: Res<Computer>, now: Instant) {
        let (computer, mut missing) = match computer {
            Ok(c) => (c, None),
            Err(e) => (Computer::default(), Some(e)),
        };
        let stays = |link| computer.homes.iter().any(|h| h.link == link && self.computer.homes.contains(h));
        self.ears.retain(|e| stays(e.link));
        for Home { link, nets, .. } in &computer.homes {
            for (way, (kind, six)) in WAYS.into_iter().enumerate() {
                let there = self.ears.iter().any(|e| (e.link, e.way, e.asker) == (*link, way, None));
                if !there && nets.iter().any(|(a, _)| a.is_ipv6() == six) {
                    match outside(kind, six, *link, true) {
                        Ok(socket) => self.ears.push(Ear { way, link: *link, socket, asker: None, until: now }),
                        Err(e) => missing = Some(e),
                    }
                }
            }
        }
        self.computer = computer;
        self.again = missing.as_ref().map(|_| now + self.pause);
        match missing {
            None => self.pause = TRIES[0],
            Some(e) => {
                if self.pause == TRIES[0] {
                    sys::journal(4, &format!("one way to ask a home network is not there yet: {e}"));
                }
                self.pause = (self.pause * 2).min(TRIES[1]);
            }
        }
    }

    /// Adds what is waited for, and says for how many milliseconds at most.
    fn watch(&self, watched: &mut Vec<(RawFd, libc::c_short)>) -> i32 {
        let sockets = self.inside.iter().chain(self.ears.iter().map(|e| &e.socket));
        watched.extend(sockets.map(|s| (s.as_raw_fd(), libc::POLLIN)));
        sys::ms_until(self.ears.iter().filter(|e| e.asker.is_some()).map(|e| e.until).chain(self.again).min())
    }

    /// Does what can be done, by what `watch` had added. A socket with nothing
    /// to take is no matter.
    fn turn(&mut self, got: &[libc::c_short], now: Instant) {
        let mut buffer = [0; LARGEST + 1];
        let (asked, answered) = got.split_at(self.inside.len());
        for (e, _) in self.ears.iter().zip(answered).filter(|(e, got)| **got != 0 && !e.is_over(now)) {
            let (kind, six) = WAYS[e.way];
            let to = e.asker.unwrap_or(group(kind, six, self.link));
            // `look` leaves no socket without its home.
            let Some(home) = self.computer.homes.iter().find(|h| h.link == e.link) else { continue };
            for _ in 0..AT_ONCE {
                let Ok((n, who)) = e.socket.recv_from(&mut buffer) else { break };
                if n <= LARGEST
                    && self.computer.takes(home, who.ip())
                    && kind.answers(&buffer[..n], who.port(), e.asker.is_none())
                    && self.answers.allows(now)
                {
                    let _ = sys::send_from(&self.inside[e.way], &buffer[..n], to, who.ip(), self.link);
                }
            }
        }
        self.ears.retain(|e| !e.is_over(now));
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
        // Only an app's, and only where there is a network to ask on.
        let there = self.ears.iter().any(|e| e.way == way && e.asker.is_none());
        if !self.apps.contains(&asker.ip()) {
            self.unknown = Some((way, said.to_vec(), asker));
            return;
        }
        if !there || !self.questions.allows(now) {
            return;
        }
        let asker = (!to_all).then_some(asker);
        if let Some(asker) = asker {
            self.open(way, asker, now);
        }
        for e in self.ears.iter().filter(|e| (e.way, e.asker) == (way, asker)) {
            let _ = e.socket.send_to(&ours, group(kind, six, e.link));
        }
    }

    /// A socket on each home network for this asker, for the next seconds: the
    /// same as before, if they asked already.
    fn open(&mut self, way: usize, asker: SocketAddr, now: Instant) {
        let theirs = |e: &Ear| (e.way, e.asker) == (way, Some(asker));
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
                self.ears.extend(socket.map(|socket| Ear { way, link, socket, asker: Some(asker), until: now }));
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
    // The addresses first: this waits until the interface has them.
    let apps = || apps(&ns);
    let first = apps()?;
    let mut relay = Relay::new(inside(&ns)?, first, Instant::now())?;
    let at = Path::new("/sys/class/net");
    // Listened to before the first look, so that nothing falls between.
    let changes = changes()?;
    let mut looked = Instant::now();
    relay.look(Computer::now(at), looked);
    let (mut asked, mut read) = (looked, looked);
    loop {
        let mut watched = vec![(changes.as_raw_fd(), libc::POLLIN), (holder.as_ref().map_or(-1, |h| h.as_raw_fd()), libc::POLLIN)];
        let first = watched.len();
        let ms = relay.watch(&mut watched);
        let got = sys::poll(&watched, if holder.is_some() { ms } else { (ms as u32).min(1000) as i32 })?;
        let now = Instant::now();
        if got[0] != 0 || relay.again.is_some_and(|t| t <= now) {
            // Nothing goes in or out by what there was: first a look, also if
            // that has to wait. That there was a change is enough.
            std::thread::sleep((looked + LOOKS).saturating_duration_since(now));
            empty(&changes);
            looked = Instant::now();
            relay.look(Computer::now(at), looked);
            // Now, and not after the next change: they may come without end.
            relay.turn(&vec![libc::POLLIN; relay.inside.len() + relay.ears.len()], looked);
        } else {
            relay.turn(&got[first..], now);
        }
        // Once a second at most the addresses inside are read again for it.
        if let Some((way, said, asker)) = relay.unknown.take().filter(|_| now >= read + SECOND) {
            read = now;
            if let Ok(addresses) = apps() {
                relay.apps = addresses;
            }
            relay.ask(way, &said, asker, now);
            relay.unknown = None;
        }
        if let Some(line) = relay.over(now) {
            sys::journal(5, &line);
        }
        // It takes a moment when there is no holder: once a second.
        if got[1] != 0 || holder.is_none() && now >= asked + SECOND {
            asked = now;
            join::keep(uid, &ns, &mut holder, got[1] != 0)?;
        }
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
        // A net of every address is none.
        assert!(!in_net(a("8.8.8.8"), (a("1.1.1.1"), 0)) && !in_net(a("::8"), (a("1.1.1.1"), 0)));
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

    fn plain(at: &str) -> UdpSocket {
        let s = UdpSocket::bind(at).unwrap();
        s.set_nonblocking(true).unwrap();
        s
    }

    /// A relay between plain sockets, with one home network: the loopback
    /// interface, which every computer has.
    fn made(now: Instant) -> Relay {
        let inside = WAYS.map(|(_, six)| plain(if six { "[::]:0" } else { "0.0.0.0:0" }));
        let mut relay = Relay::new(inside, [port(0).ip()].into(), now).unwrap();
        let one = |way| Ear { way, link: 1, socket: plain("127.0.0.1:0"), asker: None, until: now };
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

    const NAMES: &[u8] = b"\0\0\0\0\0\x01\0\0\0\0\0\0\x02tv\x05local\0\0\x01\0\x01";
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
        relay.ask(2, b"hello", port(50001), at(102));
        relay.ask(0, NAMES, port(5353), at(103));
        assert_eq!(asked(&relay).last(), Some(&50000));
        relay.ask(0, NAMES, port(50002), at(104));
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
            relay.look(Ok(Computer { homes, ..Default::default() }), now);
            asked(&relay).len()
        };
        let same = home(1, &[("127.0.0.1", 8)]);
        assert_eq!(left(vec![same.clone()]), 1);
        assert_eq!(left(vec![home(9, &[]), same.clone()]), 1);
        // Gone; another there; one that looks the same after it was away.
        assert_eq!(left(vec![]), 0);
        assert_eq!(left(vec![home(1, &[("127.0.0.9", 8)])]), 0);
        assert_eq!(left(vec![Home { lost: "2\n".into(), ..same }]), 0);
        // Not known: no network, and another look soon.
        let mut relay = made(now);
        relay.look(Err("no more files".into()), now);
        assert_eq!((relay.ears.len(), relay.again), (0, Some(now + TRIES[0])));
    }

    #[test]
    fn no_socket_is_opened_on_no_interface() {
        for to_all in [false, true] {
            assert!(outside(Kind::Mdns, false, 0, to_all).is_err());
            assert!(outside(Kind::Mdns, false, 1, to_all).is_ok());
        }
    }

    #[test]
    fn a_socket_that_is_missing_is_tried_again_less_and_less_often() {
        let start = Instant::now();
        let mut relay = Relay::new(made(start).inside, BTreeSet::new(), start).unwrap();
        // No socket opens on the interface 0.
        let on = |link| Ok(Computer { homes: vec![home(link, &[("127.0.0.1", 8)])], ..Default::default() });
        let mut now = start;
        let pauses: Vec<u64> = (0..10)
            .map(|_| {
                relay.look(on(0), now);
                let pause = relay.again.unwrap() - now;
                now += pause;
                pause.as_secs()
            })
            .collect();
        assert_eq!(pauses, [1, 2, 4, 8, 16, 32, 64, 128, 256, 300]);
        relay.look(on(1), now);
        assert_eq!((relay.ears.len(), relay.again, relay.pause), (3, None, TRIES[0]));
        // The same network, and one is not there: only that one is opened.
        relay.ears.remove(1);
        relay.look(on(1), now);
        assert_eq!(relay.ears.iter().map(|e| e.way).collect::<Vec<_>>(), [0, 4, 2]);
    }

    #[test]
    fn what_came_from_home_opens_nothing_and_neither_does_a_way_without_a_network() {
        let now = Instant::now();
        let mut relay = made(now);
        let device = |port| SocketAddr::new(a("192.168.7.50"), port);
        // Ours come back from a device's address, whatever is in them. The
        // last is over IPv6, where this one has no network.
        for (way, said, asker) in
            [(2, SEARCH, device(1900)), (2, SEARCH, device(40000)), (0, NAMES, device(5353)), (0, NAMES, device(40000)), (3, SEARCH, port(40000))]
        {
            relay.ask(way, said, asker, now);
        }
        assert_eq!((asked(&relay).len(), relay.questions.left), (0, QUESTIONS.1.into()));
        // The last of them is kept, as its address may be new; nothing else is.
        assert_eq!(relay.unknown.take(), Some((0, NAMES.to_vec(), device(40000))));
        relay.ask(2, b"NOTIFY * HTTP/1.1\r\n\r\n", device(1900), now);
        assert_eq!(relay.unknown, None);
        relay.ask(2, SEARCH, port(40000), now);
        assert_eq!((asked(&relay).len(), relay.questions.left), (1, (QUESTIONS.1 - 1).into()));
    }

    #[test]
    fn a_question_whose_time_is_over_hands_nothing_on() {
        let now = Instant::now();
        let handed = |later| {
            let mut relay = made(now);
            relay.ask(2, SEARCH, port(40000), now);
            // In place of the socket on a network, one that hears this computer.
            relay.ears[2].socket = plain("127.0.0.1:0");
            let to = relay.ears[2].socket.local_addr().unwrap();
            UdpSocket::bind("127.0.0.1:0").unwrap().send_to(b"HTTP/1.1 200 OK\r\n\r\n", to).unwrap();
            relay.turn(&[1; 6 + 3], now + later);
            ANSWERS.1 as f64 - relay.answers.left
        };
        assert_eq!((handed(Duration::ZERO), handed(OPEN)), (1.0, 0.0));
    }

    #[test]
    fn answers_over_the_limit_are_dropped_and_counted() {
        let now = Instant::now();
        let mut relay = made(now);
        let (device, to) = (UdpSocket::bind("127.0.0.1:0").unwrap(), relay.ears[1].socket.local_addr().unwrap());
        for _ in 0..7 {
            for _ in 0..AT_ONCE {
                device.send_to(b"NOTIFY * HTTP/1.1\r\n\r\n", to).unwrap();
            }
            relay.turn(&[1; 6 + 2], now);
        }
        assert_eq!(relay.answers.over, 7 * AT_ONCE as u32 - ANSWERS.1);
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
