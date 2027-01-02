//! The app's name on the session bus, and the launches that reach it there (Linux;
//! docs/proposals/app-lifetime.md, section 4; docs/app-structure.md, "Launches").
//!
//! Every use of the bus library is in this file and its three parts, the dialogs that Files shows for
//! other apps ([`dialogs`]), "Show in Files" ([`show`]) and the windows' menus for the desktop ([`menus`]). What is decided about a call (who may make it, what it may carry) is not:
//! it is `kit_core::launch`, plain functions this file asks. Here:
//!
//! - [`claim`]: before any of the app's code runs. On a system whose image ships the app's unit,
//!   a start from outside that unit (a terminal) has the user manager start the unit and hands
//!   its launch to it. Otherwise the process asks for its app's id as a name on the session bus,
//!   without queueing and without letting it be replaced. Owning it, it serves
//!   `org.freedesktop.Application` at the id's object path, on a thread of its own. Finding it
//!   owned, it hands its own launch to the owner, after [`kit_core::launch::check_owner`], and
//!   the launcher exits. A process that cannot serve (no second connection for reading callers,
//!   a bus that gives no process descriptors) owns no name, and says so.
//!   In a Flatpak's sandbox no question about a caller or an owner goes to the bus: a look in the
//!   app's own folder tells its copies ([`kit_core::copies`], T661).
//! - Each call, before any of the app's code sees it: a caller refused before is refused again
//!   from memory, and one allowed before is allowed again (T584); otherwise its credentials are
//!   asked on the second connection (`GetConnectionCredentials`), its process is read through
//!   the process descriptor given there (`ProcessFD`), never through a bare process number, its
//!   root looked under only when it is not ours, within a bound, and the rules are applied: the
//!   caller's, the rate, the body's size, then the arguments, the platform data last. A refusal
//!   is answered as an error named by the refusal. An accepted call becomes a launch event
//!   ([`crate::launches::deliver`]).
//! - An open whose paths are not judged within [`JUDGE_INLINE`] (a disk or a network folder slow
//!   to answer) is not waited for on the serving thread: its reply is deferred (the bus library's
//!   `CallContext::defer`, our patch), and a thread of its own sends it when the judging ends,
//!   within JUDGE_WITHIN of its beginning (T584). One open is judged that way at a time: while it
//!   is, another open is answered `com.rougeos.Launch.Busy` before anything of it is decoded, and
//!   our launcher sends it again. An open's count of URIs and their lengths are checked before a
//!   thread is begun for it.
//! - [`Apps`]: a file this app opens in another: `Open` on that app's name, its holder checked as
//!   above, or its program started as a service of the user manager (`kit_core::apps`).
//! - [`release`]: at the start of `closing` (and at the end of a start by the bus of an app that is
//!   not kept, whose calls were all refused or that had none, [`first_call`]) the gate shuts
//!   ([`Gate::settle`]): an open still being judged is answered `Ending` at once, and every call from
//!   then on is answered `com.rougeos.Launch.Ending` at the top of the handler, with nothing of it read
//!   or judged, or is left unread when the connection closes (the bus then answers its caller
//!   `NoReply`). Then the name is let go, and what the bus had already routed here is read for at most
//!   DRAIN_WITHIN. Our launcher sends a launch answered `Ending` again, to the next process.
//! - [`work_line`]: the one thing asked of the system bus, a line in the login service's list
//!   (work_line.rs, T858).
//!
//! **What a launch is answered, when a start by the bus takes it before the app's code has loaded**
//! (T714). One value says where that code stands ([`Code`]), under the gate's lock with the replies that
//! wait for it, and one function moves it ([`Gate::settle`]), once: the first move stays.
//!
//! - `Loads`: no launch is answered yet.
//! - `Loaded`: the app has the launch, answered as taken. Its code has loaded; or LOADED_WITHIN has
//!   passed and it loads still; or the person closed the app; or it was told to end with the launch in
//!   hand.
//! - `Failed`: `DidNotStart`. The app's code failed, or no thread or no name could be had to serve it.
//! - `Stopping`: `Ending`, which its sender sends again. A stop signal came before the app's thread was
//!   handed any launch, and they were taken back.
//!
//! Every reply is chosen by that value and nothing else, and counted from the moment it is taken out to
//! the moment it is sent ([`InHand`]). The connection is closed at most RELEASE_WITHIN after the last
//! thing done with it: a reply not sent by then is lost, and so is every one still waiting when the
//! serving thread ends unasked. The bus then tells the caller `NoReply`, which is "not known".
//!
//! What is read before a call can be refused: the bus library reads a whole message into memory
//! before it is dispatched, up to its own bound (128 MiB, the protocol's), and has no setting to
//! lower it; the bus itself bounds what a connection may send (dbus-daemon's session default is
//! the same 128 MiB, dbus-broker's 16 MiB). Nothing of a body is decoded before its size is
//! checked here ([`kit_core::launch::MAX_BODY_BYTES`]).

use std::ffi::{CString, OsStr, OsString};
use std::io::Write as _;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use kit_core::apps::{Command, Deliver, Handing, Places, Reply as Handed, is_settings_link};
use kit_core::show_requests::{Answer as Shown, ShowRequest};
use kit_core::backend::Claim;
use kit_core::copies::{self, Copies, Sandbox};
use kit_core::file_requests;
use kit_core::show_requests;
use kit_core::launch::{self, Action, AfterCall, Caller, Known, Launch, OwnerRefusal, Param, Questions, Rate, Read, Refusal, Route, Said, UnitRun, Verdicts};
use kit_core::opens::{JUDGE_INLINE, Judge, Judging, Opens};
use kit_core::stuck::Stuck;
use rune_dbus::{CallContext, Connection, DbusDecode, Decoder, EncodedBody, Interface, MatchRule, MethodError, ObjectPath, PollSource, Reply, Signature, SubscriptionId, Value, VarDict, Wakeup, fdo, poll_until};

use crate::start::{self, NotStarted, Program};

pub(crate) mod chooser;
mod dialogs;
mod documents;
pub(crate) mod menus;
mod show;

/// How long connecting and asking for the name may take before the app starts without them.
const SETUP_WITHIN: Duration = Duration::from_secs(2);
/// The desktop takes up to 19 s over `com.rougeos.AppSettings.Open`, which may start Settings.
const OWN_SETTINGS_WITHIN: Duration = Duration::from_secs(20);
/// How long a forwarded launch may wait for the owner's answer: past it, the owner is taken to
/// hang, and the start says so with the app's id (section 7 of the proposal). A start by the bus
/// answers once the app's code has loaded (LOADED_WITHIN), and room.
const FORWARD_WITHIN: Duration = Duration::from_secs(LOADED_WITHIN.as_secs() + 2);
/// The same for an open, which the owner judges for up to JUDGE_WITHIN (its paths read on a disk
/// that spins up), and may then have as the first launch that waits for the app's code: the two one
/// after the other. The owner's answer, not a time-out, says what became of it.
const FORWARD_OPEN_WITHIN: Duration = Duration::from_secs(kit_core::opens::JUDGE_WITHIN.as_secs() + FORWARD_WITHIN.as_secs());
/// The same for a file opened in an app that ran before it was asked ([`Apps`]): the judging, and
/// room. The person waits for this, so an app that hangs is said sooner. One that another start has
/// just begun answers within it too, unless its paths are slow to read as well: that is no answer in
/// time, and is said as that.
const RUNNING_OPEN_WITHIN: Duration = Duration::from_secs(kit_core::opens::JUDGE_WITHIN.as_secs() + 2);
/// How long a credentials question may take: the bus answers it from what it holds.
const CREDENTIALS_WITHIN: Duration = Duration::from_millis(200);
/// How long a start keeps asking for the name while its owner ends (closing's bound is 200 ms).
const HANDOVER_WITHIN: Duration = Duration::from_secs(1);
/// How long a start through the unit waits for the app to own its name. The time a launch sent to the
/// app waits for its answer is not counted.
const UNIT_WITHIN: Duration = Duration::from_secs(10);
/// The login service, and how long it may take to give a line ([`work_line`]).
const LOGIN: &str = "org.freedesktop.login1";
const WORK_LINE_WITHIN: Duration = Duration::from_secs(5);
/// How long a launch that a start by the bus gave the app waits for its answer while the app's code
/// loads (T714), counted from the first that waits. Past it the launch is answered as taken,
/// which it was: an app that hangs as it loads is the desktop's to show, not the caller's to wait for.
const LOADED_WITHIN: Duration = Duration::from_secs(10);
/// How long `closing` waits for the name to be let go.
const RELEASE_WITHIN: Duration = Duration::from_millis(50);
/// How long `did_not_start` may wait for the bus and the user manager, all its questions together. What
/// bounds it in all is the unit's stop time (TimeoutStopSec=5, service-files.mjs), at which the manager
/// ends it: Node's start and the line it writes are not in this.
const ANSWER_WITHIN: Duration = Duration::from_secs(2);
/// How long a start from a terminal asks the user manager how the app's unit ended, each time.
const UNIT_READ_WITHIN: Duration = Duration::from_millis(500);
/// How long a start by the bus (`--from-bus`) waits for its first call once it owns its name,
/// before it takes itself to have none (a start of its unit by hand, or by the bus for a message
/// that is no launch): a kept app then goes on windowless, and one that is not kept opens nothing
/// and waits its quiet time (T584; [`first_call`]). Set from T558's measurement
/// (docs/proposals/opens.md, "An app the bus starts"; measured in the workflow's container), the
/// latest a call came after the name was owned: 0.31 ms of 100 starts
/// by the bus on 2 processors, 0.62 ms of 100 on 4, 6.99 ms of 50 on 2 kept busy, and 26.6 ms of
/// 50 through the 20 ms polling a unit's start goes through. About ten times the worst of them.
/// Once a call has come, no timer decides while it is judged: only that call's outcome. The
/// bounds inside it: the bus's credentials, CREDENTIALS_WITHIN (a new second connection
/// included); the look under a caller's own root when it is not ours, ROOT_READ_WITHIN
/// (kit_core::launch); the judging of an open, JUDGE_WITHIN.
const FIRST_CALL_WITHIN: Duration = Duration::from_millis(250);
/// How long a start by the bus whose calls were all refused stays, serving its name with none of
/// the app's code run, from the first of them (T584: later ones do not move it): a call taken
/// meanwhile is its first launch; with none, an app that is not kept ends, and a kept app goes on
/// windowless.
///
/// It is what bounds how often a client whose calls are refused can have an app that is not kept
/// started, now that no unit has a start limit (T693, service-files.mjs): once in this time. It was
/// 60 s, to be no less than the limit's interval. Measured in the workflow's container, over 32
/// starts: such a start takes 10 to 30 ms of processor time (read in
/// steps of 10 ms) and none while it waits, and holds 28 MB of its own (a kept app's 17 MB). So at
/// 10 s a client that never stops costs at most 0.3 % of one processor, and a single refused call
/// holds the memory for 10 s. Longer gains little: a call that finds the start waiting is answered
/// about 25 ms sooner than one that starts the app. And a kept app's own code (what it keeps ready
/// while it has no window) runs only once this time is over.
const QUIET_FOR: Duration = Duration::from_secs(10);

/// How long a start by the bus whose calls were all refused waits, once its end is decided, for
/// its serving thread to have let the name go, read what was routed and ended (RELEASE_WITHIN and
/// DRAIN_WITHIN, and room): past it the start ends all the same, status 0, said in one line. Well
/// inside the unit's stop time (TimeoutStopSec=5, service-files.mjs).
const ENDED_WITHIN: Duration = Duration::from_secs(1);

/// In the behaviour checks' build only (the `test-hooks` feature), KIT_HOLD_BEFORE_RELEASE_MS: how
/// long the serving thread waits, reading nothing, between the gate shutting and the name being
/// let go, so that a check can send a call into that window (launches.py,
/// `from-bus.ending-retried`). Zero otherwise.
fn hold() -> Duration {
    #[cfg(feature = "test-hooks")]
    if let Some(ms) = std::env::var("KIT_HOLD_BEFORE_RELEASE_MS").ok().and_then(|v| v.parse::<u64>().ok()) {
        return Duration::from_millis(ms);
    }
    Duration::ZERO
}

