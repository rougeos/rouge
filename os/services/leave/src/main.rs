//! rouge-leave: one call to sign out, restart or shut down, for the person
//! at the screen (os/services/leave/README.md). Socket-activated, as its own
//! user, with no capability. It speaks Varlink on /run/rouge-leave/socket,
//! one call per connection, asked with `more`:
//!
//!   com.rougeos.Leave.SignOut()
//!   com.rougeos.Leave.Restart()
//!   com.rougeos.Leave.ShutDown()
//!
//! With someone else signed in, the last two do nothing: they take an
//! administrator (D422), whom it cannot ask yet.
//!
//! It answers at once that it has begun, or why it has not. After "begun"
//! the call stays open. When all goes well the caller ends with its session
//! and no second reply is ever sent; when it does not, `Failed` comes, at
//! the latest after `SIGN_OUT_TIME` or `STOP_TIME`, so nobody stays in
//! front of a covered screen.
//!
//! It does nothing itself: a restart is the login service's, a sign-out the
//! account service's, begun by a unit that this user may start. Both rights
//! are given to it by the base (os/files/leave-rights), not by this service.

mod login;
mod messages;
mod rule;

use login::{Fault, Login, NotTaken};
use messages::{Answer, Call, How, Reason, BEGUN, CALL_MAX};
use rouge_peer::{read_message, write_message, Caller, ReadError, Slots};
use rule::Decision;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// For everything the login service is asked before the order, together.
const ASK_TIME: Duration = Duration::from_secs(10);
/// A sign-out's: 20 s to reach an account service that is starting again,
/// 10 s for the first order to the person's programs, 15 s until the last
/// of them is ended by force.
const SIGN_OUT_TIME: Duration = Duration::from_secs(45);
/// A restart's: programs may delay it for 5 s, and then this service is
/// among the first to be stopped.
const STOP_TIME: Duration = Duration::from_secs(10);
/// Between the end of the sign-out's unit and that of the caller.
const LAST_MOMENT: Duration = Duration::from_secs(1);
/// Per user ID and in all (root apart): 4 + 16 threads serve callers, made
/// at the start, and one accepts. Each may have one program running for it,
/// so there are never more than 41, which is TasksMax= in the unit.
const PER_UID: usize = 4;
const TOTAL: usize = 16;

/// What it works with; other programs and times in the tests.
struct Service {
    login: Login,
    systemctl: PathBuf,
    busctl: PathBuf,
    ask_time: Duration,
    sign_out_time: Duration,
    stop_time: Duration,
}

/// Is the other end closed? Waits for that at most `time`.
fn is_gone(s: &UnixStream, time: Duration) -> bool {
    let mut p = libc::pollfd { fd: s.as_raw_fd(), events: 0, revents: 0 };
    // SAFETY: one pollfd of ours.
    let n = unsafe { libc::poll(&mut p, 1, time.as_millis() as libc::c_int) };
    if n < 0 {
        std::thread::sleep(time); // a signal: not a reason to turn in circles
    }
    n > 0 && p.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
}

fn kill(mut c: Child) {
    let _ = c.kill();
    let _ = c.wait();
}

/// The account service's rule for a name (os/accounts/src/util.rs). The name
/// comes from the login service and goes into a unit's name.
fn is_account_name(n: &str) -> bool {
    let b = n.as_bytes();
    (1..=31).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0] == b'_')
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-'))
}

impl Service {
    /// Is `uid` the person at the screen? The answer to them if not.
    fn check(&self, uid: u32, until: Instant) -> Result<(), Answer> {
        match self.login.at_the_screen(until) {
            Ok(Some(u)) if u == uid => Ok(()),
            Ok(_) => Err(Answer::NotAllowed {}),
            Err(e) => Err(unknown(e)),
        }
    }

