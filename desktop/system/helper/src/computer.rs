//! The computer family: what the computer itself remembers, the sources `computer.keyboard`,
//! `computer.language`, `computer.timeZone` (T1780) and `computer.name` (T2947), each as what is in
//! force and as what is kept on the disk.
//!
//! - `inForce` comes from systemd's `locale1`, `timedate1` and `hostname1` on the system bus. It is read at the
//!   start, at their signals, when a new connection has their name and when what is kept changes.
//!   A service that ends for lack of work is not asked again for that, or it would never rest.
//! - The name's `inForce` is the static name, `""` where none was ever set; beside it `defaultName`
//!   is what hostname1 calls the computer then. The pretty name is not read or written: the base does
//!   not keep it.
//! - `kept` comes from the list the base writes after each look at its own files
//!   (`/run/rouge-computer/answered.json`, os/docs/computer-answers.md), which also says when that
//!   look began (`looked`, CLOCK_MONOTONIC in microseconds). No list is not known; a list without
//!   the question is unanswered.
//!
//! `computer.timeZones` (T2961) is what timedate1 lists, the zones it takes: asked only while it is
//! watched (`{"watch":["computer.timeZones"]}`), and once, since a list that came is kept for the
//! helper's life. A call that failed is not kept, so the next watch asks again.
//!
//! When a call's answer is lost, its service is read again before the write ends.
//!
//! A service's yes does not say that the choice is on the disk, so a write ends by the list: `done`
//! when the kept value is the one asked for and was looked at after the call was sent. Without that
//! within 3 seconds of the answer it is `notKept` (a later look says something else) or `unknown`
//! (there is no later look). One call is out at a time; of the writes that wait for a source the
//! newest stays, and the one it replaces ends `superseded`, not sent. After a call with no answer,
//! the next one to that service waits until the list shows the value or the service has lost its
//! owner: the call may still take effect. One that has waited 30 seconds for that ends
//! `unavailable`, not sent.
use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures_lite::StreamExt;
use rustix::fs::{Mode, OFlags, open};
use rustix::time::{ClockId, TimerfdClockId, TimerfdFlags, clock_gettime, timerfd_create};
use serde_json::{Map, Value as Json, json};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use zbus::message::Type as MessageType;
use zbus::proxy::{CacheProperties, MethodFlags};
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream, Proxy};

use crate::storage::Watch;
use crate::{bus, input, lines};

const BUS: &str = "org.freedesktop.DBus";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const LIST: &str = "answered.json";
const LIST_MOST: u64 = 64 * 1024;
/// How long a call may take: an administrator may be asked for a password meanwhile.
const CALL_LIMIT: Duration = Duration::from_secs(120);
/// How long after the answer the list has to show the value.
const PROOF_LIMIT: Duration = Duration::from_secs(3);
/// How long a write waits behind a call with no answer: a service that hangs keeps its name.
const HELD_LIMIT: Duration = Duration::from_secs(30);
const ZONES: &str = "computer.timeZones";
/// How long the list of zones may take, the service's own start included.
const ZONES_LIMIT: Duration = Duration::from_secs(10);
/// The most zones taken, and the longest name of one: the base lists about 600 of at most 32 bytes.
const ZONES_MOST: usize = 2048;
const ZONE_LONGEST: usize = 128;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Question {
    Keyboard,
    Language,
    TimeZone,
    Name,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Service {
    Locale,
    Time,
    Host,
}

const QUESTIONS: [Question; 4] = [Question::Keyboard, Question::Language, Question::TimeZone, Question::Name];

impl Question {
    fn source(self) -> &'static str {
        match self {
            Question::Keyboard => "computer.keyboard",
            Question::Language => "computer.language",
            Question::TimeZone => "computer.timeZone",
            Question::Name => "computer.name",
        }
    }

    /// Its word in the base's list.
    fn word(self) -> &'static str {
        match self {
            Question::Keyboard => "keyboard",
            Question::Language => "language",
            Question::TimeZone => "timeZone",
            Question::Name => "name",
        }
    }

    fn service(self) -> Service {
        match self {
            Question::Keyboard | Question::Language => Service::Locale,
            Question::TimeZone => Service::Time,
            Question::Name => Service::Host,
        }
    }

    /// The value asked for, if it is one the source takes: names only, never empty but a variant.
    fn asked(self, value: &Json) -> Option<Json> {
        let named = |v: &Json, most: usize, more: &str| {
            v.as_str().filter(|s| s.len() <= most && s.chars().all(|c| c.is_ascii_alphanumeric() || more.contains(c))).map(str::to_owned)
        };
        match self {
            Question::Keyboard => {
                let layout = named(value.get("layout")?, 128, "_-+,").filter(|l| !l.is_empty())?;
                let variant = named(value.get("variant")?, 128, "_-+,")?;
                Some(json!({ "layout": layout, "variant": variant }))
            }
            Question::Language => named(value, 64, "_-.@").filter(|l| !l.is_empty()).map(Json::from),
            Question::TimeZone => value.as_str().filter(|z| is_zone_name(z)).map(Json::from),
            Question::Name => value.as_str().filter(|n| is_computer_name(n)).map(Json::from),
        }
    }
}

