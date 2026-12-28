//! The statusIcons family (T2301): `statusIcons.items`, the icons that apps ask to have in the bar,
//! as `org.kde.StatusNotifierWatcher` on the session bus.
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
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::time::Duration;

use futures_lite::{StreamExt, future};
use kit_artwork::process::Process;
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio::time::{Instant, sleep, timeout, timeout_at};
use zbus::message::{Flags, Message, Type as MessageType};
use zbus::names::BusName;
use zbus::zvariant::{DynamicType, ObjectPath, Value};
use zbus::{Connection, MessageStream};

use crate::bus::{self, Failure, Tries};
use crate::lines;
use crate::player::BUS;
use crate::status_icon::{self, Answer, Look};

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
/// The registrations that are looked into at once, and those that wait for their turn behind them, so that
/// one app's many hold up another's and do not have it refused.
const ASKING: usize = 16;
const IN_LINE: usize = 2048;
/// How long the bus has for each answer on whose a connection is, and how long a name that changed
/// hands is remembered: longer than all of a registration's answers may take.
const WHOSE: Duration = Duration::from_secs(2);
const REMEMBERED: Duration = Duration::from_secs(10);
/// The icons read at once, and the least time between two reads of one.
const READS: usize = 16;
const READ_GAP: Duration = Duration::from_millis(250);
/// How long one that did not answer is left alone, unless it says something: doubled to the last.
const FIRST_PAUSE: Duration = Duration::from_secs(2);
const LAST_PAUSE: Duration = Duration::from_secs(60);
/// The least time between two lines to the bar.
const LINE_GAP: Duration = Duration::from_millis(100);
/// The messages that wait for the loop. Each may be large, so there are few.
const WAITING: usize = 8;

/// What a connection may send: far more than an app does that has something to say.
const MESSAGES: Limit = Limit { at_once: 200, each: Duration::from_millis(20), pause: Duration::from_secs(10) };
/// What an app may register: one that has an icon and lets go of it without end would flash in the bar.
const REGISTRATIONS: Limit = Limit { at_once: 8, each: Duration::from_secs(5), pause: Duration::from_secs(60) };

type GroupOf = fn(i32) -> Option<String>;

/// What a task brings back.
enum End {
    Named(Result<(), Failure>),
    Whose(Asked, Result<Owner, Refusal>),
    Read(u64, Answer),
}

enum Event {
    End(End),
    Message(Message),
    BusEnded,
}

/// A registration, as an app asks for it.
struct Asked {
    call: Message,
    caller: String,
    /// The name it gives, and the one it was resolved to: that of a connection, never given again.
    name: String,
    unique: String,
    path: String,
    /// When the bus was first asked of it.
    since: Instant,
}

/// The sandbox behind a connection: the app, and which of its running instances.
type Owner = (String, String);

/// An error's name and words. None says anything that the caller does not know.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Refusal(&'static str, &'static str);

