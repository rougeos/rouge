//! `com.canonical.AppMenu.Registrar`: where Qt 5 and Electron say that a window has a menu, with the
//! path of its object on their connection. The number they give is their own count of windows and
//! names none here, so an entry is tied to a window by the program that made it (lib.rs).
//!
//! Everybody on the bus can call it, sandboxed apps too. So each caller has its own entries and
//! touches no other's, and nobody is told of them: `GetMenus` and `GetMenuForWindow` are refused, and
//! the two signals are never sent.
//!
//! **One task, one connection, one message at a time.** The calls and the bus's word that a connection has gone
//! come in one stream, in the bus's own order, and each is done to its end before the next is read: whose
//! connection it is, what it asks, its answer. Nothing of a message is kept. So nothing here grows with what is sent,
//! and no call is refused for another program's.
//!
//! Whose a connection is the bus is asked on another connection, the desk's: a socket is read in order, so on this
//! one the answer would wait behind the very calls that wait for it.
//!
//! **What a program can take up** is counted by the program, whatever its connections: the app for one
//! in a sandbox, else the process. One that finds no room gets an error, and can try again when its program has
//! given up a place.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures_lite::StreamExt;
use serde_json::{Value as Json, json};
use tokio::sync::Notify;
use tokio::sync::mpsc::Sender;
use tokio::time::{sleep, timeout};
use zbus::message::{Flags, Message, Type};
use zbus::zvariant::{ObjectPath, Value};
use zbus::{Connection, DBusError, MatchRule, MessageStream, fdo::Error};

use crate::whose::{GroupOf, Who};
use crate::{ANSWER, BUS, BUS_PATH, Heard, PAUSES, own};

const NAME: &str = "com.canonical.AppMenu.Registrar";
const PATH: &str = "/com/canonical/AppMenu/Registrar";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The connections with a menu, in all and of one program, and the menus of one.
const PLACES: usize = 256;
const PLACES_A_PROGRAM: usize = 8;
const MENUS: usize = 32;
/// The connections that the bus is asked about once. Of one more it is asked at each call.
const KNOWN: usize = 4096;
/// The longest path that is taken, and the longest call that is looked at.
const PATH_MAX: usize = 255;
const CALL_MAX: usize = 1024;

/// What is registered: the registrar changes it, and the desk reads it.
#[derive(Default)]
pub struct Registered {
    entries: Mutex<Entries>,
    /// Some connection's menus are others than before.
    pub changed: Notify,
}

impl Registered {
    pub fn entries(&self) -> MutexGuard<'_, Entries> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self, is_changed: bool) {
        if is_changed {
            self.changed.notify_one();
        }
    }
}

/// What the shell kept of one connection.
pub struct Kept {
    pub name: String,
    menus: Vec<(u32, String)>,
}

impl Kept {
    /// `{"name":":1.42","menus":[{"window":1,"path":"/menu/1"}]}`, as `Entries::told` has it.
    pub fn read(of: &Json) -> Option<Kept> {
        let name = of["name"].as_str().filter(|name| name.starts_with(':'))?;
        let menu = |of: &Json| {
            let path = of["path"].as_str().filter(|path| is_path(path) && ObjectPath::try_from(*path).is_ok())?;
            Some((u32::try_from(of["window"].as_u64()?).ok()?, path.to_string()))
        };
        let menus: Vec<_> = of["menus"].as_array()?.iter().filter_map(menu).collect();
        (!menus.is_empty()).then(|| Kept { name: name.to_string(), menus })
    }
}

/// Whose a connection is, as far as the bus said it.
enum Behind {
    Who(Who),
    /// There is no such connection any more.
    Gone,
    NotKnown,
}

pub struct Registrar {
    registered: Arc<Registered>,
    /// The desk's connection.
    asks: Connection,
    group_of: GroupOf,
    /// The connections that have registered something, or tried to, until they go.
    known: BTreeMap<String, Who>,
}

impl Registrar {
    pub fn new(registered: Arc<Registered>, asks: Connection, group_of: GroupOf) -> Registrar {
        Registrar { registered, asks, group_of, known: BTreeMap::new() }
    }

