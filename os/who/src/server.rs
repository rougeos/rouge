//! The service: Varlink on /run/rouge/who.socket (socket-activated), the
//! caller check of spec 32 section 1.2, and the two calls.
//!
//! Varlink: one JSON object per message, each followed by a NUL byte.
//! Descriptors (a pidfd, or a file the caller opened itself) come with the
//! message as SCM_RIGHTS, and a parameter names one by its index, as
//! systemd's Varlink does.

use crate::identify::{self, Caller};
use crate::names::Names;
use crate::rule;
use crate::subject::Protocol;
use crate::sys;
use crate::walk::{self, Target};
use serde_json::{json, Value};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const SOCKET: &str = "/run/rouge/who.socket";
pub const INTERFACE: &str = "io.rouge.Who";
/// The image's own system apps (D85's exemption, D173): one app id per line,
/// `#` for a comment. Installed empty by the image until there are any.
pub const SYSTEM_APPS: &str = "/usr/lib/rouge/system-apps";

/// Bounds (spec 32 section 1.2, "As built"). A caller is checked as it
/// connects, in the accepting loop (a few reads of /proc, well under a
/// millisecond), before it counts against anyone: a refused caller is sent
/// one NotAllowed and closed at once, and holds no place.
const PER_UID_MAX: usize = 8;
const ROOT_MAX: usize = 16;
const TOTAL_MAX: usize = 32;
/// Walks of /proc at the same time, whoever asks: the rest wait their turn
/// (within their deadline).
const WALKS_MAX: usize = 4;
const REQUEST_MAX: usize = 64 << 10;
const FDS_MAX: usize = 4;
/// The longest a connection may wait between two calls, and live.
const IDLE_TIME: Duration = Duration::from_secs(30);
const LIFE_TIME: Duration = Duration::from_secs(300);
const WRITE_TIME: Duration = Duration::from_secs(10);
/// The longest one call may take: past it, the answer is Failed.
pub const CALL_TIME: Duration = Duration::from_secs(10);
/// The service ends after this long with no connection; the socket starts
/// it again.
const IDLE: Duration = Duration::from_secs(60);

const DESCRIPTION: &str = "interface io.rouge.Who

type Subject (kind: string, id: ?string, name: string, icon: ?string, detail: string)
type Holder (subject: Subject, how: string, pids: []int)
type Target (path: ?string, pathFd: ?int, lock: ?string, lockFd: ?int, device: ?string, deviceFd: ?int, block: ?bool, port: ?int, protocol: ?string, address: ?string, inhibitor: ?string)

method Identify(pid: ?int, pidfd: ?int) -> (subject: Subject)
method Holders(target: Target) -> (holders: []Holder)

error NotAllowed (reason: string)
error BadTarget (reason: string)
error Failed (reason: string)
";

fn err(name: &str, reason: &str) -> Value {
    json!({"error": format!("{INTERFACE}.{name}"), "parameters": {"reason": reason}})
}

/// The caller of a connection, checked once when it connects. Fails
/// closed: the peer is the process the kernel recorded at connect
/// (SO_PEERPIDFD), never one found again by its PID; its place comes from
/// its cgroup, and only a caller this lets through has its root compared
/// with the host's (nothing at a refused caller's root is looked at).
pub fn caller_of(sock: RawFd) -> Result<Caller, String> {
    let cred = sys::peer_cred(sock).ok_or("no peer credentials")?;
    let pidfd = sys::peer_pidfd(sock).map_err(|e| format!("the caller's process: {e}"))?;
    let pid = sys::pidfd_pid(pidfd.as_raw_fd()).filter(|p| *p > 0).ok_or("the caller has ended, or is in another PID namespace")?;
    let text = sys::read_small(&format!("/proc/{pid}/cgroup"), 64 << 10).map_err(|e| format!("the caller's control group: {e}"))?;
    let text = String::from_utf8_lossy(&text);
    let place = rule::cgroup_of(&text).map(rule::place).unwrap_or(rule::Place::Unknown);
    let apps: Vec<String> = sys::read_small(SYSTEM_APPS, 64 << 10)
        .map(|t| String::from_utf8_lossy(&t).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect())
        .unwrap_or_default();
    let c = identify::check_caller(&place, cred.uid, &apps)?;
    if c != Caller::System && !identify::root_is_host(pid) {
        return Err("a program with a root of its own (a sandbox) may not ask (spec 32 section 1.2)".into());
    }
    if !sys::pidfd_alive(pidfd.as_raw_fd()) {
        return Err("the caller ended while it was being checked".into());
    }
    Ok(c)
}

