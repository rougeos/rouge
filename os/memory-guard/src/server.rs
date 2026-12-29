//! The socket the desktop uses: Varlink, com.rougeos.MemoryGuard, read and
//! written by the service's one loop without ever waiting.
//!
//! - `Watch` (with `more`): what is paused, at once and at each change. A
//!   connection that watches takes no other call.
//! - `End(id)`: end one of the caller's own paused units.
//! - `Resume()`: go on.
//! - `Release(uid)`: the account service's: that person is signing out. On a
//!   socket of its own, `memory-accounts`, which takes nothing else.

use crate::cgroups::Unit;
use crate::names;
use crate::rule::MIB;
use crate::session::{self, Who};
use serde_json::{json, Value};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::time::Duration;

const PREFIX: &str = "com.rougeos.MemoryGuard.";
/// Connections a session holds at once (one to watch, one for orders), and
/// in all.
const PER_SESSION: usize = 2;
const MOST: usize = 32;
/// The longest a call is; a real one is under 100 bytes.
const CALL_MAX: usize = 1024;
/// What a connection that does not read is left with before it is closed.
const UNREAD_MAX: usize = 1 << 20;
/// The longest a call takes to arrive, from its first byte.
const ARRIVE: Duration = Duration::from_secs(10);

#[derive(Debug, PartialEq, Eq)]
pub enum Call {
    Watch { more: bool },
    End(u64),
    Resume,
    Release(u32),
    /// The units of the caller's that have no window.
    Windowless(Vec<String>),
}
/// The most names of one `Windowless`.
const WINDOWLESS_MAX: usize = 16;

pub fn parse(message: &[u8]) -> Option<Call> {
    let v: Value = serde_json::from_slice(message).ok()?;
    let number = |name: &str| v.get("parameters")?.get(name)?.as_u64();
    match v.get("method")?.as_str()?.strip_prefix(PREFIX)? {
        "Watch" => Some(Call::Watch { more: v.get("more").and_then(Value::as_bool).unwrap_or(false) }),
        "End" => number("id").map(Call::End),
        "Resume" => Some(Call::Resume),
        "Windowless" => {
            let units = v.get("parameters")?.get("units")?.as_array()?;
            let names: Option<Vec<String>> = units.iter().map(|u| u.as_str().map(String::from)).collect();
            names.filter(|n| n.len() <= WINDOWLESS_MAX).map(Call::Windowless)
        }
        "Release" => number("uid").and_then(|u| u32::try_from(u).ok()).map(Call::Release),
        _ => None,
    }
}

/// Sizes are told in whole MiB, so that a watcher is not woken for a few
/// pages.
fn whole_mib(bytes: u64) -> u64 {
    bytes / MIB * MIB
}

/// What `uid` is told: its own paused units, largest first, and everybody
/// else's as one line with a size.
/// `enough` is false when pausing does not free enough: what is paused gives
/// no memory back, and only ending helps.
pub fn state(paused: bool, units: &[Unit], uid: u32, enough: bool) -> Value {
    let mut list: Vec<Value> = units
        .iter()
        .filter(|u| u.uid == uid)
        .map(|u| {
            let name = u.name();
            json!({"id": u.id, "app": names::app_id(name), "name": name, "kind": names::kind(name).word(), "bytes": whole_mib(u.bytes), "yours": true})
        })
        .collect();
    let others: u64 = units.iter().filter(|u| u.uid != uid).map(|u| u.bytes).sum();
    if units.iter().any(|u| u.uid != uid) {
        list.push(json!({"id": 0, "app": null, "name": null, "kind": "others", "bytes": whole_mib(others), "yours": false}));
    }
    // Also while an order's outcome is waited for.
    json!({"paused": paused || !units.is_empty(), "units": list, "enough": enough})
}

pub fn error(name: &str) -> Value {
    json!({"error": format!("{PREFIX}{name}"), "parameters": {}})
}

pub struct Connection {
    /// Its own for as long as the service runs.
    pub id: u64,
    stream: UnixStream,
    pub who: Who,
    watching: bool,
    /// What it said last with `Windowless`.
    windowless: Vec<String>,
    sent: Option<Value>,
    input: Vec<u8>,
    since: Duration,
    output: Vec<u8>,
    dead: bool,
}