const NOT_AN_APP: Refusal = Refusal("org.freedesktop.DBus.Error.AccessDenied", "only an app in a sandbox has a status icon here");
const ANOTHERS: Refusal = Refusal("org.freedesktop.DBus.Error.AccessDenied", "the icon is not the caller's");
const NO_HOST: Refusal = Refusal("org.freedesktop.DBus.Error.AccessDenied", "nobody else shows status icons here");
const NOT_CHANGED: Refusal = Refusal("org.freedesktop.DBus.Error.PropertyReadOnly", "no property here can be set");
const NOBODY: Refusal = Refusal("org.freedesktop.DBus.Error.ServiceUnknown", "nobody has that name");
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
    let mut tries = Tries::new("statusIcons");
    let mut last = "";
    loop {
        let served = match bus::connection("session bus", Connection::session()).await {
            Ok(conn) => serve(conn, group_of).await,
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
async fn serve(mut conn: Connection, group_of: GroupOf) -> Option<Failure> {
    conn.set_max_queued(WAITING);
    let mut heard = MessageStream::from(&conn);
    let (tx, mut ends) = channel(READS);
    // (Asked for beside the loop, which goes on taking what comes meanwhile.)
    let (asker, named) = (conn.clone(), tx.clone());
    tokio::spawn(async move {
        let _ = named.send(End::Named(bus::step("have the name of the status icons", take_name(&asker)).await)).await;
    });
    let mut desk = Desk::new(conn, tx, group_of);
    let mut last = Json::Null;
    let mut told_at: Option<Instant> = None;
    loop {
        let now = Instant::now();
        desk.read(now);
        let mut until = desk.next();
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
            Some(Event::End(End::Named(Ok(())))) => desk.has_name = true,
            Some(Event::End(End::Named(Err(failure)))) => return Some(failure),
            Some(Event::End(End::Whose(asked, owner))) => desk.known(asked, owner, Instant::now()).await,
            Some(Event::End(End::Read(id, answer))) => desk.answered(id, answer, Instant::now()).await,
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
    app: String,
    caller: String,
    /// The name it was given by, which may be given back while the connection stays.
    name: String,
    unique: String,
    path: String,
    /// What was read last. None until the first read has ended: it is not told yet.
    look: Option<Look>,
    /// From when it is to be read, if it is, and before when it is not, whatever it says.
    wanted: Option<Instant>,
    from: Instant,
    is_read: bool,
    /// The last pause after no answer. None once it has answered.
    pause: Option<Duration>,
    /// The app said at its last read that there is no such icon.
    is_missing: bool,
}

struct Desk {
    conn: Connection,
    ends: Sender<End>,
    group_of: GroupOf,
    has_name: bool,
    icons: BTreeMap<u64, Icon>,
    last_id: u64,
    is_changed: bool,
    /// The registrations not answered yet: how many each connection has, how many are being looked
    /// into, and the others in their order.
    unanswered: HashMap<String, usize>,
    asking: usize,
    line: VecDeque<Asked>,
    changed: Changed,
    connections: Spent,
    apps: Spent,
    /// The refusals said in the log: each once.
    said: BTreeSet<&'static str>,
}

impl Desk {
    fn new(conn: Connection, ends: Sender<End>, group_of: GroupOf) -> Desk {
        let (connections, apps) = (Spent::new(MESSAGES), Spent::new(REGISTRATIONS));
        // (The first line says that there are none.)
        Desk { conn, ends, group_of, has_name: false, icons: BTreeMap::new(), last_id: 0, is_changed: true, unanswered: HashMap::new(), asking: 0, line: VecDeque::new(), changed: Changed::default(), connections, apps, said: BTreeSet::new() }
    }

    fn told(&self) -> Json {
        let icon = |(id, icon): (&u64, &Icon)| {
            let mut told = icon.look.as_ref()?.told();
            (told["id"], told["app"]) = ((*id).into(), icon.app.as_str().into());
            Some(told)
        };
        let icons: Vec<_> = self.icons.iter().filter_map(icon).collect();
        json!({ "source": SOURCE, "state": "value", "value": { "icons": icons } })
    }

    /// Begins the reads that are due, the one that waits the longest first.
    fn read(&mut self, now: Instant) {
        let mut due: Vec<(Instant, u64)> = self.waiting().filter(|(at, _)| *at <= now).collect();
        due.sort();
        for (_, id) in due {
            // (Asked anew for each: the one before may have been the same app's.)
            if !self.waiting().any(|(_, waiting)| waiting == id) {
                continue;
            }
            let Some(icon) = self.icons.get_mut(&id) else { continue };
            (icon.wanted, icon.from, icon.is_read) = (None, now + READ_GAP, true);
            let (conn, ends, unique, path) = (self.conn.clone(), self.ends.clone(), icon.unique.clone(), icon.path.clone());
            tokio::spawn(async move {
                let answer = status_icon::read(&conn, &unique, &path).await;
                let _ = ends.send(End::Read(id, answer)).await;
            });
        }
    }

    /// When the next read may begin, if none ends before.
    fn next(&self) -> Option<Instant> {
        self.waiting().map(|(at, _)| at).min()
    }

    /// The icons that wait only for the time to be read, and from when each may be: one at a time of
    /// an app, and so many in all.
    fn waiting(&self) -> impl Iterator<Item = (Instant, u64)> {
        let read: Vec<&str> = self.icons.values().filter(|icon| icon.is_read).map(|icon| icon.app.as_str()).collect();
        let is_full = read.len() >= READS;
        let of = move |(id, icon): (&u64, &Icon)| (!is_full && !read.contains(&icon.app.as_str())).then_some((icon.wanted?.max(icon.from), *id));
        self.icons.iter().filter_map(of)
    }

    async fn answered(&mut self, id: u64, answer: Answer, now: Instant) {
        let Some(icon) = self.icons.get_mut(&id) else { return };
        icon.is_read = false;
        let is_missing = std::mem::replace(&mut icon.is_missing, matches!(answer, Answer::NotThere));
        match answer {
            Answer::Says(look) => {
                icon.pause = None;
                self.is_changed |= icon.look.as_ref() != Some(&look);
                icon.look = Some(look);
            }
            // What it said last stands. It is told all the same: the app runs.
            Answer::Silent => {
                self.is_changed |= icon.look.is_none();
                icon.look.get_or_insert_with(Look::unsaid);
                let pause = icon.pause.map_or(FIRST_PAUSE, |pause| (pause * 2).min(LAST_PAUSE));
                icon.pause = Some(pause);
                icon.wanted.get_or_insert(now + pause);
            }
            // An app may register an icon a moment before it has it.
            Answer::NotThere if !is_missing => {
                icon.wanted.get_or_insert(now + FIRST_PAUSE);
            }
            Answer::NotThere => self.remove(|other, _| *other == id).await,
        }
    }

    async fn hear(&mut self, message: Message, now: Instant) {
        let header = message.header();
        let Some(sender) = header.sender().map(|sender| sender.to_string()) else { return };
        if sender == BUS {
            if header.member().is_some_and(|member| member == "NameOwnerChanged")
                && let Ok((name, _, new)) = message.body().deserialize::<(String, String, String)>()
            {
                self.left(name, new, now).await;
            }
            return;
        }
        match self.connections.spend(&sender, now) {
            Heard::Yes => {}
            Heard::No => return,
            // What its icons say meanwhile is passed over, so they are read once it is heard again.
            Heard::NoMore(until) => {
                for icon in self.icons.values_mut().filter(|icon| icon.unique == sender) {
                    icon.wanted = Some(until);
                }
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
    async fn left(&mut self, name: String, new: String, now: Instant) {
        self.remove(|_, icon| icon.unique == name || icon.name == name && icon.unique != new).await;
        // (A name that is being asked about may be an icon's by the time the answer is here.)
        self.changed.keep(name, new, now);
    }

    async fn remove(&mut self, is_over: impl Fn(&u64, &Icon) -> bool) {
        let over: Vec<Icon> = self.icons.extract_if(.., |id, icon| is_over(id, icon)).map(|(_, icon)| icon).collect();
        for icon in over {
            self.is_changed |= icon.look.is_some();
            follow(&self.conn, "RemoveMatch", &rules(&icon.name, &icon.unique, &icon.path)).await;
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
        if body.len() > CALL {
            return self.refuse(call, NOT_READ).await;
        }
        match (interface.as_str(), member.as_str()) {
            (NAME | "", "RegisterStatusNotifierItem") => {
                let asked = body.deserialize::<&str>().ok().and_then(|given| address(given, &caller));
                let Some((name, path)) = asked else { return self.refuse(call, NOT_READ).await };
                self.ask(Asked { call: call.clone(), caller, unique: name.clone(), name, path, since: Instant::now() }).await;
            }
            (NAME | "", "RegisterStatusNotifierHost") => self.refuse(call, NO_HOST).await,
            (PROPERTIES | "", "Get") => match body.deserialize::<(&str, &str)>().ok().and_then(|(of, name)| self.property(of, name, &caller)) {
                Some(value) => self.reply(call, &value).await,
                None => self.refuse(call, NOT_READ).await,
            },
            (PROPERTIES | "", "GetAll") => {
                let of = body.deserialize::<&str>().unwrap_or_default();
                let names = ["RegisteredStatusNotifierItems", "IsStatusNotifierHostRegistered", "ProtocolVersion"];
                let all: HashMap<&str, Value<'_>> = names.into_iter().filter_map(|name| Some((name, self.property(of, name, &caller)?))).collect();
                self.reply(call, &all).await;
            }
            (PROPERTIES | "", "Set") => self.refuse(call, NOT_CHANGED).await,
            ("org.freedesktop.DBus.Introspectable" | "", "Introspect") => self.reply(call, &INTERFACE).await,
            ("org.freedesktop.DBus.Peer", "Ping") => self.reply(call, &()).await,
            _ => self.refuse(call, NO_SUCH).await,
        }
    }

    /// A property as the caller is told it: of the icons, its own.
    fn property(&self, interface: &str, name: &str, caller: &str) -> Option<Value<'static>> {
        match (interface, name) {
            (NAME, "RegisteredStatusNotifierItems") => {
                let own = self.icons.values().filter(|icon| icon.caller == caller || icon.unique == caller);
                Some(Value::from(own.map(|icon| format!("{}{}", icon.unique, icon.path)).collect::<Vec<_>>()))
            }
            (NAME, "IsStatusNotifierHostRegistered") => Some(true.into()),
            (NAME, "ProtocolVersion") => Some(0i32.into()),
            _ => None,
        }
    }

    /// Has it asked of the bus whose the icon is, once it is this one's turn.
    async fn ask(&mut self, asked: Asked) {
        let its_others = self.unanswered.get(&asked.caller).copied().unwrap_or_default();
        if its_others >= ICONS_EACH || self.line.len() >= IN_LINE {
            return self.refuse(&asked.call, TOO_MANY).await;
        }
        self.unanswered.insert(asked.caller.clone(), its_others + 1);
        self.line.push_back(asked);
        self.ask_next();
    }

    fn ask_next(&mut self) {
        while self.asking < ASKING && let Some(mut asked) = self.line.pop_front() {
            self.asking += 1;
            asked.since = Instant::now();
            let (conn, ends, group_of) = (self.conn.clone(), self.ends.clone(), self.group_of);
            tokio::spawn(async move {
                let owner = whose(&conn, group_of, &mut asked).await;
                let _ = ends.send(End::Whose(asked, owner)).await;
            });
        }
    }

    async fn known(&mut self, asked: Asked, owner: Result<Owner, Refusal>, now: Instant) {
        self.asking -= 1;
        self.ask_next();
        if let Entry::Occupied(mut its) = self.unanswered.entry(asked.caller.clone()) {
            *its.get_mut() -= 1;
            if *its.get() == 0 {
                its.remove();
            }
        }
        let is_gone = [&asked.unique, &asked.name].into_iter().any(|name| self.changed.has_another(name, &asked.unique, asked.since));
        let done = match owner {
            _ if is_gone => Err(NOBODY),
            Ok((app, _)) => self.add(&asked, app, now),
            Err(refusal) => Err(refusal),
        };
        // (Followed since before the bus was asked: an icon that is new keeps that.)
        if done != Ok(true) {
            follow(&self.conn, "RemoveMatch", &rules(&asked.name, &asked.unique, &asked.path)).await;
        }
        match done {
            Ok(_) => self.reply(&asked.call, &()).await,
            Err(refusal) => self.refuse(&asked.call, refusal).await,
        }
    }

    /// Whether the icon is new, and not one that is registered once more.
    fn add(&mut self, asked: &Asked, app: String, now: Instant) -> Result<bool, Refusal> {
        if let Some(icon) = self.icons.values_mut().find(|icon| icon.unique == asked.unique && icon.path == asked.path) {
            icon.wanted = Some(now);
            return Ok(false);
        }
        let is_heard = matches!(self.apps.spend(&app, now), Heard::Yes);
        if !is_heard || self.icons.len() >= ICONS || self.icons.values().filter(|icon| icon.app == app).count() >= ICONS_EACH {
            return Err(TOO_MANY);
        }
        self.last_id += 1;
        let Asked { caller, name, unique, path, .. } = asked;
        let (caller, name, unique, path) = (caller.clone(), name.clone(), unique.clone(), path.clone());
        self.icons.insert(self.last_id, Icon { app, caller, name, unique, path, look: None, wanted: Some(now), from: now, is_read: false, pause: None, is_missing: false });
        Ok(true)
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

/// Who has the icon, if it is the caller: the connection it is on is the caller's, or another of the
/// same running instance (KDE's library gives each icon a connection of its own). It is followed
/// from before the bus is asked, so that its going is never missed.
async fn whose(conn: &Connection, group_of: GroupOf, asked: &mut Asked) -> Result<Owner, Refusal> {
    let is_given_by_name = !asked.name.starts_with(':');
    if is_given_by_name {
        follow(conn, "AddMatch", &[leaving(&asked.name)]).await;
        let body = (asked.name.as_str(),);
        let owner = conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetNameOwner", &body);
        let Ok(Ok(owner)) = timeout(WHOSE, owner).await else { return Err(NOBODY) };
        asked.unique = owner.body().deserialize().map_err(|_| NOBODY)?;
    }
    follow(conn, "AddMatch", &rules(&asked.name, &asked.unique, &asked.path)[usize::from(is_given_by_name)..]).await;
    let sandbox = async |name: &str| {
        let process = timeout(WHOSE, Process::behind(conn, name)).await.map_err(|_| NOBODY)?.map_err(|_| NOBODY)?;
        process.sandbox(group_of).ok_or(NOT_AN_APP)
    };
    let caller = sandbox(&asked.caller).await?;
    if asked.unique != asked.caller && sandbox(&asked.unique).await.ok().as_ref() != Some(&caller) {
        return Err(ANOTHERS);
    }
    Ok(caller)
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

/// What the bus is to send of an icon: that the name it was given by goes, that its connection goes,
/// and what is said of it. The first is there only where it is another than the second. (`address` has
/// let only a name and a path through, which hold no quote.)
fn rules(name: &str, unique: &str, path: &str) -> Vec<String> {
    let mut rules = Vec::new();
    if name != unique {
        rules.push(leaving(name));
    }
    rules.push(leaving(unique));
    rules.push(format!("type='signal',sender='{unique}',interface='{}',path='{path}'", status_icon::INTERFACE));
    rules
}

fn leaving(name: &str) -> String {
    format!("type='signal',sender='{BUS}',interface='{BUS}',member='NameOwnerChanged',arg0='{name}'")
}

/// `AddMatch` or `RemoveMatch` of rules. Sent, and no answer waited for: the bus takes what a
/// connection sends in order.
async fn follow(conn: &Connection, method: &str, rules: &[String]) {
    for rule in rules {
        let sent = async {
            let message = Message::method_call("/org/freedesktop/DBus", method)?.destination(BUS)?.interface(BUS)?.with_flags(Flags::NoReplyExpected)?;
            conn.send(&message.build(&(rule.as_str(),))?).await
        };
        // (It fails only with the bus gone, which ends the stream.)
        let _: zbus::Result<()> = sent.await;
    }
}

/// The names that changed hands of late: who has each now (nobody, where that is empty), and since when.
#[derive(Default)]
struct Changed {
    of: HashMap<String, (String, Instant)>,
    /// The old ones are looked for when there are so many.
    most: usize,
}

impl Changed {
    fn keep(&mut self, name: String, owner: String, now: Instant) {
        if self.of.len() >= self.most {
            self.of.retain(|_, (_, since)| *since + REMEMBERED >= now);
            self.most = (self.of.len() * 2).max(256);
        }
        self.of.insert(name, (owner, now));
    }

    /// Whether it went to another than `owner` after `since`.
    fn has_another(&self, name: &str, owner: &str, since: Instant) -> bool {
        self.of.get(name).is_some_and(|(now, at)| now != owner && *at >= since)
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
            self.of.retain(|_, (paid, deaf)| *paid > now || deaf.is_some_and(|until| until > now));
            // Never at another's cost: with as many as that over at once, who is new is heard uncounted.
            if self.of.len() >= KEPT {
                return Heard::Yes;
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
        let said = "type='signal',sender=':1.9',interface='org.kde.StatusNotifierItem',path='/a'";
        assert_eq!(rules(":1.9", ":1.9", "/a"), [leaving(":1.9"), said.to_string()]);
        assert_eq!(rules("a.b", ":1.9", "/a"), [leaving("a.b"), leaving(":1.9"), said.to_string()]);
        assert!(rules("a.b", ":1.9", "/a").iter().all(|rule| zbus::MatchRule::try_from(rule.as_str()).is_ok()));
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
    fn those_that_owe_nothing_are_forgotten() {
        let t = Instant::now();
        let mut spent = Spent::new(MESSAGES);
        for i in 0..KEPT {
            assert_eq!(spent.spend(&i.to_string(), t), Heard::Yes);
        }
        assert_eq!((spent.spend("new", t), spent.of.len()), (Heard::Yes, KEPT));
        assert_eq!((spent.spend("new", t + Duration::from_secs(1)), spent.of.len()), (Heard::Yes, 1));
    }

    #[test]
    fn a_name_that_changed_hands_is_remembered_for_a_while() {
        let t = Instant::now();
        let mut changed = Changed::default();
        changed.keep("a.b".into(), ":1.2".into(), t);
        changed.keep(":1.1".into(), String::new(), t);
        let has_another = |changed: &Changed, name: &str, owner: &str| changed.has_another(name, owner, t);
        assert!(has_another(&changed, "a.b", ":1.1") && !has_another(&changed, "a.b", ":1.2") && has_another(&changed, ":1.1", ":1.1") && !has_another(&changed, ":1.2", ":1.2"));
        // What was before does not count, nor any but the last one to have it.
        assert!(!changed.has_another("a.b", ":1.1", t + Duration::from_millis(1)));
        changed.keep("a.b".into(), ":1.1".into(), t);
        assert!(!has_another(&changed, "a.b", ":1.1"));
        for n in 0..1000 {
            changed.keep(format!(":2.{n}"), String::new(), t);
        }
        assert_eq!(changed.of.len(), 1002);
        let later = t + REMEMBERED + Duration::from_millis(1);
        for n in 0..1000 {
            changed.keep(format!(":3.{n}"), String::new(), later);
        }
        assert_eq!(changed.of.len(), 1000);
    }
}