/// A parameter, with JSON null taken as absent.
fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v.get(k).filter(|x| !x.is_null())
}

fn take(fds: &mut [Option<OwnedFd>], v: &Value) -> Result<OwnedFd, Value> {
    let i = v.as_u64().ok_or_else(|| err("BadTarget", "a descriptor is named by its index"))? as usize;
    fds.get_mut(i).and_then(Option::take).ok_or_else(|| err("BadTarget", "no descriptor at that index came with the call"))
}

/// A path named by a system service: resolved beneath the host's root, with
/// no symbolic or magic link followed, and opened O_PATH (nothing is opened
/// for reading, and a device node is not opened at all).
fn open_host_path(p: &str) -> Result<OwnedFd, Value> {
    if !p.starts_with('/') {
        return Err(err("BadTarget", "a path must be absolute"));
    }
    let root = sys::host_root().map_err(|e| err("Failed", &format!("the host's root: {e}")))?;
    let rel = p.trim_start_matches('/');
    let rel = if rel.is_empty() { "." } else { rel };
    let why = "(a path is resolved with no symbolic link; pass the real path, or open it yourself and pass the descriptor)";
    let fd = sys::openat2(root.as_raw_fd(), rel, libc::O_PATH | libc::O_NOFOLLOW, sys::RESOLVE_BENEATH | sys::RESOLVE_NO_SYMLINKS | sys::RESOLVE_NO_MAGICLINKS)
        .map_err(|e| err("BadTarget", &format!("{p}: {e} {why}")))?;
    // O_PATH with O_NOFOLLOW gives the link itself when the last part is one.
    match sys::fstat(fd.as_raw_fd()) {
        Ok(st) if st.mode & libc::S_IFMT == libc::S_IFLNK => Err(err("BadTarget", &format!("{p} is a symbolic link {why}"))),
        Ok(_) => Ok(fd),
        Err(e) => Err(err("BadTarget", &format!("{p}: {e}"))),
    }
}

/// The host's path of a file the caller passed or named, if it can be
/// trusted: the file's mount is one of the host's (its mount ID is in PID
/// 1's mountinfo; mount IDs are unique across namespaces, and the service's
/// own namespace, a copy, has IDs of its own that no caller's descriptor
/// carries), and the path readlink gives, opened again beneath the host's
/// root with no link followed, is this same file. Otherwise None, and the
/// answer is by identity (device and inode) only: a descriptor from a mount
/// namespace of the caller's own names no host path.
fn host_path(fd: &OwnedFd, st: &sys::Stat, deadline: &sys::Deadline) -> Result<Option<Vec<u8>>, Value> {
    use std::os::unix::ffi::OsStrExt;
    let host = sys::host_mounts(deadline).map_err(|e| err("Failed", &format!("the host's mounts: {e}")))?;
    if !host.contains_key(&st.mnt_id) {
        return Ok(None);
    }
    let Ok(p) = std::fs::read_link(format!("/proc/self/fd/{}", fd.as_raw_fd())) else { return Ok(None) };
    let p = p.as_os_str().as_bytes().to_vec();
    let Some(rel) = p.strip_prefix(b"/") else { return Ok(None) };
    let rel: &[u8] = if rel.is_empty() { b"." } else { rel };
    let root = sys::host_root().map_err(|e| err("Failed", &format!("the host's root: {e}")))?;
    let same = sys::openat2_b(root.as_raw_fd(), rel, libc::O_PATH | libc::O_NOFOLLOW, sys::BENEATH_STRICT)
        .and_then(|f| sys::fstat(f.as_raw_fd()))
        .is_ok_and(|s| (s.dev, s.ino) == (st.dev, st.ino));
    Ok(same.then_some(p))
}

