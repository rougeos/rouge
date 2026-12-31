//! The statusIcons family (T2301): `statusIcons.items`, the icons that apps ask to have in the bar,
//! as `org.kde.StatusNotifierWatcher` on the session bus. The menu of one is status_menu.rs.
//!
//! - **Any app can call it,** so everything here has a bound, and nothing that an app says is written
//!   to a log. The connection has this one name and no other: whoever may talk to a name reaches
//!   all that its connection has.
//! - **Whose an icon is** comes from the bus and the control group of the process behind the connection
//!   that has it (kit_artwork::process), never from what is said. Only an app in a sandbox has one.
//! - **An app learns of its own icons only.** The list has the caller's own; no signal is sent, and
//!   nobody is taken as a host.
//! - **An app that does not answer** holds up nobody: each icon is read by a task with a limit, one at
//!   a time for an app, and the loop below waits for no answer of the bus.
//!
//! The value: `icons`, each with its `id` (a number, never given again), its `app`, and what the app
//! says of it (status_icon.rs). One is told once it was read, or once it did not answer in time.
//! `isWhole`: those there were before this began have been looked up and read (kept_icons.rs), and the
//! apps have had the time to ask anew. Until then one that is not told may still be there.
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_lite::{StreamExt, future};
use kit_artwork::process::Process;
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio::sync::watch;
use tokio::task::AbortHandle;
use tokio::time::{Instant, sleep, timeout, timeout_at};
use zbus::message::{Flags, Message, Type as MessageType};
use zbus::names::BusName;
use zbus::zvariant::{DynamicType, ObjectPath, Value};
use zbus::{Connection, MessageStream};

use crate::bus::{self, Failure, Tries};
use crate::kept_icons;
use crate::menus::Address;
use crate::player::BUS;
use crate::status_icon::{self, Answer, Look};
use crate::status_menu::{self, Places};
use crate::{input, lines};

const SOURCE: &str = "statusIcons.items";
const NAME: &str = "org.kde.StatusNotifierWatcher";
const PATH: &str = "/StatusNotifierWatcher";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
/// Where an icon is that was given by a name alone.
const ICON_PATH: &str = "/StatusNotifierItem";

/// The icons of one app, and of all.
const ICONS_EACH: usize = 4;
const ICONS: usize = 32;
/// The longest call that is opened, and the longest name or path that is taken, in bytes.
const CALL: usize = 1024;
const ADDRESS: usize = 255;
/// The registrations that are looked up at once, and how many of these places are only for a
/// connection's first. Behind them so many first ones wait for their turn, and so many others: one
/// app's many hold up another's and do not have it refused.
const ASKING: usize = 16;
const FOR_FIRST: usize = 8;
const IN_LINE: usize = 1024;
/// How long the bus has for each answer on whose a connection is.
const WHOSE: Duration = Duration::from_secs(2);
/// And on one that was kept: nobody waits for that. One that gets no answer is looked up once more, after
/// a pause: an icon that is given up is lost for good.
const WHOSE_KEPT: Duration = Duration::from_secs(5);
/// The calls that wait while the name is not had yet, each of twice a call's length at most.
const EARLY: usize = 32;
/// The icons read at once, and the least time between two reads of one.
const READS: usize = 16;
const READ_GAP: Duration = Duration::from_millis(250);
/// How long one that did not answer is left alone, unless it says something: doubled to the last, after
/// which it is read only once it says something. The first is also what one has to be there.
const FIRST_PAUSE: Duration = Duration::from_secs(2);
const LAST_PAUSE: Duration = Duration::from_secs(64);
/// How long after those of the time before were looked up the icons are whole, once each of them is read:
/// the apps have registered anew by then that do so.
const TO_BE_WHOLE: Duration = Duration::from_secs(10);
/// The least time between two lines to the bar.
const LINE_GAP: Duration = Duration::from_millis(100);
/// The shell's writes that wait.
const WRITES: usize = 16;
/// The messages that wait for the loop. Each may be large. (The bus library gives an answer to who
/// waits for it before it puts it here, so one that waits holds up no answer.)
const WAITING: usize = 1;
/// The longest answer is one with the pictures. A call is short, and a signal is not opened.
const LIMITS: rouge_bus::Limits = bus::limits(status_icon::PICTURES, 0, WAITING);

/// What a connection may send: far more than an app does that has something to say.
const MESSAGES: Limit = Limit { at_once: 200, each: Duration::from_millis(20), pause: Duration::from_secs(10) };
/// What an app may ask to register, whatever comes of it: one that has an icon and lets go of it without
/// end would flash in the bar, and each is looked up.
const REGISTRATIONS: Limit = Limit { at_once: 8, each: Duration::from_secs(5), pause: Duration::from_secs(60) };

type GroupOf = fn(i32) -> Option<String>;

/// What a task brings back.
enum End {
    Named(Result<(), Failure>),
    Whose(Asked, Result<String, Refusal>),
    /// Of the icon, as it was registered for that time.
    Read(u64, u64, Answer),
}

enum Event {
    End(End),
    Message(Message),
    BusEnded,
}

enum By {
    /// The app, which waits for the answer.
    App(Message),
    /// What was kept from the time before, with its place there, which is its number too.
    Kept(u64),
}

impl By {
    fn limit(&self) -> Duration {
        match self {
            By::App(_) => WHOSE,
            By::Kept(_) => WHOSE_KEPT,
        }
    }
}

/// A registration, as it is asked for.
struct Asked {
    by: By,
    caller: String,
    /// The name it gives, and the one it was resolved to: that of a connection, never given again.
    name: String,
    unique: String,
    path: String,
    /// When looking it up began, as `Changed` counts.
    began: u64,
    /// What the bus sends for it.
    rules: Vec<String>,
    /// The bus did not answer in time, so that whose it is was not said.
    is_unanswered: bool,
    /// It is looked up for the second time.
    is_second: bool,
}

impl Asked {
    fn new(by: By, caller: String, (name, path): (String, String)) -> Asked {
        Asked { by, caller, unique: name.clone(), name, path, began: 0, rules: Vec::new(), is_unanswered: false, is_second: false }
    }

    /// What was kept and got no answer, to be looked up once more.
    fn once_more(&self) -> Option<Asked> {
        let By::Kept(place) = self.by else { return None };
        let is_due = self.is_unanswered && !self.is_second;
        is_due.then(|| Asked { is_second: true, ..Asked::new(By::Kept(place), self.caller.clone(), (self.name.clone(), self.path.clone())) })
    }

    /// What the bus answers, if it does in time.
    async fn told<T>(&mut self, answer: impl Future<Output = zbus::Result<T>>) -> Option<zbus::Result<T>> {
        let told = timeout(self.by.limit(), answer).await.ok();
        self.is_unanswered |= told.is_none();
        told
    }

    /// Has the bus send what the rule is of. It does before anything else is asked, so that nothing is
    /// missed. An icon that cannot be followed would never go, so there is none.
    async fn follow(&mut self, conn: &Connection, rule: String) -> Result<(), Refusal> {
        let body = (rule.clone(),);
        // (With no answer in time it may be there all the same: it is taken back with the others.)
        self.rules.push(rule);
        match self.told(conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "AddMatch", &body)).await {
            Some(Ok(_)) => Ok(()),
            Some(Err(_)) => {
                self.rules.pop();
                Err(TOO_MANY)
            }
            None => Err(TOO_MANY),
        }
    }

    /// The app behind a connection, and which of its running instances.
    async fn sandbox(&mut self, conn: &Connection, group_of: GroupOf, name: String) -> Option<(String, String)> {
        self.told(Process::behind(conn, &name)).await?.ok()?.sandbox(group_of)
    }
}

