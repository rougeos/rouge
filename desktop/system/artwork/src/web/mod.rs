//! A picture at an `https:` address: the second step of the design. This process (the parent) judges
//! the address, looks the name up, judges what it got and the kernel's way there, and connects. The
//! web client, a program of its own started fresh (client.rs), is given that one connection and
//! nothing else, and writes the body into a pipe, which is counted here.
pub mod client;
pub mod confine;
mod curl;
pub mod host;
pub mod public;
pub mod resolve;
pub mod route;

use std::fs::File;
use std::io::Write;
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::bytes;
pub use host::{Host, Url};

/// The most for the lookup.
const RESOLVE_LIMIT: Duration = Duration::from_secs(2);
/// What is kept for what comes after: the exchange and the decoding after the lookup and the
/// connections, and the decoding after the exchange.
const FOR_THE_REST: Duration = Duration::from_millis(1500);
const FOR_DECODING: Duration = Duration::from_millis(500);
/// The most one address has to take the connection, and how many are tried.
const CONNECT_LIMIT: Duration = Duration::from_millis(1500);
const MOST_TRIED: usize = 3;
/// How many addresses of a name are judged.
const MOST_JUDGED: usize = 16;

/// What the web part takes from outside, which the checks stand in for (fake-artwork).
pub struct Web {
    /// The addresses of a name, asked once: empty for none, and for any doubt.
    pub resolve: fn(&str, Duration) -> Vec<IpAddr>,
    /// Whether an address is one of the public internet's.
    pub is_public: fn(IpAddr) -> bool,
    /// Whether the kernel's way to it is the default one, through a gateway.
    pub is_default_route: fn(IpAddr) -> bool,
    /// The connection to port 443 of an address.
    pub connect: fn(IpAddr, Duration) -> Option<TcpStream>,
    /// The web client's program and its arguments, after which it is started fresh.
    pub client: PathBuf,
    pub client_args: Vec<std::ffi::OsString>,
}

/// The shipped program's own.
pub fn shipped() -> Web {
    Web {
        resolve: resolve::of_system,
        is_public: public::is_public,
        is_default_route: route::is_default,
        connect: |ip, limit| TcpStream::connect_timeout(&SocketAddr::new(ip, 443), limit).ok(),
        // The same file, started again with nothing of this process's.
        client: PathBuf::from("/proc/self/exe"),
        client_args: vec![client::ARGUMENT.into()],
    }
}

/// The body at `url`, in a sealed memory file, within what is left until `end`; `None` for every
/// refusal and failure.
pub fn fetch(web: &Web, url: &Url, end: Instant) -> Option<File> {
    let (ip, connection) = connect(web, &url.host, end)?;
    let mut command = Command::new(&web.client);
    command.args(&web.client_args).env_clear().current_dir("/").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    // Descriptor 3 is held while the client is started, so that nothing the start itself opens can be
    // there: the child puts the connection in its place.
    let held = from_three(&connection)?;
    give(&mut command, connection.as_raw_fd(), std::process::id());
    let mut child = command.spawn().ok()?;
    drop((connection, held));
    let limit = left(end, FOR_DECODING).min(Duration::from_millis(client::LIMIT_MS as u64)).as_millis();
    let request = format!("{limit}\n{}", client::request(url, ip));
    let asked = child.stdin.take().and_then(|mut to| to.write_all(request.as_bytes()).ok());
    let body = asked.and_then(|()| bytes::sealed(child.stdout.take()?));
    // A body cut off by the limit leaves a client that still writes.
    if body.is_none() {
        let _ = child.kill();
    }
    let is_success = child.wait().is_ok_and(|status| status.success());
    body.filter(|_| is_success)
}

/// One lookup, every address judged, and the connection to the first that will do.
fn connect(web: &Web, host: &Host, end: Instant) -> Option<(IpAddr, TcpStream)> {
    let found = match host {
        Host::Ip(ip) => vec![*ip],
        Host::Name(name) => (web.resolve)(name, left(end, FOR_THE_REST).min(RESOLVE_LIMIT)),
    };
    found
        .into_iter()
        .take(MOST_JUDGED)
        .filter(|ip| (web.is_public)(*ip) && (web.is_default_route)(*ip))
        .take(MOST_TRIED)
        .zip((1..=MOST_TRIED as u32).rev())
        // Each has its share of what is left, so that one that says nothing leaves time for the next.
        .find_map(|(ip, to_try)| Some((ip, (web.connect)(ip, share(left(end, FOR_THE_REST), to_try))?)))
}

