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
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::bytes;
pub use host::{Host, Url};

/// How long one address has to take the connection, and how many are tried.
const CONNECT_LIMIT: Duration = Duration::from_millis(1500);
const MOST_TRIED: usize = 3;

/// What the web part takes from outside, which the checks stand in for (fake-artwork).
pub struct Web {
    /// The addresses of a name, asked once: empty for none, and for any doubt.
    pub resolve: fn(&str) -> Vec<IpAddr>,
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

/// The body at `url`, in a sealed memory file; `None` for every refusal and failure.
pub fn fetch(web: &Web, url: &Url) -> Option<File> {
    let (ip, connection) = connect(web, &url.host)?;
    let mut command = Command::new(&web.client);
    command.args(&web.client_args).env_clear().current_dir("/").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    give(&mut command, connection.as_raw_fd());
    let mut child = command.spawn().ok()?;
    drop(connection);
    let asked = child.stdin.take().and_then(|mut to| to.write_all(client::request(url, ip).as_bytes()).ok());
    let body = asked.and_then(|()| bytes::sealed(child.stdout.take()?));
    // A body cut off by the limit leaves a client that still writes.
    if body.is_none() {
        let _ = child.kill();
    }
    let is_success = child.wait().is_ok_and(|status| status.success());
    body.filter(|_| is_success)
}

/// One lookup, every address judged, and the connection to the first that will do.
fn connect(web: &Web, host: &Host) -> Option<(IpAddr, TcpStream)> {
    let found = match host {
        Host::Ip(ip) => vec![*ip],
        Host::Name(name) => (web.resolve)(name),
    };
    found
        .into_iter()
        .filter(|ip| (web.is_public)(*ip) && (web.is_default_route)(*ip))
        .take(MOST_TRIED)
        .find_map(|ip| Some((ip, (web.connect)(ip, CONNECT_LIMIT)?)))
}

/// The connection as the child's descriptor 3 and nothing else of ours beyond it, and the child
/// ended if this process is.
fn give(command: &mut Command, connection: RawFd) {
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
            is_ok(libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL))
        }
    };
    unsafe { command.pre_exec(prepare) };
}