/// Whether it has the form of a zone's name: what is taken from the list, and what a write sends.
fn is_zone_name(name: &str) -> bool {
    name.len() <= ZONE_LONGEST
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "_-+/".contains(c))
        && !name.split('/').any(str::is_empty)
}

/// The list as it is told: the service's names in its order, without those that are no name, and no
/// more than the most. None where nothing is left.
fn zone_list(names: Vec<String>) -> Option<Vec<String>> {
    let listed: Vec<String> = names.into_iter().filter(|z| is_zone_name(z)).take(ZONES_MOST).collect();
    (!listed.is_empty()).then_some(listed)
}

/// How asking for the zones ended without a list.
#[derive(Clone, Copy, PartialEq, Debug)]
enum NoZones {
    NoService,
    Failed,
}

async fn list_zones(conn: Connection) -> Result<Vec<String>, NoZones> {
    let failed = |why: String| {
        eprintln!("kit-system: computer: the list of time zones: {why}");
        NoZones::Failed
    };
    let call = conn.call_method(Some(Service::Time.name()), Service::Time.path(), Some(Service::Time.name()), "ListTimezones", &());
    let reply = match tokio::time::timeout(ZONES_LIMIT, call).await {
        Err(_) => return Err(failed("no answer".into())),
        Ok(Err(zbus::Error::MethodError(name, _, _))) if is_no_service(&name) => return Err(NoZones::NoService),
        Ok(Err(e)) => return Err(failed(e.to_string())),
        Ok(Ok(reply)) => reply,
    };
    let names = reply.body().deserialize::<Vec<String>>().map_err(|e| failed(e.to_string()))?;
    zone_list(names).ok_or_else(|| failed("it names no zone".into()))
}

/// Whether a call's error says that there is no service to ask.
fn is_no_service(error: &str) -> bool {
    matches!(error, "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner"
        | "org.freedesktop.systemd1.UnitMasked" | "org.freedesktop.systemd1.NoSuchUnit")
        || error.starts_with("org.freedesktop.DBus.Error.Spawn.")
}

/// The names the base keeps (`check_name` in os/files/computer/rouge-computer), a little fewer than
/// hostname1 takes: any other it takes is moved aside. The package's `checkComputerName` is the same
/// rule.
fn is_computer_name(name: &str) -> bool {
    name.len() <= 64
        && name.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

impl Service {
    fn name(self) -> &'static str {
        match self {
            Service::Locale => "org.freedesktop.locale1",
            Service::Time => "org.freedesktop.timedate1",
            Service::Host => "org.freedesktop.hostname1",
        }
    }

    fn path(self) -> &'static str {
        match self {
            Service::Locale => "/org/freedesktop/locale1",
            Service::Time => "/org/freedesktop/timedate1",
            Service::Host => "/org/freedesktop/hostname1",
        }
    }
}

/// The base's list as it was last read.
#[derive(Default, Clone, PartialEq, Debug)]
struct List {
    answered: Vec<String>,
    kept: Map<String, Json>,
    looked: u64,
}

impl List {
    fn read(bytes: &[u8]) -> Option<List> {
        let file: Map<String, Json> = serde_json::from_slice(bytes).ok()?;
        let answered = file.get("answered")?.as_array()?.iter().filter_map(|w| w.as_str().map(str::to_owned)).collect();
        // (An image before `kept` says neither: its answers have no value, and no look is later.)
        let kept = file.get("kept").and_then(Json::as_object).cloned().unwrap_or_default();
        let looked = file.get("looked").and_then(Json::as_u64).unwrap_or(0);
        Some(List { answered, kept, looked })
    }
}

