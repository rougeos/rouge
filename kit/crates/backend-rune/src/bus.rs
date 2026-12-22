//! The app's name on the session bus, and the launches that reach it there (Linux;
//! docs/proposals/app-lifetime.md, section 4; docs/app-structure.md, "Launches").
//!
//! Every use of the bus library is in this file. What is decided about a call (who may make it,
//! what it may carry) is not: it is `kit_core::launch`, plain functions this file asks. Here:
//!
//! - [`claim`]: before any of the app's code runs. On a system whose image ships the app's unit,
//!   a start from outside that unit (a terminal) has the user manager start the unit and hands
//!   its launch to it. Otherwise the process asks for its app's id as a name on the session bus,
//!   without queueing and without letting it be replaced. Owning it, it serves
//!   `org.freedesktop.Application` at the id's object path, on a thread of its own. Finding it
//!   owned, it hands its own launch to the owner, after [`kit_core::launch::check_owner`], and
//!   the launcher exits. A process that cannot serve (no second connection for reading callers,
//!   a bus that gives no process descriptors, no thread) owns no name, and says so.
//! - Each call, before any of the app's code sees it: a caller refused before is refused again
//!   from memory; otherwise its credentials are asked on the second connection
//!   (`GetConnectionCredentials`), its process is read through the process descriptor given
//!   there (`ProcessFD`), never through a bare process number, and the rules are applied: the
//!   caller's, the rate, the body's size, then the arguments, the platform data last. A refusal
//!   is answered as an error named by the refusal. An accepted call becomes a launch event
//!   ([`crate::launches::deliver`]).
//! - [`release`]: at the start of `closing`, the name is let go (waited for, briefly), and every
//!   call from then on is answered `com.rougeos.Launch.Ending`, so that a start that sent it asks
//!   for the name again and becomes the app.
//!
//! What is read before a call can be refused: the bus library reads a whole message into memory
//! before it is dispatched, up to its own bound (128 MiB, the protocol's), and has no setting to
//! lower it; the bus itself bounds what a connection may send (dbus-daemon's session default is
//! the same 128 MiB, dbus-broker's 16 MiB). Nothing of a body is decoded before its size is
//! checked here ([`kit_core::launch::MAX_BODY_BYTES`]).

use std::ffi::CString;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use kit_core::backend::Claim;
use kit_core::launch::{self, Action, AfterCall, Caller, Launch, OwnerRefusal, Param, Questions, Rate, Read, Refusal, Route, Said, Verdicts};
use rune_dbus::{CallContext, Connection, DbusDecode, Decoder, EncodedBody, Interface, MethodError, ObjectPath, PollSource, Value, VarDict, Wakeup, fdo, poll_until};

/// How long connecting and asking for the name may take before the app starts without them.
const SETUP_WITHIN: Duration = Duration::from_secs(2);
/// How long a forwarded launch may wait for the owner's answer: past it, the owner is taken to
/// hang, and the start says so with the app's id (section 7 of the proposal).
const FORWARD_WITHIN: Duration = Duration::from_secs(2);
/// How long a credentials question may take: the bus answers it from what it holds.
const CREDENTIALS_WITHIN: Duration = Duration::from_millis(200);
/// How long a start keeps asking for the name while its owner ends (closing's bound is 200 ms).
const HANDOVER_WITHIN: Duration = Duration::from_secs(1);
/// How long a start through the unit waits for the app to own its name.
const UNIT_WITHIN: Duration = Duration::from_secs(10);
/// How long `closing` waits for the name to be let go.
const RELEASE_WITHIN: Duration = Duration::from_millis(50);
/// Once the name is let go, the calls the bus had already routed to the process are read and
/// answered until the socket has been quiet this long; then it is read no more, and closed.
const DRAIN_QUIET: Duration = Duration::from_millis(20);
/// The most the reading after the release goes on, quiet or not: past it, what is on the socket is
/// left unread (a local process calling the connection's own name in a loop could keep it from
/// ever being quiet). The drain runs on this thread beside the closing's handlers, from the
/// release on, which is the closing's first act; it is over well inside CLOSING_BOUND (200 ms,
/// kit_core::backend), so that what the bus had routed before the release is answered whatever
/// the handlers take, and the drain never holds the process past the closing's own end.
const DRAIN_WITHIN: Duration = Duration::from_millis(100);
/// How often a start through the unit asks the user manager again to start it, while nobody
/// holds the name (the unit may have been ending when it was first asked).
const UNIT_AGAIN_EVERY: Duration = Duration::from_millis(200);
/// How often the second connection may be made again after it failed.
const RECONNECT_EVERY: Duration = Duration::from_secs(1);
/// Where the image ships its user units: a read-only part of the system, so that whether the
/// owner check asks for the unit is not a thing any program can change (what it does not stop is
/// in the proposal, section 4).
const IMAGE_UNITS: &str = "/usr/lib/systemd/user";

