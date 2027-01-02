//! The power family: the sources `power.battery`, `power.chargeLimit` and `power.history`, read
//! from the power service (UPower) on the system bus.
//!
//! - `power.chargeLimit`, served only while it is watched: whether a battery of the computer can stop charging short of full
//!   (`isPresent`), whether it is set to (`isOn`), and the service's `start` and `end` in percent,
//!   `null` where it does not say. A write `{"isOn":true}` calls `EnableChargeThreshold` on every
//!   battery that can, and the service's own rule says who may: `done` once read back so, `refused`
//!   with its words, `unavailable` with nothing to call, `unknown` with no answer.
//! - `power.history`, served only while it is watched: the level's history of the first battery that
//!   powers the computer, `isPresent` and `points`, the oldest first, each `[seconds since 1970,
//!   percent, state or null, 1 if it is after a gap]` (`history_points`).
//!
//! What the app is told of the battery, one line each time it changes:
//! - `unknown`: the helper could not read the service for another reason (said on stderr), or the
//!   service did not say whether there is a battery;
//! - `noService`: no power service is running, or none can be started, or there is no system bus
//!   that answers;
//! - a value: `isPresent` (false on a machine with no battery), then the level, the state, the
//!   two times, the health and the charge cycles, each `null` where the service does not know it.
//!
//! Nothing is polled. The helper subscribes to every signal the service sends (a device's
//! properties changed, a device added or removed) and to the service's name coming or going, and
//! reads the whole state again after that; but not after a change of properties that the source
//! does not tell (the service says a battery's voltage and rate at every reading, T3046). What is said while it reads is taken as it comes, and
//! means one more read, however much it was. The service is followed by its connection. So one that
//! restarts is read again when its name comes back, and a change made while it was away is not
//! missed.
//!
//! The one wait on a clock is after a failure: a connection, a subscription or a read that gets no
//! answer is tried again after a pause, 1 second doubled at each failure to 60, as the sound
//! family does. So an app started before the system bus, or while it is restarted, finds the
//! battery by itself; once it is read there is no clock any more.
use std::collections::{HashMap, VecDeque};
use std::pin::pin;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures_lite::{StreamExt, future};
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::unbounded_channel;
use zbus::message::Type as MessageType;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, Message, MessageStream};

use crate::bus::{self, Failure, Tries};
use crate::player::clean;
use crate::{input, lines};

const BUS: &str = "org.freedesktop.DBus";
const SERVICE: &str = "org.freedesktop.UPower";
const ROOT: &str = "/org/freedesktop/UPower";
const DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const DEVICE: &str = "org.freedesktop.UPower.Device";
const SOURCE: &str = "power.battery";
const LIMIT_SOURCE: &str = "power.chargeLimit";
const HISTORY_SOURCE: &str = "power.history";
const CALL_LIMIT: Duration = Duration::from_secs(10);

/// What the history keeps: seven days, as the service does, and one real point a slot.
const HISTORY_SECONDS: u64 = 7 * 24 * 60 * 60;
const SLOT: u64 = 5 * 60;
const MAX_POINTS: usize = 4000;
/// A clock that moves back by no more than this is the usual correction, not a change.
const CLOCK_SLACK: u64 = 60;
/// More than the service ever holds, so that it averages nothing (it does over this many).
const ALL_POINTS: u32 = 1_000_000;
/// The longest refusal passed on.
const MAX_DETAIL: usize = 400;

/// UPower's device type for a battery (its documentation, `Device.Type`).
const TYPE_BATTERY: u32 = 2;

/// Why the state is read again; the last of these counts before the others.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Next {
    /// The service said something, or the pause after a failure is over.
    Read,
    /// Another connection has the service's name, or none.
    Owner,
    BusEnded,
}

