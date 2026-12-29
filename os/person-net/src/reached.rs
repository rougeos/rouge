//! What lets another device at home reach a server inside an app that the
//! person has said yes for (task T2334, D454; README, Reached from home).
//!
//! A unit of the person's. On the computer's side it listens on a cable or
//! Wi-Fi only, for the TCP ports that such an app listens on. Inside, it
//! connects from the other device's own address, so that the app sees who it
//! is, never an address of its own. A child in the person's network has the
//! rights that this takes; this process has none.
//!
//! Which app holds a socket is the kernel's word: the control group of the
//! socket, which of an app's is its scope. It is judged on the connection that
//! was made, before a byte of it is passed.

use crate::relay::{Computer, Home};
use crate::sys::{self, ok, Child, Namespaces, Res};
use crate::join;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The word of rouge-answers (os/services/answers/words).
const WORD: &str = "reached";
const ANSWERS: &str = "/run/rouge-answers/answers";
const CHANGED: &str = "/run/rouge/answers";
/// The routing table of the answers that come back to us.
const TABLE: &str = "4545";
/// Connections at once, for all apps of the person, and of one device's address
/// among them.
const MOST: usize = 128;
const PER_DEVICE: usize = 32;
/// How long the connection inside may take to be made.
const JOIN: Duration = Duration::from_secs(3);
/// How often what listens is looked at while an allowed app runs.
const LOOK: i32 = 1000;
/// pasta's side of the network and the computer's own (join.rs): never taken
/// for another device's.
const NOT_A_DEVICE: [&str; 4] = ["192.0.0.1", "192.0.0.2", "fe80::2", "fd5a:7f2c:9b1e::15"];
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
    n.bytes().all(|c| c.is_ascii_digit()).then(|| id.replace("\\x2d", "-"))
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
    group: u64,
    /// An IPv6 one that does not take IPv4.
    is_six_only: bool,
}

const LISTEN: u32 = 1 << 10;
/// Established, and on the way there.
const JOINED: u32 = 1 << 1 | 1 << 3;

/// The sockets of one `inet_diag_msg` (linux/inet_diag.h).
fn socket_of(m: &[u8]) -> Option<Socket> {
    let six = i32::from(*m.first()?) == libc::AF_INET6;
    let port = |at: usize| Some(u16::from_be_bytes(m.get(at..at + 2)?.try_into().ok()?));
    let ip = |at: usize| -> Option<IpAddr> {
        let b: [u8; 16] = m.get(at..at + 16)?.try_into().ok()?;
        Some(if six { Ipv6Addr::from(b).to_canonical() } else { Ipv4Addr::new(b[0], b[1], b[2], b[3]).into() })
    };
    let mut socket = Socket { local: SocketAddr::new(ip(8)?, port(4)?), remote: SocketAddr::new(ip(24)?, port(6)?), group: 0, is_six_only: false };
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

/// Every TCP socket in those states, over IPv4 and IPv6. `diag` is a netlink
/// socket made inside the person's network, and speaks of that one.
fn sockets(diag: &OwnedFd, states: u32) -> Res<Vec<Socket>> {
    let mut all = Vec::new();
    for family in [libc::AF_INET, libc::AF_INET6] {
        // nlmsghdr, then inet_diag_req_v2.
        let mut ask = [0u8; 72];
        ask[0..4].copy_from_slice(&72u32.to_ne_bytes());
        ask[4..6].copy_from_slice(&20u16.to_ne_bytes()); // SOCK_DIAG_BY_FAMILY
        ask[6..8].copy_from_slice(&0x301u16.to_ne_bytes()); // a request for all
        ask[16] = family as u8;
        ask[17] = libc::IPPROTO_TCP as u8;
        ask[20..24].copy_from_slice(&states.to_ne_bytes());
        ok("sock_diag", unsafe { libc::send(diag.as_raw_fd(), ask.as_ptr().cast(), ask.len(), 0) } as i64)?;
        let mut answer = vec![0u8; 32 << 10];
        'all: loop {
            let got = ok("sock_diag", unsafe { libc::recv(diag.as_raw_fd(), answer.as_mut_ptr().cast(), answer.len(), 0) } as i64)? as usize;
            let mut at = 0;
            while let Some(head) = answer[..got].get(at..at + 16) {
                let long = u32::from_ne_bytes(head[0..4].try_into().expect("four")) as usize;
                match u16::from_ne_bytes([head[4], head[5]]) {
                    3 => break 'all,
                    2 => {
                        let why = answer[..got].get(at + 16..at + 20).map_or(0, |b| i32::from_ne_bytes(b.try_into().expect("four")));
                        return Err(format!("sock_diag refuses: {}", std::io::Error::from_raw_os_error(-why)));
                    }
                    _ => all.extend(answer[..got].get(at + 16..at + long).and_then(socket_of)),
                }
                at += (long.max(16) + 3) & !3;
            }
        }
    }
    Ok(all)
}

