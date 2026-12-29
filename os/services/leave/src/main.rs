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
//! a shutdown do nothing: they take an administrator (D422), whom it cannot ask
//! yet.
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

mod login;
mod messages;
mod rule;

use login::{Fault, Login, NotTaken, SIGN_IN_SCREEN};
use messages::{Answer, Call, How, Reason, BEGUN, CALL_MAX, READY};
use rouge_peer::screen::{timer, Written, SEATS};
use rouge_peer::{read_message, session, write_message, Caller, ReadError, Slots};
use rule::Decision;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsFd, AsRawFd};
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
    /// Where the login service keeps a file for each seat.
    seats: PathBuf,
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
    /// front? The answer to them if not. Of the sign-in screen's programs only
    /// the leader of its session is answered.
    fn check(&self, s: &UnixStream, uid: u32, until: Instant) -> Result<(), Answer> {
        if uid == SIGN_IN_SCREEN && session::leads(&*(self.peer)(s), GREETER).is_none() {
            return Err(Answer::NotAllowed {});
        }
        match self.login.at_the_screen(until) {
            Ok(Some(u)) if u == uid => Ok(()),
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
        if let Some(p) = prepared {
            if is_to_prepare || call != p.what {
                return Some(Answer::BadRequest {});
            }
            if !(self.is_theirs)(s, uid) {
                return Some(Answer::NotAllowed {});
            }
            if p.seat.is_written() {
                return None;
            }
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
            Call::Stop(how) => self.stop(s, uid, how, until, order),
        }
    }

    /// The looks of `what`, in its order, and no order given. Then the call
    /// itself, which makes them all again.
    fn prepare(&self, s: &mut UnixStream, uid: u32, what: Call, until: Instant, order: &mut Option<Order>) -> Option<Answer> {
        // Watched from before the look at who is in front.
        let (seat, timer, mine) = match Written::watch(&[(&self.seats, None)]).and_then(|w| Ok((w, timer(self.prepared_time)?, Arc::new(s.try_clone()?)))) {
            Ok(all) => all,
            Err(e) => return Some(unknown(Fault::new(format!("nothing can be prepared: {e}")))),
        };
        let looks = self.check(s, uid, until).and_then(|()| match what {
            Call::SignOut => self.account(uid, until).map(drop),
            Call::Stop(_) => self.look(uid, until).map(drop),
        });
        if let Err(a) = looks {
            return Some(a);
        }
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
        let is_called = write_message(s, READY, WRITE_TIME).is_ok() && wait(s, uid, &seat, &timer);
        let mut all = prepared();
        if !all.get(&uid).is_some_and(|p| Arc::ptr_eq(p, &mine)) {
            return None; // a newer one has its place
        }
        all.remove(&uid);
        drop((all, mine));
        if is_called { self.serve(s, uid, order, Some(Prepared { what, seat })) } else { None }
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

    /// May the computer stop now? If so, whether a person's line has to be
    /// passed for it.
    fn look(&self, uid: u32, until: Instant) -> Result<bool, Answer> {
        let blockers = self.login.blockers(until).map_err(unknown)?;
        let signed_in = self.login.signed_in(uid, until).map_err(unknown)?;
        // The caller was at the screen a moment ago: a list without
        // them is not one to read "nobody else" from.
        if !signed_in.iter().any(|p| p.uid == uid) {
            return Err(unknown(Fault::new(format!("uid {uid} is not among those signed in"))));
        }
        match rule::decide(uid, blockers, &signed_in) {
            Decision::No(a) => Err(a),
            Decision::Go { past_lines } => Ok(past_lines),
        }
    }

    fn stop(&self, s: &mut UnixStream, uid: u32, how: How, until: Instant, order: &mut Option<Order>) -> Option<Answer> {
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
            let past_lines = match self.look(uid, until) {
                Ok(past_lines) => past_lines,
                Err(a) => return Some(a),
            };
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
                _ => {}
            }
            let _ = write_message(s, &a.bytes(), WRITE_TIME);
        }
    }
}

/// Until a prepared caller says something: true. False once it is gone, the
/// time is over or somebody else may be in front.
fn wait(s: &UnixStream, uid: u32, seat: &Written, timer: &File) -> bool {
    let mut p = [timer.as_raw_fd(), seat.as_raw_fd(), s.as_raw_fd()].map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
    // SAFETY: three pollfds of ours.
    while unsafe { libc::poll(p.as_mut_ptr(), 3, -1) } < 0 {
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            rouge_peer::log!("rouge-leave: uid {uid}: not prepared any more: {e}");
            return false;
        }
    }
    // A caller that closed shows more than POLLIN, one that only sends no
    // more does not.
    let is_over = p[0].revents != 0 || p[1].revents != 0 || p[2].revents & !libc::POLLIN != 0;
    if is_over {
        rouge_peer::log!("rouge-leave: uid {uid}: not prepared any more");
    }
    !is_over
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
        seats: SEATS.into(),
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