const BUS: &str = "org.freedesktop.DBus";
const BUS_PATH: &str = "/org/freedesktop/DBus";
const APPLICATION: &str = "org.freedesktop.Application";
const NAME_HAS_NO_OWNER: &str = "org.freedesktop.DBus.Error.NameHasNoOwner";

/// What the serving thread and the rest of the process share, while the process owns its name.
struct Shared {
    /// The name is owned, and the serving thread runs: calls are taken.
    serving: AtomicBool,
    /// `closing` has begun: calls are answered `Ending`, and the name is let go. Also the gate a
    /// launch is given to the app under: [`release`] sets it under this lock, and a call checks it
    /// and delivers its launch under the same lock, so no launch is taken once it is set. What is
    /// done under it is short: a launch put in the queue to the app's thread.
    ending: Mutex<bool>,
    wakeup: Wakeup,
    /// Set by the serving thread once the name is let go (or its connection gone).
    released: (Mutex<bool>, Condvar),
}

static SERVING: Mutex<Option<Arc<Shared>>> = Mutex::new(None);

/// Owns `id` on the session bus and serves the application interface, or hands `own` (this
/// start's launch; None for a start with none) to the process that already owns it. No session
/// bus, or an id that makes no object path: this process is the first, and owns nothing (said in
/// one line).
pub(crate) fn claim(id: &str, own: Option<&Launch>, actions: Vec<Action>) -> Claim {
    let Some(path) = object_path(id) else {
        eprintln!("kit: {} is not a bus name: this process owns nothing on the session bus", launch::printable(id));
        return Claim::First;
    };
    let conn = match Connection::session_timeout(SETUP_WITHIN) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("kit: no session bus ({}): {id} owns no name there, and a second start of it starts a second process", launch::printable(&e.to_string()));
            return Claim::First;
        }
    };
    let unit = launch::unit_name(id);
    let shipped = (unit.len() <= launch::MAX_UNIT_NAME_BYTES && Path::new(IMAGE_UNITS).join(&unit).exists()).then_some(unit.as_str());
    let own_cgroup = std::fs::read_to_string("/proc/self/cgroup").ok().and_then(|t| launch::cgroup_of(&t));
    match launch::route(own_cgroup.as_deref(), own_uid(), shipped) {
        Route::ThroughUnit => return through_unit(&conn, id, &unit, own),
        Route::Unknown => {
            return Claim::Refused(format!(
                "{id} is installed (its unit {unit} is in {IMAGE_UNITS}), and this process's own control group could not be read (/proc/self/cgroup, control groups v2): it can't tell whether it is that unit, so it does not start"
            ));
        }
        Route::Claim => {}
    }

    // What serving needs, before the name is asked for: a process that cannot serve owns nothing.
    let Ok(credentials) = Connection::session_timeout(SETUP_WITHIN) else {
        eprintln!("kit: {id} could not open a second connection to the session bus, to read its callers: it owns no name there");
        return Claim::First;
    };
    if let Some(missing) = no_process_fd(&credentials) {
        eprintln!("kit: {id} owns no name on the session bus: {missing}; every launch from another process would be refused");
        return Claim::First;
    }
    let Ok(wakeup) = Wakeup::new() else {
        eprintln!("kit: {id} cannot serve its name (no wakeup descriptor): it owns no name on the session bus");
        return Claim::First;
    };
    let shared = Arc::new(Shared { serving: AtomicBool::new(false), ending: Mutex::new(false), wakeup, released: (Mutex::new(false), Condvar::new()) });
    // Served before the name is asked for, so that a call that comes with the name finds it (the
    // bus may hand it over while the name is being asked for). Until the name is owned, only a
    // call sent to the name is taken: one sent to this start's unique name gets `Ending`.
    conn.serve_at(&path, Application::new(id, Arc::clone(&shared), actions, credentials));

    let deadline = Instant::now() + HANDOVER_WITHIN;
    let mut is_last = false;
    loop {
        match conn.request_name(id, fdo::REQUEST_NAME_DO_NOT_QUEUE, SETUP_WITHIN) {
            Ok(fdo::REQUEST_NAME_REPLY_PRIMARY_OWNER) => return serve(conn, id.to_string(), shared),
            Ok(fdo::REQUEST_NAME_REPLY_EXISTS) => match forward(&conn, id, own, shipped, Route::Claim) {
                Forward::Done(claim) => return claim,
                Forward::OwnerGone if is_last => break,
                Forward::OwnerGone => {
                    std::thread::sleep(Duration::from_millis(50));
                    // One last ask after the last wait.
                    is_last = Instant::now() >= deadline;
                }
            },
            Ok(other) => {
                eprintln!("kit: the session bus answered {other} when {id} asked for its name: it owns nothing there");
                return Claim::First;
            }
            Err(e) => {
                eprintln!("kit: {id} could not ask for its name on the session bus ({}): it owns nothing there", launch::printable(&e.to_string()));
                return Claim::First;
            }
        }
    }
    Claim::Refused(format!("{id} is ending and its name is still held after {} s: start it again", HANDOVER_WITHIN.as_secs()))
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