/// Writes the sources' states, and again at each change, for as long as the bus is there.
pub async fn run() {
    let (tx, mut input) = unbounded_channel();
    input::spawn(move |line| tx.send(line).is_ok(), || std::process::exit(0));
    let mut said = Said::default();
    let mut asked = Asked::default();
    let mut tries = Tries::new("power");
    let (conn, owners) = 'connected: loop {
        match connect().await {
            Ok(connected) => break connected,
            Err(failure) => {
                let state = failure.state;
                let mut pause = pin!(tokio::time::sleep(tries.failed(failure)));
                loop {
                    said.all(state, &asked);
                    asked.refuse();
                    let line = async { Some(input.recv().await) };
                    let over = async {
                        pause.as_mut().await;
                        None
                    };
                    match future::or(line, over).await {
                        Some(Some(line)) => {
                            asked.take(&line, &mut said);
                        }
                        Some(None) => return,
                        None => continue 'connected,
                    }
                }
            }
        }
    };
    let mut heard = Heard { owners, signals: None, battery: Battery::NotRead };
    let mut is_followed = false;
    // The writes that were made, whose answers go after the value read back.
    let mut made: Vec<Made> = Vec::new();
    let mut limited: Vec<String> = Vec::new();
    loop {
        let (got, came) = now(&conn, &mut heard, &mut is_followed, asked.is_history_watched).await;
        let mut pause = None;
        match got {
            Ok(told) => {
                said.send(SOURCE, &told.battery);
                if asked.is_limit_watched {
                    said.send(LIMIT_SOURCE, &told.limit);
                }
                if let Some(history) = &told.history {
                    said.send(HISTORY_SOURCE, history);
                }
                limited = told.limited;
                answer(&mut made, told.limit["value"]["isOn"].as_bool());
                tries.worked();
            }
            Err(failure) => {
                said.all(failure.state, &asked);
                limited.clear();
                answer(&mut made, None);
                pause = Some(tries.failed(failure));
            }
        }
        // A source that was first watched while this was read is to be told now.
        let mut is_newly_watched = false;
        while let Ok(line) = input.try_recv() {
            is_newly_watched |= asked.take(&line, &mut said);
        }
        if !asked.writes.is_empty() {
            while let Some((id, is_on)) = asked.writes.pop_front() {
                let (result, came_meanwhile) = heard.during(limit_charge(&conn, &limited, is_on)).await;
                made.push(Made { id, is_on, result });
                match came_meanwhile {
                    Some(Next::BusEnded) => return,
                    Some(Next::Owner) => is_followed = false,
                    _ => {}
                }
            }
            continue;
        }
        if is_newly_watched {
            continue;
        }
        let next = match came {
            Some(next) => next,
            None => {
                let service = async { Ok(heard.next().await) };
                let app = async {
                    match input.recv().await {
                        Some(line) => Err(line),
                        None => future::pending().await,
                    }
                };
                let paused = async {
                    match pause {
                        Some(pause) => tokio::time::sleep(pause).await,
                        None => future::pending().await,
                    }
                    Ok(Next::Read)
                };
                match future::or(future::or(service, app), paused).await {
                    Ok(next) => next,
                    Err(line) => {
                        asked.take(&line, &mut said);
                        Next::Read
                    }
                }
            }
        };
        match next {
            Next::Read => {}
            Next::Owner => is_followed = false,
            // The helper ends, and the package starts it again.
            Next::BusEnded => return,
        }
    }
}

/// What was said last of each source, so that a line is said once.
#[derive(Default)]
struct Said(HashMap<&'static str, String>);

impl Said {
    fn send(&mut self, source: &'static str, line: &Json) {
        let text = line.to_string();
        if self.0.get(source) != Some(&text) {
            lines::send(line);
            self.0.insert(source, text);
        }
    }

    /// Every source that is served is in the one state.
    fn all(&mut self, state: &str, asked: &Asked) {
        let limit = asked.is_limit_watched.then_some(LIMIT_SOURCE);
        let history = asked.is_history_watched.then_some(HISTORY_SOURCE);
        for source in [SOURCE].into_iter().chain(limit).chain(history) {
            self.send(source, &json!({ "source": source, "state": state }));
        }
    }
}

/// What the app asks on the input.
#[derive(Default)]
struct Asked {
    is_history_watched: bool,
    is_limit_watched: bool,
    /// The writes of the charge limit not made yet: the id and what is asked.
    writes: VecDeque<(Json, bool)>,
}

impl Asked {
    /// True if a source is watched that was not: it is to be read and told.
    fn take(&mut self, line: &[u8], said: &mut Said) -> bool {
        let Ok(line) = serde_json::from_slice::<Json>(line) else { return false };
        let mut is_newly_watched = false;
        if let Some(watched) = line["watch"].as_array() {
            let mut take = |source: &'static str, is_watched: &mut bool| {
                let is_asked = watched.iter().any(|name| name == source);
                if is_asked && !*is_watched {
                    // The app has forgotten what it held.
                    said.0.remove(source);
                    is_newly_watched = true;
                }
                *is_watched = is_asked;
            };
            take(HISTORY_SOURCE, &mut self.is_history_watched);
            take(LIMIT_SOURCE, &mut self.is_limit_watched);
        } else if line["write"] == LIMIT_SOURCE {
            match line["value"]["isOn"].as_bool() {
                Some(is_on) => self.writes.push_back((line["id"].clone(), is_on)),
                None => lines::send(&json!({ "source": LIMIT_SOURCE, "write": line["id"], "result": "invalid" })),
            }
        }
        is_newly_watched
    }

    /// There is no bus to write on.
    fn refuse(&mut self) {
        while let Some((id, _)) = self.writes.pop_front() {
            lines::send(&json!({ "source": LIMIT_SOURCE, "write": id, "result": "unavailable" }));
        }
    }
}