    /// Until the bus ends. What the shell kept is in before the first call is read.
    pub async fn run(mut self, kept: Vec<Kept>, tx: Sender<Heard>) {
        // (With no answer the program ends, and is started again with the same table.)
        let Ok(Ok((conn, messages))) = timeout(ANSWER * 3, connect()).await else {
            let _ = tx.send(Heard::BusEnded).await;
            return;
        };
        self.restore(kept).await;
        // (Beside what follows, which reads the answer.)
        let (ours, asks, told) = (conn.clone(), self.asks.clone(), tx.clone());
        tokio::spawn(async move { told.send(Heard::Owned(own(&ours, &asks, NAME).await)).await });
        self.serve(&conn, messages).await;
        let _ = tx.send(Heard::BusEnded).await;
    }

    /// Only the bus's word that a connection has gone deletes what the shell kept of it. One of which the bus
    /// said nothing is asked for again, and in the end left with the shell.
    async fn restore(&mut self, mut kept: Vec<Kept>) {
        for pause in std::iter::once(Duration::ZERO).chain(PAUSES) {
            if kept.is_empty() {
                break;
            }
            sleep(pause).await;
            for of in std::mem::take(&mut kept) {
                match self.behind(&of.name).await {
                    Behind::Who(who) => {
                        for (window, path) in of.menus {
                            let _ = self.registered.entries().put(&of.name, &who, window, path);
                        }
                    }
                    Behind::Gone => _ = self.registered.entries().changed.insert(of.name),
                    Behind::NotKnown => kept.push(of),
                }
            }
            self.registered.tell(true);
        }
    }

    async fn serve(&mut self, conn: &Connection, mut messages: MessageStream) {
        while let Some(Ok(message)) = messages.next().await {
            match message.message_type() {
                Type::MethodCall => {
                    let how = self.called(&message).await;
                    if let Some(answer) = answer(&message, how) {
                        let _ = conn.send(&answer).await;
                    }
                }
                Type::Signal => {
                    if let Some(name) = gone(&message) {
                        self.known.remove(&name);
                        self.registered.tell(self.registered.entries().gone(&name));
                    }
                }
                _ => {}
            }
        }
    }

    async fn called(&mut self, message: &Message) -> Result<Call, Error> {
        let call = Call::read(message)?;
        let header = message.header();
        let name = header.sender().ok_or_else(|| Error::AccessDenied("no sender".into()))?.as_str();
        match &call {
            Call::Registers(window, path) => {
                let who = self.who(name).await?;
                self.registered.tell(self.registered.entries().put(name, &who, *window, path.clone())?);
            }
            // (Of its own only, whoever it is.)
            Call::Unregisters(window) => self.registered.tell(self.registered.entries().take_back(name, *window)),
            Call::Properties => {}
        }
        Ok(call)
    }

    async fn who(&mut self, name: &str) -> Result<Who, Error> {
        if let Some(who) = self.known.get(name) {
            return Ok(who.clone());
        }
        let Behind::Who(who) = self.behind(name).await else { return Err(Error::AccessDenied("not known who asks".into())) };
        if self.known.len() < KNOWN {
            self.known.insert(name.to_string(), who.clone());
        }
        Ok(who)
    }

    async fn behind(&self, name: &str) -> Behind {
        match timeout(ANSWER, Who::behind(&self.asks, name, self.group_of)).await {
            Ok(Ok(who)) if who.is_same_program(&who) => Behind::Who(who),
            Ok(Err(zbus::Error::MethodError(error, ..))) if error.as_str() == "org.freedesktop.DBus.Error.NameHasNoOwner" => Behind::Gone,
            _ => Behind::NotKnown,
        }
    }
}

/// The registrar's connection, which has no name yet, and all that comes to it from here on.
async fn connect() -> zbus::Result<(Connection, MessageStream)> {
    // (One at a time: a message can be as long as the bus allows, and bring open files with it.)
    let conn = zbus::connection::Builder::session()?.max_queued(1).build().await?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?.build();
    conn.call_method(Some(BUS), BUS_PATH, Some(BUS), "AddMatch", &(rule.to_string(),)).await?;
    let messages = MessageStream::from(&conn);
    Ok((conn, messages))
}