impl Connection {
    pub fn send(&mut self, message: &Value) {
        self.output.extend_from_slice(message.to_string().as_bytes());
        self.output.push(0);
        self.flush();
    }

    fn flush(&mut self) {
        while !self.output.is_empty() {
            match self.stream.write(&self.output) {
                Ok(n) if n > 0 => {
                    self.output.drain(..n);
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                _ => self.dead = true,
            }
            if self.dead {
                return;
            }
        }
        self.dead |= self.output.len() > UNREAD_MAX;
    }

    /// The next whole call that has arrived.
    fn next(&mut self, at: Duration) -> Option<Vec<u8>> {
        let end = self.input.iter().position(|b| *b == 0)?;
        let message = self.input.drain(..=end).take(end).collect();
        self.since = at;
        Some(message)
    }

    fn read(&mut self, at: Duration) {
        let mut buf = [0; CALL_MAX];
        match self.stream.read(&mut buf) {
            Ok(0) => self.dead = true,
            Ok(n) => {
                if self.input.is_empty() {
                    self.since = at;
                }
                self.input.extend_from_slice(&buf[..n]);
                self.dead |= self.input.len() > 2 * CALL_MAX;
            }
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => {}
            Err(_) => self.dead = true,
        }
    }
}

/// Callers taken from a socket at one serve: the loop has other things to
/// do. Half the queue (the socket unit's Backlog=).
const AT_ONCE: usize = 64;
/// How long the desktop's socket is not looked at after `TOO_MANY` were
/// turned away in one go. The loop goes before other programs, so one that
/// connects without end must not keep it awake.
const TOO_MANY: usize = 8;
const SHUT: Duration = Duration::from_millis(50);

pub struct Server {
    /// The desktop's socket, open to every local process.
    listener: UnixListener,
    /// Root's own, for the account service: nothing from outside stands in
    /// front of a sign-out there.
    accounts: UnixListener,
    pub connections: Vec<Connection>,
    refused: u64,
    /// Connections taken so far.
    taken: u64,
    /// The desktop's socket is left alone until then.
    shut_until: Duration,
}

impl Server {
    pub fn new(listener: UnixListener, accounts: UnixListener) -> io::Result<Server> {
        listener.set_nonblocking(true)?;
        accounts.set_nonblocking(true)?;
        Ok(Server { listener, accounts, connections: Vec::new(), refused: 0, taken: 0, shut_until: Duration::ZERO })
    }

    pub fn poll_fds(&self, at: Duration, fds: &mut Vec<libc::pollfd>) {
        if at >= self.shut_until {
            fds.push(crate::sys::pollfd(&self.listener, libc::POLLIN));
        }
        fds.push(crate::sys::pollfd(&self.accounts, libc::POLLIN));
        for c in self.connections.iter().filter(|c| !c.dead) {
            let out = if c.output.is_empty() { 0 } else { libc::POLLOUT };
            fds.push(libc::pollfd { fd: c.stream.as_raw_fd(), events: libc::POLLIN | out, revents: 0 });
        }
    }

    /// How long until a socket that is left alone is looked at again.
    pub fn shut_for(&self, at: Duration) -> Option<Duration> {
        self.shut_until.checked_sub(at).filter(|d| !d.is_zero())
    }

    /// Take what has come and send what waits; the calls, each with the
    /// index of its connection. `who` is told whether the connection came on
    /// the account service's socket.
    pub fn serve(&mut self, at: Duration, who: impl Fn(&UnixStream, bool) -> Option<Who>) -> Vec<(usize, Option<Call>)> {
        self.connections.retain(|c| !c.dead);
        let mut calls = Vec::new();
        // What is there is read first: a session that closed a connection
        // and opened another has room for it.
        let old = self.connections.len();
        self.take(0, at, &mut calls);
        for accounts in [true, false] {
            if !accounts && at < self.shut_until {
                continue;
            }
            let mut turned_away = 0;
            for _ in 0..AT_ONCE {
                let listener = if accounts { &self.accounts } else { &self.listener };
                let Ok((stream, _)) = listener.accept() else { break };
                turned_away += usize::from(!self.add(stream, &|s| who(s, accounts)));
            }
            if !accounts && turned_away >= TOO_MANY {
                self.shut_until = at + SHUT;
            }
        }
        self.take(old, at, &mut calls);
        calls
    }

