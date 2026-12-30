//! What lets another device at home reach a server inside an app that the
//! person has said yes for (task T2334, D454; README, Reached from home).
//!
//! A unit of the person's. On the computer's side it listens on a cable or
//! Wi-Fi only, on the computer's addresses there, for the TCP ports that such
//! an app listens on. Inside, it connects from the other device's own address,
//! so that the app sees who it is. A child in the person's network has the
//! rights that this takes; this process has none.
//!
//! What comes back to that address is found by a mark on our own sockets, which
//! the app's end of a connection takes over from us. One routing rule sends what
//! carries it back to us: nothing else is touched, whatever its port.
//!
//! Which app holds a socket is the kernel's word: the control group of the
//! socket, which of an app's is its scope. It is judged on the connection that
//! was made, before a byte of it is passed. One thread passes them all.

use crate::relay::{Computer, Home};
use crate::sys::{self, ok, Child, Namespaces, Res};
use crate::join;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// The word of rouge-answers (os/services/answers/words).
const WORD: &str = "reached";
const ANSWERS: &str = "/run/rouge-answers/answers";
const CHANGED: &str = "/run/rouge/answers";
/// The routing table of what comes back to us, and the mark that leads there.
const TABLE: &str = "4545";
const MARK: u32 = 0x4545;
/// Connections at once, for all apps of the person, and of one device among
/// them.
const MOST: usize = 128;
const PER_DEVICE: usize = 32;
/// Ports offered at once, for one app and for all.
const PORTS_PER_APP: usize = 8;
const PORTS: usize = 32;
/// How long the connection inside may take to be made.
const JOIN: Duration = Duration::from_secs(3);
/// How often what listens is looked at while an allowed app runs.
const LOOK: Duration = Duration::from_secs(1);
/// How often a list that the kernel calls interrupted is asked for.
const TRIES: usize = 3;
/// The room of each end of a connection, here and in the kernel.
const HELD: usize = 16 << 10;
const BUFFER: libc::c_int = 64 << 10;
/// A device that says nothing is asked after a minute, and given up after six
/// more questions, ten seconds apart.
const KEEP: [(libc::c_int, libc::c_int); 3] = [(libc::TCP_KEEPIDLE, 60), (libc::TCP_KEEPINTVL, 10), (libc::TCP_KEEPCNT, 6)];
/// The app's address inside (join.rs).
const INSIDE4: Ipv4Addr = Ipv4Addr::new(192, 0, 0, 2);
const INSIDE6: Ipv6Addr = Ipv6Addr::new(0xfd5a, 0x7f2c, 0x9b1e, 0, 0, 0, 0, 0x15);