/// The ports to listen on outside: those where every listener that is not on
/// the loopback alone is an app's with a yes.
fn ports(listeners: &[Socket], is_allowed: impl Fn(u64) -> bool) -> BTreeSet<u16> {
    let mut ports = BTreeMap::new();
    for s in listeners.iter().filter(|s| !s.local.ip().is_loopback()) {
        *ports.entry(s.local.port()).or_insert(true) &= is_allowed(s.group);
    }
    ports.into_iter().filter(|&(port, all)| all && port >= 1024).map(|(port, _)| port).collect()
}

/// Whether there is a way to `port` for a device of this family.
fn hears(listeners: &[Socket], port: u16, six: bool) -> bool {
    listeners.iter().any(|s| {
        let a = s.local.ip();
        let is_for = match a {
            IpAddr::V4(a) => !six && (a.is_unspecified() || a == INSIDE4),
            IpAddr::V6(a) => (a.is_unspecified() && (six || !s.is_six_only)) || (six && a == INSIDE6),
        };
        s.local.port() == port && is_for
    })
}

/// Whether `who` may be a device at home on `home`.
fn is_device(computer: &Computer, home: &Home, who: IpAddr) -> bool {
    let link_local = matches!(who, IpAddr::V6(a) if a.is_unicast_link_local());
    !link_local && !who.is_loopback() && !NOT_A_DEVICE.iter().any(|a| a.parse() == Ok(who)) && computer.takes(home, who)
}

/// The child in the person's network. It is asked for one thing at a time:
/// `s` and an address, a socket that may connect from it; `+`, `-` and a port,
/// the rule that brings the answers from that port back to us.
struct Inside {
    child: Child,
    diag: OwnedFd,
}

