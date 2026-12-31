// SPDX-License-Identifier: GPL-3.0-only
//! rouge-online: what the network that the computer is on lets through
//! (os/services/online/README.md). One round of questions, one line on its
//! output, and it ends:
//!
//! - `online`: a server of ours answered
//! - `sign_in`, or `sign_in ADDRESS`: a stranger answered in the place of
//!   nobody, or of the server at ADDRESS
//! - `no_internet`: two servers of ours are both silent
//! - `unknown`: nothing that says more
//!
//! With `router` for its one argument it asks nobody: it says which cards
//! have a router that does not answer (router.rs).
//!
//! The servers are named in the file that is its one argument (server.rs).
//! Without one it asks nobody's address alone, and says `sign_in` or `unknown`.
//!
//! What it reads is a stranger's. It reads one line of it, and looks at a
//! number there.

mod question;
mod round;
mod router;
mod server;
mod tls;

use std::fmt;
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::path::Path;
use std::time::Instant;

use question::Reply;
use round::{CLOCK, Heard, Way};
use server::Server;

/// Kept for examples in documents (RFC 5737): no computer has it.
const NOBODY: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Unknown,
    /// Caught on the way to this server; None: to nobody.
    SignIn(Option<IpAddr>),
    NoInternet,
    Online,
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Answer::Unknown => write!(f, "unknown"),
            Answer::SignIn(None) => write!(f, "sign_in"),
            Answer::SignIn(Some(server)) => write!(f, "sign_in {server}"),
            Answer::NoInternet => write!(f, "no_internet"),
            Answer::Online => write!(f, "online"),
        }
    }
}

/// Whether this network has a way to addresses of this one's family. It sends
/// nothing: the kernel looks at its routes.
fn has_way(to: IpAddr) -> bool {
    let any: IpAddr = if to.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { std::net::Ipv6Addr::UNSPECIFIED.into() };
    let from = UdpSocket::bind((any, 0)).and_then(|s| s.connect((to, 443)).and_then(|()| s.local_addr()));
    // An address that is good for the nearest cable alone is no way.
    from.is_ok_and(|from| match from.ip() {
        IpAddr::V4(ip) => !ip.is_link_local(),
        IpAddr::V6(ip) => !ip.is_unicast_link_local(),
    })
}

/// None: this network has no way to any of them.
fn ask_servers(server: &Server) -> Option<Answer> {
    let there: Vec<_> = server.addresses.iter().copied().filter(|a| has_way(*a)).collect();
    let end = Instant::now() + CLOCK.end;
    (!there.is_empty()).then(|| {
        round::ask(&there, &CLOCK, |whom, way, tell| {
            let server = server.clone();
            let question = move || {
                let taken = || tell(Heard::Taken);
                let reply = match way {
                    Way::Https => question::https((whom, 443).into(), &server, end, taken),
                    Way::Plain => question::plain((whom, 80).into(), &server.name, end, taken),
                };
                tell(Heard::Is(reply));
            };
            std::thread::Builder::new().spawn(question).is_ok()
        })
    })
}

/// Nobody's address answers only where the network catches everything.
fn ask_nobody() -> Answer {
    match question::plain((NOBODY, 80).into(), &NOBODY.to_string(), Instant::now() + CLOCK.end, || {}) {
        Reply::Caught => Answer::SignIn(None),
        _ => Answer::Unknown,
    }
}

fn say(line: impl fmt::Display) {
    // Whoever asked may have left.
    let _ = std::io::stdout().write_all(format!("{line}\n").as_bytes());
}

fn main() {
    let argument = std::env::args_os().nth(1);
    if argument.as_deref() == Some("router".as_ref()) {
        // Without the tables, no line: nothing is known.
        // As bytes: a name of a link can be any.
        let read = |table: &str| std::fs::read(format!("/proc/self/net/{table}")).map(|b| String::from_utf8_lossy(&b).into_owned());
        if let (Ok(route), Ok(arp)) = (read("route"), read("arp")) {
            say(router::line(&route, &arp));
        }
        return;
    }
    let server = argument.and_then(|path| Server::read(Path::new(&path)));
    let answer = server.and_then(|s| ask_servers(&s)).unwrap_or_else(ask_nobody);
    say(answer);
}

#[cfg(test)]
mod tests;
