//! `kit-system-fake-units`: a stand-in for the service manager of a session (systemd), for the
//! checks only.
//!
//! On the bus at DBUS_SESSION_BUS_ADDRESS (a private bus the check starts), it takes the manager's
//! name and answers what `kit-system units` asks: `Subscribe`, `ListUnitsByPatterns`, a unit's
//! properties, `GetUnitByInvocationID`, and a unit's `Stop` and `Kill`, by the path of a start. As
//! the real one, it says a change only to those who subscribed: what is of a service first, and then
//! what is of any unit. It refuses who subscribes twice, and lists the units that are over first.
//! A start asked of it (`StartTransientUnit`) is answered as begun, and it runs nothing: how the unit
//! then is, is a step. A unit that has a file (`StartUnit`, `StopUnit`) is active and gone at once, by its name.
//!
//! Its standard input takes one line of JSON a step:
//! A step's `group` is its `ControlGroup`, asked for by name.
//! - `{"unit":"app-org.example.A@1.service","active":"active","sub":"running","start":"<32 digits>","job":0,
//!   "result":"success","code":0,"status":0}` (also `since`, microseconds, `pid` and `type`): a unit is so now, and it says so; with `"caller":true` it
//!   is the unit of who asks, which the id of all zeros means. Its `type` is read and never said, as the
//!   real one's `Type`;
//! - `{"removed":"app-…"}`: the unit has gone, and it says so;
//! - `{"forged":{…}}`: another connection than the manager's says a change, in the same words;
//! - `{"quietly":[…]}`: the steps in it, a unit's or `removed`, come to be and nothing is said of them;
//! - `{"reloads":[…]}`: it reads its files anew, and says so in the real one's order (from its source,
//!   not recorded): `Reloading` with true, that each unit has gone, that each it has again is new, and
//!   `Reloading` with false. The steps in it come to be meanwhile, quietly;
//! - `{"refuses":"Stop"}`: it refuses that call from now on; `{"refuses":null}` ends it;
//! - `{"holds":true}`: it answers no call until `{"holds":false}`; `{"holds":"GetAll"}`: not that
//!   one, and it prints `{"held":"GetAll"}` for each;
//! - `{"leaves":true}`: it gives up its name; `{"leaves":false}` takes it again.
//!
//! It prints `fake-units: ready` once it holds the name, `fake-units: set` after each step, and each
//! word it is told about a start: `{"called":"Stop","start":"…","with":["replace"]}`. Of a start asked of
//! it, or of a stop by name, the unit: `{"called":"StartTransientUnit","unit":"app-…"}`.
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Write};

use futures_lite::{StreamExt, future};
use serde_json::{Value as Json, json};
use zbus::message::Type as MessageType;
use zbus::names::BusName;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, Value};
use zbus::{Connection, Message, MessageStream};

const NAME: &str = "org.freedesktop.systemd1";
const ROOT: &str = "/org/freedesktop/systemd1";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const UNIT: &str = "org.freedesktop.systemd1.Unit";
const SERVICE: &str = "org.freedesktop.systemd1.Service";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

type Failure = Box<dyn std::error::Error>;
/// Of a unit that is asked for.
type Properties<'v> = Vec<(String, Value<'v>)>;
type Row<'a> = (&'a str, &'a str, &'a str, &'a str, &'a str, &'a str, OwnedObjectPath, u32, &'a str, OwnedObjectPath);

#[derive(Default)]
struct Units {
    /// Each unit's last step, by its name.
    all: HashMap<String, Json>,
    /// The connections that asked to be told.
    told: HashSet<String>,
    refuses: Option<String>,
}

fn path_of(unit: &str) -> OwnedObjectPath {
    let escaped = unit.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("_{b:02x}") });
    OwnedObjectPath::try_from(format!("{ROOT}/unit/{}", escaped.collect::<String>())).expect("a path")
}

/// The path that is one start's alone. A digit cannot be the first of a path's name, and is written
/// as its number.
fn path_of_start(start: &str) -> OwnedObjectPath {
    let first = start.as_bytes()[0];
    let first = if first.is_ascii_digit() { format!("_{first:02x}") } else { (first as char).to_string() };
    OwnedObjectPath::try_from(format!("{ROOT}/unit/{first}{}", &start[1..])).expect("a path")
}

/// As the manager's patterns, of which only `*` is known, once.
fn is_like(unit: &str, pattern: &str) -> bool {
    pattern.split_once('*').map_or(unit == pattern, |(start, end)| unit.starts_with(start) && unit.ends_with(end))
}

