//! rouge-apps: what the App Store knows about apps (os/docs/apps-service.md).
//! A user unit, started by its socket. This half changes nothing for an
//! app: List, Look, Access and Refresh.
//!
//! It serves the person's own unsandboxed programs and nobody else.
//! Varlink, one call per connection. The accept path is rouge_peer::serve:
//! the caller is checked and takes a slot before anything of it is read. This
//! process reads the call and sends the answer; what is between them is done
//! by a process of its own for each call (worker.rs). What an app gets on
//! this computer is asked of a unit beside this one (rules.rs).

mod apps;
mod failure;
mod flatpak;
mod landlock;
mod names;
mod permissions;
mod refresh;
mod rules;
mod sources;
#[cfg(test)]
mod tests;
mod wire;
mod worker;

use apps::Apps;
use refresh::Refreshes;
use rouge_peer::{read_message, write_message, Caller, Slots};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use wire::{BadCall, Call, Reason, Step};
use worker::{Limits, Said, Worker};

const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Only one person calls: as many connections for them as in all.
const CONNECTIONS: usize = 8;
/// A caller of `Refresh` with `more` hears something at least every ten
/// seconds: this, the second below and the write are less.
const REPEAT: Duration = Duration::from_secs(7);

struct Service {
    worker: Arc<Worker>,
    refreshes: Arc<Refreshes>,
    /// Whose service this is.
    uid: u32,
    repeat: Duration,
}

/// A line for the first of a kind and one in a hundred after it: what a
/// caller can cause for nothing does not fill the journal.
fn sparingly(count: &AtomicU64, what: &str) {
    let n = count.fetch_add(1, Ordering::Relaxed);
    if n.is_multiple_of(100) {
        eprintln!("rouge-apps: {what} ({} so far)", n + 1);
    }
}

impl Service {
    /// One checked caller holding a slot, on its own thread.
    fn handle(&self, mut s: UnixStream, c: Caller) {
        static REFUSED: AtomicU64 = AtomicU64::new(0);
        if !(c.is_user_unsandboxed() && c.uid() == self.uid) {
            sparingly(&REFUSED, &format!("uid {} ({}) refused", c.uid(), c.class()));
            let _ = write_message(&mut s, &wire::error(wire::INTERFACE, Reason::NotAllowed), WRITE_TIME);
            return;
        }
        self.answer(&mut s);
    }

    /// Reads a call and answers it.
    fn answer(&self, s: &mut UnixStream) {
        static UNREAD: AtomicU64 = AtomicU64::new(0);
        static BAD: AtomicU64 = AtomicU64::new(0);
        let message = match read_message(s, wire::CALL_MAX, READ_TIME) {
            Ok(m) => m,
            Err(e) => return sparingly(&UNREAD, &format!("no call ({e:?})")),
        };
        let (name, call) = wire::parse(&message);
        let result = match call {
            Ok(Call::Refresh { source, more }) => return self.refresh(s, name, source, more),
            Ok(call) => match self.worker.answer(&call, &|_| {}) {
                Said::Answer(answer) => Ok(answer.into_bytes()),
                Said::Failed(reason) => Err(reason),
                Said::Fetched(_) | Said::Done(_) => Err(Reason::Failed),
            },
            Err(BadCall::Malformed) => {
                sparingly(&BAD, "not a call");
                Err(Reason::BadRequest)
            }
            Err(BadCall::NoSuchInterface(interface)) => {
                sparingly(&BAD, "no such interface");
                Ok(wire::no_such_interface(&interface))
            }
            Err(BadCall::NoSuchMethod) => {
                sparingly(&BAD, "no such method");
                Ok(wire::no_such_method())
            }
        };
        let _ = write_message(s, &result.unwrap_or_else(|reason| wire::error(name, reason)), WRITE_TIME);
    }

