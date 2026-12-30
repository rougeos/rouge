//! The units family: the source `apps.runs`, the apps' units as the service manager of the person's
//! session has them, how each ended, and the word that ends one (docs/proposals/app-states.md).
//!
//! What the app is told, one line each time it changes, ten a second at most:
//! - `runs`: each start of an app that is not over: the app's id, `start` (the manager's own id of
//!   that start, which no other ever has), and `starting`, `running` or `ending`. A start of a
//!   Flatpak whose sandbox is not there yet is `starting` too, and has `waits`, as has a service
//!   whose program the manager has not run yet (`look_at_processes`, `is_not_started`);
//! - `ends`: each start that ended by itself while this helper ran, until the app's next start:
//!   by a `fault` (a crash, the memory guard, the watchdog), or `exited` with its `status`. An end
//!   that somebody asked for is not there: a stop, or a signal that is a program's normal end or
//!   somebody's word.
//!
//! A write `{"end":"START"}` ends that start and no other: the manager is asked to stop its unit,
//! which it then does not start again, and what is left 2 s after it took that word is killed. It is
//! `done` once it is over. What was asked for is seen through, even once the app has gone.
//!
//! With `"gently":true` the app is asked and no more: each process of its unit is sent the signal that
//! ends a program in good order (SIGTERM), and nothing is stopped or killed, then or later. The
//! sandbox's own processes are left out: one of them ending takes the app with it at once. `done` once
//! it is over, `refused` where it goes on after 10 s. Not by the manager's `Kill` of the whole unit,
//! which would reach those too.
//!
//! The manager says each change to whoever subscribed, with all that is read here in the one
//! signal. Any program of the session can send a signal of that form, so only the manager's own
//! connection is heard. A unit's name says whose it is; a program outside a sandbox can take any
//! name (D183), so this is for showing.
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures_lite::{Stream, StreamExt, future};
use serde_json::{Value as Json, json};
use tokio::sync::OnceCell;
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio::task::JoinHandle;
use tokio::time::Instant;
use zbus::message::{Sequence, Type as MessageType};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, Message, MessageStream};

/// Which app a unit is named after: one rule with the look at who holds a disk (os/who).
pub(crate) use rouge_who::app_of;

use crate::bus::{self, Failure, Tries};
use crate::{input, lines};

const SOURCE: &str = "apps.runs";
const BUS: &str = "org.freedesktop.DBus";
const NAME: &str = "org.freedesktop.systemd1";
const ROOT: &str = "/org/freedesktop/systemd1";
const UNITS: &str = "/org/freedesktop/systemd1/unit/";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const UNIT: &str = "org.freedesktop.systemd1.Unit";
const SERVICE: &str = "org.freedesktop.systemd1.Service";
const SCOPE_UNIT: &str = "org.freedesktop.systemd1.Scope";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The most units kept, and the most ends.
const MAX_UNITS: usize = 512;
const MAX_ENDS: usize = 64;
/// The most starts being ended at once, and the most writes that wait for one of them.
const MAX_WRITES: usize = 64;
/// How long an app has to end once the manager has taken the word, and then what was killed.
const TO_END: Duration = Duration::from_secs(2);
const TO_DIE: Duration = Duration::from_secs(3);
/// How long one that was asked gently has to end: it may be saving.
const TO_HEED: Duration = Duration::from_secs(10);
/// A Flatpak's own processes in an app's unit.
const SANDBOX_OWN: [&str; 2] = ["bwrap", "xdg-dbus-proxy"];
/// How long the manager has to answer a word, and how often it is told one that it does not answer.
const CALL_LIMIT: Duration = Duration::from_secs(2);
const MAX_TRIES: u32 = 3;
/// The longest that the helper goes on once its input has closed.
const TO_FINISH: Duration = Duration::from_secs(30);
/// The least time between two lines to the app.
const LINE_GAP: Duration = Duration::from_millis(100);
/// The most signals that wait for the loop.
const MAX_WAITING: usize = 64;
/// The longest refusal passed on.
const MAX_DETAIL: usize = 400;
/// How often, and how far apart, a process of a unit that is up is looked at while it cannot be told
/// what it runs: 50 ms at most, once a start.
const EXEC_LOOKS: u32 = 50;
const EXEC_LOOK_GAP: Duration = Duration::from_millis(1);
/// The signals of a program's own fault: ILL, TRAP, ABRT, BUS, FPE, SEGV, XCPU, XFSZ, SYS.
const FAULTS: [i32; 9] = [4, 5, 6, 7, 8, 11, 24, 25, 31];
/// Those that end a program in good order, or are somebody's word: HUP, INT, KILL, PIPE, TERM.
const ASKED: [i32; 5] = [1, 2, 9, 13, 15];

type Properties = HashMap<String, OwnedValue>;
/// A process's control group, by its number (`Outside`).
type GroupOf = fn(i32) -> Option<String>;
/// Where the processes are read, and the folder that the image's programs are in.
struct Programs {
    proc: PathBuf,
    usr: PathBuf,
    cgroup: PathBuf,
}

impl Programs {
    /// `KIT_SYSTEM_IMAGE` stands for `/usr`, for the checks, as for the other families, and
    /// `KIT_SYSTEM_CGROUP` for the folder of the control groups.
    fn of_the_session() -> Programs {
        let folder = |name, default: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| default.into());
        Programs { proc: "/proc".into(), usr: folder("KIT_SYSTEM_IMAGE", "/usr"), cgroup: folder("KIT_SYSTEM_CGROUP", "/sys/fs/cgroup") }
    }
}

enum Event {
    /// A line of the app's; none once it has closed the input.
    Input(Option<Vec<u8>>),
    /// One of the manager's.
    Signal(Message),
    /// A unit of the manager's list with this number was read.
    Read { list: u32, path: String, at: Sequence, unit: Properties },
    /// These of that list are there, and nothing more is known of them.
    There { list: u32, paths: Vec<String> },
    /// That list was read whole, or could not be.
    Listed(u32, Result<(), Failure>),
    /// Whether the service at this path is of `Type=exec`; none where the manager did not say.
    Type(String, Option<bool>),
    /// What came of a word.
    Told(ToSay, Answer),
    /// Another connection has the manager's name, or none.
    ManagerGone,
    BusEnded,
}

/// Why the manager's units are not followed any more.
enum Over {
    ManagerGone,
    BusEnded,
    Failed(Failure),
}

pub async fn run(group_of: GroupOf) {
    let (tx, mut input) = channel(MAX_WAITING);
    input::spawn(move |line| tx.blocking_send(line).is_ok(), || {});
    let mut said = Said::default();
    let mut tries = Tries::new("units");
    loop {
        let failure = match connect().await {
            Ok((conn, mut owners)) => match on_bus(&conn, &mut owners, &mut input, &mut said, &mut tries, group_of).await {
                Some(failure) => {
                    said.state(failure.state);
                    // A step also fails because the bus has gone, before that was read anywhere else. It
                    // ends the helper here too: trying again is for a bus that stays.
                    let pause = tokio::time::sleep(tries.failed(failure));
                    if without_a_manager(is_bus_ended(&mut owners, pause), &mut input).await {
                        return;
                    }
                    continue;
                }
                None => return,
            },
            Err(failure) => failure,
        };
        said.state(failure.state);
        without_a_manager(tokio::time::sleep(tries.failed(failure)), &mut input).await;
    }
}

/// Follows the manager on this bus, and the next one that takes its name, until the bus ends.
async fn on_bus(
    conn: &Connection, owners: &mut MessageStream, input: &mut Receiver<Vec<u8>>, said: &mut Said, tries: &mut Tries,
    group_of: GroupOf,
) -> Option<Failure> {
    loop {
        let manager = match bus::step("ask for the service manager", manager_now(conn)).await {
            Ok(manager) => manager,
            Err(failure) => return Some(failure),
        };
        match manager {
            Some(manager) => match follow(conn, &manager, owners, input, said, tries, group_of).await {
                // Its words are of units that the next one may not have.
                Over::ManagerGone => said.state("unknown"),
                Over::BusEnded => return None,
                Over::Failed(failure) => return Some(failure),
            },
            None => {
                said.state("noService");
                let Some(Ok(_)) = without_a_manager(owners.next(), input).await else { return None };
            }
        }
    }
}

/// Waits for `pause`, and says at once when the bus ends meanwhile.
async fn is_bus_ended(owners: &mut MessageStream, pause: impl Future<Output = ()>) -> bool {
    let ended = async {
        // An error is the connection's last word.
        while let Some(Ok(_)) = owners.next().await {}
        true
    };
    future::or(ended, async {
        pause.await;
        false
    })
    .await
}

/// Does `work`, and answers the app meanwhile: with no manager, nothing can be ended. The process
/// ends with the input.
async fn without_a_manager<T>(work: impl Future<Output = T>, input: &mut Receiver<Vec<u8>>) -> T {
    let mut work = std::pin::pin!(work);
    loop {
        let done = async { Err(work.as_mut().await) };
        match future::or(done, async { Ok(input.recv().await) }).await {
            Err(done) => return done,
            Ok(Some(line)) => {
                let id = serde_json::from_slice::<Json>(&line).ok().and_then(|o| o["id"].as_u64());
                lines::send(&answer(id, json!({ "result": "unavailable" })));
            }
            Ok(None) => std::process::exit(0),
        }
    }
}

/// One try: the session bus, and who has the manager's name on it from now on.
async fn connect() -> Result<(Connection, MessageStream), Failure> {
    let conn = bus::connection("session bus", Connection::session()).await?;
    let owners = async {
        let rule = MatchRule::builder().msg_type(MessageType::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
        MessageStream::for_match_rule(rule.arg(0, NAME)?.build(), &conn, Some(MAX_WAITING)).await
    };
    let owners = bus::step("subscribe", owners).await?;
    Ok((conn, owners))
}

/// The connection that has the manager's name. Asked of the bus, which starts nothing for it.
async fn manager_now(conn: &Connection) -> zbus::Result<Option<String>> {
    match conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetNameOwner", &(NAME,)).await {
        Ok(reply) => Ok(Some(reply.body().deserialize()?)),
        Err(zbus::Error::MethodError(error, ..)) if error.as_str() == "org.freedesktop.DBus.Error.NameHasNoOwner" => Ok(None),
        Err(e) => Err(e),
    }
}