fn file_target(t: &Value, key: &str, caller: Caller, fds: &mut [Option<OwnedFd>]) -> Result<Option<OwnedFd>, Value> {
    if let Some(v) = get(t, &format!("{key}Fd")) {
        return take(fds, v).map(Some);
    }
    if let Some(p) = get(t, key) {
        let p = p.as_str().ok_or_else(|| err("BadTarget", "a path is a string"))?;
        if caller != Caller::System {
            return Err(err("NotAllowed", "only root may name a path; open it yourself and pass the descriptor (the client library does)"));
        }
        return open_host_path(p).map(Some);
    }
    Ok(None)
}

const INHIBITS: [&str; 7] = ["sleep", "shutdown", "idle", "handle-power-key", "handle-suspend-key", "handle-hibernate-key", "handle-lid-switch"];

/// The target of a Holders call.
pub fn target(t: &Value, caller: Caller, fds: &mut [Option<OwnedFd>], deadline: &sys::Deadline) -> Result<Target, Value> {
    if let Some(fd) = file_target(t, "path", caller, fds)? {
        let st = sys::fstat(fd.as_raw_fd()).map_err(|e| err("BadTarget", &e.to_string()))?;
        let path = host_path(&fd, &st, deadline)?;
        return Ok(Target::Path { st, path });
    }
    if let Some(fd) = file_target(t, "lock", caller, fds)? {
        let st = sys::fstat(fd.as_raw_fd()).map_err(|e| err("BadTarget", &e.to_string()))?;
        return Ok(Target::Lock { st });
    }
    if let Some(d) = get(t, "device").and_then(Value::as_str).filter(|d| !d.starts_with('/')) {
        // A device by number names no folder the caller had to pass
        // through: root only; anyone else passes the node it opened.
        if caller != Caller::System {
            return Err(err("NotAllowed", "only root may name a device by number; open the node yourself and pass the descriptor"));
        }
        let (ma, mi) = d.split_once(':').ok_or_else(|| err("BadTarget", "a device is a path or MAJOR:MINOR"))?;
        let (Ok(ma), Ok(mi)) = (ma.parse(), mi.parse()) else { return Err(err("BadTarget", "a device is a path or MAJOR:MINOR")) };
        return Ok(Target::Device { rdev: sys::makedev(ma, mi), block: get(t, "block").and_then(Value::as_bool).unwrap_or(false) });
    }
    if let Some(fd) = file_target(t, "device", caller, fds)? {
        let st = sys::fstat(fd.as_raw_fd()).map_err(|e| err("BadTarget", &e.to_string()))?;
        if !st.is_dev() {
            return Err(err("BadTarget", "not a device node"));
        }
        return Ok(Target::Device { rdev: st.rdev, block: st.mode & libc::S_IFMT == libc::S_IFBLK });
    }
    if let Some(p) = get(t, "port") {
        let port = p.as_u64().filter(|p| (1..=65535).contains(p)).ok_or_else(|| err("BadTarget", "a port is 1 to 65535"))? as u16;
        let protocol = match get(t, "protocol").and_then(Value::as_str) {
            None => None,
            Some("tcp") => Some(Protocol::Tcp),
            Some("udp") => Some(Protocol::Udp),
            Some(_) => return Err(err("BadTarget", "protocol is tcp or udp")),
        };
        let address = match get(t, "address").and_then(Value::as_str) {
            None => None,
            Some(a) => Some(a.parse().map_err(|_| err("BadTarget", "address is an IPv4 or IPv6 address"))?),
        };
        return Ok(Target::Port { port, protocol, address });
    }
    if let Some(w) = get(t, "inhibitor").and_then(Value::as_str) {
        if !INHIBITS.contains(&w) {
            return Err(err("BadTarget", "inhibitor is sleep, shutdown, idle or a handle-* key"));
        }
        return Ok(Target::Inhibitor { what: w.to_string() });
    }
    Err(err("BadTarget", "no target: path, lock, device, port or inhibitor"))
}

/// Walks running now (WALKS_MAX at most).
static WALKS: Mutex<usize> = Mutex::new(0);
static WALK_DONE: std::sync::Condvar = std::sync::Condvar::new();

struct WalkPermit;