/// Pumps the connection on a thread of its own: what came with the name first, then as it comes.
fn serve(conn: Connection, id: String, shared: Arc<Shared>) -> Claim {
    let ours = Arc::clone(&shared);
    let name = id.clone();
    shared.serving.store(true, Ordering::Release);
    let spawned = std::thread::Builder::new().name("kit-launches".into()).spawn(move || {
        let conn = conn;
        let mut is_released = false;
        // A call the bus held until the name was owned may have been read with its answer.
        let mut gone = conn.pump_incoming().is_err();
        while !gone {
            if !is_released && *ours.ending.lock().unwrap() {
                // The name first: from its release on, the bus holds launches for the app's next
                // process (its unit, Type=dbus, is stopped and started again behind it). Calls it
                // had already routed here, read during the release and after it, are judged and
                // answered: a refused one as refused, one that would be taken with `Ending`
                // (Application::call), which our launcher sends again.
                conn.release_name(&name, RELEASE_WITHIN).ok();
                is_released = true;
                set_released(&ours);
                drain(&conn);
                // Read no more: nothing is answered from here on, by this thread or any other.
                break;
            }
            let mut sources = [PollSource::read(conn.as_fd()), PollSource::read(ours.wakeup.as_fd())];
            // An interrupted wait is retried inside poll_until (rune-dbus, src/poll.rs): an error
            // here is the descriptors' own.
            if poll_until(&mut sources, None).is_err() {
                break;
            }
            if sources[1].is_readable() {
                ours.wakeup.clear();
            }
            if sources[0].is_readable() && conn.pump_incoming().is_err() {
                gone = true;
            }
        }
        if !is_released {
            eprintln!("kit: {name}'s session bus connection ended: launches no longer reach it");
        }
        conn.close();
        set_released(&ours);
    });
    match spawned {
        Ok(_) => {
            *SERVING.lock().unwrap() = Some(shared);
            Claim::First
        }
        Err(e) => {
            // The connection went with the closure: the bus has let the name go with it.
            shared.serving.store(false, Ordering::Release);
            eprintln!("kit: {id} could not start its thread for launches ({e}): it owns no name on the session bus");
            Claim::First
        }
    }
}

