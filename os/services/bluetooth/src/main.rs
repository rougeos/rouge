// SPDX-License-Identifier: MIT
//! rouge-bluetooth: what the desktop, Settings and the setup of a new computer
//! speak to about Bluetooth (os/docs/bluetooth-service.md). As its own user,
//! with no capability and no network or Bluetooth socket of its own.
//!
//! - /run/rouge/bluetooth/state.json says how things are (file.rs).
//! - /run/rouge-bluetooth/socket takes the calls of com.rougeos.Bluetooth, one
//!   a connection, each on a thread of rouge-peer's.
//! - The main thread alone speaks to BlueZ (core.rs). The two sides meet in
//!   hub.rs.

mod bus;
mod core;
mod file;
// Which folder an account has now: the same code as the permissions' answers.
#[path = "../../answers/src/folder.rs"]
mod folder;
mod hub;
mod inputs;
mod messages;
mod model;
mod people;
mod screen;

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{RecvTimeoutError, sync_channel};
use std::time::{Duration, Instant};

use rouge_peer::{ReadError, Slots, read_message, write_message};

use folder::Folders;
use hub::{Hub, Order};
use messages::{Call, Fault, Refused, Unavailable, done, reply};
use screen::Who;

const FOLDER: &str = "/run/rouge/bluetooth";
const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// The longest that a caller waits: a little less than the interface promises
/// for Connect, and for any other call.
const CONNECT_TIME: Duration = Duration::from_secs(38);
const OTHER_TIME: Duration = Duration::from_secs(14);
/// A watched list is sent again at most this often, and looked at anew at
/// least this often.
const EVERY: Duration = Duration::from_millis(500);
/// Connections per user ID and in all: 8 + 32 threads serve callers. With the
/// one that accepts and the main one that is 42; TasksMax= in the unit is a
/// little above that.
const PER_UID: usize = 8;
const TOTAL: usize = 32;
/// The kernel's option that gives the peer's pidfd (asm-generic/socket.h).
const SO_PEERPIDFD: libc::c_int = 77;

const NOT_ALLOWED: Fault = Fault::Refused(Refused::NotAllowed);

/// Which process is at the other end, so that a session is its caller's alone:
/// the number of its pidfd in the kernel's file system for them, which no
/// other process gets until the computer starts again. None: not known.
fn process_of(s: &UnixStream) -> Option<u64> {
    let mut fd: libc::c_int = -1;
    let mut len = size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: an int of ours and its length; on success the kernel gives a new
    // descriptor, owned here.
    let fd = unsafe {
        if libc::getsockopt(s.as_raw_fd(), libc::SOL_SOCKET, SO_PEERPIDFD, (&raw mut fd).cast(), &mut len) != 0 || fd < 0 {
            return None;
        }
        OwnedFd::from_raw_fd(fd)
    };
    // SAFETY: fills one stat, for a descriptor that is open.
    unsafe {
        let mut st: libc::stat = std::mem::zeroed();
        (libc::fstat(fd.as_raw_fd(), &mut st) == 0).then_some(st.st_ino)
    }
}

/// Is the other end closed? Waits for that at most `time`.
fn has_left(s: &UnixStream, time: Duration) -> bool {
    let mut p = libc::pollfd { fd: s.as_raw_fd(), events: 0, revents: 0 };
    // SAFETY: one pollfd, for a descriptor that is open.
    let n = unsafe { libc::poll(&mut p, 1, time.as_millis() as libc::c_int) };
    if n < 0 {
        std::thread::sleep(time);
    }
    n > 0 && p.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
}

fn send(s: &mut UnixStream, text: &str) -> io::Result<()> {
    write_message(s, text.as_bytes(), WRITE_TIME).map_err(|_| io::ErrorKind::BrokenPipe.into())
}

struct Service {
    hub: Arc<Hub>,
}

impl Service {
    fn may(&self, who: Who) -> bool {
        screen::may(who, self.hub.told().screen.as_ref())
    }

    /// The last reply, or None when nobody is left to hear it.
    /// `is_administrator` takes up to 2 s, and is asked anew where it matters.
    fn answer(&self, s: &mut UnixStream, who: Who, is_administrator: &dyn Fn() -> bool) -> Option<String> {
        // Before anything is read: the silent connections of others would hold
        // their places for as long as a message may take.
        // A caller that the socket was started for waits for the first look.
        if self.hub.told().turn == 0 {
            self.hub.wait(0, READ_TIME);
        }
        if !self.may(who) {
            return Some(NOT_ALLOWED.text());
        }
        let message = match read_message(s, messages::CALL_MAX, READ_TIME) {
            Ok(message) => message,
            Err(ReadError::TooLong) => return Some(Fault::BadRequest.text()),
            Err(_) => return None,
        };
        // And after it: the call may come long after the connection.
        if !self.may(who) {
            return Some(NOT_ALLOWED.text());
        }
        let Some(from) = process_of(s) else { return Some(NOT_ALLOWED.text()) };
        match messages::parse(&message) {
            Err(fault) => Some(fault.text()),
            Ok(Call::Watch) => self.watch(s, who, is_administrator()),
            Ok(Call::Add) => self.add(s, who, from),
            Ok(call) => {
                let time = if matches!(call, Call::Connect { .. }) { CONNECT_TIME } else { OTHER_TIME };
                let (tell, told) = sync_channel(1);
                let by_administrator = matches!(call, Call::Forget { .. }) && is_administrator();
                if self.hub.orders.send(Order::Call { who, from, call, by_administrator, tell }).is_err() {
                    return Some(Fault::Unavailable(Unavailable::Failed).text());
                }
                Some(match told.recv_timeout(time) {
                    Ok(Ok(())) => done(),
                    Ok(Err(fault)) => fault.text(),
                    // Under way: it goes on, and Watch tells how it ended.
                    Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => Fault::NotKnown.text(),
                })
            }
        }
    }