fn ip_command(words: &[&str]) -> bool {
    Command::new("ip").args(words).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

fn rule(add: bool, port: u16) -> bool {
    let port = port.to_string();
    let what = if add { "add" } else { "del" };
    ["-4", "-6"].iter().all(|family| ip_command(&[family, "rule", what, "ipproto", "tcp", "sport", &port, "lookup", TABLE]))
}

/// A socket that may connect from `from`, which is not an address of ours.
fn transparent(from: IpAddr) -> Res<OwnedFd> {
    let six = from.is_ipv6();
    let family = if six { libc::AF_INET6 } else { libc::AF_INET };
    let fd = ok("socket", unsafe { libc::socket(family, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) } as i64)?;
    let s = unsafe { OwnedFd::from_raw_fd(fd as RawFd) };
    let (level, name) = if six { (libc::IPPROTO_IPV6, libc::IPV6_TRANSPARENT) } else { (libc::IPPROTO_IP, libc::IP_TRANSPARENT) };
    sys::set(&s, level, name, &1)?;
    sys::bind(&s, SocketAddr::new(from, 0))?;
    Ok(s)
}

fn diag_socket() -> Res<OwnedFd> {
    let kind = libc::SOCK_RAW | libc::SOCK_CLOEXEC;
    let fd = ok("netlink", unsafe { libc::socket(libc::AF_NETLINK, kind, libc::NETLINK_SOCK_DIAG) } as i64)?;
    Ok(unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
}

fn serve_inside(line: &mut UnixStream, ns: &Namespaces) -> Res<()> {
    sys::setns(&ns.user, libc::CLONE_NEWUSER)?;
    sys::setns(&ns.net, libc::CLONE_NEWNET)?;
    // What an earlier run has left.
    for family in ["-4", "-6"] {
        for _ in 0..1000 {
            if !ip_command(&[family, "rule", "del", "lookup", TABLE]) {
                break;
            }
        }
        if !ip_command(&[family, "route", "replace", "local", "default", "dev", "lo", "table", TABLE]) {
            return Err("the way back to us cannot be set".into());
        }
    }
    let diag = diag_socket()?;
    sys::send_files(line.as_raw_fd(), b"d", &[diag.as_raw_fd()])?;
    loop {
        let [what] = sys::hear(line)?;
        if what == b's' {
            let from = Ipv6Addr::from(sys::hear::<16>(line)?).to_canonical();
            match transparent(from) {
                Ok(s) => sys::send_files(line.as_raw_fd(), b"s", &[s.as_raw_fd()])?,
                Err(e) => {
                    sys::journal(4, &e);
                    sys::say(line, b"x")?;
                }
            }
        } else {
            let port = u16::from_be_bytes(sys::hear(line)?);
            let done = rule(what == b'+', port);
            sys::say(line, &[u8::from(done)])?;
        }
    }
}

impl Inside {
    fn new(uid: u32) -> Res<(Inside, Namespaces, UnixStream)> {
        let (ns, holder) = join::ask(uid, Some(Duration::from_secs(10)))?;
        let child = Child::new(|line| serve_inside(line, &ns))?;
        let [diag] = sys::receive_files(child.line.as_raw_fd())?;
        Ok((Inside { child, diag }, ns, holder))
    }

    fn socket(&mut self, from: IpAddr) -> Res<OwnedFd> {
        let whole = match from {
            IpAddr::V4(a) => a.to_ipv6_mapped().octets(),
            IpAddr::V6(a) => a.octets(),
        };
        sys::say(&mut self.child.line, &[&b"s"[..], &whole].concat())?;
        let [s] = sys::receive_files(self.child.line.as_raw_fd())?;
        Ok(s)
    }

    fn rule(&mut self, add: bool, port: u16) -> Res<bool> {
        let port = port.to_be_bytes();
        sys::say(&mut self.child.line, &[if add { b'+' } else { b'-' }, port[0], port[1]])?;
        let [done] = sys::hear(&mut self.child.line)?;
        Ok(done == 1)
    }
}

/// Ends a connection at once, with a reset, whoever waits on it.
fn abort(s: &TcpStream) {
    let mut no: libc::sockaddr = unsafe { std::mem::zeroed() };
    no.sa_family = libc::AF_UNSPEC as _;
    unsafe { libc::connect(s.as_raw_fd(), &no, std::mem::size_of_val(&no) as _) };
}

/// One connection, both its halves, and the two threads that pass it on.
struct Pair {
    app: String,
    from: IpAddr,
    port: u16,
    ends: Arc<(TcpStream, TcpStream)>,
    ways: [std::thread::JoinHandle<()>; 2],
}

fn pass(app: String, joined: Joining) -> Pair {
    let Joining { outer, inner, from, port, .. } = joined;
    let ends = Arc::new((outer, inner));
    let way = |back: bool| {
        let ends = ends.clone();
        std::thread::spawn(move || {
            let (mut from, mut to) = if back { (&ends.1, &ends.0) } else { (&ends.0, &ends.1) };
            if std::io::copy(&mut from, &mut to).is_err() {
                abort(from);
                abort(to);
            } else {
                let _ = to.shutdown(Shutdown::Write);
            }
        })
    };
    Pair { app, from, port, ways: [way(false), way(true)], ends }
}

/// Keeps a connection from waiting for ever on a device that is gone.
fn keepalive(s: &TcpStream) -> Res<()> {
    let one: libc::c_int = 1;
    let size = std::mem::size_of_val(&one) as _;
    let r = unsafe { libc::setsockopt(s.as_raw_fd(), libc::SOL_SOCKET, libc::SO_KEEPALIVE, (&one as *const libc::c_int).cast(), size) };
    ok("SO_KEEPALIVE", r as i64).map(drop)
}

/// A listener on one home network alone: not on a VPN's interface, and not
/// reached from this computer.
fn listen(link: u32, six: bool, port: u16) -> Res<TcpListener> {
    if link == 0 {
        return Err("no interface to listen on".into());
    }
    let family = if six { libc::AF_INET6 } else { libc::AF_INET };
    let kind = libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC;
    let fd = ok("socket", unsafe { libc::socket(family, kind, 0) } as i64)?;
    let s = unsafe { OwnedFd::from_raw_fd(fd as RawFd) };
    if six {
        sys::set(&s, libc::IPPROTO_IPV6, libc::IPV6_V6ONLY, &1)?;
    }
    sys::set(&s, libc::SOL_SOCKET, libc::SO_REUSEADDR, &1)?;
    sys::set(&s, libc::SOL_SOCKET, libc::SO_BINDTOIFINDEX, &link)?;
    sys::bind(&s, SocketAddr::new(if six { Ipv6Addr::UNSPECIFIED.into() } else { Ipv4Addr::UNSPECIFIED.into() }, port))?;
    ok("listen", unsafe { libc::listen(s.as_raw_fd(), 16) } as i64)?;
    Ok(s.into())
}

/// Whether another connection from `who` may be taken, beside those that are
/// held or being made.
fn has_place(held: impl Iterator<Item = IpAddr>, who: IpAddr) -> bool {
    let (all, theirs) = held.fold((0, 0), |(all, theirs), from| (all + 1, theirs + usize::from(from == who)));
    all < MOST && theirs < PER_DEVICE
}

/// Starts a connection and does not wait for it: an app that is slow to take
/// one holds up nobody else's.
fn start(stream: &TcpStream, to: SocketAddr) -> Res<()> {
    stream.set_nonblocking(true).map_err(|e| e.to_string())?;
    match sys::connect(stream, to) {
        Err(e) if e.raw_os_error() != Some(libc::EINPROGRESS) => Err(format!("{to}: {e}")),
        _ => Ok(()),
    }
}

/// A connection from a device whose other half, inside, is being made.
struct Joining {
    outer: TcpStream,
    inner: TcpStream,
    from: IpAddr,
    port: u16,
    until: Instant,
}

fn join_inside(inside: &mut Inside, outer: TcpStream, from: IpAddr, port: u16) -> Res<Joining> {
    let to = SocketAddr::new(if from.is_ipv4() { INSIDE4.into() } else { INSIDE6.into() }, port);
    let inner = TcpStream::from(inside.socket(from)?);
    start(&inner, to)?;
    Ok(Joining { outer, inner, from, port, until: Instant::now() + JOIN })
}

/// Once the connection inside is there or has failed: the app, if the one that
/// took it has a yes. Not a byte has been passed before this.
fn judge(diag: &OwnedFd, joining: &Joining, is_allowed: impl Fn(u64) -> Option<String>) -> Res<Option<String>> {
    let inner = &joining.inner;
    if let Some(e) = inner.take_error().map_err(|e| e.to_string())? {
        return Err(format!("the app at {} does not take a connection: {e}", joining.port));
    }
    let (ours, to) = (inner.local_addr().map_err(|e| e.to_string())?, inner.peer_addr().map_err(|e| e.to_string())?);
    inner.set_nonblocking(false).map_err(|e| e.to_string())?;
    // The app's end of this very connection, and whose it is.
    let theirs = sockets(diag, JOINED)?.into_iter().find(|s| s.local == to && s.remote == ours);
    Ok(theirs.and_then(|s| is_allowed(s.group)))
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

    /// Whether anything that was seen is of the file `name`.
    fn read(&self, name: &str) -> bool {
        let (mut is_of, mut buffer) = (false, [0u8; 4096]);
        loop {
            let got = unsafe { libc::read(self.0.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len()) };
            if got <= 0 {
                return is_of;
            }
            let mut at = 0;
            while at + 16 <= got as usize {
                let long = u32::from_ne_bytes(buffer[at + 12..at + 16].try_into().expect("four")) as usize;
                let said = &buffer[at + 16..(at + 16 + long).min(got as usize)];
                is_of |= said.split(|&c| c == 0).next() == Some(name.as_bytes());
                at += 16 + long;
            }
        }
    }
}

/// Runs while the person has a yes for any app, and ends when there is none.
pub fn reached() -> Res<()> {
    let uid = sys::uid();
    if !sys::is_person(uid) {
        return Ok(());
    }
    let (answers, apps) = (Watch::new()?, Watch::new()?);
    answers.add(Path::new(CHANGED), libc::IN_MOVED_TO | libc::IN_DELETE)?;
    let slice = PathBuf::from(format!("/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service/app.slice"));
    apps.add(&slice, libc::IN_CREATE | libc::IN_DELETE)?;
    let mine = format!("{uid}.json");
    let mut yes = allowed()?;
    if yes.is_empty() {
        return Ok(());
    }
    let (mut inside, ns, holder) = Inside::new(uid)?;
    let mut holder = Some(holder);
    let mut listeners: Vec<(Home, u16, TcpListener)> = Vec::new();
    let mut open: BTreeSet<u16> = BTreeSet::new();
    let mut pairs: Vec<Pair> = Vec::new();
    let mut joining: Vec<Joining> = Vec::new();
    // What could not be listened on, said once.
    let mut refused: BTreeSet<(u32, u16)> = BTreeSet::new();
    loop {
        let running = scopes(&slice);
        let app_at = |group: u64| running.get(&group).filter(|app| yes.contains(*app)).cloned();
        let is_running = running.values().any(|app| yes.contains(app));
        let inner = if is_running { sockets(&inside.diag, LISTEN)? } else { Vec::new() };
        let computer = if is_running { Computer::now(Path::new("/sys/class/net"))? } else { Computer::default() };
        let mut wanted = ports(&inner, |g| app_at(g).is_some());
        // The rules first: a connection that is taken has its way back.
        for &port in wanted.difference(&open).copied().collect::<Vec<_>>().iter() {
            if !inside.rule(true, port)? {
                sys::journal(3, &format!("no way back for port {port}"));
                wanted.remove(&port);
            }
        }
        listeners.retain(|(home, port, _)| wanted.contains(port) && computer.homes.contains(home));
        for home in &computer.homes {
            for &port in &wanted {
                for six in [false, true] {
                    let is_there = listeners.iter().any(|(h, p, l)| (h.link, *p) == (home.link, port) && l.local_addr().is_ok_and(|a| a.is_ipv6() == six));
                    if is_there || !hears(&inner, port, six) || !home.has(six) {
                        continue;
                    }
                    match listen(home.link, six, port) {
                        Ok(l) => listeners.push((home.clone(), port, l)),
                        Err(e) => {
                            if refused.insert((home.link, port)) {
                                sys::journal(4, &format!("port {port} is not listened on for an app: {e}"));
                            }
                        }
                    }
                }
            }
        }
        // What is over, and what is no longer wanted.
        pairs.retain(|p| {
            let is_wanted = yes.contains(&p.app);
            if !is_wanted {
                abort(&p.ends.0);
                abort(&p.ends.1);
            }
            is_wanted && !p.ways.iter().all(|w| w.is_finished())
        });
        let still: BTreeSet<u16> = wanted.iter().copied().chain(pairs.iter().map(|p| p.port)).chain(joining.iter().map(|j| j.port)).collect();
        for &port in open.difference(&still) {
            inside.rule(false, port)?;
        }
        open = still;
        if yes.is_empty() {
            return Ok(());
        }

        let mut watched: Vec<(RawFd, libc::c_short)> =
            vec![(answers.0.as_raw_fd(), libc::POLLIN), (apps.0.as_raw_fd(), libc::POLLIN)];
        watched.push((holder.as_ref().map_or(-1, |s| s.as_raw_fd()), libc::POLLIN));
        let first = watched.len();
        watched.extend(listeners.iter().map(|(.., l)| (l.as_raw_fd(), libc::POLLIN)));
        let made = watched.len();
        watched.extend(joining.iter().map(|j| (j.inner.as_raw_fd(), libc::POLLOUT)));
        let look = if is_running || !pairs.is_empty() { LOOK } else if holder.is_none() { 10 * LOOK } else { -1 };
        let next = sys::ms_until(joining.iter().map(|j| j.until).min());
        let got = sys::poll(&watched, if next < 0 || (0..next).contains(&look) { look } else { next })?;
        // From the last, so that each keeps its place in what was waited for.
        for i in (0..joining.len()).rev() {
            let is_there = got[made + i] != 0;
            if !is_there && joining[i].until > Instant::now() {
                continue;
            }
            let joined = joining.remove(i);
            let done = if is_there { judge(&inside.diag, &joined, app_at) } else { Err(format!("the app at {} takes no connection", joined.port)) };
            match done {
                Ok(Some(app)) => pairs.push(pass(app, joined)),
                done => {
                    if let Err(e) = done {
                        sys::journal(6, &e);
                    }
                    abort(&joined.inner);
                    abort(&joined.outer);
                }
            }
        }
        for (i, (home, port, listener)) in listeners.iter().enumerate() {
            if got[first + i] == 0 {
                continue;
            }
            let Some((outer, who)) = sys::accepted(listener.accept()) else { continue };
            let from = who.ip().to_canonical();
            let held = pairs.iter().map(|p| p.from).chain(joining.iter().map(|j| j.from));
            if !has_place(held, from) || !is_device(&computer, home, from) || keepalive(&outer).is_err() {
                abort(&outer);
                continue;
            }
            // A failure drops the device's connection, which closes it.
            match join_inside(&mut inside, outer, from, *port) {
                Ok(j) => joining.push(j),
                Err(e) => sys::journal(6, &e),
            }
        }
        if got[1] != 0 {
            apps.read("");
        }
        if got[0] != 0 && answers.read(&mine) {
            // Not known is no: all ends.
            yes = match allowed() {
                Ok(yes) => yes,
                Err(e) => {
                    for p in &pairs {
                        abort(&p.ends.0);
                        abort(&p.ends.1);
                    }
                    return Err(e);
                }
            };
        }
        join::keep(uid, &ns, &mut holder, got[2] != 0)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn socket(at: &str, group: u64, is_six_only: bool) -> Socket {
        Socket { local: at.parse().unwrap(), remote: "0.0.0.0:0".parse().unwrap(), group, is_six_only }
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
        for no in ["app-org.a.B-12.scope", "app-flatpak-org.a.B.scope", "app-flatpak-org.a.B-x.scope", "app-flatpak-org.a.B-1.service"] {
            assert_eq!(app_of(no), None, "{no}");
        }
    }

    #[test]
    fn a_port_is_offered_only_when_all_who_hold_it_have_a_yes() {
        let listeners = [
            socket("0.0.0.0:5000", 1, false),
            socket("0.0.0.0:5001", 2, false),
            socket("0.0.0.0:5002", 1, false),
            socket("[::]:5002", 2, true),
            socket("127.0.0.1:5003", 1, false),
            socket("192.0.0.2:5004", 1, false),
            socket("0.0.0.0:80", 1, false),
        ];
        assert_eq!(ports(&listeners, |g| g == 1), BTreeSet::from([5000, 5004]));
        assert!(hears(&listeners, 5000, false) && !hears(&listeners, 5000, true));
        assert!(hears(&[socket("[::]:6000", 1, false)], 6000, false));
        assert!(!hears(&[socket("[::]:6000", 1, true)], 6000, false));
        assert!(!hears(&listeners, 5003, false));
    }

    /// The kernel itself is asked: a listener of this test's is in its answer,
    /// with the control group that it is in.
    #[test]
    fn the_kernel_lists_who_listens() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = listener.local_addr().unwrap();
        let all = sockets(&diag_socket().unwrap(), LISTEN).unwrap();
        let mine = all.iter().find(|s| s.local == at).expect("our own listener");
        assert_ne!(mine.group, 0);
        // The number is that of the group's folder, which the apps are found
        // by. A build's sandbox may show no such folder.
        let own = std::fs::read_to_string("/proc/self/cgroup").unwrap();
        if let Ok(folder) = std::fs::metadata(format!("/sys/fs/cgroup{}", own.trim().trim_start_matches("0::"))) {
            assert_eq!(mine.group, folder.ino());
        }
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
    }

    fn unconnected() -> TcpStream {
        let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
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

    #[test]
    fn what_the_kernel_says_of_a_socket() {
        let mut m = vec![0u8; 72];
        m[0] = libc::AF_INET as u8;
        m[4..6].copy_from_slice(&5000u16.to_be_bytes());
        m[8..12].copy_from_slice(&[192, 0, 0, 2]);
        m.extend([12, 0, 21, 0]);
        m.extend(77u64.to_ne_bytes());
        assert_eq!(socket_of(&m).map(|s| (s.local.to_string(), s.group)), Some(("192.0.0.2:5000".into(), 77)));
    }
}
