//! rouge-leave: one call to sign out, restart or shut down, for the person
//! at the screen, or to restart or shut down for the sign-in screen while that
//! is in front (os/services/leave/README.md). Socket-activated, as its own
//! user, with no capability. It speaks Varlink on /run/rouge-leave/socket,
//! one call per connection, asked with `more`:
//!
//!   com.rougeos.Leave.SignOut()
//!   com.rougeos.Leave.Restart()
//!   com.rougeos.Leave.ShutDown()
//!   com.rougeos.Leave.Prepare(what)
//!
//! `Prepare` says whether one of the others may happen now, and orders
//! nothing. That one may then follow on the same connection.
//!
//! At the sign-in screen the leader of its session is answered, which is its
//! compositor, and no other program there.
//!
//! With someone else signed in, for the sign-in screen anybody, a restart and
//! a shutdown take an administrator (D422). `Prepare` has one asked at a
//! person's own desktop, by the account service, and that yes is for the call
//! that follows it. Everywhere else nothing is done, and the answer says so.
//!
//! It answers at once that the call has begun, or why it has not. After
//! "begun" the call stays open. When all goes well the caller ends with its
//! session and no second reply is ever sent; when it does not, `Failed`
//! comes, at the latest after `SIGN_OUT_TIME` or `STOP_TIME`, so nobody
//! stays in front of a covered screen.
//!
//! It does nothing itself: a restart is the login service's, a sign-out the
//! account service's, begun by a unit that this user may start. Both rights
//! are given to it by the base (os/files/leave-rights), not by this service.

mod asking;
mod login;
mod messages;
mod rule;

use asking::Yes;
use login::{connect, Fault, Login, NotTaken, SIGN_IN_SCREEN};
use messages::{Answer, Call, How, Reason, ASKING, BEGUN, CALL_MAX, READY};
use rouge_peer::screen::{timer, Moment, Written, SEATS, SESSIONS};
use rouge_peer::{read_message, session, write_message, Caller, ReadError, Slots};
use rule::Decision;
use std::cell::Cell;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsFd, AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex, PoisonError};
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
/// How long a call stays prepared: long enough to answer every window that
/// asks whether to save.
const PREPARED_TIME: Duration = Duration::from_secs(600);
/// For the question to an administrator: a little longer than the ten minutes
/// that the account service gives one, so that its own word on it comes first.
const QUESTION_TIME: Duration = Duration::from_secs(630);
/// Per user ID and in all (root apart): 4 + 16 threads serve callers, made
/// at the start, and one accepts. Each may have one program running for it,
/// so there are never more than 41, which is TasksMax= in the unit.
const PER_UID: usize = 4;
const TOTAL: usize = 16;
/// The PAM service of the sign-in screen's session (rouge-greeter.service).
const GREETER: &str = "rouge-greeter";

/// What it works with; other programs and times in the tests.
struct Service {
    login: Login,
    systemctl: PathBuf,
    busctl: PathBuf,
    ask_time: Duration,
    sign_out_time: Duration,
    stop_time: Duration,
    prepared_time: Duration,
    question_time: Duration,
    /// Where the login service keeps a file for each seat, and for each session.
    seats: PathBuf,
    sessions: PathBuf,
    /// The account service's socket for a question to an administrator.
    question: PathBuf,
    now: Box<dyn Fn() -> Moment + Send + Sync>,
    /// Is this connection still that of a program of this user's, outside a
    /// sandbox?
    is_theirs: fn(&UnixStream, u32) -> bool,
    /// The process at the other end, for the session that it leads.
    peer: fn(&UnixStream) -> Box<dyn session::Peer>,
    /// Each person's prepared connection while it waits.
    prepared: Mutex<HashMap<u32, Arc<UnixStream>>>,
}

/// What a connection was prepared for. Only what is kept here goes on to its
/// second message, and it ends with the connection.
struct Prepared {
    what: Call,
    seat: Written,
    /// An administrator's, where it takes one.
    yes: Option<Yes>,
}

/// At a restart that no program delays, the login service has everything
/// stopped, this service too, before it answers that it took the order. So
/// told to stop, this ends at once, but for orders whose callers have not
/// been told the answer: then after those, or two seconds.
static TOLD_TO_STOP: AtomicBool = AtomicBool::new(false);
static UNANSWERED: AtomicUsize = AtomicUsize::new(0);