/// What is kept for a question: `value` is absent where it is answered and the list has no value.
fn kept(list: Option<&List>, question: Question) -> Json {
    match list {
        None => json!({ "kind": "unknown" }),
        Some(list) if !list.answered.iter().any(|w| w == question.word()) => json!({ "kind": "unanswered" }),
        Some(list) => match list.kept.get(question.word()).and_then(|v| question.asked(v)) {
            Some(value) => json!({ "kind": "answered", "value": value }),
            None => json!({ "kind": "answered" }),
        },
    }
}

fn is_kept(list: Option<&List>, question: Question, wanted: &Json) -> bool {
    kept(list, question).get("value") == Some(wanted)
}

/// Whether the list shows `wanted` as looked at after `since`.
fn is_proved(list: Option<&List>, question: Question, wanted: &Json, since: u64) -> bool {
    list.is_some_and(|l| l.looked > since) && is_kept(list, question, wanted)
}

/// How a write ends that the list did not prove in time.
fn unproved(list: Option<&List>, question: Question, since: u64) -> &'static str {
    // (A later look that has no value for it says nothing either way.)
    let later = list.filter(|l| l.looked > since);
    let says_else = later.is_some_and(|l| {
        let kept = kept(Some(l), question);
        kept["kind"] == "unanswered" || kept.get("value").is_some()
    });
    if says_else { "notKept" } else { "unknown" }
}

struct Write {
    question: Question,
    id: u64,
    wanted: Json,
    /// It waits behind a call with no answer, and its time runs.
    is_held: bool,
}

/// The one write that is under way.
struct Out {
    write: Write,
    /// When its call was sent, on the list's clock.
    since: u64,
    /// The service has answered, and the list is waited for.
    is_answered: bool,
}