/// Follows the units of the manager on the connection `manager`.
async fn follow(
    conn: &Connection, manager: &str, owners: &mut MessageStream, input: &mut Receiver<Vec<u8>>, said: &mut Said, tries: &mut Tries,
    group_of: GroupOf,
) -> Over {
    let signals = async {
        let rule = MatchRule::builder().msg_type(MessageType::Signal).sender(manager)?.path_namespace(ROOT)?.build();
        MessageStream::for_match_rule(rule, conn, Some(MAX_WAITING)).await
    };
    let mut signals = match bus::step("subscribe", signals).await {
        Ok(signals) => signals,
        Err(failure) => return Over::Failed(failure),
    };
    let (tx, mut events) = channel(MAX_WAITING);
    let subscribed = Arc::new(OnceCell::new());
    // It wants the list, as after a reload.
    let mut model = Model { group_of: Some(group_of), programs: Some(Programs::of_the_session()), ..Model::default() };
    model.reloading(false);
    // The number of the list asked for last, who reads it, and how long to wait before the next.
    let (mut asked, mut listing, mut pause) = (0, None::<JoinHandle<()>>, Duration::ZERO);
    // Whether the last list that was asked for could be read, so that the app is told the runs.
    let mut is_known = false;
    let mut endings = Endings::default();
    // Once the input has closed: when the helper ends, whatever is still to do.
    let mut last: Option<Instant> = None;

    let over = loop {
        if let Some(list) = model.list.as_ref().filter(|list| list.number != asked) {
            asked = list.number;
            let next = spawn_list(conn, manager, &tx, &subscribed, asked, std::mem::take(&mut pause));
            if let Some(before) = listing.replace(next) {
                before.abort();
            }
        }
        for path in std::mem::take(&mut model.to_ask) {
            spawn_ask(conn, manager, &tx, path);
        }
        let now = Instant::now();
        endings.settle(&mut model);
        for word in endings.due(now) {
            spawn_word(conn, manager, &tx, word);
        }
        if last.is_some_and(|last| endings.is_empty() || last <= now) {
            std::process::exit(0);
        }
        if is_known && last.is_none() {
            // A run whose `Type` is asked for is not told before the answer, which is bounded.
            match model.asking.is_empty() {
                true => said.value(&model, now),
                false => said.due = None,
            }
        }
        let until = [said.due, endings.next(), last].into_iter().flatten().min();
        let Some(event) = next(input, last.is_some(), &mut signals, owners, manager, &mut events, until).await else { continue };
        match event {
            Event::Input(None) => {
                last = Some(Instant::now() + TO_FINISH);
                lines::close();
                // Nothing is told any more, so nothing waits to be.
                said.due = None;
            }
            Event::Input(Some(line)) => {
                if let Some(word) = write(&line, &mut model, &mut endings) {
                    spawn_word(conn, manager, &tx, word);
                }
            }
            Event::Signal(signal) => drop(model.heard(&signal)),
            // What a list still says that a reload has overtaken is worth nothing, its failure too.
            Event::Read { list, .. } | Event::There { list, .. } | Event::Listed(list, _) if !model.reads(list) => {}
            Event::Read { path, at, unit, .. } => model.read(&path, at, &unit),
            Event::There { paths, .. } => paths.iter().for_each(|path| model.seen(path)),
            Event::Listed(_, Ok(())) => {
                model.listed();
                is_known = true;
                tries.worked();
            }
            // What is being ended goes on: a manager that is slow is when that is needed. What ran is
            // kept, and told again once a list was read.
            Event::Listed(_, Err(failure)) => {
                is_known = false;
                said.state(failure.state);
                pause = tries.failed(failure);
                model.reloading(false);
            }
            Event::Type(path, is_exec) => model.typed(&path, is_exec),
            Event::Told(word, answer) => {
                if let Some(word) = endings.told(word, answer, &mut model, Instant::now()) {
                    spawn_word(conn, manager, &tx, word);
                }
            }
            Event::ManagerGone => break Over::ManagerGone,
            Event::BusEnded => break Over::BusEnded,
        }
    };
    // Whoever it was that ended, nobody is left to end these.
    if let Some(listing) = listing {
        listing.abort();
    }
    endings.give_up();
    if last.is_some() {
        std::process::exit(0);
    }
    over
}

/// The next event, or none by `until`. The app's lines first: there are few. The manager's signals
/// come before the answers to calls, which the library hands over in the order they were received:
/// so what was said of a unit before it was read is heard before it.
async fn next(
    input: &mut Receiver<Vec<u8>>, is_closed: bool, signals: &mut (impl Stream<Item = zbus::Result<Message>> + Unpin),
    owners: &mut (impl Stream<Item = zbus::Result<Message>> + Unpin), manager: &str, events: &mut Receiver<Event>, until: Option<Instant>,
) -> Option<Event> {
    let line = async {
        match is_closed {
            true => future::pending().await,
            false => Event::Input(input.recv().await),
        }
    };
    let signal = async {
        loop {
            match signals.next().await {
                Some(Ok(signal)) => break Event::Signal(signal),
                Some(Err(_)) => {}
                None => break Event::BusEnded,
            }
        }
    };
    let owner = async {
        loop {
            match owners.next().await {
                // It had the name before this was read.
                Some(Ok(change)) if new_owner(&change).as_deref() == Some(manager) => {}
                Some(Ok(_)) => break Event::ManagerGone,
                // An error is the connection's last word.
                Some(Err(_)) | None => break Event::BusEnded,
            }
        }
    };
    let event = async {
        match events.recv().await {
            Some(event) => event,
            None => future::pending().await,
        }
    };
    let event = future::or(future::or(line, signal), future::or(owner, event));
    match until {
        Some(until) => tokio::time::timeout_at(until, event).await.ok(),
        None => Some(event.await),
    }
}

/// Who has the manager's name from this change on.
fn new_owner(change: &Message) -> Option<String> {
    let (_, _, new): (String, String, String) = change.body().deserialize().ok()?;
    Some(new)
}

/// Reads the list with this number after `pause`: what there is, once the manager tells what changes,
/// so that nothing falls between the two.
fn spawn_list(conn: &Connection, manager: &str, tx: &Sender<Event>, subscribed: &Arc<OnceCell<()>>, list: u32, pause: Duration) -> JoinHandle<()> {
    let (conn, manager, tx, subscribed) = (conn.clone(), manager.to_string(), tx.clone(), Arc::clone(subscribed));
    tokio::spawn(async move {
        if !pause.is_zero() {
            tokio::time::sleep(pause).await;
        }
        let read = read_list(&conn, &manager, &tx, &subscribed, list).await;
        let _ = tx.send(Event::Listed(list, read)).await;
    })
}

async fn read_list(conn: &Connection, manager: &str, tx: &Sender<Event>, subscribed: &OnceCell<()>, list: u32) -> Result<(), Failure> {
    bus::step("be told what changes", subscribed.get_or_try_init(|| subscribe(conn, manager))).await?;
    type Row = (String, String, String, String, String, String, OwnedObjectPath, u32, String, OwnedObjectPath);
    let rows = bus::step("list the units", async {
        let patterns = ["app-*.service", "app-*.scope"].as_slice();
        let none: &[&str] = &[];
        let reply = conn.call_method(Some(manager), ROOT, Some(MANAGER), "ListUnitsByPatterns", &(none, patterns)).await?;
        reply.body().deserialize::<Vec<Row>>()
    });
    let rows = rows.await?.into_iter().filter(|row| app_of_path(&row.6).is_some());
    // Those that are over come last: past the most, it is they that are not read.
    let (mut paths, over): (Vec<Row>, Vec<Row>) = rows.partition(|row| !matches!(row.3.as_str(), "inactive" | "failed"));
    paths.extend(over);
    let mut paths: Vec<String> = paths.into_iter().map(|row| row.6.to_string()).collect();
    let mut there = paths.split_off(paths.len().min(MAX_UNITS));
    for path in paths {
        let read = async {
            match conn.call_method(Some(manager), path.as_str(), Some(PROPERTIES), "GetAll", &(UNIT,)).await {
                Err(zbus::Error::MethodError(error, ..)) => Ok(Err(error)),
                reply => reply.map(Ok),
            }
        };
        match bus::step("read the units", read).await? {
            Ok(reply) => match reply.body().deserialize::<Properties>() {
                Ok(mut unit) => {
                    // A service's main process is of its own interface.
                    if path.ends_with("_2eservice") {
                        let service = async {
                            match conn.call_method(Some(manager), path.as_str(), Some(PROPERTIES), "GetAll", &(SERVICE,)).await {
                                Err(zbus::Error::MethodError(..)) => Ok(None),
                                reply => reply.map(Some),
                            }
                        };
                        let service = bus::step("read the units", service).await?;
                        if let Some(Ok(mut more)) = service.map(|reply| reply.body().deserialize::<Properties>()) {
                            unit.extend(more.drain().filter(|(key, _)| key == "MainPID" || key == "Type"));
                        }
                    }
                    tx.send(Event::Read { list, path, at: reply.recv_position(), unit }).await.map_err(|_| bus::ended())?;
                }
                Err(_) => there.push(path),
            },
            // It has gone since, and is on no list either.
            Err(error) if matches!(error.as_str(), "org.freedesktop.DBus.Error.UnknownObject" | "org.freedesktop.systemd1.NoSuchUnit") => {}
            Err(_) => there.push(path),
        }
    }
    tx.send(Event::There { list, paths: there }).await.map_err(|_| bus::ended())
}

