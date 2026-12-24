//! The units family: the source `apps.runs`, the apps' units as the service manager of the person's
//! session has them, how each ended, and the word that ends one (docs/proposals/app-states.md).
//!
//! What the app is told, one line each time it changes, ten a second at most:
//! - `runs`: each start of an app that is not over: the app's id, `start` (the manager's own id of
//!   that start, which no other ever has), and `starting`, `running` or `ending`;
//! - `ends`: each start that ended by itself while this helper ran, until the app's next start:
//!   by a `fault` (a crash, the memory guard, the watchdog), or `exited` with its `status`. An end
//!   that somebody asked for is not there: a stop, or a signal that is a program's normal end or
//!   somebody's word.
//!
//! A write `{"end":"START"}` ends that start and no other: the manager is asked to stop its unit,
//! which it then does not start again, and what is left after 2 s is killed. It is `done` once it is
//! over. What was asked for is seen through, even once the app has gone.
//!
//! The manager says each change to whoever subscribed, with all that is read here in the one
//! signal. Any program of the session can send a signal of that form, so only the manager's own
//! connection is heard. A unit's name says whose it is; a program outside a sandbox can take any
//! name (D183), so this is for showing.
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use futures_lite::{StreamExt, future};
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio::time::Instant;
use zbus::message::{Sequence, Type as MessageType};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, Message, MessageStream};

use crate::bus::{self, Failure, Tries};
use crate::entry::is_id;
use crate::{input, lines};

const SOURCE: &str = "apps.runs";
const BUS: &str = "org.freedesktop.DBus";
const NAME: &str = "org.freedesktop.systemd1";
const ROOT: &str = "/org/freedesktop/systemd1";
const UNITS: &str = "/org/freedesktop/systemd1/unit/";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const UNIT: &str = "org.freedesktop.systemd1.Unit";
const SERVICE: &str = "org.freedesktop.systemd1.Service";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The most units kept, and the most ends.
const MAX_UNITS: usize = 512;
const MAX_ENDS: usize = 64;
/// The most starts being ended at once, and the most writes that wait for the manager's list.
const MAX_WRITES: usize = 64;
/// How long an app has to end once asked, and then what was killed.
const TO_END: Duration = Duration::from_secs(2);
const TO_DIE: Duration = Duration::from_secs(3);
/// How long the manager has to answer a call.
const CALL_LIMIT: Duration = Duration::from_secs(2);
/// The least time between two lines to the app.
const LINE_GAP: Duration = Duration::from_millis(100);
/// The most signals that wait for the loop.
const MAX_WAITING: usize = 64;
/// The longest refusal passed on.
const MAX_DETAIL: usize = 400;
/// The signals of a program's own fault: ILL, TRAP, ABRT, BUS, FPE, SEGV, XCPU, XFSZ, SYS.
const FAULTS: [i32; 9] = [4, 5, 6, 7, 8, 11, 24, 25, 31];
/// Those that end a program in good order, or are somebody's word: HUP, INT, KILL, PIPE, TERM.
const ASKED: [i32; 5] = [1, 2, 9, 13, 15];

type Properties = HashMap<String, OwnedValue>;