    fn watch(&self, s: &mut UnixStream, who: Who, is_administrator: bool) -> Option<String> {
        // While it is open things are looked at by the clock, and the first
        // reply has had a look of its own.
        let (tell, told) = sync_channel(1);
        self.hub.orders.send(Order::Watching { tell }).ok()?;
        let end = match told.recv_timeout(OTHER_TIME) {
            Ok(()) => self.watched(s, who, is_administrator),
            Err(_) => Some(Fault::NotKnown.text()),
        };
        let _ = self.hub.orders.send(Order::Unwatched);
        end
    }

    fn watched(&self, s: &mut UnixStream, who: Who, is_administrator: bool) -> Option<String> {
        let mut sent = None;
        loop {
            let (turn, now) = {
                let told = self.hub.told();
                if !screen::may(who, told.screen.as_ref()) {
                    return Some(NOT_ALLOWED.text());
                }
                let list = if who.sees() == model::For::Setup { &told.setup } else { &told.person };
                (told.turn, list.clone().map(|list| screen::for_caller(list, who, is_administrator)))
            };
            let Some(now) = now else { return Some(Fault::Unavailable(Unavailable::NotRunning).text()) };
            if sent.as_ref() != Some(&now) {
                send(s, &reply(&now, true)).ok()?;
                sent = Some(now);
                if has_left(s, EVERY) {
                    return None;
                }
            } else {
                self.hub.wait(turn, EVERY);
                if has_left(s, Duration::ZERO) {
                    return None;
                }
            }
        }
    }

    fn add(&self, s: &mut UnixStream, who: Who, from: u64) -> Option<String> {
        let (tell, told) = sync_channel(1);
        self.hub.orders.send(Order::Add { who, from, tell }).ok()?;
        let session = match told.recv_timeout(OTHER_TIME) {
            Ok(Ok(session)) => session,
            Ok(Err(fault)) => return Some(fault.text()),
            Err(_) => return Some(Fault::NotKnown.text()),
        };
        let end = self.added(s, &session);
        // Whatever ended it: nothing stays under way for a caller that is gone.
        let _ = self.hub.orders.send(Order::Closed { session });
        end
    }

    fn added(&self, s: &mut UnixStream, session: &str) -> Option<String> {
        let mut sent = None;
        let mut at: Option<Instant> = None;
        loop {
            let (turn, now) = {
                let told = self.hub.told();
                (told.turn, told.add.clone().filter(|(of, _)| of == session).map(|(_, now)| now))
            };
            match now {
                Some(Ok(now)) if sent.as_ref() != Some(&now) => {
                    // At most twice a second, but a question at once.
                    let is_asked = now.pairing.as_ref().is_some_and(|p| p.question.is_some());
                    if is_asked || at.is_none_or(|t| t.elapsed() >= EVERY) {
                        send(s, &reply(&now, true)).ok()?;
                        (sent, at) = (Some(now), Some(Instant::now()));
                    }
                }
                Some(Err(fault)) => return Some(fault.text()),
                Some(Ok(_)) => {}
                None => return Some(Fault::NotKnown.text()),
            }
            self.hub.wait(turn, Duration::from_millis(100));
            if has_left(s, Duration::ZERO) {
                return None;
            }
        }
    }

    fn attend(&self, s: &mut UnixStream, who: Who, is_administrator: &dyn Fn() -> bool) {
        let Some(text) = self.answer(s, who, is_administrator) else { return };
        if text == NOT_ALLOWED.text() {
            // It costs a caller nothing: logged sparingly, so that nobody can
            // fill the journal.
            static N: AtomicU64 = AtomicU64::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            if n.is_multiple_of(1000) {
                rouge_peer::log!("rouge-bluetooth: {who:?}: not allowed ({} so far)", n + 1);
            }
        }
        let _ = send(s, &text);
    }
}

fn run() -> Result<(), String> {
    let listener = rouge_peer::listen_activated().map_err(|e| format!("the socket: {e}"))?;
    let state_dir = rouge_peer::state::state_dir().map_err(|e| format!("the state folder: {e}"))?;
    let (orders, orders_rx) = tokio::sync::mpsc::unbounded_channel();
    let hub = Arc::new(Hub::new(orders));
    let service = Service { hub: hub.clone() };
    std::thread::Builder::new()
        .name("accept".into())
        .spawn(move || {
            let slots = Slots::new(PER_UID, TOTAL);
            let refusal = NOT_ALLOWED.text().into_bytes();
            let e = rouge_peer::serve(&listener, &slots, refusal, move |mut s, caller| {
                let who = Who::of(&caller);
                service.attend(&mut s, who, &|| who == Who::Root || caller.is_administrator());
            });
            rouge_peer::log!("rouge-bluetooth: accepting: {e}");
            std::process::exit(1);
        })
        .map_err(|e| format!("a thread: {e}"))?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    tokio::task::LocalSet::new().block_on(&runtime, async move {
        let (tell, heard) = tokio::sync::mpsc::unbounded_channel();
        let bus = bus::Bus::new(tell).await?;
        core::run(bus, hub, Path::new(FOLDER), state_dir, Folders::default(), heard, orders_rx).await
    })
}

fn main() {
    let ended = run();
    rouge_peer::log!("rouge-bluetooth: {}", ended.err().unwrap_or_else(|| "ended".into()));
    std::process::exit(1);
}