/// An error's name and words. None says anything that the caller does not know.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Refusal(&'static str, &'static str);

const NOT_AN_APP: Refusal = Refusal("org.freedesktop.DBus.Error.AccessDenied", "only an app in a sandbox has a status icon here");
const ANOTHERS: Refusal = Refusal("org.freedesktop.DBus.Error.AccessDenied", "the icon is not the caller's");
const NO_HOST: Refusal = Refusal("org.freedesktop.DBus.Error.AccessDenied", "nobody else shows status icons here");
const NOT_CHANGED: Refusal = Refusal("org.freedesktop.DBus.Error.PropertyReadOnly", "no property here can be set");
const TOO_MANY: Refusal = Refusal("org.freedesktop.DBus.Error.LimitsExceeded", "too many");
const NOT_READ: Refusal = Refusal("org.freedesktop.DBus.Error.InvalidArgs", "not what this takes");
const NO_SUCH: Refusal = Refusal("org.freedesktop.DBus.Error.UnknownMethod", "there is no such thing here");

/// What another program finds here, as it asks for it. Qt asks before it looks at a property.
const INTERFACE: &str = r#"<!DOCTYPE node PUBLIC "-//freedesktop//DTD D-BUS Object Introspection 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/introspect.dtd">
<node>
  <interface name="org.kde.StatusNotifierWatcher">
    <method name="RegisterStatusNotifierItem"><arg name="service" type="s" direction="in"/></method>
    <method name="RegisterStatusNotifierHost"><arg name="service" type="s" direction="in"/></method>
    <property name="RegisteredStatusNotifierItems" type="as" access="read"/>
    <property name="IsStatusNotifierHostRegistered" type="b" access="read"/>
    <property name="ProtocolVersion" type="i" access="read"/>
  </interface>
  <interface name="org.freedesktop.DBus.Properties">
    <method name="Get"><arg name="interface" type="s" direction="in"/><arg name="property" type="s" direction="in"/><arg name="value" type="v" direction="out"/></method>
    <method name="GetAll"><arg name="interface" type="s" direction="in"/><arg name="properties" type="a{sv}" direction="out"/></method>
  </interface>
  <interface name="org.freedesktop.DBus.Introspectable">
    <method name="Introspect"><arg name="xml" type="s" direction="out"/></method>
  </interface>
</node>
"#;

/// Has the name and tells the icons until the bus goes, which ends the process: the package starts
/// another. Until the name is had, it is tried again as every family tries a bus.
pub async fn run(group_of: GroupOf) {
    let (writes, written) = channel(WRITES);
    input::spawn(move |line| writes.blocking_send(line).is_ok(), || std::process::exit(0));
    let (places, seen) = watch::channel(Places::new());
    tokio::spawn(status_menu::run(written, seen));
    let mut tries = Tries::new("statusIcons");
    let mut last = "";
    loop {
        let served = match bus::session(LIMITS).await {
            Ok(conn) => serve(conn, group_of, &places).await,
            Err(failure) => Some(failure),
        };
        let Some(failure) = served else { return };
        if failure.state != last {
            last = failure.state;
            lines::send(&json!({ "source": SOURCE, "state": last }));
        }
        sleep(tries.failed(failure)).await;
    }
}

/// Serves until the bus ends. A failure is one before the name was had.
async fn serve(conn: Connection, group_of: GroupOf, places: &watch::Sender<Places>) -> Option<Failure> {
    let mut heard = MessageStream::from(&conn);
    let (tx, mut ends) = channel(READS);
    // (Asked for beside the loop, which goes on taking what comes meanwhile.)
    let (asker, named) = (conn.clone(), tx.clone());
    tokio::spawn(async move {
        let _ = named.send(End::Named(bus::step("have the name of the status icons", take_name(&asker)).await)).await;
    });
    let mut desk = Desk::new(conn, tx, group_of, places);
    let mut last = Json::Null;
    let mut told_at: Option<Instant> = None;
    loop {
        let now = Instant::now();
        desk.read(now);
        desk.keep();
        let mut until = desk.next();
        match desk.whole_at {
            Some(at) if at > now => until = Some(until.map_or(at, |until| until.min(at))),
            // (While one that was kept is still to be read, the end of that read comes in any case.)
            Some(_) if !desk.icons.values().any(|icon| icon.is_awaited) => (desk.whole_at, desk.is_whole, desk.is_changed) = (None, true, true),
            _ => {}
        }
        if desk.has_name && desk.is_changed {
            match told_at.map(|at| at + LINE_GAP).filter(|due| *due > now) {
                Some(due) => until = Some(until.map_or(due, |until| until.min(due))),
                None => {
                    desk.is_changed = false;
                    let line = desk.told();
                    if line != last {
                        lines::send(&line);
                        (last, told_at) = (line, Some(now));
                    }
                }
            }
        }
        match next(&mut ends, &mut heard, until).await {
            None => {}
            Some(Event::BusEnded) => return (!desk.has_name).then(bus::ended),
            Some(Event::End(End::Named(Ok(())))) => desk.begin(Instant::now()).await,
            Some(Event::End(End::Named(Err(failure)))) => return Some(failure),
            Some(Event::End(End::Whose(asked, owner))) => desk.known(asked, owner, Instant::now()).await,
            Some(Event::End(End::Read(id, registered, answer))) => desk.answered(id, registered, answer, Instant::now()).await,
            Some(Event::Message(message)) => desk.hear(message, Instant::now()).await,
        }
    }
}

/// The next event, or none by `until`. What the tasks bring first: there is little of it, and the
/// messages are any app's to send.
async fn next(ends: &mut Receiver<End>, heard: &mut MessageStream, until: Option<Instant>) -> Option<Event> {
    let end = async {
        match ends.recv().await {
            Some(end) => Event::End(end),
            None => future::pending().await,
        }
    };
    let message = async {
        loop {
            match heard.next().await {
                // (The answers to the calls come this way too, and are the calls' own to take.)
                Some(Ok(message)) if matches!(message.message_type(), MessageType::MethodCall | MessageType::Signal) => break Event::Message(message),
                Some(Ok(_)) => {}
                Some(Err(_)) | None => break Event::BusEnded,
            }
        }
    };
    let event = future::or(end, message);
    match until {
        Some(until) => timeout_at(until, event).await.ok(),
        None => Some(event.await),
    }
}

/// Has the name for as long as this runs: it does not wait for it, and nobody can take it over.
async fn take_name(conn: &Connection) -> zbus::Result<()> {
    const DO_NOT_QUEUE: u32 = 4;
    const IS_OWNER: u32 = 1;
    let reply = conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "RequestName", &(NAME, DO_NOT_QUEUE)).await?;
    if reply.body().deserialize::<u32>()? == IS_OWNER { Ok(()) } else { Err(zbus::Error::NameTaken) }
}