/// How a call to the service ended: the word of a write's result, and the service's own words.
type Ended = (&'static str, Option<String>);

/// A write that was made.
struct Made {
    id: Json,
    is_on: bool,
    result: Ended,
}

/// The writes' answers, each once. `is_on` is what was read after the calls: a `done` of the last one
/// that it does not bear out, or that could not be read, is `unknown`.
fn answer(made: &mut Vec<Made>, is_on: Option<bool>) {
    let last = made.len();
    for (at, made) in made.drain(..).enumerate() {
        let (mut result, detail) = made.result;
        if result == "done" && at + 1 == last && is_on != Some(made.is_on) {
            result = "unknown";
        }
        let mut answer = json!({ "source": LIMIT_SOURCE, "write": made.id, "result": result });
        if let Some(detail) = detail {
            answer["detail"] = detail.into();
        }
        lines::send(&answer);
    }
}

/// Sets the limit on every battery that can have one. The service's own rule says who may
/// (`org.freedesktop.UPower.enable-charging-limit`).
async fn limit_charge(conn: &Connection, batteries: &[String], is_on: bool) -> Ended {
    if batteries.is_empty() {
        return ("unavailable", None);
    }
    for path in batteries {
        let body = (is_on,);
        let call = conn.call_method(Some(SERVICE), path.as_str(), Some(DEVICE), "EnableChargeThreshold", &body);
        match tokio::time::timeout(CALL_LIMIT, call).await {
            Ok(Ok(_)) => {}
            Ok(Err(zbus::Error::MethodError(name, words, _))) => {
                return match name.as_str() {
                    "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner" => ("unavailable", None),
                    "org.freedesktop.DBus.Error.NoReply" | "org.freedesktop.DBus.Error.Timeout" | "org.freedesktop.DBus.Error.Disconnected" => ("unknown", None),
                    _ => ("refused", words.and_then(|words| clean(&words, MAX_DETAIL))),
                };
            }
            Ok(Err(_)) | Err(_) => return ("unknown", None),
        }
    }
    ("done", None)
}

/// What the sources hold now, and why they are to be read again already.
async fn now(conn: &Connection, heard: &mut Heard, is_followed: &mut bool, with_history: bool) -> (Result<Told, Failure>, Option<Next>) {
    let mut before = None;
    // (Before the read, so that a change between the two is not lost.)
    if !*is_followed {
        heard.signals = None;
        let (signals, came) = heard.during(bus::step("follow the service", signals_now(conn))).await;
        match signals {
            Ok(signals) => heard.signals = signals,
            Err(failure) => return (Err(failure), came),
        }
        (*is_followed, before) = (true, came);
    }
    // (Of another battery, or none, while this one is read: every device's change counts.)
    heard.battery = Battery::NotRead;
    let (read, came) = heard.during(read(conn, with_history)).await;
    let told = read.map(|(told, battery)| {
        heard.battery = battery;
        told
    });
    (told, before.max(came))
}

struct Heard {
    /// The changes of who has the service's name.
    owners: MessageStream,
    /// What the connection that has it says; none without one.
    signals: Option<MessageStream>,
    /// The device whose health and cycles are told.
    battery: Battery,
}

enum Battery {
    /// Not known: never read, or being read.
    NotRead,
    None,
    At(String),
}

/// Whether the signal may change what is told. Anything but a change of properties may (a device
/// that comes or goes); of a change of properties, only one of a property that is read.
fn tells(message: &Message, battery: &Battery) -> bool {
    let header = message.header();
    if header.member().is_none_or(|member| member.as_str() != "PropertiesChanged") {
        return true;
    }
    let body = message.body();
    let Ok((interface, changed, invalidated)) = body.deserialize::<(&str, HashMap<&str, Value<'_>>, Vec<&str>)>() else {
        return true;
    };
    let path = header.path().map_or("", |path| path.as_str());
    interface == DEVICE
        && changed.keys().copied().chain(invalidated).any(|name| match name {
            "IsPresent" | "Percentage" | "State" | "TimeToEmpty" | "TimeToFull" | "WarningLevel" if path == DISPLAY => true,
            // Which battery is read, and what any battery says of a limit.
            "Type" | "PowerSupply" | "HasHistory" | "ChargeThresholdEnabled" | "ChargeThresholdSupported"
            | "ChargeStartThreshold" | "ChargeEndThreshold" => path != DISPLAY,
            "Capacity" | "ChargeCycles" => match battery {
                Battery::NotRead => path != DISPLAY,
                Battery::None => false,
                Battery::At(at) => at == path,
            },
            _ => false,
        })
}

impl Heard {
    async fn next(&mut self) -> Next {
        let owner = async { self.owners.next().await.map_or(Next::BusEnded, |_| Next::Owner) };
        let said = async {
            let Some(signals) = &mut self.signals else { return future::pending().await };
            loop {
                match signals.next().await {
                    None => return Next::BusEnded,
                    Some(Ok(message)) if !tells(&message, &self.battery) => {}
                    Some(_) => return Next::Read,
                }
            }
        };
        future::or(owner, said).await
    }

    /// What `work` gives, and what came meanwhile. That is taken as it comes: the connection reads
    /// an answer only once it has room for what was said before it.
    async fn during<T>(&mut self, work: impl Future<Output = T>) -> (T, Option<Next>) {
        let mut work = pin!(work);
        let mut came = None;
        loop {
            match future::or(async { Ok(work.as_mut().await) }, async { Err(self.next().await) }).await {
                Ok(got) => return (got, came),
                Err(Next::BusEnded) => return (work.await, Some(Next::BusEnded)),
                Err(next) => came = came.max(Some(next)),
            }
        }
    }
}

/// One try: the system bus (where DBUS_SYSTEM_BUS_ADDRESS says, a private bus in the checks, else
/// the system's), then the subscription on it.
async fn connect() -> Result<(Connection, MessageStream), Failure> {
    let conn = bus::connection("system bus", Connection::system()).await?;
    let owners = async {
        let rule = MatchRule::builder().msg_type(MessageType::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
        MessageStream::for_match_rule(rule.arg(0, SERVICE)?.build(), &conn, Some(8)).await
    };
    let owners = bus::step("subscribe", owners).await?;
    Ok((conn, owners))
}

/// Every signal under the service's objects, of the connection that has its name now.
async fn signals_now(conn: &Connection) -> zbus::Result<Option<MessageStream>> {
    let owner: String = match conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetNameOwner", &(SERVICE,)).await {
        Ok(reply) => reply.body().deserialize()?,
        Err(e) if is_no_service(&e) => return Ok(None),
        Err(e) => return Err(e),
    };
    let rule = MatchRule::builder().msg_type(MessageType::Signal).sender(owner)?.path_namespace(ROOT)?.build();
    MessageStream::for_match_rule(rule, conn, Some(64)).await.map(Some)
}

/// What one read of the service gives: each source's line.
struct Told {
    battery: Json,
    limit: Json,
    /// None while it is not watched.
    history: Option<Json>,
    /// The batteries that can be limited, for a write.
    limited: Vec<String>,
}

/// The sources' lines now. An error: there was no answer. (With nobody at the name the bus may start
/// the service for it, which is a change of owner then.)
async fn read(conn: &Connection, with_history: bool) -> Result<(Told, Battery), Failure> {
    let got = bus::step("read the battery", async { Ok(reading(conn).await) }).await?;
    let all = |state: &str| Told {
        battery: json!({ "source": SOURCE, "state": state }),
        limit: json!({ "source": LIMIT_SOURCE, "state": state }),
        history: with_history.then(|| json!({ "source": HISTORY_SOURCE, "state": state })),
        limited: Vec::new(),
    };
    let (r, batteries) = match got {
        Ok(got) => got,
        Err(e) if is_no_service(&e) => return Ok((all("noService"), Battery::NotRead)),
        Err(e) => {
            eprintln!("kit-system: power: {e}");
            return Ok((all("unknown"), Battery::NotRead));
        }
    };
    let first = batteries.first();
    let at = first.map_or(Battery::None, |b| Battery::At(b.path.clone()));
    let Some(value) = battery_value(&r) else {
        eprintln!("kit-system: power: the service does not say whether there is a battery");
        return Ok((all("unknown"), at));
    };
    let history = if with_history { Some(history_line(conn, first).await) } else { None };
    let limits: Vec<Limit> = batteries.iter().map(|b| b.limit.clone()).collect();
    let told = Told {
        battery: json!({ "source": SOURCE, "state": "value", "value": value }),
        limit: json!({ "source": LIMIT_SOURCE, "state": "value", "value": limit_value(&limits) }),
        history,
        limited: batteries.iter().filter(|b| b.limit.is_supported).map(|b| b.path.clone()).collect(),
    };
    Ok((told, at))
}

async fn history_line(conn: &Connection, battery: Option<&Supply>) -> Json {
    let points = match battery {
        Some(battery) if battery.has_history => bus::step("read the history", history(conn, &battery.path)).await,
        _ => Ok(Vec::new()),
    };
    match points {
        Ok(points) => json!({ "source": HISTORY_SOURCE, "state": "value", "value": { "isPresent": battery.is_some(), "points": points } }),
        Err(failure) => {
            eprintln!("kit-system: power: {failure:?}");
            json!({ "source": HISTORY_SOURCE, "state": failure.state })
        }
    }
}

/// The history of the battery at `path`, thinned for the app.
async fn history(conn: &Connection, path: &str) -> zbus::Result<Vec<Json>> {
    // No span: the service's own cut of one leaves out a twentieth of it, and its oldest point.
    let body = ("charge", 0u32, ALL_POINTS);
    let got = conn.call_method(Some(SERVICE), path, Some(DEVICE), "GetHistory", &body).await;
    let raw: Vec<(u32, f64, u32)> = match got {
        Ok(reply) => reply.body().deserialize()?,
        // A battery with nothing kept yet is answered with an error.
        Err(zbus::Error::MethodError(name, _, _)) if name.as_str() == "org.freedesktop.UPower.GeneralError" => Vec::new(),
        Err(e) => return Err(e),
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs());
    Ok(history_points(&raw, now).into_iter().map(|p| json!([p.at, p.level, p.state, u8::from(p.is_after_gap)])).collect())
}

/// A point of the history as it is told.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub at: u64,
    pub level: f64,
    pub state: Option<&'static str>,
    /// The service was not watching between the point before and this one.
    pub is_after_gap: bool,
}