/// Reads and answers what is on the socket until it has been quiet for DRAIN_QUIET, for at most
/// DRAIN_WITHIN in all.
fn drain(conn: &Connection) {
    let until = rune_core::time::now() + DRAIN_WITHIN;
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

fn set_released(shared: &Shared) {
    let (done, cv) = &shared.released;
    *done.lock().unwrap() = true;
    cv.notify_all();
}

/// From the start of `closing`: calls are answered `Ending`, and the name is let go, waited for
/// at most [`RELEASE_WITHIN`].
pub(crate) fn release() {
    let Some(shared) = SERVING.lock().unwrap().clone() else { return };
    *shared.ending.lock().unwrap() = true;
    shared.wakeup.wake();
    let (done, cv) = &shared.released;
    let held = done.lock().unwrap();
    let _ = cv.wait_timeout_while(held, RELEASE_WITHIN, |is_done| !*is_done);
}

enum Forward {
    Done(Claim),
    /// The owner ended, or is ending, and the call is known not to have reached it: ask for the
    /// name again.
    OwnerGone,
}

/// Hands this start's launch to the owner of `id`, once the owner is checked. `shipped`: the
/// app's unit, when the image ships it.
/// `route`: this start's own (Claim inside the app's unit, ThroughUnit from a terminal).
fn forward(conn: &Connection, id: &str, own: Option<&Launch>, shipped: Option<&str>, route: Route) -> Forward {
    let owner: Result<String, _> = conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(id,), CREDENTIALS_WITHIN);
    let owner = match owner {
        Ok(o) => o,
        Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => return Forward::OwnerGone,
        Err(e) => return Forward::Done(Claim::Refused(format!("the session bus did not say which process holds {id} ({}): nothing was sent", launch::printable(&e.to_string())))),
    };
    let read = caller_of(conn, &owner, own_uid());
    if read == Read::Gone {
        return Forward::OwnerGone;
    }
    if read == Read::Unreadable {
        // The owner may have ended between the two questions: if the name has gone, or another
        // now holds it, ask for the name again.
        let again: Result<String, _> = conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(id,), CREDENTIALS_WITHIN);
        if again.as_deref().map_or(true, |o| o != owner) {
            return Forward::OwnerGone;
        }
    }
    if let Err(why) = launch::check_owner(read.caller(), own_uid(), shipped) {
        let is_held_elsewhere = launch::is_held_elsewhere(route, shipped, &why);
        let line = match why {
            OwnerRefusal::Unknown => format!("{id} is held on the session bus by a process that could not be read: nothing was sent to it"),
            OwnerRefusal::OtherUser => format!("{id} is held on the session bus by another user's process: nothing was sent to it"),
            OwnerRefusal::Sandboxed(cgroup) => format!("{id} is held on the session bus by a sandboxed app ({}): nothing was sent to it", launch::printable(&cgroup)),
            OwnerRefusal::NotTheUnit(cgroup) => format!(
                "{id} is held on the session bus by another program ({}), not by the app's own {}: nothing was sent to it; end that program and start the app again",
                launch::printable(&cgroup),
                shipped.unwrap_or_default()
            ),
        };
        return Forward::Done(if is_held_elsewhere { Claim::Yielded(line) } else { Claim::Refused(line) });
    }
    // A start with no launch of its own (--windowless: the session's, at sign-in) asks nothing of
    // the app that already runs.
    let Some(own) = own else { return Forward::Done(Claim::Forwarded) };
    let mut platform_data = VarDict::new();
    if let Some(token) = std::env::var("XDG_ACTIVATION_TOKEN").ok().as_deref().and_then(launch::token) {
        platform_data.insert("activation-token".into(), Value::Str(token.to_string()));
    }
    let Some(path) = object_path(id) else { return Forward::Done(Claim::First) };
    let answer: Result<(), _> = match own {
        Launch::Activate => conn.call(Some(&owner), &path, Some(APPLICATION), "Activate", &(platform_data,), FORWARD_WITHIN),
        Launch::Open { paths } => {
            let uris: Vec<String> = paths.iter().map(|p| launch::file_uri(p)).collect();
            conn.call(Some(&owner), &path, Some(APPLICATION), "Open", &(uris, platform_data), FORWARD_WITHIN)
        }
        Launch::Action { name, input } => {
            let parameter: Vec<Value> = input.iter().map(|t| Value::Str(t.clone())).collect();
            conn.call(Some(&owner), &path, Some(APPLICATION), "ActivateAction", &(name.clone(), parameter, platform_data), FORWARD_WITHIN)
        }
    };
    let Err(e) = answer else { return Forward::Done(Claim::Forwarded) };
    let name = match &e {
        rune_dbus::Error::TimedOut => None,
        rune_dbus::Error::MethodError { name, .. } => Some(name.as_str()),
        _ => Some("org.freedesktop.DBus.Error.Disconnected"),
    };
    Forward::Done(Claim::Refused(match launch::after_call(name) {
        AfterCall::Retry => return Forward::OwnerGone,
        AfterCall::Unknown => format!("{id} was sent the launch and did not answer within {} s: it may have it; nothing is sent again", FORWARD_WITHIN.as_secs()),
        AfterCall::Refused => format!("{id} refused the launch: {}", launch::printable(&e.to_string())),
    }))
}