struct Icon {
    /// Where it is among the others: that of the time before, if it was there.
    place: u64,
    app: String,
    caller: String,
    /// The name it was given by, which may be given back while the connection stays.
    name: String,
    unique: String,
    path: String,
    rules: Vec<String>,
    /// How many times it was registered.
    registered: u64,
    /// What was read last. None until the first read has ended: it is not told yet.
    look: Option<Look>,
    /// From when it is to be read, if it is, and before when it is not, whatever it says.
    wanted: Option<Instant>,
    from: Instant,
    reading: Option<Reading>,
    /// The last pause after no answer. None once it has answered.
    pause: Option<Duration>,
    /// The app said at its last read that there is no such icon.
    is_missing: bool,
    /// It was kept, and was neither read since nor registered anew: the icons are not whole without it. So
    /// nothing puts off its first read, and what it said while it was not heard is read from `unheard` on.
    is_awaited: bool,
    unheard: Option<Instant>,
}

/// A read, which ends with its icon: the app would have more than one at a time otherwise.
struct Reading(AbortHandle);

impl Drop for Reading {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// What an answer makes of an icon.
#[derive(Debug, PartialEq)]
enum After {
    Same,
    Changed,
    Gone,
}

impl Icon {
    fn new(asked: &Asked, app: String, place: u64, now: Instant) -> Icon {
        let Asked { caller, name, unique, path, rules, .. } = asked;
        let (caller, name, unique, path, rules) = (caller.clone(), name.clone(), unique.clone(), path.clone(), rules.clone());
        Icon {
            place, app, caller, name, unique, path, rules, registered: 1, look: None, wanted: Some(now), from: now, reading: None, pause: None, is_missing: false,
            is_awaited: matches!(asked.by, By::Kept(_)), unheard: None,
        }
    }

    /// It is registered once more, and the last time is the one that counts. The rules of the one before.
    fn again(&mut self, asked: &Asked, now: Instant) -> Vec<String> {
        (self.caller, self.name) = (asked.caller.clone(), asked.name.clone());
        self.registered += 1;
        (self.wanted, self.pause, self.is_missing, self.is_awaited) = (Some(now), None, false, false);
        std::mem::replace(&mut self.rules, asked.rules.clone())
    }

    /// As it is kept (`kept`). By the icon's connection: the one that asked for it may have gone.
    fn line(&self) -> String {
        let Icon { name, unique, path, .. } = self;
        match (name == unique, path == ICON_PATH) {
            (true, _) => format!("{unique} {path}"),
            // (As it may have been given: with the path it could be longer than an address may be.)
            (_, true) => format!("{unique} {name}"),
            _ => format!("{unique} {name}{path}"),
        }
    }

    /// What it says is passed over until then.
    fn is_not_heard(&mut self, until: Instant) {
        if self.is_awaited { self.unheard = Some(until) } else { self.wanted = Some(until) }
    }

    fn answered(&mut self, registered: u64, answer: Answer, now: Instant) -> After {
        self.reading = None;
        // (Registered again meanwhile, it waits to be read anew: this says nothing of it as it is now.)
        if registered != self.registered {
            return After::Same;
        }
        let was_missing = std::mem::replace(&mut self.is_missing, matches!(answer, Answer::NotThere));
        let had = self.look.is_some();
        let after = match answer {
            Answer::Says(look) => {
                self.pause = None;
                let is_same = self.look.as_ref() == Some(&look);
                self.look = Some(look);
                if is_same { After::Same } else { After::Changed }
            }
            // What it said last stands. It is told all the same: the app runs.
            Answer::Silent => {
                self.look.get_or_insert_with(Look::unsaid);
                let pause = self.pause.map_or(FIRST_PAUSE, |pause| pause * 2);
                if pause <= LAST_PAUSE {
                    self.pause = Some(pause);
                    self.wanted.get_or_insert(now + pause);
                }
                if had { After::Same } else { After::Changed }
            }
            // An app may register an icon a moment before it has it, and say something of it already.
            Answer::NotThere if !was_missing => {
                self.from = self.from.max(now + FIRST_PAUSE);
                self.wanted.get_or_insert(self.from);
                After::Same
            }
            Answer::NotThere => After::Gone,
        };
        if self.look.is_some() && std::mem::take(&mut self.is_awaited) {
            self.wanted = self.unheard.take().or(self.wanted);
        }
        after
    }
}

struct Desk<'a> {
    conn: Connection,
    /// Where the icons are, for their menus.
    places: &'a watch::Sender<Places>,
    ends: Sender<End>,
    group_of: GroupOf,
    has_name: bool,
    icons: BTreeMap<u64, Icon>,
    last_id: u64,
    is_changed: bool,
    line: Line,
    changed: Changed,
    connections: Spent,
    /// (Spent where a registration is looked up, as soon as its app is known.)
    apps: Arc<Mutex<Spent>>,
    /// The refusals said in the log: each once.
    said: BTreeSet<&'static str>,
    /// What was called before the name was had.
    early: Vec<Message>,
    /// How many of those that were kept are not looked up yet.
    hints: usize,
    /// What the file has, and whether the icons are others since.
    kept: Vec<String>,
    is_to_keep: bool,
    /// From when they are whole. None before that is known, and once they are.
    whole_at: Option<Instant>,
    is_whole: bool,
}