/// The connection that has gone, if the bus says so. (Anybody can send a signal like it.)
fn gone(signal: &Message) -> Option<String> {
    let header = signal.header();
    if header.sender()?.as_str() != BUS || header.interface()?.as_str() != BUS || header.member()?.as_str() != "NameOwnerChanged" {
        return None;
    }
    let (name, _, new) = signal.body().deserialize::<(String, String, String)>().ok()?;
    (name.starts_with(':') && new.is_empty()).then_some(name)
}

enum Call {
    /// A window has a menu at this path.
    Registers(u32, String),
    /// It has none any more.
    Unregisters(u32),
    /// GLib's programs ask for an object's properties first. There are none.
    Properties,
}

impl Call {
    fn read(message: &Message) -> Result<Call, Error> {
        let header = message.header();
        let interface = header.interface().map_or("", |interface| interface.as_str());
        let method = header.member().map_or("", |member| member.as_str());
        let is_ours = header.path().is_some_and(|path| path.as_str() == PATH);
        if is_ours && interface == PROPERTIES && method == "GetAll" {
            return Ok(Call::Properties);
        }
        if !is_ours || !(interface == NAME || interface.is_empty()) {
            return Err(Error::UnknownMethod("no such method here".into()));
        }
        if message.data().len() > CALL_MAX {
            return Err(Error::LimitsExceeded("too long".into()));
        }
        let body = message.body();
        match method {
            "RegisterWindow" => match body.deserialize::<(u32, ObjectPath<'_>)>() {
                Ok((window, path)) if is_path(&path) => Ok(Call::Registers(window, path.to_string())),
                _ => Err(Error::InvalidArgs("a window's number and a path of at most 255 bytes".into())),
            },
            "UnregisterWindow" => body.deserialize::<u32>().map(Call::Unregisters).map_err(|_| Error::InvalidArgs("a window's number".into())),
            "GetMenuForWindow" | "GetMenus" => Err(Error::AccessDenied("told to nobody".into())),
            _ => Err(Error::UnknownMethod("no such method here".into())),
        }
    }
}

