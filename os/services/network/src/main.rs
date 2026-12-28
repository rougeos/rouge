// SPDX-License-Identifier: MIT
//! rouge-network: what the desktop, Settings and the setup of a new computer
//! speak to about networks (os/services/network/README.md). As its own user,
//! with no capability and no network of its own.
//!
//! - /run/rouge/network/state.json says how things are (file.rs).
//! - /run/rouge-network/socket takes the calls of com.rougeos.Network, one a
//!   connection, each on a thread of rouge-peer's.
//! - The main thread alone joins and leaves networks (network.rs). The two
//!   sides meet in hub.rs.

mod cable;
mod file;
/// Which account it is that has a number: as people's answers are kept.
#[path = "../../answers/src/folder.rs"]
mod folder;
mod hub;
mod manager;
mod messages;
mod network;
mod networkd;
mod online;
mod people;
mod screen;

use std::alloc::{GlobalAlloc, Layout, System};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use rouge_peer::{ReadError, Slots, read_message, state, write_message};

use file::StateFile;
use folder::Folders;
use hub::Hub;
use messages::{Call, End, Refused, Reply, Wish};
use people::People;
use screen::Who;

const FOLDER: &str = "/run/rouge/network";
const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// The longest that a caller waits: a little less than the 75 s and 15 s that
/// the interface promises. The main thread has shorter limits of its own.
const JOIN_TIME: Duration = Duration::from_secs(74);
const OTHER_TIME: Duration = Duration::from_secs(14);
/// An open list is sent again at most this often.
const EVERY: Duration = Duration::from_secs(1);
/// Connections per user ID and in all: 8 + 32 threads serve callers. With the
/// one that accepts and the main one that is 42; TasksMax= in the unit is a
/// little above that.
const PER_UID: usize = 8;
const TOTAL: usize = 32;

const NOT_ALLOWED: Reply = Reply::End(End::Refused(Refused::NotAllowed));

/// Memory that is overwritten before it is given back. A password passes
/// through several hands, the bus library's among them, and each of them
/// leaves copies behind.
struct Wiped;

// SAFETY: the system's own, but for the bytes of a block that is over.
unsafe impl GlobalAlloc for Wiped {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as the caller promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // SAFETY: the block is the caller's, of this size, and not used again.
        // The compiler does not leave this call out, as it may a plain write.
        unsafe {
            libc::explicit_bzero(block.cast(), layout.size());
            System.dealloc(block, layout);
        }
    }
    // One that grows is a new block, and the old one is given back: the
    // trait's own `realloc`.
}

#[global_allocator]
static MEMORY: Wiped = Wiped;

struct Service {
    hub: Arc<Hub>,
}

/// Is the other end closed? Waits for that at most `time`. One that only said
/// it will send no more is still there.
fn has_left(s: &UnixStream, time: Duration) -> bool {
    let mut p = libc::pollfd { fd: s.as_raw_fd(), events: 0, revents: 0 };
    // SAFETY: one pollfd, for a descriptor that is open.
    let n = unsafe { libc::poll(&mut p, 1, time.as_millis() as libc::c_int) };
    if n < 0 {
        std::thread::sleep(time); // a signal: not a reason to turn in circles
    }
    n > 0 && p.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
}

impl Service {
    /// The last reply, or None when nobody is left to hear it.
    /// `is_administrator` takes up to 2 s, and is asked only where it matters.
    fn answer(&self, s: &mut UnixStream, who: Who, is_administrator: &dyn Fn() -> bool) -> Option<Reply> {
        // Before anything is read: the silent connections of others would hold
        // their places for as long as a message may take.
        if !self.hub.may(who) {
            return Some(NOT_ALLOWED);
        }
        let message = match read_message(s, messages::CALL_MAX, READ_TIME) {
            Ok(message) => message,
            Err(ReadError::TooLong) => return Some(Reply::End(End::BadRequest)),
            Err(_) => return None,
        };
        let call = messages::parse(&message);
        drop(message);
        // And after it: the call may come long after the connection.
        if !self.hub.may(who) {
            return Some(NOT_ALLOWED);
        }
        let mut wish = match call {
            Err(end) => return Some(Reply::End(end)),
            Ok(Call::Look) => return self.look(s, who),
            Ok(Call::Do(wish)) => wish,
        };
        let read = Instant::now();
        // On this thread: nobody else waits for the answer.
        if let Wish::ListSaved { by_administrator } | Wish::Forget { by_administrator, .. } = &mut wish {
            *by_administrator = is_administrator();
        }
        let time = if matches!(wish, Wish::Join { .. } | Wish::JoinSaved { .. }) { JOIN_TIME } else { OTHER_TIME };
        self.hub.ask(who, wish, time.saturating_sub(read.elapsed()), &|time| has_left(s, time))
    }

    /// The networks near by, until the caller closes the connection, somebody
    /// else comes to the screen, or Wi-Fi goes.
    fn look(&self, s: &mut UnixStream, who: Who) -> Option<Reply> {
        let unavailable = |why| Some(Reply::End(End::Unavailable(why)));
        let uid = if let Who::Program(uid) = who { uid } else { 0 };
        let place = match self.hub.look(uid) {
            Ok(place) => place,
            Err(why) => return unavailable(why),
        };
        let mut sent = None;
        loop {
            let near = match place.now() {
                Ok(near) => near,
                Err(why) => return unavailable(why),
            };
            if sent.as_ref() != Some(&near) {
                write_message(s, near.text().as_bytes(), WRITE_TIME).ok()?;
                sent = Some(near);
            }
            if has_left(s, EVERY) {
                return None;
            }
            if !self.hub.may(who) {
                return Some(NOT_ALLOWED);
            }
        }
    }

    /// Everything a caller is told. The tests call this: they cannot make a
    /// `Caller`.
    fn attend(&self, s: &mut UnixStream, who: Who, is_administrator: &dyn Fn() -> bool) {
        let Some(reply) = self.answer(s, who, is_administrator) else { return };
        if reply == NOT_ALLOWED {
            // It costs a caller nothing: logged sparingly, so that nobody can
            // fill the journal.
            static N: AtomicU64 = AtomicU64::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            if n.is_multiple_of(1000) {
                rouge_peer::log!("rouge-network: {who:?}: not allowed ({} so far)", n + 1);
            }
        }
        let _ = write_message(s, reply.text().as_bytes(), WRITE_TIME);
    }
}

fn run() -> io::Result<()> {
    let listener = rouge_peer::listen_activated()?;
    let file = StateFile::new(Path::new(FOLDER))?;
    let people = People::new(state::state_dir()?, Folders::default());
    if !screen::is_loaded() {
        rouge_peer::log!("rouge-network: the login service's library is not there: only root can call");
    }
    let hub = Arc::new(Hub::new(screen::at_screen));
    let service = Service { hub: hub.clone() };
    std::thread::Builder::new().name("accept".into()).spawn(move || {
        let slots = Slots::new(PER_UID, TOTAL);
        let refusal = NOT_ALLOWED.text().into_bytes();
        let e = rouge_peer::serve(&listener, &slots, refusal, move |mut s, caller| {
            let who = Who::of(&caller);
            // Root is asked nothing: that call is for people alone.
            service.attend(&mut s, who, &|| who == Who::Root || caller.is_administrator());
        });
        rouge_peer::log!("rouge-network: accepting: {e}");
        std::process::exit(1);
    })?;
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(network::run(&hub, file, people))
}

fn main() {
    let ended = run();
    rouge_peer::log!("rouge-network: {}", ended.err().map_or("ended".into(), |e| e.to_string()));
    std::process::exit(1);
}

#[cfg(test)]
mod tests;