/// Asks the manager to tell this connection what changes. It is asked once: it refuses the second time.
async fn subscribe(conn: &Connection, manager: &str) -> zbus::Result<()> {
    match conn.call_method(Some(manager), ROOT, Some(MANAGER), "Subscribe", &()).await {
        // Its answer to the first came too late.
        Err(zbus::Error::MethodError(error, ..)) if error.as_str() == "org.freedesktop.systemd1.AlreadySubscribed" => Ok(()),
        reply => reply.map(drop),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Word {
    Stop,
    Kill,
    /// The gentle one, to the processes themselves.
    Ask,
}

/// Asks whether the service at `path` is of `Type=exec`, within `CALL_LIMIT`.
fn spawn_ask(conn: &Connection, manager: &str, tx: &Sender<Event>, path: String) {
    let (conn, manager, tx) = (conn.clone(), manager.to_string(), tx.clone());
    tokio::spawn(async move {
        let call = conn.call_method(Some(manager.as_str()), path.as_str(), Some(PROPERTIES), "Get", &(SERVICE, "Type"));
        let reply = tokio::time::timeout(CALL_LIMIT, call).await.ok().and_then(Result::ok);
        let kind = reply.and_then(|reply| reply.body().deserialize::<OwnedValue>().ok());
        let is_exec = kind.and_then(|kind| String::try_from(kind).ok()).map(|kind| kind == "exec");
        let _ = tx.send(Event::Type(path, is_exec)).await;
    });
}

/// A word about the start `start`, of the ending with this number.
#[derive(Clone, Debug, PartialEq)]
struct ToSay {
    start: String,
    ending: u32,
    word: Word,
}

/// What the manager made of a word.
#[derive(Debug, PartialEq)]
enum Answer {
    Taken,
    /// It has no such start any more.
    Over,
    Refused(String),
    /// None in time.
    Late,
    /// The bus says that nobody is there to answer, or it has gone itself.
    Gone,
}

/// Says a word to the manager, on the path it gives for that start: it is that start's alone, and
/// never of a later one under the same name.
fn spawn_word(conn: &Connection, manager: &str, tx: &Sender<Event>, word: ToSay) {
    let (conn, manager, tx) = (conn.clone(), manager.to_string(), tx.clone());
    tokio::spawn(async move {
        let answer = match tokio::time::timeout(CALL_LIMIT, say_word(&conn, &manager, &word)).await {
            Ok(Ok(answer)) => answer,
            Ok(Err(error)) => answer_of(error),
            Err(_) => Answer::Late,
        };
        let _ = tx.send(Event::Told(word, answer)).await;
    });
}

async fn say_word(conn: &Connection, manager: &str, word: &ToSay) -> zbus::Result<Answer> {
    let Some(id) = bytes_of(&word.start) else { return Ok(Answer::Refused("it is no start".into())) };
    let reply = conn.call_method(Some(manager), ROOT, Some(MANAGER), "GetUnitByInvocationID", &(id,)).await?;
    let path: OwnedObjectPath = reply.body().deserialize()?;
    match word.word {
        Word::Stop | Word::Ask => {
            // It may be asked for before the list was read, and is then not known to be an app's.
            let name = property(conn, manager, &path, UNIT, "Id").await?;
            if app_of(&name).is_none() {
                return Ok(Answer::Refused("it is no app's".into()));
            }
            if word.word == Word::Stop {
                conn.call_method(Some(manager), path.as_str(), Some(UNIT), "Stop", &("replace",)).await?;
            } else {
                let kind = if name.ends_with(".scope") { SCOPE_UNIT } else { SERVICE };
                let group = property(conn, manager, &path, kind, "ControlGroup").await?;
                if ask_processes(&Programs::of_the_session(), &group) == 0 {
                    return Ok(Answer::Refused("it has no process to ask".into()));
                }
            }
        }
        Word::Kill => drop(conn.call_method(Some(manager), path.as_str(), Some(UNIT), "Kill", &("all", 9i32)).await?),
    }
    Ok(Answer::Taken)
}

/// A property of a unit that is text; empty where it is none.
async fn property(conn: &Connection, manager: &str, path: &OwnedObjectPath, interface: &str, name: &str) -> zbus::Result<String> {
    let reply = conn.call_method(Some(manager), path.as_str(), Some(PROPERTIES), "Get", &(interface, name)).await?;
    Ok(match &*reply.body().deserialize::<OwnedValue>()? {
        Value::Str(text) => text.to_string(),
        _ => String::new(),
    })
}

/// Sends SIGTERM to the processes of the control group `group` but the sandbox's own; to how many.
fn ask_processes(programs: &Programs, group: &str) -> usize {
    if group.is_empty() || group.split('/').any(|part| part == "..") {
        return 0;
    }
    let list = programs.cgroup.join(group.trim_start_matches('/')).join("cgroup.procs");
    let pids = || std::fs::read_to_string(&list).unwrap_or_default().lines().filter_map(|line| line.parse::<i32>().ok()).collect::<HashSet<_>>();
    pids()
        .into_iter()
        .filter(|&pid| {
            let Some(pid_of) = rustix::process::Pid::from_raw(pid) else { return false };
            let Ok(process) = rustix::process::pidfd_open(pid_of, rustix::process::PidfdFlags::empty()) else { return false };
            let name = std::fs::read_to_string(programs.proc.join(pid.to_string()).join("comm")).unwrap_or_default();
            // Its number may have been another's by now: it is signalled only while it is in the group.
            !SANDBOX_OWN.contains(&name.trim_end()) && pids().contains(&pid) && rustix::process::pidfd_send_signal(&process, rustix::process::Signal::TERM).is_ok()
        })
        .count()
}

fn answer_of(error: zbus::Error) -> Answer {
    let zbus::Error::MethodError(name, words, _) = error else { return Answer::Gone };
    match name.as_str() {
        "org.freedesktop.systemd1.NoUnitForInvocationID" | "org.freedesktop.systemd1.NoSuchUnit" => Answer::Over,
        // The bus's own words: the manager went, before the call or before its answer.
        "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner" | "org.freedesktop.DBus.Error.NoReply" => Answer::Gone,
        _ => Answer::Refused(words.unwrap_or_else(|| name.to_string())),
    }
}

/// What the app has been told.
#[derive(Default)]
struct Said {
    line: String,
    at: Option<Instant>,
    /// When a line that came too soon after the last is told.
    due: Option<Instant>,
}

impl Said {
    fn state(&mut self, state: &str) {
        self.tell(json!({ "source": SOURCE, "state": state }), Instant::now());
    }

    // Clippy would have `line` compared as it is: a JSON value equals a string only when it is a JSON
    // string, so an object would never equal the line told, and every value would count as new.
    #[allow(clippy::cmp_owned)]
    fn value(&mut self, model: &Model, now: Instant) {
        let line = json!({ "source": SOURCE, "state": "value", "value": model.value() });
        self.due = self.at.map(|at| at + LINE_GAP).filter(|due| *due > now && line.to_string() != self.line);
        if self.due.is_none() {
            self.tell(line, now);
        }
    }

    fn tell(&mut self, line: Json, now: Instant) {
        self.due = None;
        let text = line.to_string();
        if text != self.line {
            lines::send(&line);
            (self.line, self.at) = (text, Some(now));
        }
    }
}

/// One start of an app, not over yet.
struct Run {
    path: String,
    app: String,
    start: String,
    state: &'static str,
    /// Somebody asked the manager to stop it.
    is_asked: bool,
    /// When the manager began to start it, in microseconds since 1970; 0 where it did not say.
    since: u64,
    /// The main process of a service; 0 for a scope, or where there is none.
    pid: u32,
    /// Of a service: the Flatpak app whose sandbox its main process was seen in.
    sandbox: Option<String>,
    /// Of a service: what it is for has not been started.
    waits: bool,
    /// Its unit is `activating` and at `start`: not before, and not after its program.
    is_at_start: bool,
    /// Its process was waited for (`is_not_started`).
    has_waited: bool,
}

struct End {
    app: String,
    start: String,
    is_fault: bool,
    status: i32,
    sandbox: Option<String>,
}

/// What is kept of a unit beside its run.
struct Unit {
    /// When the last of what is applied was received.
    at: Sequence,
    /// How its main process ended, as its last signal had it: the result, the code (exited, or by a
    /// signal) and the status (or the signal).
    result: String,
    code: i32,
    status: i32,
    /// The main process, as its last signal or reading had it.
    pid: u32,
    /// Whether it is of `Type=exec`, once that was read.
    is_exec: Option<bool>,
    /// The last start whose end was seen.
    ended: Option<String>,
}

/// The manager's list of its units, wanted or being read.
struct List {
    number: u32,
    /// The units removed meanwhile, which it may still have, and when that was said.
    gone: HashMap<String, Sequence>,
    /// Those kept through a reload of the manager's, until something is heard of each or it is read.
    unsure: HashSet<String>,
}

#[derive(Default)]
struct Model {
    group_of: Option<GroupOf>,
    programs: Option<Programs>,
    units: HashMap<String, Unit>,
    /// In the order they were seen.
    runs: Vec<Run>,
    ends: VecDeque<End>,
    /// None once it was read, and while the manager reloads.
    list: Option<List>,
    /// How many were wanted so far, and whether one was read.
    lists: u32,
    has_listed: bool,
    is_reloading: bool,
    /// The starts that we are ending (`Endings`): how they end is nothing to tell.
    ours: HashSet<String>,
    /// The paths whose `Type` was asked for and not answered, and those of them still to be asked.
    asking: HashSet<String>,
    to_ask: Vec<String>,
}

impl Model {
    /// Takes a signal of the manager's; none where it is not one that is followed.
    ///
    /// That a unit is new is passed over, for it is said before the unit is started, and each step
    /// of the start after it. It must not be answered with a read: reading a unit that has gone by
    /// then has the manager load the name again, and say that it is new.
    fn heard(&mut self, signal: &Message) -> Option<()> {
        let header = signal.header();
        let (member, path) = (header.member()?.as_str(), header.path()?.as_str());
        match (header.interface()?.as_str(), member) {
            (PROPERTIES, "PropertiesChanged") => {
                app_of_path(path)?;
                let (interface, properties, _): (String, Properties, Vec<String>) = signal.body().deserialize().ok()?;
                self.changed(path, signal.recv_position(), &interface, &properties);
            }
            (MANAGER, "UnitRemoved") => {
                let (_, path): (String, OwnedObjectPath) = signal.body().deserialize().ok()?;
                app_of_path(&path)?;
                self.removed(path.as_str(), signal.recv_position());
            }
            (MANAGER, "Reloading") => self.reloading(signal.body().deserialize().ok()?),
            _ => return None,
        }
        Some(())
    }

    /// The manager reads its own files anew, or has done so. In between it says of every unit that it
    /// is removed, and that each it has again is new; of one that did not change nothing follows. So
    /// nothing is taken as removed until it is done, and then its list says what is still there.
    /// One that has just begun says that it is done, too.
    fn reloading(&mut self, is_reloading: bool) {
        self.is_reloading = is_reloading;
        self.list = None;
        if !is_reloading {
            self.lists += 1;
            self.list = Some(List { number: self.lists, gone: HashMap::new(), unsure: self.units.keys().cloned().collect() });
        }
    }

    /// Whether what is not here is over: the list was read, and nothing overtook it.
    fn is_complete(&self) -> bool {
        self.list.is_none() && !self.is_reloading
    }

    /// Whether the list with this number is the one being read.
    fn reads(&self, list: u32) -> bool {
        self.list.as_ref().is_some_and(|wanted| wanted.number == list)
    }

    /// The list was read whole. What it did not have went during the reload; how was not said.
    fn listed(&mut self) {
        let Some(List { unsure, .. }) = self.list.take() else { return };
        self.has_listed = true;
        self.units.retain(|path, _| !unsure.contains(path));
        self.runs.retain(|run| !unsure.contains(&run.path));
    }

    /// Something is known of the unit since the reload.
    fn seen(&mut self, path: &str) {
        if let Some(list) = &mut self.list {
            list.unsure.remove(path);
        }
    }

    /// The unit has gone. A run that is still kept has gone with it, and how it ended was not said.
    fn removed(&mut self, path: &str, at: Sequence) {
        if self.is_reloading {
            return;
        }
        self.units.remove(path);
        self.runs.retain(|run| run.path != path);
        if let Some(list) = &mut self.list {
            list.gone.insert(path.to_string(), at);
        }
    }

    /// The manager says that it has no such start any more.
    fn over(&mut self, start: &str) {
        let Some(at) = self.runs.iter().position(|run| run.start == start) else { return };
        let run = self.runs.remove(at);
        if let Some(unit) = self.units.get_mut(&run.path) {
            unit.ended = Some(run.start);
        }
    }

    /// What is kept of a unit. Past the most, one that does not run gives way.
    fn unit(&mut self, path: &str, at: Sequence) -> Option<&mut Unit> {
        if !self.units.contains_key(path) && self.units.len() >= MAX_UNITS {
            let runs: HashSet<&str> = self.runs.iter().map(|run| run.path.as_str()).collect();
            let idle = self.units.keys().find(|path| !runs.contains(path.as_str()))?.clone();
            self.units.remove(&idle);
        }
        let new = || Unit { at, result: String::new(), code: 0, status: 0, pid: 0, ended: None, is_exec: None };
        Some(self.units.entry(path.to_string()).or_insert_with(new))
    }

    /// A unit's change. The manager says what is of a service first, and then what is of any unit:
    /// the second has the state, and is judged with the first.
    fn changed(&mut self, path: &str, at: Sequence, interface: &str, properties: &Properties) {
        let Some(app) = app_of_path(path) else { return };
        self.seen(path);
        let Some(unit) = self.unit(path, at) else { return };
        if at < unit.at {
            return;
        }
        unit.at = at;
        if interface == SERVICE {
            // Constant, so no signal of the manager's has it: a reading does.
            unit.is_exec = text(properties, "Type").map(|kind| kind == "exec").or(unit.is_exec);
            unit.result = text(properties, "Result").unwrap_or_default();
            unit.code = number(properties, "ExecMainCode").unwrap_or_default();
            unit.status = number(properties, "ExecMainStatus").unwrap_or_default();
            if let Some(pid) = process(properties) {
                unit.pid = pid;
                if let Some(run) = self.runs.iter_mut().find(|run| run.path == path) {
                    run.pid = pid;
                }
            }
        } else if interface == UNIT {
            self.judge(path, app, properties);
        }
    }

    /// A unit of the list, as it was read. It is news of a run and never of how one ended: one that
    /// is over ended before anybody listened, or during a reload, and is still there because it failed.
    fn read(&mut self, path: &str, at: Sequence, properties: &Properties) {
        let Some(app) = app_of_path(path) else { return };
        self.seen(path);
        let is_gone = self.list.as_ref().and_then(|list| list.gone.get(path)).is_some_and(|gone| *gone >= at);
        let is_old = self.units.get(path).is_some_and(|unit| unit.at > at);
        if is_gone || is_old || !properties.contains_key("ActiveState") {
            return;
        }
        let Some(unit) = self.unit(path, at) else { return };
        unit.at = at;
        unit.pid = process(properties).unwrap_or(unit.pid);
        unit.is_exec = text(properties, "Type").map(|kind| kind == "exec").or(unit.is_exec);
        if state(properties).is_some() {
            self.judge(path, app, properties);
        } else {
            unit.ended = start(properties);
            self.runs.retain(|run| run.path != path);
        }
    }

    fn judge(&mut self, path: &str, app: String, properties: &Properties) {
        let Some(start) = start(properties) else { return };
        let has_job = has_job(properties);
        // Another start under the same name: the one before is over, and how was not said.
        self.runs.retain(|run| run.path != path || run.start == start);
        let at = self.runs.iter().position(|run| run.path == path);
        let since = time(properties, "InactiveExitTimestamp").unwrap_or_default();
        let pid = self.units.get(path).map_or(0, |unit| unit.pid);
        if let Some(state) = state(properties) {
            let is_asked = state == "ending" && has_job;
            let is_at_start = state == "starting" && text(properties, "SubState").as_deref() == Some("start");
            let is_unread = self.units.get(path).is_some_and(|unit| unit.is_exec.is_none());
            if is_at_start && is_unread && pid != 0 && path.ends_with("_2eservice") && self.asking.insert(path.to_string()) {
                self.to_ask.push(path.to_string());
            }
            match at {
                Some(at) => {
                    let has_come_up = self.runs[at].state == "starting" && state != "starting";
                    let has_moved = self.runs[at].is_at_start != is_at_start;
                    self.runs[at].is_at_start = is_at_start;
                    self.runs[at].state = state;
                    self.runs[at].is_asked |= is_asked;
                    if since != 0 {
                        self.runs[at].since = since;
                    }
                    if has_come_up || has_moved {
                        self.look_at_processes();
                    }
                }
                None => {
                    self.ends.retain(|end| end.app != app);
                    self.runs.push(Run { path: path.to_string(), app, start, state, is_asked, since, pid, sandbox: None, waits: false, is_at_start, has_waited: false });
                    self.look_at_processes();
                }
            }
            return;
        }
        let Some(unit) = self.units.get_mut(path) else { return };
        let (is_asked, sandbox) = match at {
            Some(at) => {
                let run = self.runs.remove(at);
                (run.is_asked, run.sandbox)
            }
            // One that failed before it was up was never a run. Until then its state is the last
            // start's, with the job of the next.
            None if is_failed(properties) && !has_job && unit.ended.as_ref() != Some(&start) => (false, None),
            None => return,
        };
        unit.ended = Some(start.clone());
        // Before the first list was read, one that was no run may have failed long ago.
        if (at.is_none() && !self.has_listed) || self.ours.contains(&start) {
            return;
        }
        if let Some((is_fault, status)) = how(&unit.result, unit.code, unit.status).filter(|_| !is_asked && path.ends_with("_2eservice")) {
            self.ends.push_back(End { app, start, is_fault, status, sandbox });
            if self.ends.len() > MAX_ENDS {
                self.ends.pop_front();
            }
        }
    }

    /// The manager's answer about a unit's `Type`.
    fn typed(&mut self, path: &str, is_exec: Option<bool>) {
        self.asking.remove(path);
        if let Some(unit) = self.units.get_mut(path) {
            unit.is_exec = is_exec.or(unit.is_exec);
            self.look_at_processes();
        }
    }

    /// Which starts run a Flatpak's sandbox (T2545), and which of the others have not started it yet
    /// (T2649). A start's unit is named after the desktop entry, and what it runs shows its windows
    /// under the sandbox's id, which may be another. `flatpak run` moves itself into a scope of its
    /// own before it starts the sandbox, and stays the unit's main process: so it is there as the
    /// scope's unit appears, which is when a run is new. Before that it may wait, for as long as the
    /// person takes to answer what the app may do, with no signal of the manager's. So it is looked
    /// at when a run is new, when it gets to `start` or past it, and when it comes up.
    ///
    /// A service of `Type=exec` that is at `start` has not run its program, by the manager's own
    /// rule, and its process is not asked: on the image it has a right of the manager's until then
    /// (`CAP_WAKE_ALARM`), and the helper may not read it. Of any other `Type` a unit can stay there
    /// while its program runs.
    fn look_at_processes(&mut self) {
        let Some(group_of) = self.group_of else { return };
        for run in self.runs.iter_mut().filter(|run| run.sandbox.is_none() && run.path.ends_with("_2eservice")) {
            let unit = self.units.get(&run.path);
            let pid = i32::try_from(unit.map_or(0, |unit| unit.pid)).ok().filter(|pid| *pid > 0);
            run.sandbox = pid.and_then(group_of).and_then(|group| sandbox_of(&group));
            let is_exec = unit.and_then(|unit| unit.is_exec);
            let programs = self.programs.as_ref().filter(|_| run.sandbox.is_none());
            run.waits = match pid {
                Some(_) if run.is_at_start && is_exec == Some(true) => run.sandbox.is_none(),
                Some(pid) => {
                    let is_up = run.state != "starting";
                    programs.is_some_and(|programs| is_not_started(programs, pid, is_up, &mut run.has_waited))
                }
                None => false,
            };
        }
    }

    fn has(&self, start: &str) -> bool {
        self.runs.iter().any(|run| run.start == start)
    }

    fn value(&self) -> Json {
        // `unit`, `since` and `pid` are for `apps.copies` (packages/system/src/appCopies.ts).
        let runs = self.runs.iter().map(|run| {
            // The manager calls a unit up whose program waits for the person.
            let state = if run.waits && run.state == "running" { "starting" } else { run.state };
            let mut row = json!({ "id": run.app, "start": run.start, "state": state });
            if run.waits {
                row["waits"] = true.into();
            }
            if let Some(unit) = unit_of_path(&run.path) {
                row["unit"] = unit.into();
            }
            if let Some(sandbox) = &run.sandbox {
                row["sandbox"] = sandbox.as_str().into();
            }
            if run.since != 0 {
                row["since"] = (run.since / 1000).into();
            }
            if run.pid != 0 {
                row["pid"] = run.pid.into();
            }
            row
        });
        let ends = self.ends.iter().map(|end| {
            let mut row = json!({ "id": end.app, "start": end.start, "how": if end.is_fault { "fault" } else { "exited" }, "status": end.status });
            if let Some(sandbox) = &end.sandbox {
                row["sandbox"] = sandbox.as_str().into();
            }
            row
        });
        json!({ "runs": runs.collect::<Vec<_>>(), "ends": ends.collect::<Vec<_>>() })
    }
}

/// How a start ended that nobody asked the manager to stop: whether by a fault, and the status or
/// the signal. None for one that a signal ended which is no fault.
fn how(result: &str, code: i32, status: i32) -> Option<(bool, i32)> {
    const EXITED: i32 = 1;
    match result {
        "core-dump" | "watchdog" | "oom-kill" => Some((true, status)),
        "signal" => FAULTS.contains(&status).then_some((true, status)),
        // The manager's own word for a signal that is a normal end.
        "success" if code != EXITED => None,
        // A program that ran another says how that one ended so: a sandbox's, a shell's.
        "exit-code" if status > 128 && FAULTS.contains(&(status - 128)) => Some((true, status - 128)),
        "exit-code" if status > 128 && ASKED.contains(&(status - 128)) => None,
        // The others (a limit of the manager's own, a program that is not there) end no better.
        _ => Some((false, status)),
    }
}

/// Whether this main process has not started its app: the image's own `flatpak`, told to `run`,
/// outside a sandbox's scope, where it asks the person and waits.
///
/// As a unit comes up its process may for a moment not be readable, or have the new program and not
/// yet its arguments, and nothing follows: so then, of a unit that is up, it is looked at again,
/// `EXEC_LOOKS` times at most, once for a start.
///
/// It goes by the program's file and never by what the process calls itself, which any program can
/// write: one that is left out of the apps that run is one that the person cannot see or quit.
/// Whatever cannot be told is no.
fn is_not_started(programs: &Programs, pid: i32, is_up: bool, has_waited: &mut bool) -> bool {
    // Held open, so that all that is read is of one process: once it is gone nothing is read
    // through this, though its number is another's.
    let Ok(process) = File::open(programs.proc.join(pid.to_string())) else { return false };
    let process = PathBuf::from(format!("/proc/self/fd/{}", process.as_raw_fd()));
    // The file a path leads to, whatever name it has where it is asked.
    let file = |path: &Path| std::fs::metadata(path).map(|file| (file.dev(), file.ino()));
    let mut looks = if is_up && !*has_waited { EXEC_LOOKS } else { 0 };
    loop {
        match file(&process.join("exe")) {
            Ok(program) if file(&programs.usr.join("bin/flatpak")).is_ok_and(|flatpak| flatpak == program) => {
                let command = std::fs::read(process.join("cmdline")).unwrap_or_default();
                if !command.is_empty() {
                    // It may have gone on to run another program in between.
                    let is_run = command.split(|byte| *byte == 0).nth(1) == Some(b"run".as_slice());
                    return is_run && file(&process.join("exe")).is_ok_and(|now| now == program);
                }
            }
            Err(error) if error.kind() == ErrorKind::PermissionDenied => {}
            _ => return false,
        }
        if looks == 0 {
            return false;
        }
        looks -= 1;
        *has_waited = true;
        std::thread::sleep(EXEC_LOOK_GAP);
    }
}

/// The app of the Flatpak scope that a control group is, by its last name.
fn sandbox_of(group: &str) -> Option<String> {
    let unit = group.rsplit('/').next()?;
    app_of(unit).filter(|_| unit.starts_with("app-flatpak-") && unit.ends_with(".scope"))
}

/// Where a start is, unless it is over. One that waits to be started again is.
fn state(properties: &Properties) -> Option<&'static str> {
    match text(properties, "ActiveState")?.as_str() {
        "activating" if text(properties, "SubState").is_some_and(|sub| sub.starts_with("auto-restart")) => None,
        "activating" => Some("starting"),
        "active" | "reloading" | "refreshing" => Some("running"),
        "deactivating" => Some("ending"),
        _ => None,
    }
}

fn is_failed(properties: &Properties) -> bool {
    text(properties, "ActiveState").as_deref() == Some("failed")
}

/// The manager's id of the start, 16 bytes; none before a unit's first.
fn start(properties: &Properties) -> Option<String> {
    let Value::Array(bytes) = &**properties.get("InvocationID")? else { return None };
    let digits = |byte: &Value<'_>| match byte {
        Value::U8(byte) => Some(format!("{byte:02x}")),
        _ => None,
    };
    if bytes.len() == 16 { bytes.iter().map(digits).collect() } else { None }
}