/// The hold, said in one trace line as it begins.
fn hold_before_release() {
    let hold = hold();
    if !hold.is_zero() {
        eprintln!(r#"{{"event":"trace-launch","what":"hold","ms":{}}}"#, hold.as_millis());
        std::thread::sleep(hold);
    }
}

/// In the behaviour checks' build only: with KIT_TEST_HOLD_BEFORE_SEND_MS, a second start waits this
/// long between its check of the owner and its call, so that a check can give the app's name to
/// another program meanwhile (launches.py, `copies.owner-replaced`).
fn hold_before_send() {
    #[cfg(feature = "test-hooks")]
    if let Some(ms) = std::env::var("KIT_TEST_HOLD_BEFORE_SEND_MS").ok().and_then(|v| v.parse::<u64>().ok()) {
        eprintln!(r#"{{"event":"trace-launch","what":"hold-send","ms":{ms}}}"#);
        std::thread::sleep(Duration::from_millis(ms));
    }
}

/// In the behaviour checks' build only: with KIT_TEST_PANIC_IN_CALL, a call of the application
/// interface panics (`1`: any; a member's name: only a call of it), so that a check sees the
/// serving thread's every way out end the start, or close its connection while an open is pending.
fn panic_in_call(member: &str) {
    #[cfg(feature = "test-hooks")]
    if let Ok(which) = std::env::var("KIT_TEST_PANIC_IN_CALL")
        && (which == "1" || which == member)
    {
        panic!("a panic the checks asked for (KIT_TEST_PANIC_IN_CALL)");
    }
    let _ = member;
}

/// In the behaviour checks' build only: KIT_TEST_DEFERRED_ENDS ends the thread that answers a
/// deferred open before it answers, by a panic (`panic`) or by returning (`early`), so that a check
/// sees its reply, dropped unsent, answered `Failed` at once. False otherwise.
fn deferred_ends_early() -> bool {
    #[cfg(feature = "test-hooks")]
    match std::env::var("KIT_TEST_DEFERRED_ENDS").as_deref() {
        Ok("panic") => panic!("a panic the checks asked for (KIT_TEST_DEFERRED_ENDS)"),
        Ok("early") => return true,
        _ => {}
    }
    false
}

/// In the behaviour checks' build only: KIT_TEST_TAKEN_AFTER holds a call whose launch was given,
/// between the gate let go and its outcome noted (`Outcome::taken`), until (`refused`) no call is
/// being judged as the start's first, or (`ended`) the start's end is decided: the gate shut, or
/// the state `Taken` or `Over`; at most 15 s. So a check puts that moment after another call's
/// refusal, or after the quiet time has run out (T584), by the order of events and not by time.
fn taken_after(shared: &Shared) {
    #[cfg(feature = "test-hooks")]
    if let Ok(how) = std::env::var("KIT_TEST_TAKEN_AFTER") {
        let until = Instant::now() + Duration::from_secs(15);
        let (lock, cv) = &shared.first;
        let mut first = held(lock);
        eprintln!(r#"{{"event":"trace-launch","what":"taken-after-wait","how":"{}"}}"#, launch::printable(&how));
        // `first`, then the gate: the order Shared gives.
        while Instant::now() < until {
            let is_there = match how.as_str() {
                "refused" => !matches!(*first, First::Came(_)),
                _ => matches!(*first, First::Taken | First::Over) || is_shut(shared),
            };
            if is_there {
                break;
            }
            first = cv.wait_timeout(first, Duration::from_millis(10)).unwrap_or_else(PoisonError::into_inner).0;
        }
    }
    let _ = shared;
}

/// In the behaviour checks' build only: with KIT_TEST_ANSWERS_HELD, a thread other than the serving one
/// waits, with replies in hand, until the serving thread is about to close the connection
/// (`connection_closes`), at most 10 s, so that a check sees them sent all the same (T714).
fn answers_held() {
    #[cfg(feature = "test-hooks")]
    if std::env::var_os("KIT_TEST_ANSWERS_HELD").is_some() && std::thread::current().name() != Some(SERVING_THREAD) {
        let until = Instant::now() + Duration::from_secs(10);
        while !CLOSES.load(Ordering::Acquire) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

#[cfg(feature = "test-hooks")]
static CLOSES: AtomicBool = AtomicBool::new(false);

fn connection_closes() {
    #[cfg(feature = "test-hooks")]
    CLOSES.store(true, Ordering::Release);
}

/// In the behaviour checks' build only: with KIT_TEST_SERVING_ENDS, the serving thread ends as it
/// begins, before it reads anything, so that a start by the bus has neither a call nor a serving
/// thread within its first wait (T584); with `unmade` there, it is never made (T714).
fn serving_ends_at_once() -> bool {
    #[cfg(feature = "test-hooks")]
    if let Some(how) = std::env::var_os("KIT_TEST_SERVING_ENDS") {
        return how != "unmade";
    }
    false
}

fn serving_is_unmade() -> bool {
    #[cfg(feature = "test-hooks")]
    if std::env::var_os("KIT_TEST_SERVING_ENDS").is_some_and(|how| how == "unmade") {
        return true;
    }
    false
}

/// In the behaviour checks' build only: with KIT_TEST_LATE_CALL, once a start's quiet time has run
/// out, `first_call` lets one more call come before it decides (`let_late_call_in`), so that a check
/// sends a call into that window: it must not move the start (T584).
fn late_call_hook() -> bool {
    #[cfg(feature = "test-hooks")]
    if std::env::var_os("KIT_TEST_LATE_CALL").is_some() {
        return true;
    }
    false
}

/// The hook's wait, said in a trace line (`late-call-wait`) as it begins: `first` let go until one
/// more call has come, at most 10 s.
fn let_late_call_in<'a>(shared: &Shared, first: std::sync::MutexGuard<'a, First>) -> std::sync::MutexGuard<'a, First> {
    let seen = shared.calls.load(Ordering::Acquire);
    eprintln!(r#"{{"event":"trace-launch","what":"late-call-wait"}}"#);
    shared.first.1.wait_timeout_while(first, Duration::from_secs(10), |_| shared.calls.load(Ordering::Acquire) == seen).unwrap_or_else(PoisonError::into_inner).0
}

/// In the behaviour checks' build only: before a reply is sent or dropped (which sends `Failed`),
/// whether this thread holds a lock of ours. One held by another thread is let go within moments
/// (none is held across a wait or a send); one this thread holds never is: after a second of
/// asking, the lock is named in a trace line (`reply-under-lock`), which the checks look for in
/// every app's log (T584). The first reply a process watches is said once (`lock-watch`), so
/// that the checks know the watch ran: a build without it judges nothing.
fn free_of_locks(shared: &Shared) {
    #[cfg(feature = "test-hooks")]
    {
        use std::sync::TryLockError::WouldBlock;
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| eprintln!(r#"{{"event":"trace-launch","what":"lock-watch"}}"#));
        let until = Instant::now() + Duration::from_secs(1);
        for name in ["first", "gate"] {
            let is_held = || match name {
                "first" => matches!(shared.first.0.try_lock(), Err(WouldBlock)),
                _ => matches!(shared.gate.try_lock(), Err(WouldBlock)),
            };
            while is_held() {
                if Instant::now() >= until {
                    eprintln!(r#"{{"event":"trace-launch","what":"reply-under-lock","lock":"{name}"}}"#);
                    break;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }
    }
    let _ = shared;
}

/// A reply sent, once no lock of ours is held.
fn send_reply(shared: &Shared, reply: Reply, answer: Result<EncodedBody, MethodError>) {
    free_of_locks(shared);
    let _ = reply.send(answer);
}

/// [`send_reply`], counted as in hand, so that the connection is not closed before it.
fn send(shared: &Shared, reply: Reply, answer: Result<EncodedBody, MethodError>) {
    let _in_hand = InHand::new(shared);
    send_reply(shared, reply, answer);
}

/// A reply dropped unsent, which answers `Failed` (rune-dbus), once no lock of ours is held.
fn let_go(shared: &Shared, reply: Option<Reply>) {
    if reply.is_some() {
        free_of_locks(shared);
    }
    drop(reply);
}

/// LOADED_WITHIN, or in the behaviour checks' build (the `test-hooks` feature)
/// KIT_TEST_LOADED_WITHIN_MS.
fn loaded_within() -> Duration {
    #[cfg(feature = "test-hooks")]
    if let Some(ms) = std::env::var("KIT_TEST_LOADED_WITHIN_MS").ok().and_then(|v| v.parse().ok()) {
        return Duration::from_millis(ms);
    }
    LOADED_WITHIN
}

/// UNIT_WITHIN, or in the behaviour checks' build (the `test-hooks` feature) KIT_TEST_UNIT_WITHIN_MS.
fn unit_within() -> Duration {
    #[cfg(feature = "test-hooks")]
    if let Some(ms) = std::env::var("KIT_TEST_UNIT_WITHIN_MS").ok().and_then(|v| v.parse().ok()) {
        return Duration::from_millis(ms);
    }
    UNIT_WITHIN
}

/// QUIET_FOR, or in the behaviour checks' build (the `test-hooks` feature) KIT_QUIET_FOR_MS.
fn quiet_for() -> Duration {
    #[cfg(feature = "test-hooks")]
    if let Some(ms) = std::env::var("KIT_QUIET_FOR_MS").ok().and_then(|v| v.parse().ok()) {
        return Duration::from_millis(ms);
    }
    QUIET_FOR
}
/// Once the name is let go, the calls the bus had already routed to the process are read and
/// answered until the socket has been quiet this long; then it is read no more, and closed.
const DRAIN_QUIET: Duration = Duration::from_millis(20);
/// The most the reading after the release goes on, quiet or not: past it, what is on the socket is
/// left unread (a local process calling the connection's own name in a loop could keep it from
/// ever being quiet). Each call it reads is answered `Ending` at once, nothing of it judged (the
/// gate is shut), so the bound holds: the drain runs on this thread beside the closing's
/// handlers, from the release on, which is the closing's first act, and is over well inside
/// CLOSING_BOUND (200 ms, kit_core::backend).
const DRAIN_WITHIN: Duration = Duration::from_millis(100);
/// How often the second connection may be made again after it failed.
const RECONNECT_EVERY: Duration = Duration::from_secs(1);
/// Where the image ships its user units: a read-only part of the system, so that whether the
/// owner check asks for the unit is not a thing any program can change (what it does not stop is
/// in the proposal, section 4).
const IMAGE_UNITS: &str = "/usr/lib/systemd/user";

/// IMAGE_UNITS, or in the behaviour checks' build (the `test-hooks` feature) KIT_TEST_IMAGE_UNITS.
fn image_units() -> PathBuf {
    #[cfg(feature = "test-hooks")]
    if let Some(folder) = std::env::var_os("KIT_TEST_IMAGE_UNITS") {
        return folder.into();
    }
    IMAGE_UNITS.into()
}

/// The unit the image ships for `id`, by its name, if it ships one. One that could not be looked for is
/// taken to be there: the start then goes by its own control group, and never on without a name.
fn shipped_unit(id: &str) -> Option<String> {
    let unit = launch::unit_name(id);
    (unit.len() <= launch::MAX_UNIT_NAME_BYTES && image_units().join(&unit).try_exists().unwrap_or(true)).then_some(unit)
}

/// How this process goes about its launch, by its own control group ([`launch::route`]). In the
/// behaviour checks' build KIT_TEST_OWN_UNIT says that it runs in the unit, or, `unknown`, that its
/// group could not be read.
fn own_route(unit: Option<&str>) -> Route {
    #[cfg(feature = "test-hooks")]
    if let Some(how) = std::env::var_os("KIT_TEST_OWN_UNIT").filter(|_| unit.is_some()) {
        return if how == "unknown" { Route::Unknown } else { Route::Claim };
    }
    let own_cgroup = std::fs::read_to_string("/proc/self/cgroup").ok().and_then(|t| launch::cgroup_of(&t));
    launch::route(own_cgroup.as_deref(), own_uid(), unit)
}

/// The refusal of a start that cannot tell whether it is the app's own unit.
fn unknown_route(id: &str, unit: &str) -> Claim {
    Claim::Refused(format!(
        "{id} is installed (its unit {unit} is in {IMAGE_UNITS}), and this process's own control group could not be read (/proc/self/cgroup, control groups v2): it can't tell whether it is that unit, so it does not start"
    ))
}

const BUS: &str = "org.freedesktop.DBus";
const BUS_PATH: &str = "/org/freedesktop/DBus";
const APPLICATION: &str = "org.freedesktop.Application";
const NAME_HAS_NO_OWNER: &str = "org.freedesktop.DBus.Error.NameHasNoOwner";
/// The user manager.
const MANAGER: &str = "org.freedesktop.systemd1";
const MANAGER_PATH: &str = "/org/freedesktop/systemd1";
const MANAGER_INTERFACE: &str = "org.freedesktop.systemd1.Manager";
/// How long the user manager may take to be on the bus again when it is not for a moment, and then to
/// begin a program, which it reads from a disk that may have to wake.
const BEGUN_WITHIN: Duration = Duration::from_secs(10);

/// What the serving thread and the rest of the process share, while the process owns its name.
///
/// Its locks, when one is held while another is taken, are taken in one order: `first`, then the
/// gate; under the gate, only the locks of launches.rs are taken, and the count of replies
/// in hand, under which nothing is. Only [`first_call`] holds `first` while it takes the gate,
/// to decide a start's end; nothing takes `first` while it holds the gate: a call's
/// `came()` is asked before it reads the gate, its `taken()` once the gate is let go, and its
/// `Outcome`, which notes a refusal under `first` when dropped, is declared before any guard of the
/// gate, so that it is dropped after it, a panic's unwinding included. No reply is sent or dropped
/// (which sends `Failed`) while either is held: the reply is taken out, the locks let
/// go, and then it is sent.
///
/// A lock of these poisoned (a panic of ours while it was held: in `deliver` under the gate, say)
/// is taken all the same ([`held`]): each holds plain state that is whole at every instant (a
/// few plain values, the replies that wait), so the state the panic left is one the code already knows,
/// and refusing it would take down what still has to run after the panic, the release of the name
/// and the process's own ending (`release`, from closing's cleanup) among them.
struct Shared {
    /// The app's id.
    id: String,
    /// The name is owned, and the serving thread runs: calls are taken.
    serving: AtomicBool,
    /// The start's beginning, for the trace.
    began: Instant,
    /// The gate a launch is given to the app under ([`Gate`]).
    gate: Mutex<Gate>,
    wakeup: Wakeup,
    /// Set by the serving thread once the name is let go (or its connection gone).
    released: (Mutex<bool>, Condvar),
    /// For a start by the bus: what became of its first call.
    first: (Mutex<First>, Condvar),
    /// The serving thread has ended (its connection gone).
    gone: AtomicBool,
    /// Calls refused while a start by the bus waited for its first launch.
    refused: AtomicUsize,
    /// Calls that came while it waited (the checks' hook KIT_TEST_LATE_CALL waits for one).
    calls: AtomicUsize,
    /// How long a start by the bus whose calls were refused stays (QUIET_FOR).
    quiet_for: Duration,
    /// A start by the bus of a kept app (its unit starts it windowless): it goes on, not ends,
    /// once its wait is over with no launch.
    is_kept: bool,
    /// Started by the bus for a call it holds, whose launch is the app's first: it has no other.
    is_for_a_call: bool,
    /// How many threads have replies in hand ([`InHand`]).
    in_hand: (Mutex<usize>, Condvar),
    /// The service that asks this app for the dialogs of others, for the app that shows them.
    dialogs: Option<Arc<dialogs::Service>>,
    /// Files, which serves requests to show an item ([`show`]).
    shows: bool,
}

/// A thread takes replies out of the gate and has not sent them yet: the gate does not show them any
/// more, so whoever closes the connection waits for this too ([`Ended`]). Begun before they are taken,
/// over once they are sent.
struct InHand<'a>(&'a Shared);

impl<'a> InHand<'a> {
    fn new(shared: &'a Shared) -> Self {
        *held(&shared.in_hand.0) += 1;
        Self(shared)
    }

    /// Waits until no thread has any, for RELEASE_WITHIN at most: what is not sent by then is lost.
    fn wait_for_none(shared: &Shared) {
        let (count, cv) = &shared.in_hand;
        let _ = cv.wait_timeout_while(held(count), RELEASE_WITHIN, |n| *n > 0);
    }
}

impl Drop for InHand<'_> {
    fn drop(&mut self) {
        *held(&self.0.in_hand.0) -= 1;
        self.0.in_hand.1.notify_all();
    }
}

/// A reply in hand from before it waits for the app's code until it is sent, held by what sends it.
struct Promised(Arc<Shared>);

impl Promised {
    fn new(shared: &Arc<Shared>) -> Self {
        // Given back by this one's end.
        std::mem::forget(InHand::new(shared));
        Self(Arc::clone(shared))
    }
}

impl Drop for Promised {
    fn drop(&mut self) {
        drop(InHand(&self.0));
    }
}

/// Where the app's code stands, for a start by the bus: this file's head says what each means.
/// Another kind of start has nothing that waits, and begins as `Loaded`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Code {
    Loads,
    Loaded,
    Failed,
    Stopping,
}

impl Code {
    /// The answer to a launch the app was given.
    fn given(self) -> Answer {
        match self {
            Code::Loads | Code::Loaded => Answer::Taken,
            Code::Failed => Answer::DidNotStart,
            Code::Stopping => Answer::Ending,
        }
    }

    /// The answer to one it was not given, the gate being shut.
    fn not_given(self) -> Answer {
        match self {
            Code::Failed => Answer::DidNotStart,
            _ => Answer::Ending,
        }
    }
}

/// What a launch is answered, when it is not refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Taken,
    DidNotStart,
    Ending,
}

impl Answer {
    fn result(self, id: &str) -> Result<EncodedBody, MethodError> {
        match self {
            Answer::Taken => Ok(EncodedBody::empty()),
            Answer::DidNotStart => Err(MethodError::custom(launch::DID_NOT_START, id.to_string())),
            Answer::Ending => Err(MethodError::custom(launch::ENDING, "the app is ending: the launch did not reach it; start it again")),
        }
    }
}

/// What may settle where the app's code stands ([`Gate::settle`]). From `Unserved` on, each shuts the
/// gate too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moment {
    /// The code has loaded ([`app_loaded`]).
    Loaded,
    /// It has failed to.
    Failed,
    /// LOADED_WITHIN has passed since the first launch that waits.
    Bound,
    /// The start has no thread, or no name, to serve with: it fails.
    Unserved,
    /// A stop signal ([`release`]), or the end of a start by the bus that opened nothing
    /// ([`first_call`]).
    Stopped,
    /// The person closed or quit the app ([`release`]).
    Closed,
    /// The serving thread has ended: asked to, and all is settled; or by a panic, or the bus's end, and
    /// the app goes on with the launches it has. That settles nothing.
    Lost,
}

/// One of [`Shared`]'s locks (or the record of what serves the name), poisoned or not: see
/// [`Shared`] for why a poisoned one is taken.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Who has a name on the bus, followed on one connection.
struct Owner {
    changes: SubscriptionId,
    owner: Mutex<Option<String>>,
}

impl Owner {
    fn follow(conn: &Connection, name: &str) -> rune_dbus::Result<Owner> {
        let rule = MatchRule::signal().sender(BUS).path(BUS_PATH).interface(BUS).member("NameOwnerChanged").arg(0, name);
        // The changes first, so that none is missed after the answer.
        let changes = conn.subscribe(rule, SETUP_WITHIN)?;
        let owner = match conn.call::<_, String>(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(name,), SETUP_WITHIN) {
            Ok(owner) => Some(owner),
            Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => None,
            Err(e) => return Err(e),
        };
        Ok(Owner { changes, owner: Mutex::new(owner) })
    }

    /// Reads what changed: whether it was somebody else's meanwhile.
    fn read(&self, conn: &Connection) -> bool {
        let mut is_other = false;
        while let Some(change) = conn.try_next_signal(self.changes) {
            // The sender a rule names is checked here too.
            if change.header.sender.as_deref() != Some(BUS) {
                continue;
            }
            let Ok((_, _, owner)) = change.decode_body::<(String, String, String)>() else { continue };
            let owner = Some(owner).filter(|owner| !owner.is_empty());
            is_other |= std::mem::replace(&mut *held(&self.owner), owner.clone()) != owner;
        }
        is_other
    }

    fn is(&self, unique: &str) -> bool {
        held(&self.owner).as_deref() == Some(unique)
    }
}

/// The gate, under its lock (`Shared::gate`). `R`: a reply, or its stand-in in the tests.
struct Gate<R = Reply> {
    /// `closing` has begun, or a start by the bus has decided its end: calls are answered `Ending`,
    /// and the name is let go. [`Self::settle`] sets it, and a call checks it and gives its
    /// launch under the same hold, so no launch is given once it is set. What is done under it is
    /// short: a launch put in the queue to the app's thread.
    is_shut: bool,
    /// A launch was given under the gate. A start by the bus reads it under the gate as it decides
    /// its end ([`first_call`]): a launch given before then is the start's first, though its call
    /// has not yet noted it (`Outcome::taken` comes once the gate is let go).
    has_given: bool,
    code: Code,
    /// The replies of the launches given while the code loads.
    ///
    /// What bounds them is the rate (kit_core::launch, rule 4), which every launch passed: 10 a second
    /// from one caller and 50 from all, so some 550 at most in LOADED_WITHIN, of under 100 bytes each.
    waiting: Vec<R>,
    /// When their wait ends whatever the code does: LOADED_WITHIN after the first of them.
    until: Option<rune_core::time::Instant>,
    /// The reply of the one open being judged off the serving thread, until it is answered: by the
    /// thread that judges it ([`Deferred::answer`]), or as the gate shuts.
    judged: Option<R>,
}

impl<R> Gate<R> {
    fn new(code: Code) -> Self {
        Self { is_shut: false, has_given: false, code, waiting: Vec::new(), until: None, judged: None }
    }

    /// The one place where the code's state moves, and the replies whose answer that decides taken out,
    /// each with its answer, to be sent once the gate is let go. It moves once: the first moment that
    /// says anything wins, so a stop that came before the wait's bound is a stop, whichever thread
    /// comes to it first.
    ///
    /// `take_back` takes back the launches the app's thread was not handed yet, and says whether it
    /// could (launches.rs): called under the gate, so that no other is given meanwhile.
    fn settle(&mut self, moment: Moment, take_back: impl FnOnce() -> bool) -> Vec<(R, Answer)> {
        if self.code == Code::Loads {
            self.code = match moment {
                Moment::Loaded | Moment::Bound | Moment::Closed => Code::Loaded,
                Moment::Failed | Moment::Unserved => Code::Failed,
                Moment::Stopped => {
                    if take_back() {
                        Code::Stopping
                    } else {
                        Code::Loaded
                    }
                }
                Moment::Lost => Code::Loads,
            };
        }
        let code = self.code;
        let mut answers = Vec::new();
        if code != Code::Loads {
            self.until = None;
            answers.extend(self.waiting.drain(..).map(|reply| (reply, code.given())));
        }
        if matches!(moment, Moment::Unserved | Moment::Stopped | Moment::Closed | Moment::Lost) {
            self.is_shut = true;
            answers.extend(self.judged.take().map(|reply| (reply, code.not_given())));
        }
        answers
    }

    /// The reply of a launch just given, its answer not known yet.
    fn wait(&mut self, reply: R) {
        self.waiting.push(reply);
        self.until.get_or_insert_with(|| rune_core::time::now() + loaded_within());
    }
}

/// Replies taken out of the gate with their answers, counted as in hand until they are sent.
struct Answers<'a> {
    shared: &'a Shared,
    replies: Vec<(Reply, Answer)>,
    /// How the code's state was moved, when it was, for the trace.
    how: Option<&'static str>,
    _in_hand: InHand<'a>,
}

impl Answers<'_> {
    /// No lock of ours is held.
    fn send(mut self) {
        if !self.replies.is_empty() {
            answers_held();
        }
        let answered = self.replies.len();
        for (reply, answer) in self.replies.drain(..) {
            send_reply(self.shared, reply, answer.result(&self.shared.id));
        }
        if let Some(how) = self.how
            && is_traced()
        {
            let ms = self.shared.began.elapsed().as_secs_f64() * 1000.0;
            eprintln!(r#"{{"event":"trace-launch","what":"code","how":"{how}","ms":{ms:.1},"answered":{answered}}}"#);
        }
    }
}

/// [`Gate::settle`], under the gate's lock (`gate`): what is returned is sent once the locks are let go.
fn settle_under<'a>(shared: &'a Shared, gate: &mut Gate, moment: Moment) -> Answers<'a> {
    let in_hand = InHand::new(shared);
    let was = gate.code;
    let replies = gate.settle(moment, crate::launches::take_back);
    let how = (was != gate.code).then_some(match (moment, gate.code) {
        (Moment::Loaded, _) => "loaded",
        (Moment::Bound, _) => "bound",
        (Moment::Failed, _) => "failed",
        (Moment::Unserved, _) => "unserved",
        (_, Code::Stopping) => "taken-back",
        _ => "ended",
    });
    if gate.is_shut {
        // The serving thread lets the name go.
        shared.wakeup.wake();
    }
    Answers { shared, replies, how, _in_hand: in_hand }
}

/// Settles where the app's code stands, by what has happened, and answers what that decides. No lock of
/// ours is held.
fn settle(shared: &Shared, moment: Moment) {
    let answers = settle_under(shared, &mut held(&shared.gate), moment);
    answers.send();
}

/// Where a call that has come stands with a start by the bus's first launch ([`Shared::came`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Came {
    /// The start waits for its first launch, and this call's outcome decides it.
    First,
    /// Another call's outcome decides it, or it is decided: an ordinary call.
    Other,
    /// The quiet time of a start that is not kept (or whose serving thread is gone) is over: its end
    /// is decided by time, whether [`first_call`] has woken to it yet or not. The call is answered
    /// `Ending`, as one after the gate shuts. A kept app's call then finds it gone on: `Other`.
    Over,
}

/// The first launch of a start by the bus (`--from-bus`), as the serving thread sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum First {
    /// No call has come.
    Waiting,
    /// A call has come and is being judged: only its outcome decides. With the instant the quiet
    /// time began, when one had (an earlier call refused, or none within FIRST_CALL_WITHIN).
    Came(Option<Instant>),
    /// One was taken: its launch is the app's first.
    Taken,
    /// No call so far was taken, and the quiet time began at this instant: the first refused call,
    /// or the end of FIRST_CALL_WITHIN with none for an app that is not kept (T584). Later
    /// refused calls never move it, so no client can keep the start from its end.
    Refused(Instant),
    /// The start went on without one: later calls are ordinary.
    Over,
}

impl Shared {
    /// Notes that a call has come, if the start waits for its first launch: until its outcome is
    /// noted ([`Outcome`]), nothing else decides. A call that comes once the quiet time is over
    /// moves nothing (T584): it is answered `Ending`. `first_call` is woken, so that the trace's
    /// `came_ms` is when it came.
    fn came(&self) -> Came {
        let (lock, cv) = &self.first;
        let mut first = held(lock);
        self.calls.fetch_add(1, Ordering::AcqRel);
        let came = match *first {
            First::Waiting => {
                *first = First::Came(None);
                Came::First
            }
            First::Refused(at) if at.elapsed() < self.quiet_for => {
                *first = First::Came(Some(at));
                Came::First
            }
            // Over for a kept app with its serving thread: it goes on as `first_call` would decide
            // (its waking may come later), decided here under the same lock as the time, so that
            // this call is an ordinary launch of the running app, not an `Ending` it is not.
            First::Refused(_) if self.is_kept && !self.gone.load(Ordering::Acquire) => {
                *first = if held(&self.gate).has_given { First::Taken } else { First::Over };
                Came::Other
            }
            First::Refused(_) => Came::Over,
            _ => Came::Other,
        };
        cv.notify_all();
        came
    }

    /// Notes the outcome of the call that `came` first, or a launch taken by any call: a launch
    /// taken is the start's first, whatever the state then (another call judged as the first, or
    /// its refusal already noted, T584); a refusal decides only for the call that came first.
    /// Nothing once the start has gone on (`Over`).
    fn decided(&self, is_taken: bool) {
        let (lock, cv) = &self.first;
        let mut first = held(lock);
        match (*first, is_taken) {
            (First::Waiting | First::Came(_) | First::Refused(_), true) => *first = First::Taken,
            (First::Came(quiet_from), false) => {
                *first = First::Refused(quiet_from.unwrap_or_else(Instant::now));
                self.refused.fetch_add(1, Ordering::AcqRel);
            }
            _ => return,
        }
        cv.notify_all();
    }

    /// The start has something else to do than a launch (a dialog for another app): one of a kept app goes on
    /// at once, without a window.
    fn goes_on(&self) {
        let (lock, cv) = &self.first;
        let mut first = held(lock);
        if self.is_kept && matches!(*first, First::Waiting | First::Refused(_)) {
            *first = First::Over;
            cv.notify_all();
        }
    }

    /// Whether the name is not known to be owned yet and the call was not sent to it (the bus
    /// routes a call sent to the name only to its owner).
    fn is_unowned(&self, ctx: &CallContext<'_>) -> bool {
        !self.serving.load(Ordering::Acquire) && ctx.header.destination.as_deref() != Some(self.id.as_str())
    }

    /// What a call is answered that is not taken, when it is not: the gate is shut (read under it, at
    /// the top of the handler, before anything of the call is read, and again where its launch would
    /// be given), or the name is not owned.
    fn closed(&self, gate: &Gate, ctx: &CallContext<'_>) -> Option<Answer> {
        if gate.is_shut {
            return Some(gate.code.not_given());
        }
        self.is_unowned(ctx).then_some(Answer::Ending)
    }

    /// Wakes `first_call` when the serving thread ends.
    fn set_gone(&self) {
        self.gone.store(true, Ordering::Release);
        drop(held(&self.first.0));
        self.first.1.notify_all();
    }
}

/// The outcome of a call that came while the start waited for its first launch: refused on every
/// way out of the handler but a launch given to the app (an error, a body that does not decode,
/// `Ending`, a panic), so that no timer is needed to end the wait. The bus library catches no
/// panic (rune-dbus, server.rs, `dispatch_method_call`): one unwinds the serving thread, whose
/// guard ([`Ended`]) then marks it gone, which ends the wait too. An open judged off the serving
/// thread carries its outcome to the thread that answers it, and a panic there drops it: refused.
struct Outcome {
    shared: Arc<Shared>,
    is_first: bool,
}

impl Outcome {
    /// A launch given. The start has its first launch whether this call was its first or came
    /// while the first, an open, was judged off the serving thread, before or after that open's
    /// refusal was noted (T584): the serving thread takes other calls meanwhile, and the first of
    /// them taken is the start's first launch. The open's own outcome then decides nothing.
    fn taken(mut self) {
        self.shared.decided(true);
        self.is_first = false;
    }
}

impl Drop for Outcome {
    fn drop(&mut self) {
        if self.is_first {
            self.shared.decided(false);
        }
    }
}

static SERVING: Mutex<Option<Arc<Shared>>> = Mutex::new(None);