    /// Read and write the connections from `from` on.
    fn take(&mut self, from: usize, at: Duration, calls: &mut Vec<(usize, Option<Call>)>) {
        for (i, c) in self.connections.iter_mut().enumerate().skip(from) {
            c.flush();
            c.read(at);
            while let Some(message) = c.next(at) {
                let call = parse(&message);
                if c.watching {
                    // The one thing a watching connection may still say.
                    if let Some(Call::Windowless(units)) = call {
                        c.windowless = units;
                        continue;
                    }
                    c.dead = true;
                    break;
                }
                c.watching = matches!(call, Some(Call::Watch { more: true }));
                calls.push((i, call));
            }
            c.dead |= !c.input.is_empty() && at.saturating_sub(c.since) > ARRIVE;
        }
    }

    /// Whether the caller was let in.
    fn add(&mut self, stream: UnixStream, who: &impl Fn(&UnixStream) -> Option<Who>) -> bool {
        let Some(who) = who(&stream) else {
            // Said for the first and one in a hundred: nobody fills the journal.
            if self.refused % 100 == 0 {
                rouge_peer::log!("a caller was refused ({} so far)", self.refused + 1);
            }
            self.refused += 1;
            return false;
        };
        let accounts = who == Who::Accounts;
        // Each socket's connections are counted apart. A session holds two;
        // the account service one for each sign-out under way.
        let open = self.connections.iter().filter(|c| !c.dead && (c.who == Who::Accounts) == accounts);
        let same = open.clone().filter(|c| !accounts && c.who == who).count();
        if same >= PER_SESSION || open.count() >= MOST || stream.set_nonblocking(true).is_err() {
            return false;
        }
        self.connections.push(Connection { id: { self.taken += 1; self.taken }, stream, who, watching: false, windowless: Vec::new(), sent: None, input: Vec::new(), since: Duration::ZERO, output: Vec::new(), dead: false });
        true
    }

    /// An answer that waited, to the connection it is for, if that is there.
    pub fn answer(&mut self, id: u64, message: &Value) {
        if let Some(c) = self.connections.iter_mut().find(|c| c.id == id) {
            c.send(message);
        }
    }

    /// A person is signing out: theirs are closed.
    pub fn close(&mut self, uid: u32) {
        for c in self.connections.iter_mut() {
            c.dead |= matches!(c.who, Who::Person { uid: of, .. } if of == uid);
        }
    }

    /// The people whose desktop watches.
    pub fn watchers(&self) -> Vec<u32> {
        let of = |c: &Connection| match c.who {
            Who::Person { uid, .. } if c.watching && !c.dead => Some(uid),
            _ => None,
        };
        self.connections.iter().filter_map(of).collect()
    }

    /// What each watching desktop says has no window.
    pub fn windowless(&self) -> Vec<(u32, Vec<String>)> {
        let of = |c: &Connection| match c.who {
            Who::Person { uid, .. } if c.watching && !c.dead => Some((uid, c.windowless.clone())),
            _ => None,
        };
        self.connections.iter().filter_map(of).collect()
    }

    /// Tell each watcher what changed for them. One that has not read the
    /// last word yet is told the newest once it has.
    pub fn publish(&mut self, paused: bool, units: &[Unit], enough: bool) {
        for c in self.connections.iter_mut().filter(|c| c.watching) {
            let Who::Person { uid, .. } = c.who else { continue };
            if !c.output.is_empty() {
                continue;
            }
            let now = state(paused, units, uid, enough);
            if c.sent.as_ref() != Some(&now) {
                c.send(&json!({"parameters": now, "continues": true}));
                c.sent = Some(now);
            }
        }
    }
}

pub fn who(stream: &UnixStream, accounts: bool) -> Option<Who> {
    let peer = session::Real::of(stream);
    if accounts {
        session::accounts(&peer, &session::control_group)
    } else {
        session::leader(&peer)
    }
}

#[cfg(test)]
mod tests;