/// What is told of the service's history: its points `(seconds, percent, state)` in the order it
/// holds them, which is the order they were taken in. A line of state 0 is the mark the service leaves
/// as it starts: the next point is after a gap. No point is made or averaged; of several within five
/// minutes with one state and no gap between, the last stays. A point from before the clock was set
/// back, at a time that the clock has since said again, is left out, as is one from the future or
/// older than seven days; the point after such a change of the clock is after a gap.
pub fn history_points(raw: &[(u32, f64, u32)], now: u64) -> Vec<Point> {
    let mut points: Vec<Point> = Vec::new();
    let mut is_after_gap = false;
    for &(at, level, state) in raw {
        let mut at = u64::from(at);
        if state == 0 {
            is_after_gap = true;
            continue;
        }
        if !(0.0..=100.0).contains(&level) {
            continue;
        }
        if let Some(last) = points.last().map(|p| p.at)
            && at < last
        {
            if last - at <= CLOCK_SLACK {
                at = last;
            } else {
                while points.last().is_some_and(|p| p.at > at) {
                    points.pop();
                }
                is_after_gap = true;
            }
        }
        let point = Point { at, level: (level * 10.0).round() / 10.0, state: state_word(state), is_after_gap };
        is_after_gap = false;
        match points.last_mut() {
            Some(last) if !point.is_after_gap && last.state == point.state && last.at / SLOT == point.at / SLOT => {
                *last = Point { is_after_gap: last.is_after_gap, ..point };
            }
            _ => points.push(point),
        }
    }
    points.retain(|p| p.at <= now + CLOCK_SLACK && p.at + HISTORY_SECONDS >= now);
    points.drain(..points.len().saturating_sub(MAX_POINTS));
    points
}

