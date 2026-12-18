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
/// The image's own system apps (D85's exemption, D173): one app id per line.
/// Written by the build once there are any; absent today.
pub const SYSTEM_APPS: &str = "/usr/lib/rouge/system-apps";

const PER_UID_MAX: usize = 8;
const ROOT_MAX: usize = 32;
const TOTAL_MAX: usize = 64;
const REQUEST_MAX: usize = 64 << 10;
const FDS_MAX: usize = 4;
const REQUEST_TIME: Duration = Duration::from_secs(30);
const WRITE_TIME: Duration = Duration::from_secs(10);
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

/// The caller of a connection, checked once when it connects.
pub fn caller_of(sock: RawFd) -> Result<Caller, String> {
    let cred = sys::peer_cred(sock).ok_or("no peer credentials")?;
    // The peer held by a pidfd while it is checked, so a PID reused in the
    // meantime cannot pass for it.
    let pidfd = sys::peer_pidfd(sock).or_else(|_| sys::pidfd_open(cred.pid)).map_err(|e| format!("the caller's process: {e}"))?;
    let pid = sys::pidfd_pid(pidfd.as_raw_fd()).filter(|p| *p > 0).unwrap_or(cred.pid);
    let text = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).map_err(|e| format!("the caller's control group: {e}"))?;
    let place = rule::place(rule::cgroup_of(&text).unwrap_or(""));
    let sandboxed = identify::flatpak_info(pid).is_some();
    let apps: Vec<String> = std::fs::read_to_string(SYSTEM_APPS).map(|t| t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()).unwrap_or_default();
    let c = identify::check_caller(&place, cred.uid, sandboxed, &apps);
    if !sys::pidfd_alive(pidfd.as_raw_fd()) {
        return Err("the caller ended while it was being checked".into());
    }
    c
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

