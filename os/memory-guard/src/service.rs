//! The service's one loop.

use crate::cgroups::Tree;
use crate::guard::{self, Guard};
use crate::journal::{self, Journal};
use crate::manager::Teller;
use crate::read::Sources;
use crate::reclaim::Reclaim;
use crate::rule::{self, Event, Stall, Watch};
use crate::server::{self, Call, Server};
use crate::session::Who;
use crate::sys;
use serde_json::json;
use std::path::PathBuf;
use std::time::Duration;

/// The list of what is paused (the unit's RuntimeDirectory=, kept across
/// restarts).
const LIST: &str = "/run/rouge-memory/frozen";
/// After "go on", the limits are halved for this long.
const COOL: Duration = Duration::from_secs(60);
/// While paused: how often new units are looked for.
const SWEEP: Duration = Duration::from_millis(500);
/// How long a sign-out waits for the managers to have heard of the thaw
/// (the account service waits a second for the answer).
const RELEASE_WAIT: Duration = Duration::from_millis(600);

struct Pausing {
    guard: Guard<Teller>,
    server: Server,
    reclaim: Reclaim,
}

fn pausing() -> std::io::Result<Pausing> {
    let listener = rouge_peer::listen_activated()?;
    let mut teller = Teller::start()?;
    // What a run that crashed left frozen goes on first.
    guard::recover(&Tree::default(), &mut teller, &PathBuf::from(LIST));
    Ok(Pausing {
        guard: Guard::new(Tree::default(), teller, LIST.into()),
        server: Server::new(listener)?,
        reclaim: Reclaim::start()?,
    })
}

/// Thaw what the list holds: what the unit runs after the service stops,
/// however it stopped.
pub fn thaw() -> std::io::Result<()> {
    let list = PathBuf::from(LIST);
    if list.exists() {
        let mut teller = Teller::start()?;
        guard::recover(&Tree::default(), &mut teller, &list);
        teller.wait(Duration::from_secs(20));
    }
    Ok(())
}

/// Watch memory. `pause`: pause apps when it is short; otherwise only write
/// down when that would be, and touch nothing.
pub fn run(pause: bool) -> std::io::Result<()> {
    let mut p = if pause { Some(pausing()?) } else { None };
    sys::lock_memory();
    let sources = Sources::default();
    let tree = Tree::default();
    let trigger = sys::pressure_trigger().map_err(|e| eprintln!("no pressure trigger: {e}")).ok();
    let (mut stall, mut watch, mut journal) = (Stall::default(), Watch::default(), Journal::default());
    let (mut deaf_until, mut cool_until, mut swept) = (Duration::ZERO, Duration::ZERO, Duration::ZERO);
    let mut unread = false;
    let mut wait = Duration::ZERO;
    loop {
        let mut fds = Vec::new();
        if let Some(t) = trigger.as_ref().filter(|_| sys::now() >= deaf_until) {
            fds.push(sys::pollfd(t, libc::POLLPRI));
        }
        let triggers = fds.len();
        if let Some(p) = &p {
            p.server.poll_fds(&mut fds);
        }
        sys::poll(&mut fds, wait);
        let at = sys::now();
        // A trigger that fired is not listened to for a window: under
        // pressure the kernel would otherwise wake the loop without end.
        if fds[..triggers].iter().any(|f| f.revents != 0) {
            deaf_until = at + Duration::from_secs(2);
        }
        let (room, share) = match sources.reading() {
            Ok(r) => {
                unread = false;
                let room = rule::room(&r);
                wait = rule::interval(room);
                (room, stall.share(at, r.full_us))
            }
            Err(e) => {
                // Said once, until a look works again. Nothing is paused on
                // figures that could not be read.
                if !std::mem::replace(&mut unread, true) {
                    eprintln!("{e}");
                }
                wait = Duration::from_secs(10);
                (u64::MAX, 0.0)
            }
        };
        let Some(p) = &mut p else {
            if let Some(event) = watch.step(at, room, share) {
                if let Some(line) = journal.line(at, event, room, share, false, || journal::largest(&tree)) {
                    eprintln!("{line}");
                }
            }
            continue;
        };

        p.guard.tick(at);
        let mut over = false;
        for (i, call) in p.server.serve(at, server::who) {
            let who = p.server.connections[i].who.clone();
            let reply = match (who, call) {
                (Who::Person { uid, .. }, Some(Call::Watch { more })) => {
                    // A watcher is told by publish() below.
                    (!more).then(|| json!({"parameters": server::state(p.guard.paused(), &p.guard.units(), uid)}))
                }
                (Who::Person { uid, .. }, Some(Call::End(id))) => Some(match p.guard.end(uid, id) {
                    Ok(()) => {
                        over |= !p.guard.paused();
                        json!({"parameters": {}})
                    }
                    Err(guard::Refusal::Unknown) => server::error("NotFound"),
                    Err(guard::Refusal::NotYours) => server::error("NotAllowed"),
                    Err(guard::Refusal::Failed) => server::error("Failed"),
                }),
                (Who::Person { .. }, Some(Call::Resume)) => {
                    if p.guard.paused() {
                        p.reclaim.stop();
                        p.guard.resume();
                        cool_until = at + COOL;
                        over = true;
                    }
                    Some(json!({"parameters": {}}))
                }
                (Who::Accounts, Some(Call::Release(uid))) => {
                    let was = p.guard.paused();
                    p.guard.release(uid, at);
                    p.guard.manager.wait(RELEASE_WAIT);
                    over |= was && !p.guard.paused();
                    Some(json!({"parameters": {}}))
                }
                (_, None) => Some(server::error("InvalidCall")),
                _ => Some(server::error("NotAllowed")),
            };
            if let Some(reply) = reply {
                p.server.connections[i].send(&reply);
            }
        }

        if p.guard.paused() {
            if at.saturating_sub(swept) >= SWEEP {
                swept = at;
                p.guard.sweep(at);
                over |= !p.guard.paused();
            }
            wait = wait.min(SWEEP);
        } else if let Some(why) = rule::judge(room, share, at < cool_until) {
            // Before the pause: the sizes are of apps as they are.
            let line = journal.line(at, Event::Short(why), room, share, true, || journal::largest(&tree));
            if p.guard.pause(at) {
                swept = at;
                if let Some(line) = line {
                    eprintln!("{line}");
                }
                p.reclaim.push(p.guard.units());
            }
        }
        if over {
            p.reclaim.stop();
            if let Some(line) = journal.line(at, Event::Over, room, share, true, String::new) {
                eprintln!("{line}");
            }
        }
        let units = p.guard.units();
        p.server.publish(p.guard.paused(), &units);
    }
}