impl WalkPermit {
    fn take(deadline: &sys::Deadline) -> Option<WalkPermit> {
        let mut n = WALKS.lock().unwrap_or_else(|e| e.into_inner());
        while *n >= WALKS_MAX {
            let left = deadline.0.checked_duration_since(Instant::now())?;
            n = WALK_DONE.wait_timeout(n, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        *n += 1;
        Some(WalkPermit)
    }
}

impl Drop for WalkPermit {
    fn drop(&mut self) {
        let mut n = WALKS.lock().unwrap_or_else(|e| e.into_inner());
        *n -= 1;
        WALK_DONE.notify_one();
    }
}

/// One call's reply, for a caller already checked.
pub fn answer(call: &Value, caller: Caller, fds: Vec<OwnedFd>) -> Value {
    let method = call.get("method").and_then(Value::as_str).unwrap_or("");
    let empty = json!({});
    let p = get(call, "parameters").unwrap_or(&empty);
    match method {
        "org.varlink.service.GetInfo" => {
            return json!({"parameters": {"vendor": "Rouge", "product": "rouge-who", "version": "1", "url": "", "interfaces": ["org.varlink.service", INTERFACE]}})
        }
        "org.varlink.service.GetInterfaceDescription" => {
            return if p.get("interface").and_then(Value::as_str) == Some(INTERFACE) {
                json!({"parameters": {"description": DESCRIPTION}})
            } else {
                json!({"error": "org.varlink.service.InterfaceNotFound", "parameters": {"interface": p.get("interface")}})
            };
        }
        _ => {}
    }
    let deadline = sys::Deadline::after(CALL_TIME);
    let mut fds: Vec<Option<OwnedFd>> = fds.into_iter().map(Some).collect();
    let mut names = Names::new();
    match method {
        "io.rouge.Who.Identify" => {
            let (pid, pidfd) = if let Some(v) = get(p, "pidfd") {
                let fd = match take(&mut fds, v) {
                    Ok(f) => f,
                    Err(e) => return e,
                };
                match sys::pidfd_pid(fd.as_raw_fd()) {
                    Some(-1) => (-1, Some(fd)),
                    Some(p) if p > 0 => (p, Some(fd)),
                    _ => return err("BadTarget", "not a pidfd of a process in this PID namespace"),
                }
            } else if let Some(pid) = get(p, "pid").and_then(Value::as_i64).filter(|p| *p > 0 && *p <= i32::MAX as i64) {
                (pid as i32, None)
            } else {
                return json!({"error": "org.varlink.service.InvalidParameter", "parameters": {"parameter": "pid"}});
            };
            let found = if pid <= 0 {
                identify::identify(i32::MAX, None, caller, &mut names)
            } else {
                identify::identify(pid, pidfd.as_ref(), caller, &mut names)
            };
            let (subject, _) = identify::view(&found, caller);
            json!({"parameters": {"subject": subject.to_json()}})
        }
        "io.rouge.Who.Holders" => {
            let t = match target(get(p, "target").unwrap_or(&empty), caller, &mut fds, &deadline) {
                Ok(t) => t,
                Err(e) => return e,
            };
            let Some(_permit) = WalkPermit::take(&deadline) else { return err("Failed", "the service is busy: try again") };
            match walk::holders(&t, caller, &mut names, &deadline) {
                Ok(h) => json!({"parameters": {"holders": h.iter().map(|x| x.to_json()).collect::<Vec<_>>()}}),
                Err(e) => err("Failed", &format!("could not tell who holds it: {e}")),
            }
        }
        _ => json!({"error": "org.varlink.service.MethodNotFound", "parameters": {"method": method}}),
    }
}

/// Receive what is there: bytes into `buf`, descriptors into `fds`. Ok(0)
/// at the end of the stream.
fn recv(sock: RawFd, buf: &mut Vec<u8>, fds: &mut Vec<OwnedFd>) -> std::io::Result<usize> {
    let mut data = [0u8; 8192];
    let mut cbuf = [0u64; 16];
    let mut iov = libc::iovec { iov_base: data.as_mut_ptr().cast(), iov_len: data.len() };
    // SAFETY: a zeroed msghdr pointing at our buffers.
    let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
    msg.msg_iov = &mut iov;
    msg.msg_iovlen = 1;
    msg.msg_control = cbuf.as_mut_ptr().cast();
    msg.msg_controllen = std::mem::size_of_val(&cbuf) as _;
    // SAFETY: recvmsg into the buffers above.
    let n = unsafe { libc::recvmsg(sock, &mut msg, libc::MSG_CMSG_CLOEXEC) };
    if n < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: walking the control messages the kernel wrote.
    unsafe {
        let mut c = libc::CMSG_FIRSTHDR(&msg);
        while !c.is_null() {
            if (*c).cmsg_level == libc::SOL_SOCKET && (*c).cmsg_type == libc::SCM_RIGHTS {
                let count = ((*c).cmsg_len as usize).saturating_sub(libc::CMSG_LEN(0) as usize) / std::mem::size_of::<RawFd>();
                let p = libc::CMSG_DATA(c) as *const RawFd;
                for i in 0..count {
                    fds.push(OwnedFd::from_raw_fd(std::ptr::read_unaligned(p.add(i))));
                }
            }
            c = libc::CMSG_NXTHDR(&msg, c);
        }
    }
    if msg.msg_flags & libc::MSG_CTRUNC != 0 {
        return Err(std::io::Error::other("too many descriptors"));
    }
    buf.extend_from_slice(&data[..n as usize]);
    Ok(n as usize)
}

/// One message: its bytes up to the NUL, and the descriptors that came
/// with it; None at the end, on a timeout, or past a bound.
fn read_message(stream: &std::os::unix::net::UnixStream, buf: &mut Vec<u8>, fds: &mut Vec<OwnedFd>, until: Instant) -> Option<Vec<u8>> {
    loop {
        if let Some(i) = buf.iter().position(|b| *b == 0) {
            let m: Vec<u8> = buf.drain(..=i).collect();
            return Some(m);
        }
        let left = until.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        stream.set_read_timeout(Some(left)).ok()?;
        match recv(stream.as_raw_fd(), buf, fds) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        if buf.len() > REQUEST_MAX + 1 || fds.len() > FDS_MAX {
            return None;
        }
    }
}

fn send(w: &mut std::os::unix::net::UnixStream, reply: &Value) -> bool {
    use std::io::Write;
    let mut b = reply.to_string().into_bytes();
    b.push(0);
    w.write_all(&b).is_ok()
}

/// The last time a refusal was logged, in seconds since the service began:
/// at most one line a second, so refused callers cannot flood the journal.
static LAST_REFUSAL_LOG: AtomicUsize = AtomicUsize::new(usize::MAX);

fn log_refusal(start: Instant, e: &str) {
    let now = start.elapsed().as_secs() as usize;
    if LAST_REFUSAL_LOG.swap(now, Ordering::SeqCst) != now {
        eprintln!("refused a caller: {e}");
    }
}

/// A checked caller's calls, until it closes, is idle too long, or has
/// lived too long.
fn serve(stream: std::os::unix::net::UnixStream, caller: Caller, mut buf: Vec<u8>, mut fds: Vec<OwnedFd>) {
    let _ = stream.set_write_timeout(Some(WRITE_TIME));
    let Ok(mut w) = stream.try_clone() else { return };
    let end = Instant::now() + LIFE_TIME;
    loop {
        let until = std::cmp::min(Instant::now() + IDLE_TIME, end);
        let Some(msg) = read_message(&stream, &mut buf, &mut fds, until) else { return };
        if msg.len() > REQUEST_MAX + 1 {
            return;
        }
        let Ok(call) = serde_json::from_slice::<Value>(&msg[..msg.len() - 1]) else { return };
        let oneway = call.get("oneway").and_then(Value::as_bool).unwrap_or(false);
        let t0 = Instant::now();
        let reply = answer(&call, caller, std::mem::take(&mut fds));
        if let Some(m) = call.get("method").and_then(Value::as_str) {
            if m.starts_with(INTERFACE) {
                eprintln!("{m}: {} ms{}", t0.elapsed().as_millis(), reply.get("error").map(|e| format!(", {e}")).unwrap_or_default());
            }
        }
        if !oneway && !send(&mut w, &reply) {
            return;
        }
    }
}

type Held = Arc<Mutex<std::collections::HashMap<u32, usize>>>;

/// A place in one of the pools (connections not yet checked, or checked
/// callers), given back when dropped.
struct Slot {
    held: Held,
    uid: u32,
}

impl Slot {
    fn take(held: &Held, uid: u32, per_uid: usize, root: usize, total: usize) -> Option<Slot> {
        let mut m = held.lock().unwrap_or_else(|e| e.into_inner());
        let others: usize = m.iter().filter(|(u, _)| **u != 0).map(|(_, n)| n).sum();
        let mine = m.get(&uid).copied().unwrap_or(0);
        let cap = if uid == 0 { root } else { per_uid };
        if (uid != 0 && others >= total) || mine >= cap {
            return None;
        }
        m.insert(uid, mine + 1);
        Some(Slot { held: held.clone(), uid })
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut m = self.held.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = m.get_mut(&self.uid) {
            *n -= 1;
            if *n == 0 {
                m.remove(&self.uid);
            }
        }
    }
}

/// Answer once and close: a refused caller, or one with no place left.
fn turn_away(s: std::os::unix::net::UnixStream, reply: &Value) {
    let _ = s.set_nonblocking(true);
    if let Ok(mut w) = s.try_clone() {
        let _ = send(&mut w, reply);
    }
    let _ = s.shutdown(std::net::Shutdown::Both);
}

/// The listening socket: systemd's (socket activation), or one bound at
/// `path` when run by hand.
fn listener(path: Option<&str>) -> Result<std::os::unix::net::UnixListener, String> {
    let ours = std::env::var("LISTEN_PID").ok().and_then(|p| p.parse::<u32>().ok()) == Some(std::process::id());
    let n: i32 = std::env::var("LISTEN_FDS").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    if ours && n >= 1 && path.is_none() {
        // SAFETY: systemd passed fd 3, the listening socket.
        return Ok(unsafe { std::os::unix::net::UnixListener::from_raw_fd(3) });
    }
    let p = path.unwrap_or(SOCKET);
    let _ = std::fs::remove_file(p);
    let l = std::os::unix::net::UnixListener::bind(p).map_err(|e| format!("bind {p}: {e}"))?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o666)).map_err(|e| e.to_string())?;
    Ok(l)
}