extern "C" fn on_signal(signal: libc::c_int) {
    TOLD_TO_STOP.store(true, SeqCst);
    // SAFETY: a signal's handler may call both.
    unsafe {
        if signal == libc::SIGALRM || UNANSWERED.load(SeqCst) == 0 {
            libc::_exit(0);
        }
        libc::alarm(2);
    }
}

/// One that is counted in `UNANSWERED`.
struct Order;
impl Drop for Order {
    fn drop(&mut self) {
        if UNANSWERED.fetch_sub(1, SeqCst) == 1 && TOLD_TO_STOP.load(SeqCst) {
            std::process::exit(0);
        }
    }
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

/// What a short program says on its standard output, if it ends well and
/// within `time`.
fn output(program: &Path, args: &[&str], time: Duration) -> Option<String> {
    let mut c = Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let last = Instant::now() + time;
    while matches!(c.try_wait(), Ok(None)) && Instant::now() < last {
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = c.kill(); // no effect on one that has ended
    let o = c.wait_with_output().ok()?;
    if o.status.success() { String::from_utf8(o.stdout).ok() } else { None }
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
    /// Is `uid` the person at the screen, or the sign-in screen while it is in
    /// front? Then the name of the session in front, and else the answer to
    /// them. Of the sign-in screen's programs only the leader of its session is
    /// answered.
    fn check(&self, s: &UnixStream, uid: u32, until: Instant) -> Result<String, Answer> {
        if uid == SIGN_IN_SCREEN && session::leads(&*(self.peer)(s), GREETER).is_none() {
            return Err(Answer::NotAllowed {});
        }
        match self.login.at_the_screen(until) {
            Ok(Some((u, session))) if u == uid => Ok(session),
            Ok(_) => Err(Answer::NotAllowed {}),
            Err(e) => Err(unknown(e)),
        }
    }

    /// The last reply to a person's program, or None when there is nobody
    /// left to tell.
    fn serve(&self, s: &mut UnixStream, uid: u32, order: &mut Option<Order>, prepared: Option<Prepared>) -> Option<Answer> {
        // Before anything is read: the silent connections of others would
        // otherwise hold every slot for as long as a message may take.
        let until = Instant::now() + self.ask_time;
        if let Err(a) = self.check(s, uid, until) {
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
        let (call, is_to_prepare) = match messages::parse(&message) {
            Ok(c) => c,
            Err(a) => return Some(a),
        };
        rouge_peer::log!("rouge-leave: uid {uid}: {}{call:?}", if is_to_prepare { "prepare " } else { "" });
        let mut yes = None;
        if let Some(p) = prepared {
            if is_to_prepare || call != p.what {
                return Some(Answer::BadRequest {});
            }
            if !(self.is_theirs)(s, uid) {
                return Some(Answer::NotAllowed {});
            }
            // Said: the call has arrived, and a closed connection would leave open
            // whether it was carried out.
            if p.seat.is_written() {
                return Some(unknown(Fault::new("somebody else may have been in front")));
            }
            yes = p.yes;
        }
        // Nobody is in front there who could sign out.
        if uid == SIGN_IN_SCREEN && call == Call::SignOut {
            return Some(Answer::NotAllowed {});
        }
        if is_to_prepare {
            return self.prepare(s, uid, call, until, order);
        }
        // And after it: a caller may send it long after it connected.
        if let Err(a) = self.check(s, uid, until) {
            return Some(a);
        }
        if TOLD_TO_STOP.load(SeqCst) {
            return None;
        }
        match call {
            Call::SignOut => self.sign_out(s, uid, until),
            Call::Stop(how) => self.stop(s, uid, how, yes.as_ref(), until, order),
        }
    }

    /// The looks of `what`, in its order, an administrator's yes where it takes
    /// one, and no order given. Then the call itself, which looks at all again.
    fn prepare(&self, s: &mut UnixStream, uid: u32, what: Call, until: Instant, order: &mut Option<Order>) -> Option<Answer> {
        // Watched from before the look at who is in front.
        let (seat, mine) = match Written::watch(&[(&self.seats, None)]).and_then(|w| Ok((w, Arc::new(s.try_clone()?)))) {
            Ok(all) => all,
            Err(e) => return Some(not_prepared(e)),
        };
        let session = match self.check(s, uid, until) {
            Ok(session) => session,
            Err(a) => return Some(a),
        };
        let looks = match what {
            Call::SignOut => self.account(uid, until).map(drop),
            Call::Stop(_) => self.look(uid, &[], until).map(drop),
        };
        // Nobody is asked at the sign-in screen yet.
        let needed = match (looks, what) {
            (Ok(()), _) => None,
            (Err(needed @ Answer::AdministratorNeeded { .. }), Call::Stop(how)) if uid != SIGN_IN_SCREEN => Some((how, needed)),
            (Err(a), _) => return Some(a),
        };
        if seat.is_written() {
            rouge_peer::log!("rouge-leave: uid {uid}: not prepared: somebody else may have been in front");
            return None;
        }
        // One a person. The new one ends the old: whoever cancels and asks
        // again at once is not refused for a connection that is just closing.
        let prepared = || self.prepared.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(old) = prepared().insert(uid, mine.clone()) {
            let _ = old.shutdown(std::net::Shutdown::Both);
        }
        let yes = needed.map(|(how, needed)| self.asks(s, uid, how, &session, needed)).transpose();
        let called = yes.and_then(|yes| self.until_called(s, uid, Prepared { what, seat, yes }));
        let mut all = prepared();
        if !all.get(&uid).is_some_and(|p| Arc::ptr_eq(p, &mine)) {
            return None; // a newer one has its place
        }
        all.remove(&uid);
        drop((all, mine));
        match called {
            Ok(prepared) => self.serve(s, uid, order, Some(prepared)),
            Err(last) => last,
        }
    }

    /// "Ready", and then the time until the caller says something: an error once
    /// it is gone, the time is over or somebody else may be in front.
    fn until_called(&self, s: &mut UnixStream, uid: u32, prepared: Prepared) -> Result<Prepared, Option<Answer>> {
        let timer = timer(self.prepared_time).map_err(|e| Some(not_prepared(e)))?;
        let is_called = !self.is_over(&prepared) && write_message(s, READY, WRITE_TIME).is_ok() && self.wait(s, &prepared, &timer);
        if is_called {
            return Ok(prepared);
        }
        rouge_peer::log!("rouge-leave: uid {uid}: not prepared any more");
        Err(None)
    }

    fn is_over(&self, p: &Prepared) -> bool {
        p.seat.is_written() || p.yes.as_ref().is_some_and(|y| y.is_over((self.now)()))
    }

    /// True once the caller says something, which then has an answer whatever else
    /// happened. Before that any event of the seat's folder ends it.
    fn wait(&self, s: &UnixStream, p: &Prepared, timer: &File) -> bool {
        // Nothing tells of a sleep, and other sessions' files are written too: with a
        // yes it is looked at each second, and once more before the order.
        let most = if p.yes.is_some() { 1000 } else { -1 };
        loop {
            let yes = p.yes.as_ref().map_or(-1, Yes::events);
            let fds = [timer.as_raw_fd(), s.as_raw_fd(), p.seat.as_raw_fd(), yes].map(|fd| (fd, libc::POLLIN));
            let Ok([timer, caller, ..]) = poll(fds, most) else { return false };
            // A caller that closed shows more than POLLIN, one that only sends no
            // more does not.
            if timer != 0 || caller & !libc::POLLIN != 0 {
                return false;
            }
            if caller != 0 {
                return true;
            }
            if self.is_over(p) {
                return false;
            }
        }
    }

    /// Has an administrator asked for `how`, at the desktop of `session`. Else what
    /// the caller hears, which can be nothing; `needed` where nobody can be asked.
    fn asks(&self, s: &mut UnixStream, uid: u32, how: How, session: &str, needed: Answer) -> Result<Yes, Option<Answer>> {
        let Answer::AdministratorNeeded { all, .. } = &needed else { return Err(Some(needed)) };
        let people = all.clone();
        let mut asked = match connect(&self.question, WRITE_TIME) {
            Ok(asked) => asked,
            Err(e) => {
                rouge_peer::log!("rouge-leave: no administrator can be asked: {e}");
                return Err(Some(needed));
            }
        };
        // From before the question on. The account service ends it at a lock and a
        // sleep; after the yes there is only this.
        let begun = (self.now)();
        let watched = Written::watch(&[(&self.seats, Some("seat0")), (&self.sessions, Some(session))]).and_then(|w| Ok((w, timer(self.question_time)?)));
        let (written, timer) = watched.map_err(|e| Some(not_prepared(e)))?;
        let yes = Yes { people, written, was_written: Cell::new(false), begun };
        write_message(s, ASKING, WRITE_TIME).map_err(|_| None)?;
        rouge_peer::log!("rouge-leave: uid {uid}: an administrator is asked");
        let failed = |e: io::Error| Some(unknown(Fault::new(format!("the question to an administrator: {e}"))));
        write_message(&mut asked, &asking::call(how, uid, &yes.people), WRITE_TIME).map_err(failed)?;
        // Of the caller only that it is gone: it has nothing to say before "ready".
        // With this end of the connection closed the question is taken back.
        loop {
            let fds = [timer.as_raw_fd(), s.as_raw_fd(), asked.as_raw_fd(), yes.events()];
            let [is_late, is_gone, is_replied, _] = poll([(fds[0], libc::POLLIN), (fds[1], 0), (fds[2], libc::POLLIN), (fds[3], libc::POLLIN)], -1).map_err(failed)?;
            if is_gone != 0 {
                return Err(None);
            }
            if is_late != 0 {
                return Err(failed(io::ErrorKind::TimedOut.into()));
            }
            if is_replied != 0 {
                break;
            }
            // Read as it comes: a full queue would read as a change of our own.
            yes.is_written();
        }
        let reply = read_message(&mut asked, asking::REPLY_MAX, READ_TIME).unwrap_or_default();
        asking::read(&reply, needed).map_err(Some)?;
        rouge_peer::log!("rouge-leave: uid {uid}: an administrator said yes");
        // Before anybody is looked up: the names are not for whoever is in front now.
        if yes.is_over((self.now)()) {
            return Err(None);
        }
        // Anew: the system may have begun something meanwhile, and somebody may have
        // signed in. Who is in front the seat's file tells.
        self.look(uid, &yes.people, Instant::now() + self.ask_time).map_err(Some)?;
        Ok(yes)
    }

    /// The account to sign out.
    fn account(&self, uid: u32, until: Instant) -> Result<String, Answer> {
        match self.login.name(uid, until) {
            Ok(n) if is_account_name(&n) => Ok(n),
            Ok(_) => Err(unknown(Fault::new(format!("uid {uid} has a name no account has")))),
            Err(e) => Err(unknown(e)),
        }
    }

    fn sign_out(&self, s: &mut UnixStream, uid: u32, until: Instant) -> Option<Answer> {
        let name = match self.account(uid, until) {
            Ok(n) => n,
            Err(a) => return Some(a),
        };
        // It ends well once the service manager has taken the job, which goes
        // on without it, and without this service.
        let unit = format!("rouge-leave-signout@{name}.service");
        let started = Command::new(&self.systemctl)
            .args(["--no-ask-password", "--no-block", "start", &unit])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn();
        let mut start = match started {
            Ok(c) => c,
            Err(e) => {
                rouge_peer::log!("rouge-leave: systemctl: {e}");
                return Some(Answer::Failed { reason: Reason::Refused });
            }
        };
        let last = Instant::now() + self.sign_out_time;
        loop {
            if is_gone(s, Duration::from_millis(20)) {
                kill(start);
                return None;
            }
            match start.try_wait() {
                Ok(Some(st)) if st.success() => break,
                Ok(Some(_)) => {
                    let mut why = String::new();
                    let _ = start.stderr.take().map(|e| e.take(4096).read_to_string(&mut why));
                    // Without the account's name, which is in the unit's.
                    rouge_peer::log!("rouge-leave: uid {uid}: the sign-out is not taken: {}", rule::clean(&why.replace(&unit, "the unit")));
                    return Some(Answer::Failed { reason: Reason::Refused });
                }
                Ok(None) if Instant::now() < last => {}
                _ => {
                    kill(start);
                    return Some(Answer::Failed { reason: Reason::NotYet });
                }
            }
        }
        if write_message(s, BEGUN, WRITE_TIME).is_err() {
            return None;
        }
        let left = |most: Duration| most.min(last.saturating_duration_since(Instant::now()));
        while Instant::now() < last {
            match self.has_ended_well(&unit, left(Duration::from_secs(2))) {
                Some(true) if is_gone(s, LAST_MOMENT) => return None,
                Some(true) => return Some(Answer::Failed { reason: Reason::StillSignedIn }),
                Some(false) => return Some(Answer::Failed { reason: Reason::SignOutFailed }),
                None => {}
            }
            if is_gone(s, left(Duration::from_millis(500))) {
                return None;
            }
        }
        Some(Answer::Failed { reason: Reason::NotYet })
    }

    /// How the sign-out's unit ended, once its job is done; None before, or
    /// when the service manager did not say within `time`. The unit has its job
    /// from before "taken" was said, so an earlier end is not read as this one's.
    fn has_ended_well(&self, unit: &str, time: Duration) -> Option<bool> {
        let shown = output(&self.systemctl, &["show", "-p", "Job", "-p", "ActiveState", unit], time)?;
        let value = |name: &str| shown.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix('='));
        match (value("Job").unwrap_or(""), value("ActiveState")?) {
            ("" | "0", "inactive") => Some(true),
            ("" | "0", "failed") => Some(false),
            _ => None,
        }
    }

    /// May the computer stop now, with an administrator's yes to `said_yes_to`? If
    /// so, whether a person's line has to be passed for it.
    fn look(&self, uid: u32, said_yes_to: &[u32], until: Instant) -> Result<bool, Answer> {
        let blockers = self.login.blockers(until).map_err(unknown)?;
        let signed_in = self.login.signed_in(uid, until).map_err(unknown)?;
        // The caller was at the screen a moment ago: a list without
        // them is not one to read "nobody else" from.
        if !signed_in.iter().any(|p| p.uid == uid) {
            return Err(unknown(Fault::new(format!("uid {uid} is not among those signed in"))));
        }
        match rule::decide(uid, blockers, &signed_in, said_yes_to) {
            Decision::No(a) => Err(a),
            Decision::Go { past_lines } => Ok(past_lines),
        }
    }

    fn stop(&self, s: &mut UnixStream, uid: u32, how: How, yes: Option<&Yes>, until: Instant, order: &mut Option<Order>) -> Option<Answer> {
        // Twice: a line of the system's that came between the look and the
        // order is then seen, and named.
        for is_second in [false, true] {
            // The first order may have taken its ten seconds: they are not the
            // looks', and somebody else may be in front by now.
            let until = if is_second { Instant::now() + self.ask_time } else { until };
            if is_second {
                if let Err(a) = self.check(s, uid, until) {
                    return Some(a);
                }
            }
            let past_lines = match self.look(uid, yes.map_or(&[], |y| &y.people), until) {
                Ok(past_lines) => past_lines,
                Err(a) => return Some(a),
            };
            // Last of all: the looks can take ten seconds.
            if yes.is_some_and(|y| y.is_over((self.now)())) {
                return Some(unknown(Fault::new("an administrator's yes is over")));
            }
            UNANSWERED.fetch_add(1, SeqCst);
            *order = Some(Order);
            match self.login.stop(how, past_lines) {
                Ok(()) => {
                    rouge_peer::log!("rouge-leave: uid {uid}: {how:?} is taken{}", if past_lines { ", past the lines of people's programs" } else { "" });
                    if write_message(s, BEGUN, WRITE_TIME).is_err() {
                        return None;
                    }
                    *order = None;
                    return self.watch_the_stop(s);
                }
                Err(NotTaken::Held) => {}
                Err(NotTaken::Refused(e)) => {
                    rouge_peer::log!("rouge-leave: {how:?}: {e}");
                    return Some(Answer::Failed { reason: Reason::Refused });
                }
                Err(NotTaken::UnderWay) => {
                    rouge_peer::log!("rouge-leave: {how:?}: the login service is busy with another");
                    // One that is a sleep will not end in what was asked for.
                    let is_a_sleep = self.is_preparing(Duration::from_secs(2)) == Some(false);
                    return Some(Answer::Failed { reason: if is_a_sleep { Reason::Unknown } else { Reason::NotYet } });
                }
                Err(NotTaken::MayBe(e)) => {
                    rouge_peer::log!("rouge-leave: {e}");
                    return Some(Answer::Failed { reason: Reason::NotYet });
                }
            }
        }
        rouge_peer::log!("rouge-leave: {how:?}: held by a line that could not be read");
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
        let args = ["--timeout=1", "get-property", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "PreparingForShutdown"];
        match output(&self.busctl, &args, time)?.as_str() {
            "b true\n" => Some(true),
            "b false\n" => Some(false),
            _ => None,
        }
    }

    /// One checked caller holding a slot, on its own thread.
    fn handle(&self, mut s: UnixStream, c: &Caller) {
        self.attend(&mut s, c.uid(), c.is_user_unsandboxed());
    }

    /// Everything a caller is told, the last reply included. The tests call
    /// this: they cannot make a `Caller`.
    fn attend(&self, s: &mut UnixStream, uid: u32, is_user_unsandboxed: bool) {
        // A sandboxed app shares its person's slots: it holds one for the
        // moment of the check, and nothing of it is read.
        let mut order = None; // over once the last reply is written
        let answer = if is_user_unsandboxed { self.serve(s, uid, &mut order, None) } else { Some(Answer::NotAllowed {}) };
        if let Some(a) = answer {
            // Not the texts of others: which answer, and the reason.
            match &a {
                Answer::Failed { reason } => rouge_peer::log!("rouge-leave: uid {uid}: failed: {reason:?}"),
                Answer::Held { .. } => rouge_peer::log!("rouge-leave: uid {uid}: held by the system"),
                Answer::AdministratorNeeded { .. } => rouge_peer::log!("rouge-leave: uid {uid}: others are signed in"),
                Answer::Declined { how } => rouge_peer::log!("rouge-leave: uid {uid}: no yes of an administrator: {how:?}"),
                _ => {}
            }
            let _ = write_message(s, &a.bytes(), WRITE_TIME);
        }
    }
}

/// What each of them has to say, once one has or after `most` milliseconds (-1:
/// no limit).
fn poll<const N: usize>(fds: [(RawFd, libc::c_short); N], most: libc::c_int) -> io::Result<[libc::c_short; N]> {
    let mut p = fds.map(|(fd, events)| libc::pollfd { fd, events, revents: 0 });
    // SAFETY: as many pollfds of ours.
    while unsafe { libc::poll(p.as_mut_ptr(), N as libc::nfds_t, most) } < 0 {
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
    Ok(p.map(|p| p.revents))
}

fn not_prepared(e: io::Error) -> Answer {
    unknown(Fault::new(format!("nothing can be prepared: {e}")))
}

fn unknown(e: Fault) -> Answer {
    rouge_peer::log!("rouge-leave: {}", e.why);
    Answer::Failed { reason: Reason::Unknown }
}

/// A handler, and no blocked signal, which systemctl would inherit.
fn listen_for_the_stop() {
    for signal in [libc::SIGTERM, libc::SIGALRM] {
        // SAFETY: the handler does only what one may.
        unsafe { libc::signal(signal, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t) };
    }
}

fn main() {
    let die = |what: &str, e: std::io::Error| -> ! {
        rouge_peer::log!("rouge-leave: {what}: {e}");
        std::process::exit(1)
    };
    listen_for_the_stop();
    let l = rouge_peer::listen_activated().unwrap_or_else(|e| die("the socket", e));
    let svc = Service {
        login: Login { socket: "/run/systemd/io.systemd.Login".into() },
        systemctl: "/usr/bin/systemctl".into(),
        busctl: "/usr/bin/busctl".into(),
        ask_time: ASK_TIME,
        sign_out_time: SIGN_OUT_TIME,
        stop_time: STOP_TIME,
        // Shorter in a drop-in of the unit's for LV2 (os/tests), and nowhere else.
        prepared_time: std::env::var("ROUGE_LEAVE_PREPARED_SECONDS").ok().and_then(|s| s.parse().ok()).filter(|s| *s > 0).map_or(PREPARED_TIME, Duration::from_secs),
        question_time: QUESTION_TIME,
        seats: SEATS.into(),
        sessions: SESSIONS.into(),
        question: "/run/rouge/accounts-question".into(),
        now: Box::new(Moment::now),
        is_theirs: |s, uid| rouge_peer::caller(s.as_fd()).is_ok_and(|c| c.is_user_unsandboxed() && c.uid() == uid),
        peer: |s| Box::new(session::Real::of(s)),
        prepared: Mutex::default(),
    };
    let slots = Slots::new(PER_UID, TOTAL);
    rouge_peer::log!("rouge-leave: ready");
    let e = rouge_peer::serve(&l, &slots, Answer::NotAllowed {}.bytes(), move |s, c| svc.handle(s, &c));
    die("accepting; stopping", e)
}

#[cfg(test)]
mod tests;