/// What one battery says of its charge limit.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Limit {
    pub is_supported: bool,
    pub is_enabled: bool,
    pub start: Option<f64>,
    pub end: Option<f64>,
}

/// The computer's charge limit: there is one where any battery can have it, and it is on where any
/// has it on. The percents are the first such battery's; one the service does not set is `null`.
pub fn limit_value(limits: &[Limit]) -> Json {
    let supported: Vec<&Limit> = limits.iter().filter(|l| l.is_supported).collect();
    // (The service says "not set" with the largest number there is.)
    let percent = |v: Option<f64>| v.filter(|x| (1.0..=100.0).contains(x));
    json!({
        "isPresent": !supported.is_empty(),
        "isOn": supported.iter().any(|l| l.is_enabled),
        "start": supported.first().and_then(|l| percent(l.start)),
        "end": supported.first().and_then(|l| percent(l.end)),
    })
}

fn is_no_service(e: &zbus::Error) -> bool {
    match e {
        zbus::Error::MethodError(name, _, _) => matches!(
            name.as_str(),
            "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner"
        ),
        _ => false,
    }
}

async fn properties(conn: &Connection, path: &str) -> zbus::Result<HashMap<String, OwnedValue>> {
    let reply = conn
        .call_method(Some(SERVICE), path, Some("org.freedesktop.DBus.Properties"), "GetAll", &(DEVICE,))
        .await?;
    reply.body().deserialize()
}