enum Event {
    Line(Vec<u8>),
    Listed(Option<List>),
    /// The service said that something changed. The flag is up while this waits to be read: one
    /// question at a time.
    Signal(Service, Arc<AtomicBool>),
    /// A change of who has the name: whether one lost it, and whether one has it now.
    Owner(Service, bool, bool),
    Answered(u64, Result<(), (&'static str, String)>),
    Late(u64),
    Held(u64),
    Zones(Result<Vec<String>, NoZones>),
    Ended,
}

struct Family {
    conn: Option<Connection>,
    events: UnboundedSender<Event>,
    list: Option<List>,
    /// What each service says is in force, and the parts of it that a write must carry over.
    locale: HashMap<String, OwnedValue>,
    time: HashMap<String, OwnedValue>,
    host: HashMap<String, OwnedValue>,
    /// Whether the last read of each gave an answer. What it said before is kept for a write to
    /// carry over, and is not told as in force.
    is_locale_read: bool,
    is_time_read: bool,
    is_host_read: bool,
    said: HashMap<Question, String>,
    out: Option<Out>,
    waiting: VecDeque<Write>,
    /// Calls that got no answer and may still take effect.
    unsettled: Vec<(Question, Json, u64)>,
    is_zones_watched: bool,
    is_zones_asked: bool,
    /// The list that came, told again at a later watch.
    zones: Option<Vec<String>>,
}

fn text(of: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    match of.get(key).map(|v| &**v) {
        Some(Value::Str(s)) => Some(s.to_string()),
        _ => None,
    }
}

/// The `LANG=…` entries and the others of localed's `Locale`.
fn locale_lines(of: &HashMap<String, OwnedValue>) -> Vec<String> {
    of.get("Locale").and_then(|v| v.try_clone().ok()).and_then(|v| Vec::<String>::try_from(v).ok()).unwrap_or_default()
}

fn answer(question: Question, id: u64, result: &str, detail: Option<&str>) {
    let mut line = json!({ "source": question.source(), "write": id, "result": result });
    if let Some(detail) = detail {
        line["detail"] = detail.into();
    }
    lines::send(&line);
}

fn tell_zones(got: Result<&Vec<String>, NoZones>) {
    let line = match got {
        Ok(zones) => json!({ "source": ZONES, "state": "value", "value": { "kind": "listed", "zones": zones } }),
        Err(NoZones::Failed) => json!({ "source": ZONES, "state": "value", "value": { "kind": "failed" } }),
        Err(NoZones::NoService) => json!({ "source": ZONES, "state": "noService" }),
    };
    lines::send(&line);
}

fn now() -> u64 {
    let t = clock_gettime(ClockId::Monotonic);
    t.tv_sec as u64 * 1_000_000 + t.tv_nsec as u64 / 1000
}

impl Family {
    fn is_read(&self, service: Service) -> bool {
        match service {
            Service::Locale => self.is_locale_read,
            Service::Time => self.is_time_read,
            Service::Host => self.is_host_read,
        }
    }

    fn in_force(&self, question: Question) -> Json {
        if !self.is_read(question.service()) {
            return Json::Null;
        }
        match question {
            Question::Keyboard => match text(&self.locale, "X11Layout").filter(|l| !l.is_empty()) {
                Some(layout) => json!({ "layout": layout, "variant": text(&self.locale, "X11Variant").unwrap_or_default() }),
                None => Json::Null,
            },
            Question::Language => locale_lines(&self.locale).iter().find_map(|l| l.strip_prefix("LANG=").map(Json::from)).unwrap_or(Json::Null),
            Question::TimeZone => text(&self.time, "Timezone").filter(|z| !z.is_empty()).map_or(Json::Null, Json::from),
            // (Empty is an answer: no name was set.)
            Question::Name => text(&self.host, "StaticHostname").map_or(Json::Null, Json::from),
        }
    }

    /// Each source whose value is another than the one last said.
    fn tell(&mut self) {
        for question in QUESTIONS {
            let mut value = json!({ "inForce": self.in_force(question), "kept": kept(self.list.as_ref(), question) });
            if question == Question::Name && self.is_host_read {
                value["defaultName"] = text(&self.host, "DefaultHostname").into();
            }
            let line = json!({ "source": question.source(), "state": "value", "value": value });
            let said = line.to_string();
            if self.said.get(&question) != Some(&said) {
                lines::send(&line);
                self.said.insert(question, said);
            }
        }
    }

    async fn read(&mut self, service: Service) {
        let Some(conn) = &self.conn else { return };
        let got = bus::step("read a service", async {
            let reply = conn.call_method(Some(service.name()), service.path(), Some(PROPERTIES), "GetAll", &(service.name(),)).await;
            Ok(reply.and_then(|r| r.body().deserialize::<HashMap<String, OwnedValue>>()))
        })
        .await;
        let got = match got {
            Ok(Ok(got)) => Some(got),
            Ok(Err(e)) => {
                eprintln!("kit-system: computer: {}: {e}", service.name());
                None
            }
            Err(_) => {
                eprintln!("kit-system: computer: {} does not answer", service.name());
                None
            }
        };
        let (of, is_read) = match service {
            Service::Locale => (&mut self.locale, &mut self.is_locale_read),
            Service::Time => (&mut self.time, &mut self.is_time_read),
            Service::Host => (&mut self.host, &mut self.is_host_read),
        };
        *is_read = got.is_some();
        if let Some(got) = got {
            *of = got;
        }
    }

    fn line(&mut self, line: &[u8]) {
        let Ok(line) = serde_json::from_slice::<Json>(line) else { return };
        if let Some(watched) = line["watch"].as_array() {
            return self.watch_zones(watched.iter().any(|name| name == ZONES));
        }
        let Some(id) = line.get("id").and_then(Json::as_u64) else { return };
        let Some(question) = QUESTIONS.into_iter().find(|q| line["write"] == q.source()) else { return };
        let Some(wanted) = question.asked(&line["value"]) else { return answer(question, id, "invalid", None) };
        if let Some(at) = self.waiting.iter().position(|w| w.question == question) {
            let old = self.waiting.remove(at).expect("the one found");
            answer(question, old.id, "superseded", None);
        }
        self.waiting.push_back(Write { question, id, wanted, is_held: false });
    }

    /// Says the list at the watch's start, asking for it first if it has none.
    fn watch_zones(&mut self, is_watched: bool) {
        let is_new = is_watched && !self.is_zones_watched;
        self.is_zones_watched = is_watched;
        if !is_new {
            return;
        }
        if let Some(zones) = &self.zones {
            return tell_zones(Ok(zones));
        }
        if self.is_zones_asked {
            return;
        }
        let Some(conn) = self.conn.clone() else { return tell_zones(Err(NoZones::NoService)) };
        self.is_zones_asked = true;
        let events = self.events.clone();
        tokio::spawn(async move {
            let _ = events.send(Event::Zones(list_zones(conn).await));
        });
    }

    fn listed(&mut self, got: Result<Vec<String>, NoZones>) {
        self.is_zones_asked = false;
        if self.is_zones_watched {
            tell_zones(got.as_ref().map_err(|e| *e));
        }
        self.zones = got.ok();
    }

    /// Starts the time of each write that a call with no answer holds back.
    fn hold(&mut self) {
        let is_open = |w: &Write| self.unsettled.iter().any(|(q, _, _)| q.service() == w.question.service());
        for write in &mut self.waiting {
            if !write.is_held && is_open(write) {
                write.is_held = true;
                let (events, id) = (self.events.clone(), write.id);
                tokio::spawn(async move {
                    tokio::time::sleep(HELD_LIMIT).await;
                    let _ = events.send(Event::Held(id));
                });
            }
        }
    }

    /// Sends the next write that may go.
    async fn next(&mut self) {
        while self.out.is_none() {
            let may_go = |w: &Write| !self.unsettled.iter().any(|(q, _, _)| q.service() == w.question.service());
            let Some(at) = self.waiting.iter().position(may_go) else { return };
            let write = self.waiting.remove(at).expect("the one found");
            let Some(conn) = self.conn.clone() else {
                answer(write.question, write.id, "unavailable", Some("no system bus"));
                continue;
            };
            // A call for the locale service replaces more than the source sets: the rest is from a
            // read that answered, or the call does not go.
            if write.question.service() == Service::Locale && !self.is_locale_read {
                self.read(Service::Locale).await;
                if !self.is_locale_read {
                    answer(write.question, write.id, "unavailable", Some("the service was not read"));
                    continue;
                }
            }
            // Both have it already: a service given its own value writes nothing, so no look would follow.
            if self.in_force(write.question) == write.wanted && is_kept(self.list.as_ref(), write.question, &write.wanted) {
                answer(write.question, write.id, "done", None);
                continue;
            }
            let (events, id) = (self.events.clone(), write.id);
            let call = self.call(conn, &write);
            self.out = Some(Out { write, since: now(), is_answered: false });
            tokio::spawn(async move {
                let got = match tokio::time::timeout(CALL_LIMIT, call).await {
                    Ok(got) => got,
                    Err(_) => Err(("unknown", "no answer".to_owned())),
                };
                let _ = events.send(Event::Answered(id, got));
            });
        }
    }

    fn call(&self, conn: Connection, write: &Write) -> impl Future<Output = Result<(), (&'static str, String)>> + use<> {
        let service = write.question.service();
        let wanted = write.wanted.clone();
        let question = write.question;
        // What the call replaces as a whole keeps what the source does not set.
        let (model, options) = (text(&self.locale, "X11Model").unwrap_or_default(), text(&self.locale, "X11Options").unwrap_or_default());
        let mut locale: Vec<String> = locale_lines(&self.locale).into_iter().filter(|l| !l.starts_with("LANG=")).collect();
        async move {
            let proxy = zbus::proxy::Builder::<Proxy>::new(&conn)
                .destination(service.name())
                .and_then(|b| b.path(service.path()))
                .and_then(|b| b.interface(service.name()))
                .map(|b| b.cache_properties(CacheProperties::No));
            let proxy = match proxy {
                Ok(b) => b.build().await.map_err(|e| ("unavailable", e.to_string()))?,
                Err(e) => return Err(("unavailable", e.to_string())),
            };
            let flags = MethodFlags::AllowInteractiveAuth.into();
            let text = |v: &Json| v.as_str().unwrap_or_default().to_owned();
            // (The first `false` is localed's `convert`: the text console keeps its own layout.)
            let got = match question {
                Question::Keyboard => {
                    let body = (text(&wanted["layout"]), model, text(&wanted["variant"]), options, false, true);
                    proxy.call_with_flags::<_, _, ()>("SetX11Keyboard", flags, &body).await
                }
                Question::Language => {
                    locale.insert(0, format!("LANG={}", text(&wanted)));
                    proxy.call_with_flags::<_, _, ()>("SetLocale", flags, &(locale, true)).await
                }
                Question::TimeZone => proxy.call_with_flags::<_, _, ()>("SetTimezone", flags, &(text(&wanted), true)).await,
                Question::Name => proxy.call_with_flags::<_, _, ()>("SetStaticHostname", flags, &(text(&wanted), true)).await,
            };
            got.map(drop).map_err(|e| ended(&e))
        }
    }

    fn answered(&mut self, id: u64, got: Result<(), (&'static str, String)>) {
        let Some(out) = self.out.as_mut().filter(|o| o.write.id == id && !o.is_answered) else { return };
        match got {
            Ok(()) => {
                out.is_answered = true;
                let events = self.events.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(PROOF_LIMIT).await;
                    let _ = events.send(Event::Late(id));
                });
            }
            Err((result, detail)) => {
                let out = self.out.take().expect("the one found");
                if result == "unknown" {
                    self.unsettled.push((out.write.question, out.write.wanted.clone(), out.since));
                }
                answer(out.write.question, id, result, Some(&detail));
            }
        }
    }

    /// Ends what the list now proves.
    fn prove(&mut self) {
        let list = self.list.as_ref();
        self.unsettled.retain(|(q, wanted, since)| !is_proved(list, *q, wanted, *since));
        if let Some(out) = self.out.take_if(|o| o.is_answered && is_proved(list, o.write.question, &o.write.wanted, o.since)) {
            answer(out.write.question, out.write.id, "done", None);
        }
    }

    async fn event(&mut self, event: Event) {
        match event {
            Event::Line(line) => self.line(&line),
            Event::Listed(list) => {
                let values = |l: &Option<List>| QUESTIONS.map(|q| kept(l.as_ref(), q));
                let is_other = values(&list) != values(&self.list);
                self.list = list;
                // Only for other values: a look follows each use of the services, and asking them
                // is a use.
                if is_other {
                    self.read(Service::Locale).await;
                    self.read(Service::Time).await;
                    self.read(Service::Host).await;
                }
            }
            Event::Signal(service, is_asked) => {
                // Down before the read: what is said from here on is another question.
                is_asked.store(false, Ordering::SeqCst);
                self.read(service).await;
            }
            Event::Owner(service, is_lost, has_owner) => {
                // What a gone connection was asked takes effect no more.
                if is_lost {
                    self.unsettled.retain(|(q, _, _)| q.service() != service);
                }
                // (Not asked with no owner: that would start it again.)
                if has_owner {
                    self.read(service).await;
                }
            }
            Event::Answered(id, got) => {
                // After a lost answer the service is read again before anything is said of the write.
                let lost = self.out.as_ref().filter(|o| o.write.id == id && matches!(got, Err(("unknown", _))));
                if let Some(service) = lost.map(|o| o.write.question.service()) {
                    self.read(service).await;
                    self.tell();
                }
                self.answered(id, got);
            }
            Event::Late(id) => {
                if let Some(out) = self.out.take_if(|o| o.write.id == id) {
                    answer(out.write.question, id, unproved(self.list.as_ref(), out.write.question, out.since), None);
                }
            }
            // (One that was free to go since would have gone, or waits behind a call that is out.)
            Event::Held(id) => {
                let is_open = |w: &Write| self.unsettled.iter().any(|(q, _, _)| q.service() == w.question.service());
                if let Some(at) = self.waiting.iter().position(|w| w.id == id && is_open(w)) {
                    let write = self.waiting.remove(at).expect("the one found");
                    answer(write.question, id, "unavailable", Some("an earlier change has no known end"));
                }
            }
            Event::Zones(got) => self.listed(got),
            Event::Ended => {}
        }
        // The values first: a write's end is heard with what it led to already said.
        self.tell();
        self.prove();
        self.next().await;
        self.hold();
        self.tell();
    }
}

/// How a write ends whose call gave an error, and the words for the log.
fn ended(e: &zbus::Error) -> (&'static str, String) {
    let detail = e.to_string();
    let result = match e {
        zbus::Error::MethodError(name, _, _) => match name.as_str() {
            "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner" => "unavailable",
            // The service went before it answered, or the bus gave up: it may have acted.
            "org.freedesktop.DBus.Error.NoReply" | "org.freedesktop.DBus.Error.Timeout" | "org.freedesktop.DBus.Error.TimedOut" => "unknown",
            _ => "refused",
        },
        _ => "unknown",
    };
    (result, detail)
}

fn read_list(file: &Path, owner: u32) -> Option<List> {
    // A link is refused, and a pipe does not make the helper wait.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let found = File::from(open(file, flags, Mode::empty()).ok()?);
    let data = found.metadata().ok()?;
    if !data.is_file() || data.uid() != owner {
        return None;
    }
    let mut bytes = Vec::new();
    found.take(LIST_MOST + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > LIST_MOST {
        return None;
    }
    List::read(&bytes)
}

/// Reads the list, and again at each change. It ends the helper if it cannot watch.
fn follow_list(file: PathBuf, owner: u32, events: UnboundedSender<Event>) {
    std::thread::Builder::new()
        .name("kit-system-list".into())
        .spawn(move || {
            // Never armed: the watch is the storage family's, which also waits for a time.
            let Ok(timer) = timerfd_create(TimerfdClockId::Boottime, TimerfdFlags::CLOEXEC) else { std::process::exit(1) };
            loop {
                // Watched first and read second: a change between the two is an event already waiting.
                let watched = Watch::new(&file);
                if events.send(Event::Listed(read_list(&file, owner))).is_err() {
                    return;
                }
                if let Err(e) = watched.and_then(|w| w.wait(&timer)) {
                    eprintln!("kit-system: computer: cannot watch {}: {e}", file.display());
                    std::process::exit(1);
                }
            }
        })
        .expect("a thread for the list");
}

/// The services' signals and their names' changes of owner, as events.
async fn follow_services(conn: &Connection, events: &UnboundedSender<Event>) -> zbus::Result<()> {
    for service in [Service::Locale, Service::Time, Service::Host] {
        let changes = MatchRule::builder().msg_type(MessageType::Signal).sender(service.name())?.path(service.path())?
            .interface(PROPERTIES)?.member("PropertiesChanged")?.build();
        let mut changes = MessageStream::for_match_rule(changes, conn, Some(16)).await?;
        let sender = events.clone();
        tokio::spawn(async move {
            let is_asked = Arc::new(AtomicBool::new(false));
            while changes.next().await.is_some() {
                if !is_asked.swap(true, Ordering::SeqCst) {
                    let _ = sender.send(Event::Signal(service, is_asked.clone()));
                }
            }
            let _ = sender.send(Event::Ended);
        });
        let owners = MatchRule::builder().msg_type(MessageType::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?
            .arg(0, service.name())?.build();
        let mut owners = MessageStream::for_match_rule(owners, conn, Some(16)).await?;
        let sender = events.clone();
        tokio::spawn(async move {
            while let Some(Ok(change)) = owners.next().await {
                if let Ok((name, old, new)) = change.body().deserialize::<(String, String, String)>()
                    && name == service.name()
                {
                    let _ = sender.send(Event::Owner(service, !old.is_empty(), !new.is_empty()));
                }
            }
        });
    }
    Ok(())
}

pub async fn run(folder: &Path, owner: u32) -> ExitCode {
    let (events, mut heard) = unbounded_channel();
    let (from_input, at_end) = (events.clone(), || std::process::exit(0));
    input::spawn(move |line| from_input.send(Event::Line(line)).is_ok(), at_end);
    // With no system bus nothing is in force that anyone can say, and what is kept is still read.
    let conn = match bus::connection("system bus", Connection::system()).await {
        Ok(conn) => match bus::step("follow the services", follow_services(&conn, &events)).await {
            Ok(()) => Some(conn),
            Err(_) => return ExitCode::FAILURE,
        },
        Err(_) => {
            eprintln!("kit-system: computer: no system bus");
            None
        }
    };
    let mut family = Family {
        conn, events: events.clone(), list: None, locale: HashMap::new(), time: HashMap::new(), host: HashMap::new(), said: HashMap::new(),
        is_locale_read: false, is_time_read: false, is_host_read: false,
        out: None, waiting: VecDeque::new(), unsettled: Vec::new(),
        is_zones_watched: false, is_zones_asked: false, zones: None,
    };
    // The list first, so that the first value says both.
    family.list = read_list(&folder.join(LIST), owner);
    family.read(Service::Locale).await;
    family.read(Service::Time).await;
    family.read(Service::Host).await;
    family.tell();
    follow_list(folder.join(LIST), owner, events);
    while let Some(event) = heard.recv().await {
        // The bus went: the helper ends, and the package starts it again.
        if matches!(event, Event::Ended) {
            break;
        }
        family.event(event).await;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(looked: u64, kept: Json) -> List {
        let answered: Vec<&String> = kept.as_object().expect("an object").keys().collect();
        List::read(json!({ "answered": answered, "kept": kept, "looked": looked }).to_string().as_bytes()).expect("a list")
    }

    #[test]
    fn the_three_cases_stay_apart() {
        assert_eq!(kept(None, Question::Keyboard), json!({ "kind": "unknown" }));
        assert_eq!(kept(Some(&list(1, json!({}))), Question::Keyboard), json!({ "kind": "unanswered" }));
        let valueless = List { answered: vec!["keyboard".into()], ..List::default() };
        assert_eq!(kept(Some(&valueless), Question::Keyboard), json!({ "kind": "answered" }));
        let plain = list(1, json!({ "keyboard": { "layout": "ch", "variant": "" } }));
        assert_eq!(kept(Some(&plain), Question::Keyboard), json!({ "kind": "answered", "value": { "layout": "ch", "variant": "" } }));
    }

    #[test]
    fn proof_is_the_value_looked_at_later() {
        let wanted = json!("Europe/Zurich");
        let here = list(10, json!({ "timeZone": "Europe/Zurich" }));
        assert!(is_proved(Some(&here), Question::TimeZone, &wanted, 9));
        assert!(!is_proved(Some(&here), Question::TimeZone, &wanted, 10));
        assert_eq!(unproved(Some(&here), Question::TimeZone, 10), "unknown");
        assert_eq!(unproved(Some(&list(11, json!({ "timeZone": "Etc/UTC" }))), Question::TimeZone, 10), "notKept");
        assert_eq!(unproved(Some(&list(11, json!({}))), Question::TimeZone, 10), "notKept");
        assert_eq!(unproved(Some(&List { answered: vec!["timeZone".into()], looked: 11, ..List::default() }), Question::TimeZone, 10), "unknown");
        assert_eq!(unproved(None, Question::TimeZone, 10), "unknown");
    }

    #[test]
    fn computer_names_are_what_the_base_keeps() {
        let most = format!("{}.{}", "a".repeat(32), "b".repeat(31));
        for good in ["rouge-d60f", "Annas-Laptop", "a", "lab.local", &"a".repeat(63), &most] {
            assert!(Question::Name.asked(&json!(good)).is_some(), "{good}");
        }
        for bad in ["", "Anna's laptop", "-a", "a-", "a..b", ".a", "a.", "a_b", "r-????", "a b", "é", &"a".repeat(64), &format!("{most}c")] {
            assert!(Question::Name.asked(&json!(bad)).is_none(), "{bad}");
        }
    }

    #[test]
    fn the_zones_are_bounded_and_one_bad_name_is_dropped() {
        let names = |of: &[&str]| of.iter().map(|z| z.to_string()).collect::<Vec<_>>();
        assert_eq!(zone_list(names(&["Asia/Kolkata", "a//b", "../x", "Etc/GMT+1", "UTC"])), Some(names(&["Asia/Kolkata", "Etc/GMT+1", "UTC"])));
        assert_eq!(zone_list(names(&["", "/etc/passwd", "a b", "é", "a/"])), None);
        assert_eq!(zone_list(Vec::new()), None);
        assert_eq!(zone_list(vec!["a".repeat(129), "b".repeat(128)]), Some(vec!["b".repeat(128)]));
        let many = zone_list((0..ZONES_MOST + 5).map(|i| format!("Z/{i}")).collect()).expect("a list");
        assert_eq!((many.len(), many.last().map(String::as_str)), (ZONES_MOST, Some("Z/2047")));
    }

    #[test]
    fn only_names_are_taken() {
        let keyboard = |v: Json| Question::Keyboard.asked(&v).is_some();
        assert!(keyboard(json!({ "layout": "us,ch", "variant": ",fr" })));
        assert!(!keyboard(json!({ "layout": "", "variant": "" })));
        assert!(!keyboard(json!({ "layout": "ch" })));
        assert!(!keyboard(json!({ "layout": "ch\n", "variant": "" })));
        assert!(Question::Language.asked(&json!("sr_RS.UTF-8@latin")).is_some());
        assert!(Question::Language.asked(&json!("a b")).is_none());
        assert!(Question::TimeZone.asked(&json!("America/Argentina/Salta")).is_some());
        for bad in ["", "/etc/passwd", "../x", "a//b"] {
            assert!(Question::TimeZone.asked(&json!(bad)).is_none(), "{bad}");
        }
    }
}
