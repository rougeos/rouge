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
//!
//! **One of which the bus has not said whose it is** has a place all the same: what the shell kept, and a call whose
//! lookup failed. It is told to the shell, taken back and forgotten like any other, and shown for no window. The bus is
//! asked again now and then. Of those that call, all together count as one program.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures_lite::StreamExt;
use serde_json::{Value as Json, json};
use tokio::sync::Notify;
use tokio::sync::mpsc::Sender;
use tokio::time::{Instant, timeout, timeout_at};
use zbus::message::{Flags, Message, Type};
use zbus::zvariant::{ObjectPath, Value};
use zbus::{Connection, DBusError, MatchRule, MessageStream, fdo::Error};

use crate::whose::{GroupOf, Who};
use crate::wire;
use crate::{ANSWER, BUS, BUS_PATH, Heard, PAUSES, take};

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
    /// When the bus is asked again whose the places are of which it has not said it, and after which pauses then.
    again: Option<Instant>,
    pauses: std::slice::Iter<'static, Duration>,
}

impl Registrar {
    pub fn new(registered: Arc<Registered>, asks: Connection, group_of: GroupOf) -> Registrar {
        Registrar { registered, asks, group_of, known: BTreeMap::new(), again: None, pauses: PAUSES.iter() }
    }

    /// Until the bus ends. What the shell kept is in before the first call is read.
    pub async fn run(mut self, kept: Vec<Kept>, tx: Sender<Heard>) {
        // (With no answer the program ends, and is started again with the same table.)
        let Ok(Ok((conn, messages))) = timeout(ANSWER * 3, connect()).await else {
            let _ = tx.send(Heard::BusEnded).await;
            return;
        };
        for kept in kept {
            self.registered.entries().keep(kept);
        }
        self.look().await;
        self.registered.tell(true);
        // (Beside what follows, which reads the answer.)
        let (ours, asks, told) = (conn.clone(), self.asks.clone(), tx.clone());
        tokio::spawn(async move { told.send(Heard::Owned(take(&ours, &asks, NAME).await)).await });
        self.serve(&conn, messages).await;
        let _ = tx.send(Heard::BusEnded).await;
    }

    async fn serve(&mut self, conn: &Connection, mut messages: MessageStream) {
        loop {
            if self.again.is_some_and(|at| at <= Instant::now()) {
                self.look().await;
            }
            let next = match self.again {
                Some(at) => timeout_at(at, messages.next()).await,
                None => Ok(messages.next().await),
            };
            let Ok(next) = next else { continue };
            // (An error is the connection's end, and nothing comes after it.)
            let Some(Ok(message)) = next else { return };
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
                let who = match self.who(name, Instant::now() + ANSWER).await {
                    Behind::Who(who) => Some(who),
                    Behind::Gone => return Err(Error::AccessDenied("no such connection".into())),
                    // (Many register only once: it is taken, and asked for again.)
                    Behind::NotKnown => None,
                };
                if let Some(who) = &who {
                    self.registered.tell(self.registered.entries().known(name, who));
                }
                self.registered.tell(self.registered.entries().put(name, who.as_ref(), *window, path.clone())?);
                if who.is_none() && self.again.is_none() {
                    self.pauses = PAUSES.iter();
                    self.again = self.pauses.next().map(|pause| Instant::now() + *pause);
                }
            }
            // (Of its own only, whoever it is.)
            Call::Unregisters(window) => self.registered.tell(self.registered.entries().take_back(name, *window)),
            Call::Properties => {}
        }
        Ok(call)
    }

    /// Asks the bus whose the places are of which it has not said it, and again after the next pause if some are
    /// left. One that stays so has its place, and is shown for no window, until it goes.
    async fn look(&mut self) {
        // (Within one time for all: a bus that says nothing holds up the calls no longer than that.)
        let until = Instant::now() + ANSWER;
        let names = self.registered.entries().unknown();
        for name in names {
            let who = self.who(&name, until).await;
            let mut entries = self.registered.entries();
            let is_changed = match who {
                Behind::Who(who) => entries.known(&name, &who),
                Behind::Gone => entries.gone(&name),
                Behind::NotKnown => false,
            };
            drop(entries);
            self.registered.tell(is_changed);
        }
        let is_left = !self.registered.entries().unknown().is_empty();
        self.again = if is_left { self.pauses.next().map(|pause| Instant::now() + *pause) } else { None };
    }

    async fn who(&mut self, name: &str, until: Instant) -> Behind {
        if let Some(who) = self.known.get(name) {
            return Behind::Who(who.clone());
        }
        match timeout_at(until, Who::behind(&self.asks, name, self.group_of)).await {
            Ok(Ok(who)) if who.is_same_program(&who) => {
                if self.known.len() < KNOWN {
                    self.known.insert(name.to_string(), who.clone());
                }
                Behind::Who(who)
            }
            Ok(Err(zbus::Error::MethodError(error, ..))) if error.as_str() == "org.freedesktop.DBus.Error.NameHasNoOwner" => Behind::Gone,
            _ => Behind::NotKnown,
        }
    }
}