fn text<'a>(step: &'a Json, key: &str) -> &'a str {
    step[key].as_str().unwrap_or_default()
}

fn number(step: &Json, key: &str) -> i32 {
    step[key].as_i64().unwrap_or_default() as i32
}

fn of_a_unit(step: &Json) -> HashMap<&'static str, Value<'_>> {
    let start = text(step, "start");
    let id: Vec<u8> = (0..start.len() / 2).filter_map(|i| u8::from_str_radix(&start[2 * i..2 * i + 2], 16).ok()).collect();
    let job = number(step, "job") as u32;
    HashMap::from([
        ("ActiveState", Value::from(text(step, "active"))),
        ("SubState", Value::from(text(step, "sub"))),
        ("InvocationID", Value::from(id)),
        ("Job", Value::from((job, ObjectPath::try_from("/").expect("a path")))),
        ("InactiveExitTimestamp", Value::from(step["since"].as_u64().unwrap_or_default())),
    ])
}

fn of_a_service(step: &Json) -> HashMap<&'static str, Value<'_>> {
    HashMap::from([
        ("Result", Value::from(step["result"].as_str().unwrap_or("success"))),
        ("ExecMainCode", Value::from(number(step, "code"))),
        ("ExecMainStatus", Value::from(number(step, "status"))),
        ("MainPID", Value::from(number(step, "pid") as u32)),
    ])
}

/// Says a unit's change on `conn`, in the manager's order.
async fn say_changed(conn: &Connection, step: &Json) -> Result<(), Failure> {
    let unit = text(step, "unit");
    let none: Vec<&str> = Vec::new();
    if unit.ends_with(".service") {
        conn.emit_signal(None::<BusName>, path_of(unit), PROPERTIES, "PropertiesChanged", &(SERVICE, of_a_service(step), &none)).await?;
    }
    conn.emit_signal(None::<BusName>, path_of(unit), PROPERTIES, "PropertiesChanged", &(UNIT, of_a_unit(step), &none)).await?;
    Ok(())
}

impl Units {
    /// The manager gives a start's id once: a step that gives it to a second unit is the check's fault.
    fn is_now(&mut self, step: Json) -> Result<(), Failure> {
        let (unit, start) = (text(&step, "unit").to_string(), text(&step, "start"));
        if !start.is_empty() && self.all.iter().any(|(other, step)| *other != unit && text(step, "start") == start) {
            return Err(format!("{unit} has another unit's start: {start}").into());
        }
        self.all.insert(unit, step);
        Ok(())
    }

    fn quietly(&mut self, steps: &[Json]) -> Result<(), Failure> {
        for step in steps {
            match step["removed"].as_str() {
                Some(unit) => drop(self.all.remove(unit)),
                None => self.is_now(step.clone())?,
            }
        }
        Ok(())
    }

    async fn step(&mut self, conn: &Connection, other: &Connection, step: Json) -> Result<(), Failure> {
        if let Some(refuses) = step.get("refuses") {
            self.refuses = refuses.as_str().map(str::to_string);
        } else if step.get("forged").is_some() {
            say_changed(other, &step["forged"]).await?;
        } else if let Some(unit) = step["removed"].as_str() {
            self.all.remove(unit);
            if !self.told.is_empty() {
                conn.emit_signal(None::<BusName>, ROOT, MANAGER, "UnitRemoved", &(unit, path_of(unit))).await?;
            }
        } else if let Some(steps) = step["quietly"].as_array() {
            self.quietly(steps)?;
        } else if let Some(meanwhile) = step["reloads"].as_array() {
            if !self.told.is_empty() {
                conn.emit_signal(None::<BusName>, ROOT, MANAGER, "Reloading", &true).await?;
                for unit in self.all.keys() {
                    conn.emit_signal(None::<BusName>, ROOT, MANAGER, "UnitRemoved", &(unit, path_of(unit))).await?;
                }
            }
            self.quietly(meanwhile)?;
            if !self.told.is_empty() {
                for unit in self.all.keys() {
                    conn.emit_signal(None::<BusName>, ROOT, MANAGER, "UnitNew", &(unit, path_of(unit))).await?;
                }
                conn.emit_signal(None::<BusName>, ROOT, MANAGER, "Reloading", &false).await?;
            }
        } else if step["leaves"] == json!(true) {
            conn.release_name(NAME).await?;
            // The next one has other subscribers.
            self.told.clear();
        } else if step["leaves"] == json!(false) {
            conn.request_name(NAME).await?;
        } else {
            self.is_now(step.clone())?;
            if !self.told.is_empty() {
                say_changed(conn, &step).await?;
            }
        }
        Ok(())
    }

