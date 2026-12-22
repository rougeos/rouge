//! The app's name on the session bus, and the launches that reach it there (Linux;
//! docs/proposals/app-lifetime.md, section 4; docs/app-structure.md, "Launches").
//!
//! Every use of the bus library is in this file. What is decided about a call (who may make it,
//! what it may carry) is not: it is `kit_core::launch`, plain functions this file asks. Here:
//!
//! - [`claim`]: before any of the app's code runs, the process asks for its app's id as a name on
//!   the session bus, without queueing and without letting it be replaced. Owning it, it serves
//!   `org.freedesktop.Application` at the id's object path, on a thread of its own. Finding it
//!   owned, it hands its own launch to the owner, after [`kit_core::launch::check_owner`], and
//!   the launcher exits.
//! - Each call: the caller's unique name, from the message, is asked for its credentials on a
//!   second connection (`GetConnectionCredentials`); its process is read through the process
//!   descriptor given there (`ProcessFD`), never through a bare process number; the rules are
//!   applied; a refusal is answered as an error named by the refusal, and nothing reaches the app.
//!   An accepted call becomes a launch event ([`crate::launches::deliver`]).
//! - [`release`]: at the start of `closing`, the name is let go, so that the next launch starts
//!   the app again rather than reaching a process that is ending.

use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::backend::Claim;
use kit_core::launch::{self, Action, Caller, Launch, OwnerRefusal, Param, Rate, Refusal};
use rune_dbus::{CallContext, Connection, DbusDecode, Decoder, EncodedBody, Interface, MethodError, PollSource, Value, VarDict, Wakeup, fdo, poll_until};

/// How long connecting and asking for the name may take before the app starts without them.
const SETUP_WITHIN: Duration = Duration::from_secs(2);
/// How long a forwarded launch may wait for the owner's answer: past it, the owner is taken to
/// hang, and the start says so with the app's id (section 7 of the proposal).
const FORWARD_WITHIN: Duration = Duration::from_secs(2);
/// How long a credentials question may take.
const CREDENTIALS_WITHIN: Duration = Duration::from_millis(500);
/// Where the image ships its user units: a read-only part of the system, so its files say what
/// the image is, and no caller can make one appear.
const IMAGE_UNITS: &str = "/usr/lib/systemd/user";

const BUS: &str = "org.freedesktop.DBus";
const BUS_PATH: &str = "/org/freedesktop/DBus";
const APPLICATION: &str = "org.freedesktop.Application";

/// The serving thread's stop, while it runs.
static SERVING: Mutex<Option<Arc<Stop>>> = Mutex::new(None);

struct Stop {
    stopped: AtomicBool,
    wakeup: Wakeup,
}

/// Owns `id` on the session bus and serves the application interface, or hands `own` (this
/// start's launch) to the process that already owns it. No session bus, or an id that makes no
/// object path: this process is the first, and owns nothing (said in one line).
pub(crate) fn claim(id: &str, own: Option<&Launch>, actions: Vec<Action>) -> Claim {
    let Some(path) = object_path(id) else {
        eprintln!("kit: {id} is not a bus name: this process owns nothing on the session bus");
        return Claim::First;
    };
    let conn = match Connection::session_timeout(SETUP_WITHIN) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("kit: no session bus ({e}): {id} owns no name there, and a second start of it starts a second process");
            return Claim::First;
        }
    };
    // Calls may come as soon as the name is owned: the interface is served first.
    let credentials = Connection::session_timeout(SETUP_WITHIN).ok();
    conn.serve_at(&path, Application { actions, credentials: Mutex::new(credentials), rate: Mutex::new(Rate::default()), uid: own_uid(), said_too_fast: Mutex::new(None) });
    // The owner may be ending (inside its closing, it has let the name go or is about to): then
    // this start asks again, and becomes the app.
    for _ in 0..ATTEMPTS {
        match conn.request_name(id, fdo::REQUEST_NAME_DO_NOT_QUEUE, SETUP_WITHIN) {
            Ok(fdo::REQUEST_NAME_REPLY_PRIMARY_OWNER) => {
                serve(conn, id.to_string());
                return Claim::First;
            }
            Ok(fdo::REQUEST_NAME_REPLY_EXISTS) => match forward(&conn, id, own) {
                Forward::Done(claim) => return claim,
                Forward::OwnerGone => std::thread::sleep(Duration::from_millis(50)),
            },
            Ok(other) => {
                eprintln!("kit: the session bus answered {other} when {id} asked for its name: it owns nothing there");
                return Claim::First;
            }
            Err(e) => {
                eprintln!("kit: {id} could not ask for its name on the session bus ({e}): it owns nothing there");
                return Claim::First;
            }
        }
    }
    Claim::Refused(format!("{id} is ending and its name is still held: start it again"))
}