/// The bytes of a start's id. Zeros are none: to the manager they mean the unit of whoever asks,
/// which would be the app's own.
fn bytes_of(start: &str) -> Option<Vec<u8>> {
    let is_one = start.len() == 32 && start.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) && start.bytes().any(|b| b != b'0');
    is_one.then(|| (0..16).filter_map(|i| u8::from_str_radix(&start[2 * i..2 * i + 2], 16).ok()).collect())
}

fn has_job(properties: &Properties) -> bool {
    match properties.get("Job").map(|v| &**v) {
        Some(Value::Structure(job)) => job.fields().first().is_some_and(|number| *number != Value::U32(0)),
        _ => false,
    }
}

fn text(properties: &Properties, key: &str) -> Option<String> {
    match properties.get(key).map(|v| &**v) {
        Some(Value::Str(text)) => Some(text.to_string()),
        _ => None,
    }
}

fn time(properties: &Properties, key: &str) -> Option<u64> {
    match properties.get(key).map(|v| &**v) {
        Some(Value::U64(time)) => Some(*time),
        _ => None,
    }
}

fn process(properties: &Properties) -> Option<u32> {
    match properties.get("MainPID").map(|v| &**v) {
        Some(Value::U32(pid)) => Some(*pid),
        _ => None,
    }
}

fn number(properties: &Properties, key: &str) -> Option<i32> {
    match properties.get(key).map(|v| &**v) {
        Some(Value::I32(number)) => Some(*number),
        _ => None,
    }
}