/// What is left until `end`, less what is kept for later.
fn left(end: Instant, kept: Duration) -> Duration {
    end.saturating_duration_since(Instant::now()).saturating_sub(kept)
}

/// One of `to_try` shares of `time`: no more than the most an address has, and never nothing.
fn share(time: Duration, to_try: u32) -> Duration {
    (time / to_try).clamp(Duration::from_millis(100), CONNECT_LIMIT)
}

/// A copy at descriptor 3, or above it where 3 is taken already.
fn from_three(connection: &TcpStream) -> Option<OwnedFd> {
    let copy = unsafe { libc::fcntl(connection.as_raw_fd(), libc::F_DUPFD_CLOEXEC, client::CONNECTION) };
    (copy >= 0).then(|| unsafe { OwnedFd::from_raw_fd(copy) })
}

/// The connection as the child's descriptor 3 and nothing else of ours beyond it, and the child
/// ended if `parent`, this process, is.
fn give(command: &mut Command, connection: RawFd, parent: u32) {
    // Only system calls between fork and exec.
    let prepare = move || {
        let is_ok = |result: libc::c_int| if result < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) };
        unsafe {
            if connection == client::CONNECTION {
                is_ok(libc::fcntl(connection, libc::F_SETFD, 0))?;
            } else {
                is_ok(libc::dup2(connection, client::CONNECTION))?;
            }
            // Whatever else is open goes at the exec. (The pipe that says an exec failed goes then too.)
            is_ok(libc::syscall(libc::SYS_close_range, client::CONNECTION + 1, libc::c_uint::MAX, libc::CLOSE_RANGE_CLOEXEC) as _)?;
            let none: libc::c_ulong = 0;
            is_ok(libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL as libc::c_ulong, none, none, none))?;
            // It may have ended before this was asked: then nothing would end the child.
            if libc::getppid() as u32 != parent {
                return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
            }
            Ok(())
        }
    };
    unsafe { command.pre_exec(prepare) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_has_its_share_of_the_time_left() {
        let ms = Duration::from_millis;
        assert_eq!(share(ms(9000), 3), CONNECT_LIMIT);
        assert_eq!(share(ms(1800), 3), ms(600));
        assert_eq!(share(ms(1200), 1), ms(1200));
        assert_eq!(share(ms(0), 3), ms(100));
    }

    #[test]
    fn a_descriptor_of_ours_is_not_the_childs() {
        let file = File::open("/dev/null").unwrap();
        // Not marked to be closed, and above the connection's place.
        let extra = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_DUPFD, 200) };
        assert!(extra >= 200);
        let mut command = Command::new("test");
        command.args(["!", "-e", &format!("/proc/self/fd/{extra}")]);
        give(&mut command, file.as_raw_fd(), std::process::id());
        assert!(command.status().unwrap().success());
        unsafe { libc::close(extra) };
    }

    #[test]
    fn a_child_whose_parent_is_another_does_not_start() {
        let started = |parent: u32| {
            let file = File::open("/dev/null").unwrap();
            let mut command = Command::new("true");
            give(&mut command, file.as_raw_fd(), parent);
            command.status().is_ok_and(|status| status.success())
        };
        assert!(started(std::process::id()));
        assert!(!started(1));
    }

    #[test]
    fn a_start_that_fails_writes_nothing_to_the_connection() {
        let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let connection = TcpStream::connect(listening.local_addr().unwrap()).unwrap();
        let mut command = Command::new("/nonexistent");
        let held = from_three(&connection).unwrap();
        give(&mut command, connection.as_raw_fd(), std::process::id());
        assert!(command.spawn().is_err());
        drop((connection, held));
        // Nothing was written into the connection by the failed start.
        let mut got = Vec::new();
        std::io::Read::read_to_end(&mut listening.accept().unwrap().0, &mut got).unwrap();
        assert!(got.is_empty(), "{got:?}");
    }
}