impl<'a> Desk<'a> {
    fn new(conn: Connection, ends: Sender<End>, group_of: GroupOf, places: &'a watch::Sender<Places>) -> Desk<'a> {
        let (connections, apps) = (Spent::new(MESSAGES), Arc::new(Mutex::new(Spent::new(REGISTRATIONS))));
        // (The first line says that there are none.)
        Desk {
            conn, places, ends, group_of, has_name: false, icons: BTreeMap::new(), last_id: 0, is_changed: true, line: Line::default(), changed: Changed::default(), connections, apps, said: BTreeSet::new(),
            early: Vec::new(), hints: 0, kept: Vec::new(), is_to_keep: false, whole_at: None, is_whole: false,
        }
    }

    /// The name is had: those that were kept are looked up, before any that an app asks for.
    async fn begin(&mut self, now: Instant) {
        self.has_name = true;
        self.kept = kept_icons::read(ICONS);
        for asked in (1..).zip(&self.kept).filter_map(|(place, line)| kept(place, line)) {
            self.hints += 1;
            self.line.join(asked);
        }
        self.last_id = self.kept.len() as u64;
        self.is_to_keep = true;
        self.looked_up(now);
        self.ask_next();
        for message in std::mem::take(&mut self.early) {
            self.hear(message, now).await;
        }
    }

    /// Whether that was the last of those that were kept.
    fn looked_up(&mut self, now: Instant) {
        if self.hints == 0 {
            self.whole_at = Some(now + TO_BE_WHOLE);
        }
    }

    /// Writes down which icons there are, if that is not what the file has. Not before the file was read,
    /// nor while some of the time before are still looked up: the file has them.
    fn keep(&mut self) {
        if !self.has_name || !self.is_to_keep || self.hints > 0 {
            return;
        }
        self.is_to_keep = false;
        let lines: Vec<String> = in_order(&self.icons).into_iter().map(|(_, icon)| icon.line()).collect();
        if lines == self.kept {
            return;
        }
        match kept_icons::write(&lines) {
            Ok(()) => self.kept = lines,
            // (The next change tries again.)
            Err(error) if self.said.insert("not kept") => eprintln!("kit-system: statusIcons: the icons cannot be kept over a restart: {error} (said once)"),
            Err(_) => {}
        }
    }

    /// Says where the icons are, if that is another than before: at once, and before anything is waited for, since a
    /// press in a menu is only for the icon that it was opened at.
    fn place(&self) {
        let is_at = |icon: &Icon, (at, registered): &(Address, u64)| icon.unique == at.name && icon.path == at.path && icon.registered == *registered;
        self.places.send_if_modified(|had| {
            let is_same = had.len() == self.icons.len() && self.icons.iter().all(|(id, icon)| had.get(id).is_some_and(|at| is_at(icon, at)));
            if !is_same {
                *had = self.icons.iter().map(|(id, icon)| (*id, (Address { name: icon.unique.clone(), path: icon.path.clone() }, icon.registered))).collect();
            }
            !is_same
        });
    }

    fn told(&self) -> Json {
        let icon = |(id, icon): (u64, &Icon)| {
            let mut told = icon.look.as_ref()?.told();
            (told["id"], told["app"]) = (id.into(), icon.app.as_str().into());
            Some(told)
        };
        let icons: Vec<_> = in_order(&self.icons).into_iter().filter_map(icon).collect();
        json!({ "source": SOURCE, "state": "value", "value": { "icons": icons, "isWhole": self.is_whole } })
    }

    /// Begins the reads that are due: those that are awaited, then the one that waits the longest first.
    fn read(&mut self, now: Instant) {
        let mut due: Vec<(bool, Instant, u64)> = self.waiting().filter(|(at, _)| *at <= now).map(|(at, id)| (!self.icons[&id].is_awaited, at, id)).collect();
        due.sort();
        for (_, _, id) in due {
            // (Asked anew for each: the one before may have been the same app's.)
            if !self.waiting().any(|(_, waiting)| waiting == id) {
                continue;
            }
            let Some(icon) = self.icons.get_mut(&id) else { continue };
            (icon.wanted, icon.from) = (None, now + READ_GAP);
            let (conn, ends, unique, path, registered) = (self.conn.clone(), self.ends.clone(), icon.unique.clone(), icon.path.clone(), icon.registered);
            let read = tokio::spawn(async move {
                let answer = status_icon::read(&conn, &unique, &path).await;
                let _ = ends.send(End::Read(id, registered, answer)).await;
            });
            icon.reading = Some(Reading(read.abort_handle()));
        }
    }

    /// When the next read may begin, if none ends before.
    fn next(&self) -> Option<Instant> {
        self.waiting().map(|(at, _)| at).min()
    }

    /// The icons that wait only for the time to be read, and from when each may be: one at a time of
    /// an app, and so many in all.
    fn waiting(&self) -> impl Iterator<Item = (Instant, u64)> {
        let read: Vec<&str> = self.icons.values().filter(|icon| icon.reading.is_some()).map(|icon| icon.app.as_str()).collect();
        let is_full = read.len() >= READS;
        let of = move |(id, icon): (&u64, &Icon)| (!is_full && !read.contains(&icon.app.as_str())).then_some((icon.wanted?.max(icon.from), *id));
        self.icons.iter().filter_map(of)
    }

    async fn answered(&mut self, id: u64, registered: u64, answer: Answer, now: Instant) {
        let Some(icon) = self.icons.get_mut(&id) else { return };
        match icon.answered(registered, answer, now) {
            After::Same => {}
            After::Changed => self.is_changed = true,
            After::Gone => self.remove(|other, _| *other == id).await,
        }
    }

    /// Before the name is had, a few calls wait until what was kept is looked up. (No signal is of use yet.)
    async fn hear_later(&mut self, message: Message) {
        if message.message_type() != MessageType::MethodCall {
            return;
        }
        if self.early.len() < EARLY && message.data().len() <= 2 * CALL {
            self.early.push(message);
        } else {
            self.refuse(&message, TOO_MANY).await;
        }
    }

    async fn hear(&mut self, message: Message, now: Instant) {
        if !self.has_name {
            return self.hear_later(message).await;
        }
        let header = message.header();
        let Some(sender) = header.sender().map(|sender| sender.to_string()) else { return };
        if sender == BUS {
            if header.member().is_some_and(|member| member == "NameOwnerChanged")
                && let Ok((name, _, new)) = message.body().deserialize::<(String, String, String)>()
            {
                self.left(name, new).await;
            }
            return;
        }
        match self.connections.spend(&sender, now) {
            Heard::Yes => {}
            Heard::No => return,
            // What its icons say meanwhile is passed over, so they are read once it is heard again.
            Heard::NoMore(until) => {
                self.icons.values_mut().filter(|icon| icon.unique == sender).for_each(|icon| icon.is_not_heard(until));
                if message.message_type() == MessageType::MethodCall {
                    self.refuse(&message, TOO_MANY).await;
                }
                return;
            }
        }
        if message.message_type() == MessageType::MethodCall {
            return self.called(&message, sender).await;
        }
        // Whatever it says of an icon has it read again. The signal itself is not opened.
        if header.interface().is_some_and(|interface| interface == status_icon::INTERFACE) {
            for icon in self.icons.values_mut().filter(|icon| icon.unique == sender && header.path().is_some_and(|path| path.as_str() == icon.path)) {
                icon.wanted = Some(icon.wanted.map_or(now, |at| at.min(now)));
            }
        }
    }

    /// A name has another owner, or none.
    async fn left(&mut self, name: String, new: String) {
        self.remove(|_, icon| icon.unique == name || icon.name == name && icon.unique != new).await;
        // (A name that is being asked about may be an icon's by the time the answer is here.)
        self.changed.keep(name, new);
    }

    async fn remove(&mut self, is_over: impl Fn(&u64, &Icon) -> bool) {
        let over: Vec<Icon> = self.icons.extract_if(.., |id, icon| is_over(id, icon)).map(|(_, icon)| icon).collect();
        self.is_to_keep |= !over.is_empty();
        self.place();
        for icon in over {
            self.is_changed |= icon.look.is_some();
            unfollow(&self.conn, &icon.rules).await;
        }
    }

    /// A call, answered at once but for a registration, which the bus is asked about first.
    async fn called(&mut self, call: &Message, caller: String) {
        let header = call.header();
        let word = |name: Option<&str>| name.unwrap_or_default().to_string();
        let interface = word(header.interface().map(|name| name.as_str()));
        let member = word(header.member().map(|name| name.as_str()));
        let body = call.body();
        if header.path().is_none_or(|path| path.as_str() != PATH) {
            return self.refuse(call, NO_SUCH).await;
        }
        if body.len() > CALL || rouge_bus::is_cut(call) {
            return self.refuse(call, NOT_READ).await;
        }
        match (interface.as_str(), member.as_str()) {
            (NAME | "", "RegisterStatusNotifierItem") => {
                let asked = body.deserialize::<&str>().ok().and_then(|given| address(given, &caller));
                let Some(address) = asked else { return self.refuse(call, NOT_READ).await };
                self.ask(Asked::new(By::App(call.clone()), caller, address)).await;
            }
            (NAME | "", "RegisterStatusNotifierHost") => self.refuse(call, NO_HOST).await,
            (PROPERTIES | "", "Get") => match body.deserialize::<(&str, &str)>().ok().and_then(|(of, name)| self.property(of, name, &caller)) {
                Some(value) => self.reply(call, &value).await,
                None => self.refuse(call, NOT_READ).await,
            },
            (PROPERTIES | "", "GetAll") => {
                let Ok(of) = body.deserialize::<&str>() else { return self.refuse(call, NOT_READ).await };
                let names = ["RegisteredStatusNotifierItems", "IsStatusNotifierHostRegistered", "ProtocolVersion"];
                let all: HashMap<&str, Value<'_>> = names.into_iter().filter_map(|name| Some((name, self.property(of, name, &caller)?))).collect();
                self.reply(call, &all).await;
            }
            (PROPERTIES | "", "Set") => self.refuse(call, NOT_CHANGED).await,
            ("org.freedesktop.DBus.Introspectable" | "", "Introspect") => self.reply(call, &INTERFACE).await,
            ("org.freedesktop.DBus.Peer" | "", "Ping") => self.reply(call, &()).await,
            _ => self.refuse(call, NO_SUCH).await,
        }
    }

    /// A property as the caller is told it: of the icons, its own. (No interface is any.)
    fn property(&self, interface: &str, name: &str, caller: &str) -> Option<Value<'static>> {
        match (interface, name) {
            (NAME | "", "RegisteredStatusNotifierItems") => {
                let own = self.icons.values().filter(|icon| icon.caller == caller || icon.unique == caller);
                Some(Value::from(own.map(|icon| format!("{}{}", icon.unique, icon.path)).collect::<Vec<_>>()))
            }
            (NAME | "", "IsStatusNotifierHostRegistered") => Some(true.into()),
            (NAME | "", "ProtocolVersion") => Some(0i32.into()),
            _ => None,
        }
    }