/// The app of the unit at `path`: in a path every byte but a letter or a digit is `_` and its two
/// digits.
fn app_of_path(path: &str) -> Option<String> {
    app_of(&unit_of_path(path)?)
}

/// The name of the unit at `path`.
fn unit_of_path(path: &str) -> Option<String> {
    unescaped(path.strip_prefix(UNITS)?, "_")
}

/// `text` with each byte that is written as `mark` and two digits put back.
fn unescaped(text: &str, mark: &str) -> Option<String> {
    let mut parts = text.split(mark);
    let mut out = parts.next()?.as_bytes().to_vec();
    for part in parts {
        out.push(u8::from_str_radix(part.get(..2)?, 16).ok()?);
        out.extend(&part.as_bytes()[2..]);
    }
    String::from_utf8(out).ok()
}

/// A start that is being ended.
struct Ending {
    number: u32,
    /// The writes that asked for it.
    writes: Vec<u64>,
    /// The word said last, and how often.
    word: Word,
    tries: u32,
    /// When the next step is due: none until the manager has taken that word.
    due: Option<Instant>,
    /// It was seen among the runs: once it is there no more, it is over.
    was_run: bool,
}

#[derive(Default)]
struct Endings {
    all: HashMap<String, Ending>,
    /// How many there were so far.
    count: u32,
}

impl Endings {
    fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    fn begin(&mut self, start: String, write: u64, word: Word, model: &mut Model) -> ToSay {
        self.count += 1;
        let ending = Ending { number: self.count, writes: vec![write], word, tries: 1, due: None, was_run: model.has(&start) };
        self.all.insert(start.clone(), ending);
        model.ours.insert(start.clone());
        ToSay { start, ending: self.count, word }
    }

    /// Those that are over are done.
    fn settle(&mut self, model: &mut Model) {
        self.all.retain(|start, ending| {
            let is_run = model.has(start);
            ending.was_run |= is_run;
            let is_over = !is_run && (ending.was_run || model.is_complete());
            if is_over {
                ending.tell(&json!({ "result": "done" }));
            }
            !is_over
        });
        model.ours.retain(|start| self.all.contains_key(start));
    }

    /// The starts whose time to end has passed, to be killed now; one that was is given up.
    fn due(&mut self, now: Instant) -> Vec<ToSay> {
        let mut to_kill = Vec::new();
        self.all.retain(|start, ending| {
            if ending.due.is_none_or(|due| due > now) {
                return true;
            }
            // (One that was asked gently is never killed for it.)
            if ending.word != Word::Stop {
                let detail = if ending.word == Word::Ask { "it goes on" } else { "it does not end" };
                ending.tell(&json!({ "result": "refused", "detail": detail }));
                return false;
            }
            (ending.word, ending.tries, ending.due) = (Word::Kill, 1, None);
            to_kill.push(ToSay { start: start.clone(), ending: ending.number, word: Word::Kill });
            true
        });
        to_kill
    }

    fn next(&self) -> Option<Instant> {
        self.all.values().filter_map(|ending| ending.due).min()
    }

    /// The manager's answer to a word: the word to say next, if any. Nothing is killed that it was
    /// not first told to stop: it would start such a unit again. One that it does not answer is said
    /// again, for it may be slow, or read its files anew.
    fn told(&mut self, word: ToSay, answer: Answer, model: &mut Model, now: Instant) -> Option<ToSay> {
        // A late one is of an ending that is no more, or of the word before.
        let ending = self.all.get_mut(&word.start).filter(|ending| ending.number == word.ending && ending.word == word.word)?;
        let result = match answer {
            Answer::Taken => {
                ending.due = Some(now + match word.word {
                    Word::Stop => TO_END,
                    Word::Kill => TO_DIE,
                    Word::Ask => TO_HEED,
                });
                return None;
            }
            Answer::Late if ending.tries < MAX_TRIES => {
                ending.tries += 1;
                return Some(word);
            }
            Answer::Late => json!({ "result": "refused", "detail": "the service manager does not answer" }),
            Answer::Refused(words) => json!({ "result": "refused", "detail": words.chars().take(MAX_DETAIL).collect::<String>() }),
            // (It may have taken the word before it went.)
            Answer::Gone => json!({ "result": "unknown" }),
            Answer::Over => {
                model.over(&word.start);
                json!({ "result": "done" })
            }
        };
        ending.tell(&result);
        self.all.remove(&word.start);
        None
    }

    fn give_up(&mut self) {
        for (_, ending) in self.all.drain() {
            ending.tell(&json!({ "result": "unknown" }));
        }
    }
}

impl Ending {
    fn tell(&self, result: &Json) {
        for id in &self.writes {
            lines::send(&answer(Some(*id), result.clone()));
        }
    }
}

/// Ends the one start that a write names: the word to say for it, if it is a first one.
fn write(line: &[u8], model: &mut Model, endings: &mut Endings) -> Option<ToSay> {
    let (id, result) = match parse(line) {
        Err((id, detail)) => (id, json!({ "result": "invalid", "detail": detail })),
        // It was shown, so it was there: it is over.
        Ok((id, start, _)) if !model.has(&start) && model.is_complete() => (Some(id), json!({ "result": "done" })),
        Ok((id, start, word)) => {
            let is_full = endings.all.len() >= MAX_WRITES;
            match endings.all.get_mut(&start) {
                // The person's own word to end it takes the place of the gentle one.
                Some(ending) if ending.word == Word::Ask && word == Word::Stop && ending.writes.len() < MAX_WRITES => {
                    let writes = std::mem::take(&mut ending.writes);
                    let said = endings.begin(start.clone(), id, word, model);
                    endings.all.get_mut(&start).expect("just begun").writes.extend(writes);
                    return Some(said);
                }
                Some(ending) if ending.writes.len() < MAX_WRITES => {
                    ending.writes.push(id);
                    return None;
                }
                None if !is_full => return Some(endings.begin(start, id, word, model)),
                _ => (Some(id), json!({ "result": "refused", "detail": "too many at once" })),
            }
        }
    };
    lines::send(&answer(id, result));
    None
}

fn parse(line: &[u8]) -> Result<(u64, String, Word), (Option<u64>, &'static str)> {
    let o: Json = serde_json::from_slice(line).map_err(|_| (None, "not a line of JSON"))?;
    let id = o["id"].as_u64().ok_or((None, "a write needs a numeric id"))?;
    if o["write"] != json!(SOURCE) {
        return Err((Some(id), "no such source in this family"));
    }
    let start = o["value"]["end"].as_str().filter(|start| bytes_of(start).is_some());
    let word = if o["value"]["gently"] == json!(true) { Word::Ask } else { Word::Stop };
    Ok((id, start.ok_or((Some(id), "it names the start to end"))?.to_string(), word))
}