/// Owns `id` on the session bus and serves the application interface, or hands `own` (this
/// start's launch; None for a start with none) to the process that already owns it. No session
/// bus, or an id that makes no object path: this process is the first, and owns nothing (said in
/// one line).
///
/// `from_bus`: started by the bus for a call it holds (`--from-bus`; T558, docs/proposals/
/// opens.md, option C), with the launch a start with none would act on: None for a kept app
/// (started windowless), an activate for one that is not kept. Only which of the two it is is
/// read here: once it owns its name, the start waits for its first call, with no window and none
/// of the app's code run ([`first_call`]); a call taken is the app's first launch, and an app that
/// is not kept opens nothing without one (T584), so its activate is never acted on here. It is
/// what lib.rs acts on when this process serves no name.
pub(crate) fn claim(id: &str, own: Option<&Launch>, actions: Vec<Action>, opens: Opens, from_bus: Option<Option<Launch>>) -> Claim {
    let began = Instant::now();
    // Read here first: later it is asked on other threads.
    is_traced();
    let claim = claim_name(id, own, actions, opens, from_bus);
    if is_traced() {
        eprintln!(r#"{{"event":"trace-launch","what":"claimed","ms":{:.3}}}"#, began.elapsed().as_secs_f64() * 1000.0);
    }
    claim
}

/// The claim of a start that owns no name, `why` its line. The app goes on without one, but for its
/// own unit's start (`unit`, the start being in it): the unit starts with the name (Type=dbus), so
/// the manager would end the app under the person's hands once its time to start is over, and the
/// launches that wait for it would wait till then. That start fails at once, and they are told
/// ([`did_not_start`]).
fn unnamed(unit: Option<&str>, why: String) -> Claim {
    if let Some(unit) = unit {
        return Claim::Refused(format!("{why}; {unit} cannot start without it"));
    }
    eprintln!("kit: {why}");
    Claim::First
}

fn claim_name(id: &str, own: Option<&Launch>, actions: Vec<Action>, opens: Opens, from_bus: Option<Option<Launch>>) -> Claim {
    let Some(path) = object_path(id) else {
        eprintln!("kit: {} is not a bus name: this process owns nothing on the session bus", launch::printable(id));
        return Claim::First;
    };
    let bus = BusAt::of(|k| std::env::var_os(k));
    let conn = match bus.connect(SETUP_WITHIN) {
        Ok(c) => c,
        Err(e) => {
            let unit = shipped_unit(id);
            let unit = unit.as_deref();
            let is_in = match own_route(unit) {
                Route::Unknown => return unknown_route(id, unit.unwrap_or_default()),
                Route::Claim => unit,
                Route::ThroughUnit => None,
            };
            return unnamed(is_in, format!("no session bus ({}): {id} owns no name there, and a second start of it starts a second process", launch::printable(&e.to_string())));
        }
    };
    // Listed before the name is asked for, and until this start ends or lets the name go: held here
    // and by what serves, so that every way out that does not own the name removes the file.
    let sandbox = sandbox_of(&conn, id);
    // In a sandbox `/usr` is the platform's, and no unit of the app's is ours to go through.
    let shipped = if matches!(sandbox, Sandbox::None) { shipped_unit(id) } else { None };
    let shipped = shipped.as_deref();
    // Read here, once, and kept: read at the first call, a moment with no free descriptor would
    // have every launch refused until the app ends.
    is_in_own_user_namespace();
    match own_route(shipped) {
        Route::ThroughUnit => return through_unit(&conn, id, shipped.unwrap_or_default(), own),
        Route::Unknown => return unknown_route(id, shipped.unwrap_or_default()),
        Route::Claim => {}
    }

    // What serving needs, before the name is asked for: a process that cannot serve owns nothing.
    // In a sandbox nothing is asked about a caller, so no second connection is made.
    let credentials = if matches!(sandbox, Sandbox::None) {
        let Ok(credentials) = bus.connect(SETUP_WITHIN) else {
            return unnamed(shipped, format!("{id} could not open a second connection to the session bus, to read its callers: it owns no name there"));
        };
        if let Some(missing) = no_process_fd(&credentials) {
            return unnamed(shipped, format!("{id} owns no name on the session bus: {missing}; every launch from another process would be refused"));
        }
        Some(credentials)
    } else {
        None
    };
    let Ok(wakeup) = Wakeup::new() else {
        return unnamed(shipped, format!("{id} cannot serve its name (no wakeup descriptor): it owns no name on the session bus"));
    };
    let first = if from_bus.is_some() { First::Waiting } else { First::Over };
    let shared = Arc::new(Shared {
        id: id.to_string(),
        serving: AtomicBool::new(false),
        began: Instant::now(),
        gate: Mutex::new(Gate::new(if from_bus.is_some() { Code::Loads } else { Code::Loaded })),
        wakeup,
        released: (Mutex::new(false), Condvar::new()),
        first: (Mutex::new(first), Condvar::new()),
        in_hand: (Mutex::new(0), Condvar::new()),
        dialogs: dialogs::Service::follow(&conn, id, &sandbox),
        shows: show::Show::serves(id, &sandbox),
        gone: AtomicBool::new(false),
        refused: AtomicUsize::new(0),
        calls: AtomicUsize::new(0),
        quiet_for: quiet_for(),
        is_kept: matches!(from_bus, Some(None)),
        is_for_a_call: matches!(from_bus, Some(Some(_))),
    });
    // Served before the name is asked for, so that a call that comes with the name finds it (the
    // bus may hand it over while the name is being asked for). Until the name is owned, only a
    // call sent to the name is taken: one sent to this start's unique name gets `Ending`.
    // One count of reads stuck in the kernel for the app, its judging of opens and its reads of
    // callers' roots together (kit_core::stuck).
    let stuck = Stuck::default();
    let judge = Judge::new(opens, stuck.clone());
    let callers = Arc::new(Callers::new(stuck, sandbox.clone(), bus, credentials));
    if shared.shows {
        conn.serve_at(&path, show::Show::new(Arc::clone(&callers), Arc::clone(&shared)));
    }
    if let Some(service) = &shared.dialogs {
        conn.serve_at(&path, dialogs::Dialogs::new(Arc::clone(service), Arc::clone(&callers), Arc::clone(&shared)));
    }
    conn.serve_at(&path, Application::new(id, Arc::clone(&shared), actions, judge, callers));

    // The name asked for and not known to be had: it may be all the same, and a launch have come with
    // it. That one is told; and a start by the bus, which is for the launches that wait for the name,
    // does not go on without it.
    let not_named = |why: String| {
        settle(&shared, Moment::Unserved);
        if from_bus.is_some() {
            return Claim::Refused(format!("{why}: started by the bus, it does not go on"));
        }
        unnamed(shipped, why)
    };
    let mut deadline = Instant::now() + HANDOVER_WITHIN;
    let mut is_last = false;
    let mut is_unlisted;
    loop {
        match conn.request_name(id, fdo::REQUEST_NAME_DO_NOT_QUEUE, SETUP_WITHIN) {
            Ok(fdo::REQUEST_NAME_REPLY_PRIMARY_OWNER) => {
                let owned_at = Instant::now();
                let claim = serve(conn, id.to_string(), Arc::clone(&shared), sandbox);
                return match from_bus {
                    Some(_) if claim == Claim::First && shared.serving.load(Ordering::Acquire) => first_call(&shared, owned_at),
                    _ => claim,
                };
            }
            Ok(fdo::REQUEST_NAME_REPLY_EXISTS) => match forward(&conn, id, own, shipped, Route::Claim, &sandbox) {
                Forward::Done(claim) => return claim,
                // An owner that is not listed may be one that is ending: the same wait.
                again => {
                    is_unlisted = matches!(again, Forward::NotListed);
                    if let Forward::OwnerGone(waited) = again {
                        deadline += waited;
                    }
                    if is_last {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                    // One last ask after the last wait.
                    is_last = Instant::now() >= deadline;
                }
            },
            Ok(other) => return not_named(format!("the session bus answered {other} when {id} asked for its name: it owns nothing there")),
            Err(e) => return not_named(format!("{id} could not ask for its name on the session bus ({}): it owns nothing there", launch::printable(&e.to_string()))),
        }
    }
    if is_unlisted {
        return Claim::Refused(format!("{id} is held on the session bus by a program that is not a copy of this app: nothing was sent to it"));
    }
    Claim::Refused(format!("{id} has not let its name go after {} s: start it again", HANDOVER_WITHIN.as_secs()))
}

/// Whether this process is in a Flatpak's sandbox, from its own root. A root that cannot be read is
/// not a sandbox's.
pub(crate) fn is_sandboxed() -> bool {
    let root = copies::root();
    if root == Path::new("/") { our_root().is_some_and(|(_, has_info)| *has_info) } else { root.join(".flatpak-info").exists() }
}

/// A line in the login service's list, that a sign-out, a restart or a shutdown would cut `text`
/// short: there until what is returned is closed. Or why there is none. No password is asked for: a
/// caller the service would ask for one is refused.
pub(crate) fn work_line(text: &str) -> Result<OwnedFd, String> {
    let conn = Connection::system_timeout(SETUP_WITHIN).map_err(|e| launch::printable(&e.to_string()))?;
    let who = crate::first_content::app_id().unwrap_or("an app");
    let args = ("shutdown", who, launch::printable(text), "block-weak");
    conn.call(Some(LOGIN), "/org/freedesktop/login1", Some("org.freedesktop.login1.Manager"), "Inhibit", &args, WORK_LINE_WITHIN)
        .map_err(|e| launch::printable(&e.to_string()))
}

/// This start's listing for its copies, in a sandbox (T661). Where the root cannot be read, callers
/// are asked about as outside one, and refused where they cannot be read. A sandboxed start that
/// cannot list itself says once why. It then runs if the app's name is free, and ends if it is held
/// ([`forward`]).
fn sandbox_of(conn: &Connection, id: &str) -> Sandbox {
    if !is_sandboxed() {
        return Sandbox::None;
    }
    let root = copies::root();
    let began = Instant::now();
    let bus: Result<String, _> = conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetId", &(), SETUP_WITHIN);
    let listed = bus
        .map_err(|e| format!("the session bus did not give its id: {}", launch::printable(&e.to_string())))
        .and_then(|bus| Copies::list(&root, id, own_uid(), &bus, conn.unique_name().unwrap_or("")));
    if is_traced() {
        eprintln!(r#"{{"event":"trace-launch","what":"listed","is_listed":{},"ms":{:.3}}}"#, listed.is_ok(), began.elapsed().as_secs_f64() * 1000.0);
    }
    match listed {
        Ok(copies) => Sandbox::Listed(Arc::new(copies)),
        Err(why) => {
            eprintln!("kit: {id} could not list itself for its other copies ({why}): while it is open, starting it again does nothing");
            Sandbox::Alone
        }
    }
}

/// The app's first frame is on screen: the serving thread then removes the files of copies that
/// did not end well. Nothing outside a sandbox.
pub(crate) fn first_frame() {
    if copies::first_frame()
        && let Some(shared) = held(&SERVING).as_ref()
    {
        shared.wakeup.wake();
    }
}

/// What is missing for reading callers through process descriptors, if anything: the bus is
/// asked for this connection's own credentials.
fn no_process_fd(conn: &Connection) -> Option<String> {
    let Some(me) = conn.unique_name() else { return Some("the session bus gave this process no name".into()) };
    let creds: Result<VarDict, _> = conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetConnectionCredentials", &(me,), CREDENTIALS_WITHIN);
    match creds {
        Ok(c) if matches!(c.get("ProcessFD").cloned().map(Value::into_unwrapped), Some(Value::Fd(_))) => None,
        Ok(_) => Some("the session bus gives no process descriptors (ProcessFD: it needs Linux 6.5, with dbus-broker 34 or dbus-daemon 1.16)".into()),
        Err(e) => Some(format!("the session bus would not give credentials ({})", launch::printable(&e.to_string()))),
    }
}

/// The serving thread's end, on every way out of it: the connection closed, the name counted as
/// let go, and the thread as gone.
///
/// Closed here, and not only by the thread's last line: the connection is shared by its clones
/// (rune-dbus: `Connection` is an `Arc` of one socket, which closes only as the last clone goes),
/// and a deferred open's reply holds one. A thread unwound by a panic would otherwise leave the
/// socket open, and the name owned with nobody reading it, until that reply is sent, up to
/// JUDGE_WITHIN later. The gate is shut first, if it is not yet (after a panic), and the open still
/// being judged answered `Ending` (our launcher sends it again, and the bus starts a process for the
/// name the close lets go): no launch is given by a process that no longer serves its name.
///
/// This start's file among its copies goes after the name, and before the thread is counted as gone:
/// a start that ends unseen may exit right after that.
struct Ended {
    shared: Arc<Shared>,
    conn: Connection,
    sandbox: Sandbox,
    /// The thread was made, and runs.
    is_serving: bool,
}

impl Drop for Ended {
    fn drop(&mut self) {
        // First: its answer goes over this connection, and none is taken in after it.
        if self.shared.shows {
            show_requests::requests().quit(false);
        }
        settle(&self.shared, if self.is_serving { Moment::Lost } else { Moment::Unserved });
        if !self.is_serving {
            // What the bus held is told the same: it hands that over as it gives the name, so once it
            // has answered one more question, all of it has been read.
            let _ = self.conn.name_has_owner(&self.shared.id, RELEASE_WITHIN);
        }
        connection_closes();
        InHand::wait_for_none(&self.shared);
        self.conn.close();
        if self.shared.dialogs.is_some() {
            // None can come or be answered any more.
            file_requests::requests().service_gone();
        }
        self.sandbox.unlist();
        set_released(&self.shared);
        self.shared.set_gone();
    }
}

/// The name of the thread that serves the name.
const SERVING_THREAD: &str = "kit-launches";

/// Pumps the connection on a thread of its own: what came with the name first, then as it comes.
fn serve(conn: Connection, id: String, shared: Arc<Shared>, sandbox: Sandbox) -> Claim {
    let ours = Arc::clone(&shared);
    let name = id.clone();
    shared.serving.store(true, Ordering::Release);
    if matches!(sandbox, Sandbox::Listed(_)) {
        copies::want_removal();
    }
    // Made before the thread, and dropped with its closure if there is none: a call that came with the
    // name may wait for its answer already.
    let ended = Ended { shared: Arc::clone(&ours), conn: conn.clone(), sandbox: sandbox.clone(), is_serving: false };
    let run = move || {
        // First, so that it is dropped last, on every way out (a panic in a handler included).
        let mut ended = ended;
        ended.is_serving = true;
        let conn = conn;
        if serving_ends_at_once() {
            return;
        }
        let mut is_released = false;
        // A call the bus held until the name was owned may have been read with its answer.
        let mut gone = conn.pump_incoming().is_err();
        while !gone {
            if let Some(service) = &ours.dialogs {
                service.read(&conn);
            }
            if !is_released && is_shut(&ours) {
                // The name first: from its release on, the bus holds launches for the app's next
                // process (its unit, Type=dbus, is stopped and started again behind it). Calls it
                // had already routed here, read during the release (the bus library dispatches
                // what it reads while it waits for an answer) and after it, are answered `Ending`
                // with nothing of them judged (Application::call), which our launcher sends again.
                hold_before_release();
                is_released = true;
                // Any answer says the name is not ours any more. With none, it may still be: the
                // connection is closed, which lets it go, before anything counts it as gone.
                if let Err(e) = conn.release_name(&name, RELEASE_WITHIN) {
                    eprintln!("kit: the session bus did not confirm that {name} let its name go ({}): its connection is closed", launch::printable(&e.to_string()));
                    // `ended` does the rest, in this order: closed, the file gone, released.
                    break;
                }
                // After the name: a copy that met an owner not listed would send it nothing.
                sandbox.unlist();
                set_released(&ours);
                drain(&conn);
                // Read no more: nothing is answered from here on, by this thread or any other.
                break;
            }
            let mut sources = [PollSource::read(conn.as_fd()), PollSource::read(ours.wakeup.as_fd())];
            // An interrupted wait is retried inside poll_until (rune-dbus, src/poll.rs): an error
            // here is the descriptors' own.
            let until = held(&ours.gate).until;
            if poll_until(&mut sources, until).is_err() {
                break;
            }
            if until.is_some_and(|until| rune_core::time::now() >= until) {
                settle(&ours, Moment::Bound);
            }
            if sources[1].is_readable() {
                ours.wakeup.clear();
                if copies::take_due()
                    && let Sandbox::Listed(copies) = &sandbox
                {
                    let removed = copies.remove_left();
                    if is_traced() {
                        match removed {
                            Ok(n) => eprintln!(r#"{{"event":"trace-launch","what":"left-files","removed":{n}}}"#),
                            Err(e) => eprintln!(r#"{{"event":"trace-launch","what":"left-files","error":"{}"}}"#, launch::printable(&e.to_string())),
                        }
                    }
                }
            }
            if sources[0].is_readable() && conn.pump_incoming().is_err() {
                gone = true;
            }
        }
        if !is_released {
            eprintln!("kit: {name}'s session bus connection ended: launches no longer reach it");
        }
        // The connection is closed by `ended`, on this way out and every other.
    };
    let spawned = if serving_is_unmade() {
        drop(run);
        Err(std::io::Error::other("the checks asked for it (KIT_TEST_SERVING_ENDS)"))
    } else {
        std::thread::Builder::new().name(SERVING_THREAD.into()).spawn(run)
    };
    match spawned {
        Ok(_) => {
            *held(&SERVING) = Some(shared);
            Claim::First
        }
        Err(e) => {
            // `ended` went with the closure: what the app was given has been told that it did not start,
            // and the name is let go. So it does not start, its unit's or not.
            shared.serving.store(false, Ordering::Release);
            Claim::Refused(format!("{id} could not start its thread for launches ({e}): it does not start"))
        }
    }
}

/// A start by the bus waits for its first launch. A call taken is it. With no call within
/// FIRST_CALL_WITHIN, a kept app (its unit starts it windowless) goes on as a start with none, as
/// at sign-in; an app that is not kept opens nothing (T584), whether its serving thread is still
/// there or not: its start may have been made for a message that is no launch (a ping, an
/// introspection, which the bus library answers without a handler of ours), or by hand, and it
/// waits as a start whose calls were refused does. Once a call has come only its outcome decides:
/// a call refused is answered. Then the start stays, serving its name with none of the app's code
/// run, until QUIET_FOR has passed from the first refused call (or from the end of the first
/// wait), however many come after it; a call taken meanwhile is its first launch, and one that
/// comes once that time is over is answered `Ending` ([`Shared::came`]). At the end, decided under
/// `first` and then the gate, a launch given under the gate before then is the start's first, its
/// call's outcome noted or not; with none, a kept app goes on as a start with none (a start of it
/// with no window that met this one meanwhile is then true), and an app that is not kept shuts the
/// gate, lets its name go and ends (`Claim::Answered`). With KIT_TRACE_LAUNCH, one line says when
/// the first call came after the name was owned, and what became of the start.
fn first_call(shared: &Shared, owned_at: Instant) -> Claim {
    let (quiet_for, is_kept) = (shared.quiet_for, shared.is_kept);
    let (lock, cv) = &shared.first;
    let first = held(lock);
    let (mut first, _) = cv.wait_timeout_while(first, FIRST_CALL_WITHIN, |f| *f == First::Waiting && !shared.gone.load(Ordering::Acquire)).unwrap_or_else(PoisonError::into_inner);
    let came_ms = (*first != First::Waiting).then(|| owned_at.elapsed().as_secs_f64() * 1000.0);
    // When the quiet time began (the first refusal, or the end of the first wait) and when the end
    // was decided, on the same clock as `came_ms`: the line written once the start has ended says
    // when it was decided, not when it was written.
    let (quiet_from, decided_at) = (std::cell::Cell::new(None::<Instant>), std::cell::Cell::new(None::<Instant>));
    let ms = |at: Option<Instant>| at.map(|a| format!("{:.2}", a.saturating_duration_since(owned_at).as_secs_f64() * 1000.0)).unwrap_or_else(|| "null".into());
    let trace = |outcome: &str| {
        if is_traced() {
            let came = came_ms.map(|m| format!("{m:.2}")).unwrap_or_else(|| "null".into());
            eprintln!(
                r#"{{"event":"trace-launch","what":"first-call","came_ms":{came},"quiet_from_ms":{},"decided_ms":{},"outcome":"{outcome}","refused":{},"quiet_ms":{}}}"#,
                ms(quiet_from.get()),
                ms(Some(decided_at.get().unwrap_or_else(Instant::now))),
                shared.refused.load(Ordering::Acquire),
                quiet_for.as_millis()
            );
        }
    };
    if *first == First::Waiting {
        if is_kept {
            *first = First::Over;
            drop(first);
            trace("Over");
            return Claim::First;
        }
        // Not kept, no call: no launch is made up for it, its serving thread gone or not. Gone, it
        // ends below at once.
        *first = First::Refused(Instant::now());
    }
    let mut is_late_call_let_in = false;
    loop {
        let is_gone = shared.gone.load(Ordering::Acquire);
        match *first {
            First::Taken => {
                drop(first);
                trace("Taken");
                return Claim::First;
            }
            // A kept app whose quiet time a call found over has gone on (`Shared::came`).
            First::Over => {
                drop(first);
                trace("Kept");
                return Claim::First;
            }
            First::Came(_) if !is_gone => first = cv.wait_while(first, |f| matches!(f, First::Came(_)) && !shared.gone.load(Ordering::Acquire)).unwrap_or_else(PoisonError::into_inner),
            First::Refused(at) if !is_gone && at.elapsed() < quiet_for => {
                let rest = quiet_for.saturating_sub(at.elapsed());
                first = cv.wait_timeout_while(first, rest, |f| *f == First::Refused(at) && !shared.gone.load(Ordering::Acquire)).unwrap_or_else(PoisonError::into_inner).0;
            }
            First::Refused(_) if !is_gone && !is_late_call_let_in && late_call_hook() => {
                is_late_call_let_in = true;
                first = let_late_call_in(shared, first);
            }
            _ => break,
        }
    }
    if let First::Refused(at) = *first {
        quiet_from.set(Some(at));
    }
    decided_at.set(Some(Instant::now()));
    let outcome = if shared.refused.load(Ordering::Acquire) == 0 { "NoCall" } else { "Refused" };
    // The end is decided under `first`, then the gate (Shared: the one place both are held). A
    // call that has given its launch under the gate and not yet noted it (its `taken()` comes once
    // the gate is let go) has given the start its first launch: the start goes on with it. A call
    // that comes from here on finds the state decided, or waits for `first` and then finds the gate
    // shut: none is judged. One that came before, while another call was the start's first, may
    // still be read and judged within its bounds; it is answered `Ending` at the gate. None is
    // taken once the end is decided.
    let mut gate = held(&shared.gate);
    if gate.has_given {
        *first = First::Taken;
        drop(gate);
        drop(first);
        cv.notify_all();
        trace("Taken");
        return Claim::First;
    }
    // Quiet, a kept app: it goes on as a start with none, windowless. Calls from here on are
    // ordinary launches of the running app. Its serving thread gone, it has no name to serve, and
    // ends as below.
    if is_kept && !shared.gone.load(Ordering::Acquire) {
        *first = First::Over;
        drop(gate);
        drop(first);
        trace("Kept");
        return Claim::First;
    }
    // Quiet, an app that is not kept: the start ends as a closing does (T579), with none of the
    // app's code run. The gate is shut while `first` is still held, so that no call is taken from
    // here on: every call from then on, one the bus had routed before the release included, is
    // answered `Ending` with nothing of it judged (our launcher sends it again, to the next
    // process). Then the name goes, what was routed is read (`drain`), and the start ends with
    // status 0.
    //
    // The signals first: the manager's stop that follows the release is this ending, under way
    // (closing.rs), so its handler is in place before anything can let the name go. Nothing there
    // takes a lock of this file or sends on the bus.
    crate::closing::ending_unseen();
    let answers = settle_under(shared, &mut gate, Moment::Stopped);
    *first = First::Over;
    drop(gate);
    drop(first);
    cv.notify_all();
    // An open still being judged is answered once neither lock is held.
    answers.send();
    let within = ENDED_WITHIN + hold();
    let (guard, waited) = cv.wait_timeout_while(held(lock), within, |_| !shared.gone.load(Ordering::Acquire)).unwrap_or_else(PoisonError::into_inner);
    drop(guard);
    if waited.timed_out() {
        eprintln!(
            "kit: the start by the bus had not let its name go and read what was sent to it {} ms after its end was decided: it ends all the same",
            within.as_millis()
        );
    }
    trace(outcome);
    Claim::Answered
}

/// Whether this process serves its name: a start by the bus that does not had no call to wait
/// for (lib.rs, claim).
pub(crate) fn serving() -> bool {
    held(&SERVING).is_some()
}

/// Reads and answers what is on the socket until it has been quiet for DRAIN_QUIET, for at most
/// DRAIN_WITHIN in all.
fn drain(conn: &Connection) {
    let until = rune_core::time::now() + DRAIN_WITHIN;
    // What the library holds already, first. Today it holds no whole call (it reads a frame at a
    // time, and dispatches the calls it reads while it waits for an answer, release_name's
    // included), so this finds nothing; it keeps the drain right if that changes.
    if conn.pump_incoming().is_err() {
        return;
    }
    loop {
        let now = rune_core::time::now();
        if now >= until {
            return;
        }
        let quiet = now + DRAIN_QUIET;
        let deadline = if quiet < until { quiet } else { until };
        let mut sources = [PollSource::read(conn.as_fd())];
        if !matches!(poll_until(&mut sources, Some(deadline)), Ok(true)) || conn.pump_incoming().is_err() {
            return;
        }
    }
}

/// Whether the gate is shut.
fn is_shut(shared: &Shared) -> bool {
    held(&shared.gate).is_shut
}

fn set_released(shared: &Shared) {
    let (done, cv) = &shared.released;
    *held(done) = true;
    cv.notify_all();
}

/// The app's code has loaded, or failed to (Backend::app_loaded).
pub(crate) fn app_loaded(is_loaded: bool) {
    let Some(shared) = held(&SERVING).clone() else { return };
    settle(&shared, if is_loaded { Moment::Loaded } else { Moment::Failed });
}

/// From the start of `closing`: the gate shuts, calls are answered `Ending`, and the name is let go,
/// waited for at most [`RELEASE_WITHIN`].
///
/// An open still being judged off the serving thread is answered `Ending` now, and our launcher sends it
/// again to the next process. Its judging goes on until its verdict or its bound, holding its
/// place in the count of reads until its thread ends (kit_core::stuck); its answering thread then
/// finds nothing to answer.
///
/// The launches that wait for the app's code are settled with it. `is_stopped`: the process was
/// told to end (a stop signal), and not by the person. Then those the app was not handed yet are
/// taken back and answered `Ending`: nothing opened for them, and sent again they are acted on once.
/// They are answered as taken once the app's thread has connected, for it has them, whether its
/// code has loaded to its end or not; and when the person closed or quit the app, which sent again
/// they would open once more.
pub(crate) fn release(is_stopped: bool) {
    let Some(shared) = held(&SERVING).clone() else { return };
    if shared.dialogs.is_some() {
        // Before the name goes: the service sends what is answered `Ending` to the next process.
        file_requests::requests().quit();
    }
    if shared.shows {
        show_requests::requests().quit(!is_stopped);
    }
    settle(&shared, if is_stopped { Moment::Stopped } else { Moment::Closed });
    let (done, cv) = &shared.released;
    let _ = cv.wait_timeout_while(held(done), RELEASE_WITHIN, |is_done| !*is_done);
}

enum Forward {
    Done(Claim),
    /// The owner ended, or is ending, and the call is known not to have reached it: ask for the
    /// name again. With how long a call sent to it waited for that answer, which is not time spent
    /// waiting for the name.
    OwnerGone(Duration),
    /// This start is in a sandbox, and the owner is not listed as a copy of the app: nothing was sent.
    NotListed,
}

/// The unit the owner of the app's name must run in, when the image ships it; in the behaviour
/// checks' build, with KIT_TEST_OWNER_UNCHECKED, any process of the person's will do: the container
/// runs no unit.
fn unit_of_owner(shipped: Option<&str>) -> Option<&str> {
    #[cfg(feature = "test-hooks")]
    if std::env::var_os("KIT_TEST_OWNER_UNCHECKED").is_some() {
        return None;
    }
    shipped
}

/// Why no process is sent a launch for a name.
enum NoOwner {
    /// Nobody holds the name, or its holder has just let it go.
    Gone,
    /// Its holder is going and holds the name until it is gone ([`launch::is_dying`]).
    Dying,
    /// Its holder is not one to send to.
    Not(OwnerRefusal),
    /// The bus did not say who holds it: what it answered instead.
    Unsaid(String),
    /// It is held, and this start, in a sandbox, could not list itself for its other copies.
    Alone,
}

impl NoOwner {
    /// The refusal in words, for the app's log and a terminal.
    fn line(&self, id: &str, shipped: Option<&str>) -> String {
        match self {
            NoOwner::Gone => format!("nobody holds {id} on the session bus: nothing was sent"),
            NoOwner::Dying => format!("{id} is held on the session bus by a process that can be sent nothing: nothing was sent"),
            NoOwner::Unsaid(why) => format!("the session bus did not say which process holds {id} ({why}): nothing was sent"),
            NoOwner::Alone => {
                format!("{id} is held on the session bus, and this start could not list itself for its other copies: it hands nothing over, and ends")
            }
            NoOwner::Not(OwnerRefusal::NotACopy) => format!("{id} is held on the session bus by a program that is not listed as a copy of it: nothing was sent to it"),
            NoOwner::Not(OwnerRefusal::Unknown) => format!("{id} is held on the session bus by a process that could not be read: nothing was sent to it"),
            NoOwner::Not(OwnerRefusal::OtherUser) => format!("{id} is held on the session bus by another user's process: nothing was sent to it"),
            NoOwner::Not(OwnerRefusal::Sandboxed(cgroup)) => {
                format!("{id} is held on the session bus by a sandboxed app ({}): nothing was sent to it", launch::printable(cgroup))
            }
            NoOwner::Not(OwnerRefusal::NotTheUnit(cgroup)) => format!(
                "{id} is held on the session bus by another program ({}), not by the app's own {}: nothing was sent to it; end that program and start the app again",
                launch::printable(cgroup),
                shipped.unwrap_or_default()
            ),
        }
    }
}

/// The process that holds `id`, by its own name on the bus, once it is checked as one to send a
/// launch to ([`launch::check_owner_read`]). `shipped`: the app's unit, when the image ships it.
/// `sandbox`: this process's, where the owner must be a listed copy, and a start not listed itself
/// hands nothing over. A launch goes to the name given here, never to `id`, which may change hands
/// between the check and the call.
fn checked_owner(conn: &Connection, id: &str, shipped: Option<&str>, sandbox: &Sandbox) -> Result<String, NoOwner> {
    // One count for the process: an owner whose root never answers, asked for again and again,
    // leaves no more threads waiting than that. Several files may go to one owner at one moment, so
    // each look waits its turn; no caller of this is the thread that serves the app's launches.
    static STUCK: OnceLock<Stuck> = OnceLock::new();
    let owner: Result<String, _> = conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(id,), CREDENTIALS_WITHIN);
    let owner = match owner {
        Ok(o) => o,
        Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => return Err(NoOwner::Gone),
        Err(e) => return Err(NoOwner::Unsaid(launch::printable(&e.to_string()))),
    };
    if matches!(sandbox, Sandbox::Alone) {
        return Err(NoOwner::Alone);
    }
    let mut is_dying = false;
    let read = sandbox.look(&owner).unwrap_or_else(|| match process_of(conn, &owner, CREDENTIALS_WITHIN) {
        Ok((uid, fd)) => {
            let read = read_process(fd.as_fd(), uid, own_uid(), STUCK.get_or_init(Stuck::in_turn));
            // Last, so that little time is left between this and the call.
            is_dying = process_is_dying(fd.as_fd(), read == Read::Unreadable);
            if has_ended(fd.as_fd()) {
                is_dying = false;
                Read::Ended
            } else {
                read
            }
        }
        Err(read) => read,
    });
    if is_traced() {
        eprintln!(r#"{{"event":"trace-launch","what":"owner","read":"{}"}}"#, if is_dying { "Dying" } else { read.kind() });
    }
    // Nothing is sent to it, so the launch can go to the next process and is never acted on twice. One
    // that crashes after this look may have crashed over the launch itself: that is not known, and is
    // said so ([`AfterCall::Unknown`]).
    if is_dying {
        return Err(NoOwner::Dying);
    }
    // Ended: a name goes with its process, a moment later. The app's unit may be started again
    // before the bus has dropped what answered for the start that failed ([`did_not_start`]).
    if matches!(read, Read::Gone | Read::Ended) {
        return Err(NoOwner::Gone);
    }
    if read == Read::Unreadable {
        // The owner may have ended between the two questions: if the name has gone, or another
        // now holds it, ask for the name again.
        match conn.call::<_, String>(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(id,), CREDENTIALS_WITHIN) {
            Ok(o) if o == owner => {}
            Ok(_) => return Err(NoOwner::Gone),
            Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => return Err(NoOwner::Gone),
            Err(e) => return Err(NoOwner::Unsaid(launch::printable(&e.to_string()))),
        }
    }
    launch::check_owner_read(&read, own_uid(), unit_of_owner(shipped)).map_err(NoOwner::Not)?;
    Ok(owner)
}

/// A line in the log. (An app whose error output is closed goes on.)
fn say_not_opened(why: &str) {
    let _ = writeln!(std::io::stderr(), "kit: Settings was not opened: {}", launch::printable(why));
}

/// The error's name, as [`launch::after_call`] reads it: None when no answer came in time.
fn call_error(e: &rune_dbus::Error) -> Option<String> {
    match e {
        rune_dbus::Error::TimedOut => None,
        rune_dbus::Error::MethodError { name, .. } => Some(name.to_string()),
        _ => Some("org.freedesktop.DBus.Error.Disconnected".to_string()),
    }
}

/// Hands this start's launch to the owner of `id`, once the owner is checked. `shipped`: the
/// app's unit, when the image ships it.
/// `route`: this start's own (Claim inside the app's unit, ThroughUnit from a terminal).
/// `sandbox`: this start's ([`checked_owner`]).
fn forward(conn: &Connection, id: &str, own: Option<&Launch>, shipped: Option<&str>, route: Route, sandbox: &Sandbox) -> Forward {
    let owner = match checked_owner(conn, id, shipped, sandbox) {
        Ok(owner) => owner,
        Err(NoOwner::Gone | NoOwner::Dying) => return Forward::OwnerGone(Duration::ZERO),
        Err(NoOwner::Not(OwnerRefusal::NotACopy)) => return Forward::NotListed,
        Err(why) => {
            let is_held_elsewhere = matches!(&why, NoOwner::Not(r) if launch::is_held_elsewhere(route, shipped, r));
            let line = why.line(id, shipped);
            return Forward::Done(if is_held_elsewhere { Claim::Yielded(line) } else { Claim::Refused(line) });
        }
    };
    // A start with no launch of its own (--windowless: the session's, at sign-in) asks nothing of
    // the app that already runs. Through its unit, it asks the manager whether that is the app: what
    // answers for a start that failed ([`did_not_start`]) holds the name in the same unit. With no
    // answer it is not known, and never said to be a success.
    let Some(own) = own else {
        if route != Route::ThroughUnit {
            return Forward::Done(Claim::Forwarded);
        }
        return match shipped.and_then(|unit| unit_run(conn, unit, Instant::now() + UNIT_READ_WITHIN)) {
            Some(run) if run.did_start() => Forward::Done(Claim::Forwarded),
            Some(_) => Forward::OwnerGone(Duration::ZERO),
            None => Forward::Done(Claim::Refused(format!("the user manager did not say whether {id} has started: it may run"))),
        };
    };
    let platform_data = platform_data(crate::command_token::get());
    let Some(path) = object_path(id) else { return Forward::Done(Claim::First) };
    hold_before_send();
    // An open answered `Busy` (the app judges another open's slow paths) is sent again to the
    // same owner, every BUSY_AGAIN_EVERY, until FORWARD_OPEN_WITHIN from the first send.
    let first_sent = Instant::now();
    let (e, name) = loop {
        let answer: Result<(), _> = match own {
            // (A start has none of its own to hand on: it is made in the running app.)
            Launch::Activate | Launch::Restore { .. } => conn.call(Some(&owner), &path, Some(APPLICATION), "Activate", &(platform_data.clone(),), FORWARD_WITHIN),
            // (A start's own has no window to ask a new one beside.)
            Launch::Open { paths, .. } => {
                let uris: Vec<String> = paths.iter().map(|p| launch::file_uri(p)).collect();
                let within = FORWARD_OPEN_WITHIN.saturating_sub(first_sent.elapsed());
                conn.call(Some(&owner), &path, Some(APPLICATION), "Open", &(uris, platform_data.clone()), within)
            }
            Launch::Link { uri } => conn.call(Some(&owner), &path, Some(APPLICATION), "Open", &(vec![uri.clone()], platform_data.clone()), FORWARD_WITHIN),
            Launch::Action { name, input } => {
                let parameter: Vec<Value> = input.iter().map(|t| Value::Str(t.clone())).collect();
                conn.call(Some(&owner), &path, Some(APPLICATION), "ActivateAction", &(name.clone(), parameter, platform_data.clone()), FORWARD_WITHIN)
            }
        };
        let Err(e) = answer else { return Forward::Done(Claim::Forwarded) };
        let name = call_error(&e);
        let is_again = launch::after_call(name.as_deref()) == AfterCall::Again;
        if is_again && first_sent.elapsed() + launch::BUSY_AGAIN_EVERY < FORWARD_OPEN_WITHIN {
            if is_traced() {
                eprintln!(r#"{{"event":"trace-launch","what":"again","after":"{}"}}"#, launch::BUSY);
            }
            std::thread::sleep(launch::BUSY_AGAIN_EVERY);
            continue;
        }
        break (e, name);
    };
    let name = name.as_deref();
    Forward::Done(Claim::Refused(match launch::after_call(name) {
        AfterCall::Retry => {
            if is_traced() {
                eprintln!(r#"{{"event":"trace-launch","what":"retry","after":"{}"}}"#, launch::printable(name.unwrap_or("")));
            }
            return Forward::OwnerGone(first_sent.elapsed());
        }
        AfterCall::DidNotStart => did_not_start_line(id, shipped),
        AfterCall::Unknown if name.is_some() => format!("{id} was sent the launch and ended before it answered: it may have it; nothing is sent again"),
        AfterCall::Unknown => {
            let within = if matches!(own, Launch::Open { .. }) { FORWARD_OPEN_WITHIN } else { FORWARD_WITHIN };
            format!("{id} was sent the launch and did not answer within {} s: it may have it; nothing is sent again", within.as_secs())
        }
        AfterCall::Again => format!(
            "{id} was still reading another open's paths after {} s (a disk or a network folder that is slow to answer): nothing was opened; open it again",
            FORWARD_OPEN_WITHIN.as_secs()
        ),
        AfterCall::Refused => format!("{id} refused the launch: {}", launch::printable(&e.to_string())),
    }))
}

/// On the image, a start from outside the app's unit: the user manager starts the unit (or finds
/// it running), and the launch goes to the process that then owns the name, checked as any owner.
fn through_unit(conn: &Connection, id: &str, unit: &str, own: Option<&Launch>) -> Claim {
    eprintln!("kit: {id} is installed: this start goes to it through its unit {unit} (a build of your own of the app runs with kit-react dev, under its .Devel id)");
    // Asked before the unit starts: someone who types on meanwhile makes it open nothing, and the
    // window still asks for attention with it.
    if own.is_some() {
        crate::command_token::get();
    }
    // Owned already: by the unit, the launch goes to it; by another program, refused at once. The
    // unit is started only when nobody holds the name.
    let owner: Result<String, _> = conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(id,), CREDENTIALS_WITHIN);
    match owner {
        Ok(_) => {
            if let Forward::Done(claim) = forward(conn, id, own, Some(unit), Route::ThroughUnit, &Sandbox::None) {
                return claim;
            }
        }
        Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => {}
        Err(e) => return Claim::Refused(format!("the session bus did not say which process holds {id} ({}): nothing was sent", launch::printable(&e.to_string()))),
    }
    let since = monotonic_us();
    if let Err(e) = start_unit(conn, unit, SETUP_WITHIN) {
        return Claim::Refused(format!("the user manager would not start {unit} for {id} ({}): nothing was sent", launch::printable(&e.to_string())));
    }
    let mut deadline = Instant::now() + unit_within();
    let (mut asked, mut asked_at) = (1, Instant::now());
    loop {
        match forward(conn, id, own, Some(unit), Route::ThroughUnit, &Sandbox::None) {
            Forward::Done(claim) => return claim,
            again => {
                if let Forward::OwnerGone(waited) = again {
                    deadline += waited;
                }
                if Instant::now() >= deadline {
                    return Claim::Refused(format!("{unit} was started and {id} did not take its name within {} s: nothing was sent", UNIT_WITHIN.as_secs()));
                }
                // A run that ended after the unit was asked for, never seen to start: said at once
                // (T714).
                if unit_run(conn, unit, Instant::now() + UNIT_READ_WITHIN).is_some_and(|run| run.failed_to_start_since(since)) {
                    return Claim::Refused(did_not_start_line(id, Some(unit)));
                }
                // Nobody holds the name: the unit may have been ending when it was asked (its
                // closing lets the name go first), and that start did nothing. Asked again, less
                // and less often; the manager queues a start behind a stop under way.
                if asked_at.elapsed() >= launch::unit_again_after(asked) {
                    let _ = start_unit(conn, unit, SETUP_WITHIN);
                    (asked, asked_at) = (asked + 1, Instant::now());
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// Asks the user manager to start `unit`: answered as the start is queued, not once it has run.
fn start_unit(conn: &Connection, unit: &str, within: Duration) -> Result<ObjectPath, rune_dbus::Error> {
    conn.call(Some(MANAGER), MANAGER_PATH, Some(MANAGER_INTERFACE), "StartUnit", &(unit, "replace"), within)
}

/// The machine's monotonic clock in microseconds, as the user manager stamps a unit's times.
fn monotonic_us() -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `t` is a timespec of ours, written by the call; this clock is always there.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    t.tv_sec as u64 * 1_000_000 + t.tv_nsec as u64 / 1000
}

/// What the user manager says of `unit`'s last run, by `until`. None when it did not say: no manager,
/// or a unit it no longer holds (one that ended well and that nothing asks for).
///
/// One question for all of it (GetAll with no interface named, which the D-Bus specification allows
/// and the manager answers with every interface's properties; these are in two): asked one
/// by one, they could be of two moments, and tell of a run that never was.
fn unit_run(conn: &Connection, unit: &str, until: Instant) -> Option<UnitRun> {
    let left = || until.saturating_duration_since(Instant::now());
    let path: ObjectPath = conn.call(Some(MANAGER), MANAGER_PATH, Some(MANAGER_INTERFACE), "GetUnit", &(unit,), left()).ok()?;
    let all: VarDict = conn.call(Some(MANAGER), path.as_str(), Some("org.freedesktop.DBus.Properties"), "GetAll", &("",), left()).ok()?;
    let at = |property: &str| all.get(property).map(Value::unwrap_variants).and_then(|v| if let Value::U64(at) = v { Some(*at) } else { None });
    let said = |property: &str| all.get(property).map(Value::unwrap_variants).and_then(|v| if let Value::Str(said) = v { Some(said.as_str()) } else { None });
    Some(UnitRun {
        is_over: launch::is_run_over(said("ActiveState")?, said("SubState")?),
        left_inactive: at("InactiveExitTimestampMonotonic")?,
        became_inactive: at("InactiveEnterTimestampMonotonic")?,
        became_active: at("ActiveEnterTimestampMonotonic")?,
        main_began: at("ExecMainStartTimestampMonotonic")?,
    })
}

/// The line of a start that failed, whether its process ended before it owned the app's name or its
/// code failed as it loaded.
fn did_not_start_line(id: &str, unit: Option<&str>) -> String {
    let log = unit.map(|unit| format!(" (its log: journalctl --user -u '{unit}')")).unwrap_or_default();
    format!("{id} did not start: it ended while it was starting{log}")
}

/// Answers every call with [`launch::DID_NOT_START`] and the app's id, nothing of it read.
struct DidNotStart {
    id: String,
}

impl Interface for DidNotStart {
    fn name(&self) -> &'static str {
        APPLICATION
    }

    fn call(&self, _ctx: &CallContext<'_>, _member: &str, _args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        Answer::DidNotStart.result(&self.id)
    }
}

/// `kit-react did-not-start`, which the app's unit runs each time it stops (`ExecStopPost=`,
/// service-files.mjs; T714, docs/proposals/app-lifetime.md, section 4). The bus does not learn that
/// a program it had started through the user manager did not start, and holds the callers for its own
/// 120 s. So this takes the name in its place, and tells them.
///
/// It does so only after a run that the manager did not see start ([`UnitRun::did_start`]). After
/// any other (the app closed, or crashed later), a call the bus holds is for the start that the
/// manager has queued behind this stop, and answering it would lose that launch. When the manager
/// does not say, nothing is done.
///
/// It cannot meet the app's next start, which the manager makes only once this has ended. It waits for
/// nobody's call: the bus hands over what it held as it gives the name, so once it has answered one
/// more question, every held call has been read. The name is kept until the process ends, a moment
/// later: a call that came once it was let go would be held for a start already over. One that comes in
/// that moment, or that was not read because the last question had no answer, is told `NoReply` by the
/// bus as the process ends: not known.
///
/// It writes its line before it asks for the name, and nothing from then on, a trace neither: a write
/// may wait, and the name with it.
pub(crate) fn did_not_start(id: &str) -> Result<(), String> {
    let until = Instant::now() + ANSWER_WITHIN;
    let left = || until.saturating_duration_since(Instant::now());
    let printed = launch::printable(id);
    let path = object_path(id).ok_or_else(|| format!("{printed} is not a bus name"))?;
    let unit = shipped_unit(id).ok_or_else(|| format!("no unit of {printed} is in {}", image_units().display()))?;
    if own_route(Some(&unit)) != Route::Claim {
        return Err(format!("it is for {unit} to run as it stops, and this process is not in it"));
    }
    let said = |e: rune_dbus::Error| format!("the session bus: {}", launch::printable(&e.to_string()));
    let conn = BusAt::of(|k| std::env::var_os(k)).connect(left()).map_err(said)?;
    let run = unit_run(&conn, &unit, until).ok_or_else(|| format!("the user manager did not say how {unit} ended: a launch that waits for it is not answered"))?;
    if run.did_start() {
        return Ok(());
    }
    eprintln!("kit: {id} did not start: the launches that wait for it are told so");
    conn.serve_at(&path, DidNotStart { id: id.to_string() });
    if id == kit_core::apps::FILES {
        conn.serve_at(&path, show::DidNotShow);
    }
    // Another process may hold it, and has what the bus held. With no answer, the name goes with the
    // connection, as this returns.
    if conn.request_name(id, fdo::REQUEST_NAME_DO_NOT_QUEUE, left()).map_err(said)? == fdo::REQUEST_NAME_REPLY_PRIMARY_OWNER {
        let _ = conn.name_has_owner(id, left());
        std::mem::forget(conn);
    }
    Ok(())
}

/// How long [`reach_owner`] may take: for the app to hold its name, and all told.
struct Times {
    name: Duration,
    all: Duration,
    /// The deadline of a request that carries its own (one to show an item): nothing here goes past
    /// it, and the name is waited for, never longer for an app that was ending, only while the app
    /// would still have all its time with the request.
    until: Option<Instant>,
}

/// Why [`reach_owner`] has nothing to give back.
enum Unreached {
    /// The request was given up.
    GivenUp,
    /// It could not be reached, and was not asked to start, or says it will not.
    Failed(String),
    /// It was asked to start, and nothing says that it did not.
    Unseen(String),
}

/// The app `id`, started if it does not run: by its unit when it is the image's, else by the bus.
/// The person's press is taken only once there is a bus and, for the image's, a unit: a request
/// that ends before that keeps it.
///
/// `send` is given the process that then holds the name, checked as [`forward`] checks it, whether
/// it was asked to start, what is left of `times.all`, and the platform data with that press. It
/// says None when the call is known not to have reached the app, which was ending.
fn reach_owner<T>(id: &str, is_image: bool, handing: &Handing, times: Times, mut send: impl FnMut(&Connection, &str, bool, Duration, &VarDict) -> Option<T>) -> Result<T, Unreached> {
    use Unreached::{Failed, GivenUp, Unseen};
    // What is left of the request's own time, for one call: never more than `bound`.
    let within = |bound: Duration| times.until.map_or(bound, |until| bound.min(until.saturating_duration_since(Instant::now())));
    let conn = match BusAt::for_request(handing).connect(within(SETUP_WITHIN)) {
        Ok(c) => c,
        Err(e) => return Err(Failed(format!("no session bus ({})", launch::printable(&e.to_string())))),
    };
    let unit = if is_image { shipped_unit(id) } else { None };
    if is_image && unit.is_none() {
        return Err(Failed("its entry is the system's, which has no unit for it".into()));
    }
    let mut platform_data = platform_data(handing.press_token());
    if handing.is_without_press() {
        platform_data.insert(launch::WITHOUT_PRESS_IN_CALL.into(), Value::Bool(true));
    }
    if handing.is_in_new_window() {
        platform_data.insert(launch::NEW_WINDOW_IN_CALL.into(), Value::Bool(true));
    }
    let began = Instant::now();
    let name_by = times.until.and_then(|until| until.checked_sub(show_requests::START_WITHIN + show_requests::ANSWER_WITHIN));
    let capped = |at: Instant| name_by.map_or(at, |by| at.min(by));
    let mut deadline = capped(began + times.name);
    // Of an app too whose processes each end as they are asked, however long each takes to say so.
    let last = times.until.map_or(began + times.all, |until| until.min(began + times.all));
    let start = |deadline: Instant| match &unit {
        Some(unit) => start_unit(&conn, unit, within(SETUP_WITHIN)).map(drop),
        // Answered once the app holds the name, or cannot be started.
        None => {
            let left = deadline.saturating_duration_since(Instant::now());
            conn.call::<_, u32>(Some(BUS), BUS_PATH, Some(BUS), "StartServiceByName", &(id, 0u32), left).map(drop)
        }
    };
    // How often it was asked to start, the last time, and the machine's clock at the first.
    let mut asked: Option<(u32, Instant, u64)> = None;
    loop {
        let mut is_dying = false;
        // No app in a sandbox comes this far.
        match checked_owner(&conn, id, unit.as_deref(), &Sandbox::None) {
            Ok(owner) => {
                let sent = Instant::now();
                if let Some(answer) = send(&conn, &owner, asked.is_some(), last.saturating_duration_since(sent), &platform_data) {
                    return Ok(answer);
                }
                // Not time spent waiting for the name.
                deadline = capped((deadline + sent.elapsed()).min(last));
            }
            Err(NoOwner::Gone) => {}
            Err(NoOwner::Dying) => is_dying = true,
            Err(why) => return Err(Failed(why.line(id, unit.as_deref()))),
        }
        // Nobody holds the name, or its holder is ending. Asked again as in `through_unit`:
        // a start asked for while the app was ending did nothing, and one that ends before it
        // has its name is not asked for in a row.
        if handing.is_given_up() {
            return Err(GivenUp);
        }
        if Instant::now() >= deadline {
            let within = times.name.as_secs();
            let why = if is_dying { format!("the process that holds its name can be sent nothing, and has not let the name go after {within} s") } else { format!("it did not take its name within {within} s") };
            return Err(if asked.is_some() { Unseen(why) } else { Failed(why) });
        }
        // As in `through_unit`: a run that ended after it was asked for, never seen to start.
        if let (Some(unit), Some((_, _, since))) = (&unit, asked)
            && unit_run(&conn, unit, Instant::now() + within(UNIT_READ_WITHIN)).is_some_and(|run| run.failed_to_start_since(since))
        {
            return Err(Failed("it ended while it was starting".into()));
        }
        // Not while its last process is still there: that start would do nothing, and the next one come
        // later.
        if !is_dying && asked.is_none_or(|(times, at, _)| at.elapsed() >= launch::unit_again_after(times)) {
            let (times, since) = asked.map_or_else(|| (0, monotonic_us()), |(times, _, since)| (times, since));
            // Here and not only above: the manager was asked since.
            if !handing.may_start() {
                return Err(GivenUp);
            }
            if let Err(e) = start(deadline)
                && asked.is_none()
            {
                let why = launch::printable(&e.to_string());
                return Err(if launch::after_call(call_error(&e).as_deref()) == AfterCall::Unknown { Unseen(why) } else { Failed(why) });
            }
            asked = Some((times + 1, Instant::now(), since));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Files opened in other apps, and apps started or brought forward (docs/proposals/open-file.md and
/// installed-apps.md; `kit_core::apps` has the rules). Each
/// request has a connection of its own, closed with it: this process may own no name, and what it
/// serves under its own is not touched.
pub(crate) struct Apps;

impl Deliver for Apps {
    /// Started if it does not run: by its unit when it is the image's, else by the bus. The call goes
    /// to the process that then holds the name, checked as [`forward`] checks it, and never to the
    /// name: what is asked is what was checked. An entry of the image's without a unit of the image's
    /// is not used: there would be nothing to check the holder of the name by.
    fn on_bus(&self, id: &str, is_image: bool, uris: &[String], handing: &Handing) -> Handed {
        let not_started = |why: &str| {
            eprintln!("kit: {} was not opened{}: {why}", launch::printable(id), if uris.is_empty() { "" } else { " with what it was to open" });
            Handed::NotStarted
        };
        // Asked to start, with no answer that says it will not. The files are still here; with none, the
        // start was all there was, and it may have it.
        let not_seen = |why: &str| {
            if !uris.is_empty() {
                return not_started(why);
            }
            eprintln!("kit: {} may have started, or not: {why}", launch::printable(id));
            Handed::NoAnswer
        };
        let Some(path) = object_path(id) else { return not_started("its id is not a bus name") };
        let times = Times { name: UNIT_WITHIN, all: UNIT_WITHIN + FORWARD_OPEN_WITHIN, until: None };
        let reached = reach_owner(id, is_image, handing, times, |conn, owner, was_started, left, platform_data| {
            let within = if was_started { FORWARD_OPEN_WITHIN } else { RUNNING_OPEN_WITHIN };
            match open_in(conn, owner, &path, uris, platform_data, within.min(left), handing) {
                Some(Handed::Taken) if !was_started => Some(Handed::TakenByRunning),
                reply => reply,
            }
        });
        match reached {
            Ok(reply) => reply,
            Err(Unreached::GivenUp) => Handed::NotHanded,
            Err(Unreached::Failed(why)) => not_started(&why),
            Err(Unreached::Unseen(why)) => not_seen(&why),
        }
    }

    /// As [`Self::on_bus`] reaches an app of the image's, with `ActivateAction` and no input.
    fn action(&self, id: &str, action: &str, handing: &Handing) -> Handed {
        let not_asked = |why: &str| {
            eprintln!("kit: {} was not asked for {}: {why}", launch::printable(id), launch::printable(action));
        };
        let Some(path) = object_path(id) else {
            not_asked("its id is not a bus name");
            return Handed::NotStarted;
        };
        let times = Times { name: UNIT_WITHIN, all: UNIT_WITHIN + FORWARD_OPEN_WITHIN, until: None };
        let reached = reach_owner(id, true, handing, times, |conn, owner, was_started, left, platform_data| {
            let within = if was_started { FORWARD_OPEN_WITHIN } else { RUNNING_OPEN_WITHIN };
            match send_in(conn, owner, &path, Sending::Action(action), platform_data, within.min(left), handing) {
                Some(Handed::Taken) if !was_started => Some(Handed::TakenByRunning),
                reply => reply,
            }
        });
        match reached {
            Ok(reply) => reply,
            Err(Unreached::GivenUp) => Handed::NotHanded,
            Err(Unreached::Failed(why)) => {
                not_asked(&why);
                Handed::NotStarted
            }
            // Asked to start, with no answer that says it will not: it may have it.
            Err(Unreached::Unseen(why)) => {
                not_asked(&why);
                Handed::NoAnswer
            }
        }
    }

    fn show(&self, id: &str, is_image: bool, item: &ShowRequest, handing: &Handing, until: Instant) -> Shown {
        let not_shown = |why: &str| {
            eprintln!("kit: {} was not asked to show an item: {why}", launch::printable(id));
            Shown::NoAnswer
        };
        let Some(path) = object_path(id) else { return not_shown("its id is not a bus name") };
        let name = show_requests::ASK_WITHIN - show_requests::START_WITHIN - show_requests::ANSWER_WITHIN;
        let times = Times { name, all: show_requests::ASK_WITHIN, until: Some(until) };
        match reach_owner(id, is_image, handing, times, |conn, owner, _, _, platform_data| show::ask(conn, owner, &path, item, platform_data, until, handing)) {
            Ok(answer) => answer,
            Err(Unreached::GivenUp) => Shown::NoAnswer,
            Err(Unreached::Failed(why) | Unreached::Unseen(why)) => not_shown(&why),
        }
    }

    fn give_to_read(&self, app: &str, files: Vec<(std::fs::File, bool)>, handing: &Handing) -> Vec<Option<PathBuf>> {
        documents::give_to_read(app, files, handing)
    }

    fn own_settings(&self, row: &str, app: Option<&str>, token: Option<&str>, places: &Places) -> Handed {
        let bus = BusAt::of(|name| places.env.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()));
        let mut options = VarDict::new();
        for (key, value) in [("app", app), ("activation_token", token)] {
            if let Some(value) = value {
                options.insert(key.into(), Value::Str(value.into()));
            }
        }
        let conn = match bus.connect(SETUP_WITHIN) {
            Ok(conn) => conn,
            Err(e) => {
                say_not_opened(&e.to_string());
                return Handed::NotStarted;
            }
        };
        let (name, path) = ("com.rougeos.AppSettings", "/com/rougeos/AppSettings");
        let answer: Result<(), _> = conn.call(Some(name), path, Some(name), "Open", &(row, options), OWN_SETTINGS_WITHIN);
        let Err(e) = answer else { return Handed::Taken };
        // (A connection that ends after the call was sent says nothing of whether it arrived.)
        match call_error(&e) {
            Some(error) if !matches!(error.as_str(), "com.rougeos.AppSettings.NoAnswer" | "org.freedesktop.DBus.Error.NoReply" | "org.freedesktop.DBus.Error.Disconnected") => {
                say_not_opened(&error);
                Handed::NotStarted
            }
            _ => Handed::NoAnswer,
        }
    }

    /// By the person's service manager, as a service of its own: a process of the manager's, with the
    /// session's variables and in the session's namespaces, whatever this app has of its own (a
    /// private `/tmp`), and one that goes on when this app ends. On a system that has no user managers (a
    /// test's, one of another kind) this process starts it ([`crate::start`]); on one that has them, a
    /// manager that is not on the bus is waited for, and nothing is started without it.
    fn start(&self, id: &str, command: &Command, handing: &Handing) -> Handed {
        let at = BusAt::for_request(handing);
        let not_started = |why: &str| {
            eprintln!("kit: {} was not started: {why}", launch::printable(id));
            Handed::NotStarted
        };
        let bus_error = |e: rune_dbus::Error| format!("the session bus did not answer ({})", launch::printable(&e.to_string()));
        match at.connect(SETUP_WITHIN) {
            Ok(conn) => {
                let deadline = Instant::now() + BEGUN_WITHIN;
                loop {
                    match conn.call::<_, String>(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(MANAGER,), CREDENTIALS_WITHIN) {
                        Ok(manager) => match start_as_service(&conn, &manager, id, command, handing) {
                            Ok(Some(handed)) => return handed,
                            // It ended before it was asked: as one that is not there.
                            Ok(None) => {}
                            Err(why) => return not_started(&why),
                        },
                        Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => {
                            if !handing.has_manager() {
                                break;
                            }
                        }
                        Err(e) => return not_started(&bus_error(e)),
                    }
                    if handing.is_given_up() {
                        return Handed::NotHanded;
                    }
                    if Instant::now() >= deadline {
                        return not_started(&format!("the user manager was not on the session bus for {} s", BEGUN_WITHIN.as_secs()));
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
            Err(_) if !handing.has_manager() && at.is_nothing_there() => {}
            Err(e) => return not_started(&bus_error(e)),
        }
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| eprintln!("kit: no user manager on the session bus: an app started from here is started by this process"));
        let given = launch::start_environment(command, handing.press_token().as_deref(), handing.is_without_press());
        let mut command = command.clone();
        command.env.extend(given.into_iter().map(|(name, token)| (name.into(), token.into())));
        let Some(program) = Program::new(&command) else { return not_started("its command line holds a zero byte") };
        if handing.is_given_up() {
            return Handed::NotHanded;
        }
        match start::start(&program, |_| if handing.may_go() { Ok(()) } else { Err(()) }) {
            Ok(_) => Handed::Taken,
            Err(NotStarted::NotAdopted(())) => Handed::NotHanded,
            Err(NotStarted::Late) => Handed::NoAnswer,
            Err(NotStarted::Process(e)) => not_started(&format!("no process for it: {e}")),
            Err(NotStarted::Program(e)) => not_started(&format!("{}: {e}", launch::printable(&command.program.to_string_lossy()))),
        }
    }
}

/// The program as a transient service of the user manager, `manager` by its own name on the bus.
/// The error is why it was not started, and only for what proves that: after any other failure the
/// manager may have the program, and start it yet. None when the manager had ended before it could be
/// asked: another may take its place.
///
/// - `Type=exec`: the manager's job ends once the program runs, or could not be, and says which.
/// - `ExitType=cgroup`: a program that hands over to another of its own and ends (a wrapper script)
///   keeps its unit until the last one has. As the manager's own services for apps at sign-in.
/// - `Restart=no`: a program that fails is not run again with the same file. It is what a unit has, sent
///   to say so; the image's check holds that no file of its own changes it (os/).
/// - `no-env-expand`: without it the manager would put its variables in the arguments, in a file
///   named `$HOME` too.
/// - Its environment and its two outputs are the manager's: nothing of this process goes with it, but
///   for the token of the person's press, good for one window and a few seconds, and for `flatpak run`
///   of a start nobody pressed for, that it must not ask ([`launch::start_environment`]).
fn start_as_service(conn: &Connection, manager: &str, id: &str, command: &Command, handing: &Handing) -> Result<Option<Handed>, String> {
    // The bus carries text alone.
    if !command.is_name_text {
        return Ok(Some(Handed::NotText));
    }
    let args = command.args.iter().map(|a| std::str::from_utf8(a)).collect::<Result<Vec<_>, _>>();
    let (Ok(args), Some(program), Some(dir)) = (args, command.program.to_str(), command.dir.to_str()) else {
        return Err("its program, its folder or its own entry has a name that is not text".into());
    };
    let failed = |e: rune_dbus::Error| launch::printable(&e.to_string());
    let array = |of: &str, values: Vec<Value>| Ok::<_, String>(Value::Array(Signature::new(of).map_err(|e| e.to_string())?, values));
    let text = |s: &str| Value::Str(s.to_string());
    let line = vec![text(program), array("s", args.into_iter().map(text).collect())?, array("s", vec![text("no-env-expand")])?];
    let mut properties: Vec<(String, Value)> = vec![
        ("Type".into(), text("exec")),
        ("ExitType".into(), text("cgroup")),
        ("ExecStartEx".into(), array("(sasas)", vec![Value::Struct(line)])?),
        ("WorkingDirectory".into(), text(dir)),
        ("Slice".into(), text("app.slice")),
        ("Restart".into(), text("no")),
        // Gone with its last process, however that one ended.
        ("CollectMode".into(), text("inactive-or-failed")),
    ];
    let given = launch::start_environment(command, handing.press_token().as_deref(), handing.is_without_press());
    if !given.is_empty() {
        // Beside the manager's own variables.
        properties.push(("Environment".into(), array("s", given.iter().map(|(name, token)| text(&format!("{name}={token}"))).collect())?));
    }
    let auxiliary: Vec<(String, Vec<(String, Value)>)> = Vec::new();
    let unit = launch::start_unit_name(id, std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), id));
    // Asked for before the start: the job may end before its number is told.
    let ended = MatchRule::signal().sender(manager).path(MANAGER_PATH).interface(MANAGER_INTERFACE).member("JobRemoved");
    let ended = conn.subscribe(ended, SETUP_WITHIN).map_err(failed)?;
    if !handing.may_go() {
        return Ok(Some(Handed::NotHanded));
    }
    handing.starts_in(&unit);
    let unknown = |why: &str| {
        eprintln!("kit: {} may have started, or not ({unit}): {why}", launch::printable(id));
        Ok(Some(Handed::NoAnswer))
    };
    let deadline = Instant::now() + BEGUN_WITHIN;
    let job: ObjectPath = match conn.call(Some(manager), MANAGER_PATH, Some(MANAGER_INTERFACE), "StartTransientUnit", &(unit.as_str(), "fail", properties, auxiliary), BEGUN_WITHIN) {
        Ok(job) => job,
        Err(e) if matches!(launch::after_call(call_error(&e).as_deref()), AfterCall::Retry) => {
            handing.did_not_arrive();
            return Ok(None);
        }
        Err(e) if launch::proves_no_start(call_error(&e).as_deref()) => return Err(format!("the user manager would not start it ({})", failed(e))),
        Err(e) => return unknown(&format!("the user manager answered {}", failed(e))),
    };
    loop {
        // Asked here and not only of the wait, which gives what has already come, the time past or not:
        // the ends of other jobs, one after another, would go on for ever.
        let left = deadline.saturating_duration_since(Instant::now());
        let signal = if left.is_zero() { None } else { conn.wait_signal(ended, Some(left), None).ok() };
        let Some(signal) = signal else { return unknown("the user manager did not say in time") };
        match signal.decode_body::<(u32, ObjectPath, String, String)>() {
            Ok((_, which, _, how)) if which == job => {
                let how = how.as_str();
                return match how {
                    "done" => Ok(Some(Handed::Taken)),
                    _ if launch::never_ran(how) => Err(format!("its unit {unit} did not start ({how}): the journal has why")),
                    _ => unknown(&format!("its job ended as {}", launch::printable(how))),
                };
            }
            _ => {}
        }
    }
}

/// `Open` with `uris`, or `Activate` with none, sent to `owner`, whose answer is waited for `within`.
/// Sent again to one that is busy, unless the request was given up meanwhile. None when it is known not to
/// have reached the app, which was ending: another process may take its name.
fn open_in(conn: &Connection, owner: &str, path: &str, uris: &[String], platform_data: &VarDict, within: Duration, handing: &Handing) -> Option<Handed> {
    let what = if uris.is_empty() { Sending::Activate } else { Sending::Open(uris) };
    send_in(conn, owner, path, what, platform_data, within, handing)
}

/// What one call of [`send_in`] asks of an app.
#[derive(Clone, Copy)]
enum Sending<'a> {
    Activate,
    Open(&'a [String]),
    /// One of its actions, with no input.
    Action(&'a str),
}

/// The call `what` on the app's process `owner`, sent again while the app says that it is busy. None:
/// it is known not to have reached the app, which was ending.
fn send_in(conn: &Connection, owner: &str, path: &str, what: Sending, platform_data: &VarDict, within: Duration, handing: &Handing) -> Option<Handed> {
    let first_sent = Instant::now();
    loop {
        if !handing.may_go() {
            return Some(Handed::NotHanded);
        }
        let left = within.saturating_sub(first_sent.elapsed());
        let answer: Result<(), _> = match what {
            Sending::Activate => conn.call(Some(owner), path, Some(APPLICATION), "Activate", &(platform_data.clone(),), left),
            Sending::Open(uris) => conn.call(Some(owner), path, Some(APPLICATION), "Open", &(uris.to_vec(), platform_data.clone()), left),
            Sending::Action(name) => {
                let parameter: Vec<Value> = Vec::new();
                conn.call(Some(owner), path, Some(APPLICATION), "ActivateAction", &(name.to_string(), parameter, platform_data.clone()), left)
            }
        };
        let Err(e) = answer else { return Some(Handed::Taken) };
        let name = call_error(&e);
        match launch::after_call(name.as_deref()) {
            // It has nothing of the call: until the next, the files are here.
            AfterCall::Again if first_sent.elapsed() + launch::BUSY_AGAIN_EVERY < within => {
                handing.did_not_arrive();
                std::thread::sleep(launch::BUSY_AGAIN_EVERY);
            }
            AfterCall::Retry => {
                handing.did_not_arrive();
                return None;
            }
            AfterCall::DidNotStart => return Some(Handed::NotStarted),
            AfterCall::Unknown => return Some(Handed::NoAnswer),
            AfterCall::Again | AfterCall::Refused => return Some(Handed::Refused(name.unwrap_or_default())),
        }
    }
}

/// Where the session's bus is, by the session's variables. Worked out here: the bus library would read
/// them itself as it connects, on whatever thread that is, while JavaScript may be changing them.
struct BusAt {
    address: String,
    /// Its socket, when no address is said.
    socket: Option<PathBuf>,
}

impl BusAt {
    fn of(variable: impl Fn(&str) -> Option<OsString>) -> BusAt {
        let said = |k: &str| variable(k).filter(|v| !v.is_empty());
        if let Some(address) = said("DBUS_SESSION_BUS_ADDRESS") {
            return BusAt { address: address.to_string_lossy().into_owned(), socket: None };
        }
        let folder = said("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|f| f.is_absolute());
        let socket = folder.unwrap_or_else(|| format!("/run/user/{}", own_uid()).into()).join("bus");
        // An address keeps these bytes as they are, and has every other by its number.
        let is_kept = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'/' | b'.');
        let path: String = socket.as_os_str().as_encoded_bytes().iter().map(|&b| if is_kept(b) { char::from(b).to_string() } else { format!("%{b:02x}") }).collect();
        BusAt { address: format!("unix:path={path}"), socket: Some(socket) }
    }

    /// By the variables that were read as the request was made.
    fn for_request(handing: &Handing) -> BusAt {
        BusAt::of(|k| handing.variable(k).map(OsStr::to_os_string))
    }

    fn connect(&self, within: Duration) -> Result<Connection, rune_dbus::Error> {
        Connection::connect_address(&self.address, within)
    }

    /// Whether the session has no bus at all: no address is said, and no socket is there. One that
    /// cannot be looked at is there.
    fn is_nothing_there(&self) -> bool {
        use std::io::ErrorKind::{NotADirectory, NotFound};
        self.socket.as_ref().is_some_and(|s| s.symlink_metadata().is_err_and(|e| matches!(e.kind(), NotFound | NotADirectory)))
    }
}

/// The application interface, served while the process owns its name.
struct Application {
    /// The app's id: the name a call is sent to.
    id: String,
    shared: Arc<Shared>,
    actions: Vec<Action>,
    /// What the app declares it opens: an open of anything else is refused here (T558), judged
    /// within its bound.
    judge: Judge,
    callers: Arc<Callers>,
    rate: Mutex<Rate>,
    said: Arc<Mutex<Said>>,
}

/// Who calls: read from the bus and the system, and remembered by the caller's unique name.
struct Callers {
    /// The app's reads stuck in the kernel, the judge's included: a caller's root is read within
    /// a bound and counted here past it.
    stuck: Stuck,
    uid: u32,
    /// Where its callers are looked up when it is in a sandbox; the connection below is then none,
    /// and never made.
    sandbox: Sandbox,
    /// A connection of its own for credentials questions, asked while a call is handled; made
    /// again, at most once a second, when it fails.
    credentials: Mutex<(Option<Connection>, Instant)>,
    /// Where that connection is made again.
    bus: BusAt,
    questions: Mutex<Questions>,
    verdicts: Mutex<Verdicts>,
}

/// Why a call is not taken: refused, with the caller's group when it was read.
struct NotTaken(Refusal, String);

impl Callers {
    fn new(stuck: Stuck, sandbox: Sandbox, bus: BusAt, credentials: Option<Connection>) -> Self {
        Self {
            stuck,
            uid: own_uid(),
            sandbox,
            bus,
            credentials: Mutex::new((credentials, Instant::now())),
            questions: Mutex::new(Questions::default()),
            verdicts: Mutex::new(Verdicts::default()),
        }
    }

    /// The caller read through the second connection, or why it could not be. While that
    /// connection is down, every call is `Transport` (refused, never remembered) with no question
    /// sent to the bus, though each still counts against the questions' rate ([`Self::check`]),
    /// and the connection is made again at most once a second: a caller refused then costs one
    /// question on each later call, until it is read. The connection made again and the question
    /// asked are within CREDENTIALS_WITHIN together. With no time left once it is made, the call
    /// is `Transport` and the new connection kept for the next call; with a little left, the
    /// question may run out of it, and a question that fails, a timeout included, is `Transport`
    /// and throws the new connection away, to be made again after RECONNECT_EVERY. So a reconnect
    /// that is slow can leave callers not yet known refused for a second more. Not asked for a
    /// call that finds the gate shut at the top of the handler; one already past it when the gate
    /// shuts is still read, within its bounds.
    ///
    /// In a sandbox, one look in the app's folder, and none of this, the questions' rate included.
    fn read(&self, unique: &str) -> Read {
        if let Some(read) = self.sandbox.look(unique) {
            return read;
        }
        let began = Instant::now();
        let mut held = self.credentials.lock().unwrap();
        if held.0.is_none() && held.1.elapsed() >= RECONNECT_EVERY {
            *held = (self.bus.connect(CREDENTIALS_WITHIN).ok(), Instant::now());
        }
        let Some(conn) = held.0.as_ref() else { return Read::Transport };
        let rest = CREDENTIALS_WITHIN.saturating_sub(began.elapsed());
        if rest.is_zero() {
            return Read::Transport;
        }
        let read = caller_of(conn, unique, self.uid, &self.stuck, rest);
        if read == Read::Transport {
            *held = (None, Instant::now());
        }
        read
    }

    /// Whether the connection `unique` is still on the bus. With no answer it is taken to be.
    fn is_there(&self, unique: &str) -> bool {
        let conn = self.credentials.lock().unwrap().0.clone();
        conn.is_none_or(|conn| conn.name_has_owner(unique, CREDENTIALS_WITHIN).unwrap_or(true))
    }

    /// The caller checked by the rules, from what is known of its unique name when it is known
    /// (kit_core::launch::Verdicts: allowed or refused before, or refused less than a second ago
    /// without being read), else read; its control group, and when that was known, for the rate.
    fn check(&self, unique: &str) -> Result<(String, Instant), NotTaken> {
        let now = Instant::now();
        let known = self.verdicts.lock().unwrap().known(unique, now);
        let mut now = now;
        let cgroup = match known {
            Known::Allowed(cgroup) => cgroup,
            Known::Refused(why) => return Err(NotTaken(why, String::new())),
            Known::Ask => {
                // A caller that is not known costs a question: all of them together, at most
                // MAX_QUESTIONS_PER_SECOND a second, and each unique name at most one a second.
                // In a sandbox nothing is asked of the bus, and nothing is counted.
                if matches!(self.sandbox, Sandbox::None) {
                    self.questions.lock().unwrap().allow(now).map_err(|why| NotTaken(why, String::new()))?;
                }
                let read = self.read(unique);
                // The time the answer came, not the time it was asked: the read may take up to
                // CREDENTIALS_WITHIN and ROOT_READ_WITHIN, which must not shorten what is kept of it
                // (ASK_AGAIN_AFTER) or the rate's second.
                now = Instant::now();
                if is_traced() {
                    eprintln!(r#"{{"event":"trace-launch","what":"question","unique":"{}","read":"{}"}}"#, launch::printable(unique), read.kind());
                }
                let verdict = launch::check_read(&read, self.uid);
                self.verdicts.lock().unwrap().note(unique, &read, &verdict, now);
                let cgroup = read.group().to_string();
                if let Err(why) = verdict {
                    return Err(NotTaken(why, cgroup));
                }
                cgroup
            }
        };
        Ok((cgroup, now))
    }
}

impl Application {
    fn new(id: &str, shared: Arc<Shared>, actions: Vec<Action>, judge: Judge, callers: Arc<Callers>) -> Self {
        Self { id: id.to_string(), shared, actions, judge, callers, rate: Mutex::new(Rate::default()), said: Arc::new(Mutex::new(Said::default())) }
    }

    /// The caller checked by the rules, its rate the last of them; its control group.
    fn caller(&self, unique: &str) -> Result<String, NotTaken> {
        let (cgroup, now) = self.callers.check(unique)?;
        self.rate.lock().unwrap().allow(launch::rate_key(&cgroup, unique), now).map_err(|why| NotTaken(why, cgroup.clone()))?;
        Ok(cgroup)
    }

    fn refuse(&self, member: &str, why: Refusal, unique: &str, cgroup: &str) -> MethodError {
        refuse(&self.said, member, why, unique, cgroup)
    }

    /// An open whose paths were not judged within JUDGE_INLINE: its reply deferred, and sent by a
    /// thread of its own when the judging ends ([`Deferred::answer`]). The platform data is read
    /// now, while the call's body is at hand, and a refusal of it held until the paths' verdict,
    /// which comes first, as on the inline way. One open at a time: the serving thread answers
    /// `Busy` before it begins a judging while one is pending, and nothing else makes one pending,
    /// so the check here is a guard.
    fn defer_open(&self, ctx: &CallContext<'_>, judging: Judging, args: &mut Decoder<'_>, outcome: Outcome, unique: &str, cgroup: String) -> Result<EncodedBody, MethodError> {
        let platform = match launch::check_platform_data(args.remaining()) {
            Err(why) => Err(Held::Refused(why)),
            Ok(()) => VarDict::decode(args).map_err(|e| Held::Error(e.into())),
        };
        {
            let mut gate = held(&self.shared.gate);
            if let Some(answer) = self.closed(&gate, ctx) {
                return answer.result(&self.id);
            }
            if gate.judged.is_some() {
                drop(gate);
                return Err(self.refuse("Open", Refusal::Busy, unique, &cgroup));
            }
            let Some(reply) = ctx.defer() else { return Err(MethodError::failed("the call's reply was taken already")) };
            gate.judged = Some(reply);
        }
        if is_traced() {
            eprintln!(r#"{{"event":"trace-launch","what":"deferred","unique":"{}"}}"#, launch::printable(unique));
        }
        let deferred = Deferred {
            shared: Arc::clone(&self.shared),
            said: Arc::clone(&self.said),
            unique: unique.to_string(),
            cgroup,
            is_to_name: ctx.header.destination.as_deref() == Some(self.id.as_str()),
        };
        let spawned = std::thread::Builder::new().name("kit-open".into()).spawn(move || deferred.answer(judging, platform, outcome));
        if spawned.is_err() {
            // The work went with the closure, its outcome too: refused. The reply, taken out and
            // dropped unsent once the lock is let go, answers Failed (rune-dbus).
            let reply = held(&self.shared.gate).judged.take();
            let_go(&self.shared, reply);
        }
        // Not sent: the call is deferred.
        Ok(EncodedBody::empty())
    }

    fn closed(&self, gate: &Gate, ctx: &CallContext<'_>) -> Option<Answer> {
        self.shared.closed(gate, ctx)
    }
}

/// The refusal, written to the log once a second for each reason (with the count of those not
/// written), and answered to the caller.
fn refuse(said: &Mutex<Said>, member: &str, why: Refusal, unique: &str, cgroup: &str) -> MethodError {
    // Asked, and let go before the line is written.
    let allowed = said.lock().unwrap().allow(&why, Instant::now());
    if let Some(skipped) = allowed {
        let from = if cgroup.is_empty() { launch::printable(unique) } else { format!("{} ({})", launch::printable(unique), launch::printable(cgroup)) };
        let more = if skipped > 0 { format!("; {skipped} more refused for this since the last line") } else { String::new() };
        eprintln!("kit: a launch ({member}) from {from} was refused: {}{more}", why.logged());
    }
    MethodError::custom(why.name(), why.message())
}

/// The platform data of a deferred open that is not taken: refused by the rules, or not decoded.
enum Held {
    Refused(Refusal),
    Error(MethodError),
}

/// An open judged off the serving thread, and what its answer needs.
struct Deferred {
    shared: Arc<Shared>,
    said: Arc<Mutex<Said>>,
    unique: String,
    cgroup: String,
    /// The call was sent to the app's name (not to this process's unique name).
    is_to_name: bool,
}

/// The pending reply, on every way out of [`Deferred::answer`] before it is taken (a panic
/// included): dropped unsent, which answers `Failed` (rune-dbus), never left to the caller's
/// timeout. Once taken, the slot may hold the next open's reply, which is not ours to touch.
struct Answered<'a> {
    shared: &'a Shared,
    is_taken: bool,
}

impl Drop for Answered<'_> {
    fn drop(&mut self) {
        if !self.is_taken {
            let _in_hand = InHand::new(self.shared);
            let reply = held(&self.shared.gate).judged.take();
            let_go(self.shared, reply);
        }
    }
}

impl Deferred {
    /// Waits for the verdict, within JUDGE_WITHIN of the judging's beginning, then answers the
    /// call as the serving thread would have: under the gate, the launch given unless the gate is
    /// shut. A reply taken out as the gate shut has been answered: nothing more is sent, and the open
    /// is not taken.
    fn answer(self, judging: Judging, platform: Result<VarDict, Held>, outcome: Outcome) {
        let mut answered = Answered { shared: &self.shared, is_taken: false };
        if deferred_ends_early() {
            return;
        }
        let refuse = |why: Refusal| refuse(&self.said, "Open", why, &self.unique, &self.cgroup);
        let taken = judging.verdict().map_err(refuse).and_then(|launch| match platform {
            Ok(platform_data) => Ok((launch, platform_data)),
            Err(Held::Refused(why)) => Err(refuse(why)),
            Err(Held::Error(e)) => Err(e),
        });
        let (verdict, launch) = match taken {
            Ok(taken) => (Ok(()), Some(taken)),
            Err(e) => (Err(e), None),
        };
        let _in_hand = InHand::new(&self.shared);
        let judged = take_and_give(&self.shared.gate, &mut answered.is_taken, |gate| {
            let Some((launch, platform_data)) = launch else { return false };
            let is_unowned = !self.shared.serving.load(Ordering::Acquire) && !self.is_to_name;
            if gate.is_shut || is_unowned {
                return false;
            }
            crate::launches::deliver(launch.as_called(is_in_new_window(&platform_data)), token(&platform_data));
            true
        });
        let (reply, answer) = match judged {
            Judged::Answered => return,
            Judged::NotGiven(reply, answer) => (Some(reply), verdict.and_then(|()| answer.result(&self.shared.id))),
            Judged::Given(reply, answer) => {
                outcome.taken();
                (reply, answer.result(&self.shared.id))
            }
        };
        match reply {
            Some(reply) => send_reply(&self.shared, reply, answer),
            // It waits for the app's code, and the serving thread no longer than its bound.
            None => self.shared.wakeup.wake(),
        }
    }
}

/// What became of a judged open under the gate ([`take_and_give`]), with its reply, to be sent once the
/// gate is let go.
enum Judged<R> {
    /// It was answered as the gate shut.
    Answered,
    /// Its launch was not given: refused by its verdict, or the gate shut meanwhile (the answer then).
    NotGiven(R, Answer),
    /// It was; with no reply, that waits for the app's code.
    Given(Option<R>, Answer),
}

/// Under the gate (`gate`): the reply of the open that was judged taken out (`is_taken` set as it is, so
/// that [`Answered`] never takes the next one), and, when it was still there, `give` run, which gives
/// the launch unless the gate says not to and says whether it did (noted as `has_given`). The reply is
/// declared before the gate's guard, so that on every way out, a panic in `give` (`deliver`,
/// `keep_token`) included, the gate is let go before the reply is dropped (which sends `Failed`): no
/// reply is sent under a lock.
fn take_and_give<R>(gate: &Mutex<Gate<R>>, is_taken: &mut bool, give: impl FnOnce(&Gate<R>) -> bool) -> Judged<R> {
    let mut reply: Option<R>;
    let mut gate = held(gate);
    reply = gate.judged.take();
    *is_taken = true;
    if reply.is_none() {
        return Judged::Answered;
    }
    let is_given = give(&gate);
    gate.has_given |= is_given;
    let code = gate.code;
    match reply.take() {
        Some(reply) if !is_given => Judged::NotGiven(reply, code.not_given()),
        Some(reply) if code == Code::Loads => {
            gate.wait(reply);
            Judged::Given(None, code.given())
        }
        reply => Judged::Given(reply, code.given()),
    }
}

impl Interface for Application {
    fn name(&self) -> &'static str {
        APPLICATION
    }

    fn introspect_methods(&self, out: &mut String) {
        out.push_str(
            "    <method name=\"Activate\"><arg name=\"platform_data\" type=\"a{sv}\" direction=\"in\"/></method>\n\
             \x20   <method name=\"Open\"><arg name=\"uris\" type=\"as\" direction=\"in\"/><arg name=\"platform_data\" type=\"a{sv}\" direction=\"in\"/></method>\n\
             \x20   <method name=\"ActivateAction\"><arg name=\"action_name\" type=\"s\" direction=\"in\"/><arg name=\"parameter\" type=\"av\" direction=\"in\"/><arg name=\"platform_data\" type=\"a{sv}\" direction=\"in\"/></method>\n",
        );
    }

    // No expected_method_signature: the object server would refuse a call of the wrong signature
    // before `call` sees it, and a start by the bus must see every call of its interface to
    // decide by it. `call` checks the signature itself, first.

    fn call(&self, ctx: &CallContext<'_>, member: &str, args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        // A start by the bus waiting for its first launch: from here on every way out but a
        // launch given is a refusal, noted as one (a method the interface does not have too).
        let came = self.shared.came();
        let outcome = Outcome { shared: Arc::clone(&self.shared), is_first: came == Came::First };
        // Once the gate is shut (`closing`, or the end of a start by the bus), a call is answered
        // `Ending` here, with nothing of it read or judged: no question to the bus, no look at
        // the file system. It was given nothing; our launcher sends it again, and the next
        // process judges it. Read after `came()`, never before: `first_call` decides a start's
        // end and shuts the gate under the `first` lock that `came()` takes, so either `came()`
        // took it first (the state is `Came`, and first_call does not decide while it is), or
        // after (the gate was shut under that same hold, and this read sees it). A call that comes
        // once the quiet time is over is answered the same (`Came::Over`). So no call that comes
        // once a start's end is decided is judged; one already past this point (it came while
        // another call was the start's first) is judged within its bounds and answered `Ending`
        // at the gate below. None is taken.
        let closed = self.closed(&held(&self.shared.gate), ctx);
        if let Some(answer) = closed.or((came == Came::Over).then_some(Answer::Ending)) {
            return answer.result(&self.id);
        }
        panic_in_call(member);
        let expected = match member {
            "Activate" => "a{sv}",
            "Open" => "asa{sv}",
            "ActivateAction" => "sava{sv}",
            _ => return Err(MethodError::unknown_method(member)),
        };
        let actual = ctx.header.signature.as_str();
        if actual != expected {
            return Err(MethodError::invalid_args(format!("signature mismatch: expected {expected:?}, got {}", launch::printable(actual))));
        }
        let unique = ctx.sender().unwrap_or("");
        // Who calls, before anything of the call is read; then its size, before it is decoded.
        let cgroup = self.caller(unique).map_err(|NotTaken(why, cgroup)| self.refuse(member, why, unique, &cgroup))?;
        let refuse = |why: Refusal| self.refuse(member, why, unique, &cgroup);
        launch::check_body(member, args.remaining()).map_err(refuse)?;
        let launch = match member {
            "Activate" => Launch::Activate,
            "Open" => {
                // Path by path, each its name and then what it is, read from the file system
                // (`stat`) on a thread of the judge's, within JUDGE_WITHIN: a path on a mount that
                // does not answer is refused at the bound (docs/proposals/opens.md). Waited for
                // here JUDGE_INLINE at most; past it, the reply is deferred. While an open is
                // judged that way, another is answered `Busy` before anything of it is read, its
                // URIs not even decoded: no thread is begun for it, so a launcher that sends it
                // again adds none (they would fill the count of reads with its own retries). A link
                // is judged by its text and waits for no file, so an app that takes links has them
                // decoded first.
                let is_judging = held(&self.shared.gate).judged.is_some();
                let busy = |unread: usize| {
                    if is_traced() {
                        eprintln!(r#"{{"event":"trace-launch","what":"busy","unread":{unread}}}"#);
                    }
                    Err(refuse(Refusal::Busy))
                };
                if is_judging && !self.judge.takes_links() {
                    return busy(args.remaining());
                }
                let uris = Vec::<String>::decode(args)?;
                // Its count and each URI's length before a thread is begun for it: a judging holds
                // at most MAX_URIS of MAX_URI_BYTES, however long it is stuck. No URI is an
                // activate, which reads nothing.
                launch::check_uri_bounds(&uris).map_err(refuse)?;
                if let Some(link) = self.judge.check_link(&uris) {
                    link.map_err(refuse)?
                } else if is_judging {
                    return busy(args.remaining());
                } else if uris.is_empty() {
                    Launch::Activate
                } else {
                    match self.judge.begin(uris).verdict_within(JUDGE_INLINE) {
                        Ok(verdict) => verdict.map_err(refuse)?,
                        Err(judging) => return self.defer_open(ctx, judging, args, outcome, unique, cgroup.clone()),
                    }
                }
            }
            _ => {
                // The name first, and the action found by it, before its parameter is decoded.
                let name = String::decode(args)?;
                launch::find_action(&name, &self.actions).map_err(refuse)?;
                let parameter: Vec<Param> = Vec::<Value>::decode(args)?
                    .into_iter()
                    .map(|v| match v.into_unwrapped() {
                        Value::Str(s) => Param::Text(s),
                        _ => Param::Other,
                    })
                    .collect();
                launch::check_action(&name, &parameter, &self.actions).map_err(refuse)?
            }
        };
        // The platform data last, and only for a call that passed the rest.
        launch::check_platform_data(args.remaining()).map_err(refuse)?;
        let platform_data = VarDict::decode(args)?;
        if matches!(&launch, Launch::Link { uri } if !is_settings_link(uri)) {
            // A link to no page that Settings has: the app is not given it, nor its token, and does
            // not come forward. The log says so. The caller is answered as for any link, since
            // which pages there are is not its to know: so all of the call is read before this.
            refuse(Refusal::BadLink);
            return Ok(EncodedBody::empty());
        }
        // The stop is checked again, and the launch given, under the gate `release` sets it under:
        // a call read as `closing` begins is answered `Ending`, not taken. Only the clean
        // `closing` is kept in step this way: a process killed or crashing after a launch was
        // given and before its answer went loses it, and the caller is told it may have it.
        let mut gate = held(&self.shared.gate);
        if let Some(answer) = self.closed(&gate, ctx) {
            return answer.result(&self.id);
        }
        let token = token(&platform_data);
        // One that nobody pressed for is nothing to an app that is there already: asked for its
        // windows by itself, it has them, or has them by asking once more (T1806).
        if launch == Launch::Activate && token.is_none() && is_without_press(&platform_data) && (gate.has_given || !self.shared.is_for_a_call) {
            crate::launches::ask_for_windows();
        } else {
            crate::launches::deliver(launch.as_called(is_in_new_window(&platform_data)), token);
        }
        gate.has_given = true;
        // While the app's code loads, the reply is deferred, and answered once that is settled.
        let is_waiting = gate.code == Code::Loads && ctx.defer().map(|reply| gate.wait(reply)).is_some();
        let answer = gate.code.given();
        drop(gate);
        taken_after(&self.shared);
        outcome.taken();
        if is_waiting {
            // Not sent.
            return Ok(EncodedBody::empty());
        }
        answer.result(&self.id)
    }
}

/// The platform data of a call to an app: the token of the person's press, under each of its names.
fn platform_data(token: Option<String>) -> VarDict {
    let mut data = VarDict::new();
    if let Some(token) = token {
        data.extend(launch::TOKENS_IN_CALL.map(|name| (name.into(), Value::Str(token.clone()))));
    }
    data
}

/// Whether an open's platform data asks for a new window.
fn is_in_new_window(platform_data: &VarDict) -> bool {
    matches!(platform_data.get(launch::NEW_WINDOW_IN_CALL).cloned().map(Value::into_unwrapped), Some(Value::Bool(true)))
}

/// Whether a call's platform data says that nobody pressed for it.
fn is_without_press(platform_data: &VarDict) -> bool {
    matches!(platform_data.get(launch::WITHOUT_PRESS_IN_CALL).cloned().map(Value::into_unwrapped), Some(Value::Bool(true)))
}

/// The activation token in a call's platform data, when it is one.
fn token(platform_data: &VarDict) -> Option<String> {
    launch::TOKENS_IN_CALL.into_iter().find_map(|k| match platform_data.get(k).cloned().map(Value::into_unwrapped) {
        Some(Value::Str(s)) => launch::token(&s).map(str::to_string),
        _ => None,
    })
}

/// The process behind a unique name, read through the process descriptor the bus gives
/// (`ProcessFD`): its user, its control group, and whether it is a
/// sandbox's (by its root, or by its name where we may not look under a root).
/// `stuck`: the count a look under a root that does not answer is left to.
fn caller_of(conn: &Connection, unique: &str, own_uid: u32, stuck: &Stuck, within: Duration) -> Read {
    match process_of(conn, unique, within) {
        Ok((uid, fd)) => read_process(fd.as_fd(), uid, own_uid, stuck),
        Err(read) => read,
    }
}

/// The user of a unique name's process, and its descriptor.
fn process_of(conn: &Connection, unique: &str, within: Duration) -> Result<(u32, Arc<OwnedFd>), Read> {
    let creds: VarDict = match conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetConnectionCredentials", &(unique,), within) {
        Ok(c) => c,
        Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => return Err(Read::Gone),
        Err(rune_dbus::Error::MethodError { .. }) => return Err(Read::Unreadable),
        Err(_) => return Err(Read::Transport),
    };
    let uid = creds.get("UnixUserID").cloned().map(Value::into_unwrapped).and_then(|v| v.as_u32()).ok_or(Read::Unreadable)?;
    match creds.get("ProcessFD").cloned().map(Value::into_unwrapped) {
        Some(Value::Fd(fd)) => Ok((uid, fd)),
        _ => Err(Read::Unreadable),
    }
}

/// The process is held by the descriptor the bus gave for the whole read: everything of it is read
/// by its number under `/proc`, and the descriptor is asked last whether that process is still
/// unreaped. A number is given to another process only once its process is reaped, so a read that
/// passes that last check was of the caller's own process, whatever it read; one that fails it is
/// `Unreadable`, or `Ended` when the descriptor says so. The window this leaves is none.
fn read_process(pidfd: BorrowedFd<'_>, uid: u32, own_uid: u32, stuck: &Stuck) -> Read {
    match caller_behind(pidfd, uid, own_uid, stuck) {
        Ok(caller) => Read::Known(caller),
        Err(Read::Unreadable) if has_ended(pidfd) => Read::Ended,
        Err(read) => read,
    }
}

/// Linux's option for a socket's peer as a process descriptor (6.5); `libc` does not name it everywhere.
const SO_PEERPIDFD: libc::c_int = 77;

/// Whether the other end of the connected Unix socket `fd` is the program expected (T2884,
/// [`launch::is_peer`]). The process is the one that made the connection, or, asked from the side
/// that connected, the one that listens. No wherever it cannot be told.
///
/// With `app`: the image's app of that id, in its unit. Without: the desktop, which is a child of
/// the compositor kept at this process's start ([`keep_compositor`]), in the compositor's control
/// group (spec 34); with none kept, no. By the group alone
/// the desktop would be the session, and a program the person runs can be in that (spec 32, section
/// 1); its parent it cannot choose. The compositor's other children pass too, and are the system's
/// own: the desktop's other parts and the compositor's helpers. The compositor takes no orphans (it
/// is no subreaper), so what a child of its starts never counts.
///
/// The compositor is read by a connection of its own, made at the start beside the one the app then
/// draws through: who took the compositor's place between the two would be taken for it. Nothing
/// later is.
pub(crate) fn is_socket_peer(fd: BorrowedFd<'_>, app: Option<&str>) -> bool {
    static STUCK: OnceLock<Stuck> = OnceLock::new();
    let stuck = STUCK.get_or_init(Stuck::default);
    let own = own_uid();
    match app {
        Some(id) => {
            let group = launch::unit_cgroup(own, &launch::unit_name(id));
            launch::is_peer(&peer_of(fd, own, stuck).0, own, Some(&group))
        }
        None => COMPOSITOR.is_peers_parent(fd, own, stuck),
    }
}

static COMPOSITOR: KeptCompositor = KeptCompositor(OnceLock::new());

/// Reads the compositor this process is about to draw to, and keeps it for as long as the process
/// lives. The launcher calls it before any of the app's code runs; only the first call reads.
pub(crate) fn keep_compositor() {
    COMPOSITOR.keep(|| {
        let own = own_uid();
        // A connection handed in comes before the path, as for who draws (libwayland).
        match std::env::var_os("WAYLAND_SOCKET") {
            Some(number) => compositor_of(inherited(number.to_str()?)?.as_fd(), own),
            None => compositor_at(&wayland_socket()?, own),
        }
    });
}

/// A descriptor of our own for the one this process was handed as `number`.
fn inherited(number: &str) -> Option<OwnedFd> {
    let number: libc::c_int = number.parse().ok()?;
    // SAFETY: fcntl fails on a number that is none.
    let own = unsafe { libc::fcntl(number, libc::F_DUPFD_CLOEXEC, 3) };
    // SAFETY: just made, and nothing else owns it.
    (own >= 0).then(|| unsafe { OwnedFd::from_raw_fd(own) })
}

/// The compositor as it was first read. None was found stays none.
struct KeptCompositor(OnceLock<Option<Compositor>>);

impl KeptCompositor {
    fn keep(&self, read: impl FnOnce() -> Option<Compositor>) {
        self.0.get_or_init(read);
    }

    /// Whether the other end of `fd` is the desktop of the kept compositor.
    fn is_peers_parent(&self, fd: BorrowedFd<'_>, own_uid: u32, stuck: &Stuck) -> bool {
        self.0.get().and_then(Option::as_ref).is_some_and(|compositor| is_desktop(fd, compositor, own_uid, stuck))
    }
}

/// The compositor, held by its descriptor for as long as it is compared with.
struct Compositor {
    process: OwnedFd,
    group: String,
}

fn is_desktop(fd: BorrowedFd<'_>, compositor: &Compositor, own_uid: u32, stuck: &Stuck) -> bool {
    let (read, process) = peer_of(fd, own_uid, stuck);
    launch::is_peer(&read, own_uid, Some(&compositor.group)) && process.is_some_and(|process| is_child_of(process.as_fd(), compositor.process.as_fd()))
}

/// Whether `parent` is the parent of `child`, both running. Each is named by its number under `/proc`,
/// which is another process's only once its own is reaped: both are asked after the read.
fn is_child_of(child: BorrowedFd<'_>, parent: BorrowedFd<'_>) -> bool {
    let (Some(of), Some(expected)) = (pid_of(child), pid_of(parent)) else { return false };
    // Its name is in it, in brackets, and may hold any byte: the fields are read after the last.
    let Ok(stat) = std::fs::read(format!("/proc/{of}/stat")) else { return false };
    let stat = String::from_utf8_lossy(&stat);
    let said = stat.rsplit_once(')').and_then(|(_, fields)| fields.split_ascii_whitespace().nth(1)?.parse::<i32>().ok());
    said == Some(expected) && !has_ended(child) && !has_ended(parent) && pid_of(child) == Some(of) && pid_of(parent) == Some(expected)
}

/// What is known of the process at the other end of a socket, read as a caller on the bus is, and the
/// process itself where the system gives it.
fn peer_of(fd: BorrowedFd<'_>, own_uid: u32, stuck: &Stuck) -> (Read, Option<OwnedFd>) {
    let Some((uid, process)) = socket_peer(fd) else { return (Read::Unreadable, None) };
    let read = read_process(process.as_fd(), uid, own_uid, stuck);
    (as_the_check_says(read, process.as_fd()), Some(process))
}

/// The user and the process at the other end of a socket, as the system holds them.
fn socket_peer(fd: BorrowedFd<'_>) -> Option<(u32, OwnedFd)> {
    // SAFETY: a zeroed ucred is a valid buffer for the option.
    let mut who: libc::ucred = unsafe { std::mem::zeroed() };
    socket_option(fd, libc::SO_PEERCRED, &mut who)?;
    let mut process: libc::c_int = -1;
    socket_option(fd, SO_PEERPIDFD, &mut process)?;
    // SAFETY: the option made this descriptor for us, and nothing else owns it.
    (process >= 0).then(|| (who.uid, unsafe { OwnedFd::from_raw_fd(process) }))
}

/// One option of a socket, into `value`. None where the system does not give it.
fn socket_option<T>(fd: BorrowedFd<'_>, option: libc::c_int, value: &mut T) -> Option<()> {
    let mut length = std::mem::size_of::<T>() as libc::socklen_t;
    // SAFETY: `value` is writable for `length` bytes, which is its size.
    let done = unsafe { libc::getsockopt(fd.as_raw_fd(), libc::SOL_SOCKET, option, std::ptr::from_mut(value).cast(), &mut length) };
    (done == 0 && length as usize == std::mem::size_of::<T>()).then_some(())
}

/// Where the compositor this app draws to listens.
fn wayland_socket() -> Option<PathBuf> {
    let display = PathBuf::from(std::env::var_os("WAYLAND_DISPLAY").filter(|name| !name.is_empty())?);
    if display.is_absolute() { Some(display) } else { Some(PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join(display)) }
}

/// The compositor that listens at `path`. The connection is not waited for, and is closed at once.
fn compositor_at(path: &std::path::Path, own_uid: u32) -> Option<Compositor> {
    let bytes = path.as_os_str().as_encoded_bytes();
    // SAFETY: a zeroed sockaddr_un is a valid one to fill in.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    if bytes.len() >= address.sun_path.len() || bytes.contains(&0) {
        return None;
    }
    for (to, from) in address.sun_path.iter_mut().zip(bytes) {
        *to = *from as libc::c_char;
    }
    // SAFETY: socket has no preconditions.
    let socket = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC, 0) };
    if socket < 0 {
        return None;
    }
    // SAFETY: just made, and nothing else owns it.
    let socket = unsafe { OwnedFd::from_raw_fd(socket) };
    // SAFETY: `address` is filled in above, and the length is its own.
    let done = unsafe { libc::connect(socket.as_raw_fd(), std::ptr::from_ref(&address).cast(), std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t) };
    if done != 0 {
        return None;
    }
    compositor_of(socket.as_fd(), own_uid)
}

/// The compositor at the other end of `socket`, of this person. It shuts its memory to the person's
/// programs, and with it its root: what is read of it is its control group alone, which stays open,
/// and not what is read of a caller. No sandbox's process is the compositor of an app of the system's.
fn compositor_of(socket: BorrowedFd<'_>, own_uid: u32) -> Option<Compositor> {
    let (uid, process) = socket_peer(socket)?;
    let pid = pid_of(process.as_fd())?;
    let group = launch::cgroup_of(&std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?)?;
    // Its number was not another's while that was read.
    if uid != own_uid || pid_of(process.as_fd()) != Some(pid) || has_ended(process.as_fd()) {
        return None;
    }
    let read = as_the_check_says(Read::Known(Caller { uid, cgroup: group, has_flatpak_info: false }), process.as_fd());
    let group = read.caller().filter(|compositor| !launch::is_sandboxed(&compositor.cgroup))?.cgroup.clone();
    Some(Compositor { process, group })
}

/// In the behaviour checks' build only: KIT_TEST_PEER_GROUPS names a file of lines `PID GROUP`, and a
/// peer whose process is one of them is taken to be in that group, as on a machine with the units.
#[cfg(feature = "test-hooks")]
fn as_the_check_says(read: Read, process: BorrowedFd<'_>) -> Read {
    let said = std::env::var_os("KIT_TEST_PEER_GROUPS").and_then(|file| std::fs::read_to_string(file).ok());
    let (Read::Known(mut caller), Some(said), Some(pid)) = (read.clone(), said, pid_of(process)) else { return read };
    let group = said.lines().filter_map(|line| line.split_once(' ')).find(|(of, _)| of.parse() == Ok(pid));
    if let Some((_, group)) = group {
        caller.cgroup = group.to_string();
    }
    Read::Known(caller)
}

#[cfg(not(feature = "test-hooks"))]
fn as_the_check_says(read: Read, _process: BorrowedFd<'_>) -> Read {
    read
}

/// Whether the process a process descriptor names is still there and runs no more ([`launch::is_dying`]).
fn process_is_dying(pidfd: BorrowedFd<'_>, is_unreadable: bool) -> bool {
    let Some(pid) = pid_of(pidfd) else { return false };
    let Ok(threads) = std::fs::read_dir(format!("/proc/{pid}/task")) else { return false };
    let threads: Vec<PathBuf> = threads.filter_map(|thread| Some(thread.ok()?.path())).collect();
    let statuses = threads.iter().filter_map(|thread| std::fs::read_to_string(thread.join("status")).ok());
    // A thread's name is in it, and need not be text.
    let stats = threads.iter().filter_map(|thread| std::fs::read(thread.join("stat")).ok()).map(|stat| String::from_utf8_lossy(&stat).into_owned());
    let is_dying = launch::is_dying(statuses, stats, is_unreadable);
    // Its number was not another's while that was read.
    is_dying && pid_of(pidfd) == Some(pid)
}

/// The process of a caller of the user `uid`, by its descriptor.
fn caller_behind(pidfd: BorrowedFd<'_>, uid: u32, own_uid: u32, stuck: &Stuck) -> Result<Caller, Read> {
    let pid = pid_of(pidfd).ok_or(Read::Unreadable)?;
    // Another user's process is said to be so, before anything of it is read that it would refuse
    // us (its root).
    if uid != own_uid {
        return Ok(Caller { uid, cgroup: String::new(), has_flatpak_info: false });
    }
    let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok().and_then(|t| launch::cgroup_of(&t)).ok_or(Read::Unreadable)?;
    // A group that says it is a sandbox's is enough: the root is not read.
    let has_flatpak_info = if launch::is_sandboxed(&cgroup) {
        false
    } else if is_in_own_user_namespace() {
        let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).map_err(|_| Read::Unreadable)?;
        trace_root(pid, "name");
        launch::is_bus_proxy(&comm)
    } else {
        flatpak_info_of(pid, stuck)?
    };
    if pid_of(pidfd) != Some(pid) {
        return Err(Read::Unreadable);
    }
    Ok(Caller { uid, cgroup, has_flatpak_info })
}

/// Whether a process's root holds `/.flatpak-info` (T584). A process in our own mount namespace
/// whose root is `/` sees our root: the answer is ours, read once, and nothing of its file system
/// is touched (two links under `/proc`, which the kernel answers from what it holds). Any other
/// is looked under on a thread of its own within ROOT_READ_WITHIN (kit_core::stuck): its root may
/// be a file system of its own that never answers. A process whose links under `/proc` cannot be
/// read (one of the person's that made itself not dumpable, a program with file capabilities) is
/// `Unreadable`, refused as before.
fn flatpak_info_of(pid: i32, stuck: &Stuck) -> Result<bool, Read> {
    let ns = std::fs::read_link(format!("/proc/{pid}/ns/mnt")).map_err(|_| Read::Unreadable)?;
    let root = std::fs::read_link(format!("/proc/{pid}/root")).map_err(|_| Read::Unreadable)?;
    let trace = |how: &str| trace_root(pid, how);
    if let Some((our_ns, ours)) = our_root()
        && launch::is_our_root(&ns, &root, Some(our_ns))
        && !is_made_foreign(pid)
    {
        trace("ours");
        return Ok(*ours);
    }
    let slow = slow_root();
    let answer = stuck.run("kit-caller-root", launch::ROOT_READ_WITHIN, move || {
        if !slow.is_zero() {
            std::thread::sleep(slow);
        }
        has_flatpak_info(pid)
    });
    trace(match answer {
        Ok(_) => "looked",
        Err(kit_core::stuck::Late::Past) => "past",
        Err(kit_core::stuck::Late::Full) => "full",
        Err(kit_core::stuck::Late::Ended) => "ended",
    });
    match answer {
        Ok(read) => read,
        Err(kit_core::stuck::Late::Ended) => Err(Read::Unreadable),
        Err(_) => Err(Read::Stalled),
    }
}

/// Whether the lines for the checks are written (KIT_TRACE_LAUNCH). Read once, on the thread that may
/// change this process's variables: as the app claims its name, or as its first file is opened.
pub(crate) fn is_traced() -> bool {
    static IS: OnceLock<bool> = OnceLock::new();
    *IS.get_or_init(|| std::env::var_os("KIT_TRACE_LAUNCH").is_some())
}

/// How a caller was told from a sandbox's, a line for the checks ([`is_traced`]).
fn trace_root(pid: i32, how: &str) {
    if is_traced() {
        eprintln!(r#"{{"event":"trace-launch","what":"root","pid":{pid},"how":"{how}"}}"#);
    }
}

/// Whether this process is in a user namespace of its own and in no Flatpak's sandbox
/// (kit_core::launch), read once, as the start claims its name. When its map or its own root
/// cannot be read it is not: callers' roots are looked under, and refused where that is refused.
/// In the behaviour checks' build KIT_TEST_OWN_USERNS is the map read, for machines that let no
/// process make one.
fn is_in_own_user_namespace() -> bool {
    static IS: OnceLock<bool> = OnceLock::new();
    *IS.get_or_init(|| {
        let is_in_flatpak = our_root().is_none_or(|(_, has_info)| *has_info);
        #[cfg(feature = "test-hooks")]
        if let Ok(map) = std::env::var("KIT_TEST_OWN_USERNS") {
            return launch::is_in_own_user_namespace(&map, own_uid(), is_in_flatpak);
        }
        std::fs::read_to_string("/proc/self/uid_map").is_ok_and(|map| launch::is_in_own_user_namespace(&map, own_uid(), is_in_flatpak))
    })
}

/// Our own mount namespace, and whether our root holds `/.flatpak-info`, read once. None when
/// either could not be read: every caller's root is then looked under.
fn our_root() -> Option<&'static (std::path::PathBuf, bool)> {
    static OURS: OnceLock<Option<(std::path::PathBuf, bool)>> = OnceLock::new();
    OURS.get_or_init(|| {
        let ns = std::fs::read_link("/proc/self/ns/mnt").ok()?;
        // SAFETY: getpid has no preconditions and cannot fail.
        let ours = has_flatpak_info(unsafe { libc::getpid() }).ok()?;
        Some((ns, ours))
    })
    .as_ref()
}

/// In the behaviour checks' build only: with KIT_TEST_FOREIGN_COMM, a caller whose process name
/// (`/proc/PID/comm`) is that is looked under as if its root were not ours, so that the look's
/// bound and the count of stuck reads are checked on a machine that lets no process make a root of
/// its own (no chroot, no user namespace). Whether a root is ours is kit_core's unit case.
fn is_made_foreign(pid: i32) -> bool {
    #[cfg(feature = "test-hooks")]
    if let Some(name) = std::env::var_os("KIT_TEST_FOREIGN_COMM") {
        return std::fs::read_to_string(format!("/proc/{pid}/comm")).is_ok_and(|c| std::ffi::OsStr::new(c.trim_end()) == name);
    }
    let _ = pid;
    false
}

/// In the behaviour checks' build only: with KIT_TEST_SLOW_ROOT_MS, the look under a caller's root
/// that is not ours waits this long first, as a root that does not answer would hold it.
fn slow_root() -> Duration {
    #[cfg(feature = "test-hooks")]
    if let Some(ms) = std::env::var("KIT_TEST_SLOW_ROOT_MS").ok().and_then(|v| v.parse::<u64>().ok()) {
        return Duration::from_millis(ms);
    }
    Duration::ZERO
}

/// Whether a process's root holds `/.flatpak-info`. The root is opened first, as a directory, and
/// any failure there is `Unreadable`: a zombie's root cannot be opened (its file system is gone,
/// `ENOENT`), which must not read as "no such file". Only `ENOENT` for the file itself, under that
/// root, is "absent". One that cannot be read (a process of the person's that made itself not
/// dumpable, a program with file capabilities among them) is `Unreadable`.
fn has_flatpak_info(pid: i32) -> Result<bool, Read> {
    let root = CString::new(format!("/proc/{pid}/root")).map_err(|_| Read::Unreadable)?;
    // SAFETY: `root` is a valid C string; the descriptor returned is owned just below.
    let fd = unsafe { libc::open(root.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(Read::Unreadable);
    }
    // SAFETY: `fd` was just returned by open and nothing else owns it.
    let root = unsafe { OwnedFd::from_raw_fd(fd) };
    let name = CString::new(".flatpak-info").map_err(|_| Read::Unreadable)?;
    // SAFETY: a zeroed stat is a valid buffer for fstatat to fill.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: `root` is an open directory, `name` a valid C string, `st` a writable stat.
    let rc = unsafe { libc::fstatat(root.as_raw_fd(), name.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) };
    if rc == 0 {
        return Ok(true);
    }
    match std::io::Error::last_os_error().raw_os_error() {
        Some(libc::ENOENT) => Ok(false),
        _ => Err(Read::Unreadable),
    }
}

/// The process a process descriptor names, from its `fdinfo`: None once that process has been
/// reaped.
fn pid_of(pidfd: BorrowedFd<'_>) -> Option<i32> {
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", pidfd.as_raw_fd())).ok()?;
    info.lines().find_map(|l| l.strip_prefix("Pid:")).and_then(|v| v.trim().parse().ok()).filter(|p: &i32| *p > 0)
}

/// Whether the process a process descriptor names has ended, reaped or not: the descriptor is then
/// readable (pidfd_open(2)).
fn has_ended(pidfd: BorrowedFd<'_>) -> bool {
    let mut poll = libc::pollfd { fd: pidfd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd of ours, written by the call, which does not wait.
    unsafe { libc::poll(&mut poll, 1, 0) == 1 && poll.revents & libc::POLLIN != 0 }
}

fn own_uid() -> u32 {
    // SAFETY: getuid has no preconditions and cannot fail.
    unsafe { libc::getuid() }
}

/// The object path the interface is served at: `/` and the id, its dots made slashes and its
/// dashes underscores. None for an id that is not a bus name of two parts or more.
fn object_path(id: &str) -> Option<String> {
    let parts: Vec<&str> = id.split('.').collect();
    let is_name = id.len() <= 255
        && parts.len() >= 2
        && parts.iter().all(|p| !p.is_empty() && !p.as_bytes()[0].is_ascii_digit() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'));
    is_name.then(|| format!("/{}", id.replace('.', "/").replace('-', "_")))
}

#[cfg(test)]
mod tests {
    /// A program that listens at the path it is given, and says so; with a second argument it first
    /// shuts its memory, as the compositor does.
    const LISTENS: &str = "import ctypes, socket, sys, time\n\
        if len(sys.argv) > 2: ctypes.CDLL(None).prctl(4, 0, 0, 0, 0)\n\
        s = socket.socket(socket.AF_UNIX); s.bind(sys.argv[1]); s.listen(8); print('ready', flush=True); time.sleep(60)\n";

    /// Runs `command` until it says that it listens, and gives a connection to it.
    fn run_listener(command: &mut std::process::Command, path: &std::path::Path) -> (std::process::Child, std::os::unix::net::UnixStream) {
        use std::io::BufRead;
        let mut child = command.stdout(std::process::Stdio::piped()).spawn().expect("a listener");
        let mut said = String::new();
        std::io::BufReader::new(child.stdout.take().expect("its output")).read_line(&mut said).expect("its word");
        assert_eq!(said, "ready\n");
        (child, std::os::unix::net::UnixStream::connect(path).expect("a connection"))
    }

    fn process_of(pid: u32) -> std::os::fd::OwnedFd {
        // SAFETY: the call takes a number and flags, and makes a descriptor that nothing else owns.
        unsafe { std::os::fd::FromRawFd::from_raw_fd(libc::syscall(libc::SYS_pidfd_open, pid, 0) as i32) }
    }

    #[test]
    fn the_desktop_is_the_compositors_own_child_and_only_while_the_compositor_runs() {
        use std::os::fd::AsFd;
        let (own, stuck) = (super::own_uid(), Default::default());
        let folder = std::env::temp_dir().join(format!("kit-desktop-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let group = kit_core::launch::cgroup_of(&std::fs::read_to_string("/proc/self/cgroup").expect("own group")).expect("a group");
        let path = folder.join("s");
        // The shell stands in for the compositor: the listener is its child, and not this process's.
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "python3 -c \"$0\" \"$1\" & echo $! >\"$1.pid\"; wait", LISTENS]).arg(&path);
        let (mut shell, connection) = run_listener(&mut command, &path);
        let of = |pid: u32| super::Compositor { process: process_of(pid), group: group.clone() };
        let its_parent = of(shell.id());
        assert!(super::is_desktop(connection.as_fd(), &its_parent, own, &stuck), "the compositor's own child");
        assert!(!super::is_desktop(connection.as_fd(), &of(std::process::id()), own, &stuck), "the right group, another parent");
        shell.kill().expect("its end");
        shell.wait().expect("its end");
        assert!(!super::is_desktop(connection.as_fd(), &its_parent, own, &stuck), "the compositor is gone");
        let listening = std::fs::read_to_string(folder.join("s.pid")).expect("its number");
        // SAFETY: a signal to the listener that this test started.
        unsafe { libc::kill(listening.trim().parse().expect("a number"), libc::SIGKILL) };
        std::fs::remove_dir_all(&folder).expect("removed");
    }

    /// A compositor and its desktop: a program that listens at the first path, whose child listens at
    /// the second. It takes the first path from whoever had it.
    const SHOWS: &str = "import os, socket, subprocess, sys, time\n\
        if os.path.exists(sys.argv[1]): os.unlink(sys.argv[1])\n\
        s = socket.socket(socket.AF_UNIX); s.bind(sys.argv[1]); s.listen(8)\n\
        c = subprocess.Popen([sys.executable, '-c', 'import ctypes, socket, sys, time; ctypes.CDLL(None).prctl(1, 9); s = socket.socket(socket.AF_UNIX); s.bind(sys.argv[1]); s.listen(8); print(\"ready\", flush=True); time.sleep(60)', sys.argv[2]])\n\
        time.sleep(60)\n";

    #[test]
    fn the_compositor_is_the_one_that_was_there_at_the_start() {
        use std::os::fd::AsFd;
        let (own, stuck) = (super::own_uid(), Default::default());
        let folder = std::env::temp_dir().join(format!("kit-kept-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let display = folder.join("display");
        let show = |dock: &std::path::Path| {
            let mut command = std::process::Command::new("python3");
            command.args(["-c", SHOWS]).arg(&display).arg(dock);
            run_listener(&mut command, dock)
        };
        let (kept, none) = (super::KeptCompositor(Default::default()), super::KeptCompositor(Default::default()));
        // Read before anything listens: none, and none for good.
        none.keep(|| super::compositor_at(&display, own));
        let (mut first, to_first) = show(&folder.join("dock"));
        kept.keep(|| super::compositor_at(&display, own));
        let (mut second, to_second) = show(&folder.join("other"));
        kept.keep(|| super::compositor_at(&display, own));
        none.keep(|| super::compositor_at(&display, own));
        let seen = [
            kept.is_peers_parent(to_second.as_fd(), own, &stuck),
            kept.is_peers_parent(to_first.as_fd(), own, &stuck),
            none.is_peers_parent(to_first.as_fd(), own, &stuck),
        ];
        for program in [&mut first, &mut second] {
            program.kill().expect("its end");
            program.wait().expect("its end");
        }
        std::fs::remove_dir_all(&folder).expect("removed");
        assert_eq!(seen, [false, true, false], "the later one's child, the first one's, and with none kept");
    }

    #[test]
    fn a_connection_handed_in_says_who_made_it() {
        use std::os::fd::{AsFd, AsRawFd};
        let (here, _there) = std::os::unix::net::UnixStream::pair().expect("a pair");
        let handed = super::inherited(&here.as_raw_fd().to_string()).expect("a descriptor");
        let found = super::compositor_of(handed.as_fd(), super::own_uid()).expect("who made the pair");
        assert_eq!(super::pid_of(found.process.as_fd()), Some(std::process::id() as i32));
        assert!(super::inherited("no number").is_none() && super::inherited("987654").is_none());
    }

    #[test]
    fn reading_the_compositor_costs_a_start_under_a_millisecond() {
        let folder = std::env::temp_dir().join(format!("kit-cost-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let path = folder.join("s");
        let mut command = std::process::Command::new("python3");
        command.args(["-c", LISTENS]).arg(&path).arg("shut");
        let (mut program, _connection) = run_listener(&mut command, &path);
        let mut took: Vec<_> = (0..7).map(|_| {
            let start = std::time::Instant::now();
            let found = super::compositor_at(&path, super::own_uid());
            assert!(found.is_some());
            start.elapsed()
        }).collect();
        program.kill().expect("its end");
        program.wait().expect("its end");
        std::fs::remove_dir_all(&folder).expect("removed");
        took.sort();
        println!("MEASURE compositor: {:?} in the middle of 7, {:?} at most", took[3], took[6]);
        // (The listener takes none of these from its queue: eight wait there.)
        assert!(took[3] < std::time::Duration::from_millis(1), "{took:?}");
    }

    #[test]
    fn a_compositor_that_has_shut_its_memory_is_still_found() {
        let folder = std::env::temp_dir().join(format!("kit-compositor-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let path = folder.join("s");
        let mut command = std::process::Command::new("python3");
        command.args(["-c", LISTENS]).arg(&path).arg("shut");
        let (mut program, _connection) = run_listener(&mut command, &path);
        let found = super::compositor_at(&path, super::own_uid());
        program.kill().expect("its end");
        program.wait().expect("its end");
        std::fs::remove_dir_all(&folder).expect("removed");
        assert!(found.is_some());
    }

    /// Of a pair of sockets both ends are this process: the system says so, and its group is read.
    #[test]
    fn the_peer_of_a_socket_is_read_from_the_system() {
        let (here, _there) = std::os::unix::net::UnixStream::pair().unwrap();
        let read = super::peer_of(std::os::fd::AsFd::as_fd(&here), super::own_uid(), &Default::default());
        let own = std::fs::read_to_string("/proc/self/cgroup").ok().and_then(|text| kit_core::launch::cgroup_of(&text));
        assert_eq!(read.0.caller().map(|caller| (caller.uid, Some(caller.cgroup.clone()))), Some((super::own_uid(), own)));
        // This process is no app's unit, and a file is no socket.
        assert!(!super::is_socket_peer(std::os::fd::AsFd::as_fd(&here), Some("com.rougeos.Files")));
        let file = std::fs::File::open("/proc/self/cgroup").unwrap();
        assert!(!super::is_socket_peer(std::os::fd::AsFd::as_fd(&file), Some("com.rougeos.Files")));
    }

    use super::*;
    use std::sync::{TryLockError, Weak};

    #[test]
    fn the_session_bus_is_where_the_sessions_variables_have_it() {
        let of = |vars: &[(&str, &str)]| BusAt::of(|k| vars.iter().find(|(name, _)| *name == k).map(|(_, v)| v.into()));
        let said = of(&[("DBUS_SESSION_BUS_ADDRESS", "unix:path=/none"), ("XDG_RUNTIME_DIR", "/run/me")]);
        assert_eq!(said.address, "unix:path=/none");
        assert!(!said.is_nothing_there(), "one that is said is there, answering or not");
        assert_eq!(of(&[("DBUS_SESSION_BUS_ADDRESS", ""), ("XDG_RUNTIME_DIR", "/a b,c;%é")]).address, "unix:path=/a%20b%2cc%3b%25%c3%a9/bus");
        let own = format!("unix:path=/run/user/{}/bus", own_uid());
        assert_eq!((of(&[]).address, of(&[("XDG_RUNTIME_DIR", "run/me")]).address), (own.clone(), own));
        let folder = std::env::temp_dir().join(format!("kit-bus-at-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let at = of(&[("XDG_RUNTIME_DIR", folder.to_str().unwrap())]);
        assert!(at.is_nothing_there());
        std::fs::write(folder.join("bus"), "").unwrap();
        assert!(!at.is_nothing_there());
        // One that cannot be looked at: the folder is closed to us (never to root).
        let closed = std::os::unix::fs::PermissionsExt::from_mode;
        std::fs::set_permissions(&folder, closed(0)).unwrap();
        assert!(!at.is_nothing_there());
        std::fs::set_permissions(&folder, closed(0o700)).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// With no bus there is nobody to send the person's press to: it is not waited for, and stays
    /// the request's.
    #[test]
    fn a_request_that_reaches_no_bus_keeps_its_press() {
        use kit_core::apps::{Disks, Places, Request, SETTINGS, open_settings};
        use kit_core::entries::{Folder, Owner};
        let root = std::env::temp_dir().join(format!("kit-press-{}", std::process::id()));
        let applications = root.join("applications");
        std::fs::create_dir_all(&applications).unwrap();
        std::fs::write(applications.join(format!("{SETTINGS}.desktop")), "[Desktop Entry]\nType=Application\nName=Settings\nDBusActivatable=true\nMimeType=x-scheme-handler/rouge-settings;\n").unwrap();
        let none = root.join("none");
        let places = Places {
            folders: vec![Folder { path: applications, of: Owner::Image }],
            saved: none.clone(),
            image: none.clone(),
            mime: none.clone(),
            text_kinds: none.clone(),
            own_folders: Vec::new(),
            has_manager: false,
            is_sandboxed: false,
            programs: Vec::new(),
            locale: Default::default(),
            home: root.clone(),
            env: vec![("DBUS_SESSION_BUS_ADDRESS".into(), "unix:path=/nonexistent".into())],
        };
        let (request, (send, answer)) = (Request::new(1), std::sync::mpsc::channel());
        request.for_press(Box::new(move |_| answer));
        open_settings("rouge-settings:apps.defaults", &places, &Disks::default(), &Apps, &request);
        std::fs::remove_dir_all(&root).unwrap();
        assert!(send.send(Some("token".to_string())).is_ok(), "the press was taken for a request that reached nothing");
    }

    /// A reply's stand-in: notes, as it is dropped, whether the gate was free then.
    struct Noted(Weak<Mutex<Gate<Noted>>>, Arc<AtomicBool>);

    impl Drop for Noted {
        fn drop(&mut self) {
            let is_free = self.0.upgrade().is_some_and(|gate| !matches!(gate.try_lock(), Err(TryLockError::WouldBlock)));
            self.1.store(is_free, Ordering::SeqCst);
        }
    }

    /// A deliver that panics under the gate (Deferred::answer's `give`): the reply taken out is
    /// dropped once the gate is free, never under it, and the gate, poisoned, still shuts and is
    /// read, as closing's `release` needs it to.
    #[test]
    fn a_deliver_that_panics_under_the_gate_lets_the_gate_go_first_and_leaves_it_usable() {
        let gate = Arc::new(Mutex::new(Gate::new(Code::Loaded)));
        let was_free = Arc::new(AtomicBool::new(false));
        held(&gate).judged = Some(Noted(Arc::downgrade(&gate), Arc::clone(&was_free)));
        let mut is_taken = false;
        let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            take_and_give(&gate, &mut is_taken, |_| panic!("a deliver that panics, in a test"));
        }));
        assert!(unwound.is_err());
        assert!(is_taken, "the reply was taken: the slot is not the answering thread's any more");
        assert!(held(&gate).judged.is_none());
        assert!(was_free.load(Ordering::SeqCst), "the reply was dropped while the gate was held");
        assert!(gate.is_poisoned());
        assert!(!held(&gate).has_given && !held(&gate).is_shut);
        assert!(held(&gate).settle(Moment::Closed, || unreachable!()).is_empty());
        assert!(held(&gate).is_shut);
        // A give after the shut is refused by its own check, under the same poisoned gate.
        held(&gate).judged = Some(Noted(Weak::new(), was_free));
        let judged = take_and_give(&gate, &mut is_taken, |gate| !gate.is_shut);
        assert!(matches!(judged, Judged::NotGiven(_, Answer::Ending)));
    }

    /// A start by the bus with two launches that wait, and an open still being judged.
    fn waiting() -> Gate<&'static str> {
        let mut gate = Gate::new(Code::Loads);
        gate.wait("first");
        gate.wait("second");
        gate.judged = Some("judged");
        gate
    }

    #[test]
    fn the_launches_that_wait_are_answered_by_the_first_thing_that_settles_them() {
        use Answer::*;
        let given = |answer| vec![("first", answer), ("second", answer)];
        let with_judged = |answer, judged| [given(answer), vec![("judged", judged)]].concat();
        for (moment, is_taken_back, answers, code) in [
            (Moment::Loaded, false, given(Taken), Code::Loaded),
            (Moment::Bound, false, given(Taken), Code::Loaded),
            (Moment::Failed, false, given(DidNotStart), Code::Failed),
            (Moment::Unserved, false, with_judged(DidNotStart, DidNotStart), Code::Failed),
            (Moment::Stopped, true, with_judged(Ending, Ending), Code::Stopping),
            // The app has them already.
            (Moment::Stopped, false, with_judged(Taken, Ending), Code::Loaded),
            (Moment::Closed, true, with_judged(Taken, Ending), Code::Loaded),
        ] {
            let mut gate = waiting();
            assert_eq!(gate.settle(moment, || is_taken_back), answers, "{moment:?}");
            assert!(gate.code == code && gate.until.is_none(), "{moment:?}");
            // Whatever comes after it, that stays, and is what a launch given a moment before is told.
            for later in [Moment::Bound, Moment::Loaded, Moment::Failed, Moment::Unserved, Moment::Stopped, Moment::Closed, Moment::Lost] {
                gate.settle(later, || unreachable!("{moment:?}, then {later:?}"));
                assert_eq!(gate.code, code, "{moment:?}, then {later:?}");
            }
        }
    }

    /// A serving thread that ends unasked answers for nothing it does not know.
    #[test]
    fn what_waits_as_the_serving_thread_is_lost_is_not_answered() {
        let mut gate = waiting();
        assert_eq!(gate.settle(Moment::Lost, || unreachable!()), [("judged", Answer::Ending)]);
        assert!(gate.is_shut && gate.code == Code::Loads && gate.waiting.len() == 2);
    }

    #[test]
    fn an_open_judged_while_the_code_loads_waits_like_the_rest() {
        let gate = Mutex::new(waiting());
        let mut is_taken = false;
        assert!(matches!(take_and_give(&gate, &mut is_taken, |_| true), Judged::Given(None, _)));
        assert!(held(&gate).has_given && held(&gate).judged.is_none());
        assert_eq!(held(&gate).settle(Moment::Failed, || unreachable!()).len(), 3);
        // Refused, it is answered at once.
        held(&gate).judged = Some("refused");
        assert!(matches!(take_and_give(&gate, &mut is_taken, |_| false), Judged::NotGiven("refused", _)));
        assert!(matches!(take_and_give(&gate, &mut is_taken, |_| unreachable!()), Judged::Answered));
    }
}