/// None for a call whose sender waits for none.
fn answer(call: &Message, how: Result<Call, Error>) -> Option<Message> {
    if call.primary_header().flags().contains(Flags::NoReplyExpected) {
        return None;
    }
    let header = call.header();
    match how {
        Ok(Call::Properties) => Message::method_return(&header).ok()?.build(&HashMap::<String, Value<'_>>::new()).ok(),
        Ok(_) => Message::method_return(&header).ok()?.build(&()).ok(),
        Err(why) => why.create_reply(&header).ok(),
    }
}

/// To whoever calls a connection that answers nobody.
pub fn refusal(call: &Message) -> Option<Message> {
    answer(call, Err(Error::AccessDenied("nobody is answered here".into())))
}

/// Whether it is short enough to keep. (The bus sees to its form.)
fn is_path(path: &str) -> bool {
    path.len() <= PATH_MAX
}

/// A connection with a menu, or several.
struct Place {
    who: Who,
    menus: BTreeMap<u32, String>,
}

/// By the connection's own name, which is never given again.
#[derive(Default)]
pub struct Entries {
    places: BTreeMap<String, Place>,
    /// The connections whose menus are others since they were last taken.
    changed: BTreeSet<String>,
}

impl Entries {
    /// Whether it changed something.
    fn put(&mut self, name: &str, who: &Who, window: u32, path: String) -> Result<bool, Error> {
        let has_room = match self.places.get(name) {
            Some(place) => place.menus.len() < MENUS || place.menus.contains_key(&window),
            None => self.places.len() < PLACES && self.places.values().filter(|place| place.who.is_same_program(who)).count() < PLACES_A_PROGRAM,
        };
        if !has_room {
            return Err(Error::LimitsExceeded("too many menus of this program".into()));
        }
        let place = self.places.entry(name.to_string()).or_insert_with(|| Place { who: who.clone(), menus: BTreeMap::new() });
        let is_changed = place.menus.get(&window) != Some(&path);
        if is_changed {
            place.menus.insert(window, path);
            self.changed.insert(name.to_string());
        }
        Ok(is_changed)
    }

    fn take_back(&mut self, name: &str, window: u32) -> bool {
        let Some(place) = self.places.get_mut(name) else { return false };
        let is_changed = place.menus.remove(&window).is_some();
        if place.menus.is_empty() {
            return self.gone(name);
        }
        if is_changed {
            self.changed.insert(name.to_string());
        }
        is_changed
    }

    fn gone(&mut self, name: &str) -> bool {
        let is_changed = self.places.remove(name).is_some();
        if is_changed {
            self.changed.insert(name.to_string());
        }
        is_changed
    }

    pub fn take_changed(&mut self) -> BTreeSet<String> {
        std::mem::take(&mut self.changed)
    }

    /// The menus of every connection of the program looked for: each its name and path.
    pub fn of(&self, is_it: impl Fn(&Who) -> bool) -> Vec<(&str, &str)> {
        let of = self.places.iter().filter(|(_, place)| is_it(&place.who));
        of.flat_map(|(name, place)| place.menus.values().map(|path| (name.as_str(), path.as_str()))).collect()
    }

    pub fn has_menus(&self, name: &str) -> bool {
        self.places.contains_key(name)
    }

    pub fn has(&self, name: &str, path: &str) -> bool {
        self.places.get(name).is_some_and(|place| place.menus.values().any(|p| p == path))
    }

    /// A connection's menus, for the shell to keep and to give back to a program started after this
    /// one: apps register once. A line of its own for each, which always fits what is read.
    pub fn told(&self, name: &str) -> Json {
        let menus = self.places.get(name).into_iter().flat_map(|place| &place.menus);
        let menus: Vec<Json> = menus.map(|(window, path)| json!({ "window": window, "path": path })).collect();
        json!({ "registered": { "name": name, "menus": menus } })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who(app: &str) -> Who {
        Who { number: Some(7), sandbox: Some((app.to_string(), "1".to_string())) }
    }

    fn registers(entries: &mut Entries, name: &str, app: &str, window: u32) -> bool {
        entries.put(name, &who(app), window, "/menu/1".into()).is_ok()
    }

    #[test]
    fn a_program_has_so_many_places_and_keeps_nobody_out() {
        let mut entries = Entries::default();
        for window in 0..MENUS as u32 + 3 {
            assert_eq!(registers(&mut entries, ":1.0", "a.b.Bad", window), window < MENUS as u32, "{window}");
        }
        for n in 1..200 {
            assert_eq!(registers(&mut entries, &format!(":1.{n}"), "a.b.Bad", 1), n < PLACES_A_PROGRAM, "{n}");
        }
        assert!(registers(&mut entries, ":2.1", "a.b.Good", 1));
        // A place comes free, and one that had none gets it.
        assert!(entries.take_back(":1.1", 1) && registers(&mut entries, ":1.20", "a.b.Bad", 1) && !registers(&mut entries, ":1.1", "a.b.Bad", 1));
        assert!(entries.gone(":1.20") && registers(&mut entries, ":1.1", "a.b.Bad", 1));
        for n in 0..PLACES * 2 {
            registers(&mut entries, &format!(":3.{n}"), &format!("a.b.C{n}"), 1);
        }
        assert_eq!(entries.places.len(), PLACES);
    }

    #[test]
    fn what_has_changed_is_said_once() {
        let mut entries = Entries::default();
        assert_eq!(entries.put(":1.1", &who("a.b.C"), 1, "/menu/1".into()).ok(), Some(true));
        assert_eq!(entries.put(":1.1", &who("a.b.C"), 1, "/menu/1".into()).ok(), Some(false));
        assert!(!entries.take_back(":1.1", 2) && !entries.take_back(":1.2", 1) && !entries.gone(":1.2"));
        assert_eq!(entries.take_changed().into_iter().collect::<Vec<_>>(), [":1.1"]);
        assert!(entries.take_changed().is_empty());
        assert_eq!(entries.put(":1.1", &who("a.b.C"), 1, "/menu/2".into()).ok(), Some(true));
        assert!(entries.has(":1.1", "/menu/2") && !entries.has(":1.1", "/menu/1"));
        assert_eq!(entries.of(|_| true), [(":1.1", "/menu/2")]);
        assert!(entries.gone(":1.1") && !entries.has_menus(":1.1") && entries.take_changed().contains(":1.1"));
    }

    #[test]
    fn the_largest_line_fits_what_is_read() {
        let mut entries = Entries::default();
        let path = format!("/{}", "x".repeat(PATH_MAX - 1));
        for n in 0..MENUS as u32 {
            entries.put(":1.1", &who("a.b.C"), u32::MAX - n, path.clone()).unwrap();
        }
        let line = entries.told(":1.1");
        assert!(line.to_string().len() < 16 * 1024);
        let back = Kept::read(&line["registered"]).unwrap();
        assert_eq!((back.name.as_str(), back.menus.len()), (":1.1", MENUS));
        assert_eq!(entries.told(":1.9"), json!({ "registered": { "name": ":1.9", "menus": [] } }));
        let kept = |name: &str, menu: Json| Kept::read(&json!({ "name": name, "menus": [menu] }));
        for no in [json!({ "window": 1 }), json!({ "window": -1, "path": "/a" }), json!({ "window": 1, "path": "no path" }), json!(5)] {
            assert!(kept(":1.1", no.clone()).is_none(), "{no}");
        }
        assert!(kept("a.b.C", json!({ "window": 1, "path": "/a" })).is_none() && Kept::read(&json!(null)).is_none());
    }

    #[test]
    fn what_is_no_registration_is_refused() {
        let build = |path: &str, interface: &str, method: &str, body: &str| {
            let call = Message::method_call(path.to_string(), method.to_string()).unwrap().sender(":1.1").unwrap().interface(interface.to_string()).unwrap();
            call.build(&(1u32, body)).unwrap()
        };
        let long = "x".repeat(5000);
        for (path, interface, method, body) in [
            (PATH, NAME, "GetMenus", ""),
            (PATH, NAME, "GetMenuForWindow", ""),
            (PATH, NAME, "RegisterWindow", "text and no path"),
            (PATH, NAME, "RegisterWindow", long.as_str()),
            (PATH, NAME, "Other", ""),
            (PATH, "a.b", "RegisterWindow", ""),
            ("/", NAME, "RegisterWindow", ""),
        ] {
            let call = build(path, interface, method, body);
            let how = Call::read(&call);
            assert!(how.is_err(), "{path} {interface} {method}");
            assert_eq!(answer(&call, how).unwrap().message_type(), Type::Error);
        }
        // Nobody waits for an answer: none is sent.
        let call = Message::method_call(PATH, "GetMenus").unwrap().sender(":1.1").unwrap().interface(NAME).unwrap();
        let call = call.with_flags(Flags::NoReplyExpected).unwrap().build(&()).unwrap();
        assert!(answer(&call, Call::read(&call)).is_none());
    }

    #[test]
    fn only_the_bus_says_that_a_connection_has_gone() {
        let says = |sender: &str, name: &str, new: &str| {
            let signal = Message::signal(BUS_PATH, BUS, "NameOwnerChanged").unwrap().sender(sender.to_string()).unwrap();
            gone(&signal.build(&(name, ":1.5", new)).unwrap())
        };
        assert_eq!(says(BUS, ":1.5", "").as_deref(), Some(":1.5"));
        assert_eq!([says(":1.6", ":1.5", ""), says(BUS, ":1.5", ":1.5"), says(BUS, "a.b.C", "")], [None, None, None]);
    }

    #[test]
    fn a_program_in_a_sandbox_is_its_app() {
        let who = |sandbox: Option<(&str, &str)>, number| Who { number, sandbox: sandbox.map(|(a, i)| (a.to_string(), i.to_string())) };
        let (one, two) = (who(Some(("a.b.C", "1")), Some(4)), who(Some(("a.b.C", "2")), Some(5)));
        assert!(one.is_same_program(&two) && !one.is_same_program(&who(None, Some(4))) && !one.is_same_program(&who(Some(("a.b.D", "1")), Some(4))));
        assert!(who(None, Some(4)).is_same_program(&who(None, Some(4))) && !who(None, Some(4)).is_same_program(&who(None, Some(5))));
        assert!(!who(None, None).is_same_program(&who(None, None)));
    }
}