    /// Has it asked of the bus whose the icon is, once it is this one's turn.
    async fn ask(&mut self, asked: Asked) {
        match &asked.by {
            By::App(call) if !self.line.has_place(&asked.caller) => self.refuse(call, TOO_MANY).await,
            _ => {
                self.line.join(asked);
                self.ask_next();
            }
        }
    }

    fn ask_next(&mut self) {
        while let Some(mut asked) = self.line.next() {
            asked.began = self.changed.begin();
            let (conn, ends, group_of, apps) = (self.conn.clone(), self.ends.clone(), self.group_of, self.apps.clone());
            tokio::spawn(async move {
                if asked.is_second {
                    sleep(FIRST_PAUSE).await;
                }
                let owner = whose(&conn, group_of, &apps, &mut asked).await;
                let _ = ends.send(End::Whose(asked, owner)).await;
            });
        }
    }

    async fn known(&mut self, asked: Asked, owner: Result<String, Refusal>, now: Instant) {
        self.line.leave(&asked);
        let is_anothers_now = self.changed.end(asked.began, [&asked.unique, &asked.name], &asked.unique);
        self.ask_next();
        let done = match owner {
            Ok(_) if is_anothers_now => Err(ANOTHERS),
            Ok(app) => add(&mut self.icons, &mut self.last_id, &asked, app, now),
            Err(refusal) => Err(refusal),
        };
        self.place();
        unfollow(&self.conn, done.as_ref().unwrap_or(&asked.rules)).await;
        self.is_to_keep = true;
        match (&asked.by, done) {
            (By::Kept(_), _) => match asked.once_more() {
                Some(asked) => {
                    self.line.join(asked);
                    self.ask_next();
                }
                None => {
                    self.hints -= 1;
                    // (Its place may be another, where the app had registered it anew already.)
                    self.is_changed = true;
                    self.looked_up(now);
                }
            },
            (By::App(call), Ok(_)) => self.reply(call, &()).await,
            (By::App(call), Err(refusal)) => self.refuse(call, refusal).await,
        }
    }

    async fn reply<B: zbus::export::serde::Serialize + DynamicType>(&self, call: &Message, body: &B) {
        let header = call.header();
        if !header.primary().flags().contains(Flags::NoReplyExpected) {
            // (It fails only with the bus gone, which ends the stream.)
            let _ = self.conn.reply(&header, body).await;
        }
    }

    async fn refuse(&mut self, call: &Message, Refusal(error, why): Refusal) {
        if self.said.insert(why) {
            eprintln!("kit-system: statusIcons: refused a call: {why} (said once)");
        }
        let header = call.header();
        if !header.primary().flags().contains(Flags::NoReplyExpected) {
            let _ = self.conn.reply_error(&header, error, &why).await;
        }
    }
}

/// The icons from the first to the last.
fn in_order(icons: &BTreeMap<u64, Icon>) -> Vec<(u64, &Icon)> {
    let mut all: Vec<(u64, &Icon)> = icons.iter().map(|(id, icon)| (*id, icon)).collect();
    all.sort_by_key(|(id, icon)| (icon.place, *id));
    all
}

/// Has the icon, which keeps the registration's rules. The rules that are of no more use: those of the
/// time before, if it was registered already.
fn add(icons: &mut BTreeMap<u64, Icon>, last_id: &mut u64, asked: &Asked, app: String, now: Instant) -> Result<Vec<String>, Refusal> {
    if let Some(icon) = icons.values_mut().find(|icon| icon.unique == asked.unique && icon.path == asked.path) {
        return Ok(match asked.by {
            By::App(_) => icon.again(asked, now),
            // What the app has asked for meanwhile is newer than what was kept, but for its place.
            By::Kept(place) => {
                icon.place = icon.place.min(place);
                asked.rules.clone()
            }
        });
    }
    if icons.len() >= ICONS || icons.values().filter(|icon| icon.app == app).count() >= ICONS_EACH {
        return Err(TOO_MANY);
    }
    let id = match asked.by {
        By::Kept(place) => place,
        By::App(_) => {
            *last_id += 1;
            *last_id
        }
    };
    icons.insert(id, Icon::new(asked, app, id, now));
    Ok(Vec::new())
}