/// How many times a start asks for the name while its owner is ending (closing's bound is 200 ms).
const ATTEMPTS: usize = 8;

enum Forward {
    Done(Claim),
    /// The owner ended, or is ending, before it took the launch: ask for the name again.
    OwnerGone,
}

/// Whether an error says that the name's owner went away while it was asked.
fn is_gone(e: &rune_dbus::Error) -> bool {
    matches!(e.error_name(), Some("org.freedesktop.DBus.Error.NoReply" | "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner" | "org.freedesktop.DBus.Error.UnknownObject" | "org.freedesktop.DBus.Error.UnknownMethod"))
}

/// Pumps the connection on a thread of its own until [`release`].
fn serve(conn: Connection, id: String) {
    let Ok(wakeup) = Wakeup::new() else {
        eprintln!("kit: {id} cannot serve its name (no wakeup): it lets it go");
        conn.release_name(&id, SETUP_WITHIN).ok();
        return;
    };
    let stop = Arc::new(Stop { stopped: AtomicBool::new(false), wakeup });
    let ours = Arc::clone(&stop);
    let spawned = std::thread::Builder::new().name("kit-launches".into()).spawn(move || {
        while !ours.stopped.load(Ordering::Acquire) {
            let mut sources = [PollSource::read(conn.as_fd()), PollSource::read(ours.wakeup.as_fd())];
            if poll_until(&mut sources, None).is_err() || ours.stopped.load(Ordering::Acquire) {
                break;
            }
            if sources[0].is_readable() && conn.pump_incoming().is_err() {
                eprintln!("kit: {id}'s session bus connection ended: launches no longer reach it");
                break;
            }
        }
        conn.release_name(&id, Duration::from_millis(200)).ok();
        conn.close();
    });
    if spawned.is_ok() {
        *SERVING.lock().unwrap() = Some(stop);
    }
}

/// Lets go of the name, from the serving thread; returns at once.
pub(crate) fn release() {
    if let Some(stop) = SERVING.lock().unwrap().take() {
        stop.stopped.store(true, Ordering::Release);
        stop.wakeup.wake();
    }
}

/// Hands this start's launch to the owner of `id`, once the owner is checked.
fn forward(conn: &Connection, id: &str, own: Option<&Launch>) -> Forward {
    let owner: Result<String, _> = conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(id,), CREDENTIALS_WITHIN);
    let Ok(owner) = owner else { return Forward::OwnerGone };
    let unit = launch::unit_name(id);
    let shipped = Path::new(IMAGE_UNITS).join(&unit).exists().then_some(unit.as_str());
    if let Err(why) = launch::check_owner(caller_of(conn, &owner).as_ref(), own_uid(), shipped) {
        return Forward::Done(Claim::Refused(match why {
            OwnerRefusal::Unknown => format!("{id} is held on the session bus by a process that could not be read: nothing was sent to it"),
            OwnerRefusal::OtherUser => format!("{id} is held on the session bus by another user's process: nothing was sent to it"),
            OwnerRefusal::Sandboxed(cgroup) => format!("{id} is held on the session bus by a sandboxed app ({cgroup}): nothing was sent to it"),
            OwnerRefusal::NotTheUnit(cgroup) => format!("{id} is held on the session bus by another program ({cgroup}), not by the app's own {unit}: nothing was sent to it; end that program and start the app again"),
        }));
    }
    let mut platform_data = VarDict::new();
    if let Some(token) = std::env::var("XDG_ACTIVATION_TOKEN").ok().filter(|t| !t.is_empty()) {
        platform_data.insert("activation-token".into(), Value::Str(token));
    }
    let Some(path) = object_path(id) else { return Forward::Done(Claim::First) };
    let answer: Result<(), _> = match own.unwrap_or(&Launch::Activate) {
        Launch::Activate => conn.call(Some(&owner), &path, Some(APPLICATION), "Activate", &(platform_data,), FORWARD_WITHIN),
        Launch::Open { paths } => {
            let uris: Vec<String> = paths.iter().map(|p| file_uri(p)).collect();
            conn.call(Some(&owner), &path, Some(APPLICATION), "Open", &(uris, platform_data), FORWARD_WITHIN)
        }
        Launch::Action { name, input } => {
            let parameter: Vec<Value> = input.iter().map(|t| Value::Str(t.clone())).collect();
            conn.call(Some(&owner), &path, Some(APPLICATION), "ActivateAction", &(name.clone(), parameter, platform_data), FORWARD_WITHIN)
        }
    };
    Forward::Done(match answer {
        Ok(()) => Claim::Forwarded,
        Err(e) if is_gone(&e) => return Forward::OwnerGone,
        Err(rune_dbus::Error::TimedOut) => Claim::Refused(format!("{id} is running but does not answer (nothing within {} s)", FORWARD_WITHIN.as_secs())),
        Err(e) => Claim::Refused(format!("{id} refused the launch: {e}")),
    })
}