    /// Starts or joins the refresh of a source, and follows it to its end or
    /// until the caller leaves. The refresh goes on without them.
    fn refresh(&self, s: &mut UnixStream, name: &str, source: String, more: bool) {
        // Known at once, whatever is being refreshed now.
        let is_known = sources::of_image(&self.worker.apps.folders).iter().any(|k| k.name == source);
        let started = if is_known { Ok(()) } else { Err(Reason::UnknownSource) }.and_then(|()| {
            let (worker, asked) = (self.worker.clone(), source.clone());
            let work = move |on_percent: &dyn Fn(u32)| match worker.answer(&Call::Refresh { source: asked, more }, on_percent) {
                Said::Done(changed) => Ok(changed),
                Said::Failed(reason) => Err(reason),
                Said::Fetched(_) | Said::Answer(_) => Err(Reason::Failed),
            };
            self.refreshes.join(&source, work).map_err(|e| {
                eprintln!("rouge-apps: Refresh {source}: {e}");
                Reason::Failed
            })
        });
        let job = match started {
            Ok(job) => job,
            Err(reason) => return drop(write_message(s, &wire::error(name, reason), WRITE_TIME)),
        };
        let (mut seen, mut sent) = (None, Instant::now());
        loop {
            let now = job.wait(seen, Duration::from_secs(1).min(self.repeat));
            if has_left(s) {
                return;
            }
            let is_due = seen != Some(now) || sent.elapsed() >= self.repeat;
            seen = Some(now);
            let (message, is_last) = match now {
                Err(reason) => (Err(reason), true),
                Ok(step @ Step::Done { .. }) => (wire::answer(&step, false), true),
                Ok(step) if more && is_due => (wire::answer(&step, true), false),
                Ok(_) => continue,
            };
            sent = Instant::now();
            let message = message.unwrap_or_else(|reason| wire::error(name, reason));
            if write_message(s, &message, WRITE_TIME).is_err() || is_last {
                return;
            }
        }
    }
}

/// Whether the other end is closed. One that only said it will send no more
/// is still there.
fn has_left(s: &UnixStream) -> bool {
    let mut p = libc::pollfd { fd: s.as_raw_fd(), events: 0, revents: 0 };
    // SAFETY: one pollfd, for a descriptor that is open; it does not wait.
    unsafe { libc::poll(&mut p, 1, 0) > 0 && p.revents & (libc::POLLHUP | libc::POLLERR) != 0 }
}

fn die(what: &str, e: impl std::fmt::Display) -> ! {
    eprintln!("rouge-apps: {what}: {e}");
    std::process::exit(1)
}

fn main() {
    let folder = |variable: &str| {
        let folder = std::env::var_os(variable).map(PathBuf::from).filter(|p| p.is_absolute());
        folder.unwrap_or_else(|| die(variable, "it does not name a folder"))
    };
    let uid = std::fs::metadata("/proc/self").unwrap_or_else(|e| die("/proc/self", e)).uid();
    match std::env::args().nth(1).as_deref() {
        Some("--answer") => return worker::work().unwrap_or_else(|e| die("a worker", e)),
        Some("--rules") => return rules::work(uid, &folder("FLATPAK_USER_DIR")).unwrap_or_else(|e| die("rules", e)),
        _ => {}
    }
    let listener = rouge_peer::listen_activated().unwrap_or_else(|e| die("the socket", e));
    let (account, session) = (folder("FLATPAK_USER_DIR"), folder("XDG_RUNTIME_DIR"));
    let program = std::env::current_exe().unwrap_or_else(|e| die("this program", e));
    let s = Duration::from_secs;
    let worker = Worker {
        program,
        apps: Apps::of_account(account, session.join("rouge-apps/rules")),
        // The page promises an answer to Look within 30 seconds, and the end
        // of a refresh two minutes after the source's last word.
        one: Limits { silence: s(28), total: s(28) },
        refresh: Limits { silence: s(120), total: s(3600) },
    };
    let service = Service { worker: Arc::new(worker), refreshes: Arc::default(), uid, repeat: REPEAT };
    let e = rouge_peer::serve(&listener, &Slots::new(CONNECTIONS, CONNECTIONS), wire::error(wire::INTERFACE, Reason::NotAllowed), move |s, c| service.handle(s, c));
    die("accepting; stopping", e)
}