/// The apps with a yes, from the reply of `Read` as rouge-answers writes it
/// (messages.rs there): an app's id has no quote.
fn allowed_in(reply: &str) -> Res<BTreeSet<String>> {
    if !reply.starts_with(r#"{"parameters":{"apps":["#) {
        return Err(format!("the answers cannot be read: {}", reply.chars().take(200).collect::<String>()));
    }
    let yes = format!(r#"{{"word":"{WORD}","state":"yes""#);
    Ok(reply
        .split(r#"{"id":""#)
        .skip(1)
        .filter(|app| app.contains(&yes))
        .filter_map(|app| app.split_once('"').map(|(id, _)| id.to_owned()))
        .collect())
}

fn allowed() -> Res<BTreeSet<String>> {
    let fail = |e| format!("{ANSWERS}: {e}");
    let mut s = UnixStream::connect(ANSWERS).map_err(fail)?;
    s.set_read_timeout(Some(Duration::from_secs(10))).map_err(fail)?;
    s.write_all(b"{\"method\":\"com.rougeos.Answers.Read\"}\0").map_err(fail)?;
    let mut reply = Vec::new();
    s.take(2 << 20).read_to_end(&mut reply).map_err(fail)?;
    allowed_in(String::from_utf8_lossy(&reply).trim_end_matches('\0'))
}

/// The app of a scope's name, `app-flatpak-ID-N.scope`, where systemd writes
/// the ID's `-` as `\x2d`.
fn app_of(scope: &str) -> Option<String> {
    let (id, n) = scope.strip_prefix("app-flatpak-")?.strip_suffix(".scope")?.rsplit_once('-')?;
    (!n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())).then(|| id.replace("\\x2d", "-"))
}

/// The control groups of the person's apps that run, by the number that the
/// kernel gives with a socket.
fn scopes(apps: &Path) -> BTreeMap<u64, String> {
    let all = std::fs::read_dir(apps).into_iter().flatten().flatten();
    all.filter_map(|e| Some((e.metadata().ok()?.ino(), app_of(e.file_name().to_str()?)?))).collect()
}

/// One TCP socket inside, as sock_diag says it.
#[derive(Debug, PartialEq)]
struct Socket {
    local: SocketAddr,
    remote: SocketAddr,
    state: u8,
    group: u64,
    /// An IPv6 one that does not take IPv4.
    is_six_only: bool,
}

#[cfg(test)]
const ESTABLISHED: u8 = 1;
const LISTENING: u8 = 10;

/// The socket of one `inet_diag_msg` (linux/inet_diag.h).
fn socket_of(m: &[u8]) -> Option<Socket> {
    if m.len() < 72 {
        return None;
    }
    let six = i32::from(m[0]) == libc::AF_INET6;
    let port = |at: usize| u16::from_be_bytes([m[at], m[at + 1]]);
    let ip = |at: usize| -> IpAddr {
        let b: [u8; 16] = m[at..at + 16].try_into().expect("sixteen");
        if six { Ipv6Addr::from(b).to_canonical() } else { Ipv4Addr::new(b[0], b[1], b[2], b[3]).into() }
    };
    let (local, remote) = (SocketAddr::new(ip(8), port(4)), SocketAddr::new(ip(24), port(6)));
    let mut socket = Socket { local, remote, state: m[1], group: 0, is_six_only: false };
    let mut at = 72;
    while let Some(head) = m.get(at..at + 4) {
        let (long, kind) = (u16::from_ne_bytes([head[0], head[1]]) as usize, u16::from_ne_bytes([head[2], head[3]]));
        let said = m.get(at + 4..at + long)?;
        match kind {
            11 => socket.is_six_only = said.first() == Some(&1),
            21 => socket.group = u64::from_ne_bytes(said.try_into().ok()?),
            _ => {}
        }
        at += (long + 3) & !3;
    }
    Some(socket)
}

/// A netlink socket made inside the person's network, which speaks of that one.
/// After an error it is thrown away: what is still in it answers an old
/// question.
struct Diag {
    fd: OwnedFd,
    asked: u32,
}

impl Diag {
    /// One question: every socket that listens, of one family, or the one
    /// between `of.0` and `of.1`. None where the kernel says the list was
    /// changed while it was read.
    fn ask(&mut self, family: libc::c_int, of: Option<(SocketAddr, SocketAddr)>) -> Res<Option<Vec<Socket>>> {
        self.asked += 1;
        // nlmsghdr, then inet_diag_req_v2.
        let mut ask = [0u8; 72];
        ask[0..4].copy_from_slice(&72u32.to_ne_bytes());
        ask[4..6].copy_from_slice(&20u16.to_ne_bytes()); // SOCK_DIAG_BY_FAMILY
        let flags: u16 = if of.is_some() { 1 } else { 0x301 };
        ask[6..8].copy_from_slice(&flags.to_ne_bytes());
        ask[8..12].copy_from_slice(&self.asked.to_ne_bytes());
        ask[16] = family as u8;
        ask[17] = libc::IPPROTO_TCP as u8;
        let states: u32 = if of.is_some() { !0 } else { 1 << LISTENING };
        ask[20..24].copy_from_slice(&states.to_ne_bytes());
        if let Some((local, remote)) = of {
            ask[24..26].copy_from_slice(&local.port().to_be_bytes());
            ask[26..28].copy_from_slice(&remote.port().to_be_bytes());
            for (at, ip) in [(28, local.ip()), (44, remote.ip())] {
                match ip {
                    IpAddr::V4(a) => ask[at..at + 4].copy_from_slice(&a.octets()),
                    IpAddr::V6(a) => ask[at..at + 16].copy_from_slice(&a.octets()),
                }
            }
            ask[64..72].fill(0xff); // whatever its number
        }
        let fd = self.fd.as_raw_fd();
        ok("sock_diag", sys::again(|| unsafe { libc::send(fd, ask.as_ptr().cast(), ask.len(), 0) }) as i64)?;
        let (mut all, mut is_whole) = (Vec::new(), true);
        let mut answer = vec![0u8; 32 << 10];
        let number = |b: &[u8]| u32::from_ne_bytes(b.try_into().expect("four"));
        loop {
            let got = ok("sock_diag", sys::again(|| unsafe { libc::recv(fd, answer.as_mut_ptr().cast(), answer.len(), libc::MSG_TRUNC) }) as i64)? as usize;
            let said = answer.get(..got).ok_or("sock_diag says more than there is room for")?;
            let mut at = 0;
            while let Some(head) = said.get(at..at + 16) {
                let long = number(&head[0..4]) as usize;
                let body = said.get(at + 16..at + long).ok_or("sock_diag says a piece of a message")?;
                if number(&head[8..12]) != self.asked {
                    return Err("sock_diag answers another question".into());
                }
                is_whole &= head[6] & 0x10 == 0; // NLM_F_DUMP_INTR
                match u16::from_ne_bytes([head[4], head[5]]) {
                    // A list that could not be finished says so at its end.
                    3 if body.get(..4).is_some_and(|b| number(b) != 0) => return Err("sock_diag does not finish its list".into()),
                    3 => return Ok(is_whole.then_some(all)),
                    2 => {
                        let why = body.get(..4).map_or(0, |b| (number(b) as i32).wrapping_neg());
                        if of.is_some() && why == libc::ENOENT {
                            return Ok(Some(all));
                        }
                        return Err(format!("sock_diag refuses: {}", std::io::Error::from_raw_os_error(why)));
                    }
                    20 => {
                        let socket = socket_of(body).ok_or("sock_diag says no socket")?;
                        if of.is_none() && socket.state != LISTENING {
                            return Err("sock_diag lists what was not asked for".into());
                        }
                        all.push(socket);
                    }
                    _ => return Err("sock_diag answers with what was not asked for".into()),
                }
                if of.is_some() {
                    return Ok(Some(all));
                }
                at += (long.max(16) + 3) & !3;
            }
        }
    }

    /// Every TCP socket that listens, over IPv4 and IPv6.
    fn listening(&mut self) -> Res<Vec<Socket>> {
        let mut all = Vec::new();
        for family in [libc::AF_INET, libc::AF_INET6] {
            let mut tries = std::iter::repeat_with(|| self.ask(family, None)).take(TRIES);
            let whole = tries.find_map(Result::transpose).ok_or("sock_diag: the list is changed again and again")?;
            all.extend(whole?);
        }
        Ok(all)
    }

    /// The other end of the connection from `ours` to `to`, if it is there. The
    /// kernel may answer with a listener instead, which is not taken.
    fn end_of(&mut self, to: SocketAddr, ours: SocketAddr) -> Res<Option<Socket>> {
        let family = if to.is_ipv4() { libc::AF_INET } else { libc::AF_INET6 };
        let found = self.ask(family, Some((to, ours)))?.unwrap_or_default();
        Ok(found.into_iter().find(|s| s.state != LISTENING && s.local == to && s.remote == ours))
    }
}

/// Whether `s` is who a connection of this family may come to.
fn hears(s: &Socket, six: bool) -> bool {
    match s.local.ip() {
        IpAddr::V4(a) => !six && (a.is_unspecified() || a == INSIDE4),
        IpAddr::V6(a) => (a.is_unspecified() && (six || !s.is_six_only)) || (six && a == INSIDE6),
    }
}

/// The ports to offer outside, for IPv4 and for IPv6 each on its own: where
/// every listener that such a connection may come to is an app's with a yes.
/// Each app gets a few, all together no more, the lowest first.
fn offered(listeners: &[Socket], app_at: impl Fn(u64) -> Option<String>) -> BTreeSet<(u16, bool)> {
    let mut held: BTreeMap<(u16, bool), Option<String>> = BTreeMap::new();
    for s in listeners.iter().filter(|s| s.local.port() >= 1024) {
        for six in [false, true].into_iter().filter(|&six| hears(s, six)) {
            let app = app_at(s.group);
            held.entry((s.local.port(), six)).and_modify(|a| *a = a.take().filter(|_| app.is_some())).or_insert(app);
        }
    }
    let mut of: BTreeMap<String, BTreeSet<u16>> = BTreeMap::new();
    let mut all = BTreeSet::new();
    let has_room = |(&(port, six), app): (&(u16, bool), &Option<String>)| {
        let theirs = of.entry(app.clone()?).or_default();
        if !theirs.contains(&port) && theirs.len() == PORTS_PER_APP || !all.contains(&port) && all.len() == PORTS {
            return None;
        }
        theirs.insert(port);
        all.insert(port);
        Some((port, six))
    };
    held.iter().filter_map(has_room).collect()
}

/// Whether `who` may be a device at home on `home`. `inside` are the addresses
/// in the person's network.
fn is_device(computer: &Computer, home: &Home, inside: &BTreeSet<IpAddr>, who: IpAddr) -> bool {
    let link_local = matches!(who, IpAddr::V6(a) if a.is_unicast_link_local());
    !link_local && !who.is_loopback() && !inside.contains(&who) && computer.takes(home, who)
}

/// A new socket, closed in what is started.
fn socket(family: libc::c_int, kind: libc::c_int, protocol: libc::c_int) -> Res<OwnedFd> {
    let fd = ok("socket", unsafe { libc::socket(family, kind | libc::SOCK_CLOEXEC, protocol) } as i64)?;
    Ok(unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
}

/// Sizes and patience of a socket of ours; a listener hands them on to what it
/// takes.
fn set_up(s: &OwnedFd) -> Res<()> {
    sys::set(s, libc::SOL_SOCKET, libc::SO_RCVBUF, &BUFFER)?;
    sys::set(s, libc::SOL_SOCKET, libc::SO_SNDBUF, &BUFFER)
}

/// A socket that may connect from `from`, which is not an address of ours, and
/// that carries our mark.
fn transparent(from: IpAddr) -> Res<OwnedFd> {
    let six = from.is_ipv6();
    let family = if six { libc::AF_INET6 } else { libc::AF_INET };
    let s = socket(family, libc::SOCK_STREAM | libc::SOCK_NONBLOCK, 0)?;
    let (level, name) = if six { (libc::IPPROTO_IPV6, libc::IPV6_TRANSPARENT) } else { (libc::IPPROTO_IP, libc::IP_TRANSPARENT) };
    sys::set(&s, level, name, &1)?;
    sys::set(&s, libc::SOL_SOCKET, libc::SO_MARK, &MARK)?;
    set_up(&s)?;
    sys::bind(&s, SocketAddr::new(from, 0))?;
    Ok(s)
}

fn ip_command(words: &[&str]) -> bool {
    Command::new("/usr/bin/ip").args(words).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

/// The way of what is marked back to us, in the network this process is in:
/// the same whatever apps do, and there as long as the network is.
fn way_back() -> Res<()> {
    let mark = MARK.to_string();
    for family in ["-4", "-6"] {
        let rule = |what| ip_command(&[family, "rule", what, "fwmark", &mark, "lookup", TABLE]);
        rule("del");
        if !ip_command(&[family, "route", "replace", "local", "default", "dev", "lo", "table", TABLE]) || !rule("add") {
            return Err("the way back to us cannot be set".into());
        }
    }
    // A connection that is taken keeps the mark of who made it, and so does a
    // refusal of one.
    for name in ["ipv4/tcp_fwmark_accept", "ipv4/fwmark_reflect", "ipv6/fwmark_reflect"] {
        let path = format!("/proc/sys/net/{name}");
        std::fs::write(&path, "1").map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(())
}

/// Closes every open file but the standard ones and `kept`.
fn close_others(kept: RawFd) {
    let close = |first: RawFd, last: libc::c_uint| unsafe { libc::syscall(libc::SYS_close_range, first as libc::c_uint, last, 0) };
    if kept > 3 {
        close(3, kept as libc::c_uint - 1);
    }
    close(kept + 1, libc::c_uint::MAX);
}

/// The child in the person's network. It is asked for one thing at a time:
/// `s` and an address, a socket that may connect from it; `d`, a socket to ask
/// the kernel on; `a`, the addresses there are in that network.
fn serve_inside(line: &mut UnixStream, ns: &Namespaces) -> Res<()> {
    sys::setns(&ns.user, libc::CLONE_NEWUSER)?;
    sys::setns(&ns.net, libc::CLONE_NEWNET)?;
    close_others(line.as_raw_fd());
    way_back()?;
    loop {
        match sys::hear(line)? {
            [b's'] => {
                let from = Ipv6Addr::from(sys::hear::<16>(line)?).to_canonical();
                match transparent(from) {
                    Ok(s) => sys::send_files(line.as_raw_fd(), b"s", &[s.as_raw_fd()])?,
                    Err(e) => {
                        sys::journal(4, &e);
                        sys::say(line, b"x")?;
                    }
                }
            }
            [b'd'] => {
                let diag = socket(libc::AF_NETLINK, libc::SOCK_RAW, libc::NETLINK_SOCK_DIAG)?;
                sys::send_files(line.as_raw_fd(), b"d", &[diag.as_raw_fd()])?;
            }
            _ => sys::say_addresses(line, &crate::relay::addresses()?.into_iter().map(|a| a.2).collect::<Vec<_>>())?,
        }
    }
}

struct Inside {
    child: Child,
    diag: Diag,
}

impl Inside {
    fn new(uid: u32) -> Res<(Inside, Namespaces, UnixStream)> {
        let (ns, holder) = join::ask(uid, Some(Duration::from_secs(10)))?;
        let mut child = Child::new(|line| serve_inside(line, &ns))?;
        let fd = Inside::new_diag(&mut child)?;
        Ok((Inside { child, diag: Diag { fd, asked: 0 } }, ns, holder))
    }

    fn new_diag(child: &mut Child) -> Res<OwnedFd> {
        sys::say(&mut child.line, b"d")?;
        let [fd] = sys::receive_files(child.line.as_raw_fd())?;
        Ok(fd)
    }

    fn socket(&mut self, from: IpAddr) -> Res<OwnedFd> {
        sys::say(&mut self.child.line, &[&b"s"[..], &sys::octets(from)].concat())?;
        let [s] = sys::receive_files(self.child.line.as_raw_fd())?;
        Ok(s)
    }

    fn addresses(&mut self) -> Res<BTreeSet<IpAddr>> {
        sys::say(&mut self.child.line, b"a")?;
        sys::hear_addresses(&mut self.child.line)
    }

    /// What the kernel said, or nothing: not known is closed.
    fn known<T: Default>(&mut self, said: Res<T>) -> Res<T> {
        match said {
            Ok(said) => Ok(said),
            Err(e) => {
                sys::journal(4, &e);
                self.diag.fd = Inside::new_diag(&mut self.child)?;
                Ok(T::default())
            }
        }
    }

    fn listening(&mut self) -> Res<Vec<Socket>> {
        let said = self.diag.listening();
        self.known(said)
    }
}

/// Ends a connection at once, with a reset, whoever waits on it.
fn abort(s: &TcpStream) {
    let mut no: libc::sockaddr = unsafe { std::mem::zeroed() };
    no.sa_family = libc::AF_UNSPEC as _;
    unsafe { libc::connect(s.as_raw_fd(), &no, std::mem::size_of_val(&no) as _) };
}

/// Keeps a connection from waiting for ever on a device that is gone.
fn keepalive(s: &OwnedFd) -> Res<()> {
    sys::set(s, libc::SOL_SOCKET, libc::SO_KEEPALIVE, &1)?;
    KEEP.iter().try_for_each(|(name, value)| sys::set(s, libc::IPPROTO_TCP, *name, value))
}

/// A listener on one address of a home network: not on a VPN's interface, not
/// reached from this computer, and not in the way of what listens on its
/// loopback address.
fn listen(link: u32, at: IpAddr, port: u16) -> Res<TcpListener> {
    if link == 0 {
        return Err("no interface to listen on".into());
    }
    let family = if at.is_ipv6() { libc::AF_INET6 } else { libc::AF_INET };
    let s = socket(family, libc::SOCK_STREAM | libc::SOCK_NONBLOCK, 0)?;
    if at.is_ipv6() {
        sys::set(&s, libc::IPPROTO_IPV6, libc::IPV6_V6ONLY, &1)?;
    }
    sys::set(&s, libc::SOL_SOCKET, libc::SO_REUSEADDR, &1)?;
    sys::set(&s, libc::SOL_SOCKET, libc::SO_BINDTOIFINDEX, &link)?;
    set_up(&s)?;
    keepalive(&s)?;
    sys::bind(&s, SocketAddr::new(at, port))?;
    ok("listen", unsafe { libc::listen(s.as_raw_fd(), 16) } as i64)?;
    Ok(s.into())
}

/// Who a device is for the limit: an IPv6 one has every address of its /64.
fn device(a: IpAddr) -> IpAddr {
    match a {
        IpAddr::V6(a) => Ipv6Addr::from(u128::from(a) & !u128::from(u64::MAX)).into(),
        a => a,
    }
}

/// Whether another connection from `who` may be taken, beside those that are
/// held or being made.
fn has_place(held: impl Iterator<Item = IpAddr>, who: IpAddr) -> bool {
    let (all, theirs) = held.fold((0, 0), |(all, theirs), from| (all + 1, theirs + usize::from(device(from) == device(who))));
    all < MOST && theirs < PER_DEVICE
}

/// Starts a connection and does not wait for it: an app that is slow to take
/// one holds up nobody else's.
fn start(stream: &TcpStream, to: SocketAddr) -> Res<()> {
    match sys::connect(stream, to) {
        Err(e) if e.raw_os_error() != Some(libc::EINPROGRESS) => Err(format!("{to}: {e}")),
        _ => Ok(()),
    }
}

/// What passes one way: what was read and not yet written, and how far the end
/// has got.
struct Way {
    held: Box<[u8]>,
    at: usize,
    end: usize,
    is_over: bool,
    is_shut: bool,
}

impl Way {
    fn new() -> Way {
        Way { held: vec![0; HELD].into(), at: 0, end: 0, is_over: false, is_shut: false }
    }

    fn wants_more(&self) -> bool {
        self.at == self.end && !self.is_over
    }

    /// Reads and writes what can be without waiting.
    fn flow(&mut self, mut from: &TcpStream, mut to: &TcpStream) -> std::io::Result<()> {
        let or_later = |e: std::io::Error| match e.kind() {
            ErrorKind::WouldBlock | ErrorKind::Interrupted => Ok(()),
            _ => Err(e),
        };
        if self.wants_more() {
            match from.read(&mut self.held) {
                Ok(0) => self.is_over = true,
                Ok(n) => (self.at, self.end) = (0, n),
                Err(e) => or_later(e)?,
            }
        }
        if self.at < self.end {
            match to.write(&self.held[self.at..self.end]) {
                Ok(n) => self.at += n,
                Err(e) => or_later(e)?,
            }
        }
        if self.at == self.end && self.is_over && !self.is_shut {
            to.shutdown(Shutdown::Write)?;
            self.is_shut = true;
        }
        Ok(())
    }

    /// Before a reset: passes on what was already said, as far as that goes
    /// without waiting. No end is told that all was said.
    fn last(&mut self, mut from: &TcpStream, mut to: &TcpStream) {
        for _ in 0..64 {
            if self.at == self.end {
                match from.read(&mut self.held) {
                    Ok(n @ 1..) => (self.at, self.end) = (0, n),
                    _ => return,
                }
            }
            match to.write(&self.held[self.at..self.end]) {
                Ok(n) => self.at += n,
                Err(_) => return,
            }
        }
    }
}

/// One connection from a device, and its other half inside. It is ended with a
/// reset when it is let go before both ways are done.
struct Conn {
    /// Whose it is inside; none while that half is being made.
    app: Option<String>,
    from: IpAddr,
    port: u16,
    /// The home network it came by, and the computer's address there.
    home: Home,
    at: IpAddr,
    /// The device's, then the app's.
    ends: [TcpStream; 2],
    ways: [Way; 2],
    until: Instant,
    /// What the last wait saw, and an end that has nothing left to say.
    seen: [libc::c_short; 2],
    is_hung: [bool; 2],
}

impl Conn {
    fn new(outer: TcpStream, inner: TcpStream, from: IpAddr, port: u16, home: Home, at: IpAddr) -> Conn {
        let ends = [outer, inner];
        Conn { app: None, from, port, home, at, ends, ways: [Way::new(), Way::new()], until: Instant::now() + JOIN, seen: [0; 2], is_hung: [false; 2] }
    }

    /// What to wait for on an end.
    fn wants(&self, end: usize) -> libc::c_short {
        if self.app.is_none() {
            return if end == 1 { libc::POLLOUT } else { 0 };
        }
        let (from, to) = (&self.ways[end], &self.ways[1 - end]);
        (if from.wants_more() { libc::POLLIN } else { 0 }) | if to.at < to.end { libc::POLLOUT } else { 0 }
    }

    /// The same for `poll`: an end that has hung up is left out while nothing
    /// is wanted of it, or every wait would end at once.
    fn watched(&self, end: usize) -> (RawFd, libc::c_short) {
        let wants = self.wants(end);
        let is_out = self.is_hung[end] && wants == 0 || self.app.is_none() && end == 0;
        (if is_out { -1 } else { self.ends[end].as_raw_fd() }, wants)
    }

    /// After a wait: passes what can be passed. False when it is done or broken;
    /// of a broken one, what was said before still goes on.
    fn carry(&mut self) -> bool {
        let mut is_broken = false;
        for end in 0..2 {
            is_broken |= self.seen[end] & (libc::POLLERR | libc::POLLNVAL) != 0;
            self.is_hung[end] |= self.seen[end] & libc::POLLHUP != 0 && self.wants(end) == 0;
        }
        if self.seen != [0; 2] {
            let [outer, inner] = &self.ends;
            let [up, down] = &mut self.ways;
            is_broken = is_broken || up.flow(outer, inner).is_err() || down.flow(inner, outer).is_err();
            if is_broken {
                up.last(outer, inner);
                down.last(inner, outer);
            }
        }
        !is_broken && !self.is_done()
    }

    fn is_done(&self) -> bool {
        self.ways.iter().all(|w| w.is_shut)
    }

    /// Once the connection inside is there or has failed: the app, if the one
    /// that took it has a yes. Not a byte has been passed before this.
    fn judge(&self, inside: &mut Inside, app_at: impl Fn(u64) -> Option<String>) -> Res<Option<String>> {
        let inner = &self.ends[1];
        if let Some(e) = inner.take_error().map_err(|e| e.to_string())? {
            return Err(format!("the app at {} does not take a connection: {e}", self.port));
        }
        let (ours, to) = (inner.local_addr().map_err(|e| e.to_string())?, inner.peer_addr().map_err(|e| e.to_string())?);
        // The app's end of this very connection, and whose it is.
        let theirs = inside.diag.end_of(to, ours);
        Ok(inside.known(theirs)?.and_then(|s| app_at(s.group)))
    }
}

impl Drop for Conn {
    fn drop(&mut self) {
        if !self.is_done() {
            self.ends.iter().for_each(abort);
        }
    }
}

struct Watch(OwnedFd);

impl Watch {
    fn new() -> Res<Watch> {
        let fd = ok("inotify", unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) } as i64)?;
        Ok(Watch(unsafe { OwnedFd::from_raw_fd(fd as RawFd) }))
    }

    fn add(&self, path: &Path, what: u32) -> Res<()> {
        let c = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())?;
        ok(&path.display().to_string(), unsafe { libc::inotify_add_watch(self.0.as_raw_fd(), c.as_ptr(), what) } as i64).map(drop)
    }

    /// Whether anything that was seen may be of the file `name`.
    fn read(&self, name: &str) -> bool {
        let (mut is_of, mut buffer) = (false, [0u8; 4096]);
        loop {
            let got = unsafe { libc::read(self.0.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len()) };
            if got <= 0 {
                return is_of;
            }
            is_of |= may_be_of(&buffer[..got as usize], name);
        }
    }
}

/// Whether one of these events names `name`, or says that some were lost.
fn may_be_of(events: &[u8], name: &str) -> bool {
    let number = |at: usize| u32::from_ne_bytes(events[at..at + 4].try_into().expect("four"));
    let mut at = 0;
    while at + 16 <= events.len() {
        let long = number(at + 12) as usize;
        let said = &events[at + 16..(at + 16 + long).min(events.len())];
        if number(at + 4) & libc::IN_Q_OVERFLOW != 0 || said.split(|&c| c == 0).next() == Some(name.as_bytes()) {
            return true;
        }
        at += 16 + long;
    }
    false
}

/// A listener of ours outside: the home network and the address it is on.
struct Door {
    home: Home,
    at: IpAddr,
    port: u16,
    socket: TcpListener,
    is_knocked: bool,
}

/// Runs while the person has a yes for any app, and ends when there is none.
pub fn reached() -> Res<()> {
    let uid = sys::uid();
    if !sys::is_person(uid) {
        return Ok(());
    }
    let (answers, apps) = (Watch::new()?, Watch::new()?);
    answers.add(Path::new(CHANGED), libc::IN_MOVED_TO | libc::IN_DELETE)?;
    let mine = format!("{uid}.json");
    let mut yes = allowed()?;
    if yes.is_empty() {
        return Ok(());
    }
    let slice = PathBuf::from(format!("/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service/app.slice"));
    apps.add(&slice, libc::IN_CREATE | libc::IN_DELETE)?;
    let app_at = |yes: &BTreeSet<String>| {
        let (running, yes) = (scopes(&slice), yes.clone());
        move |group: u64| running.get(&group).filter(|app| yes.contains(*app)).cloned()
    };
    let (mut inside, ns, holder) = Inside::new(uid)?;
    let mut holder = Some(holder);
    let mut computer = Computer::default();
    let mut doors: Vec<Door> = Vec::new();
    let mut conns: Vec<Conn> = Vec::new();
    // What could not be listened on, said once.
    let mut refused: BTreeSet<(u32, u16)> = BTreeSet::new();
    // When to look at what listens and at the networks again.
    let mut look = Some(Instant::now());
    loop {
        let is_looking = look.is_some_and(|at| at <= Instant::now());
        if is_looking {
            let is_running = scopes(&slice).values().any(|app| yes.contains(app));
            let listeners = if is_running { inside.listening()? } else { Vec::new() };
            computer = if is_running { Computer::now(Path::new("/sys/class/net"))? } else { Computer::default() };
            let wanted = offered(&listeners, app_at(&yes));
            // A door's network is as it is now: what is at home on it changes.
            doors.retain_mut(|d| {
                let now = computer.current(&d.home, d.at).filter(|_| wanted.contains(&(d.port, d.at.is_ipv6())));
                now.map(|h| d.home = h.clone()).is_some()
            });
            for home in &computer.homes {
                for at in home.addresses() {
                    for &(port, _) in wanted.iter().filter(|w| w.1 == at.is_ipv6()) {
                        if doors.iter().any(|d| (d.home.link, d.at, d.port) == (home.link, at, port)) {
                            continue;
                        }
                        match listen(home.link, at, port) {
                            Ok(socket) => doors.push(Door { home: home.clone(), at, port, socket, is_knocked: false }),
                            Err(e) => {
                                if refused.insert((home.link, port)) {
                                    sys::journal(4, &format!("port {port} is not listened on for an app: {e}"));
                                }
                            }
                        }
                    }
                }
            }
            // What is no longer allowed, what came by a network that is gone,
            // and what is being made for a port that is no longer offered.
            conns.retain(|c| {
                let is_wanted = c.app.as_ref().map_or_else(|| wanted.contains(&(c.port, c.from.is_ipv6())), |app| yes.contains(app));
                is_wanted && computer.current(&c.home, c.at).is_some()
            });
            let pause = if is_running { Some(LOOK) } else { holder.is_none().then_some(10 * LOOK) };
            look = pause.map(|p| Instant::now() + p);
        }

        let mut watched: Vec<(RawFd, libc::c_short)> =
            vec![(answers.0.as_raw_fd(), libc::POLLIN), (apps.0.as_raw_fd(), libc::POLLIN)];
        watched.push((holder.as_ref().map_or(-1, |s| s.as_raw_fd()), libc::POLLIN));
        // The child speaks only when asked: else it has ended.
        watched.push((inside.child.line.as_raw_fd(), libc::POLLIN));
        watched.extend(doors.iter().map(|d| (d.socket.as_raw_fd(), libc::POLLIN)));
        watched.extend(conns.iter().flat_map(|c| [c.watched(0), c.watched(1)]));
        let until = conns.iter().filter(|c| c.app.is_none()).map(|c| c.until).chain(look).min();
        let got = sys::poll(&watched, sys::ms_until(until))?;
        doors.iter_mut().zip(&got[4..]).for_each(|(d, got)| d.is_knocked = *got != 0);
        let of_conns = got[4 + doors.len()..].chunks(2);
        conns.iter_mut().zip(of_conns).for_each(|(c, got)| c.seen = [got[0], got[1]]);

        // What the person says, before anything else is done.
        if answers.read(&mine) {
            // Not known is no: all ends.
            yes = allowed()?;
            if yes.is_empty() {
                return Ok(());
            }
            look = Some(Instant::now());
        }
        if got[1] != 0 {
            apps.read("");
            look = Some(Instant::now());
        }
        if got[3] != 0 {
            return Err("the child inside has ended".into());
        }
        // A holder that is gone is asked for when a look is due, not after
        // every wait: each try may take a moment, in which nothing is passed.
        if got[2] != 0 && look.is_none() {
            look = Some(Instant::now() + 10 * LOOK);
        }
        if got[2] != 0 || is_looking {
            join::keep(uid, &ns, &mut holder, got[2] != 0)?;
        }

        let mut i = 0;
        while i < conns.len() {
            let c = &mut conns[i];
            // What the person has just withdrawn passes nothing any more.
            let is_kept = match &c.app {
                Some(app) if yes.contains(app) => c.carry(),
                Some(_) => false,
                None if c.seen[1] != 0 => match c.judge(&mut inside, app_at(&yes)) {
                    Ok(app) => {
                        c.app = app;
                        c.seen = [0; 2];
                        c.app.is_some()
                    }
                    Err(e) => {
                        sys::journal(6, &e);
                        false
                    }
                },
                None if c.until > Instant::now() => true,
                None => {
                    sys::journal(6, &format!("the app at {} takes no connection", c.port));
                    false
                }
            };
            if is_kept {
                i += 1;
            } else {
                conns.remove(i);
            }
        }
        for door in doors.iter().filter(|d| d.is_knocked) {
            let Some((outer, who)) = sys::accepted(door.socket.accept()) else { continue };
            let from = who.ip().to_canonical();
            match join_inside(&mut inside, &conns, &computer, door, app_at(&yes), from) {
                Ok(Some(inner)) if outer.set_nonblocking(true).is_ok() => {
                    conns.push(Conn::new(outer, inner, from, door.port, door.home.clone(), door.at));
                }
                said => {
                    if let Err(e) = said {
                        sys::journal(6, &e);
                    }
                    abort(&outer);
                }
            }
        }
    }
}

/// The other half, inside, for a device that has knocked, if it may have one.
/// Who listens is asked again here: the port may be another's since the look.
fn join_inside(
    inside: &mut Inside,
    conns: &[Conn],
    computer: &Computer,
    door: &Door,
    app_at: impl Fn(u64) -> Option<String>,
    from: IpAddr,
) -> Res<Option<TcpStream>> {
    let is_device = is_device(computer, &door.home, &inside.addresses()?, from);
    if !is_device || !has_place(conns.iter().map(|c| c.from), from) {
        return Ok(None);
    }
    // Made first: as little as possible lies between the question and the
    // connection.
    let inner = TcpStream::from(inside.socket(from)?);
    if !offered(&inside.listening()?, app_at).contains(&(door.port, from.is_ipv6())) {
        return Ok(None);
    }
    let to = SocketAddr::new(if from.is_ipv4() { INSIDE4.into() } else { INSIDE6.into() }, door.port);
    start(&inner, to)?;
    Ok(Some(inner))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixDatagram;

    fn socket(at: &str, group: u64, is_six_only: bool) -> Socket {
        Socket { local: at.parse().unwrap(), remote: "0.0.0.0:0".parse().unwrap(), state: LISTENING, group, is_six_only }
    }

    #[test]
    fn only_a_yes_is_one() {
        let kept = |id: &str, state: &str| format!(r#"{{"id":"{id}","words":[{{"word":"files","state":"yes","may_ask":false}},{{"word":"reached","state":"{state}","may_ask":true}}]}}"#);
        let reply = format!(r#"{{"parameters":{{"apps":[{},{},{}],"revision":3}}}}"#, kept("a.b", "yes"), kept("c.d", "no"), kept("e.f", "unanswered"));
        assert_eq!(allowed_in(&reply).unwrap(), BTreeSet::from(["a.b".to_string()]));
        assert!(allowed_in(r#"{"error":"com.rougeos.Answers.Failed","parameters":{}}"#).is_err());
    }

    #[test]
    fn the_app_of_a_scope() {
        assert_eq!(app_of("app-flatpak-org.a.B-12.scope"), Some("org.a.B".into()));
        assert_eq!(app_of(r"app-flatpak-org.a.Hy\x2dPhen-12.scope"), Some("org.a.Hy-Phen".into()));
        for no in ["app-org.a.B-12.scope", "app-flatpak-org.a.B.scope", "app-flatpak-org.a.B-x.scope", "app-flatpak-org.a.B-.scope", "app-flatpak-org.a.B-1.service"] {
            assert_eq!(app_of(no), None, "{no}");
        }
    }

    /// Group 1 is an app with a yes, group 2 is none.
    fn one(group: u64) -> Option<String> {
        (group == 1).then(|| "a.b".into())
    }

    #[test]
    fn a_port_is_offered_only_when_all_who_hold_it_have_a_yes() {
        let listeners = [
            socket("0.0.0.0:5000", 1, false),
            socket("0.0.0.0:5001", 2, false),
            socket("0.0.0.0:5002", 1, false),
            socket("[::]:5002", 2, false),
            socket("127.0.0.1:5003", 1, false),
            socket("192.0.0.2:5004", 1, false),
            socket("0.0.0.0:80", 1, false),
            socket("[::]:6000", 1, false),
            socket("[::]:6001", 1, true),
        ];
        let four = |port| (port, false);
        let six = |port| (port, true);
        assert_eq!(offered(&listeners, one), BTreeSet::from([four(5000), four(5004), four(6000), six(6000), six(6001)]));
    }

    /// Who has no yes and listens for one family alone takes nothing from an
    /// app that has one for the other.
    #[test]
    fn each_family_is_judged_on_its_own() {
        for other in [socket("[::]:5000", 2, true), socket("[fd5a:7f2c:9b1e::15]:5000", 2, false)] {
            let listeners = [socket("0.0.0.0:5000", 1, false), other];
            assert_eq!(offered(&listeners, one), BTreeSet::from([(5000, false)]));
        }
    }

    #[test]
    fn an_app_gets_a_few_ports_and_all_together_no_more() {
        let many = |group: u64, from: u16| (0..100).map(move |n| socket(&format!("0.0.0.0:{}", from + n), group, false));
        let listeners: Vec<Socket> = many(1, 5000).collect();
        assert_eq!(offered(&listeners, one).len(), PORTS_PER_APP);
        let listeners: Vec<Socket> = (1..10u16).flat_map(|app| many(app.into(), 5000 + 100 * app)).collect();
        assert_eq!(offered(&listeners, |g| Some(g.to_string())).len(), PORTS);
    }

    #[test]
    fn one_device_does_not_get_every_place() {
        let (one, other): (IpAddr, IpAddr) = ("10.0.0.1".parse().unwrap(), "10.0.0.2".parse().unwrap());
        let held = |n| std::iter::repeat_n(one, n);
        assert!(has_place(held(PER_DEVICE - 1), one));
        assert!(!has_place(held(PER_DEVICE), one));
        assert!(has_place(held(PER_DEVICE), other));
        let many = (0..MOST).map(|n| IpAddr::from(Ipv4Addr::from(n as u32)));
        assert!(!has_place(many, other));
        // Every address of one /64 is one device.
        let its = (0..PER_DEVICE).map(|n| format!("fd42::{n:x}:1").parse().unwrap());
        assert!(!has_place(its.clone(), "fd42::ffff".parse().unwrap()));
        assert!(has_place(its, "fd42:0:0:1::1".parse().unwrap()));
    }

    /// What `ask` sends is read from `peer`, and `said` answers it.
    fn asked(said: &[(u16, u16, u32, Vec<u8>)], of: Option<(SocketAddr, SocketAddr)>) -> Res<Option<Vec<Socket>>> {
        let (ours, peer) = UnixDatagram::pair().unwrap();
        for (kind, flags, seq, body) in said {
            let mut m = (16 + body.len() as u32).to_ne_bytes().to_vec();
            m.extend(kind.to_ne_bytes());
            m.extend(flags.to_ne_bytes());
            m.extend(seq.to_ne_bytes());
            m.extend([0; 4]);
            m.extend(body);
            peer.send(&m).unwrap();
        }
        let done = Diag { fd: ours.into(), asked: 0 }.ask(libc::AF_INET, of);
        drop(peer);
        done
    }

    fn message(state: u8) -> Vec<u8> {
        let mut m = vec![0u8; 72];
        (m[0], m[1]) = (libc::AF_INET as u8, state);
        m[4..6].copy_from_slice(&5000u16.to_be_bytes());
        m[8..12].copy_from_slice(&[192, 0, 0, 2]);
        m.extend([12, 0, 21, 0]);
        m.extend(77u64.to_ne_bytes());
        m
    }

    #[test]
    fn what_the_kernel_says_of_a_socket() {
        assert_eq!(socket_of(&message(LISTENING)).map(|s| (s.local.to_string(), s.group)), Some(("192.0.0.2:5000".into(), 77)));
        assert!(socket_of(&message(LISTENING)[..71]).is_none());
    }

    /// Only an answer to the question that was put, whole and of what was
    /// asked for, is taken.
    #[test]
    fn an_answer_that_is_not_to_the_question_is_refused() {
        let done = (3, 2, 1, vec![0; 4]);
        let good = |seq, state| (20, 2, seq, message(state));
        assert_eq!(asked(&[good(1, LISTENING), done.clone()], None).unwrap().unwrap().len(), 1);
        assert!(asked(&[good(7, LISTENING), done.clone()], None).is_err(), "another number");
        assert!(asked(&[good(1, ESTABLISHED), done.clone()], None).is_err(), "another state");
        assert!(asked(&[(21, 2, 1, message(LISTENING)), done.clone()], None).is_err(), "another type");
        assert!(asked(&[(20, 2 | 0x10, 1, message(LISTENING)), done.clone()], None).unwrap().is_none(), "interrupted");
        let why = |e: i32| (2, 0, 1, (-e).to_ne_bytes().to_vec());
        assert!(asked(&[why(libc::EPERM)], None).is_err());
        let failed = (3, 2, 1, (-libc::ENOMEM).to_ne_bytes().to_vec());
        assert!(asked(&[good(1, LISTENING), failed], None).is_err(), "a list that ends in an error");
        let of = Some(("192.0.0.2:5000".parse().unwrap(), "10.0.0.9:4000".parse().unwrap()));
        assert_eq!(asked(&[why(libc::ENOENT)], of).unwrap(), Some(Vec::new()));
    }

    /// The kernel itself is asked: a listener of this test's is in its list,
    /// with the control group that it is in; the accepted end of one connection
    /// is found by its two addresses, over both families, also from a listener
    /// for both; and a connection that is not there is not answered with the
    /// listener.
    #[test]
    fn the_kernel_lists_who_listens_and_who_took_a_connection() {
        let kind = libc::SOCK_RAW | libc::SOCK_CLOEXEC;
        let fd = unsafe { libc::socket(libc::AF_NETLINK, kind, libc::NETLINK_SOCK_DIAG) };
        let mut diag = Diag { fd: unsafe { OwnedFd::from_raw_fd(fd) }, asked: 0 };
        let listener = TcpListener::bind("[::]:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let all = diag.listening().unwrap();
        let mine = all.iter().find(|s| s.local.port() == port).expect("our own listener");
        assert_ne!(mine.group, 0);
        // The number is that of the group's folder, which the apps are found
        // by. A build's sandbox may show no such folder.
        let own = std::fs::read_to_string("/proc/self/cgroup").unwrap();
        if let Ok(folder) = std::fs::metadata(format!("/sys/fs/cgroup{}", own.trim().trim_start_matches("0::"))) {
            assert_eq!(mine.group, folder.ino());
        }
        for host in ["127.0.0.1", "::1"] {
            let ours = TcpStream::connect((host, port)).unwrap();
            let (theirs, _) = listener.accept().unwrap();
            let (mine_at, to) = (ours.local_addr().unwrap(), ours.peer_addr().unwrap());
            let end = diag.end_of(to, mine_at).unwrap().expect(host);
            assert_eq!((end.local, end.remote, end.group), (to, mine_at, mine.group), "{host}");
            let nobody = SocketAddr::new(mine_at.ip(), 1);
            assert_eq!(diag.end_of(to, nobody).unwrap(), None, "{host}");
            drop(theirs);
        }
    }

    #[test]
    fn an_answer_that_was_lost_is_read_again() {
        let event = |mask: u32, name: &[u8]| {
            let mut e = [[1, 0, 0, 0], mask.to_ne_bytes(), [0; 4], (name.len() as u32).to_ne_bytes()].concat();
            e.extend(name);
            e
        };
        assert!(may_be_of(&event(libc::IN_MOVED_TO, b"1000.json\0\0\0"), "1000.json"));
        assert!(!may_be_of(&event(libc::IN_MOVED_TO, b"1001.json\0\0\0"), "1000.json"));
        assert!(may_be_of(&event(libc::IN_Q_OVERFLOW, b""), "1000.json"));
    }

    fn unconnected() -> TcpStream {
        let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC, 0) };
        assert!(fd >= 0);
        unsafe { TcpStream::from_raw_fd(fd) }
    }

    /// An app whose queue is full does not take a connection: starting one is
    /// not waited for, and another app's is there at once.
    #[test]
    fn an_app_that_takes_no_connection_holds_up_no_other() {
        let full = TcpListener::bind("127.0.0.1:0").unwrap();
        unsafe { libc::listen(full.as_raw_fd(), 0) };
        let to = full.local_addr().unwrap();
        let _queued = TcpStream::connect(to).unwrap();
        let other = TcpListener::bind("127.0.0.1:0").unwrap();
        let began = Instant::now();
        let (slow, quick) = (unconnected(), unconnected());
        start(&slow, to).unwrap();
        start(&quick, other.local_addr().unwrap()).unwrap();
        let ready = |s: &TcpStream, ms| sys::poll(&[(s.as_raw_fd(), libc::POLLOUT)], ms).unwrap()[0] != 0;
        assert!(ready(&quick, 500));
        assert!(!ready(&slow, 0));
        assert!(began.elapsed() < Duration::from_millis(500), "{:?}", began.elapsed());
    }

    fn pair() -> (TcpStream, TcpStream) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let a = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        (a, l.accept().unwrap().0)
    }

    fn carried() -> (Conn, TcpStream, TcpStream) {
        let ((device_end, outer), (inner, app_end)) = (pair(), pair());
        outer.set_nonblocking(true).unwrap();
        inner.set_nonblocking(true).unwrap();
        let home = Home::default();
        let mut c = Conn::new(outer, inner, "10.0.0.9".parse().unwrap(), 5000, home, "10.0.0.1".parse().unwrap());
        c.app = Some("a.b".into());
        (c, device_end, app_end)
    }

    /// Passes until the connection is over, as the loop does.
    fn run(mut c: Conn) {
        loop {
            let got = sys::poll(&[c.watched(0), c.watched(1)], 5000).unwrap();
            assert_ne!(got, [0, 0], "nothing moves");
            c.seen = [got[0], got[1]];
            if !c.carry() {
                return;
            }
        }
    }

    /// Much goes both ways at once through one thread, and each end is told
    /// when the other has said all.
    #[test]
    fn a_connection_passes_both_ways_and_each_end_of_it() {
        let (c, device, app) = carried();
        let much: Vec<u8> = (0..8u32 << 20).map(|n| (n % 251) as u8).collect();
        let talk = |mut s: TcpStream, said: Vec<u8>| {
            std::thread::spawn(move || {
                let mut back = s.try_clone().unwrap();
                let hearing = std::thread::spawn(move || {
                    let mut all = Vec::new();
                    back.read_to_end(&mut all).map(|_| all)
                });
                s.write_all(&said).unwrap();
                s.shutdown(Shutdown::Write).unwrap();
                hearing.join().unwrap().unwrap()
            })
        };
        let (a, b) = (talk(device, much.clone()), talk(app, much[..1 << 20].to_vec()));
        run(c);
        assert!(a.join().unwrap() == much[..1 << 20], "what the app said");
        assert!(b.join().unwrap() == much, "what the device said");
    }

    /// One end that has said all is heard so by the other at once, while the
    /// other way goes on.
    #[test]
    fn the_end_of_one_way_is_passed_on_while_the_other_is_open() {
        let (mut c, mut device, app) = carried();
        app.shutdown(Shutdown::Write).unwrap();
        c.seen = [0, libc::POLLIN];
        sys::poll(&[c.watched(1)], 5000).unwrap();
        assert!(c.carry());
        device.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        assert_eq!(device.read(&mut [0; 1]).unwrap(), 0);
    }

    /// An app that answers and closes with some of the request unread resets the
    /// connection: its answer still reaches the device, before the reset.
    #[test]
    fn what_an_app_said_before_it_reset_reaches_the_device() {
        let (mut c, mut device, mut app) = carried();
        device.write_all(b"request").unwrap();
        c.seen = [libc::POLLIN, 0];
        sys::poll(&[c.watched(0)], 5000).unwrap();
        assert!(c.carry());
        assert_ne!(sys::poll(&[(app.as_raw_fd(), libc::POLLIN)], 5000).unwrap(), [0]);
        app.write_all(b"too much").unwrap();
        drop(app); // with the request unread: a reset
        std::thread::sleep(Duration::from_millis(100));
        let got = sys::poll(&[c.watched(1)], 5000).unwrap();
        assert_ne!(got[0] & libc::POLLERR, 0);
        c.seen = [0, got[0]];
        assert!(!c.carry());
        drop(c);
        let mut said = [0; 8];
        device.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        device.read_exact(&mut said).unwrap();
        assert_eq!(&said, b"too much");
        assert_eq!(device.read(&mut said).unwrap_err().kind(), ErrorKind::ConnectionReset);
    }

    /// A connection that is let go before it is done ends with a reset.
    #[test]
    fn a_connection_that_is_let_go_is_reset() {
        let (c, mut device, mut app) = carried();
        drop(c);
        for end in [&mut device, &mut app] {
            assert_eq!(end.read(&mut [0; 1]).unwrap_err().kind(), ErrorKind::ConnectionReset);
        }
    }
}