/// More descriptors: a look holds a pidfd for each process that holds the
/// target until it is named.
fn raise_nofile() {
    // SAFETY: getrlimit and setrlimit on a local struct.
    unsafe {
        let mut r: libc::rlimit = std::mem::zeroed();
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut r) == 0 && r.rlim_cur < r.rlim_max {
            r.rlim_cur = r.rlim_max;
            libc::setrlimit(libc::RLIMIT_NOFILE, &r);
        }
    }
}

pub fn run(path: Option<&str>) -> i32 {
    raise_nofile();
    let l = match listener(path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("rouge-who: {e}");
            return 1;
        }
    };
    // Non-blocking: a connection reset between poll and accept cannot
    // stall the loop.
    let _ = l.set_nonblocking(true);
    let start = Instant::now();
    let checked: Held = Arc::default();
    let active = Arc::new(AtomicUsize::new(0));
    let mut last = Instant::now();
    loop {
        let mut pfd = libc::pollfd { fd: l.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: polling one descriptor.
        let r = unsafe { libc::poll(&mut pfd, 1, 1000) };
        if r <= 0 {
            if active.load(Ordering::SeqCst) == 0 && last.elapsed() > IDLE && path.is_none() {
                return 0;
            }
            continue;
        }
        last = Instant::now();
        let s = match l.accept() {
            Ok((s, _)) => s,
            Err(_) => continue,
        };
        let _ = s.set_nonblocking(false);
        let Some(uid) = sys::peer_cred(s.as_raw_fd()).map(|c| c.uid) else { continue };
        let caller = match caller_of(s.as_raw_fd()) {
            Ok(c) => c,
            Err(e) => {
                log_refusal(start, &e);
                turn_away(s, &err("NotAllowed", &e));
                continue;
            }
        };
        let Some(slot) = Slot::take(&checked, uid, PER_UID_MAX, ROOT_MAX, TOTAL_MAX) else {
            turn_away(s, &err("Failed", "too many connections of this user: try again"));
            continue;
        };
        struct Active(Arc<AtomicUsize>);
        impl Drop for Active {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::SeqCst);
            }
        }
        active.fetch_add(1, Ordering::SeqCst);
        let a = Active(active.clone());
        let _ = std::thread::Builder::new().stack_size(512 << 10).spawn(move || {
            let (_slot, _a) = (slot, a);
            serve(s, caller, Vec::new(), Vec::new())
        });
    }
}