/// The application interface, served while the process owns its name.
struct Application {
    actions: Vec<Action>,
    /// A connection of its own for credentials questions, asked while a call is handled.
    credentials: Mutex<Option<Connection>>,
    rate: Mutex<Rate>,
    uid: u32,
    /// When a too fast caller was last named in the log: once a second at most.
    said_too_fast: Mutex<Option<Instant>>,
}

impl Application {
    /// The caller checked by the rules; its control group, for the rate.
    fn caller(&self, ctx: &CallContext<'_>) -> Result<String, Refusal> {
        let caller = ctx.sender().and_then(|s| self.credentials.lock().unwrap().as_ref().and_then(|c| caller_of(c, s)));
        launch::check_caller(caller.as_ref(), self.uid)?;
        let cgroup = caller.map(|c| c.cgroup).unwrap_or_default();
        self.rate.lock().unwrap().allow(&cgroup, Instant::now())?;
        Ok(cgroup)
    }

    fn refuse(&self, member: &str, why: Refusal, from: &str) -> MethodError {
        let quiet = why == Refusal::TooFast && {
            let mut said = self.said_too_fast.lock().unwrap();
            let recent = said.is_some_and(|t| t.elapsed() < Duration::from_secs(1));
            if !recent {
                *said = Some(Instant::now());
            }
            recent
        };
        if !quiet {
            eprintln!("kit: a launch ({member}) from {} was refused: {}", if from.is_empty() { "an unknown caller" } else { from }, why.message());
        }
        MethodError::custom(why.name(), why.message())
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
        // Who calls, before anything of the call is read.
        let from = self.caller(ctx).map_err(|why| self.refuse(member, why, ctx.sender().unwrap_or("")))?;
        let accepted = match member {
            "Activate" => (Ok(Launch::Activate), VarDict::decode(args)?),
            "Open" => {
                let uris = Vec::<String>::decode(args)?;
                (launch::check_open(&uris), VarDict::decode(args)?)
            }
            _ => {
                let name = String::decode(args)?;
                let parameter: Vec<Param> = Vec::<Value>::decode(args)?
                    .into_iter()
                    .map(|v| match v.into_unwrapped() {
                        Value::Str(s) => Param::Text(s),
                        _ => Param::Other,
                    })
                    .collect();
                (launch::check_action(&name, &parameter, &self.actions), VarDict::decode(args)?)
            }
        };
        let (launch, platform_data) = accepted;
        let launch = launch.map_err(|why| self.refuse(member, why, &from))?;
        crate::launches::keep_token(token(&platform_data));
        crate::launches::deliver(launch);
        Ok(EncodedBody::empty())
    }
}

/// The activation token in a call's platform data.
fn token(platform_data: &VarDict) -> Option<String> {
    ["activation-token", "desktop-startup-id"].into_iter().find_map(|k| platform_data.get(k).cloned().map(Value::into_unwrapped).and_then(|v| match v {
        Value::Str(s) if !s.is_empty() && s.len() <= 4096 => Some(s),
        _ => None,
    }))
}

/// The caller behind a unique name, read through the process descriptor the bus gives
/// (`ProcessFD`): its user and its control group. None when the bus gives no descriptor, or the
/// process ended while it was read.
fn caller_of(conn: &Connection, unique: &str) -> Option<Caller> {
    let creds: VarDict = conn.call(Some(BUS), BUS_PATH, Some(BUS), "GetConnectionCredentials", &(unique,), CREDENTIALS_WITHIN).ok()?;
    let uid = creds.get("UnixUserID").cloned().map(Value::into_unwrapped)?.as_u32()?;
    let Value::Fd(fd) = creds.get("ProcessFD").cloned().map(Value::into_unwrapped)? else { return None };
    let pidfd = fd.as_fd();
    let pid = pid_of(pidfd)?;
    let cgroup = launch::cgroup_of(&std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?)?;
    // The descriptor still names that process: it did not end (and its number go to another)
    // while its group was read.
    (pid_of(pidfd) == Some(pid)).then_some(Caller { uid, cgroup, has_flatpak_info: false })
}

/// The process a process descriptor names, from its `fdinfo`: None once that process has ended.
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

/// A `file:` URI for an absolute path: every byte but letters, digits, `/` and `-._~` escaped.
fn file_uri(path: &str) -> String {
    let mut out = String::from("file://");
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
