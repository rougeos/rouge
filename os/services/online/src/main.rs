// SPDX-License-Identifier: GPL-3.0-only
//! rouge-online: what the network that the computer is on lets through
//! (os/services/online/README.md). One round of questions, one line on its
//! output, and it ends:
//!
//! - `online`: a server of ours answered
//! - `sign_in`, or `sign_in ADDRESS`: a stranger answered in the place of
//!   nobody, or of the server at ADDRESS
//! - `no_internet`: every address of ours that was asked is silent; or our name
//!   could not be looked up, and the root's name servers were not told either
//! - `unknown`: nothing that says more
//!
//! With `router` for its one argument it asks nobody: it says which cards
//! have a router that does not answer (router.rs).
//!
//! The servers are named in the file that is its one argument (server.rs), by
//! their addresses, or by a name alone that is then looked up (resolve.rs). Without the file it asks nobody's address alone, and says `sign_in` or `unknown`.
//!
//! What it reads is a stranger's. It reads one line of it, and looks at a
//! number there.

mod question;
mod resolve;
mod round;
mod router;
mod server;
mod tls;

use std::fmt;
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::path::Path;
use std::thread::Builder;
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
    // To this computer's own address the kernel goes out by that address.
    // An address that is good for the nearest cable alone is no way.
    from.is_ok_and(|from| from.ip() != to && match from.ip() {
        IpAddr::V4(ip) => !ip.is_link_local(),
        IpAddr::V6(ip) => !ip.is_unicast_link_local(),
    })
}

/// Whom to ask of what a name gave, which is a stranger's: one address of each
/// family that this network has a way to, IPv4 first: the resolver gives no
/// order, and more pages and tunnels are IPv4's. Never one that
/// means this computer or many, or that is good for the nearest cable alone.
fn pick(mut found: Vec<IpAddr>, has_way: impl Fn(IpAddr) -> bool) -> Vec<IpAddr> {
    let mut picked: Vec<IpAddr> = Vec::new();
    found.iter_mut().for_each(|a| *a = a.to_canonical());
    found.sort_by_key(IpAddr::is_ipv6);
    for a in found {
        let is_near = match a {
            IpAddr::V4(ip) => ip.is_link_local() || ip.is_broadcast() || ip.octets()[0] == 0,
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
/// to ask. One end for all of it: the look-up's, the questions' and nobody's.
fn round(
    server: Option<&Server>,
    look_up: impl Fn(&str, Instant) -> Option<Vec<IpAddr>>,
    root: impl FnOnce(Instant) -> bool + Send + 'static,
    has_way: impl Fn(IpAddr) -> bool,
    ask: impl Fn(&Server, &[IpAddr], Instant) -> Answer,
    nobody: impl Fn(Instant) -> Answer,
) -> Answer {
    let end = Instant::now() + CLOCK.end;
    let Some(server) = server else { return nobody(end) };
    let there = if server.addresses.is_empty() {
        match look_up(&server.name, end.min(Instant::now() + LOOKUP)) {
            Some(found) => pick(found, has_way),
            None => return without_names(end, root, nobody),
        }
    } else {
        server.addresses.iter().copied().filter(|a| has_way(*a)).collect()
    };
    if there.is_empty() {
        return nobody(end);
    }
    ask(server, &there, end)
}

/// Our name could not be looked up. Nobody's address finds a sign-in page as
/// ever. Beside it, to the same end, the network's name server is asked for the
/// root's: where that too goes unanswered, it is the line that is down, and
/// otherwise the fault may be our name's.
fn without_names(end: Instant, root: impl FnOnce(Instant) -> bool + Send + 'static, nobody: impl Fn(Instant) -> Answer) -> Answer {
    let root = Builder::new().spawn(move || root(end));
    match nobody(end) {
        // Not asked is not unanswered.
        Answer::Unknown if matches!(root.map(|r| r.join()), Ok(Ok(false))) => Answer::NoInternet,
        answer => answer,
    }
}

/// The clock of a round that has this long. A late start leaves the second
/// address its share.
fn clock(left: Duration) -> Clock {
    Clock { second: CLOCK.second.min(left / 2), end: left, ..CLOCK }
}

fn ask_servers(server: &Server, there: &[IpAddr], end: Instant) -> Answer {
    let clock = clock(end.saturating_duration_since(Instant::now()));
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
        Builder::new().spawn(question).is_ok()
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
    let socket = Path::new(resolve::SOCKET);
    let look_up = |name: &str, end| resolve::addresses(socket, name, end);
    let answer = round(server.as_ref(), look_up, move |end| resolve::root_answers(socket, end), has_way, ask_servers, ask_nobody);
    say(answer);
}

#[cfg(test)]
mod tests;