/// A battery that powers the machine.
struct Supply {
    path: String,
    properties: HashMap<String, OwnedValue>,
    has_history: bool,
    limit: Limit,
}

/// The display device (what the service sums up for the whole machine), and the batteries that
/// power the machine, for what only a battery says (its health, its cycles, its history, its limit).
async fn reading(conn: &Connection) -> zbus::Result<(Reading, Vec<Supply>)> {
    let display = properties(conn, DISPLAY).await?;
    let devices: Vec<OwnedObjectPath> = conn
        .call_method(Some(SERVICE), ROOT, Some(SERVICE), "EnumerateDevices", &())
        .await?
        .body()
        .deserialize()?;
    let mut batteries = Vec::new();
    for path in devices {
        if let Ok(p) = properties(conn, path.as_str()).await
            && number(&p, "Type") == Some(TYPE_BATTERY as f64)
            && boolean(&p, "PowerSupply") == Some(true)
        {
            let limit = Limit {
                is_supported: boolean(&p, "ChargeThresholdSupported") == Some(true),
                is_enabled: boolean(&p, "ChargeThresholdEnabled") == Some(true),
                start: number(&p, "ChargeStartThreshold"),
                end: number(&p, "ChargeEndThreshold"),
            };
            let has_history = boolean(&p, "HasHistory") == Some(true);
            batteries.push(Supply { path: path.as_str().to_string(), properties: p, has_history, limit });
        }
    }
    let first = batteries.first().map(|b| &b.properties);
    let reading = Reading {
        is_present: boolean(&display, "IsPresent"),
        percentage: number(&display, "Percentage"),
        state: number(&display, "State"),
        time_to_empty: number(&display, "TimeToEmpty"),
        time_to_full: number(&display, "TimeToFull"),
        capacity: first.and_then(|b| number(b, "Capacity")),
        charge_cycles: first.and_then(|b| number(b, "ChargeCycles")),
        warning: number(&display, "WarningLevel"),
    };
    Ok((reading, batteries))
}

fn boolean(p: &HashMap<String, OwnedValue>, key: &str) -> Option<bool> {
    match p.get(key).map(|v| &**v) {
        Some(Value::Bool(b)) => Some(*b),
        _ => None,
    }
}

/// A number of any of D-Bus's numeric types, as UPower's properties use several.
fn number(p: &HashMap<String, OwnedValue>, key: &str) -> Option<f64> {
    match p.get(key).map(|v| &**v) {
        Some(Value::F64(x)) => Some(*x),
        Some(Value::U32(x)) => Some(*x as f64),
        Some(Value::I32(x)) => Some(*x as f64),
        Some(Value::I64(x)) => Some(*x as f64),
        Some(Value::U64(x)) => Some(*x as f64),
        Some(Value::U8(x)) => Some(*x as f64),
        Some(Value::U16(x)) => Some(*x as f64),
        Some(Value::I16(x)) => Some(*x as f64),
        _ => None,
    }
}

/// What was read, each `None` where the service gave nothing.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Reading {
    pub is_present: Option<bool>,
    pub percentage: Option<f64>,
    pub state: Option<f64>,
    pub time_to_empty: Option<f64>,
    pub time_to_full: Option<f64>,
    pub capacity: Option<f64>,
    pub charge_cycles: Option<f64>,
    pub warning: Option<f64>,
}