    async fn answer(&mut self, conn: &Connection, call: &Message) -> Result<(), Failure> {
        let header = call.header();
        let member = header.member().map(|m| m.as_str()).unwrap_or_default();
        let path = header.path().map(|p| p.as_str()).unwrap_or_default();
        let refusal = |name: &str, words: &str| (format!("org.freedesktop.{name}"), words.to_string());
        if self.refuses.as_deref() == Some(member) {
            let (name, words) = refusal("DBus.Error.AccessDenied", "not this one");
            conn.reply_error(&header, name, &words).await?;
            return Ok(());
        }
        let started = |start: &str| self.all.values().any(|step| text(step, "start") == start);
        match member {
            "Subscribe" => {
                if self.told.insert(header.sender().map(|sender| sender.to_string()).unwrap_or_default()) {
                    conn.reply(&header, &()).await?;
                } else {
                    let (name, words) = refusal("systemd1.AlreadySubscribed", "Client is already subscribed.");
                    conn.reply_error(&header, name, &words).await?;
                }
            }
            "ListUnitsByPatterns" => {
                let (states, patterns): (Vec<String>, Vec<String>) = call.body().deserialize()?;
                let is_asked = |unit: &str, step: &Json| {
                    (states.is_empty() || states.iter().any(|state| state == text(step, "active"))) && patterns.iter().any(|pattern| is_like(unit, pattern))
                };
                let mut rows: Vec<Row> = self.all.iter().filter(|(unit, step)| is_asked(unit, step)).map(|(unit, step)| {
                    let none = OwnedObjectPath::try_from("/").expect("a path");
                    (unit.as_str(), "", "loaded", text(step, "active"), text(step, "sub"), "", path_of(unit), 0, "", none)
                }).collect();
                rows.sort_by_key(|row| !matches!(row.3, "inactive" | "failed"));
                conn.reply(&header, &rows).await?;
            }
            "GetAll" => match self.all.iter().find(|(unit, _)| path_of(unit).as_str() == path) {
                Some((_, step)) => match call.body().deserialize::<String>()?.as_str() {
                    SERVICE => {
                        let mut all = of_a_service(step);
                        all.extend(step["type"].as_str().map(|kind| ("Type", Value::from(kind))));
                        conn.reply(&header, &all).await?
                    }
                    _ => conn.reply(&header, &of_a_unit(step)).await?,
                },
                None => {
                    let (name, words) = refusal("DBus.Error.UnknownObject", "no such unit");
                    conn.reply_error(&header, name, &words).await?;
                }
            },
            "LoadUnit" => conn.reply(&header, &path_of(&call.body().deserialize::<String>()?)).await?,
            "StartUnit" | "StopUnit" => {
                let (unit, _): (String, String) = call.body().deserialize()?;
                say(&json!({ "called": member, "unit": unit }).to_string());
                conn.reply(&header, &OwnedObjectPath::try_from(format!("{ROOT}/job/10"))?).await?;
                let (active, sub) = if member == "StartUnit" { ("active", "running") } else { ("inactive", "dead") };
                let step = json!({ "unit": unit, "active": active, "sub": sub });
                self.is_now(step.clone())?;
                if !self.told.is_empty() {
                    say_changed(conn, &step).await?;
                }
            }
            "Get" if self.all.keys().any(|unit| path_of(unit).as_str() == path) => {
                let (_, name): (String, String) = call.body().deserialize()?;
                let step = self.all.iter().find(|(unit, _)| path_of(unit).as_str() == path).map(|(_, step)| step);
                let kind = |step: &Json| step["type"].as_str().filter(|_| name == "Type").map(str::to_string);
                match step.and_then(|step| of_a_unit(step).remove(name.as_str()).or_else(|| kind(step).map(Value::from))) {
                    Some(value) => conn.reply(&header, &value).await?,
                    None => {
                        let (name, words) = refusal("DBus.Error.UnknownProperty", "no such property");
                        conn.reply_error(&header, name, &words).await?;
                    }
                }
            }
            "Get" => match self.all.iter().find(|(_, step)| !text(step, "start").is_empty() && path_of_start(text(step, "start")).as_str() == path) {
                Some((unit, step)) => {
                    let (_, name): (String, String) = call.body().deserialize()?;
                    let value = if name == "ControlGroup" { text(step, "group") } else { unit.as_str() };
                    conn.reply(&header, &Value::from(value)).await?
                }
                None => {
                    let (name, words) = refusal("systemd1.NoUnitForInvocationID", "no unit with that invocation id known");
                    conn.reply_error(&header, name, &words).await?;
                }
            },
            "GetUnitByInvocationID" => {
                let id: Vec<u8> = call.body().deserialize()?;
                let start: String = if id.iter().all(|byte| *byte == 0) {
                    self.all.values().find(|step| step["caller"] == json!(true)).map(|step| text(step, "start").to_string()).unwrap_or_default()
                } else {
                    id.iter().map(|b| format!("{b:02x}")).collect()
                };
                if started(&start) {
                    conn.reply(&header, &path_of_start(&start)).await?;
                } else {
                    let (name, words) = refusal("systemd1.NoUnitForInvocationID", "no unit with that invocation id known");
                    conn.reply_error(&header, name, &words).await?;
                }
            }
            "StartTransientUnit" => {
                let unit = {
                    let body = call.body();
                    let (unit, _, _, _): (String, String, Properties<'_>, Vec<(String, Properties<'_>)>) = body.deserialize()?;
                    unit
                };
                say(&json!({ "called": member, "unit": unit }).to_string());
                let job = OwnedObjectPath::try_from(format!("{ROOT}/job/8"))?;
                conn.reply(&header, &job).await?;
                conn.emit_signal(None::<BusName>, ROOT, MANAGER, "JobRemoved", &(8u32, job, "", "done")).await?;
            }
            "Stop" | "Kill" => {
                let start = self.all.values().map(|step| text(step, "start")).find(|start| !start.is_empty() && path_of_start(start).as_str() == path);
                let with = match member {
                    "Stop" => json!([call.body().deserialize::<String>()?]),
                    _ => {
                        let (whom, signal): (String, i32) = call.body().deserialize()?;
                        json!([whom, signal])
                    }
                };
                say(&json!({ "called": member, "start": start, "with": with }).to_string());
                match member {
                    "Stop" => conn.reply(&header, &OwnedObjectPath::try_from(format!("{ROOT}/job/9"))?).await?,
                    _ => conn.reply(&header, &()).await?,
                }
            }
            _ => {
                let (name, words) = refusal("DBus.Error.UnknownMethod", member);
                conn.reply_error(&header, name, &words).await?;
            }
        }
        Ok(())
    }
}