    /// The last reply to a person's program, or None when there is nobody
    /// left to tell.
    fn serve(&self, s: &mut UnixStream, uid: u32) -> Option<Answer> {
        // Before anything is read: the silent connections of others would
        // otherwise hold every slot for as long as a message may take.
        let until = Instant::now() + self.ask_time;
        if let Err(a) = self.check(uid, until) {
            return Some(a);
        }
        let reading = Instant::now();
        let message = match read_message(s, CALL_MAX, READ_TIME) {
            Ok(m) => m,
            // Said: a connection closed without a word means "try again".
            Err(ReadError::TooLong) => return Some(Answer::BadRequest {}),
            Err(_) => return None,
        };
        // The caller's time is not the login service's.
        let until = until + reading.elapsed();
        let call = match messages::parse(&message) {
            Ok(c) => c,
            Err(a) => return Some(a),
        };
        eprintln!("rouge-leave: uid {uid}: {call:?}");
        // And after it: a caller may send it long after it connected.
        if let Err(a) = self.check(uid, until) {
            return Some(a);
        }
        match call {
            Call::SignOut => self.sign_out(s, uid, until),
            Call::Stop(how) => self.stop(s, uid, how, until),
        }
    }

    fn sign_out(&self, s: &mut UnixStream, uid: u32, until: Instant) -> Option<Answer> {
        let name = match self.login.name(uid, until) {
            Ok(n) if is_account_name(&n) => n,
            Ok(_) => return Some(unknown(Fault::new(format!("uid {uid} has a name no account has")))),
            Err(e) => return Some(unknown(e)),
        };
        // It ends when the unit does, with the unit's result. The unit goes
        // on without it, and without this service.
        let started = Command::new(&self.systemctl)
            .args(["--no-ask-password", "start", &format!("rouge-leave-signout@{name}.service")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn();
        let mut unit = match started {
            Ok(c) => c,
            Err(e) => {
                eprintln!("rouge-leave: systemctl: {e}");
                return Some(Answer::Failed { reason: Reason::Refused });
            }
        };
        let last = Instant::now() + self.sign_out_time;
        if write_message(s, BEGUN, WRITE_TIME).is_err() {
            kill(unit);
            return None;
        }
        loop {
            if is_gone(s, Duration::from_millis(100)) {
                kill(unit);
                return None;
            }
            match unit.try_wait() {
                Ok(Some(st)) if st.success() => {
                    if is_gone(s, LAST_MOMENT) {
                        return None;
                    }
                    return Some(Answer::Failed { reason: Reason::StillSignedIn });
                }
                Ok(Some(_)) => return Some(Answer::Failed { reason: Reason::SignOutFailed }),
                Err(e) => {
                    eprintln!("rouge-leave: systemctl: {e}");
                    kill(unit);
                    return Some(Answer::Failed { reason: Reason::SignOutFailed });
                }
                Ok(None) if Instant::now() >= last => {
                    kill(unit);
                    return Some(Answer::Failed { reason: Reason::NotYet });
                }
                Ok(None) => {}
            }
        }
    }

    fn stop(&self, s: &mut UnixStream, uid: u32, how: How, until: Instant) -> Option<Answer> {
        // Twice: a line of the system's that came between the look and the
        // order is then seen, and named.
        for _ in 0..2 {
            let (blockers, signed_in) = match self.login.blockers(until).and_then(|b| Ok((b, self.login.signed_in(uid, until)?))) {
                Ok(both) => both,
                Err(e) => return Some(unknown(e)),
            };
            // The caller was at the screen a moment ago: a list without
            // them is not one to read "nobody else" from.
            if !signed_in.iter().any(|p| p.uid == uid) {
                return Some(unknown(Fault::new(format!("uid {uid} is not among those signed in"))));
            }
            let past_lines = match rule::decide(uid, blockers, &signed_in) {
                Decision::No(a) => return Some(a),
                Decision::Go { past_lines } => past_lines,
            };
            match self.login.stop(how, past_lines) {
                Ok(()) => {
                    eprintln!("rouge-leave: uid {uid}: {how:?} is taken{}", if past_lines { ", past the lines of people's programs" } else { "" });
                    if write_message(s, BEGUN, WRITE_TIME).is_err() {
                        return None;
                    }
                    return self.watch_the_stop(s);
                }
                Err(NotTaken::Held) => {}
                Err(NotTaken::Refused(e)) => {
                    eprintln!("rouge-leave: {how:?}: {e}");
                    return Some(Answer::Failed { reason: Reason::Refused });
                }
                Err(NotTaken::MayBe(e)) => {
                    eprintln!("rouge-leave: {e}");
                    return Some(Answer::Failed { reason: Reason::NotYet });
                }
            }
        }
        eprintln!("rouge-leave: {how:?}: held by a line that could not be read");
        Some(Answer::Failed { reason: Reason::Refused })
    }

    /// Until the caller is gone, or the login service has taken it back, or
    /// the time is over. This service ending first is the good way out.
    fn watch_the_stop(&self, s: &UnixStream) -> Option<Answer> {
        let last = Instant::now() + self.stop_time;
        let left = |most: Duration| most.min(last.saturating_duration_since(Instant::now()));
        let mut seen = false;
        while Instant::now() < last {
            match self.is_preparing(left(Duration::from_secs(2))) {
                Some(true) => seen = true,
                // Only after it was seen to prepare: a "no" alone may be
                // from before, or from a login service that started again.
                Some(false) if seen => return Some(Answer::Failed { reason: Reason::TakenBack }),
                _ => {}
            }
            if is_gone(s, left(Duration::from_millis(500))) {
                return None;
            }
        }
        Some(Answer::Failed { reason: Reason::NotYet })
    }

    /// Does the login service say that the computer is about to stop? None:
    /// it did not say within `time`, as when the bus has already stopped.
    /// (Its Varlink socket does not tell.)
    fn is_preparing(&self, time: Duration) -> Option<bool> {
        let mut c = Command::new(&self.busctl)
            .args(["--timeout=1", "get-property", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "PreparingForShutdown"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let last = Instant::now() + time;
        while matches!(c.try_wait(), Ok(None)) && Instant::now() < last {
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = c.kill(); // no effect on one that has ended
        match c.wait_with_output().ok()?.stdout.as_slice() {
            b"b true\n" => Some(true),
            b"b false\n" => Some(false),
            _ => None,
        }
    }

    /// One checked caller holding a slot, on its own thread.
    fn handle(&self, mut s: UnixStream, c: &Caller) {
        // A sandboxed app shares its person's slots: it holds one for the
        // moment of the check, and nothing of it is read.
        let answer = if c.is_user_unsandboxed() { self.serve(&mut s, c.uid()) } else { Some(Answer::NotAllowed {}) };
        if let Some(a) = answer {
            // Not the texts of others: which answer, and the reason.
            match &a {
                Answer::Failed { reason } => eprintln!("rouge-leave: uid {}: failed: {reason:?}", c.uid()),
                Answer::Held { .. } => eprintln!("rouge-leave: uid {}: held by the system", c.uid()),
                Answer::AdministratorNeeded { .. } => eprintln!("rouge-leave: uid {}: others are signed in", c.uid()),
                _ => {}
            }
            let _ = write_message(&mut s, &a.bytes(), WRITE_TIME);
        }
    }
}

fn unknown(e: Fault) -> Answer {
    eprintln!("rouge-leave: {}", e.why);
    Answer::Failed { reason: Reason::Unknown }
}

fn main() {
    let die = |what: &str, e: std::io::Error| -> ! {
        eprintln!("rouge-leave: {what}: {e}");
        std::process::exit(1)
    };
    let l = rouge_peer::listen_activated().unwrap_or_else(|e| die("the socket", e));
    let svc = Service {
        login: Login { socket: "/run/systemd/io.systemd.Login".into() },
        systemctl: "/usr/bin/systemctl".into(),
        busctl: "/usr/bin/busctl".into(),
        ask_time: ASK_TIME,
        sign_out_time: SIGN_OUT_TIME,
        stop_time: STOP_TIME,
    };
    let slots = Slots::new(PER_UID, TOTAL);
    eprintln!("rouge-leave: ready");
    let e = rouge_peer::serve(&l, &slots, Answer::NotAllowed {}.bytes(), move |s, c| svc.handle(s, &c));
    die("accepting; stopping", e)
}

#[cfg(test)]
mod tests;