enum Event {
    /// A line of the app's; none once it has closed the input.
    Input(Option<Vec<u8>>),
    /// One of the manager's.
    Signal(Message),
    /// A unit of the manager's list with this number was read.
    Read { list: u32, path: String, at: Sequence, unit: Properties },
    /// That list was read whole.
    Listed(u32, Result<(), Failure>),
    /// The manager answered a word about a start; its refusal, if any.
    Asked(String, Option<String>),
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

pub async fn run() {
    let (tx, mut input) = channel(MAX_WAITING);
    input::spawn(move |line| tx.blocking_send(line).is_ok(), || {});
    let mut said = Said::default();
    let mut tries = Tries::new("units");
    loop {
        let failure = match connect().await {
            Ok((conn, mut owners)) => match on_bus(&conn, &mut owners, &mut input, &mut said).await {
                Some(failure) => failure,
                None => return,
            },
            Err(failure) => failure,
        };
        said.state(failure.state);
        without_a_manager(tokio::time::sleep(tries.failed(failure)), &mut input).await;
    }
}

/// Follows the manager on this bus, and the next one that takes its name, until the bus ends.
async fn on_bus(conn: &Connection, owners: &mut MessageStream, input: &mut Receiver<Vec<u8>>, said: &mut Said) -> Option<Failure> {
    loop {
        let manager = match bus::step("ask for the service manager", manager_now(conn)).await {
            Ok(manager) => manager,
            Err(failure) => return Some(failure),
        };
        match manager {
            Some(manager) => match follow(conn, &manager, owners, input, said).await {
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
async fn follow(conn: &Connection, manager: &str, owners: &mut MessageStream, input: &mut Receiver<Vec<u8>>, said: &mut Said) -> Over {
    let signals = async {
        let rule = MatchRule::builder().msg_type(MessageType::Signal).sender(manager)?.path_namespace(ROOT)?.build();
        MessageStream::for_match_rule(rule, conn, Some(MAX_WAITING)).await
    };
    let mut signals = match bus::step("subscribe", signals).await {
        Ok(signals) => signals,
        Err(failure) => return Over::Failed(failure),
    };
    let (tx, mut events) = channel(MAX_WAITING);
    // It wants the list, as after a reload.
    let mut model = Model::default();
    model.reloading(false);
    let mut asked = 0;
    let mut endings = Endings::default();
    // The writes that came before the list: which starts there are is not known until then.
    let mut early: Option<Vec<Vec<u8>>> = Some(Vec::new());
    let mut is_closed = false;

    let over = loop {
        if let Some(list) = model.list.as_ref().filter(|list| list.number != asked) {
            asked = list.number;
            spawn_list(conn, manager, &tx, asked);
        }
        let now = Instant::now();
        if early.is_none() {
            endings.settle(&model);
            for start in endings.due(now) {
                spawn_word(conn, manager, &tx, start, Word::Kill);
            }
            if !is_closed {
                said.value(&model, now);
            }
        }
        // A write sent and closed upon is one to see through: only the list is missing.
        if is_closed && early.as_ref().is_none_or(Vec::is_empty) && endings.is_empty() {
            std::process::exit(0);
        }
        let until = [said.due, endings.next()].into_iter().flatten().min();
        let Some(event) = next(input, is_closed, &mut events, owners, &mut signals, until).await else { continue };
        match event {
            Event::Input(None) => {
                is_closed = true;
                lines::close();
                // Nothing is told any more, so nothing waits to be.
                said.due = None;
            }
            Event::Input(Some(line)) => match &mut early {
                Some(early) if early.len() < MAX_WRITES => early.push(line),
                Some(_) => lines::send(&answer(id_of(&line), json!({ "result": "refused", "detail": "too many at once" }))),
                None => write(&line, &model, &mut endings, |start| spawn_word(conn, manager, &tx, start, Word::Stop)),
            },
            Event::Signal(signal) => drop(model.heard(&signal)),
            // What a list still says that a reload has overtaken is worth nothing, its failure too.
            Event::Read { list, .. } | Event::Listed(list, _) if !model.reads(list) => {}
            Event::Read { path, at, unit, .. } => model.read(&path, at, &unit),
            Event::Listed(_, Ok(())) => {
                model.listed();
                for line in early.take().unwrap_or_default() {
                    write(&line, &model, &mut endings, |start| spawn_word(conn, manager, &tx, start, Word::Stop));
                }
            }
            Event::Listed(_, Err(failure)) => break Over::Failed(failure),
            Event::Asked(start, refusal) => endings.answered(&start, refusal, &model),
            Event::ManagerGone => break Over::ManagerGone,
            Event::BusEnded => break Over::BusEnded,
        }
    };
    // Whoever it was that ended, nobody is left to end these.
    for line in early.unwrap_or_default() {
        lines::send(&answer(id_of(&line), json!({ "result": "unavailable" })));
    }
    endings.give_up();
    if is_closed {
        std::process::exit(0);
    }
    over
}

/// The next event, or none by `until`. The app's lines and the calls' ends first: there are few.
async fn next(
    input: &mut Receiver<Vec<u8>>, is_closed: bool, events: &mut Receiver<Event>, owners: &mut MessageStream, signals: &mut MessageStream,
    until: Option<Instant>,
) -> Option<Event> {
    let line = async {
        match is_closed {
            true => future::pending().await,
            false => Event::Input(input.recv().await),
        }
    };
    let event = async {
        match events.recv().await {
            Some(event) => event,
            None => future::pending().await,
        }
    };
    let owner = async {
        match owners.next().await {
            Some(Ok(_)) => Event::ManagerGone,
            // An error is the connection's last word.
            Some(Err(_)) | None => Event::BusEnded,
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
    let event = future::or(future::or(line, event), future::or(owner, signal));
    match until {
        Some(until) => tokio::time::timeout_at(until, event).await.ok(),
        None => Some(event.await),
    }
}

/// Asks to be told, and only then reads what there is: nothing falls between the two.
fn spawn_list(conn: &Connection, manager: &str, tx: &Sender<Event>, list: u32) {
    let (conn, manager, tx) = (conn.clone(), manager.to_string(), tx.clone());
    tokio::spawn(async move {
        let paths = bus::step("list the units", async {
            conn.call_method(Some(manager.as_str()), ROOT, Some(MANAGER), "Subscribe", &()).await?;
            let patterns = ["app-*.service", "app-*.scope"].as_slice();
            let none: &[&str] = &[];
            let reply = conn.call_method(Some(manager.as_str()), ROOT, Some(MANAGER), "ListUnitsByPatterns", &(none, patterns)).await?;
            type Row = (String, String, String, String, String, String, OwnedObjectPath, u32, String, OwnedObjectPath);
            Ok(reply.body().deserialize::<Vec<Row>>()?.into_iter().map(|row| row.6.to_string()).take(MAX_UNITS).collect::<Vec<_>>())
        });
        let paths = match paths.await {
            Ok(paths) => paths,
            Err(failure) => return drop(tx.send(Event::Listed(list, Err(failure))).await),
        };
        for path in paths {
            let read = async {
                match conn.call_method(Some(manager.as_str()), path.as_str(), Some(PROPERTIES), "GetAll", &(UNIT,)).await {
                    Err(zbus::Error::MethodError(..)) => Ok(None),
                    reply => reply.map(Some),
                }
            };
            let reply = match bus::step("read the units", read).await {
                Ok(reply) => reply,
                Err(failure) => return drop(tx.send(Event::Listed(list, Err(failure))).await),
            };
            // One that has gone since is on no list either.
            if let Some(reply) = reply && let Ok(unit) = reply.body().deserialize() {
                let _ = tx.send(Event::Read { list, path, at: reply.recv_position(), unit }).await;
            }
        }
        let _ = tx.send(Event::Listed(list, Ok(()))).await;
    });
}

#[derive(Clone, Copy)]
enum Word {
    Stop,
    Kill,
}

/// Says one word about the start `start` to the manager, on the path it gives for that start: it is
/// that start's alone, and never of a later one under the same name.
fn spawn_word(conn: &Connection, manager: &str, tx: &Sender<Event>, start: String, word: Word) {
    let (conn, manager, tx) = (conn.clone(), manager.to_string(), tx.clone());
    tokio::spawn(async move {
        let said = async {
            let id = bytes_of(&start).unwrap_or_default();
            let reply = conn.call_method(Some(manager.as_str()), ROOT, Some(MANAGER), "GetUnitByInvocationID", &(id,)).await?;
            let path: OwnedObjectPath = reply.body().deserialize()?;
            match word {
                Word::Stop => conn.call_method(Some(manager.as_str()), path.as_str(), Some(UNIT), "Stop", &("replace",)).await,
                Word::Kill => conn.call_method(Some(manager.as_str()), path.as_str(), Some(UNIT), "Kill", &("all", 9i32)).await,
            }
        };
        let refusal = match tokio::time::timeout(CALL_LIMIT, said).await {
            // With no answer, what follows by the clock is what there is to do.
            Ok(Ok(_)) | Err(_) => None,
            Ok(Err(zbus::Error::MethodError(name, words, _))) => {
                // It is over, and the signal that says so is on its way.
                let is_over = name.as_str().ends_with(".NoUnitForInvocationID") || name.as_str().ends_with(".NoSuchUnit");
                (!is_over).then(|| words.unwrap_or_else(|| name.to_string()))
            }
            Ok(Err(e)) => Some(e.to_string()),
        };
        let _ = tx.send(Event::Asked(start, refusal)).await;
    });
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
}

struct End {
    app: String,
    start: String,
    is_fault: bool,
    status: i32,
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
    /// The last start whose end was seen.
    ended: Option<String>,
}

/// The manager's list of its units, wanted or being read.
struct List {
    number: u32,
    /// The units removed meanwhile, which it may still have.
    gone: HashSet<String>,
    /// Those kept through a reload of the manager's, until something is heard of each or it is read.
    unsure: HashSet<String>,
}

#[derive(Default)]
struct Model {
    units: HashMap<String, Unit>,
    /// In the order they were seen.
    runs: Vec<Run>,
    ends: VecDeque<End>,
    /// None once it was read, and while the manager reloads.
    list: Option<List>,
    /// How many were wanted so far.
    lists: u32,
    is_reloading: bool,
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
                self.removed(path.as_str());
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
            self.list = Some(List { number: self.lists, gone: HashSet::new(), unsure: self.units.keys().cloned().collect() });
        }
    }

    /// Whether the list with this number is the one being read.
    fn reads(&self, list: u32) -> bool {
        self.list.as_ref().is_some_and(|wanted| wanted.number == list)
    }

    /// The list was read whole. What it did not have went during the reload; how was not said.
    fn listed(&mut self) {
        let Some(List { unsure, .. }) = self.list.take() else { return };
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
    fn removed(&mut self, path: &str) {
        if self.is_reloading {
            return;
        }
        self.units.remove(path);
        self.runs.retain(|run| run.path != path);
        if let Some(list) = &mut self.list {
            list.gone.insert(path.to_string());
        }
    }

    fn unit(&mut self, path: &str, at: Sequence) -> Option<&mut Unit> {
        if !self.units.contains_key(path) && self.units.len() >= MAX_UNITS {
            return None;
        }
        let new = || Unit { at, result: String::new(), code: 0, status: 0, ended: None };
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
            unit.result = text(properties, "Result").unwrap_or_default();
            unit.code = number(properties, "ExecMainCode").unwrap_or_default();
            unit.status = number(properties, "ExecMainStatus").unwrap_or_default();
        } else if interface == UNIT {
            self.judge(path, app, properties);
        }
    }

    /// A unit of the list, as it was read. It is news of a run and never of how one ended: one that
    /// is over ended before anybody listened, or during a reload, and is still there because it failed.
    fn read(&mut self, path: &str, at: Sequence, properties: &Properties) {
        let Some(app) = app_of_path(path) else { return };
        self.seen(path);
        let is_gone = self.list.as_ref().is_some_and(|list| list.gone.contains(path));
        if is_gone || self.units.get(path).is_some_and(|unit| unit.at > at) {
            return;
        }
        let Some(unit) = self.unit(path, at) else { return };
        unit.at = at;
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
        if let Some(state) = state(properties) {
            let is_asked = state == "ending" && has_job;
            match at {
                Some(at) => {
                    self.runs[at].state = state;
                    self.runs[at].is_asked |= is_asked;
                }
                None => {
                    self.ends.retain(|end| end.app != app);
                    self.runs.push(Run { path: path.to_string(), app, start, state, is_asked });
                }
            }
            return;
        }
        let Some(unit) = self.units.get_mut(path) else { return };
        let is_asked = match at {
            Some(at) => self.runs.remove(at).is_asked,
            // One that failed before it was up was never a run. Until then its state is the last
            // start's, with the job of the next.
            None if is_failed(properties) && !has_job && unit.ended.as_ref() != Some(&start) => false,
            None => return,
        };
        unit.ended = Some(start.clone());
        if let Some((is_fault, status)) = how(&unit.result, unit.code, unit.status).filter(|_| !is_asked && path.ends_with("_2eservice")) {
            self.ends.push_back(End { app, start, is_fault, status });
            if self.ends.len() > MAX_ENDS {
                self.ends.pop_front();
            }
        }
    }

    fn has(&self, start: &str) -> bool {
        self.runs.iter().any(|run| run.start == start)
    }

    fn value(&self) -> Json {
        let runs = self.runs.iter().map(|run| json!({ "id": run.app, "start": run.start, "state": run.state }));
        let ends = self.ends.iter().map(|end| {
            json!({ "id": end.app, "start": end.start, "how": if end.is_fault { "fault" } else { "exited" }, "status": end.status })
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
        "exit-code" if status > 128 && FAULTS.contains(&(status - 128)) => Some((true, status)),
        "exit-code" if status > 128 && ASKED.contains(&(status - 128)) => None,
        // The others (a limit of the manager's own, a program that is not there) end no better.
        _ => Some((false, status)),
    }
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

fn bytes_of(start: &str) -> Option<Vec<u8>> {
    let is_one = start.len() == 32 && start.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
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

fn number(properties: &Properties, key: &str) -> Option<i32> {
    match properties.get(key).map(|v| &**v) {
        Some(Value::I32(number)) => Some(*number),
        _ => None,
    }
}

/// The app of the unit at `path`: in a path every byte but a letter or a digit is `_` and its two
/// digits.
fn app_of_path(path: &str) -> Option<String> {
    app_of(&unescaped(path.strip_prefix(UNITS)?, "_")?)
}

/// The app that a unit is named after: `app-ID.service`, `app-ID@ANY.service` or `app-ID-ANY.scope`,
/// each with or without a launcher's name before the id, as the compositor reads it. A `-` in a name
/// is written `\x2d`, so that one more is always between two names.
fn app_of(unit: &str) -> Option<String> {
    let (names, kind) = unit.strip_prefix("app-")?.rsplit_once('.')?;
    let names = match kind {
        "service" => names.split_once('@').map_or(names, |(names, _)| names),
        "scope" => names.rsplit_once('-')?.0,
        _ => return None,
    };
    unescaped(names.rsplit_once('-').map_or(names, |(_, id)| id), "\\x").filter(|id| is_id(id))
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
    /// The writes that asked for it.
    writes: Vec<u64>,
    due: Instant,
    is_killed: bool,
}

#[derive(Default)]
struct Endings(HashMap<String, Ending>);

impl Endings {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Those that are over are done.
    fn settle(&mut self, model: &Model) {
        self.0.retain(|start, ending| {
            let is_there = model.has(start);
            if !is_there {
                ending.tell(&json!({ "result": "done" }));
            }
            is_there
        });
    }

    /// The starts whose time to end has passed, to be killed now; one that was is given up.
    fn due(&mut self, now: Instant) -> Vec<String> {
        let mut to_kill = Vec::new();
        self.0.retain(|start, ending| {
            if ending.due > now {
                return true;
            }
            if ending.is_killed {
                ending.tell(&json!({ "result": "refused", "detail": "it does not end" }));
                return false;
            }
            (ending.is_killed, ending.due) = (true, now + TO_DIE);
            to_kill.push(start.clone());
            true
        });
        to_kill
    }

    fn next(&self) -> Option<Instant> {
        self.0.values().map(|ending| ending.due).min()
    }

    /// The manager's answer to a word about `start`: a refusal ends the wait, unless it is over.
    fn answered(&mut self, start: &str, refusal: Option<String>, model: &Model) {
        if let Some(words) = refusal.filter(|_| model.has(start)) && let Some(ending) = self.0.remove(start) {
            let detail: String = words.chars().take(MAX_DETAIL).collect();
            ending.tell(&json!({ "result": "refused", "detail": detail }));
        }
    }

    fn give_up(&mut self) {
        for (_, ending) in self.0.drain() {
            ending.tell(&json!({ "result": "unavailable" }));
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

/// Ends the one start that a write names; `stop` asks the manager for it.
fn write(line: &[u8], model: &Model, endings: &mut Endings, stop: impl FnOnce(String)) {
    let (id, start) = match parse(line) {
        Ok(write) => write,
        Err((id, detail)) => return lines::send(&answer(id, json!({ "result": "invalid", "detail": detail }))),
    };
    if !model.has(&start) {
        // It was shown, so it was there: it is over.
        lines::send(&answer(Some(id), json!({ "result": "done" })));
    } else if let Some(ending) = endings.0.get_mut(&start) {
        ending.writes.push(id);
    } else if endings.0.len() >= MAX_WRITES {
        lines::send(&answer(Some(id), json!({ "result": "refused", "detail": "too many at once" })));
    } else {
        endings.0.insert(start.clone(), Ending { writes: vec![id], due: Instant::now() + TO_END, is_killed: false });
        stop(start);
    }
}

fn parse(line: &[u8]) -> Result<(u64, String), (Option<u64>, &'static str)> {
    let o: Json = serde_json::from_slice(line).map_err(|_| (None, "not a line of JSON"))?;
    let id = o["id"].as_u64().ok_or((None, "a write needs a numeric id"))?;
    if o["write"] != json!(SOURCE) {
        return Err((Some(id), "no such source in this family"));
    }
    let start = o["value"]["end"].as_str().filter(|start| bytes_of(start).is_some());
    Ok((id, start.ok_or((Some(id), "it names the start to end"))?.to_string()))
}

fn id_of(line: &[u8]) -> Option<u64> {
    serde_json::from_slice::<Json>(line).ok()?["id"].as_u64()
}

fn answer(id: Option<u64>, mut result: Json) -> Json {
    result["source"] = json!(SOURCE);
    result["write"] = id.map_or(Json::Null, |id| json!(id));
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::ObjectPath;

    /// The manager as the image's says things (systemd 261, each start and end recorded there): what
    /// is of a service first, and then what is of any unit.
    #[derive(Default)]
    struct Manager {
        model: Model,
        count: u8,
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
        assert_eq!(end("exit-code", 1, 139), Some((true, 139)), "a sandbox tells its program's fault so");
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
    }

    #[test]
    fn the_list_is_news_of_runs_and_not_of_a_unit_that_went_meanwhile() {
        let mut m = Manager::default();
        m.model.reloading(false);
        m.model.removed(&path("app-org.example.Gone@1.service"));
        m.model.read(&path("app-org.example.Gone@1.service"), place(), &unit("active", "running", 8, 0));
        m.model.read(&path(PHOTOS), place(), &unit("active", "running", 9, 0));
        assert_eq!(m.runs(), [(hex(9), "running")]);
        m.model.removed(&path(PHOTOS));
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
            m.model.removed(&path(name));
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
        m.model.removed(&path(MUSIC));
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
        assert_eq!(parse(&line(json!({ "end": hex(3) }))), Ok((7, hex(3))));
        for bad in [json!({}), json!({ "end": "org.example.Photos" }), json!({ "end": hex(3).to_uppercase().replace('0', "A") }), json!({ "end": "" }), json!(null)] {
            assert!(matches!(parse(&line(bad)), Err((Some(7), _))));
        }
        assert!(matches!(parse(b"{}"), Err((None, _))));
        assert_eq!(bytes_of(&hex(0xab)), Some(vec![0xab; 16]));
    }

    #[test]
    fn what_does_not_end_is_killed_and_then_given_up() {
        let mut m = Manager::default();
        m.starts(PHOTOS);
        let mut endings = Endings::default();
        let mut stopped = Vec::new();
        let line = json!({ "write": SOURCE, "id": 7, "value": { "end": hex(1) } }).to_string();
        write(line.as_bytes(), &m.model, &mut endings, |start| stopped.push(start));
        write(line.as_bytes(), &m.model, &mut endings, |start| stopped.push(start));
        assert_eq!(stopped, [hex(1)], "asked once, however often it is pressed");
        let now = Instant::now();
        assert_eq!(endings.due(now), Vec::<String>::new());
        assert_eq!(endings.due(now + TO_END), [hex(1)]);
        endings.settle(&m.model);
        assert!(!endings.is_empty(), "killed, and not over yet");
        assert_eq!(endings.due(now + TO_END + TO_DIE), Vec::<String>::new());
        assert!(endings.is_empty());

        // Over in time.
        write(line.as_bytes(), &m.model, &mut endings, |_| {});
        m.says(PHOTOS, ("success", 2, 15), ("inactive", "dead", 1, 0));
        endings.settle(&m.model);
        assert!(endings.is_empty());
    }
}
