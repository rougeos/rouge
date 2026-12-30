// SPDX-License-Identifier: GPL-3.0-only
//! rouge-online: what the network that the computer is on lets through
//! (os/services/online/README.md). One round of questions, one line on its
//! output, and it ends:
//!
//! - `online`: a server of ours answered
//! - `sign_in`, or `sign_in ADDRESS`: a stranger answered in the place of
//!   nobody, or of the server at ADDRESS
//! - `no_internet`: two addresses of ours are both silent
//! - `unknown`: nothing that says more
//!
//! With `router` for its one argument it asks nobody: it says which cards
//! have a router that does not answer (router.rs).
//!
//! The servers are named in the file that is its one argument (server.rs), by
//! their addresses, or by a name alone that is then looked up. Without the file it asks nobody's address alone, and says `sign_in` or `unknown`.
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
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs, UdpSocket};
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use question::Reply;
use round::{CLOCK, Clock, Heard, Way};
use server::Server;

/// Kept for examples in documents (RFC 5737): no computer has it.
const NOBODY: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
/// Of the round's time, for looking a name up. What is left after it is enough
/// to ask nobody, where a network gives no names before its sign-in page.
const LOOKUP: Duration = Duration::from_secs(2);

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

/// The addresses that the network gives for this name. None: there was no
/// answer in time.
fn look_up(name: &str, within: Duration) -> Vec<IpAddr> {
    let (say, hear) = mpsc::channel();
    // With its dot it is whole: no network's own domain is put after it.
    let name = format!("{name}.");
    let asks = move || {
        let found = (name.as_str(), 443).to_socket_addrs();
        let _ = say.send(found.map_or(Vec::new(), |all| all.map(|a| a.ip()).collect()));
    };
    // The system's look-up takes no limit: what is late is left behind.
    let _ = std::thread::Builder::new().spawn(asks);
    hear.recv_timeout(within).unwrap_or_default()
}

/// Whom to ask of what a name gave, which is a stranger's: one address of each
/// family that this network has a way to, in the order given. Never one that
/// means this computer or many, or that is good for the nearest cable alone.
fn pick(found: Vec<IpAddr>, has_way: impl Fn(IpAddr) -> bool) -> Vec<IpAddr> {
    let mut picked: Vec<IpAddr> = Vec::new();
    for a in found.into_iter().map(|a| a.to_canonical()) {
        let is_near = match a {
            IpAddr::V4(ip) => ip.is_link_local() || ip.is_broadcast(),
            IpAddr::V6(ip) => ip.is_unicast_link_local(),
        };
        let is_of_family = picked.iter().any(|p| p.is_ipv4() == a.is_ipv4());
        if !(a.is_loopback() || a.is_unspecified() || a.is_multicast() || is_near || is_of_family) && has_way(a) {
            picked.push(a);
        }
    }
    picked
}

/// One round with the server of the file, or with nobody where there is no one
/// to ask. `end`: how much of the round is left for those it gives to `ask`.
fn round(
    server: Option<&Server>,
    look_up: impl Fn(&str) -> Vec<IpAddr>,
    has_way: impl Fn(IpAddr) -> bool,
    ask: impl Fn(&Server, &[IpAddr], Instant) -> Answer,
    nobody: impl Fn(Instant) -> Answer,
) -> Answer {
    let end = Instant::now() + CLOCK.end;
    let Some(server) = server else { return nobody(end) };
    let is_looked_up = server.addresses.is_empty();
    let there = if is_looked_up {
        pick(look_up(&server.name), has_way)
    } else {
        server.addresses.iter().copied().filter(|a| has_way(*a)).collect()
    };
    if there.is_empty() {
        return nobody(end);
    }
    match ask(server, &there, end) {
        // The addresses of one name are one server, which may be away itself.
        Answer::NoInternet if is_looked_up => Answer::Unknown,
        answer => answer,
    }
}

fn ask_servers(server: &Server, there: &[IpAddr], end: Instant) -> Answer {
    let clock = Clock { end: end.saturating_duration_since(Instant::now()), ..CLOCK };
    round::ask(there, &clock, |whom, way, tell| {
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
}

/// Nobody's address answers only where the network catches everything.
fn ask_nobody(end: Instant) -> Answer {
    match question::plain((NOBODY, 80).into(), &NOBODY.to_string(), end, || {}) {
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
    let answer = round(server.as_ref(), |name| look_up(name, LOOKUP), has_way, ask_servers, ask_nobody);
    say(answer);
}

#[cfg(test)]
mod tests;