fn main() -> Result<(), Failure> {
    // Lines from the input, on a thread that sleeps in its read.
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if tx.send(line).is_err() {
                break;
            }
        }
        std::process::exit(0);
    });

    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async move {
        let conn = Connection::session().await?;
        let other = Connection::session().await?;
        let mut calls = MessageStream::from(&conn);
        conn.request_name(NAME).await?;
        say("fake-units: ready");
        let mut units = Units::default();
        // The calls that came while it holds, and the one that it holds alone, if any.
        let mut held: Option<(Vec<Message>, Option<String>)> = None;
        loop {
            let line = async { Err(rx.recv().await) };
            let call = async { Ok(calls.next().await) };
            match future::or(line, call).await {
                Ok(Some(Ok(call))) if call.message_type() == MessageType::MethodCall => match &mut held {
                    Some((held, only)) if only.as_deref().is_none_or(|only| call.header().member().is_some_and(|m| m.as_str() == only)) => {
                        if let Some(only) = only {
                            say(&json!({ "held": only }).to_string());
                        }
                        held.push(call);
                    }
                    _ => units.answer(&conn, &call).await?,
                },
                Ok(Some(_)) => {}
                Ok(None) | Err(None) => return Ok(()),
                Err(Some(line)) => {
                    let step: Json = serde_json::from_str(&line)?;
                    match &step["holds"] {
                        Json::Bool(true) => held = Some((Vec::new(), None)),
                        Json::String(only) => held = Some((Vec::new(), Some(only.clone()))),
                        Json::Bool(false) => {
                            for call in held.take().unwrap_or_default().0 {
                                units.answer(&conn, &call).await?;
                            }
                        }
                        _ => units.step(&conn, &other, step).await?,
                    }
                    say("fake-units: set");
                }
            }
        }
    })
}

fn say(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{text}");
    let _ = out.flush();
}
