// SPDX-License-Identifier: MIT
//! rouge-disks: external disks, for the person at the screen
//! (os/services/disks/README.md). As its own user, with no capability and no
//! network. udisks does the mounting.
//!
//! - /run/rouge/disks/<user ID>/state.json says how things are (file.rs).
//! - /run/rouge-disks/disks takes the calls of com.rougeos.Disks, one a
//!   connection, each on a thread of rouge-peer's.
//! - The main thread alone decides and acts (disks.rs). The calls reach it
//!   through hub.rs.

mod asleep;
mod base;
mod bus;
mod device;
mod disks;
mod file;
mod hub;
mod messages;
mod real;
mod records;
mod view;
mod views;

use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use rouge_peer::{Caller, ReadError, Slots, log, read_message, write_message};

use disks::Disks;
use file::Files;
use hub::Hub;
use messages::{Refused, Reply, Wish};
use real::Real;

const FOLDER: &str = "/run/rouge/disks";
const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// What the interface promises for Open.
const OPEN_TIME: Duration = Duration::from_secs(30);
/// Connections per user ID and in all: 8 + 24 threads serve callers. An eject
/// holds one until the disk has written everything.
const PER_UID: usize = 8;
const TOTAL: usize = 24;
/// Threads that wait for disks: two for each that is listed would never be
/// needed, and past this one disk waits for another.
const FOR_DISKS: usize = 16;

/// Is the other end closed? One that only said it will send no more is still
/// there.
fn has_left(s: &UnixStream) -> bool {
    let mut p = libc::pollfd { fd: s.as_raw_fd(), events: 0, revents: 0 };
    // SAFETY: one pollfd, for a descriptor that is open.
    let n = unsafe { libc::poll(&mut p, 1, 0) };
    n > 0 && p.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
}

/// Everything a caller is told. `uid`: a person's program outside a sandbox;
/// None: anybody else.
fn attend(hub: &Hub, s: &mut UnixStream, uid: Option<u32>) {
    let Some(reply) = answer(hub, s, uid) else { return };
    let _ = write_message(s, reply.text().as_bytes(), WRITE_TIME);
}

/// None: nobody is left to hear it.
fn answer(hub: &Hub, s: &mut UnixStream, uid: Option<u32>) -> Option<Reply> {
    let Some(uid) = uid else {
        // It costs a caller nothing: logged sparingly, so that nobody can fill
        // the journal.
        static N: AtomicU64 = AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        if n.is_multiple_of(1000) {
            log!("rouge-disks: a caller that is not allowed ({} so far)", n + 1);
        }
        return Some(Reply::Refused(Refused::NotAllowed));
    };
    let message = match read_message(s, messages::CALL_MAX, READ_TIME) {
        Ok(message) => message,
        Err(ReadError::TooLong) => return Some(Reply::BadRequest),
        Err(_) => return None,
    };
    let wish = match messages::parse(&message) {
        Ok(wish) => wish,
        Err(reply) => return Some(reply),
    };
    // Whether they may is looked at once more, as things are then.
    let limit = matches!(wish, Wish::Open { .. }).then_some(OPEN_TIME);
    hub.ask(uid, wish, limit, &|| has_left(s))
}

/// The kernel says who calls. Root is no person.
fn person(caller: &Caller) -> Option<u32> {
    Some(caller.uid()).filter(|uid| caller.is_user_unsandboxed() && bus::PEOPLE.contains(uid))
}

fn run() -> Result<(), String> {
    let listener = rouge_peer::listen_activated().map_err(|e| e.to_string())?;
    // %b in the unit: this start of the computer. Eight digits tell it from the
    // others; the kernel's number of the disk comes after them.
    let boot = std::env::var("ROUGE_BOOT").ok().and_then(|b| Some(b.get(..8)?.to_owned())).filter(|b| b.bytes().all(|c| c.is_ascii_hexdigit())).ok_or("ROUGE_BOOT is not there")?;
    let files = Files::new(Path::new(FOLDER)).map_err(|e| format!("{FOLDER}: {e}"))?;
    let (hub, orders) = Hub::new();
    let accept = move || {
        let refusal = Reply::Refused(Refused::NotAllowed).text().into_bytes();
        let e = rouge_peer::serve(&listener, &Slots::new(PER_UID, TOTAL), refusal, move |mut s, caller| attend(&hub, &mut s, person(&caller)));
        log!("rouge-disks: accepting: {e}");
        std::process::exit(1);
    };
    std::thread::Builder::new().name("accept".into()).spawn(accept).map_err(|e| e.to_string())?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().max_blocking_threads(FOR_DISKS).build().map_err(|e| e.to_string())?;
    tokio::task::LocalSet::new().block_on(&runtime, async {
        Disks::new(Real::new(files, boot.clone()).await?, boot).run(orders).await;
        Ok(())
    })
}

fn main() {
    let ended = run();
    log!("rouge-disks: {}", ended.err().unwrap_or_else(|| "ended".into()));
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;

    /// What a caller that sends this is told, by a service that answers every
    /// order in the same way.
    fn told(uid: Option<u32>, sent: &[u8]) -> String {
        let (hub, mut orders) = Hub::new();
        std::thread::spawn(move || {
            while let Some(order) = orders.blocking_recv() {
                let _ = order.tell.send(Reply::NotOpened);
            }
        });
        let (mut ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(sent).unwrap();
        attend(&hub, &mut ours, uid);
        drop(ours);
        let mut reply = Vec::new();
        theirs.read_to_end(&mut reply).unwrap();
        assert_eq!(reply.pop(), Some(0));
        String::from_utf8(reply).unwrap()
    }

    #[test]
    fn what_a_caller_is_told() {
        let open = b"{\"method\":\"com.rougeos.Disks.Open\",\"parameters\":{\"volume\":\"a\"}}\0";
        assert_eq!(told(Some(1000), open), Reply::NotOpened.text());
        // Before anything of theirs is read.
        assert_eq!(told(None, b""), Reply::Refused(Refused::NotAllowed).text());
        assert_eq!(told(Some(1000), b"{}\0"), Reply::BadRequest.text());
        assert_eq!(told(Some(1000), &[b'a'; messages::CALL_MAX + 1]), Reply::BadRequest.text());
    }

    #[test]
    fn who_has_left() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        assert!(!has_left(&ours));
        theirs.shutdown(std::net::Shutdown::Write).unwrap();
        assert!(!has_left(&ours), "they still listen");
        drop(theirs);
        assert!(has_left(&ours));
    }
}