/// The registrar's connection, which has no name yet, and all that comes to it from here on.
async fn connect() -> zbus::Result<(Connection, MessageStream)> {
    // (One at a time: a message can be long, and bring open files with it.)
    let conn = wire::session()?.max_queued(1).build().await?;
    // (Of the names that go alone.)
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?.arg(2, "")?.build();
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
    /// None as long as the bus has not said it.
    who: Option<Who>,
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
    /// What the shell kept, whoever's it is. (It had room before.) The shell is told of one that is not here as it kept it.
    fn keep(&mut self, kept: Kept) {
        let count = kept.menus.len();
        let menus: BTreeMap<u32, String> = kept.menus.into_iter().take(MENUS).collect();
        if menus.len() < count || self.places.len() >= PLACES {
            self.changed.insert(kept.name.clone());
        }
        if self.places.len() < PLACES {
            self.places.insert(kept.name, Place { who: None, menus });
        }
    }

    fn unknown(&self) -> Vec<String> {
        self.places.iter().filter(|(_, place)| place.who.is_none()).map(|(name, _)| name.clone()).collect()
    }

    /// The bus has said whose a connection is: whether that is news. One more than its program may have goes.
    fn known(&mut self, name: &str, who: &Who) -> bool {
        if self.places.get(name).is_none_or(|place| place.who.is_some()) {
            return false;
        }
        if self.count(Some(who)) >= PLACES_A_PROGRAM {
            return self.gone(name);
        }
        self.places.get_mut(name).expect("it is there").who = Some(who.clone());
        true
    }

    /// The places of a program, or of all those that nobody is known to have.
    fn count(&self, who: Option<&Who>) -> usize {
        let is_same = |place: &&Place| match (&place.who, who) {
            (Some(of), Some(who)) => of.is_same_program(who),
            (of, who) => of.is_none() && who.is_none(),
        };
        self.places.values().filter(is_same).count()
    }

    /// Whether it changed something.
    fn put(&mut self, name: &str, who: Option<&Who>, window: u32, path: String) -> Result<bool, Error> {
        let has_room = match self.places.get(name) {
            Some(place) => place.menus.len() < MENUS || place.menus.contains_key(&window),
            None => self.places.len() < PLACES && self.count(who) < PLACES_A_PROGRAM,
        };
        if !has_room {
            return Err(Error::LimitsExceeded("too many menus of this program".into()));
        }
        let place = self.places.entry(name.to_string()).or_insert_with(|| Place { who: who.cloned(), menus: BTreeMap::new() });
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
        let of = self.places.iter().filter(|(_, place)| place.who.as_ref().is_some_and(&is_it));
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
        entries.put(name, Some(&who(app)), window, "/menu/1".into()).is_ok()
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
        assert_eq!(entries.put(":1.1", Some(&who("a.b.C")), 1, "/menu/1".into()).ok(), Some(true));
        assert_eq!(entries.put(":1.1", Some(&who("a.b.C")), 1, "/menu/1".into()).ok(), Some(false));
        assert!(!entries.take_back(":1.1", 2) && !entries.take_back(":1.2", 1) && !entries.gone(":1.2"));
        assert_eq!(entries.take_changed().into_iter().collect::<Vec<_>>(), [":1.1"]);
        assert!(entries.take_changed().is_empty());
        assert_eq!(entries.put(":1.1", Some(&who("a.b.C")), 1, "/menu/2".into()).ok(), Some(true));
        assert!(entries.has(":1.1", "/menu/2") && !entries.has(":1.1", "/menu/1"));
        assert_eq!(entries.of(|_| true), [(":1.1", "/menu/2")]);
        assert!(entries.gone(":1.1") && !entries.has_menus(":1.1") && entries.take_changed().contains(":1.1"));
    }

    #[test]
    fn one_that_nobody_is_known_to_have_has_a_place_and_is_no_windows() {
        let mut entries = Entries::default();
        let menus = |entries: &Entries, name: &str| entries.told(name)["registered"]["menus"].as_array().unwrap().iter().map(|menu| menu["window"].as_u64().unwrap()).collect::<Vec<_>>();
        let kept = |name: String| Kept { name, menus: vec![(1, "/menu/1".into()), (2, "/menu/2".into())] };
        // The shell kept more of them than one program may have.
        for n in 0..PLACES + 1 {
            entries.keep(kept(format!(":1.{n:03}")));
        }
        assert_eq!((entries.unknown().len(), entries.of(|_| true)), (PLACES, vec![]));
        assert_eq!(entries.take_changed().into_iter().collect::<Vec<_>>(), [":1.256"], "it had no room");
        assert_eq!(entries.put(":1.000", None, 3, "/menu/3".into()).ok(), Some(true));
        assert_eq!(menus(&entries, ":1.000"), [1, 2, 3]);
        assert!(entries.take_back(":1.000", 1));
        assert_eq!(menus(&entries, ":1.000"), [2, 3]);
        assert!(entries.gone(":1.001") && entries.take_changed().contains(":1.001"));
        // The bus says whose they are: one program's, which has too many of them.
        for name in entries.unknown() {
            assert!(entries.known(&name, &who("a.b.C")) && !entries.known(&name, &who("a.b.C")), "{name}");
        }
        assert_eq!((entries.places.len(), entries.take_changed().len()), (PLACES_A_PROGRAM, PLACES - 1 - PLACES_A_PROGRAM));
        assert_eq!(entries.of(|_| true).len(), PLACES_A_PROGRAM * 2);
        // Those that call are one program, and no other's.
        for n in 0..20 {
            assert_eq!(entries.put(&format!(":2.{n}"), None, 1, "/menu/1".into()).is_ok(), n < PLACES_A_PROGRAM, "{n}");
        }
        assert!(registers(&mut entries, ":3.1", "a.b.D", 1));
    }

    #[test]
    fn the_largest_line_fits_what_is_read() {
        let mut entries = Entries::default();
        let path = format!("/{}", "x".repeat(PATH_MAX - 1));
        for n in 0..MENUS as u32 {
            entries.put(":1.1", Some(&who("a.b.C")), u32::MAX - n, path.clone()).unwrap();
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