fn answer(id: Option<u64>, mut result: Json) -> Json {
    result["source"] = json!(SOURCE);
    result["write"] = id.map_or(Json::Null, |id| json!(id));
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicBool, Ordering};
    use zbus::zvariant::ObjectPath;

    /// The manager as the image's says things (systemd 261, each start and end recorded there): what
    /// is of a service first, and then what is of any unit.
    struct Manager {
        model: Model,
        count: u8,
    }

    impl Default for Manager {
        /// Its list was read, and had nothing.
        fn default() -> Manager {
            Manager { model: Model { has_listed: true, ..Model::default() }, count: 0 }
        }
    }

    const PHOTOS: &str = "app-org.example.Photos@1.service";

    fn path(unit: &str) -> String {
        let escaped = unit.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("_{b:02x}") });
        format!("{UNITS}{}", escaped.collect::<String>())
    }

    fn hex(start: u8) -> String {
        format!("{start:02x}").repeat(16)
    }

    fn owned(value: Value<'_>) -> OwnedValue {
        value.try_into().unwrap()
    }

    fn unit(active: &str, sub: &str, start: u8, job: u32) -> Properties {
        // Before a unit's first start its id is an array of none.
        let id = if start == 0 { vec![] } else { vec![start; 16] };
        Properties::from([
            ("ActiveState".into(), owned(Value::from(active))),
            ("SubState".into(), owned(Value::from(sub))),
            ("InvocationID".into(), owned(Value::from(id))),
            ("Job".into(), owned(Value::from((job, ObjectPath::try_from("/").unwrap())))),
        ])
    }

    fn service(result: &str, code: i32, status: i32) -> Properties {
        Properties::from([
            ("Result".into(), owned(Value::from(result))),
            ("ExecMainCode".into(), owned(Value::from(code))),
            ("ExecMainStatus".into(), owned(Value::from(status))),
        ])
    }

    /// The place in the order of what is received: each is later than the one before.
    fn place() -> Sequence {
        // The library gives one only to what it received; its own order starts at none.
        Sequence::default()
    }

    impl Manager {
        fn says(&mut self, name: &str, (result, code, status): (&str, i32, i32), (active, sub, start, job): (&str, &str, u8, u32)) {
            self.model.changed(&path(name), place(), SERVICE, &service(result, code, status));
            self.model.changed(&path(name), place(), UNIT, &unit(active, sub, start, job));
        }

        /// A start as the image's manager says it, step by step.
        fn starts(&mut self, name: &str) -> u8 {
            let last = self.count;
            self.count += 1;
            self.says(name, ("success", 0, 0), ("inactive", "dead", last, 7));
            self.says(name, ("success", 0, 0), ("inactive", "dead", self.count, 7));
            self.says(name, ("success", 0, 0), ("activating", "start", self.count, 7));
            self.says(name, ("success", 0, 0), ("active", "running", self.count, 7));
            self.says(name, ("success", 0, 0), ("active", "running", self.count, 0));
            self.count
        }

        fn runs(&self) -> Vec<(String, &'static str)> {
            self.model.runs.iter().map(|run| (run.start.clone(), run.state)).collect()
        }

        fn ends(&self) -> Vec<(String, bool, i32)> {
            self.model.ends.iter().map(|end| (end.start.clone(), end.is_fault, end.status)).collect()
        }
    }

    #[test]
    fn a_start_is_shown_from_its_first_step_to_its_end() {
        let mut m = Manager::default();
        m.says(PHOTOS, ("success", 0, 0), ("inactive", "dead", 0, 7));
        m.says(PHOTOS, ("success", 0, 0), ("inactive", "dead", 1, 7));
        assert!(m.runs().is_empty(), "asked for, and not begun");
        m.says(PHOTOS, ("success", 0, 0), ("activating", "start", 1, 7));
        assert_eq!(m.runs(), [(hex(1), "starting")]);
        m.says(PHOTOS, ("success", 0, 0), ("active", "running", 1, 0));
        assert_eq!(m.runs(), [(hex(1), "running")]);
        m.says(PHOTOS, ("success", 1, 0), ("inactive", "dead", 1, 0));
        assert_eq!((m.runs(), m.ends()), (vec![], vec![(hex(1), false, 0)]));
        // Said again for another reason: one end.
        m.says(PHOTOS, ("success", 1, 0), ("inactive", "dead", 1, 0));
        assert_eq!(m.ends().len(), 1);
        m.starts(PHOTOS);
        assert!(m.ends().is_empty(), "until the next start");
    }

    /// A start as the desktop makes it for a Flatpak: the unit is named after the entry, and `flatpak
    /// run`, its main process, is in the sandbox's scope when that unit appears (T2545).
    #[test]
    fn a_start_names_the_sandbox_that_its_main_process_is_in_until_its_end() {
        const CALC: &str = "app-org.example.Office.calc@1.service";
        const SCOPE: &str = "app-flatpak-org.example.Office-7.scope";
        // `flatpak run` has moved itself, or not yet.
        static HAS_MOVED: AtomicBool = AtomicBool::new(false);
        let group_of: GroupOf = |pid| (pid == 42 && HAS_MOVED.load(Ordering::Relaxed)).then(|| format!("/user.slice/app.slice/{SCOPE}"));
        let mut m = Manager { model: Model { has_listed: true, group_of: Some(group_of), ..Model::default() }, count: 0 };
        let pid = Properties::from([("MainPID".into(), owned(Value::from(42u32)))]);
        m.model.changed(&path(CALC), place(), SERVICE, &pid);
        let start = m.starts(CALC);
        assert_eq!(m.model.value()["runs"][0].get("sandbox"), None, "not before the scope is there");
        HAS_MOVED.store(true, Ordering::Relaxed);
        m.says(SCOPE, ("success", 0, 0), ("active", "running", 100, 0));
        let value = m.model.value();
        assert_eq!(value["runs"][0]["sandbox"], "org.example.Office");
        assert_eq!(value["runs"][1].get("sandbox"), None, "a scope has none: its id is the sandbox's");
        m.says(CALC, ("success", 1, 0), ("inactive", "dead", start, 0));
        assert_eq!(m.model.value()["ends"][0]["sandbox"], "org.example.Office");
    }

    /// What a start's main process is, at each step of a Flatpak's (T2649).
    const FLATPAK_RUN: &[u8] = b"/usr/bin/flatpak\0run\0--branch=stable\0org.example.Office\0";
    const FLATPAK: &str = "usr/bin/flatpak";

    /// An image's programs and the processes, laid out as they are.
    struct Computer(PathBuf);

    impl Computer {
        fn new(name: &str) -> Computer {
            let root = std::env::temp_dir().join(format!("kit-units-{name}-{}", std::process::id()));
            for program in [FLATPAK, "home/flatpak"] {
                std::fs::create_dir_all(root.join(program).parent().unwrap()).unwrap();
                std::fs::write(root.join(program), "").unwrap();
            }
            Computer(root)
        }

        fn programs(&self) -> Programs {
            Programs { proc: self.0.join("proc"), usr: self.0.join("usr"), cgroup: self.0.join("cgroup") }
        }

        /// The process `pid` runs the file `program`, and calls itself `command`.
        fn runs(&self, pid: u32, program: &str, command: &[u8]) {
            let process = self.0.join("proc").join(pid.to_string());
            std::fs::create_dir_all(&process).unwrap();
            let _ = std::fs::remove_file(process.join("exe"));
            std::os::unix::fs::symlink(self.0.join(program), process.join("exe")).unwrap();
            std::fs::write(process.join("cmdline"), command).unwrap();
        }

        /// The process `pid` may not be read, as one with more rights than ours. Once it may be, it
        /// runs `flatpak`.
        fn hidden(&self, pid: u32) {
            let shut = self.0.join("shut");
            std::fs::create_dir_all(&shut).unwrap();
            std::fs::set_permissions(&shut, Permissions::from_mode(0o700)).unwrap();
            let _ = std::fs::hard_link(self.0.join(FLATPAK), shut.join("program"));
            self.runs(pid, "shut/program", b"");
            std::fs::set_permissions(shut, Permissions::from_mode(0o000)).unwrap();
        }
    }

    impl Drop for Computer {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(self.0.join("shut"), Permissions::from_mode(0o700));
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn main_process(pid: u32) -> Properties {
        Properties::from([("MainPID".into(), owned(Value::from(pid)))])
    }

    fn told(m: &Manager, at: usize) -> (&'static str, bool) {
        let row = &m.model.value()["runs"][at];
        let state = ["starting", "running", "ending"].into_iter().find(|state| row["state"] == *state).unwrap();
        (state, row["waits"] == true)
    }

    #[test]
    fn a_flatpak_start_is_starting_until_its_sandbox_has_its_scope() {
        const SCOPE: &str = "app-flatpak-org.example.Photos-7.scope";
        static HAS_MOVED: AtomicBool = AtomicBool::new(false);
        let group_of: GroupOf = |_| HAS_MOVED.load(Ordering::Relaxed).then(|| format!("/user.slice/app.slice/{SCOPE}"));
        let computer = Computer::new("scope");
        computer.runs(42, FLATPAK, FLATPAK_RUN);
        let mut m = Manager { model: Model { has_listed: true, group_of: Some(group_of), programs: Some(computer.programs()), ..Model::default() }, count: 0 };
        m.model.changed(&path(PHOTOS), place(), SERVICE, &main_process(42));
        let start = m.starts(PHOTOS);
        assert_eq!(told(&m, 0), ("starting", true), "up, and it waits for the answer");
        // A copy of an app that is no Flatpak, meanwhile.
        const NOTES: &str = "app-org.example.Notes@2.service";
        m.model.changed(&path(NOTES), place(), SERVICE, &main_process(43));
        m.says(NOTES, ("success", 0, 0), ("active", "running", 50, 0));
        assert_eq!((told(&m, 0), told(&m, 1)), (("starting", true), ("running", false)), "still, however much else starts");
        HAS_MOVED.store(true, Ordering::Relaxed);
        m.says(SCOPE, ("success", 0, 0), ("active", "running", 100, 0));
        assert_eq!(told(&m, 0), ("running", false));
        m.says(PHOTOS, ("success", 1, 0), ("inactive", "dead", start, 0));
        assert_eq!(m.runs().len(), 2);
    }

    /// The person said no, or closed the question: `flatpak run` ends with 193 and was never up.
    #[test]
    fn a_waiting_start_that_ends_was_never_running() {
        let computer = Computer::new("ends");
        computer.runs(42, FLATPAK, FLATPAK_RUN);
        let mut m = Manager { model: Model { has_listed: true, group_of: Some(|_| None), programs: Some(computer.programs()), ..Model::default() }, count: 0 };
        m.model.changed(&path(PHOTOS), place(), SERVICE, &main_process(42));
        let start = m.starts(PHOTOS);
        m.says(PHOTOS, ("success", 0, 0), ("deactivating", "stop-sigterm", start, 8));
        assert_eq!(told(&m, 0), ("ending", true), "stopped while it waits, it is still not one that runs");
        m.says(PHOTOS, ("exit-code", 1, 193), ("failed", "failed", start, 0));
        assert!(m.runs().is_empty());
        let start = m.starts(PHOTOS);
        assert_eq!(told(&m, 0), ("starting", true));
        m.says(PHOTOS, ("exit-code", 1, 193), ("failed", "failed", start, 0));
        assert_eq!((m.runs(), m.ends()), (vec![], vec![(hex(start), false, 193)]), "a no is a status, and no fault");
    }

    #[test]
    fn what_a_start_waits_in_is_the_images_flatpak_told_to_run() {
        let computer = Computer::new("what");
        let waits = |program: &str, command: &[u8]| {
            computer.runs(7, program, command);
            is_not_started(&computer.programs(), 7, false, &mut false)
        };
        assert!(waits(FLATPAK, FLATPAK_RUN));
        assert!(waits(FLATPAK, b"flatpak\0run\0org.example.Office\0"));
        for other in [&b"flatpak\0update\0"[..], b"flatpak\0", b""] {
            assert!(!waits(FLATPAK, other), "{other:?}");
        }
        assert!(!waits("home/flatpak", FLATPAK_RUN), "what a program calls itself says nothing");
        // What cannot be read: no such process, a program that is gone, an image with none.
        assert!(!is_not_started(&computer.programs(), 8, true, &mut false));
        assert!(!waits("home/nothing", FLATPAK_RUN));
        let none = Programs { usr: computer.0.join("elsewhere"), ..computer.programs() };
        computer.runs(7, "home/nothing", FLATPAK_RUN);
        assert!(!is_not_started(&none, 7, false, &mut false), "two files that are not there are not one");
    }

    /// As a unit comes up, its arguments or the right to read it may come a moment later.
    #[test]
    fn a_process_that_cannot_be_told_yet_is_waited_for_once() {
        let computer = Computer::new("later");
        computer.runs(7, FLATPAK, b"");
        let cmdline = computer.0.join("proc/7/cmdline");
        let comes = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(5));
            std::fs::write(cmdline, FLATPAK_RUN).unwrap();
        });
        assert!(is_not_started(&computer.programs(), 7, true, &mut false), "the arguments come");
        comes.join().unwrap();

        computer.hidden(7);
        let shut = computer.0.join("shut");
        let opens = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(5));
            std::fs::set_permissions(shut, Permissions::from_mode(0o700)).unwrap();
        });
        std::fs::write(computer.0.join("proc/7/cmdline"), FLATPAK_RUN).unwrap();
        assert!(is_not_started(&computer.programs(), 7, true, &mut false), "it can be read");
        opens.join().unwrap();

        // Never: one wait, and the next look has none.
        computer.hidden(7);
        let mut has_waited = false;
        let look = |has_waited: &mut bool| {
            let began = std::time::Instant::now();
            assert!(!is_not_started(&computer.programs(), 7, true, has_waited));
            began.elapsed()
        };
        assert!(look(&mut has_waited) >= EXEC_LOOKS * EXEC_LOOK_GAP && has_waited);
        assert!(look(&mut has_waited) < EXEC_LOOKS * EXEC_LOOK_GAP);
    }

    /// Such a one would be left out of Task Manager for as long as it ran.
    #[test]
    fn a_program_that_calls_itself_flatpak_run_is_running_at_once() {
        let computer = Computer::new("calls");
        computer.runs(42, "home/flatpak", FLATPAK_RUN);
        let mut m = Manager { model: Model { has_listed: true, group_of: Some(|_| None), programs: Some(computer.programs()), ..Model::default() }, count: 0 };
        m.model.changed(&path(PHOTOS), place(), SERVICE, &main_process(42));
        m.starts(PHOTOS);
        assert_eq!(told(&m, 0), ("running", false));
    }

    /// The first that is told of a start, as recorded on the image (T2649): the unit is activating,
    /// and its main process cannot be read.
    fn first_told_of_an_exec_start(has_copy: bool) {
        const COPY: &str = "app-org.example.Photos@2.service";
        let group_of: GroupOf = |pid| (pid == 41).then(|| "/user.slice/app.slice/app-flatpak-org.example.Photos-7.scope".into());
        let computer = Computer::new(if has_copy { "beside" } else { "first" });
        computer.runs(41, FLATPAK, FLATPAK_RUN);
        computer.hidden(42);
        let mut m = Manager { model: Model { has_listed: true, group_of: Some(group_of), programs: Some(computer.programs()), ..Model::default() }, count: 0 };
        if has_copy {
            m.model.changed(&path(COPY), place(), SERVICE, &main_process(41));
            m.starts(COPY);
            m.model.asking.clear();
            m.model.to_ask.clear();
        }
        let at = usize::from(has_copy);
        m.model.changed(&path(PHOTOS), place(), SERVICE, &main_process(42));
        m.says(PHOTOS, ("success", 0, 0), ("activating", "start", 9, 7));
        assert_eq!(m.model.to_ask, [path(PHOTOS)], "its Type is not in a signal");
        m.model.typed(&path(PHOTOS), Some(true));
        assert!(m.model.asking.is_empty());
        assert_eq!(told(&m, at), ("starting", true));
        computer.runs(42, FLATPAK, FLATPAK_RUN);
        m.says(PHOTOS, ("success", 0, 0), ("active", "running", 9, 0));
        assert_eq!(told(&m, at), ("starting", true));
        if has_copy {
            assert_eq!(told(&m, 0), ("running", false));
        }
    }

    #[test]
    fn the_first_that_is_told_of_an_exec_start_is_that_it_waits() {
        first_told_of_an_exec_start(false);
    }

    #[test]
    fn the_first_that_is_told_is_so_beside_a_copy_that_runs() {
        first_told_of_an_exec_start(true);
    }

    /// Past `start` the program runs, and of another `Type` it may run at `start` too: such a one is
    /// not left out of the apps that run.
    #[test]
    fn a_unit_whose_program_may_run_is_not_left_out() {
        let computer = Computer::new("may");
        computer.hidden(42);
        for (kind, sub, waits) in [("exec", "start", true), ("exec", "start-post", false), ("notify", "start", false), ("oneshot", "start", false)] {
            let mut m = Manager { model: Model { has_listed: true, group_of: Some(|_| None), programs: Some(computer.programs()), ..Model::default() }, count: 0 };
            let properties = Properties::from([("MainPID".into(), owned(Value::from(42u32))), ("Type".into(), owned(Value::from(kind)))]);
            m.model.changed(&path(PHOTOS), place(), SERVICE, &properties);
            m.says(PHOTOS, ("success", 0, 0), ("activating", sub, 1, 7));
            assert_eq!(told(&m, 0), ("starting", waits), "{kind} {sub}");
            // And an ordinary app runs, though its process is never readable.
            m.says(PHOTOS, ("success", 0, 0), ("active", "running", 1, 0));
            assert_eq!(told(&m, 0), ("running", false), "{kind} {sub}");
        }
    }

    #[test]
    fn a_fault_a_status_and_a_normal_end_are_told_apart() {
        let end = |result: &str, code, status| {
            let mut m = Manager::default();
            m.starts(PHOTOS);
            m.says(PHOTOS, (result, code, status), ("failed", "failed", 1, 0));
            assert!(m.runs().is_empty());
            m.ends().first().map(|(_, is_fault, status)| (*is_fault, *status))
        };
        assert_eq!(end("core-dump", 3, 11), Some((true, 11)));
        assert_eq!(end("signal", 2, 6), Some((true, 6)), "a fault where no picture of it is kept");
        assert_eq!(end("oom-kill", 2, 9), Some((true, 9)));
        assert_eq!(end("watchdog", 3, 6), Some((true, 6)));
        assert_eq!(end("exit-code", 1, 3), Some((false, 3)));
        assert_eq!(end("exit-code", 1, 139), Some((true, 11)), "a sandbox tells its program's fault so");
        // Somebody's word, straight or through a sandbox.
        assert_eq!(end("signal", 2, 9), None);
        assert_eq!(end("exit-code", 1, 137), None);
        assert_eq!(end("exit-code", 1, 143), None);
        assert_eq!(end("success", 2, 15), None);
        // A limit of the manager's own.
        assert_eq!(end("timeout", 0, 0), Some((false, 0)));
    }

    #[test]
    fn a_stop_that_was_asked_for_is_no_end_to_tell() {
        let mut m = Manager::default();
        m.starts(PHOTOS);
        m.says(PHOTOS, ("success", 0, 0), ("deactivating", "stop-sigterm", 1, 9));
        assert_eq!(m.runs(), [(hex(1), "ending")]);
        // Whatever it then ends with.
        m.says(PHOTOS, ("core-dump", 3, 11), ("failed", "failed", 1, 0));
        assert_eq!((m.runs(), m.ends()), (vec![], vec![]));
        // One that goes by itself, and leaves programs that take a moment.
        m.starts(PHOTOS);
        m.says(PHOTOS, ("exit-code", 1, 4), ("deactivating", "stop-sigterm", 2, 0));
        m.says(PHOTOS, ("exit-code", 1, 4), ("failed", "failed", 2, 0));
        assert_eq!(m.ends(), [(hex(2), false, 4)]);
    }

    #[test]
    fn one_that_is_started_again_by_its_unit_is_two_starts() {
        let mut m = Manager::default();
        m.starts(PHOTOS);
        m.says(PHOTOS, ("core-dump", 3, 11), ("failed", "failed-before-auto-restart", 1, 0));
        assert_eq!((m.runs(), m.ends()), (vec![], vec![(hex(1), true, 11)]));
        m.says(PHOTOS, ("core-dump", 3, 11), ("activating", "auto-restart", 1, 0));
        m.says(PHOTOS, ("core-dump", 3, 11), ("activating", "auto-restart-queued", 1, 7));
        assert_eq!((m.runs(), m.ends().len()), (vec![], 1), "it waits, and does not run");
        m.says(PHOTOS, ("success", 0, 0), ("activating", "auto-restart-queued", 2, 7));
        m.says(PHOTOS, ("success", 0, 0), ("activating", "start", 2, 7));
        assert_eq!((m.runs(), m.ends()), (vec![(hex(2), "starting")], vec![]));
    }

    #[test]
    fn one_that_failed_before_it_was_up_has_ended_and_one_that_failed_long_ago_has_not() {
        let mut m = Manager::default();
        m.says(PHOTOS, ("exit-code", 1, 203), ("failed", "failed", 1, 0));
        assert_eq!(m.ends(), [(hex(1), false, 203)]);
        // The next start's first words still have the failed state, with the new start's id.
        m.says(PHOTOS, ("success", 0, 0), ("failed", "failed", 1, 7));
        m.says(PHOTOS, ("success", 0, 0), ("failed", "failed", 2, 7));
        assert_eq!(m.ends(), [(hex(1), false, 203)]);
        m.says(PHOTOS, ("success", 0, 0), ("active", "running", 2, 0));
        m.says(PHOTOS, ("core-dump", 3, 11), ("failed", "failed", 2, 0));
        assert_eq!(m.ends(), [(hex(2), true, 11)]);

        let mut late = Manager::default();
        late.model.read(&path(PHOTOS), place(), &unit("failed", "failed", 5, 0));
        late.says(PHOTOS, ("core-dump", 3, 11), ("failed", "failed", 5, 0));
        assert_eq!((late.runs(), late.ends()), (vec![], vec![]), "it was there before the helper");

        // Something of it changes before it is read.
        let mut early = Manager { model: Model::default(), count: 0 };
        early.model.reloading(false);
        early.says(PHOTOS, ("core-dump", 3, 11), ("failed", "failed", 5, 0));
        early.model.listed();
        early.says(PHOTOS, ("core-dump", 3, 11), ("failed", "failed", 5, 0));
        assert_eq!((early.runs(), early.ends()), (vec![], vec![]));
    }

    #[test]
    fn the_list_is_news_of_runs_and_not_of_a_unit_that_went_meanwhile() {
        let mut m = Manager::default();
        m.model.reloading(false);
        m.model.removed(&path("app-org.example.Gone@1.service"), place());
        m.model.read(&path("app-org.example.Gone@1.service"), place(), &unit("active", "running", 8, 0));
        m.model.read(&path(PHOTOS), place(), &unit("active", "running", 9, 0));
        assert_eq!(m.runs(), [(hex(9), "running")]);
        // One that says nothing of its state stays as it was.
        m.model.read(&path(PHOTOS), place(), &Properties::new());
        assert_eq!(m.runs(), [(hex(9), "running")]);
        m.model.removed(&path(PHOTOS), place());
        assert_eq!((m.runs(), m.ends()), (vec![], vec![]));
    }

    #[test]
    fn a_reload_takes_nothing_that_runs_and_tells_no_end() {
        const NOTES: &str = "app-org.example.Notes@1.service";
        const FILES: &str = "app-org.example.Files@1.service";
        const MUSIC: &str = "app-org.example.Music@1.service";
        let mut m = Manager::default();
        for (start, name) in [(1, PHOTOS), (2, NOTES), (3, FILES)] {
            m.says(name, ("success", 0, 0), ("active", "running", start, 0));
        }
        let all = [(hex(1), "running"), (hex(2), "running"), (hex(3), "running")];
        m.model.reloading(true);
        // A change that waited to be told is told first, and is one.
        m.says(PHOTOS, ("success", 0, 0), ("deactivating", "stop-sigterm", 1, 9));
        for name in [PHOTOS, NOTES, FILES] {
            m.model.removed(&path(name), place());
        }
        m.model.reloading(false);
        assert_eq!(m.runs(), [(hex(1), "ending"), all[1].clone(), all[2].clone()], "until the list says otherwise");
        let list = m.model.lists;
        // It has Photos, and Notes as over; Files is not in it, nor Music, which starts meanwhile.
        m.model.read(&path(PHOTOS), place(), &unit("deactivating", "stop-sigterm", 1, 9));
        m.model.read(&path(NOTES), place(), &unit("failed", "failed", 2, 0));
        m.says(MUSIC, ("success", 0, 0), ("activating", "start", 4, 7));
        assert!(m.model.reads(list));
        m.model.listed();
        assert_eq!((m.runs(), m.ends()), (vec![(hex(1), "ending"), (hex(4), "starting")], vec![]));
        assert_eq!(m.model.units.len(), 3, "nothing is kept of what went");
        // A failure that was there is not news when it is said again.
        m.says(NOTES, ("core-dump", 3, 11), ("failed", "failed", 2, 0));
        assert!(m.ends().is_empty());
        // Once it is done, what is removed has gone.
        m.model.removed(&path(MUSIC), place());
        assert_eq!(m.runs(), [(hex(1), "ending")]);
    }

    #[test]
    fn a_reload_overtakes_the_list_that_is_being_read() {
        let mut m = Manager::default();
        m.model.reloading(false);
        let first = m.model.lists;
        m.model.reloading(true);
        assert!(!m.model.reads(first));
        m.model.reloading(false);
        assert!(!m.model.reads(first) && m.model.reads(m.model.lists));
    }

    #[test]
    fn a_scope_runs_and_says_nothing_of_how_it_ended() {
        let mut m = Manager::default();
        let scope = "app-flatpak-org.example.Photos-77.scope";
        m.model.changed(&path(scope), place(), UNIT, &unit("active", "running", 1, 0));
        assert_eq!(m.model.runs[0].app, "org.example.Photos");
        m.model.changed(&path(scope), place(), UNIT, &unit("inactive", "dead", 1, 0));
        assert_eq!((m.runs(), m.ends()), (vec![], vec![]));
    }

    #[test]
    fn what_is_kept_has_a_most() {
        let mut m = Manager::default();
        for i in 0..MAX_UNITS + 5 {
            m.says(&format!("app-org.example.N{i}@1.service"), ("success", 0, 0), ("active", "running", 1, 0));
        }
        assert_eq!((m.model.units.len(), m.model.runs.len()), (MAX_UNITS, MAX_UNITS));
        for i in 0..MAX_UNITS {
            m.says(&format!("app-org.example.N{i}@1.service"), ("core-dump", 3, 11), ("failed", "failed", 1, 0));
        }
        assert_eq!((m.model.ends.len(), m.model.runs.len()), (MAX_ENDS, 0));
        assert_eq!(m.model.ends.back().unwrap().app, format!("org.example.N{}", MAX_UNITS - 1));
        // One that has ended gives way to one that runs.
        m.starts(PHOTOS);
        assert_eq!((m.model.units.len(), m.model.runs.len()), (MAX_UNITS, 1));
    }

    #[test]
    fn the_app_of_a_unit() {
        for (unit, app) in [
            ("app-org.example.Photos.service", "org.example.Photos"),
            (PHOTOS, "org.example.Photos"),
            ("app-vlc@1.service", "vlc"),
            (r"app-org.example.An\x2dApp@1.service", "org.example.An-App"),
            ("app-shell-org.example.Photos-12.scope", "org.example.Photos"),
            ("app-flatpak-org.example.Photos-12.scope", "org.example.Photos"),
            (r"app-caf\xc3\xa9@1.service", "caf\u{e9}"),
        ] {
            assert_eq!(app_of_path(&path(unit)).as_deref(), Some(app), "{unit}");
        }
        for unit in ["dbus.service", "app-.service", "app-org.example.Photos.scope", "app-org.example.Photos.slice", r"app-a\x0a@1.service", r"app-a\xff@1.service", r"app-a\x2"] {
            assert_eq!(app_of_path(&path(unit)), None, "{unit}");
        }
        assert_eq!(app_of_path(&format!("{UNITS}_3{}", hex(4))), None);
    }

    #[test]
    fn a_write_names_one_start() {
        let line = |value: Json| json!({ "write": SOURCE, "id": 7, "value": value }).to_string().into_bytes();
        assert_eq!(parse(&line(json!({ "end": hex(3) }))), Ok((7, hex(3), Word::Stop)));
        assert_eq!(parse(&line(json!({ "end": hex(3), "gently": true }))), Ok((7, hex(3), Word::Ask)));
        for bad in [json!({}), json!({ "end": "org.example.Photos" }), json!({ "end": hex(3).to_uppercase().replace('0', "A") }), json!({ "end": "" }), json!(null)] {
            assert!(matches!(parse(&line(bad)), Err((Some(7), _))));
        }
        assert!(matches!(parse(b"{}"), Err((None, _))));
        assert_eq!(bytes_of(&hex(0xab)), Some(vec![0xab; 16]));
        assert_eq!(bytes_of(&hex(0)), None, "to the manager, the unit of whoever asks");
    }

    fn asks(id: u64, start: u8) -> Vec<u8> {
        json!({ "write": SOURCE, "id": id, "value": { "end": hex(start) } }).to_string().into_bytes()
    }

    fn word(start: u8, ending: u32, word: Word) -> ToSay {
        ToSay { start: hex(start), ending, word }
    }

    #[test]
    fn what_does_not_end_is_killed_and_then_given_up() {
        let mut m = Manager::default();
        m.starts(PHOTOS);
        let mut endings = Endings::default();
        let stop = write(&asks(7, 1), &mut m.model, &mut endings).unwrap();
        assert_eq!(stop, word(1, 1, Word::Stop));
        assert_eq!(write(&asks(8, 1), &mut m.model, &mut endings), None, "asked once, however often it is pressed");
        let now = Instant::now();
        assert_eq!((endings.next(), endings.due(now + 5 * TO_END)), (None, vec![]), "nothing is killed that was not told to stop");
        assert_eq!(endings.told(stop, Answer::Taken, &mut m.model, now), None);
        assert!(endings.due(now).is_empty());
        let kill = endings.due(now + TO_END);
        assert_eq!(kill, [word(1, 1, Word::Kill)]);
        endings.settle(&mut m.model);
        assert!(!endings.is_empty(), "killed, and not over yet");
        assert_eq!(endings.told(kill[0].clone(), Answer::Taken, &mut m.model, now + TO_END), None);
        assert!(endings.due(now + TO_END + TO_DIE).is_empty());
        assert!(endings.is_empty());

        // Over in time, and no end to tell: it was our word, whatever else was seen of it.
        write(&asks(9, 1), &mut m.model, &mut endings);
        m.says(PHOTOS, ("exit-code", 1, 1), ("failed", "failed", 1, 0));
        endings.settle(&mut m.model);
        assert!(endings.is_empty() && m.model.ours.is_empty());
        assert_eq!((m.runs(), m.ends()), (vec![], vec![]));
    }

    fn asks_gently(id: u64, start: u8) -> Vec<u8> {
        json!({ "write": SOURCE, "id": id, "value": { "end": hex(start), "gently": true } }).to_string().into_bytes()
    }

    #[test]
    fn one_asked_gently_is_never_killed() {
        let mut m = Manager::default();
        m.starts(PHOTOS);
        let mut endings = Endings::default();
        let ask = write(&asks_gently(7, 1), &mut m.model, &mut endings).unwrap();
        assert_eq!(ask, word(1, 1, Word::Ask));
        let now = Instant::now();
        assert_eq!(endings.told(ask, Answer::Taken, &mut m.model, now), None);
        assert!(endings.due(now + TO_HEED - Duration::from_millis(1)).is_empty() && !endings.is_empty());
        assert!(endings.due(now + TO_HEED).is_empty(), "nothing is said of it any more");
        assert!(endings.is_empty());
    }

    #[test]
    fn the_persons_own_word_takes_the_place_of_the_gentle_one() {
        let mut m = Manager::default();
        m.starts(PHOTOS);
        let mut endings = Endings::default();
        write(&asks_gently(7, 1), &mut m.model, &mut endings);
        assert_eq!(write(&asks(8, 1), &mut m.model, &mut endings), Some(word(1, 2, Word::Stop)));
        assert_eq!(endings.all[&hex(1)].writes, [8, 7]);
        // A gentle one after it takes nothing back.
        assert_eq!(write(&asks_gently(9, 1), &mut m.model, &mut endings), None);
        assert_eq!(endings.all[&hex(1)].word, Word::Stop);
    }

    #[test]
    fn the_gentle_signal_is_for_the_app_and_not_its_sandbox() {
        use std::os::unix::process::ExitStatusExt;
        let computer = Computer::new("gently");
        let programs = computer.programs();
        let mut processes: Vec<_> = ["app", "bwrap", "xdg-dbus-proxy", "another"]
            .map(|name| (name, std::process::Command::new("sleep").arg("60").spawn().unwrap()))
            .into();
        for (name, process) in &processes {
            let folder = programs.proc.join(process.id().to_string());
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("comm"), format!("{name}\n")).unwrap();
        }
        // (The last is in another group.)
        std::fs::create_dir_all(programs.cgroup.join("chat")).unwrap();
        let group: String = processes[..3].iter().map(|(_, process)| format!("{}\n", process.id())).collect();
        std::fs::write(programs.cgroup.join("chat/cgroup.procs"), group).unwrap();
        assert_eq!((ask_processes(&programs, ""), ask_processes(&programs, "/../cgroup/chat")), (0, 0));
        assert_eq!(ask_processes(&programs, "/chat"), 1);
        assert_eq!(processes[0].1.wait().unwrap().signal(), Some(15));
        for (name, process) in &mut processes[1..] {
            assert!(process.try_wait().unwrap().is_none(), "{name}");
            process.kill().unwrap();
            process.wait().unwrap();
        }
    }

    #[test]
    fn a_word_that_is_not_answered_is_said_three_times() {
        let mut m = Manager::default();
        m.starts(PHOTOS);
        let mut endings = Endings::default();
        let now = Instant::now();
        let stop = write(&asks(7, 1), &mut m.model, &mut endings).unwrap();
        for _ in 0..2 {
            assert_eq!(endings.told(stop.clone(), Answer::Late, &mut m.model, now), Some(stop.clone()));
        }
        assert_eq!(endings.told(stop.clone(), Answer::Late, &mut m.model, now), None);
        assert!(endings.is_empty());
        // The next one is another, and what is still said of the first is nothing to it.
        assert_eq!(write(&asks(8, 1), &mut m.model, &mut endings), Some(word(1, 2, Word::Stop)));
        assert_eq!(endings.told(stop.clone(), Answer::Refused("late".into()), &mut m.model, now), None);
        assert_eq!(endings.told(stop, Answer::Taken, &mut m.model, now), None);
        assert_eq!((endings.all.len(), endings.next()), (1, None));
        // Nor is a word of its own that is not the last.
        endings.told(word(1, 2, Word::Stop), Answer::Taken, &mut m.model, now);
        endings.due(now + TO_END);
        endings.told(word(1, 2, Word::Stop), Answer::Refused("late".into()), &mut m.model, now);
        assert_eq!(endings.all.len(), 1);
    }

    #[test]
    fn the_manager_says_that_a_start_is_over() {
        let mut m = Manager::default();
        m.starts(PHOTOS);
        let mut endings = Endings::default();
        let stop = write(&asks(7, 1), &mut m.model, &mut endings).unwrap();
        assert_eq!(endings.told(stop, Answer::Over, &mut m.model, Instant::now()), None);
        assert!(endings.is_empty() && m.runs().is_empty());
        endings.settle(&mut m.model);
        m.says(PHOTOS, ("exit-code", 1, 1), ("failed", "failed", 1, 0));
        assert!(m.ends().is_empty());
    }

    #[test]
    fn a_start_is_ended_before_the_list_was_read() {
        let mut m = Manager { model: Model::default(), count: 0 };
        m.model.reloading(false);
        let mut endings = Endings::default();
        assert!(write(&asks(7, 1), &mut m.model, &mut endings).is_some() && write(&asks(8, 2), &mut m.model, &mut endings).is_some());
        endings.settle(&mut m.model);
        assert_eq!(endings.all.len(), 2, "nothing says that they are over");
        // One is seen, and goes; the other is not on the list.
        m.says(PHOTOS, ("success", 0, 0), ("active", "running", 1, 0));
        endings.settle(&mut m.model);
        m.says(PHOTOS, ("success", 1, 0), ("inactive", "dead", 1, 0));
        endings.settle(&mut m.model);
        assert!(endings.all.contains_key(&hex(2)) && endings.all.len() == 1);
        m.model.listed();
        endings.settle(&mut m.model);
        assert!(endings.is_empty());
    }

    #[test]
    fn what_waits_has_a_most() {
        let mut m = Manager::default();
        let mut endings = Endings::default();
        m.starts(PHOTOS);
        for id in 0..MAX_WRITES as u64 + 5 {
            write(&asks(id, 1), &mut m.model, &mut endings);
        }
        assert_eq!(endings.all[&hex(1)].writes.len(), MAX_WRITES);
        for start in 2..MAX_WRITES as u8 + 5 {
            m.says(&format!("app-org.example.N{start}@1.service"), ("success", 0, 0), ("active", "running", start, 0));
            write(&asks(1, start), &mut m.model, &mut endings);
        }
        assert_eq!(endings.all.len(), MAX_WRITES);
    }

    #[test]
    fn the_managers_words_and_the_buss() {
        let error = |name: &str| {
            let message = Message::signal("/", "a.b", "C").unwrap().build(&()).unwrap();
            let name = zbus::names::ErrorName::try_from(name).unwrap();
            answer_of(zbus::Error::MethodError(name.into(), Some("words".into()), message))
        };
        assert_eq!(error("org.freedesktop.systemd1.NoUnitForInvocationID"), Answer::Over);
        assert_eq!(error("org.freedesktop.DBus.Error.AccessDenied"), Answer::Refused("words".into()));
        assert_eq!(error("org.freedesktop.DBus.Error.NoReply"), Answer::Gone);
        assert_eq!(answer_of(zbus::Error::InvalidReply), Answer::Gone);
    }

    /// Two things at once: what the manager said is heard before the answer to a call, and that it
    /// has its name is no news.
    #[test]
    fn what_was_said_comes_before_an_answer() {
        let owner = |new: &str| Ok(Message::signal("/", BUS, "NameOwnerChanged").unwrap().build(&(NAME, "", new)).unwrap());
        let said = Message::signal(ROOT, MANAGER, "Reloading").unwrap().build(&true).unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(async {
            let mut signals = futures_lite::stream::iter([Ok(said)]).chain(futures_lite::stream::pending());
            let mut owners = futures_lite::stream::iter([owner(":1.5")]).chain(futures_lite::stream::pending());
            let (_app, mut input) = channel(1);
            let (tx, mut events) = channel(1);
            tx.send(Event::Listed(1, Ok(()))).await.unwrap();
            let first = next(&mut input, false, &mut signals, &mut owners, ":1.5", &mut events, None).await;
            assert!(matches!(first, Some(Event::Signal(_))));
            let second = next(&mut input, false, &mut signals, &mut owners, ":1.5", &mut events, None).await;
            assert!(matches!(second, Some(Event::Listed(1, _))));
            let mut owners = futures_lite::stream::iter([owner("")]).chain(futures_lite::stream::pending());
            assert!(matches!(next(&mut input, false, &mut signals, &mut owners, ":1.5", &mut events, None).await, Some(Event::ManagerGone)));
        });
    }
}