/// The app that asks, if the icon is its own: the connection it is on is the caller's, or another of the
/// same running instance (KDE's library gives each icon a connection of its own).
async fn whose(conn: &Connection, group_of: GroupOf, apps: &Mutex<Spent>, asked: &mut Asked) -> Result<String, Refusal> {
    let caller = asked.sandbox(conn, group_of, asked.caller.clone()).await.ok_or(NOT_AN_APP)?;
    // (What was kept is not the app's asking.)
    if matches!(asked.by, By::App(_)) && !matches!(apps.lock().unwrap().spend(&caller.0, Instant::now()), Heard::Yes) {
        return Err(TOO_MANY);
    }
    // An app is not to learn from this who else runs. So a name that nobody has is looked up as if it
    // were the caller's, and gets the answer that another's gets, after the same steps.
    let mut is_had = true;
    if !asked.name.starts_with(':') {
        asked.follow(conn, leaving(&asked.name)).await?;
        let body = (asked.name.clone(),);
        let owner = asked.told(conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetNameOwner", &body)).await;
        let owner: Option<String> = owner.and_then(Result::ok).and_then(|reply| reply.body().deserialize().ok());
        is_had = owner.is_some();
        asked.unique = owner.unwrap_or_else(|| asked.caller.clone());
    }
    asked.follow(conn, leaving(&asked.unique)).await?;
    asked.follow(conn, said(&asked.unique, &asked.path)).await?;
    let is_its_own = asked.sandbox(conn, group_of, asked.unique.clone()).await.as_ref() == Some(&caller);
    if is_had && is_its_own { Ok(caller.0) } else { Err(ANOTHERS) }
}

/// The address an app gives: a path on its own connection, a name of the bus with the usual path, or
/// both. Whether the name is its own is asked of the bus.
fn address(given: &str, caller: &str) -> Option<(String, String)> {
    let (name, path) = match given.find('/') {
        Some(0) => (caller, given),
        Some(at) => given.split_at(at),
        None => (given, ICON_PATH),
    };
    let is_sound = given.len() <= ADDRESS && BusName::try_from(name).is_ok() && ObjectPath::try_from(path).is_ok();
    is_sound.then(|| (name.to_string(), path.to_string()))
}

/// A line of what was kept: the connection that the icon is on, and the address on it.
fn kept(place: u64, line: &str) -> Option<Asked> {
    let (unique, given) = line.split_once(' ')?;
    let is_sound = unique.starts_with(':') && BusName::try_from(unique).is_ok();
    let address = address(given, unique).filter(|_| is_sound)?;
    Some(Asked::new(By::Kept(place), unique.into(), address))
}

/// The rule for what a connection says of an icon. (`address` has let only a name and a path through,
/// which hold no quote.)
fn said(unique: &str, path: &str) -> String {
    format!("type='signal',sender='{unique}',interface='{}',path='{path}'", status_icon::INTERFACE)
}

/// The rule for a name, or a connection, that goes.
fn leaving(name: &str) -> String {
    format!("type='signal',sender='{BUS}',interface='{BUS}',member='NameOwnerChanged',arg0='{name}'")
}

/// Has the bus send no more of these. Sent, and no answer waited for.
async fn unfollow(conn: &Connection, rules: &[String]) {
    for rule in rules {
        let sent = async {
            let message = Message::method_call("/org/freedesktop/DBus", "RemoveMatch")?.destination(BUS)?.interface(BUS)?.with_flags(Flags::NoReplyExpected)?;
            conn.send(&message.build(&(rule.as_str(),))?).await
        };
        // (It fails only with the bus gone, which ends the stream.)
        let _: zbus::Result<()> = sent.await;
    }
}

/// The registrations that wait to be looked up, and those that are.
#[derive(Default)]
struct Line {
    /// What was kept from the time before, which goes first, and is not counted with what is asked for.
    kept: VecDeque<Asked>,
    /// Those of a connection that had no other, and the rest.
    first: VecDeque<Asked>,
    more: VecDeque<Asked>,
    asking: usize,
    /// How many each connection has asked for here, those that are looked up among them.
    of: HashMap<String, usize>,
}

impl Line {
    fn has_place(&self, caller: &str) -> bool {
        match self.of.get(caller) {
            None => self.first.len() < IN_LINE,
            Some(its) => *its < ICONS_EACH && self.more.len() < IN_LINE,
        }
    }

    fn join(&mut self, asked: Asked) {
        if matches!(asked.by, By::Kept(_)) {
            return self.kept.push_back(asked);
        }
        let its = self.of.entry(asked.caller.clone()).or_default();
        *its += 1;
        let line = if *its == 1 { &mut self.first } else { &mut self.more };
        line.push_back(asked);
    }

    /// The next to be looked up, if there is a place for it.
    fn next(&mut self) -> Option<Asked> {
        let next = match self.asking {
            ASKING.. => None,
            _ if !self.kept.is_empty() => self.kept.pop_front(),
            asking if asking >= ASKING - FOR_FIRST => self.first.pop_front(),
            _ => self.first.pop_front().or_else(|| self.more.pop_front()),
        };
        self.asking += usize::from(next.is_some());
        next
    }

    /// One that was looked up is answered.
    fn leave(&mut self, asked: &Asked) {
        self.asking -= 1;
        if matches!(asked.by, By::App(_))
            && let Entry::Occupied(mut its) = self.of.entry(asked.caller.clone())
        {
            *its.get_mut() -= 1;
            if *its.get() == 0 {
                its.remove();
            }
        }
    }
}

/// The names that change hands while registrations are looked up. Each of both has a number, in the
/// order they come.
#[derive(Default)]
struct Changed {
    /// Who has the name now (nobody, where that is empty), and the number of that.
    of: HashMap<String, (String, u64)>,
    /// The lookups that are not over.
    open: Vec<u64>,
    last: u64,
}

impl Changed {
    fn begin(&mut self) -> u64 {
        self.last += 1;
        self.open.push(self.last);
        self.last
    }

    fn keep(&mut self, name: String, owner: String) {
        if !self.open.is_empty() {
            self.last += 1;
            self.of.insert(name, (owner, self.last));
        }
    }

    /// The lookup is over: whether one of the names went to another than `owner` since it began. What is
    /// older than every other lookup is forgotten.
    fn end(&mut self, began: u64, names: [&str; 2], owner: &str) -> bool {
        let is_anothers = names.into_iter().any(|name| self.of.get(name).is_some_and(|(now, at)| now != owner && *at > began));
        self.open.retain(|open| *open != began);
        let oldest = self.open.iter().min().copied().unwrap_or(u64::MAX);
        self.of.retain(|_, (_, at)| *at > oldest);
        is_anothers
    }
}

/// So many at once, one more each `each`; past that nothing is heard for `pause`.
#[derive(Clone, Copy)]
struct Limit {
    at_once: u32,
    each: Duration,
    pause: Duration,
}

#[derive(Debug, PartialEq)]
enum Heard {
    Yes,
    /// It has just gone over, and is not heard until then.
    NoMore(Instant),
    No,
}

/// What each has spent of a limit.
struct Spent {
    limit: Limit,
    /// The moment by which what it sent is paid for, and until when it is not heard.
    of: HashMap<String, (Instant, Option<Instant>)>,
}

/// How many are kept. Past it those that owe nothing are forgotten.
const KEPT: usize = 4096;

impl Spent {
    fn new(limit: Limit) -> Spent {
        Spent { limit, of: HashMap::new() }
    }

    fn spend(&mut self, who: &str, now: Instant) -> Heard {
        let Limit { at_once, each, pause } = self.limit;
        if self.of.len() >= KEPT && !self.of.contains_key(who) {
            let over = |(paid, deaf): &(Instant, Option<Instant>)| deaf.map_or(*paid, |until| until.max(*paid));
            self.of.retain(|_, its| over(its) > now);
            // Nobody waits for the others' sake. Those that are soonest over are forgotten, half of them
            // so that it is not done for each that comes.
            if self.of.len() >= KEPT {
                let mut all: Vec<Instant> = self.of.values().map(over).collect();
                let middle = *all.select_nth_unstable(KEPT / 2).1;
                self.of.retain(|_, its| over(its) > middle);
            }
        }
        let (paid, deaf) = self.of.entry(who.to_string()).or_insert((now, None));
        if deaf.is_some_and(|until| until > now) {
            return Heard::No;
        }
        *deaf = None;
        *paid = (*paid).max(now) + each;
        if *paid <= now + each * at_once {
            return Heard::Yes;
        }
        (*paid, *deaf) = (now, Some(now + pause));
        Heard::NoMore(now + pause)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_a_path_a_name_or_both() {
        let is = |given: &str, name: &str, path: &str| assert_eq!(address(given, ":1.7"), Some((name.to_string(), path.to_string())), "{given}");
        is("/org/ayatana/NotificationItem/a", ":1.7", "/org/ayatana/NotificationItem/a");
        is(":1.7", ":1.7", "/StatusNotifierItem");
        is("org.kde.StatusNotifierItem-2-1", "org.kde.StatusNotifierItem-2-1", "/StatusNotifierItem");
        is(":1.9/a/b", ":1.9", "/a/b");
        is(":1.7/", ":1.7", "/");
        let long = format!("/{}", "a".repeat(ADDRESS));
        for no in ["", "a", "a b", "/a/", "//", "/a b", ":1.7/a/", "org..a", "/\u{e9}", "a.b',arg0='c.d", long.as_str()] {
            assert_eq!(address(no, ":1.7"), None, "{no}");
        }
        assert!(address(&long[..ADDRESS], ":1.7").is_some());
    }

    #[test]
    fn the_rules_name_one_icon_and_no_more() {
        assert_eq!(said(":1.9", "/a"), "type='signal',sender=':1.9',interface='org.kde.StatusNotifierItem',path='/a'");
        assert!([said(":1.9", "/a"), leaving(":1.9"), leaving("a.b")].iter().all(|rule| zbus::MatchRule::try_from(rule.as_str()).is_ok()));
    }

    fn call() -> By {
        By::App(Message::method_call("/", "a").unwrap().build(&()).unwrap())
    }

    /// Of the app's own asking.
    fn asked(name: &str) -> Asked {
        Asked { unique: ":1.7".into(), rules: vec![leaving(name)], ..Asked::new(call(), ":1.7".into(), (name.into(), "/a".into())) }
    }

    fn icon(asked: &Asked, now: Instant) -> Icon {
        Icon::new(asked, "org.example.App".into(), 1, now)
    }

    #[test]
    fn what_is_kept_of_an_icon_is_the_same_icon() {
        let long = |length: usize| format!("a.{}", "b".repeat(length - 2));
        let names = ["a.b".to_string(), ":1.7".to_string(), long(236), long(237), long(ADDRESS)];
        let given = names.iter().flat_map(|name| ["", "/a", ICON_PATH].map(|path| format!("{name}{path}")));
        for given in given.filter(|given| given.len() <= ADDRESS) {
            let asked = Asked { unique: ":1.7".into(), ..Asked::new(call(), ":1.7".into(), address(&given, ":1.7").unwrap()) };
            let icon = icon(&asked, Instant::now());
            let again = kept(1, &icon.line()).unwrap_or_else(|| panic!("{given}"));
            assert_eq!((again.caller, again.name, again.path), (icon.unique, icon.name, icon.path));
        }
        for line in ["", ":1.7", "/a", " /a", "a.b /a", ":1.7 a", ":1.7 /a b", ":1.7  /a", ":1.7 /a'"] {
            assert!(kept(1, line).is_none(), "{line}");
        }
    }

    /// An icon whose first read has begun.
    fn read(now: Instant) -> Icon {
        Icon { wanted: None, from: now + READ_GAP, ..icon(&asked("a.b"), now) }
    }

    fn from_before(place: u64, path: &str) -> Asked {
        kept(place, &format!(":1.7 {path}")).unwrap()
    }

    #[test]
    fn one_that_was_kept_has_its_place_whichever_is_looked_up_first() {
        let t = Instant::now();
        let anew = || Asked { path: "/a".into(), ..asked(":1.7") };
        for order in [[from_before(1, "/a"), anew(), from_before(2, "/b")], [anew(), from_before(2, "/b"), from_before(1, "/a")]] {
            let (mut icons, mut last_id) = (BTreeMap::new(), 2);
            let is_anew_first = matches!(order[0].by, By::App(_));
            for asked in &order {
                add(&mut icons, &mut last_id, asked, "org.example.App".into(), t).unwrap();
            }
            let told: Vec<_> = in_order(&icons).into_iter().map(|(id, icon)| (id, icon.path.as_str())).collect();
            // (What it was told as stays.)
            assert_eq!(told, [(if is_anew_first { 3 } else { 1 }, "/a"), (2, "/b")]);
            // The app has asked for it since, so nobody waits for its first read any more.
            assert_eq!(icons.values().map(|icon| icon.is_awaited).filter(|is| *is).count(), 1);
        }
    }

    #[test]
    fn one_that_was_kept_is_awaited_until_it_is_read_and_no_longer() {
        let t = Instant::now();
        let until = t + MESSAGES.pause;
        let is_read = |answers: Vec<Answer>| {
            let mut icon = Icon { wanted: None, ..icon(&from_before(1, "/a"), t) };
            // It says too much before its first read is over: that is not put off, and it is read once more.
            icon.is_not_heard(until);
            let after: Vec<_> = answers.into_iter().map(|answer| (icon.answered(1, answer, t), icon.is_awaited, icon.wanted.take())).collect();
            (after, icon)
        };
        let next = Some(t + FIRST_PAUSE);
        assert_eq!(is_read(vec![Answer::Says(Look::unsaid())]).0, [(After::Changed, false, Some(until))]);
        assert_eq!(is_read(vec![Answer::Silent]).0, [(After::Changed, false, Some(until))]);
        assert_eq!(is_read(vec![Answer::NotThere, Answer::Silent]).0, [(After::Same, true, next), (After::Changed, false, Some(until))]);
        // (That one goes.)
        assert_eq!(is_read(vec![Answer::NotThere, Answer::NotThere]).0, [(After::Same, true, next), (After::Gone, true, None)]);
        // Registered anew it is as any other.
        let (_, mut anew) = is_read(vec![Answer::NotThere]);
        anew.again(&asked("a.b"), t);
        assert!(!anew.is_awaited);
        anew.is_not_heard(until);
        assert_eq!(anew.wanted, Some(until));
    }

    #[test]
    fn one_that_was_kept_is_looked_up_once_more_for_want_of_an_answer_alone() {
        let first = || Asked { rules: vec![leaving("a.b")], unique: ":1.9".into(), ..kept(3, ":1.7 a.b").unwrap() };
        assert!(first().once_more().is_none(), "it was answered");
        let again = Asked { is_unanswered: true, ..first() }.once_more().unwrap();
        assert!(matches!(again.by, By::Kept(3)) && again.is_second && !again.is_unanswered && again.rules.is_empty());
        assert_eq!((again.caller.as_str(), again.unique.as_str(), again.path.as_str()), (":1.7", "a.b", ICON_PATH));
        assert!(Asked { is_unanswered: true, ..again }.once_more().is_none(), "it had its second");
        assert!(Asked { is_unanswered: true, ..asked("a.b") }.once_more().is_none(), "the app waits for the answer");
    }

    #[test]
    fn an_answer_from_before_the_last_registration_does_not_count() {
        let t = Instant::now();
        let mut icon = read(t);
        assert_eq!(icon.answered(1, Answer::NotThere, t), After::Same);
        assert_eq!(icon.again(&asked("c.d"), t), [leaving("a.b")]);
        // The last registration's name and rules are the icon's.
        assert_eq!((icon.name.as_str(), &icon.rules), ("c.d", &vec![leaving("c.d")]));
        assert_eq!((icon.answered(1, Answer::NotThere, t), icon.wanted), (After::Same, Some(t)));
        // The new one has its two tries.
        assert_eq!([icon.answered(2, Answer::NotThere, t), icon.answered(2, Answer::NotThere, t)], [After::Same, After::Gone]);
    }

    #[test]
    fn one_that_is_not_there_yet_has_the_whole_pause() {
        let t = Instant::now();
        let mut icon = read(t);
        // It has said something of it already.
        icon.wanted = Some(t);
        assert_eq!(icon.answered(1, Answer::NotThere, t), After::Same);
        assert_eq!(icon.wanted.unwrap().max(icon.from), t + FIRST_PAUSE);
    }

    #[test]
    fn one_that_is_silent_is_left_alone_in_the_end() {
        let mut now = Instant::now();
        let mut icon = read(now);
        let begun = now;
        assert_eq!(icon.answered(1, Answer::Silent, now), After::Changed);
        while let Some(at) = icon.wanted.take() {
            now = at;
            assert_eq!(icon.answered(1, Answer::Silent, now), After::Same);
        }
        assert_eq!((now - begun).as_secs(), 2 + 4 + 8 + 16 + 32 + 64);
        // Once it says something it is read, and has all its tries again when it answers.
        assert_eq!((icon.answered(1, Answer::Silent, now), icon.wanted), (After::Same, None));
        assert_eq!(icon.answered(1, Answer::Says(Look::unsaid()), now), After::Same);
        assert_eq!((icon.answered(1, Answer::Silent, now), icon.wanted), (After::Same, Some(now + FIRST_PAUSE)));
    }

    #[test]
    fn past_its_limit_one_is_not_heard_for_a_while_and_the_others_are() {
        let t = Instant::now();
        let mut spent = Spent::new(Limit { at_once: 3, each: Duration::from_secs(1), pause: Duration::from_secs(10) });
        let after = |seconds: u64| t + Duration::from_secs(seconds);
        assert_eq!([spent.spend("a", t), spent.spend("a", t), spent.spend("a", t)], [Heard::Yes, Heard::Yes, Heard::Yes]);
        assert_eq!(spent.spend("a", t), Heard::NoMore(after(10)));
        assert_eq!((spent.spend("a", after(9)), spent.spend("b", after(9))), (Heard::No, Heard::Yes));
        // (What it sent meanwhile did not lengthen it.)
        assert_eq!([spent.spend("a", after(10)), spent.spend("a", after(10)), spent.spend("a", after(10))], [Heard::Yes, Heard::Yes, Heard::Yes]);
        // One a second is no more than it may.
        assert!((20..60).all(|second| spent.spend("a", after(second)) == Heard::Yes));
    }

    #[test]
    fn a_table_that_is_full_refuses_nobody() {
        let t = Instant::now();
        let limit = Limit { at_once: 1, each: Duration::from_secs(1), pause: Duration::from_secs(10) };
        let deaf = |spent: &mut Spent, who: &str, at: Instant| {
            assert_eq!((spent.spend(who, at), spent.spend(who, at)), (Heard::Yes, Heard::NoMore(at + limit.pause)));
        };
        // Those that owe nothing are forgotten first.
        let mut spent = Spent::new(limit);
        deaf(&mut spent, "loud", t);
        for i in 1..KEPT {
            assert_eq!(spent.spend(&i.to_string(), t), Heard::Yes);
        }
        let later = t + Duration::from_secs(2);
        assert_eq!((spent.spend("new", later), spent.of.len(), spent.spend("loud", later)), (Heard::Yes, 2, Heard::No));
        // Then those that are soonest over.
        let mut spent = Spent::new(limit);
        for i in 0..KEPT {
            deaf(&mut spent, &i.to_string(), t + Duration::from_micros(i as u64));
        }
        let last = (KEPT - 1).to_string();
        assert_eq!([spent.spend("new", later), spent.spend("0", later), spent.spend(&last, later)], [Heard::Yes, Heard::Yes, Heard::No]);
        // The new one is counted as any other.
        assert_eq!(spent.spend("new", later), Heard::NoMore(later + limit.pause));
        assert!(spent.of.len() <= KEPT / 2 + 2);
    }

    #[test]
    fn a_change_counts_for_what_was_looked_up_meanwhile() {
        let mut changed = Changed::default();
        changed.keep("a.b".into(), ":1.1".into());
        assert!(changed.of.is_empty(), "nothing is looked up");
        let first = changed.begin();
        changed.keep("a.b".into(), String::new());
        // It is the caller's before the second begins.
        let second = changed.begin();
        assert!(!changed.end(second, [":1.2", "a.b"], ":1.2"));
        assert!(changed.end(first, [":1.2", "a.b"], ":1.2"));
        assert!(changed.of.is_empty() && changed.open.is_empty());
        let third = changed.begin();
        changed.keep("a.b".into(), ":1.2".into());
        assert!(!changed.end(third, [":1.2", "a.b"], ":1.2"), "it went to the owner itself");
    }

    #[test]
    fn a_change_is_forgotten_with_the_last_lookup_before_it() {
        let mut changed = Changed::default();
        let mut open = changed.begin();
        for n in 0..1000 {
            changed.keep(format!(":1.{n}"), String::new());
            // There is always one that is not over.
            let next = changed.begin();
            changed.end(open, ["", ""], "");
            open = next;
        }
        assert!(changed.of.len() <= 1, "{}", changed.of.len());
    }

    #[test]
    fn a_connections_first_goes_before_the_others_more() {
        let from = |caller: &str| Asked { caller: caller.into(), ..asked("a.b") };
        let mut line = Line::default();
        for n in 0..IN_LINE {
            for _ in 0..ICONS_EACH - 1 {
                if line.has_place(&n.to_string()) {
                    line.join(from(&n.to_string()));
                }
            }
        }
        assert!(!line.has_place("new"));
        // The places that are kept: the first ones have them all while there are any.
        assert!((0..ASKING).all(|n| line.next().is_some_and(|next| next.caller == n.to_string())));
        assert!(line.next().is_none() && line.has_place("new"));
        line.join(from("new"));
        (0..ASKING).for_each(|n| line.leave(&from(&n.to_string())));
        let mut turns = 0;
        while line.next().unwrap().caller != "new" {
            line.asking -= 1;
            turns += 1;
        }
        assert_eq!(turns, IN_LINE - ASKING);
        // With only the others left, some places stay free.
        line.asking = 0;
        assert_eq!(std::iter::from_fn(|| line.next()).count(), ASKING - FOR_FIRST);
        assert!(line.has_place("late"));
        line.join(from("late"));
        assert_eq!(line.next().unwrap().caller, "late");
    }

    #[test]
    fn a_connection_has_so_many_waiting() {
        let mut line = Line::default();
        for _ in 0..ICONS_EACH {
            assert!(line.has_place(":1.7"));
            line.join(asked("a.b"));
        }
        assert!(!line.has_place(":1.7") && line.has_place(":1.8"));
        line.next();
        assert!(!line.has_place(":1.7"));
        line.leave(&asked("a.b"));
        assert!(line.has_place(":1.7"));
    }

    #[test]
    fn what_was_kept_goes_first_and_takes_nobodys_place() {
        let mut line = Line::default();
        for n in 0..ASKING {
            line.join(Asked { caller: n.to_string(), ..asked("a.b") });
        }
        // The app of all these has asked for nothing yet.
        (1..=ICONS as u64).for_each(|place| line.join(from_before(place, "/a")));
        assert!((0..ICONS_EACH).all(|_| {
            let has_place = line.has_place(":1.7");
            line.join(asked("a.b"));
            has_place
        }));
        let mut places = Vec::new();
        while let Some(next) = line.next() {
            let By::Kept(place) = next.by else { break };
            places.push(place);
            line.leave(&next);
            // There is always one more that is a connection's first.
            line.join(Asked { caller: format!("new {place}"), ..asked("a.b") });
        }
        assert_eq!(places, Vec::from_iter(1..=ICONS as u64));
        assert!(!line.has_place(":1.7"), "what it asked for is still counted");
    }

    #[test]
    fn a_read_ends_with_its_icon() {
        tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(async {
            let (held, mut told) = channel::<()>(1);
            let mut icon = read(Instant::now());
            let task = tokio::spawn(async move {
                let _held = held;
                future::pending::<()>().await
            });
            icon.reading = Some(Reading(task.abort_handle()));
            assert!(timeout(Duration::from_millis(50), told.recv()).await.is_err(), "it goes on while the icon is there");
            drop(icon);
            assert_eq!(timeout(Duration::from_secs(5), told.recv()).await, Ok(None));
        });
    }
}