/// The value the app is given; none where the service did not say whether there is a battery, which
/// is not the same as saying that there is none. A thing the service does not know is `null`, never
/// 0: UPower says "not known" with 0 for a time, with -1 (and some machines with 0) for the cycles,
/// and with 0 for the health.
pub fn battery_value(r: &Reading) -> Option<Json> {
    if !r.is_present? {
        return Some(json!({
            "isPresent": false, "percentage": null, "state": null, "timeToEmpty": null,
            "timeToFull": null, "health": null, "chargeCycles": null, "warning": null,
        }));
    }
    let positive = |v: Option<f64>| v.filter(|x| *x > 0.0);
    let state = r.state.and_then(|s| state_word(s as u32)).map_or(Json::Null, Json::from);
    // UPower's own judgement of how low it is, by its settings: 1 none, 2 discharging (of a UPS),
    // 3 low, 4 critical, 5 the action it takes. 0 is "not known".
    let warning = match r.warning.map(|w| w as u32) {
        Some(1 | 2) => json!("none"),
        Some(3) => json!("low"),
        Some(4) => json!("critical"),
        Some(5) => json!("action"),
        _ => Json::Null,
    };
    Some(json!({
        "isPresent": true,
        // Full and within a few points of it is 100: the service works the level out again from the energy
        // and gets 99.06 of a battery it calls full (T3050). One held lower on purpose keeps its number.
        "percentage": r.percentage.filter(|p| (0.0..=100.0).contains(p)).map(|p| if state == "full" && p >= 95.0 { 100.0 } else { p }),
        "state": state,
        "timeToEmpty": positive(r.time_to_empty).map(whole_minutes),
        "timeToFull": positive(r.time_to_full).map(whole_minutes),
        "health": positive(r.capacity).map(|c| (c * 10.0).round() / 10.0),
        "chargeCycles": positive(r.charge_cycles),
        "warning": warning,
    }))
}

/// The service's `State`, as the sources say it.
fn state_word(state: u32) -> Option<&'static str> {
    match state {
        1 => Some("charging"),
        2 | 6 => Some("discharging"),
        3 => Some("empty"),
        4 => Some("full"),
        // Pending charge: on power, not charging (a charge limit, or nearly full).
        5 => Some("notCharging"),
        _ => None,
    }
}