/// On the image, a start from outside the app's unit: the user manager starts the unit (or finds
/// it running), and the launch goes to the process that then owns the name, checked as any owner.
fn through_unit(conn: &Connection, id: &str, unit: &str, own: Option<&Launch>) -> Claim {
    eprintln!("kit: {id} is installed: this start goes to it through its unit {unit} (a build of your own of the app runs with kit-react dev, under its .Devel id)");
    // Owned already: by the unit, the launch goes to it; by another program, refused at once. The
    // unit is started only when nobody holds the name.
    let owner: Result<String, _> = conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(id,), CREDENTIALS_WITHIN);
    match owner {
        Ok(_) => {
            if let Forward::Done(claim) = forward(conn, id, own, Some(unit), Route::ThroughUnit) {
                return claim;
            }
        }
        Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => {}
        Err(e) => return Claim::Refused(format!("the session bus did not say which process holds {id} ({}): nothing was sent", launch::printable(&e.to_string()))),
    }
    let started: Result<ObjectPath, _> = conn.call(
        Some("org.freedesktop.systemd1"),
        "/org/freedesktop/systemd1",
        Some("org.freedesktop.systemd1.Manager"),
        "StartUnit",
        &(unit, "replace"),
        SETUP_WITHIN,
    );
    if let Err(e) = started {
        return Claim::Refused(format!("the user manager would not start {unit} for {id} ({}): nothing was sent", launch::printable(&e.to_string())));
    }
    let deadline = Instant::now() + UNIT_WITHIN;
    let mut asked = Instant::now();
    loop {
        match forward(conn, id, own, Some(unit), Route::ThroughUnit) {
            Forward::Done(claim) => return claim,
            Forward::OwnerGone if Instant::now() >= deadline => {
                return Claim::Refused(format!("{unit} was started and {id} did not take its name within {} s: nothing was sent", UNIT_WITHIN.as_secs()));
            }
            Forward::OwnerGone => {
                // Nobody holds the name: the unit may have been ending when it was asked (its
                // closing lets the name go first), and that start did nothing. Asked again; the
                // manager queues a start behind a stop under way.
                if asked.elapsed() >= UNIT_AGAIN_EVERY {
                    let _: Result<ObjectPath, _> = conn.call(
                        Some("org.freedesktop.systemd1"),
                        "/org/freedesktop/systemd1",
                        Some("org.freedesktop.systemd1.Manager"),
                        "StartUnit",
                        &(unit, "replace"),
                        SETUP_WITHIN,
                    );
                    asked = Instant::now();
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// The application interface, served while the process owns its name.
struct Application {
    /// The app's id: the name a call is sent to.
    id: String,
    shared: Arc<Shared>,
    actions: Vec<Action>,
    uid: u32,
    /// A connection of its own for credentials questions, asked while a call is handled; made
    /// again, at most once a second, when it fails.
    credentials: Mutex<(Option<Connection>, Instant)>,
    rate: Mutex<Rate>,
    questions: Mutex<Questions>,
    verdicts: Mutex<Verdicts>,
    said: Mutex<Said>,
}

/// Why a call is not taken: refused, with the caller's group when it was read.
struct NotTaken(Refusal, String);

impl Application {
    fn new(id: &str, shared: Arc<Shared>, actions: Vec<Action>, credentials: Connection) -> Self {
        Self {
            id: id.to_string(),
            shared,
            actions,
            uid: own_uid(),
            credentials: Mutex::new((Some(credentials), Instant::now())),
            rate: Mutex::new(Rate::default()),
            questions: Mutex::new(Questions::default()),
            verdicts: Mutex::new(Verdicts::default()),
            said: Mutex::new(Said::default()),
        }
    }

    /// The caller read through the second connection, or why it could not be. While that
    /// connection is down, every call is `Transport` (refused, never remembered) without a
    /// question, and the connection is made again at most once a second: a caller refused then
    /// costs one question on each later call, until it is read. Asked in `closing` too: a call
    /// the bus routed before the name went is judged, so that a refused one is answered as one.
    fn read(&self, unique: &str) -> Read {
        let mut held = self.credentials.lock().unwrap();
        if held.0.is_none() && held.1.elapsed() >= RECONNECT_EVERY {
            *held = (Connection::session_timeout(CREDENTIALS_WITHIN).ok(), Instant::now());
        }
        let Some(conn) = held.0.as_ref() else { return Read::Transport };
        let read = caller_of(conn, unique, self.uid);
        if read == Read::Transport {
            *held = (None, Instant::now());
        }
        read
    }

    /// The caller checked by the rules, refused callers remembered; its control group, for the
    /// rate.
    fn caller(&self, unique: &str) -> Result<String, NotTaken> {
        if let Some(why) = self.verdicts.lock().unwrap().refused(unique) {
            return Err(NotTaken(why, String::new()));
        }
        // Every caller that is not remembered costs a question: all of them together, at most
        // MAX_QUESTIONS_PER_SECOND a second.
        self.questions.lock().unwrap().allow(Instant::now()).map_err(|why| NotTaken(why, String::new()))?;
        let read = self.read(unique);
        let cgroup = read.caller().map(|c| c.cgroup.clone()).unwrap_or_default();
        if let Err(why) = launch::check_caller(read.caller(), self.uid) {
            if launch::is_remembered(&read) {
                self.verdicts.lock().unwrap().remember(unique, why.clone());
            }
            return Err(NotTaken(why, cgroup));
        }
        self.rate.lock().unwrap().allow(&cgroup, Instant::now()).map_err(|why| NotTaken(why, cgroup.clone()))?;
        Ok(cgroup)
    }

    /// The refusal, written to the log once a second for each reason (with the count of those not
    /// written), and answered to the caller.
    fn refuse(&self, member: &str, why: Refusal, unique: &str, cgroup: &str) -> MethodError {
        if let Some(skipped) = self.said.lock().unwrap().allow(&why, Instant::now()) {
            let from = if cgroup.is_empty() { launch::printable(unique) } else { format!("{} ({})", launch::printable(unique), launch::printable(cgroup)) };
            let more = if skipped > 0 { format!("; {skipped} more refused for this since the last line") } else { String::new() };
            eprintln!("kit: a launch ({member}) from {from} was refused: {}{more}", why.message());
        }
        MethodError::custom(why.name(), why.message())
    }

    /// Whether a call is answered `Ending` before anything of it is read: the name is not known
    /// to be owned yet and the call was not sent to it (the bus routes a call sent to the name
    /// only to its owner).
    fn is_unowned(&self, ctx: &CallContext<'_>) -> bool {
        !self.shared.serving.load(Ordering::Acquire) && ctx.header.destination.as_deref() != Some(self.id.as_str())
    }

    /// Whether a call that passed every check is answered `Ending` and not taken: `closing` has
    /// begun (`is_ending`, read under the gate by the caller), or the name is not owned.
    fn is_closed(&self, is_ending: bool, ctx: &CallContext<'_>) -> bool {
        is_ending || self.is_unowned(ctx)
    }
}

fn ending() -> MethodError {
    MethodError::custom(launch::ENDING, "the app is ending: the launch did not reach it; start it again")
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

    fn expected_method_signature(&self, member: &str) -> Option<&'static str> {
        match member {
            "Activate" => Some("a{sv}"),
            "Open" => Some("asa{sv}"),
            "ActivateAction" => Some("sava{sv}"),
            _ => None,
        }
    }

    fn call(&self, ctx: &CallContext<'_>, member: &str, args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        if !matches!(member, "Activate" | "Open" | "ActivateAction") {
            return Err(MethodError::unknown_method(member));
        }
        // In `closing` a call is still judged (one the bus routed before the name went): refused,
        // it is answered as refused; one that would be taken is answered `Ending` at the gate.
        if self.is_unowned(ctx) {
            return Err(ending());
        }
        let unique = ctx.sender().unwrap_or("");
        // Who calls, before anything of the call is read; then its size, before it is decoded.
        let cgroup = self.caller(unique).map_err(|NotTaken(why, cgroup)| self.refuse(member, why, unique, &cgroup))?;
        let refuse = |why: Refusal| self.refuse(member, why, unique, &cgroup);
        launch::check_body(member, args.remaining()).map_err(refuse)?;
        let launch = match member {
            "Activate" => Launch::Activate,
            "Open" => launch::check_open(&Vec::<String>::decode(args)?).map_err(refuse)?,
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
        // The stop is checked again, and the launch given, under the gate `release` sets it under:
        // a call read as `closing` begins is answered `Ending`, not taken. Only the clean
        // `closing` is kept in step this way: a process killed or crashing after a launch was
        // given and before its answer went loses it, and the caller is told it may have it.
        let gate = self.shared.ending.lock().unwrap();
        if self.is_closed(*gate, ctx) {
            return Err(ending());
        }
        if let Some(t) = token(&platform_data) {
            crate::launches::keep_token(Some(t));
        }
        crate::launches::deliver(launch);
        drop(gate);
        Ok(EncodedBody::empty())
    }
}

/// The activation token in a call's platform data, when it is one.
fn token(platform_data: &VarDict) -> Option<String> {
    ["activation-token", "desktop-startup-id"].into_iter().find_map(|k| match platform_data.get(k).cloned().map(Value::into_unwrapped) {
        Some(Value::Str(s)) => launch::token(&s).map(str::to_string),
        _ => None,
    })
}

/// The process behind a unique name, read through the process descriptor the bus gives
/// (`ProcessFD`): its user, its control group, and whether its root holds `/.flatpak-info`.
fn caller_of(conn: &Connection, unique: &str, own_uid: u32) -> Read {
    match read_caller(conn, unique, own_uid) {
        Ok(c) => Read::Known(c),
        Err(r) => r,
    }
}

fn read_caller(conn: &Connection, unique: &str, own_uid: u32) -> Result<Caller, Read> {
    let creds: VarDict = match conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetConnectionCredentials", &(unique,), CREDENTIALS_WITHIN) {
        Ok(c) => c,
        Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => return Err(Read::Gone),
        Err(rune_dbus::Error::MethodError { .. }) => return Err(Read::Unreadable),
        Err(_) => return Err(Read::Transport),
    };
    let uid = creds.get("UnixUserID").cloned().map(Value::into_unwrapped).and_then(|v| v.as_u32()).ok_or(Read::Unreadable)?;
    let Some(Value::Fd(fd)) = creds.get("ProcessFD").cloned().map(Value::into_unwrapped) else { return Err(Read::Unreadable) };
    let pidfd = fd.as_fd();
    let pid = pid_of(pidfd).ok_or(Read::Unreadable)?;
    // Another user's process is said to be so, before anything of it is read that it would refuse
    // us (its root).
    if uid != own_uid {
        return Ok(Caller { uid, cgroup: String::new(), has_flatpak_info: false });
    }
    let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok().and_then(|t| launch::cgroup_of(&t)).ok_or(Read::Unreadable)?;
    // A group that says it is a sandbox's is enough: the root is not read.
    let has_flatpak_info = if launch::is_sandboxed(&cgroup) { false } else { has_flatpak_info(pid)? };
    // The descriptor still names that process: it was not reaped (and its number given to
    // another) while it was read.
    if pid_of(pidfd) != Some(pid) {
        return Err(Read::Unreadable);
    }
    Ok(Caller { uid, cgroup, has_flatpak_info })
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