fn path_of(fd: &OwnedFd) -> String {
    std::fs::read_link(format!("/proc/self/fd/{}", fd.as_raw_fd())).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

fn file_target(t: &Value, key: &str, caller: Caller, fds: &mut [Option<OwnedFd>]) -> Result<Option<OwnedFd>, Value> {
    if let Some(v) = t.get(format!("{key}Fd").as_str()) {
        return take(fds, v).map(Some);
    }
    if let Some(p) = t.get(key).and_then(Value::as_str) {
        if caller != Caller::System {
            return Err(err("NotAllowed", "only a system service may name a path; open it yourself and pass the descriptor (the client library does)"));
        }
        return open_host_path(p).map(Some);
    }
    Ok(None)
}

const INHIBITS: [&str; 7] = ["sleep", "shutdown", "idle", "handle-power-key", "handle-suspend-key", "handle-hibernate-key", "handle-lid-switch"];

/// The target of a Holders call.
pub fn target(t: &Value, caller: Caller, fds: &mut [Option<OwnedFd>]) -> Result<Target, Value> {
    if let Some(fd) = file_target(t, "path", caller, fds)? {
        let st = sys::fstat(fd.as_raw_fd()).map_err(|e| err("BadTarget", &e.to_string()))?;
        return Ok(Target::Path { st, path: path_of(&fd) });
    }
    if let Some(fd) = file_target(t, "lock", caller, fds)? {
        let st = sys::fstat(fd.as_raw_fd()).map_err(|e| err("BadTarget", &e.to_string()))?;
        return Ok(Target::Lock { st });
    }
    if let Some(d) = t.get("device").and_then(Value::as_str).filter(|d| !d.starts_with('/')) {
        let (ma, mi) = d.split_once(':').ok_or_else(|| err("BadTarget", "a device is a path or MAJOR:MINOR"))?;
        let (Ok(ma), Ok(mi)) = (ma.parse(), mi.parse()) else { return Err(err("BadTarget", "a device is a path or MAJOR:MINOR")) };
        return Ok(Target::Device { rdev: sys::makedev(ma, mi), block: t.get("block").and_then(Value::as_bool).unwrap_or(false) });
    }
    if let Some(fd) = file_target(t, "device", caller, fds)? {
        let st = sys::fstat(fd.as_raw_fd()).map_err(|e| err("BadTarget", &e.to_string()))?;
        if !st.is_dev() {
            return Err(err("BadTarget", "not a device node"));
        }
        return Ok(Target::Device { rdev: st.rdev, block: st.mode & libc::S_IFMT == libc::S_IFBLK });
    }
    if let Some(p) = t.get("port") {
        let port = p.as_u64().filter(|p| (1..=65535).contains(p)).ok_or_else(|| err("BadTarget", "a port is 1 to 65535"))? as u16;
        let protocol = match t.get("protocol").and_then(Value::as_str) {
            None => None,
            Some("tcp") => Some(Protocol::Tcp),
            Some("udp") => Some(Protocol::Udp),
            Some(_) => return Err(err("BadTarget", "protocol is tcp or udp")),
        };
        let address = match t.get("address").and_then(Value::as_str) {
            None => None,
            Some(a) => Some(a.parse().map_err(|_| err("BadTarget", "address is an IPv4 or IPv6 address"))?),
        };
        return Ok(Target::Port { port, protocol, address });
    }
    if let Some(w) = t.get("inhibitor").and_then(Value::as_str) {
        if !INHIBITS.contains(&w) {
            return Err(err("BadTarget", "inhibitor is sleep, shutdown, idle or a handle-* key"));
        }
        return Ok(Target::Inhibitor { what: w.to_string() });
    }
    Err(err("BadTarget", "no target: path, lock, device, port or inhibitor"))
}

/// One call's reply.
pub fn answer(call: &Value, caller: &Result<Caller, String>, fds: Vec<OwnedFd>) -> Value {
    let method = call.get("method").and_then(Value::as_str).unwrap_or("");
    let empty = json!({});
    let p = call.get("parameters").unwrap_or(&empty);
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
    let caller = match caller {
        Ok(c) => *c,
        Err(reason) => return err("NotAllowed", reason),
    };
    let mut fds: Vec<Option<OwnedFd>> = fds.into_iter().map(Some).collect();
    let mut names = Names::new();
    match method {
        "io.rouge.Who.Identify" => {
            let (pid, pidfd) = if let Some(v) = p.get("pidfd") {
                let fd = match take(&mut fds, v) {
                    Ok(f) => f,
                    Err(e) => return e,
                };
                (sys::pidfd_pid(fd.as_raw_fd()).unwrap_or(-1), Some(fd))
            } else if let Some(pid) = p.get("pid").and_then(Value::as_i64).filter(|p| *p > 0 && *p <= i32::MAX as i64) {
                (pid as i32, None)
            } else {
                return json!({"error": "org.varlink.service.InvalidParameter", "parameters": {"parameter": "pid"}});
            };
            let found = if pid <= 0 {
                identify::identify(i32::MAX, None, &mut names)
            } else {
                identify::identify(pid, pidfd.as_ref(), &mut names)
            };
            let (subject, _) = identify::view(&found, caller);
            json!({"parameters": {"subject": subject.to_json()}})
        }
        "io.rouge.Who.Holders" => {
            let t = match target(p.get("target").unwrap_or(&empty), caller, &mut fds) {
                Ok(t) => t,
                Err(e) => return e,
            };
            match walk::holders(&t, caller, &mut names) {
                Ok(h) => json!({"parameters": {"holders": h.iter().map(|x| x.to_json()).collect::<Vec<_>>()}}),
                Err(e) => err("Failed", &e.to_string()),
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
                let count = ((*c).cmsg_len as usize - libc::CMSG_LEN(0) as usize) / std::mem::size_of::<RawFd>();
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

fn serve_conn(stream: std::os::unix::net::UnixStream) {
    use std::io::Write;
    let caller = caller_of(stream.as_raw_fd());
    if let Err(e) = &caller {
        eprintln!("refused a caller: {e}");
    }
    let _ = stream.set_write_timeout(Some(WRITE_TIME));
    let mut w = match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    let mut buf: Vec<u8> = Vec::new();
    let mut fds: Vec<OwnedFd> = Vec::new();
    loop {
        let deadline = Instant::now() + REQUEST_TIME;
        let msg = loop {
            if let Some(i) = buf.iter().position(|b| *b == 0) {
                let m: Vec<u8> = buf.drain(..=i).collect();
                break m;
            }
            if buf.len() > REQUEST_MAX || fds.len() > FDS_MAX {
                return;
            }
            let Some(left) = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) else { return };
            if stream.set_read_timeout(Some(left)).is_err() {
                return;
            }
            match recv(stream.as_raw_fd(), &mut buf, &mut fds) {
                Ok(0) | Err(_) => return,
                Ok(_) => {}
            }
        };
        let Ok(call) = serde_json::from_slice::<Value>(&msg[..msg.len() - 1]) else { return };
        let oneway = call.get("oneway").and_then(Value::as_bool).unwrap_or(false);
        let t0 = Instant::now();
        let reply = answer(&call, &caller, std::mem::take(&mut fds));
        if let Some(m) = call.get("method").and_then(Value::as_str) {
            if m.starts_with(INTERFACE) {
                eprintln!("{m}: {} ms{}", t0.elapsed().as_millis(), reply.get("error").map(|e| format!(", {e}")).unwrap_or_default());
            }
        }
        if oneway {
            continue;
        }
        let mut b = reply.to_string().into_bytes();
        b.push(0);
        if w.write_all(&b).is_err() {
            return;
        }
    }
}

type Held = Arc<Mutex<std::collections::HashMap<u32, usize>>>;

struct Slot {
    held: Held,
    uid: u32,
    active: Arc<AtomicUsize>,
}

impl Slot {
    fn take(held: &Held, uid: u32, active: &Arc<AtomicUsize>) -> Option<Slot> {
        let mut m = held.lock().unwrap_or_else(|e| e.into_inner());
        let others: usize = m.iter().filter(|(u, _)| **u != 0).map(|(_, n)| n).sum();
        let mine = m.get(&uid).copied().unwrap_or(0);
        let cap = if uid == 0 { ROOT_MAX } else { PER_UID_MAX };
        if (uid != 0 && others >= TOTAL_MAX) || mine >= cap {
            return None;
        }
        m.insert(uid, mine + 1);
        active.fetch_add(1, Ordering::SeqCst);
        Some(Slot { held: held.clone(), uid, active: active.clone() })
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
        self.active.fetch_sub(1, Ordering::SeqCst);
    }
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

pub fn run(path: Option<&str>) -> i32 {
    let l = match listener(path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("rouge-who: {e}");
            return 1;
        }
    };
    let held: Held = Arc::default();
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
            Err(_) => {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
        };
        let Some(slot) = sys::peer_cred(s.as_raw_fd()).and_then(|c| Slot::take(&held, c.uid, &active)) else { continue };
        let _ = std::thread::Builder::new().stack_size(512 << 10).spawn(move || {
            let _slot = slot;
            serve_conn(s)
        });
    }
}