/// The seconds to the whole minute below: a time is shown in minutes, and the service's estimate moves by seconds.
fn whole_minutes(seconds: f64) -> f64 {
    (seconds / 60.0).floor() * 60.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_battery() -> Reading {
        Reading {
            is_present: Some(true),
            percentage: Some(57.0),
            state: Some(2.0),
            time_to_empty: Some(5400.0),
            time_to_full: Some(0.0),
            capacity: Some(91.26),
            charge_cycles: Some(212.0),
            warning: Some(1.0),
        }
    }

    fn value(r: &Reading) -> Json {
        battery_value(r).expect("a value")
    }

    #[test]
    fn a_battery_on_battery_power() {
        assert_eq!(
            value(&on_battery()),
            json!({ "isPresent": true, "percentage": 57.0, "state": "discharging", "timeToEmpty": 5400.0,
                    "timeToFull": null, "health": 91.3, "chargeCycles": 212.0, "warning": "none" })
        );
    }

    #[test]
    fn what_is_not_known_is_null_never_zero() {
        let r = Reading { time_to_empty: Some(0.0), capacity: Some(0.0), charge_cycles: Some(-1.0), state: Some(0.0), ..on_battery() };
        let v = value(&r);
        for key in ["timeToEmpty", "timeToFull", "health", "chargeCycles", "state"] {
            assert_eq!(v[key], Json::Null, "{key}");
        }
        let v = value(&Reading { charge_cycles: Some(0.0), capacity: None, ..on_battery() });
        assert_eq!((v["chargeCycles"].clone(), v["health"].clone()), (Json::Null, Json::Null));
    }

    #[test]
    fn no_battery_is_a_value_not_a_missing_service() {
        let v = value(&Reading { is_present: Some(false), percentage: Some(0.0), ..Reading::default() });
        assert_eq!(v["isPresent"], json!(false));
        assert_eq!(v["percentage"], Json::Null);
    }

    #[test]
    fn a_battery_not_said_to_be_absent_is_not_known() {
        assert_eq!(battery_value(&Reading::default()), None);
        assert_eq!(battery_value(&Reading { is_present: None, ..on_battery() }), None);
    }

    #[test]
    fn the_services_warning_is_passed_on() {
        for (level, word) in [(1.0, json!("none")), (2.0, json!("none")), (3.0, json!("low")), (4.0, json!("critical")), (5.0, json!("action")), (0.0, Json::Null), (9.0, Json::Null)] {
            let v = value(&Reading { warning: Some(level), ..on_battery() });
            assert_eq!(v["warning"], word, "{level}");
        }
    }

    #[test]
    fn a_full_battery_near_the_top_is_at_100() {
        let level = |percentage: f64, state: f64| value(&Reading { percentage: Some(percentage), state: Some(state), ..on_battery() })["percentage"].clone();
        assert_eq!(level(99.06, 4.0), json!(100.0));
        assert_eq!(level(95.0, 4.0), json!(100.0));
        assert_eq!(level(80.0, 4.0), json!(80.0));
        assert_eq!(level(99.06, 2.0), json!(99.06));
    }

    const NOW: u64 = 10_000_000;

    fn told(raw: &[(u64, f64, u32)]) -> Vec<(u64, f64, bool)> {
        let raw: Vec<(u32, f64, u32)> = raw.iter().map(|&(at, level, state)| (at as u32, level, state)).collect();
        history_points(&raw, NOW).into_iter().map(|p| (p.at, p.level, p.is_after_gap)).collect()
    }

    #[test]
    fn a_history_with_nothing_in_it() {
        assert_eq!(told(&[]), []);
        assert_eq!(told(&[(NOW - 100, 0.0, 0)]), [], "the service's mark alone");
    }

    #[test]
    fn a_gap_stays_a_gap() {
        let raw = [(NOW - 9000, 80.0, 2), (NOW - 6000, 0.0, 0), (NOW - 3000, 60.0, 2), (NOW - 2000, 59.0, 2)];
        assert_eq!(told(&raw), [(NOW - 9000, 80.0, false), (NOW - 3000, 60.0, true), (NOW - 2000, 59.0, false)]);
    }

    #[test]
    fn of_one_slot_the_last_real_point_stays() {
        let slot = NOW - NOW % SLOT - 10 * SLOT;
        assert_eq!(told(&[(slot + 10, 80.0, 2), (slot + 70, 79.0, 2), (slot + 200, 78.0, 2)]), [(slot + 200, 78.0, false)]);
        // A change of state keeps both, and so does a gap.
        assert_eq!(told(&[(slot + 10, 80.0, 2), (slot + 70, 81.0, 1)]).len(), 2);
        assert_eq!(told(&[(slot + 10, 80.0, 2), (slot + 40, 0.0, 0), (slot + 70, 79.0, 2)]).len(), 2);
        // A gap before the first point of a slot is not lost to the later ones of it.
        assert_eq!(told(&[(slot + 5, 0.0, 0), (slot + 10, 80.0, 2), (slot + 70, 79.0, 2)]), [(slot + 70, 79.0, true)]);
    }

    #[test]
    fn a_clock_set_back() {
        let raw = [(NOW - 9000, 90.0, 2), (NOW - 3000, 80.0, 2), (NOW - 2000, 79.0, 2), (NOW - 5000, 78.0, 2), (NOW - 1000, 77.0, 2)];
        assert_eq!(told(&raw), [(NOW - 9000, 90.0, false), (NOW - 5000, 78.0, true), (NOW - 1000, 77.0, false)]);
        // A second or two is the usual correction, and no gap.
        assert_eq!(told(&[(NOW - 900, 50.0, 2), (NOW - 902, 49.0, 1)]), [(NOW - 900, 50.0, false), (NOW - 900, 49.0, false)]);
    }

    #[test]
    fn the_old_the_future_and_the_impossible_are_left_out() {
        // (Each in a slot of its own, so that none hides another.)
        let raw = [(NOW - HISTORY_SECONDS - 1, 90.0, 2), (NOW - 3000, 120.0, 2), (NOW - 2000, f64::NAN, 2), (NOW - 800, 50.0, 2), (NOW + 3600, 40.0, 2)];
        assert_eq!(told(&raw), [(NOW - 800, 50.0, false)]);
    }

    #[test]
    fn the_charge_limit_of_the_computer() {
        let limit = |is_supported, is_enabled, start, end| Limit { is_supported, is_enabled, start, end };
        let none = json!({ "isPresent": false, "isOn": false, "start": null, "end": null });
        assert_eq!(limit_value(&[]), none);
        assert_eq!(limit_value(&[limit(false, true, Some(75.0), Some(80.0))]), none);
        let two = [limit(true, false, Some(4_294_967_295.0), Some(80.0)), limit(true, true, Some(70.0), Some(90.0))];
        assert_eq!(limit_value(&two), json!({ "isPresent": true, "isOn": true, "start": null, "end": 80.0 }));
    }

    #[test]
    fn the_states() {
        let state = |s: f64| value(&Reading { state: Some(s), ..on_battery() })["state"].clone();
        assert_eq!(
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0].map(state),
            [json!("charging"), json!("discharging"), json!("empty"), json!("full"), json!("notCharging"), json!("discharging"), Json::Null]
        );
    }
}
